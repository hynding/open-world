//! The headless check of a garbage truck.
//!
//! On the day a street has its bins emptied they are said to be out, and a truck comes along
//! it, stands before each house with its arm at the bin there, tips the bin and goes on.
//! Drivers behind it go round it. On another day it does not come, and on the day the street is
//! swept a sweeper does, and nobody is parked in its way.

use super::strike::resource;
use super::{Coast, STREET_NORTH_M, STREET_REACH_M, STREET_WIDTH_M, Session, expect};
use crate::garbage_truck_mesh::reached_m;
use crate::play::KerbWatch;
use crate::play::server::TrafficWatch;
use ow_geo::{Geodetic, LocalFrame};
use ow_port_physics::PhysicsPort;
use ow_session::{Appearance, PlayerActivity, StandIn};

/// How far east of the start each house of the street is, in metres.
pub(super) const HOMES_EAST_M: [f64; 7] = [-75.0, -50.0, -25.0, 0.0, 25.0, 50.0, 75.0];
/// How far north of the start they are, in metres.
pub(super) const HOMES_NORTH_M: f64 = 32.0;
/// The longest the round of the street may take, in seconds.
const ROUND_WITHIN_S: f64 = 300.0;
/// How far from the middle of the street the middles of the bins are, in metres.
const BINS_OUT_M: f64 = STREET_WIDTH_M as f64 * 0.5 + 1.65;
/// How far along the street the first gap between two places to park is, and how far it is
/// from one to the next, in metres.
const GAPS_M: (f64, f64) = (14.55, 6.5);
/// How far off the bin the arm may be, across the street and along it, in metres.
const OFF_M: (f64, f64) = (0.35, 1.1);
/// How long a sweeper may take to come, in seconds.
const SWEEPER_WITHIN_S: f64 = 90.0;
/// How long a sweeper is watched, in seconds, how far it has to go in that time, in metres,
/// and the fastest it may be, in metres per second.
const SWEEPS_FOR_S: f64 = 20.0;
const SWEPT_FROM_M: f64 = 20.0;
const SWEEPER_MOST_M_S: f64 = 4.0;

/// What the check of a garbage truck measured.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CollectionReport {
    /// Before how many houses it stood.
    pub houses: u32,
    /// The furthest the arm was from the bin it tipped, in metres, across the street and
    /// along it.
    pub off_m: (f64, f64),
    /// How many times a driver went round something that stood in the street.
    pub rounded: u32,
    /// How far a street sweeper went on a day the street was swept, in metres.
    pub swept_m: f64,
    /// How many frames the sessions took.
    pub frames: u32,
}

/// Where a truck that tips a bin has it from, in metres east and north of the start.
fn tipped_from(session: &Session, start: ow_geo::Geodetic) -> Option<(f64, f64)> {
    let frame = ow_geo::LocalFrame::at(start);
    let world = session.simulation.server()?.world();
    let (entity, size) = world.iter::<Appearance>().find_map(|(entity, look)| {
        let Appearance::Figure {
            kind: StandIn::GarbageTruckTipping,
            size,
            ..
        } = look
        else {
            return None;
        };
        Some((entity, *size))
    })?;
    let at = world.get::<ow_math::Transform>(entity)?;
    let (right_m, ahead_m) = reached_m(size);
    let away = ow_math::Vec3::new(right_m as f32, 0.0, -ahead_m as f32);
    let bin = frame.to_local(at.translation + at.rotation.rotate(away).as_dvec3());
    Some((bin.x, -bin.z))
}

/// How many cars are parked along the street of the coast that begins at `start`.
fn parked_on_the_street(session: &Session, start: Geodetic) -> usize {
    let frame = LocalFrame::at(start);
    let is_there = |at: &Geodetic| {
        let north_m = -frame.to_local(at.to_ecef()).z;
        (north_m - STREET_NORTH_M).abs() < f64::from(STREET_WIDTH_M)
    };
    let out = resource::<KerbWatch>(session).out;
    out.iter().filter(|(at, _)| is_there(at)).count()
}

