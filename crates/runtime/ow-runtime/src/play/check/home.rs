//! The headless check of owning a house.
//!
//! A player walks up to a house on the made-up street, buys it, rests there
//! and puts their gear away. The game is kept, and carried on from another
//! day: the house is still theirs and what they put away is still in it.
//! They take it out again and sell the house. In a last session houses are
//! not for sale, and the door offers nothing.

use super::strike::resource;
use super::town::{choice_for, choose};
use super::traversal::walk_to;
use super::{Coast, Session, expect};
use crate::play::{HouseWatch, PlayConfig};
use ow_geo::Geodetic;
use ow_port_physics::PhysicsPort;
use ow_session::{
    Appearance, CarFit, KeptCraft, PlayerActivity, PlayerStatus, RideKind, SaveGame, SavedCar,
    StandIn,
};

/// What the player starts with, in dollars.
const MONEY: f64 = 5_000.0;
/// What is put away and taken out again: its name, and what the catalogue
/// calls it.
const PUT_AWAY: (&str, &str) = ("Jetpack", "jetpack");

/// Where the player's second car was left, in metres east and north of the
/// start.
const SECOND_CAR_AT_M: (f64, f64) = (-25.0, 5.0);

/// How far behind its front door the player walks into a house, in metres.
const WALKS_IN_M: f64 = 2.5;
/// How far the feet may be from the floor they stand on, in metres.
const ON_FLOOR_M: f64 = 0.12;

/// What the check of a house measured.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HomeReport {
    /// What the house cost, in cents.
    pub paid_cents: i64,
    /// What selling it gave back, in cents.
    pub back_cents: i64,
    /// How far the floor lies over the ground where the player stood on it
    /// inside, in metres: 0 where nothing is solid.
    pub floor_over_ground_m: f64,
    /// How many frames the sessions took.
    pub frames: u32,
}

/// Starts a session down the street from the house, walks up to its front
/// door, and says what is offered there.
pub(super) fn at_the_door(
    physics: Box<dyn PhysicsPort>,
    coast: Coast,
    load: Option<SaveGame>,
    enabled: f64,
) -> Result<(Session, PlayerStatus), String> {
    // Nobody about to be talked to instead.
    let hour = ("time.fixed_hour", 3.5);
    at_the_door_by(physics, coast, load, &[("property.enabled", enabled), hour])
}

/// The same with these rules on top.
fn at_the_door_by(
    physics: Box<dyn PhysicsPort>,
    coast: Coast,
    load: Option<SaveGame>,
    more: &[(&str, f64)],
) -> Result<(Session, PlayerStatus), String> {
    let enabled = more
        .iter()
        .all(|(rule, value)| *rule != "property.enabled" || *value >= 0.5);
    at_the_door_as(physics, coast, load, enabled, |config| {
        for (rule, value) in more {
            let _ = config.rules.set(rule, *value);
        }
    })
}

/// The same with whatever `adjust` has of the session, where houses can be bought or cannot.
pub(super) fn at_the_door_as(
    physics: Box<dyn PhysicsPort>,
    coast: Coast,
    load: Option<SaveGame>,
    enabled: bool,
    adjust: impl FnOnce(&mut PlayConfig),
) -> Result<(Session, PlayerStatus), String> {
    // Away from the door, where the vehicles that come with a session are
    // put out.
    let start = coast.place(0.0, 0.0);
    let load = load.map(|save| SaveGame {
        latitude_rad: start.latitude_rad,
        longitude_rad: start.longitude_rad,
        height_m: None,
        ..save
    });
    let mut session = Session::start(physics, coast, |config| {
        config.load = load;
        for (rule, value) in [
            ("traffic.density", 0.0),
            ("traffic.parked_share", 0.0),
            ("economy.starting_money", MONEY),
        ] {
            let _ = config.rules.set(rule, value);
        }
        adjust(config);
    })?;
    session.until("standing on the ground", 20.0, |m| {
        m.activity == PlayerActivity::OnFoot
    })?;
    session.run("the houses being found", 3.0)?;
    let front = |session: &Session| {
        resource::<HouseWatch>(session)
            .doors
            .iter()
            .map(|(door, outward_rad)| {
                let local = session.frame.to_local(door.to_ecef());
                (local.x + outward_rad.sin(), -local.z + outward_rad.cos())
            })
            .next()
    };
    let before = front(&session);
    if !enabled {
        return expect(before.is_none(), || "a house is for sale".to_owned())
            .map(|()| session.status())
            .map(|status| (session, status));
    }
    let before = before.ok_or("no house has a front door".to_owned())?;
    walk_to(&mut session, "walking to the door", before, 0.4, 60.0)?;
    session.run("standing at the door", 0.3)?;
    let status = session.status();
    Ok((session, status))
}

