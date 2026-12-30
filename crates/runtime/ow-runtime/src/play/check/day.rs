//! The headless check for a whole day: the clock, the weather, the people
//! and the traffic from one midnight to the next.

use super::{Coast, RATE_HZ, Scripted, Session, Shared, expect, is_one_of, lock, parked_cars};
use crate::play::{PlayConfig, PlayServer};
use crate::{ClientPorts, ServerPorts, Simulation};
use ow_geo::{Geodetic, LocalFrame};
use ow_port_physics::PhysicsPort;
use ow_rules::RuleSet;
use ow_session::PlayerActivity;
use ow_sky::WorldTime;
use ow_weather::{Climate, Site, WeatherKind, WeatherModel, WeatherRules};
use std::sync::{Arc, Mutex};

/// World seconds that pass in each second of the check: a day in six
/// minutes.
const DAY_SPEED: f64 = 240.0;
/// The seed of the check's weather.
const WEATHER_SEED: u64 = 2024;
/// The number of seconds in an hour.
const SECONDS_PER_HOUR: f64 = 3_600.0;
/// How near two cars' middles may come, in metres, before they are
/// counted as having run into each other.
const CARS_TOUCH_M: f64 = 2.0;

/// What was seen at the top of one hour of the day.
#[derive(Debug, Clone, PartialEq)]
pub struct HourSeen {
    /// The hour of the local day, 0 to 23.
    pub hour: u32,
    /// The kind of weather the player was told.
    pub weather: WeatherKind,
    /// The rain rate the player was told, in millimetres per hour.
    pub rain_mm_h: f64,
    /// How many people were out on the street: shopkeepers at their
    /// counters are not counted.
    pub people: usize,
    /// How many cars were on the road.
    pub cars: usize,
    /// How many birds were in the air.
    pub birds: usize,
    /// How many dolphins were in the sea.
    pub dolphins: usize,
}

/// What a day in the made-up town measured.
#[derive(Debug, Clone, PartialEq)]
pub struct DayReport {
    /// The moment the day started at.
    pub started: WorldTime,
    /// What was seen at the top of each hour, from midnight.
    pub hours: Vec<HourSeen>,
    /// The kinds of weather the day had, in the order they came.
    pub weather: Vec<WeatherKind>,
    /// The average number of people out in the daytime hours and in the
    /// hours before dawn.
    pub people_day_and_night: (f64, f64),
    /// How many people were out at half past five in the evening in a
    /// storm and under a clear sky, in two short sessions that differ in
    /// nothing else.
    pub people_in_storm_and_clear: (usize, usize),
    /// The most cars seen at once, and the fewest at the top of an hour
    /// between midnight and five.
    pub cars_most_and_night: (usize, usize),
    /// The most birds in the air at the top of a daytime hour.
    pub birds_by_day: usize,
    /// How far the cars in traffic drove in all, in metres.
    pub traffic_drove_m: f64,
    /// How many frames the session took.
    pub frames: u32,
}

fn model() -> WeatherModel {
    WeatherModel::new(
        Climate::santa_monica(),
        WEATHER_SEED,
        WeatherRules::default(),
    )
}

/// A local midnight that starts a day with rain through part of the
/// daytime and dry hours in the rest: the first such day of 2024 in the
/// check's weather.
fn a_day_with_rain() -> Result<WorldTime, String> {
    let model = model();
    // Midnight by the sun at 118.5 degrees west is 07:54 UTC.
    let first = WorldTime::from_utc(2024, 1, 1, 7, 54, 0.0);
    for day in 0..366 {
        let midnight = first.plus_seconds(f64::from(day) * 24.0 * SECONDS_PER_HOUR);
        let (mut wet, mut dry) = (0, 0);
        for quarter in (9 * 4)..(19 * 4) {
            let time = midnight.plus_seconds(f64::from(quarter) * 900.0);
            if model.at(time, Site::default()).rain_mm_h > 0.5 {
                wet += 1;
            } else {
                dry += 1;
            }
        }
        if wet >= 10 && dry >= 14 {
            return Ok(midnight);
        }
    }
    Err("the check's weather has no day in 2024 with rain for part of the daytime".to_owned())
}

