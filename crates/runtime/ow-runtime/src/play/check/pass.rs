//! The headless check of drivers passing someone slow.
//!
//! The player drives slowly along the made-up street, which has one lane
//! each way. Whoever comes up behind must pass on the other side of the road
//! and pull back in, without touching the player's car and without meeting
//! anyone head on. A slow driver must not hold a street up.

use super::{Coast, Session, expect};
use crate::play::TrafficWatch;
use ow_port_physics::PhysicsPort;
use ow_session::PlayerActivity;

/// How far north of the start the middle of the lane that goes east is, in
/// metres: the street's middle less a quarter of its width.
const LANE_NORTH_M: f64 = 12.25;
/// How fast the player drives, in metres per second.
const SLOWLY_M_S: f64 = 2.0;
/// How far east the player drives before they turn off, in metres.
const DRIVES_TO_M: f64 = 100.0;
/// How long that may take, in seconds.
const MOST_SECONDS: f64 = 90.0;
/// How near the middle of a car may come to the middle of the player's, in
/// metres: a car's width and a hand's breadth.
const NEAREST_ALLOWED_M: f64 = 2.0;
/// How near a car that is on the wrong side of the road may come to one that
/// comes the other way, in metres from middle to middle.
const FACING_LEAST_M: f64 = 10.0;
/// How far ahead of the car the player steers for, in metres.
const STEERS_FOR_M: f64 = 8.0;

/// How busy the street is, one try after the other until somebody passes.
const DENSITIES: [f64; 5] = [3.0, 2.0, 2.5, 3.5, 4.0];

/// What the check of drivers passing measured.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PassReport {
    /// How many cars passed the player.
    pub passed: u32,
    /// How many began to and dropped back.
    pub dropped_back: u32,
    /// The nearest the middle of a car came to the middle of the player's,
    /// in metres.
    pub nearest_m: f64,
    /// The nearest a car on the wrong side of the road came to one coming the
    /// other way, in metres, if any did.
    pub nearest_facing_m: Option<f64>,
    /// How many frames the session took.
    pub frames: u32,
}

fn traffic(session: &Session) -> TrafficWatch {
    session
        .simulation
        .server()
        .and_then(|server| server.world().resource::<TrafficWatch>())
        .copied()
        .unwrap_or_default()
}

/// Has a player drive slowly along a street on the adapter `physics` and
/// reports how the traffic passed them, or says what went wrong.
pub fn check_pass(physics: impl Fn() -> Box<dyn PhysicsPort>) -> Result<PassReport, String> {
    // Whether anybody has room to pass hangs on who comes the other way.
    let mut last = None;
    for density in DENSITIES {
        let report = drive(physics(), density)?;
        if report.passed >= 1 {
            return Ok(report);
        }
        last = Some(report);
    }
    Err(format!("nobody ever passed the player: {last:?}"))
}

/// The drive along the street with so much traffic on it, as `traffic.density` has it.
fn drive(physics: Box<dyn PhysicsPort>, density: f64) -> Result<PassReport, String> {
    let mut session = Session::start(physics, Coast::with_town()?, |config| {
        config.set_local_hour(12.0);
        let _ = config.rules.set("traffic.density", density);
        let _ = config.rules.set("conflict.enabled", 0.0);
        let _ = config.rules.set("ecology.plants", 0.0);
    })?;
    session.until("standing on the ground", 20.0, |m| {
        m.activity == PlayerActivity::OnFoot
    })?;
    session.run("the town settling", 1.0)?;
    super::round::into_the_car(&mut session)?;
    let mut course = 0.0_f64;
    let mut nearest_m = f64::INFINITY;
    let mut arrived = false;
    for _ in 0..(MOST_SECONDS * super::RATE_HZ) as u32 {
        let Some(moment) = session.step()? else {
            continue;
        };
        if let Some(now) = moment.course_rad {
            course = now;
        }
        for (east, north) in session.traffic() {
            nearest_m = nearest_m.min((east - moment.east_m).hypot(north - moment.north_m));
        }
        if moment.east_m >= DRIVES_TO_M {
            arrived = true;
            break;
        }
        let wanted = STEERS_FOR_M.atan2(LANE_NORTH_M - moment.north_m);
        let turn = ow_math::wrap_angle(wanted - course);
        session.set(|input| {
            input.right = (turn * 2.0).clamp(-1.0, 1.0) as f32;
            input.forward = if moment.speed_m_s < SLOWLY_M_S {
                0.4
            } else {
                0.0
            };
        });
    }
    let watch = traffic(&session);
    expect(arrived, || {
        format!("the player did not get to the end of the street: {watch:?}")
    })?;
    expect(watch.struck == 0 && nearest_m >= NEAREST_ALLOWED_M, || {
        format!("a car came {nearest_m:.2} m from the one it passed: {watch:?}")
    })?;
    let facing_m = watch.nearest_facing_m.unwrap_or(f64::INFINITY);
    expect(facing_m >= FACING_LEAST_M, || {
        format!("a car on the wrong side of the road met one {facing_m:.1} m ahead: {watch:?}")
    })?;
    Ok(PassReport {
        passed: watch.passed,
        dropped_back: watch.dropped_back,
        nearest_m,
        nearest_facing_m: watch.nearest_facing_m,
        frames: session.frames,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_null::NullPhysics;

    #[test]
    fn drivers_pass_someone_slow_when_nobody_comes() {
        let report = check_pass(|| Box::new(NullPhysics::new())).unwrap();
        assert!(report.passed >= 1, "{report:?}");
    }

    #[test]
    fn a_driver_who_drops_back_behind_someone_slow_does_not_run_into_them() {
        let report = drive(Box::new(NullPhysics::new()), 3.0).unwrap();
        assert!(report.dropped_back >= 1, "{report:?}");
    }
}
