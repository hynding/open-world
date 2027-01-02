//! The headless check of officers who follow a player into a building.
//!
//! A player who is looked for stands in a hall on the second storey of a tower of flats. An officer
//! has to come in by the street door, climb the stairs and stop them there. Looked for again, the
//! player takes the lift to a higher storey with no officer near to see where it goes: the officer
//! has to look through the storeys below and find them all the same. In a second session the player
//! takes the lift to the roof before the eyes of an officer, who rides after them; in a third they
//! ride so high that nobody finds them in time, and have got away. On an engine where nothing
//! of a building is solid the officer comes to the hall at the street door.

use super::flats::{block, go, ride, stands_on};
use super::lift::at_the_tower;
use super::sound::said;
use super::strike::resource;
use super::town::{choice_for, choose};
use super::{Session, expect};
use crate::play::{LawWatch, Seek};
use ow_built::FlatsStorey;
use ow_port_physics::PhysicsPort;
use ow_sound::NoiseKind;

/// How long an officer may take to come to the player and to find them, in seconds.
const COMES_WITHIN_S: f64 = 90.0;
const FINDS_WITHIN_S: f64 = 170.0;
/// How often it is looked where the officers are, in seconds.
const LOOKS_EVERY_S: f64 = 0.25;
/// How far off a floor an officer on it is, in metres.
const ON_FLOOR_M: f64 = 0.3;
/// How far up or down an officer stops somebody, from the stairs, in metres.
const REACHES_M: f64 = 1.1;
/// The storey that the lift is taken to, counted from the street from 1.
const RIDES_TO: usize = 4;
/// The one on which nobody finds the player in time.
const HIDES_ON: usize = 9;

/// What the check of officers inside a building measured.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct FollowedInReport {
    /// How long the officer took from the street to the player upstairs, in seconds.
    pub came_s: f64,
    /// How long the next took to find them higher up, in seconds.
    pub found_s: f64,
    /// How many storeys that one stood on meanwhile.
    pub storeys_looked: usize,
    /// How far from the player the officer stood who rode to the roof after them, in metres.
    pub on_roof_m: f64,
    /// How long the officers looked who did not find them, in seconds.
    pub lost_s: f64,
    /// How many frames the sessions took.
    pub frames: u32,
}

/// Has the law look for the player until an officer stops them. Returns how long that took, in
/// seconds, and how high the officers came, by turns, in metres.
fn until_stopped(session: &mut Session, within_s: f64) -> Result<(f64, Vec<f64>), String> {
    let before = resource::<LawWatch>(session).stopped;
    seek(session)?;
    let (mut waited_s, mut heights) = (0.0, Vec::new());
    loop {
        session.run("an officer coming", LOOKS_EVERY_S)?;
        waited_s += LOOKS_EVERY_S;
        let watch: LawWatch = resource(session);
        heights.extend(watch.officers.iter().map(|at| at.height_m));
        if watch.stopped > before {
            return Ok((waited_s, heights));
        }
        expect(waited_s < within_s && watch.lost == 0, || {
            let around = session.around(&watch.officers);
            format!("nobody came to the player in {waited_s} s: {around:?}, {watch:?}")
        })?;
    }
}

/// Starts before the tower of flats and opens its street door.
fn in_the_tower(physics: Box<dyn PhysicsPort>, more: &[(&str, f64)]) -> Result<Session, String> {
    let usual = [
        ("time.fixed_hour", 14.0),
        ("daily.homes", 0.0),
        ("emergency.calls_an_hour", 0.0),
        ("law.officer_from_m", 40.0),
    ];
    let rules: Vec<(&str, f64)> = usual.iter().chain(more).copied().collect();
    let (mut session, _) = at_the_tower(physics, true, &rules)?;
    session.set(|input| input.use_presses += 1);
    session.run("reading the list", 0.2)?;
    let line = choice_for(&session.status(), "Go in")?;
    choose(&mut session, line)?;
    session.run("the street door opening", 1.5)?;
    let hall = lowest(&session)?.middle;
    go(&mut session, "going into the hall", hall, 0.3)?;
    Ok(session)
}

fn lowest(session: &Session) -> Result<FlatsStorey, String> {
    let storeys = block(session)?.inside.storeys;
    storeys.into_iter().next().ok_or("no storey".to_owned())
}

fn seek(session: &mut Session) -> Result<(), String> {
    let server = session.simulation.server_mut().ok_or("no server half")?;
    server.world_mut().insert_resource(Seek);
    session.run("the law taking notice", 0.5)?;
    Ok(())
}

/// Rides to the roof before the eyes of an officer who cannot get hold of the player. Returns how
/// near to them the officer comes up there, in metres.
fn followed_to_roof(session: &mut Session) -> Result<f64, String> {
    seek(session)?;
    let mut waited_s = 0.0;
    while !resource::<LawWatch>(session).is_seen {
        session.run("an officer coming in", LOOKS_EVERY_S)?;
        waited_s += LOOKS_EVERY_S;
        expect(waited_s < COMES_WITHIN_S, || "nobody came".to_owned())?;
    }
    ride(session, 0, "The roof")?;
    let top_m = block(session)?.inside.storeys.last().map(|it| it.ceiling_m);
    let top_m = top_m.ok_or("no storey")?;
    let up = session.until("riding to the roof", 60.0, |m| m.height_m > top_m)?;
    let mut waited_s = 0.0;
    loop {
        session.run("the officer riding after", LOOKS_EVERY_S)?;
        waited_s += LOOKS_EVERY_S;
        let watch: LawWatch = resource(session);
        let around = session.around(&watch.officers);
        let above = watch.officers.iter().zip(around);
        let nearest_m = above
            .filter(|(at, _)| at.height_m > top_m)
            .map(|(_, at)| (at.0 - up.east_m).hypot(at.1 - up.north_m))
            .fold(f64::INFINITY, f64::min);
        if nearest_m.is_finite() {
            return Ok(nearest_m);
        }
        expect(waited_s < FINDS_WITHIN_S && watch.lost == 0, || {
            format!("no officer came to the roof: {watch:?}")
        })?;
    }
}

