//! Rounded corners where streets meet: the road goes on in the bend between the two, a kerb
//! goes round it, and the pavement behind joins those of the two streets.

use crate::mesh::{BuiltMesh, linear, road_color};
use crate::paint::{
    InTheWay, KERB_COLOR, KERB_M, Laid, PAVED_FROM_U, PAVEMENT_COLOR, Plan, pavement, rank,
};
use crate::tile::{BuiltTile, RoadKind};
use ow_math::{DVec3, length_2d};
use std::collections::BTreeMap;

/// Road points nearer than this are one, in metres.
const SAME_POINT_M: f64 = 0.3;
/// How far from the crossing the way a street runs is taken, in metres.
const HEADING_AT_M: f64 = 9.0;
/// The least and the greatest angle between two streets with a rounded corner between them, in
/// radians.
const ANGLES_RAD: (f64, f64) = (0.7, 2.6);
/// The radius of the edge of the road round a corner, in metres: of streets, and where one of
/// the two is a service road.
const RADIUS_M: f64 = 3.5;
const SERVICE_RADIUS_M: f64 = 2.0;
/// How much farther a street has to go on than its corner reaches, in metres.
const GOES_ON_M: f64 = 1.0;
/// How far past the ends of a corner the edges of the streets themselves are followed, in
/// metres, since a street may bend there.
const PAST_M: [f64; 3] = [1.5, 3.0, 4.5];
/// The most by which two streets that meet may differ in height, in metres.
const LEVEL_M: f64 = 0.6;
/// A place no farther than this from the edge of a street is on it, in metres.
const ON_ROAD_M: f64 = 0.05;
/// Paving that begins or ends no farther than this from a crossing belongs to it, in metres.
const DONE_WITHIN_M: f64 = 9.0;
/// One street goes on as another where the cosine of the angle between them is less.
const STRAIGHT_ON: f64 = -0.85;
/// How many straight pieces a corner is drawn as.
const PIECES: u32 = 8;
/// How far within the pavement something that stands at a corner is from its back, in metres.
const STANDS_M: f64 = 0.6;

/// How far under the surface of the roads that of a corner is, in metres, so that it is hidden
/// where they are.
const UNDER_ROADS_M: f64 = 0.008;

/// How far under the surface of the roads the paving is that joins a corner to the pavements
/// of its streets, in metres, so that it is hidden where they are.
const UNDER_PAVEMENTS_M: f64 = 0.03;

/// A street as it leaves a crossing.
struct Arm {
    road: usize,
    kind: RoadKind,
    /// How far along its road the crossing is, whether it leaves that toward the road's end,
    /// and how far it goes on, in metres.
    along_m: f64,
    forward: bool,
    long_m: f64,
    /// The way it runs, east and north.
    way: Plan,
    half_m: f64,
}

impl Arm {
    /// How far from its middle its kerb and the back of its pavement are, in metres.
    fn kerb_m(&self) -> (f64, f64) {
        let (wide_m, begins_m) = pavement(self.kind).unwrap_or((KERB_M, 0.0));
        (self.half_m + begins_m, self.half_m + begins_m + wide_m)
    }
}

/// A street at a corner.
#[derive(Clone, Copy)]
struct Street {
    /// Its number in the tile.
    road: usize,
    /// How far along it the crossing is, in metres, and 1 if it leaves toward its end or -1.
    along_m: f64,
    sign: f64,
    half_m: f64,
}

/// A rounded corner between two streets.
pub(crate) struct Corner {
    /// The crossing it is at.
    pub(crate) node: Plan,
    /// The two streets, the second on the first's left.
    streets: [Street; 2],
    color: [f32; 4],
    /// The outline of what is added to the road, from the crossing. What the two roads cover
    /// of it is under them.
    road: Vec<Plan>,
    /// The edge of the road round the corner, from the first street to the second.
    edge: Vec<Plan>,
    /// The kerb and the back of the pavement of each street a little farther on, where its own
    /// may not have begun, with how high the street is there in metres.
    beside: [Vec<[(Plan, f64); 2]>; 2],
    /// The middle that it goes round.
    middle: Plan,
    /// Where the backs of the two pavements meet.
    back: Plan,
}

