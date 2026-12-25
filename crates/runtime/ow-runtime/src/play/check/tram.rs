//! The headless check of trams: one comes along its track and brakes for
//! someone who stands on it, stops at the end of the line, takes them on,
//! goes back by the other track and lets them off at the next stop. A road
//! with cars and buses on it crosses the tracks.

use super::{Coast, Session, TRACKS_NORTH_M, TRAM_STOPS_EAST_M, expect};
use crate::play::TramWatch;
use ow_port_physics::PhysicsPort;
use ow_session::PlayerActivity::{OnBus, OnFoot};

/// Where on the track the player stands, in metres east of the start.
const STANDS_EAST_M: f64 = 2.0;
/// Where they wait for the tram: how far along the track from the middle of
/// where it stops, by a door, and how far beside the track, in metres.
const DOOR_M: (f64, f64) = (5.4, 2.4);
/// The longest a tram may be in coming, in seconds.
const WAIT_SECONDS: f64 = 150.0;
/// The longest the ride may take, in seconds.
const RIDE_SECONDS: f64 = 180.0;
/// How far from the player the middle of the first half of the tram is when
/// it has stopped for them, in metres: half its length and a gap.
const STOPS_FROM_M: (f64, f64) = (8.0, 20.0);
/// How far from the stop they asked for they may be let off, along the track
/// and beside it, in metres.
const OFF_WITHIN_M: (f64, f64) = (30.0, 4.0);
/// The farthest a tram may move in a tick, in metres.
const STEP_MOST_M: f64 = 1.0;

/// What the check of trams measured.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TramReport {
    /// How far from the player the middle of the first half of the tram was
    /// when it had stopped for them, in metres.
    pub stopped_from_m: f64,
    /// How far the ride went, in metres.
    pub rode_m: f64,
    /// The fastest the tram went on the way, in metres per second.
    pub top_speed_m_s: f64,
    /// What the trams did meanwhile.
    pub watch: TramWatch,
    /// How many frames the session took.
    pub frames: u32,
}

fn trams(session: &Session) -> TramWatch {
    session
        .simulation
        .server()
        .and_then(|server| server.world().resource::<TramWatch>())
        .copied()
        .unwrap_or_default()
}

/// Walks to a place given in metres east and north of the start.
fn walk_to(session: &mut Session, what: &str, to: (f64, f64)) -> Result<(), String> {
    for _ in 0..(40.0 * super::RATE_HZ) as u32 {
        let Some(moment) = session.step()? else {
            continue;
        };
        let (east, north) = (to.0 - moment.east_m, to.1 - moment.north_m);
        if east.hypot(north) < 0.4 {
            session.set(|input| input.forward = 0.0);
            return Ok(());
        }
        session.set(|input| {
            input.forward = 1.0;
            input.heading_rad = east.atan2(north) as f32;
        });
    }
    Err(format!("{what} took too long"))
}

/// Stops a tram, waits for it, rides it and gets off, on the adapter
/// `physics`, and reports how it went or what went wrong.
pub fn check_tram(physics: Box<dyn PhysicsPort>) -> Result<TramReport, String> {
    let mut coast = Coast::new()?;
    coast.bus_road = true;
    coast.tram_tracks = true;
    let mut session = Session::start(physics, coast, |config| {
        config.set_local_hour(12.0);
        for (rule, value) in [
            ("time.fixed_hour", 12.0),
            ("traffic.density", 2.0),
            ("trams.every_s", 60.0),
            ("conflict.enabled", 0.0),
            ("ecology.plants", 0.0),
        ] {
            let _ = config.rules.set(rule, value);
        }
    })?;
    session.until("standing on the ground", 20.0, |m| m.activity == OnFoot)?;
    let on_track = (STANDS_EAST_M, TRACKS_NORTH_M.0);
    walk_to(&mut session, "walking to the track", on_track)?;
    let mut waited_s = 0.0;
    let stopped_from_m = loop {
        let watch = trams(&session);
        let away_m = watch.first.map_or(f64::INFINITY, |first| {
            let here = session.coast.place(on_track.0, on_track.1);
            first.to_ecef().distance(here.to_ecef())
        });
        if away_m < STOPS_FROM_M.1 && watch.first_speed_m_s < 0.05 {
            break away_m;
        }
        expect(waited_s < WAIT_SECONDS, || {
            format!("no tram stopped for someone on the track: {away_m:.1} m, {watch:?}")
        })?;
        session.run("standing on the track", 0.5)?;
        waited_s += 0.5;
    };
    let met = session.run("standing before a tram", 3.0)?;
    expect(met.health > 0.99 && stopped_from_m > STOPS_FROM_M.0, || {
        format!("the tram should stop short of them: {stopped_from_m:.1} m, {met:?}")
    })?;
    let door = (TRAM_STOPS_EAST_M[0] + DOOR_M.0, on_track.1 - DOOR_M.1);
    // Off the track first, and then along it.
    walk_to(&mut session, "stepping off the track", (on_track.0, door.1))?;
    walk_to(&mut session, "walking to the stop", door)?;
    waited_s = 0.0;
    while !session.status().prompt.contains("get on the tram") {
        expect(waited_s < WAIT_SECONDS, || {
            format!("no tram stopped at the stop: {:?}", trams(&session))
        })?;
        session.run("waiting for a tram", 0.5)?;
        waited_s += 0.5;
    }
    session.set(|input| input.use_presses += 1);
    let on = session.until("getting on the tram", 1.0, |m| m.activity == OnBus)?;
    session.until("the tram going back", RIDE_SECONDS, |m| {
        m.distance_m(&on) > 20.0
    })?;
    session.set(|input| input.use_presses += 1);
    let mut top_speed_m_s: f64 = 0.0;
    let off = session.until("riding to the next stop", RIDE_SECONDS, |m| {
        top_speed_m_s = top_speed_m_s.max(m.speed_m_s);
        m.activity == OnFoot
    })?;
    let stood = session.run("standing where the tram was", 1.0)?;
    let watch = trams(&session);
    expect(
        (off.east_m - TRAM_STOPS_EAST_M[1]).abs() < OFF_WITHIN_M.0
            && (off.north_m - TRACKS_NORTH_M.1).abs() < OFF_WITHIN_M.1,
        || format!("they were let off in the wrong place: {off:?}"),
    )?;
    expect(stood.activity == OnFoot && stood.health > 0.99, || {
        format!("they should stand unhurt by the track: {stood:?}")
    })?;
    expect(
        watch.turned_back >= 1 && (watch.got_on, watch.got_off) == (1, 1),
        || format!("one ride was taken, from the end of the line: {watch:?}"),
    )?;
    expect(
        watch.met_cars == 0 && watch.largest_step_m < STEP_MOST_M,
        || format!("a tram went into a car, or jumped: {watch:?}"),
    )?;
    Ok(TramReport {
        stopped_from_m,
        rode_m: off.distance_m(&on),
        top_speed_m_s,
        watch,
        frames: session.frames,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_null::NullPhysics;

    #[test]
    fn a_tram_stops_for_a_player_and_takes_them_to_the_next_stop() {
        let report = check_tram(Box::new(NullPhysics::new())).unwrap();
        assert!(report.rode_m > 200.0, "{report:?}");
        assert!(report.top_speed_m_s > 12.0, "{report:?}");
    }
}
