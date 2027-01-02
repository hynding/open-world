//! The headless check of buildings that come down.
//!
//! Gas goes off before a timber cabin on the made-up coast, with the player some way behind it
//! and then walking up. The wall that looks its way must be broken, what is left must give way,
//! and the cabin must fall, be written down as fallen and leave rubble. A world with collisions
//! must let the player walk onto the heap, where the wall stopped them before. All that must
//! still be so when the session is saved and carried on, and the cabin must be built again once
//! nobody has been near for long. With falling switched off the same blast must leave the cabin
//! standing.
//!
//! Then the same before a building of several storeys, which comes down a wing at a time: one
//! wing must fall, a while after the blast, with the others standing, and leave a heap that can
//! be walked onto. Its record must outlive the session. Blasts round the rest of it must bring
//! that down too, not all at once, until nothing but a heap is left.

use super::sound::said;
use super::strike::resource;
use super::{Coast, SAPLINGS_EAST_M, Session, expect, lock};
use crate::play::{CollapseWatch, DamageWatch, GoOff, NoiseWatch};
use ow_built::is_on_roof_of;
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

/// How far north of the start the middle of the large building is, in metres, and the energy of
/// the blasts before it in joules.
const LARGE_NORTH_M: f64 = 71.0;
const LARGE_BLAST_J: f64 = 1.5e8;
/// Where the blasts are round it, in metres east and north of its middle: the first at its
/// south-west corner, and then on round it.
const FIRST_BLAST_M: (f64, f64) = (-29.0, -19.0);
const MORE_BLASTS_M: [(f64, f64); 5] = [
    (0.0, -19.0),
    (29.0, -19.0),
    (29.0, 19.0),
    (0.0, 19.0),
    (-29.0, 19.0),
];
/// How soon a wing has to have fallen, and all of it, in seconds.
const WING_WITHIN_S: f64 = 8.0;
const ALL_WITHIN_S: f64 = 40.0;

/// How far north of the start the cabin behind the large building is, in metres.
const BEHIND_NORTH_M: f64 = LARGE_NORTH_M + 24.0;

/// The most buildings the made-up coast has in one tile.
const BUILDINGS: u32 = 64;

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

/// What the check of large buildings that come down measured.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LargeCollapseReport {
    /// How long after the blast the first wing fell, in seconds.
    pub wing_after_s: f64,
    /// How many wings were down when the first blast had done its work.
    pub wings: u32,
    /// How many came down in all.
    pub wings_in_all: u32,
    /// How long it took from the first of the other blasts until nothing stood, in seconds.
    pub all_after_s: f64,
    /// How far into where the wing was the player walked, in metres.
    pub walked_in_m: f64,
    /// How many frames the sessions took.
    pub frames: u32,
}

fn saved(session: &Session) -> Result<SaveGame, String> {
    session.saved()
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
    start_by(physics, rules, load, |coast| {
        coast.cabin_north_m = Some(CABIN_NORTH_M);
    })
}

/// The same with what `builds` puts on the coast.
fn start_by(
    physics: Box<dyn PhysicsPort>,
    rules: &[(&str, f64)],
    load: Option<SaveGame>,
    builds: impl FnOnce(&mut Coast),
) -> Result<Session, String> {
    let mut coast = Coast::new()?;
    builds(&mut coast);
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
    set_off_at(session, (SAPLINGS_EAST_M, north_m), BLAST_J)
}

