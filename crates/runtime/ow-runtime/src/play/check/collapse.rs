//! The headless check of buildings that come down.
//!
//! Gas goes off before a timber cabin on the made-up coast, with the player some way behind it
//! and then walking up. The wall that looks its way must be broken, what is left must give way,
//! and the cabin must fall, be written down as fallen and leave rubble. A world with collisions
//! must let the player walk onto the heap, where the wall stopped them before. All that must
//! still be so when the session is saved and carried on, and the cabin must be built again once
//! nobody has been near for long. With falling switched off the same blast must leave the cabin
//! standing.

use super::strike::resource;
use super::{Coast, SAPLINGS_EAST_M, Session, expect, lock};
use crate::play::{CollapseWatch, DamageWatch, GoOff, NoiseWatch};
use ow_destruction::{DamageBook, ObjectKind};
use ow_port_physics::PhysicsPort;
use ow_session::{PlayerActivity, SaveGame};
use ow_sound::{NoiseKind, Recipe};

/// How far north of the start the cabin's middle stands, in metres.
const CABIN_NORTH_M: f64 = 60.0;
/// How far before its south wall the blast is, in metres, and its energy in joules.
const BLAST_BEFORE_M: f64 = 4.0;
const BLAST_J: f64 = 1.2e7;
/// How soon the cabin has to have fallen, in seconds.
const FALLS_WITHIN_S: f64 = 12.0;
/// How far off the player of the last session is, in metres north, and how long the heap lies
/// there before the cabin is built again, in seconds.
const FAR_M: f64 = 800.0;
const REBUILT_S: f64 = 5.0;

/// What the check of buildings that come down measured.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CollapseReport {
    /// How many wall sections the blast broke.
    pub blasted: u32,
    /// How many more gave way.
    pub gave_way: u32,
    /// How long after the blast the cabin fell, in seconds.
    pub fell_after_s: f64,
    /// How many loose pieces it left.
    pub pieces: usize,
    /// How far into where the cabin was the player walked, in metres.
    pub walked_in_m: f64,
    /// How high over the ground they stood there, in metres.
    pub stood_up_m: f64,
    /// How many frames the sessions took.
    pub frames: u32,
}

fn saved(session: &Session) -> Result<SaveGame, String> {
    let server = session.simulation.server();
    let save = server.and_then(|server| server.world().resource::<SaveGame>());
    save.cloned()
        .ok_or_else(|| "the session keeps no save".to_owned())
}

/// How many buildings lie in a heap in `book`.
fn heaps(book: &DamageBook) -> usize {
    book.tiles()
        .flat_map(|(_, damage)| damage.iter())
        .filter(|(key, condition)| key.kind == ObjectKind::Building && condition.is_destroyed())
        .count()
}

/// A session by the cabin, with what `rules` says.
fn start(
    physics: Box<dyn PhysicsPort>,
    rules: &[(&str, f64)],
    load: Option<SaveGame>,
) -> Result<Session, String> {
    let mut coast = Coast::new()?;
    coast.cabin_north_m = Some(CABIN_NORTH_M);
    let mut session = Session::start(physics, coast, |config| {
        config.load = load;
        for (rule, value) in [("time.fixed_hour", 12.0), ("ecology.plants", 0.0)] {
            let _ = config.rules.set(rule, value);
        }
        for (rule, value) in rules {
            let _ = config.rules.set(rule, *value);
        }
    })?;
    session.until("standing on the ground", 30.0, |m| {
        m.activity == PlayerActivity::OnFoot
    })?;
    session.run("the world settling", 2.0)?;
    Ok(session)
}

/// Sets off the blast before the cabin.
fn set_off(session: &mut Session) -> Result<(), String> {
    let north_m = CABIN_NORTH_M - super::HOUSE_HALF_DEPTH_M - BLAST_BEFORE_M;
    let mut place = session.coast.place(SAPLINGS_EAST_M, north_m);
    place.height_m = super::coast_height_m(north_m);
    let server = session.simulation.server_mut().ok_or("no server half")?;
    server.world_mut().insert_resource(GoOff {
        place,
        energy_j: BLAST_J,
    });
    Ok(())
}

