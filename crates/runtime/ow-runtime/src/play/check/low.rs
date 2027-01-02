//! The headless check of keeping low.
//!
//! A player sprints and slides, and ends crouched. Under a deck that is too low to
//! walk under they are stopped, get in crouched, cannot stand up there and come out on
//! the other side. From the edge of a pier they let themselves down, hang, go along it,
//! climb up again and drop into the sea. Off a wall as high as a room they roll out of
//! a landing that knocks somebody down who does not. Before the wall of a house they get
//! their back to it, stay behind it to its end and look out there. From its roof they hang,
//! and go round the corner with one key held. Behind a parked car no officer sees them.

use super::strike::resource;
use super::traversal::walk_to;
use super::{
    Coast, DECK_HALF_M, DECK_M, HOUSE_EAST_M, HOUSE_HALF_DEPTH_M, HOUSE_HALF_WIDTH_M,
    HOUSE_NORTH_M, Moment, RATE_HZ, Session, coast_height_m, expect,
};
use crate::play::{GoOff, LookFrom, SeenFrom};
use ow_port_physics::PhysicsPort;
use ow_session::PlayerActivity::{Climbing, Diving, Down, OnFoot, Swimming};
use ow_session::StandIn;
use std::f32::consts::{FRAC_PI_2, PI};

/// How far north of the start the middle of the pier is, in metres: over deep water.
const PIER_NORTH_M: f64 = -90.0;
/// The same of the low deck, which is on land.
const LOW_NORTH_M: f64 = 40.0;
/// How high its underside is over the ground where it begins, in metres.
const LOW_ROOM_M: f64 = 1.4;
/// How thick each deck is, in metres.
const DECK_THICK_M: f64 = 0.5;
/// How high the wall is that the player drops from, in metres: too far for whoever only
/// lands on their feet, and not for whoever rolls.
const WALL_M: f32 = 5.2;

/// How strong what goes off near the player is, in joules: enough to throw down whoever is
/// in the open a few metres off.
const BLAST_J: f64 = 2.4e6;

/// What the check of keeping low measured.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LowReport {
    /// How far the player slid, in metres.
    pub slid_m: f64,
    /// How fast they went crouched, in metres per second.
    pub crouched_m_s: f64,
    /// How far under the deck's edge they hung, in metres.
    pub hung_m: f64,
    /// How far along the edge they went, in metres.
    pub along_m: f64,
    /// The health left after a drop with a roll and after one without, 0 to 1.
    pub health: (f64, f64),
    /// How far along a wall the player went behind it, in metres.
    pub covered_m: f64,
    /// How many frames the sessions took.
    pub frames: u32,
}

fn looks(kind: StandIn) -> impl Fn(&Moment) -> bool {
    move |moment| moment.figure == Some(kind)
}

fn starts(
    physics: Box<dyn PhysicsPort>,
    coast: Coast,
    deck: Option<(f64, f64)>,
) -> Result<Session, String> {
    let middle = deck.map(|(north_m, top_m)| (coast.place(0.0, north_m), top_m));
    let mut session = Session::start(physics, coast, |config| {
        let _ = config.rules.set("ecology.plants", 0.0);
        if let Some((place, top_m)) = middle {
            config.start = place;
            config.deck_m = Some(top_m);
        }
    })?;
    session.until("standing on the ground", 20.0, |m| m.activity == OnFoot)?;
    Ok(session)
}

/// Has a player keep low on `physics` and reports how it went, or says what went wrong.
/// Without solid things only the slide and the crouch are looked at.
pub fn check_low(physics: impl Fn() -> Box<dyn PhysicsPort>) -> Result<LowReport, String> {
    let mut session = starts(physics(), Coast::new()?, None)?;
    let (slid_m, crouched_m_s) = slides(&mut session)?;
    let mut report = LowReport {
        slid_m,
        crouched_m_s,
        hung_m: 0.0,
        along_m: 0.0,
        health: (1.0, 1.0),
        covered_m: 0.0,
        frames: session.frames,
    };
    if !physics().capabilities().collisions {
        return Ok(report);
    }
    report.frames += goes_under(physics())?;
    let (hung_m, along_m, frames) = hangs(physics())?;
    (report.hung_m, report.along_m) = (hung_m, along_m);
    report.frames += frames;
    let (covered_m, frames) = takes_cover(physics())?;
    report.covered_m = covered_m;
    report.frames += frames;
    report.frames += goes_round(physics())?;
    report.frames += hides(physics())?;
    let (rolled, frames) = drops(physics(), true)?;
    report.frames += frames;
    let (landed, frames) = drops(physics(), false)?;
    report.frames += frames;
    report.health = (rolled, landed);
    expect(rolled > landed + 0.1, || {
        format!("a roll saves nothing: {rolled:.2} of health left, and {landed:.2} without")
    })?;
    Ok(report)
}

