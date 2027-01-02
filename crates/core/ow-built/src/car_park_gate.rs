//! The arms across the ways into car parks, which go up for whoever comes.
//!
//! The map has the outline of a car park and the lanes that lead into it. An arm stands where
//! such a lane comes in, at the side of whoever drives in, and reaches over the lane. All the
//! ways into a car park have one or none has: that follows from where it is. Everybody who
//! holds the same tile works out the same arms.

use crate::car_park::{Laid, each_area, left_of, point_at};
use crate::paint::Plan;
use crate::street_room::StreetRoom;
use crate::tile::{BuiltTile, GeoPoint, PavedKind, Road, RoadKind, RoadPoint};
use ow_geo::{Geodetic, LocalFrame};
use ow_math::{SeededRng, hypot};
use std::cell::OnceCell;

/// The share of the open car parks that have arms, and the least one is large that does, in
/// square metres. Every garage has them.
const SHARE: f64 = 0.5;
const LEAST_M2: f64 = 900.0;
/// Sets the draw apart from the others made from the same place.
const SALT: u64 = 0x6172_6d73_0001;
/// How far inside the edge the arm is, how far beside the lane its post stands, and how far the
/// arm reaches over the far side of the lane, in metres.
const INSIDE_M: f64 = 2.0;
const BESIDE_M: f64 = 0.35;
const OVER_M: f64 = 0.1;
/// The narrowest and the widest lane that has one, in metres.
const WIDE_M: (f64, f64) = (2.4, 7.0);
/// How far the lane goes on to either side of the edge at least, in metres.
const GOES_ON_M: f64 = 5.0;
/// How far the post is from any other lane, and from a tree, in metres.
const CLEAR_M: (f64, f64) = (0.2, 1.0);
/// How near another arm is at least, in metres. Two car parks that share a way in have one.
const APART_M: f64 = 9.0;

/// An arm across a way into a car park.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CarParkGate {
    /// Where its post stands.
    pub point: GeoPoint,
    /// How high the lane is there, in metres above the ellipsoid.
    pub base_m: f32,
    /// The compass direction of whoever drives in, in radians. The arm reaches out to their
    /// left.
    pub heading_rad: f64,
    /// How far it reaches, in metres.
    pub arm_m: f64,
}

/// A way in: where the lane crosses the edge, how high it is there, the way in, one metre long,
/// and how far the lane goes on inside and outside, in metres.
struct WayIn {
    at: Plan,
    height_m: f64,
    inward: Plan,
}

/// A lane with its number in the tile, and its line with the height at each corner.
type Lane<'a> = (usize, &'a Road, Vec<(Plan, f64)>);

/// Whether the car park of an outline has arms.
fn has_arms(laid: &Laid<'_>) -> bool {
    if laid.area.kind == PavedKind::Garage {
        return true;
    }
    let is_large = ow_math::polygon::signed_area_m2(&laid.corners).abs() >= LEAST_M2;
    is_large
        && laid.area.outline.first().is_some_and(|corner| {
            let whole = |degrees: f64| (degrees * 1e6).round() as i64 as u64;
            let at = whole(corner.point.latitude_deg).rotate_left(32);
            SeededRng::new(at ^ whole(corner.point.longitude_deg) ^ SALT).chance(SHARE)
        })
}

/// Where a lane comes into a car park.
fn ways_in(laid: &Laid<'_>, line: &[(Plan, f64)]) -> Vec<WayIn> {
    let long_m = |line: &[(Plan, f64)]| -> f64 {
        let pairs = line.iter().zip(line.iter().skip(1));
        pairs
            .map(|(a, b)| hypot(b.0.0 - a.0.0, b.0.1 - a.0.1))
            .sum()
    };
    let mut found = Vec::new();
    for (index, pair) in line.windows(2).enumerate() {
        let [(from, from_m), (to, to_m)] = *pair else {
            continue;
        };
        let (starts_in, ends_in) = (laid.outline.holds(from), laid.outline.holds(to));
        if starts_in == ends_in {
            continue;
        }
        let between = |share: f64| {
            (
                from.0 + (to.0 - from.0) * share,
                from.1 + (to.1 - from.1) * share,
            )
        };
        // Halving the stretch finds the edge to within a hand.
        let (mut low, mut high) = (0.0, 1.0);
        for _ in 0..12 {
            let middle = (low + high) * 0.5;
            if laid.outline.holds(between(middle)) == starts_in {
                low = middle;
            } else {
                high = middle;
            }
        }
        let piece_m = hypot(to.0 - from.0, to.1 - from.1);
        let before_m = long_m(line.get(..=index).unwrap_or_default()) + piece_m * low;
        let after_m = long_m(line.get(index + 1..).unwrap_or_default()) + piece_m * (1.0 - low);
        if before_m.min(after_m) < GOES_ON_M || piece_m < 1e-6 {
            continue;
        }
        let way = if ends_in { 1.0 } else { -1.0 };
        found.push(WayIn {
            at: between(low),
            height_m: from_m + (to_m - from_m) * low,
            inward: (
                (to.0 - from.0) / piece_m * way,
                (to.1 - from.1) / piece_m * way,
            ),
        });
    }
    found
}

/// The lanes of a tile that may lead into a car park.
fn lanes(tile: &BuiltTile) -> impl Iterator<Item = (usize, &Road)> {
    let wide = WIDE_M.0..WIDE_M.1;
    tile.roads
        .iter()
        .enumerate()
        .filter(|(_, road)| road.kind == RoadKind::Service && road.bridges.is_empty())
        .filter(move |(_, road)| wide.contains(&f64::from(road.width_m)))
}

