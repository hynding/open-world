//! The headless check of a ride on a roller coaster.
//!
//! A small coaster stands where the made-up house was. A player walks up
//! to its train, gets on while it stands there, is carried up the lift and
//! down the drop, asks on the way to get off and is let off when the train
//! is back. When the power goes during a ride the train still comes in, and
//! nobody gets on until the power is back. With the rules for trains off
//! there is nothing to ride.

use super::traversal::{drawn_as, walk_to};
use super::{Coast, HOUSE_EAST_M, HOUSE_NORTH_M, Session, coast_height_m, expect};
use crate::play::server::TrainWatch;
use crate::play::{Blackout, PlayConfig};
use crate::{Cleared, LandmarkModel, PlacedLandmark};
use ow_assembly::{Assembly, Ride, Track, TrackShape, Train};
use ow_math::Vec3;
use ow_port_physics::PhysicsPort;
use ow_session::{PlayerActivity, StandIn};
use std::sync::Arc;

/// How far beside the rails the player gets on, in metres.
const DOOR_M: f32 = 1.5;
/// How high the rails are in the station, and at the top of the hill, over
/// the foot of the coaster, in metres.
const STATION_M: f32 = 0.3;
const TOP_M: f32 = 12.0;
/// How high the feet of a rider are over the rails, in metres.
const FLOOR_M: f32 = 0.3;
/// A block larger than this is not the house, in square metres.
const HOUSE_MOST_M2: f64 = 200.0;
/// The longest a round may take with the wait for it, in seconds.
const ROUND_S: f64 = 90.0;

/// What the check of a coaster ride measured.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TrainReport {
    /// How high the rider was carried over the foot of the coaster, in
    /// metres.
    pub highest_m: f64,
    /// The fastest they went, in metres per second.
    pub speed_m_s: f64,
    /// How far from where they got on they were let off, in metres.
    pub let_off_m: f64,
    /// How many frames the first session took.
    pub frames: u32,
}

fn coaster(coast: &Coast) -> Result<PlacedLandmark, String> {
    let track = Track::new(&TrackShape {
        through: vec![
            Vec3::new(0.0, STATION_M, 0.0),
            Vec3::new(10.0, STATION_M, 0.0),
            Vec3::new(30.0, TOP_M, 0.0),
            Vec3::new(38.0, TOP_M - 1.0, -8.0),
            Vec3::new(30.0, 6.0, -16.0),
            Vec3::new(5.0, 2.0, -16.0),
            Vec3::new(-20.0, 3.0, -16.0),
            Vec3::new(-28.0, 2.0, -8.0),
            Vec3::new(-20.0, STATION_M, 0.0),
        ],
        lift: (1, 2),
        lift_speed_m_s: 2.0,
        drag: 0.02,
        brake_m_s2: 4.0,
        stands_s: 15.0,
        bank_most_rad: 0.8,
    })
    .map_err(|error| error.to_string())?;
    let mut foot = coast.place(HOUSE_EAST_M, HOUSE_NORTH_M);
    foot.height_m = coast_height_m(HOUSE_NORTH_M);
    Ok(PlacedLandmark {
        name: "Test Coaster".to_owned(),
        foot,
        facing_rad: 0.0,
        model: Arc::new(LandmarkModel {
            assembly: Assembly::default(),
            rides: vec![Ride::Train(Train {
                track,
                cars: vec![Vec::new(); 3],
                spacing_m: 2.5,
                seats: vec![Vec3::Y * FLOOR_M],
                door: Vec3::new(DOOR_M, -STATION_M, 0.0),
                way: Vec::new(),
            })],
            rooms: Vec::new(),
            flags: Vec::new(),
            made_of: None,
            ..LandmarkModel::default()
        }),
        cleared: vec![Cleared::at(foot, HOUSE_MOST_M2)],
    })
}

fn watch(session: &Session) -> TrainWatch {
    session
        .simulation
        .server()
        .and_then(|server| server.world().resource::<TrainWatch>())
        .copied()
        .unwrap_or_default()
}

