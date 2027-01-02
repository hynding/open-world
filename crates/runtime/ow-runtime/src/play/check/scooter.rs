//! The headless check of the scooters on hire.
//!
//! Scooters wait by a made-up bicycle stand. The player hires one, rides it as
//! fast as its motor goes, pays for the next minute as it begins and is
//! stopped when their money runs out. Whoever is short cannot take one.

use super::strike::resource;
use super::traversal::{drawn_as, walk_to};
use super::{Coast, Session, expect};
use crate::play::ScooterWatch;
use ow_port_physics::PhysicsPort;
use ow_session::{PlayerActivity, StandIn};

/// Where the bicycle stand is: metres east and north of the start.
const STAND_AT_M: (f64, f64) = (30.0, 20.0);
/// What the player has, in dollars: enough to unlock one, for two minutes and
/// not for a third.
const HAS: f64 = 2.0;

/// What the check of the scooters measured.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ScooterReport {
    /// How many waited by the stand.
    pub waited: usize,
    /// How fast one went, in metres per second.
    pub speed_m_s: f64,
    /// What the ride came to, in cents.
    pub paid_cents: i64,
    /// How many frames the sessions took.
    pub frames: u32,
}

/// Hires a scooter on what `physics` makes and reports how it went, or says
/// what went wrong.
pub fn check_scooter(physics: impl Fn() -> Box<dyn PhysicsPort>) -> Result<ScooterReport, String> {
    use PlayerActivity::{OnFoot, Riding};
    let start = |money: f64| {
        let mut coast = Coast::new()?;
        coast.bicycle_stand_at_m = Some(STAND_AT_M);
        let mut session = Session::start(physics(), coast, |config| {
            for (rule, value) in [
                ("scooter.stands_share", 1.0),
                ("economy.starting_money", money),
            ] {
                let _ = config.rules.set(rule, value);
            }
        })?;
        session.until("standing on the ground", 20.0, |m| m.activity == OnFoot)?;
        session.run("the scooters being put out", 1.5)?;
        let watch: ScooterWatch = resource(&session);
        let nearest = session
            .around(&watch.places)
            .into_iter()
            .min_by(|a, b| a.0.hypot(a.1).total_cmp(&b.0.hypot(b.1)))
            .ok_or("no scooter waits by the stand".to_owned())?;
        walk_to(&mut session, "walking to a scooter", nearest, 0.8, 60.0)?;
        session.run("standing by it", 0.3)?;
        Ok::<(Session, usize), String>((session, watch.places.len()))
    };

    let (mut short, _) = start(1.0)?;
    let offered = short.status().prompt;
    expect(offered.contains("you are short"), || {
        format!("a scooter is offered to who cannot pay: {offered:?}")
    })?;
    short.set(|input| input.use_presses += 1);
    let still = short.run("pressing for it", 0.5)?;
    expect(still.activity == OnFoot, || {
        format!("someone rides who did not pay: {still:?}")
    })?;

    let (mut session, waited) = start(HAS)?;
    let offered = session.status();
    expect(offered.prompt.contains("hire the scooter"), || {
        format!("the scooter is not offered: {offered:?}")
    })?;
    session.set(|input| input.use_presses += 1);
    session.until("getting on", 3.0, |m| m.activity == Riding)?;
    let first_cents = offered.money_cents - session.status().money_cents;
    expect(first_cents > 0, || "nothing was paid".to_owned())?;
    // Eastwards, where the ground is level.
    session.set(|input| (input.right, input.forward) = (1.0, 0.4));
    session.until("turning east", 20.0, |m| {
        m.course_rad
            .is_some_and(|course| (course - std::f64::consts::FRAC_PI_2).abs() < 0.1)
    })?;
    session.set(|input| (input.right, input.forward) = (0.0, 1.0));
    let fast = session.run("riding", 12.0)?;
    drawn_as(&fast, StandIn::Bike)?;
    expect((5.5..7.5).contains(&fast.speed_m_s), || {
        format!("a scooter goes at its motor's speed: {fast:?}")
    })?;
    expect(fast.clearance_m.abs() < 0.3, || {
        format!("the scooter left the ground: {fast:?}")
    })?;
    // Round and round until nothing is left.
    session.set(|input| input.right = 0.7);
    let rides = session.run("riding on into the next minute", 60.0)?;
    let paid_cents = offered.money_cents - session.status().money_cents;
    expect(rides.speed_m_s > 1.0 && paid_cents > first_cents, || {
        format!("the next minute was not paid for: {paid_cents} cents, {rides:?}")
    })?;
    let stopped = session.until("the money running out", 90.0, |m| m.speed_m_s < 0.1)?;
    let told = session.status();
    expect(
        stopped.activity == Riding && told.prompt.contains("cannot pay"),
        || format!("the rider is not told why it stopped: {told:?}"),
    )?;
    session.set(|input| input.use_presses += 1);
    session.until("getting off", 3.0, |m| m.activity == OnFoot)?;
    session.run("standing there", 1.0)?;
    let watch: ScooterWatch = resource(&session);
    expect(watch.hired == 1 && watch.paid_cents == paid_cents, || {
        format!("the ride was counted wrongly: {watch:?} and {paid_cents} cents")
    })?;
    Ok(ScooterReport {
        waited,
        speed_m_s: fast.speed_m_s,
        paid_cents,
        frames: short.frames + session.frames,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_null::NullPhysics;

    #[test]
    fn a_scooter_is_hired_by_the_minute() {
        let report = check_scooter(|| Box::new(NullPhysics::new())).unwrap();
        assert!(report.waited >= 1 && report.paid_cents > 100, "{report:?}");
    }
}
