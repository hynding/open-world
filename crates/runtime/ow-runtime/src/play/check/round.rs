//! The headless check of drivers going round what stands in the road.
//!
//! The player walks out into the nearer lane of the made-up street and
//! stands there. The first car to come must stop short of them, wait,
//! pull out round them without touching them and drive on in its lane.
//! Then the player leaves their own car in that lane and walks away:
//! the cars that come must pull out round it as they come up to it,
//! not each stand behind it first. One person or one parked car must
//! not hold a street up.

use super::{Coast, Session, expect};
use crate::play::TrafficWatch;
use ow_port_physics::PhysicsPort;
use ow_session::PlayerActivity;

/// How far north of the start the middle of the nearer lane is, in
/// metres: the street's middle less a quarter of its width.
const LANE_NORTH_M: f64 = 12.25;
/// How long the player stands in the road for a car to go round them,
/// in seconds.
const STAND_SECONDS: f64 = 120.0;
/// How near the middle of a car may come to the player, in metres:
/// half a car's width and half a person's, with a little to spare.
const NEAREST_ALLOWED_M: f64 = 1.5;
/// How far the player may be moved while they stand, in metres.
const MOVED_ALLOWED_M: f64 = 0.3;
/// How far the player walks from the car they leave in the road, in
/// metres: out of the way of the cars going round it.
const WALK_AWAY_M: f64 = 10.0;
/// How long they may take for that, how long each stride of it is, both in seconds, and how
/// little they come on in one, in metres, when something holds them.
const WALK_SECONDS: f64 = 20.0;
const STRIDE_SECONDS: f64 = 0.25;
const HELD_BELOW_M: f64 = 0.1;
/// How long the street is given once the car is left, before the cars
/// going round it are counted, in seconds.
const SETTLE_SECONDS: f64 = 20.0;
/// How long the car is left in the road, in seconds.
const PARKED_SECONDS: f64 = 120.0;
/// The longest two drivers may stand nose to nose beside it, in seconds.
const FACED_MOST_S: f64 = 15.0;
/// How many cars must go round the parked car in that time.
const PARKED_ROUNDED: u32 = 3;

/// How near a car that is on the wrong side of the road, going round
/// something, may come to one that comes the other way, in metres from
/// middle to middle.
const FACING_LEAST_M: f64 = 10.0;

/// What the check of drivers going round measured.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RoundReport {
    /// How long the player stood before a car had gone round them and
    /// was back in its lane, in seconds.
    pub stood_s: f64,
    /// How many cars went round them in that time.
    pub rounded: u32,
    /// The nearest the middle of any car came to the player, in metres.
    pub nearest_m: f64,
    /// How far the player was moved while standing, in metres.
    pub moved_m: f64,
    /// How many cars went round the car the player left in the road.
    pub parked_rounded: u32,
    /// How many of those stood and waited behind it first.
    pub parked_waited: u32,
    /// How many frames the session took.
    pub frames: u32,
}

fn traffic(session: &Session) -> TrafficWatch {
    session.watched()
}

/// Stands a player in the road on the adapter `physics` and reports how
/// the traffic went round them, or says what went wrong.
pub fn check_round(physics: Box<dyn PhysicsPort>) -> Result<RoundReport, String> {
    let mut session = Session::start(physics, Coast::with_town()?, |config| {
        config.set_local_hour(12.0);
        let _ = config.rules.set("traffic.density", 4.0);
        // Nobody drives off from the kerb right where the road is blocked.
        let _ = config.rules.set("traffic.sets_off_every_s", 0.0);
        let _ = config.rules.set("conflict.enabled", 0.0);
    })?;
    session.until("standing on the ground", 20.0, |m| {
        m.activity == PlayerActivity::OnFoot
    })?;
    session.run("the town settling", 1.0)?;
    session.set(|input| {
        input.forward = 1.0;
        input.heading_rad = 0.0;
    });
    session.until("walking out into the road", 20.0, |m| {
        m.north_m >= LANE_NORTH_M
    })?;
    session.set(|input| input.forward = 0.0);
    session.run("coming to a stop", 1.0)?;
    let stood = session.until("standing in the road", 5.0, |m| m.speed_m_s < 0.05)?;

    let mut nearest_m = f64::INFINITY;
    let mut moved_m = 0.0_f64;
    let mut stood_s = 0.0;
    let frames = (STAND_SECONDS * super::RATE_HZ) as u32;
    for frame in 0..frames {
        let Some(moment) = session.step()? else {
            continue;
        };
        moved_m = moved_m.max(moment.distance_m(&stood));
        for (east, north) in session.traffic() {
            nearest_m = nearest_m.min((east - moment.east_m).hypot(north - moment.north_m));
        }
        stood_s = f64::from(frame + 1) / super::RATE_HZ;
        if traffic(&session).rounded >= 1 {
            break;
        }
    }
    let watch = traffic(&session);
    expect(watch.rounded >= 1, || {
        format!(
            "no car went round the player in {STAND_SECONDS} s; the nearest came to {nearest_m:.1} m: {watch:?}"
        )
    })?;
    expect(nearest_m >= NEAREST_ALLOWED_M, || {
        format!("a car's middle came {nearest_m:.2} m from the player it went round")
    })?;
    expect(nearest_m < 8.0, || {
        format!("the car that went round was never nearer than {nearest_m:.1} m: it had no need to")
    })?;
    expect(moved_m <= MOVED_ALLOWED_M, || {
        format!("the player was moved {moved_m:.2} m while standing in the road")
    })?;
    expect(watch.waited >= 1, || {
        format!("the car that went round the player never stood and waited for them: {watch:?}")
    })?;

    // Back to the car, into the lane with it, out and away to the south.
    let (parked_rounded, parked_waited) = parked(&mut session)?;
    Ok(RoundReport {
        stood_s,
        rounded: watch.rounded,
        nearest_m,
        moved_m,
        parked_rounded,
        parked_waited,
        frames: session.frames,
    })
}

