//! The headless checks of what a player can do about a car that has broken down.
//!
//! One has a flat tyre: somebody without a jack is told what it takes, and somebody with a
//! jack and a spare wheel changes it and is paid for both the work and the wheel. Another is
//! out of petrol, and a can of it gets it going. A third is lifted by a tow truck and brought
//! to the gas station. Somebody's own car with a wheel missing gets a spare one the same way.

use super::breakdown::until_one_stands;
use super::fares::drive_to;
use super::pets::use_item;
use super::sound::said;
use super::strike::resource;
use super::town::choose;
use super::traversal::walk_to;
use super::{Coast, Moment, SHOP_EAST_M, Session, expect};
use crate::play::BreakdownWatch;
use ow_economy::ShopKind;
use ow_geo::Geodetic;
use ow_inventory::Catalogue;
use ow_port_physics::PhysicsPort;
use ow_props::Prop;
use ow_session::{
    Appearance, CarFit, CarLook, PlayerActivity, PrimitiveShape, SaveGame, SavedCar, StandIn,
};
use ow_sound::NoiseKind;
use ow_traffic::{BreakdownRules, Fault};
use ow_vehicles::{Held, Parts, TOW_TRUCK_PAINTS, car_part};

/// How long the work takes in the check, in seconds.
const TAKES_S: f64 = 3.0;
/// What the driver gives for help and for a tow, in dollars.
const THANKS: (f64, f64) = (25.0, 60.0);
/// How far south of the middle of the street the tow truck waits, in metres, and from how far
/// off it may lift a car in the check.
const TRUCK_NORTH_M: f64 = 4.5;
const REACH_M: f64 = 15.0;
/// Where the player's own car stands, in metres east and north of them.
const OWN_CAR_AT_M: (f64, f64) = (2.4, 0.0);

/// What the check of help at the roadside measured.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RoadsideReport {
    /// What the driver gave for a changed wheel, and for a can of petrol, in cents.
    pub for_wheel_cents: i64,
    /// See [`RoadsideReport::for_wheel_cents`].
    pub for_petrol_cents: i64,
    /// How many frames the sessions took.
    pub frames: u32,
}

/// What the check of a tow measured.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TowInReport {
    /// What the driver gave, in cents.
    pub paid_cents: i64,
    /// How many frames the sessions took.
    pub frames: u32,
}

/// A street with cars on it that break down in one way, and a player who carries `items`.
fn start(
    physics: Box<dyn PhysicsPort>,
    rules: &[(&str, f64)],
    items: &[&str],
    car: Option<(CarLook, Parts, (f64, f64), f64)>,
) -> Result<Session, String> {
    let mut coast = Coast::with_town()?;
    coast.shop_kind = ShopKind::Fuel;
    let carried: Vec<(String, u32)> = items.iter().map(|item| ((*item).to_owned(), 1)).collect();
    let save = car.map(|(look, parts, (east_m, north_m), heading_rad)| {
        let (here, at) = (coast.place(0.0, 0.0), coast.place(east_m, north_m));
        SaveGame {
            latitude_rad: here.latitude_rad,
            longitude_rad: here.longitude_rad,
            health: 1.0,
            // A saved game brings its own bag.
            belongings: carried.clone(),
            car: Some(SavedCar {
                latitude_rad: at.latitude_rad,
                longitude_rad: at.longitude_rad,
                height_m: None,
                heading_rad,
                health: 1.0,
                look: Some(look),
                fit: CarFit {
                    fuel: 1.0,
                    stages: [0; 3],
                    parts,
                    dirt: 0.0,
                },
                boot: Vec::new(),
            }),
            ..SaveGame::default()
        }
    });
    let mut session = Session::start(physics, coast, |config| {
        config.load = save;
        config.carries.clone_from(&carried);
        for (rule, value) in [
            ("breakdown.every_s", 1.0),
            ("breakdown.stands_s", 1e6),
            ("breakdown.pours_s", TAKES_S),
            ("breakdown.changes_s", TAKES_S),
            ("breakdown.thanks_dollars", THANKS.0),
            ("breakdown.tow_dollars", THANKS.1),
            ("conflict.enabled", 0.0),
            ("time.fixed_hour", 12.0),
            ("traffic.density", 4.0),
            ("traffic.parked_share", 0.0),
            ("ecology.plants", 0.0),
        ]
        .iter()
        .chain(rules)
        {
            let _ = config.rules.set(rule, *value);
        }
    })?;
    session.until("standing on the ground", 20.0, |m| {
        m.activity == PlayerActivity::OnFoot
    })?;
    Ok(session)
}

