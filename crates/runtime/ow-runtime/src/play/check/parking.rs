//! The headless check of drivers who park at the kerb and people who drive off from it.

use super::{Coast, Session, expect};
use crate::play::KerbWatch;
use crate::play::server::TrafficWatch;
use ow_port_physics::PhysicsPort;
use ow_session::PlayerActivity::OnFoot;

/// The longest it may take until some have parked and some have driven off, in seconds.
const WATCHED_S: f64 = 420.0;
/// How many must have done each.
const PARKED: u32 = 3;
const LEFT: u32 = 2;
/// How near each other the middles of two cars at the kerb may be, in metres.
const APART_M: f64 = 5.0;
/// The farthest a car may move in one tick, in metres: none jumps to its place.
const STEP_M: f64 = 1.0;

/// What the check of parking measured.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ParkingReport {
    /// How many drivers parked, and how many cars left the kerb.
    pub parked: u32,
    /// See [`ParkingReport::parked`].
    pub left: u32,
    /// How long that took, in seconds.
    pub took_s: f64,
    /// The nearest two cars at the kerb stood to each other, in metres.
    pub nearest_m: f64,
}

/// Watches a street with houses on the adapter `physics` makes until drivers have parked
/// there and others have driven off, and reports what happened, or says what went wrong.
pub fn check_parking(physics: impl Fn() -> Box<dyn PhysicsPort>) -> Result<ParkingReport, String> {
    let mut session = Session::start(physics(), Coast::with_town()?, |config| {
        for (rule, value) in [
            ("time.fixed_hour", 17.0),
            ("traffic.density", 2.0),
            ("traffic.parked_share", 0.5),
            ("traffic.parks_share", 1.0),
            ("traffic.sets_off_every_s", 8.0),
            ("traffic.bicycle_share", 0.0),
        ] {
            let _ = config.rules.set(rule, value);
        }
    })?;
    session.until("standing on the ground", 20.0, |m| m.activity == OnFoot)?;
    let mut report = ParkingReport {
        parked: 0,
        left: 0,
        took_s: 0.0,
        nearest_m: f64::MAX,
    };
    loop {
        session.run("the street going on", 1.0)?;
        report.took_s += 1.0;
        let world = session.simulation.server().map(|server| server.world());
        let world = world.ok_or("no server half")?;
        let traffic = world
            .resource::<TrafficWatch>()
            .copied()
            .unwrap_or_default();
        let kerb = world.resource::<KerbWatch>().cloned().unwrap_or_default();
        (report.parked, report.left) = (traffic.parked, traffic.left_kerb);
        for (index, (at, _)) in kerb.out.iter().enumerate() {
            for (other, _) in kerb.out.iter().skip(index + 1) {
                let apart_m = at.to_ecef().distance(other.to_ecef());
                report.nearest_m = report.nearest_m.min(apart_m);
            }
        }
        expect(report.nearest_m > APART_M, || {
            format!("two cars stand in one place at the kerb: {report:?}")
        })?;
        expect(traffic.largest_step_m < STEP_M, || {
            format!("a car jumped {:.2} m: {report:?}", traffic.largest_step_m)
        })?;
        if report.parked >= PARKED && report.left >= LEFT {
            return Ok(report);
        }
        expect(report.took_s < WATCHED_S, || {
            format!("too few parked or drove off: {report:?} {traffic:?}")
        })?;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_null::NullPhysics;

    #[test]
    fn drivers_park_at_the_kerb_and_others_drive_off_from_it() {
        let report = check_parking(|| Box::new(NullPhysics::new())).unwrap();
        assert!(report.nearest_m > APART_M, "{report:?}");
    }
}
