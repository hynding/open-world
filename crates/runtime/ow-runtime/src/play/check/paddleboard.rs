//! The headless check of the paddleboard.
//!
//! A player swims out to the paddleboard moored near the boat, stands up on
//! it, paddles it at a walk, turns it on the spot, lets it glide and steps off
//! into the water.

use super::traversal::{drawn_as, walk_to};
use super::{Coast, Session, expect};
use ow_port_physics::PhysicsPort;
use ow_session::{PlayerActivity, StandIn};

/// Where the paddleboard is moored in the made-up sea, in metres east and
/// north of the start.
const MOORED_AT_M: (f64, f64) = (20.0, -80.0);

/// What the check of the paddleboard measured.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PaddleboardReport {
    /// How fast it went after eight seconds, in metres per second.
    pub speed_m_s: f64,
    /// How far it turned on the spot in two seconds, in radians.
    pub turned_rad: f64,
}

/// Paddles the paddleboard on `physics` and reports what happened, or says
/// what went wrong.
pub fn check_paddleboard(physics: Box<dyn PhysicsPort>) -> Result<PaddleboardReport, String> {
    use PlayerActivity::{OnFoot, Paddling, Swimming};
    let mut session = Session::start(physics, Coast::new()?, |_| {})?;
    session.until("standing on the ground", 20.0, |m| m.activity == OnFoot)?;
    let (east_m, north_m) = MOORED_AT_M;
    let beside = (east_m + 1.5, north_m + 1.0);
    walk_to(
        &mut session,
        "swimming out to the paddleboard",
        beside,
        1.2,
        240.0,
    )?;
    session.set(|input| input.use_presses += 1);
    let up = session.until("standing up on it", 3.0, |m| m.activity == Paddling)?;
    drawn_as(&up, StandIn::Paddleboard)?;

    session.set(|input| input.right = 1.0);
    let before = session.facing_rad();
    let still = session.run("turning on the spot", 2.0)?;
    let turned_rad = ow_math::wrap_angle(session.facing_rad() - before);
    expect(turned_rad > 0.8 && still.speed_m_s < 0.6, || {
        format!("it should turn where it lies: {turned_rad:.2} rad, {still:?}")
    })?;
    session.set(|input| (input.right, input.forward) = (0.0, 1.0));
    let under_way = session.run("paddling ahead", 8.0)?;
    expect((1.0..3.0).contains(&under_way.speed_m_s), || {
        format!("a paddleboard goes at a walk: {under_way:?}")
    })?;
    session.set(|input| input.forward = 0.0);
    session.until("coming to rest", 60.0, |m| m.speed_m_s < 0.8)?;
    session.set(|input| input.use_presses += 1);
    session.until("stepping off", 5.0, |m| m.activity == Swimming)?;
    Ok(PaddleboardReport {
        speed_m_s: under_way.speed_m_s,
        turned_rad,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_null::NullPhysics;

    #[test]
    fn a_paddleboard_is_paddled_and_turned_on_the_null_physics() {
        let report = check_paddleboard(Box::new(NullPhysics::new())).unwrap();
        assert!(report.speed_m_s > 1.0, "{report:?}");
    }
}
