//! The headless check of a ride on a carousel.
//!
//! A small carousel stands where the made-up house was. A player walks on
//! to its deck, is carried round by it on their own feet, gets on a horse
//! once it stands, goes up and down and round, asks to get off and is let
//! off beside the horse when it stops.

use super::traversal::{drawn_as, walk_to};
use super::{Coast, HOUSE_EAST_M, HOUSE_NORTH_M, Session, coast_height_m, expect};
use crate::play::PlayConfig;
use crate::play::server::TrainWatch;
use crate::{Cleared, LandmarkModel, PlacedLandmark};
use ow_assembly::{Assembly, Carousel, CarouselShape, Mount, Ride};
use ow_math::Vec3;
use ow_port_physics::PhysicsPort;
use ow_session::{PlayerActivity, StandIn};
use std::sync::Arc;

/// How far the horses are from the middle, and where beyond them one gets
/// on, in metres.
const HORSES_M: f32 = 4.0;
const DOOR_M: f32 = 1.0;
/// How far a horse rises, and how high the feet of its rider are, in metres.
const RISES_M: f32 = 0.5;
const FEET_M: f32 = 0.6;
/// How many times it goes round in a ride and how long each takes, how long
/// it takes to gather speed, and how long it stands, in seconds.
const TURNS: u16 = 3;
const TURN_S: f32 = 12.0;
const GATHERS_S: f32 = 4.0;
const STANDS_S: f32 = 25.0;
/// A block larger than this is not the house, in square metres.
const HOUSE_MOST_M2: f64 = 200.0;
/// The longest a round may take with the wait for it, in seconds.
const ROUND_S: f64 = 90.0;

/// What the check of a carousel ride measured.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CarouselReport {
    /// How far someone who only stood on the deck was carried, in metres.
    pub carried_m: f64,
    /// How far across the rider's way round was, in metres.
    pub across_m: f64,
    /// How far they rose and fell, in metres.
    pub rose_m: f64,
    /// The fastest they went, in metres per second.
    pub speed_m_s: f64,
    /// How far from where they got on they were let off, in metres.
    pub let_off_m: f64,
}

fn carousel(coast: &Coast) -> Result<PlacedLandmark, String> {
    let horse = |around_rad: f32| Mount {
        out_m: HORSES_M,
        around_rad,
        rises_m: RISES_M,
        seats: vec![Vec3::Y * FEET_M],
        door: Vec3::X * DOOR_M,
        ..Mount::default()
    };
    let machine = Carousel::new(CarouselShape {
        deck_m: (1.0, HORSES_M + DOOR_M * 2.0),
        mounts: (0..4_u8)
            .map(|index| horse(f32::from(index) * std::f32::consts::FRAC_PI_2))
            .collect(),
        turns: TURNS,
        turn_s: TURN_S,
        gathers_s: GATHERS_S,
        stands_s: STANDS_S,
        rises_in_turn: 3,
        ..CarouselShape::default()
    })
    .map_err(|error| error.to_string())?;
    let mut foot = coast.place(HOUSE_EAST_M, HOUSE_NORTH_M);
    foot.height_m = coast_height_m(HOUSE_NORTH_M);
    Ok(PlacedLandmark {
        name: "Test Carousel".to_owned(),
        foot,
        facing_rad: 0.0,
        model: Arc::new(LandmarkModel {
            assembly: Assembly::default(),
            rides: vec![Ride::Carousel(machine)],
            rooms: Vec::new(),
            flags: Vec::new(),
            made_of: None,
            ..LandmarkModel::default()
        }),
        cleared: vec![Cleared::at(foot, HOUSE_MOST_M2)],
    })
}

