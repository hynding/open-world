//! The headless check of escalators.
//!
//! A player steps on the foot of a raised station's stair and stands still. It carries
//! them up to the platform and leaves them there. When the power goes it stops, and
//! they can walk on up.

use super::traversal::walk_to;
use super::{Coast, RATE_HZ, STAIR_STEPS, Session, coast_height_m, expect};
use crate::play::Blackout;
use ow_built::ESCALATOR_STEP_M;
use ow_port_physics::PhysicsPort;
use ow_session::PlayerActivity::OnFoot;

/// How far north of the start the stair begins, in metres.
const STAIR_NORTH_M: f64 = 12.0;
/// How far up the stair the player walks before they stand still, in metres.
const ON_IT_M: f64 = 0.8;
/// The longest any part of it may take, in seconds.
const WITHIN_S: f64 = 40.0;
/// How long the speed of it is measured, in seconds.
const CARRIED_S: f64 = 5.0;
/// How far from a height someone may stand, in metres.
const HEIGHT_SLACK_M: f64 = 0.3;

/// What the check of escalators measured.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EscalatorReport {
    /// How fast someone who stands still is carried along over the ground, in metres
    /// per second.
    pub carried_m_s: f64,
    /// The most the player was lifted between two pictures, in metres.
    pub jolt_m: f64,
    /// How many frames the sessions took.
    pub frames: u32,
}

/// Walks a session's player on to the foot of the stair and has them stand still.
fn steps_on(session: &mut Session) -> Result<(), String> {
    session.until("standing on the ground", 20.0, |m| m.activity == OnFoot)?;
    let on = (0.0, STAIR_NORTH_M + ON_IT_M);
    walk_to(session, "stepping on", on, 0.3, WITHIN_S)?;
    session.set(|input| input.forward = 0.0);
    Ok(())
}

/// Rides an escalator on `physics` and reports how it went, or says what went wrong.
/// Without solid stairs nobody can stand on one, and nothing is looked at.
pub fn check_escalator(
    physics: impl Fn() -> Box<dyn PhysicsPort>,
) -> Result<EscalatorReport, String> {
    let mut report = EscalatorReport {
        carried_m_s: 0.0,
        jolt_m: 0.0,
        frames: 0,
    };
    if !physics().capabilities().collisions {
        return Ok(report);
    }
    let start = || -> Result<Session, String> {
        let mut coast = Coast::new()?;
        coast.stair_north_m = Some(STAIR_NORTH_M);
        Session::start(physics(), coast, |config| {
            for (rule, value) in [
                ("traffic.density", 0.0),
                ("traffic.parked_share", 0.0),
                ("ecology.plants", 0.0),
            ] {
                let _ = config.rules.set(rule, value);
            }
        })
    };
    let (deep_m, rise_m) = ESCALATOR_STEP_M;
    let platform_m = coast_height_m(STAIR_NORTH_M) + f64::from(STAIR_STEPS + 1) * rise_m;
    let top_m = STAIR_NORTH_M + f64::from(STAIR_STEPS) * deep_m;

    let mut session = start()?;
    steps_on(&mut session)?;
    let from = session.run("coming to a stand", 1.0)?;
    let before = session.frames;
    let to = session.run("being carried", CARRIED_S)?;
    report.carried_m_s = (to.north_m - from.north_m) * RATE_HZ / f64::from(session.frames - before);
    let mut last_m = f64::NAN;
    let mut jolt_m: f64 = 0.0;
    session.until("being carried up", WITHIN_S, |m| {
        let lifted_m = m.height_m - last_m;
        last_m = m.height_m;
        if m.north_m < top_m - deep_m {
            jolt_m = jolt_m.max(lifted_m.abs());
        }
        m.north_m > top_m
    })?;
    report.jolt_m = jolt_m;
    let up = session.run("standing on the platform", 2.0)?;
    let later = session.run("standing there still", 2.0)?;
    expect((up.height_m - platform_m).abs() < HEIGHT_SLACK_M, || {
        format!("not at {platform_m:.2} m on the platform: {up:?}")
    })?;
    expect((later.north_m - up.north_m).abs() < 0.1, || {
        format!("still carried on the platform: {up:?}, then {later:?}")
    })?;
    report.frames += session.frames;

    let mut session = start()?;
    steps_on(&mut session)?;
    session.run("being carried a little", 3.0)?;
    let server = session.simulation.server_mut().ok_or("no server half")?;
    server
        .world_mut()
        .insert_resource(Blackout { seconds: 60.0 });
    let halted = session.run("the power going", 1.0)?;
    let still = session.run("standing on it in the dark", 3.0)?;
    expect((still.north_m - halted.north_m).abs() < 0.05, || {
        format!("it goes without power: {halted:?}, then {still:?}")
    })?;
    session.set(|input| input.forward = 1.0);
    session.until("walking on up", WITHIN_S, |m| m.north_m > top_m + 1.0)?;
    report.frames += session.frames;
    Ok(report)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nothing_is_looked_at_on_the_null_engine() {
        let report = check_escalator(|| Box::new(ow_null::NullPhysics::new()));
        assert_eq!(report.map(|report| report.frames), Ok(0));
    }
}
