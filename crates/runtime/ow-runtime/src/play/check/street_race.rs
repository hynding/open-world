//! The headless check of a race through the streets.
//!
//! On its morning barriers stand where other roads come in, no car is left in the street, and
//! runners go down it and back on its other side. The player joins them at the line, runs to the
//! turn and home, and is told their place and paid. On another day cars drive there.

use super::sound::heard_in;
use super::strike::resource;
use super::traversal::walk_to;
use super::{BUS_ROAD_EAST_M, BUS_ROAD_WIDTH_M, Coast, Session, expect};
use crate::play::{StreetCourse, StreetRaceWatch};
use ow_port_physics::PhysicsPort;
use ow_session::{Appearance, PlayerActivity, StandIn};
use ow_sound::NoiseKind;

/// From where to where north of the start the street is closed, in metres.
const COURSE_NORTH_M: (f64, f64) = (0.0, 150.0);
/// How long the roads are watched for cars, in seconds, and how long those who were in the
/// street have to leave it.
const WATCHED_S: u32 = 60;
const LEAVES_S: f64 = 40.0;
/// How far from the middle of the street the player runs, in metres.
const KEEPS_RIGHT_M: f64 = 2.5;
/// How many seconds a day has.
const DAY_S: f64 = 86_400.0;

/// What the check of a race through the streets measured.
#[derive(Debug, Clone, PartialEq)]
pub struct StreetRaceReport {
    /// How many runners were near the player.
    pub runners: usize,
    /// How many stood and watched.
    pub watching: usize,
    /// How many barriers stood there.
    pub barriers: usize,
    /// How many cars were seen in the street on another day, and while it was closed, counted
    /// once a second.
    pub cars: (usize, usize),
    /// What the player was told at the end.
    pub told: String,
    /// What they were paid, in cents.
    pub paid_cents: i64,
}

/// How many cars drive in the closed part of the street.
fn cars_in_street(session: &Session) -> usize {
    let Some(server) = session.simulation.server() else {
        return 0;
    };
    let world = server.world();
    let drives = |look: &Appearance| {
        matches!(
            look,
            Appearance::Figure {
                kind: StandIn::Car | StandIn::Bus,
                ..
            }
        )
    };
    let places: Vec<_> = world
        .iter::<Appearance>()
        .filter(|(_, look)| drives(look))
        .filter_map(|(entity, _)| world.get::<ow_math::Transform>(entity))
        .map(|transform| ow_geo::Geodetic::from_ecef(transform.translation))
        .collect();
    let half_m = f64::from(BUS_ROAD_WIDTH_M) * 0.5;
    let is_in = |(east_m, north_m): &(f64, f64)| {
        (east_m - BUS_ROAD_EAST_M).abs() < half_m
            && (COURSE_NORTH_M.0..COURSE_NORTH_M.1).contains(north_m)
    };
    session
        .around(&places)
        .iter()
        .filter(|at| is_in(at))
        .count()
}

