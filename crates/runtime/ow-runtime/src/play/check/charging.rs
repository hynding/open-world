//! The headless check of an electric car.
//!
//! A player gets into an electric car whose battery is nearly flat, beside a
//! street light with a charging post. They are told that it is low, that petrol
//! is no good for it, and what charging it costs. They plug it in: the battery
//! fills and their money goes with it, until the mains go off. Plugged in
//! again and unplugged, it pulls away without an engine, gives something
//! back when it brakes, and says so.

use super::blackout::cut;
use super::equipment::from_bag;
use super::strike::resource;
use super::town::{choice_for, choose};
use super::{Coast, LEVEL, Session, expect};
use crate::car_mesh::is_electric;
use crate::play::ChargingWatch;
use ow_built::{BuiltTile, street_lights};
use ow_geo::{Geodetic, LocalFrame, TileId};
use ow_math::DVec3;
use ow_port_physics::PhysicsPort;
use ow_session::{
    Appearance, CarFit, CarLook, PlayerActivity, ReplicatedEntity, SaveGame, SavedCar,
};

/// The paint an electric car was made in, as linear red, green and blue.
const PAINT: [f32; 3] = [0.837, 0.9, 0.954];
/// How far out from the post toward the road the car and the player stand,
/// in metres.
const CAR_OUT_M: f64 = 3.0;
const PLAYER_OUT_M: f64 = 1.0;
/// How full the battery is at first, as a share.
const NEARLY_FLAT: f32 = 0.1;
/// What the player has, in cents.
const HAS_CENTS: i64 = 10_000;

/// What the check of an electric car measured.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ChargingReport {
    /// What was paid for the electricity, in cents.
    pub paid_cents: i64,
    /// How full the battery was when it was unplugged, 0 to 1.
    pub charged_to: f64,
    /// How fast the car went a few seconds after it set off, in metres per
    /// second.
    pub speed_m_s: f64,
    /// How many frames the session took.
    pub frames: u32,
}

/// Where a post that cars can be charged at stands on the coast's main road,
/// and the way out over the road from it, in radians clockwise from north.
fn post_on(coast: &Coast) -> Result<(Geodetic, f64), String> {
    let (road, _) = coast.bus_road();
    let mut tile = BuiltTile::empty(TileId::containing(
        LEVEL,
        coast.start.latitude_rad,
        coast.start.longitude_rad,
    ));
    tile.roads.push(road);
    street_lights(&tile)
        .into_iter()
        .find(|light| light.charges)
        .map(|light| {
            let (longitude, latitude) = (light.point.longitude_deg, light.point.latitude_deg);
            let foot = Geodetic::from_degrees(latitude, longitude, f64::from(light.base_m));
            (foot, light.heading_rad)
        })
        .ok_or_else(|| "no street light on the road charges cars".to_owned())
}

