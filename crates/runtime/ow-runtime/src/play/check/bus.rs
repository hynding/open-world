//! The headless check of buses: someone waits at a bus stop, gets on the bus
//! that pulls up there, rides it to the next stop and gets off.

use super::{BUS_ROAD_EAST_M, BUS_ROAD_WIDTH_M, BUS_STOPS_NORTH_M, Coast, Session, expect};
use crate::play::server::{RiderWatch, TrafficWatch};
use ow_geo::Geodetic;
use ow_port_physics::PhysicsPort;
use ow_session::PlayerActivity::{OnBus, OnFoot};
use ow_traffic::BusLine;

/// The longest a bus may be in coming, in seconds: it may have just left, and
/// has to go to the end of the road and back.
const WAIT_SECONDS: f64 = 240.0;
/// The longest the ride may take, in seconds.
const RIDE_SECONDS: f64 = 90.0;
/// The longest it may take until one of the townspeople has ridden, in
/// seconds.
const TOWN_SECONDS: f64 = 900.0;
/// How far from the stop they asked for someone may be let off, in metres.
const OFF_WITHIN_M: f64 = 9.0;
/// How far from the edge of the road they may be let off, in metres.
const OFF_BESIDE_M: f64 = 3.0;

/// The number of the line of the second check, and between which places it goes, in metres
/// north of the start.
const LINE: u8 = 28;
const LINE_NORTH_M: (f64, f64) = (-10.0, 220.0);

/// What the check of buses measured.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BusReport {
    /// How far the ride went, in metres.
    pub rode_m: f64,
    /// The fastest the bus went on the way, in metres per second.
    pub top_speed_m_s: f64,
    /// How many times a bus has set off from a stop.
    pub stops: u32,
    /// How many times one of the townspeople has got on a bus, and off one.
    pub townspeople: (u32, u32),
    /// How many frames the session took.
    pub frames: u32,
}

/// How far from the road the wheels of what drives on it may be, in metres.
const WHEELS_OFF_M: f64 = 0.1;

fn traffic(session: &Session) -> TrafficWatch {
    session
        .simulation
        .server()
        .and_then(|server| server.world().resource::<TrafficWatch>())
        .copied()
        .unwrap_or_default()
}

fn riding(session: &Session) -> RiderWatch {
    session
        .simulation
        .server()
        .and_then(|server| server.world().resource::<RiderWatch>())
        .copied()
        .unwrap_or_default()
}

/// Waits for a bus, rides it and gets off, on the adapter `physics` makes,
/// and reports how it went or what went wrong.
pub fn check_bus(physics: impl Fn() -> Box<dyn PhysicsPort>) -> Result<BusReport, String> {
    let mut coast = Coast::new()?;
    coast.bus_road = true;
    let mut session = Session::start(physics(), coast, |config| {
        config.set_local_hour(12.0);
        for (rule, value) in [
            ("time.fixed_hour", 12.0),
            ("traffic.density", 1.0),
            ("traffic.stops_per_bus", 1.0),
        ] {
            let _ = config.rules.set(rule, value);
        }
    })?;
    let stood = session.until("standing on the ground", 20.0, |m| m.activity == OnFoot)?;
    // To where the door of a bus at the stop will be.
    let edge_m = BUS_ROAD_EAST_M + f64::from(BUS_ROAD_WIDTH_M) * 0.5;
    let (east_m, north_m) = (edge_m + 1.0, BUS_STOPS_NORTH_M[0] - 1.0);
    session.set(|input| {
        input.forward = 1.0;
        input.heading_rad = east_m.atan2(north_m) as f32;
    });
    session.until("walking to the bus stop", 20.0, |m| {
        m.distance_m(&stood) >= east_m.hypot(north_m) - 0.5
    })?;
    session.set(|input| input.forward = 0.0);
    let mut waited_s = 0.0;
    while !session.status().prompt.contains("get on the bus") {
        expect(waited_s < WAIT_SECONDS, || {
            format!("no bus came: {:?}", traffic(&session))
        })?;
        session.run("waiting for a bus", 0.5)?;
        waited_s += 0.5;
    }
    session.set(|input| input.use_presses += 1);
    let on = session.until("getting on the bus", 1.0, |m| m.activity == OnBus)?;
    let mut top_speed_m_s: f64 = 0.0;
    session.until("the bus setting off", 30.0, |m| m.distance_m(&on) > 20.0)?;
    session.set(|input| input.use_presses += 1);
    let off = session.until("riding to the next stop", RIDE_SECONDS, |m| {
        top_speed_m_s = top_speed_m_s.max(m.speed_m_s);
        m.activity == OnFoot
    })?;
    let stood = session.run("standing where the bus was", 1.0)?;
    let off_m = session.furthest_off_the_road_m();
    expect(
        off_m.is_some_and(|off_m| off_m.abs() < WHEELS_OFF_M),
        || format!("what drives should stand on the road: {off_m:?} m over it"),
    )?;
    // The townspeople take the bus too.
    let mut riders = riding(&session);
    let mut watched_s = 0.0;
    while riders.got_on == 0 || riders.got_off == 0 {
        expect(watched_s < TOWN_SECONDS, || {
            format!(
                "nobody else took the bus: {riders:?} {:?}",
                traffic(&session)
            )
        })?;
        session.run("the townspeople riding", 1.0)?;
        watched_s += 1.0;
        riders = riding(&session);
    }
    let watch = traffic(&session);
    let report = BusReport {
        rode_m: off.distance_m(&on),
        top_speed_m_s,
        stops: watch.bus_stops,
        townspeople: (riders.got_on, riders.got_off),
        frames: session.frames,
    };
    expect(
        (off.north_m - BUS_STOPS_NORTH_M[1]).abs() < OFF_WITHIN_M
            && (0.0..OFF_BESIDE_M).contains(&(off.east_m - edge_m)),
        || format!("they were let off in the wrong place: {off:?}"),
    )?;
    expect(stood.activity == OnFoot && stood.health > 0.99, || {
        format!("they should stand unhurt by the road: {stood:?}")
    })?;
    expect(watch.got_on_bus == 1 && watch.got_off_bus == 1, || {
        format!("one ride was taken: {watch:?}")
    })?;
    Ok(report)
}