/// Runs a race through the streets with the adapter `physics` makes and reports what came of
/// it, or says what went wrong.
pub fn check_street_race(
    physics: impl Fn() -> Box<dyn PhysicsPort>,
) -> Result<StreetRaceReport, String> {
    let start = |is_held: bool| {
        let mut coast = Coast::new()?;
        coast.bus_road = true;
        let middle = [COURSE_NORTH_M.0, COURSE_NORTH_M.1]
            .map(|north_m| coast.place(BUS_ROAD_EAST_M, north_m))
            .to_vec();
        let mut session = Session::start(physics(), coast, |config| {
            config.street_courses = vec![StreetCourse {
                name: "Shore Road".to_owned(),
                middle: middle.clone(),
                half_wide_m: f64::from(BUS_ROAD_WIDTH_M) * 0.5,
            }];
            // 1 January 1970 was a Thursday, and it is a Sunday that is wanted.
            let day = (config.start_time.unix_seconds / DAY_S).floor() as i64;
            let ahead = (3 - day).rem_euclid(7);
            config.start_time = config.start_time.plus_seconds(ahead as f64 * DAY_S);
            for (rule, value) in [
                ("street_race.enabled", f64::from(u8::from(is_held))),
                ("street_race.every_weeks", 1.0),
                ("street_race.weather", 0.0),
                ("street_race.slowest_m_s", 3.0),
                ("traffic.density", 1.5),
                ("traffic.parked_share", 0.0),
                ("rescue.calls_an_hour", 0.0),
                ("time.fixed_hour", 9.0),
            ] {
                let _ = config.rules.set(rule, value);
            }
        })?;
        session.until("standing on the ground", 20.0, |m| {
            m.activity == PlayerActivity::OnFoot
        })?;
        session.run("cars leaving the street", LEAVES_S)?;
        Ok::<Session, String>(session)
    };
    let watch_cars = |session: &mut Session| {
        let mut cars = 0;
        for _ in 0..WATCHED_S {
            session.run("looking for cars", 1.0)?;
            cars += cars_in_street(session);
        }
        Ok::<usize, String>(cars)
    };
    let mut other = start(false)?;
    let usual = watch_cars(&mut other)?;
    drop(other);
    let mut session = start(true)?;
    let closed = watch_cars(&mut session)?;
    expect(usual > 0 && closed == 0, || {
        format!("{usual} cars were in the street on another day, and {closed} while it was closed")
    })?;
    let watch: StreetRaceWatch = resource(&session);
    expect(
        watch.is_on && watch.runners.len() >= 10 && !watch.barriers.is_empty(),
        || format!("there is no race: {watch:?}"),
    )?;
    let (Some(line), Some(turn)) = (watch.line, watch.turn) else {
        return Err("the race has no line".to_owned());
    };
    let places = session.around(&[line, turn]);
    let (line, turn) = (places[0], places[1]);
    let before = session.status().money_cents;
    walk_to(&mut session, "to the line", line, 1.5, 60.0)?;
    session.run("at the line", 1.0)?;
    let prompt = session.status().prompt.clone();
    expect(prompt.contains("run the street race"), || {
        format!("at the line it says {prompt:?}")
    })?;
    session.set(|input| input.use_presses += 1);
    session.run("setting out", 0.3)?;
    // On the right of the street out and on its other side back, for water stands between.
    let out = (turn.0 + KEEPS_RIGHT_M, turn.1);
    walk_to(&mut session, "to the turn", out, 1.5, 120.0)?;
    session.run("at the turn", 0.2)?;
    let over = (turn.0 - KEEPS_RIGHT_M, turn.1);
    walk_to(&mut session, "over the street", over, 1.5, 30.0)?;
    let line = (line.0 - KEEPS_RIGHT_M, line.1 - 6.0);
    walk_to(&mut session, "back to the line", line, 2.0, 120.0)?;
    session.run("home", 0.3)?;
    let status = session.status();
    let (told, paid_cents) = (status.prompt.clone(), status.money_cents - before);
    let done: StreetRaceWatch = resource(&session);
    expect((done.started, done.finished) == (1, 1), || {
        format!("the race was not run: {told:?}")
    })?;
    expect(told.contains("medal"), || format!("they say {told:?}"))?;
    session.run("the medal", 1.5)?;
    heard_in(
        &session,
        &[
            NoiseKind::RaceVoice,
            NoiseKind::MatBeeps,
            NoiseKind::CupTaken,
            NoiseKind::MedalHangs,
        ],
    )?;
    Ok(StreetRaceReport {
        runners: watch.runners.len(),
        watching: watch.watching,
        barriers: watch.barriers.len(),
        cars: (usual, closed),
        told,
        paid_cents,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_null::NullPhysics;

    #[test]
    fn a_street_is_closed_for_a_race_and_a_player_runs_it() {
        let report = check_street_race(|| Box::new(NullPhysics::new())).unwrap();
        assert!(report.watching >= 5, "{report:?}");
    }
}
