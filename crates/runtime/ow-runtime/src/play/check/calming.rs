//! The headless check of ways to calm people and to hold them back, and of what goes through
//! thin things.
//!
//! On a street of bold people the player strikes one, who comes at them, and talks them down. An
//! officer comes and lets the player off; the next time the player gives up to one and pays
//! less. Pepper spray stops somebody for a while, and handcuffs hold somebody until they are
//! taken off. At a fence an arrow goes on through it, and through a car, where a rubber ball
//! bounces off.

use super::equipment::{from_bag, grip_someone, packed};
use super::strike::{nearest, resource, strike_until};
use super::traversal::walk_to;
use super::{Coast, RATE_HZ, SAPLINGS_EAST_M, Session, expect};
use crate::play::server::{CalmWatch, Seek};
use crate::play::{ConflictWatch, EquipmentWatch};
use ow_port_physics::PhysicsPort;
use ow_session::{PlayerActivity, SaveGame};

/// What is offered beside an angry person: what comes before their name and what after it.
pub(super) const TALKS_DOWN: (&str, &str) = ("Press E to talk ", " down");
/// How long is waited for what is offered or comes about, in seconds.
const WAITS_S: f64 = 60.0;
/// From how near somebody is sprayed, in metres.
const SPRAYS_FROM_M: f64 = 2.5;
/// How far north of the start the fence is, and from how near it is shot at, in metres.
const FENCE_NORTH_M: f64 = 30.0;
const SHOOTS_FROM_M: f64 = 6.0;
/// From how near the car is shot at from above, in metres, so that there is ground behind it on
/// the way of the shot, and how far up or down each shot goes, in radians.
const STEEP_FROM_M: f64 = 3.0;
const STEEP_RAD: f32 = -0.3;
const LEVEL_RAD: f32 = -0.03;
/// Where the first car stands, in metres east and north of the start.
const CAR_AT_M: (f64, f64) = (3.5, 7.0);

/// What the check of calming people measured.
#[derive(Debug, Clone, PartialEq)]
pub struct CalmReport {
    /// How many people were talked down.
    pub calmed: u32,
    /// What it cost to give up to an officer, in cents.
    pub gave_up_cents: i64,
    /// How many were stopped with pepper spray.
    pub stung: u32,
    /// How many shots went through a fence and a car, and how many of a slingshot did. `None` on
    /// an adapter without collisions, where a shot meets neither.
    pub went_through: Option<(u32, u32)>,
}

/// Waits until the player is offered something, and takes the offer.
pub(super) fn takes(session: &mut Session, offer: (&str, &str)) -> Result<String, String> {
    for _ in 0..(WAITS_S * RATE_HZ) as u32 {
        if session.step()?.is_some()
            && session.status().prompt.contains(offer.0)
            && session.status().prompt.ends_with(offer.1)
        {
            session.set(|input| input.use_presses += 1);
            session.run("taking the offer", 0.3)?;
            return Ok(session.status().prompt);
        }
    }
    Err(format!(
        "{offer:?} was not offered within {WAITS_S} s but {:?}",
        session.status().prompt
    ))
}

fn is_sought(session: &mut Session) -> Result<(), String> {
    let server = session
        .simulation
        .server_mut()
        .ok_or("there is no server")?;
    server.world_mut().insert_resource(Seek);
    Ok(())
}

