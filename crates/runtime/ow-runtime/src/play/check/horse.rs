//! The headless check of the horses at the stables.
//!
//! Two horses wait side by side in a made-up yard. The player mounts one, turns it where
//! it stands, and has it walk, trot and gallop. It stops by itself when it is no longer
//! asked to go on, and gets its rider off where they want to. Another gallops at a low
//! wall and at a guard rail, and jumps over both.

use super::fence::{FENCE_NORTH_M, panels_down};
use super::strike::resource;
use super::traversal::{drawn_as, walk_to};
use super::{Coast, HEDGE_BEYOND_M, SAPLINGS_EAST_M, Session, expect};
use crate::play::{HorseWatch, Stable};
use ow_built::BarrierKind;
use ow_port_physics::PhysicsPort;
use ow_session::{PlayerActivity, StandIn};
use ow_vehicles::HorseRules;

/// Where the yard is: metres east and north of the start.
const YARD_AT_M: (f64, f64) = (20.0, 20.0);
/// How many horses wait there.
const HORSES: u32 = 2;
/// How far before a wall the horse starts to run, and how far before it it takes off, in
/// metres.
const RUN_UP_M: f64 = 60.0;
const JUMPS_FROM_M: f64 = 6.0;

/// What the check of the horses measured.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HorseReport {
    /// How fast it walked, trotted and galloped, in metres per second.
    pub paces_m_s: [f64; 3],
    /// How long it took to stop from a gallop, in seconds.
    pub stops_s: f64,
    /// How high it jumped over a low wall, in metres.
    pub jumped_m: f64,
    /// How many frames the sessions took.
    pub frames: u32,
}

/// Gallops at a low wall and at a guard rail behind it on what `physics` makes, and has
/// the horse jump over both. Returns how high it went, in metres, and how many frames it
/// took.
fn jumps_two_walls(physics: Box<dyn PhysicsPort>) -> Result<(f64, u32), String> {
    use PlayerActivity::{OnFoot, Riding};
    let mut coast = Coast::new()?;
    coast.fence_north_m = Some(FENCE_NORTH_M);
    coast.barrier_kinds = (BarrierKind::RetainingWall, BarrierKind::GuardRail);
    let start = coast.place(SAPLINGS_EAST_M + 1.5, FENCE_NORTH_M - RUN_UP_M);
    let yard = coast.place(SAPLINGS_EAST_M, FENCE_NORTH_M - RUN_UP_M);
    let mut session = Session::start(physics, coast, |config| {
        config.start = start;
        config.stables = vec![Stable {
            name: "The yard".to_owned(),
            place: yard,
            heading_rad: 0.0,
            horses: 1,
        }];
        let _ = config.rules.set("traffic.density", 0.0);
    })?;
    session.until("standing on the ground", 20.0, |m| m.activity == OnFoot)?;
    session.run("the horse being put out", 1.5)?;
    session.set(|input| input.use_presses += 1);
    session.until("getting on", 3.0, |m| m.activity == Riding)?;
    session.set(|input| (input.forward, input.sprint) = (1.0, true));
    session.run("setting off", 1.5)?;
    let told = session.status().prompt;
    expect(told.contains("to jump"), || {
        format!("the rider is not told that it jumps: {told:?}")
    })?;
    let mut top_m = 0.0_f64;
    for wall_north_m in [FENCE_NORTH_M, FENCE_NORTH_M + HEDGE_BEYOND_M] {
        session.until("galloping at the wall", 20.0, |m| {
            m.north_m >= wall_north_m - JUMPS_FROM_M
        })?;
        session.set(|input| input.jump = true);
        session.run("taking off", 0.1)?;
        session.set(|input| input.jump = false);
        session.until("jumping over the wall", 3.0, |m| {
            top_m = top_m.max(m.clearance_m);
            m.north_m >= wall_north_m + JUMPS_FROM_M + 4.0
        })?;
    }
    let over = session.run("galloping on", 1.0)?;
    let told = session.status().prompt;
    expect(!told.contains("to jump"), || {
        "someone who has jumped is still told how".to_owned()
    })?;
    let down = panels_down(&session);
    expect(
        over.speed_m_s > 10.0 && over.clearance_m < 0.2 && down == 0,
        || format!("it did not get over the walls cleanly, {down} down: {over:?}"),
    )?;
    Ok((top_m, session.frames))
}