/// A place this far out from the one front door there is, in metres east and
/// north; one behind it is in the house.
pub(super) fn out_from_door(session: &Session, out_m: f64) -> Result<(f64, f64), String> {
    let doors = resource::<HouseWatch>(session).doors;
    let (door, outward_rad) = doors.first().ok_or("no house has a front door")?;
    let local = session.frame.to_local(door.to_ecef());
    let (east, north) = outward_rad.sin_cos();
    Ok((local.x + east * out_m, -local.z + north * out_m))
}

/// Walks into a house that stands open. Returns how far over the ground its
/// floor is.
pub(super) fn walk_in(session: &mut Session) -> Result<f64, String> {
    session.run("the door being opened", 1.5)?;
    let open = resource::<HouseWatch>(session).open;
    expect(open == 1, || format!("{open} houses stand open"))?;
    for out_m in [1.6, 0.0, -WALKS_IN_M] {
        let to = out_from_door(session, out_m)?;
        walk_to(session, "walking into the house", to, 0.3, 15.0)?;
    }
    Ok(session.run("standing in the house", 0.5)?.clearance_m)
}

/// Carries on from a game that was left in the player's house: they stand on
/// its floor, and walk out. Returns how many frames that took.
fn carry_on_inside(
    physics: Box<dyn PhysicsPort>,
    load: SaveGame,
    floor_over_ground_m: f64,
) -> Result<u32, String> {
    let mut session = Session::start(physics, Coast::with_town()?, |config| {
        config.load = Some(load);
        let _ = config.rules.set("traffic.density", 0.0);
        // No car stands at the kerb before the door.
        let _ = config.rules.set("traffic.parked_share", 0.0);
        let _ = config.rules.set("time.fixed_hour", 3.5);
    })?;
    session.until("standing in the house", 20.0, |m| {
        m.activity == PlayerActivity::OnFoot
    })?;
    let stands = session.run("the door being opened", 3.0)?;
    expect(
        (stands.clearance_m - floor_over_ground_m).abs() <= ON_FLOOR_M,
        || {
            format!(
                "left {floor_over_ground_m:.2} m over the ground on the floor of the house, \
                 the player is {:.2} m over it",
                stands.clearance_m
            )
        },
    )?;
    for out_m in [0.0, 5.0] {
        let to = out_from_door(&session, out_m)?;
        walk_to(&mut session, "walking out of the house", to, 0.3, 15.0)?;
    }
    Ok(session.frames)
}

