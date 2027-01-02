//! The headless check that traffic minds the junctions.
//!
//! A main road meets a road across it, where there are lights, and a street
//! off it, which gives way; behind them two streets cross, where everyone
//! stops. The roads are kept busy for some minutes. Cars must stop at the
//! lines and go on in their turn, drive round the corners without jumping,
//! and never be in the same place as one another.
//!
//! The same is asked of two wider streets that cross at lights, where whoever turns left has a
//! lane and a green arrow for it.

use super::{Coast, RATE_HZ, Session, expect, lock};
use crate::play::server::TrafficWatch;
use ow_math::{Transform, Vec3};
use ow_port_physics::PhysicsPort;
use ow_session::{NetId, PlayerActivity};
use std::collections::BTreeMap;

/// How long the traffic is watched, in seconds.
const WATCH_SECONDS: f64 = 240.0;
/// How long the roads are given to fill first, in seconds.
const SETTLE_SECONDS: f64 = 10.0;
/// Two cars whose middles are nearer than this are in the same place, in
/// metres: a car is 1.78 m wide.
const SAME_PLACE_M: f64 = 1.7;
/// The same where one of the two is a motorcycle or a bicycle, which is narrower.
const BY_A_RIDER_M: f64 = 1.35;
/// The farthest a car may move in one tick, in metres: the quickest goes
/// 0.3 m.
const STEP_MOST_M: f64 = 0.5;
/// The longest anyone may stand first in line at a sign, in seconds.
const WAIT_MOST_S: f64 = 60.0;

/// The least of its new way that is to the side of its old one for a car to have turned,
/// 0 to 1.
const TURNED: f32 = 0.5;

/// What the check of junctions measured.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct JunctionReport {
    /// How many traffic lights stood.
    pub lights: usize,
    /// The most cars that stood at stop lines at one time.
    pub at_line_most: usize,
    /// How many times a car went across a junction.
    pub crossed: u32,
    /// How many of those had stopped at a sign first.
    pub let_go: u32,
    /// The longest anyone stood first in line at a sign, in seconds.
    pub longest_wait_s: f64,
    /// The farthest a car moved in one tick, in metres.
    pub largest_step_m: f64,
    /// For how many car-ticks, of all, two cars were in the same place.
    pub overlaps: (u32, u32),
    /// How many turned left from a lane of their own, and how many of them by a green arrow.
    pub from_left_lane: (u32, u32),
    /// How many times a driver moved over into the lane beside theirs.
    pub moved_over: u32,
    /// How many cars signalled a turn and then turned that way, and how many turned the
    /// other.
    pub signalled: (u32, u32),
    /// How many frames the session took.
    pub frames: u32,
}

fn traffic(session: &Session) -> TrafficWatch {
    session.watched()
}

/// Runs the junctions of a coast with the rule `traffic.junctions` as given.
fn watch(
    physics: Box<dyn PhysicsPort>,
    coast: Coast,
    minded: f64,
) -> Result<JunctionReport, String> {
    let mut session = Session::start(physics, coast, |config| {
        config.set_local_hour(12.0);
        for (rule, value) in [
            ("time.fixed_hour", 12.0),
            ("traffic.density", 3.0),
            ("traffic.junctions", minded),
        ] {
            let _ = config.rules.set(rule, value);
        }
    })?;
    session.until("standing on the ground", 20.0, |m| {
        m.activity == PlayerActivity::OnFoot
    })?;
    session.run("the roads filling", SETTLE_SECONDS)?;
    let mut report = JunctionReport {
        lights: 0,
        at_line_most: 0,
        crossed: 0,
        let_go: 0,
        longest_wait_s: 0.0,
        largest_step_m: 0.0,
        overlaps: (0, 0),
        from_left_lane: (0, 0),
        moved_over: 0,
        signalled: (0, 0),
        frames: 0,
    };
    let mut signalling: BTreeMap<NetId, [(bool, Transform); 2]> = BTreeMap::new();
    for _ in 0..(WATCH_SECONDS * RATE_HZ) as u32 {
        session.step()?;
        report.frames += 1;
        report.at_line_most = report.at_line_most.max(traffic(&session).at_line);
        let now = lock(&session.shared).signalling.clone();
        for (id, latest) in &now {
            let seen = signalling.entry(*id).or_insert([*latest; 2]);
            seen[1] = *latest;
        }
        signalling.retain(|id, [first, last]| {
            let still = now.contains_key(id);
            if !still {
                let ahead = last.1.rotation.rotate(Vec3::Z * -1.0);
                let to_right = ahead.dot(first.1.rotation.rotate(Vec3::X));
                // One that went out of sight on its way has not turned.
                if to_right.abs() > TURNED {
                    let as_told = (to_right > 0.0) == first.0;
                    report.signalled.0 += u32::from(as_told);
                    report.signalled.1 += u32::from(!as_told);
                }
            }
            still
        });
        let (cars, riders) = (session.traffic(), session.on_two_wheels());
        report.overlaps.1 += cars.len() as u32;
        for (index, at) in cars.iter().enumerate() {
            let meets = cars.iter().skip(index + 1).any(|other| {
                let is_narrow = riders.contains(at) || riders.contains(other);
                let near_m = if is_narrow {
                    BY_A_RIDER_M
                } else {
                    SAME_PLACE_M
                };
                (at.0 - other.0).hypot(at.1 - other.1) < near_m
            });
            report.overlaps.0 += u32::from(meets);
        }
    }
    let now = traffic(&session);
    report.lights = now.lights;
    report.crossed = now.crossed;
    report.let_go = now.let_go;
    report.longest_wait_s = now.longest_wait_s;
    report.from_left_lane = (now.from_left_lane, now.by_arrow);
    report.moved_over = now.moved_over;
    report.largest_step_m = now.largest_step_m;
    Ok(report)
}

