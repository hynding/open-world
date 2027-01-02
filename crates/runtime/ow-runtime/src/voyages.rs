//! Boats that sail along the coast by day, people on boards nearer to it and ships farther out:
//! where each is, worked out from the time all players share.
//!
//! Nothing of them is sent. A client draws those it can see, and the server makes those near
//! players solid.

use crate::airliners::{AirRoute, AirSort, Flight, earlier_over, flights_over, places_of};
use crate::sea::sea_map;
use ow_geo::{Geodetic, LocalFrame};
use ow_math::{DQuat, DVec3, SeededRng, Transform};
use ow_ocean::Ocean;

/// What goes along a way over the sea.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum SeaSort {
    /// Boats that sail.
    Sails,
    /// Boats with motors.
    Motors,
    /// People who stand on paddleboards.
    Paddles,
    /// People on boards with a sail, who need some wind.
    Windsurfers,
    /// People on boards that a kite pulls, who need some wind too.
    Kitesurfers,
    /// Ships that carry goods, which go by night too and in any wind.
    Ships,
}

/// A way over the sea that boats take one after another.
#[derive(Debug, Clone, PartialEq)]
pub struct SeaRoute {
    /// The places it goes by, in order, and how far to the right of each boats keep at most,
    /// in metres. The heights do not count.
    pub points: Vec<(Geodetic, f64)>,
    /// How fast they go, in metres per second. Where it is 0 there is always one, which lies at
    /// the first place with its bow to the second.
    pub speed_m_s: f64,
    /// How long after one the next comes, in seconds, if there is one.
    pub every_s: f64,
    /// The share of those times, from 0 to 1, that have one.
    pub share: f64,
    /// What they are.
    pub sort: SeaSort,
}

/// Between which hours of the day, by the sun, boats set out.
const SET_OUT_HOURS: (f64, f64) = (8.0, 17.0);
/// Between which winds in their gusts boats go home, the first to do so before the last, in
/// metres per second.
const HOME_FROM_M_S: (f64, f64) = (16.0, 23.0);
/// The same for people on paddleboards.
const PADDLES_HOME_FROM_M_S: (f64, f64) = (6.0, 9.5);
/// Between which winds in their gusts people on boards with a sail or a kite come out, the
/// first to do so before the last, in metres per second.
const BLOWN_OUT_FROM_M_S: (f64, f64) = (4.5, 6.5);
/// How far to the right of the route a boat keeps at least, as a share of the most there.
const RIGHT_LEAST: f64 = 0.3;
/// More than the straight line between two places of a route is under the sea, which is round,
/// in metres: that much on a stretch of 50 km.
const UNDER_SEA_M: f64 = 60.0;
/// How far apart the places are that the way a boat points is taken from, in seconds.
const LOOK_S: f64 = 1.0;
/// How many looks there are of each sort of boat.
pub(crate) const LOOKS: u64 = 5;
/// How long the first look of one that sails is and how much longer each after it, and the
/// same of one with a motor, in metres.
const SAILS_LONG_M: (f64, f64) = (8.5, 1.1);
const MOTORS_LONG_M: (f64, f64) = (7.5, 1.7);
/// The same of a paddleboard, how wide one is, and how high its top is over the water, in
/// metres.
const BOARDS_LONG_M: (f64, f64) = (3.2, 0.1);
const BOARD_WIDE_M: f64 = 0.8;
const BOARD_UP_M: f64 = 0.08;
/// How long the first look of a ship is and how much longer each after it, how wide one is as a
/// share of that, and how high its deck is, in metres.
const SHIPS_LONG_M: (f64, f64) = (190.0, 22.0);
const SHIP_WIDE: f64 = 0.14;
const SHIP_DECK_M: f64 = 9.0;
/// How much of the swell a ship goes up and down with.
const SHIP_HEAVES: f64 = 0.1;
/// The same as the length of a paddleboard for one with a sail and one with a kite, and how
/// wide those are, in metres.
const SAIL_BOARD_M: (f64, f64) = (2.45, 0.64);
const KITE_BOARD_M: (f64, f64) = (1.38, 0.42);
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
    pub(crate) sort: SeaSort,
}

