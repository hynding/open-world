//! The headless check of sitting in a tree.
//!
//! A player takes hold of a tree whose limbs begin a few metres up, climbs to them, sits down on a
//! branch, climbs down again, and the next time jumps at it and off it. A helicopter some metres
//! off does not take the press that was meant for the tree.

use super::playground::goes_to;
use super::strike::resource;
use super::{Coast, Session, expect};
use crate::play::TreetopWatch;
use ow_port_physics::PhysicsPort;
use ow_session::{KeptCraft, PlayerActivity, RideKind, SaveGame, StandIn};
use ow_vehicles::Parts;

/// Where the tree stands, east and north of the start, in metres.
const TREE_AT_M: (f64, f64) = (0.0, 6.0);
/// Where a helicopter stands, in the same way: near enough to be got into from the tree.
const HELICOPTER_AT_M: (f64, f64) = (-5.6, 5.0);
/// How far before the trunk the player jumps, in metres.
const JUMPS_FROM_M: f64 = 0.8;

/// What the check of sitting in a tree measured.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TreetopReport {
    /// How high over the ground the player sat, in metres.
    pub sat_m: f64,
    /// How many frames the session took.
    pub frames: u32,
}

/// A saved game that begins at the start, with a helicopter that stands so far east and north of
/// it, in metres.
pub(super) fn with_helicopter(coast: &Coast, at_m: (f64, f64)) -> SaveGame {
    let (start, parked) = (coast.place(0.0, 0.0), coast.place(at_m.0, at_m.1));
    SaveGame {
        latitude_rad: start.latitude_rad,
        longitude_rad: start.longitude_rad,
        health: 1.0,
        crafts: vec![KeptCraft {
            kind: RideKind::Helicopter,
            latitude_rad: parked.latitude_rad,
            longitude_rad: parked.longitude_rad,
            height_m: None,
            heading_rad: 0.0,
            fuel: 1.0,
            health: 1.0,
            parts: Parts::default(),
        }],
        ..SaveGame::default()
    }
}

/// Has a player climb a tree on `physics` and reports how it went, or says what went wrong.
pub fn check_treetops(physics: Box<dyn PhysicsPort>) -> Result<TreetopReport, String> {
    let mut coast = Coast::new()?;
    coast.spreading_tree_m = Some(TREE_AT_M);
    let save = with_helicopter(&coast, HELICOPTER_AT_M);
    let mut session = Session::start(physics, coast, |config| {
        config.load = Some(save);
        let _ = config.rules.set("ecology.plants", 0.0);
    })?;
    let stood = session.until("standing on the ground", 20.0, |m| {
        m.activity == PlayerActivity::OnFoot
    })?;
    climbs_up(&mut session, true)?;
    sits_down(&mut session)?;
    let sits = session.run("sitting", 1.0)?;
    let sat_m = sits.height_m - stood.height_m;
    expect(
        sits.activity == PlayerActivity::InTree
            && sits.figure == Some(StandIn::Sitting)
            && (2.0..7.0).contains(&sat_m),
        || format!("not on a branch: {sits:?}"),
    )?;
    // Down again by the trunk.
    session.set(|input| input.use_presses += 1);
    let holds = session.run("taking hold of the trunk", 0.3)?;
    expect(holds.figure == Some(StandIn::OnLadder), || {
        format!("not on the trunk again: {holds:?}")
    })?;
    session.set(|input| (input.heading_rad, input.forward) = (0.0, -1.0));
    let down = session.until("climbing down", 30.0, |m| {
        m.activity == PlayerActivity::OnFoot
    })?;
    session.set(|input| input.forward = 0.0);
    expect(down.health > 0.99, || format!("hurt by climbing: {down:?}"))?;
    // And up once more, to jump.
    climbs_up(&mut session, false)?;
    sits_down(&mut session)?;
    session.set(|input| input.jump = true);
    session.until("jumping off", 1.0, |m| {
        m.activity == PlayerActivity::Falling
    })?;
    session.set(|input| input.jump = false);
    session.until("landing", 5.0, |m| {
        matches!(m.activity, PlayerActivity::OnFoot | PlayerActivity::Down)
    })?;
    let watch: TreetopWatch = resource(&session);
    expect(watch.sat_down == 2 && watch.up == 0, || {
        format!("after a jump: {watch:?}")
    })?;
    Ok(TreetopReport {
        sat_m,
        frames: session.frames,
    })
}

/// Goes to the trunk from where they stand, takes hold of it by the use control or by a jump, and
/// climbs until a branch is offered.
fn climbs_up(session: &mut Session, by_use: bool) -> Result<(), String> {
    let before = (TREE_AT_M.0, TREE_AT_M.1 - JUMPS_FROM_M);
    goes_to(session, "walking to the tree", before)?;
    session.run("standing before it", 0.6)?;
    let hint = session.status().prompt;
    expect(
        hint == "Press E to climb the tree, then hold forward",
        || format!("before a tree: {hint:?}"),
    )?;
    session.set(|input| {
        (input.heading_rad, input.forward) = (0.0, if by_use { 0.0 } else { 1.0 });
        input.jump = !by_use;
        input.use_presses += u32::from(by_use);
    });
    session.until("taking hold of the trunk", 3.0, |m| {
        m.figure == Some(StandIn::OnLadder)
    })?;
    session.set(|input| (input.forward, input.jump) = (1.0, false));
    for _ in 0..30 {
        session.run("climbing", 0.5)?;
        if session.status().prompt == "Press E to sit on a branch" {
            return Ok(());
        }
    }
    let last = session.run("climbing", 0.1)?;
    Err(format!("no branch was offered: {last:?}"))
}

fn sits_down(session: &mut Session) -> Result<(), String> {
    session.set(|input| {
        input.forward = 0.0;
        input.use_presses += 1;
    });
    session.until("sitting down on a branch", 1.0, |m| {
        m.activity == PlayerActivity::InTree
    })?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_player_sits_in_a_tree_and_comes_down_both_ways() {
        let report = check_treetops(Box::new(ow_null::NullPhysics::new())).unwrap();
        assert!(report.sat_m > 2.0, "{report:?}");
    }
}
