//! The headless check of the seaplane.
//!
//! A player swims out to the seaplane moored with the boats, takes off from the
//! water, comes down on it again and steps off a float into the sea.

use super::traversal::{drawn_as, walk_to};
use super::{Coast, Session, expect};
use ow_port_physics::PhysicsPort;
use ow_session::{PlayerActivity, StandIn};

/// Where the seaplane is moored in the made-up sea, in metres east and north of the
/// start.
const MOORED_AT_M: (f64, f64) = (-34.0, -80.0);
/// How far around the start the world reaches, in tiles: over the water it flies above.
const RINGS: u32 = 8;
/// How high it climbs before it comes down again, in metres.
const CLIMBS_M: f64 = 25.0;
/// From how high over the water it is held off, in metres.
const FLARES_FROM_M: f64 = 5.0;

/// How fast it comes in, in metres per second, and how often it is looked at on the way
/// down, ten times a second.
const APPROACH_M_S: f64 = 38.0;
const DESCENT_LOOKS: u32 = 900;

/// What the check of the seaplane measured.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SeaplaneReport {
    /// How far it ran over the water before it flew, in metres.
    pub takeoff_run_m: f64,
    /// How fast it still went when it was down again, in metres per second.
    pub landed_at_m_s: f64,
}

/// Flies the seaplane on `physics` and reports what happened, or says what went wrong.
pub fn check_seaplane(physics: Box<dyn PhysicsPort>) -> Result<SeaplaneReport, String> {
    use PlayerActivity::{Flying, OnFoot, Swimming};
    let mut session = Session::start(physics, Coast::reaching(RINGS)?, |_| {})?;
    session.until("standing on the ground", 20.0, |m| m.activity == OnFoot)?;
    let (east_m, north_m) = MOORED_AT_M;
    let beside = (east_m, north_m + 3.0);
    walk_to(
        &mut session,
        "swimming out to the seaplane",
        beside,
        2.0,
        240.0,
    )?;
    session.set(|input| input.use_presses += 1);
    let aboard = session.until("getting into the seaplane", 3.0, |m| m.activity == Flying)?;
    drawn_as(&aboard, StandIn::Seaplane)?;
    session.run("sitting still on the water", 2.0)?;

    session.set(|input| (input.forward, input.jump) = (1.0, true));
    let airborne = session.until("taking off from the water", 60.0, |m| m.above_m > 2.0)?;
    let takeoff_run_m = airborne.distance_m(&aboard);
    expect((60.0..700.0).contains(&takeoff_run_m), || {
        format!("the run over the water was {takeoff_run_m} m: {airborne:?}")
    })?;
    session.until("climbing a little", 60.0, |m| m.above_m > CLIMBS_M)?;
    // Down at a steady speed, and slower near the water.
    let mut flying = session.run("levelling off", 0.1)?;
    for _ in 0..DESCENT_LOOKS {
        if flying.above_m < 0.05 {
            break;
        }
        let sinks_m_s = if flying.above_m < FLARES_FROM_M {
            1.0
        } else {
            3.0
        };
        let climbs = flying.climb_m_s + sinks_m_s;
        session.set(|input| {
            (input.jump, input.crouch) = (climbs < -0.3, climbs > 0.6);
            input.forward = if flying.speed_m_s < APPROACH_M_S {
                1.0
            } else {
                -1.0
            };
        });
        flying = session.run("coming down", 0.1)?;
    }
    let down = flying;
    expect(down.above_m < 0.05 && down.health > 0.99, || {
        format!("it did not come down on the water: {down:?}")
    })?;
    session.set(|input| {
        (input.jump, input.crouch) = (false, false);
        input.forward = -1.0;
    });
    let still = session.until("slowing down on the water", 120.0, |m| m.speed_m_s < 0.5)?;
    expect(still.activity == Flying && still.health > 0.99, || {
        format!("it did not stay whole on the water: {still:?}")
    })?;
    session.set(|input| (input.forward, input.use_presses) = (0.0, input.use_presses + 1));
    session.until("stepping off a float", 5.0, |m| m.activity == Swimming)?;
    Ok(SeaplaneReport {
        takeoff_run_m,
        landed_at_m_s: down.speed_m_s,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_null::NullPhysics;

    #[test]
    fn a_seaplane_flies_from_the_water_and_back_on_the_null_engine() {
        let report = check_seaplane(Box::new(NullPhysics::new())).unwrap();
        assert!(report.landed_at_m_s > 10.0, "{report:?}");
    }
}
