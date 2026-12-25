//! The headless check that walls stop whoever is off the ground.
//!
//! A player on a jetpack flies at the south wall of the house and is held
//! by it, and an aeroplane driven at a building is wrecked by it.

use super::traversal::walk_to;
use super::{Coast, HOUSE_HALF_DEPTH_M, HOUSE_NORTH_M, Session, expect};
use ow_port_physics::PhysicsPort;
use ow_session::PlayerActivity;

/// How far north of the start the building ahead of the aeroplane stands,
/// in metres.
const HANGAR_NORTH_M: f64 = 80.0;
/// How far through a wall counts as inside, in metres.
const INSIDE_M: f64 = 0.1;

/// What the check of walls measured.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WallsReport {
    /// How far short of the wall the jetpack was held, in metres.
    pub held_off_m: f64,
    /// The health the pilot lost when the aeroplane hit, 0 to 1.
    pub pilot_hurt: f32,
}

/// Flies at walls on the adapters `physics` makes and reports how it went,
/// or says what went wrong. Needs an adapter with solid walls.
pub fn check_walls(physics: impl Fn() -> Box<dyn PhysicsPort>) -> Result<WallsReport, String> {
    use PlayerActivity::{Flying, Jetpack, OnFoot};
    let mut session = Session::start(physics(), Coast::new()?, |_| {})?;
    session.until("standing on the ground", 20.0, |m| m.activity == OnFoot)?;
    walk_to(&mut session, "going round", (-15.0, 12.0), 2.0, 90.0)?;
    walk_to(&mut session, "going up", (-30.0, 8.0), 1.0, 60.0)?;
    session.run("coming to a stop", 1.0)?;
    session.set(|input| {
        input.gear_presses += 1;
        input.heading_rad = 0.0;
    });
    session.until("starting the jetpack", 2.0, |m| m.activity == Jetpack)?;
    session.set(|input| input.jump = true);
    session.until("rising", 10.0, |m| m.above_m > 1.5)?;
    session.set(|input| {
        input.jump = false;
        input.forward = 1.0;
    });
    let wall_m = HOUSE_NORTH_M - HOUSE_HALF_DEPTH_M;
    let mut nearest_m = f64::INFINITY;
    for _ in 0..(4.0 * super::RATE_HZ) as u32 {
        if let Some(moment) = session.step()? {
            nearest_m = nearest_m.min(wall_m - moment.north_m);
        }
    }
    expect(nearest_m > INSIDE_M && nearest_m < 1.0, || {
        format!("the wall did not hold the jetpack: it came within {nearest_m:.2} m")
    })?;

    let mut coast = Coast::new()?;
    coast.hangar_north_m = Some(HANGAR_NORTH_M);
    let mut session = Session::start(physics(), coast, |_| {})?;
    session.until("standing on the ground", 20.0, |m| m.activity == OnFoot)?;
    walk_to(
        &mut session,
        "going to the aeroplane",
        (30.0, 0.0),
        3.0,
        60.0,
    )?;
    session.set(|input| input.use_presses += 1);
    session.until("getting into the aeroplane", 3.0, |m| m.activity == Flying)?;
    session.set(|input| input.forward = 1.0);
    let out = session.until("hitting the building", 20.0, |m| m.activity != Flying)?;
    session.set(|input| input.forward = 0.0);
    expect(
        out.north_m < HANGAR_NORTH_M - HOUSE_HALF_DEPTH_M + INSIDE_M,
        || format!("the aeroplane went into the building: {out:?}"),
    )?;
    expect(out.health < 1.0, || {
        format!("the crash hurt nobody: {out:?}")
    })?;
    Ok(WallsReport {
        held_off_m: nearest_m,
        pilot_hurt: (1.0 - out.health) as f32,
    })
}
