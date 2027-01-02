//! A rider on a dirt bike holds its front wheel up along open ground, brakes onto the other,
//! turns right over in the air off a hump and lands on the wheels; then somebody leaps off a
//! high cliff and comes down under a parachute. All of it is measured, told and kept.

use super::strike::{heard, resource};
use super::traversal::walk_to;
use super::{Coast, RINGS, Session, coast_height_m, expect};
use crate::play::{StuntWatch, Yard, YardKind};
use ow_games::StuntKind;
use ow_port_physics::PhysicsPort;
use ow_session::PlayerActivity::{Falling, Freefall, OnFoot, Parachute, Riding, Wingsuit};
use ow_sound::NoiseKind;

/// Where the hump begins, how long and high it goes up, how far the far side of it lies below
/// its lip and how far that goes on, all in metres.
const HUMP_NORTH_M: f64 = 190.0;
const HUMP_LONG_M: f64 = 28.0;
const HUMP_HIGH_M: f64 = 8.0;
const HUMP_DROPS_M: f64 = 1.5;
const TABLE_M: f64 = 120.0;
/// Where the cliff is, in metres west of the start, and how high it stands, in metres.
const CLIFF_WEST_M: f64 = 120.0;
const CLIFF_HIGH_M: f64 = 110.0;
/// How far its foot is from its edge, in metres.
const CLIFF_STEEP_M: f64 = 5.0;
/// Where the dirt bikes wait, in metres east and north of the start.
const YARD_M: (f64, f64) = (-14.0, 20.0);
/// How far the bike goes on its back wheel, in metres.
const WHEELIE_M: f64 = 40.0;

/// What the check of stunts measured.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct StuntReport {
    /// How far the bike went on its back wheel, in metres.
    pub wheelie_m: f64,
    /// How far it went on its front wheel, in metres.
    pub stoppie_m: f64,
    /// How far it jumped, in metres, and how often it turned right over on the way.
    pub jump_m: f64,
    /// See `jump_m`.
    pub flips: f64,
    /// How deep the leap off the cliff was, in metres.
    pub leap_m: f64,
    /// How many frames both sessions took.
    pub frames: u32,
}

/// The height of the ground, in metres.
fn ground_m(east_m: f64, north_m: f64) -> f64 {
    let along_m = north_m - HUMP_NORTH_M;
    let hump = if along_m <= HUMP_LONG_M {
        (along_m / HUMP_LONG_M).max(0.0) * HUMP_HIGH_M
    } else {
        let past_m = along_m - HUMP_LONG_M;
        let back = HUMP_HIGH_M - (past_m / 5.0).min(1.0) * HUMP_DROPS_M;
        back * (1.0 - (past_m - TABLE_M) / TABLE_M).clamp(0.0, 1.0)
    };
    let cliff = ((-east_m - CLIFF_WEST_M) / CLIFF_STEEP_M).clamp(0.0, 1.0) * CLIFF_HIGH_M;
    coast_height_m(north_m) + hump + cliff
}

/// The best of a kind so far.
fn best(session: &Session, kind: StuntKind) -> Option<f64> {
    let watch: StuntWatch = resource(session);
    watch.bests.of(kind)
}