/// Walks up to the train and gets on once it is in.
fn board(session: &mut Session) -> Result<(), String> {
    session.until("standing on the ground", 20.0, |m| {
        m.activity == PlayerActivity::OnFoot
    })?;
    let beside = (HOUSE_EAST_M, HOUSE_NORTH_M - f64::from(DOOR_M));
    walk_to(session, "walking to the train", beside, 0.4, 40.0)?;
    let mut waited_s = 0.0;
    while !session.status().prompt.contains("ride the Test Coaster") {
        let prompt = session.status().prompt;
        expect(
            waited_s < ROUND_S && prompt.contains("train is back"),
            || format!("nothing is offered beside the train: {prompt:?}"),
        )?;
        session.run("waiting for the train", 0.5)?;
        waited_s += 0.5;
    }
    session.set(|input| input.use_presses += 1);
    session.until("getting on", 1.0, |m| m.activity == PlayerActivity::OnTrain)?;
    let on = session.run("sitting down", 0.1)?;
    drawn_as(&on, StandIn::Sitting)?;
    Ok(())
}

/// Rides a small roller coaster on the adapters `physics` makes and reports
/// how it went, or says what went wrong.
pub fn check_train(physics: impl Fn() -> Box<dyn PhysicsPort>) -> Result<TrainReport, String> {
    use PlayerActivity::{OnFoot, OnTrain};
    let session = |rules: &[(&str, f64)]| -> Result<Session, String> {
        let coast = Coast::new()?;
        let coaster = coaster(&coast)?;
        Session::start(physics(), coast, |config: &mut PlayConfig| {
            config.landmarks = vec![coaster];
            for (name, value) in rules {
                let _ = config.rules.set(name, *value);
            }
        })
    };
    let mut ride = session(&[])?;
    board(&mut ride)?;
    let on = ride.run("sitting in the train", 0.1)?;
    let foot_m = coast_height_m(HOUSE_NORTH_M);
    let (mut highest_m, mut speed_m_s): (f64, f64) = (0.0, 0.0);
    let mut look = |m: &super::Moment| {
        highest_m = highest_m.max(m.height_m - foot_m);
        speed_m_s = speed_m_s.max(m.speed_m_s);
    };
    ride.until("going up the lift", 60.0, |m| {
        look(m);
        m.height_m - foot_m > f64::from(TOP_M) - 1.0
    })?;
    ride.set(|input| input.use_presses += 1);
    ride.run("asking to get off at the top", 0.1)?;
    let told = ride.status();
    expect(
        told.activity == OnTrain && told.prompt.contains("back in the station"),
        || format!("asking to get off on the way: {told:?}"),
    )?;
    let off = ride.until("coming back in", ROUND_S, |m| {
        look(m);
        m.activity != OnTrain
    })?;
    let stands = ride.run("standing beside the train", 1.0)?;
    let let_off_m = (stands.east_m - on.east_m).hypot(stands.north_m - on.north_m);
    expect(
        stands.activity == OnFoot && let_off_m < 3.0 && stands.clearance_m.abs() < 0.5,
        || format!("the ride ended at {stands:?}, after {off:?}"),
    )?;
    let seen = watch(&ride);
    expect(
        seen.got_on == 1 && seen.got_off == 1 && seen.aboard == 0,
        || format!("one ride is not what the train says it gave: {seen:?}"),
    )?;
    expect(ride.status().health > 0.99, || "the ride hurt".to_owned())?;
    let frames = ride.frames;

    // The power goes on the way up.
    let mut cut = session(&[])?;
    board(&mut cut)?;
    cut.until("going up the lift", 60.0, |m| m.above_m > 5.0)?;
    cut.simulation
        .server_mut()
        .ok_or("no server half")?
        .world_mut()
        .insert_resource(Blackout {
            seconds: ROUND_S * 2.0,
        });
    cut.set(|input| input.use_presses += 1);
    cut.until("coming in without power", ROUND_S, |m| m.activity == OnFoot)?;
    cut.run("beside a dead train", 30.0)?;
    let prompt = cut.status().prompt;
    cut.set(|input| input.use_presses += 1);
    let still = cut.run("asking for a dead train", 0.5)?;
    expect(
        prompt.contains("no power") && still.activity == OnFoot,
        || format!("a train with no power says {prompt:?}, then {still:?}"),
    )?;

    let mut shut = session(&[("train.enabled", 0.0)])?;
    expect(board(&mut shut).is_err(), || {
        "trains that take nobody offer rides".to_owned()
    })?;

    Ok(TrainReport {
        highest_m,
        speed_m_s,
        let_off_m,
        frames,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_null::NullPhysics;

    #[test]
    fn a_player_rides_a_coaster_and_gets_off_where_they_got_on() {
        let report = check_train(|| Box::new(NullPhysics::new())).unwrap();
        assert!(report.highest_m > 11.0, "{report:?}");
        assert!((10.0..16.0).contains(&report.speed_m_s), "{report:?}");
    }
}
