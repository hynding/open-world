//! The headless check of trains: one comes along its track past a road whose
//! gates close for it, stops at a station, takes a player on and lets them off
//! at the next. The player then drives it on, over points to the other track,
//! stops it and gets out.

use super::sound::said;
use super::{Coast, Moment, RAILWAY_STOPS_EAST_M, Session, TRACKS_NORTH_M, expect};
use crate::play::RailwayWatch;
use ow_port_physics::PhysicsPort;
use ow_session::PlayerActivity::{DrivingTrain, OnBus, OnFoot};
use ow_sound::NoiseKind;

/// How far beside the middle of the track whoever waits for a train stands,
/// in metres.
const ASIDE_M: f64 = 2.9;
/// The longest a train may be in coming, a ride and a walk along the train may
/// take, in seconds.
const WAIT_SECONDS: f64 = 240.0;
const RIDE_SECONDS: f64 = 120.0;
const WALK_SECONDS: f64 = 60.0;
/// How far from the middle of the station they may be let off, along the
/// track and beside it, in metres.
const OFF_WITHIN_M: (f64, f64) = (75.0, 5.0);
/// How far ahead of the middle of the first car the door of its cab is, in
/// metres.
const CAB_AHEAD_M: f64 = 7.0;
/// They run as long as they are farther than this from where they go, in
/// metres.
const RUNS_FROM_M: f64 = 4.0;
/// How fast the player has the train go at least before they brake, in metres
/// per second.
const DRIVES_M_S: f64 = 4.0;
/// How near the middle of the other track they are when they have crossed to
/// it, in metres.
const ON_TRACK_M: f64 = 1.2;
/// The farthest a train may move in a tick, in metres.
const STEP_MOST_M: f64 = 1.0;

/// How much of the way they face lies along the tracks at least, 0 to 1.
const ALONG_AT_LEAST: f64 = 0.95;

/// What the check of trains measured.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RailwayReport {
    /// How far the player rode, in metres.
    pub rode_m: f64,
    /// How far they drove, in metres.
    pub drove_m: f64,
    /// The fastest the train went while they drove it, in metres per second.
    pub top_speed_m_s: f64,
    /// The most gates that were closed at once.
    pub gates_closed: usize,
    /// What the trains did meanwhile.
    pub watch: RailwayWatch,
    /// How many frames the session took.
    pub frames: u32,
}

fn trains(session: &Session) -> RailwayWatch {
    super::strike::resource(session)
}

/// Walks to a place that may move, given in metres east and north of the
/// start, until `is_there` says so.
fn walk(
    session: &mut Session,
    what: &str,
    to: impl Fn(&Session) -> Option<(f64, f64)>,
    is_there: impl Fn(&Session, f64) -> bool,
) -> Result<(), String> {
    for _ in 0..(WALK_SECONDS * super::RATE_HZ) as u32 {
        let Some(moment) = session.step()? else {
            continue;
        };
        let Some(to) = to(session) else {
            continue;
        };
        let (east, north) = (to.0 - moment.east_m, to.1 - moment.north_m);
        if is_there(session, east.hypot(north)) {
            session.set(|input| {
                input.forward = 0.0;
                input.sprint = false;
            });
            return Ok(());
        }
        session.set(|input| {
            input.forward = 1.0;
            input.heading_rad = east.atan2(north) as f32;
            input.sprint = east.hypot(north) > RUNS_FROM_M;
        });
    }
    let ended = session.step()?;
    Err(format!(
        "{what} took too long: {ended:?}, {:?}, {:?}",
        session.status().prompt,
        trains(session)
    ))
}

/// Whoever is on a train faces the way it goes, which is along the tracks from west to east,
/// though they look across them: the camera keeps behind where they face.
fn faces_along(session: &mut Session) -> Result<(), String> {
    let mut looks_rad = 0.0;
    session.set(|input| looks_rad = std::mem::replace(&mut input.heading_rad, 0.0));
    session.run("looking out to the side", 0.3)?;
    let (before, faces_rad) = (session.step()?, session.facing_rad());
    let along = faces_rad.sin().abs();
    session.set(|input| input.heading_rad = looks_rad);
    session.run("looking ahead again", 0.2)?;
    expect(along > ALONG_AT_LEAST, || {
        format!("they face {faces_rad:.2} rad on a train that goes east: {before:?}")
    })
}

