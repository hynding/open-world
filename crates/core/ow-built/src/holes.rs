//! Potholes: where the asphalt of a street has broken up and been washed out.
//!
//! The map has none of them. They are put where wheels run, more of them in alleys than on main
//! roads, and the same street always has the same ones, so that whoever draws a street and
//! whoever drives on it know of the same holes.

use crate::mesh::{BuiltMesh, ROAD_LIFT_M, linear, variation};
use crate::paint::{InTheWay, Laid, Plan, streets_of};
use crate::tile::{BuiltTile, GeoPoint, Road, RoadKind};
use crate::worn::seed_of;
use ow_geo::{Geodetic, LocalFrame};
use ow_math::{DVec3, SeededRng, hypot};
use std::f64::consts::TAU;

/// How far a wheel runs from the middle of its lane, in metres.
const WHEEL_OUT_M: (f64, f64) = (0.55, 0.95);
/// The least and the most half its length along the road, half its width and its depth are, in
/// metres.
const HALF_LONG_M: (f64, f64) = (0.28, 0.62);
const HALF_WIDE_M: (f64, f64) = (0.2, 0.42);
const DEPTH_M: (f64, f64) = (0.035, 0.085);
/// How far they keep from the edges of other roads and from the ends of their own, in metres.
const CLEAR_M: f64 = 4.0;
/// The share of the way from its middle to its rim up to which a hole is as deep as it gets.
const FLAT_WITHIN: f64 = 0.62;
/// How many corners its rim has, and how much they are in and out, as a share.
const CORNERS: usize = 14;
const RAGGED: f64 = 0.17;
/// How high over the road's surface its picture lies, in metres: over filled trenches, and
/// under paint.
const LIES_OVER_M: f64 = 0.014;
/// How high over that the water in it lies, in metres, and over how much of its rim it goes.
const WATER_OVER_M: f64 = 0.006;
const WATER_WITHIN: f64 = 0.94;
/// The colours from the crumbled asphalt round it inwards, as sRGB, each with how far out it is
/// as a share of the way to the rim.
const RINGS: [(f64, [u8; 3]); 4] = [
    (1.22, [112, 111, 109]),
    (1.0, [84, 82, 79]),
    (0.88, [38, 36, 34]),
    (0.6, [74, 68, 60]),
];
const FLOOR_COLOR: [u8; 3] = [98, 90, 79];

/// A hole in the surface of a street.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Pothole {
    /// Its middle.
    pub point: GeoPoint,
    /// The height of the road round it, in metres above the ellipsoid, before anything is laid
    /// on the ground for it, as that of a [`crate::RoadPoint`] is.
    pub height_m: f32,
    /// The road's number in its tile.
    pub road: usize,
    /// How far along the road's centre line it is, and how far to the left of it, in metres.
    pub along_m: f64,
    /// See [`Self::along_m`].
    pub left_m: f64,
    /// The compass direction the road runs in there, in radians.
    pub heading_rad: f64,
    /// Half its length along the road and half its width, in metres.
    pub half_m: (f64, f64),
    /// How deep it is, in metres.
    pub depth_m: f64,
    /// What it is made from.
    seed: u64,
}

impl Pothole {
    /// How deep the hole is at a place, in metres: `ahead_m` along the road from its middle and
    /// `aside_m` across it. 0 outside.
    pub fn depth_at_m(&self, ahead_m: f64, aside_m: f64) -> f64 {
        let out = hypot(
            ahead_m / self.half_m.0.max(0.01),
            aside_m / self.half_m.1.max(0.01),
        );
        self.depth_m * ((1.0 - out) / (1.0 - FLAT_WITHIN)).clamp(0.0, 1.0)
    }

    /// How far out its rim is in each of the directions it is drawn in, as a share.
    fn rim(&self) -> [f64; CORNERS] {
        let mut rng = SeededRng::new(self.seed);
        std::array::from_fn(|_| 1.0 + rng.range(-RAGGED, RAGGED))
    }
}

