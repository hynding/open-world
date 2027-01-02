//! The headless check that large things outdoors are as solid as they look.
//!
//! A player runs at a tower of containers and ends up against its side, not in it. They climb
//! onto a table of stone and stand on top of it, and knock a piano over with a sledgehammer, which
//! bare hands do nothing to. A car driven at the tower stops before it.

use super::apart::stand_at;
use super::climb::goes_at_it;
use super::equipment::from_bag;
use super::sound::heard_in;
use super::strike::resource;
use super::traversal::walk_to;
use super::{Coast, Session, expect};
use crate::play::DamageWatch;
use ow_built::{FittingKind, OutdoorKind};
use ow_port_physics::PhysicsPort;
use ow_session::PlayerActivity::{Driving, OnFoot};
use ow_sound::NoiseKind;

/// What stands where, in metres east and north of the start. The first is on the way of the car.
const BEFORE_CAR_AT_M: (f64, f64) = (3.5, 70.0);
const TOWER_AT_M: (f64, f64) = (-9.0, 12.0);
const TABLE_AT_M: (f64, f64) = (-18.0, 12.0);
const PIANO_AT_M: (f64, f64) = (-27.0, 12.0);
/// How far before a thing a player stands, in metres from its side.
const BEFORE_M: f64 = 0.8;
/// How long somebody runs at the tower, and the car at the other one, in seconds.
const RUNS_S: f64 = 4.0;
const DRIVES_S: f64 = 30.0;
/// How long the piano takes to come down at most, in seconds.
const FALLS_S: f64 = 3.0;
/// How often the piano is struck at most.
const MOST_BLOWS: u32 = 6;

/// What the check of large things measured.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LargeThingsReport {
    /// How near the middle of the tower a player who ran at it came, in metres.
    pub came_m: f64,
    /// How high over the ground they stood on the table, in metres.
    pub stood_m: f64,
    /// How many blows with a sledgehammer the piano stood.
    pub blows: u32,
    /// How near the middle of the tower the car came, in metres.
    pub car_came_m: f64,
    /// How many frames the sessions took.
    pub frames: u32,
}

/// Half of the longer and of the shorter side of a thing, in metres.
fn half_m(kind: OutdoorKind) -> (f64, f64) {
    let (long, wide, _) = FittingKind::Outdoor(kind).size_m();
    (long.max(wide) * 0.5, long.min(wide) * 0.5)
}

/// How near a place the player comes in so many seconds, in metres.
fn nearest_m(session: &mut Session, to: (f64, f64), for_s: f64) -> Result<f64, String> {
    let mut nearest_m = f64::MAX;
    for _ in 0..(for_s * super::RATE_HZ) as u32 {
        if let Some(moment) = session.step()? {
            nearest_m = nearest_m.min((moment.east_m - to.0).hypot(moment.north_m - to.1));
        }
    }
    Ok(nearest_m)
}

