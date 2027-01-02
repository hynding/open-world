//! The headless check of building by hand.
//!
//! The player puts up a floor, a wall and a ceiling that the wall holds, and takes the
//! wall down again, so that the ceiling falls. They walk up a ramp of their own. What is
//! built is in the save and stands again when that is carried on from. A car drives over
//! one ramp, which holds, and through a wall, which does not. With the rule off lumber is
//! only carried.

use super::strike::resource;
use super::town::{choice_for, choose};
use super::{Coast, Session, expect};
use crate::play::CarpentryWatch;
use ow_carpentry::{Piece, PieceKind};
use ow_port_physics::PhysicsPort;
use ow_session::{KeptStructure, PlannedAs, PlayerActivity, SaveGame};
use std::f64::consts::PI;

/// How much lumber the player has.
const LUMBER: u32 = 6;
/// How far up a player looks at a ceiling, in radians.
const LOOKS_OVER_RAD: f32 = 0.9;
/// Where the car goes over a ramp and where it meets a wall, in metres north of the
/// start, and how far east of it the car stands.
const RAMP_NORTH_M: f64 = 60.0;
const WALL_NORTH_M: f64 = 110.0;
const CAR_EAST_M: f64 = 3.5;

/// What the check of building by hand measured.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CarpentryReport {
    /// How far up its own ramp took the player, in metres.
    pub climbed_m: f64,
    /// How far over the ground the ramp threw the car, in metres.
    pub leapt_m: f64,
    /// How fast the car was before the wall and behind it, in metres per second.
    pub through_m_s: (f64, f64),
    /// How many frames the sessions took.
    pub frames: u32,
}

fn start(
    physics: Box<dyn PhysicsPort>,
    enabled: f64,
    load: Option<SaveGame>,
) -> Result<Session, String> {
    let mut session = Session::start(physics, Coast::new()?, |config| {
        config.carries = vec![("lumber".to_owned(), LUMBER)];
        config.load = load;
        for (rule, value) in [
            ("carpentry.enabled", enabled),
            ("economy.starter_gear", 0.0),
            ("ecology.plants", 0.0),
        ] {
            let _ = config.rules.set(rule, value);
        }
    })?;
    session.until("standing on the ground", 20.0, |m| {
        m.activity == PlayerActivity::OnFoot
    })?;
    Ok(session)
}

fn hold_the_lumber(session: &mut Session) -> Result<(), String> {
    session.set(|input| input.bag_presses += 1);
    session.run("opening the bag", 0.2)?;
    let bag = session.status();
    if !bag
        .panel
        .iter()
        .any(|line| line.contains("Lumber") && line.contains("(in hand)"))
    {
        choose(session, choice_for(&bag, "Lumber")?)?;
    }
    session.set(|input| input.bag_presses += 1);
    session.run("closing the bag", 0.2)?;
    Ok(())
}

/// Presses the control that puts up or takes down, looking up so far, and returns what
/// has come of it all.
fn press(session: &mut Session, pitch_rad: f32) -> Result<CarpentryWatch, String> {
    session.set(|input| {
        input.pitch_rad = pitch_rad;
        input.strike_presses += 1;
    });
    session.run("building", 0.6)?;
    Ok(resource(session))
}

fn change(session: &mut Session) -> Result<(), String> {
    session.set(|input| input.push_presses += 1);
    session.run("choosing what to build", 0.2)?;
    Ok(())
}

/// Builds on what `physics` makes and reports how it went, or says what went wrong.
pub fn check_carpentry(
    physics: impl Fn() -> Box<dyn PhysicsPort>,
) -> Result<CarpentryReport, String> {
    // Nobody walks up a ramp in a world where nothing touches anything.
    let is_solid = physics().capabilities().collisions;
    let mut session = start(physics(), 0.0, None)?;
    hold_the_lumber(&mut session)?;
    let watch = press(&mut session, 0.0)?;
    expect(watch == CarpentryWatch::default(), || {
        format!("lumber goes up though it should not: {watch:?}")
    })?;
    let mut frames = session.frames;
    drop(session);

    let mut session = start(physics(), 1.0, None)?;
    hold_the_lumber(&mut session)?;
    let planned = session.status().planned.map(|planned| planned.would);
    expect(planned == Some(PlannedAs::PutUp), || {
        format!(
            "nobody is told where the first floor goes: {:?}",
            session.status()
        )
    })?;
    // A floor ahead, a wall before it, and a ceiling on the wall.
    press(&mut session, 0.0)?;
    let planned = session.status().planned.map(|planned| planned.would);
    expect(planned == Some(PlannedAs::TakenDown), || {
        format!("a floor that stands would not come down again: {planned:?}")
    })?;
    change(&mut session)?;
    press(&mut session, 0.0)?;
    change(&mut session)?;
    change(&mut session)?;
    let hut = press(&mut session, LOOKS_OVER_RAD)?;
    expect(
        (hut.structures, hut.panels, hut.put_up) == (1, 3, 3),
        || format!("a floor, a wall and a ceiling do not go up: {hut:?}"),
    )?;
    // Without the wall nothing holds the ceiling.
    change(&mut session)?;
    let bare = press(&mut session, 0.0)?;
    expect((bare.panels, bare.fallen) == (1, 1), || {
        format!("the ceiling hangs in the air: {bare:?}")
    })?;
    session.run("the ceiling falling", 2.0)?;

    // A ramp the other way, and up it.
    change(&mut session)?;
    session.set(|input| input.heading_rad = PI as f32);
    session.run("turning round", 0.3)?;
    let ramped = press(&mut session, 0.0)?;
    expect(ramped.panels == 2, || {
        format!("a ramp does not go up: {ramped:?}")
    })?;
    session.set(|input| input.forward = 1.0);
    let mut climbed_m = 0.0_f64;
    for _ in 0..20 {
        climbed_m = climbed_m.max(session.run("walking up the ramp", 0.1)?.clearance_m);
    }
    session.set(|input| input.forward = 0.0);
    expect(!is_solid || climbed_m > 0.8, || {
        format!("the ramp took the player only {climbed_m:.2} m up")
    })?;

    // It stands again in a session carried on from the save.
    session.run("standing about", 1.0)?;
    let save: SaveGame = session
        .simulation
        .server()
        .and_then(|server| server.world().resource::<SaveGame>())
        .cloned()
        .ok_or("the session keeps no save")?;
    let panels: usize = save.built.iter().map(|built| built.panels.len()).sum();
    expect(panels == 2, || {
        format!("the save has {panels} panels, not 2")
    })?;
    let read = SaveGame::decode(&save.encode()).map_err(|error| error.to_string())?;
    frames += session.frames;
    drop(session);
    let again = start(physics(), 1.0, Some(read))?;
    let watch: CarpentryWatch = resource(&again);
    expect((watch.structures, watch.panels) == (1, 2), || {
        format!("what was built is gone after loading: {watch:?}")
    })?;
    frames += again.frames;
    drop(again);
    let (leapt_m, through_m_s) = drive(&physics, &save, &mut frames)?;
    Ok(CarpentryReport {
        climbed_m,
        leapt_m,
        through_m_s,
        frames,
    })
}