/// What the check of bus lines saw.
#[derive(Debug, Clone, PartialEq)]
pub struct BusLineReport {
    /// What somebody who waited at the stop read.
    pub at_the_stop: String,
    /// What they read at the door and on the bus.
    pub at_the_door: String,
    /// See `at_the_door`.
    pub aboard: String,
    /// How long they waited, in seconds.
    pub waited_s: f64,
}

/// Waits at a stop of a bus line on a road without other buses, and reports what is said of
/// the bus that comes, or what went wrong.
pub fn check_bus_line(physics: impl Fn() -> Box<dyn PhysicsPort>) -> Result<BusLineReport, String> {
    let mut coast = Coast::new()?;
    coast.bus_road = true;
    let way: Vec<_> = [LINE_NORTH_M.0, LINE_NORTH_M.1]
        .map(|north_m| {
            let at = coast.place(BUS_ROAD_EAST_M, north_m);
            Geodetic::new(at.latitude_rad, at.longitude_rad, 0.0).to_ecef()
        })
        .to_vec();
    let ends = ["Beach".to_owned(), "Hills".to_owned()];
    let line = BusLine::new(LINE, ends, way).ok_or("the line has no length")?;
    let mut session = Session::start(physics(), coast, |config| {
        config.set_local_hour(12.0);
        config.bus_lines = vec![line.clone()];
        for (rule, value) in [
            ("time.fixed_hour", 12.0),
            // So few that none is on the road by itself.
            ("traffic.density", 1.0),
            ("traffic.stops_per_bus", 1.0e6),
        ] {
            let _ = config.rules.set(rule, value);
        }
    })?;
    let stood = session.until("standing on the ground", 20.0, |m| m.activity == OnFoot)?;
    let edge_m = BUS_ROAD_EAST_M + f64::from(BUS_ROAD_WIDTH_M) * 0.5;
    let (east_m, north_m) = (edge_m + 1.0, BUS_STOPS_NORTH_M[1] - 1.0);
    session.set(|input| {
        input.forward = 1.0;
        input.heading_rad = east_m.atan2(north_m) as f32;
    });
    session.until("walking to the bus stop", 200.0, |m| {
        m.distance_m(&stood) >= east_m.hypot(north_m) - 0.5
    })?;
    session.set(|input| input.forward = 0.0);
    session.run("reading the stop", 1.0)?;
    let at_the_stop = session.status().prompt.clone();
    let mut waited_s = 0.0;
    while !session.status().prompt.contains("get on the bus") {
        expect(waited_s < WAIT_SECONDS, || {
            format!("no bus came: {:?}", traffic(&session))
        })?;
        session.run("waiting for a bus", 0.5)?;
        waited_s += 0.5;
    }
    let at_the_door = session.status().prompt.clone();
    session.set(|input| input.use_presses += 1);
    session.until("getting on the bus", 1.0, |m| m.activity == OnBus)?;
    session.run("riding", 1.0)?;
    let report = BusLineReport {
        at_the_stop,
        at_the_door,
        aboard: session.status().prompt.clone(),
        waited_s,
    };
    let says = |text: &str| text.contains("28 to Hills") || text.contains("28 to Beach");
    expect(
        report.at_the_stop.contains("28 to Hills")
            && says(&report.at_the_door)
            && says(&report.aboard),
        || format!("the line should be named: {report:?}"),
    )?;
    Ok(report)
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_null::NullPhysics;

    #[test]
    fn a_bus_of_its_line_comes_for_somebody_who_waits() {
        let report = check_bus_line(|| Box::new(NullPhysics::new())).unwrap();
        assert!(report.waited_s < 180.0, "{report:?}");
    }

    #[test]
    fn a_player_rides_a_bus_from_stop_to_stop() {
        let report = check_bus(|| Box::new(NullPhysics::new())).unwrap();
        assert!(report.rode_m > 80.0, "{report:?}");
        assert!(report.townspeople.1 > 0, "{report:?}");
        assert!(report.top_speed_m_s > 6.0, "{report:?}");
    }
}