/// Runs, climbs, strikes and drives at large things with the adapter `physics` makes, and reports
/// what came of it, or says what went wrong.
pub fn check_large_things(
    physics: impl Fn() -> Box<dyn PhysicsPort>,
) -> Result<LargeThingsReport, String> {
    let is_solid = physics().capabilities().collisions;
    let tower = half_m(OutdoorKind::TowerOfContainers);
    let start = || {
        let mut coast = Coast::new()?;
        coast.outdoors = vec![
            (OutdoorKind::TowerOfContainers, BEFORE_CAR_AT_M),
            (OutdoorKind::TowerOfContainers, TOWER_AT_M),
            (OutdoorKind::StonePingPong, TABLE_AT_M),
            (OutdoorKind::StreetPiano, PIANO_AT_M),
        ];
        let mut session = Session::start(physics(), coast, |config| {
            config.carries = vec![("sledgehammer".to_owned(), 1)];
            for (rule, value) in [
                ("economy.starter_gear", 0.0),
                ("traffic.density", 0.0),
                ("ecology.plants", 0.0),
                ("law.enabled", 0.0),
            ] {
                let _ = config.rules.set(rule, value);
            }
        })?;
        session.until("standing on the ground", 20.0, |m| m.activity == OnFoot)?;
        Ok::<Session, String>(session)
    };

    let mut session = start()?;
    let before = |(east_m, north_m): (f64, f64), half_m: f64| (east_m, north_m - half_m - BEFORE_M);
    let at = before(TOWER_AT_M, tower.0);
    walk_to(&mut session, "walking to the tower", at, 0.4, 60.0)?;
    session.set(|input| {
        input.heading_rad = 0.0;
        input.forward = 1.0;
    });
    // They may slide along its side and past it, for it does not stand square to them.
    let came_m = nearest_m(&mut session, TOWER_AT_M, RUNS_S)?;
    session.set(|input| input.forward = 0.0);
    expect(!is_solid || came_m > tower.1, || {
        format!("somebody is {came_m:.2} m from the middle of a tower of containers")
    })?;

    let mut stood_m = 0.0;
    if is_solid {
        let round = (TABLE_AT_M.0, TABLE_AT_M.1 - 5.0);
        walk_to(&mut session, "walking round the tower", round, 0.5, 60.0)?;
        // Which of its sides is before them is as it has been turned: against the nearer one.
        session.set(|input| {
            input.heading_rad = 0.0;
            input.forward = 0.3;
        });
        session.run("walking up to the table", 9.0)?;
        session.set(|input| input.forward = 0.0);
        let (_, _, rose_m) = goes_at_it(&mut session)?;
        let (_, _, high_m) = FittingKind::Outdoor(OutdoorKind::StonePingPong).size_m();
        expect(rose_m > 0.5 && rose_m < high_m + 0.3, || {
            format!("{rose_m:.2} m up a table of stone that is {high_m:.2} m high")
        })?;
        stood_m = rose_m;
    }

    let piano = half_m(OutdoorKind::StreetPiano);
    let round = (PIANO_AT_M.0, PIANO_AT_M.1 - 5.0);
    walk_to(&mut session, "walking to the piano", round, 0.5, 60.0)?;
    stand_at(
        &mut session,
        "standing before the piano",
        before(PIANO_AT_M, piano.0 - 0.3),
    )?;
    session.set(|input| input.heading_rad = 0.0);
    session.run("facing the piano", 0.2)?;
    let down = |session: &Session| resource::<DamageWatch>(session).felled_by_hand;
    for _ in 0..2 {
        session.set(|input| input.strike_presses += 1);
        session.run("striking the piano", 1.0)?;
    }
    expect(down(&session) == 0, || {
        "a piano went over at a blow by hand".to_owned()
    })?;
    let mut blows = 0;
    while down(&session) == 0 {
        expect(blows < MOST_BLOWS, || {
            format!("the piano stands after {blows} blows with a sledgehammer")
        })?;
        from_bag(&mut session, "Sledgehammer", false)?;
        blows += 1;
    }
    expect(blows > 1, || "one blow was enough for a piano".to_owned())?;
    if is_solid {
        // It comes down on the ground, and is heard as furniture that goes over.
        session.run("hearing it come down", FALLS_S)?;
        heard_in(&session, &[NoiseKind::GoesOver])?;
    }

    let mut driving = start()?;
    walk_to(&mut driving, "walking to the car", (3.5, 7.0), 2.6, 20.0)?;
    driving.set(|input| {
        input.forward = 0.0;
        input.use_presses += 1;
        input.heading_rad = 0.0;
    });
    driving.until("getting into the car", 1.5, |m| m.activity == Driving)?;
    driving.set(|input| input.forward = 1.0);
    let car_came_m = nearest_m(&mut driving, BEFORE_CAR_AT_M, DRIVES_S)?;
    expect(!is_solid || car_came_m > tower.1, || {
        format!("a car is {car_came_m:.2} m from the middle of a tower of containers")
    })?;
    Ok(LargeThingsReport {
        came_m,
        stood_m,
        blows,
        car_came_m,
        frames: session.frames + driving.frames,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_null::NullPhysics;

    #[test]
    fn a_sledgehammer_knocks_over_what_hands_do_not() {
        let report = check_large_things(|| Box::new(NullPhysics::new())).unwrap();
        assert!(report.blows > 1, "{report:?}");
    }
}
