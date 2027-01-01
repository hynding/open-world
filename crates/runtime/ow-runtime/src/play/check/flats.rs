//! The headless check of the flats on the upper floors of a building.
//!
//! A player opens the street door of a tower of flats and stands in its hall. They climb the
//! stairs to the next floor, ring at a flat there and are let in. They call the lift, ride to a
//! higher floor, break the door of a flat there open, and those at home run down the stairs. The
//! lift goes on to the roof. On an engine where nothing of a building is solid the check ends in
//! a flat off the lowest hall.

use super::fixtures::{face, step_to};
use super::lift::at_the_tower;
use super::sound::said;
use super::strike::resource;
use super::town::{choice_for, choose};
use super::{Moment, Session, expect};
use crate::play::{FlatsWatch, OpenFlats, VisitWatch, VisitedHome};
use ow_built::Flat;
use ow_geo::Geodetic;
use ow_math::DVec3;
use ow_port_physics::PhysicsPort;
use ow_session::PlayerActivity;
use ow_sound::NoiseKind;

/// How near a turn on the way the player goes, in metres.
const TURNS_WITHIN_M: f64 = 0.25;
/// How long somebody who rings waits, and how often a player throws themselves against a door
/// at most.
const WAITS_S: f64 = 4.0;
const MOST_SHOVES: u32 = 14;
/// How far off a floor somebody who stands on it may be, in metres.
const ON_FLOOR_M: f64 = 0.12;
/// How many half seconds an offer may be hidden by something said.
const SAID_FOR_STEPS: u32 = 10;
/// The storey that the lift is taken to, counted from the street from 1.
const RIDES_TO: usize = 5;

/// What the check of the flats on upper floors measured.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FlatsReport {
    /// How many storeys and how many flats the tower has.
    pub storeys: usize,
    /// See `storeys`.
    pub flats: usize,
    /// How far the player climbed by the stairs, and how far the lift took them, in metres.
    pub climbed_m: f64,
    /// See `climbed_m`.
    pub rode_m: f64,
    /// Whether they were let out on the roof at the end.
    pub came_to_roof: bool,
    /// How many frames the session took.
    pub frames: u32,
}

pub(super) fn block(session: &Session) -> Result<OpenFlats, String> {
    let blocks = resource::<FlatsWatch>(session).blocks;
    let block = blocks.first().cloned();
    block.ok_or_else(|| "no building of flats stands open".to_owned())
}

/// Where a place is, in metres east and north of the start.
fn spot(session: &Session, at: DVec3) -> (f64, f64) {
    let local = session.frame.to_local(at);
    (local.x, -local.z)
}

/// Turns to a place and goes up to it.
pub(super) fn go(
    session: &mut Session,
    what: &str,
    at: DVec3,
    within_m: f64,
) -> Result<Moment, String> {
    let to = spot(session, at);
    step_to(session, what, to, within_m, 12.0)
}

fn look_at(session: &mut Session, at: DVec3) -> Result<(), String> {
    let (east, north) = spot(session, at);
    let here = session.step()?.ok_or("nobody is there")?;
    face(session, (east - here.east_m).atan2(north - here.north_m))
}

pub(super) fn stands_on(session: &mut Session, floor_m: f64, what: &str) -> Result<Moment, String> {
    let stands = session.run(what, 0.5)?;
    expect(
        stands.activity == PlayerActivity::OnFoot && (stands.height_m - floor_m).abs() < ON_FLOOR_M,
        || format!("{what}: not on the floor at {floor_m:.2} m: {stands:?}"),
    )?;
    Ok(stands)
}

fn press(session: &mut Session, wants: &str) -> Result<(), String> {
    // What a player was just told stands in the place of an offer for a few seconds.
    for _ in 0..SAID_FOR_STEPS {
        if session.status().prompt.ends_with(wants) {
            break;
        }
        session.run("reading what was said", 0.5)?;
    }
    let prompt = session.status().prompt;
    expect(prompt.ends_with(wants), || {
        let (status, before) = (session.status(), session.before);
        format!("{wants:?} is not offered: {status:?} at {before:?}")
    })?;
    session.set(|input| input.use_presses += 1);
    session.run("pressing the use key", 0.2)?;
    Ok(())
}

/// Goes from the hall up to the door of a flat and looks at it.
fn go_to_door(session: &mut Session, flat: &Flat) -> Result<(), String> {
    let (east, north) = flat.outward_rad.sin_cos();
    let (door_east, door_north) = spot(session, flat.door);
    let before = (door_east + east * 0.7, door_north + north * 0.7);
    step_to(session, "going to the door of a flat", before, 0.3, 12.0)?;
    look_at(session, flat.door)
}

