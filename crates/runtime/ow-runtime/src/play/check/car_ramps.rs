//! The headless check of a garage on several floors that is driven up.
//!
//! The player gets into their car and drives up the ramps of a garage, from the ground to its
//! highest floor. Cars stand in the bays up there, and the wall at the edge holds a car that is
//! driven against it. Where nothing that is built is solid, only the parked cars are looked for.

use super::{Coast, LEVEL, RATE_HZ, Session, expect};
use crate::play::KerbWatch;
use ow_built::{BuiltTile, lay_car_ramps};
use ow_geo::{Geodetic, LocalFrame, TileId};
use ow_math::wrap_angle;
use ow_port_physics::PhysicsPort;
use ow_session::PlayerActivity;

/// Where the middle of the garage is, in metres east and north of the start.
const GARAGE_AT_M: (f64, f64) = (10.0, 75.0);
/// How fast the player drives, in metres per second, and how near a place they are when they
/// steer for the next, in metres.
const DRIVES_M_S: f64 = 3.5;
const NEAR_M: f64 = 2.5;
/// How far beyond the end of a ramp and how far beside it the player turns round, in metres.
const TURNS_AT_M: f64 = 4.5;
const ASIDE_M: f64 = 8.5;
/// Who goes slower than this for so long stands at something and backs off for a while, in metres
/// per second and seconds.
const STANDS_M_S: f64 = 0.25;
const STOOD_S: f64 = 1.5;
const BACKS_FOR_S: f64 = 2.0;
/// How long it takes at most until every bay near has been looked over, in seconds.
const PUT_OUT_S: f64 = 30.0;
/// The most seconds the way from one place to the next takes.
const MOST_SECONDS: f64 = 40.0;
/// How much higher or lower than its floor a car is at most, in metres.
const ON_IT_M: f64 = 1.3;
/// How long the car is driven against the wall, in seconds, and how far beyond the middle of
/// the wall the middle of the car is then at most, in metres.
const AGAINST_S: f64 = 8.0;
const BEYOND_M: f64 = 0.0;

/// What the check of a garage measured.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CarRampsReport {
    /// How much higher than the ground before the garage the highest floor is, in metres.
    pub climbed_m: f64,
    /// How many cars stood parked on the floors off the ground.
    pub parked_up: usize,
    /// How long the way up took, in seconds, and how far from the edge of the floor the car came
    /// to a stop at the wall, in metres, if it could be driven up.
    pub driven: Option<(f64, f64)>,
}

/// A place on the plan, in metres east and north of the start, and how high it is, in metres.
type Place = (f64, f64, f64);

/// The ramps of the garage from the lowest up, each by its foot and its head.
fn ramps(coast: &Coast) -> Result<Vec<(Place, Place)>, String> {
    let middle = coast.place(GARAGE_AT_M.0, GARAGE_AT_M.1);
    let id = TileId::containing(LEVEL, middle.latitude_rad, middle.longitude_rad);
    let mut tile = BuiltTile::decode(&coast.built_on(id).encode()).map_err(|e| e.to_string())?;
    let roads = tile.roads.len();
    lay_car_ramps(&mut tile);
    let level = Geodetic::new(coast.start.latitude_rad, coast.start.longitude_rad, 0.0);
    let frame = LocalFrame::at(level);
    let place = |at: &ow_built::RoadPoint| {
        let (point, height_m) = (at.point, f64::from(at.height_m));
        let at = Geodetic::from_degrees(point.latitude_deg, point.longitude_deg, 0.0);
        let at = frame.to_local(at.to_ecef());
        (at.x, -at.z, height_m)
    };
    let found: Vec<(Place, Place)> = (tile.roads.iter().skip(roads))
        .filter_map(|road| match road.points.as_slice() {
            [.., foot, head] => Some((place(foot), place(head))),
            _ => None,
        })
        .collect();
    expect(found.len() == super::GARAGE_FLOORS as usize, || {
        format!("the garage has {} ramps", found.len())
    })?;
    Ok(found)
}

