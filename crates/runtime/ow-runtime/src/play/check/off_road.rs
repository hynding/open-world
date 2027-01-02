//! The headless check of the ground under a car.
//!
//! The same car is driven north at full throttle and stopped again on a road,
//! beside it on earth, and on the sand by the sea. It gets off slower the softer the
//! ground is, takes longer to stop on mud and sand, and the player's own computer is
//! told what the ground is.

use super::town::choose;
use super::traversal::walk_to;
use super::{Coast, Session, expect};
use ow_port_physics::PhysicsPort;
use ow_session::{CarFit, CarLook, PlayerActivity, SaveGame, SavedCar};
use ow_terrain::Ground;
use ow_weather::WeatherKind;
use std::f64::consts::FRAC_PI_2;

/// Where the car stands on each kind of ground, in metres east and north of the
/// start of the made-up coast, whose road runs north 20 m west of it, and the way it
/// faces, in radians clockwise from north: along the beach on the sand.
const PLACES: [(Ground, (f64, f64), f64); 3] = [
    (Ground::Paved, (-20.0, 80.0), 0.0),
    (Ground::Earth, (18.0, 80.0), 0.0),
    (Ground::Sand, (18.0, -46.0), FRAC_PI_2),
];
/// How far beside the car the player stands, in metres.
const BESIDE_M: f64 = 2.2;
/// Where the motorcycle is parked, in metres east and north of the start.
const MOTORCYCLE_AT_M: (f64, f64) = (-5.5, 2.0);
/// How long the car pulls, in seconds, and the speed it is stopped from, in metres
/// per second.
const PULLS_S: f64 = 4.0;
const STOPS_FROM_M_S: f64 = 8.0;

/// What a car did on one kind of ground.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Drive {
    /// How fast it went after a few seconds, in metres per second.
    pub speed_m_s: f64,
    /// How far it went before it stood, from the same speed each time, in metres.
    pub stopped_in_m: f64,
}

/// What the check of the ground under a car measured.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct OffRoadReport {
    /// On a dry road.
    pub road: Drive,
    /// On dry earth.
    pub earth: Drive,
    /// On soaked earth.
    pub mud: Drive,
    /// On sand.
    pub sand: Drive,
    /// How fast a motorcycle went after a few seconds where all is paved and on dry
    /// earth, in metres per second.
    pub motorcycle_m_s: (f64, f64),
    /// How many frames the sessions took.
    pub frames: u32,
}

fn drive(
    physics: Box<dyn PhysicsPort>,
    (expected, (east_m, north_m), heading_rad): (Ground, (f64, f64), f64),
    weather: WeatherKind,
) -> Result<(Drive, u32), String> {
    use PlayerActivity::{Driving, OnFoot};
    let mut coast = Coast::new()?;
    coast.bus_road = true;
    let car = coast.place(east_m, north_m);
    let (sin, cos) = heading_rad.sin_cos();
    let here = coast.place(east_m - BESIDE_M * cos, north_m + BESIDE_M * sin);
    let save = SaveGame {
        latitude_rad: here.latitude_rad,
        longitude_rad: here.longitude_rad,
        health: 1.0,
        car: Some(SavedCar {
            latitude_rad: car.latitude_rad,
            longitude_rad: car.longitude_rad,
            height_m: None,
            heading_rad,
            health: 1.0,
            look: Some(CarLook::as_made([0.62, 0.08, 0.07])),
            fit: CarFit {
                fuel: 1.0,
                stages: [0; 3],
                parts: ow_vehicles::Parts::WHOLE,
                dirt: 0.0,
            },
            boot: Vec::new(),
        }),
        ..SaveGame::default()
    };
    let mut session = Session::start(physics, coast, |config| {
        config.load = Some(save);
        for (rule, value) in [
            ("traffic.density", 0.0),
            ("traffic.parked_share", 0.0),
            ("weather.fixed", f64::from(weather.number())),
        ] {
            let _ = config.rules.set(rule, value);
        }
    })?;
    session.until("standing on the ground", 20.0, |m| m.activity == OnFoot)?;
    session.run("the car being put out", 2.0)?;
    session.set(|input| input.use_presses += 1);
    session.run("opening it", 0.2)?;
    let looked_over = session.status().panel;
    if !looked_over.is_empty() {
        choose(&mut session, 1)?;
    }
    session
        .until("getting in", 3.0, |m| m.activity == Driving)
        .map_err(|problem| format!("{problem}; {looked_over:?}"))?;
    session.set(|input| input.forward = 1.0);
    let fast = session.run("pulling away", PULLS_S)?;
    let on = session.status().ground;
    expect(on == expected, || {
        format!("the car is on {} and not on {}", on.word(), expected.word())
    })?;
    session.until("getting up to speed", 20.0, |m| {
        m.speed_m_s >= STOPS_FROM_M_S
    })?;
    session.set(|input| input.forward = 0.0);
    let from = session.until("slowing down to it", 20.0, |m| {
        m.speed_m_s <= STOPS_FROM_M_S
    })?;
    session.set(|input| input.forward = -1.0);
    let stood = session.until("stopping", 20.0, |m| m.speed_m_s < 0.5)?;
    Ok((
        Drive {
            speed_m_s: fast.speed_m_s,
            stopped_in_m: stood.distance_m(&from),
        },
        session.frames,
    ))
}

