//! The headless check of motorcycles, boats and aircraft that burn.
//!
//! A motorcycle burns until it is black and its tank empty, and is as it was once it has been
//! paid for. A boat burns on the sea, puts its player in the water and goes down, and another
//! lies where it was. A helicopter that burns in the air loses its engine and comes down. With the rule off
//! none of them burns.

use super::garage::seated_in;
use super::medics::count;
use super::sound::heard_in;
use super::strike::resource;
use super::town::choose;
use super::{Coast, Session, expect};
use crate::play::{BurnCar, CarFireWatch};
use ow_port_physics::PhysicsPort;
use ow_session::{Appearance, PlayerActivity, RideKind, StandIn};
use ow_sound::NoiseKind;
use ow_vehicles::Parts;

/// What is held fixed in all of them.
const RULES: [(&str, f64); 6] = [
    ("car_fire.a_day", 0.0),
    ("car_fire.smokes_s", 2.0),
    ("car_fire.grows_s", 4.0),
    ("car_fire.burns_s", 12.0),
    ("car_fire.sinks_s", 4.0),
    ("traffic.density", 0.0),
];

/// What the check of burning motorcycles, boats and aircraft measured.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CraftFireReport {
    /// What it cost to have a burnt motorcycle mended, in cents.
    pub mended_cents: i64,
    /// How long it was from the first smoke until a boat had gone down, in seconds.
    pub sank_after_s: f64,
    /// How far a helicopter had come down 15 s after its engine caught fire, in metres.
    pub came_down_m: f64,
    /// How many frames the sessions took.
    pub frames: u32,
}

fn burn(session: &mut Session) -> Result<(), String> {
    let server = session.simulation.server_mut().ok_or("no server half")?;
    server.world_mut().insert_resource(BurnCar::Craft);
    Ok(())
}

/// How bright the paint of the darkest such vehicle is, as the sum of its three colours.
fn brightness(session: &Session, of: StandIn) -> Result<f32, String> {
    let server = session.simulation.server().ok_or("no server half")?;
    let looks = server.world().iter::<Appearance>();
    looks
        .filter_map(|(_, look)| match look {
            Appearance::Figure {
                kind,
                color: [red, green, blue, _],
                ..
            } if *kind == of => Some(red + green + blue),
            _ => None,
        })
        .min_by(f32::total_cmp)
        .ok_or_else(|| format!("there is no {of:?}"))
}

/// Burns a motorcycle under its rider and pays for it.
fn motorcycle(physics: Box<dyn PhysicsPort>) -> Result<(i64, u32), String> {
    let kept = (RideKind::Motorcycle, 1.0, Parts::WHOLE);
    let mut session = seated_in(physics, Coast::new()?, (20.0, -20.0), kept, &RULES)?;
    let paint = brightness(&session, StandIn::Bike)?;
    burn(&mut session)?;
    session.run("smoke from the engine", 1.0)?;
    let told = session.status().prompt;
    expect(told.contains("motorcycle is on fire"), || {
        format!("nobody says that the motorcycle is on fire: {told:?}")
    })?;
    expect(count(&session, StandIn::CarFire) == 1, || {
        "nothing shows that a motorcycle burns".to_owned()
    })?;
    session.run("sitting in the flames", 4.0)?;
    let before = choose(&mut session, 2)?;
    let health = session.status().health;
    expect(health < 0.98 && health > 0.0, || {
        format!("the flames left their rider {health} of their health")
    })?;
    session.run("burning out", 15.0)?;
    let black = brightness(&session, StandIn::Bike)?;
    let fuel = session.status().fuel;
    expect(black < 0.15 && paint > 0.15 && fuel <= 0.0, || {
        format!("a burnt motorcycle is {black} bright after {paint}, with {fuel} in its tank")
    })?;
    session.run("the smoke going", 26.0)?;
    let paid = choose(&mut session, 2)?;
    let mended_cents = before.money_cents - paid.money_cents;
    let again = brightness(&session, StandIn::Bike)?;
    expect(mended_cents > 0 && (again - paint).abs() < 1e-3, || {
        format!("{mended_cents} cents left a motorcycle {again} bright that was {paint}")
    })?;
    Ok((mended_cents, session.frames))
}

