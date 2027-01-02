//! The headless check that a car pulls a trailer and a tow truck lifts a car.
//!
//! A pickup stands on a road with a trailer behind it. The player hitches it on foot, drives
//! off, swings from one side of the road to the other and stops; the trailer must stay on its
//! ball all the way. Unhitched from the seat, it stays behind. Then the same with a tow truck
//! that lifts a car by its front and lets it down again, and with a car carrier that winches
//! a whole car onto its bed and lets it roll off.

use super::sound::said;
use super::strike::resource;
use super::town::choose;
use super::{Coast, Session, coast_height_m, expect};
use crate::play::HitchWatch;
use ow_geo::{Geodetic, LocalFrame};
use ow_math::{Transform, Vec3};
use ow_port_physics::PhysicsPort;
use ow_session::{Appearance, CarFit, CarLook, PlayerActivity, SaveGame, SavedCar, StandIn};
use ow_sound::NoiseKind;
use ow_vehicles::{
    CAR_CARRIER_PAINTS, CARRIER_BED_UP_M, CarKind, CarRules, DRAWBAR_M, TOW_TRUCK_PAINTS,
    TRAILER_PAINTS,
};
use ow_weather::WeatherKind;

/// Where the car ahead stands on the road, in metres east and north of the start.
const AT_M: (f64, f64) = (-20.0, 60.0);
/// How far beside the middle of a car the player stands, in metres.
const BESIDE_M: f64 = 2.4;
/// How far what is behind stands from where it is hitched, in metres.
const GAP_M: f64 = 0.9;
/// How far each pair is driven, in metres.
const DRIVES_M: f64 = 90.0;
/// The most the two may be apart at the hitch once drawn together, in metres.
const APART_M: f64 = 0.3;
/// The least the lifted end of a car is up, as the slope of the car, in radians.
const LIFTED_RAD: f64 = 0.1;
/// How long a car is given to go onto a bed or off it, in seconds.
const WINCHES_S: f64 = 13.0;
/// How far from the height of a bed, and of the road, its wheels may be, in metres.
const OFF_BED_M: f64 = 0.2;
/// Paints of a pickup and of a saloon.
const PLAIN_PAINTS: [[f32; 3]; 2] = [[0.62, 0.08, 0.07], [0.1, 0.16, 0.42]];

/// What the check of hitches measured.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct HitchReport {
    /// How far apart the two were at most on the way, at the hitch, in metres.
    pub apart_m: f64,
    /// How far the trailer came along, in metres.
    pub pulled_m: f64,
    /// How far the lifted car came along, in metres.
    pub towed_m: f64,
    /// How steep the lifted car stood, in radians.
    pub lifted_rad: f64,
    /// How steep it stood once it was let down again, in radians.
    pub down_rad: f64,
    /// How far the car on a bed came along, in metres.
    pub carried_m: f64,
    /// How far over the road it stood there, and once it had rolled off, in metres.
    pub aboard_m: [f64; 2],
    /// How far apart the two were at most in a session carried on from the save of another, in
    /// metres.
    pub kept_apart_m: f64,
    /// How many frames the sessions took.
    pub frames: u32,
}

fn saved(place: Geodetic, paint: [f32; 3]) -> SavedCar {
    SavedCar {
        latitude_rad: place.latitude_rad,
        longitude_rad: place.longitude_rad,
        height_m: None,
        heading_rad: 0.0,
        health: 1.0,
        look: Some(CarLook::as_made(paint)),
        fit: CarFit {
            fuel: 1.0,
            stages: [0; 3],
            parts: ow_vehicles::Parts::WHOLE,
            dirt: 0.0,
        },
        boot: Vec::new(),
    }
}

/// How steep the car of a kind stands, nose up, in radians.
fn slope_rad(session: &Session, kind: CarKind) -> Option<f64> {
    let world = session.simulation.server()?.world();
    let (entity, _) = world.iter::<Appearance>().find(|(_, look)| {
        matches!(look, Appearance::Figure { kind: StandIn::Car, size, .. }
            if CarKind::of_size(*size) == kind)
    })?;
    let transform = world.get::<Transform>(entity)?;
    let ahead = transform.rotation.rotate(-Vec3::Z);
    let local = LocalFrame::at_ecef(transform.translation).direction_to_local(ahead.as_dvec3());
    Some(local.y.asin())
}