/// Brings a cabin down on `physics` and reports what happened, or says what went wrong.
///
/// `physics` is asked for an adapter four times: for the cabin that holds, the one that falls,
/// the session carried on from its save, and the one far off in which it is built again.
pub fn check_collapse(
    physics: impl Fn() -> Box<dyn PhysicsPort>,
) -> Result<CollapseReport, String> {
    let has_walls = physics().capabilities().triangle_meshes;
    let mut still = start(physics(), &[("structure.enabled", 0.0)], None)?;
    set_off(&mut still)?;
    still.run("the blast", FALLS_WITHIN_S)?;
    let watch: CollapseWatch = resource(&still);
    let kept = saved(&still)?.damage;
    let has_holes = kept
        .tiles()
        .flat_map(|(_, damage)| damage.iter())
        .any(|(key, condition)| key.kind == ObjectKind::Building && !condition.is_as_built());
    expect(watch == CollapseWatch::default() && !has_holes, || {
        format!("the cabin was harmed though nothing is to fall: {watch:?}")
    })?;
    let mut frames = still.frames;
    drop(still);

    let mut session = start(physics(), &[], None)?;
    set_off(&mut session)?;
    let mut fell_after_s = 0.0;
    while resource::<CollapseWatch>(&session).fallen == 0 {
        session.run("the cabin giving way", 0.1)?;
        fell_after_s += 0.1;
        expect(fell_after_s < FALLS_WITHIN_S, || {
            let watch: CollapseWatch = resource(&session);
            format!("the cabin still stands: {watch:?}")
        })?;
    }
    session.run("the rubble falling", 3.0)?;
    let watch: CollapseWatch = resource(&session);
    let pieces = resource::<DamageWatch>(&session).pieces;
    expect(
        watch.blasted >= 4 && watch.gave_way >= 2 && watch.fallen == 1 && pieces >= 8,
        || format!("{watch:?}, with {pieces} loose pieces"),
    )?;
    expect(fell_after_s > 0.3, || {
        format!("it fell all at once, {fell_after_s:.2} s after the blast")
    })?;
    let creaked = resource::<NoiseWatch>(&session)
        .made
        .contains_key(&NoiseKind::Creak);
    let falls = lock(&session.shared)
        .noises
        .iter()
        .flat_map(|noise| noise.voicings())
        .filter(|voicing| voicing.recipe == Recipe::Collapse)
        .count();
    expect(creaked && falls == 1, || {
        format!("it was heard to creak: {creaked}, and to come down {falls} times")
    })?;
    let save = saved(&session)?;
    expect(heaps(&save.damage) == 1, || {
        format!("the save has no heap: {:?}", save.damage)
    })?;
    let told = lock(&session.shared).damage.clone();
    expect(told == save.damage, || {
        format!("the player was told {told:?}, not {:?}", save.damage)
    })?;
    let bytes = save.encode();
    let read = SaveGame::decode(&bytes).map_err(|error| error.to_string())?;
    frames += session.frames;
    drop(session);

    // Carried on: the heap is there, and can be walked onto.
    let mut again = start(physics(), &[], Some(read.clone()))?;
    let carried = saved(&again)?;
    expect(heaps(&carried.damage) == 1, || {
        format!("the heap did not survive the save: {:?}", carried.damage)
    })?;
    let front_m = CABIN_NORTH_M - super::HOUSE_HALF_DEPTH_M;
    super::traversal::walk_to(
        &mut again,
        "walking up to the heap",
        (SAPLINGS_EAST_M, front_m - 4.0),
        1.0,
        60.0,
    )?;
    again.set(|input| {
        input.forward = 1.0;
        input.heading_rad = 0.0;
    });
    let (mut walked_in_m, mut stood_up_m) = (0.0_f64, 0.0_f64);
    for _ in 0..60 {
        let now = again.run("walking onto the heap", 0.1)?;
        walked_in_m = walked_in_m.max(now.north_m - front_m);
        stood_up_m = stood_up_m.max(now.clearance_m);
    }
    expect(
        !has_walls || (walked_in_m > 1.0 && stood_up_m > 0.4),
        || format!("the player got {walked_in_m:.1} m in and {stood_up_m:.1} m up"),
    )?;
    frames += again.frames;
    drop(again);

    // From far off, with nobody near the heap for long.
    let mut far = read;
    let there = Coast::new()?.place(0.0, FAR_M);
    (far.latitude_rad, far.longitude_rad) = (there.latitude_rad, there.longitude_rad);
    (far.height_m, far.car) = (None, None);
    let mut gone = start(physics(), &[("structure.rebuilt_s", REBUILT_S)], Some(far))?;
    gone.run("nobody being near", REBUILT_S + 6.0)?;
    let rebuilt = resource::<CollapseWatch>(&gone).rebuilt;
    let left = saved(&gone)?.damage;
    expect(rebuilt == 1 && heaps(&left) == 0, || {
        format!("the cabin was built again {rebuilt} times: {left:?}")
    })?;
    frames += gone.frames;

    Ok(CollapseReport {
        blasted: watch.blasted,
        gave_way: watch.gave_way,
        fell_after_s,
        pieces,
        walked_in_m,
        stood_up_m,
        frames,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_null::NullPhysics;

    #[test]
    fn a_cabin_falls_when_a_wall_is_blown_in_and_is_built_again() {
        let report = check_collapse(|| Box::new(NullPhysics::new())).unwrap();
        assert!(report.blasted >= 4, "{report:?}");
    }

    #[test]
    fn the_meshes_and_the_damage_book_mean_the_same_by_fallen() {
        assert_eq!(ow_built::FALLEN, ow_destruction::FALLEN);
        assert_eq!(ow_built::WALL_SECTIONS, ow_destruction::FRONT_DOOR);
    }
}
