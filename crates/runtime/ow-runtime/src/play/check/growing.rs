//! The headless check of what grows.
//!
//! The player sows a bed in the earth before them, waters it and picks what is ripe. They plant
//! an orange tree; a year later, after the world has been saved and read again, it bears and
//! they pick from it. A tree that was felled long ago stands again, and it is a small one. A
//! gale tears limbs off a tree, and it goes on standing.

use super::sound::heard_in;
use super::strike::resource;
use super::traversal::walk_to;
use super::{Coast, LEVEL, ORANGE_TREE_M, Session, expect};
use crate::play::{GardenWatch, GrowingWatch, OrchardWatch, PlayConfig};
use ow_built::TREE_LIMBS;
use ow_destruction::{Condition, ObjectKey, ObjectKind};
use ow_geo::TileId;
use ow_port_physics::PhysicsPort;
use ow_session::{KeptMark, PlayerActivity, SaveGame};
use ow_sky::WorldTime;
use ow_sound::NoiseKind;
use ow_weather::WeatherKind;

/// Where the town's own tree stands, where a wide one does for the gale, and where the player
/// plants, in metres east and north of the start.
const TREE_AT_M: (f64, f64) = (0.0, 14.0);
const WIDE_TREE_AT_M: (f64, f64) = (24.0, 8.0);
const GARDEN_AT_M: (f64, f64) = (-12.0, 12.0);
/// How far from a trunk the player stops, in metres.
const BESIDE_M: f64 = 1.6;
/// How many seconds a bed takes here, for what takes 45 days in life.
const RIPE_IN_S: f64 = 8.0;
const RIPE_DAYS: f64 = 45.0;
const DAY_S: f64 = 86_400.0;
const YEAR_DAYS: f64 = 365.0;
/// In UTC, when it is morning at the coast.
const MORNING_H: u32 = 18;
/// How long the gale blows at most, in seconds.
const GALE_S: u32 = 90;

/// What the check of what grows measured.
#[derive(Debug, Clone, PartialEq)]
pub struct GrowingReport {
    /// What came of the garden.
    pub garden: GardenWatch,
    /// How many limbs the gale tore off.
    pub limbs_torn: u32,
    /// How many frames the sessions took.
    pub frames: u32,
}

/// A session by a tree of the town in January with something in the bag.
fn start(
    physics: Box<dyn PhysicsPort>,
    carries: &str,
    change: impl FnOnce(&mut PlayConfig),
) -> Result<Session, String> {
    let mut coast = Coast::new()?;
    coast.orange_tree_m = Some(TREE_AT_M);
    coast.spreading_tree_m = Some(WIDE_TREE_AT_M);
    let mut session = Session::start(physics, coast, |config| {
        config.start_time = WorldTime::from_utc(2024, 1, 10, MORNING_H, 0, 0.0);
        config.carries = vec![(carries.to_owned(), 1)];
        for (rule, value) in [
            ("economy.starter_gear", 0.0),
            ("ecology.plants", 0.0),
            ("growth.beds_pace", RIPE_DAYS * DAY_S / RIPE_IN_S),
        ] {
            let _ = config.rules.set(rule, value);
        }
        change(config);
    })?;
    session.until("standing on the ground", 20.0, |m| {
        m.activity == PlayerActivity::OnFoot
    })?;
    Ok(session)
}

/// Goes to a place and stands there, looking north.
fn stand_at(session: &mut Session, at_m: (f64, f64)) -> Result<(), String> {
    walk_to(session, "walking to the garden", at_m, 0.5, 60.0)?;
    session.set(|input| {
        (input.right, input.forward) = (0.0, 0.0);
        input.heading_rad = 0.0;
    });
    session.run("standing in the garden", 1.2)?;
    Ok(())
}

fn kept(session: &Session) -> Result<SaveGame, String> {
    let server = session.simulation.server().ok_or("no server half")?;
    let save = server.world().resource::<SaveGame>();
    let save = save.ok_or("there is nothing to save")?;
    SaveGame::decode(&save.encode()).map_err(|error| error.to_string())
}