/// Rides a horse on what `physics` makes and reports how it went, or says what went
/// wrong.
pub fn check_horse(physics: impl Fn() -> Box<dyn PhysicsPort>) -> Result<HorseReport, String> {
    use PlayerActivity::{OnFoot, Riding};
    let coast = Coast::new()?;
    let yard = coast.place(YARD_AT_M.0, YARD_AT_M.1);
    let mut session = Session::start(physics(), coast, |config| {
        config.stables = vec![Stable {
            name: "The yard".to_owned(),
            place: yard,
            heading_rad: 0.0,
            horses: HORSES,
        }];
    })?;
    session.until("standing on the ground", 20.0, |m| m.activity == OnFoot)?;
    session.run("the horses being put out", 1.5)?;
    let watch: HorseWatch = resource(&session);
    expect(watch.places.len() == HORSES as usize, || {
        format!("not every horse waits in the yard: {watch:?}")
    })?;
    let nearest = session
        .around(&watch.places)
        .into_iter()
        .min_by(|a, b| a.0.hypot(a.1).total_cmp(&b.0.hypot(b.1)))
        .ok_or("no horse waits in the yard".to_owned())?;
    walk_to(&mut session, "walking to a horse", nearest, 1.2, 60.0)?;
    session.run("standing by it", 0.3)?;
    let offered = session.status().prompt;
    expect(offered.contains("mount the horse"), || {
        format!("the horse is not offered: {offered:?}")
    })?;
    session.set(|input| input.use_presses += 1);
    let mounted = session.until("getting on", 3.0, |m| m.activity == Riding)?;
    drawn_as(&mounted, StandIn::Horse)?;

    // Round to the east without a step, and off.
    let rules = HorseRules::default();
    session.set(|input| input.right = 1.0);
    let turns_s = std::f64::consts::FRAC_PI_2 / rules.turns_rad_s;
    let turned = session.run("turning where it stands", turns_s)?;
    expect(turned.speed_m_s < 0.1, || {
        format!("it did not turn where it stood: {turned:?}")
    })?;
    let mut paces_m_s = [0.0; 3];
    let asked = [
        ("walking", true, false, rules.walk_m_s),
        ("trotting", false, false, rules.trot_m_s),
        ("galloping", false, true, rules.gallop_m_s),
    ];
    for ((name, crouch, sprint, wanted_m_s), pace_m_s) in asked.into_iter().zip(&mut paces_m_s) {
        session.set(|input| {
            (input.right, input.forward) = (0.0, 1.0);
            (input.crouch, input.sprint) = (crouch, sprint);
        });
        let goes = session.run(name, 6.0)?;
        *pace_m_s = goes.speed_m_s;
        expect((goes.speed_m_s - wanted_m_s).abs() < 0.3, || {
            format!("{name}, it does not go {wanted_m_s} m/s: {goes:?}")
        })?;
        let goes_east = goes
            .course_rad
            .is_some_and(|course| (course - std::f64::consts::FRAC_PI_2).abs() < 0.15);
        expect(goes_east && goes.clearance_m.abs() < 0.3, || {
            format!("{name}, it does not go where it was turned: {goes:?}")
        })?;
    }
    session.set(|input| {
        (input.forward, input.sprint) = (0.0, false);
    });
    let before = session.frames;
    session.until("it stopping by itself", 20.0, |m| m.speed_m_s < 0.05)?;
    let stops_s = f64::from(session.frames - before) / super::RATE_HZ;
    session.set(|input| input.use_presses += 1);
    session.until("getting off", 3.0, |m| m.activity == OnFoot)?;
    session.run("standing there", 1.0)?;
    let watch: HorseWatch = resource(&session);
    expect(
        watch.mounted == 1 && watch.places.len() == HORSES as usize,
        || format!("the horses were counted wrongly: {watch:?}"),
    )?;
    let (jumped_m, jumping) = jumps_two_walls(physics())?;
    expect((jumped_m - rules.jumps_m).abs() < 0.3, || {
        format!("it jumped {jumped_m:.2} m high")
    })?;
    Ok(HorseReport {
        paces_m_s,
        stops_s,
        jumped_m,
        frames: session.frames + jumping,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_null::NullPhysics;

    #[test]
    fn a_horse_walks_trots_gallops_and_stops() {
        let report = check_horse(|| Box::new(NullPhysics::new())).unwrap();
        assert!((5.0..15.0).contains(&report.stops_s), "{report:?}");
    }
}
