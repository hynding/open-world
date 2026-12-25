//! The headless check of animals as bodies.
//!
//! On the hills behind the made-up coast live a deer herd and a few
//! coyotes. Someone who walks up to a coyote must see it run before they
//! reach it. A car driven at one must knock it over; it must get up again,
//! and nobody may be missing. With harm to animals switched off the same
//! car goes through. A ball that comes down near one must have it run, and
//! one that hits it must do it no harm. Last, the dog follows its owner round the house and
//! must never be inside its walls.

use super::equipment::from_bag;
use super::strike::resource;
use super::traversal::walk_to;
use super::{
    Coast, HOUSE_EAST_M, HOUSE_HALF_DEPTH_M, HOUSE_HALF_WIDTH_M, HOUSE_NORTH_M, Session, expect,
};
use crate::play::{EquipmentWatch, PetWatch, WildlifeWatch};
use ow_port_physics::PhysicsPort;
use ow_session::{PlayerActivity, SaveGame};
use ow_wildlife::Species;

/// Where the sessions on the hills start: metres east and north of the
/// coast's start, some way short of where two coyotes live.
const HILLS_AT_M: (f64, f64) = (150.0, 165.0);
/// The nearest a person on foot may get to a coyote, in metres.
const NEVER_NEARER_M: f64 = 3.0;
/// How long the car may hunt, in seconds.
const HUNT_SECONDS: f64 = 60.0;
/// How fast the car is driven, in metres per second.
const DRIVE_M_S: f64 = 9.0;
/// From how near a coyote the player fires at it, in metres.
const FIRE_WITHIN_M: f64 = 30.0;
/// How long the player may fire at coyotes, in seconds.
const FIRE_SECONDS: f64 = 90.0;
/// How far up the player aims for each metre to a coyote, in radians.
const AIM_UP_RAD_M: f64 = 0.004;
/// How near the house's walls the dog's owner walks, in metres.
const HUGS_WALL_M: f64 = 0.6;
/// How far behind its owner the dog keeps in this check, in metres.
const DOG_KEEPS_BACK_M: f64 = 4.5;
/// How long an animal has to be up again, in seconds.
const UP_WITHIN_S: f64 = 20.0;

/// What the check of animals measured.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AnimalsReport {
    /// How many animals were out, and how many of them walk.
    pub animals_and_walkers: (usize, usize),
    /// The nearest someone on foot came to a coyote, in metres.
    pub nearest_on_foot_m: f64,
    /// The most animals that were solid at once.
    pub solid: usize,
    /// How long the animal that was hit was down, in seconds.
    pub down_s: f64,
    /// How many times one fled from a ball that came down near it.
    pub startled: u32,
    /// How many times a ball hit one.
    pub balls_hit: u32,
    /// How many ticks the dog went round the house's walls.
    pub dog_rounded: u32,
    /// How far inside the house's walls the dog ever was, in metres.
    pub dog_inside_m: f64,
    /// How many frames the sessions took.
    pub frames: u32,
}

fn watch(session: &Session) -> WildlifeWatch {
    session
        .simulation
        .server()
        .and_then(|server| server.world().resource::<WildlifeWatch>())
        .cloned()
        .unwrap_or_default()
}

/// The way to the nearest coyote from a place, in metres east and north.
fn nearest(session: &Session, from: (f64, f64)) -> Option<(f64, f64)> {
    watch(session)
        .animals
        .iter()
        .filter(|(species, _, _, _)| *species == Species::Coyote)
        .map(|(_, place, _, _)| {
            let local = session.frame.to_local(place.to_ecef());
            (local.x - from.0, -local.z - from.1)
        })
        .min_by(|a, b| a.0.hypot(a.1).total_cmp(&b.0.hypot(b.1)))
}

