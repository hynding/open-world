//! A player takes a boat off its berth, leaves it out at sea, and it is back when they have
//! gone.

use super::traversal::walk_to;
use super::{Coast, Session, expect, lock};
use ow_built::{PavedKind, is_a_boat};
use ow_port_physics::PhysicsPort;
use ow_session::PlayerActivity;

/// The dock: where its middle is in metres east and north of the start, and how wide and how
/// long it is, in metres.
const DOCK_M: ((f64, f64), (f64, f64)) = ((14.0, -75.0), (3.0, 60.0));
/// The berths beside it: how far east and how far north of the start the middle of each is,
/// and how long and wide it is, in metres. Which boat is kept on each follows from its place,
/// and an open one is among them.
const BERTHS_EAST_M: f64 = 7.9;
const BERTHS_NORTH_M: [f64; 4] = [-84.0, -88.0, -92.0, -96.0];
const BERTH_M: (f64, f64) = (8.5, 2.8);
/// How far a boat and a berth must be from the player for the boat to go back, in metres.
const RETURNS_M: f64 = 25.0;

/// What the check of the berths measured.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BerthReport {
    /// How far the boat went in 5 s, in metres.
    pub went_m: f64,
    /// How many frames the session took.
    pub frames: u32,
}

/// How many boats the player was told are gone from their berths.
fn gone(session: &Session) -> usize {
    let shared = lock(&session.shared);
    let things = shared.damage.tiles().flat_map(|(_, damage)| damage.iter());
    let gone = things.filter(|(key, condition)| is_a_boat(key.index) && condition.is_destroyed());
    gone.count()
}

/// Takes a boat off a berth on `physics` and leaves it, and reports how it went, or says what
/// went wrong.
pub fn check_berth(physics: Box<dyn PhysicsPort>) -> Result<BerthReport, String> {
    let mut coast = Coast::new()?;
    coast.grounds.push((PavedKind::Dock, DOCK_M.0, DOCK_M.1));
    for north_m in BERTHS_NORTH_M {
        let at = (BERTHS_EAST_M, north_m);
        coast.grounds.push((PavedKind::Berth, at, BERTH_M));
    }
    let mut session = Session::start(physics, coast, |config| {
        let _ = config.rules.set("boat.returns_m", RETURNS_M);
    })?;
    session.until("standing on the ground", 20.0, |m| {
        m.activity == PlayerActivity::OnFoot
    })?;
    let ((dock_m, _), _) = DOCK_M;
    walk_to(&mut session, "to the dock", (dock_m, -41.0), 0.6, 40.0)?;
    let mut offered = false;
    for north_m in BERTHS_NORTH_M {
        let beside = (dock_m - 0.8, north_m);
        walk_to(&mut session, "along the dock", beside, 0.6, 60.0)?;
        session.set(|input| input.forward = 0.0);
        session.run("looking at a boat", 0.5)?;
        offered = session.status().prompt == "Press E to take the boat";
        if offered {
            break;
        }
    }
    expect(offered && gone(&session) == 0, || {
        format!("no boat is offered: {:?}", session.status().prompt)
    })?;
    session.set(|input| input.use_presses += 1);
    let from = session.until("taking the helm", 3.0, |m| {
        m.activity == PlayerActivity::Boating
    })?;
    session.run("the berth being empty", 1.0)?;
    expect(gone(&session) == 1, || {
        "the player was not told that the berth is empty".to_owned()
    })?;
    // Its bow is at the dock.
    session.set(|input| input.forward = -1.0);
    let out = session.run("backing out", 5.0)?;
    let went_m = out.distance_m(&from);
    expect(went_m > 15.0, || {
        format!("the boat did not leave its berth: {from:?} then {out:?}")
    })?;
    session.run("going on", 4.0)?;
    session.set(|input| input.forward = 0.0);
    session.until("drifting to a stop", 90.0, |m| m.speed_m_s < 2.0)?;
    session.set(|input| input.use_presses += 1);
    session.until("leaving the helm", 5.0, |m| {
        m.activity != PlayerActivity::Boating
    })?;
    session.run("beside the boat", 2.0)?;
    expect(gone(&session) == 1, || {
        "the boat went back with its player beside it".to_owned()
    })?;
    session.set(|input| {
        input.heading_rad = -std::f32::consts::FRAC_PI_2;
        input.forward = 1.0;
    });
    let mut waited_s = 0.0;
    while gone(&session) > 0 {
        session.run("swimming away", 1.0)?;
        waited_s += 1.0;
        expect(waited_s < 90.0, || {
            "the boat did not go back to its berth".to_owned()
        })?;
    }
    Ok(BerthReport {
        went_m,
        frames: session.frames,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_null::NullPhysics;

    #[test]
    fn a_boat_is_taken_off_its_berth_and_goes_back() {
        let report = check_berth(Box::new(NullPhysics::new())).unwrap();
        assert!(report.went_m > 15.0, "{report:?}");
    }
}
