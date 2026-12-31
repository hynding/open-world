//! The headless check of lifts.
//!
//! A player walks up to the street door of a tower, rides to its roof, stands there,
//! and rides down again. While the power is off the lift stands still. On an engine
//! where nothing of a building is solid the check ends at the top.

use super::sound::said;
use super::strike::resource;
use super::town::{choice_for, choose};
use super::{Coast, Moment, Session, TOWER_HALF_M, TOWER_HIGH_M, expect};
use crate::play::{Blackout, LiftWatch};
use ow_port_physics::PhysicsPort;
use ow_session::PlayerActivity;
use ow_sound::NoiseKind;

/// How far north of the start the middle of the tower is, in metres.
const TOWER_NORTH_M: f64 = 40.0;
/// The longest any part of it may take, in seconds.
const WITHIN_S: f64 = 30.0;

/// What the check of lifts measured.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LiftReport {
    /// How much higher the player stood on the roof, in metres.
    pub rose_m: f64,
    /// Whether the roof held them.
    pub stood: bool,
    /// How long the ride up took, in seconds.
    pub up_s: f64,
    /// How many frames the session took.
    pub frames: u32,
}

/// A session with a player before the street door of a tower, and how they stood there.
pub(super) fn at_the_tower(
    physics: Box<dyn PhysicsPort>,
    is_flats: bool,
    more: &[(&str, f64)],
) -> Result<(Session, Moment), String> {
    let mut coast = Coast::new()?;
    coast.tower_north_m = Some(TOWER_NORTH_M);
    coast.tower_is_flats = is_flats;
    let mut session = Session::start(physics, coast, |config| {
        for (rule, value) in [
            ("traffic.density", 0.0),
            ("traffic.parked_share", 0.0),
            ("ecology.plants", 0.0),
            ("lift.sticks_share", 0.0),
        ]
        .iter()
        .chain(more)
        {
            let _ = config.rules.set(rule, *value);
        }
    })?;
    session.until("standing on the ground", 20.0, |m| {
        m.activity == PlayerActivity::OnFoot
    })?;
    session.set(|input| input.forward = 1.0);
    let wall_m = TOWER_NORTH_M - TOWER_HALF_M;
    let below = session.until("walking to the tower", WITHIN_S, |m| {
        m.north_m > wall_m - 1.2
    })?;
    session.set(|input| input.forward = 0.0);
    session.run("standing before the door", 0.5)?;
    Ok((session, below))
}

/// Stands before a tower of flats, where the flat on the ground floor and the lift share
/// a front door, and takes the lift by its line in the list there.
///
/// Returns how much higher the player was let out, in metres, or says what went wrong.
pub fn check_lift_beside_a_flat(physics: impl Fn() -> Box<dyn PhysicsPort>) -> Result<f64, String> {
    let (mut session, below) = at_the_tower(physics(), true, &[])?;
    let prompt = session.status().prompt;
    expect(prompt.contains("door of these flats"), || {
        format!("no flat is offered beside the lift: {prompt:?}")
    })?;
    session.set(|input| input.use_presses += 1);
    session.run("reading the list", 0.5)?;
    let line = choice_for(&session.status(), "Take the lift to the roof")?;
    choose(&mut session, line)?;
    session.until("getting into the lift", 1.0, |m| {
        m.activity == PlayerActivity::OnLift
    })?;
    let up = session.until("riding up", WITHIN_S, |m| {
        m.activity != PlayerActivity::OnLift
    })?;
    Ok(up.height_m - below.height_m)
}

/// Rides a lift that gets stuck between floors, rings for help and is let out on the roof.
///
/// Returns how long it stood still after that, in seconds, or says what went wrong.
pub fn check_stuck_lift(physics: impl Fn() -> Box<dyn PhysicsPort>) -> Result<f64, String> {
    let (mut session, _) = at_the_tower(physics(), false, &[("lift.sticks_share", 1.0)])?;
    session.set(|input| input.use_presses += 1);
    session.run("riding up", 1.0)?;
    for _ in 0..40 {
        if session.status().prompt.contains("ring for help") {
            break;
        }
        session.run("riding up", 0.25)?;
    }
    let prompt = session.status().prompt;
    expect(prompt.contains("ring for help"), || {
        format!("the lift does not get stuck: {prompt:?}")
    })?;
    let before = session.run("standing still", 1.0)?;
    let after = session.run("standing still", 1.0)?;
    expect((before.height_m - after.height_m).abs() < 0.01, || {
        format!("a stuck lift goes on: {before:?} then {after:?}")
    })?;
    session.set(|input| input.use_presses += 1);
    let rang = session.frames;
    session.run("ringing", 0.5)?;
    let prompt = session.status().prompt;
    expect(prompt.contains("Help is at work"), || {
        format!("nobody hears the bell: {prompt:?}")
    })?;
    while session.status().prompt.contains("Help is at work") {
        session.run("waiting for help", 0.25)?;
    }
    let stood_s = f64::from(session.frames - rang) / super::RATE_HZ;
    session.until("riding the rest of the way", WITHIN_S, |m| {
        m.activity != PlayerActivity::OnLift
    })?;
    let watch: LiftWatch = resource(&session);
    expect(
        watch
            == LiftWatch {
                up: 1,
                down: 0,
                stuck: 1,
            },
        || format!("not one stuck ride up: {watch:?}"),
    )?;
    let heard = [NoiseKind::Clank, NoiseKind::LiftAlarm].map(|kind| said(&session, kind));
    expect(heard[0] == 1 && heard[1] >= 1, || {
        format!("a lift that got stuck was heard {heard:?} times")
    })?;
    Ok(stood_s)
}