/// A session on the hills with every animal that lives there out.
fn hills(
    physics: Box<dyn PhysicsPort>,
    rules: &[(&str, f64)],
    load: Option<SaveGame>,
) -> Result<Session, String> {
    let coast = Coast::new()?;
    let start = coast.place(HILLS_AT_M.0, HILLS_AT_M.1);
    let mut session = Session::start(physics, coast, |config| {
        config.start = start;
        config.load = load;
        let _ = config.rules.set("wildlife.density", 50.0);
        for (name, value) in rules {
            let _ = config.rules.set(name, *value);
        }
    })?;
    session.until("standing on the hill", 20.0, |m| {
        m.activity == PlayerActivity::OnFoot
    })?;
    session.run("the animals being put out", 2.0)?;
    Ok(session)
}

/// Drives the car at the nearest coyote until one is hit or the time is up.
fn hunt(session: &mut Session, seconds: f64) -> Result<(), String> {
    let car = (HILLS_AT_M.0 + 1.5, HILLS_AT_M.1 + 6.0);
    walk_to(session, "walking to the car", car, 1.0, 20.0)?;
    session.set(|input| input.use_presses += 1);
    session.until("getting into the car", 2.0, |m| {
        m.activity == PlayerActivity::Driving
    })?;
    let mut course = 0.0_f64;
    for _ in 0..(seconds * super::RATE_HZ) as u32 {
        let Some(moment) = session.step()? else {
            continue;
        };
        if watch(session).struck > 0 {
            break;
        }
        course = moment.course_rad.unwrap_or(course);
        let Some((east, north)) = nearest(session, (moment.east_m, moment.north_m)) else {
            return Err("there is no coyote left to drive at".to_owned());
        };
        let turn = ow_math::wrap_angle(east.atan2(north) - course);
        session.set(|input| {
            input.right = (turn * 2.0).clamp(-1.0, 1.0) as f32;
            input.forward = if moment.speed_m_s < DRIVE_M_S {
                1.0
            } else {
                0.0
            };
        });
    }
    session.set(|input| {
        input.right = 0.0;
        input.forward = 0.0;
        input.jump = true;
    });
    Ok(())
}

/// Fires a slingshot at coyotes until a ball has come down near one and one
/// has hit one. Returns what came of the shots.
fn fire_at_coyotes(session: &mut Session) -> Result<EquipmentWatch, String> {
    from_bag(session, "Slingshot", false)?;
    for frame in 0..(FIRE_SECONDS * super::RATE_HZ) as u32 {
        let Some(moment) = session.step()? else {
            continue;
        };
        let seen: EquipmentWatch = resource(session);
        if seen.animals_hit > 0 && seen.startled > 0 {
            break;
        }
        let Some((east, north)) = nearest(session, (moment.east_m, moment.north_m)) else {
            break;
        };
        let left_m = east.hypot(north);
        session.set(|input| {
            input.heading_rad = east.atan2(north) as f32;
            input.pitch_rad = (left_m * AIM_UP_RAD_M) as f32;
            input.forward = 1.0;
            input.sprint = left_m > FIRE_WITHIN_M;
            input.strike_presses += u32::from(left_m < FIRE_WITHIN_M && frame % 30 == 0);
        });
    }
    Ok(resource(session))
}

/// How far inside the house's walls a place is, in metres; 0 outside.
fn inside_house_m((east, north): (f64, f64)) -> f64 {
    let across = HOUSE_HALF_WIDTH_M - (east - HOUSE_EAST_M).abs();
    let along = HOUSE_HALF_DEPTH_M - (north - HOUSE_NORTH_M).abs();
    across.min(along).max(0.0)
}

