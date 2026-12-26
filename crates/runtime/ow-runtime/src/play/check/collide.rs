//! The headless check of crashes with cars in traffic.
//!
//! The player drives at the nearest car on the made-up street until
//! they run into it. Their own car must be slowed and damaged; the car
//! in traffic must stop where it is, and either drive on after a while
//! or, if it is a wreck, stand until it is towed; and someone must call
//! the police.

use super::{Coast, Moment, STREET_NORTH_M, Session, expect};
use crate::play::{LawWatch, TrafficWatch};
use ow_port_physics::PhysicsPort;
use ow_session::PlayerActivity;

/// The speed the player drives at, in metres per second.
const DRIVE_AT_M_S: f64 = 12.0;
/// The player turns onto the street once they are this near its middle, in
/// metres: far enough out from between the cars parked along it.
const ONTO_THE_STREET_M: f64 = 4.5;
/// How fast they drive while they have far to turn, in metres per second.
const TURN_AT_M_S: f64 = 4.0;
/// How much is far to turn, in radians.
const FAR_TO_TURN_RAD: f64 = 0.5;
/// They keep to the road until a car is this near, in metres, and aim for a
/// point on it this far ahead.
const KEEP_TO_ROAD_M: f64 = 14.0;
/// How long the player is given to find a car to run into, in seconds.
const HUNT_SECONDS: f64 = 90.0;
/// How long a driver who has been run into sits, in seconds: shorter
/// than as shipped, to keep the check short.
const STOPPED_S: f64 = 8.0;
/// How long a wreck stands, in seconds: shorter than as shipped.
const CLEARED_S: f64 = 12.0;

/// What the check of crashes with traffic measured.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CollideReport {
    /// The closing speed of the crash, in metres per second.
    pub closing_m_s: f64,
    /// The share of its strength the player's car lost.
    pub car_lost: f64,
    /// Whether the car in traffic was left a wreck.
    pub wreck: bool,
    /// How far the car in traffic moved while it was stopped, in metres.
    pub moved_while_stopped_m: f64,
    /// How many frames the session took.
    pub frames: u32,
}

pub(super) fn traffic(session: &Session) -> TrafficWatch {
    session
        .simulation
        .server()
        .and_then(|server| server.world().resource::<TrafficWatch>())
        .copied()
        .unwrap_or_default()
}

/// Where the car last run into is, in metres east and north of the start.
fn struck_at(session: &Session) -> Option<(f64, f64)> {
    traffic(session).last_struck.map(|place| {
        let local = session.frame.to_local(place.to_ecef());
        (local.x, -local.z)
    })
}

/// Runs a car into traffic twice on the adapters `physics` makes, once
/// with the rules as shipped and once with rules under which any crash
/// leaves a wreck, and reports the first, or says what went wrong.
pub fn check_collide(physics: impl Fn() -> Box<dyn PhysicsPort>) -> Result<CollideReport, String> {
    let report = crash(physics(), None)?;
    let wrecked = crash(physics(), Some(0.999))?;
    expect(wrecked.wreck, || {
        format!("a crash did not leave a wreck under rules that say it must: {wrecked:?}")
    })?;
    Ok(report)
}

/// Has the player get into their car, drive onto the street and run into the
/// nearest thing in traffic, and then let go of the controls with the brake on.
/// Returns how they were just before.
pub(super) fn run_into_traffic(session: &mut Session) -> Result<Moment, String> {
    use PlayerActivity::{Driving, OnFoot};
    let stood = session.until("standing on the ground", 20.0, |m| m.activity == OnFoot)?;
    session.run("the town settling", 1.0)?;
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

    // Between the parked cars onto the street, then at the nearest car on it.
    let mut course = 0.0_f64;
    let mut on_the_street = false;
    let mut before = None;
    for _ in 0..(HUNT_SECONDS * super::RATE_HZ) as u32 {
        let Some(moment) = session.step()? else {
            continue;
        };
        if let Some(now) = moment.course_rad {
            course = now;
        }
        if traffic(session).struck > 0 {
            break;
        }
        before = Some(moment);
        let nearest = session
            .traffic()
            .into_iter()
            .map(|(east, north)| (east - moment.east_m, north - moment.north_m))
            .min_by(|a, b| a.0.hypot(a.1).total_cmp(&b.0.hypot(b.1)));
        let Some((east, north)) = nearest else {
            continue;
        };
        on_the_street |= moment.north_m > STREET_NORTH_M - ONTO_THE_STREET_M;
        let toward = if !on_the_street {
            0.0
        } else if east.hypot(north) > KEEP_TO_ROAD_M {
            (KEEP_TO_ROAD_M * east.signum()).atan2(STREET_NORTH_M - moment.north_m)
        } else {
            east.atan2(north)
        };
        let turn = ow_math::wrap_angle(toward - course);
        let drive_at_m_s = if on_the_street && turn.abs() < FAR_TO_TURN_RAD {
            DRIVE_AT_M_S
        } else {
            TURN_AT_M_S
        };
        session.set(|input| {
            input.right = (turn * 2.0).clamp(-1.0, 1.0) as f32;
            input.forward = if moment.speed_m_s < drive_at_m_s {
                1.0
            } else {
                0.0
            };
        });
    }
    session.set(|input| {
        input.right = 0.0;
        input.forward = 0.0;
        input.jump = true;
    });
    let hit = traffic(session);
    expect(hit.struck == 1, || {
        format!("nothing in traffic was run into in {HUNT_SECONDS} s: {hit:?}")
    })?;
    before.ok_or_else(|| "the session never began".to_owned())
}

