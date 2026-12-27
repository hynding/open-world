//! The headless check of the deck of a boat.
//!
//! A player swims out to the moored boat, climbs out of the water onto its deck and stands
//! there while it lies on the swell. They take the helm, go out to sea, stop, and stand up
//! on the deck again, not in the water. They walk off the side and swim.

use super::traversal::walk_to;
use super::{Coast, Session, expect};
use ow_port_physics::PhysicsPort;
use ow_session::PlayerActivity::{Boating, OnFoot, Swimming};

/// Where the boat is, in metres east and north of the start.
const BOAT_AT_M: (f64, f64) = (0.0, -80.0);
/// How near its middle a swimmer comes before they climb, in metres.
const BESIDE_M: f64 = 4.2;
/// How far the deck is above the water at the least and at the most, in metres, with the
/// swell under it.
const DECK_UP_M: (f64, f64) = (0.1, 0.8);
/// How far somebody who stands still may be moved over the water by the swell, in metres.
const STAYS_WITHIN_M: f64 = 1.0;

/// What the check of a deck measured.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BoatDeckReport {
    /// How high above the sea the player stood on the deck, in metres. `None` on an adapter
    /// without collisions, where there is nothing to stand on.
    pub stood_m: Option<f64>,
    /// How far out the boat was taken, in metres.
    pub went_m: f64,
    /// How many frames the session took.
    pub frames: u32,
}

/// Has a player climb onto a boat and stand on it on the engine `physics` makes and reports
/// how it went, or says what went wrong.
pub fn check_boat_deck(
    physics: impl Fn() -> Box<dyn PhysicsPort>,
) -> Result<BoatDeckReport, String> {
    let physics = physics();
    let is_solid = physics.capabilities().collisions;
    let mut session = Session::start(physics, Coast::new()?, |_| {})?;
    session.until("standing on the ground", 20.0, |m| m.activity == OnFoot)?;
    walk_to(&mut session, "swimming out", BOAT_AT_M, BESIDE_M, 180.0)?;

    let mut stood_m = None;
    if is_solid {
        session.set(|input| {
            input.forward = 1.0;
            input.jump = true;
        });
        session.until("climbing onto the boat", 8.0, |m| {
            m.activity == OnFoot && m.height_m > DECK_UP_M.0
        })?;
        session.set(|input| {
            input.forward = 0.0;
            input.jump = false;
        });
        let up = session.run("coming to rest", 0.5)?;
        let stands = session.run("standing on the deck", 4.0)?;
        expect(
            stands.activity == OnFoot && stands.distance_m(&up) < STAYS_WITHIN_M,
            || format!("the deck does not carry who stands on it: {up:?} then {stands:?}"),
        )?;
        expect(
            (DECK_UP_M.0..DECK_UP_M.1).contains(&stands.height_m),
            || format!("the player does not stand on the deck: {stands:?}"),
        )?;
        stood_m = Some(stands.height_m);
    }

    session.set(|input| input.use_presses += 1);
    let from = session.until("taking the helm", 3.0, |m| m.activity == Boating)?;
    session.set(|input| input.forward = 1.0);
    let out = session.run("heading out to sea", 5.0)?;
    let went_m = out.distance_m(&from);
    expect(went_m > 15.0, || {
        format!("the boat did not go: {from:?} then {out:?}")
    })?;
    session.set(|input| input.forward = 0.0);
    session.until("drifting to a stop", 90.0, |m| m.speed_m_s < 2.0)?;
    session.set(|input| input.use_presses += 1);
    let left = if is_solid { OnFoot } else { Swimming };
    session.until("leaving the helm", 5.0, |m| m.activity == left)?;
    if is_solid {
        let stands = session.run("standing up from the helm", 1.0)?;
        expect(stands.activity == OnFoot, || {
            format!("the player did not stay on the deck: {stands:?}")
        })?;
        // Off the side, whichever way that is.
        session.set(|input| {
            input.heading_rad = std::f32::consts::FRAC_PI_2;
            input.forward = 1.0;
        });
        session.until("walking off the side", 5.0, |m| m.activity == Swimming)?;
    }
    Ok(BoatDeckReport {
        stood_m,
        went_m,
        frames: session.frames,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_null::NullPhysics;

    #[test]
    fn a_boat_is_taken_and_left_on_the_null_engine() {
        let report = check_boat_deck(|| Box::new(NullPhysics::new())).unwrap();
        assert!(report.stood_m.is_none(), "{report:?}");
    }
}
