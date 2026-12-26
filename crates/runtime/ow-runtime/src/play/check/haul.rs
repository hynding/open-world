//! The headless check of lifting, throwing and towing loose things.
//!
//! A player lifts a ball, takes it along in their arms and throws it. Then
//! they lift a crate, set it down behind the car, tie the two together with
//! a rope, drive off with the crate in tow, and it must come along. An
//! adapter without collisions has nothing loose, and nothing to check.

use super::equipment::from_bag;
use super::strike::resource;
use super::traversal::walk_to;
use super::{Coast, Moment, Session, expect};
use crate::play::HaulWatch;
use ow_port_physics::PhysicsPort;
use ow_session::PlayerActivity;

/// Where the player stands to lift the ball: metres east and north of the
/// start.
const BY_BALL_M: (f64, f64) = (-1.2, 1.8);
/// How far they carry the ball, in metres.
const CARRIES_M: f64 = 4.0;
/// Where they stand to lift a crate.
const BY_CRATE_M: (f64, f64) = (-2.5, 3.8);
/// Where they stand to put it down behind the car, facing east.
const BEHIND_CAR_M: (f64, f64) = (0.6, 4.2);
/// Where they stand to tie the other end to the car.
const BY_CAR_M: (f64, f64) = (0.9, 5.8);
/// How far they drive with it in tow, in metres.
const TOWS_M: f64 = 25.0;
/// The farthest the crate may be from the car's middle on the way, in metres:
/// the rope, what is in front of its hook, and some give.
const FOLLOWS_WITHIN_M: f64 = 8.0;

/// What the check of loose things measured.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HaulReport {
    /// How far the ball was from the player while carried, in metres at most.
    pub carried_within_m: f64,
    /// How far it was thrown, in metres.
    pub threw_m: f64,
    /// How far a crate was towed, in metres.
    pub towed_m: f64,
    /// How far it was from the car when that stopped, in metres.
    pub followed_at_m: f64,
    /// How many frames the session took.
    pub frames: u32,
}

/// Where each loose thing is: metres east, north and up from the start.
fn loose(session: &Session) -> Vec<(f64, f64, f64)> {
    resource::<HaulWatch>(session)
        .loose
        .iter()
        .map(|place| {
            let local = session.frame.to_local(place.to_ecef());
            (local.x, -local.z, local.y)
        })
        .collect()
}

/// Which loose thing is nearest someone, and how far off it is over the
/// ground, in metres.
fn nearest(session: &Session, at: &Moment) -> Option<(usize, f64)> {
    loose(session)
        .into_iter()
        .map(|(east, north, _)| (east - at.east_m).hypot(north - at.north_m))
        .enumerate()
        .min_by(|a, b| a.1.total_cmp(&b.1))
}

/// Stoops and lifts what is nearest.
fn lift(session: &mut Session, heading_rad: f32) -> Result<(), String> {
    let before = resource::<HaulWatch>(session).lifted;
    session.set(|input| {
        input.heading_rad = heading_rad;
        input.crouch = true;
        input.use_presses += 1;
    });
    session.run("lifting", 1.0)?;
    session.set(|input| input.crouch = false);
    let seen: HaulWatch = resource(session);
    expect(seen.lifted == before + 1 && seen.slipped == 0, || {
        format!("nothing was lifted, or it slipped: {seen:?}")
    })
}

