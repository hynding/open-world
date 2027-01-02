//! The headless check of a food truck.
//!
//! At lunch a truck stands at the kerb near the shop, where no car is parked.
//! The player walks up to its window and buys something, and cannot walk
//! through it. People who walk by stop for it. In the morning it is not
//! there, and one whose time is over leaves once nobody is near.

use super::strike::resource;
use super::town::choose;
use super::traversal::walk_to;
use super::{Coast, Session, expect, kerb};
use crate::play::StreetWatch;
use crate::truck_mesh::TRUCK_M;
use ow_port_physics::PhysicsPort;
use ow_session::{Appearance, PlayerActivity, StandIn};

/// The longest it may take until the truck is there, until someone who walks
/// by has stopped at it, and until it has left, in seconds.
const COMES_WITHIN_S: u32 = 10;
const BROWSES_WITHIN_S: u32 = 400;
const LEAVES_WITHIN_S: u32 = 200;
/// How far from the middle of the truck the player stands to buy, in metres.
const BUYS_AT_M: f64 = 2.0;

/// What the check of a food truck measured.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TruckReport {
    /// How far the nearest parked car stood from it, in metres.
    pub car_away_m: f64,
    /// The most people who stood before it at once.
    pub browsing: usize,
    /// What the player paid at it, in cents.
    pub paid_cents: i64,
    /// How many frames the sessions took.
    pub frames: u32,
}

/// Where the truck is, in metres east and north of the start, and which way
/// its window faces, as a step of a metre.
fn truck(session: &Session, start: ow_geo::Geodetic) -> Option<((f64, f64), (f64, f64))> {
    let frame = ow_geo::LocalFrame::at(start);
    let world = session.simulation.server()?.world();
    let drawn = world
        .iter::<Appearance>()
        .find(|(_, look)| {
            matches!(
                look,
                Appearance::Figure {
                    kind: StandIn::FoodTruck,
                    ..
                }
            )
        })
        .and_then(|(entity, _)| world.get::<ow_math::Transform>(entity))?;
    let at = frame.to_local(drawn.translation);
    let right = drawn.rotation.rotate(ow_math::Vec3::X).as_dvec3();
    let right = frame.direction_to_local(right);
    Some(((at.x, -at.z), (right.x, -right.z)))
}

