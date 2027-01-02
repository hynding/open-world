//! The headless check of the buildings people walk into to do something there.
//!
//! A player who is hurt walks into a clinic by day, has their wounds seen to at the desk and
//! pays for it, sits down on a seat nobody has taken, and gets up again. At a school they are
//! asked a question, which only the null engine is asked to play. In a restaurant they sit down at
//! a table beside people from the town.

use super::apart::stand_at;
use super::strike::resource;
use super::town::{choice_for, choose};
use super::traversal::walk_to;
use super::{Coast, HOUSE_HALF_DEPTH_M, SHOP_EAST_M, SHOP_NORTH_M, Session, TOWER_HALF_M, expect};
use crate::ServerPorts;
use crate::play::{BenchWatch, HallWatch, PlayConfig};
use ow_built::Hall;
use ow_geo::{Geodetic, LocalFrame};
use ow_math::DVec3;
use ow_port_physics::PhysicsPort;
use ow_session::PlayerActivity::OnFoot;
use ow_session::{KeptCraft, RideKind};
use ow_vehicles::Parts;

/// How far north of the start the middle of the building is, in metres.
pub(super) const NORTH_M: f64 = 34.0;
/// How well the player is when they come in, 0 to 1.
const HURT: f32 = 0.4;

/// How far to the side of the door a motorcycle stands outside, in metres.
const BIKE_BESIDE_DOOR_M: f64 = 3.4;

/// What the check of halls measured.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HallReport {
    /// The health the player went out with, 0 to 1, having come in with less than half.
    pub health: f64,
    /// What they paid, in cents.
    pub paid_cents: i64,
    /// How many people sat there.
    pub sitting: usize,
    /// How many frames the session took.
    pub frames: u32,
}

/// Starts a session before a building and walks into it, up to its desk.
pub(super) fn at_the_desk(physics: Box<dyn PhysicsPort>, hall: Hall) -> Result<Session, String> {
    let mut server_ports = ServerPorts::null();
    server_ports.physics = physics;
    at_the_desk_on(server_ports, hall, |_| {})
}

/// The same on a set of server adapters. `adjust` may change how the session starts.
pub(super) fn at_the_desk_on(
    server_ports: ServerPorts,
    hall: Hall,
    adjust: impl FnOnce(&mut PlayConfig),
) -> Result<Session, String> {
    let mut coast = Coast::new()?;
    coast.hall_north_m = Some((NORTH_M, hall));
    let start = coast.place(0.0, 0.0);
    let load = ow_session::SaveGame {
        latitude_rad: start.latitude_rad,
        longitude_rad: start.longitude_rad,
        health: HURT,
        money_cents: 25_000,
        ..ow_session::SaveGame::default()
    };
    let mut session = Session::start_on(server_ports, coast, |config| {
        config.load = Some(load);
        for (rule, value) in [
            ("traffic.density", 0.0),
            ("traffic.parked_share", 0.0),
            ("ecology.plants", 0.0),
            ("time.fixed_hour", 12.0),
            ("halls.seats_taken", 0.4),
        ] {
            let _ = config.rules.set(rule, value);
        }
        adjust(config);
    })?;
    session.until("standing on the ground", 20.0, |m| m.activity == OnFoot)?;
    session.run("the people coming in", 2.0)?;
    let watch: HallWatch = resource(&session);
    let (_, door, desk) = *watch.near.first().ok_or("no hall is near")?;
    let desk = desk.ok_or("the hall has no desk")?;
    expect(watch.near.len() == 1 && watch.working == 1, || {
        format!("somebody should work in the one hall: {watch:?}")
    })?;
    let door = spot(&session, door);
    for (what, out_m) in [("walking up to the door", 1.5), ("walking in", -1.0)] {
        walk_to(&mut session, what, (door.0, door.1 - out_m), 0.3, 30.0)?;
    }
    let desk = spot(&session, desk);
    walk_to(&mut session, "walking up to the desk", desk, 0.4, 20.0)?;
    session.run("standing at the desk", 0.3)?;
    Ok(session)
}

/// Where a place is, in metres east and north of the start.
pub(super) fn spot(session: &Session, place: Geodetic) -> (f64, f64) {
    let local = session.frame.to_local(place.to_ecef());
    (local.x, -local.z)
}