/// Rides the motorcycle beside the start away, on the ground `expected` there, and
/// says how fast it went and how many frames that took.
fn ride(physics: Box<dyn PhysicsPort>, expected: Ground) -> Result<(f64, u32), String> {
    use PlayerActivity::{OnFoot, Riding};
    let mut coast = Coast::new()?;
    // On a map without a road everything counts as paved.
    coast.bus_road = expected != Ground::Paved;
    let mut session = Session::start(physics, coast, |config| {
        for rule in ["traffic.density", "traffic.parked_share"] {
            let _ = config.rules.set(rule, 0.0);
        }
        let _ = config
            .rules
            .set("weather.fixed", f64::from(WeatherKind::Clear.number()));
    })?;
    session.until("standing on the ground", 20.0, |m| m.activity == OnFoot)?;
    walk_to(
        &mut session,
        "walking to the motorcycle",
        MOTORCYCLE_AT_M,
        3.0,
        60.0,
    )?;
    session.set(|input| input.use_presses += 1);
    session.until("getting on the motorcycle", 3.0, |m| m.activity == Riding)?;
    session.set(|input| input.forward = 1.0);
    let fast = session.run("riding away", PULLS_S)?;
    let on = session.status().ground;
    expect(on == expected, || {
        format!(
            "the motorcycle is on {} and not on {}",
            on.word(),
            expected.word()
        )
    })?;
    Ok((fast.speed_m_s, session.frames))
}

/// Drives a car over each kind of ground on the adapters `physics` makes, and rides a
/// motorcycle over two, and
/// reports how that went, or says what went wrong.
pub fn check_off_road(physics: impl Fn() -> Box<dyn PhysicsPort>) -> Result<OffRoadReport, String> {
    let [on_road, on_earth, on_sand] = PLACES;
    let (road, a) = drive(physics(), on_road, WeatherKind::Clear)?;
    let (earth, b) = drive(physics(), on_earth, WeatherKind::Clear)?;
    let (mud, c) = drive(physics(), on_earth, WeatherKind::Rain)?;
    let (sand, d) = drive(physics(), on_sand, WeatherKind::Clear)?;
    let (paved_m_s, e) = ride(physics(), Ground::Paved)?;
    let (earth_m_s, f) = ride(physics(), Ground::Earth)?;
    let report = OffRoadReport {
        road,
        earth,
        mud,
        sand,
        motorcycle_m_s: (paved_m_s, earth_m_s),
        frames: a + b + c + d + e + f,
    };
    expect(
        earth.speed_m_s < road.speed_m_s
            && mud.speed_m_s < earth.speed_m_s
            && sand.speed_m_s < earth.speed_m_s,
        || format!("soft ground does not hold a car back: {report:?}"),
    )?;
    // On dry earth the tyres still hold as much as the brakes give.
    let far = earth.stopped_in_m.max(road.stopped_in_m) * 1.2;
    expect(mud.stopped_in_m > far && sand.stopped_in_m > far, || {
        format!("a car stops as well on soft ground as on a road: {report:?}")
    })?;
    expect(earth_m_s < paved_m_s * 0.95 && earth_m_s > 8.0, || {
        format!("earth does not slow a motorcycle as it should: {report:?}")
    })?;
    Ok(report)
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_null::NullPhysics;

    #[test]
    fn a_car_finds_earth_and_sand_harder_than_a_road() {
        let report = check_off_road(|| Box::new(NullPhysics::new())).unwrap();
        assert!(report.sand.speed_m_s > 4.0, "{report:?}");
    }
}
