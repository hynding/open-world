//! The headless check of the police who take somebody in handcuffs away.
//!
//! Somebody the player has struck comes at them, is talked down and put in handcuffs. A police
//! car comes, an officer walks them to it, and they are gone from the town. The player is thanked.

use super::calming::{TALKS_DOWN, takes};
use super::equipment::{grip_someone, packed};
use super::strike::{resource, strike_until};
use super::{Coast, Session, expect};
use crate::play::server::CalmWatch;
use ow_port_physics::PhysicsPort;
use ow_session::PlayerActivity;

/// How long is waited for somebody to come at the player, and for the police to be there and
/// gone again, in seconds.
const COMES_S: f64 = 60.0;
const POLICE_S: f64 = 300.0;
/// What the police thank the player with, in dollars.
const THANKS_DOLLARS: f64 = 35.0;

/// What the check of the police who take somebody away measured.
#[derive(Debug, Clone, PartialEq)]
pub struct CustodyReport {
    /// How long it took from the handcuffs on, in seconds.
    pub took_s: f64,
    /// How long an officer was seen on foot, in seconds.
    pub on_foot_s: f64,
}

/// Has somebody put in handcuffs taken away by the police and reports how that went, or says what
/// went wrong.
pub fn check_custody(physics: impl Fn() -> Box<dyn PhysicsPort>) -> Result<CustodyReport, String> {
    let (mut save, _) = packed(physics())?;
    save.in_use.clear();
    save.belongings = vec![("handcuffs".to_owned(), 1)];
    let rules = [
        ("strike.stands_ground_above", -1.0),
        ("strike.cools_after_s", 60.0),
        ("strike.floors_at", 50.0),
        ("calm.hears_share", 2.0),
        // Whoever came at the player lately is held back with good reason.
        ("calm.attacked_s", 120.0),
        ("calm.police_after_s", 1.0),
        ("calm.thanks_dollars", THANKS_DOLLARS),
        // The made-up roads are short.
        ("emergency.calls_an_hour", 0.0),
        ("emergency.comes_from_m", 100.0),
        ("emergency.out_of_sight_m", 60.0),
        ("traffic.density", 0.5),
        ("traffic.parked_share", 0.0),
    ];
    let mut session = Session::start(physics(), Coast::with_crossroads()?, |config| {
        config.load = Some(save);
        for (rule, value) in rules {
            let _ = config.rules.set(rule, value);
        }
    })?;
    session.until("standing on the ground", 20.0, |m| {
        m.activity == PlayerActivity::OnFoot
    })?;
    session.run("the town waking", 3.0)?;
    let struck = strike_until(&mut session, COMES_S, |seen| seen.fighting >= 1)?;
    expect(struck, || "nobody came at the player".to_owned())?;
    takes(&mut session, TALKS_DOWN)?;
    let held = grip_someone(&mut session)?;
    expect(held, || "nobody could be taken hold of".to_owned())?;
    takes(&mut session, ("to put handcuffs on", ""))?;
    session.set(|input| {
        input.guard = false;
        input.forward = 0.0;
    });
    let before = session.status().money_cents;
    let (mut took_s, mut on_foot_s, mut told) = (0.0, 0.0, false);
    while resource::<CalmWatch>(&session).taken_away == 0 {
        let seen: CalmWatch = resource(&session);
        expect(took_s < POLICE_S && seen.in_cuffs.len() == 1, || {
            format!("the police did not take them away in {took_s} s: {seen:?}")
        })?;
        session.run("the police coming", 0.5)?;
        took_s += 0.5;
        on_foot_s += if seen.officers.is_empty() { 0.0 } else { 0.5 };
        told |= session.status().prompt.contains("They thank you with");
    }
    session.run("the police leaving", 1.0)?;
    told |= session.status().prompt.contains("They thank you with");
    let seen: CalmWatch = resource(&session);
    let thanked = session.status().money_cents - before;
    expect(
        told && seen.in_cuffs.is_empty() && thanked == (THANKS_DOLLARS * 100.0) as i64,
        || format!("told {told}, thanked with {thanked} cents: {seen:?}"),
    )?;
    Ok(CustodyReport { took_s, on_foot_s })
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_null::NullPhysics;

    #[test]
    fn the_police_take_somebody_in_handcuffs_away() {
        let report = check_custody(|| Box::new(NullPhysics::new())).unwrap();
        assert!(report.on_foot_s > 1.0, "{report:?}");
    }
}