/// The least and the most from one hole to the next along a kind of road, in metres.
fn every_m(kind: RoadKind) -> Option<(f64, f64)> {
    match kind {
        RoadKind::Major => Some((500.0, 1_600.0)),
        RoadKind::Minor => Some((260.0, 1_000.0)),
        RoadKind::Residential => Some((180.0, 760.0)),
        RoadKind::Service => Some((90.0, 420.0)),
        RoadKind::Motorway | RoadKind::Path | RoadKind::Rail | RoadKind::Runway => None,
    }
}

/// The potholes of every street of a tile.
pub fn potholes(tile: &BuiltTile) -> Vec<Pothole> {
    let frame = LocalFrame::at(tile.id.bounds().center());
    let (way, roads, _) = streets_of(tile, &frame);
    potholes_of(tile, &frame, &roads, &way)
}

/// The same for whoever has the streets laid out already.
pub(crate) fn potholes_of(
    tile: &BuiltTile,
    frame: &LocalFrame,
    roads: &[Option<Laid>],
    way: &InTheWay,
) -> Vec<Pothole> {
    let mut found = Vec::new();
    for (number, (road, laid)) in tile.roads.iter().zip(roads).enumerate() {
        let (Some(laid), Some(first)) = (laid, road.points.first()) else {
            continue;
        };
        let Some(every_m) = every_m(road.kind).filter(|_| road.round.is_none()) else {
            continue;
        };
        let mut rng = SeededRng::new(seed_of(variation(first.point))).fork(7);
        let mut along_m = rng.range(0.0, every_m.1);
        while along_m < laid.length_m() {
            let seed = rng.next_u64();
            let hole = hole_at((number, road, laid), along_m, seed, frame);
            along_m += rng.range(every_m.0, every_m.1);
            let Some((hole, at)) = hole else { continue };
            let from_ends_m = hole.along_m.min(laid.length_m() - hole.along_m);
            let place = (at, f64::from(hole.height_m));
            if from_ends_m > CLEAR_M
                && !is_on_bridge(road, laid, hole.along_m)
                && way.clear(place, number, CLEAR_M)
            {
                found.push(hole);
            }
        }
    }
    found
}

/// Whether a road is on a bridge at a place along it.
pub(crate) fn is_on_bridge(road: &Road, laid: &Laid, along_m: f64) -> bool {
    road.bridges.iter().any(|(first, last)| {
        let [from_m, to_m] = [first, last].map(|point| laid.along_m(usize::from(*point)));
        from_m.unwrap_or(0.0) <= along_m && along_m <= to_m.unwrap_or(f64::MAX)
    })
}

/// The hole that is made from a number at a place along a road, where a wheel runs.
fn hole_at(
    (number, road, laid): (usize, &Road, &Laid),
    along_m: f64,
    seed: u64,
    frame: &LocalFrame,
) -> Option<(Pothole, Plan)> {
    let mut rng = SeededRng::new(seed);
    let half_m = f64::from(road.width_m) * 0.5;
    let lanes = road.lanes_each_way().max(1);
    let lane = (rng.index(lanes) as f64 + 0.5) / lanes as f64;
    let is_left = rng.next_f64() < 0.5;
    let wheel_m = rng.range(WHEEL_OUT_M.0, WHEEL_OUT_M.1);
    let wheel_m = if rng.next_f64() < 0.5 {
        wheel_m
    } else {
        -wheel_m
    };
    // A narrow road has cars in its middle whichever way they go.
    let lane_m = if road.goes_one_way() {
        half_m * (lane * 2.0 - 1.0)
    } else if half_m * 2.0 < 5.0 {
        0.0
    } else if is_left {
        half_m * lane
    } else {
        -half_m * lane
    };
    let left_m = lane_m + wheel_m;
    let size = (
        rng.range(HALF_LONG_M.0, HALF_LONG_M.1),
        rng.range(HALF_WIDE_M.0, HALF_WIDE_M.1),
    );
    let depth_m = rng.range(DEPTH_M.0, DEPTH_M.1);
    if left_m.abs() + size.1 > half_m - 0.1 {
        return None;
    }
    let here = laid.at(along_m)?;
    let (at, height_m) = here.beside(left_m);
    let foot = Geodetic::from_ecef(frame.to_world(DVec3::new(at.0, 0.0, -at.1)));
    // Left of a road that runs north is west.
    let heading_rad = here.left.1.atan2(-here.left.0);
    Some((
        Pothole {
            point: GeoPoint::new(
                foot.longitude_rad.to_degrees(),
                foot.latitude_rad.to_degrees(),
            ),
            height_m: height_m as f32,
            road: number,
            along_m,
            left_m,
            heading_rad,
            half_m: size,
            depth_m,
            seed,
        },
        at,
    ))
}