/// Sprints, slides and goes on crouched. Returns how far the slide went, in metres, and how
/// fast the crouched player goes, in metres per second.
fn slides(session: &mut Session) -> Result<(f64, f64), String> {
    session.set(|input| {
        (input.forward, input.sprint) = (1.0, true);
        input.heading_rad = -FRAC_PI_2;
    });
    session.run("sprinting", 1.5)?;
    session.set(|input| input.crouch = true);
    let from = session.until("sliding", 0.5, looks(StandIn::Sliding))?;
    let to = session.until("crouching after it", 3.0, looks(StandIn::Crouching))?;
    let slid_m = to.distance_m(&from);
    expect((2.5..9.0).contains(&slid_m), || {
        format!("a slide of {slid_m:.2} m")
    })?;
    let crouched = session.run("going on crouched", 1.0)?;
    expect((0.8..1.8).contains(&crouched.speed_m_s), || {
        format!("crouched at {:.2} m/s", crouched.speed_m_s)
    })?;
    session.set(|input| (input.crouch, input.sprint) = (false, false));
    session.until("standing up", 0.5, looks(StandIn::Person))?;
    Ok((slid_m, crouched.speed_m_s))
}

/// Goes under a deck too low to walk under. Returns how many frames it took.
fn goes_under(physics: Box<dyn PhysicsPort>) -> Result<u32, String> {
    let edge_m = LOW_NORTH_M - DECK_HALF_M;
    let mut coast = Coast::new()?;
    coast.deck_north_m = Some(LOW_NORTH_M);
    // The ground rises to the north, so there is less room there.
    coast.deck_thick_m = Some(DECK_THICK_M);
    coast.deck_top_m = coast_height_m(edge_m) + LOW_ROOM_M + DECK_THICK_M;
    let mut session = starts(physics, coast, None)?;
    session.set(|input| (input.forward, input.heading_rad) = (1.0, 0.0));
    let stopped = session.run("walking at the low deck", 9.0)?;
    expect(stopped.north_m < edge_m, || {
        format!("walks in under a deck {LOW_ROOM_M} m up: {stopped:?}")
    })?;
    session.set(|input| input.crouch = true);
    session.until("getting in under it", 6.0, |m| m.north_m > edge_m + 2.0)?;
    session.set(|input| (input.crouch, input.forward) = (false, 0.0));
    let under = session.run("trying to stand up there", 1.0)?;
    expect(looks(StandIn::Crouching)(&under), || {
        format!("stands up through the deck: {under:?}")
    })?;
    session.set(|input| (input.forward, input.heading_rad) = (1.0, PI));
    session.until("standing up outside", 8.0, |m| {
        m.north_m < edge_m && looks(StandIn::Person)(m)
    })?;
    Ok(session.frames)
}

/// Lets a player down from the edge of a pier. Returns how far under it they hung and how far
/// along it they went, in metres, and how many frames it took.
fn hangs(physics: Box<dyn PhysicsPort>) -> Result<(f64, f64, u32), String> {
    let mut coast = Coast::new()?;
    coast.deck_north_m = Some(PIER_NORTH_M);
    coast.deck_thick_m = Some(DECK_THICK_M);
    let mut session = starts(physics, coast, Some((PIER_NORTH_M, DECK_M)))?;
    // Clear of the ladder, which is in the middle of the southern edge.
    let edge = (DECK_HALF_M - 4.0, PIER_NORTH_M);
    walk_to(&mut session, "walking to the edge", edge, 0.3, 30.0)?;
    // Whoever keeps low at a run slides over it.
    session.run("standing before it", 0.6)?;
    session.set(|input| {
        (input.crouch, input.forward) = (true, 1.0);
        input.heading_rad = FRAC_PI_2;
    });
    session.until("hanging from the edge", 5.0, looks(StandIn::Hanging))?;
    let hung = session.run("holding on", 1.0)?;
    expect(looks(StandIn::Hanging)(&hung), || {
        format!("does not hold on: {hung:?}")
    })?;
    // Whoever looks at the deck, to the west, has north on the right.
    session.set(|input| {
        (input.crouch, input.forward, input.right) = (false, 0.0, 1.0);
        input.heading_rad = -FRAC_PI_2;
    });
    let along = session.run("going along it", 2.0)?;
    let along_m = along.north_m - hung.north_m;
    expect(along_m > 0.9 && looks(StandIn::Hanging)(&along), || {
        format!("goes {along_m:.2} m along the edge: {along:?}")
    })?;
    session.set(|input| (input.right, input.jump) = (0.0, true));
    let up = session.until("climbing up again", 4.0, |m| m.activity == OnFoot)?;
    session.set(|input| input.jump = false);
    expect((up.height_m - DECK_M).abs() < 0.3, || {
        format!("not on the deck but at {:.2} m", up.height_m)
    })?;

    session.set(|input| {
        (input.crouch, input.forward) = (true, 1.0);
        input.heading_rad = FRAC_PI_2;
    });
    session.until("hanging there again", 5.0, looks(StandIn::Hanging))?;
    session.set(|input| (input.crouch, input.forward) = (false, 0.0));
    session.run("letting go of the control", 0.3)?;
    session.set(|input| input.crouch = true);
    session.until("dropping", 0.5, |m| m.activity != Climbing)?;
    session.set(|input| input.crouch = false);
    session.until("falling into the sea", 6.0, |m| {
        matches!(m.activity, Swimming | Diving)
    })?;
    Ok((DECK_M - hung.height_m, along_m, session.frames))
}

