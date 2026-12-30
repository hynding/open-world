//! Rain water that runs along the kerbs.
//!
//! What falls on a street runs to its gutters, down along them, and into the next drain. The
//! further from the last drain, the more of it there is and the wider it runs.

use crate::mesh::{BuiltMesh, ROAD_LIFT_M, variation};
use crate::nearby::Nearby;
use crate::paint::{Laid, Plan, pavement};
use crate::tile::{GeoPoint, Road};
use crate::worn::{GUTTER_DROP_M, drains_along, is_town_street};
use ow_geo::{Geodetic, LocalFrame};
use ow_math::{DVec3, hypot};

/// How far apart along a street the places are that the water is drawn through, in metres.
const STEP_M: f64 = 1.0;
/// How far from the kerb the water reaches where it begins, and how much further where most of
/// it runs, in metres.
const REACHES_M: (f64, f64) = (0.12, 0.65);
/// How far a gutter runs from its highest place, or the last drain, until it carries the
/// most, in metres.
const FILLS_IN_M: f64 = 90.0;
/// How much its edge goes in and out, as a share, over how many metres.
const WAVERS: f64 = 0.22;
const WAVERS_OVER_M: (f64, f64) = (3.7, 1.3);
/// How high over the bottom of the gutter it lies, in metres.
const DEEP_M: f64 = 0.012;
/// How much of what is under it the water hides where it is deepest, 0 to 1.
const HIDES: f64 = 0.62;
/// How far into the mouth of another street it goes on, in metres.
const INTO_STREETS_M: f64 = 0.4;
/// Over how many metres it thins out toward where it stops and toward how far it is drawn.
const THINS_M: f64 = 6.0;
/// The colour of water over concrete, linear.
const WATER: [f32; 3] = [0.09, 0.095, 0.1];

/// A place in a gutter: where the kerb is, which way the street is from there, and how high
/// the bottom is, in metres.
struct Place {
    kerb: Plan,
    inward: Plan,
    height_m: f64,
    /// How far down the gutter it is from the highest place or the last drain, in metres.
    from_top_m: f64,
    along_m: f64,
    /// How much there is of it for being near an end, 0 to 1.
    shown: f64,
}

/// The water in the gutters of `roads` within `within_m` metres of a place, or as much as
/// there is with rain that brings `much` of the most, 0 to 1. Its texture coordinates are
/// metres down the gutter and metres from the kerb, and the alpha of its colours how much it
/// hides of what is under it.
pub fn runoff_mesh<'a>(
    roads: impl IntoIterator<Item = &'a Road>,
    around: Geodetic,
    within_m: f64,
    much: f64,
) -> BuiltMesh {
    let level = Geodetic::new(around.latitude_rad, around.longitude_rad, 0.0);
    let frame = LocalFrame::at(level);
    let up = level.up();
    let mut mesh = BuiltMesh::around(level.to_ecef());
    let much = much.clamp(0.0, 1.0);
    if much <= 0.0 {
        return mesh;
    }
    let plan = |point: GeoPoint| -> Plan {
        let at = Geodetic::from_degrees(point.latitude_deg, point.longitude_deg, 0.0);
        let at = frame.to_local(at.to_ecef());
        (at.x, -at.z)
    };
    let world = |at: Plan, height_m: f64| {
        let foot = Geodetic::from_ecef(frame.to_world(DVec3::new(at.0, 0.0, -at.1)));
        Geodetic { height_m, ..foot }.to_ecef()
    };
    let nearby = Nearby::new(around, within_m);
    let near: Vec<(&Road, Vec<Plan>)> = roads
        .into_iter()
        .filter(|road| nearby.may_meet(road.points.iter().map(|at| &at.point)))
        .map(|road| (road, road.points.iter().map(|at| plan(at.point)).collect()))
        .collect();
    for (own, (road, line)) in near.iter().enumerate() {
        let (true, Some((_, begins_m))) = (is_town_street(road.kind), pavement(road.kind)) else {
            continue;
        };
        let laid = Laid::new(road, line);
        let kerb_m = f64::from(road.width_m) * 0.5 + begins_m;
        let lies_m = ROAD_LIFT_M + DEEP_M - if begins_m > 0.0 { GUTTER_DROP_M } else { 0.0 };
        let is_clear = |at: Plan| {
            near.iter()
                .enumerate()
                .all(|(index, (other, line))| index == own || is_beside(other, line, at))
        };
        let first = road.points.first().map_or(0.0, |at| variation(at.point));
        for side in [1.0, -1.0] {
            let mut stretch: Vec<Place> = Vec::new();
            for (top_m, foot_m) in runs(&laid, first) {
                let steps = ((foot_m - top_m).abs() / STEP_M).ceil().max(1.0) as u32;
                for step in 0..=steps {
                    let along_m = top_m + (foot_m - top_m) * f64::from(step) / f64::from(steps);
                    let Some(point) = laid.at(along_m) else {
                        continue;
                    };
                    let left = (point.left.0 * side, point.left.1 * side);
                    let kerb = (point.at.0 + left.0 * kerb_m, point.at.1 + left.1 * kerb_m);
                    let off_m = hypot(kerb.0, kerb.1);
                    if off_m > within_m || !is_clear(kerb) {
                        flow(&mut mesh, &world, up, &mut stretch, much);
                        continue;
                    }
                    stretch.push(Place {
                        kerb,
                        inward: (-left.0, -left.1),
                        height_m: point.height_m + lies_m + point.lean * side * kerb_m,
                        from_top_m: (along_m - top_m).abs(),
                        along_m,
                        shown: ((within_m - off_m) / THINS_M).clamp(0.0, 1.0),
                    });
                }
                flow(&mut mesh, &world, up, &mut stretch, much);
            }
        }
    }
    mesh
}

