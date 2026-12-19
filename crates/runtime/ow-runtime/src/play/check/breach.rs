//! The headless check of holes knocked in walls.
//!
//! A car is driven flat out at the south wall of a timber cabin on the
//! made-up coast. The wall section it strikes must be written down as
//! knocked out, the player must be told, rubble must be left, and the
//! hole must still be there when the session is saved and carried on
//! from the save.

use super::{Coast, Session, expect, lock};
use crate::play::DamageWatch;
use ow_destruction::{DamageBook, ObjectKind};
use ow_port_physics::PhysicsPort;
use ow_session::{PlayerActivity, SaveGame};

/// How far north of the start the cabin's middle stands, in metres: far
/// enough for the car to be going fast when it gets there.
const CABIN_NORTH_M: f64 = 400.0;

/// What the check of holes in walls measured.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BreachReport {
    /// How fast the car was going when it reached the wall, in metres
    /// per second.
    pub struck_at_m_s: f64,
    /// How fast it was going a moment after, in metres per second: a
    /// world with solid walls stops it.
    pub after_m_s: f64,
    /// How many wall sections were knocked out.
    pub holes: usize,
    /// How many loose pieces the wall left.
    pub pieces: usize,
    /// The size of the saved game, in bytes.
    pub save_bytes: usize,
    /// How many frames both sessions took.
    pub frames: u32,
}

fn watch(session: &Session) -> DamageWatch {
    session
        .simulation
        .server()
        .and_then(|server| server.world().resource::<DamageWatch>())
        .cloned()
        .unwrap_or_default()
}

fn saved(session: &Session) -> Result<SaveGame, String> {
    session
        .simulation
        .server()
        .and_then(|server| server.world().resource::<SaveGame>())
        .cloned()
        .ok_or_else(|| "the session keeps no save".to_owned())
}

/// The wall sections knocked out of buildings in `book`.
fn holes(book: &DamageBook) -> usize {
    book.tiles()
        .flat_map(|(_, damage)| damage.iter())
        .filter(|(key, _)| key.kind == ObjectKind::Building)
        .map(|(_, condition)| condition.lost_walls.count_ones() as usize)
        .sum()
}

/// Drives a car into a timber wall on `physics`, saves and loads, and
/// reports what happened, or says what went wrong.
///
/// `physics` is asked for an adapter twice: once for the session that
/// does the damage and once for the one carried on from its save.
pub fn check_breach(physics: impl Fn() -> Box<dyn PhysicsPort>) -> Result<BreachReport, String> {
    use PlayerActivity::{Driving, OnFoot};
    let coast = || -> Result<Coast, String> {
        let mut coast = Coast::new()?;
        coast.cabin_north_m = Some(CABIN_NORTH_M);
        Ok(coast)
    };
    let mut session = Session::start(physics(), coast()?, |_| {})?;
    let stood = session.until("standing on the ground", 20.0, |m| m.activity == OnFoot)?;
    session.set(|input| {
        input.forward = 1.0;
        input.heading_rad = (3.5_f64).atan2(7.0) as f32;
    });
    session.until("walking to the car", 8.0, |m| m.distance_m(&stood) >= 5.0)?;
    session.set(|input| {
        input.forward = 0.0;
        input.use_presses += 1;
        input.heading_rad = 0.0;
    });
    session.until("getting into the car", 1.0, |m| m.activity == Driving)?;
    session.set(|input| input.forward = 1.0);
    let wall_north_m = CABIN_NORTH_M - super::HOUSE_HALF_DEPTH_M;
    let nearing = session.until("driving to the cabin", 120.0, |m| {
        m.north_m >= wall_north_m - 12.0
    })?;
    expect(
        lock(&session.shared).damage.is_empty() && watch(&session).breached == 0,
        || "something was damaged before the car reached the cabin".to_owned(),
    )?;
    session.run("driving into the wall", 1.5)?;
    session.set(|input| input.forward = 0.0);
    let after = session.run("the rubble falling", 1.5)?;

    let seen = watch(&session);
    let book = saved(&session)?.damage;
    let knocked = holes(&book);
    expect(knocked == 1 && seen.breached == 1, || {
        format!(
            "a car at {:.1} m/s knocked {knocked} holes in the cabin ({} by the server's \
             count): {book:?}",
            nearing.speed_m_s, seen.breached
        )
    })?;
    expect(seen.pieces >= 2, || {
        format!("the wall left only {} loose pieces", seen.pieces)
    })?;
    let told = lock(&session.shared).damage.clone();
    expect(told == book, || {
        format!("the player was told {told:?}, not {book:?}")
    })?;
    expect(seen.felled == 0, || {
        "a wall coming down was counted as a tree".to_owned()
    })?;

    // Save, and carry on from the save in a new session.
    let save = saved(&session)?;
    let bytes = save.encode();
    let read = SaveGame::decode(&bytes).map_err(|error| error.to_string())?;
    expect(read == save, || {
        "the save did not read back the same".to_owned()
    })?;
    let frames = session.frames;
    drop(session);
    let mut again = Session::start(physics(), coast()?, |config| config.load = Some(read))?;
    again.until("standing where the game was saved", 30.0, |m| {
        m.activity == OnFoot
    })?;
    again.run("the world settling", 2.0)?;
    let carried = saved(&again)?;
    let told = lock(&again.shared).damage.clone();
    expect(carried.damage == book && told == book, || {
        format!(
            "the hole did not survive the save: {:?} and the player was told {told:?}",
            carried.damage
        )
    })?;
    expect(watch(&again).breached == 0, || {
        "a hole from the save was counted as knocked in this session".to_owned()
    })?;

    Ok(BreachReport {
        struck_at_m_s: nearing.speed_m_s,
        after_m_s: after.speed_m_s,
        holes: knocked,
        pieces: seen.pieces,
        save_bytes: bytes.len(),
        frames: frames + again.frames,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_null::NullPhysics;

    #[test]
    fn a_car_at_speed_knocks_a_hole_in_a_timber_wall_and_the_hole_is_saved() {
        let report = check_breach(|| Box::new(NullPhysics::new())).unwrap();
        assert_eq!(report.holes, 1, "{report:?}");
        assert!(report.struck_at_m_s > 25.0, "{report:?}");
        assert!(report.pieces >= 2, "{report:?}");
    }
}
