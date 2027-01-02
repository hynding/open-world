//! The headless check of cars that lose fuel and burn.
//!
//! The tank of the player's car opens and a pool spreads under it. The car catches fire,
//! smokes, burns until it is black and hurts the player who sits in it, and leaves them
//! alive. A car of the traffic burns on the road, its driver gets out, and a fire crew
//! closes the street off with tape and puts it out. With the rule off none burns.

use super::medics::count;
use super::strike::resource;
use super::traversal::walk_to;
use super::{Coast, Session, expect};
use crate::play::{BrigadeWatch, BurnCar, CarFireWatch, CordonWatch, TrafficWatch};
use ow_destruction::CordonRules;
use ow_entity::Entity;
use ow_geo::LocalFrame;
use ow_math::Transform;
use ow_port_physics::PhysicsPort;
use ow_session::{Appearance, PlayerActivity, StandIn};
use ow_weather::WeatherKind;
use std::collections::BTreeSet;

/// The longest it may take from the first smoke until a crew has put a car out and its
/// engine has gone, in seconds.
const OVER_WITHIN_S: f64 = 300.0;

/// Where somebody gets into the car of the session, in metres east and north of the start.
const CAR_AT: (f64, f64) = (2.5, 5.0);

/// What the check of burning cars measured.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CarFireReport {
    /// The health the fire left the player in their car, as a share of all of it.
    pub health_left: f64,
    /// How long it was from the first smoke until a crew had put the other car out, in
    /// seconds.
    pub put_out_after_s: f64,
    /// How many lengths of tape its crew put up round it.
    pub lengths: usize,
    /// How many drivers turned round before it.
    pub turned_back: u32,
    /// How many frames the sessions took.
    pub frames: u32,
}

fn start(physics: Box<dyn PhysicsPort>, rules: &[(&str, f64)]) -> Result<Session, String> {
    let mut session = Session::start(physics, Coast::with_crossroads()?, |config| {
        let fixed = [
            ("car_fire.a_day", 0.0),
            ("car_fire.lights_a_minute", 0.0),
            ("car_fire.smokes_s", 4.0),
            ("car_fire.grows_s", 10.0),
            ("gas.enabled", 0.0),
            ("breakdown.enabled", 0.0),
            ("emergency.calls_an_hour", 0.0),
            // The made-up roads are short.
            ("emergency.comes_from_m", 100.0),
            ("emergency.out_of_sight_m", 60.0),
            ("brigade.reported_within_m", 200.0),
            ("weather.fixed", f64::from(WeatherKind::Clear.number())),
            ("traffic.parked_share", 0.0),
            ("time.fixed_hour", 14.0),
            ("ecology.plants", 0.0),
        ];
        for (rule, value) in fixed.iter().chain(rules) {
            let _ = config.rules.set(rule, *value);
        }
    })?;
    session.until("standing on the ground", 20.0, |m| {
        m.activity == PlayerActivity::OnFoot
    })?;
    session.run("waiting for the roads", 5.0)?;
    Ok(session)
}

/// What was seen of the tape round a crew at work.
#[derive(Default)]
struct Taped {
    lengths_most: usize,
    /// The cars that were within it when it was put up.
    inside: Option<BTreeSet<Entity>>,
}

impl Taped {
    /// Looks at the tape, and that no car drives in through it.
    fn look(&mut self, session: &Session) -> Result<(), String> {
        let watch: CordonWatch = resource(session);
        let Some(middle) = watch.place.filter(|_| watch.closed == 1) else {
            return Ok(());
        };
        self.lengths_most = self.lengths_most.max(watch.lengths);
        let server = session.simulation.server().ok_or("no server half")?;
        let frame = LocalFrame::at(middle);
        let world = server.world();
        let now: BTreeSet<Entity> = world
            .iter::<Appearance>()
            .filter(|(_, look)| {
                matches!(look, Appearance::Figure { kind, .. } if *kind == StandIn::Car)
            })
            .filter_map(|(entity, _)| Some((entity, world.get::<Transform>(entity)?)))
            .filter(|(_, at)| {
                let at = frame.to_local(at.translation);
                at.x.hypot(at.z) < CordonRules::default().radius_m - 1.0
            })
            .map(|(entity, _)| entity)
            .collect();
        let inside = self.inside.get_or_insert_with(|| now.clone());
        expect(now.is_subset(inside), || {
            "a car drove in through the tape".to_owned()
        })
    }
}

fn ask(session: &mut Session, what: BurnCar) -> Result<(), String> {
    let server = session.simulation.server_mut().ok_or("no server half")?;
    server.world_mut().insert_resource(what);
    Ok(())
}