/// How many people are out on the made-up street at half past five in
/// the evening when the rules hold one kind of weather.
fn people_out_in(physics: Box<dyn PhysicsPort>, kind: WeatherKind) -> Result<usize, String> {
    let rules = RuleSet::parse(&format!(
        "time.fixed_hour 17.5\nweather.fixed {}\n",
        kind.number()
    ))
    .map_err(|error| format!("the weather's rules do not parse: {error}"))?;
    let mut session = Session::start(physics, Coast::with_town()?, |config| {
        config.rules = rules;
    })?;
    session.until("standing on the ground", 20.0, |m| {
        m.activity == PlayerActivity::OnFoot
    })?;
    session.run("the street filling", 2.0)?;
    let told = session.status().weather.kind;
    expect(told == kind, || {
        format!("the rules hold {kind:?} but the player was told {told:?}")
    })?;
    Ok(session.people_out())
}

/// Lets a whole day pass on `physics` in the made-up town with the player
/// standing by the street: the clock runs from one midnight to the next,
/// the weather the player is told is the weather the model gives and it
/// changes, people come out by day, traffic builds to the rush hours,
/// thins at night and never collides, and birds fly by day and roost at
/// night. Two short sessions first show that
/// a storm keeps people in.
pub fn check_day(physics: impl Fn() -> Box<dyn PhysicsPort>) -> Result<DayReport, String> {
    let started = a_day_with_rain()?;
    let people_in_storm_and_clear = (
        people_out_in(physics(), WeatherKind::Storm)?,
        people_out_in(physics(), WeatherKind::Clear)?,
    );
    expect(
        people_in_storm_and_clear.0 < people_in_storm_and_clear.1,
        || {
            format!(
                "{} people are out in a storm and {} under a clear sky",
                people_in_storm_and_clear.0, people_in_storm_and_clear.1
            )
        },
    )?;
    let rules = RuleSet::parse(&format!("time.speed {DAY_SPEED}\ntraffic.density 4\n"))
        .map_err(|error| format!("the day's rules do not parse: {error}"))?;
    let mut session = Session::start(physics(), Coast::with_town()?, |config| {
        config.start_time = started;
        config.weather_seed = WEATHER_SEED;
        config.rules = rules;
    })?;
    // Loading takes a moment of the night; the hours are counted from
    // the clock, not from the frames.
    session.until("standing on the ground", 20.0, |m| {
        m.activity == PlayerActivity::OnFoot
    })?;

    let model = model();
    let frames_per_hour = (SECONDS_PER_HOUR / DAY_SPEED * RATE_HZ) as u32;
    let mut hours: Vec<HourSeen> = Vec::new();
    let mut weather: Vec<WeatherKind> = Vec::new();
    let mut most_cars = 0;
    let mut traffic_drove_m = 0.0;
    let mut before: Vec<(f64, f64)> = Vec::new();
    for frame in 0..(25 * frames_per_hour) {
        session.step()?;
        let status = session.status();
        let since = status.world_seconds - started.unix_seconds;
        if since >= 24.0 * SECONDS_PER_HOUR {
            break;
        }
        if weather.last() != Some(&status.weather.kind) {
            weather.push(status.weather.kind);
        }
        let cars = session.traffic();
        most_cars = most_cars.max(cars.len());
        for (index, car) in cars.iter().enumerate() {
            for other in cars.iter().skip(index + 1) {
                let apart = (car.0 - other.0).hypot(car.1 - other.1);
                expect(apart > CARS_TOUCH_M, || {
                    format!(
                        "two cars are {apart:.2} m apart at {:.2} h: {car:?} and {other:?}",
                        since / SECONDS_PER_HOUR
                    )
                })?;
            }
        }
        // How far traffic drove: each car against the nearest car of the
        // frame before, which is itself unless it has just appeared.
        for car in &cars {
            let moved = before
                .iter()
                .map(|was| (car.0 - was.0).hypot(car.1 - was.1))
                .fold(f64::MAX, f64::min);
            if moved < 1.0 {
                traffic_drove_m += moved;
            }
        }
        before = cars;

        let hour = (since / SECONDS_PER_HOUR).floor() as u32;
        if since >= 0.0 && hour as usize == hours.len() && hour < 24 {
            // The weather told is the weather the model gives for the
            // moment told, to the precision it travels at.
            let time = WorldTime::from_unix_seconds(status.world_seconds);
            let place = session.coast.start;
            let expected = model.at(
                time,
                model.site(place.latitude_rad, place.longitude_rad, place.height_m),
            );
            expect(
                status.weather.kind == expected.kind
                    && (status.weather.cloud_cover - expected.cloud_cover).abs() < 0.02,
                || {
                    format!(
                        "at hour {hour} the player was told {:?} but the model gives {expected:?}",
                        status.weather
                    )
                },
            )?;
            hours.push(HourSeen {
                hour,
                weather: status.weather.kind,
                rain_mm_h: status.weather.rain_mm_h,
                people: session.people_out(),
                cars: before.len(),
                birds: session.animals().0,
                dolphins: session.animals().1,
            });
        }
        if frame == 25 * frames_per_hour - 1 {
            return Err(format!(
                "the day did not end: {since:.0} s had passed after {frame} frames"
            ));
        }
    }
    expect(hours.len() == 24, || {
        format!("only {} hours of the day were seen", hours.len())
    })?;

    expect(
        weather.len() >= 3 && weather.iter().any(|kind| kind.is_wet()),
        || format!("the weather did not change enough over the day: {weather:?}"),
    )?;

    // People: few before dawn, more by day.
    let mean = |seen: Vec<&HourSeen>| {
        if seen.is_empty() {
            f64::NAN
        } else {
            seen.iter().map(|hour| hour.people as f64).sum::<f64>() / seen.len() as f64
        }
    };
    let day = mean(hours.iter().filter(|h| (9..19).contains(&h.hour)).collect());
    let small_hours = mean(hours.iter().filter(|h| (1..5).contains(&h.hour)).collect());
    expect(day > small_hours + 1.0, || {
        format!("{day:.1} people are out in a daytime hour and {small_hours:.1} before dawn")
    })?;

    // Traffic: there is some, it moves, the rush is busier than the night.
    let night_cars = hours
        .iter()
        .filter(|h| h.hour < 5)
        .map(|h| h.cars)
        .min()
        .unwrap_or(0);
    let rush_cars = hours
        .iter()
        .filter(|h| matches!(h.hour, 8 | 17 | 18))
        .map(|h| h.cars)
        .max()
        .unwrap_or(0);
    expect(rush_cars >= 3 && rush_cars > night_cars, || {
        format!("{rush_cars} cars at the rush hours and {night_cars} at night: {hours:?}")
    })?;
    expect(traffic_drove_m > 2_000.0, || {
        format!("traffic drove only {traffic_drove_m:.0} m in the day")
    })?;

    // Wildlife: birds fly by day and roost at night.
    let birds_by_day = hours
        .iter()
        .filter(|h| (7..18).contains(&h.hour))
        .map(|h| h.birds)
        .max()
        .unwrap_or(0);
    let birds_by_night = hours
        .iter()
        .filter(|h| (1..5).contains(&h.hour))
        .map(|h| h.birds)
        .max()
        .unwrap_or(0);
    expect(birds_by_day >= 3 && birds_by_night == 0, || {
        format!("{birds_by_day} birds fly by day and {birds_by_night} at night: {hours:?}")
    })?;

    Ok(DayReport {
        started,
        hours,
        weather,
        people_day_and_night: (day, small_hours),
        people_in_storm_and_clear,
        cars_most_and_night: (most_cars, night_cars),
        birds_by_day,
        traffic_drove_m,
        frames: session.frames,
    })
}

