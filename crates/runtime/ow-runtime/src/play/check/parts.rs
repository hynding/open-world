//! The headless check of vehicles that come apart.
//!
//! A player whose car is held together badly runs into traffic: parts of both cars come off
//! and lie on the road. The save has the car without them. The player has it mended, and it is
//! whole again while the parts still lie there. A motorcycle that hits a house loses parts
//! too, where the engine has walls. A boat without its motor is paddled until a new one is
//! paid for, a motorcycle without its front wheel does not get going, and a helicopter without
//! its tail rotor turns round and round.

use super::collide::{run_into_traffic, traffic};
use super::garage::seated_in;
use super::medics::count;
use super::strike::resource;
use super::town::{choice_for, choose};
use super::{Coast, HOUSE_EAST_M, HOUSE_NORTH_M, Session, expect};
use ow_port_physics::PhysicsPort;
use ow_session::{Appearance, PlayerActivity, RideKind, SaveGame, StandIn};
use ow_vehicles::{Held, Parts, bike_part, boat_part, helicopter_part};

/// How strong the fixings are in the crash with traffic, against those as shipped.
const HELD_BADLY: f64 = 0.15;
/// How far south of the house a motorcycle sets off towards it, in metres.
const RUN_UP_M: f64 = 32.0;
/// Where the boat lies, in metres east and north of the start: far enough out to drive north.
const BOAT_AT_M: (f64, f64) = (0.0, -240.0);

/// What the check of vehicles that come apart measured.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PartsReport {
    /// How many parts the crash with traffic took off the two cars.
    pub off_cars: usize,
    /// What it cost to have the player's car mended, in cents.
    pub mended_cents: i64,
    /// How many parts a house took off a motorcycle. `None` on an engine without walls.
    pub off_motorcycle: Option<usize>,
    /// How fast a boat went without its motor and with a new one, in metres per second.
    pub boat_m_s: (f64, f64),
    /// How many times a helicopter without its tail rotor turned round in ten seconds.
    pub turns: f64,
    /// How many frames the sessions took.
    pub frames: u32,
}

/// How the parts of whatever the player sits in are held.
fn own_parts(session: &Session) -> Parts {
    let save: SaveGame = resource(session);
    save.car.map_or(Parts::WHOLE, |car| car.fit.parts)
}

/// How many vehicles are shown with something loose or missing.
fn incomplete(session: &Session, of: StandIn) -> usize {
    session.simulation.server().map_or(0, |server| {
        let looks = server.world().iter::<Appearance>();
        looks
            .filter(|(_, look)| {
                matches!(look, Appearance::Figure { kind, dents, .. }
                    if *kind == of && dents.parts() != Parts::WHOLE)
            })
            .count()
    })
}

/// Runs into traffic, and has the car mended. Returns how many parts came off, what mending
/// cost in cents, and how many frames that took.
fn crash_and_mend(physics: Box<dyn PhysicsPort>) -> Result<(usize, i64, u32), String> {
    let mut session = Session::start(physics, Coast::with_town()?, |config| {
        config.set_local_hour(12.0);
        for (rule, value) in [
            ("traffic.density", 4.0),
            ("conflict.enabled", 0.0),
            ("law.enabled", 0.0),
            // A car on fire is not mended; `car_fire.rs` tries that.
            ("car_fire.lights_a_blow", 0.0),
            ("parts.strength", HELD_BADLY),
            ("economy.starting_money", 2_000.0),
        ] {
            let _ = config.rules.set(rule, value);
        }
    })?;
    run_into_traffic(&mut session)?;
    session.run("the parts coming off", 2.0)?;
    let off_cars = count(&session, StandIn::CarPart);
    expect(off_cars >= 2, || {
        format!(
            "{off_cars} parts came off after a crash at {:.1} m/s",
            traffic(&session).last_closing_m_s
        )
    })?;
    expect(incomplete(&session, StandIn::Car) >= 1, || {
        "no car is shown without its parts".to_owned()
    })?;
    let kept = own_parts(&session);
    expect(kept != Parts::WHOLE, || {
        format!("the save has the car whole: {kept:?}")
    })?;

    session.set(|input| input.jump = true);
    session.until("coming to rest", 10.0, |m| m.speed_m_s.abs() < 0.3)?;
    session.set(|input| {
        input.jump = false;
        input.use_presses += 1;
    });
    session.until("getting out", 5.0, |m| m.activity == PlayerActivity::OnFoot)?;
    session.set(|input| input.use_presses += 1);
    session.run("looking at the car", 0.5)?;
    let before = session.status();
    let told = before.panel.first().cloned().unwrap_or_default();
    expect(
        told.contains("Missing: ") || told.contains("Loose: "),
        || format!("the panel does not say what is missing: {:?}", before.panel),
    )?;
    let mend = choice_for(&before, "Mend it")?;
    let paid = choose(&mut session, mend)?;
    let mended_cents = before.money_cents - paid.money_cents;
    session.run("the car being mended", 25.0)?;
    let kept = own_parts(&session);
    expect(mended_cents > 0 && kept == Parts::WHOLE, || {
        format!("{mended_cents} cents left the car like this: {kept:?}")
    })?;
    let lying = count(&session, StandIn::CarPart);
    expect(lying >= off_cars, || {
        format!("of {off_cars} parts on the road {lying} are left")
    })?;
    Ok((off_cars, mended_cents, session.frames))
}