/// How long a boat of a look is, in metres.
pub(crate) fn long_m(sort: SeaSort, look: u64) -> f64 {
    let (first_m, more_m) = match sort {
        SeaSort::Sails => SAILS_LONG_M,
        SeaSort::Motors => MOTORS_LONG_M,
        SeaSort::Paddles => BOARDS_LONG_M,
        SeaSort::Windsurfers => (SAIL_BOARD_M.0, 0.0),
        SeaSort::Kitesurfers => (KITE_BOARD_M.0, 0.0),
        SeaSort::Ships => SHIPS_LONG_M,
    };
    first_m + look as f64 * more_m
}

/// How wide one of a sort so long is, in metres.
pub(crate) fn wide_m(sort: SeaSort, long_m: f64) -> f64 {
    match sort {
        SeaSort::Paddles => BOARD_WIDE_M,
        SeaSort::Windsurfers => SAIL_BOARD_M.1,
        SeaSort::Kitesurfers => KITE_BOARD_M.1,
        SeaSort::Ships => SHIP_WIDE * long_m,
        SeaSort::Sails | SeaSort::Motors => WIDE_M.0 + WIDE_M.1 * long_m,
    }
}

/// How high its deck is over the water, in metres.
pub(crate) fn deck_m(sort: SeaSort, long_m: f64) -> f64 {
    match sort {
        SeaSort::Sails => SIDE_M + long_m * SIDE_PER_M.0,
        SeaSort::Motors => SIDE_M + long_m * SIDE_PER_M.1,
        SeaSort::Paddles | SeaSort::Windsurfers | SeaSort::Kitesurfers => BOARD_UP_M,
        SeaSort::Ships => SHIP_DECK_M,
    }
}

/// Whether somebody of a sort is out who set out at an hour of the day by the sun, in a wind
/// whose gusts are so fast, in metres per second. `share` is from 0 to 1 and says how much wind
/// they put up with.
fn is_out(sort: SeaSort, (set_out, gusts_m_s): (f64, f64), share: f64) -> bool {
    let within = |(from, to): (f64, f64)| from + (to - from) * share;
    let home_from_m_s = match sort {
        SeaSort::Ships => return true,
        SeaSort::Paddles => within(PADDLES_HOME_FROM_M_S),
        _ => within(HOME_FROM_M_S),
    };
    let is_blown = matches!(sort, SeaSort::Windsurfers | SeaSort::Kitesurfers);
    (SET_OUT_HOURS.0..SET_OUT_HOURS.1).contains(&set_out)
        && gusts_m_s <= home_from_m_s
        && (!is_blown || gusts_m_s >= within(BLOWN_OUT_FROM_M_S))
}

/// The ship that always lies on a route nothing goes along, by the number of the route.
fn moored(route: &SeaRoute, number: usize) -> Option<Voyage> {
    let [(at, _), (toward, _), ..] = route.points.as_slice() else {
        return None;
    };
    let id = SeededRng::new(SALT).fork(number as u64).next_u64();
    let bow = LocalFrame::at(*at).to_local(toward.to_ecef());
    Some(Voyage {
        id,
        at: at.to_ecef(),
        heading_rad: bow.x.atan2(-bow.z),
        look: LOOKS - 1,
        sort: route.sort,
    })
}

/// The ways boats take, with what of them stays the same worked out once: this is asked for in
/// every frame and every tick.
#[derive(Debug, Default)]
pub(crate) struct SeaWays(Vec<SeaWay>);

/// One such way.
#[derive(Debug)]
struct SeaWay {
    route: SeaRoute,
    way: AirRoute,
    /// The places it goes by, in Earth-centred metres.
    places: Vec<DVec3>,
    /// The middle of a ball that holds all that go along it, in Earth-centred metres, and how
    /// far that reaches, in metres.
    ball: (DVec3, f64),
    /// How far beside it any of them keeps at most, in metres.
    aside_m: f64,
}

impl SeaWay {
    fn of(route: &SeaRoute) -> Self {
        let points = route.points.iter();
        let way = AirRoute {
            sort: AirSort::default(),
            points: points
                .map(|(at, _)| Geodetic::new(at.latitude_rad, at.longitude_rad, 0.0))
                .collect(),
            speed_m_s: route.speed_m_s,
            every_s: route.every_s,
            share: route.share,
            leaves_trails: false,
        };
        let places = places_of(&way);
        let all = places.iter().fold(DVec3::ZERO, |all, place| all + *place);
        let middle = all / places.len().max(1) as f64;
        let aside_m =
            (route.points.iter()).fold(0.0, |most: f64, (_, right_m)| most.max(right_m.abs()));
        let reaches_m = places.iter().map(|place| place.distance(middle));
        let ball = (middle, reaches_m.fold(0.0, f64::max) + aside_m);
        Self {
            route: route.clone(),
            way,
            places,
            ball,
            aside_m,
        }
    }
}

