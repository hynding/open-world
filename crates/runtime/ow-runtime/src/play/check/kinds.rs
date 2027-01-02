//! The headless check that each kind of car drives its own way.
//!
//! A saloon, a sports car, a delivery van and a box truck, each the player's own, are
//! driven north from the same spot on the same road. The strong and light ones get off
//! faster, all of them stop with the handbrake without turning round, and the sports car
//! is thrown into a slide with the handbrake and the wheel, and comes out of it.

use super::town::choose;
use super::{Coast, Session, expect};
use ow_geo::LocalFrame;
use ow_math::{Transform, Vec3};
use ow_port_physics::PhysicsPort;
use ow_session::{Appearance, CarFit, CarLook, PlayerActivity, SaveGame, SavedCar, StandIn};
use ow_vehicles::{BOX_TRUCK_PAINTS, CarKind, SPORTS_PAINTS, VAN_PAINTS};
use ow_weather::WeatherKind;

/// Where the car stands on the road, in metres east and north of the start.
const AT_M: (f64, f64) = (-20.0, 80.0);
/// How far beside the middle of the car the player stands, in metres.
const BESIDE_M: f64 = 2.6;
/// How long each car pulls, in seconds.
const PULLS_S: f64 = 6.0;
/// The speed the sports car is thrown into a slide from, in metres per second, and how long
/// the handbrake is held for it, in seconds.
const THROWN_FROM_M_S: f64 = 17.0;
const THROWN_FOR_S: f64 = 0.8;
/// The least a car that slides points away from where it goes, and the most one that is
/// stopped straight has turned, in radians.
const SLIDES_RAD: f64 = 0.25;
const STRAIGHT_RAD: f64 = 0.3;

/// What one kind of car did.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct KindDrive {
    /// The kind.
    pub kind: CarKind,
    /// How fast it went after pulling for some seconds, in metres per second.
    pub speed_m_s: f64,
    /// How far it went with the handbrake pulled before it stood, in metres.
    pub stopped_in_m: f64,
    /// How far it had turned by then, in radians.
    pub turned_rad: f64,
}

/// What the check of the kinds of car measured.
#[derive(Debug, Clone, PartialEq)]
pub struct KindsReport {
    /// What each kind did.
    pub drives: Vec<KindDrive>,
    /// How far from the way it went the sports car pointed at most as it slid, in radians.
    pub slid_rad: f64,
    /// The same a few seconds after the handbrake was let go.
    pub after_rad: f64,
    /// How many frames the sessions took.
    pub frames: u32,
}

/// The way the car of a kind points, in radians clockwise from north.
fn points_rad(session: &Session, kind: CarKind) -> Option<f64> {
    let world = session.simulation.server()?.world();
    let (entity, _) = world.iter::<Appearance>().find(|(_, look)| {
        matches!(look, Appearance::Figure { kind: StandIn::Car, size, .. }
            if CarKind::of_size(*size) == kind)
    })?;
    let transform = world.get::<Transform>(entity)?;
    let ahead = transform.rotation.rotate(-Vec3::Z);
    let local = LocalFrame::at_ecef(transform.translation).direction_to_local(ahead.as_dvec3());
    Some(local.x.atan2(-local.z))
}

/// Seats the player in their own car, made in `paint`, on the road facing north.
fn seated(
    physics: Box<dyn PhysicsPort>,
    kind: CarKind,
    paint: [f32; 3],
) -> Result<Session, String> {
    use PlayerActivity::{Driving, OnFoot};
    let mut coast = Coast::new()?;
    coast.bus_road = true;
    let car = coast.place(AT_M.0, AT_M.1);
    let here = coast.place(AT_M.0 - BESIDE_M, AT_M.1);
    let save = SaveGame {
        latitude_rad: here.latitude_rad,
        longitude_rad: here.longitude_rad,
        health: 1.0,
        car: Some(SavedCar {
            latitude_rad: car.latitude_rad,
            longitude_rad: car.longitude_rad,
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
        }),
        ..SaveGame::default()
    };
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
    session.until("standing on the ground", 20.0, |m| m.activity == OnFoot)?;
    session.run("the car being put out", 2.0)?;
    expect(points_rad(&session, kind).is_some(), || {
        format!("a car painted {paint:?} is not {kind:?}")
    })?;
    session.set(|input| input.use_presses += 1);
    session.run("opening it", 0.2)?;
    if !session.status().panel.is_empty() {
        choose(&mut session, 1)?;
    }
    session.until("getting in", 3.0, |m| m.activity == Driving)?;
    Ok(session)
}