impl Corner {
    /// Where something stands at the corner, on the pavement.
    pub(crate) fn stand(&self) -> Plan {
        let (east, north) = (self.node.0 - self.back.0, self.node.1 - self.back.1);
        let long_m = length_2d(east, north).max(1e-6);
        let share = STANDS_M / long_m;
        (self.back.0 + east * share, self.back.1 + north * share)
    }
}

/// Where a line `a_m` to the left of a way from a crossing meets one `b_m` to the right of
/// another.
fn meet(a: Plan, a_m: f64, b: Plan, b_m: f64) -> Plan {
    let turn = a.0 * b.1 - a.1 * b.0;
    // The place is `x` along the first way and `a_m` to its left.
    let x = (b_m + a_m * (a.0 * b.0 + a.1 * b.1)) / turn;
    (a.0 * x - a.1 * a_m, a.1 * x + a.0 * a_m)
}

/// The streets that leave each crossing, in the order they lie round it.
fn arms_of(tile: &BuiltTile, roads: &[Option<Laid>]) -> Vec<(Plan, Vec<Arm>)> {
    let mut nodes: BTreeMap<(i64, i64), (Plan, Vec<Arm>)> = BTreeMap::new();
    for (number, (road, laid)) in tile.roads.iter().zip(roads).enumerate() {
        let Some(laid) = laid else { continue };
        if rank(road.kind).is_none() || matches!(road.kind, RoadKind::Motorway | RoadKind::Runway) {
            continue;
        }
        let length_m = laid.length_m();
        for point in &laid.points {
            let key = |part: f64| (part / SAME_POINT_M).round() as i64;
            for forward in [true, false] {
                let long_m = if forward {
                    length_m - point.along_m
                } else {
                    point.along_m
                };
                let sign = if forward { 1.0 } else { -1.0 };
                let Some(on) = laid
                    .at(point.along_m + sign * long_m.min(HEADING_AT_M))
                    .filter(|_| long_m > 1.0)
                else {
                    continue;
                };
                let way = (on.at.0 - point.at.0, on.at.1 - point.at.1);
                let step_m = length_2d(way.0, way.1).max(1e-6);
                let entry = nodes.entry((key(point.at.0), key(point.at.1)));
                entry.or_insert_with(|| (point.at, Vec::new())).1.push(Arm {
                    road: number,
                    kind: road.kind,
                    along_m: point.along_m,
                    forward,
                    long_m,
                    way: (way.0 / step_m, way.1 / step_m),
                    half_m: f64::from(road.width_m) * 0.5,
                });
            }
        }
    }
    let mut found: Vec<_> = nodes
        .into_values()
        .filter(|(_, arms)| arms.len() > 2 || arms.iter().any(|arm| arm.road != arms[0].road))
        .collect();
    for (_, arms) in &mut found {
        arms.sort_by(|a, b| a.way.1.atan2(a.way.0).total_cmp(&b.way.1.atan2(b.way.0)));
    }
    found
}