/// Asks at the desk. Returns what is offered there.
pub(super) fn ask(session: &mut Session, prompt: &str) -> Result<ow_session::PlayerStatus, String> {
    let offered = session.status().prompt;
    expect(offered == prompt, || {
        format!("at the desk {prompt:?} should be offered, not {offered:?}")
    })?;
    session.set(|input| input.use_presses += 1);
    session.run("asking at the desk", 0.3)?;
    Ok(session.status())
}

/// Walks into a restaurant and sits down at one of its tables. Returns how many frames it took.
fn sit_at_a_table(physics: Box<dyn PhysicsPort>) -> Result<u32, String> {
    let mut coast = Coast::with_town()?;
    coast.shop_kind = ow_economy::ShopKind::Food;
    let mut session = Session::start(physics, coast, |config| {
        for (rule, value) in [
            ("traffic.density", 0.0),
            ("traffic.parked_share", 0.0),
            ("handling.enabled", 0.0),
            ("halls.seats_taken", 0.3),
            ("time.fixed_hour", 12.0),
        ] {
            let _ = config.rules.set(rule, value);
        }
    })?;
    session.until("standing on the ground", 20.0, |m| m.activity == OnFoot)?;
    let door = (SHOP_EAST_M, SHOP_NORTH_M - HOUSE_HALF_DEPTH_M);
    let before = (door.0, door.1 - 3.0);
    walk_to(&mut session, "walking to the restaurant", before, 0.4, 60.0)?;
    session.run("the tables being put out", 2.0)?;
    let watch: HallWatch = resource(&session);
    let seats: Vec<(f64, f64)> = watch
        .free
        .iter()
        .map(|place| spot(&session, *place))
        .collect();
    expect(watch.sitting > 0 && !seats.is_empty(), || {
        format!("some should sit in the restaurant, with room for more: {watch:?}")
    })?;
    // The way in is straight ahead, and the first table beside it.
    let inside = (door.0, door.1 + 0.9);
    walk_to(
        &mut session,
        "walking into the restaurant",
        inside,
        0.3,
        20.0,
    )?;
    let away = |at: &(f64, f64)| (at.0 - inside.0).hypot(at.1 - inside.1);
    let seat = seats
        .into_iter()
        .min_by(|a, b| away(a).total_cmp(&away(b)))
        .ok_or("no seat is free")?;
    // At rest: whoever presses the key as they slide past may have left the seat behind.
    stand_at(&mut session, "walking to a table", seat)?;
    let prompt = session.status().prompt;
    expect(prompt == "Press E to sit down", || {
        format!("nobody may sit down at the table: {prompt:?}")
    })?;
    session.set(|input| input.use_presses += 1);
    let sat = session.run("sitting at the table", 1.0)?;
    expect(resource::<BenchWatch>(&session).sitting == 1, || {
        format!("the player does not sit at the table: {sat:?}")
    })?;
    Ok(session.frames)
}

/// Stands inside a clinic an arm's length from a motorcycle on the other side of its wall, and
/// then beside it outside. Returns how many frames it took.
fn reach_through_a_wall(physics: Box<dyn PhysicsPort>) -> Result<u32, String> {
    let has_walls = physics.capabilities().collisions;
    let mut server_ports = ServerPorts::null();
    server_ports.physics = physics;
    let face_m = NORTH_M - TOWER_HALF_M;
    let bike_m = (BIKE_BESIDE_DOOR_M, face_m - 1.2);
    let mut session = at_the_desk_on(server_ports, Hall::Clinic, |config| {
        let frame = LocalFrame::at(config.start);
        let at = frame.to_world(DVec3::new(bike_m.0, 0.0, -bike_m.1));
        let at = Geodetic::from_ecef(at);
        if let Some(save) = &mut config.load {
            save.crafts.push(KeptCraft {
                kind: RideKind::Motorcycle,
                latitude_rad: at.latitude_rad,
                longitude_rad: at.longitude_rad,
                height_m: None,
                heading_rad: 0.0,
                fuel: 1.0,
                health: 1.0,
                parts: Parts::default(),
            });
        }
    })?;
    let offers = |session: &Session| session.status().prompt.contains("ride");
    let inside = (0.0, face_m + 1.2);
    walk_to(&mut session, "walking back to the door", inside, 0.3, 30.0)?;
    session.run("standing inside", 0.3)?;
    expect(!(has_walls && offers(&session)), || {
        let prompt = session.status().prompt;
        format!("nobody gets on a motorcycle through a wall: {prompt:?}")
    })?;
    let outside = (0.0, face_m - 1.6);
    walk_to(&mut session, "walking out", outside, 0.3, 20.0)?;
    session.run("standing outside", 0.3)?;
    expect(offers(&session), || {
        let prompt = session.status().prompt;
        format!("the motorcycle beside the door should be offered: {prompt:?}")
    })?;
    Ok(session.frames)
}