/// Rides the bike.
fn ride(physics: Box<dyn PhysicsPort>, report: &mut StuntReport) -> Result<(), String> {
    let coast = Coast::shaped(RINGS + 1, ground_m)?;
    let yard = Yard {
        name: "A yard".to_owned(),
        kind: YardKind::DirtBikes,
        place: coast.place(YARD_M.0, YARD_M.1),
        heading_rad: 0.0,
        count: 1,
    };
    let mut session = Session::start(physics, coast, |config| {
        config.yards = vec![yard];
        for (rule, value) in [("traffic.density", 0.0), ("ecology.plants", 0.0)] {
            let _ = config.rules.set(rule, value);
        }
    })?;
    session.until("standing on the ground", 20.0, |m| m.activity == OnFoot)?;
    session.run("the yard being filled", 1.5)?;
    let beside = (YARD_M.0 - 1.4, YARD_M.1);
    walk_to(&mut session, "going to the dirt bike", beside, 0.6, 60.0)?;
    session.set(|input| input.use_presses += 1);
    session.until("getting on", 3.0, |m| m.activity == Riding)?;

    // Up on the back wheel, along, and down again.
    session.set(|input| (input.forward, input.crouch) = (1.0, true));
    session.until("getting going", 10.0, |m| m.speed_m_s > 5.0)?;
    let told = session.status().prompt.clone();
    if !told.contains("lift the front wheel") {
        return Err(format!("nobody told the rider of the front wheel: {told}"));
    }
    let up = session.until("picking up speed", 10.0, |m| m.speed_m_s > 9.0)?;
    session.until("going on one wheel", 10.0, |m| {
        m.distance_m(&up) > WHEELIE_M
    })?;
    session.set(|input| input.crouch = false);
    session.run("coming down", 1.5)?;
    report.wheelie_m = best(&session, StuntKind::Wheelie).unwrap_or_default();
    let came_down = heard(&session, NoiseKind::SpringsLand);
    expect(came_down == 1, || {
        format!("the front wheel was heard to come down {came_down} times")
    })?;
    session.set(|input| (input.forward, input.sprint) = (-1.0, true));
    session.until("stopping on the front wheel", 10.0, |m| m.speed_m_s < 0.5)?;
    session.set(|input| (input.forward, input.sprint) = (0.0, false));
    session.run("sitting still", 1.0)?;
    report.stoppie_m = best(&session, StuntKind::Stoppie).unwrap_or_default();

    // Over the hump and right round.
    session.set(|input| input.forward = 1.0);
    session.until("going up the hump", 30.0, |m| {
        m.north_m > HUMP_NORTH_M + HUMP_LONG_M * 0.5
    })?;
    session.until("leaving the ground", 5.0, |m| m.above_m > 0.3)?;
    session.set(|input| input.crouch = true);
    let landed = session.until("coming down", 8.0, |m| m.above_m < 0.05)?;
    session.set(|input| input.crouch = false);
    session.run("riding on", 1.0)?;
    expect(session.status().activity == Riding, || {
        format!("the rider came off where they landed: {landed:?}, {report:?}")
    })?;
    expect(heard(&session, NoiseKind::SpringsLand) > 2, || {
        "the bike is not heard to land".to_owned()
    })?;
    report.jump_m = best(&session, StuntKind::Jump).unwrap_or_default();
    report.flips = best(&session, StuntKind::Flips).unwrap_or_default();
    report.frames += session.frames;
    Ok(())
}

/// Leaps off the cliff.
fn leap(physics: Box<dyn PhysicsPort>, report: &mut StuntReport) -> Result<(), String> {
    let coast = Coast::shaped(RINGS, ground_m)?;
    let top = coast.place(-CLIFF_WEST_M - CLIFF_STEEP_M - 15.0, 60.0);
    let mut session = Session::start(physics, coast, |config| {
        config.start = top;
        for (rule, value) in [("traffic.density", 0.0), ("ecology.plants", 0.0)] {
            let _ = config.rules.set(rule, value);
        }
    })?;
    session.until("standing on the cliff", 20.0, |m| m.activity == OnFoot)?;
    session.set(|input| {
        input.heading_rad = std::f32::consts::FRAC_PI_2;
        (input.forward, input.sprint) = (1.0, true);
    });
    session.until("running off the edge", 15.0, |m| {
        matches!(m.activity, Falling | Freefall)
    })?;
    session.until("falling", 5.0, |m| m.activity == Freefall)?;
    session.set(|input| {
        (input.forward, input.sprint) = (0.0, false);
        input.gear_presses += 1;
    });
    session.until("the wingsuit", 2.0, |m| m.activity == Wingsuit)?;
    session.set(|input| input.gear_presses += 1);
    session.until("the parachute", 2.0, |m| m.activity == Parachute)?;
    session.until("coming down under it", 120.0, |m| m.activity == OnFoot)?;
    session.run("standing there", 0.5)?;
    report.leap_m = best(&session, StuntKind::BaseJump).unwrap_or_default();
    let told = resource::<StuntWatch>(&session).told;
    expect(told.ends_with("Your best yet."), || {
        format!("the leap is not told of: {told:?}")
    })?;
    report.frames += session.frames;
    Ok(())
}

/// Does the stunts on `physics` and reports how large they were, or says what went wrong.
pub fn check_stunts(physics: impl Fn() -> Box<dyn PhysicsPort>) -> Result<StuntReport, String> {
    let mut report = StuntReport::default();
    ride(physics(), &mut report)?;
    leap(physics(), &mut report)?;
    expect(
        (WHEELIE_M * 0.8..WHEELIE_M * 2.0).contains(&report.wheelie_m)
            && (4.0..60.0).contains(&report.stoppie_m)
            && (15.0..70.0).contains(&report.jump_m)
            && report.flips == 1.0
            && (CLIFF_HIGH_M * 0.9..CLIFF_HIGH_M * 1.1).contains(&report.leap_m),
        || format!("a stunt is not as large as it should be: {report:?}"),
    )?;
    Ok(report)
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_null::NullPhysics;

    #[test]
    fn wheelies_flips_and_leaps_are_measured_and_kept() {
        let report = check_stunts(|| Box::new(NullPhysics::new())).unwrap();
        eprintln!("{report:?}");
    }
}
