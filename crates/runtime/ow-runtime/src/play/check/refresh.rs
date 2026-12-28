//! The headless check of drinking in the street.
//!
//! The player runs until they are short of breath, drinks at a fountain and has some of it back
//! at once, and then buys a bottle of water from a machine, which is in their bag afterwards and
//! paid for.

use super::strike::resource;
use super::traversal::walk_to;
use super::{Coast, Session, expect};
use crate::play::RefreshWatch;
use ow_built::FittingKind;
use ow_port_physics::PhysicsPort;
use ow_session::PlayerActivity;

/// Where the fountain and the machine stand, in metres east and north of the start: on the near
/// side of the street.
const FOUNTAIN_AT_M: (f64, f64) = (-14.0, 8.0);
const MACHINE_AT_M: (f64, f64) = (-22.0, 8.0);
/// How near the player goes, in metres from the middle of either.
const COMES_WITHIN_M: f64 = 0.9;
/// How far short of there the player lets go of the stick, in metres: they run on for a step.
const STOPS_WITHIN_M: f64 = 0.9;

/// What the check of drinking in the street measured.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RefreshReport {
    /// The share of their breath the player had before they drank.
    pub winded: f64,
    /// The share they had right after.
    pub refreshed: f64,
    /// What the bottle cost, in cents.
    pub paid_cents: i64,
    /// How many frames the session took.
    pub frames: u32,
}

/// Walks to a fountain or a machine and stops in front of it.
fn go_to(session: &mut Session, kind: FittingKind) -> Result<(), String> {
    let places = resource::<RefreshWatch>(session).places;
    let (place, _) = places
        .iter()
        .find(|(_, is)| *is == kind)
        .ok_or_else(|| format!("there is no {} along the street", kind.name()))?;
    let local = session.frame.to_local(place.to_ecef());
    let there = (local.x, -local.z - COMES_WITHIN_M);
    walk_to(session, kind.name(), there, STOPS_WITHIN_M, 60.0)?;
    session.set(|input| input.forward = 0.0);
    session.run("standing by it", 0.6)?;
    Ok(())
}

/// Drinks and buys with a physics adapter and reports what came of it, or says what went wrong.
pub fn check_refresh(physics: Box<dyn PhysicsPort>) -> Result<RefreshReport, String> {
    let mut coast = Coast::with_town()?;
    coast.drinks_at_m = Some((FOUNTAIN_AT_M, MACHINE_AT_M));
    let mut session = Session::start(physics, coast, |config| {
        for (rule, value) in [
            ("traffic.density", 0.0),
            ("traffic.parked_share", 0.0),
            // Room in the bag.
            ("economy.starter_gear", 0.0),
            // Nobody about to be talked to instead.
            ("time.fixed_hour", 3.5),
        ] {
            let _ = config.rules.set(rule, value);
        }
    })?;
    session.until("standing on the ground", 20.0, |m| {
        m.activity == PlayerActivity::OnFoot
    })?;
    session.run("the street being set out", 1.0)?;
    go_to(&mut session, FittingKind::Fountain)?;
    let offered = session.status();
    expect(offered.prompt == "Press E to drink", || {
        format!("nobody may drink at the fountain: {offered:?}")
    })?;
    let winded = f64::from(offered.stamina);
    session.set(|input| input.use_presses += 1);
    session.run("drinking", 0.1)?;
    let refreshed = f64::from(session.status().stamina);
    expect(
        resource::<RefreshWatch>(&session).drinks == 1 && refreshed > winded + 0.05,
        || format!("drinking did no good: {winded:.2} to {refreshed:.2}"),
    )?;
    go_to(&mut session, FittingKind::VendingMachine)?;
    let before = session.status();
    expect(
        before
            .prompt
            .starts_with("Press E to buy a bottle of water"),
        || format!("the machine sells nothing: {before:?}"),
    )?;
    session.set(|input| input.use_presses += 1);
    session.run("buying", 0.2)?;
    let after = session.status();
    let paid_cents = before.money_cents - after.money_cents;
    expect(
        resource::<RefreshWatch>(&session).bottles == 1 && paid_cents > 0,
        || format!("no bottle came out: {paid_cents} cents paid"),
    )?;
    Ok(RefreshReport {
        winded,
        refreshed,
        paid_cents,
        frames: session.frames,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_null::NullPhysics;

    #[test]
    fn a_fountain_gives_breath_back_and_a_machine_sells_water() {
        let report = check_refresh(Box::new(NullPhysics::new())).unwrap();
        assert_eq!(report.paid_cents, 250, "{report:?}");
    }
}