/// Rides far up before anybody is there and waits. Returns how long the officers looked, in
/// seconds.
fn gets_away(session: &mut Session) -> Result<f64, String> {
    seek(session)?;
    let storeys = block(session)?.inside.storeys;
    let to = storeys.len().min(HIDES_ON);
    ride(session, 0, &format!("Floor {to}"))?;
    let floor_m = storeys.get(to - 1).map_or(0.0, |it| it.floor_m);
    session.until("riding far up", 60.0, |m| m.height_m > floor_m - 0.5)?;
    let mut waited_s = 0.0;
    loop {
        session.run("the officers looking", LOOKS_EVERY_S)?;
        waited_s += LOOKS_EVERY_S;
        let watch: LawWatch = resource(session);
        if watch.lost == 1 {
            expect(watch.went_in == 1 && watch.officers.is_empty(), || {
                format!("nobody went in to look, or they stay: {watch:?}")
            })?;
            return Ok(waited_s);
        }
        expect(waited_s < FINDS_WITHIN_S && watch.stopped == 0, || {
            format!("the player did not get away: {watch:?}")
        })?;
    }
}

/// Is followed into a tower of flats on the adapter `physics` makes, and reports how that went,
/// or says what went wrong.
pub fn check_followed_in(
    physics: impl Fn() -> Box<dyn PhysicsPort>,
) -> Result<FollowedInReport, String> {
    let is_solid = physics().capabilities().triangle_meshes;
    let mut session = in_the_tower(physics(), &[])?;
    let inside = block(&session)?.inside;
    let floor_m = |storey: usize| inside.storeys.get(storey).map_or(0.0, |it| it.floor_m);
    if !is_solid {
        let (came_s, _) = until_stopped(&mut session, COMES_WITHIN_S)?;
        return Ok(FollowedInReport {
            came_s,
            frames: session.frames,
            ..FollowedInReport::default()
        });
    }
    for turn in &lowest(&session)?.way_up {
        go(&mut session, "climbing the stairs", *turn, 0.25)?;
    }
    stands_on(&mut session, floor_m(1), "standing upstairs")?;
    let is_on = |height_m: &f64, storey: usize| (height_m - floor_m(storey)).abs() < ON_FLOOR_M;
    let is_by = |height_m: f64, storey: usize| (height_m - floor_m(storey)).abs() < REACHES_M;
    let (came_s, heights) = until_stopped(&mut session, COMES_WITHIN_S)?;
    let last = heights.last().copied().unwrap_or_default();
    let watch: LawWatch = resource(&session);
    expect(is_by(last, 1) && watch.went_in == 1, || {
        format!("the officer who stopped the player stood at {last:.2} m: {watch:?}")
    })?;
    session.run("the officer leaving", 8.0)?;

    // Up and away. The officer is sent to where the player was seen last.
    seek(&mut session)?;
    ride(&mut session, 1, &format!("Floor {RIDES_TO}"))?;
    let top_m = floor_m(RIDES_TO - 1);
    session.until("riding up", 25.0, |m| m.height_m > top_m - 0.5)?;
    session.run("the doors opening", 1.6)?;
    let hall = inside.storeys.get(RIDES_TO - 1).ok_or("no hall")?;
    go(&mut session, "getting out", hall.before_lift, 0.3)?;
    let (found_s, heights) = until_stopped(&mut session, FINDS_WITHIN_S)?;
    let storeys = 0..inside.storeys.len();
    let storeys = storeys.filter(|storey| heights.iter().any(|it| is_on(it, *storey)));
    let last = heights.last().copied().unwrap_or_default();
    let mut report = FollowedInReport {
        came_s,
        found_s,
        storeys_looked: storeys.count(),
        frames: session.frames,
        ..FollowedInReport::default()
    };
    expect(
        report.storeys_looked >= RIDES_TO - 1 && is_by(last, RIDES_TO - 1),
        || format!("the player was not found on their storey: {report:?}"),
    )?;
    drop(session);
    let mut session = in_the_tower(physics(), &[("law.reach_m", -1.0)])?;
    report.on_roof_m = followed_to_roof(&mut session)?;
    report.frames += session.frames;
    drop(session);
    let mut session = in_the_tower(
        physics(),
        &[("law.search_seconds", 12.0), ("law.officer_from_m", 90.0)],
    )?;
    report.lost_s = gets_away(&mut session)?;
    report.frames += session.frames;
    let heard = said(&session, NoiseKind::Shout);
    expect(heard >= 1, || "no officer shouted".to_owned())?;
    Ok(report)
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_null::NullPhysics;

    #[test]
    fn an_officer_comes_to_a_player_in_a_hall() {
        let report = check_followed_in(|| Box::new(NullPhysics::new())).unwrap();
        assert!(report.came_s > 3.0, "{report:?}");
    }
}