impl SeaWays {
    /// Those of routes.
    pub(crate) fn of(routes: &[SeaRoute]) -> Self {
        Self(routes.iter().map(SeaWay::of).collect())
    }

    /// The boats that are out at `seconds` of the time everybody shares, at an hour of the day
    /// by the sun, in a wind whose gusts are so fast, in metres per second. Routes are left out
    /// that go nowhere nearer to any of `eyes`, in Earth-centred metres, than `within_m` says
    /// for their sort, in metres, and so are most boats that are not that near.
    pub(crate) fn out(
        &self,
        (seconds, hour, gusts_m_s): (f64, f64, f64),
        eyes: &[DVec3],
        within_m: impl Fn(SeaSort) -> f64,
    ) -> Vec<Voyage> {
        let mut out = Vec::new();
        for (number, sea_way) in self.0.iter().enumerate() {
            let SeaWay {
                route,
                way,
                places,
                ball: (middle, reaches_m),
                aside_m,
            } = sea_way;
            let from_m = reaches_m + within_m(route.sort);
            if !eyes.iter().any(|eye| eye.distance(*middle) <= from_m) {
                continue;
            }
            if route.speed_m_s <= 0.0 {
                out.extend(moored(route, number));
                continue;
            }
            // Those that leave by day are asked for, at whatever hour they come home.
            for flight in flights_over(places, way, SALT + number as u64, seconds, 12.0) {
                // Just where a boat is takes far longer to work out than that it is not near.
                let may_be_m = within_m(route.sort) + aside_m + UNDER_SEA_M;
                if !eyes.iter().any(|eye| eye.distance(flight.at) <= may_be_m) {
                    continue;
                }
                let set_out = hour - flight.gone_s / 3_600.0;
                let mut rng = SeededRng::new(flight.id);
                if !is_out(route.sort, (set_out, gusts_m_s), rng.next_f64()) {
                    continue;
                }
                let right = rng.range(RIGHT_LEAST, 1.0);
                let look = rng.next_u64() % LOOKS;
                let place_at = |ago_s: f64| {
                    let at = earlier_over(places, way, &flight, ago_s)?;
                    Some(kept_right(route, places, &flight, at, (ago_s, right)))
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
                    sort: route.sort,
                });
            }
        }
        out
    }
}