/// A tow truck beside the street, so far east and facing that way.
fn tow_truck((east_m, heading_rad): (f64, f64)) -> (CarLook, Parts, (f64, f64), f64) {
    let look = CarLook::as_made(TOW_TRUCK_PAINTS[0]);
    (look, Parts::WHOLE, (east_m, TRUCK_NORTH_M), heading_rad)
}

/// Has somebody put a spare wheel on their own car, which has one missing.
fn change_own_wheel(physics: Box<dyn PhysicsPort>) -> Result<u32, String> {
    let parts = Parts::WHOLE.with(car_part::WHEELS, Held::Off);
    let look = CarLook::as_made([0.5, 0.1, 0.1]);
    let car = (look, parts, OWN_CAR_AT_M, 0.0);
    let quiet = [("breakdown.enabled", 0.0), ("traffic.density", 0.0)];
    let mut session = start(physics, &quiet, &["car-jack", "spare-wheel"], Some(car))?;
    let missing = |session: &Session| {
        let world = session.simulation.server().map(|server| server.world());
        let all = world
            .into_iter()
            .flat_map(|world| world.iter::<Appearance>());
        all.filter(|(_, look)| {
            matches!(look, Appearance::Figure { kind: StandIn::Car, dents, .. }
                if dents.parts() != Parts::WHOLE)
        })
        .count()
    };
    let before = missing(&session);
    let told = use_item(&mut session, "Spare wheel")?;
    session.run("the wheel on the car", 0.5)?;
    let after = missing(&session);
    expect((before, after) == (1, 0), || {
        format!("{before} cars lacked a wheel and {after} do now: {told:?}")
    })?;
    let told = use_item(&mut session, "Car jack")?;
    expect(told.contains("sound"), || {
        format!("the jack is gone or the wheel is: {told:?}")
    })?;
    Ok(session.frames)
}

/// Waits until one stands and walks up to where somebody would work on it.
fn walk_up(session: &mut Session, fault: Fault) -> Result<(), String> {
    until_one_stands(session)?;
    let watch: BreakdownWatch = resource(session);
    expect(watch.fault == Some(fault), || {
        format!("it is not {fault:?} that is wrong: {watch:?}")
    })?;
    let at = watch.stands_at.ok_or("it does not stand any more")?;
    let at = session.around(&[at]).first().copied();
    let at = at.ok_or("nowhere to go")?;
    walk_to(session, "walking to the car", at, 2.0, 120.0)?;
    session.run("standing there", 0.5)?;
    Ok(())
}

/// How many of a thing are shown.
fn shown(session: &Session, prop: Prop) -> usize {
    let world = session.simulation.server().map(|server| server.world());
    let all = world
        .into_iter()
        .flat_map(|world| world.iter::<Appearance>());
    all.filter(|(_, look)| {
        matches!(look, Appearance::Primitive { shape: PrimitiveShape::Prop(is), .. } if *is == prop)
    })
    .count()
}