/// Sets off a blast so many metres east and north of the start.
fn set_off_at(
    session: &mut Session,
    (east_m, north_m): (f64, f64),
    energy_j: f64,
) -> Result<(), String> {
    let mut place = session.coast.place(east_m, north_m);
    place.height_m = super::coast_height_m(north_m);
    let server = session.simulation.server_mut().ok_or("no server half")?;
    server
        .world_mut()
        .insert_resource(GoOff { place, energy_j });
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

/// Brings a building of several storeys down on `physics`, a wing at a time, and reports what
/// happened, or says what went wrong.
///
/// `physics` is asked for an adapter four times: for the building whose wings hold, the session
/// carried on from there, the building that falls, and the session carried on from its save.
pub fn check_large_collapse(
    physics: impl Fn() -> Box<dyn PhysicsPort>,
) -> Result<LargeCollapseReport, String> {
    let has_walls = physics().capabilities().triangle_meshes;
    let builds = |coast: &mut Coast| coast.large_north_m = Some(LARGE_NORTH_M);
    let by = |(east_m, north_m): (f64, f64)| (SAPLINGS_EAST_M + east_m, LARGE_NORTH_M + north_m);

    let mut still = start_by(physics(), &[("structure.frames_fall", 0.0)], None, builds)?;
    set_off_at(&mut still, by(FIRST_BLAST_M), LARGE_BLAST_J)?;
    still.run("the blast", WING_WITHIN_S)?;
    let watch: CollapseWatch = resource(&still);
    expect(watch.blasted >= 4 && watch.wings == 0, || {
        format!("no wing was to fall: {watch:?}")
    })?;
    let mut frames = still.frames;
    let hanging = saved(&still)?;
    drop(still);

    // Whoever carries on from there with the usual rules sees it come down after all.
    let mut after = start_by(physics(), &[], Some(hanging), builds)?;
    after.run("the wing left hanging", WING_WITHIN_S)?;
    let watch: CollapseWatch = resource(&after);
    expect(watch.wings >= 1, || {
        format!("the wing still hangs: {watch:?}")
    })?;
    frames += after.frames;
    drop(after);

    let mut session = start_by(physics(), &[], None, builds)?;
    set_off_at(&mut session, by(FIRST_BLAST_M), LARGE_BLAST_J)?;
    let mut wing_after_s = 0.0;
    while resource::<CollapseWatch>(&session).wings == 0 {
        session.run("the wing giving way", 0.1)?;
        wing_after_s += 0.1;
        expect(wing_after_s < WING_WITHIN_S, || {
            let watch: CollapseWatch = resource(&session);
            format!("every wing still stands: {watch:?}")
        })?;
    }
    expect(wing_after_s > 1.0, || {
        format!("it fell all at once, {wing_after_s:.2} s after the blast")
    })?;
    // It is heard to give all that while.
    let groans = said(&session, NoiseKind::Creak);
    expect(
        f64::from(groans) >= (wing_after_s / 3.0).floor().max(1.0),
        || format!("{groans} groans in {wing_after_s:.1} s"),
    )?;
    session.run("the rubble falling", WING_WITHIN_S)?;
    let first: CollapseWatch = resource(&session);
    expect(first.fallen == 0 && first.wings <= 3, || {
        format!("one blast at a corner brought too much down: {first:?}")
    })?;
    let save = saved(&session)?;
    let told = lock(&session.shared).damage.clone();
    expect(told == save.damage, || {
        format!("the player was told {told:?}, not {:?}", save.damage)
    })?;
    let read = SaveGame::decode(&save.encode()).map_err(|error| error.to_string())?;

    // The rest of it, one wall after another.
    let mut all_after_s = 0.0;
    for blast in MORE_BLASTS_M {
        set_off_at(&mut session, by(blast), LARGE_BLAST_J)?;
        session.run("the next blast", 1.0)?;
        all_after_s += 1.0;
    }
    while resource::<CollapseWatch>(&session).fallen == 0 {
        session.run("the rest coming down", 0.5)?;
        all_after_s += 0.5;
        expect(all_after_s < ALL_WITHIN_S, || {
            let watch: CollapseWatch = resource(&session);
            format!("some of it still stands: {watch:?}")
        })?;
    }
    session.run("the last of the rubble falling", WING_WITHIN_S)?;
    let last: CollapseWatch = resource(&session);
    let left = saved(&session)?.damage;
    expect(last.wings > first.wings + 1 && heaps(&left) == 1, || {
        format!("{last:?} and then {} heaps", heaps(&left))
    })?;
    let off_roof = (left.tiles())
        .flat_map(|(_, damage)| damage.iter())
        .filter(|(key, condition)| {
            key.kind == ObjectKind::Prop
                && (0..BUILDINGS).any(|building| is_on_roof_of(building, key.index))
                && condition.is_destroyed()
        })
        .count();
    expect(off_roof >= 2, || {
        format!("{off_roof} things came down with the roof they stood on")
    })?;
    frames += session.frames;
    drop(session);

    // Carried on from when one wing was down: that can be walked into, where there was a wall.
    let mut again = start_by(physics(), &[], Some(read), builds)?;
    let front_m = LARGE_NORTH_M - super::LARGE_HALF_M.1;
    let east_m = SAPLINGS_EAST_M - super::LARGE_HALF_M.0 + 6.0;
    super::traversal::walk_to(
        &mut again,
        "walking up to the wing",
        (east_m, front_m - 6.0),
        1.0,
        90.0,
    )?;
    again.set(|input| {
        input.forward = 1.0;
        input.heading_rad = 0.0;
    });
    let mut walked_in_m = 0.0_f64;
    for _ in 0..80 {
        let now = again.run("walking onto the heap", 0.1)?;
        walked_in_m = walked_in_m.max(now.north_m - front_m);
    }
    expect(!has_walls || walked_in_m > 1.0, || {
        format!("the player got {walked_in_m:.1} m in")
    })?;
    frames += again.frames;

    Ok(LargeCollapseReport {
        wing_after_s,
        wings: first.wings,
        wings_in_all: last.wings,
        all_after_s,
        walked_in_m,
        frames,
    })
}

/// Brings a wing of a large building down on `physics` with a cabin behind it, once where what
/// falls strikes nothing and once where it does. Returns how many sections of the cabin's walls
/// it broke, or says what went wrong.
pub fn check_struck_neighbour(physics: impl Fn() -> Box<dyn PhysicsPort>) -> Result<u32, String> {
    let mut found = Vec::new();
    for share in [0.0, 1.0] {
        let rules = [("structure.strikes_share", share)];
        let mut session = start_by(physics(), &rules, None, |coast| {
            coast.large_north_m = Some(LARGE_NORTH_M);
            coast.cabin_north_m = Some(BEHIND_NORTH_M);
        })?;
        let (east_m, north_m) = FIRST_BLAST_M;
        let before = (SAPLINGS_EAST_M + east_m, LARGE_NORTH_M + north_m);
        set_off_at(&mut session, before, LARGE_BLAST_J)?;
        session.run("the wing coming down", WING_WITHIN_S)?;
        found.push(resource::<CollapseWatch>(&session));
    }
    let [apart, near] = found.as_slice() else {
        return Err("two sessions were to be played".to_owned());
    };
    expect(
        apart.wings >= 1 && apart.struck == 0 && near.wings >= 1 && near.struck >= 1,
        || format!("without a strike {apart:?}, with one {near:?}"),
    )?;
    Ok(near.struck)
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_null::NullPhysics;

    #[test]
    fn a_wing_that_falls_strikes_the_building_beside_it() {
        let struck = check_struck_neighbour(|| Box::new(NullPhysics::new())).unwrap();
        assert!((1..=10).contains(&struck), "{struck}");
    }

    #[test]
    fn a_cabin_falls_when_a_wall_is_blown_in_and_is_built_again() {
        let report = check_collapse(|| Box::new(NullPhysics::new())).unwrap();
        assert!(report.blasted >= 4, "{report:?}");
    }

    #[test]
    fn a_large_building_comes_down_a_wing_at_a_time() {
        let report = check_large_collapse(|| Box::new(NullPhysics::new())).unwrap();
        assert!(report.wings_in_all >= 4, "{report:?}");
    }

    #[test]
    fn the_meshes_and_the_damage_book_mean_the_same_by_fallen() {
        assert_eq!(ow_built::FALLEN, ow_destruction::FALLEN);
        assert_eq!(ow_built::WALL_SECTIONS, ow_destruction::FRONT_DOOR);
    }
}