/// Where a boat is that was in the middle of its way at `at` so long ago, in seconds: to the
/// right of there, by a share of the most the route has. `places` are those the route goes by,
/// in Earth-centred metres.
fn kept_right(
    route: &SeaRoute,
    places: &[DVec3],
    flight: &Flight,
    at: DVec3,
    (ago_s, share): (f64, f64),
) -> Geodetic {
    let mut gone_m = (flight.gone_s - ago_s) * route.speed_m_s;
    let mut most_m = 0.0;
    for (pair, ends) in route.points.windows(2).zip(places.windows(2)) {
        let ([(_, from_m), (_, to_m)], [from, to]) = (pair, ends) else {
            continue;
        };
        let long_m = from.distance(*to).max(1.0);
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
    let quarter_m = long_m(boat.sort, boat.look) * 0.25;
    let (east_m, north_m) = sea_map(place);
    let at =
        |ahead_m: f64| ocean.height_m(east_m + sin * ahead_m, north_m + cos * ahead_m, seconds);
    let still_m = ocean.level_m();
    let goes = if boat.sort == SeaSort::Ships {
        SHIP_HEAVES
    } else {
        1.0
    };
    let [bow_m, stern_m] =
        [quarter_m, -quarter_m].map(|ahead_m| still_m + (at(ahead_m) - still_m) * goes);
    place.height_m = (bow_m + stern_m) * 0.5;
    let lifts_rad = if boat.sort == SeaSort::Motors {
        LIFTS_RAD
    } else {
        0.0
    };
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

    /// All that are out.
    fn voyages(routes: &[SeaRoute], seconds: f64, hour: f64, gusts_m_s: f64) -> Vec<Voyage> {
        let now = (seconds, hour, gusts_m_s);
        SeaWays::of(routes).out(now, &[DVec3::ZERO], |_| f64::INFINITY)
    }

    #[test]
    fn a_route_is_left_out_only_where_none_of_its_boats_are_near() {
        let ways = SeaWays::of(&[route()]);
        let now = (50_000.0, 13.0, 5.0);
        let all = ways.out(now, &[DVec3::ZERO], |_| f64::INFINITY);
        for north in 0..40 {
            let eye = Geodetic::from_degrees(33.9 + f64::from(north) * 0.005, -118.52, 0.0);
            let eye = eye.to_ecef();
            let near = |boats: Vec<Voyage>| -> Vec<Voyage> {
                let boats = boats.into_iter();
                boats.filter(|boat| boat.at.distance(eye) < 900.0).collect()
            };
            assert_eq!(near(ways.out(now, &[eye], |_| 900.0)), near(all.clone()));
        }
        let inland = Geodetic::from_degrees(34.2, -118.3, 100.0).to_ecef();
        assert!(ways.out(now, &[inland], |_| 900.0).is_empty());
    }

    fn route() -> SeaRoute {
        SeaRoute {
            points: [(33.98, -118.50), (34.00, -118.53), (34.01, -118.58)]
                .map(|(north, east)| (Geodetic::from_degrees(north, east, 0.0), 150.0))
                .to_vec(),
            speed_m_s: 3.0,
            every_s: 200.0,
            share: 1.0,
            sort: SeaSort::Sails,
        }
    }

    #[test]
    fn boats_are_out_by_day_and_not_at_night_or_in_a_storm() {
        let routes = [route()];
        let by_day = voyages(&routes, 50_000.0, 13.0, 5.0);
        assert!(by_day.len() > 8, "{}", by_day.len());
        assert_eq!(by_day, voyages(&routes, 50_000.0, 13.0, 9.0));
        for (hour, wind_m_s) in [(2.0, 5.0), (13.0, 24.0), (23.0, 5.0)] {
            assert!(voyages(&routes, 50_000.0, hour, wind_m_s).is_empty());
        }
    }

    #[test]
    fn people_on_boards_stay_ashore_in_more_than_a_breeze() {
        let boards = [SeaRoute {
            speed_m_s: 1.4,
            sort: SeaSort::Paddles,
            ..route()
        }];
        let out = |wind_m_s| voyages(&boards, 50_000.0, 11.0, wind_m_s).len();
        assert!(out(3.0) > 8 && out(9.6) == 0, "{} {}", out(3.0), out(9.6));
        assert!(out(7.5) < out(3.0));
        let long_m = long_m(SeaSort::Paddles, 2);
        assert!((3.0..4.0).contains(&long_m) && wide_m(SeaSort::Paddles, long_m) < 1.0);
    }

    #[test]
    fn people_with_sails_and_kites_come_out_when_the_wind_does() {
        for sort in [SeaSort::Windsurfers, SeaSort::Kitesurfers] {
            let blown = [SeaRoute {
                speed_m_s: 7.0,
                sort,
                ..route()
            }];
            let out = |gusts_m_s| voyages(&blown, 50_000.0, 14.0, gusts_m_s).len();
            assert!(out(3.0) == 0 && out(24.0) == 0);
            assert!(out(8.0) > 3 && out(5.5) <= out(8.0), "{}", out(8.0));
        }
    }

    #[test]
    fn ships_go_by_night_and_one_lies_where_it_is() {
        let ships = [
            SeaRoute {
                speed_m_s: 8.0,
                sort: SeaSort::Ships,
                ..route()
            },
            SeaRoute {
                speed_m_s: 0.0,
                sort: SeaSort::Ships,
                ..route()
            },
        ];
        let by_night = voyages(&ships, 50_000.0, 2.0, 24.0);
        assert!(by_night.len() > 3, "{}", by_night.len());
        let lies_there = |seconds| {
            let all = voyages(&ships, seconds, 2.0, 5.0);
            all.last().copied()
        };
        let ship = lies_there(50_000.0).unwrap();
        assert_eq!(Some(ship), lies_there(90_000.0));
        assert!(ship.at.distance(ships[1].points[0].0.to_ecef()) < 0.001);
        // Two metres of swell hardly move it.
        let ocean = Ocean::with_swell(0.0, 2.0, 1.0, 3);
        let height_m = |seconds| {
            let at = lies(&ship, 0.0, &ocean, seconds).translation;
            Geodetic::from_ecef(at).height_m
        };
        assert!((0..40).all(|second| height_m(f64::from(second)).abs() < 0.2));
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
