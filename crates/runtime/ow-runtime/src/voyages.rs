//! Boats that sail along the coast by day: where each is, worked out from the time all players
//! share.
//!
//! Nothing of them is sent. A client draws those it can see, and the server makes those near
//! players solid.

use crate::airliners::{AirRoute, Flight, earlier, flights};
use crate::sea::sea_map;
use ow_geo::{Geodetic, LocalFrame};
use ow_math::{DQuat, DVec3, SeededRng, Transform};
use ow_ocean::Ocean;

/// A way over the sea that boats take one after another.
#[derive(Debug, Clone, PartialEq)]
pub struct SeaRoute {
    /// The places it goes by, in order, and how far to the right of each boats keep at most,
    /// in metres. The heights do not count.
    pub points: Vec<(Geodetic, f64)>,
    /// How fast they go, in metres per second.
    pub speed_m_s: f64,
    /// How long after one the next comes, in seconds, if there is one.
    pub every_s: f64,
    /// The share of those times, from 0 to 1, that have one.
    pub share: f64,
    /// Whether they sail. Others have motors.
    pub sails: bool,
}

/// Between which hours of the day, by the sun, boats set out.
const SET_OUT_HOURS: (f64, f64) = (8.0, 17.0);
/// Between which winds boats go home, the first to do so before the last, in metres per second.
const HOME_FROM_M_S: (f64, f64) = (13.0, 19.0);
/// How far to the right of the route a boat keeps at least, as a share of the most there.
const RIGHT_LEAST: f64 = 0.3;
/// How far apart the places are that the way a boat points is taken from, in seconds.
const LOOK_S: f64 = 1.0;
/// How many looks there are of each sort of boat.
const LOOKS: u64 = 5;
/// How long the first look of one that sails is and how much longer each after it, and the
/// same of one with a motor, in metres.
const SAILS_LONG_M: (f64, f64) = (8.5, 1.1);
const MOTORS_LONG_M: (f64, f64) = (7.5, 1.7);
/// How wide a boat is and how much wider for each metre it is long, in metres.
const WIDE_M: (f64, f64) = (1.1, 0.24);
/// How high the sides stand out of the water and how much for each metre of length, for one
/// that sails and for one with a motor, in metres.
const SIDE_M: f64 = 0.45;
const SIDE_PER_M: (f64, f64) = (0.05, 0.065);
/// A bow with a motor behind it is lifted so far, in radians.
const LIFTS_RAD: f64 = 0.035;
/// Kept apart from the numbers of the ways through the air.
const SALT: u64 = 0x7365_6100;

/// A boat out at sea.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Voyage {
    /// Always the same for one boat.
    pub(crate) id: u64,
    /// Where its middle is at the zero of the ground's heights, in Earth-centred metres.
    pub(crate) at: DVec3,
    /// The compass direction of its bow, in radians.
    pub(crate) heading_rad: f64,
    /// Which of the looks of its sort it has.
    pub(crate) look: u64,
    pub(crate) sails: bool,
}

/// How long a boat of a look is, in metres.
pub(crate) fn long_m(sails: bool, look: u64) -> f64 {
    let (first_m, more_m) = if sails { SAILS_LONG_M } else { MOTORS_LONG_M };
    first_m + look as f64 * more_m
}

/// How wide one so long is, in metres.
pub(crate) fn wide_m(long_m: f64) -> f64 {
    WIDE_M.0 + WIDE_M.1 * long_m
}

/// How high its deck is over the water, in metres.
pub(crate) fn deck_m(sails: bool, long_m: f64) -> f64 {
    SIDE_M + long_m * if sails { SIDE_PER_M.0 } else { SIDE_PER_M.1 }
}

/// The boats that are out at `seconds` of the time everybody shares, at an hour of the day by
/// the sun, in a wind in metres per second.
pub(crate) fn voyages(routes: &[SeaRoute], seconds: f64, hour: f64, wind_m_s: f64) -> Vec<Voyage> {
    let mut out = Vec::new();
    for (number, route) in routes.iter().enumerate() {
        let points = route.points.iter();
        let way = AirRoute {
            points: points
                .map(|(at, _)| Geodetic::new(at.latitude_rad, at.longitude_rad, 0.0))
                .collect(),
            speed_m_s: route.speed_m_s,
            every_s: route.every_s,
            share: route.share,
            leaves_trails: false,
        };
        // Those that leave by day are asked for, at whatever hour they come home.
        for flight in flights(&way, SALT + number as u64, seconds, 12.0) {
            let set_out = hour - flight.gone_s / 3_600.0;
            let mut rng = SeededRng::new(flight.id);
            if !(SET_OUT_HOURS.0..SET_OUT_HOURS.1).contains(&set_out)
                || wind_m_s > rng.range(HOME_FROM_M_S.0, HOME_FROM_M_S.1)
            {
                continue;
            }
            let right = rng.range(RIGHT_LEAST, 1.0);
            let look = rng.next_u64() % LOOKS;
            let place_at = |ago_s: f64| {
                let at = earlier(&way, &flight, ago_s)?;
                Some(kept_right(route, &flight, at, (ago_s, right)))
            };
            let (Some(now), Some(was)) = (place_at(0.0), place_at(LOOK_S)) else {
                continue;
            };
            let went = LocalFrame::at(was).to_local(now.to_ecef());
            out.push(Voyage {
                id: flight.id,
                at: now.to_ecef(),
                heading_rad: went.x.atan2(-went.z),
                look,
                sails: route.sails,
            });
        }
    }
    out
}

