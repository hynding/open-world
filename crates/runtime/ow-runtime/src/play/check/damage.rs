//! The headless damage check.
//!
//! A car is driven at a row of young trees on the made-up coast. One
//! comes down; the check then drives on until the tile the tree stood in
//! has been dropped, backs up until it has been read again, saves the
//! session and carries on from the save in a new one. What is not as
//! built must be the same at every step, for the server and for the
//! player.

use super::{Coast, LEVEL, Session, expect, lock};
use crate::play::DamageWatch;
use ow_destruction::DamageBook;
use ow_geo::TileId;
use ow_port_physics::PhysicsPort;
use ow_session::{PlayerActivity, SaveGame};

/// How many tiles the coast reaches from the start for this check: far
/// enough north to leave the trees' tile behind.
const RINGS: u32 = 6;
/// How far north of the start the row of young trees stands, in metres:
/// outside the tiles kept around the start.
const SAPLINGS_NORTH_M: f64 = 700.0;

/// What the damage check measured.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DamageReport {
    /// How many trees the car brought down.
    pub felled: usize,
    /// How fast the car was going when it reached the trees, in metres
    /// per second.
    pub struck_at_m_s: f64,
    /// How fast it was going just after, in metres per second.
    pub kept_m_s: f64,
    /// How many loose pieces the trees left.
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

fn told(session: &Session) -> DamageBook {
    lock(&session.shared).damage.clone()
}

