//! The headless check that a street light can be knocked down.
//!
//! A car is driven at the one street light of a short road on the made-up
//! coast. It must come down in pieces, the player must be told so by the
//! light's number in its tile, and the car must carry on more slowly.

use super::{Coast, LEVEL, RATE_HZ, Session, expect, lock};
use crate::play::DamageWatch;
use ow_destruction::ObjectKind;
use ow_geo::TileId;
use ow_port_physics::PhysicsPort;
use ow_session::PlayerActivity;

/// How far north of the start the light stands, in metres: room to get up
/// to a speed at which posts shear off.
const LIGHT_NORTH_M: f64 = 160.0;

/// What the check of the street light measured.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LampReport {
    /// How fast the car came to the light, in metres per second.
    pub reached_at_m_s: f64,
    /// How fast it went on, in metres per second.
    pub went_on_at_m_s: f64,
    /// How many loose pieces the light left.
    pub pieces: usize,
    /// How many frames the session took.
    pub frames: u32,
}

fn watch(session: &Session) -> DamageWatch {
    session
        .simulation
        .server()
        .and_then(|server| server.world().resource::<DamageWatch>())
        .cloned()
        .unwrap_or_default()
}

/// Drives into a street light on the adapter `physics` makes and reports
/// what happened, or says what went wrong.
pub fn check_lamp(physics: impl Fn() -> Box<dyn PhysicsPort>) -> Result<LampReport, String> {
    use PlayerActivity::{Driving, OnFoot};
    let mut coast = Coast::new()?;
    coast.lit_road_north_m = Some(LIGHT_NORTH_M);
    let at = coast.place(super::LIT_ROAD_EAST_M, LIGHT_NORTH_M);
    let tile = TileId::containing(LEVEL, at.latitude_rad, at.longitude_rad);
    let mut session = Session::start(physics(), coast, |config| {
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
    session.set(|input| input.forward = 1.0);
    let nearing = session.until("driving to the light", 60.0, |m| {
        m.north_m >= LIGHT_NORTH_M - 6.0
    })?;
    expect(watch(&session).lights_down == 0, || {
        "a light came down before the car reached it".to_owned()
    })?;
    let through = session.until("driving through the light", 10.0, |m| {
        m.north_m >= LIGHT_NORTH_M + 5.0
    })?;
    session.run("the post falling", 1.0)?;
    let after = watch(&session);
    let report = LampReport {
        reached_at_m_s: nearing.speed_m_s,
        went_on_at_m_s: through.speed_m_s,
        pieces: after.pieces,
        frames: session.frames,
    };
    expect(after.lights_down == 1 && after.felled == 0, || {
        format!("one light and nothing else should be down: {after:?}, {report:?}")
    })?;
    expect(report.pieces == 2, || {
        format!("a post and a lamp should lie about: {report:?}")
    })?;
    expect(
        report.went_on_at_m_s > 1.0 && report.went_on_at_m_s < report.reached_at_m_s,
        || format!("the car should lose some speed and carry on: {report:?}"),
    )?;
    let told: Vec<_> = lock(&session.shared)
        .damage
        .tile(tile)
        .map(|damage| {
            damage
                .iter()
                .filter(|(_, condition)| condition.is_destroyed())
                .map(|(key, _)| (key.kind, key.index))
                .collect()
        })
        .unwrap_or_default();
    expect(told == [(ObjectKind::Prop, 0)], || {
        format!("the player was told that {told:?} is down")
    })?;
    Ok(report)
}

/// How many things along the street the car must knock down.
const THINGS_LEAST: u32 = 2;

/// Drives along a pavement on the adapter `physics` makes and reports how
/// many of the things that stand there came down, or says what went wrong.
pub fn check_street_things(physics: impl Fn() -> Box<dyn PhysicsPort>) -> Result<u32, String> {
    use PlayerActivity::{Driving, OnFoot};
    let mut coast = Coast::new()?;
    coast.furnished_road = true;
    let at = coast.place(super::FURNISHED_ROAD_M.0, super::FURNISHED_ROAD_M.1);
    let tile = TileId::containing(LEVEL, at.latitude_rad, at.longitude_rad);
    let mut session = Session::start(physics(), coast, |config| {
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
    // Whoever drives keeps to the pavement when a post turns the car.
    let (start_east_m, end_m) = (super::SAPLINGS_EAST_M, super::FURNISHED_ROAD_M.2 - 10.0);
    let mut went = None;
    let mut last = String::new();
    session.set(|input| input.forward = 1.0);
    for _ in 0..(90.0 * RATE_HZ) as u32 {
        let Some(moment) = session.step()? else {
            continue;
        };
        if moment.north_m >= end_m {
            went = Some(moment);
            break;
        }
        last = format!(
            "{:.1} m north and {:.1} m east at {:.1} m/s, {:.1} m high",
            moment.north_m, moment.east_m, moment.speed_m_s, moment.height_m
        );
        let wanted = ((start_east_m - moment.east_m) * 0.05).clamp(-0.4, 0.4);
        let off = ow_math::wrap_angle(wanted - moment.course_rad.unwrap_or(0.0));
        session.set(|input| input.right = (off * 2.0).clamp(-1.0, 1.0) as f32);
    }
    let went = went.ok_or_else(|| {
        format!("the car did not reach the end of the pavement, {end_m:.1} m north: it was {last}")
    })?;
    session.set(|input| input.forward = 0.0);
    session.run("the last of it falling", 1.0)?;
    let after = watch(&session);
    expect(after.fittings_down >= THINGS_LEAST, || {
        format!("too little came down: {after:?}")
    })?;
    expect(went.speed_m_s > 1.0, || {
        format!("the car should carry on: {:.1} m/s", went.speed_m_s)
    })?;
    let told = lock(&session.shared)
        .damage
        .tile(tile)
        .into_iter()
        .flat_map(|damage| damage.iter())
        .filter(|(key, condition)| key.kind == ObjectKind::Prop && condition.is_destroyed())
        .count();
    let down = (after.fittings_down + after.lights_down) as usize;
    expect(told == down, || {
        format!("{down} things are down and the player was told of {told}")
    })?;
    Ok(after.fittings_down)
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_null::NullPhysics;

    #[test]
    fn a_car_brings_a_street_light_down_and_drives_on() {
        let report = check_lamp(|| Box::new(NullPhysics::new())).unwrap();
        assert!(report.went_on_at_m_s > 1.0, "{report:?}");
    }

    #[test]
    fn a_car_on_the_pavement_knocks_things_down() {
        let down = check_street_things(|| Box::new(NullPhysics::new())).unwrap();
        assert!(down >= THINGS_LEAST, "{down}");
    }
}
