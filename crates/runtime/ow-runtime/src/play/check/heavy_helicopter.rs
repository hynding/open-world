//! The headless check of the heavy helicopter and of what it lifts.
//!
//! A player takes a heavy helicopter from an airfield, hovers over a parked car, hooks it up,
//! carries it through the air and sets it down somewhere else. The light helicopter finds the
//! same car too heavy.

use super::strike::{heard, resource};
use super::traversal::{drawn_as, walk_to};
use super::{Coast, Moment, Session, expect};
use crate::play::{SlingWatch, Yard, YardKind};
use ow_port_physics::PhysicsPort;
use ow_session::{PlayerActivity, StandIn};
use ow_sound::NoiseKind;

/// Where it waits, in metres east and north of the start.
const WAITS_AT_M: (f64, f64) = (60.0, 70.0);
/// Where the first car stands.
const CAR_AT_M: (f64, f64) = (3.0, 7.5);
/// How high it hovers over the car it hooks up, and carries it, in metres.
const HOOKS_AT_M: f64 = 7.5;
const CARRIES_AT_M: f64 = 30.0;
/// Where it takes the car, in metres east and north of the start.
const TAKES_IT_TO_M: (f64, f64) = (70.0, 130.0);

/// What the check of the heavy helicopter measured.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HeavyHelicopterReport {
    /// How long it took from getting in to being off the ground, in seconds.
    pub lifted_after_s: f64,
    /// What became of the car: how high it was carried and how far, in metres. `None` with an
    /// adapter in which nothing collides.
    pub carried: Option<(f64, f64)>,
}

/// Takes a helicopter to so many metres east and north of the start at a height in metres, or
/// gives up after a while.
fn hover_at(session: &mut Session, at: (f64, f64), high_m: f64) -> Result<Moment, String> {
    super::bucket::fly_to(session, at, high_m)?;
    session.run("holding still", 1.5)
}

/// Where what hangs on the line is: metres east, north and up from the start.
fn load(session: &Session) -> Option<(f64, f64, f64)> {
    let place = resource::<SlingWatch>(session).load?;
    let local = session.frame.to_local(place.to_ecef());
    Some((local.x, -local.z, local.y))
}

/// Flies a heavy helicopter on the adapters `physics` makes and reports how it went, or says
/// what went wrong.
pub fn check_heavy_helicopter(
    physics: impl Fn() -> Box<dyn PhysicsPort>,
) -> Result<HeavyHelicopterReport, String> {
    use PlayerActivity::{Helicopter, OnFoot};
    let engine = physics();
    let lifts = engine.capabilities().collisions;
    let coast = Coast::new()?;
    let yard = Yard {
        name: "An airfield".to_owned(),
        kind: YardKind::HeavyHelicopters,
        place: coast.place(WAITS_AT_M.0, WAITS_AT_M.1),
        heading_rad: 0.0,
        count: 1,
    };
    let mut session = Session::start(engine, coast, |config| {
        config.yards = vec![yard];
        let _ = config.rules.set("traffic.density", 0.0);
    })?;
    session.until("standing on the ground", 20.0, |m| m.activity == OnFoot)?;
    let door = (WAITS_AT_M.0 - 2.6, WAITS_AT_M.1);
    walk_to(&mut session, "walking to it", door, 1.2, 120.0)?;
    let offered = session.status().prompt;
    expect(offered == "Press E to fly the heavy helicopter", || {
        format!("it is not offered: {offered:?}")
    })?;
    session.set(|input| input.use_presses += 1);
    session.until("getting in", 3.0, |m| m.activity == Helicopter)?;
    session.set(|input| {
        input.heading_rad = 0.0;
        input.jump = true;
    });
    let began = session.frames;
    let up = session.until("lifting off", 30.0, |m| m.above_m > 0.3)?;
    let lifted_after_s = f64::from(session.frames - began) / super::RATE_HZ;
    drawn_as(&up, StandIn::HeavyHelicopterRunning)?;
    session.until("climbing", 30.0, |m| m.above_m > CARRIES_AT_M * 0.6)?;
    session.set(|input| input.grapple_presses += 1);
    session.run("looking for something to lift", 0.3)?;
    let told = session.status().prompt;
    expect(told.starts_with("Nothing to lift here"), || {
        format!("there is something to lift up here: {told:?}")
    })?;
    if !lifts {
        return Ok(HeavyHelicopterReport {
            lifted_after_s,
            carried: None,
        });
    }

    hover_at(&mut session, CAR_AT_M, CARRIES_AT_M * 0.6)?;
    hover_at(&mut session, CAR_AT_M, HOOKS_AT_M)?;
    let offered = session.status().prompt;
    expect(offered == "Press G to lift the car below on a line", || {
        format!("the car below is not offered: {offered:?}")
    })?;
    session.set(|input| input.grapple_presses += 1);
    session.run("hooking it up", 0.5)?;
    let seen: SlingWatch = resource(&session);
    expect(seen.hanging == 1 && seen.hooked == 1, || {
        format!(
            "it is not hooked up: {seen:?}, {:?}",
            session.status().prompt
        )
    })?;
    let from = load(&session).ok_or("nobody knows where the car is")?;
    hover_at(&mut session, CAR_AT_M, CARRIES_AT_M)?;
    hover_at(&mut session, TAKES_IT_TO_M, CARRIES_AT_M)?;
    let high = load(&session).ok_or_else(|| {
        let seen: SlingWatch = resource(&session);
        format!("the car was lost on the way: {seen:?}")
    })?;
    let carried_m = (high.0 - from.0).hypot(high.1 - from.1);
    session.set(|input| input.crouch = true);
    session.until("setting it down", 40.0, |m| m.above_m < HOOKS_AT_M + 0.5)?;
    session.set(|input| (input.crouch, input.grapple_presses) = (false, input.grapple_presses + 1));
    let end = session.run("letting it go", 1.0)?;
    let seen: SlingWatch = resource(&session);
    let high_m = high.2 - from.2;
    expect(
        seen.hanging == 0 && seen.parted == 0 && end.health > 0.99 && high_m > 12.0,
        || format!("it did not go well: {seen:?}, {high_m:.1} m up, {end:?}"),
    )?;

    let clanks = heard(&session, NoiseKind::Clank);
    expect(clanks == 2, || {
        format!("the hook was heard {clanks} times as it took the car and let it go")
    })?;

    // The light one leaves it where it is.
    let mut session = super::helicopter::aboard(physics(), Coast::new()?, |_| {})?;
    session.until("climbing", 30.0, |m| m.above_m > CARRIES_AT_M * 0.5)?;
    hover_at(&mut session, CAR_AT_M, CARRIES_AT_M * 0.5)?;
    hover_at(&mut session, CAR_AT_M, HOOKS_AT_M)?;
    session.set(|input| input.grapple_presses += 1);
    session.run("trying to hook it up", 0.3)?;
    let told = session.status().prompt;
    expect(told == "That is too heavy for this helicopter.", || {
        format!("the light helicopter lifts a car: {told:?}")
    })?;
    Ok(HeavyHelicopterReport {
        lifted_after_s,
        carried: Some((high_m, carried_m)),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_flight::HelicopterRules;
    use ow_null::NullPhysics;

    #[test]
    fn a_heavy_helicopter_takes_its_time_to_lift_off_on_the_null_engine() {
        let report = check_heavy_helicopter(|| Box::new(NullPhysics::new())).unwrap();
        let rules = HelicopterRules::realistic();
        assert!(report.lifted_after_s > rules.spin_up_s, "{report:?}");
    }
}
