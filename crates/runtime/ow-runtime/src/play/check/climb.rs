//! The headless check of climbing.
//!
//! A player walks up to a wall taller than they are and jumps: they pull
//! themselves up its edge and stand on it. A low wall is gone over in one move,
//! as is a fence, and nobody climbs a wall out of reach. With the rule at
//! nothing nobody climbs at all.

use super::traversal::walk_to;
use super::{Coast, HOUSE_EAST_M, HOUSE_HALF_DEPTH_M, HOUSE_NORTH_M, Session, expect};
use ow_port_physics::PhysicsPort;
use ow_session::{PlayerActivity, StandIn};

/// The heights the house is tried at, in metres: climbed, vaulted and out of
/// reach.
const HEIGHTS_M: [(f32, Option<StandIn>); 3] = [
    (2.1, Some(StandIn::Climbing)),
    (0.95, Some(StandIn::Vaulting)),
    (3.6, None),
];
/// How far before the wall the player stands, in metres.
const BEFORE_M: f64 = 0.8;
/// Where the fence runs, in metres north of the start.
const FENCE_NORTH_M: f64 = 25.0;

/// What the check of climbing measured.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ClimbReport {
    /// How high over the ground the player stood on the wall, in metres.
    pub stood_m: f64,
    /// How long going up it took, in seconds.
    pub took_s: f64,
    /// How many frames the sessions took.
    pub frames: u32,
}

/// Runs at what is ahead to the north with the jump control pressed once.
/// Returns how the player was drawn on the way, for how long they were
/// climbing in seconds, and how much higher they stood at the end in metres.
pub(super) fn goes_at_it(session: &mut Session) -> Result<(Option<StandIn>, f64, f64), String> {
    let before = session.run("standing before it", 0.5)?;
    session.set(|input| {
        input.heading_rad = 0.0;
        input.forward = 1.0;
        input.jump = true;
    });
    let (mut drawn, mut steps) = (None, 0_u32);
    let mut last = before;
    for step in 0..(1.7 * super::RATE_HZ) as u32 {
        if step == 6 {
            session.set(|input| input.jump = false);
        }
        let Some(moment) = session.step()? else {
            continue;
        };
        if moment.activity == PlayerActivity::Climbing {
            drawn = moment.figure;
            steps += 1;
        } else if steps > 0 && moment.activity == PlayerActivity::OnFoot {
            // Up: no farther, or they run off the other side.
            session.set(|input| input.forward = 0.0);
        }
        last = moment;
    }
    session.set(|input| input.forward = 0.0);
    session.run("standing still", 0.5)?;
    let rose_m = last.height_m - before.height_m;
    Ok((drawn, f64::from(steps) / super::RATE_HZ, rose_m))
}

/// Has a player climb on `physics` and reports how it went, or says what went
/// wrong. Without solid walls there is nothing to climb, and only that is
/// looked at.
pub fn check_climb(physics: impl Fn() -> Box<dyn PhysicsPort>) -> Result<ClimbReport, String> {
    let is_solid = physics().capabilities().collisions;
    let mut report = ClimbReport {
        stood_m: 0.0,
        took_s: 0.0,
        frames: 0,
    };
    let start = |coast: Coast, reach_m: f64| {
        let mut session = Session::start(physics(), coast, |config| {
            let _ = config.rules.set("character.climb_reach_m", reach_m);
            let _ = config.rules.set("ecology.plants", 0.0);
        })?;
        session.until("standing on the ground", 20.0, |m| {
            m.activity == PlayerActivity::OnFoot
        })?;
        Ok::<Session, String>(session)
    };
    for (height_m, wanted) in HEIGHTS_M {
        for reach_m in [0.6, 0.0] {
            let wanted = wanted.filter(|_| is_solid && reach_m > 0.0);
            if wanted.is_none() && height_m < 2.0 {
                continue;
            }
            let mut coast = Coast::new()?;
            coast.house_height_m = height_m;
            let mut session = start(coast, reach_m)?;
            let wall_north_m = HOUSE_NORTH_M - HOUSE_HALF_DEPTH_M;
            let before = (HOUSE_EAST_M, wall_north_m - BEFORE_M);
            walk_to(&mut session, "walking to the wall", before, 0.35, 90.0)?;
            let (drawn, took_s, rose_m) = goes_at_it(&mut session)?;
            expect(drawn == wanted, || {
                format!("a wall of {height_m} m with a reach of {reach_m} m: drawn as {drawn:?}")
            })?;
            let up = wanted.is_some();
            expect(!up || (rose_m - f64::from(height_m)).abs() < 0.5, || {
                format!("not on the wall of {height_m} m but {rose_m:.2} m up")
            })?;
            expect(up || rose_m < 0.6, || {
                format!("{rose_m:.2} m up a wall of {height_m} m out of reach")
            })?;
            if wanted == Some(StandIn::Climbing) {
                (report.stood_m, report.took_s) = (rose_m, took_s);
            }
            report.frames += session.frames;
        }
    }
    if is_solid {
        let mut coast = Coast::new()?;
        coast.fence_north_m = Some(FENCE_NORTH_M);
        let mut session = start(coast, 0.6)?;
        let before = (0.0, FENCE_NORTH_M - BEFORE_M);
        walk_to(&mut session, "walking to the fence", before, 0.35, 90.0)?;
        let (drawn, _, _) = goes_at_it(&mut session)?;
        let beyond = session.run("standing beyond the fence", 0.5)?;
        expect(drawn.is_some(), || "nobody gets over the fence".to_owned())?;
        expect(beyond.north_m > FENCE_NORTH_M + 0.3, || {
            format!("still on this side of the fence: {beyond:?}")
        })?;
        expect(beyond.health > 0.99, || {
            format!("getting over the fence hurt: {beyond:?}")
        })?;
        report.frames += session.frames;
    }
    Ok(report)
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_null::NullPhysics;

    #[test]
    fn nobody_climbs_what_is_not_solid() {
        let report = check_climb(|| Box::new(NullPhysics::new())).unwrap();
        assert_eq!(report.stood_m, 0.0);
    }
}