/// Draws the holes of a tile on its streets: crumbled at the rim, dark where it breaks off, and
/// the gravel under the asphalt within.
pub(crate) fn add_holes(
    mesh: &mut BuiltMesh,
    world: &dyn Fn(Plan, f64) -> DVec3,
    up: DVec3,
    roads: &[Option<Laid>],
    holes: &[Pothole],
) {
    for hole in holes {
        let Some(Some(laid)) = roads.get(hole.road) else {
            continue;
        };
        let rim = hole.rim();
        let mut put = |turn: f64, out: f64, color: [u8; 3]| {
            let (sin, cos) = (turn * TAU).sin_cos();
            let on = laid.at(hole.along_m + cos * out * hole.half_m.0)?;
            let (at, height_m) = on.beside(hole.left_m + sin * out * hole.half_m.1);
            let over_m = ROAD_LIFT_M + LIES_OVER_M;
            mesh.vertex(world(at, height_m + over_m), up, linear(color, 1.0))
        };
        let rings = RINGS.map(|(out, color)| {
            let mut corner = 0.0;
            rim.map(|ragged| {
                corner += 1.0;
                put(corner / CORNERS as f64, out * ragged, color)
            })
        });
        let middle = put(0.0, 0.0, FLOOR_COLOR);
        for pair in rings.windows(2) {
            let [outer, inner] = pair else { continue };
            for (corner, next) in around() {
                let [a, b, c, d] = [&outer[corner], &outer[next], &inner[next], &inner[corner]];
                mesh.join([*a, *b, *c]);
                mesh.join([*a, *c, *d]);
            }
        }
        if let Some(last) = rings.last() {
            for (corner, next) in around() {
                mesh.join([last[corner], last[next], middle]);
            }
        }
    }
}

/// Each corner of a rim with the one after it.
fn around() -> impl Iterator<Item = (usize, usize)> {
    (0..CORNERS).map(|corner| (corner, (corner + 1) % CORNERS))
}