/// Leads the dog round the house. Returns how many ticks it went along a
/// wall and how far inside one it ever was, in metres.
fn lead_dog_round(session: &mut Session) -> Result<(u32, f64), String> {
    let pet = |session: &Session| -> Result<(PetWatch, (f64, f64)), String> {
        let watch = session
            .simulation
            .server()
            .and_then(|server| server.world().resource::<PetWatch>())
            .copied()
            .unwrap_or_default();
        let place = watch.place.ok_or("there is no dog")?;
        let local = session.frame.to_local(place.to_ecef());
        Ok((watch, (local.x, -local.z)))
    };
    session.until("standing on the ground", 20.0, |m| {
        m.activity == PlayerActivity::OnFoot
    })?;
    session.run("the dog being put out", 1.0)?;
    let (_, sits) = pet(session)?;
    walk_to(session, "walking up to the dog", sits, 1.5, 30.0)?;
    session.run("standing by the dog", 0.3)?;
    session.set(|input| input.use_presses += 1);
    session.run("making friends", 0.3)?;
    // Close round the outside, so that the straight way to its owner takes
    // the dog through the corners.
    let (wide, deep) = (
        HOUSE_HALF_WIDTH_M + HUGS_WALL_M,
        HOUSE_HALF_DEPTH_M + HUGS_WALL_M,
    );
    let mut deepest = 0.0_f64;
    for (side, end) in [(-1.0, -1.0), (-1.0, 1.0), (1.0, 1.0), (1.0, -1.0)] {
        let to = (HOUSE_EAST_M + side * wide, HOUSE_NORTH_M + end * deep);
        session.set(|input| {
            input.forward = 1.0;
            input.sprint = true;
        });
        let mut there = false;
        for _ in 0..(40.0 * super::RATE_HZ) as u32 {
            let Some(moment) = session.step()? else {
                continue;
            };
            deepest = deepest.max(inside_house_m(pet(session)?.1));
            let (east, north) = (to.0 - moment.east_m, to.1 - moment.north_m);
            if east.hypot(north) < 0.3 {
                there = true;
                break;
            }
            session.set(|input| input.heading_rad = east.atan2(north) as f32);
        }
        expect(there, || format!("the owner never got to {to:?}"))?;
    }
    session.set(|input| input.forward = 0.0);
    session.run("the dog catching up", 6.0)?;
    let (at_last, _) = pet(session)?;
    expect(at_last.owned && at_last.from_owner_m < 6.0, || {
        format!("the dog was left behind the house: {at_last:?}")
    })?;
    Ok((at_last.rounded, deepest))
}

