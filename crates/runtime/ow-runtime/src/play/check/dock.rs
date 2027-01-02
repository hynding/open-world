//! The headless check of the bicycles on hire.
//!
//! Bicycles wait at a made-up dock. The player hires one and gives it back there, which
//! costs nothing more. They hire one again, ride away and leave it, which does.

use super::strike::resource;
use super::traversal::{drawn_as, walk_to};
use super::{Coast, Session, expect};
use crate::play::ScooterWatch;
use ow_port_physics::PhysicsPort;
use ow_session::{PlayerActivity, StandIn};
use ow_vehicles::DockRules;

/// Where the bicycle stand is: metres east and north of the start.
const STAND_AT_M: (f64, f64) = (30.0, 20.0);
/// What the player has, in dollars.
const HAS: f64 = 20.0;

/// What the check of the bicycles on hire measured.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DockReport {
    /// How many waited at the dock.
    pub waited: usize,
    /// How fast one went, in metres per second.
    pub speed_m_s: f64,
    /// What both rides came to, in cents.
    pub paid_cents: i64,
    /// How many frames the session took.
    pub frames: u32,
}

fn hire(session: &mut Session) -> Result<i64, String> {
    let offered = session.status();
    expect(offered.prompt.contains("hire the bicycle"), || {
        format!("the bicycle is not offered: {offered:?}")
    })?;
    session.set(|input| input.use_presses += 1);
    session.until("getting on", 3.0, |m| m.activity == PlayerActivity::Riding)?;
    Ok(offered.money_cents - session.status().money_cents)
}

/// Hires bicycles on what `physics` makes and reports how it went, or says
/// what went wrong.
pub fn check_dock(physics: impl Fn() -> Box<dyn PhysicsPort>) -> Result<DockReport, String> {
    use PlayerActivity::OnFoot;
    let rules = DockRules::default();
    let (ride_cents, away_cents) = (
        (rules.ride_price * 100.0).round() as i64,
        (rules.away_price * 100.0).round() as i64,
    );
    let mut coast = Coast::new()?;
    coast.bicycle_stand_at_m = Some(STAND_AT_M);
    let mut session = Session::start(physics(), coast, |config| {
        for (rule, value) in [
            ("scooter.stands_share", 0.0),
            ("dock.stands_share", 1.0),
            ("economy.starting_money", HAS),
        ] {
            let _ = config.rules.set(rule, value);
        }
    })?;
    session.until("standing on the ground", 20.0, |m| m.activity == OnFoot)?;
    session.run("the bicycles being put out", 1.5)?;
    let watch: ScooterWatch = resource(&session);
    let nearest = session
        .around(&watch.bicycles)
        .into_iter()
        .min_by(|a, b| a.0.hypot(a.1).total_cmp(&b.0.hypot(b.1)))
        .ok_or("no bicycle waits at the dock".to_owned())?;
    walk_to(&mut session, "walking to a bicycle", nearest, 0.8, 60.0)?;
    session.run("standing by it", 0.3)?;
    let has_cents = session.status().money_cents;

    let paid = hire(&mut session)?;
    expect(paid == ride_cents, || {
        format!("a ride costs {ride_cents} cents and {paid} were paid")
    })?;
    session.run("sitting on it", 0.5)?;
    let told = session.status().prompt;
    expect(told.contains("give the bicycle back"), || {
        format!("the dock does not take it back: {told:?}")
    })?;
    session.set(|input| input.use_presses += 1);
    session.until("getting off at the dock", 3.0, |m| m.activity == OnFoot)?;
    session.run("standing there", 1.0)?;
    let paid = has_cents - session.status().money_cents;
    expect(paid == ride_cents, || {
        format!("giving it back cost something: {paid} cents")
    })?;

    hire(&mut session)?;
    session.set(|input| input.forward = 1.0);
    let fast = session.run("riding away", 12.0)?;
    drawn_as(&fast, StandIn::Bike)?;
    expect((4.0..12.0).contains(&fast.speed_m_s), || {
        format!("it goes as a bicycle does: {fast:?}")
    })?;
    session.set(|input| input.forward = -1.0);
    session.until("stopping", 20.0, |m| m.speed_m_s < 0.3)?;
    session.set(|input| input.forward = 0.0);
    session.run("standing with it", 0.5)?;
    let told = session.status().prompt;
    expect(told.contains("take it to a dock"), || {
        format!("nothing is said of the dock: {told:?}")
    })?;
    session.set(|input| input.use_presses += 1);
    session.until("leaving it", 3.0, |m| m.activity == OnFoot)?;
    session.run("walking on", 1.0)?;
    let paid_cents = has_cents - session.status().money_cents;
    expect(paid_cents == 2 * ride_cents + away_cents, || {
        format!("leaving it away from a dock came to {paid_cents} cents")
    })?;
    let after: ScooterWatch = resource(&session);
    expect(
        (after.bicycles_hired, after.bicycles_returned) == (2, 1) && after.paid_cents == paid_cents,
        || format!("the rides were counted wrongly: {after:?}"),
    )?;
    Ok(DockReport {
        waited: watch.bicycles.len(),
        speed_m_s: fast.speed_m_s,
        paid_cents,
        frames: session.frames,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_null::NullPhysics;

    #[test]
    fn a_bicycle_is_hired_and_goes_back_to_its_dock() {
        let report = check_dock(|| Box::new(NullPhysics::new())).unwrap();
        assert!(report.waited >= 1, "{report:?}");
    }
}