/// The panels that lie on one grid before a car, so far north of the start.
fn before_the_car(coast: &Coast, north_m: f64, pieces: &[Piece]) -> KeptStructure {
    let corner = coast.place(CAR_EAST_M - ow_carpentry::CELL_M * 0.5, north_m);
    KeptStructure {
        latitude_rad: corner.latitude_rad,
        longitude_rad: corner.longitude_rad,
        height_m: coast.height_m(corner).unwrap_or(0.0),
        heading_rad: 0.0,
        panels: pieces.iter().map(|piece| piece.to_bytes()).collect(),
    }
}

/// Drives a car over a ramp and another through a wall, and returns how high the first
/// leapt, in metres, and how fast the second was before the wall and behind it, in metres
/// per second.
fn drive(
    physics: impl Fn() -> Box<dyn PhysicsPort>,
    save: &SaveGame,
    frames: &mut u32,
) -> Result<(f64, (f64, f64)), String> {
    let is_solid = physics().capabilities().collisions;
    let coast = Coast::new()?;
    let ramp = Piece::new(PieceKind::Ramp, (0, 0, 0), 0);
    let mut session = at_the_wheel(
        physics(),
        save,
        before_the_car(&coast, RAMP_NORTH_M, &[ramp]),
    )?;
    let mut leapt_m = 0.0_f64;
    session.until("driving over the ramp", 40.0, |m| {
        leapt_m = leapt_m.max(m.clearance_m);
        m.north_m > RAMP_NORTH_M + 12.0
    })?;
    let watch: CarpentryWatch = resource(&session);
    expect(watch.broken == 0 && watch.panels == 1, || {
        format!("the car broke the ramp that it drove over: {watch:?}")
    })?;
    expect(!is_solid || leapt_m > 1.0, || {
        format!("the ramp threw the car only {leapt_m:.2} m up")
    })?;
    *frames += session.frames;
    drop(session);

    let row = [-2, -1, 0, 1, 2].map(|right| Piece::new(PieceKind::Wall, (right, 0, 0), 0));
    let wall_m = WALL_NORTH_M + ow_carpentry::CELL_M;
    let mut session = at_the_wheel(physics(), save, before_the_car(&coast, WALL_NORTH_M, &row))?;
    let before = session.until("driving up to the wall", 40.0, |m| m.north_m > wall_m - 6.0)?;
    let behind = session.until("driving through the wall", 10.0, |m| {
        m.north_m > wall_m + 6.0
    })?;
    let watch: CarpentryWatch = resource(&session);
    expect((1..=3).contains(&watch.broken), || {
        format!("the car did not break the wall: {watch:?}")
    })?;
    *frames += session.frames;
    Ok((leapt_m, (before.speed_m_s, behind.speed_m_s)))
}

/// A session in which something is built already, and the player goes to a car and drives
/// north at it, flat out.
fn at_the_wheel(
    physics: Box<dyn PhysicsPort>,
    save: &SaveGame,
    built: KeptStructure,
) -> Result<Session, String> {
    let start_at = Coast::new()?.start;
    let save = SaveGame {
        built: vec![built],
        latitude_rad: start_at.latitude_rad,
        longitude_rad: start_at.longitude_rad,
        height_m: None,
        facing_rad: 0.0,
        car: None,
        other_cars: Vec::new(),
        ..save.clone()
    };
    let mut session = start(physics, 1.0, Some(save))?;
    session.set(|input| {
        input.forward = 1.0;
        input.heading_rad = CAR_EAST_M.atan2(7.0) as f32;
    });
    let stood = session.run("setting off", 0.1)?;
    session.until("walking to the car", 8.0, |m| m.distance_m(&stood) >= 5.0)?;
    session.set(|input| {
        input.forward = 0.0;
        input.use_presses += 1;
        input.heading_rad = 0.0;
    });
    session.until("getting into the car", 1.0, |m| {
        m.activity == PlayerActivity::Driving
    })?;
    session.set(|input| input.forward = 1.0);
    Ok(session)
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_null::NullPhysics;

    #[test]
    fn panels_go_up_hold_one_another_and_break() {
        let report = check_carpentry(|| Box::new(NullPhysics::new())).unwrap();
        let (before, behind) = report.through_m_s;
        assert!(before > 15.0 && behind > before * 0.5, "{report:?}");
    }
}