/// Does what is offered and gives what was paid for it, in cents.
fn help(session: &mut Session, offered: &str) -> Result<i64, String> {
    let before = session.status();
    expect(before.prompt.contains(offered), || {
        format!("{offered:?} is not offered: {:?}", before.prompt)
    })?;
    session.set(|input| input.use_presses += 1);
    session.run("working on it", TAKES_S + 1.0)?;
    let watch: BreakdownWatch = resource(session);
    expect(watch.helped == 1, || {
        format!("the car does not go on: {watch:?}")
    })?;
    Ok(session.status().money_cents - before.money_cents)
}

/// Has a player change a wheel and pour in petrol on the adapter `physics` makes, and reports
/// how it went, or says what went wrong.
pub fn check_roadside(
    physics: impl Fn() -> Box<dyn PhysicsPort>,
) -> Result<RoadsideReport, String> {
    let tyre = [
        ("breakdown.empty_share", 0.0),
        ("breakdown.tyre_share", 1.0),
        ("breakdown.spare_share", 0.0),
        ("refuel.enabled", 0.0),
    ];
    let flat = Fault::Tyre { has_spare: false };
    let mut session = start(physics(), &tyre, &[], None)?;
    walk_up(&mut session, flat)?;
    let prompt = session.status().prompt;
    expect(prompt.contains("a car jack and a spare wheel"), || {
        format!("nobody says what a flat tyre takes: {prompt:?}")
    })?;
    session.set(|input| input.use_presses += 1);
    session.run("having nothing to help with", TAKES_S + 1.0)?;
    let watch: BreakdownWatch = resource(&session);
    expect(watch.helped == 0, || {
        "somebody changed a wheel with bare hands".to_owned()
    })?;
    let mut frames = session.frames;
    drop(session);

    let price = |item: &str| {
        Catalogue::built_in()
            .get(item)
            .map_or(0, |it| it.price_cents)
    };
    let rules = BreakdownRules {
        thanks_dollars: THANKS.0,
        ..BreakdownRules::default()
    };
    let mut session = start(physics(), &tyre, &["car-jack", "spare-wheel"], None)?;
    walk_up(&mut session, flat)?;
    let before = session.status();
    session.set(|input| input.use_presses += 1);
    session.run("the car on the jack", TAKES_S * 0.5)?;
    let lying = (
        shown(&session, Prop::CarJack),
        shown(&session, Prop::SpareWheel),
    );
    expect(lying == (1, 1), || {
        format!(
            "no jack and wheel lie by the car: {lying:?}, {:?}",
            before.prompt
        )
    })?;
    session.run("putting the wheel on", TAKES_S)?;
    let watch: BreakdownWatch = resource(&session);
    let after = session.status();
    let for_wheel_cents = after.money_cents - before.money_cents;
    expect(
        watch.helped == 1 && for_wheel_cents == rules.thanks_for_cents(price("spare-wheel")),
        || format!("the wheel is not changed: {watch:?}, paid {for_wheel_cents}"),
    )?;
    expect(shown(&session, Prop::CarJack) == 0, || {
        "the jack still lies there".to_owned()
    })?;
    let heard = [NoiseKind::Burst, NoiseKind::Jack, NoiseKind::Ratchet].map(|k| said(&session, k));
    expect(!heard.contains(&0), || {
        format!("no tyre, jack or wrench is heard: {heard:?}")
    })?;
    frames += session.frames;
    drop(session);

    // Every tank is as good as empty.
    let dry = [
        ("breakdown.every_s", 1e6),
        ("breakdown.apart_s", 0.0),
        ("refuel.begins_least", 0.0),
        ("fuel.burns", 4_000.0),
    ];
    let mut session = start(physics(), &dry, &["petrol-can"], None)?;
    walk_up(&mut session, Fault::Empty)?;
    let for_petrol_cents = help(&mut session, "pour your can of petrol in")?;
    expect(
        for_petrol_cents == rules.thanks_for_cents(price("petrol-can")),
        || format!("the can of petrol brought {for_petrol_cents}"),
    )?;
    expect(said(&session, NoiseKind::Pours) > 0, || {
        "nobody hears the petrol run".to_owned()
    })?;
    frames += session.frames;
    drop(session);
    frames += change_own_wheel(physics())?;
    Ok(RoadsideReport {
        for_wheel_cents,
        for_petrol_cents,
        frames,
    })
}