/// Lifts, throws and tows on the adapter `physics` and reports how it went,
/// `None` when the adapter has nothing loose, or says what went wrong.
pub fn check_haul(physics: Box<dyn PhysicsPort>) -> Result<Option<HaulReport>, String> {
    use PlayerActivity::{Driving, OnFoot};
    if !physics.capabilities().collisions {
        return Ok(None);
    }
    let mut session = Session::start(physics, Coast::new()?, |config| {
        config.carries = vec![("rope".to_owned(), 1)];
    })?;
    session.until("standing on the ground", 20.0, |m| m.activity == OnFoot)?;
    session.run("the loose things settling", 1.0)?;

    // A ball: up, along and away.
    walk_to(&mut session, "walking to the ball", BY_BALL_M, 0.3, 20.0)?;
    let at = session.run("standing by the ball", 0.3)?;
    let (ball, _) = nearest(&session, &at).ok_or("nothing loose was put out")?;
    lift(&mut session, 0.0)?;
    session.set(|input| {
        input.forward = 1.0;
        input.heading_rad = -std::f32::consts::FRAC_PI_2;
    });
    let from = session.run("turning with the ball", 0.5)?;
    let mut carried_within_m: f64 = 0.0;
    let mut at = from;
    for _ in 0..(10.0 * super::RATE_HZ) as u32 {
        if let Some(moment) = session.step()? {
            at = moment;
        }
        if let Some((east, north, _)) = loose(&session).get(ball) {
            carried_within_m = carried_within_m.max((east - at.east_m).hypot(north - at.north_m));
        }
        if at.distance_m(&from) > CARRIES_M {
            break;
        }
    }
    expect(
        at.distance_m(&from) > CARRIES_M && carried_within_m < 1.6,
        || format!("the ball was {carried_within_m:.2} m off while carried to {at:?}"),
    )?;
    session.set(|input| {
        input.forward = 0.0;
        input.pitch_rad = 0.4;
        input.strike_presses += 1;
    });
    let from = session.run("letting it go", 0.1)?;
    session.run("the ball flying", 2.0)?;
    session.set(|input| input.pitch_rad = 0.0);
    let threw_m = loose(&session).get(ball).map_or(0.0, |(east, north, _)| {
        (east - from.east_m).hypot(north - from.north_m)
    });
    expect(threw_m > 4.0, || {
        format!("the ball was thrown only {threw_m:.1} m")
    })?;

    // A crate, set down behind the car.
    walk_to(&mut session, "walking to the crates", BY_CRATE_M, 0.3, 20.0)?;
    let at = session.run("standing by the crates", 0.3)?;
    let (load, _) = nearest(&session, &at).ok_or("the crates are gone")?;
    lift(&mut session, 0.0)?;
    // Back out from between the others first.
    walk_to(&mut session, "stepping back", (-2.0, 2.2), 0.4, 20.0)?;
    walk_to(
        &mut session,
        "taking the crate along",
        BEHIND_CAR_M,
        0.3,
        20.0,
    )?;
    session.set(|input| input.heading_rad = std::f32::consts::FRAC_PI_2);
    session.run("holding it over the spot", 1.0)?;
    session.set(|input| input.use_presses += 1);
    let at = session.run("putting it down", 1.0)?;
    expect(
        nearest(&session, &at).map(|(index, _)| index) == Some(load),
        || {
            format!(
                "the crate was not put down at {at:?}: {:?}",
                loose(&session)
            )
        },
    )?;

    // Tie one end to the crate and the other to the car, and drive.
    let first = from_bag(&mut session, "Coil of rope", false)?;
    walk_to(&mut session, "walking to the car", BY_CAR_M, 0.3, 20.0)?;
    let second = from_bag(&mut session, "Coil of rope", false)?;
    let seen: HaulWatch = resource(&session);
    expect(seen.tied == 1, || {
        format!(
            "no rope was tied: {:?} then {:?}",
            first.panel, second.panel
        )
    })?;
    let at = session.run("the rope lying", 0.2)?;
    let (east, north) = (3.5 - at.east_m, 7.0 - at.north_m);
    if !session.status().prompt.starts_with("Press E to drive") {
        return Err(format!(
            "the car is not in reach {:.1} m away: {}",
            east.hypot(north),
            session.status().prompt
        ));
    }
    session.set(|input| input.use_presses += 1);
    let from = session.until("getting into the car", 3.0, |m| m.activity == Driving)?;
    session.set(|input| {
        input.forward = 0.4;
        input.heading_rad = 0.0;
    });
    session.until("driving off", 40.0, |m| m.distance_m(&from) > TOWS_M)?;
    session.set(|input| input.forward = 0.0);
    let at = session.run("rolling on", 0.5)?;
    let seen: HaulWatch = resource(&session);
    let followed_at_m = loose(&session)
        .get(load)
        .map_or(f64::INFINITY, |(east, north, _)| {
            (east - at.east_m).hypot(north - at.north_m)
        });
    expect(seen.parted == 0 && followed_at_m < FOLLOWS_WITHIN_M, || {
        format!("the crate is {followed_at_m:.1} m behind the car: {seen:?}")
    })?;
    Ok(Some(HaulReport {
        carried_within_m,
        threw_m,
        towed_m: at.distance_m(&from),
        followed_at_m,
        frames: session.frames,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_adapter_with_nothing_loose_has_nothing_to_check() {
        let physics = Box::new(ow_null::NullPhysics::new());
        assert_eq!(check_haul(physics).unwrap(), None);
    }
}