/// Buys, uses and sells a house on the adapter `physics` makes and reports
/// what it cost, or says what went wrong.
pub fn check_home(physics: impl Fn() -> Box<dyn PhysicsPort>) -> Result<HomeReport, String> {
    let solid = physics().capabilities().triangle_meshes;
    let (mut session, offered) = at_the_door(physics(), Coast::with_town()?, None, 1.0)?;
    expect(offered.prompt == "Press E to look this house over", || {
        format!("the house is not offered: {offered:?}")
    })?;
    session.set(|input| input.use_presses += 1);
    session.run("looking the house over", 0.2)?;
    let before = session.status();
    let line = choice_for(&before, "Buy it")?;
    let bought = choose(&mut session, line)?;
    let paid_cents = before.money_cents - bought.money_cents;
    expect(
        paid_cents > 0 && choice_for(&bought, "Rest").is_ok(),
        || format!("the house was not bought: {bought:?}"),
    )?;
    choose(&mut session, choice_for(&bought, "Rest")?)?;
    let bag = choose(&mut session, choice_for(&bought, "Put something away")?)?;
    let put = choose(&mut session, choice_for(&bag, PUT_AWAY.0)?)?;
    expect(
        put.panel.iter().any(|line| line.contains("put away.")),
        || format!("nothing was put away: {:?}", put.panel),
    )?;
    session.run("the game being kept", 2.0)?;
    let save: SaveGame = resource(&session);
    let stored = |save: &SaveGame| {
        save.homes
            .iter()
            .any(|home| home.stored == [(PUT_AWAY.1.to_owned(), 1)])
    };
    let carries = |save: &SaveGame| save.belongings.iter().any(|(item, _)| item == PUT_AWAY.1);
    expect(stored(&save) && !carries(&save), || {
        format!("what was put away is not in the house: {:?}", save.homes)
    })?;
    // A second car stands down the street, with its tank half empty.
    let mut save = save;
    let left_at = Coast::with_town()?.place(SECOND_CAR_AT_M.0, SECOND_CAR_AT_M.1);
    let second = SavedCar {
        latitude_rad: left_at.latitude_rad,
        longitude_rad: left_at.longitude_rad,
        height_m: None,
        heading_rad: 1.0,
        health: 0.8,
        look: None,
        fit: CarFit {
            fuel: 0.5,
            stages: [0, 0, 1],
            parts: ow_vehicles::Parts::WHOLE,
            dirt: 0.0,
        },
        boot: Vec::new(),
    };
    save.other_cars = vec![second.clone()];
    // So does a motorcycle, on the reserve.
    let bike = KeptCraft {
        kind: RideKind::Motorcycle,
        latitude_rad: left_at.latitude_rad,
        longitude_rad: left_at.longitude_rad,
        height_m: None,
        heading_rad: 1.0,
        fuel: 0.25,
        health: 1.0,
        parts: ow_vehicles::Parts::WHOLE,
    };
    save.crafts = vec![bike];
    let save = SaveGame::decode(&save.encode()).map_err(|error| error.to_string())?;
    // It can be walked into now, and the game left there.
    choose(&mut session, 0)?;
    let floor_over_ground_m = walk_in(&mut session)?;
    expect(!solid || floor_over_ground_m > 0.05, || {
        format!("the floor of the house is {floor_over_ground_m:.2} m over the ground")
    })?;
    session.run("the game being kept", 2.0)?;
    let inside: SaveGame = resource(&session);
    for out_m in [0.0, 1.6] {
        let to = out_from_door(&session, out_m)?;
        walk_to(&mut session, "walking out again", to, 0.3, 15.0)?;
    }
    let mut frames = session.frames;
    drop(session);
    frames += carry_on_inside(physics(), inside, floor_over_ground_m)?;

    // Another day.
    let (mut session, offered) = at_the_door(physics(), Coast::with_town()?, Some(save), 1.0)?;
    expect(
        offered.prompt == "Press E to rest, sleep, store things or sell the house",
        || format!("the house is no longer the player's: {offered:?}"),
    )?;
    let cars = session.simulation.server().map_or(0, |server| {
        server
            .world()
            .iter::<Appearance>()
            .filter(|(_, looks)| {
                matches!(looks, Appearance::Figure { kind, .. } if *kind == StandIn::Car)
            })
            .count()
    });
    let kept: SaveGame = resource(&session);
    expect(
        cars == 2
            && kept.other_cars.len() == 1
            && kept.other_cars.iter().all(|car| {
                let at = Geodetic::new(car.latitude_rad, car.longitude_rad, left_at.height_m);
                car.fit == second.fit && at.to_ecef().distance(left_at.to_ecef()) < 1.0
            }),
        || {
            format!(
                "{cars} cars stand there, and besides the first {:?} are kept",
                kept.other_cars
            )
        },
    )?;
    let bikes: Vec<&KeptCraft> = kept
        .crafts
        .iter()
        .filter(|craft| craft.kind == RideKind::Motorcycle)
        .collect();
    expect(
        bikes.len() == 1 && bikes.iter().all(|kept| kept.fuel == bike.fuel),
        || format!("the motorcycle that was kept is not the one there: {bikes:?}"),
    )?;
    session.set(|input| input.use_presses += 1);
    session.run("going in", 0.2)?;
    let door = session.status();
    // It is not sold with things in it.
    let kept = choose(&mut session, choice_for(&door, "Sell the house")?)?;
    expect(kept.money_cents == door.money_cents, || {
        "a house was sold with things in it".to_owned()
    })?;
    let store = choose(&mut session, choice_for(&kept, "Take something out")?)?;
    choose(&mut session, choice_for(&store, PUT_AWAY.0)?)?;
    choose(&mut session, 0)?;
    session.set(|input| input.use_presses += 1);
    session.run("going in again", 0.2)?;
    let door = session.status();
    let sold = choose(&mut session, choice_for(&door, "Sell the house")?)?;
    let back_cents = sold.money_cents - door.money_cents;
    expect(back_cents > 0 && back_cents < paid_cents, || {
        format!("a house bought for {paid_cents} cents sold for {back_cents}")
    })?;
    // Its door is shut again once nobody is near.
    let away = out_from_door(&session, 45.0)?;
    walk_to(&mut session, "walking away", away, 1.0, 40.0)?;
    session.run("the game being kept", 2.0)?;
    let open = resource::<HouseWatch>(&session).open;
    expect(open == 0, || {
        "the house that was sold still stands open".to_owned()
    })?;
    let save: SaveGame = resource(&session);
    expect(save.homes.is_empty() && carries(&save), || {
        format!("after the sale: {:?}, {:?}", save.homes, save.belongings)
    })?;
    frames += session.frames;
    drop(session);

    let (session, _) = at_the_door(physics(), Coast::with_town()?, None, 0.0)?;
    frames += session.frames;
    Ok(HomeReport {
        paid_cents,
        back_cents,
        floor_over_ground_m,
        frames,
    })
}