/// Where a boat is that was in the middle of its way at `at` so long ago, in seconds: to the
/// right of there, by a share of the most the route has.
fn kept_right(
    route: &SeaRoute,
    flight: &Flight,
    at: DVec3,
    (ago_s, share): (f64, f64),
) -> Geodetic {
    let mut gone_m = (flight.gone_s - ago_s) * route.speed_m_s;
    let mut most_m = 0.0;
    for pair in route.points.windows(2) {
        let [(from, from_m), (to, to_m)] = pair else {
            continue;
        };
        let flat = |at: &Geodetic| Geodetic::new(at.latitude_rad, at.longitude_rad, 0.0);
        let long_m = flat(from).to_ecef().distance(flat(to).to_ecef()).max(1.0);
        most_m = from_m + (to_m - from_m) * (gone_m / long_m).min(1.0);
        if gone_m <= long_m {
            break;
        }
        gone_m -= long_m;
    }
    let up = at.normalize_or(DVec3::Y);
    let right = flight.ahead.cross(up).normalize_or(DVec3::X);
    let mut place = Geodetic::from_ecef(at + right * (most_m * share));
    place.height_m = 0.0;
    place
}

/// How a boat lies on the sea at `seconds`: as high as the swell under it, pitching over it,
/// and leaning so far to its left, in radians.
pub(crate) fn lies(boat: &Voyage, lean_rad: f64, ocean: &Ocean, seconds: f64) -> Transform {
    let mut place = Geodetic::from_ecef(boat.at);
    let (sin, cos) = boat.heading_rad.sin_cos();
    let quarter_m = long_m(boat.sails, boat.look) * 0.25;
    let (east_m, north_m) = sea_map(place);
    let at =
        |ahead_m: f64| ocean.height_m(east_m + sin * ahead_m, north_m + cos * ahead_m, seconds);
    let (bow_m, stern_m) = (at(quarter_m), at(-quarter_m));
    place.height_m = (bow_m + stern_m) * 0.5;
    let lifts_rad = if boat.sails { 0.0 } else { LIFTS_RAD };
    let pitch_rad = ((bow_m - stern_m) / (quarter_m * 2.0)).atan() + lifts_rad;
    let frame = LocalFrame::at(place);
    let rotation = frame.orientation()
        * DQuat::from_rotation_y(-boat.heading_rad)
        * DQuat::from_rotation_x(pitch_rad)
        * DQuat::from_rotation_z(lean_rad);
    Transform::from_translation(frame.origin).with_rotation(rotation.as_quat())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn route() -> SeaRoute {
        SeaRoute {
            points: [(33.98, -118.50), (34.00, -118.53), (34.01, -118.58)]
                .map(|(north, east)| (Geodetic::from_degrees(north, east, 0.0), 150.0))
                .to_vec(),
            speed_m_s: 3.0,
            every_s: 200.0,
            share: 1.0,
            sails: true,
        }
    }

    #[test]
    fn boats_are_out_by_day_and_not_at_night_or_in_a_storm() {
        let routes = [route()];
        let by_day = voyages(&routes, 50_000.0, 13.0, 5.0);
        assert!(by_day.len() > 8, "{}", by_day.len());
        assert_eq!(by_day, voyages(&routes, 50_000.0, 13.0, 9.0));
        for (hour, wind_m_s) in [(2.0, 5.0), (13.0, 22.0), (23.0, 5.0)] {
            assert!(voyages(&routes, 50_000.0, hour, wind_m_s).is_empty());
        }
    }

    #[test]
    fn a_boat_goes_on_the_way_its_bow_points() {
        let routes = [route()];
        let now = voyages(&routes, 50_000.0, 13.0, 5.0);
        let then = voyages(&routes, 50_010.0, 13.0, 5.0);
        let mut seen = 0;
        for boat in &now {
            let Some(later) = then.iter().find(|later| later.id == boat.id) else {
                continue;
            };
            let frame = LocalFrame::at(Geodetic::from_ecef(boat.at));
            let went = frame.to_local(later.at);
            assert!((went.length() - 30.0).abs() < 4.0, "{went:?}");
            let turned = went.x.atan2(-went.z) - boat.heading_rad;
            assert!(turned.cos() > 0.98, "{turned}");
            assert!(went.y.abs() < 0.1);
            seen += 1;
        }
        assert!(seen > 5);
    }
}
