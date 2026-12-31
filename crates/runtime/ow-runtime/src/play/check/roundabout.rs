//! The headless check of traffic at a roundabout.
//!
//! Four streets lead to a roundabout. For some minutes of busy traffic everybody must go round
//! it against the clock, those who come must let those on it go first and drive on without
//! stopping when nobody is near, cars must leave by every street, and nobody may drive through
//! anybody or wait for ever.

use super::{Coast, RATE_HZ, Session, expect};
use crate::play::TrafficWatch;
use ow_port_physics::PhysicsPort;
use ow_session::PlayerActivity;
use std::collections::BTreeSet;
use std::f64::consts::FRAC_PI_2;

/// How long the roads fill before the traffic is watched, and how long it is, in seconds.
const SETTLE_SECONDS: f64 = 10.0;
const WATCH_SECONDS: f64 = 150.0;
/// How far from the middle of the road round it a car on the roundabout is at most, in metres.
const ON_IT_M: f64 = 1.0;
/// How far a car goes in a tick, in metres, that is the same one.
const LEAST_M: f64 = 0.01;
const MOST_M: f64 = 0.6;
/// How little the way a car faces may be along the road round, as a cosine.
const ALONG_IT: f64 = 0.6;
/// Two cars whose middles are nearer than this are in the same place, in metres.
const SAME_PLACE_M: f64 = 1.7;
/// The share of the time two cars may be so near.
const OVERLAPS_SHARE: f64 = 0.002;
/// The longest a driver may wait to drive onto it, in seconds.
const WAITS_MOST_S: f64 = 60.0;
/// How many cars must drive onto it.
const CROSSED_LEAST: u32 = 25;

/// What the check of a roundabout measured.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RoundaboutReport {
    /// How many cars drove onto it.
    pub went_on: u32,
    /// How many of those had stopped first to let others by.
    pub gave_way: u32,
    /// How many times a car was seen on it, and how many of those facing the wrong way.
    pub seen: (u32, u32),
    /// How many times two cars were in the same place, of how many times cars were seen.
    pub overlaps: (u32, u32),
    /// How many of the four streets were driven out by.
    pub ways_out: usize,
    /// The longest a driver waited to drive onto it, in seconds.
    pub longest_wait_s: f64,
    /// The farthest a car moved in one tick, in metres.
    pub largest_step_m: f64,
}

fn traffic(session: &Session) -> TrafficWatch {
    session
        .simulation
        .server()
        .and_then(|server| server.world().resource::<TrafficWatch>())
        .copied()
        .unwrap_or_default()
}

/// Watches traffic at a roundabout whose road runs `radius_m` metres from its middle, on the
/// adapter `physics`, and reports how it went, or says what went wrong.
pub fn check_roundabout(
    physics: Box<dyn PhysicsPort>,
    radius_m: f64,
) -> Result<RoundaboutReport, String> {
    let coast = Coast::with_roundabout(radius_m)?;
    let (east_m, north_m) = Coast::ROUNDABOUT_AT_M;
    let mut session = Session::start(physics, coast, |config| {
        config.set_local_hour(12.0);
        for (rule, value) in [("time.fixed_hour", 12.0), ("traffic.density", 5.0)] {
            let _ = config.rules.set(rule, value);
        }
    })?;
    session.until("standing on the ground", 20.0, |m| {
        m.activity == PlayerActivity::OnFoot
    })?;
    session.run("the roads filling", SETTLE_SECONDS)?;
    let before = traffic(&session);
    let mut ways_out = BTreeSet::new();
    let mut last: Vec<(f64, f64)> = Vec::new();
    let (mut seen, mut overlaps) = ((0, 0), (0, 0));
    for _ in 0..(WATCH_SECONDS * RATE_HZ) as u32 {
        session.step()?;
        let cars: Vec<(f64, f64)> = session
            .traffic()
            .into_iter()
            .map(|(east, north)| (east - east_m, north - north_m))
            .collect();
        for (index, (east, north)) in cars.iter().enumerate() {
            // Which way it goes is told by where it was.
            let moved = last
                .iter()
                .map(|was: &(f64, f64)| (east - was.0, north - was.1))
                .find(|by| (LEAST_M..MOST_M).contains(&by.0.hypot(by.1)));
            if let Some((by_east, by_north)) = moved {
                let long_m = by_east.hypot(by_north) * east.hypot(*north).max(0.1);
                // Against the clock a car goes a quarter turn left of the way out.
                let along = (by_north * east - by_east * north) / long_m;
                let outward = (by_east * east + by_north * north) / long_m;
                let away_m = east.hypot(*north);
                if (away_m - radius_m).abs() < ON_IT_M {
                    seen.0 += 1;
                    seen.1 += u32::from(along < ALONG_IT);
                }
                if outward > 0.9 && (radius_m + 8.0..radius_m + 30.0).contains(&away_m) {
                    let quarter = north.atan2(*east) / FRAC_PI_2;
                    ways_out.insert(quarter.round() as i32 & 3);
                }
            }
            overlaps.1 += 1;
            overlaps.0 += u32::from(
                cars.iter()
                    .skip(index + 1)
                    .any(|other| (east - other.0).hypot(north - other.1) < SAME_PLACE_M),
            );
        }
        last = cars;
    }
    let now = traffic(&session);
    let report = RoundaboutReport {
        went_on: now.crossed - before.crossed,
        gave_way: now.let_go - before.let_go,
        seen,
        overlaps,
        ways_out: ways_out.len(),
        longest_wait_s: now.longest_wait_s,
        largest_step_m: now.largest_step_m,
    };
    expect(report.went_on >= CROSSED_LEAST, || {
        format!("too few cars drove onto the roundabout: {report:?}")
    })?;
    expect(
        report.gave_way > 0 && report.gave_way < report.went_on,
        || format!("nobody gave way, or everybody stopped: {report:?}"),
    )?;
    expect(report.ways_out == 4, || {
        format!("nobody left by one of the streets: {report:?}")
    })?;
    // One that drives on or off faces a little out or in.
    expect(f64::from(seen.1) < f64::from(seen.0) * 0.1, || {
        format!("cars went round the wrong way: {report:?}")
    })?;
    expect(
        f64::from(overlaps.0) <= f64::from(overlaps.1) * OVERLAPS_SHARE,
        || format!("cars drove through each other: {report:?}"),
    )?;
    expect(report.longest_wait_s < WAITS_MOST_S, || {
        format!("somebody waited too long: {report:?}")
    })?;
    expect(report.largest_step_m < 2.0, || {
        format!("a car jumped: {report:?}")
    })?;
    Ok(report)
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_null::NullPhysics;

    #[test]
    fn traffic_gives_way_at_a_roundabout_and_goes_round_it() {
        let report = check_roundabout(Box::new(NullPhysics::new()), 18.0).unwrap();
        assert!(report.gave_way >= 2, "{report:?}");
    }

    #[test]
    fn traffic_goes_round_a_small_one_too() {
        let report = check_roundabout(Box::new(NullPhysics::new()), 7.0).unwrap();
        assert!(report.went_on >= 20, "{report:?}");
    }
}
