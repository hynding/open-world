//! The headless check of the helicopter.
//!
//! A player walks to the helicopter, waits for its rotor, climbs, takes the
//! hands off the controls, flies inland, comes to a hover, turns on the spot,
//! lands and gets out. Others stand on some of the helipads near by. With solid walls, another flies at a building and
//! breaks the rotor on it.

use super::traversal::{drawn_as, walk_to};
use super::{Coast, HOUSE_HALF_DEPTH_M, Session, expect};
use crate::play::PlayConfig;
use ow_flight::HelicopterRules;
use ow_port_physics::PhysicsPort;
use ow_session::{PlayerActivity, StandIn};

/// Where the helicopter stands, in metres east and north of the start.
const PARKED_AT_M: (f64, f64) = (32.0, -18.0);
/// How high the hover is, in metres above the ground.
const HOVER_AT_M: f64 = 25.0;
/// How many helipads there are near by.
const HELIPADS: u32 = 8;
/// How far north of the start the building in the way stands, in metres.
const HANGAR_NORTH_M: f64 = 60.0;

/// What the check of the helicopter measured.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HelicopterReport {
    /// How many of the helipads near by had a helicopter.
    pub on_pads: usize,
    /// How many aeroplanes stood on the apron near by, which has room for ten.
    pub on_apron: usize,
    /// How long it took from getting in to being off the ground, in seconds.
    pub lifted_after_s: f64,
    /// How far it drifted in five seconds with hands off, in metres.
    pub drifted_m: f64,
    /// How fast it flew inland, in metres per second.
    pub speed_m_s: f64,
    /// The health lost by whoever flew into the building, 0 to 1. `None`
    /// with an adapter that has no solid walls.
    pub pilot_hurt: Option<f32>,
}

/// Starts a session, which `adjust` may change, and gets its player into the helicopter.
pub(super) fn aboard(
    physics: Box<dyn PhysicsPort>,
    coast: Coast,
    adjust: impl FnOnce(&mut PlayConfig),
) -> Result<Session, String> {
    let mut session = Session::start(physics, coast, adjust)?;
    session.until("standing on the ground", 20.0, |m| {
        m.activity == PlayerActivity::OnFoot
    })?;
    walk_to(
        &mut session,
        "going to the helicopter",
        PARKED_AT_M,
        5.0,
        60.0,
    )?;
    session.set(|input| input.use_presses += 1);
    let seated = session.until("getting into the helicopter", 3.0, |m| {
        m.activity == PlayerActivity::Helicopter
    })?;
    expect(seated.above_m < 0.1, || {
        format!("the helicopter is not on its skids: {seated:?}")
    })?;
    session.set(|input| {
        input.heading_rad = 0.0;
        input.jump = true;
    });
    Ok(session)
}

/// Flies the helicopter on the adapters `physics` makes and reports how it
/// went, or says what went wrong.
pub fn check_helicopter(
    physics: impl Fn() -> Box<dyn PhysicsPort>,
) -> Result<HelicopterReport, String> {
    use PlayerActivity::{Helicopter, OnFoot};
    let rules = HelicopterRules::realistic();
    let engine = physics();
    let has_walls = engine.capabilities().shape_casts;
    let mut coast = Coast::new()?;
    coast.helipads = HELIPADS;
    let mut session = aboard(engine, coast, |_| {})?;
    let on_pads = session.helicopters().saturating_sub(1);
    expect((1..HELIPADS as usize).contains(&on_pads), || {
        format!("{on_pads} of {HELIPADS} helipads have a helicopter")
    })?;
    // One more stands by the start.
    let on_apron = session.planes().saturating_sub(1);
    expect((2..10).contains(&on_apron), || {
        format!("{on_apron} aeroplanes stand on the apron")
    })?;
    let mut lifted_after_s = 0.0;
    while session.run("running the rotor up", 0.25)?.above_m < 0.2 {
        lifted_after_s += 0.25;
        expect(lifted_after_s < 15.0, || {
            "it never left the ground".to_owned()
        })?;
    }
    expect(lifted_after_s > rules.spin_up_s * 0.5, || {
        format!("it was off the ground after {lifted_after_s} s, before the rotor was up")
    })?;
    let up = session.until("climbing", 20.0, |m| m.above_m > HOVER_AT_M)?;
    drawn_as(&up, StandIn::HelicopterRunning)?;

    session.set(|input| input.jump = false);
    let still = session.run("coming to a hover", 5.0)?;
    let after = session.run("hovering", 5.0)?;
    let drifted_m = after.distance_m(&still);
    expect(
        drifted_m < 3.0 && (after.height_m - still.height_m).abs() < 1.0,
        || format!("it does not hover: {still:?} then {after:?}"),
    )?;

    session.set(|input| input.forward = 1.0);
    let fast = session.run("flying inland", 9.0)?;
    expect(
        fast.speed_m_s > 20.0 && fast.north_m > after.north_m + 80.0,
        || format!("it does not get going: {fast:?}"),
    )?;
    session.set(|input| input.forward = -1.0);
    session.until("slowing down", 20.0, |m| m.speed_m_s < 3.0)?;
    session.set(|input| input.forward = 0.0);
    session.run("stopping", 4.0)?;
    session.set(|input| input.right = 1.0);
    let turned = session.run("turning on the spot", 2.0)?;
    session.set(|input| input.right = 0.0);
    expect(turned.speed_m_s < 2.0, || {
        format!("it slid away as it turned: {turned:?}")
    })?;

    session.set(|input| input.crouch = true);
    session.until("coming down", 60.0, |m| m.above_m < 0.05)?;
    session.set(|input| input.crouch = false);
    let down = session.run("standing", 1.0)?;
    expect(down.activity == Helicopter && down.health > 0.99, || {
        format!("the landing went wrong: {down:?}")
    })?;
    session.set(|input| input.use_presses += 1);
    session.until("getting out", 3.0, |m| m.activity == OnFoot)?;

    let mut pilot_hurt = None;
    if has_walls {
        let mut coast = Coast::new()?;
        coast.hangar_north_m = Some(HANGAR_NORTH_M);
        let mut session = aboard(physics(), coast, |_| {})?;
        session.until("leaving the ground", 15.0, |m| m.above_m > 1.5)?;
        session.set(|input| {
            input.jump = false;
            input.forward = 1.0;
        });
        let out = session.until("hitting the building", 30.0, |m| m.activity != Helicopter)?;
        expect(
            out.north_m < HANGAR_NORTH_M - HOUSE_HALF_DEPTH_M && out.health < 1.0,
            || format!("the building did not stop the helicopter: {out:?}"),
        )?;
        pilot_hurt = Some((1.0 - out.health) as f32);
    }
    Ok(HelicopterReport {
        on_pads,
        on_apron,
        lifted_after_s,
        drifted_m,
        speed_m_s: fast.speed_m_s,
        pilot_hurt,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_null::NullPhysics;

    #[test]
    fn a_helicopter_takes_off_hovers_flies_and_lands() {
        let report = check_helicopter(|| Box::new(NullPhysics::new())).unwrap();
        assert_eq!(report.pilot_hurt, None, "the null adapter has no walls");
    }
}