/// Drives to a place on the plan and says when it got there.
fn drive_to(
    session: &mut Session,
    what: &str,
    (east_m, north_m): (f64, f64),
) -> Result<super::Moment, String> {
    let (mut last, mut stood_s) = (None, 0.0);
    for _ in 0..(MOST_SECONDS * RATE_HZ) as u32 {
        let Some(moment) = session.step()? else {
            continue;
        };
        let heading = session.facing_rad();
        let (east, north) = (east_m - moment.east_m, north_m - moment.north_m);
        if east.hypot(north) < NEAR_M {
            return Ok(moment);
        }
        // Who stands at something backs off and comes again.
        stood_s = if moment.speed_m_s.abs() < STANDS_M_S {
            stood_s + 1.0 / RATE_HZ
        } else {
            0.0
        };
        if stood_s > STOOD_S {
            let right = f64::signum(wrap_angle(east.atan2(north) - heading));
            session.set(|input| {
                (input.forward, input.right, input.jump) = (-0.6, -right as f32, false)
            });
            session.run("backing off", BACKS_FOR_S)?;
            stood_s = 0.0;
            continue;
        }
        let turn = wrap_angle(east.atan2(north) - heading);
        session.set(|input| {
            input.right = (turn * 2.5).clamp(-1.0, 1.0) as f32;
            (input.forward, input.jump) = if moment.speed_m_s < DRIVES_M_S {
                (0.7, false)
            } else {
                (0.0, moment.speed_m_s > DRIVES_M_S * 1.8)
            };
        });
        last = Some(moment);
    }
    Err(format!(
        "{what} to {east_m:.1}, {north_m:.1} did not happen; last seen {last:?}"
    ))
}