/// How far over the ground the wheels of the car of a kind stand, in metres.
fn stands_m(session: &Session, kind: CarKind) -> Option<f64> {
    let world = session.simulation.server()?.world();
    let (entity, drop_m) = world.iter::<Appearance>().find_map(|(entity, look)| {
        let Appearance::Figure {
            kind: StandIn::Car,
            size,
            ground_drop,
            ..
        } = look
        else {
            return None;
        };
        (CarKind::of_size(*size) == kind).then_some((entity, *ground_drop))
    })?;
    let at = Geodetic::from_ecef(world.get::<Transform>(entity)?.translation);
    let north_m = -LocalFrame::at(session.coast.place(0.0, 0.0))
        .to_local(at.to_ecef())
        .z;
    Some(at.height_m - f64::from(drop_m) - coast_height_m(north_m))
}

/// A session with one car behind another, and the player beside the first or by what is
/// behind it.
fn standing(
    physics: Box<dyn PhysicsPort>,
    (ahead, paint): (CarKind, [f32; 3]),
    (behind, its_paint): (CarKind, [f32; 3]),
    is_by_behind: bool,
) -> Result<Session, String> {
    let made = CarRules::default();
    let half = |kind: CarKind| kind.rules(&made).length_m * 0.5;
    let bar_m = if behind == CarKind::Trailer {
        f64::from(DRAWBAR_M)
    } else {
        0.6
    };
    let north_m = AT_M.1 - half(ahead) - bar_m - GAP_M - half(behind);
    let mut coast = Coast::new()?;
    coast.bus_road = true;
    let by = if is_by_behind { north_m } else { AT_M.1 };
    let here = coast.place(AT_M.0 - BESIDE_M, by);
    let save = SaveGame {
        latitude_rad: here.latitude_rad,
        longitude_rad: here.longitude_rad,
        health: 1.0,
        car: Some(saved(coast.place(AT_M.0, AT_M.1), paint)),
        other_cars: vec![saved(coast.place(AT_M.0, north_m), its_paint)],
        ..SaveGame::default()
    };
    carried_on(physics, coast, save)
}

/// A session carried on from a save, with the player on the ground.
fn carried_on(
    physics: Box<dyn PhysicsPort>,
    coast: Coast,
    save: SaveGame,
) -> Result<Session, String> {
    let mut session = Session::start(physics, coast, |config| {
        config.load = Some(save);
        for (rule, value) in [
            ("traffic.density", 0.0),
            ("traffic.parked_share", 0.0),
            ("weather.fixed", f64::from(WeatherKind::Clear.number())),
        ] {
            let _ = config.rules.set(rule, value);
        }
    })?;
    session.until("standing on the ground", 20.0, |m| {
        m.activity == PlayerActivity::OnFoot
    })?;
    session.run("the cars being put out", 2.0)?;
    Ok(session)
}

/// Carries on from the save of a session and says how far apart what was hitched in it is once
/// it has been drawn together again, in metres. Something must be hitched.
fn carry_on(physics: Box<dyn PhysicsPort>, session: &Session) -> Result<(f64, u32), String> {
    let save: SaveGame = resource(session);
    let save = SaveGame::decode(&save.encode()).map_err(|problem| problem.to_string())?;
    let mut coast = Coast::new()?;
    coast.bus_road = true;
    let mut next = carried_on(physics, coast, save)?;
    next.run("drawing them together again", 3.0)?;
    let watch: HitchWatch = resource(&next);
    let apart_m = watch.apart_m.first().filter(|_| watch.torn == 0);
    let apart_m = *apart_m.ok_or(format!("a save has lost what was hitched: {watch:?}"))?;
    expect(apart_m < APART_M, || {
        format!("carried on from a save they are {apart_m:.2} m apart")
    })?;
    Ok((apart_m, next.frames))
}

