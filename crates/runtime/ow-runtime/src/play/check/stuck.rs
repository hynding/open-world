//! The headless check of the way out for whoever is stuck.
//!
//! A player says over the phone that they are stuck, walks on, and is left where
//! they are. They say so again, keep still, and stand on open ground close by with
//! what they had. Then the car they sit in is laid on its roof: they are told of the
//! way out, take it, and drive on.

use super::phone;
use super::town::{choice_for, choose};
use super::{Moment, Session, expect};
use ow_geo::Geodetic;
use ow_math::{DQuat, DVec3, Quat, Vec3};
use ow_port_physics::PhysicsPort;
use ow_session::PlayerActivity;
use std::f64::consts::PI;

/// What the player has on them, in dollars.
const HAS_DOLLARS: f64 = 60.0;
/// The longest any part of it may take, in seconds.
const WITHIN_S: f64 = 20.0;
/// The farthest somebody may be put from where they were stuck, in metres.
const NEAR_M: f64 = 60.0;

/// What the check of the way out measured.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StuckReport {
    /// How far away someone on foot was put, in metres.
    pub on_foot_m: f64,
    /// How far away the car that lay on its roof was put, in metres, or nothing
    /// on an engine whose bodies cannot be turned over.
    pub in_car_m: Option<f64>,
    /// How many frames the session took.
    pub frames: u32,
}

/// Takes the phone out and says that the player is stuck.
fn ask(session: &mut Session) -> Result<Moment, String> {
    if session.status().panel.is_empty() {
        session.set(|input| input.phone_presses += 1);
        session.run("taking the phone out", 0.3)?;
    }
    let line = choice_for(&session.status(), "I am stuck")?;
    let told = choose(session, line)?;
    expect(
        told.prompt.contains("Keep still") && told.panel.is_empty(),
        || format!("nothing is done: {:?} {:?}", told.panel, told.prompt),
    )?;
    session.run("keeping still", 0.2)
}

/// Goes on until what the player is told has some words in it.
fn until_told(session: &mut Session, words: &str) -> Result<Moment, String> {
    let mut waited_s = 0.0;
    loop {
        let now = session.run("waiting to be told", 0.25)?;
        if session.status().prompt.contains(words) {
            return Ok(now);
        }
        waited_s += 0.25;
        expect(waited_s < WITHIN_S, || {
            format!("nobody says {words:?} but {:?}", session.status().prompt)
        })?;
    }
}

/// Lays the car at a place on its roof. False when there is no body to be found.
fn lay_on_roof(session: &mut Session, at: Geodetic) -> Result<bool, String> {
    let above = Geodetic::new(at.latitude_rad, at.longitude_rad, at.height_m + 5.0).to_ecef();
    let up = above.normalize_or(DVec3::Y);
    let server = session.simulation.server_mut().ok_or("no server half")?;
    let physics = server.ports_mut().physics.as_mut();
    let hit = physics.raycast(above, (up * -1.0).as_vec3(), 10.0, None);
    let Some(body) = hit.map(|hit| hit.body) else {
        return Ok(false);
    };
    let state = physics
        .body_state(body)
        .map_err(|error| error.to_string())?;
    let mut over = state.transform;
    let rolled: Quat = DQuat::from_rotation_z(PI).as_quat();
    over.rotation = over.rotation * rolled;
    over.translation = over.translation + up * 0.6;
    let laid = physics
        .set_body_transform(body, over)
        .and_then(|()| physics.set_body_velocity(body, Vec3::ZERO, Vec3::ZERO));
    laid.map_err(|error| error.to_string())?;
    Ok(true)
}

/// Gets someone stuck on `physics` out twice and reports how it went, or says what
/// went wrong.
pub fn check_stuck(physics: impl Fn() -> Box<dyn PhysicsPort>) -> Result<StuckReport, String> {
    let mut session = phone::start(physics(), HAS_DOLLARS)?;
    let had = session.status().money_cents;
    ask(&mut session)?;
    session.set(|input| input.forward = 1.0);
    until_told(&mut session, "You moved")?;
    session.set(|input| input.forward = 0.0);
    let from = session.run("coming to a stop", 1.0)?;
    ask(&mut session)?;
    let to = until_told(&mut session, "You are free")?;
    let on_foot_m = to.distance_m(&from);
    expect((1.5..NEAR_M).contains(&on_foot_m), || {
        format!("someone on foot was put {on_foot_m:.1} m away")
    })?;
    let to = session.run("standing there", 1.0)?;
    expect(to.activity == PlayerActivity::OnFoot, || {
        format!("they do not stand but are {:?}", to.activity)
    })?;
    expect(session.status().money_cents == had, || {
        "it cost something".to_owned()
    })?;

    // Into the car, which stands seven metres ahead of the start.
    let mut waited_s = 0.0;
    let mut now = to;
    while now.activity != PlayerActivity::Driving {
        expect(waited_s < WITHIN_S, || {
            "the player never got into the car".to_owned()
        })?;
        let (east, north) = (phone::CAR_M.0 - now.east_m, phone::CAR_M.1 - now.north_m);
        session.set(|input| {
            input.forward = 1.0;
            input.heading_rad = east.atan2(north) as f32;
            input.use_presses += 1;
        });
        now = session.run("walking to the car", 0.2)?;
        waited_s += 0.2;
    }
    session.set(|input| {
        input.forward = 0.0;
        input.heading_rad = 0.0;
    });
    let sits = session.run("sitting in it", 1.0)?;
    let mut in_car_m = None;
    let at = session.coast.place(sits.east_m, sits.north_m);
    if lay_on_roof(
        &mut session,
        Geodetic {
            height_m: sits.height_m,
            ..at
        },
    )? {
        until_told(&mut session, "Stuck?")?;
        ask(&mut session)?;
        let to = until_told(&mut session, "You are free")?;
        let away_m = to.distance_m(&sits);
        expect(away_m < NEAR_M, || {
            format!("the car was put {away_m:.1} m away")
        })?;
        in_car_m = Some(away_m);
    }
    session.set(|input| input.forward = 1.0);
    session.until("driving on", WITHIN_S, |m| m.speed_m_s > 4.0)?;
    Ok(StuckReport {
        on_foot_m,
        in_car_m,
        frames: session.frames,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_null::NullPhysics;

    #[test]
    fn whoever_is_stuck_gets_out_on_the_null_engine() {
        let report = check_stuck(|| Box::new(NullPhysics::new())).unwrap();
        assert!(report.on_foot_m < 20.0, "{report:?}");
    }
}
