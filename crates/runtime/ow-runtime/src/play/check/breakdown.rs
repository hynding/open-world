//! The headless check of cars that break down.
//!
//! One pulls over on the street of the made-up town and stands there with its hood up, signalling
//! to both sides, and others get past it. The player gets it going and is paid; another
//! goes on by itself. With the rule off none breaks down.

use super::medics::count;
use super::strike::resource;
use super::traversal::walk_to;
use super::{Coast, Session, expect};
use crate::play::{BreakdownWatch, TrafficWatch};
use ow_port_physics::PhysicsPort;
use ow_session::{PlayerActivity, StandIn};

/// The longest it may take until one stands, in seconds.
const STANDS_WITHIN_S: u32 = 150;
/// How long the road is watched while one stands there and after it has gone, in seconds.
const WATCHED_S: u32 = 90;
/// How long one stands without help in the check, in seconds.
const STANDS_S: f64 = 20.0;

/// What the check of breakdowns measured.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BreakdownReport {
    /// How long it was until one stood, in seconds.
    pub stood_after_s: u32,
    /// How often a driver went round it.
    pub rounded: u32,
    /// What the player was paid, in cents.
    pub paid_cents: i64,
    /// How many frames the sessions took.
    pub frames: u32,
}

/// The road with cars on it that break down every few seconds, if they do.
fn start(physics: Box<dyn PhysicsPort>, enabled: f64, stands_s: f64) -> Result<Session, String> {
    let mut session = Session::start(physics, Coast::with_town()?, |config| {
        for (rule, value) in [
            ("breakdown.enabled", enabled),
            ("breakdown.every_s", 1.0),
            ("breakdown.stands_s", stands_s),
            ("breakdown.takes_s", 2.0),
            // Only hoses that come off: what else there is has a check of its own.
            ("breakdown.empty_share", 0.0),
            ("breakdown.tyre_share", 0.0),
            // And none that ends in flames.
            ("car_fire.breakdown_lights", 0.0),
            ("refuel.enabled", 0.0),
            ("conflict.enabled", 0.0),
            ("time.fixed_hour", 12.0),
            ("traffic.density", 4.0),
            ("traffic.parked_share", 0.0),
            ("ecology.plants", 0.0),
        ] {
            let _ = config.rules.set(rule, value);
        }
    })?;
    session.until("standing on the ground", 20.0, |m| {
        m.activity == PlayerActivity::OnFoot
    })?;
    Ok(session)
}

/// Runs until a car stands. Returns how long that took, in seconds.
pub(super) fn until_one_stands(session: &mut Session) -> Result<u32, String> {
    for second in 0..STANDS_WITHIN_S {
        if resource::<BreakdownWatch>(session).stands_at.is_some() {
            return Ok(second);
        }
        session.run("the traffic going by", 1.0)?;
    }
    let watch: BreakdownWatch = resource(session);
    Err(format!("no car broke down: {watch:?}"))
}

/// Has cars break down on `physics` and reports how it went, or says what went wrong.
pub fn check_breakdown(
    physics: impl Fn() -> Box<dyn PhysicsPort>,
) -> Result<BreakdownReport, String> {
    let mut none = start(physics(), 0.0, STANDS_S)?;
    none.run("nothing breaking down", 30.0)?;
    let watch: BreakdownWatch = resource(&none);
    expect(watch.begun == 0, || {
        format!("a car broke down with the rule off: {watch:?}")
    })?;
    let mut frames = none.frames;
    drop(none);

    // Without help.
    let mut session = start(physics(), 1.0, STANDS_S)?;
    until_one_stands(&mut session)?;
    session.run("its driver working on it", STANDS_S + 5.0)?;
    let watch: BreakdownWatch = resource(&session);
    expect(watch.went_on >= 1 && watch.helped == 0, || {
        format!("it did not go on by itself: {watch:?}")
    })?;
    frames += session.frames;
    drop(session);

    let mut session = start(physics(), 1.0, 1e6)?;
    let stood_after_s = until_one_stands(&mut session)?;
    let before: TrafficWatch = resource(&session);
    session.run("the others going by", f64::from(WATCHED_S))?;
    let watch: BreakdownWatch = resource(&session);
    let engine = watch.stands_at.ok_or("it does not stand any more")?;
    expect(count(&session, StandIn::OpenHood) == 1, || {
        "its hood is not up".to_owned()
    })?;
    let rounded = resource::<TrafficWatch>(&session).rounded - before.rounded;
    let at = session
        .around(&[engine])
        .first()
        .copied()
        .ok_or("nowhere to go")?;
    // Up to it from this side of the road.
    walk_to(&mut session, "walking to the car", at, 2.2, 120.0)?;
    session.run("standing there", 0.5)?;
    let status = session.status();
    expect(status.prompt.contains("get the car going"), || {
        format!("nothing is offered: {}", status.prompt)
    })?;
    let signals = status.signals;
    let both = signals
        .iter()
        .any(|a| a.to_right && signals.iter().any(|b| b.id == a.id && !b.to_right));
    expect(both, || {
        format!("it does not signal to both sides: {signals:?}")
    })?;
    session.set(|input| input.use_presses += 1);
    session.run("putting the hose back on", 3.0)?;
    let paid_cents = session.status().money_cents - status.money_cents;
    let now: BreakdownWatch = resource(&session);
    expect(now.helped == 1 && paid_cents > 0, || {
        format!("the car does not run again: {now:?}, paid {paid_cents}")
    })?;
    expect(
        count(&session, StandIn::OpenHood) == 0 || now.begun > 1,
        || "the hood stays up".to_owned(),
    )?;
    frames += session.frames;
    Ok(BreakdownReport {
        stood_after_s,
        rounded,
        paid_cents,
        frames,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_null::NullPhysics;

    #[test]
    fn a_car_breaks_down_and_a_player_gets_it_going() {
        let report = check_breakdown(|| Box::new(NullPhysics::new())).unwrap();
        assert!(report.paid_cents == 2_500, "{report:?}");
        assert!(report.rounded >= 2, "{report:?}");
    }
}
