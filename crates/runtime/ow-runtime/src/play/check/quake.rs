//! The headless check of earthquakes.
//!
//! A great earthquake under the made-up town must be told to the
//! player, shake for its time and stop, throw everyone off their feet,
//! the player among them, bring down part of a wall of the buildings
//! and leave that in the game that is saved. A moderate one must set
//! people running and throw nobody down, and be followed by smaller ones. With earthquakes switched off
//! the ground must not move.

use super::{Coast, Session, expect};
use crate::play::{CollapseWatch, ConflictWatch, DamageWatch, QuakeWatch, Shake};
use ow_destruction::{ObjectKind, SHOP_GLASS, shaking_seconds};
use ow_port_physics::PhysicsPort;
use ow_session::{PlayerActivity, SaveGame};

/// The magnitude of the great earthquake of the check.
const GREAT: f64 = 8.0;
/// The magnitude of the moderate one.
const MODERATE: f64 = 6.7;

/// How long the aftershocks of the check take to come, in seconds.
const AFTER_WITHIN_S: f64 = 60.0;

/// What the check of earthquakes measured.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct QuakeReport {
    /// The fastest the ground moved in the great earthquake, in metres
    /// per second.
    pub great_peak_m_s: f64,
    /// How long it shook, in seconds.
    pub great_seconds: f64,
    /// How many buildings stood in reach and how many lost part of a wall.
    pub buildings_shaken_and_damaged: (u32, u32),
    /// How many wall sections the saved game has down.
    pub sections_saved: usize,
    /// How many people lost their footing.
    pub people_fell: u32,
    /// The fastest the ground moved in the moderate earthquake, in
    /// metres per second.
    pub moderate_peak_m_s: f64,
    /// How many people ran from the moderate earthquake.
    pub moderate_ran: u32,
    /// How many aftershocks came after a moderate earthquake, with little time
    /// between them.
    pub aftershocks: u32,
    /// How many frames the sessions took.
    pub frames: u32,
}

fn quake(session: &Session) -> QuakeWatch {
    session
        .simulation
        .server()
        .and_then(|server| server.world().resource::<QuakeWatch>())
        .copied()
        .unwrap_or_default()
}

fn ask(session: &mut Session, magnitude: f64) -> Result<(), String> {
    session
        .simulation
        .server_mut()
        .ok_or("no server half")?
        .world_mut()
        .insert_resource(Shake { magnitude });
    Ok(())
}

fn town(physics: Box<dyn PhysicsPort>, switched_on: bool) -> Result<Session, String> {
    let mut session = Session::start(physics, Coast::with_town()?, |config| {
        if !switched_on {
            let _ = config.rules.set("quake.enabled", 0.0);
        }
    })?;
    session.until("standing on the ground", 20.0, |m| {
        m.activity == PlayerActivity::OnFoot
    })?;
    session.run("the town waking", 3.0)?;
    Ok(session)
}