/// Has cars burn on `physics` and reports what came of it, or says what went wrong.
pub fn check_car_fire(physics: impl Fn() -> Box<dyn PhysicsPort>) -> Result<CarFireReport, String> {
    let mut session = start(physics(), &[("car_fire.enabled", 0.0)])?;
    ask(&mut session, BurnCar::Own)?;
    session.run("nothing burning", 1.0)?;
    let watch: CarFireWatch = resource(&session);
    expect(watch.lit == 0, || {
        "a car burns though none should".to_owned()
    })?;
    let mut frames = session.frames;
    drop(session);

    let own = [("brigade.enabled", 0.0), ("car_fire.runs_out_s", 200.0)];
    let mut session = start(physics(), &own)?;
    walk_to(&mut session, "walking to the car", CAR_AT, 1.0, 20.0)?;
    session.set(|input| input.use_presses += 1);
    session.until("getting into the car", 2.0, |m| {
        m.activity == PlayerActivity::Driving
    })?;
    ask(&mut session, BurnCar::OpenTank)?;
    session.run("fuel running out", 6.0)?;
    let watch: CarFireWatch = resource(&session);
    expect(
        watch.leaking == 1 && count(&session, StandIn::FuelPool) == 1,
        || format!("no fuel runs out of the car: {watch:?}"),
    )?;
    let full = session.status().fuel;
    expect(full < 0.98, || {
        format!("the tank is still {full} full with a hole in it")
    })?;
    ask(&mut session, BurnCar::Own)?;
    session.run("the car smoking", 2.0)?;
    let watch: CarFireWatch = resource(&session);
    expect(
        (watch.smoking, watch.burning) == (1, 0) && count(&session, StandIn::CarFire) == 1,
        || format!("the car does not smoke: {watch:?}"),
    )?;
    let told = session.status().prompt;
    expect(told.contains("on fire"), || {
        format!("nobody says that the car is on fire: {told:?}")
    })?;
    session.run("sitting in the flames", 18.0)?;
    let watch: CarFireWatch = resource(&session);
    let health_left = f64::from(session.status().health);
    expect(
        watch.burning == 1 && health_left < 0.5 && health_left > 0.0,
        || format!("sitting in the flames left {health_left} of the health: {watch:?}"),
    )?;
    // Nobody takes money for mending a car that still burns.
    session.set(|input| input.use_presses += 1);
    session.until("getting out of the flames", 2.0, |m| {
        m.activity == PlayerActivity::OnFoot
    })?;
    session.set(|input| input.use_presses += 1);
    session.run("looking the car over", 0.3)?;
    let before = session.status();
    session.set(|input| {
        input.choice = 2;
        input.choice_presses += 1;
    });
    session.run("asking for it to be mended", 0.3)?;
    let after = session.status();
    let says_so = before
        .panel
        .get(2)
        .is_some_and(|line| line.contains("on fire"));
    expect(says_so && after.money_cents == before.money_cents, || {
        format!("a burning car was mended: {before:?} then {after:?}")
    })?;
    frames += session.frames;
    drop(session);

    // Long enough at work for drivers to come upon the tape.
    let mut session = start(physics(), &[("car_fire.douses_s", 50.0)])?;
    ask(&mut session, BurnCar::InTraffic)?;
    let (mut waited_s, mut put_out_after_s, mut had_driver) = (0.0, 0.0, false);
    let mut tape = Taped::default();
    loop {
        session.run("a car of the traffic burning", 0.5)?;
        waited_s += 0.5;
        let watch: CarFireWatch = resource(&session);
        let brigade: BrigadeWatch = resource(&session);
        expect(watch.lit == 1, || {
            format!("another car burns, or none: {watch:?}")
        })?;
        had_driver |= watch.burning == 1 && count(&session, StandIn::Person) > 0;
        tape.look(&session)?;
        if watch.put_out == 1 && put_out_after_s <= 0.0 {
            put_out_after_s = waited_s;
        }
        if put_out_after_s > 0.0 && brigade.engine.is_none() {
            break;
        }
        expect(waited_s < OVER_WITHIN_S && watch.burnt_out == 0, || {
            format!("nobody put it out in {waited_s} s: {watch:?}, {brigade:?}")
        })?;
    }
    expect(had_driver, || {
        "nobody got out of the burning car".to_owned()
    })?;
    // The car rolled on after it began to smoke, and the crew works where it stands.
    let stood: CarFireWatch = resource(&session);
    let taped: CordonWatch = resource(&session);
    let off_m = (stood.place.zip(taped.place))
        .map(|(car, tape)| car.to_ecef().distance(tape.to_ecef()))
        .ok_or("no car burnt, or nothing was taped off")?;
    expect(off_m < 3.0, || {
        format!("the tape went up {off_m:.1} m from the car")
    })?;
    session.run("the street opening again", 0.5)?;
    expect(tape.lengths_most >= 8, || {
        format!("only {} lengths of tape went up", tape.lengths_most)
    })?;
    expect(
        resource::<CordonWatch>(&session).closed == 0 && count(&session, StandIn::Tape) == 0,
        || "the tape still hangs after the crew has left".to_owned(),
    )?;
    frames += session.frames;
    Ok(CarFireReport {
        health_left,
        put_out_after_s,
        lengths: tape.lengths_most,
        turned_back: resource::<TrafficWatch>(&session).turned_back,
        frames,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_null::NullPhysics;

    #[test]
    fn cars_burn_and_are_put_out_on_the_null_engine() {
        let report = check_car_fire(|| Box::new(NullPhysics::new())).unwrap();
        assert!(report.put_out_after_s > 15.0, "{report:?}");
        assert!(report.turned_back > 0, "{report:?}");
    }
}