/// What a day somewhere was seen to hold, with nothing expected of it.
#[derive(Debug, Clone, PartialEq)]
pub struct DaySeen {
    /// The moment the day started at.
    pub started: WorldTime,
    /// What was seen at the top of each hour, from the start.
    pub hours: Vec<HourSeen>,
    /// The kinds of weather the day had, in the order they came.
    pub weather: Vec<WeatherKind>,
    /// The most cars in traffic seen at once.
    pub most_cars: usize,
    /// How far the cars in traffic drove in all, in metres.
    pub traffic_drove_m: f64,
    /// The nearest two cars' middles came to each other, in metres;
    /// infinite when two cars were never out together.
    pub nearest_cars_m: f64,
    /// The activity the player ended the day in.
    pub ended: PlayerActivity,
    /// How many frames the session took.
    pub frames: u32,
}

/// Lets 24 hours pass from the session's start on a set of server
/// adapters, with one player standing where the session starts, and says
/// what was there to see. `speed` is the world seconds that pass in each
/// second of the session; it and waiting for map tiles are laid over the
/// session's own rules. An adapter set with real map tiles and real
/// physics shows a day on real streets.
pub fn observe_day(
    server_ports: ServerPorts,
    mut config: PlayConfig,
    speed: f64,
) -> Result<DaySeen, String> {
    if !(speed.is_finite() && speed >= 1.0) {
        return Err(format!("a day cannot pass at speed {speed}"));
    }
    config
        .rules
        .set("time.speed", speed)
        .map_err(|error| format!("the speed is not a rule: {error}"))?;
    config.lockstep = true;
    let started = config.start_time;
    let frame = LocalFrame::at(config.start);
    let mut simulation = Simulation::single_player(server_ports, ClientPorts::null(), RATE_HZ);
    let shared = Arc::new(Mutex::new(Shared::default()));
    simulation
        .server_mut()
        .ok_or("no server half")?
        .add_module(Box::new(PlayServer::new(config)));
    simulation
        .client_mut()
        .ok_or("no client half")?
        .add_module(Box::new(Scripted(shared.clone())));

    let frames_most = (25.0 * SECONDS_PER_HOUR / speed * RATE_HZ) as u32;
    let mut seen = DaySeen {
        started,
        hours: Vec::new(),
        weather: Vec::new(),
        most_cars: 0,
        traffic_drove_m: 0.0,
        nearest_cars_m: f64::INFINITY,
        ended: PlayerActivity::default(),
        frames: 0,
    };
    let mut before: Vec<(f64, f64)> = Vec::new();
    while seen.frames < frames_most {
        simulation.advance(1.0 / RATE_HZ);
        seen.frames += 1;
        let parked = parked_cars(&simulation);
        let shared = lock(&shared);
        let Some(status) = &shared.status else {
            continue;
        };
        seen.ended = status.activity;
        let since = status.world_seconds - started.unix_seconds;
        if since >= 24.0 * SECONDS_PER_HOUR {
            break;
        }
        if seen.weather.last() != Some(&status.weather.kind) {
            seen.weather.push(status.weather.kind);
        }
        // Parked cars are not on the road, but no car may run into them.
        let on_road = |place: &&Geodetic| !is_one_of(&parked, place);
        let driving = shared.traffic.iter().filter(on_road).count();
        let cars: Vec<(f64, f64)> = shared
            .traffic
            .iter()
            .map(|place| {
                let local = frame.to_local(place.to_ecef());
                (local.x, -local.z)
            })
            .collect();
        seen.most_cars = seen.most_cars.max(driving);
        for (index, car) in cars.iter().enumerate() {
            for other in cars.iter().skip(index + 1) {
                seen.nearest_cars_m = seen
                    .nearest_cars_m
                    .min((car.0 - other.0).hypot(car.1 - other.1));
            }
            let moved = before
                .iter()
                .map(|was| (car.0 - was.0).hypot(car.1 - was.1))
                .fold(f64::MAX, f64::min);
            if moved < 1.0 {
                seen.traffic_drove_m += moved;
            }
        }
        let hour = (since / SECONDS_PER_HOUR).floor() as u32;
        if since >= 0.0 && hour as usize == seen.hours.len() && hour < 24 {
            seen.hours.push(HourSeen {
                hour,
                weather: status.weather.kind,
                rain_mm_h: status.weather.rain_mm_h,
                people: shared.people.len().saturating_sub(shared.keepers),
                cars: driving,
                birds: shared.animals.0,
                dolphins: shared.animals.1,
            });
        }
        before = cars;
    }
    expect(seen.hours.len() == 24, || {
        format!(
            "only {} hours of the day were seen in {} frames",
            seen.hours.len(),
            seen.frames
        )
    })?;
    Ok(seen)
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_null::NullPhysics;

    #[test]
    fn a_day_passes_with_weather_people_and_traffic() {
        let report = check_day(|| Box::new(NullPhysics::new())).expect("the day passes");
        assert_eq!(report.hours.len(), 24);
        assert!(report.weather.len() >= 3, "{:?}", report.weather);
    }

    #[test]
    fn a_day_is_observed_on_any_set_of_adapters() {
        let mut ports = ServerPorts::null();
        ports.geodata = Box::new(Coast::with_town().unwrap().geodata());
        let mut config = PlayConfig::free_play(Coast::with_town().unwrap().start, 0.0);
        config.set_local_hour(0.0);
        let seen = observe_day(ports, config, 480.0).unwrap();
        assert_eq!(seen.hours.len(), 24);
        assert!(seen.most_cars >= 1, "{seen:?}");
        assert_eq!(seen.ended, PlayerActivity::OnFoot);
        assert!(
            observe_day(
                ServerPorts::null(),
                PlayConfig::free_play(Coast::with_town().unwrap().start, 0.0),
                0.0
            )
            .is_err()
        );
    }
}