/// Has a player seen to at a clinic on `physics` and lets them sit there. Reports how it went, or
/// says what went wrong.
pub fn check_halls(physics: impl Fn() -> Box<dyn PhysicsPort>) -> Result<HallReport, String> {
    let mut session = at_the_desk(physics(), Hall::Clinic)?;
    let moment = session.run("standing in the clinic", 0.1)?;
    expect(moment.north_m > NORTH_M - TOWER_HALF_M, || {
        format!("the desk is outside: {moment:?}")
    })?;
    let watch: HallWatch = resource(&session);
    let offer = ask(&mut session, "Press E to ask at the clinic")?;
    let had_cents = offer.money_cents;
    let treated = choose(&mut session, choice_for(&offer, "wounds seen to")?)?;
    let paid_cents = had_cents - treated.money_cents;
    let health = f64::from(treated.health);
    expect(paid_cents > 0 && health > 0.99, || {
        format!("the player should be well, for money: {treated:?}")
    })?;
    // Nothing is paid by somebody who is well.
    let again = choose(&mut session, choice_for(&treated, "wounds seen to")?)?;
    expect(again.money_cents == treated.money_cents, || {
        format!("somebody who is well paid: {again:?}")
    })?;
    choose(&mut session, 0)?;

    let stands = session.run("looking for a seat", 0.2)?;
    let away = |at: &(f64, f64)| (at.0 - stands.east_m).hypot(at.1 - stands.north_m);
    let seat = watch
        .free
        .iter()
        .map(|place| spot(&session, *place))
        .min_by(|a, b| away(a).total_cmp(&away(b)))
        .ok_or("every seat is taken")?;
    walk_to(&mut session, "walking to a seat", seat, 0.35, 20.0)?;
    session.run("standing by it", 0.3)?;
    let prompt = session.status().prompt;
    expect(prompt == "Press E to sit down", || {
        format!("nobody may sit down there: {prompt:?}")
    })?;
    session.set(|input| input.use_presses += 1);
    let sat = session.run("sitting", 1.0)?;
    expect(resource::<BenchWatch>(&session).sitting == 1, || {
        format!("the player does not sit: {sat:?}")
    })?;
    session.set(|input| input.forward = 1.0);
    session.run("getting up", 0.2)?;
    session.set(|input| input.forward = 0.0);
    let up = session.run("standing", 0.5)?;
    expect(
        up.activity == OnFoot && (up.east_m - seat.0).hypot(up.north_m - seat.1) < 1.5,
        || format!("the player did not get up beside the seat: {up:?}"),
    )?;
    let frames = session.frames + sit_at_a_table(physics())? + reach_through_a_wall(physics())?;
    Ok(HallReport {
        health,
        paid_cents,
        sitting: watch.sitting,
        frames,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_null::NullPhysics;

    #[test]
    fn a_clinic_sees_to_wounds_and_has_seats_on_the_null_engine() {
        let report = check_halls(|| Box::new(NullPhysics::new())).unwrap();
        assert!(report.sitting > 0, "{report:?}");
    }

    #[test]
    fn every_kind_of_hall_does_something() {
        for hall in Hall::ALL {
            let mut session = at_the_desk(Box::new(NullPhysics::new()), hall).unwrap();
            let offer = ask(
                &mut session,
                &format!("Press E to ask at the {}", hall.title()),
            )
            .unwrap();
            assert_eq!(offer.panel.len(), 6, "{offer:?}");
            let done = choose(&mut session, 1).unwrap();
            assert_ne!(done.panel, offer.panel, "{hall:?}");
            if hall == Hall::School {
                assert_eq!(done.panel.len(), 6, "{done:?}");
                let answered = choose(&mut session, 2).unwrap();
                assert_eq!(answered.panel.len(), 6, "{answered:?}");
            }
            let told = choose(&mut session, 0).unwrap();
            assert!(told.panel.is_empty(), "{told:?}");
        }
    }
}
