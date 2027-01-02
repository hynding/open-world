//! The headless check of what opens and runs in a house: its garage, the doors between its
//! rooms, its taps and its bed.
//!
//! A player buys the house on the made-up street, walks up to its garage and opens it, goes in,
//! through the door to the house and to the kitchen tap. Then the game is carried on with their
//! car before the garage: the door opens as they drive up to it, holds them till then, and shuts
//! once they have walked away.

use super::home::at_the_door;
use super::strike::resource;
use super::town::{choice_for, choose};
use super::{Coast, Moment, Session, expect};
use crate::play::FixtureWatch;
use ow_geo::{Geodetic, LocalFrame};
use ow_math::wrap_angle;
use ow_port_physics::PhysicsPort;
use ow_session::{Appearance, CarFit, PlayerActivity, PrimitiveShape, SaveGame, SavedCar};
use std::f64::consts::PI;

/// A door: the middle of its foot, the compass direction it looks in radians, and how far open
/// it stands, 0 to 1.
type Hung = (Geodetic, f64, f64);

/// How far before its garage the player's car stands, in metres.
const CAR_BEFORE_M: f64 = 14.0;
/// How fast they drive up to it, in metres a second.
const DRIVES_M_S: f64 = 3.0;
/// How far into the garage the middle of the car goes, in metres.
const PARKS_M: f64 = 3.0;
/// How long the door takes and a little more, in seconds.
const OPENS_IN_S: f64 = 3.5;

/// What the check of a house's doors and taps measured.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FixturesReport {
    /// How near somebody came to the garage door from outside while it was shut, in metres.
    pub held_at_m: f64,
    /// How far into the garage the car stood in the end, in metres.
    pub parked_m: f64,
    /// How fast the car was as it went through the doorway, in metres a second.
    pub drove_in_m_s: f64,
    /// How many frames the sessions took.
    pub frames: u32,
}

/// A place before a door, so far to the right and out from it as it looks, in metres east and
/// north of the start.
fn before(session: &Session, door: &Hung, right_m: f64, out_m: f64) -> (f64, f64) {
    let local = session.frame.to_local(door.0.to_ecef());
    let (sin, cos) = door.1.sin_cos();
    (
        local.x + sin * out_m + cos * right_m,
        -local.z + cos * out_m - sin * right_m,
    )
}

/// How far out from a door the player is, in metres; behind it is less than 0.
fn out_m(session: &Session, door: &Hung, at: &Moment) -> f64 {
    let foot = before(session, door, 0.0, 0.0);
    let (sin, cos) = door.1.sin_cos();
    (at.east_m - foot.0) * sin + (at.north_m - foot.1) * cos
}

/// Where the doors and taps are, in metres east, north and up of the start.
fn local(session: &Session) -> Vec<(f64, f64, f64)> {
    let watch = watch(session);
    let leaves = watch.garages.iter().chain(&watch.doors).map(|leaf| leaf.0);
    leaves
        .chain(watch.taps.iter().map(|tap| tap.0))
        .map(|place| {
            let local = session.frame.to_local(place.to_ecef());
            (local.x, -local.z, local.y)
        })
        .collect()
}

fn watch(session: &Session) -> FixtureWatch {
    resource(session)
}

/// Walks up to a place, slower as it comes near, and stands still there.
pub(super) fn step_to(
    session: &mut Session,
    what: &str,
    (east_m, north_m): (f64, f64),
    within_m: f64,
    seconds: f64,
) -> Result<Moment, String> {
    let mut last = None;
    for _ in 0..(seconds * super::RATE_HZ) as u32 {
        let Some(at) = session.step()? else {
            continue;
        };
        let (east, north) = (east_m - at.east_m, north_m - at.north_m);
        let left_m = east.hypot(north);
        if left_m <= within_m && at.speed_m_s < 0.6 {
            session.set(|input| input.forward = 0.0);
            return session.run(what, 0.4);
        }
        session.set(|input| {
            input.heading_rad = east.atan2(north) as f32;
            input.forward = (left_m * 0.7).clamp(0.12, 1.0) as f32;
        });
        last = Some(at);
    }
    Err(format!(
        "{what} did not happen within {seconds} s; last seen {last:?}"
    ))
}

/// Turns the player to a compass direction without a step.
pub(super) fn face(session: &mut Session, heading_rad: f64) -> Result<(), String> {
    session.set(|input| input.heading_rad = heading_rad as f32);
    session.run("turning round", 0.2)?;
    Ok(())
}

/// Presses the use control where these words are offered.
fn press_for(session: &mut Session, words: &str) -> Result<(), String> {
    let prompt = session.status().prompt;
    expect(prompt == words, || {
        format!(
            "{prompt:?} is offered and not {words:?} at {:?}, by {:?}",
            session.before,
            local(session)
        )
    })?;
    session.set(|input| input.use_presses += 1);
    session.run("pressing the use control", 0.2)?;
    Ok(())
}

