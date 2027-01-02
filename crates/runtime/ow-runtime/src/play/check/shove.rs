//! The headless check of a motorcycle meeting a loose box.
//!
//! Crates lie on the ground a few metres from where the motorcycle is
//! parked. The player gets on, steers at the nearest crate and rides
//! on north. A crate is a fraction of the motorcycle's mass: it must be
//! shoved out of the way, not stop the motorcycle dead as a wall does,
//! and the rider must stay on and unhurt.

use super::traversal::walk_to;
use super::{Coast, Session, expect};
use crate::play::CraftWatch;
use ow_port_physics::PhysicsPort;
use ow_session::PlayerActivity;

/// Where the motorcycle is parked: metres east and north of the start.
const PARKED_AT_M: (f64, f64) = (-5.5, 2.0);
/// Where the nearest crate lies: metres east and north of the start.
const CRATE_AT_M: (f64, f64) = (-2.5, 5.0);
/// How near the crate the rider steers at it before steering north, in
/// metres.
const AIM_UNTIL_M: f64 = 1.6;
/// How far north of the start the rider must get, in metres: well past
/// the crates.
const PAST_NORTH_M: f64 = 20.0;
/// How long the rider is given to get there, in seconds.
const RIDE_SECONDS: f64 = 40.0;
/// How hard the rider turns for each radian they are off course.
const STEER_PER_RAD: f64 = 2.0;

/// What the check of a motorcycle and a loose box measured.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ShoveReport {
    /// How many times the motorcycle shoved a loose thing out of its
    /// way. Zero on an adapter that cannot sweep a shape.
    pub shoved: u32,
    /// How long the ride past the crates took, in seconds.
    pub ride_s: f64,
    /// The nearest the rider came to where the crate lay, in metres.
    pub nearest_m: f64,
    /// The rider's health at the end, 0 to 1.
    pub health: f64,
    /// How many frames the session took.
    pub frames: u32,
}

/// Rides the motorcycle into the crates on the adapter `physics` and
/// reports how it went, or says what went wrong.
pub fn check_shove(physics: Box<dyn PhysicsPort>) -> Result<ShoveReport, String> {
    use PlayerActivity::{OnFoot, Riding};
    let sweeps = physics.capabilities().shape_casts;
    let mut session = Session::start(physics, Coast::new()?, |_| {})?;
    session.until("standing on the ground", 20.0, |m| m.activity == OnFoot)?;
    walk_to(
        &mut session,
        "walking to the motorcycle",
        PARKED_AT_M,
        1.0,
        30.0,
    )?;
    session.run("standing by the motorcycle", 0.3)?;
    session.set(|input| input.use_presses += 1);
    session.until("getting on the motorcycle", 3.0, |m| m.activity == Riding)?;

    // At the crate, then north. The motorcycle starts facing north.
    session.set(|input| input.forward = 0.35);
    let mut nearest_m = f64::INFINITY;
    let mut aiming = true;
    let mut ride_s = None;
    let mut last = None;
    let frames = (RIDE_SECONDS * super::RATE_HZ) as u32;
    for frame in 0..frames {
        let Some(moment) = session.step()? else {
            continue;
        };
        last = Some(moment);
        let (east, north) = (CRATE_AT_M.0 - moment.east_m, CRATE_AT_M.1 - moment.north_m);
        nearest_m = nearest_m.min(east.hypot(north));
        if east.hypot(north) < AIM_UNTIL_M || north < 0.0 {
            aiming = false;
        }
        let wanted = if aiming { east.atan2(north) } else { 0.0 };
        let off = ow_math::wrap_angle(wanted - moment.course_rad.unwrap_or(0.0));
        session.set(|input| input.right = (off * STEER_PER_RAD).clamp(-1.0, 1.0) as f32);
        if moment.north_m >= PAST_NORTH_M {
            ride_s = Some(f64::from(frame + 1) / super::RATE_HZ);
            break;
        }
    }
    let last = last.ok_or("the ride was never seen")?;
    let shoved = session
        .simulation
        .server()
        .and_then(|server| server.world().resource::<CraftWatch>())
        .map_or(0, |watch| watch.shoved);
    let ride_s = ride_s.ok_or_else(|| {
        format!(
            "the motorcycle did not get {PAST_NORTH_M} m north in {RIDE_SECONDS} s: it shoved {shoved} things, came within {nearest_m:.2} m of the crate and ended at {last:?}"
        )
    })?;
    expect(last.activity == Riding && last.health > 0.99, || {
        format!("the rider did not stay on and unhurt: {last:?}")
    })?;
    expect(nearest_m < AIM_UNTIL_M, || {
        format!("the motorcycle was never nearer the crate than {nearest_m:.2} m")
    })?;
    expect(shoved >= 1 || !sweeps, || {
        format!("the motorcycle came within {nearest_m:.2} m of the crate and shoved nothing")
    })?;
    Ok(ShoveReport {
        shoved,
        ride_s,
        nearest_m,
        health: last.health,
        frames: session.frames,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_motorcycle_rides_on_past_the_crates() {
        let report = check_shove(Box::new(ow_null::NullPhysics::new())).unwrap();
        assert!(report.ride_s < RIDE_SECONDS, "{report:?}");
        assert!(report.health > 0.99, "{report:?}");
    }
}