#[cfg(test)]
mod tests {
    use super::super::{HOUSE_EAST_M, HOUSE_HALF_DEPTH_M, HOUSE_HALF_WIDTH_M, HOUSE_NORTH_M};
    use super::*;
    use ow_math::Transform;
    use ow_null::NullPhysics;

    #[test]
    fn nothing_a_session_puts_out_stands_in_a_building() {
        // The car and the motorcycle would go into the house from here.
        let coast = Coast::new().unwrap();
        let start = coast.place(HOUSE_EAST_M - 1.0, HOUSE_NORTH_M - HOUSE_HALF_DEPTH_M - 4.0);
        let physics = Box::new(NullPhysics::new());
        let mut session = Session::start(physics, coast, |config| {
            config.start = start;
            let _ = config.rules.set("traffic.density", 0.0);
        })
        .unwrap();
        session.run("the world being put out", 4.0).unwrap();
        let world = session.simulation.server().unwrap().world();
        let mut stood = Vec::new();
        for (entity, looks) in world.iter::<Appearance>() {
            let Appearance::Figure { kind, .. } = looks else {
                continue;
            };
            if !matches!(kind, StandIn::Car | StandIn::Bike) {
                continue;
            }
            let at = world.get::<Transform>(entity).unwrap().translation;
            let at = session.frame.to_local(at);
            let (east, north) = (at.x - HOUSE_EAST_M, -at.z - HOUSE_NORTH_M);
            assert!(
                east.abs() > HOUSE_HALF_WIDTH_M || north.abs() > HOUSE_HALF_DEPTH_M,
                "a {kind:?} stands in the house"
            );
            stood.push(*kind);
        }
        assert!(stood.contains(&StandIn::Car) && stood.contains(&StandIn::Bike));
    }

    #[test]
    fn a_house_is_bought_kept_used_and_sold() {
        let report = check_home(|| Box::new(NullPhysics::new())).unwrap();
        assert!(report.paid_cents > report.back_cents, "{report:?}");
    }

    #[test]
    fn whoever_sleeps_at_home_wakes_in_the_morning() {
        // Half past three at night at the coast.
        let save = SaveGame {
            health: 1.0,
            money_cents: 10_000_000,
            world_seconds: 1_726_917_840.0,
            ..SaveGame::default()
        };
        let sleeps = |wakes_hour: f64| {
            let (mut session, _) = at_the_door_by(
                Box::new(NullPhysics::new()),
                Coast::with_town().unwrap(),
                Some(save.clone()),
                &[("time.wakes_hour", wakes_hour)],
            )
            .unwrap();
            session.set(|input| input.use_presses += 1);
            session.run("looking the house over", 0.2).unwrap();
            let buy = choice_for(&session.status(), "Buy it").unwrap();
            let home = choose(&mut session, buy).unwrap();
            let bed = choice_for(&home, "Sleep until 08:00").ok()?;
            let woken = choose(&mut session, bed).unwrap();
            assert!(woken.panel.is_empty(), "{woken:?}");
            session.run("sleeping and getting up", 5.0).unwrap();
            Some(session.status().world_seconds - home.world_seconds)
        };
        let slept_s = sleeps(8.0).unwrap();
        assert!((slept_s / 3_600.0 - 4.5).abs() < 0.1, "{slept_s}");
        assert_eq!(sleeps(-1.0), None);
    }
}