fn garage(session: &Session) -> Result<Hung, String> {
    let garages = watch(session).garages;
    garages
        .first()
        .copied()
        .ok_or_else(|| "the house has no garage to go into".to_owned())
}

/// How many entities look like running water.
fn waters(session: &Session) -> usize {
    session.simulation.server().map_or(0, |server| {
        let looks = server.world().iter::<Appearance>();
        looks
            .filter(|(_, looks)| {
                matches!(
                    looks,
                    Appearance::Primitive {
                        shape: PrimitiveShape::Prop(ow_props::Prop::RunningWater),
                        ..
                    }
                )
            })
            .count()
    })
}

/// What came of going to the house on foot.
struct Visit {
    /// The game as it was kept once the house was bought.
    save: SaveGame,
    door: Hung,
    held_at_m: f64,
    frames: u32,
}

/// Walks into the garage of the house, through the door to its rooms and to the kitchen.
/// Returns the game as it is kept then and how near the shut door let the player.
fn on_foot(physics: Box<dyn PhysicsPort>) -> Result<Visit, String> {
    let solid = physics.capabilities().triangle_meshes;
    let (mut session, _) = at_the_door(physics, Coast::with_town()?, None, 1.0)?;
    session.set(|input| input.use_presses += 1);
    session.run("looking the house over", 0.2)?;
    let line = choice_for(&session.status(), "Buy it")?;
    choose(&mut session, line)?;
    choose(&mut session, 0)?;
    session.run("the house being opened", 2.5)?;
    let save: SaveGame = resource(&session);

    let door = garage(&session)?;
    let to = before(&session, &door, 0.0, 3.0);
    step_to(&mut session, "walking to the garage", to, 0.4, 30.0)?;
    // Nobody walks through it.
    let inward = door.1 + PI;
    if solid {
        face(&mut session, inward)?;
        session.set(|input| input.forward = 1.0);
        session.run("walking at the garage door", 2.0)?;
        session.set(|input| input.forward = 0.0);
    } else {
        let to = before(&session, &door, 0.0, 1.0);
        step_to(&mut session, "walking up to it", to, 0.3, 10.0)?;
    }
    face(&mut session, inward)?;
    let held = session.run("standing before it", 0.2)?;
    let held_at_m = out_m(&session, &door, &held);
    expect(held_at_m > 0.2, || {
        format!("somebody went through the shut garage door: {held_at_m:.2} m out")
    })?;
    press_for(&mut session, "Press E to open the garage door")?;
    session.run("the garage door opening", OPENS_IN_S)?;
    let open = garage(&session)?.2;
    expect(open > 0.99, || format!("the garage door is {open:.2} open"))?;
    let to = before(&session, &door, 0.0, -3.0);
    let inside = step_to(&mut session, "walking into the garage", to, 0.4, 10.0)?;
    expect(!solid || inside.clearance_m > 0.0, || {
        format!("the ground comes through the floor of the garage: {inside:?}")
    })?;

    // Through the door to the house. It looks into the house, and opens that way.
    let doors = watch(&session).doors;
    let inner = doors.first().copied().ok_or("no door leads to the house")?;
    let to = before(&session, &inner, 0.0, -0.75);
    step_to(&mut session, "walking to the door", to, 0.25, 10.0)?;
    face(&mut session, inner.1)?;
    press_for(&mut session, "Press E to open the door")?;
    session.run("the door opening", 1.0)?;
    let to = before(&session, &inner, 0.05, 1.3);
    step_to(&mut session, "walking into the house", to, 0.35, 15.0)?;

    let taps = watch(&session).taps;
    let (sink, _) = taps.first().copied().ok_or("the kitchen has no tap")?;
    let local = session.frame.to_local(sink.to_ecef());
    step_to(
        &mut session,
        "walking to the sink",
        (local.x, -local.z),
        0.5,
        20.0,
    )?;
    press_for(&mut session, "Press E to turn the tap on")?;
    expect(waters(&session) == 1, || "no water runs".to_owned())?;
    press_for(&mut session, "Press E to turn the tap off")?;
    expect(waters(&session) == 0, || {
        "the water runs from a tap that is shut".to_owned()
    })?;
    Ok(Visit {
        save,
        door,
        held_at_m,
        frames: session.frames,
    })
}

