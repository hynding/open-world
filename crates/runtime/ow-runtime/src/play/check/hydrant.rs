//! The headless check of fire hydrants.
//!
//! A car knocks one off. The water runs until somebody has turned it off, and throws
//! the player who walks into it off their feet. With the rule off it stays dry.

use super::medics::count;
use super::strike::resource;
use super::{Coast, SAPLINGS_EAST_M, Session, expect};
use crate::play::HydrantWatch;
use ow_port_physics::PhysicsPort;
use ow_session::{PlayerActivity, StandIn};

/// How far north of the start the hydrant stands, in metres: before the car.
const HYDRANT_NORTH_M: f64 = 38.0;
/// How long the water runs in the check, in seconds.
const RUNS_S: f64 = 60.0;
/// The longest any part of it may take, in seconds.
const WITHIN_S: f64 = 30.0;

/// What the check of hydrants measured.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HydrantReport {
    /// How long the water ran, in seconds, as far as the check could tell.
    pub ran_s: f64,
    /// How often it threw the player.
    pub thrown: u32,
    /// How many frames the sessions took.
    pub frames: u32,
}

/// Drives a car over the hydrant and stops beyond it.
fn knock_it_off(physics: Box<dyn PhysicsPort>, enabled: f64) -> Result<Session, String> {
    let mut coast = Coast::new()?;
    coast.hydrant_at_m = Some((SAPLINGS_EAST_M, HYDRANT_NORTH_M));
    let mut session = Session::start(physics, coast, |config| {
        for (rule, value) in [
            ("traffic.density", 0.0),
            ("ecology.plants", 0.0),
            ("hydrant.enabled", enabled),
            ("hydrant.runs_s", RUNS_S),
        ] {
            let _ = config.rules.set(rule, value);
        }
    })?;
    let stood = session.until("standing on the ground", 20.0, |m| {
        m.activity == PlayerActivity::OnFoot
    })?;
    session.set(|input| {
        input.forward = 1.0;
        input.heading_rad = (3.5_f64).atan2(7.0) as f32;
    });
    session.until("walking to the car", 8.0, |m| m.distance_m(&stood) >= 5.0)?;
    session.set(|input| {
        input.forward = 0.0;
        input.use_presses += 1;
        input.heading_rad = 0.0;
    });
    session.until("getting into the car", 1.0, |m| {
        m.activity == PlayerActivity::Driving
    })?;
    session.set(|input| input.forward = 1.0);
    session.until("driving over the hydrant", WITHIN_S, |m| {
        m.north_m > HYDRANT_NORTH_M + 4.0
    })?;
    session.set(|input| input.forward = -1.0);
    session.until("stopping", WITHIN_S, |m| m.speed_m_s < 0.5)?;
    session.set(|input| {
        input.forward = 0.0;
        input.use_presses += 1;
    });
    session.until("getting out", 3.0, |m| m.activity == PlayerActivity::OnFoot)?;
    let watch: HydrantWatch = resource(&session);
    expect(watch.broken == 1, || {
        format!("the car should have knocked the hydrant off: {watch:?}")
    })?;
    Ok(session)
}

/// Has a hydrant knocked off on `physics` and reports what the water did, or says what
/// went wrong.
pub fn check_hydrant(physics: impl Fn() -> Box<dyn PhysicsPort>) -> Result<HydrantReport, String> {
    let session = knock_it_off(physics(), 0.0)?;
    expect(count(&session, StandIn::BrokenHydrant) == 0, || {
        "water runs though none should".to_owned()
    })?;
    let mut frames = session.frames;
    drop(session);

    let mut session = knock_it_off(physics(), 1.0)?;
    expect(count(&session, StandIn::BrokenHydrant) == 1, || {
        "no water comes out of the broken hydrant".to_owned()
    })?;
    // Back to it on foot.
    let mut walked_s = 0.0;
    while resource::<HydrantWatch>(&session).thrown == 0 {
        expect(walked_s < WITHIN_S, || {
            "the player never got to the water, or it did nothing".to_owned()
        })?;
        let Some(moment) = session.step()? else {
            continue;
        };
        walked_s += 1.0 / super::RATE_HZ;
        let (east_m, north_m) = (
            SAPLINGS_EAST_M - moment.east_m,
            HYDRANT_NORTH_M - moment.north_m,
        );
        session.set(|input| {
            input.forward = 0.6;
            input.heading_rad = east_m.atan2(north_m) as f32;
        });
    }
    session.set(|input| input.forward = 0.0);
    let left = session.run("being thrown", 1.0)?;
    expect(session.status().health > 0.5, || {
        format!("water should not do much harm: {left:?}")
    })?;
    let mut ran_s = 0.0;
    while resource::<HydrantWatch>(&session).running > 0 {
        session.run("the water running", 1.0)?;
        ran_s += 1.0;
        expect(ran_s <= RUNS_S, || "it never stops".to_owned())?;
    }
    expect(count(&session, StandIn::BrokenHydrant) == 0, || {
        "the water is still drawn".to_owned()
    })?;
    let watch: HydrantWatch = resource(&session);
    frames += session.frames;
    Ok(HydrantReport {
        ran_s,
        thrown: watch.thrown,
        frames,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_null::NullPhysics;

    #[test]
    fn water_shoots_out_of_a_broken_hydrant_on_the_null_engine() {
        let report = check_hydrant(|| Box::new(NullPhysics::new())).unwrap();
        assert!(report.thrown >= 1 && report.ran_s > 5.0, "{report:?}");
    }
}