fn drive(
    physics: Box<dyn PhysicsPort>,
    kind: CarKind,
    paint: [f32; 3],
) -> Result<(KindDrive, u32), String> {
    let mut session = seated(physics, kind, paint)?;
    session.set(|input| input.forward = 1.0);
    let fast = session.run("driving off", PULLS_S)?;
    session.set(|input| {
        input.forward = 0.0;
        input.jump = true;
    });
    let stood = session.until("stopping", 30.0, |m| m.speed_m_s < 0.3)?;
    let drive = KindDrive {
        kind,
        speed_m_s: fast.speed_m_s,
        stopped_in_m: stood.distance_m(&fast),
        turned_rad: points_rad(&session, kind).unwrap_or(f64::NAN).abs(),
    };
    Ok((drive, session.frames))
}

/// Throws the sports car into a slide, and says how far round it came, how far it still was
/// round some seconds later, and how many frames that took.
fn slide(physics: Box<dyn PhysicsPort>, paint: [f32; 3]) -> Result<(f64, f64, u32), String> {
    let kind = CarKind::Sports;
    let mut session = seated(physics, kind, paint)?;
    session.set(|input| input.forward = 1.0);
    session.until("getting up to speed", 20.0, |m| {
        m.speed_m_s >= THROWN_FROM_M_S
    })?;
    session.set(|input| {
        (input.forward, input.right) = (0.0, 1.0);
        input.jump = true;
    });
    let mut most: f64 = 0.0;
    let mut last = 0.0;
    let frames = |seconds: f64| (seconds * super::RATE_HZ) as u32;
    for frame in 0..frames(THROWN_FOR_S + 4.0) {
        if frame == frames(THROWN_FOR_S) {
            session.set(|input| {
                (input.forward, input.right) = (0.4, 0.0);
                input.jump = false;
            });
        }
        let Some(moment) = session.step()? else {
            continue;
        };
        if let (Some(course), Some(points)) = (moment.course_rad, points_rad(&session, kind)) {
            last = ow_math::wrap_angle(points - course).abs();
            most = most.max(last);
        }
    }
    Ok((most, last, session.frames))
}

/// Drives each kind of car on the adapters `physics` makes and reports how that went, or
/// says what went wrong.
pub fn check_car_kinds(physics: impl Fn() -> Box<dyn PhysicsPort>) -> Result<KindsReport, String> {
    let mut report = KindsReport {
        drives: Vec::new(),
        slid_rad: 0.0,
        after_rad: 0.0,
        frames: 0,
    };
    for (kind, paint) in [
        (CarKind::Sports, SPORTS_PAINTS[0]),
        (CarKind::Saloon, [0.62, 0.08, 0.07]),
        (CarKind::Van, VAN_PAINTS[0]),
        (CarKind::BoxTruck, BOX_TRUCK_PAINTS[0]),
    ] {
        let (drive, frames) = drive(physics(), kind, paint)?;
        report.drives.push(drive);
        report.frames += frames;
    }
    let (most, last, frames) = slide(physics(), SPORTS_PAINTS[0])?;
    (report.slid_rad, report.after_rad) = (most, last);
    report.frames += frames;
    for pair in report.drives.windows(2) {
        expect(pair[0].speed_m_s > pair[1].speed_m_s * 1.04, || {
            format!(
                "{:?} is no faster than {:?}: {report:?}",
                pair[0].kind, pair[1].kind
            )
        })?;
    }
    for drive in &report.drives {
        expect(drive.turned_rad < STRAIGHT_RAD, || {
            format!("the handbrake turned {:?} round: {report:?}", drive.kind)
        })?;
    }
    expect(most > SLIDES_RAD && most < 2.0, || {
        format!("the sports car did not slide as it should: {report:?}")
    })?;
    expect(last < SLIDES_RAD * 0.5, || {
        format!("the sports car did not come out of its slide: {report:?}")
    })?;
    Ok(report)
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_null::NullPhysics;

    #[test]
    fn each_kind_of_car_drives_its_own_way() {
        let report = check_car_kinds(|| Box::new(NullPhysics::new())).unwrap();
        eprintln!("{report:#?}");
        assert_eq!(report.drives.len(), 4, "{report:?}");
    }
}
