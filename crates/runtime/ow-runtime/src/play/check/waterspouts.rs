//! The headless check of waterspouts.
//!
//! A player sits on the paddleboard when one comes down a way off. They are told, the sea
//! draws the board toward it, and its middle throws them off and then up out of the sea. They
//! come down alive. Another goes toward the beach and comes apart on the land.

use super::strike::resource;
use super::traversal::walk_to;
use super::{Coast, Session, expect};
use crate::play::server::{RaiseSpout, SpoutWatch};
use ow_geo::Geodetic;
use ow_math::DVec3;
use ow_port_physics::PhysicsPort;
use ow_session::PlayerActivity::{OnFoot, Paddling};

/// Where the paddleboard is moored, and where the waterspout comes down, in metres east and
/// north of the start.
const BOARD_M: (f64, f64) = (20.0, -80.0);
const COMES_M: (f64, f64) = (24.0, -150.0);
/// The longest it may take to have whoever is on the board, and then to throw them up, in
/// seconds.
const DRAWS_S: f64 = 150.0;
const THROWS_S: f64 = 60.0;
/// Where the second comes down and how fast it goes to the beach, in metres per second.
const ASHORE_FROM_M: (f64, f64) = (-60.0, -260.0);
const ASHORE_M_S: f64 = 7.0;
/// The longest that may take, and how long one lasts on land, in seconds.
const LANDS_S: f64 = 60.0;
const GONE_S: f64 = 20.0;

/// What the check of waterspouts measured.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WaterspoutReport {
    /// How long it took to throw the player off the board, in seconds.
    pub threw_after_s: f64,
    /// How high it threw a swimmer over the sea, in metres.
    pub threw_up_m: f64,
    /// How many frames the session took.
    pub frames: u32,
}

fn raise(session: &mut Session, (east, north): (f64, f64), goes_m_s: (f64, f64)) {
    let at = session.frame.to_world(DVec3::new(east, 0.0, -north));
    let at = Geodetic::from_ecef(at);
    if let Some(server) = session.simulation.server_mut() {
        server
            .world_mut()
            .insert_resource(RaiseSpout { at, goes_m_s });
    }
}

/// Runs until something is so of the waterspouts of the session, and returns how long it took,
/// in seconds.
fn until(
    session: &mut Session,
    what: &str,
    within_s: f64,
    is_so: impl Fn(&Session) -> bool,
) -> Result<f64, String> {
    let mut after_s = 0.0;
    while !is_so(session) {
        expect(after_s < within_s, || {
            let watch: SpoutWatch = resource(session);
            let told = session.status();
            format!(
                "not within {within_s} s: {what}: {watch:?}, {:?}, {:?}",
                told.activity, told.prompt
            )
        })?;
        session.run(what, 0.1)?;
        after_s += 0.1;
    }
    Ok(after_s)
}

/// Has waterspouts go over a player on the sea and over the beach on `physics` and reports how
/// it went, or says what went wrong.
pub fn check_waterspouts(physics: Box<dyn PhysicsPort>) -> Result<WaterspoutReport, String> {
    let mut session = Session::start(physics, Coast::new()?, |config| {
        let _ = config.rules.set("ecology.plants", 0.0);
    })?;
    session.until("standing on the ground", 20.0, |m| m.activity == OnFoot)?;
    let beside = (BOARD_M.0 + 1.5, BOARD_M.1 + 1.0);
    walk_to(&mut session, "swimming to the board", beside, 1.2, 240.0)?;
    session.set(|input| input.use_presses += 1);
    let from = session.until("standing up on it", 3.0, |m| m.activity == Paddling)?;

    raise(&mut session, COMES_M, (0.0, 0.0));
    session.run("the waterspout being told of", 0.5)?;
    let told = session.status();
    expect(
        told.prompt.contains("waterspout") && told.spouts.len() == 1,
        || format!("nobody is warned of it: {:?}", told.prompt),
    )?;
    let threw_after_s = until(&mut session, "being thrown off the board", DRAWS_S, |s| {
        s.status().activity != Paddling
    })?;
    let at = session.run("in the sea", 0.1)?;
    let drawn_m = (at.east_m - from.east_m).hypot(at.north_m - from.north_m);
    expect(drawn_m > 20.0, || {
        format!("the board was drawn {drawn_m:.0} m and the rider was thrown at {at:?}")
    })?;
    until(&mut session, "being thrown out of the sea", THROWS_S, |s| {
        resource::<SpoutWatch>(s).threw > 0
    })?;
    let mut threw_up_m: f64 = 0.0;
    for _ in 0..120 {
        if let Some(now) = session.step()? {
            threw_up_m = threw_up_m.max(now.height_m);
        }
    }
    expect((1.5..25.0).contains(&threw_up_m), || {
        format!("a swimmer was thrown {threw_up_m:.1} m up")
    })?;
    let after = session.run("coming down again", 4.0)?;
    expect(after.health > 0.3, || {
        format!("the sea should catch whoever it throws: {after:?}")
    })?;

    raise(&mut session, ASHORE_FROM_M, (0.0, ASHORE_M_S));
    until(&mut session, "the second coming ashore", LANDS_S, |s| {
        resource::<SpoutWatch>(s).landed == 1
    })?;
    until(&mut session, "it coming apart on land", GONE_S, |s| {
        resource::<SpoutWatch>(s)
            .now
            .iter()
            .all(|one| one.number != 2)
    })?;
    Ok(WaterspoutReport {
        threw_after_s,
        threw_up_m,
        frames: session.frames,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_null::NullPhysics;

    #[test]
    fn a_waterspout_draws_throws_and_dies_on_land() {
        let report = check_waterspouts(Box::new(NullPhysics::new())).unwrap();
        assert!(report.threw_up_m > 1.5, "{report:?}");
    }
}