fn get_in(session: &mut Session) -> Result<(), String> {
    session.set(|input| input.use_presses += 1);
    session.run("opening it", 0.2)?;
    if !session.status().panel.is_empty() {
        choose(session, 1)?;
    }
    let is_in = |m: &super::Moment| m.activity == PlayerActivity::Driving;
    session.until("getting in", 3.0, is_in)?;
    Ok(())
}

/// Drives off from side to side and stops. Gives how far the two were apart at most and how
/// far what is behind came, in metres.
fn drive(session: &mut Session) -> Result<(f64, f64), String> {
    let behind = |session: &Session| {
        let watch: HitchWatch = resource(session);
        watch.pairs.first().map(|pair| pair[1].to_ecef())
    };
    let from = behind(session).ok_or("nothing is hitched")?;
    let mut apart_m: f64 = 0.0;
    session.set(|input| input.forward = 0.5);
    for frame in 0..(40.0 * super::RATE_HZ) as u32 {
        let seconds = f64::from(frame) / super::RATE_HZ;
        session.set(|input| input.right = 0.12 * (seconds * 1.6).sin() as f32);
        session.step()?;
        let watch: HitchWatch = resource(session);
        let Some(apart) = watch.apart_m.first() else {
            return Err(format!(
                "the hitch let go after {seconds:.1} s: {watch:?}, apart {apart_m:.2} m"
            ));
        };
        apart_m = apart_m.max(*apart);
        if behind(session).is_some_and(|at| at.distance(from) >= DRIVES_M) {
            break;
        }
    }
    session.set(|input| (input.forward, input.right) = (-0.6, 0.0));
    session.until("slowing down", 20.0, |m| m.speed_m_s < 0.5)?;
    session.set(|input| (input.forward, input.jump) = (0.0, true));
    session.run("standing", 2.0)?;
    session.set(|input| input.jump = false);
    let at = behind(session).ok_or("the hitch let go on stopping")?;
    Ok((apart_m, at.distance(from)))
}

/// Pulls a trailer and tows a car on the adapters `physics` makes and reports how that went,
/// or says what went wrong.
pub fn check_hitch(physics: impl Fn() -> Box<dyn PhysicsPort>) -> Result<HitchReport, String> {
    let pickup = (CarKind::of_paint(PLAIN_PAINTS[0]), PLAIN_PAINTS[0]);
    let trailer = (CarKind::Trailer, TRAILER_PAINTS[0]);
    let mut session = standing(physics(), pickup, trailer, true)?;
    let prompt = session.status().prompt;
    expect(prompt == "Press E to hitch the trailer", || {
        format!("by a trailer behind a car the prompt is {prompt:?}")
    })?;
    session.set(|input| input.use_presses += 1);
    session.run("hitching it", 3.0)?;
    let watch: HitchWatch = resource(&session);
    expect(watch.apart_m.first().is_some_and(|m| *m < APART_M), || {
        format!("the trailer is not on the ball: {watch:?}")
    })?;
    super::traversal::walk_to(
        &mut session,
        "walking to the wheel",
        (AT_M.0 - BESIDE_M, AT_M.1 + 0.5),
        0.4,
        20.0,
    )?;
    get_in(&mut session)?;
    let (apart_m, pulled_m) = drive(&mut session)?;
    let (kept_apart_m, its_frames) = carry_on(physics(), &session)?;
    let prompt = session.status().prompt;
    expect(prompt.contains("unhitch the trailer"), || {
        format!("with a trailer behind, the prompt is {prompt:?}")
    })?;
    choose(&mut session, 1)?;
    session.set(|input| input.forward = 0.5);
    session.run("driving away from it", 4.0)?;
    let watch: HitchWatch = resource(&session);
    expect(watch.pairs.is_empty() && watch.torn == 0, || {
        format!("the trailer is still there: {watch:?}")
    })?;
    let mut report = HitchReport {
        apart_m,
        pulled_m,
        kept_apart_m,
        frames: session.frames + its_frames,
        ..HitchReport::default()
    };

    let truck = (CarKind::TowTruck, TOW_TRUCK_PAINTS[0]);
    let car = (CarKind::of_paint(PLAIN_PAINTS[1]), PLAIN_PAINTS[1]);
    let mut session = standing(physics(), truck, car, false)?;
    get_in(&mut session)?;
    session.run("sitting", 0.5)?;
    let prompt = session.status().prompt;
    expect(prompt.contains("lift the car"), || {
        format!("with a car behind, the prompt in a tow truck is {prompt:?}")
    })?;
    choose(&mut session, 1)?;
    session.run("lifting it", 3.0)?;
    report.lifted_rad = slope_rad(&session, car.0).ok_or("the car is gone")?;
    let (apart_m, towed_m) = drive(&mut session)?;
    report.apart_m = report.apart_m.max(apart_m);
    report.towed_m = towed_m;
    let (kept_apart_m, its_frames) = carry_on(physics(), &session)?;
    report.kept_apart_m = report.kept_apart_m.max(kept_apart_m);
    report.frames += its_frames;
    choose(&mut session, 1)?;
    session.run("letting it down", 3.0)?;
    report.down_rad = slope_rad(&session, car.0).ok_or("the car is gone")?;
    report.frames += session.frames;
    let clanks = said(&session, NoiseKind::Clank);
    expect(clanks == 2, || {
        format!("a hook that is hung and let go clanks twice, not {clanks} times")
    })?;
    expect(
        report.lifted_rad > LIFTED_RAD && report.down_rad.abs() < LIFTED_RAD * 0.5,
        || format!("the car was not lifted and let down: {report:?}"),
    )?;
    expect(
        report.pulled_m.min(report.towed_m) > DRIVES_M * 0.9 && report.apart_m < APART_M + GAP_M,
        || format!("what was hitched did not come along: {report:?}"),
    )?;
    carry(&physics, car, &mut report)?;
    Ok(report)
}

