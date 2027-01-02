//! The headless check of drivers who fill up.
//!
//! A gas station stands by the main road of the made-up coast and every driver is low. They
//! turn in, stand beside a pump with the hose in the car, and drive on with a full tank,
//! without a jump and without running into a pump or each other. Those with an electric car
//! leave it at the kerb by a charging post with a cable in it. With the rule off nobody does.

use super::sound::said;
use super::strike::resource;
use super::{Coast, Session, expect};
use crate::play::{RefuelWatch, TrafficWatch};
use ow_geo::{Geodetic, LocalFrame};
use ow_math::DVec3;
use ow_port_physics::PhysicsPort;
use ow_session::PlayerActivity::OnFoot;
use ow_sound::NoiseKind;

/// Where the pumps stand, in metres east and north of the start: a row along the road.
const PUMPS_M: [(f64, f64); 3] = [(-32.5, 78.0), (-26.0, 78.0), (-19.5, 78.0)];
/// The longest it may take until some have filled up and one is charged, in seconds.
const WATCHED_S: f64 = 420.0;
/// How long a cable is, in metres: there are few posts on so few streets.
const CABLE_M: f64 = 40.0;
/// The share of the places at the kerb that have cars in them, and how often somebody drives off
/// in one, in seconds. With them, how far apart the places on the road are that cars appear at, in
/// metres: only one car in eight is electric.
const KERB: (f64, f64, f64) = (0.5, 6.0, 10.0);
const EMPTY_KERB: (f64, f64, f64) = (0.0, 0.0, 60.0);
/// How many must have filled up by then, and driven on.
const FILLED: u32 = 4;
/// How near the middle of a car comes to a pump and to the middle of another car on the
/// forecourt at the least, in metres.
const FROM_PUMPS_M: f64 = 1.5;
const APART_M: f64 = 1.8;
/// The farthest a car may move in one tick, in metres: none jumps to its place.
const STEP_M: f64 = 1.0;
/// The longest a car may wait for its way to be clear, in seconds.
const WAITS_S: f64 = 90.0;

/// What the check of drivers who fill up measured.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RefuelReport {
    /// How many drivers filled up and drove on.
    pub filled: u32,
    /// How many plugged a car in at the kerb.
    pub plugged_in: u32,
    /// How long all of it took, in seconds.
    pub took_s: f64,
    /// The longest anybody waited for the way to be clear, in seconds.
    pub longest_wait_s: f64,
    /// The nearest the middle of a car came to a pump, in metres.
    pub nearest_pump_m: f64,
}

/// A session on a coast where everybody is low.
fn start(
    physics: Box<dyn PhysicsPort>,
    coast: Coast,
    enabled: f64,
    kerb: (f64, f64, f64),
) -> Result<Session, String> {
    let mut session = Session::start(physics, coast, |config| {
        for (rule, value) in [
            ("refuel.enabled", enabled),
            ("refuel.begins_least", 0.0),
            ("refuel.low_below", 0.9),
            ("refuel.pump_l_s", 12.0),
            ("breakdown.enabled", 0.0),
            ("conflict.enabled", 0.0),
            ("time.fixed_hour", 12.0),
            ("traffic.density", 3.0),
            ("traffic.car_every_m", kerb.2),
            ("traffic.parked_share", kerb.0),
            ("traffic.parks_share", 0.01),
            ("electric.cable_reach_m", CABLE_M),
            ("traffic.sets_off_every_s", kerb.1),
        ] {
            let _ = config.rules.set(rule, value);
        }
    })?;
    session.until("standing on the ground", 20.0, |m| m.activity == OnFoot)?;
    Ok(session)
}

/// The coast with roads that meet and a gas station by the main one.
fn with_station() -> Result<Coast, String> {
    let mut coast = Coast::with_crossroads()?;
    coast.pumps_at_m = PUMPS_M.to_vec();
    Ok(coast)
}