fn home(session: &Session) -> Result<VisitedHome, String> {
    let watch: VisitWatch = resource(session);
    let home = watch.homes.last().cloned();
    home.ok_or_else(|| format!("no flat stands open: {watch:?}"))
}

/// Goes from the hall through the door of a flat that stands open, and stands in it.
fn go_in(session: &mut Session, flat: &Flat, floor_m: f64) -> Result<VisitedHome, String> {
    session.run("the door opening", 1.5)?;
    let home = home(session)?;
    let (east, north) = home.inward_rad.sin_cos();
    let door = home.door.to_ecef();
    let (door_east, door_north) = spot(session, door);
    let within = (door_east + east * 1.2, door_north + north * 1.2);
    step_to(session, "going into a flat", within, 0.3, 10.0)?;
    stands_on(session, floor_m, "standing in a flat")?;
    let open = block(session)?.open;
    expect(open.contains(&flat.number), || {
        format!("flat {} is not open in the record: {open:?}", flat.name)
    })?;
    Ok(home)
}

/// Calls the lift from the hall of a storey, goes in and presses for a stop.
pub(super) fn ride(session: &mut Session, from: usize, line: &str) -> Result<(), String> {
    let inside = block(session)?.inside;
    let storey = inside.storeys.get(from).ok_or("no such storey")?.clone();
    go(session, "going to the lift", storey.before_lift, 0.25)?;
    look_at(session, storey.cabin)?;
    press(session, "Press E to call the lift")?;
    for _ in 0..40 {
        session.run("the lift coming", 0.5)?;
        let (at, open, _) = block(session)?.lift;
        if at == from && open >= 1.0 {
            break;
        }
    }
    go(session, "getting in", storey.cabin, 0.3)?;
    press(session, "Press E to choose a floor")?;
    let buttons = session.status();
    let wanted = choice_for(&buttons, line)
        .or_else(|_| choice_for(&buttons, "More"))
        .map_err(|error| format!("{error}: {:?}", buttons.panel))?;
    let next = choose(session, wanted)?;
    if !next.panel.is_empty() {
        let wanted = choice_for(&next, line)?;
        choose(session, wanted)?;
    }
    Ok(())
}