fn plan_of(frame: &LocalFrame, at: &RoadPoint) -> (Plan, f64) {
    (plan_of_point(frame, at.point), f64::from(at.height_m))
}

/// Where a point is in the axes of a car park.
fn plan_of_point(frame: &LocalFrame, at: GeoPoint) -> Plan {
    let place = Geodetic::from_degrees(at.latitude_deg, at.longitude_deg, 0.0);
    let place = frame.to_local(place.to_ecef());
    (place.x, -place.z)
}

/// The arms across the ways into the car parks of a tile.
pub fn car_park_gates(tile: &BuiltTile) -> Vec<CarParkGate> {
    car_park_gates_in(tile, &StreetRoom::default())
}

/// The [`car_park_gates`] of a tile, with what is known of its streets.
pub fn car_park_gates_in(tile: &BuiltTile, room: &StreetRoom) -> Vec<CarParkGate> {
    let mut found: Vec<CarParkGate> = Vec::new();
    // Every area is told of in the same frame, so they are worked out once, and not at all
    // where nothing asks for them.
    let lines: OnceCell<Vec<Lane<'_>>> = OnceCell::new();
    each_area(tile, &mut |_, laid, frame| {
        if !laid.area.kind.has_bays() || !has_arms(laid) {
            return;
        }
        let is_garage = laid.area.kind == PavedKind::Garage;
        let lines = lines.get_or_init(|| {
            let planned = |road: &Road| road.points.iter().map(|at| plan_of(frame, at)).collect();
            lanes(tile)
                .map(|(number, road)| (number, road, planned(road)))
                .collect()
        });
        for (number, road, line) in lines {
            let number = *number;
            let wide_m = f64::from(road.width_m);
            for way in ways_in(laid, line) {
                let left = left_of(way.inward);
                let aside_m = wide_m * 0.5 + BESIDE_M;
                let place = |in_m: f64, left_m: f64| {
                    (
                        way.at.0 + way.inward.0 * in_m + left.0 * left_m,
                        way.at.1 + way.inward.1 * in_m + left.1 * left_m,
                    )
                };
                let post = place(INSIDE_M, -aside_m);
                let is_near = |other: &CarParkGate| {
                    let other = plan_of_point(frame, other.point);
                    hypot(other.0 - post.0, other.1 - post.1) < APART_M
                };
                if found.iter().any(is_near) {
                    continue;
                }
                let clear = room.clear(tile);
                let has_room = if is_garage {
                    clear.is_off_roads(post, Some(number), CLEAR_M.0)
                } else {
                    clear.with_room(post, Some(number), CLEAR_M.0, CLEAR_M.1)
                };
                if !has_room {
                    continue;
                }
                found.push(CarParkGate {
                    point: point_at(frame, post),
                    base_m: way.height_m as f32,
                    heading_rad: way.inward.0.atan2(way.inward.1),
                    arm_m: wide_m + BESIDE_M + OVER_M,
                });
            }
        }
    });
    found
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::car_park::tests::{metres, with_car_park};

    /// A garage with a lane that comes in from the south at 130 m east.
    fn with_lane(kind: PavedKind) -> BuiltTile {
        let mut tile = with_car_park(kind);
        let mut lane = tile.roads[0].clone();
        lane.kind = RoadKind::Service;
        lane.width_m = 4.0;
        lane.points.truncate(2);
        for (point, north_m) in lane.points.iter_mut().zip([5.0, 48.0]) {
            point.point =
                GeoPoint::new(-118.4986 + 130.0 / 92_300.0, 34.0086 + north_m / 110_900.0);
            point.height_m = 20.0;
        }
        tile.roads = vec![lane];
        tile
    }

    #[test]
    fn an_arm_stands_beside_the_lane_where_it_comes_in_whichever_way_it_was_drawn() {
        let mut tile = with_lane(PavedKind::Garage);
        for _ in 0..2 {
            let gates = car_park_gates(&tile);
            assert_eq!(gates.len(), 1, "{gates:?}");
            let gate = gates[0];
            let (east_m, north_m) = metres(gate.point);
            // On the right of whoever drives in, to the north.
            assert!((east_m - 132.35).abs() < 0.1, "{east_m}");
            assert!((north_m - 22.0).abs() < 0.2, "{north_m}");
            assert!(gate.heading_rad.abs() < 0.02 && gate.base_m == 20.0);
            assert!((gate.arm_m - 4.45).abs() < 1e-9);
            tile.roads[0].points.reverse();
        }
    }

    #[test]
    fn a_lane_that_only_touches_the_edge_has_none_and_nor_has_a_path() {
        let mut tile = with_lane(PavedKind::Garage);
        tile.roads[0].points[1].point.latitude_deg = 34.0086 + 22.0 / 110_900.0;
        assert_eq!(car_park_gates(&tile), []);
        let mut tile = with_lane(PavedKind::Garage);
        tile.roads[0].kind = RoadKind::Path;
        assert_eq!(car_park_gates(&tile), []);
    }

    #[test]
    fn some_open_car_parks_have_arms() {
        let mut tile = with_lane(PavedKind::CarPark);
        let with_arms = (0..60).filter(|_| {
            tile.areas[0].outline[0].point.latitude_deg += 1e-6;
            !car_park_gates(&tile).is_empty()
        });
        assert!((15..45).contains(&with_arms.count()));
    }
}