/// Adds the water that stands in holes within `within_m` metres of a place once `much` of the
/// most rain has fallen, 0 to 1, to the water in the gutters (see [`crate::runoff_mesh`]), whose
/// mesh is around the same place.
pub fn add_puddles(
    mesh: &mut BuiltMesh,
    holes: &[Pothole],
    around_m: Geodetic,
    within_m: f64,
    much: f64,
) {
    let much = much.clamp(0.0, 1.0);
    let level = Geodetic::new(around_m.latitude_rad, around_m.longitude_rad, 0.0);
    let up = level.up();
    let eye = level.to_ecef();
    if much <= 0.0 {
        return;
    }
    for hole in holes {
        let [longitude, latitude] = [hole.point.longitude_deg, hole.point.latitude_deg];
        let over_m = f64::from(hole.height_m) + ROAD_LIFT_M + LIES_OVER_M + WATER_OVER_M;
        let place = Geodetic::from_degrees(latitude, longitude, over_m);
        let away_m = Geodetic::new(place.latitude_rad, place.longitude_rad, 0.0)
            .to_ecef()
            .distance(eye);
        if away_m > within_m {
            continue;
        }
        let frame = LocalFrame::at(place);
        let (sin, cos) = hole.heading_rad.sin_cos();
        let shown = (((within_m - away_m) / 6.0).min(1.0) * (0.5 + 0.5 * much)) as f32;
        let mut put = |ahead_m: f64, left_m: f64, shown: f32| {
            let (east, north) = (sin * ahead_m - cos * left_m, cos * ahead_m + sin * left_m);
            let at = frame.to_world(DVec3::new(east, 0.0, -north));
            let corner = mesh.vertex(at, up, [1.0, 1.0, 1.0, shown])?;
            mesh.uvs.push([ahead_m as f32, left_m as f32]);
            Some(corner)
        };
        let reach = WATER_WITHIN * (0.7 + 0.3 * much);
        let middle = put(0.0, 0.0, shown);
        let mut corner = 0.0;
        let rim = hole.rim().map(|ragged| {
            corner += 1.0;
            let (sin, cos) = (corner / CORNERS as f64 * TAU).sin_cos();
            let out = ragged * reach;
            put(cos * out * hole.half_m.0, sin * out * hole.half_m.1, shown)
        });
        for (corner, next) in self::around() {
            mesh.join([middle, rim[corner], rim[next]]);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lights::tests::street;

    /// A street three kilometres long.
    fn long_street() -> BuiltTile {
        let mut tile = street();
        let points = &mut tile.roads[0].points;
        let first = points[0].point.longitude_deg;
        points[2].point.longitude_deg = first + 3_000.0 / 92_300.0;
        tile
    }

    #[test]
    fn a_street_has_the_same_holes_every_time_and_a_motorway_none() {
        let mut tile = long_street();
        let holes = potholes(&tile);
        assert!((2..20).contains(&holes.len()), "{}", holes.len());
        assert_eq!(holes, potholes(&tile));
        let half_m = f64::from(tile.roads[0].width_m) * 0.5;
        for hole in &holes {
            assert!(hole.left_m.abs() < half_m);
            assert_eq!(hole.depth_at_m(0.0, 0.0), hole.depth_m);
            assert_eq!(hole.depth_at_m(hole.half_m.0 * 1.01, 0.0), 0.0);
            assert_eq!(hole.depth_at_m(0.0, -hole.half_m.1 * 1.01), 0.0);
        }
        tile.roads[0].kind = RoadKind::Motorway;
        assert!(potholes(&tile).is_empty());
    }

    #[test]
    fn a_hole_is_where_it_says_beside_the_line_of_its_road() {
        let tile = long_street();
        let hole = potholes(&tile)[0];
        let first = tile.roads[0].points[0].point;
        let last = tile.roads[0].points.last().unwrap().point;
        let place = |at: GeoPoint| Geodetic::from_degrees(at.latitude_deg, at.longitude_deg, 0.0);
        let frame = LocalFrame::at(place(first));
        let to = frame.to_local(place(last).to_ecef());
        let runs_rad = to.x.atan2(-to.z);
        assert!(ow_math::wrap_angle(hole.heading_rad - runs_rad).abs() < 0.01);
        let at = frame.to_local(place(hole.point).to_ecef());
        let ahead_m = at.x * runs_rad.sin() - at.z * runs_rad.cos();
        let left_m = -at.x * runs_rad.cos() - at.z * runs_rad.sin();
        assert!((ahead_m - hole.along_m).abs() < 1.5, "{ahead_m}");
        assert!(
            (left_m - hole.left_m).abs() < 0.2,
            "{left_m} {}",
            hole.left_m
        );
    }

    #[test]
    fn water_stands_in_the_holes_near_by_once_it_has_rained() {
        let tile = long_street();
        let holes = potholes(&tile);
        let point = holes[0].point;
        let here = Geodetic::from_degrees(point.latitude_deg, point.longitude_deg, 0.0);
        let mut mesh = BuiltMesh::around(here.to_ecef());
        add_puddles(&mut mesh, &holes, here, 30.0, 0.0);
        assert!(mesh.is_empty());
        add_puddles(&mut mesh, &holes, here, 30.0, 1.0);
        assert!(mesh.triangle_count() >= CORNERS);
        assert_eq!(mesh.uvs.len(), mesh.positions.len());
    }
}
