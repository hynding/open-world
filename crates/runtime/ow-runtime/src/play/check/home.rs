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
use crate::play::HouseWatch;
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

/// What the check of a house measured.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HomeReport {
    /// What the house cost, in cents.
    pub paid_cents: i64,
    /// What selling it gave back, in cents.
    pub back_cents: i64,
    /// How many frames the sessions took.
    pub frames: u32,
}

/// Starts a session down the street from the house, walks up to its front
/// door, and says what is offered there.
fn at_the_door(
    physics: Box<dyn PhysicsPort>,
    load: Option<SaveGame>,
    enabled: f64,
) -> Result<(Session, PlayerStatus), String> {
    let coast = Coast::with_town()?;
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
            // Nobody about to be talked to instead.
            ("time.fixed_hour", 3.5),
            ("economy.starting_money", MONEY),
            ("property.enabled", enabled),
        ] {
            let _ = config.rules.set(rule, value);
        }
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
    if enabled < 0.5 {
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

/// Buys, uses and sells a house on the adapter `physics` makes and reports
/// what it cost, or says what went wrong.
pub fn check_home(physics: impl Fn() -> Box<dyn PhysicsPort>) -> Result<HomeReport, String> {
    let (mut session, offered) = at_the_door(physics(), None, 1.0)?;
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
        },
    };
    save.other_cars = vec![second];
    // So does a motorcycle, on the reserve.
    let bike = KeptCraft {
        kind: RideKind::Motorcycle,
        latitude_rad: left_at.latitude_rad,
        longitude_rad: left_at.longitude_rad,
        height_m: None,
        heading_rad: 1.0,
        fuel: 0.25,
    };
    save.crafts = vec![bike];
    let save = SaveGame::decode(&save.encode()).map_err(|error| error.to_string())?;
    let mut frames = session.frames;
    drop(session);

    // Another day.
    let (mut session, offered) = at_the_door(physics(), Some(save), 1.0)?;
    expect(offered.prompt == "Press E to go in at home", || {
        format!("the house is no longer the player's: {offered:?}")
    })?;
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
    session.run("the game being kept", 2.0)?;
    let save: SaveGame = resource(&session);
    expect(save.homes.is_empty() && carries(&save), || {
        format!("after the sale: {:?}, {:?}", save.homes, save.belongings)
    })?;
    frames += session.frames;
    drop(session);

    let (session, _) = at_the_door(physics(), None, 0.0)?;
    frames += session.frames;
    Ok(HomeReport {
        paid_cents,
        back_cents,
        frames,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_null::NullPhysics;

    #[test]
    fn a_house_is_bought_kept_used_and_sold() {
        let report = check_home(|| Box::new(NullPhysics::new())).unwrap();
        assert!(report.paid_cents > report.back_cents, "{report:?}");
    }
}