/// Sows a bed and picks from it.
fn bed(physics: Box<dyn PhysicsPort>) -> Result<(GardenWatch, u32), String> {
    let mut session = start(physics, "lettuce-seedlings", |_| {})?;
    stand_at(&mut session, GARDEN_AT_M)?;
    let offered = session.status().prompt;
    expect(offered.contains("sows it"), || {
        format!("nobody may sow here: {offered:?}")
    })?;
    session.set(|input| input.strike_presses += 1);
    session.run("sowing", 2.5)?;
    let sown: GardenWatch = resource(&session);
    expect(sown.sown == 1 && sown.beds.len() == 1, || {
        format!("nothing was sown: {sown:?}, {:?}", session.status())
    })?;
    let save = kept(&session)?;
    expect(
        save.garden.beds.len() == 1 && save.garden.beds.iter().all(|kept| kept.bed.is_some()),
        || format!("the bed is not kept: {:?}", save.garden.beds),
    )?;
    session.run("waiting for it", RIPE_IN_S)?;
    let offered = session.status().prompt;
    expect(offered.contains("pick the lettuce"), || {
        let garden: GardenWatch = resource(&session);
        format!("it does not get ripe: {offered:?}, {garden:?}")
    })?;
    session.set(|input| input.use_presses += 1);
    session.run("picking it", 1.5)?;
    let picked: GardenWatch = resource(&session);
    expect(picked.picked == 1, || {
        format!("nothing was picked: {picked:?}")
    })?;
    let bag = kept(&session)?.belongings;
    expect(
        bag.iter()
            .any(|(item, count)| item == "lettuce" && *count > 1),
        || format!("no lettuce in the bag: {bag:?}"),
    )?;
    heard_in(&session, &[NoiseKind::Sows, NoiseKind::Picks])?;
    Ok((picked, session.frames))
}

/// Plants an orange tree, and picks from it after a year.
fn own_tree(
    physics: Box<dyn PhysicsPort>,
    again: Box<dyn PhysicsPort>,
) -> Result<(GardenWatch, u32), String> {
    let mut session = start(physics, "young-orange-tree", |_| {})?;
    stand_at(&mut session, GARDEN_AT_M)?;
    session.set(|input| input.strike_presses += 1);
    session.run("planting a tree", 2.5)?;
    let garden: GardenWatch = resource(&session);
    let grows: GrowingWatch = resource(&session);
    expect(garden.planted == 1 && grows.players_own == 1, || {
        format!("nothing was planted: {garden:?}, {grows:?}")
    })?;
    expect(grows.told > 0, || "no player is told of it".to_owned())?;
    let offered = session.status().prompt;
    expect(!offered.contains("pick an orange"), || {
        "a tree bears on the day it is planted".to_owned()
    })?;
    let mut save = kept(&session)?;
    save.world_seconds += YEAR_DAYS * DAY_S;
    let frames = session.frames;
    drop(session);

    let mut session = start(again, "kite", |config| config.load = Some(save))?;
    session.run("coming back after a year", 2.0)?;
    let offered = session.status().prompt;
    expect(offered.contains("pick an orange"), || {
        let grows: GrowingWatch = resource(&session);
        format!("a tree planted a year ago does not bear: {offered:?}, {grows:?}")
    })?;
    session.set(|input| input.use_presses += 1);
    session.run("picking an orange", 1.0)?;
    let picked: OrchardWatch = resource(&session);
    expect(picked.picked == 1, || {
        format!("nobody can pick from it: {picked:?}")
    })?;
    Ok((garden, frames + session.frames))
}

