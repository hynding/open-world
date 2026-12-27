//! The headless check of a rip current.
//!
//! A swimmer off the made-up beach lies still in a rip current: they are told, and are
//! carried out to sea until it ends past the breakers. With the currents switched off they
//! stay where they are.

use super::{Coast, Session, expect};
use ow_port_physics::PhysicsPort;
use ow_session::PlayerActivity::Swimming;

/// Where the swimmer starts, in metres north of the start: in water some 2 m deep.
const SWIMS_AT_NORTH_M: f64 = -80.0;
/// How long they lie still, in seconds.
const DRIFTS_S: f64 = 25.0;
/// How wide the rip is made, in metres, so that the swimmer is in it wherever the beach has
/// one.
const WIDE_M: f64 = 4_000.0;
/// How high the waves are, trough to crest, in metres.
const WAVES_M: f64 = 1.2;

/// What the check of a rip current measured.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RipReport {
    /// How far the current carried the swimmer out, in metres.
    pub carried_out_m: f64,
    /// How far the swimmer moved without it, in metres.
    pub without_m: f64,
    /// How many frames the sessions took.
    pub frames: u32,
}

/// Lies still in the water. Returns how far south that took the swimmer, in metres,
/// whether they were told of a rip, and how many frames it took.
fn lies_still(physics: Box<dyn PhysicsPort>, has_rips: bool) -> Result<(f64, bool, u32), String> {
    let coast = Coast::new()?;
    let start = coast.place(0.0, SWIMS_AT_NORTH_M);
    let mut session = Session::start(physics, coast, |config| {
        config.start = start;
        for (rule, value) in [
            ("rip.enabled", if has_rips { 1.0 } else { 0.0 }),
            ("rip.share", 1.0),
            ("rip.wide_m", WIDE_M),
            ("sea.waves", 1.0),
            ("sea.swell_m", WAVES_M),
            ("weather.wind_scale", 0.0),
        ] {
            let _ = config.rules.set(rule, value);
        }
    })?;
    let afloat = session.until("afloat", 20.0, |m| m.activity == Swimming)?;
    session.run("lying still", 1.0)?;
    let is_told = session.status().prompt.starts_with("A rip current");
    let after = session.run("drifting", DRIFTS_S)?;
    Ok((afloat.north_m - after.north_m, is_told, session.frames))
}

/// Has a swimmer lie still in a rip current on `physics` and reports how it went, or says
/// what went wrong.
pub fn check_rip(physics: impl Fn() -> Box<dyn PhysicsPort>) -> Result<RipReport, String> {
    let (without_m, told_without, frames) = lies_still(physics(), false)?;
    let (carried_out_m, is_told, more) = lies_still(physics(), true)?;
    expect(is_told && !told_without, || {
        format!("told of a rip: {is_told}, and without one: {told_without}; {carried_out_m:.1} m")
    })?;
    expect(carried_out_m > 4.0 && without_m.abs() < 1.0, || {
        format!("carried {carried_out_m:.1} m out, and {without_m:.1} m without a rip")
    })?;
    Ok(RipReport {
        carried_out_m,
        without_m,
        frames: frames + more,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_rip_current_carries_a_swimmer_out() {
        check_rip(|| Box::new(ow_null::NullPhysics::new())).unwrap();
    }
}
