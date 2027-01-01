//! The headless check that a street light can be knocked down, and what
//! shots break.
//!
//! A car is driven at the one street light of a short road on the made-up
//! coast. It must come down in pieces, the player must be told so by the
//! light's number in its tile, and the car must carry on more slowly.

use super::equipment::from_bag;
use super::{
    Coast, HOUSE_HALF_DEPTH_M, LEVEL, RATE_HZ, SHOP_EAST_M, SHOP_NORTH_M, Session, expect, lock,
};
use crate::play::DamageWatch;
use ow_built::{BuiltTile, StreetLight, street_lights};
use ow_destruction::{LAMP_GLASS, ObjectKind, SHOP_GLASS};
use ow_geo::TileId;
use ow_port_physics::PhysicsPort;
use ow_session::{PlayerActivity, SaveGame};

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
    // Something light beside it may come down as well, in one piece.
    expect(report.pieces == 2 + after.fittings_down as usize, || {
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
    let has_all = told.len() == 1 + after.fittings_down as usize;
    expect(has_all && told.contains(&(ObjectKind::Prop, 0)), || {
        format!("the player was told that {told:?} is down")
    })?;
    Ok(report)
}

/// How far from the foot of the light whoever shoots stands, in metres.
const SHOOTS_FROM_M: f64 = 7.0;
/// How high a player holds what they fire, in metres, roughly.
const HELD_AT_M: f64 = 1.4;
/// How many shots it may take to hit the lamp.
const SHOTS_MOST: u32 = 40;

/// Shoots at a street light with a slingshot on the adapter `physics` makes
/// until its lamp goes out, and reports how many shots that took, or says what
/// went wrong.
pub fn check_lamp_shot(physics: impl Fn() -> Box<dyn PhysicsPort>) -> Result<u32, String> {
    let mut coast = Coast::new()?;
    coast.lit_road_north_m = Some(LIGHT_NORTH_M);
    let at = coast.place(super::LIT_ROAD_EAST_M, LIGHT_NORTH_M);
    let tile = TileId::containing(LEVEL, at.latitude_rad, at.longitude_rad);
    let mut lit = BuiltTile::empty(tile);
    lit.roads.push(coast.lit_road(LIGHT_NORTH_M));
    let lamp = street_lights(&lit)
        .first()
        .map(StreetLight::lamp)
        .ok_or("the short road has no light")?;
    let start = coast.place(super::LIT_ROAD_EAST_M, LIGHT_NORTH_M - SHOOTS_FROM_M);
    let save = SaveGame {
        latitude_rad: start.latitude_rad,
        longitude_rad: start.longitude_rad,
        health: 1.0,
        belongings: vec![
            ("slingshot".to_owned(), 1),
            ("rubber-balls".to_owned(), SHOTS_MOST),
        ],
        ..SaveGame::default()
    };
    let mut session = Session::start(physics(), coast, |config| {
        config.start = start;
        config.load = Some(save);
        let _ = config.rules.set("traffic.density", 0.0);
    })?;
    session.until("standing on the ground", 20.0, |m| {
        m.activity == PlayerActivity::OnFoot
    })?;
    session.run("the street coming", 1.0)?;
    from_bag(&mut session, "Slingshot", false)?;
    let lamp = session.frame.to_local(lamp);
    let mut shots = 0;
    while watch(&session).lamps_broken == 0 {
        expect(shots < SHOTS_MOST, || {
            format!("{shots} shots did not put the lamp out")
        })?;
        let moment = session.run("aiming", 0.5)?;
        let (east, north) = (lamp.x - moment.east_m, -lamp.z - moment.north_m);
        let up = lamp.y - (moment.height_m - moment.clearance_m) - HELD_AT_M;
        // A little higher from one shot to the next, and round again.
        let above = f64::from(shots % 10) * 0.01;
        session.set(|input| {
            input.heading_rad = east.atan2(north) as f32;
            input.pitch_rad = (up.atan2(east.hypot(north)) + above) as f32;
        });
        session.run("turning to it", 0.1)?;
        session.set(|input| input.strike_presses += 1);
        shots += 1;
    }
    session.run("the glass coming down", 1.0)?;
    let after = watch(&session);
    expect(after.lamps_broken == 1 && after.lights_down == 0, || {
        format!("one lamp and nothing else should be broken: {after:?}")
    })?;
    let told = lock(&session.shared)
        .damage
        .tile(tile)
        .is_some_and(|damage| {
            damage.iter().any(|(key, condition)| {
                key.kind == ObjectKind::Prop && condition.wall_is_lost(LAMP_GLASS)
            })
        });
    expect(told, || {
        "the player was not told that the lamp is out".to_owned()
    })?;
    Ok(shots)
}

/// How far to the right of a shop's door the middle of its window is about,
/// in metres.
const WINDOW_RIGHT_M: f64 = 2.5;
/// How high that is over the shop's floor, in metres.
const WINDOW_UP_M: f64 = 1.4;

/// Shoots at the window of a shop with a slingshot on the adapter `physics`
/// makes until it breaks, and reports how many shots that took, or says what
/// went wrong.
pub fn check_window_shot(physics: impl Fn() -> Box<dyn PhysicsPort>) -> Result<u32, String> {
    let coast = Coast::with_town()?;
    let wall_north_m = SHOP_NORTH_M - HOUSE_HALF_DEPTH_M;
    let east_m = SHOP_EAST_M + WINDOW_RIGHT_M;
    let start = coast.place(east_m, wall_north_m - SHOOTS_FROM_M);
    let shop = coast.place(SHOP_EAST_M, SHOP_NORTH_M);
    let tile = TileId::containing(LEVEL, shop.latitude_rad, shop.longitude_rad);
    let save = SaveGame {
        latitude_rad: start.latitude_rad,
        longitude_rad: start.longitude_rad,
        health: 1.0,
        belongings: vec![
            ("slingshot".to_owned(), 1),
            ("rubber-balls".to_owned(), SHOTS_MOST),
        ],
        ..SaveGame::default()
    };
    let mut session = Session::start(physics(), coast, |config| {
        config.load = Some(save);
        let _ = config.rules.set("traffic.density", 0.0);
        let _ = config.rules.set("traffic.parked_share", 0.0);
    })?;
    session.until("standing on the ground", 20.0, |m| {
        m.activity == PlayerActivity::OnFoot
    })?;
    session.run("the town settling", 1.0)?;
    from_bag(&mut session, "Slingshot", false)?;
    let mut shots = 0;
    while watch(&session).windows_broken == 0 {
        expect(shots < SHOTS_MOST, || {
            format!("{shots} shots did not break the window")
        })?;
        let moment = session.run("aiming", 0.5)?;
        let (east, north) = (east_m - moment.east_m, wall_north_m - moment.north_m);
        let up = WINDOW_UP_M - HELD_AT_M + f64::from(shots % 5) * 0.1;
        session.set(|input| {
            input.heading_rad = east.atan2(north) as f32;
            input.pitch_rad = up.atan2(east.hypot(north)) as f32;
        });
        session.run("turning to it", 0.1)?;
        session.set(|input| input.strike_presses += 1);
        shots += 1;
    }
    session.run("the glass coming down", 1.0)?;
    let after = watch(&session);
    expect(after.windows_broken == 1 && after.shops_open == 1, || {
        format!("one window should be broken and its wall open there: {after:?}")
    })?;
    let told = lock(&session.shared)
        .damage
        .tile(tile)
        .is_some_and(|damage| {
            damage.iter().any(|(key, condition)| {
                key.kind == ObjectKind::Building
                    && (SHOP_GLASS..SHOP_GLASS + 2).any(|pane| condition.wall_is_lost(pane))
            })
        });
    expect(told, || {
        "the player was not told that the window is broken".to_owned()
    })?;
    Ok(shots)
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
    fn a_shot_puts_a_street_lamp_out() {
        let shots = check_lamp_shot(|| Box::new(NullPhysics::new())).unwrap();
        assert!(shots <= SHOTS_MOST, "{shots}");
    }

    #[test]
    fn a_shot_breaks_a_shop_window() {
        let shots = check_window_shot(|| Box::new(NullPhysics::new())).unwrap();
        assert!(shots <= SHOTS_MOST, "{shots}");
    }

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