/// Buys from a food truck with the adapter `physics` makes and reports what
/// it was like, or says what went wrong.
pub fn check_truck(physics: impl Fn() -> Box<dyn PhysicsPort>) -> Result<TruckReport, String> {
    use PlayerActivity::OnFoot;
    let begin = |hour: f64, speed: f64| {
        let coast = Coast::with_town()?;
        let start = coast.place(0.0, 0.0);
        let mut session = Session::start(physics(), coast, |config| {
            for (rule, value) in [
                ("traffic.density", 0.0),
                ("traffic.parked_share", 0.8),
                ("street.buskers", 0.0),
                ("street.truck_share", 1.0),
                ("street.truck_shops_least", 1.0),
                ("street.truck_weather", 0.0),
                ("time.fixed_hour", hour),
                ("time.speed", speed),
            ] {
                let _ = config.rules.set(rule, value);
            }
        })?;
        session.until("standing on the ground", 20.0, |m| m.activity == OnFoot)?;
        Ok::<_, String>((session, start))
    };
    let (mut session, start) = begin(12.0, 1.0)?;
    for _ in 0..COMES_WITHIN_S {
        session.run("the truck coming", 1.0)?;
        if resource::<StreetWatch>(&session).trucks > 0 {
            break;
        }
    }
    let (at, sells_to) = truck(&session, start).ok_or("no food truck came at lunch".to_owned())?;
    session.run("the cars being parked", 1.0)?;
    let car_away_m = kerb::parked(&session, start)
        .into_iter()
        .map(|car| (car.0 - at.0).hypot(car.1 - at.1))
        .fold(f64::MAX, f64::min);
    expect((5.0..60.0).contains(&car_away_m), || {
        format!("the nearest parked car is {car_away_m:.1} m from the truck")
    })?;

    // Round its end to the window.
    let along = (sells_to.1, -sells_to.0);
    let by = |out_m: f64, along_m: f64| {
        (
            at.0 + sells_to.0 * out_m + along.0 * along_m,
            at.1 + sells_to.1 * out_m + along.1 * along_m,
        )
    };
    let half_long_m = f64::from(TRUCK_M.z) * 0.5;
    let stood = session.run("looking round", 0.2)?;
    let behind = (stood.east_m - at.0) * sells_to.0 + (stood.north_m - at.1) * sells_to.1 < 0.0;
    if behind {
        for (out_m, along_m) in [(-2.5, half_long_m + 1.2), (2.5, half_long_m + 1.2)] {
            walk_to(
                &mut session,
                "walking round it",
                by(out_m, along_m),
                0.8,
                90.0,
            )?;
        }
    }
    walk_to(&mut session, "walking up", by(BUYS_AT_M, 0.0), 0.5, 90.0)?;
    session.run("standing before it", 0.3)?;
    let before = session.status();
    expect(before.prompt.starts_with("Press E to shop at"), || {
        format!("nobody sells anything there: {before:?}")
    })?;
    session.set(|input| input.use_presses += 1);
    session.run("being greeted", 0.3)?;
    let after = choose(&mut session, 1)?;
    let paid_cents = before.money_cents - after.money_cents;
    expect(paid_cents > 0, || format!("nothing was sold: {after:?}"))?;

    session.set(|input| {
        input.heading_rad = (-sells_to.0).atan2(-sells_to.1) as f32;
        input.forward = 1.0;
    });
    let stopped = session.run("walking into it", 2.0)?;
    session.set(|input| input.forward = 0.0);
    let is_solid = physics().capabilities().collisions;
    let out_m = (stopped.east_m - at.0) * sells_to.0 + (stopped.north_m - at.1) * sells_to.1;
    expect(!is_solid || out_m > f64::from(TRUCK_M.x) * 0.5, || {
        format!("the player walked into the truck: {stopped:?}")
    })?;
    walk_to(&mut session, "making room", by(6.0, 6.0), 1.0, 60.0)?;
    let mut browsing = 0;
    for _ in 0..BROWSES_WITHIN_S {
        session.run("people walking by", 1.0)?;
        browsing = browsing.max(resource::<StreetWatch>(&session).browsing);
        if browsing > 0 {
            break;
        }
    }
    expect(browsing > 0, || "nobody stops at the truck".to_owned())?;
    let mut frames = session.frames;

    let (mut morning, _) = begin(9.0, 1.0)?;
    morning.run("a morning without a truck", 3.0)?;
    expect(truck(&morning, start).is_none(), || {
        "a food truck is there in the morning".to_owned()
    })?;
    frames += morning.frames;

    // The day goes by at four minutes a second.
    let (mut later, _) = begin(-1.0, 240.0)?;
    let mut came = false;
    let mut left = false;
    for _ in 0..LEAVES_WITHIN_S {
        later.run("the day going by", 1.0)?;
        let is_there = resource::<StreetWatch>(&later).trucks > 0;
        if is_there && !came {
            came = true;
            walk_to(&mut later, "walking off", (0.0, -60.0), 4.0, 120.0)?;
        }
        left = came && resource::<StreetWatch>(&later).trucks == 0;
        if left {
            break;
        }
    }
    expect(left && truck(&later, start).is_none(), || {
        format!("a truck came: {came}, and it left: {left}")
    })?;
    frames += later.frames;
    Ok(TruckReport {
        car_away_m,
        browsing,
        paid_cents,
        frames,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_null::NullPhysics;

    #[test]
    fn a_truck_comes_at_lunch_and_sells() {
        let report = check_truck(|| Box::new(NullPhysics::new())).unwrap();
        assert!(report.browsing > 0, "{report:?}");
    }
}