/// Crouches before the wall of a house, goes along it to its end and looks out there. Returns
/// how far they went, in metres, and how many frames it took.
fn takes_cover(physics: Box<dyn PhysicsPort>) -> Result<(f64, u32), String> {
    let coast = Coast::new()?;
    let front_m = HOUSE_NORTH_M - HOUSE_HALF_DEPTH_M;
    let before = coast.place(HOUSE_EAST_M + 2.0, front_m - 2.0);
    let mut session = Session::start(physics, coast, |config| {
        let _ = config.rules.set("ecology.plants", 0.0);
        config.start = before;
    })?;
    session.until("standing before the house", 20.0, |m| m.activity == OnFoot)?;
    session.set(|input| (input.forward, input.heading_rad) = (1.0, 0.0));
    session.run("walking up to it", 1.5)?;
    session.set(|input| (input.forward, input.crouch) = (0.0, true));
    let behind = session.until("getting behind it", 1.5, looks(StandIn::InCover))?;
    session.set(|input| input.right = 1.0);
    let end = session.until(
        "looking out round its end",
        6.0,
        looks(StandIn::LookingRight),
    )?;
    let held = session.run("looking on", 1.0)?;
    let east_m = held.east_m - HOUSE_EAST_M;
    expect(
        looks(StandIn::LookingRight)(&held)
            && (HOUSE_HALF_WIDTH_M - 0.45..HOUSE_HALF_WIDTH_M).contains(&east_m),
        || format!("does not stay before the end of the wall: {held:?}"),
    )?;
    session.set(|input| input.right = 0.0);
    session.until("coming back in", 0.5, looks(StandIn::InCover))?;
    // Something goes off round the corner, and then before the wall.
    let corner_m = HOUSE_EAST_M + HOUSE_HALF_WIDTH_M;
    let sheltered = goes_off(&mut session, (corner_m + 1.0, front_m + 4.0))?;
    expect(sheltered.activity == OnFoot, || {
        format!("is thrown down behind a wall: {sheltered:?}")
    })?;
    session.set(|input| (input.forward, input.right) = (-1.0, 0.0));
    session.until("going away from it", 1.0, looks(StandIn::Crouching))?;
    Ok((end.distance_m(&behind), session.frames))
}

/// Lets a player down from the roof of a house and has them go round its corner with one key
/// held. Returns how many frames it took.
fn goes_round(physics: Box<dyn PhysicsPort>) -> Result<u32, String> {
    let mut coast = Coast::new()?;
    coast.house_height_m = WALL_M;
    let front_m = HOUSE_NORTH_M - HOUSE_HALF_DEPTH_M;
    let roof_m = coast_height_m(front_m) + f64::from(WALL_M);
    let corner_m = HOUSE_EAST_M + HOUSE_HALF_WIDTH_M;
    let roof = coast.place(corner_m - 1.5, front_m + 1.0);
    let mut session = Session::start(physics, coast, |config| {
        let _ = config.rules.set("ecology.plants", 0.0);
        config.start = roof;
        config.deck_m = Some(roof_m);
    })?;
    session.until("standing on the roof", 20.0, |m| m.activity == OnFoot)?;
    session.set(|input| {
        (input.crouch, input.forward) = (true, 1.0);
        input.heading_rad = PI;
    });
    session.until("hanging from the roof", 5.0, looks(StandIn::Hanging))?;
    // The view is to the north, at the wall: right is east.
    session.set(|input| {
        (input.crouch, input.forward) = (false, 0.0);
        (input.right, input.heading_rad) = (1.0, 0.0);
    });
    let round = session.until("going round the corner", 9.0, |m| m.north_m > front_m + 1.0)?;
    expect(
        looks(StandIn::Hanging)(&round) && round.east_m > corner_m + 0.2,
        || format!("does not hang at the side of the house: {round:?}"),
    )?;
    Ok(session.frames)
}

