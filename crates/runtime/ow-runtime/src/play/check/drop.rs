//! The headless check of a ride on a drop tower.
//!
//! A small drop tower stands where the made-up house was. A player walks up
//! to one side of it, sits down once the seats are there, is taken up and
//! dropped, and is let off where they got on.

use super::traversal::{drawn_as, walk_to};
use super::{Coast, HOUSE_EAST_M, HOUSE_NORTH_M, Session, coast_height_m, expect};
use crate::play::PlayConfig;
use crate::play::server::TrainWatch;
use crate::{Cleared, LandmarkModel, PlacedLandmark};
use ow_assembly::{DropLeg, DropShape, DropTower, Ride};
use ow_math::Vec3;
use ow_port_physics::PhysicsPort;
use ow_session::{PlayerActivity, StandIn};
use std::sync::Arc;

/// How high the seats go, in metres.
const TOP_M: f32 = 16.0;
/// How far out one gets on, and how far out and up the feet of the riders
/// are, in metres.
const DOOR_M: f32 = 2.0;
const SEAT_M: (f32, f32) = (1.2, 0.5);
/// A block larger than this is not the house, in square metres.
const HOUSE_MOST_M2: f64 = 200.0;
/// The longest a ride may take with the wait for it, in seconds.
const ROUND_S: f64 = 60.0;

/// What the check of a drop tower measured.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DropReport {
    /// How high the rider was taken, in metres.
    pub highest_m: f64,
    /// The fastest they fell, in metres per second.
    pub falls_m_s: f64,
    /// How far from where they got on they were let off, in metres.
    pub let_off_m: f64,
}

fn tower(coast: &Coast) -> Result<PlacedLandmark, String> {
    let leg = |to_m, gathers_m_s2, most_m_s, brakes_m_s2, waits_s| DropLeg {
        to_m,
        gathers_m_s2,
        most_m_s,
        brakes_m_s2,
        waits_s,
    };
    let tower = DropTower::new(DropShape {
        sides: 4,
        // The third of them is townspeople's.
        seats: vec![Vec3::new(0.0, SEAT_M.1, -SEAT_M.0); 3],
        door: Vec3::new(0.0, 0.0, -DOOR_M),
        legs: vec![
            leg(TOP_M, 1.0, 3.0, 1.0, 2.0),
            leg(2.0, 9.0, 20.0, 15.0, 0.5),
            leg(0.0, 0.5, 1.0, 0.5, 0.0),
        ],
        stands_s: 12.0,
        ..DropShape::default()
    })
    .map_err(|error| error.to_string())?;
    let mut foot = coast.place(HOUSE_EAST_M, HOUSE_NORTH_M);
    foot.height_m = coast_height_m(HOUSE_NORTH_M);
    Ok(PlacedLandmark {
        name: "Test Tower".to_owned(),
        foot,
        facing_rad: 0.0,
        model: Arc::new(LandmarkModel {
            rides: vec![Ride::Drop(tower)],
            ..LandmarkModel::default()
        }),
        cleared: vec![Cleared::at(foot, HOUSE_MOST_M2)],
    })
}

/// Rides a small drop tower on the adapters `physics` makes and reports how
/// it went, or says what went wrong.
pub fn check_drop_tower(physics: impl Fn() -> Box<dyn PhysicsPort>) -> Result<DropReport, String> {
    use PlayerActivity::{OnFoot, OnTrain};
    let coast = Coast::new()?;
    let placed = tower(&coast)?;
    let mut ride = Session::start(physics(), coast, |config: &mut PlayConfig| {
        config.landmarks = vec![placed];
    })?;
    ride.until("standing on the ground", 20.0, |m| m.activity == OnFoot)?;
    // Its back looks south.
    let beside = (HOUSE_EAST_M, HOUSE_NORTH_M - f64::from(DOOR_M));
    walk_to(&mut ride, "walking to the tower", beside, 0.4, 40.0)?;
    let mut waited_s = 0.0;
    while ride.status().prompt != "Press E to ride the drop tower" {
        let prompt = ride.status().prompt;
        expect(
            waited_s < ROUND_S && prompt.starts_with("The seats are down in"),
            || format!("nothing is offered beside the tower: {prompt:?}"),
        )?;
        ride.run("waiting for the seats", 0.5)?;
        waited_s += 0.5;
    }
    let from = ride.run("standing beside it", 0.1)?;
    ride.set(|input| input.use_presses += 1);
    ride.until("getting on", 1.0, |m| m.activity == OnTrain)?;
    let on = ride.run("sitting down", 0.1)?;
    drawn_as(&on, StandIn::Sitting)?;
    let foot_m = coast_height_m(HOUSE_NORTH_M);
    let (mut highest_m, mut falls_m_s): (f64, f64) = (0.0, 0.0);
    ride.until("going up", ROUND_S, |m| {
        m.height_m - foot_m > f64::from(TOP_M) - 1.0
    })?;
    ride.set(|input| input.use_presses += 1);
    ride.run("asking to get off at the top", 0.1)?;
    let told = ride.status();
    expect(
        told.activity == OnTrain && told.prompt.contains("when the seats are down"),
        || format!("asking to get off at the top: {told:?}"),
    )?;
    let mut was_m = f64::NAN;
    let off = ride.until("coming down", ROUND_S, |m| {
        if m.activity == OnTrain {
            highest_m = highest_m.max(m.height_m - foot_m);
            falls_m_s = falls_m_s.max((was_m - m.height_m) * super::RATE_HZ);
            was_m = m.height_m;
        }
        m.activity != OnTrain
    })?;
    let stands = ride.run("standing beside the tower", 1.0)?;
    let let_off_m = stands.distance_m(&from);
    expect(
        stands.activity == OnFoot && let_off_m < 2.0 && stands.clearance_m.abs() < 0.5,
        || format!("the ride from {from:?} ended at {stands:?}, after {off:?}"),
    )?;
    let server = ride.simulation.server();
    let seen = server.and_then(|server| server.world().resource::<TrainWatch>());
    expect(
        seen.is_some_and(|it| (it.got_on, it.got_off, it.aboard) == (1, 1, 0)),
        || format!("one ride is not what the tower says it gave: {seen:?}"),
    )?;
    expect(ride.status().health > 0.99, || "the ride hurt".to_owned())?;
    Ok(DropReport {
        highest_m,
        falls_m_s,
        let_off_m,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_null::NullPhysics;

    #[test]
    fn a_player_is_taken_up_and_dropped() {
        let report = check_drop_tower(|| Box::new(NullPhysics::new())).unwrap();
        assert!((16.0..17.0).contains(&report.highest_m), "{report:?}");
        assert!((11.0..17.0).contains(&report.falls_m_s), "{report:?}");
    }
}