/// Rides a small carousel on the adapters `physics` makes and reports how
/// it went, or says what went wrong.
pub fn check_carousel(
    physics: impl Fn() -> Box<dyn PhysicsPort>,
) -> Result<CarouselReport, String> {
    use PlayerActivity::{OnCarousel, OnFoot};
    let coast = Coast::new()?;
    let placed = carousel(&coast)?;
    let mut ride = Session::start(physics(), coast, |config: &mut PlayConfig| {
        config.landmarks = vec![placed];
    })?;
    ride.until("standing on the ground", 20.0, |m| m.activity == OnFoot)?;
    // On to the deck from the south, to where a horse is got on.
    let edge = (HOUSE_EAST_M, HOUSE_NORTH_M - f64::from(HORSES_M + DOOR_M));
    let lap_s = f64::from(f32::from(TURNS) * TURN_S + GATHERS_S + STANDS_S);
    let mut seconds = 0.0;
    walk_to(&mut ride, "walking on to the deck", edge, 0.4, 40.0)?;
    let from = ride.run("standing on the deck", 0.1)?;
    let mut carried_m: f64 = 0.0;
    // It turns, and then stands.
    for (what, moves) in [("being carried round", true), ("coming to a stop", false)] {
        loop {
            let before = ride.run(what, 0.1)?;
            let at = ride.run(what, 0.5)?;
            carried_m = carried_m.max(at.distance_m(&from));
            seconds += 0.6;
            expect(seconds < lap_s * 2.0 && at.activity == OnFoot, || {
                format!("{what} on a carousel: {at:?}, carried {carried_m:.1} m")
            })?;
            if (at.distance_m(&before) > 0.2) == moves {
                break;
            }
        }
    }
    walk_to(&mut ride, "walking to a horse", edge, 0.4, STANDS_S.into())?;
    let prompt = ride.status().prompt;
    expect(prompt == "Press E to ride the carousel", || {
        format!("nothing is offered beside a horse: {prompt:?}")
    })?;
    ride.set(|input| input.use_presses += 1);
    ride.until("getting on", 1.0, |m| m.activity == OnCarousel)?;
    let on = ride.run("sitting on the horse", 0.1)?;
    drawn_as(&on, StandIn::Riding)?;
    let (mut across_m, mut speed_m_s): (f64, f64) = (0.0, 0.0);
    let (mut low_m, mut high_m) = (f64::MAX, f64::MIN);
    let mut look = |m: &super::Moment| {
        across_m = across_m.max(m.distance_m(&on));
        speed_m_s = speed_m_s.max(m.speed_m_s);
        (low_m, high_m) = (low_m.min(m.height_m), high_m.max(m.height_m));
    };
    ride.until("going round", ROUND_S, |m| {
        look(m);
        m.speed_m_s > 1.5
    })?;
    ride.until("round to the far side", ROUND_S, |m| {
        look(m);
        m.distance_m(&on) > f64::from(HORSES_M) * 1.8
    })?;
    ride.set(|input| input.use_presses += 1);
    ride.run("asking to get off", 0.1)?;
    let told = ride.status();
    expect(
        told.activity == OnCarousel && told.prompt.contains("when the carousel stops"),
        || format!("asking to get off on the way round: {told:?}"),
    )?;
    ride.until("the carousel stopping", ROUND_S, |m| {
        if m.activity == OnCarousel {
            look(m);
        }
        m.activity != OnCarousel
    })?;
    let off = ride.run("standing beside the horse", 1.0)?;
    let let_off_m = off.distance_m(&on);
    expect(
        off.activity == OnFoot && let_off_m < 2.0 && off.clearance_m.abs() < 0.5,
        || format!("the ride ended at {off:?}"),
    )?;
    let seen = ride
        .simulation
        .server()
        .and_then(|server| server.world().resource::<TrainWatch>())
        .copied()
        .unwrap_or_default();
    expect(
        seen.got_on == 1 && seen.got_off == 1 && seen.aboard == 0,
        || format!("one ride is not what the carousel says it gave: {seen:?}"),
    )?;
    expect(ride.status().health > 0.99, || "the ride hurt".to_owned())?;
    Ok(CarouselReport {
        carried_m,
        across_m,
        rose_m: high_m - low_m,
        speed_m_s,
        let_off_m,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_null::NullPhysics;

    #[test]
    fn a_player_rides_a_horse_round_and_up_and_down() {
        let report = check_carousel(|| Box::new(NullPhysics::new())).unwrap();
        assert!(report.carried_m > 5.0, "{report:?}");
        assert!((7.0..9.0).contains(&report.across_m), "{report:?}");
        assert!((0.4..0.6).contains(&report.rose_m), "{report:?}");
        assert!((2.0..2.6).contains(&report.speed_m_s), "{report:?}");
    }
}