/// Shakes the made-up town on `physics` and reports what happened, or
/// says what went wrong.
///
/// `physics` is asked for an adapter four times: for the great
/// earthquake, the moderate one, its aftershocks, and the session with them
/// switched off.
pub fn check_quake(physics: impl Fn() -> Box<dyn PhysicsPort>) -> Result<QuakeReport, String> {
    let mut session = town(physics(), true)?;
    let people = session
        .simulation
        .server()
        .and_then(|server| server.world().resource::<ConflictWatch>())
        .map_or(0, |watch| watch.people);
    ask(&mut session, GREAT)?;
    session.run("the earthquake beginning", 0.5)?;
    let begun = quake(&session);
    expect(begun.quakes == 1 && begun.peak_m_s > 2.0, || {
        format!("a magnitude {GREAT} earthquake should be violent: {begun:?}")
    })?;
    expect(
        (begun.seconds - shaking_seconds(GREAT)).abs() < 1e-9 && begun.seconds > 20.0,
        || format!("it should shake for a long time: {begun:?}"),
    )?;
    let told = session.status().prompt;
    expect(told.contains("earthquake"), || {
        format!("the player was not told: {told:?}")
    })?;

    // At its strongest the player is shown the ground moving and is on
    // the ground with everyone else.
    session.run("the shaking swelling", begun.seconds * 0.25)?;
    let strongest = session.status();
    expect(
        f64::from(strongest.shaking_m_s) > begun.peak_m_s * 0.8,
        || {
            format!(
                "the player is shown {} m/s of {begun:?}",
                strongest.shaking_m_s
            )
        },
    )?;
    expect(strongest.activity == PlayerActivity::Down, || {
        format!("the player kept their feet: {:?}", strongest.activity)
    })?;
    let fallen = quake(&session);
    expect(
        people >= 1 && fallen.people_fell as usize == people && fallen.players_fell == 1,
        || format!("{people} people were out; {fallen:?}"),
    )?;

    session.run("the shaking dying away", begun.seconds * 0.8)?;
    let over = quake(&session);
    expect(
        over.shaking_m_s == 0.0 && session.status().shaking_m_s == 0.0,
        || format!("the ground is still moving after its time: {over:?}"),
    )?;
    expect(
        over.buildings_shaken >= 2 && over.buildings_damaged == over.buildings_shaken,
        || format!("every building should have lost part of a wall: {over:?}"),
    )?;
    expect(over.sections_lost >= over.buildings_damaged, || {
        format!("buildings were damaged but no sections are down: {over:?}")
    })?;
    let server = session.simulation.server().ok_or("no server half")?;
    let breached = server
        .world()
        .resource::<DamageWatch>()
        .map_or(0, |watch| watch.breached);
    expect(breached == over.sections_lost, || {
        format!("the damage watch counts {breached} sections down; {over:?}")
    })?;
    let (sections_saved, windows_saved) = server
        .world()
        .resource::<SaveGame>()
        .map(|save| {
            save.damage
                .tiles()
                .flat_map(|(_, damage)| damage.iter())
                .filter(|(key, _)| key.kind == ObjectKind::Building)
                .fold((0, 0), |(walls, windows), (_, condition)| {
                    let all = condition.lost_walls.count_ones() as usize;
                    let glass = usize::from(condition.wall_is_lost(SHOP_GLASS))
                        + usize::from(condition.wall_is_lost(SHOP_GLASS + 1));
                    (walls + all - glass, windows + glass)
                })
        })
        .ok_or("the session keeps no save")?;
    expect(
        windows_saved == over.windows_broken as usize && windows_saved > 0,
        || format!("{windows_saved} broken shop windows are in the save; {over:?}"),
    )?;
    // What the wall beside a hole could not bear is gone as well.
    let ruins: CollapseWatch = server.world().resource().copied().unwrap_or_default();
    expect(
        sections_saved == (over.sections_lost + ruins.gave_way) as usize,
        || format!("{sections_saved} sections are in the save; {over:?}, {ruins:?}"),
    )?;
    expect(ruins.fallen >= over.buildings_to_fall, || {
        format!("buildings that were to fall did not: {over:?}, {ruins:?}")
    })?;
    let up = session.until("getting up", 15.0, |m| m.activity == PlayerActivity::OnFoot)?;
    expect(up.health > 0.99, || {
        format!("losing their footing hurt the player: {up:?}")
    })?;
    // A second one cannot start while the first goes on, but can after.
    ask(&mut session, GREAT)?;
    session.run("another beginning", 0.5)?;
    expect(quake(&session).quakes == 2, || {
        "a second earthquake did not start after the first".to_owned()
    })?;
    let frames = session.frames;
    drop(session);

    // A moderate earthquake: people run, nobody is thrown down.
    let mut moderate = town(physics(), true)?;
    ask(&mut moderate, MODERATE)?;
    moderate.run("the moderate earthquake", shaking_seconds(MODERATE) + 1.0)?;
    let seen = quake(&moderate);
    expect(
        seen.quakes == 1 && seen.peak_m_s > 0.3 && seen.peak_m_s < 0.8,
        || format!("a magnitude {MODERATE} earthquake: {seen:?}"),
    )?;
    expect(
        seen.people_fell == 0 && seen.players_fell == 0 && seen.people_ran >= 1,
        || format!("in a moderate earthquake people should run and not fall: {seen:?}"),
    )?;
    expect(moderate.status().activity == PlayerActivity::OnFoot, || {
        "a moderate earthquake threw the player down".to_owned()
    })?;
    let moderate_frames = moderate.frames;
    drop(moderate);

    // Aftershocks follow by themselves, and stop.
    let mut after = Session::start(physics(), Coast::with_town()?, |config| {
        let _ = config.rules.set("quake.aftershocks_over_s", AFTER_WITHIN_S);
    })?;
    after.until("standing on the ground", 20.0, |m| {
        m.activity == PlayerActivity::OnFoot
    })?;
    ask(&mut after, MODERATE)?;
    after.run("the earthquake", 1.0)?;
    let expected = quake(&after).to_come;
    expect(expected >= 2, || {
        format!("a magnitude {MODERATE} earthquake should have aftershocks: {expected}")
    })?;
    // One that comes while another shakes waits for its turn.
    let most_s = shaking_seconds(MODERATE) * f64::from(expected + 1);
    after.run("the aftershocks", AFTER_WITHIN_S + most_s)?;
    let shaken = quake(&after);
    expect(
        shaken.quakes == 1 && shaken.aftershocks == expected && shaken.to_come == 0,
        || format!("{expected} aftershocks were to come: {shaken:?}"),
    )?;
    let after_frames = after.frames;
    drop(after);

    // Switched off: the ground does not move.
    let mut still = town(physics(), false)?;
    ask(&mut still, GREAT)?;
    still.run("nothing happening", 3.0)?;
    let nothing = quake(&still);
    expect(
        nothing.quakes == 0 && still.status().shaking_m_s == 0.0,
        || format!("with earthquakes off the ground moved: {nothing:?}"),
    )?;

    Ok(QuakeReport {
        great_peak_m_s: begun.peak_m_s,
        great_seconds: begun.seconds,
        buildings_shaken_and_damaged: (over.buildings_shaken, over.buildings_damaged),
        sections_saved,
        people_fell: fallen.people_fell,
        moderate_peak_m_s: seen.peak_m_s,
        moderate_ran: seen.people_ran,
        aftershocks: shaken.aftershocks,
        frames: frames + moderate_frames + after_frames + still.frames,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_null::NullPhysics;

    #[test]
    fn a_great_earthquake_throws_people_down_and_brings_walls_down() {
        let report = check_quake(|| Box::new(NullPhysics::new())).unwrap();
        assert!(report.sections_saved >= 2, "{report:?}");
    }
}