/// Goes after whoever is nearest and sprays at them until somebody is stopped by it.
fn spray_someone(session: &mut Session) -> Result<(), String> {
    for frame in 0..(WAITS_S * RATE_HZ) as u32 {
        let Some(moment) = session.step()? else {
            continue;
        };
        if resource::<EquipmentWatch>(session).stung > 0 {
            session.set(|input| input.forward = 0.0);
            return Ok(());
        }
        let standing = resource::<ConflictWatch>(session).standing;
        let Some((east, north)) = nearest(session, &moment, &standing) else {
            continue;
        };
        let left = east.hypot(north);
        session.set(|input| {
            input.heading_rad = east.atan2(north) as f32;
            input.pitch_rad = 0.0;
            input.forward = if left > SPRAYS_FROM_M * 0.5 { 1.0 } else { 0.0 };
            input.sprint = left > SPRAYS_FROM_M;
            input.strike_presses += u32::from(left < SPRAYS_FROM_M && frame % 10 == 0);
        });
    }
    Err(format!(
        "nobody was stopped with pepper spray: {:?}",
        resource::<EquipmentWatch>(session)
    ))
}

/// Shoots to a compass direction and so far up, both in radians, and returns how many shots went
/// through something.
fn shoots(session: &mut Session, heading_rad: f64, pitch_rad: f32) -> Result<u32, String> {
    let before = resource::<EquipmentWatch>(session).went_through;
    session.set(|input| {
        input.heading_rad = heading_rad as f32;
        input.pitch_rad = pitch_rad;
        input.strike_presses += 1;
    });
    session.run("shooting", 2.0)?;
    Ok(resource::<EquipmentWatch>(session).went_through - before)
}

fn start(
    physics: Box<dyn PhysicsPort>,
    coast: Coast,
    save: SaveGame,
    rules: &[(&str, f64)],
) -> Result<Session, String> {
    let mut session = Session::start(physics, coast, |config| {
        config.load = Some(save);
        for (rule, value) in rules {
            let _ = config.rules.set(rule, *value);
        }
    })?;
    session.until("standing on the ground", 20.0, |m| {
        m.activity == PlayerActivity::OnFoot
    })?;
    session.run("the town waking", 3.0)?;
    Ok(session)
}

/// Shoots at a fence and at a car with a bow and with a slingshot, and returns how many shots of
/// each went through.
fn shots_go_through(physics: Box<dyn PhysicsPort>, save: SaveGame) -> Result<(u32, u32), String> {
    // A shot goes through a fence and a car, and a rubber ball does not.
    let mut coast = Coast::new()?;
    coast.fence_north_m = Some(FENCE_NORTH_M);
    let quiet = [("traffic.density", 0.0), ("law.enabled", 0.0)];
    let mut session = start(physics, coast, save, &quiet)?;
    let before_car = (CAR_AT_M.0 - SHOOTS_FROM_M, CAR_AT_M.1);
    let mut went = [0, 0];
    for (weapon, count) in ["Bow", "Slingshot"].into_iter().zip(&mut went) {
        from_bag(&mut session, weapon, false)?;
        walk_to(&mut session, "to the car", before_car, 0.4, 60.0)?;
        *count += shoots(&mut session, std::f64::consts::FRAC_PI_2, LEVEL_RAD)?;
        let near_car = (CAR_AT_M.0 - STEEP_FROM_M, CAR_AT_M.1);
        walk_to(&mut session, "close to the car", near_car, 0.4, 60.0)?;
        *count += shoots(&mut session, std::f64::consts::FRAC_PI_2, STEEP_RAD)?;
        let before_fence = (SAPLINGS_EAST_M, FENCE_NORTH_M - SHOOTS_FROM_M);
        walk_to(&mut session, "to the fence", before_fence, 0.4, 60.0)?;
        *count += shoots(&mut session, 0.0, LEVEL_RAD)?;
    }
    expect(went[0] >= 3 && went[1] == 0, || {
        format!("so many shots of a bow and a slingshot went through: {went:?}")
    })?;
    // Each left a hole where it went in and one where it came out.
    let holes = resource::<EquipmentWatch>(&session).holes;
    expect(holes >= 6, || format!("{holes} holes are seen"))?;
    Ok((went[0], went[1]))
}