/// Has a player lift a car off the roadside with a tow truck and bring it to the gas station
/// on the adapter `physics` makes, and reports how it went, or says what went wrong.
pub fn check_tow_in(physics: impl Fn() -> Box<dyn PhysicsPort>) -> Result<TowInReport, String> {
    let rules = [
        ("breakdown.empty_share", 1.0),
        ("refuel.enabled", 0.0),
        ("hitch.reach_m", REACH_M),
        ("hitch.draws_s", 5.0),
    ];
    // Once to see where one stands, and once more with the truck there.
    let mut first = start(physics(), &rules, &[], Some(tow_truck((0.0, 0.0))))?;
    until_one_stands(&mut first)?;
    let place = |session: &Session| -> Result<(f64, f64), String> {
        let at: Option<Geodetic> = resource::<BreakdownWatch>(session).stands_at;
        let around = at.and_then(|at| session.around(&[at]).first().copied());
        around.ok_or_else(|| "it does not stand any more".to_owned())
    };
    let (its_east_m, _) = place(&first)?;
    let mut frames = first.frames;
    drop(first);
    let towards = if its_east_m < SHOP_EAST_M { 1.0 } else { -1.0 };
    let truck = (
        its_east_m + towards * 6.0,
        towards * std::f64::consts::FRAC_PI_2,
    );
    let mut session = start(physics(), &rules, &[], Some(tow_truck(truck)))?;
    until_one_stands(&mut session)?;
    let by_door = (truck.0, TRUCK_NORTH_M - 2.4);
    walk_to(&mut session, "walking to the truck", by_door, 0.5, 120.0)?;
    session.set(|input| input.use_presses += 1);
    session.run("opening it", 0.2)?;
    if !session.status().panel.is_empty() {
        choose(&mut session, 1)?;
    }
    let is_in = |m: &Moment| m.activity == PlayerActivity::Driving;
    session.until("getting in", 3.0, is_in)?;
    session.run("sitting", 0.5)?;
    let prompt = session.status().prompt;
    expect(prompt.contains("lift the car"), || {
        let at = place(&session);
        format!("the car at {at:?} is not offered from {truck:?}: {prompt:?}")
    })?;
    choose(&mut session, 1)?;
    session.run("lifting it", 6.0)?;
    let watch: BreakdownWatch = resource(&session);
    expect(watch.hooked == 1, || {
        format!("the car is not on the hook: {watch:?}")
    })?;
    let station = Coast::with_town()?.place(SHOP_EAST_M, 0.0);
    drive_to(&mut session, "driving to the gas station", station, truck.1)?;
    session.set(|input| input.jump = true);
    session.run("standing", 3.0)?;
    let before = session.status();
    choose(&mut session, 1)?;
    let at = session.run("letting it down", 1.0)?;
    let at = (at.east_m, at.north_m);
    let paid_cents = session.status().money_cents - before.money_cents;
    let watch: BreakdownWatch = resource(&session);
    expect(watch.towed == 1 && paid_cents > 0, || {
        format!(
            "nobody paid for the tow at {at:.1?}: {watch:?}, {:?}",
            before.prompt
        )
    })?;
    frames += session.frames;
    Ok(TowInReport { paid_cents, frames })
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_null::NullPhysics;

    #[test]
    fn a_player_changes_a_wheel_and_brings_petrol() {
        let report = check_roadside(|| Box::new(NullPhysics::new())).unwrap();
        assert!(report.for_wheel_cents > 2_500, "{report:?}");
        assert!(report.for_petrol_cents > 2_500, "{report:?}");
    }
}