/// Charges an electric car and drives it on the adapter `physics` makes, and
/// reports how that went, or says what went wrong.
pub fn check_charging(
    physics: impl Fn() -> Box<dyn PhysicsPort>,
) -> Result<ChargingReport, String> {
    use PlayerActivity::{Driving, OnFoot};
    expect(is_electric([PAINT[0], PAINT[1], PAINT[2], 1.0]), || {
        "the paint is not that of an electric car".to_owned()
    })?;
    let mut coast = Coast::new()?;
    coast.bus_road = true;
    let (post, heading_rad) = post_on(&coast)?;
    let frame = LocalFrame::at(post);
    let out = |out_m: f64| {
        let way = DVec3::new(heading_rad.sin(), 0.0, -heading_rad.cos());
        Geodetic::from_ecef(frame.to_world(way * out_m))
    };
    let (here, car) = (out(PLAYER_OUT_M), out(CAR_OUT_M));
    let save = SaveGame {
        latitude_rad: here.latitude_rad,
        longitude_rad: here.longitude_rad,
        health: 1.0,
        money_cents: HAS_CENTS,
        belongings: vec![("petrol-can".to_owned(), 1)],
        car: Some(SavedCar {
            latitude_rad: car.latitude_rad,
            longitude_rad: car.longitude_rad,
            height_m: None,
            heading_rad: 0.0,
            health: 1.0,
            look: Some(CarLook::as_made(PAINT)),
            fit: CarFit {
                fuel: NEARLY_FLAT,
                stages: [0; 3],
                parts: ow_vehicles::Parts::WHOLE,
                dirt: 0.0,
            },
            boot: Vec::new(),
        }),
        ..SaveGame::default()
    };
    let mut session = Session::start(physics(), coast, |config| {
        config.load = Some(save);
        for (rule, value) in [
            ("traffic.density", 0.0),
            ("traffic.parked_share", 0.0),
            ("time.fixed_hour", 3.5),
        ] {
            let _ = config.rules.set(rule, value);
        }
    })?;
    session.until("standing on the ground", 20.0, |m| m.activity == OnFoot)?;
    session.run("the car being put out", 2.0)?;

    let refused = from_bag(&mut session, "Can of petrol", false)?;
    expect(
        refused.panel.iter().any(|line| line.contains("electric")),
        || format!("petrol was poured into a battery: {:?}", refused.panel),
    )?;
    session.set(|input| input.use_presses += 1);
    session.run("looking the car over", 0.3)?;
    let before = session.status();
    // E closes the list now and gets into nothing.
    expect(!before.prompt.contains("Press E"), || {
        format!("over an open list it says {:?}", before.prompt)
    })?;
    let line = choice_for(&before, "Charge it, it is 10% full")?;
    choose(&mut session, line)?;
    session.run("charging", 20.0)?;
    let watch: ChargingWatch = resource(&session);
    let paid = before.money_cents - session.status().money_cents;
    let cables = |session: &Session| {
        let is_cable = |entity: &&ReplicatedEntity| matches!(entity.appearance, Appearance::Primitive { size, .. } if size.x < 0.05);
        session.simulation.client().map_or(0, |client| {
            client.snapshot().entities.iter().filter(is_cable).count()
        })
    };
    expect(cables(&session) > 0, || {
        "no cable is drawn to the car".to_owned()
    })?;
    expect(
        watch.plugged_in == 1 && paid > 0 && watch.paid_cents == paid,
        || format!("charging is not paid for: {watch:?}, {paid} cents"),
    )?;

    // A power cut ends it.
    cut(&mut session, 3.0)?;
    session.run("the mains being off", 1.0)?;
    let dark: ChargingWatch = resource(&session);
    expect(dark.plugged_in == 0, || {
        format!("a car charges with the mains off: {dark:?}")
    })?;
    session.run("the mains coming back", 4.0)?;
    if session.status().panel.is_empty() {
        session.set(|input| input.use_presses += 1);
        session.run("looking the car over again", 0.3)?;
    }
    let line = choice_for(&session.status(), "Charge it")?;
    choose(&mut session, line)?;
    session.run("charging on", 5.0)?;
    let line = choice_for(&session.status(), "Unplug it")?;
    choose(&mut session, line)?;
    let watch: ChargingWatch = resource(&session);
    expect(watch.plugged_in == 0 && watch.begun == 2, || {
        format!("the car was not unplugged: {watch:?}")
    })?;
    expect(cables(&session) == 0, || {
        "the cable still hangs there".to_owned()
    })?;
    let paid_cents = HAS_CENTS - session.status().money_cents;

    choose(&mut session, 1)?;
    session.until("getting in", 3.0, |m| m.activity == Driving)?;
    let sits = session.status();
    let charged_to = f64::from(sits.fuel);
    expect((0.2..0.5).contains(&charged_to), || {
        format!("the battery is {charged_to:.2} full")
    })?;
    session.set(|input| input.forward = 1.0);
    let fast = session.run("pulling away", 4.0)?;
    let drives = session.status();
    expect(
        fast.speed_m_s > 8.0 && drives.engine_rpm == 0.0 && drives.gear == 1,
        || format!("an electric car does not go as one: {fast:?}, {drives:?}"),
    )?;
    expect(drives.fuel < sits.fuel, || "it draws nothing".to_owned())?;
    session.set(|input| input.forward = -1.0);
    session.run("braking", 1.0)?;
    let given_back = session.status().fuel;
    expect(given_back > drives.fuel, || {
        format!(
            "braking gives nothing back: {} and then {given_back}",
            drives.fuel
        )
    })?;
    Ok(ChargingReport {
        paid_cents,
        charged_to,
        speed_m_s: fast.speed_m_s,
        frames: session.frames,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_null::NullPhysics;

    #[test]
    fn an_electric_car_is_charged_and_driven() {
        let report = check_charging(|| Box::new(NullPhysics::new())).unwrap();
        assert!(report.paid_cents > 100, "{report:?}");
    }
}