/// Crouches behind a parked car with an officer on the other side of it, who does not see
/// the player until they stand up. Returns how many frames it took.
fn hides(physics: Box<dyn PhysicsPort>) -> Result<u32, String> {
    let mut session = super::pursuit::beside_a_car(physics, &[])?;
    session.set(|input| (input.forward, input.heading_rad) = (1.0, 0.0));
    session.run("walking up to the car", 1.0)?;
    session.set(|input| (input.forward, input.crouch) = (0.0, true));
    let behind = session.until("getting behind it", 1.5, looks(StandIn::InCover))?;
    // From across the car nobody sees them there, and from their own side everybody.
    let (over, beside) = ((0.0, 9.0), (0.0, -9.0));
    let is_hidden = !is_seen_from(&mut session, &behind, over)?;
    let is_open = is_seen_from(&mut session, &behind, beside)?;
    session.set(|input| input.forward = 1.0);
    session.until("looking over it", 0.5, looks(StandIn::LookingOver))?;
    let looks_over = is_seen_from(&mut session, &behind, over)?;
    session.set(|input| (input.forward, input.crouch) = (0.0, false));
    session.until("standing up", 0.5, looks(StandIn::Person))?;
    let stands = is_seen_from(&mut session, &behind, over)?;
    let all = (is_hidden, is_open, looks_over, stands);
    expect(all == (true, true, true, true), || {
        format!("hidden behind a car, seen from this side, over it and upright: {all:?}")
    })?;
    // In the open the same blast throws them down that a wall keeps off.
    let open = goes_off(&mut session, (behind.east_m - 4.0, behind.north_m - 1.0))?;
    expect(open.activity == Down, || {
        format!("stays on their feet in the open: {open:?}")
    })?;
    Ok(session.frames)
}

/// Whether somebody upright, so many metres east and north of where the player is, sees
/// them.
fn is_seen_from(
    session: &mut Session,
    player: &Moment,
    (east_m, north_m): (f64, f64),
) -> Result<bool, String> {
    let mut eyes = session
        .coast
        .place(player.east_m + east_m, player.north_m + north_m);
    eyes.height_m = player.height_m + 1.6;
    let server = session.simulation.server_mut().ok_or("no server half")?;
    server.world_mut().insert_resource(LookFrom(eyes));
    session.run("being looked for", 0.1)?;
    Ok(resource::<SeenFrom>(session).0)
}

/// Has something go off so many metres east and north of the start of a session.
fn goes_off(session: &mut Session, (east_m, north_m): (f64, f64)) -> Result<Moment, String> {
    let mut place = session.coast.place(east_m, north_m);
    place.height_m = coast_height_m(north_m);
    let server = session.simulation.server_mut().ok_or("no server half")?;
    server.world_mut().insert_resource(GoOff {
        place,
        energy_j: BLAST_J,
    });
    session.run("something going off", 0.5)
}

/// Runs off the roof of a low house, and lands with a roll if it `rolls`. Returns the health
/// left, 0 to 1, and how many frames it took.
fn drops(physics: Box<dyn PhysicsPort>, rolls: bool) -> Result<(f64, u32), String> {
    let mut coast = Coast::new()?;
    coast.house_height_m = WALL_M;
    let roof_m = coast_height_m(HOUSE_NORTH_M - HOUSE_HALF_DEPTH_M) + f64::from(WALL_M);
    let roof = coast.place(HOUSE_EAST_M, HOUSE_NORTH_M);
    let mut session = Session::start(physics, coast, |config| {
        let _ = config.rules.set("ecology.plants", 0.0);
        config.start = roof;
        config.deck_m = Some(roof_m);
    })?;
    session.until("standing on the roof", 20.0, |m| m.activity == OnFoot)?;
    session.set(|input| (input.forward, input.heading_rad) = (1.0, PI));
    session.until("running off it", 8.0, |m| m.height_m < roof_m - 0.5)?;
    session.set(|input| input.crouch = rolls);
    let mut has_rolled = false;
    for _ in 0..(1.6 * RATE_HZ) as u32 {
        if let Some(moment) = session.step()? {
            has_rolled |= looks(StandIn::Rolling)(&moment);
        }
    }
    let after = session.run("after the landing", 0.2)?;
    expect(
        has_rolled == rolls && (after.activity == Down) != rolls,
        || format!("landing with the control held {rolls}: rolled {has_rolled}, then {after:?}"),
    )?;
    Ok((after.health, session.frames))
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_null::NullPhysics;

    #[test]
    fn keeping_low_needs_nothing_solid() {
        let report = check_low(|| Box::new(NullPhysics::new())).unwrap();
        assert!(report.slid_m > 2.5 && report.hung_m == 0.0);
    }
}
