//! The headless check that landmarks stand in place of what the map has.
//!
//! A small tower stands in the middle of where the made-up house was. The
//! house is gone, so a player walks through where its wall used to be, and
//! the tower is solid, so they are stopped at its foot.

use super::traversal::walk_to;
use super::{
    Coast, HOUSE_EAST_M, HOUSE_HALF_DEPTH_M, HOUSE_NORTH_M, Session, coast_height_m, expect,
};
use crate::{Cleared, LandmarkModel, PlacedLandmark};
use ow_assembly::{Assembly, Connection, Part, Piece};
use ow_math::Vec3;
use ow_port_physics::PhysicsPort;
use ow_session::PlayerActivity;
use std::sync::Arc;

/// How wide and high the tower is, in metres.
const TOWER_WIDE_M: f32 = 3.0;
const TOWER_HIGH_M: f32 = 8.0;
/// A block larger than this is not the house, in square metres.
const HOUSE_MOST_M2: f64 = 200.0;
/// How near the tower's wall the middle of whoever is stopped by it may
/// be, in metres.
const HELD_OFF_M: std::ops::Range<f64> = 0.1..1.0;

/// What the check of landmarks measured.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LandmarkReport {
    /// How far the player walked past where the house's wall had been, in
    /// metres.
    pub through_m: f64,
    /// How far from the tower's wall they were stopped, in metres; nothing
    /// on an adapter without solid walls.
    pub held_off_m: Option<f64>,
}

fn tower(coast: &Coast) -> PlacedLandmark {
    let mut foot = coast.place(HOUSE_EAST_M, HOUSE_NORTH_M);
    foot.height_m = coast_height_m(HOUSE_NORTH_M);
    let size = Vec3::new(TOWER_WIDE_M, TOWER_HIGH_M, TOWER_WIDE_M);
    PlacedLandmark {
        name: "Test Tower".to_owned(),
        foot,
        facing_rad: 0.0,
        model: Arc::new(LandmarkModel {
            // One part on nothing cannot be out of order.
            assembly: Assembly::new(vec![Part {
                name: "tower".to_owned(),
                on: None,
                at: Vec3::ZERO,
                connection: Connection::Fixed,
                pieces: vec![Piece::block(Vec3::ZERO, size, [0.8, 0.8, 0.8, 1.0])],
            }])
            .unwrap_or_default(),
            rides: Vec::new(),
            rooms: Vec::new(),
            flags: Vec::new(),
        }),
        cleared: vec![Cleared::at(foot, HOUSE_MOST_M2)],
    }
}

/// Walks at a landmark on the adapters `physics` makes and reports where
/// the player was stopped, or says what went wrong.
pub fn check_landmark(
    physics: impl Fn() -> Box<dyn PhysicsPort>,
) -> Result<LandmarkReport, String> {
    let adapter = physics();
    let can = adapter.capabilities();
    let solid = can.shape_casts && can.triangle_meshes;
    let coast = Coast::new()?;
    let tower = tower(&coast);
    let mut session = Session::start(adapter, coast, |config| config.landmarks = vec![tower])?;
    session.until("standing on the ground", 20.0, |m| {
        m.activity == PlayerActivity::OnFoot
    })?;
    walk_to(
        &mut session,
        "walking round to it",
        (HOUSE_EAST_M, HOUSE_NORTH_M - 12.0),
        0.6,
        60.0,
    )?;
    session.set(|input| {
        input.heading_rad = 0.0;
        input.forward = 1.0;
    });
    let wall_m = HOUSE_NORTH_M - f64::from(TOWER_WIDE_M) * 0.5;
    let stopped = session.run("walking at the tower", 8.0)?;
    let through_m = stopped.north_m - (HOUSE_NORTH_M - HOUSE_HALF_DEPTH_M);
    expect(through_m > 1.0, || {
        format!("the house is still there: stopped {through_m:.2} m past its wall")
    })?;
    let off_m = wall_m - stopped.north_m;
    expect(!solid || HELD_OFF_M.contains(&off_m), || {
        format!("the tower did not hold the player: {off_m:.2} m from its wall")
    })?;
    Ok(LandmarkReport {
        through_m,
        held_off_m: solid.then_some(off_m),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_null::NullPhysics;

    #[test]
    fn a_landmark_stands_in_place_of_the_block() {
        let report = check_landmark(|| Box::new(NullPhysics::new())).unwrap();
        assert!(report.through_m > 1.0);
        assert_eq!(report.held_off_m, None, "the null adapter has no walls");
    }
}