/// Has drivers leave electric cars at the kerb of a street until one is being charged there.
/// Gives how long that took, in seconds, and how many were plugged in.
fn charge(physics: Box<dyn PhysicsPort>) -> Result<(f64, u32), String> {
    let mut session = start(physics, Coast::with_town()?, 1.0, KERB)?;
    let mut took_s = 0.0;
    loop {
        session.run("drivers looking for a post", 1.0)?;
        took_s += 1.0;
        let watch: RefuelWatch = resource(&session);
        let is_heard = said(&session, NoiseKind::Charges) > 0;
        if watch.charging > 0 && watch.plugged_in > 0 && is_heard {
            return Ok((took_s, watch.plugged_in));
        }
        expect(took_s < WATCHED_S, || {
            let traffic: TrafficWatch = resource(&session);
            format!("nobody charges a car: {watch:?} {traffic:?}")
        })?;
    }
}

/// How far one place is from another over the ground, in metres.
fn over_ground_m(from: Geodetic, to: DVec3) -> f64 {
    let local = LocalFrame::at(from).to_local(to);
    local.x.hypot(local.z)
}

/// Watches drivers fill up on the adapter `physics` makes, and reports how that went, or says
/// what went wrong.
pub fn check_refuel(physics: impl Fn() -> Box<dyn PhysicsPort>) -> Result<RefuelReport, String> {
    let mut none = start(physics(), with_station()?, 0.0, EMPTY_KERB)?;
    none.run("everybody driving on", 40.0)?;
    let watch: RefuelWatch = resource(&none);
    expect(watch.turned_in == 0 && watch.plugged_in == 0, || {
        format!("somebody filled up with the rule off: {watch:?}")
    })?;
    drop(none);

    let coast = with_station()?;
    let pumps = PUMPS_M.map(|(east_m, north_m)| coast.place(east_m, north_m).to_ecef());
    let mut session = start(physics(), coast, 1.0, EMPTY_KERB)?;
    let mut report = RefuelReport {
        filled: 0,
        plugged_in: 0,
        took_s: 0.0,
        longest_wait_s: 0.0,
        nearest_pump_m: f64::MAX,
    };
    let mut has_stood = false;
    loop {
        session.run("drivers filling up", 0.5)?;
        report.took_s += 0.5;
        let watch: RefuelWatch = resource(&session);
        let traffic: TrafficWatch = resource(&session);
        report.filled = watch.filled;
        report.longest_wait_s = watch.longest_wait_s;
        for (index, (at, stands)) in watch.at_pumps.iter().enumerate() {
            has_stood |= *stands;
            for pump in &pumps {
                report.nearest_pump_m = report.nearest_pump_m.min(over_ground_m(*at, *pump));
            }
            for (other, _) in watch.at_pumps.iter().skip(index + 1) {
                let apart_m = over_ground_m(*at, other.to_ecef());
                expect(apart_m > APART_M, || {
                    format!("two cars stand in one place at the pumps: {apart_m:.1} m apart")
                })?;
            }
        }
        expect(report.nearest_pump_m > FROM_PUMPS_M, || {
            format!("a car drove into a pump: {report:?}")
        })?;
        expect(traffic.largest_step_m < STEP_M, || {
            format!("a car jumped {:.2} m: {watch:?}", traffic.largest_step_m)
        })?;
        expect(report.longest_wait_s < WAITS_S, || {
            format!("a car cannot get away from the pumps: {watch:?}")
        })?;
        if report.filled >= FILLED {
            break;
        }
        expect(report.took_s < WATCHED_S, || {
            format!("too few filled up: {watch:?} {traffic:?}")
        })?;
    }
    expect(has_stood, || "nobody ever stood at a pump".to_owned())?;
    // It runs for as long as each tank takes, and is said anew each second.
    let pumped = said(&session, NoiseKind::Pump);
    expect(pumped > report.filled * 3, || {
        format!("the pumps were heard {pumped} times: {report:?}")
    })?;
    drop(session);
    let (charged_after_s, plugged_in) = charge(physics())?;
    report.took_s += charged_after_s;
    report.plugged_in = plugged_in;
    Ok(report)
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_null::NullPhysics;

    #[test]
    fn drivers_who_are_low_fill_up_and_charge() {
        let report = check_refuel(|| Box::new(NullPhysics::new())).unwrap();
        assert!(report.nearest_pump_m > FROM_PUMPS_M, "{report:?}");
    }
}
