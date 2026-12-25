//! The headless check of a bridge: a street that runs up onto one, over a
//! motorway, and down again.
//!
//! Someone drives over it and must be carried by the deck all the way. Then
//! traffic runs on both roads: the cars on the street must go over at the
//! height of the deck, those on the motorway under it at speed and all one
//! way, and none may stop for what is on the other road.

use super::{BRIDGE_UP_M, Coast, RATE_HZ, Session, coast_height_m, expect, lock};
use ow_port_physics::PhysicsPort;
use ow_session::PlayerActivity::{Driving, OnFoot};

/// How long the traffic is watched, in seconds.
const WATCH_SECONDS: f64 = 90.0;
/// How long the roads are given to fill first, in seconds.
const SETTLE_SECONDS: f64 = 10.0;
/// The slowest the traffic on the motorway may go on the whole, in metres
/// per second.
const MOTORWAY_LEAST_M_S: f64 = 18.0;
/// How far from the crossing a car counts as at it, in metres.
const AT_CROSSING_M: f64 = 6.0;

/// The farthest a car may go in one tick, in metres.
const STEP_MOST_M: f64 = 1.0;
/// How far a car's own height may be from that of its road, in metres.
const HEIGHT_SLACK_M: f64 = 1.2;

/// What the check of bridges measured.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BridgeReport {
    /// How high above the ground the driver was in the middle of the
    /// bridge, in metres. `None` on an adapter without triangle meshes,
    /// where there is no deck.
    pub driven_at_m: Option<f64>,
    /// How many ticks cars in traffic spent on the bridge at the crossing.
    pub over: u32,
    /// How many ticks they spent under it there.
    pub under: u32,
    /// How many ticks a car spent at the crossing at neither height.
    pub between: u32,
    /// How fast the cars on the motorway went on the whole, in metres per
    /// second.
    pub motorway_m_s: f64,
    /// How many ticks a car on the motorway faced against the traffic.
    pub wrong_way: u32,
    /// How many frames the sessions took.
    pub frames: u32,
}

fn coast() -> Result<Coast, String> {
    let mut coast = Coast::new()?;
    coast.bridge = true;
    Ok(coast)
}

/// Drives over the bridge and returns how high above the ground its middle
/// was, in metres, with the frames that took.
fn drive_over(physics: Box<dyn PhysicsPort>) -> Result<(f64, u32), String> {
    let mut session = Session::start(physics, coast()?, |config| {
        let _ = config.rules.set("traffic.density", 0.0);
    })?;
    let stood = session.until("standing on the ground", 20.0, |m| m.activity == OnFoot)?;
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
    session.until("getting into the car", 1.0, |m| m.activity == Driving)?;
    session.set(|input| input.forward = 0.6);
    let (_, middle_m) = super::BRIDGE_MIDDLE_M;
    let middle = session.until("driving up onto the bridge", 60.0, |m| {
        m.north_m >= middle_m
    })?;
    let up_m = middle.height_m - coast_height_m(middle.north_m);
    expect(up_m > BRIDGE_UP_M - 0.5, || {
        format!("the car is {up_m:.1} m above the ground in the middle of the bridge")
    })?;
    let after = session.until("driving down off the bridge", 60.0, |m| {
        m.north_m >= super::BRIDGE_ENDS_M + 5.0
    })?;
    expect(after.clearance_m < 2.0, || {
        format!("the car should be back on the ground: {after:?}")
    })?;
    Ok((up_m, session.frames))
}

/// Drives over a bridge and watches traffic over and under it, on the
/// adapter `physics` makes, and reports how it went or what went wrong.
pub fn check_bridge(physics: impl Fn() -> Box<dyn PhysicsPort>) -> Result<BridgeReport, String> {
    let mut report = BridgeReport {
        driven_at_m: None,
        over: 0,
        under: 0,
        between: 0,
        motorway_m_s: 0.0,
        wrong_way: 0,
        frames: 0,
    };
    if physics().capabilities().triangle_meshes {
        let (up_m, frames) = drive_over(physics())?;
        report.driven_at_m = Some(up_m);
        report.frames += frames;
    }

    let mut session = Session::start(physics(), coast()?, |config| {
        config.set_local_hour(12.0);
        for (rule, value) in [("time.fixed_hour", 12.0), ("traffic.density", 2.0)] {
            let _ = config.rules.set(rule, value);
        }
    })?;
    session.until("standing on the ground", 20.0, |m| m.activity == OnFoot)?;
    session.run("the roads filling", SETTLE_SECONDS)?;
    let (middle_east_m, middle_north_m) = super::BRIDGE_MIDDLE_M;
    let (mut moved_m, mut moves) = (0.0, 0_u32);
    let mut before: Vec<(f64, f64)> = Vec::new();
    for _ in 0..(WATCH_SECONDS * RATE_HZ) as u32 {
        session.step()?;
        let cars = lock(&session.shared).traffic.clone();
        let mut on_motorway = Vec::new();
        for place in cars {
            let local = session.frame.to_local(place.to_ecef());
            let (east_m, north_m) = (local.x - middle_east_m, -local.z - middle_north_m);
            let up_m = place.height_m - coast_height_m(north_m + middle_north_m);
            if north_m.abs() < 10.0 && up_m < BRIDGE_UP_M * 0.5 {
                // Where the same car was a tick ago.
                let was = before.iter().find(|(was_east_m, was_north_m)| {
                    (east_m - was_east_m).abs() < STEP_MOST_M && (north_m - was_north_m).abs() < 0.2
                });
                if let Some((was_east_m, _)) = was {
                    moved_m += east_m - was_east_m;
                    moves += 1;
                    report.wrong_way += u32::from(east_m < *was_east_m - 0.01);
                }
                on_motorway.push((east_m, north_m));
            }
            if east_m.abs() > AT_CROSSING_M || north_m.abs() > AT_CROSSING_M {
                continue;
            }
            if (up_m - BRIDGE_UP_M).abs() < HEIGHT_SLACK_M {
                report.over += 1;
            } else if up_m.abs() < HEIGHT_SLACK_M {
                report.under += 1;
            } else {
                report.between += 1;
            }
        }
        before = on_motorway;
    }
    report.frames += session.frames;
    report.motorway_m_s = moved_m * RATE_HZ / f64::from(moves.max(1));
    expect(report.over > 0 && report.under > 0, || {
        format!("cars should go over and under the bridge: {report:?}")
    })?;
    expect(report.between == 0, || {
        format!("a car was between the two roads: {report:?}")
    })?;
    expect(report.wrong_way == 0, || {
        format!("a car went the wrong way on the motorway: {report:?}")
    })?;
    expect(report.motorway_m_s > MOTORWAY_LEAST_M_S, || {
        format!("the motorway is too slow: {report:?}")
    })?;
    Ok(report)
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_null::NullPhysics;

    #[test]
    fn traffic_goes_over_and_under_a_bridge() {
        let report = check_bridge(|| Box::new(NullPhysics::new())).unwrap();
        assert!(report.over > 0 && report.under > 0, "{report:?}");
    }
}