/// Watches a garbage truck go along a street with the adapter `physics` makes and reports
/// how it went, or says what went wrong.
pub fn check_collection(
    physics: impl Fn() -> Box<dyn PhysicsPort>,
) -> Result<CollectionReport, String> {
    let begin = |days: f64, swept_days: f64| {
        // The truck comes to a street with nobody parked in it.
        let parked_share = if days > 0.0 { 0.0 } else { 0.8 };
        let mut coast = Coast::new()?;
        coast.homes = true;
        let start = coast.place(0.0, 0.0);
        let mut session = Session::start(physics(), coast, |config| {
            for (rule, value) in [
                ("traffic.density", 1.5),
                ("traffic.parked_share", parked_share),
                ("traffic.bicycle_share", 0.0),
                ("breakdown.every_s", 0.0),
                ("collection.days_a_week", days),
                ("collection.swept_days_a_week", swept_days),
                ("time.fixed_hour", 10.0),
            ] {
                let _ = config.rules.set(rule, value);
            }
        })?;
        session.until("standing on the ground", 20.0, |m| {
            m.activity == PlayerActivity::OnFoot
        })?;
        session.run("the roads filling", 2.0)?;
        Ok::<_, String>((session, start))
    };
    let (mut session, start) = begin(7.0, 0.0)?;
    let rounds = session.status().bins_out;
    expect(rounds == 0b11111, || format!("not all are out: {rounds:b}"))?;
    let mut off_m = (0.0_f64, 0.0_f64);
    let mut watched_s = 0.0;
    let houses = HOMES_EAST_M.len() as u32;
    while resource::<TrafficWatch>(&session).houses_emptied < houses {
        expect(watched_s < ROUND_WITHIN_S, || {
            let watch = resource::<TrafficWatch>(&session);
            format!("the round is not done: {watch:?}")
        })?;
        session.run("the truck on its round", 0.5)?;
        watched_s += 0.5;
        if let Some((east_m, north_m)) = tipped_from(&session, start) {
            let across_m = (north_m - STREET_NORTH_M).abs() - BINS_OUT_M;
            // The one it takes is on the west of the middle between the two.
            let along_m = east_m + ow_built::BINS_APART_M * 0.5 + STREET_REACH_M - GAPS_M.0;
            let gap = (along_m / GAPS_M.1).round() * GAPS_M.1;
            off_m.0 = off_m.0.max(across_m.abs());
            off_m.1 = off_m.1.max((along_m - gap).abs());
        }
    }
    expect(off_m.0 < OFF_M.0 && off_m.1 < OFF_M.1, || {
        format!("the arm is beside the bin: {off_m:?} m")
    })?;
    let watch = resource::<TrafficWatch>(&session);
    let mut frames = session.frames;

    let (mut session, start) = begin(0.0, 0.0)?;
    session.run("cars being parked", 6.0)?;
    let other = resource::<TrafficWatch>(&session);
    frames += session.frames;
    expect(
        other.garbage_trucks + other.sweepers == 0 && session.status().bins_out == 0,
        || format!("it came on another day: {other:?}"),
    )?;

    let on_other_days = parked_on_the_street(&session, start);
    expect(on_other_days > 3, || {
        format!("only {on_other_days} cars are parked on other days")
    })?;

    let (mut session, start) = begin(0.0, 7.0)?;
    let mut waited_s = 0.0;
    while resource::<TrafficWatch>(&session).swept_m == 0.0 {
        expect(waited_s < SWEEPER_WITHIN_S, || "no sweeper came".to_owned())?;
        session.run("waiting for a sweeper", 0.5)?;
        waited_s += 0.5;
    }
    session.run("a sweeper on its round", SWEEPS_FOR_S)?;
    let left = parked_on_the_street(&session, start);
    expect(left == 0, || format!("{left} cars are in its way"))?;
    let sweeps = resource::<TrafficWatch>(&session);
    let swept_m = sweeps.swept_m;
    let most_m = (SWEEPS_FOR_S + 0.5) * SWEEPER_MOST_M_S;
    expect((SWEPT_FROM_M..most_m).contains(&swept_m), || {
        format!("it swept {swept_m:.1} m: {sweeps:?}")
    })?;
    frames += session.frames;
    Ok(CollectionReport {
        swept_m,
        houses: watch.houses_emptied,
        off_m,
        rounded: watch.rounded,
        frames,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_null::NullPhysics;

    #[test]
    fn a_garbage_truck_empties_the_bins_of_a_street() {
        let report = check_collection(|| Box::new(NullPhysics::new())).unwrap();
        assert!(report.houses >= 7, "{report:?}");
    }
}
