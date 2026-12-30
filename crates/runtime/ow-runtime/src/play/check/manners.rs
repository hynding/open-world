//! The headless check that drivers turn right on red and bicycles ride past those who wait.

use super::{Coast, Session, expect};
use crate::play::server::TrafficWatch;
use ow_port_physics::PhysicsPort;
use ow_session::PlayerActivity::OnFoot;

/// The longest it may take until both have been seen, in seconds.
const WATCHED_S: f64 = 420.0;
/// For how many ticks bicycles must have ridden past others.
const PAST_TICKS: u32 = 60;
/// The farthest a car may move in one tick, in metres.
const STEP_M: f64 = 0.5;

/// What the check of how people drive measured.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MannersReport {
    /// How many cars turned right at a red light.
    pub right_on_red: u32,
    /// For how many ticks bicycles rode past cars that waited.
    pub rode_past: u32,
    /// How long that took, in seconds.
    pub took_s: f64,
}

/// Watches a busy crossing with lights on the adapter `physics` makes, and reports what was
/// seen, or says what was not.
pub fn check_manners(physics: impl Fn() -> Box<dyn PhysicsPort>) -> Result<MannersReport, String> {
    let mut session = Session::start(physics(), Coast::with_crossroads()?, |config| {
        for (rule, value) in [
            ("time.fixed_hour", 12.0),
            ("traffic.density", 3.0),
            ("traffic.bicycle_share", 0.3),
        ] {
            let _ = config.rules.set(rule, value);
        }
    })?;
    session.until("standing on the ground", 20.0, |m| m.activity == OnFoot)?;
    let mut took_s = 0.0;
    loop {
        session.run("the traffic going by", 1.0)?;
        took_s += 1.0;
        let world = session.simulation.server().map(|server| server.world());
        let world = world.ok_or("no server half")?;
        let traffic = world.resource::<TrafficWatch>().copied();
        let traffic = traffic.unwrap_or_default();
        let report = MannersReport {
            right_on_red: traffic.right_on_red,
            rode_past: traffic.rode_past,
            took_s,
        };
        expect(traffic.largest_step_m < STEP_M, || {
            format!("a car jumped {:.2} m: {report:?}", traffic.largest_step_m)
        })?;
        if report.right_on_red >= 2 && report.rode_past >= PAST_TICKS {
            return Ok(report);
        }
        expect(took_s < WATCHED_S, || {
            format!("not both were seen: {report:?} {traffic:?}")
        })?;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_null::NullPhysics;

    #[test]
    fn cars_turn_right_on_red_and_bicycles_ride_past_a_queue() {
        let report = check_manners(|| Box::new(NullPhysics::new())).unwrap();
        assert!(report.took_s > 0.0, "{report:?}");
    }
}