/// One crash. `wreck_below` replaces the rule of that name.
fn crash(physics: Box<dyn PhysicsPort>, wreck_below: Option<f64>) -> Result<CollideReport, String> {
    let mut session = Session::start(physics, Coast::with_town()?, |config| {
        config.set_local_hour(12.0);
        let _ = config.rules.set("traffic.density", 4.0);
        let _ = config.rules.set("traffic.stopped_after_crash_s", STOPPED_S);
        let _ = config.rules.set("traffic.wreck_cleared_s", CLEARED_S);
        // Nobody to knock down on the way.
        let _ = config.rules.set("conflict.enabled", 0.0);
        if let Some(share) = wreck_below {
            let _ = config.rules.set("traffic.wreck_below", share);
        }
    })?;
    let before = run_into_traffic(&mut session)?;
    let hit = traffic(&session);
    expect(hit.last_closing_m_s >= 1.5, || {
        format!("a crash at {:.1} m/s was counted", hit.last_closing_m_s)
    })?;
    let after = session.run("the crash", 0.2)?;
    expect(after.speed_m_s < before.speed_m_s - 0.4, || {
        format!("the crash did not slow the player's car: {before:?} then {after:?}")
    })?;
    let told = session.status().prompt;
    expect(told.contains("ran into"), || {
        format!("the driver was not told: {told:?}")
    })?;
    let wreck = hit.wrecks == 1;
    expect(wreck || hit.halted == 1, || {
        format!("the car that was run into is neither stopped nor a wreck: {hit:?}")
    })?;

    // It stands where it was struck.
    let stood_at = struck_at(&session).ok_or("the car that was run into has gone")?;
    session.run("the struck car standing", 3.0)?;
    let still_at = struck_at(&session).ok_or("the car that was run into has gone")?;
    let moved_while_stopped_m = (still_at.0 - stood_at.0).hypot(still_at.1 - stood_at.1);
    expect(moved_while_stopped_m < 0.05, || {
        format!("the car that was run into moved {moved_while_stopped_m:.2} m while stopped")
    })?;
    let law = session
        .simulation
        .server()
        .and_then(|server| server.world().resource::<LawWatch>())
        .cloned()
        .unwrap_or_default();
    expect(law.warnings == 1, || {
        format!("nobody called the police: {law:?}")
    })?;
    let car_lost = f64::from(session.status().vehicle_damage);
    expect(hit.last_closing_m_s < 6.0 || car_lost > 0.0, || {
        format!(
            "a crash at {:.1} m/s left the player's car unmarked",
            hit.last_closing_m_s
        )
    })?;

    // Out of its way, so that it can drive on: back off the street.
    session.set(|input| {
        input.jump = false;
        input.forward = -1.0;
    });
    session.run("backing away", 6.0)?;
    session.set(|input| {
        input.forward = 0.0;
        input.jump = true;
    });
    // Backing away may have run into another car: every one that was
    // struck is waited for.
    let waits = ((STOPPED_S + CLEARED_S) * 3.0 * super::RATE_HZ) as u32;
    for _ in 0..waits {
        session.step()?;
        let now = traffic(&session);
        if now.halted == 0 && now.wrecks == 0 {
            break;
        }
    }
    let settled = traffic(&session);
    expect(settled.halted == 0 && settled.wrecks == 0, || {
        format!("the cars that were run into never drove on or were towed: {settled:?}")
    })?;
    if wreck {
        expect(settled.towed >= 1, || {
            format!("the wreck was not towed away: {settled:?}")
        })?;
    } else if settled.struck == 1 {
        session.run("the driver driving on", 3.0)?;
        if let Some(now_at) = struck_at(&session) {
            let moved = (now_at.0 - stood_at.0).hypot(now_at.1 - stood_at.1);
            expect(moved > 1.0, || {
                format!("the driver is no longer stopped but moved only {moved:.2} m")
            })?;
        }
    }

    Ok(CollideReport {
        closing_m_s: hit.last_closing_m_s,
        car_lost,
        wreck,
        moved_while_stopped_m,
        frames: session.frames,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_null::NullPhysics;

    #[test]
    fn a_car_run_into_in_traffic_stops_and_the_police_are_called() {
        let report = check_collide(|| Box::new(NullPhysics::new())).unwrap();
        assert!(report.closing_m_s >= 1.5, "{report:?}");
    }
}