/// Watches traffic at junctions on the adapter `physics` makes and reports
/// how it went, or says what went wrong.
pub fn check_junctions(
    physics: impl Fn() -> Box<dyn PhysicsPort>,
) -> Result<JunctionReport, String> {
    let report = watch(physics(), Coast::with_crossroads()?, 1.0)?;
    expect(report.at_line_most >= 2 && report.let_go >= 5, || {
        format!("nobody stopped at the lines: {report:?}")
    })?;
    expect(report.moved_over >= 1, || {
        format!("nobody passed anyone on the road with two lanes: {report:?}")
    })?;
    flows(report)
}

/// The same where whoever turns left has a lane and an arrow for it.
pub fn check_left_lanes(
    physics: impl Fn() -> Box<dyn PhysicsPort>,
) -> Result<JunctionReport, String> {
    let report = watch(physics(), Coast::with_left_lanes()?, 1.0)?;
    let (from_lane, by_arrow) = report.from_left_lane;
    expect(by_arrow >= 1 && from_lane > by_arrow, || {
        format!("they turn left by the arrow alone, or never by it: {report:?}")
    })?;
    flows(report)
}

/// What is asked of every junction with lights.
fn flows(report: JunctionReport) -> Result<JunctionReport, String> {
    expect(report.lights == 4, || {
        format!("the crossing should have a light for each road: {report:?}")
    })?;
    expect(report.crossed >= 40, || {
        format!("the traffic did not flow: {report:?}")
    })?;
    expect(report.longest_wait_s < WAIT_MOST_S, || {
        format!("someone waited at a sign too long: {report:?}")
    })?;
    expect(report.largest_step_m < STEP_MOST_M, || {
        format!("a car jumped: {report:?}")
    })?;
    expect(report.signalled.0 >= 5 && report.signalled.1 == 0, || {
        format!("cars do not turn the way they signal: {report:?}")
    })?;
    expect(report.overlaps.0 == 0, || {
        format!("cars drove through one another: {report:?}")
    })?;
    Ok(report)
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_null::NullPhysics;

    #[test]
    fn traffic_stops_at_the_lines_and_goes_in_turn() {
        let report = check_junctions(|| Box::new(NullPhysics::new())).unwrap();
        assert!(report.crossed > 0, "{report:?}");
        assert!(report.crossed > 0, "{report:?}");
    }

    #[test]
    fn whoever_turns_left_has_a_lane_and_an_arrow_for_it() {
        let report = check_left_lanes(|| Box::new(NullPhysics::new())).unwrap();
        assert!(report.crossed > 0, "{report:?}");
    }

    #[test]
    fn traffic_that_does_not_mind_junctions_has_no_lights() {
        let report = watch(
            Box::new(NullPhysics::new()),
            Coast::with_crossroads().unwrap(),
            0.0,
        )
        .unwrap();
        assert_eq!((report.lights, report.let_go), (0, 0), "{report:?}");
    }
}