/// Rides a motorcycle into the house. Returns how many parts came off it.
fn ride_into_the_house(physics: Box<dyn PhysicsPort>) -> Result<(usize, u32), String> {
    let at = (HOUSE_EAST_M, HOUSE_NORTH_M - RUN_UP_M);
    let kept = (RideKind::Motorcycle, 1.0, Parts::WHOLE);
    let rules = [
        ("traffic.density", 0.0),
        ("ecology.plants", 0.0),
        // Whoever rides into a house is to stay on.
        ("character.fall_damage_per_m_s", 0.0),
    ];
    let mut session = seated_in(physics, Coast::new()?, at, kept, &rules)?;
    session.set(|input| input.forward = 1.0);
    let mut fastest_m_s = 0.0_f64;
    session.until("hitting the house", 12.0, |m| {
        let has_hit = fastest_m_s > 8.0 && m.speed_m_s < 1.0;
        fastest_m_s = fastest_m_s.max(m.speed_m_s);
        has_hit
    })?;
    session.set(|input| input.forward = 0.0);
    session.run("the parts falling", 1.0)?;
    let off = count(&session, StandIn::BikePart);
    expect(off >= 1 && incomplete(&session, StandIn::Bike) == 1, || {
        format!("a wall at {fastest_m_s:.1} m/s took {off} parts off a motorcycle")
    })?;
    Ok((off, session.frames))
}

/// Paddles a boat without its motor, pays for another and drives off. Returns how fast each
/// went, in metres per second.
fn boat_without_its_motor(physics: Box<dyn PhysicsPort>) -> Result<((f64, f64), u32), String> {
    let parts = Parts::WHOLE.with(boat_part::MOTOR, Held::Off);
    let kept = (RideKind::Boat, 1.0, parts);
    let mut session = seated_in(physics, Coast::new()?, BOAT_AT_M, kept, &[])?;
    session.run("looking at the stern", 0.3)?;
    let before = session.status();
    expect(before.prompt.contains("Missing: outboard motor"), || {
        format!("nobody says that the motor is missing: {:?}", before.prompt)
    })?;
    session.set(|input| input.forward = 1.0);
    let paddled = session.run("paddling", 8.0)?.speed_m_s;
    session.set(|input| input.forward = 0.0);
    session.until("lying still", 60.0, |m| m.speed_m_s < 1.0)?;
    let paid = choose(&mut session, 2)?;
    expect(paid.money_cents < before.money_cents, || {
        format!("nobody was paid for a new motor: {:?}", paid.prompt)
    })?;
    session.set(|input| input.forward = 1.0);
    let driven = session.run("driving off", 8.0)?.speed_m_s;
    expect(paddled < 4.0 && driven > paddled * 2.0, || {
        format!("{paddled:.1} m/s without a motor and {driven:.1} m/s with one")
    })?;
    Ok(((paddled, driven), session.frames))
}

/// Tries to ride a motorcycle without its front wheel.
fn ride_without_a_wheel(physics: Box<dyn PhysicsPort>) -> Result<u32, String> {
    let parts = Parts::WHOLE.with(bike_part::FRONT_WHEEL, Held::Off);
    let kept = (RideKind::Motorcycle, 1.0, parts);
    let mut session = seated_in(physics, Coast::new()?, (20.0, -20.0), kept, &[])?;
    session.set(|input| input.forward = 1.0);
    let rode = session.run("opening the throttle", 5.0)?;
    expect(rode.speed_m_s < 0.5, || {
        format!("a motorcycle rides without its front wheel: {rode:?}")
    })?;
    Ok(session.frames)
}

/// Takes off in a helicopter without its tail rotor. Returns how many times it turned round
/// in ten seconds.
fn fly_without_a_tail_rotor(physics: Box<dyn PhysicsPort>) -> Result<(f64, u32), String> {
    let parts = Parts::WHOLE.with(helicopter_part::TAIL_ROTOR, Held::Off);
    let kept = (RideKind::Helicopter, 1.0, parts);
    let mut session = seated_in(physics, Coast::new()?, (0.0, -20.0), kept, &[])?;
    session.set(|input| input.jump = true);
    session.until("taking off", 30.0, |m| m.above_m > 3.0)?;
    let mut turned_rad = 0.0;
    let mut faced_rad = session.facing_rad();
    for _ in 0..100 {
        session.run("spinning", 0.1)?;
        let now_rad = session.facing_rad();
        turned_rad += ow_math::wrap_angle(now_rad - faced_rad);
        faced_rad = now_rad;
    }
    let turns = turned_rad / std::f64::consts::TAU;
    expect(turns > 1.5, || {
        format!("without its tail rotor it turned round {turns:.1} times")
    })?;
    Ok((turns, session.frames))
}

/// Takes vehicles apart on the engine `physics` makes and reports how they went after, or says
/// what went wrong.
pub fn check_parts(physics: impl Fn() -> Box<dyn PhysicsPort>) -> Result<PartsReport, String> {
    let (off_cars, mended_cents, mut frames) = crash_and_mend(physics())?;
    let off_motorcycle = if physics().capabilities().collisions {
        let (off, took) = ride_into_the_house(physics())?;
        frames += took;
        Some(off)
    } else {
        None
    };
    let (boat_m_s, took) = boat_without_its_motor(physics())?;
    frames += took + ride_without_a_wheel(physics())?;
    let (turns, took) = fly_without_a_tail_rotor(physics())?;
    Ok(PartsReport {
        off_cars,
        mended_cents,
        off_motorcycle,
        boat_m_s,
        turns,
        frames: frames + took,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_null::NullPhysics;

    #[test]
    fn vehicles_lose_parts_and_go_without_them_until_they_are_mended() {
        let report = check_parts(|| Box::new(NullPhysics::new())).unwrap();
        assert!(report.off_cars >= 2, "{report:?}");
    }
}