/// Burns a boat on the sea until it has gone down.
fn boat(physics: Box<dyn PhysicsPort>) -> Result<(f64, u32), String> {
    let kept = (RideKind::Boat, 1.0, Parts::WHOLE);
    let mut session = seated_in(physics, Coast::new()?, (0.0, -240.0), kept, &RULES)?;
    let boats = count(&session, StandIn::Boat);
    burn(&mut session)?;
    let mut sank_after_s = 0.0;
    while resource::<CarFireWatch>(&session).sunk == 0 {
        session.run("a boat burning", 0.5)?;
        sank_after_s += 0.5;
        expect(sank_after_s < 30.0, || {
            format!(
                "a burning boat does not go down: {:?}",
                resource::<CarFireWatch>(&session)
            )
        })?;
    }
    let status = session.status();
    expect(
        status.activity != PlayerActivity::Boating && count(&session, StandIn::Boat) == boats,
        || format!("after a boat went down: {status:?}"),
    )?;
    heard_in(&session, &[NoiseKind::HullSinks])?;
    Ok((sank_after_s, session.frames))
}

/// Takes a helicopter up, has it burn and watches it come down.
fn helicopter(physics: Box<dyn PhysicsPort>) -> Result<(f64, u32), String> {
    let kept = (RideKind::Helicopter, 1.0, Parts::WHOLE);
    let mut session = seated_in(physics, Coast::new()?, (0.0, -20.0), kept, &RULES)?;
    session.set(|input| input.jump = true);
    session.until("taking off", 60.0, |m| m.above_m > 60.0)?;
    burn(&mut session)?;
    session.run("smoke in the air", 1.0)?;
    let told = session.status().prompt;
    expect(told.contains("press E to jump"), || {
        format!("nobody says to get out of a burning helicopter: {told:?}")
    })?;
    let from_m = session.run("flying on", 0.1)?.above_m;
    let to_m = session.run("the engine dying", 15.0)?.above_m;
    let came_down_m = from_m - to_m;
    expect(came_down_m > 10.0, || {
        format!("a burning helicopter went from {from_m:.0} m to {to_m:.0} m")
    })?;
    heard_in(&session, &[NoiseKind::FireWarning, NoiseKind::Sputter])?;
    Ok((came_down_m, session.frames))
}

/// Has motorcycles, boats and aircraft burn on the engine `physics` makes and reports what came
/// of it, or says what went wrong.
pub fn check_craft_fire(
    physics: impl Fn() -> Box<dyn PhysicsPort>,
) -> Result<CraftFireReport, String> {
    let kept = (RideKind::Motorcycle, 1.0, Parts::WHOLE);
    let off = [("car_fire.crafts", 0.0), ("traffic.density", 0.0)];
    let mut session = seated_in(physics(), Coast::new()?, (20.0, -20.0), kept, &off)?;
    burn(&mut session)?;
    session.run("nothing burning", 1.0)?;
    let watch: CarFireWatch = resource(&session);
    expect(watch.lit == 0, || {
        "a motorcycle burns though none should".to_owned()
    })?;
    let mut frames = session.frames;
    drop(session);
    let (mended_cents, took) = motorcycle(physics())?;
    frames += took;
    let (sank_after_s, took) = boat(physics())?;
    frames += took;
    let (came_down_m, took) = helicopter(physics())?;
    Ok(CraftFireReport {
        mended_cents,
        sank_after_s,
        came_down_m,
        frames: frames + took,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_null::NullPhysics;

    #[test]
    fn motorcycles_boats_and_aircraft_burn_on_the_null_engine() {
        let report = check_craft_fire(|| Box::new(NullPhysics::new())).unwrap();
        assert!(report.sank_after_s > 14.0, "{report:?}");
    }
}