/// Rides a lift on `physics` and reports how it went, or says what went wrong.
pub fn check_lift(physics: impl Fn() -> Box<dyn PhysicsPort>) -> Result<LiftReport, String> {
    let (mut session, below) = at_the_tower(physics(), false, &[])?;
    let prompt = session.status().prompt;
    expect(prompt.contains("lift to the roof"), || {
        format!("no lift is offered at {below:?}: {prompt:?}")
    })?;

    // Without power it stays where it is.
    let server = session.simulation.server_mut().ok_or("no server half")?;
    server
        .world_mut()
        .insert_resource(Blackout { seconds: 3.0 });
    session.run("the power going", 0.5)?;
    session.set(|input| input.use_presses += 1);
    let dark = session.run("pressing in the dark", 1.0)?;
    expect(dark.activity == PlayerActivity::OnFoot, || {
        format!("a lift goes without power: {dark:?}")
    })?;
    session.run("the power coming back", 3.0)?;

    session.set(|input| input.use_presses += 1);
    session.until("getting into the lift", 1.0, |m| {
        m.activity == PlayerActivity::OnLift
    })?;
    let set_off = session.frames;
    let up = session.until("riding up", WITHIN_S, |m| {
        m.activity != PlayerActivity::OnLift
    })?;
    let up_s = f64::from(session.frames - set_off) / super::RATE_HZ;
    let rose_m = up.height_m - below.height_m;
    expect((rose_m - f64::from(TOWER_HIGH_M)).abs() < 3.0, || {
        format!("{rose_m:.1} m up is not the roof: {up:?}")
    })?;
    let stands = session.run("standing on the roof", 1.0)?;
    if up.height_m - stands.height_m > 1.0 {
        return Ok(LiftReport {
            rose_m,
            stood: false,
            up_s,
            frames: session.frames,
        });
    }
    expect(stands.activity == PlayerActivity::OnFoot, || {
        format!("the player does not stand on the roof: {stands:?}")
    })?;

    session.set(|input| input.use_presses += 1);
    session.until("getting into the lift again", 1.0, |m| {
        m.activity == PlayerActivity::OnLift
    })?;
    // The power goes while it is on its way, and it brings them down all the same.
    session.run("setting off down", 1.0)?;
    let server = session.simulation.server_mut().ok_or("no server half")?;
    server
        .world_mut()
        .insert_resource(Blackout { seconds: 60.0 });
    let halted = session.run("the lift stopping", 2.0)?;
    let still = session.run("the lift standing still", 2.0)?;
    expect((halted.height_m - still.height_m).abs() < 0.05, || {
        format!("a lift goes on without power: {halted:?} then {still:?}")
    })?;
    session.until("being brought down", WITHIN_S + WITHIN_S, |m| {
        m.activity == PlayerActivity::OnFoot
    })?;
    let back = session.run("standing in the street", 1.0)?;
    expect((back.height_m - below.height_m).abs() < 1.5, || {
        format!("not back in the street: {back:?}")
    })?;
    let watch: LiftWatch = resource(&session);
    expect(
        watch
            == LiftWatch {
                up: 1,
                down: 1,
                stuck: 0,
            },
        || format!("one ride each way: {watch:?}"),
    )?;
    let heard = [
        NoiseKind::LiftBell,
        NoiseKind::LiftDoors,
        NoiseKind::LiftRuns,
    ]
    .map(|kind| said(&session, kind));
    expect(heard[0] == 2 && heard[1] == 4 && heard[2] > 8, || {
        format!("a lift that went up and down was heard {heard:?} times")
    })?;
    Ok(LiftReport {
        rose_m,
        stood: true,
        up_s,
        frames: session.frames,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_null::NullPhysics;

    #[test]
    fn whoever_rings_in_a_stuck_lift_is_helped() {
        let stood_s = check_stuck_lift(|| Box::new(NullPhysics::new())).unwrap();
        assert!((18.0..23.0).contains(&stood_s), "{stood_s}");
    }

    #[test]
    fn a_lift_behind_the_door_of_a_flat_is_a_line_there() {
        let rose_m = check_lift_beside_a_flat(|| Box::new(NullPhysics::new())).unwrap();
        assert!((rose_m - f64::from(TOWER_HIGH_M)).abs() < 3.0, "{rose_m}");
    }

    #[test]
    fn a_lift_takes_a_player_up_to_the_roof_on_the_null_engine() {
        let report = check_lift(|| Box::new(NullPhysics::new())).unwrap();
        assert!((5.0..15.0).contains(&report.up_s), "{report:?}");
    }
}
