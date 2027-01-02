//! The headless check of cold water and hot days.
//!
//! The player swims in a cold sea until they are too cold, which keeps their breath from
//! coming back, comes ashore on a very hot day and warms up, and overheats when they run.

use super::{Coast, RATE_HZ, Session, expect};
use ow_port_physics::PhysicsPort;
use ow_session::PlayerActivity::{OnFoot, Swimming};
use std::f32::consts::PI;

/// How far north of the start the player begins, in metres: in deep water.
const IN_THE_SEA_NORTH_M: f64 = -90.0;
/// The temperatures of the sea and of the air, in degrees Celsius.
const SEA_C: f64 = 12.0;
const AIR_C: f64 = 41.0;
/// How long the body takes in this check, in seconds, in water and in air.
const IN_WATER_S: f64 = 60.0;
const IN_AIR_S: f64 = 5.0;
/// The stamina the player is given, in seconds of sprinting.
const STAMINA_S: f64 = 40.0;
/// How long a rest is over which the breath won back is measured, in seconds.
const RESTS_S: f64 = 1.0;
/// How long each change may take, in seconds.
const WITHIN_S: f64 = 90.0;

/// What the check of heat and cold measured.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WarmthReport {
    /// How long the swimmer took to get cold, in seconds.
    pub cold_after_s: f64,
    /// The share of a runner's stamina a second's rest gives back to a swimmer who is
    /// cold.
    pub breath_when_cold: f64,
    /// The same for one who is not.
    pub breath_when_well: f64,
    /// How many frames the session took.
    pub frames: u32,
}

/// Tires the player for a moment on the way out to sea, lets them rest, and returns the share of their stamina
/// they won back.
fn rests(session: &mut Session, what: &str) -> Result<f64, String> {
    session.set(|input| {
        input.heading_rad = PI;
        (input.forward, input.sprint) = (1.0, true);
    });
    session.run(what, 6.0)?;
    session.set(|input| (input.forward, input.sprint) = (0.0, false));
    session.run(what, 0.2)?;
    let before = session.status().stamina;
    session.run(what, RESTS_S)?;
    Ok(f64::from(session.status().stamina - before))
}

/// Runs until `is_so` of how warm the player is told they are. Returns how long it took,
/// in seconds.
fn until(session: &mut Session, what: &str, is_so: impl Fn(f32) -> bool) -> Result<f64, String> {
    let start = session.frames;
    for _ in 0..(WITHIN_S * RATE_HZ) as u32 {
        session.step()?;
        if is_so(session.status().warmth) {
            return Ok(f64::from(session.frames - start) / RATE_HZ);
        }
    }
    Err(format!("{what} did not happen within {WITHIN_S} s"))
}

/// Has a player swim and run on `physics` and reports what heat and cold did to them, or
/// says what went wrong.
pub fn check_warmth(physics: impl Fn() -> Box<dyn PhysicsPort>) -> Result<WarmthReport, String> {
    let coast = Coast::new()?;
    let start = coast.place(0.0, IN_THE_SEA_NORTH_M);
    let mut session = Session::start(physics(), coast, |config| {
        config.start = start;
        for month in &mut config.climate.months {
            (month.high_c, month.low_c) = (AIR_C, AIR_C);
            (month.sea_c, month.rain_days, month.marine_layer) = (SEA_C, 0.0, 0.0);
        }
        for (rule, value) in [
            ("character.stamina_s", STAMINA_S),
            ("warmth.in_water_s", IN_WATER_S),
            ("warmth.in_air_s", IN_AIR_S),
            ("warmth.dries_in_s", IN_AIR_S),
        ] {
            let _ = config.rules.set(rule, value);
        }
    })?;
    session.until("afloat", 20.0, |m| m.activity == Swimming)?;
    let breath_when_well = rests(&mut session, "resting in the water")?;
    let cold_after_s = until(&mut session, "getting cold", |warmth| warmth <= -1.0)?;
    session.run("getting colder", IN_WATER_S)?;
    let breath_when_cold = rests(&mut session, "resting in cold water")?;
    expect(breath_when_cold < breath_when_well * 0.6, || {
        format!("the cold is no trouble: {breath_when_well:.3} then {breath_when_cold:.3}")
    })?;
    session.set(|input| (input.heading_rad, input.forward) = (0.0, 1.0));
    session.until("coming ashore", WITHIN_S, |m| m.activity == OnFoot)?;
    session.run("walking up the beach", 3.0)?;
    until(&mut session, "warming up", |warmth| warmth > 0.0)?;
    session.set(|input| input.sprint = true);
    until(&mut session, "overheating", |warmth| warmth >= 1.0)?;
    session.set(|input| (input.forward, input.sprint) = (0.0, false));
    until(&mut session, "cooling off", |warmth| warmth < 1.0)?;
    Ok(WarmthReport {
        cold_after_s,
        breath_when_cold,
        breath_when_well,
        frames: session.frames,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cold_water_and_hot_days_take_the_breath_away() {
        let report = check_warmth(|| Box::new(ow_null::NullPhysics::new())).unwrap();
        assert!(report.cold_after_s > 1.0, "{report:?}");
    }
}
