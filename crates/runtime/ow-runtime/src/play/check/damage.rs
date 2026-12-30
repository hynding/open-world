//! The headless damage check.
//!
//! A car is driven at a row of young trees on the made-up coast. One
//! comes down; the check then drives on until the tile the tree stood in
//! has been dropped, backs up until it has been read again, saves the
//! session and carries on from the save in a new one. What is not as
//! built must be the same at every step, for the server and for the
//! player.

use super::{Coast, LEVEL, Moment, Session, expect, lock};
use crate::play::DamageWatch;
use ow_destruction::DamageBook;
use ow_geo::TileId;
use ow_port_physics::PhysicsPort;
use ow_session::{Appearance, PlayerActivity, SaveGame};
use std::f64::consts::{PI, TAU};

/// The radius of the Earth used to turn angles into metres on the ground.
const EARTH_RADIUS_M: f64 = 6_378_137.0;
/// How many tiles the coast reaches from the start for this check: far
/// enough north to leave the trees' tile behind.
const RINGS: u32 = 6;
/// How far north of the start the row of young trees stands, in metres:
/// outside the tiles kept around the start.
const SAPLINGS_NORTH_M: f64 = 700.0;
/// How far east of the start the car goes north, in metres.
const WAY_EAST_M: f64 = 3.5;
/// How fast it is driven once it is hurt, in metres per second: faster, the brakes may throw
/// it round.
const HURT_CAR_M_S: f64 = 15.0;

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