/// Rides a train from one station to the next and drives it on from there, on
/// the adapter `physics`, and reports how it went or what went wrong.
pub fn check_railway(physics: Box<dyn PhysicsPort>) -> Result<RailwayReport, String> {
    let mut coast = Coast::new()?;
    coast.bus_road = true;
    coast.railway = true;
    let mut session = Session::start(physics, coast, |config| {
        config.set_local_hour(12.0);
        for (rule, value) in [
            ("time.fixed_hour", 12.0),
            ("traffic.density", 2.0),
            ("railway.every_s", 100.0),
            ("railway.freight_share", 0.0),
            ("railway.stands_s", 60.0),
            ("conflict.enabled", 0.0),
            ("ecology.plants", 0.0),
        ] {
            let _ = config.rules.set(rule, value);
        }
    })?;
    session.until("standing on the ground", 20.0, |m| m.activity == OnFoot)?;
    let stops = RAILWAY_STOPS_EAST_M.map(|east_m| session.coast.next_tile_east_m() + east_m);
    let platform_north_m = TRACKS_NORTH_M.0 - ASIDE_M;
    let door = (stops[0], platform_north_m);
    walk(
        &mut session,
        "walking to the station",
        |_| Some(door),
        |_, away_m| away_m < 0.4,
    )?;

    let mut gates_closed = 0;
    let mut waited_s = 0.0;
    while !session.status().prompt.contains("get on the train") {
        expect(waited_s < WAIT_SECONDS, || {
            format!("no train stopped at the station: {:?}", trains(&session))
        })?;
        let watch = trains(&session);
        gates_closed = gates_closed.max(watch.gates.1);
        // Along the platform to the nearest door of one that stands there.
        session.run("waiting for a train", 0.5)?;
        waited_s += 0.5;
        if waited_s > 1.0 && watch.at_stations > 0 {
            session.set(|input| {
                input.forward = 0.6;
                input.heading_rad = std::f32::consts::FRAC_PI_2;
            });
        }
    }
    session.set(|input| {
        input.forward = 0.0;
        input.use_presses += 1;
    });
    let on = session.until("getting on the train", 1.0, |m| m.activity == OnBus)?;
    session.until("the train going on", RIDE_SECONDS, |m| {
        m.distance_m(&on) > 20.0
    })?;
    faces_along(&mut session)?;
    session.set(|input| input.use_presses += 1);
    let off = session.until("riding to the next station", RIDE_SECONDS, |m| {
        m.activity == OnFoot
    })?;
    expect(
        (off.east_m - stops[1]).abs() < OFF_WITHIN_M.0
            && (off.north_m - TRACKS_NORTH_M.0).abs() < OFF_WITHIN_M.1,
        || format!("they were let off in the wrong place: {off:?}"),
    )?;

    // Along the platform to the front of the train.
    let front = |session: &Session| {
        let first = session.coast.local(trains(session).first?);
        Some((first.0 + CAB_AHEAD_M, first.1 - ASIDE_M))
    };
    walk(&mut session, "walking to the cab", front, |session, _| {
        session.status().prompt.contains("drive the train")
    })?;
    session.set(|input| input.use_presses += 1);
    let took = session.until("taking the controls", 1.0, |m| m.activity == DrivingTrain)?;
    session.set(|input| input.forward = 1.0);
    let mut told = String::new();
    for _ in 0..40 {
        session.run("driving to the points", 0.5)?;
        told.clone_from(&session.status().prompt);
        if told.contains("Points in") {
            break;
        }
    }
    expect(
        told.contains("Points in") && told.contains("set to right"),
        || format!("the driver is told of the points ahead: {told:?}"),
    )?;
    session.set(|input| input.right = -1.0);
    session.run("setting the points", 0.2)?;
    session.set(|input| input.right = 0.0);
    session.run("reading how they are set", 0.2)?;
    told.clone_from(&session.status().prompt);
    expect(told.contains("set to left"), || {
        format!("the points should be set to the other side: {told:?}")
    })?;
    let mut top_speed_m_s: f64 = 0.0;
    let on_other = |m: &Moment| (m.north_m - TRACKS_NORTH_M.1).abs() < ON_TRACK_M;
    session.until("driving over the points", RIDE_SECONDS, |m| {
        top_speed_m_s = top_speed_m_s.max(m.speed_m_s);
        on_other(m)
    })?;
    faces_along(&mut session)?;
    session.set(|input| {
        input.forward = -1.0;
        input.jump = true;
    });
    let stands = session.until("braking", RIDE_SECONDS, |m| m.speed_m_s < 0.05)?;
    session.set(|input| {
        input.forward = 0.0;
        input.jump = false;
        input.use_presses += 1;
    });
    session.until("getting out of the cab", 3.0, |m| m.activity == OnFoot)?;
    let stood = session.run("standing beside the train", 1.0)?;
    expect(stood.activity == OnFoot && stood.health > 0.99, || {
        format!("they should stand unhurt by the track: {stood:?}")
    })?;
    let watch = trains(&session);
    expect(
        top_speed_m_s > DRIVES_M_S && watch.took_controls == 1 && watch.stops >= 2,
        || format!("they drove at {top_speed_m_s:.1} m/s: {watch:?}"),
    )?;
    expect(gates_closed == 2 && watch.gates.0 == 2, || {
        format!("both gates close for a train: {gates_closed}, {watch:?}")
    })?;
    expect(
        watch.met_cars == 0 && watch.met_trains == 0 && watch.largest_step_m < STEP_MOST_M,
        || format!("a train went into something, or jumped: {watch:?}"),
    )?;
    let heard = said(&session, NoiseKind::TrainDoors);
    expect(heard >= 1, || "no doors of a train were heard".to_owned())?;
    Ok(RailwayReport {
        rode_m: off.distance_m(&on),
        drove_m: stands.distance_m(&took),
        top_speed_m_s,
        gates_closed,
        watch,
        frames: session.frames,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_null::NullPhysics;

    #[test]
    fn a_train_is_ridden_and_driven() {
        let report = check_railway(Box::new(NullPhysics::new())).unwrap();
        assert!(
            report.rode_m > 300.0 && report.drove_m > 100.0,
            "{report:?}"
        );
    }
}
