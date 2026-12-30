//! The headless check of picking oranges.
//!
//! In January the player walks up to an orange tree and picks as many as are in reach that
//! day, which are in their bag then. In August nothing is ripe and nobody is asked.

use super::strike::resource;
use super::traversal::walk_to;
use super::{Coast, Session, expect};
use crate::play::OrchardWatch;
use ow_port_physics::PhysicsPort;
use ow_session::PlayerActivity;
use ow_sky::WorldTime;

/// Where the tree stands, in metres east and north of the start.
const TREE_AT_M: (f64, f64) = (0.0, 14.0);
/// How far from its trunk the player stops, in metres.
const BESIDE_M: f64 = 1.6;
/// How many are in reach in a day.
const A_DAY: u32 = 3;
/// In UTC, when it is morning at the coast.
const MORNING_H: u32 = 18;

/// What the check of picking oranges measured.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct OrchardReport {
    /// What was picked.
    pub picked: OrchardWatch,
    /// How many frames the sessions took.
    pub frames: u32,
}

/// The player beside the tree in a month.
fn beside(physics: Box<dyn PhysicsPort>, month: u32) -> Result<Session, String> {
    let mut coast = Coast::new()?;
    coast.orange_tree_m = Some(TREE_AT_M);
    let mut session = Session::start(physics, coast, |config| {
        config.start_time = WorldTime::from_utc(2024, month, 10, MORNING_H, 0, 0.0);
        let _ = config.rules.set("refresh.oranges", f64::from(A_DAY));
        let _ = config.rules.set("ecology.plants", 0.0);
    })?;
    session.until("standing on the ground", 20.0, |m| {
        m.activity == PlayerActivity::OnFoot
    })?;
    let near = (TREE_AT_M.0, TREE_AT_M.1 - BESIDE_M);
    walk_to(&mut session, "walking to the tree", near, 0.5, 40.0)?;
    session.set(|input| (input.right, input.forward) = (0.0, 0.0));
    session.run("standing under the tree", 0.7)?;
    Ok(session)
}

/// Has the player pick oranges on `physics` and reports how it went, or says what went wrong.
pub fn check_orchard(physics: impl Fn() -> Box<dyn PhysicsPort>) -> Result<OrchardReport, String> {
    let session = beside(physics(), 8)?;
    let offered = session.status().prompt;
    expect(!offered.contains("orange"), || {
        format!("oranges are ripe in August: {offered}")
    })?;
    let mut frames = session.frames;
    drop(session);

    let mut session = beside(physics(), 1)?;
    let offered = session.status().prompt;
    expect(offered.contains("pick an orange"), || {
        format!("nobody may pick an orange in January: {offered:?}")
    })?;
    // One press more than there are oranges in reach.
    for _ in 0..=A_DAY {
        session.set(|input| input.use_presses += 1);
        session.run("picking an orange", 0.3)?;
    }
    let picked: OrchardWatch = resource(&session);
    expect(picked.picked == A_DAY, || {
        format!("{A_DAY} are in reach, and it was {picked:?}")
    })?;
    session.run("reading of it", 2.5)?;
    let offered = session.status().prompt;
    expect(!offered.contains("orange"), || {
        format!("a tree picked bare still offers some: {offered}")
    })?;
    frames += session.frames;
    Ok(OrchardReport { picked, frames })
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_null::NullPhysics;

    #[test]
    fn oranges_are_picked_in_winter_and_run_out() {
        let report = check_orchard(|| Box::new(NullPhysics::new())).unwrap();
        assert_eq!(report.picked.picked, A_DAY, "{report:?}");
    }
}