/// Comes to where a tree was felled long ago.
fn felled(physics: Box<dyn PhysicsPort>) -> Result<u32, String> {
    let coast = Coast::new()?;
    let at = coast.place(TREE_AT_M.0, TREE_AT_M.1);
    let tile = TileId::containing(LEVEL, at.latitude_rad, at.longitude_rad);
    let now = WorldTime::from_utc(2024, 1, 10, MORNING_H, 0, 0.0).unix_seconds;
    let key = ObjectKey::new(ObjectKind::Tree, 0);
    let mut save = SaveGame {
        latitude_rad: coast.start.latitude_rad,
        longitude_rad: coast.start.longitude_rad,
        health: 1.0,
        world_seconds: now,
        ..SaveGame::default()
    };
    save.damage.set(tile, key, Condition::IN_PIECES);
    save.marks.push(KeptMark {
        tile,
        key,
        since_s: now - 60.0 * DAY_S,
        stands: Some((at.latitude_rad, at.longitude_rad)),
    });
    let mut session = start(physics, "kite", |config| {
        config.load = Some(save);
        let _ = config.rules.set("mending.beyond_m", 0.0);
    })?;
    session.run("the town planting", 4.0)?;
    let grows: GrowingWatch = resource(&session);
    let server = session.simulation.server().ok_or("no server half")?;
    let save = server.world().resource::<SaveGame>();
    let save = save.ok_or("there is nothing to save")?;
    expect(
        grows.replanted == 1 && save.damage.condition(tile, key).is_as_built(),
        || format!("the town did not plant a tree: {grows:?}"),
    )?;
    let young = save.garden.grove.find(tile, 1, 0);
    let young = young.ok_or("it is not written down that the tree is young")?;
    let tree = young.tree(save.garden.grove.day, save.garden.grove.pace);
    expect(tree.height_m < ORANGE_TREE_M * 0.7, || {
        format!("the tree came back {} m high", tree.height_m)
    })?;
    let near = (TREE_AT_M.0, TREE_AT_M.1 - BESIDE_M);
    stand_at(&mut session, near)?;
    let offered = session.status().prompt;
    expect(!offered.contains("orange"), || {
        "a tree that was just planted bears".to_owned()
    })?;
    Ok(session.frames)
}

/// Stands by a tree in a gale.
fn gale(physics: Box<dyn PhysicsPort>) -> Result<(u32, u32), String> {
    let mut session = start(physics, "kite", |config| {
        let storm = f64::from(WeatherKind::Storm.number());
        let _ = config.rules.set("weather.fixed", storm);
        let _ = config.rules.set("growth.storms_from_m_s", 1.0);
    })?;
    let mut torn = 0;
    for _ in 0..GALE_S {
        session.run("standing in a gale", 1.0)?;
        torn = resource::<GrowingWatch>(&session).limbs_torn;
        if torn > 0 {
            break;
        }
    }
    let save = kept(&session)?;
    let lost: u32 = save
        .damage
        .tiles()
        .flat_map(|(_, damage)| damage.iter())
        .filter(|(key, it)| key.kind == ObjectKind::Tree && !it.is_destroyed())
        .map(|(_, it)| it.lost_walls.count_ones())
        .sum();
    expect(
        torn > 0 && lost == torn && torn <= TREE_LIMBS as u32,
        || format!("{torn} limbs came down and {lost} are missing"),
    )?;
    heard_in(&session, &[NoiseKind::LimbFalls])?;
    Ok((torn, session.frames))
}

/// Grows things on what `physics` makes and reports how it went, or says what went wrong.
pub fn check_growing(physics: impl Fn() -> Box<dyn PhysicsPort>) -> Result<GrowingReport, String> {
    let (mut garden, bed_frames) = bed(physics())?;
    let (own, tree_frames) = own_tree(physics(), physics())?;
    garden.planted = own.planted;
    let felled_frames = felled(physics())?;
    let (limbs_torn, gale_frames) = gale(physics())?;
    Ok(GrowingReport {
        garden,
        limbs_torn,
        frames: bed_frames + tree_frames + felled_frames + gale_frames,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_null::NullPhysics;

    #[test]
    fn what_is_sown_planted_felled_and_torn_grows_as_it_should() {
        let report = check_growing(|| Box::new(NullPhysics::new())).unwrap();
        assert_eq!(report.garden.planted, 1, "{report:?}");
    }
}
