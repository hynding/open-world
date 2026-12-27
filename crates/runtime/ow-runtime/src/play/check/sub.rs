//! The headless check of the submersible.
//!
//! A player swims out past the boat to the submersible moored in deeper
//! water, gets in, takes it down to the sea floor, drives out just
//! above the bottom, backs up the slope of the beach until it grounds,
//! comes up and gets out. It must go under, must never go into the
//! floor, must keep its hatch shut under water, and must float again.

use super::traversal::{drawn_as, swim_round_the_boat, walk_to};
use super::{Coast, SEA_FLOOR_M, Session, coast_height_m, expect};
use ow_port_physics::PhysicsPort;
use ow_session::{PlayerActivity, StandIn};
use ow_vehicles::SubRules;

/// Where the submersible is moored in the made-up sea, in metres north
/// of the start: the nearest water deep enough to go under in.
const MOORED_NORTH_M: f64 = -100.0;

/// What the check of the submersible measured.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SubReport {
    /// How deep its middle went, in metres under the surface.
    pub deepest_m: f64,
    /// How fast it went over the bottom, in metres per second.
    pub speed_m_s: f64,
    /// The least water between its skids and the sea floor at any
    /// moment of the session, in metres.
    pub least_clearance_m: f64,
    /// How far it went out over the bottom, in metres.
    pub travelled_m: f64,
    /// How many frames the session took.
    pub frames: u32,
}

/// Dives the submersible on `physics` and reports what happened, or says
/// what went wrong.
pub fn check_sub(physics: Box<dyn PhysicsPort>) -> Result<SubReport, String> {
    use PlayerActivity::{OnFoot, Submerged, Swimming};
    let rules = SubRules::realistic();
    let half_m = rules.height_m * 0.5;
    let mut session = Session::start(physics, Coast::new()?, |_| {})?;
    session.until("standing on the ground", 20.0, |m| m.activity == OnFoot)?;
    swim_round_the_boat(&mut session)?;
    walk_to(
        &mut session,
        "swimming out to the submersible",
        (0.0, MOORED_NORTH_M + 2.5),
        2.0,
        300.0,
    )?;
    session.set(|input| input.use_presses += 1);
    let aboard = session.until("getting into the submersible", 3.0, |m| {
        m.activity == Submerged
    })?;
    drawn_as(&aboard, StandIn::Submersible)?;
    let afloat_m = -rules.surfaced_depth_m();
    expect((aboard.height_m - afloat_m).abs() < 0.1, || {
        format!("the submersible should float with its hatch clear: {aboard:?}")
    })?;

    // Down to the floor. The hatch stays shut on the way.
    let mut least_clearance_m = f64::INFINITY;
    let mut watch = |session: &mut Session, what: &str, seconds: f64| {
        let mut last = None;
        for _ in 0..(seconds * super::RATE_HZ) as u32 {
            if let Some(moment) = session.step()? {
                let clearance = moment.height_m - half_m - coast_height_m(moment.north_m);
                least_clearance_m = least_clearance_m.min(clearance);
                last = Some(moment);
            }
        }
        last.ok_or_else(|| format!("nothing was seen while {what}"))
    };
    session.set(|input| input.crouch = true);
    let going_down = watch(&mut session, "going down", 3.0)?;
    expect(going_down.height_m < afloat_m - 0.8, || {
        format!("the submersible did not go under: {going_down:?}")
    })?;
    session.set(|input| input.use_presses += 1);
    let shut = watch(&mut session, "trying the hatch under water", 0.5)?;
    expect(shut.activity == Submerged, || {
        format!("the hatch opened under water: {shut:?}")
    })?;
    let depth_shown = -f64::from(session.status().above_m);
    expect((depth_shown + shut.height_m).abs() < 0.3, || {
        format!("the player is told {depth_shown:.1} m down: {shut:?}")
    })?;
    let bottom = watch(&mut session, "settling on the floor", 10.0)?;
    let resting_m = SEA_FLOOR_M + rules.floor_clearance_m + half_m;
    // The floor is still levelling out where it is moored.
    expect((bottom.height_m - resting_m).abs() < 0.3, || {
        format!("the submersible should rest near {resting_m} m: {bottom:?}")
    })?;

    // Lifted just clear of the floor, where the skids do not drag, and
    // out to sea.
    session.set(|input| {
        input.crouch = false;
        input.jump = true;
    });
    watch(&mut session, "lifting off the floor", 1.5)?;
    session.set(|input| {
        input.jump = false;
        input.forward = 1.0;
    });
    let along = watch(&mut session, "driving out over the bottom", 15.0)?;
    let travelled_m = along.distance_m(&bottom);
    expect(
        travelled_m > 15.0 && along.north_m < bottom.north_m - 15.0,
        || format!("the submersible did not head out: {bottom:?} then {along:?}"),
    )?;
    expect(
        along.height_m > resting_m + 0.1 && along.height_m < resting_m + 2.0,
        || format!("the submersible did not hang just off the floor: {along:?}"),
    )?;
    let speed_m_s = along.speed_m_s;
    expect(
        speed_m_s > 1.2 && speed_m_s < rules.top_speed_m_s() + 0.1,
        || format!("the submersible's speed is wrong: {along:?}"),
    )?;

    // Astern towards the beach: where the floor rises to meet it the
    // skids ground, it crawls, and the floor lifts it. It is never in
    // the floor.
    session.set(|input| input.forward = -1.0);
    let up_the_beach = watch(&mut session, "backing up the beach", 45.0)?;
    expect(up_the_beach.north_m > MOORED_NORTH_M + 3.0, || {
        format!("the submersible did not back up the beach: {up_the_beach:?}")
    })?;
    expect(up_the_beach.height_m > resting_m + 0.8, || {
        format!("the rising floor did not lift the submersible: {up_the_beach:?}")
    })?;
    expect(up_the_beach.speed_m_s < 0.6, || {
        format!("aground on the slope it should crawl: {up_the_beach:?}")
    })?;

    // Up, and out.
    session.set(|input| {
        input.forward = 0.0;
        input.crouch = false;
        input.jump = true;
    });
    let up = watch(&mut session, "coming up", 12.0)?;
    expect((up.height_m - afloat_m).abs() < 0.1, || {
        format!("the submersible did not come back to the surface: {up:?}")
    })?;
    session.set(|input| {
        input.jump = false;
        input.use_presses += 1;
    });
    let out = session.until("getting out", 5.0, |m| m.activity == Swimming)?;
    expect(out.health > 0.99 && out.air > 0.99, || {
        format!("a dive in the submersible cost health or breath: {out:?}")
    })?;
    expect(least_clearance_m > rules.floor_clearance_m - 0.2, || {
        format!("the submersible came within {least_clearance_m:.2} m of the floor")
    })?;

    Ok(SubReport {
        deepest_m: -bottom.height_m,
        speed_m_s,
        least_clearance_m,
        travelled_m,
        frames: session.frames,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_null::NullPhysics;

    #[test]
    fn the_submersible_dives_rests_on_the_floor_and_comes_up() {
        let report = check_sub(Box::new(NullPhysics::new())).unwrap();
        assert!(report.deepest_m > 4.0, "{report:?}");
    }
}