/// Whether a place is beside a road and not on it, nor on the strip to park on along it.
fn is_beside(road: &Road, line: &[Plan], at: Plan) -> bool {
    let parking_m = pavement(road.kind).map_or(0.0, |(_, begins_m)| begins_m);
    let clear_m = f64::from(road.width_m) * 0.5 + parking_m - INTO_STREETS_M;
    line.windows(2).all(|pair| {
        let [a, b] = pair else { return true };
        let (east, north) = (b.0 - a.0, b.1 - a.1);
        let length_2 = east * east + north * north;
        let share = if length_2 > 0.0 {
            (((at.0 - a.0) * east + (at.1 - a.1) * north) / length_2).clamp(0.0, 1.0)
        } else {
            0.0
        };
        hypot(a.0 + share * east - at.0, a.1 + share * north - at.1) >= clear_m
    })
}

/// The stretches of a road between its ends and its drains, in metres along it: where the
/// water of each begins and where it goes.
fn runs(laid: &Laid, first: f32) -> Vec<(f64, f64)> {
    let length_m = laid.length_m();
    let mut ends = vec![0.0];
    ends.extend(drains_along(first, length_m));
    ends.push(length_m);
    let height_m = |along_m: f64| laid.at(along_m).map_or(0.0, |point| point.height_m);
    ends.windows(2)
        .filter_map(|pair| {
            let [a, b] = pair else { return None };
            Some(if height_m(*a) >= height_m(*b) {
                (*a, *b)
            } else {
                (*b, *a)
            })
        })
        .collect()
}