/// Winches a car onto the bed of a carrier, drives off with it and lets it roll off.
fn carry(
    physics: &impl Fn() -> Box<dyn PhysicsPort>,
    car: (CarKind, [f32; 3]),
    report: &mut HitchReport,
) -> Result<(), String> {
    let carrier = (CarKind::CarCarrier, CAR_CARRIER_PAINTS[0]);
    let mut session = standing(physics(), carrier, car, false)?;
    get_in(&mut session)?;
    session.run("sitting", 0.5)?;
    let prompt = session.status().prompt;
    expect(prompt.contains("winch the car onto the bed"), || {
        format!("with a car behind, the prompt in a car carrier is {prompt:?}")
    })?;
    choose(&mut session, 1)?;
    session.run("winching it up", WINCHES_S)?;
    let up_m = stands_m(&session, car.0).ok_or("the car is gone")?;
    let (apart_m, carried_m) = drive(&mut session)?;
    let (kept_apart_m, its_frames) = carry_on(physics(), &session)?;
    let prompt = session.status().prompt;
    expect(prompt.contains("let the car roll off"), || {
        format!("with a car on the bed the prompt is {prompt:?}")
    })?;
    choose(&mut session, 1)?;
    session.run("letting it roll off", WINCHES_S)?;
    let down_m = stands_m(&session, car.0).ok_or("the car is gone")?;
    let watch: HitchWatch = resource(&session);
    report.frames += session.frames + its_frames;
    report.aboard_m = [up_m, down_m];
    report.carried_m = carried_m;
    report.apart_m = report.apart_m.max(apart_m);
    report.kept_apart_m = report.kept_apart_m.max(kept_apart_m);
    expect(watch.pairs.is_empty() && watch.torn == 0, || {
        format!("the car has not come off the bed: {watch:?}")
    })?;
    let bed_m = f64::from(CARRIER_BED_UP_M);
    expect(
        (up_m - bed_m).abs() < OFF_BED_M && down_m.abs() < OFF_BED_M && apart_m < APART_M,
        || format!("the car does not stand on the bed and then on the road: {report:?}"),
    )?;
    expect(carried_m > DRIVES_M * 0.9, || {
        format!("the car on the bed did not come along: {report:?}")
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_null::NullPhysics;

    #[test]
    fn a_car_pulls_a_trailer_and_a_truck_lifts_a_car() {
        let report = check_hitch(|| Box::new(NullPhysics::new())).unwrap();
        eprintln!("{report:?}");
    }
}