/// Calms people and holds them back on the adapter `physics` makes and reports what came of it,
/// or says what went wrong.
pub fn check_calming(physics: impl Fn() -> Box<dyn PhysicsPort>) -> Result<CalmReport, String> {
    let (mut save, _) = packed(physics())?;
    save.in_use.clear();
    save.belongings = [
        ("handcuffs", 1),
        ("pepper-spray", 1),
        ("pepper-charges", 20),
        ("bow", 1),
        ("arrows", 6),
        ("slingshot", 1),
        ("rubber-balls", 6),
    ]
    .map(|(item, count)| (item.to_owned(), count))
    .to_vec();
    let kept = save.clone();
    let rules = [
        ("strike.stands_ground_above", -1.0),
        ("strike.cools_after_s", 60.0),
        // Nobody is put down, so that they come at the player until they are talked to.
        ("strike.floors_at", 50.0),
        ("calm.hears_share", 2.0),
        ("calm.officer_share", 1.0),
        ("traffic.density", 0.0),
    ];
    let mut session = start(physics(), Coast::with_town()?, save, &rules)?;
    // Somebody comes at the player, and lets it be.
    let struck = strike_until(&mut session, WAITS_S, |seen| seen.fighting >= 1)?;
    expect(struck, || "nobody came at the player".to_owned())?;
    let said = takes(&mut session, TALKS_DOWN)?;
    let seen: CalmWatch = resource(&session);
    expect(seen.calmed == 1 && seen.angry.is_empty(), || {
        format!("nobody was talked down: {seen:?}, and it says {said:?}")
    })?;
    // An officer comes and lets it stay at a warning, and another does not.
    is_sought(&mut session)?;
    let before = session.status().money_cents;
    takes(&mut session, ("talk to the officer", ""))?;
    let seen: CalmWatch = resource(&session);
    let paid = before - session.status().money_cents;
    expect(seen.let_off == 1 && paid == 0, || {
        format!("the officer did not let it pass: {seen:?}, {paid} cents")
    })?;
    session.run("the officer leaving", 12.0)?;
    is_sought(&mut session)?;
    takes(&mut session, ("talk to the officer", ""))?;
    let seen: CalmWatch = resource(&session);
    let paid = before - session.status().money_cents;
    expect(seen.gave_up == 1 && paid > 0, || {
        format!("the player did not give up: {seen:?}, {paid} cents")
    })?;
    // Held back with spray, and with handcuffs.
    from_bag(&mut session, "Pepper spray", false)?;
    spray_someone(&mut session)?;
    from_bag(&mut session, "Pepper spray", false)?;
    session.run("putting it away", 8.0)?;
    let held = grip_someone(&mut session)?;
    expect(held, || "nobody could be taken hold of".to_owned())?;
    takes(&mut session, ("to put handcuffs on", ""))?;
    session.set(|input| {
        input.guard = false;
        input.forward = 0.0;
    });
    session.run("standing by", 5.0)?;
    let seen: CalmWatch = resource(&session);
    expect(seen.cuffed == 1 && seen.in_cuffs.len() == 1, || {
        format!("nobody is in handcuffs: {seen:?}")
    })?;
    takes(&mut session, ("to take the handcuffs off", ""))?;
    let after: CalmWatch = resource(&session);
    expect(after.in_cuffs.is_empty(), || {
        format!("the handcuffs did not come off: {after:?}")
    })?;
    let stung = resource::<EquipmentWatch>(&session).stung;
    drop(session);

    let went_through = if physics().capabilities().shape_casts {
        Some(shots_go_through(physics(), kept)?)
    } else {
        None
    };
    Ok(CalmReport {
        calmed: seen.calmed,
        gave_up_cents: paid,
        stung,
        went_through,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_null::NullPhysics;

    #[test]
    fn people_are_calmed_and_held_back_and_an_arrow_goes_through_a_fence() {
        let report = check_calming(|| Box::new(NullPhysics::new())).unwrap();
        assert!(report.gave_up_cents > 0, "{report:?}");
        assert_eq!(report.went_through, None, "the null adapter has no walls");
    }
}