/// The corner between a street and the next one round to its left.
fn corner(node: Plan, a: &Arm, b: &Arm, roads: &[Option<Laid>]) -> Option<Corner> {
    let angle =
        (a.way.0 * b.way.1 - a.way.1 * b.way.0).atan2(a.way.0 * b.way.0 + a.way.1 * b.way.1);
    if !(ANGLES_RAD.0..=ANGLES_RAD.1).contains(&angle) {
        return None;
    }
    // Two alleys meet as they are.
    if pavement(a.kind).is_none() && pavement(b.kind).is_none() {
        return None;
    }
    let has_service = [a, b].iter().any(|arm| arm.kind == RoadKind::Service);
    let radius_m = if has_service {
        SERVICE_RADIUS_M
    } else {
        RADIUS_M
    };
    let ((a_kerb_m, a_back_m), (b_kerb_m, b_back_m)) = (a.kerb_m(), b.kerb_m());
    let kerbs = meet(a.way, a_kerb_m, b.way, b_kerb_m);
    let reach_m = radius_m / (angle * 0.5).tan();
    let dot = |a: Plan, b: Plan| a.0 * b.0 + a.1 * b.1;
    let ends_m = [a, b].map(|arm| dot(kerbs, arm.way) + reach_m);
    if [a, b]
        .iter()
        .zip(ends_m)
        .any(|(arm, end_m)| end_m + GOES_ON_M > arm.long_m || end_m <= 0.0)
    {
        return None;
    }
    let along = |from: Plan, way: Plan, m: f64| (from.0 + way.0 * m, from.1 + way.1 * m);
    let a_left = (-a.way.1, a.way.0);
    let first = along(kerbs, a.way, reach_m);
    let middle = along(first, a_left, radius_m);
    let from = (first.0 - middle.0, first.1 - middle.1);
    // From the one street to the other the edge turns by what is left of half a turn.
    let turn = std::f64::consts::PI - angle;
    let edge: Vec<Plan> = (0..=PIECES)
        .map(|piece| {
            // The way round is to the right: the middle lies behind the corner.
            let (sin, cos) = (-turn * f64::from(piece) / f64::from(PIECES)).sin_cos();
            (
                middle.0 + from.0 * cos - from.1 * sin,
                middle.1 + from.0 * sin + from.1 * cos,
            )
        })
        .collect();
    let back = meet(a.way, a_back_m, b.way, b_back_m);
    let deep = |at: Plan| length_2d(at.0 - kerbs.0, at.1 - kerbs.1);
    let nearest_m = edge.iter().map(|at| deep(*at)).fold(f64::MAX, f64::min);
    if deep(back) < nearest_m + KERB_M * 2.0 {
        return None;
    }
    let here = |at: Plan| (node.0 + at.0, node.1 + at.1);
    let greater = if rank(b.kind) < rank(a.kind) { b } else { a };
    let street = |arm: &Arm| Street {
        road: arm.road,
        along_m: arm.along_m,
        sign: if arm.forward { 1.0 } else { -1.0 },
        half_m: arm.half_m,
    };
    // A place beside a street itself, which may bend, a little past the end of the corner.
    let beside = |arm: &Arm, end_m: f64, aside_m: f64| {
        let laid = roads.get(arm.road)?.as_ref()?;
        let sign = if arm.forward { 1.0 } else { -1.0 };
        let point = laid.at(arm.along_m + sign * end_m)?;
        Some(point.beside(aside_m * sign))
    };
    let mut road = vec![node];
    for past_m in PAST_M.iter().rev() {
        road.push(beside(a, ends_m[0] + past_m, a.half_m)?.0);
    }
    road.extend(edge.iter().map(|at| here(*at)));
    for past_m in PAST_M {
        road.push(beside(b, ends_m[1] + past_m, -b.half_m)?.0);
    }
    let on = |arm: &Arm, end_m: f64, side: f64| {
        let (kerb_m, back_m) = arm.kerb_m();
        let within = PAST_M
            .iter()
            .filter(|past_m| end_m + **past_m <= arm.long_m);
        let places = within.filter_map(|past_m| {
            let place = |aside_m: f64| beside(arm, end_m + past_m, side * aside_m);
            Some([place(kerb_m)?, place(back_m)?])
        });
        places.collect()
    };
    Some(Corner {
        beside: [on(a, ends_m[0], 1.0), on(b, ends_m[1], -1.0)],
        node,
        streets: [street(a), street(b)],
        color: linear(road_color(greater.kind), 1.0),
        road,
        edge: edge.into_iter().map(here).collect(),
        middle: here(middle),
        back: here(back),
    })
}

/// The corners of the streets of a tile.
#[derive(Default)]
pub(crate) struct Corners {
    /// The rounded ones, those left out that would be in a building.
    pub(crate) round: Vec<Corner>,
    /// Where the pavement of a street needs nothing more at a crossing: the street, how far
    /// along it in metres, and the side, 1 for its left and -1 for its right.
    done: Vec<(usize, f64, f64)>,
}