/// Fells a tree with a car on `physics`, drops and reads back its tile,
/// saves and loads, and reports what happened, or says what went wrong.
///
/// `physics` is asked for an adapter twice: once for the session that
/// does the damage and once for the one carried on from its save.
pub fn check_damage(physics: impl Fn() -> Box<dyn PhysicsPort>) -> Result<DamageReport, String> {
    use PlayerActivity::{Driving, OnFoot};
    let coast = || -> Result<Coast, String> {
        let mut coast = Coast::reaching(RINGS)?;
        coast.saplings_north_m = Some(SAPLINGS_NORTH_M);
        Ok(coast)
    };
    let mut session = Session::start(physics(), coast()?, |_| {})?;
    let stood = session.until("standing on the ground", 20.0, |m| m.activity == OnFoot)?;

    // To the car and north, flat out.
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
    let nearing = session.until("driving to the trees", 180.0, |m| {
        m.north_m >= SAPLINGS_NORTH_M - 8.0
    })?;
    expect(
        told(&session).is_empty() && watch(&session).felled == 0,
        || "something was damaged before the car reached the trees".to_owned(),
    )?;
    let through = session.until("driving through the trees", 10.0, |m| {
        m.north_m >= SAPLINGS_NORTH_M + 6.0
    })?;
    session.run("the pieces falling", 1.5)?;

    // A tree is down, the player has been told, and there are pieces.
    let after = watch(&session);
    let book = saved(&session)?.damage;
    let felled = book
        .tiles()
        .flat_map(|(_, damage)| damage.iter())
        .filter(|(_, condition)| condition.is_destroyed())
        .count();
    expect(felled >= 1 && after.felled as usize == felled, || {
        format!(
            "a car at {:.1} m/s brought down {felled} trees ({} by the server's count): {book:?}",
            nearing.speed_m_s, after.felled
        )
    })?;
    expect(after.pieces >= felled * 2, || {
        format!(
            "{felled} felled trees left only {} loose pieces",
            after.pieces
        )
    })?;
    expect(told(&session) == book, || {
        format!("the player was told {:?}, not {book:?}", told(&session))
    })?;
    expect(
        through.speed_m_s > 1.0 && through.speed_m_s < nearing.speed_m_s,
        || {
            format!(
                "the car should lose some speed to the tree and carry on: {:.1} then {:.1} m/s",
                nearing.speed_m_s, through.speed_m_s
            )
        },
    )?;

    // On north until the trees' tiles are two tiles behind, and wait for
    // them to be dropped.
    let tiles: Vec<TileId> = book.tiles().map(|(tile, _)| tile).collect();
    let far_row = tiles.iter().map(|tile| tile.y).max().unwrap_or(0) + 2;
    let row_of = |session: &Session, north_m: f64| {
        let at = session.coast.place(3.5, north_m);
        TileId::containing(LEVEL, at.latitude_rad, at.longitude_rad).y
    };
    let mut north_m = through.north_m;
    for _ in 0..(120.0 * super::RATE_HZ) as u32 {
        if row_of(&session, north_m) > far_row {
            break;
        }
        if let Some(moment) = session.step()? {
            north_m = moment.north_m;
        }
    }
    session.set(|input| {
        input.forward = 0.0;
        input.jump = true;
    });
    session.until("stopping the car", 30.0, |m| m.speed_m_s < 0.3)?;
    session.set(|input| input.jump = false);
    let mut dropped = false;
    for _ in 0..(20.0 * super::RATE_HZ) as u32 {
        session.step()?;
        let held = watch(&session).tiles_held;
        if !held.is_empty() && tiles.iter().all(|tile| !held.contains(tile)) {
            dropped = true;
            break;
        }
    }
    expect(dropped, || {
        format!(
            "the trees' tiles {tiles:?} were never dropped; held {:?}",
            watch(&session).tiles_held
        )
    })?;
    expect(watch(&session).trunks == 0, || {
        "trunks were kept for trees whose tile was dropped".to_owned()
    })?;

    // Back until the tiles have been read again: the trees are still down.
    session.set(|input| input.forward = -1.0);
    let mut read_again = false;
    for _ in 0..(240.0 * super::RATE_HZ) as u32 {
        session.step()?;
        let held = watch(&session).tiles_held;
        if tiles.iter().all(|tile| held.contains(tile)) {
            read_again = true;
            break;
        }
    }
    session.set(|input| {
        input.forward = 0.0;
        input.jump = true;
    });
    expect(read_again, || {
        format!("the trees' tiles {tiles:?} were never read again")
    })?;
    session.run("stopping", 2.0)?;
    let save = saved(&session)?;
    expect(save.damage == book && told(&session) == book, || {
        format!(
            "the damage changed when its tile was dropped and read again: {:?}",
            save.damage
        )
    })?;

    // Save, and carry on from the save in a new session.
    let bytes = save.encode();
    let read = SaveGame::decode(&bytes).map_err(|error| error.to_string())?;
    expect(read == save, || {
        "the save did not read back the same".to_owned()
    })?;
    let frames = session.frames;
    let at_save = session.coast.place(0.0, 0.0);
    let saved_at = {
        let frame = ow_geo::LocalFrame::at(at_save);
        let local = frame
            .to_local(ow_geo::Geodetic::new(save.latitude_rad, save.longitude_rad, 0.0).to_ecef());
        (local.x, -local.z)
    };
    drop(session);
    let mut again = Session::start(physics(), coast()?, |config| config.load = Some(read))?;
    let woke = again.until("standing where the game was saved", 30.0, |m| {
        m.activity == OnFoot
    })?;
    again.run("the world settling", 2.0)?;
    expect(
        (woke.east_m - saved_at.0).hypot(woke.north_m - saved_at.1) < 5.0,
        || format!("saved at {saved_at:?} but woke at {woke:?}"),
    )?;
    let status = again.status();
    expect(status.money_cents == save.money_cents, || {
        format!(
            "saved with {} cents but woke with {}",
            save.money_cents, status.money_cents
        )
    })?;
    let carried = saved(&again)?;
    expect(carried.damage == book && told(&again) == book, || {
        format!(
            "the damage did not survive the save: {:?} and the player was told {:?}",
            carried.damage,
            told(&again)
        )
    })?;
    expect(
        carried.world_seconds >= save.world_seconds
            && carried.world_seconds < save.world_seconds + 60.0,
        || {
            format!(
                "saved at {} but carried on at {}",
                save.world_seconds, carried.world_seconds
            )
        },
    )?;
    expect(watch(&again).pieces == 0, || {
        "loose pieces came back with the save".to_owned()
    })?;

    Ok(DamageReport {
        felled,
        struck_at_m_s: nearing.speed_m_s,
        kept_m_s: through.speed_m_s,
        pieces: after.pieces,
        save_bytes: bytes.len(),
        frames: frames + again.frames,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_null::NullPhysics;

    #[test]
    fn a_felled_tree_stays_down_through_a_dropped_tile_and_a_save() {
        let report = check_damage(|| Box::new(NullPhysics::new())).unwrap();
        assert!(report.felled >= 1, "{report:?}");
        assert!(report.kept_m_s < report.struck_at_m_s, "{report:?}");
        assert!(report.save_bytes > 60, "{report:?}");
    }
}
