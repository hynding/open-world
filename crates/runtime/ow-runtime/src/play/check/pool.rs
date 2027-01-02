//! The headless check of swimming pools.
//!
//! A player runs over the edge of a pool, falls in and swims across it. On an engine
//! with something to hold on to they climb out over the far side and walk on.

use super::traversal::walk_to;
use super::{Coast, Session, coast_height_m, expect, pool_level_m};
use ow_port_physics::PhysicsPort;
use ow_session::PlayerActivity::{OnFoot, Swimming};

/// How far north of the start the pool begins, in metres.
const POOL_NORTH_M: f64 = 10.0;
/// How large it is from west to east and from south to north, in metres.
const POOL_M: (f64, f64) = (8.0, 14.0);
/// How far in the player stops going forward, in metres. The water takes a few more to
/// stop them.
const IN_M: f64 = 3.0;
/// How deep it is, in metres.
const DEEP_M: f64 = 2.0;
/// The longest any part of it may take, in seconds.
const WITHIN_S: f64 = 40.0;
/// How far from a height someone may be, in metres.
const HEIGHT_SLACK_M: f64 = 0.4;

/// What the check of swimming pools measured.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PoolReport {
    /// How far below the water the swimmer's feet hung, in metres.
    pub feet_under_m: f64,
    /// Whether they climbed out again. On an engine without solid things there is no
    /// side to climb over.
    pub climbed_out: bool,
    /// How many frames the session took.
    pub frames: u32,
}

/// Swims through a pool on `physics` and reports how it went, or says what went wrong.
pub fn check_pool(physics: impl Fn() -> Box<dyn PhysicsPort>) -> Result<PoolReport, String> {
    let solid = physics().capabilities().collisions;
    let mut coast = Coast::new()?;
    coast.dig_pool(POOL_NORTH_M, POOL_M, DEEP_M);
    let far_m = POOL_NORTH_M + POOL_M.1;
    let water_m = pool_level_m(POOL_NORTH_M, far_m);
    let mut session = Session::start(physics(), coast, |config| {
        for (rule, value) in [
            ("traffic.density", 0.0),
            ("traffic.parked_share", 0.0),
            ("ecology.plants", 0.0),
        ] {
            let _ = config.rules.set(rule, value);
        }
    })?;
    session.until("standing on the ground", 20.0, |m| m.activity == OnFoot)?;
    let within = (0.0, POOL_NORTH_M + IN_M);
    walk_to(&mut session, "running into the pool", within, 0.6, WITHIN_S)?;
    session.set(|input| input.forward = 0.0);
    let afloat = session.run("floating", 3.0)?;
    expect(afloat.activity == Swimming, || {
        format!("not swimming in the pool: {afloat:?}")
    })?;
    let feet_under_m = water_m - afloat.height_m;
    expect((1.0..DEEP_M).contains(&feet_under_m), || {
        format!("not afloat in water at {water_m:.2} m: {afloat:?}")
    })?;
    if solid {
        session.set(|input| {
            input.forward = 1.0;
            input.heading_rad = 0.0;
        });
        session.run("swimming to the far side", 12.0)?;
        session.set(|input| input.jump = true);
        session.until("climbing out", WITHIN_S, |m| m.north_m > far_m + 2.0)?;
        session.set(|input| {
            input.forward = 0.0;
            input.jump = false;
        });
        let out = session.run("standing beside the pool", 2.0)?;
        expect(
            out.activity == OnFoot
                && (out.height_m - coast_height_m(out.north_m)).abs() < HEIGHT_SLACK_M,
            || format!("not on the ground beside the pool: {out:?}"),
        )?;
    }
    Ok(PoolReport {
        feet_under_m,
        climbed_out: solid,
        frames: session.frames,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn whoever_walks_into_a_pool_swims_in_it() {
        let report = check_pool(|| Box::new(ow_null::NullPhysics::new())).unwrap();
        assert!(
            !report.climbed_out && report.feet_under_m > 1.0,
            "{report:?}"
        );
    }
}