/// Walks the player to their car, which stands south of the street, and has
/// them get in.
pub(super) fn into_the_car(session: &mut Session) -> Result<(), String> {
    use PlayerActivity::Driving;
    // The car stands 3.5 m east and 7 m north of the start.
    for _ in 0..(30.0 * super::RATE_HZ) as u32 {
        let Some(moment) = session.step()? else {
            continue;
        };
        let (east, north) = (3.5 - moment.east_m, 7.0 - moment.north_m);
        if east.hypot(north) < 2.5 {
            break;
        }
        let heading = east.atan2(north);
        session.set(|input| {
            input.forward = 1.0;
            input.heading_rad = heading as f32;
        });
    }
    session.set(|input| {
        input.forward = 0.0;
        input.use_presses += 1;
    });
    session
        .until("getting into the car", 2.0, |m| m.activity == Driving)
        .map(|_| ())
}

/// Walks the player south to `to_north_m`, a step aside at a time wherever the nose of a car
/// that has stopped right beside theirs is in the way.
fn walk_away(session: &mut Session, to_north_m: f64) -> Result<(), String> {
    let mut before_m = f64::INFINITY;
    let mut is_held = false;
    for _ in 0..(WALK_SECONDS / STRIDE_SECONDS) as u32 {
        session.set(|input| {
            input.forward = 1.0;
            input.heading_rad = if is_held {
                std::f32::consts::FRAC_PI_2
            } else {
                std::f32::consts::PI
            };
        });
        let now = session.run("walking away from the car", STRIDE_SECONDS)?;
        if now.north_m <= to_north_m {
            return Ok(());
        }
        is_held = !is_held && before_m - now.north_m < HELD_BELOW_M;
        before_m = now.north_m;
    }
    Err(format!(
        "the player had not walked away from the car within {WALK_SECONDS} s"
    ))
}

/// Leaves the player's car in the nearer lane and counts the cars that
/// go round it, and those of them that stood behind it first.
fn parked(session: &mut Session) -> Result<(u32, u32), String> {
    use PlayerActivity::OnFoot;
    into_the_car(session)?;
    // North into the lane, steering by the car's own course.
    let mut course = 0.0_f64;
    let mut in_lane = false;
    for _ in 0..(30.0 * super::RATE_HZ) as u32 {
        let Some(moment) = session.step()? else {
            continue;
        };
        if let Some(now) = moment.course_rad {
            course = now;
        }
        if moment.north_m >= LANE_NORTH_M - 0.5 {
            in_lane = true;
            break;
        }
        let turn = ow_math::wrap_angle(-course);
        session.set(|input| {
            input.right = (turn * 2.0).clamp(-1.0, 1.0) as f32;
            input.forward = if moment.speed_m_s < 3.0 { 1.0 } else { 0.0 };
        });
    }
    expect(in_lane, || {
        "the car was not driven into the lane".to_string()
    })?;
    session.set(|input| {
        input.right = 0.0;
        input.forward = 0.0;
        input.jump = true;
    });
    let left = session.until("stopping the car in the lane", 10.0, |m| m.speed_m_s < 0.1)?;
    session.set(|input| {
        input.jump = false;
        input.use_presses += 1;
    });
    session.until("getting out", 2.0, |m| m.activity == OnFoot)?;
    walk_away(session, left.north_m - WALK_AWAY_M)?;
    session.set(|input| input.forward = 0.0);
    // Whoever was held up while the car was driven in gets away first.
    session.run("the street settling", SETTLE_SECONDS)?;

    let before = traffic(session);
    for _ in 0..(PARKED_SECONDS * super::RATE_HZ) as u32 {
        session.step()?;
    }
    let after = traffic(session);
    let (rounded, waited) = (after.rounded - before.rounded, after.waited - before.waited);
    expect(after.longest_faced_s < FACED_MOST_S, || {
        format!("two drivers stood nose to nose beside the parked car: {after:?}")
    })?;
    expect(rounded >= PARKED_ROUNDED, || {
        format!(
            "only {rounded} cars went round the car left at {:.1} m north in {PARKED_SECONDS} s: {after:?}",
            left.north_m
        )
    })?;
    expect(after.struck == before.struck, || {
        format!("a car going round the parked car ran into it: {after:?}")
    })?;
    let facing_m = after.nearest_facing_m.unwrap_or(f64::INFINITY);
    expect(facing_m >= FACING_LEAST_M, || {
        format!("a car on the wrong side of the road met one {facing_m:.1} m ahead: {after:?}")
    })?;
    // A car coming the other way can still make a driver wait a moment.
    expect(waited < rounded, || {
        format!("all {rounded} cars that went round the parked car stood behind it first")
    })?;
    Ok((rounded, waited))
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_null::NullPhysics;

    #[test]
    fn a_driver_goes_round_someone_standing_in_the_road() {
        let report = check_round(Box::new(NullPhysics::new())).unwrap();
        assert!(report.rounded >= 1, "{report:?}");
        assert!(report.parked_rounded >= 3, "{report:?}");
    }
}
