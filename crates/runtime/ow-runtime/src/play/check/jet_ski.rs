//! The headless check of the jet ski.
//!
//! A player swims out to the jet ski moored beside the boat, opens the
//! throttle, finds that it turns by its jet and hardly without, lets it come
//! to rest and slips off.

use super::traversal::{drawn_as, walk_to};
use super::{Coast, Session, expect};
use ow_port_physics::PhysicsPort;
use ow_session::{PlayerActivity, StandIn};

/// Where the jet ski is moored in the made-up sea, in metres east and north
/// of the start.
const MOORED_AT_M: (f64, f64) = (14.0, -80.0);

/// What the check of the jet ski measured.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct JetSkiReport {
    /// How fast it went after six seconds, in metres per second.
    pub speed_m_s: f64,
    /// How far it turned in a second with the throttle open, and with it let
    /// go, in radians.
    pub turned_rad: (f64, f64),
}

/// Rides the jet ski on `physics` and reports what happened, or says what
/// went wrong.
pub fn check_jet_ski(physics: Box<dyn PhysicsPort>) -> Result<JetSkiReport, String> {
    use PlayerActivity::{JetSkiing, OnFoot, Swimming};
    let mut session = Session::start(physics, Coast::new()?, |_| {})?;
    session.until("standing on the ground", 20.0, |m| m.activity == OnFoot)?;
    let (east_m, north_m) = MOORED_AT_M;
    let beside = (east_m, north_m + 2.0);
    walk_to(
        &mut session,
        "swimming out to the jet ski",
        beside,
        1.5,
        240.0,
    )?;
    session.set(|input| input.use_presses += 1);
    let astride = session.until("getting on the jet ski", 3.0, |m| m.activity == JetSkiing)?;
    drawn_as(&astride, StandIn::JetSki)?;
    session.run("taking the bars", 0.2)?;
    expect(session.riders() == 1, || {
        format!("{} people are drawn at the bars", session.riders())
    })?;

    session.set(|input| input.forward = 1.0);
    let fast = session.run("opening the throttle", 6.0)?;
    expect(fast.speed_m_s > 15.0, || {
        format!("a jet ski should be fast by now: {fast:?}")
    })?;
    let mut turned = |what: &str, throttle: f32| -> Result<f64, String> {
        session.set(|input| (input.forward, input.right) = (throttle, 1.0));
        let before = session.facing_rad();
        session.run(what, 1.0)?;
        let turned = ow_math::wrap_angle(session.facing_rad() - before);
        session.set(|input| input.right = 0.0);
        session.run("going straight on", 0.5)?;
        Ok(turned)
    };
    let powered = turned("turning under power", 1.0)?;
    let coasting = turned("turning with the throttle let go", 0.0)?;
    expect(powered > 0.25 && coasting < powered * 0.65, || {
        format!("it should turn by its jet: {powered:.2} and {coasting:.2} rad")
    })?;
    session.until("coming to rest", 60.0, |m| m.speed_m_s < 1.5)?;
    session.set(|input| input.use_presses += 1);
    session.until("slipping off", 5.0, |m| m.activity == Swimming)?;
    Ok(JetSkiReport {
        speed_m_s: fast.speed_m_s,
        turned_rad: (powered, coasting),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_null::NullPhysics;

    #[test]
    fn a_jet_ski_turns_by_its_jet() {
        let report = check_jet_ski(Box::new(NullPhysics::new())).unwrap();
        assert!(report.speed_m_s > 15.0, "{report:?}");
    }
}