/// Visits flats of a tower by its stairs and its lift on the adapter `physics` makes, and reports
/// what came of it, or says what went wrong.
pub fn check_flats(physics: impl Fn() -> Box<dyn PhysicsPort>) -> Result<FlatsReport, String> {
    let port = physics();
    let is_solid = port.capabilities().triangle_meshes;
    let (mut session, _) = at_the_tower(
        port,
        true,
        &[
            ("time.fixed_hour", 14.0),
            ("bells.house_share", 0.0),
            ("daily.homes", 0.0),
            ("visits.in_by_day", 1.0),
            ("visits.couple_share", 1.0),
            ("visits.lets_in_above", 0.0),
            ("visits.calls_in_s", 2.0),
            // Nobody stands up to anybody.
            ("visits.stands_above", 2.0),
        ],
    )?;
    press(&mut session, "Press E at the door of these flats")?;
    let line = choice_for(&session.status(), "Go in")?;
    choose(&mut session, line)?;
    session.run("the street door opening", 1.5)?;
    let inside = block(&session)?.inside;
    let storeys = inside.storeys.len();
    let floor_m = |storey: usize| inside.storeys.get(storey).map_or(0.0, |it| it.floor_m);
    let mut report = FlatsReport {
        storeys,
        flats: inside.flats.len(),
        climbed_m: 0.0,
        rode_m: 0.0,
        came_to_roof: false,
        frames: 0,
    };
    expect(storeys > RIDES_TO, || format!("{storeys} storeys"))?;
    let on = |storey: usize| {
        let mut flats = inside
            .flats
            .iter()
            .filter(move |flat| flat.storey == storey);
        flats.next().copied().ok_or(format!("no flat on {storey}"))
    };
    let lowest = inside.storeys.first().ok_or("no storey")?;
    go(&mut session, "going into the hall", lowest.middle, 0.3)?;
    let first = if is_solid { 1 } else { 0 };
    if is_solid {
        let from = stands_on(&mut session, floor_m(0), "standing in the hall")?;
        for turn in &lowest.way_up {
            go(&mut session, "climbing the stairs", *turn, TURNS_WITHIN_M)?;
        }
        let up = stands_on(&mut session, floor_m(1), "standing upstairs")?;
        report.climbed_m = up.height_m - from.height_m;
        expect(resource::<FlatsWatch>(&session).rides == 0, || {
            "a lift went by itself".to_owned()
        })?;
    }

    // Somebody lets them in.
    let flat = on(first)?;
    go_to_door(&mut session, &flat)?;
    press(
        &mut session,
        &format!("Press E at the door of flat {}", flat.name),
    )?;
    let line = choice_for(&session.status(), "Ring the bell")?;
    choose(&mut session, line)?;
    session.run("somebody coming to the door", WAITS_S)?;
    let watch: VisitWatch = resource(&session);
    expect(watch.let_in == 1, || {
        format!("nobody opened: {watch:?}, {:?}", session.status())
    })?;
    if !is_solid {
        session.run("the flat opening", 1.5)?;
        let open = block(&session)?.open;
        expect(open == [flat.number], || format!("open are {open:?}"))?;
        report.frames = session.frames;
        return Ok(report);
    }
    let visited = go_in(&mut session, &flat, floor_m(first))?;
    expect(visited.is_flat && visited.people.len() == 2, || {
        format!("not two at home: {visited:?}")
    })?;
    for (_, at, _) in &visited.people {
        expect((at.height_m - floor_m(first)).abs() < 0.1, || {
            format!("somebody is not on the floor of their flat: {visited:?}")
        })?;
    }

    // Up by the lift.
    let hall = inside.storeys.get(first).ok_or("no hall")?.middle;
    go(&mut session, "going out", flat.door, 0.3)?;
    let before = go(&mut session, "going back into the hall", hall, 0.3)?;
    ride(&mut session, first, &format!("Floor {RIDES_TO}"))?;
    let to = RIDES_TO - 1;
    session.until("riding up", 25.0, |m| {
        m.height_m - before.height_m > floor_m(to) - floor_m(first) - 0.5
    })?;
    session.run("the doors opening", 1.6)?;
    let up = stands_on(&mut session, floor_m(to), "standing in the lift")?;
    report.rode_m = up.height_m - before.height_m;
    let hall = inside.storeys.get(to).ok_or("no hall")?;
    go(&mut session, "getting out", hall.before_lift, 0.3)?;

    // And into a flat by force.
    let flat = on(to)?;
    go_to_door(&mut session, &flat)?;
    let mut shoves = 0;
    while resource::<VisitWatch>(&session).broken == 0 {
        shoves += 1;
        expect(shoves <= MOST_SHOVES, || {
            format!("the door held: {:?}", session.status())
        })?;
        if session.status().panel.is_empty() {
            session.set(|input| input.use_presses += 1);
            session.run("reading the list", 0.2)?;
        }
        let line = choice_for(&session.status(), "Break the door open")?;
        choose(&mut session, line)?;
        session.run("getting their breath back", 1.0)?;
    }
    session.run("the door opening", 1.5)?;
    let broken = home(&session)?;
    expect(!broken.people.is_empty(), || {
        format!("nobody was at home: {broken:?}")
    })?;
    let mut lowest_m = f64::INFINITY;
    for _ in 0..40 {
        session.run("people running", 0.5)?;
        for home in resource::<VisitWatch>(&session).homes {
            let heights = home
                .people
                .iter()
                .map(|(_, at, _): &(_, Geodetic, _)| at.height_m);
            lowest_m = heights.fold(lowest_m, f64::min);
        }
    }
    expect(lowest_m < floor_m(first) + 0.5, || {
        format!("nobody ran down the stairs: {lowest_m:.1} m")
    })?;
    let watch: VisitWatch = resource(&session);
    expect(watch.called == 1, || {
        format!("nobody called the police: {watch:?}")
    })?;

    // On to the roof.
    go(&mut session, "back into the hall", hall.middle, 0.3)?;
    ride(&mut session, to, "The roof")?;
    session.until("riding to the roof", 30.0, |m| {
        m.height_m > floor_m(storeys - 1) + 2.0
    })?;
    let top = session.run("standing on the roof", 1.0)?;
    report.came_to_roof = top.activity == PlayerActivity::OnFoot;
    report.frames = session.frames;
    let heard = [
        NoiseKind::LiftBell,
        NoiseKind::LiftDoors,
        NoiseKind::LiftRuns,
        NoiseKind::RoomDoor,
    ]
    .map(|kind| said(&session, kind));
    expect(heard.iter().all(|times| *times >= 1), || {
        format!("the lift and the doors were heard {heard:?} times")
    })?;
    Ok(report)
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_null::NullPhysics;

    #[test]
    fn flats_open_off_the_halls_of_a_tower() {
        let report = check_flats(|| Box::new(NullPhysics::new())).unwrap();
        assert!(report.storeys > 8 && report.flats >= report.storeys);
    }
}
