//! The headless check that people cross the roads with care.
//!
//! The crossroads of the junction check, kept busy for some minutes, with
//! everyone who might be out walking out. People must cross at the
//! junctions, be out of the road before its light turns green, never have
//! a moving car on top of them, and never jump from one place to another.
//! Where somebody has built a wall across a pavement, they turn back.

use super::strike::resource;
use super::{Coast, RATE_HZ, Session, expect};
use crate::play::CrossingWatch;
use ow_carpentry::{Piece, PieceKind};
use ow_port_physics::PhysicsPort;
use ow_session::{KeptStructure, PlayerActivity, SaveGame};

/// How long the streets are watched, in seconds.
const WATCH_SECONDS: f64 = 300.0;
/// The nearest the middle of a moving car may come to someone in the
/// road, in metres: half its width and half a person's, and a little.
const NEAREST_M: f64 = 1.3;
/// The farthest anyone may move in one tick, in metres.
const STEP_MOST_M: f64 = 0.3;

/// How long people walk up to a wall across their way, in seconds.
const BOARDED_SECONDS: f64 = 90.0;
/// Where the walls across the main road begin and how far apart they are, in metres east of the
/// start, how many there are, and where they start, in metres north of it.
const WALLS_EAST_M: (f64, f64) = (-60.0, 25.0);
const WALLS: u8 = 4;
const WALLS_NORTH_M: f64 = 45.0;
/// How many panels each wall has, which is right across the road and both its pavements.
const WALL_PANELS: i8 = 12;

/// What the check of crossings measured.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CrossingReport {
    /// What the people did.
    pub people: CrossingWatch,
    /// How many times a car went across a junction meanwhile.
    pub cars_crossed: u32,
    /// How many frames the session took.
    pub frames: u32,
}

/// Watches people cross busy roads on the adapter `physics` makes and
/// reports how it went, or says what went wrong.
pub fn check_crossing(
    physics: impl Fn() -> Box<dyn PhysicsPort>,
) -> Result<CrossingReport, String> {
    let mut session = Session::start(physics(), Coast::with_crossroads()?, |config| {
        config.set_local_hour(12.0);
        for (rule, value) in [
            ("time.fixed_hour", 12.0),
            ("traffic.density", 3.0),
            // Most have somewhere to go on their own side of the road.
            ("street.people", 2.5),
        ] {
            let _ = config.rules.set(rule, value);
        }
    })?;
    session.until("standing on the ground", 20.0, |m| {
        m.activity == PlayerActivity::OnFoot
    })?;
    for _ in 0..(WATCH_SECONDS * RATE_HZ) as u32 {
        session.step()?;
    }
    let world = session
        .simulation
        .server()
        .ok_or("the session has no server")?
        .world();
    let report = CrossingReport {
        people: world
            .resource::<CrossingWatch>()
            .copied()
            .unwrap_or_default(),
        cars_crossed: world
            .resource::<crate::play::TrafficWatch>()
            .copied()
            .unwrap_or_default()
            .crossed,
        frames: session.frames,
    };
    let people = report.people;
    expect(people.crossed >= 10 && people.at_lights >= 3, || {
        format!("hardly anyone crossed: {report:?}")
    })?;
    expect(people.went_on >= 5, || {
        format!("hardly anyone went on along another road: {report:?}")
    })?;
    expect(people.caught == 0, || {
        format!("someone was in the road when its light turned green: {report:?}")
    })?;
    expect(people.nearest_car_m > NEAREST_M, || {
        format!("a car drove through someone crossing: {report:?}")
    })?;
    expect(people.largest_step_m < STEP_MOST_M, || {
        format!("someone jumped from place to place: {report:?}")
    })?;
    expect(report.cars_crossed >= 40, || {
        format!("the traffic did not flow: {report:?}")
    })?;
    turn_back_at_walls(physics())?;
    Ok(report)
}

/// Has walls across the pavements of the main road, and people come up to them.
fn turn_back_at_walls(physics: Box<dyn PhysicsPort>) -> Result<(), String> {
    let coast = Coast::with_crossroads()?;
    let start = coast.start;
    let walls = (0..WALLS).map(|number| {
        let east_m = WALLS_EAST_M.0 + f64::from(number) * WALLS_EAST_M.1;
        let corner = coast.place(east_m, WALLS_NORTH_M);
        let panels =
            (0..WALL_PANELS).map(|ahead| Piece::new(PieceKind::Wall, (0, ahead, 0), 1).to_bytes());
        KeptStructure {
            latitude_rad: corner.latitude_rad,
            longitude_rad: corner.longitude_rad,
            height_m: coast.height_m(corner).unwrap_or(0.0),
            heading_rad: 0.0,
            panels: panels.collect(),
        }
    });
    let save = SaveGame {
        built: walls.collect(),
        latitude_rad: start.latitude_rad,
        longitude_rad: start.longitude_rad,
        ..SaveGame::default()
    };
    let mut session = Session::start(physics, coast, |config| {
        config.set_local_hour(12.0);
        config.load = Some(save);
        for (rule, value) in [("time.fixed_hour", 12.0), ("traffic.density", 0.0)] {
            let _ = config.rules.set(rule, value);
        }
    })?;
    for _ in 0..(BOARDED_SECONDS * RATE_HZ) as u32 {
        session.step()?;
    }
    let people: CrossingWatch = resource(&session);
    expect(people.turned_at_boards >= 3, || {
        format!("people walk through walls: {people:?}")
    })?;
    expect(people.largest_step_m < STEP_MOST_M, || {
        format!("someone jumped at a wall: {people:?}")
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_null::NullPhysics;

    #[test]
    fn people_wait_for_the_light_and_a_gap_and_get_across() {
        let report = check_crossing(|| Box::new(NullPhysics::new())).unwrap();
        assert!(report.people.crossed > 0, "{report:?}");
    }
}
