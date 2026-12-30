//! The headless check of thieves.
//!
//! Somebody snatches a bag near the player and runs. The player runs after them and pushes
//! them over, which no law minds; the bag lies in the street, the player picks it up and
//! brings it back, and is thanked for it. A thief whom nobody follows gets away. With the
//! rule off nobody steals.

use super::strike::resource;
use super::{Coast, Moment, Session, expect};
use crate::play::{LawWatch, TheftWatch};
use ow_geo::Geodetic;
use ow_port_physics::PhysicsPort;
use ow_session::PlayerActivity::OnFoot;

/// How long a chase and a way back may take, in seconds.
const CHASE_S: f64 = 60.0;
/// How near the thief the player pushes, in metres.
const PUSH_FROM_M: f64 = 1.3;
/// What the bag is worth to whoever was robbed, in dollars.
const REWARD_DOLLARS: f64 = 30.0;

/// What the check of thieves measured.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TheftReport {
    /// How long the player ran after the thief, in seconds.
    pub chase_s: f64,
    /// What they were given for the bag, in cents.
    pub reward_cents: i64,
    /// How many frames the sessions took.
    pub frames: u32,
}

/// A session in which bags are snatched at once, or never.
fn start(physics: Box<dyn PhysicsPort>, more: &[(&str, f64)]) -> Result<Session, String> {
    let mut session = Session::start(physics, Coast::with_town()?, |config| {
        let usual = [
            ("theft.every_minutes", 0.0),
            // Few walk in the made-up street, and seldom past each other.
            ("theft.snatches_within_m", 40.0),
            ("theft.within_m", 80.0),
            ("theft.reward_dollars", REWARD_DOLLARS),
            ("strike.stands_ground_above", 2.0),
            ("traffic.density", 0.0),
            ("traffic.parked_share", 0.0),
        ];
        for (rule, value) in usual.iter().chain(more) {
            let _ = config.rules.set(rule, *value);
        }
    })?;
    session.until("standing on the ground", 20.0, |m| m.activity == OnFoot)?;
    Ok(session)
}

/// Turns the player to a place and has them run there. Returns how far it is, in metres.
fn runs_to(session: &mut Session, at: &Moment, place: Geodetic) -> f64 {
    let to = session.frame.to_local(place.to_ecef());
    let (east, north) = (to.x - at.east_m, -to.z - at.north_m);
    let left = east.hypot(north);
    session.set(|input| {
        input.heading_rad = east.atan2(north) as f32;
        input.forward = if left > PUSH_FROM_M * 0.7 { 1.0 } else { 0.05 };
        input.sprint = left > PUSH_FROM_M * 1.5;
    });
    left
}

/// Catches a thief on what `physics` makes and reports how it went, or says what went
/// wrong.
pub fn check_theft(physics: impl Fn() -> Box<dyn PhysicsPort>) -> Result<TheftReport, String> {
    let mut session = start(physics(), &[("theft.enabled", 0.0)])?;
    session.run("nobody stealing", 5.0)?;
    let watch: TheftWatch = resource(&session);
    expect(watch.snatched == 0, || {
        "a bag is snatched though none should be".to_owned()
    })?;
    let mut frames = session.frames;
    drop(session);

    // Nobody goes after this one.
    let mut session = start(physics(), &[("theft.runs_s", 3.0)])?;
    session.run("a thief getting away", 12.0)?;
    let watch: TheftWatch = resource(&session);
    expect(watch.snatched >= 1 && watch.brought_back == 0, || {
        format!("nobody got away with a bag: {watch:?}")
    })?;
    frames += session.frames;
    drop(session);

    let mut session = start(physics(), &[])?;
    let mut waited_s = 0.0;
    while resource::<TheftWatch>(&session).thief.is_none() {
        expect(waited_s < 40.0, || "no bag is snatched".to_owned())?;
        session.run("waiting for a thief", 0.5)?;
        waited_s += 0.5;
    }
    let mut chase_s = 0.0;
    for frame in 0..(CHASE_S * super::RATE_HZ) as u32 {
        let Some(at) = session.step()? else {
            continue;
        };
        let Some(thief) = resource::<TheftWatch>(&session).thief else {
            break;
        };
        chase_s = f64::from(frame) / super::RATE_HZ;
        let left = runs_to(&mut session, &at, thief);
        session.set(|input| {
            input.push_presses += u32::from(left < PUSH_FROM_M && frame % 6 == 0);
        });
    }
    let watch: TheftWatch = resource(&session);
    let bag = watch
        .bag
        .ok_or_else(|| format!("the thief kept the bag after {chase_s:.0} s: {watch:?}"))?;
    session.set(|input| (input.forward, input.sprint) = (0.0, false));
    session.run("the law hearing of it", 0.5)?;
    let law: LawWatch = resource(&session);
    expect(law.pushes == 1 && law.warnings == 0, || {
        format!("the law minds that a thief is stopped: {law:?}")
    })?;
    // To the bag, and with it to whoever was robbed.
    let had_cents = session.status().money_cents;
    let robbed = watch.robbed.ok_or("nobody waits for the bag")?;
    for frame in 0..(CHASE_S * super::RATE_HZ) as u32 {
        let Some(at) = session.step()? else {
            continue;
        };
        let watch: TheftWatch = resource(&session);
        if watch.brought_back > 0 {
            break;
        }
        let lies = watch.bag;
        let left = runs_to(&mut session, &at, lies.unwrap_or(robbed));
        if lies.is_some() && left < 1.5 && frame % 10 == 0 {
            session.set(|input| input.use_presses += 1);
        }
    }
    let watch: TheftWatch = resource(&session);
    let reward_cents = session.status().money_cents - had_cents;
    expect(
        watch.brought_back == 1 && reward_cents == (REWARD_DOLLARS * 100.0) as i64,
        || format!("the bag at {bag:?} was not brought back for {reward_cents} cents: {watch:?}"),
    )?;
    frames += session.frames;
    Ok(TheftReport {
        chase_s,
        reward_cents,
        frames,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_null::NullPhysics;

    #[test]
    fn a_thief_is_caught_on_the_null_engine() {
        let report = check_theft(|| Box::new(NullPhysics::new())).unwrap();
        assert!(report.chase_s > 0.5, "{report:?}");
    }
}