/// Meets the animals on `physics` and reports how it went, or says what
/// went wrong. `physics` is asked for an adapter six times.
pub fn check_animals(physics: impl Fn() -> Box<dyn PhysicsPort>) -> Result<AnimalsReport, String> {
    let walls = physics().capabilities().shape_casts;
    let mut walk = hills(physics(), &[], None)?;
    let out = watch(&walk);
    let walkers = out
        .animals
        .iter()
        .filter(|(species, _, _, _)| species.walks())
        .count();
    expect(walkers >= 2, || {
        format!("nobody lives on the hills: {:?}", out.animals)
    })?;
    // Up to the nearest coyote on foot.
    let (mut nearest_on_foot_m, mut fled, mut solid) = (f64::INFINITY, false, 0);
    walk.set(|input| input.forward = 1.0);
    for _ in 0..(30.0 * super::RATE_HZ) as u32 {
        let Some(moment) = walk.step()? else {
            continue;
        };
        let seen = watch(&walk);
        fled |= seen
            .animals
            .iter()
            .any(|(species, _, flees, _)| species.walks() && *flees);
        solid = solid.max(seen.solid);
        let Some((east, north)) = nearest(&walk, (moment.east_m, moment.north_m)) else {
            break;
        };
        nearest_on_foot_m = nearest_on_foot_m.min(east.hypot(north));
        walk.set(|input| input.heading_rad = east.atan2(north) as f32);
    }
    expect(fled && nearest_on_foot_m > NEVER_NEARER_M, || {
        format!("someone walked up to a coyote: {nearest_on_foot_m:.1} m, fled: {fled}")
    })?;
    expect(!walls || solid >= 1, || {
        "no animal near the player was solid".to_owned()
    })?;
    let mut frames = walk.frames;
    drop(walk);

    // At one with the car. They are not warned here, so that it is hit.
    let mut drive = hills(physics(), &[("wildlife.shuns_vehicles_m", 0.0)], None)?;
    let before = watch(&drive).animals.len();
    hunt(&mut drive, HUNT_SECONDS)?;
    let hit = watch(&drive);
    expect(
        hit.struck >= 1 && hit.animals.iter().any(|(_, _, _, down)| *down),
        || format!("the car hit nothing, or what it hit is not down: {hit:?}"),
    )?;
    let told = drive
        .run("being told", 0.2)
        .map(|_| drive.status().prompt)?;
    expect(told.contains("coyote"), || {
        format!("the driver was not told what they hit: {told:?}")
    })?;
    let mut down_s = None;
    for frame in 0..(UP_WITHIN_S * super::RATE_HZ) as u32 {
        drive.step()?;
        if watch(&drive).animals.iter().all(|(_, _, _, down)| !down) {
            down_s = Some(f64::from(frame) / super::RATE_HZ);
            break;
        }
    }
    let down_s = down_s.ok_or("an animal that was hit never got up")?;
    let after = watch(&drive).animals.len();
    expect(down_s > 1.0 && after >= before, || {
        format!("up after {down_s:.1} s; {before} animals before and {after} after")
    })?;
    frames += drive.frames;
    drop(drive);

    // With harm switched off nothing is hit.
    let mut gentle = hills(
        physics(),
        &[("wildlife.shuns_vehicles_m", 0.0), ("wildlife.harm", 0.0)],
        None,
    )?;
    hunt(&mut gentle, HUNT_SECONDS * 0.3)?;
    expect(watch(&gentle).struck == 0, || {
        "with harm to animals off one was still hit".to_owned()
    })?;
    frames += gentle.frames;
    let mut save: SaveGame = resource(&gentle);
    drop(gentle);

    // Balls frighten them and hurt nobody.
    save.belongings = vec![
        ("slingshot".to_owned(), 1),
        ("rubber-balls".to_owned(), 200),
    ];
    save.in_use.clear();
    let start = Coast::new()?.place(HILLS_AT_M.0, HILLS_AT_M.1);
    (save.latitude_rad, save.longitude_rad) = (start.latitude_rad, start.longitude_rad);
    let mut fired = hills(physics(), &[], Some(save))?;
    let before = watch(&fired).animals.len();
    let shots = fire_at_coyotes(&mut fired)?;
    let after = watch(&fired);
    expect(shots.startled >= 1 && shots.animals_hit >= 1, || {
        format!("the balls did nothing to any animal: {shots:?}")
    })?;
    expect(
        after.animals.len() >= before && after.animals.iter().all(|(_, _, _, down)| !down),
        || format!("a ball hurt an animal: {after:?}"),
    )?;
    frames += fired.frames;
    drop(fired);

    // A dog that keeps well back cuts the corners its owner goes round.
    let mut led = Session::start(physics(), Coast::new()?, |config| {
        let _ = config.rules.set("dog.heel_m", DOG_KEEPS_BACK_M);
    })?;
    let (dog_rounded, inside_m) = lead_dog_round(&mut led)?;
    expect(!walls || inside_m < 0.1, || {
        format!("the dog was {inside_m:.1} m inside the house's walls")
    })?;
    frames += led.frames;
    Ok(AnimalsReport {
        animals_and_walkers: (out.animals.len(), walkers),
        nearest_on_foot_m,
        solid,
        down_s,
        startled: shots.startled,
        balls_hit: shots.animals_hit,
        dog_rounded,
        dog_inside_m: inside_m,
        frames,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_null::NullPhysics;

    #[test]
    fn animals_flee_people_and_get_up_after_a_car_has_hit_them() {
        let report = check_animals(|| Box::new(NullPhysics::new())).unwrap();
        // With nothing solid the dog cuts the corners its owner goes round.
        assert!(report.dog_inside_m > 0.3, "{report:?}");
        assert!(report.animals_and_walkers.1 >= 2, "{report:?}");
    }
}