impl Corners {
    /// Whether the pavement on a side of a street needs no more paving from one place along
    /// it to another, in metres.
    pub(crate) fn has_paved(&self, road: usize, side: f64, (from_m, to_m): (f64, f64)) -> bool {
        self.done.iter().any(|(number, along_m, at_side)| {
            *number == road
                && side * at_side > 0.0
                && (from_m - DONE_WITHIN_M..=to_m + DONE_WITHIN_M).contains(along_m)
        })
    }
}

/// Finds the corners of the streets of a tile.
pub(crate) fn corners(tile: &BuiltTile, roads: &[Option<Laid>], way: &InTheWay) -> Corners {
    let mut found = Corners::default();
    for (node, arms) in arms_of(tile, roads) {
        let is_round = |arm: &Arm| {
            let road = tile.roads.get(arm.road);
            road.is_some_and(|road| road.round.is_some())
        };
        if arms.iter().any(is_round) {
            // A roundabout has its own pavement up to those of the streets.
            for arm in &arms {
                let end = |side: f64| (arm.road, arm.along_m, side);
                found.done.extend([1.0, -1.0].map(end));
            }
            continue;
        }
        for (index, a) in arms.iter().enumerate() {
            let goes_on = |b: &Arm| a.way.0 * b.way.0 + a.way.1 * b.way.1 < STRAIGHT_ON;
            if arms
                .iter()
                .skip(index + 1)
                .any(|b| a.road != b.road && goes_on(b))
                || arms
                    .iter()
                    .take(index)
                    .any(|b| a.road != b.road && goes_on(b))
            {
                let end = |side: f64| (a.road, a.along_m, side);
                found.done.extend([1.0, -1.0].map(end));
            }
        }
        let next = arms.iter().cycle().skip(1);
        for (a, b) in arms.iter().zip(next) {
            let height_m = |arm: &Arm| {
                let laid = roads.get(arm.road)?.as_ref()?;
                laid.at(arm.along_m).map(|point| point.height_m)
            };
            let is_level = height_m(a)
                .zip(height_m(b))
                .is_some_and(|(a_m, b_m)| (a_m - b_m).abs() < LEVEL_M);
            let made = corner(node, a, b, roads).filter(|_| is_level);
            let is_free = |corner: &Corner| {
                let mut places = corner.edge.iter().chain([&corner.back]);
                !places.any(|at| way.is_indoors(*at))
            };
            if let Some(corner) = made.filter(is_free) {
                let [first, second] = corner.streets;
                found.done.extend([
                    (first.road, first.along_m, first.sign),
                    (second.road, second.along_m, -second.sign),
                ]);
                found.round.push(corner);
            }
        }
    }
    found
}