/// Drives home, parks and walks away. Returns how far into the garage the car stands and how
/// fast it was as it went through the doorway.
fn by_car(
    physics: Box<dyn PhysicsPort>,
    save: SaveGame,
    door: Hung,
) -> Result<(f64, f64, u32), String> {
    use PlayerActivity::{Driving, OnFoot};
    let coast = Coast::with_town()?;
    let solid = physics.capabilities().triangle_meshes;
    let frame = LocalFrame::at(coast.place(0.0, 0.0));
    let foot = frame.to_local(door.0.to_ecef());
    let (sin, cos) = door.1.sin_cos();
    let place = |right_m: f64, out_m: f64| {
        coast.place(
            foot.x + sin * out_m + cos * right_m,
            -foot.z + cos * out_m - sin * right_m,
        )
    };
    let (car, here) = (place(0.0, CAR_BEFORE_M), place(2.0, CAR_BEFORE_M));
    let inward = wrap_angle(door.1 + PI);
    let save = SaveGame {
        latitude_rad: here.latitude_rad,
        longitude_rad: here.longitude_rad,
        height_m: None,
        car: Some(SavedCar {
            latitude_rad: car.latitude_rad,
            longitude_rad: car.longitude_rad,
            height_m: None,
            heading_rad: inward,
            health: 1.0,
            look: None,
            fit: CarFit {
                fuel: 1.0,
                stages: [0; 3],
                parts: ow_vehicles::Parts::WHOLE,
                dirt: 0.0,
            },
            boot: Vec::new(),
        }),
        ..save
    };
    let mut session = Session::start(physics, coast, |config| {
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
    session.run("the house being opened", 3.0)?;
    let shut = garage(&session)?.2;
    expect(shut == 0.0, || {
        format!("the garage stands {shut:.2} open before anybody drives up to it")
    })?;
    session.set(|input| input.use_presses += 1);
    session.until("getting in", 3.0, |m| m.activity == Driving)?;
    let mut drove_in_m_s = 0.0;
    let mut parked_m = f64::NEG_INFINITY;
    let mut heading_rad = inward;
    for _ in 0..(40.0 * super::RATE_HZ) as u32 {
        let Some(at) = session.step()? else {
            continue;
        };
        let in_m = -out_m(&session, &door, &at);
        if in_m >= PARKS_M {
            parked_m = in_m;
            break;
        }
        if in_m < 0.0 {
            drove_in_m_s = at.speed_m_s;
        }
        // Keeps to the middle of the drive.
        let ahead = before(&session, &door, 0.0, -in_m - 4.0);
        let wanted = (ahead.0 - at.east_m).atan2(ahead.1 - at.north_m);
        heading_rad = at
            .course_rad
            .filter(|_| at.speed_m_s > 0.5)
            .unwrap_or(heading_rad);
        let off = wrap_angle(wanted - heading_rad);
        // It waits for the door.
        let waits = in_m > -5.5 && in_m < -2.0 && garage(&session)?.2 < 0.95;
        session.set(|input| {
            input.right = (off * 2.0).clamp(-1.0, 1.0) as f32;
            input.jump = waits;
            input.forward = if at.speed_m_s < DRIVES_M_S && !waits {
                0.4
            } else {
                0.0
            };
        });
    }
    let last = session.run("looking where the car is", 0.05)?;
    expect(parked_m > 0.0, || {
        format!(
            "the car did not get into the garage, whose door is {:?}: {last:?}",
            garage(&session).map(|door| door.2)
        )
    })?;
    session.set(|input| (input.forward, input.right, input.jump) = (0.0, 0.0, true));
    let stands = session.until("stopping in the garage", 10.0, |m| m.speed_m_s < 0.2)?;
    let parked_m = -out_m(&session, &door, &stands);
    expect(!solid || parked_m < 5.0, || {
        format!("the car went {parked_m:.1} m into the garage, through its back wall")
    })?;
    session.set(|input| input.jump = false);
    session.set(|input| input.use_presses += 1);
    session.until("getting out", 3.0, |m| m.activity == OnFoot)?;
    let open = garage(&session)?.2;
    expect(open > 0.99, || {
        format!("the door comes down on whoever gets out: {open:.2} open")
    })?;
    for out in [1.5, 20.0] {
        let to = before(&session, &door, 0.0, out);
        step_to(&mut session, "walking out of the garage", to, 0.8, 20.0)?;
    }
    session.run("the garage door shutting", OPENS_IN_S + 0.5)?;
    let shut = garage(&session)?.2;
    expect(shut == 0.0, || {
        format!("the garage door is {shut:.2} open behind them")
    })?;
    Ok((parked_m, drove_in_m_s, session.frames))
}

/// Uses what opens and runs in a house on the adapter `physics` makes and reports how that went,
/// or says what went wrong.
pub fn check_fixtures(
    physics: impl Fn() -> Box<dyn PhysicsPort>,
) -> Result<FixturesReport, String> {
    let Visit {
        save,
        door,
        held_at_m,
        frames: on_foot_frames,
    } = on_foot(physics())?;
    let (parked_m, drove_in_m_s, by_car_frames) = by_car(physics(), save, door)?;
    Ok(FixturesReport {
        held_at_m,
        parked_m,
        drove_in_m_s,
        frames: on_foot_frames + by_car_frames,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_null::NullPhysics;

    #[test]
    fn a_garage_opens_and_water_runs_on_the_null_engine() {
        let report = check_fixtures(|| Box::new(NullPhysics::new())).unwrap();
        assert!(report.parked_m >= PARKS_M, "{report:?}");
    }
}
