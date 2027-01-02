//! Lanes for bicycles along the edges of the wider streets.
//!
//! The map does not say which streets have them. A street that collects traffic and is wide
//! enough for its cars and a bicycle beside them has one on each side: a white line, a painted
//! bicycle with an arrow now and then, and green where it comes to a junction.

use crate::tile::{Road, RoadKind};
use ow_math::hypot;
use std::f64::consts::TAU;

/// How wide such a lane is, in metres.
const LANE_M: f64 = 1.6;
/// The narrowest a street with two of them is, in metres.
const STREET_FROM_M: f64 = 10.0;
/// How far before the line where cars stop the lane is green, in metres.
pub(crate) const GREEN_M: f64 = 14.0;
/// The green, as sRGB.
pub(crate) const GREEN: [u8; 3] = [72, 138, 92];
/// How far after the start of a street the first painted bicycle is, how far from each to the
/// next, and how much of the end of the street has none, in metres.
const BICYCLES_M: (f64, f64, f64) = (20.0, 65.0, 22.0);

/// The middle of each wheel of a painted bicycle from the middle of the lane, how big it is to
/// the middle of its rim, and how thick what is painted is, in metres.
const WHEEL_OUT_M: f64 = 0.33;
const WHEEL_M: f64 = 0.21;
const THICK_M: f64 = 0.055;
/// How many sides a wheel has.
const WHEEL_SIDES: usize = 12;
/// How much longer than wide what is on the road is painted, as it is seen from low down.
const LONGER: f64 = 1.7;
/// The frame, the fork, the saddle and the handlebar, each from one end to the other: to the
/// right and ahead of the middle between the wheels, in metres before it is made longer.
const FRAME_M: [[(f64, f64); 2]; 9] = [
    [(-WHEEL_OUT_M, 0.0), (-0.05, 0.02)],
    [(-0.05, 0.02), (0.22, 0.32)],
    [(-0.14, 0.32), (0.22, 0.32)],
    [(-0.05, 0.02), (-0.16, 0.42)],
    [(-WHEEL_OUT_M, 0.0), (-0.14, 0.32)],
    [(WHEEL_OUT_M, 0.0), (0.2, 0.46)],
    [(-0.25, 0.43), (-0.07, 0.43)],
    [(0.2, 0.46), (0.33, 0.46)],
    [(0.33, 0.46), (0.35, 0.38)],
];
/// The shaft of the arrow ahead of it and half its head's width: from and to how far ahead, in
/// metres.
const ARROW_M: (f64, f64, f64) = (1.35, 2.2, 0.26);

/// How wide the lane for bicycles on each side of a road is, in metres, or none.
pub(crate) fn bike_lane_m(road: &Road) -> Option<f64> {
    (road.kind == RoadKind::Minor
        && !road.goes_one_way()
        && f64::from(road.width_m) >= STREET_FROM_M)
        .then_some(LANE_M)
}

/// Where along a road so many metres long the painted bicycles of one side are, in metres from
/// where its cars come from.
pub(crate) fn bicycles_at(length_m: f64) -> impl Iterator<Item = f64> {
    let (first_m, every_m, last_m) = BICYCLES_M;
    let places = ((length_m - last_m - first_m) / every_m).floor();
    let places = if places >= 0.0 { places as u32 + 1 } else { 0 };
    (0..places).map(move |place| first_m + f64::from(place) * every_m)
}

/// The faces of a painted bicycle with its arrow: the corners of each, in turn, as metres to
/// the right and ahead of whoever rides there.
pub(crate) fn bicycle() -> Vec<[(f64, f64); 4]> {
    let mut faces = Vec::new();
    for side in [-1.0, 1.0] {
        let rim = |corner: usize, out_m: f64| {
            let (sin, cos) = (corner as f64 / WHEEL_SIDES as f64 * TAU).sin_cos();
            (
                side * WHEEL_OUT_M + cos * out_m,
                (WHEEL_M + sin * out_m) * LONGER,
            )
        };
        let (inner_m, outer_m) = (WHEEL_M - THICK_M * 0.5, WHEEL_M + THICK_M * 0.5);
        for corner in 0..WHEEL_SIDES {
            faces.push([
                rim(corner, inner_m),
                rim(corner, outer_m),
                rim(corner + 1, outer_m),
                rim(corner + 1, inner_m),
            ]);
        }
    }
    for [from, to] in FRAME_M {
        let up = |end: (f64, f64)| (end.0, end.1 + WHEEL_M);
        faces.extend(bar(up(from), up(to)));
    }
    let (from_m, to_m, half_m) = ARROW_M;
    let neck_m = to_m - half_m * LONGER;
    let half = THICK_M;
    faces.push([
        (-half, from_m),
        (half, from_m),
        (half, neck_m),
        (-half, neck_m),
    ]);
    faces.push([
        (-half_m, neck_m),
        (half_m, neck_m),
        (0.0, to_m),
        (0.0, to_m),
    ]);
    faces
}

/// A painted bar from one place to another, made longer as all of it is. None if it has no
/// length.
fn bar(from: (f64, f64), to: (f64, f64)) -> Option<[(f64, f64); 4]> {
    let along = (to.0 - from.0, to.1 - from.1);
    let long_m = hypot(along.0, along.1);
    if long_m <= 0.0 {
        return None;
    }
    let half = THICK_M * 0.5 / long_m;
    let aside = (along.1 * half, -along.0 * half);
    let corner = |at: (f64, f64), way: f64| (at.0 + aside.0 * way, (at.1 + aside.1 * way) * LONGER);
    Some([
        corner(from, -1.0),
        corner(from, 1.0),
        corner(to, 1.0),
        corner(to, -1.0),
    ])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_painted_bicycle_fits_its_lane_and_faces_up() {
        for face in bicycle() {
            let mut twice_area = 0.0;
            for (a, b) in face.iter().zip(face.iter().cycle().skip(1)) {
                assert!(a.0.abs() < LANE_M * 0.5 - 0.15, "{a:?}");
                assert!((-0.1..2.3).contains(&a.1), "{a:?}");
                twice_area += a.0 * b.1 - b.0 * a.1;
            }
            assert!(twice_area > 0.0, "{face:?}");
        }
    }

    #[test]
    fn only_wide_streets_that_go_both_ways_have_them() {
        let mut road = Road {
            width_m: 10.5,
            kind: RoadKind::Minor,
            ..Road::default()
        };
        assert_eq!(bike_lane_m(&road), Some(LANE_M));
        road.width_m = 9.0;
        assert_eq!(bike_lane_m(&road), None);
        road.width_m = 10.5;
        road.one_way = true;
        assert_eq!(bike_lane_m(&road), None);
        assert_eq!(bicycles_at(30.0).count(), 0);
        assert_eq!(bicycles_at(110.0).collect::<Vec<_>>(), vec![20.0, 85.0]);
    }
}