/// Draws the water of a stretch of gutter, whose places are given from the highest on.
fn flow(
    mesh: &mut BuiltMesh,
    world: &dyn Fn(Plan, f64) -> DVec3,
    up: DVec3,
    stretch: &mut Vec<Place>,
    much: f64,
) {
    let count = stretch.len();
    let mut before: Option<[Option<u32>; 3]> = None;
    for (index, place) in stretch.iter().enumerate() {
        let carries = (place.from_top_m / FILLS_IN_M).min(1.0).sqrt();
        let (slow, quick) = (
            (place.along_m / WAVERS_OVER_M.0).sin(),
            (place.along_m / WAVERS_OVER_M.1 + 1.0).sin(),
        );
        let wide_m = (REACHES_M.0 + (REACHES_M.1 - REACHES_M.0) * carries * much)
            * (1.0 + WAVERS * (0.6 * slow + 0.4 * quick));
        let from_end_m = (count - 1 - index).min(index) as f64 * STEP_M;
        let shown = place.shown * (from_end_m / THINS_M * 4.0).min(1.0);
        let hides = (HIDES * (0.4 + 0.6 * much) * shown) as f32;
        let corners = [(0.0, hides), (0.55, hides), (1.0, 0.0)].map(|(out, hides)| {
            let out_m = wide_m * out;
            let at = (
                place.kerb.0 + place.inward.0 * out_m,
                place.kerb.1 + place.inward.1 * out_m,
            );
            let [red, green, blue] = WATER;
            let corner = mesh.vertex(world(at, place.height_m), up, [red, green, blue, hides])?;
            mesh.uvs.push([place.from_top_m as f32, out_m as f32]);
            Some(corner)
        });
        if let Some(last) = before {
            for edge in 0..2 {
                mesh.join([last[edge], corners[edge], corners[edge + 1]]);
                mesh.join([last[edge], corners[edge + 1], last[edge + 1]]);
            }
        }
        before = Some(corners);
    }
    stretch.clear();
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lights::tests::street;
    use crate::{RoadKind, RoadPoint};

    fn middle() -> Geodetic {
        Geodetic::from_degrees(34.0086, -118.4986 + 150.0 / 92_300.0, 13.0)
    }

    #[test]
    fn water_runs_down_both_gutters_and_gets_wider_until_the_next_drain() {
        let tile = street();
        let mesh = runoff_mesh(&tile.roads, middle(), 90.0, 1.0);
        assert_eq!(mesh.positions.len(), mesh.uvs.len());
        assert_eq!(mesh.positions.len(), mesh.colors.len());
        assert!(mesh.positions.len() > 600, "{}", mesh.positions.len());
        // The street climbs to the east, so down the gutter is to the west.
        let frame = LocalFrame::at(middle());
        let at = |index: usize| {
            let place = DVec3::new(
                f64::from(mesh.positions[index][0]),
                f64::from(mesh.positions[index][1]),
                f64::from(mesh.positions[index][2]),
            );
            frame.to_local(mesh.center + place)
        };
        for triangle in mesh.indices.chunks(3) {
            let [a, b] = [triangle[0] as usize, triangle[1] as usize];
            let (from, to) = (at(a), at(b));
            assert!(to.x < from.x && mesh.uvs[b][0] > mesh.uvs[a][0]);
            // Along the kerbs past the parked cars, 6.6 m from the middle.
            assert!((from.z.abs() - 6.3).abs() < 0.5, "{from:?}");
        }
        let widest = |near: std::ops::Range<f32>| {
            let there = mesh.uvs.iter().filter(|uv| near.contains(&uv[0]));
            there.map(|uv| uv[1]).fold(0.0, f32::max)
        };
        assert!(widest(50.0..60.0) > 1.5 * widest(0.0..10.0));
    }

    #[test]
    fn it_stops_at_the_mouth_of_another_street_and_a_little_rain_brings_little() {
        let mut tile = street();
        let whole = runoff_mesh(&tile.roads, middle(), 90.0, 1.0);
        let at = |north_m: f64| RoadPoint {
            point: GeoPoint::new(-118.4986 + 150.0 / 92_300.0, 34.0086 + north_m / 110_900.0),
            height_m: 13.5,
        };
        tile.roads.push(Road {
            points: vec![at(0.0), at(120.0)],
            width_m: 9.0,
            kind: RoadKind::Service,
            ..Road::default()
        });
        let broken = runoff_mesh(&tile.roads, middle(), 90.0, 1.0);
        assert!(broken.indices.len() < whole.indices.len());
        let less = runoff_mesh(&street().roads, middle(), 90.0, 0.3);
        let hides = |mesh: &BuiltMesh| mesh.colors.iter().map(|color| color[3]).sum::<f32>();
        assert!(hides(&less) < hides(&whole));
        assert!(
            runoff_mesh(&street().roads, middle(), 90.0, 0.0)
                .indices
                .is_empty()
        );
    }
}