/// How dented the front, back, left and right are of the car that is worst off.
fn car_dents(session: &Session) -> [u8; 4] {
    let world = session.simulation.server().map(|server| server.world());
    let looks = world
        .into_iter()
        .flat_map(|world| world.iter::<Appearance>());
    looks
        .filter_map(|(_, look)| match look {
            Appearance::Figure { dents, .. } => Some(dents.sides()),
            _ => None,
        })
        .max_by_key(|sides| sides.iter().map(|side| u32::from(*side)).sum::<u32>())
        .unwrap_or_default()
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

/// Steers as a driver does whose hurt car pulls to one side: along the line due north that it
/// began on, `onward` 1 for forwards and -1 for backwards.
fn keep_to_the_way(session: &Session, now: &Moment, onward: f64) {
    let along_rad = if onward > 0.0 { 0.0 } else { PI };
    let back_rad = (-(now.east_m - WAY_EAST_M) * 0.02).clamp(-0.15, 0.15) * onward;
    let goes_rad = now.course_rad.unwrap_or(along_rad);
    let off_rad = (along_rad + back_rad - goes_rad + PI).rem_euclid(TAU) - PI;
    let right = (off_rad * 2.0 * onward).clamp(-1.0, 1.0);
    session.set(|input| input.right = right as f32);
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
        coast.saplings = Some((
            SAPLINGS_NORTH_M,
            super::SAPLING_HEIGHT_M,
            super::SAPLING_GAP_M,
        ));
        Ok(coast)
    };
    // Only the trees of this check stand in the car's way over the hills.
    let mut session = Session::start(physics(), coast()?, |config| {
        let _ = config.rules.set("ecology.plants", 0.0);
    })?;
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
            keep_to_the_way(&session, &moment, 1.0);
            // No faster than a hurt car is safe at.
            let forward = f32::from(moment.speed_m_s < HURT_CAR_M_S);
            session.set(|input| input.forward = forward);
        }
    }
    // Gently, for it is to come back the way it went.
    session.set(|input| input.forward = -0.25);
    let mut is_slow = false;
    for _ in 0..(60.0 * super::RATE_HZ) as u32 {
        if let Some(moment) = session.step()? {
            keep_to_the_way(&session, &moment, 1.0);
            is_slow = moment.speed_m_s < 2.0;
        }
        if is_slow {
            break;
        }
    }
    expect(is_slow, || "the car did not brake".to_owned())?;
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
        if let Some(moment) = session.step()? {
            keep_to_the_way(&session, &moment, -1.0);
        }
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
    session.set(|input| input.right = 0.0);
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
    let mut again = Session::start(physics(), coast()?, |config| {
        config.load = Some(read);
        let _ = config.rules.set("ecology.plants", 0.0);
    })?;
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
    // The car stands where it was left, as damaged as it was.
    let same_car = match (save.car, carried.car) {
        (Some(left), Some(found)) => {
            let north_m = (found.latitude_rad - left.latitude_rad) * EARTH_RADIUS_M;
            let east_m = (found.longitude_rad - left.longitude_rad)
                * EARTH_RADIUS_M
                * left.latitude_rad.cos();
            left.health < 1.0
                && (found.health - left.health).abs() < 1e-6
                && east_m.hypot(north_m) < 2.0
                && ow_math::wrap_angle(found.heading_rad - left.heading_rad).abs() < 0.2
        }
        _ => false,
    };
    expect(same_car, || {
        format!(
            "the car was left as {:?} and found as {:?}",
            save.car, carried.car
        )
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

/// How far north of the start the row of trees the car crashes through
/// stands, in metres.
const CRASH_ROW_NORTH_M: f64 = 400.0;
/// How tall those trees are, in metres: thick enough to take a good
/// deal of the car's speed and thin enough to come down.
const CRASH_TREE_HEIGHT_M: f32 = 8.0;
/// How far apart they stand, in metres: about a car and a trunk, so the
/// car strikes one or two.
const CRASH_ROW_GAP_M: f64 = 3.0;

/// What the crash check measured.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CrashReport {
    /// How fast the car was going when it reached the trees, in metres
    /// per second.
    pub struck_at_m_s: f64,
    /// How fast it was going just after, in metres per second.
    pub kept_m_s: f64,
    /// The share of its strength the car had left, 0 to 1.
    pub car_left: f64,
    /// The share of their health the driver lost, 0 to 1.
    pub driver_lost: f64,
    /// What mending the car cost, in cents.
    pub mending_cents: i64,
    /// How many frames the session took.
    pub frames: u32,
}

/// Crashes a car through a row of trees on `physics`, has it mended and
/// drives it away, and reports what happened, or says what went wrong.
pub fn check_crash(physics: Box<dyn PhysicsPort>) -> Result<CrashReport, String> {
    use PlayerActivity::{Driving, OnFoot};
    let mut coast = Coast::new()?;
    coast.saplings = Some((CRASH_ROW_NORTH_M, CRASH_TREE_HEIGHT_M, CRASH_ROW_GAP_M));
    let mut session = Session::start(physics, coast, |_| {})?;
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
    // A sound car is got into without being looked over.
    session.until("getting into the car", 1.0, |m| m.activity == Driving)?;
    session.set(|input| input.forward = 1.0);
    let nearing = session.until("driving to the trees", 120.0, |m| {
        m.north_m >= CRASH_ROW_NORTH_M - 8.0
    })?;
    expect(session.status().vehicle_damage == 0.0, || {
        "the car was damaged by being driven up a road".to_owned()
    })?;
    let through = session.until("crashing through the trees", 10.0, |m| {
        m.north_m >= CRASH_ROW_NORTH_M + 6.0
    })?;
    let crashed = session.status();
    let car_left = 1.0 - f64::from(crashed.vehicle_damage);
    let driver_lost = nearing.health - through.health;
    expect(
        car_left < 0.97 && through.speed_m_s < nearing.speed_m_s - 2.0,
        || {
            format!(
                "crashing through trees at {:.1} m/s left the car at {:.0}% doing {:.1} m/s",
                nearing.speed_m_s,
                car_left * 100.0,
                through.speed_m_s
            )
        },
    )?;
    expect(driver_lost > 0.0 && through.health > 0.0, || {
        format!(
            "the driver's health went from {} to {} in the crash",
            nearing.health, through.health
        )
    })?;

    let [front, back, left, right] = car_dents(&session);
    expect(front > 0 && front >= back.max(left).max(right), || {
        format!("a car driven into trees is dented {front}, {back}, {left} and {right}")
    })?;

    // Stop, get out, look the car over and pay to have it mended.
    session.set(|input| {
        input.forward = 0.0;
        input.jump = true;
    });
    session.until("stopping the car", 60.0, |m| m.speed_m_s < 0.3)?;
    session.set(|input| {
        input.jump = false;
        input.use_presses += 1;
    });
    session.until("getting out of the car", 1.0, |m| m.activity == OnFoot)?;
    let money = session.status().money_cents;
    session.set(|input| input.use_presses += 1);
    session.run("looking the car over", 0.3)?;
    let looked = session.status();
    expect(
        looked.panel.len() == 4 && looked.panel[2].starts_with("2 Mend it: $"),
        || format!("a damaged car should offer to be mended: {looked:?}"),
    )?;
    session.set(|input| {
        input.choice = 2;
        input.choice_presses += 1;
    });
    session.run("paying", 0.3)?;
    let paid = session.status();
    let mending_cents = money - paid.money_cents;
    expect(
        mending_cents > 0
            && paid
                .panel
                .get(2)
                .is_some_and(|line| line.contains("being mended")),
        || format!("paying for the mending did not start it: {paid:?}"),
    )?;
    let mut mended = false;
    for _ in 0..(40.0 * super::RATE_HZ) as u32 {
        session.step()?;
        if session
            .status()
            .panel
            .get(2)
            .is_some_and(|line| line.contains("as good as new"))
        {
            mended = true;
            break;
        }
    }
    expect(mended, || {
        format!("the car was never mended: {:?}", session.status().panel)
    })?;
    expect(car_dents(&session) == [0; 4], || {
        format!("a mended car is dented {:?}", car_dents(&session))
    })?;
    expect(session.status().money_cents == paid.money_cents, || {
        "the mending was paid for twice".to_owned()
    })?;

    // Get in through the panel and drive off as before.
    session.set(|input| {
        input.choice = 1;
        input.choice_presses += 1;
    });
    session.until("getting back in", 1.0, |m| m.activity == Driving)?;
    expect(session.status().vehicle_damage == 0.0, || {
        "the mended car is still damaged".to_owned()
    })?;
    session.set(|input| input.forward = 1.0);
    let away = session.run("driving off", 3.0)?;
    expect(away.speed_m_s > 4.0, || {
        format!("the mended car would not go: {away:?}")
    })?;

    Ok(CrashReport {
        struck_at_m_s: nearing.speed_m_s,
        kept_m_s: through.speed_m_s,
        car_left,
        driver_lost,
        mending_cents,
        frames: session.frames,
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

    #[test]
    fn a_car_crashed_through_trees_is_damaged_and_can_be_mended() {
        let report = check_crash(Box::new(NullPhysics::new())).unwrap();
        assert!(
            report.car_left < 0.97 && report.mending_cents > 0,
            "{report:?}"
        );
    }
}