/// Drives up a garage on the adapter `physics` and reports what it was like, or says what went
/// wrong.
pub fn check_car_ramps(physics: Box<dyn PhysicsPort>) -> Result<CarRampsReport, String> {
    let is_solid = physics.capabilities().triangle_meshes;
    let mut coast = Coast::new()?;
    coast.garage_at_m = Some(GARAGE_AT_M);
    let ramps = ramps(&coast)?;
    let middle = GARAGE_AT_M;
    let mut session = Session::start(physics, coast, |config| {
        config.set_local_hour(12.0);
        for (rule, value) in [
            ("traffic.density", 0.0),
            ("conflict.enabled", 0.0),
            ("ecology.plants", 0.0),
        ] {
            let _ = config.rules.set(rule, value);
        }
    })?;
    session.until("standing on the ground", 20.0, |m| {
        m.activity == PlayerActivity::OnFoot
    })?;
    session.run("the town settling", 1.0)?;
    super::round::into_the_car(&mut session)?;
    let began = session.frames;
    let (Some(first), Some((_, last))) = (ramps.first(), ramps.last()) else {
        return Err("the garage has no ramps".to_owned());
    };
    let ways = if is_solid { ramps.as_slice() } else { &[] };
    for (floor, (foot, head)) in ways.iter().enumerate() {
        let (east, north) = (head.0 - foot.0, head.1 - foot.1);
        let long_m = east.hypot(north);
        let along = (east / long_m, north / long_m);
        // Into the garage from the side the ramps are on.
        let to_middle = (middle.0 - foot.0, middle.1 - foot.1);
        let left = (-along.1, along.0);
        let way = (to_middle.0 * left.0 + to_middle.1 * left.1).signum();
        let inward = (left.0 * way, left.1 * way);
        let at = |from: &Place, along_m: f64, in_m: f64| {
            (
                from.0 + along.0 * along_m + inward.0 * in_m,
                from.1 + along.1 * along_m + inward.1 * in_m,
            )
        };
        if floor == 0 {
            // Along the outside of the garage and round its corner to the foot of its lowest
            // ramp.
            for (what, place) in [
                ("coming up", at(head, 12.0, -10.0)),
                ("going along it", at(foot, -16.0, -12.0)),
                ("going round it", at(foot, -34.0, -8.0)),
                ("turning in", at(foot, -24.0, 0.0)),
                ("coming in", at(foot, -10.0, 0.0)),
            ] {
                drive_to(&mut session, what, place)?;
            }
        } else {
            drive_to(
                &mut session,
                "turning round",
                at(head, TURNS_AT_M, TURNS_AT_M),
            )?;
            drive_to(&mut session, "going back", at(head, -4.0, ASIDE_M))?;
            drive_to(&mut session, "along the floor", at(foot, 2.0, ASIDE_M))?;
            drive_to(
                &mut session,
                "turning to the ramp",
                at(foot, -TURNS_AT_M, TURNS_AT_M),
            )?;
        }
        drive_to(&mut session, "onto the ramp", at(foot, 1.0, 0.0))?;
        let top = drive_to(&mut session, "up the ramp", at(head, 2.0, 0.0))?;
        expect((top.height_m - head.2).abs() < ON_IT_M, || {
            format!("the car is not on floor {}: {top:?}, {head:?}", floor + 1)
        })?;
    }
    let seconds = f64::from(session.frames - began) / RATE_HZ;
    let is_up = |height_m: f64| {
        let mut heads = ramps.iter().map(|(_, head)| head.2);
        heads.any(|up_m| (height_m - up_m).abs() < ON_IT_M)
    };
    if !is_solid {
        session.run("cars being put out", PUT_OUT_S)?;
    }
    let parked_up = (session.watched::<KerbWatch>().out.iter())
        .filter(|(at, _)| is_up(at.height_m))
        .count();
    expect(parked_up > 5, || {
        format!("{parked_up} cars stand on the floors off the ground")
    })?;
    let mut report = CarRampsReport {
        climbed_m: last.2 - first.0.2,
        parked_up,
        driven: None,
    };
    if !is_solid {
        return Ok(report);
    }

    // Straight on, against the wall at the end.
    session.set(|input| {
        (input.forward, input.right, input.jump) = (0.6, 0.0, false);
    });
    let stopped = session.run("driving against the wall", AGAINST_S)?;
    let Some((foot, head)) = ramps.last() else {
        return Ok(report);
    };
    let (east, north) = (head.0 - foot.0, head.1 - foot.1);
    let long_m = east.hypot(north);
    let (east, north) = (east / long_m, north / long_m);
    let (half_wide_m, half_deep_m) = super::GARAGE_HALF_M;
    let edge_m = half_wide_m * east.abs() + half_deep_m * north.abs();
    let held_m = edge_m - (stopped.east_m - middle.0) * east - (stopped.north_m - middle.1) * north;
    report.driven = Some((seconds, held_m));
    expect(
        held_m > BEYOND_M && (stopped.height_m - last.2).abs() < ON_IT_M,
        || format!("the wall did not hold the car: {report:?}, {stopped:?}"),
    )?;
    // Whoever gets out up there stands on that floor, not on the ground under the garage.
    session.set(|input| (input.forward, input.use_presses) = (0.0, input.use_presses + 1));
    let out = session.run("getting out on the highest floor", 2.0)?;
    expect(
        out.activity == PlayerActivity::OnFoot && (out.height_m - last.2).abs() < ON_IT_M,
        || format!("whoever got out is not on the floor of their car: {out:?}"),
    )?;
    Ok(report)
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_null::NullPhysics;

    #[test]
    fn cars_are_parked_on_the_floors_of_a_garage() {
        let report = check_car_ramps(Box::new(NullPhysics::new())).unwrap();
        assert!(
            report.climbed_m > 5.0 && report.driven.is_none(),
            "{report:?}"
        );
    }
}