/// Adds rounded corners, `lift_m` metres above the surface of the roads.
pub(crate) fn add_corners(
    mesh: &mut BuiltMesh,
    world: &dyn Fn(Plan, f64) -> DVec3,
    up: DVec3,
    (corners, roads): (&[Corner], &[Option<Laid>]),
    lift_m: f64,
) {
    for corner in corners {
        // As high as the street a place is on, or as the higher of the two beside it.
        let of_street = |at: Plan, street: Street| -> Option<(f64, f64)> {
            let laid = roads.get(street.road)?.as_ref()?;
            let on = laid.at(street.along_m + street.sign * HEADING_AT_M)?;
            let from = laid.at(street.along_m)?;
            let way = (on.at.0 - from.at.0, on.at.1 - from.at.1);
            let long_m = length_2d(way.0, way.1).max(1e-6);
            let off = (at.0 - from.at.0, at.1 - from.at.1);
            let on_m = ((off.0 * way.0 + off.1 * way.1) / long_m).max(0.0);
            let point = laid.at(street.along_m + street.sign * on_m)?;
            let aside = (at.0 - point.at.0, at.1 - point.at.1);
            let left_m = aside.0 * point.left.0 + aside.1 * point.left.1;
            let surface_m = point.height_m + point.lean * left_m;
            Some((surface_m, length_2d(aside.0, aside.1) - street.half_m))
        };
        let height_m = |at: Plan| {
            let [a, b] = corner
                .streets
                .map(|street| of_street(at, street).unwrap_or((f64::MIN, f64::MAX)));
            match (a.1 < ON_ROAD_M, b.1 < ON_ROAD_M) {
                (true, false) => a.0,
                (false, true) => b.0,
                _ => a.0.max(b.0),
            }
        };
        let mut put = |(at, height_m): (Plan, f64), color: [f32; 4], slab: bool| {
            let vertex = mesh.vertex(world(at, height_m + lift_m), up, color)?;
            if slab {
                mesh.uvs.resize(vertex as usize, [0.0; 2]);
                let from = f64::from(PAVED_FROM_U) + RADIUS_M * 4.0;
                let (east, north) = (at.0 - corner.back.0, at.1 - corner.back.1);
                // Slabs go on from those of the first street.
                mesh.uvs.push([(from + east) as f32, north.abs() as f32]);
            }
            Some(vertex)
        };
        let road: Vec<_> = corner
            .road
            .iter()
            .map(|at| put((*at, height_m(*at) - UNDER_ROADS_M), corner.color, false))
            .collect();
        let behind = |at: &Plan| {
            let (east, north) = (corner.middle.0 - at.0, corner.middle.1 - at.1);
            let share = KERB_M / length_2d(east, north).max(1e-6);
            (at.0 + east * share, at.1 + north * share)
        };
        let level = |at: Plan| (at, height_m(at));
        let kerb_color = linear(KERB_COLOR, 1.0);
        let kerb: Vec<_> = corner
            .edge
            .iter()
            .map(|at| [*at, behind(at)].map(|at| put(level(at), kerb_color, false)))
            .collect();
        let paving = linear(PAVEMENT_COLOR, 1.0);
        let back = put(level(corner.back), paving, true);
        let front: Vec<_> = corner
            .edge
            .iter()
            .map(|at| put(level(behind(at)), paving, true))
            .collect();
        let ends = [corner.edge.first(), corner.edge.last()];
        let mut row = |index: usize| -> Vec<_> {
            let (Some(places), Some(street)) =
                (corner.beside.get(index), corner.streets.get(index))
            else {
                return Vec::new();
            };
            let end = ends.get(index).copied().flatten();
            let start = end.and_then(|end| {
                let on_street = |at: Plan| Some((at, of_street(at, *street)?.0));
                Some([on_street(*end)?, on_street(corner.back)?])
            });
            start
                .iter()
                .chain(places)
                .map(|pair| {
                    pair.map(|(at, height_m)| put((at, height_m - UNDER_PAVEMENTS_M), paving, true))
                })
                .collect()
        };
        let rows = [row(0), row(1)];
        if let Some((hub, rim)) = road.split_first() {
            for pair in rim.windows(2) {
                mesh.join([*hub, pair[0], pair[1]]);
            }
        }
        for pair in kerb.windows(2) {
            if let [[a, c], [b, d]] = *pair {
                mesh.join([a, c, d]);
                mesh.join([a, d, b]);
            }
        }
        for pair in front.windows(2) {
            mesh.join([back, pair[1], pair[0]]);
        }
        for (row, left) in rows.iter().zip([true, false]) {
            for pair in row.windows(2) {
                if let [[a, b], [c, d]] = *pair {
                    let (a, b, c, d) = if left { (a, b, c, d) } else { (b, a, d, c) };
                    mesh.join([a, c, d]);
                    mesh.join([a, d, b]);
                }
            }
        }
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::lights::tests::street;
    use crate::paint::streets_of;
    use crate::tile::GeoPoint;
    use crate::{RoadPoint, streets_mesh};
    use ow_geo::LocalFrame;
    use ow_math::Vec3;

    /// A main street, east and west, that another leaves on its north `angle_rad` round to
    /// the left of east.
    pub(crate) fn crossing(angle_rad: f64) -> BuiltTile {
        let mut tile = street();
        let at = |east_m: f64, north_m: f64| RoadPoint {
            point: GeoPoint::new(-118.4986 + east_m / 92_300.0, 34.0086 + north_m / 110_900.0),
            height_m: 12.0,
        };
        let mut road = tile.roads[0].clone();
        road.kind = RoadKind::Major;
        road.width_m = 12.0;
        road.points = vec![at(-50.0, 0.0), at(0.0, 0.0), at(50.0, 0.0)];
        let mut other = road.clone();
        other.width_m = 9.0;
        other.kind = RoadKind::Minor;
        let (sin, cos) = angle_rad.sin_cos();
        other.points = vec![at(0.0, 0.0), at(50.0 * cos, 50.0 * sin)];
        tile.roads = vec![road, other];
        tile
    }

    fn corners_of(tile: &BuiltTile) -> Vec<Corner> {
        streets_of(tile, &LocalFrame::at(tile.id.bounds().center()))
            .2
            .round
    }

    #[test]
    fn a_street_that_ends_on_another_has_a_round_corner_on_each_side() {
        for angle_rad in [1.1, 1.571, 2.0] {
            let found = corners_of(&crossing(angle_rad));
            assert_eq!(found.len(), 2, "{angle_rad}");
            for corner in &found {
                let off = |at: Plan| (at.0 - corner.node.0, at.1 - corner.node.1);
                // The edge begins or ends at the edge of the main street, 6 m from its
                // middle, and the other end is 4.5 m from the middle of the other street.
                let aside = |at: Plan| {
                    let (east, north) = off(at);
                    (east * angle_rad.sin() - north * angle_rad.cos()).abs()
                };
                let (first, last) = (corner.edge[0], corner.edge[PIECES as usize]);
                let (on_main, on_other) = if off(first).1.abs() < off(last).1.abs() {
                    (first, last)
                } else {
                    (last, first)
                };
                assert!((off(on_main).1.abs() - 6.0).abs() < 0.05, "{on_main:?}");
                assert!((aside(on_other) - 4.5).abs() < 0.05, "{on_other:?}");
                // Who stands there is on the pavement of both.
                let stand = corner.stand();
                assert!(off(stand).1.abs() > 6.5 && aside(stand) > 5.0);
            }
        }
    }

    #[test]
    fn corners_face_up_and_a_street_that_goes_on_or_is_an_alley_has_none() {
        let tile = crossing(1.3);
        let mut mesh = BuiltMesh::new(&tile);
        let frame = LocalFrame::at(tile.id.bounds().center());
        let (_, roads, found) = streets_of(&tile, &frame);
        let world = |at: Plan, up_m: f64| frame.to_world(DVec3::new(at.0, up_m, -at.1));
        let up = tile.id.bounds().center().up();
        add_corners(&mut mesh, &world, up, (&found.round, &roads), 0.05);
        assert!(!mesh.indices.is_empty());
        for face in mesh.indices.chunks(3) {
            let [a, b, c] = [0, 1, 2].map(|i| Vec3::from_array(mesh.positions[face[i] as usize]));
            assert!((b - a).cross(c - a).dot(up.as_vec3()) > 0.0);
        }
        // One that goes on in nearly the same way, two alleys, and one that passes over.
        assert!(corners_of(&crossing(0.3)).len() < 2);
        let mut alleys = crossing(1.3);
        for road in &mut alleys.roads {
            road.kind = RoadKind::Service;
        }
        assert!(corners_of(&alleys).is_empty());
        let mut over = crossing(1.3);
        for point in &mut over.roads[1].points {
            point.height_m += 8.0;
        }
        assert!(corners_of(&over).is_empty());
        assert!(streets_mesh(&tile, &[]).indices.len() > streets_mesh(&over, &[]).indices.len());
    }
}
