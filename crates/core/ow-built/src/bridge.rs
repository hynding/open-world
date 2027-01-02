//! Bridges: the deck under a road that is off the ground, the parapets
//! along its sides, and the columns it stands on.
//!
//! The map says which stretch of a road is on a bridge and how high it is.
//! The rest is put as a plain concrete bridge would have it.

use crate::mesh::{BuiltMesh, ROAD_LIFT_M, linear};
use crate::paint::{InTheWay, Laid, LaidPoint, PAINT_FROM_LEVEL, Plan, pavement};
use crate::tile::{BuiltTile, GeoPoint, Road, RoadKind};
use ow_geo::{Geodetic, LocalFrame};
use ow_math::{DVec3, length_2d};

/// How far a deck goes on beyond the pavement on each side, in metres.
const LEDGE_M: f64 = 0.35;
/// How much deck there is beside a lane that has no pavement, and beside a
/// motorway or a railway, in metres.
const SHOULDER_M: (f64, f64) = (1.6, 1.0);
/// How thick the deck of a road is, in metres.
pub(crate) const DECK_M: f64 = 0.9;
/// How thick the deck of a footbridge is, in metres.
pub(crate) const FOOT_DECK_M: f64 = 0.4;
/// How far below the road's surface the deck is drawn, in metres, so that
/// everything that lies along the road covers it.
const UNDER_SURFACE_M: f64 = 0.06;
/// How high a parapet stands above the road, in metres.
const PARAPET_M: f64 = 1.0;
/// How thick a parapet is, in metres.
const PARAPET_THICK_M: f64 = 0.25;
/// How much room a parapet leaves beside a road that joins on the bridge,
/// in metres.
const PARAPET_CLEAR_M: f64 = 0.4;
/// How much room the parapet of a footbridge leaves beside a road, in
/// metres: a path on a road's own bridge has none between the two.
const FOOT_PARAPET_CLEAR_M: f64 = 4.0;
/// How much room the parapet of a railway leaves beside another track, in
/// metres: none stands between tracks that lie side by side.
const RAIL_PARAPET_CLEAR_M: f64 = 3.0;
/// How far apart along the road a parapet is asked about, in metres.
const STEP_M: f64 = 2.0;
/// How far apart columns stand, in metres.
const COLUMNS_M: f64 = 24.0;
/// How far from an end of the bridge the nearest column is, in metres.
const COLUMN_FROM_END_M: f64 = 9.0;
/// How far a column goes down from the deck, in metres. The ground hides
/// what is below it.
const COLUMN_DOWN_M: f64 = 25.0;
/// How far along the road a column is, in metres.
pub(crate) const COLUMN_ALONG_M: f64 = 1.2;
/// The share of the deck's width a column takes.
const COLUMN_SHARE: f64 = 0.35;
/// How much room a column leaves beside a road underneath, in metres.
const COLUMN_CLEAR_M: f64 = 1.0;
/// How far beyond each end of a bridge its road goes on over a slab, in metres. The ground falls
/// away from an end to whatever the bridge is over, and its heights are up to 12 m apart, so that
/// before the end it lies lower than the road that is drawn there.
const APPROACH_M: f64 = 15.0;
/// How much farther it goes down into the ground, and how far down that is, in metres: where the
/// ground still lies lower than the road, it is a ramp and no step.
const TAIL_M: f64 = 7.0;
const TAIL_DOWN_M: f64 = 1.4;
/// How far from the line of its road the widest deck goes, in metres.
const WIDEST_HALF_M: f64 = 20.0;
/// How far apart in height two roads that meet at the end of a bridge may be, in metres.
const MEETS_M: f32 = 0.5;
/// How near each other two points of the map are one, in degrees.
const SAME_DEG: f64 = 1e-6;
/// Concrete, as sRGB.
const DECK_COLOR: [u8; 3] = [164, 160, 152];
/// The concrete of a parapet, as sRGB.
const PARAPET_COLOR: [u8; 3] = [186, 182, 172];

/// How far from its line the deck of a road goes on each side, in metres.
pub fn deck_half_width_m(road: &Road) -> f64 {
    let beside_m = match (pavement(road.kind), road.kind) {
        (Some((wide_m, begins_m)), _) => wide_m + begins_m,
        // People walk along a lane with no pavement too.
        (None, RoadKind::Service) => SHOULDER_M.0,
        (None, RoadKind::Motorway | RoadKind::Rail) => SHOULDER_M.1,
        (None, _) => 0.0,
    };
    f64::from(road.width_m) * 0.5 + beside_m + LEDGE_M
}

/// The part of a road between two places along it, with the points on the
/// way.
pub(crate) fn between(laid: &Laid, from_m: f64, to_m: f64) -> Vec<LaidPoint> {
    let on_the_way = laid
        .points
        .iter()
        .filter(|point| point.along_m > from_m + 0.01 && point.along_m < to_m - 0.01)
        .copied();
    laid.at(from_m)
        .into_iter()
        .chain(on_the_way)
        .chain(laid.at(to_m))
        .collect()
}

/// A place `out_m` metres to the left of a point of a road.
pub(crate) fn beside(point: &LaidPoint, out_m: f64) -> Plan {
    (
        point.at.0 + point.left.0 * out_m,
        point.at.1 + point.left.1 * out_m,
    )
}

/// A bar along a road with four flat sides and closed ends: `right_m` and
/// `left_m` are how far left of the road's line its sides are, `low_m` and
/// `high_m` how far above the road.
pub(crate) struct Bar {
    pub(crate) right_m: f64,
    pub(crate) left_m: f64,
    pub(crate) low_m: f64,
    pub(crate) high_m: f64,
}

pub(crate) fn add_bar(
    mesh: &mut BuiltMesh,
    world: &dyn Fn(Plan, f64) -> DVec3,
    along: &[LaidPoint],
    bar: &Bar,
    color: [f32; 4],
) {
    let corners = |point: &LaidPoint| {
        let corner = |out_m: f64, up_m: f64| world(beside(point, out_m), point.height_m + up_m);
        [
            corner(bar.right_m, bar.low_m),
            corner(bar.right_m, bar.high_m),
            corner(bar.left_m, bar.high_m),
            corner(bar.left_m, bar.low_m),
        ]
    };
    let mut before: Option<[DVec3; 4]> = None;
    for point in along {
        let here = corners(point);
        let [a, b, c, d] = here;
        match before {
            None => mesh.quad([a, b, c, d], color),
            Some([e, f, g, h]) => {
                mesh.quad([e, a, b, f], color);
                mesh.quad([f, b, c, g], color);
                mesh.quad([g, c, d, h], color);
                mesh.quad([h, d, a, e], color);
            }
        }
        before = Some(here);
    }
    if let Some([a, b, c, d]) = before {
        mesh.quad([d, c, b, a], color);
    }
}

/// A point of a road and how high the road is there, in metres.
type Lies = (GeoPoint, f32);

fn lies(road: &Road, index: usize) -> Option<Lies> {
    let point = road.points.get(index)?;
    Some((point.point, point.height_m))
}

/// Both ends of every bridge of some roads.
fn bridge_ends(roads: &[Road]) -> impl Iterator<Item = Lies> {
    roads.iter().flat_map(|road| {
        let ends = road
            .bridges
            .iter()
            .flat_map(|(first, last)| [*first, *last]);
        ends.filter_map(|index| lies(road, usize::from(index)))
    })
}

/// Where the slabs of a road begin that lead onto bridges, its own or one that ends where the
/// road does: the place of the point each begins at, and whether it runs on along the road from
/// there or back. `ends` are the ends of bridges that are near.
fn approaches(road: &Road, ends: &[Lies]) -> Vec<(usize, bool)> {
    let last = road.points.len().saturating_sub(1);
    let is_over = |from: usize| {
        let mut bridges = road.bridges.iter();
        bridges.any(|(first, last)| (usize::from(*first)..usize::from(*last)).contains(&from))
    };
    let mut found: Vec<(usize, bool)> = Vec::new();
    for (first, last) in &road.bridges {
        found.extend([(usize::from(*first), false), (usize::from(*last), true)]);
    }
    let meets = |index: usize| {
        lies(road, index).is_some_and(|(at, height_m)| {
            ends.iter().any(|(end, end_m)| {
                (end.longitude_deg - at.longitude_deg).abs() < SAME_DEG
                    && (end.latitude_deg - at.latitude_deg).abs() < SAME_DEG
                    && (end_m - height_m).abs() < MEETS_M
            })
        })
    };
    for (index, runs_on) in [(0, true), (last, false)] {
        if !found.contains(&(index, runs_on)) && meets(index) {
            found.push((index, runs_on));
        }
    }
    found.retain(|(index, runs_on)| match runs_on {
        true => *index < last && !is_over(*index),
        false => index.checked_sub(1).is_some_and(|before| !is_over(before)),
    });
    found
}

/// Adds the bridges of a tile: decks, parapets and columns. The top of a
/// deck is `lift_m` metres above the road's own height.
fn add_bridges(mesh: &mut BuiltMesh, tile: &BuiltTile, lift_m: f64) {
    if tile.roads.iter().all(|road| road.bridges.is_empty()) {
        return;
    }
    let frame = LocalFrame::at(tile.id.bounds().center());
    let local = |point: GeoPoint| {
        let at = frame.to_local(
            Geodetic::from_degrees(point.latitude_deg, point.longitude_deg, 0.0).to_ecef(),
        );
        (at.x, -at.z)
    };
    let world = |at: Plan, height_m: f64| {
        let foot = Geodetic::from_ecef(frame.to_world(DVec3::new(at.0, 0.0, -at.1)));
        Geodetic { height_m, ..foot }.to_ecef()
    };
    let lines: Vec<Vec<Plan>> = tile
        .roads
        .iter()
        .map(|road| road.points.iter().map(|point| local(point.point)).collect())
        .collect();
    let way = InTheWay::new(tile, &lines, &local);
    let deck_color = linear(DECK_COLOR, 1.0);
    let parapet_color = linear(PARAPET_COLOR, 1.0);
    let ends: Vec<Lies> = bridge_ends(&tile.roads).collect();
    for (own, (road, line)) in tile.roads.iter().zip(&lines).enumerate() {
        let slabs = approaches(road, &ends);
        if road.bridges.is_empty() && slabs.is_empty() {
            continue;
        }
        let laid = Laid::new(road, line);
        let half_m = deck_half_width_m(road);
        let on_foot = road.kind == RoadKind::Path;
        let thick_m = if on_foot { FOOT_DECK_M } else { DECK_M };
        let deck = Bar {
            right_m: -half_m,
            left_m: half_m,
            low_m: lift_m - thick_m,
            high_m: lift_m,
        };
        for (index, runs_on) in slabs {
            let Some(at_m) = laid.along_m(index) else {
                continue;
            };
            let (from_m, to_m) = if runs_on {
                (at_m, (at_m + APPROACH_M).min(laid.length_m()))
            } else {
                ((at_m - APPROACH_M).max(0.0), at_m)
            };
            if to_m - from_m > 0.1 {
                let along = between(&laid, from_m, to_m);
                add_bar(mesh, &world, &along, &deck, deck_color);
            }
            let tail = if runs_on {
                (to_m, (to_m + TAIL_M).min(laid.length_m()))
            } else {
                ((from_m - TAIL_M).max(0.0), from_m)
            };
            if tail.1 - tail.0 > 0.1 {
                let mut along = between(&laid, tail.0, tail.1);
                for point in &mut along {
                    let gone_m = if runs_on {
                        point.along_m - to_m
                    } else {
                        from_m - point.along_m
                    };
                    point.height_m -= gone_m / TAIL_M * TAIL_DOWN_M;
                }
                add_bar(mesh, &world, &along, &deck, deck_color);
            }
        }
        for (first, last) in &road.bridges {
            let (Some(from_m), Some(to_m)) = (
                laid.along_m(usize::from(*first)),
                laid.along_m(usize::from(*last)),
            ) else {
                continue;
            };
            if to_m - from_m < 0.1 {
                continue;
            }
            let along = between(&laid, from_m, to_m);
            add_bar(mesh, &world, &along, &deck, deck_color);
            if tile.id.level < PAINT_FROM_LEVEL {
                continue;
            }

            let clear_m = match road.kind {
                RoadKind::Path => FOOT_PARAPET_CLEAR_M,
                RoadKind::Rail => RAIL_PARAPET_CLEAR_M,
                _ => PARAPET_CLEAR_M,
            };
            for (right_m, left_m) in [
                (half_m - PARAPET_THICK_M, half_m),
                (-half_m, PARAPET_THICK_M - half_m),
            ] {
                let parapet = Bar {
                    right_m,
                    left_m,
                    low_m: lift_m,
                    high_m: lift_m + PARAPET_M,
                };
                let clear = |along_m: f64| {
                    laid.at(along_m).is_some_and(|point| {
                        let at = beside(&point, (right_m + left_m) * 0.5);
                        way.clear((at, point.height_m), own, clear_m)
                    })
                };
                for (from_m, to_m) in stretches(from_m, to_m, &clear) {
                    let along = between(&laid, from_m, to_m);
                    add_bar(mesh, &world, &along, &parapet, parapet_color);
                }
            }

            let wide_m = half_m * COLUMN_SHARE;
            for middle_m in columns_along(road, own, &laid, &way, (from_m, to_m)) {
                let half_along_m = COLUMN_ALONG_M * 0.5;
                let along = between(&laid, middle_m - half_along_m, middle_m + half_along_m);
                let bar = Bar {
                    right_m: -wide_m,
                    left_m: wide_m,
                    low_m: lift_m - thick_m - COLUMN_DOWN_M,
                    high_m: lift_m - thick_m,
                };
                add_bar(mesh, &world, &along, &bar, deck_color);
            }
        }
    }
}

/// How far along a road, in metres, the columns are that one of its bridges stands on, which
/// begins and ends at two places along it.
pub(crate) fn columns_along(
    road: &Road,
    own: usize,
    laid: &Laid,
    way: &InTheWay,
    (from_m, to_m): (f64, f64),
) -> Vec<f64> {
    if let Some(columns) = &road.columns {
        // A part of it is down, and they are where they were.
        let half_m = COLUMN_ALONG_M * 0.5;
        let columns = columns.iter().map(|at_m| f64::from(*at_m));
        return columns
            .filter(|at_m| (from_m - half_m..=to_m + half_m).contains(at_m))
            .collect();
    }
    // A whole number of spans between the ends.
    let room_m = to_m - from_m - COLUMN_FROM_END_M * 2.0;
    if road.kind == RoadKind::Path || room_m < 0.0 {
        return Vec::new();
    }
    let wide_m = deck_half_width_m(road) * COLUMN_SHARE;
    let count = (room_m / COLUMNS_M).floor() as u32 + 1;
    (1..=count)
        .map(|number| from_m + (to_m - from_m) * f64::from(number) / f64::from(count + 1))
        .filter(|middle_m| {
            laid.at(*middle_m).is_some_and(|point| {
                [-wide_m, 0.0, wide_m]
                    .iter()
                    .all(|out_m| way.clear_below(beside(&point, *out_m), own, COLUMN_CLEAR_M))
            })
        })
        .collect()
}

/// The parts of the way from one place to another, in metres, all along
/// which something holds.
fn stretches(from_m: f64, to_m: f64, holds: &dyn Fn(f64) -> bool) -> Vec<(f64, f64)> {
    let steps = ((to_m - from_m) / STEP_M).ceil().max(1.0);
    let mut found: Vec<(f64, f64)> = Vec::new();
    let mut before: Option<f64> = None;
    let mut step = 0.0;
    while step <= steps {
        let at_m = from_m + (to_m - from_m) * step / steps;
        step += 1.0;
        if !holds(at_m) {
            before = None;
            continue;
        }
        if let Some(before_m) = before {
            match found.last_mut() {
                Some(last) if last.1 == before_m => last.1 = at_m,
                _ => found.push((before_m, at_m)),
            }
        }
        before = Some(at_m);
    }
    found
}

/// Adds the bridges of a tile as they are drawn, under the surface that
/// [`streets_mesh`](crate::streets_mesh) lays on them.
pub(crate) fn add_drawn_bridges(mesh: &mut BuiltMesh, tile: &BuiltTile) {
    add_bridges(mesh, tile, ROAD_LIFT_M - UNDER_SURFACE_M);
}

/// The bridges of a tile as something solid: the top of each deck is at
/// the height the tile gives the road, as the ground is under other roads.
pub fn bridges_mesh(tile: &BuiltTile) -> BuiltMesh {
    let mut mesh = BuiltMesh::new(tile);
    add_bridges(&mut mesh, tile, 0.0);
    mesh
}

/// The height of the highest bridge deck over a place, in metres, that is
/// no higher than `below_m`, or of the slab that leads onto one. `None` when neither is there.
pub fn deck_height_m(tile: &BuiltTile, at: GeoPoint, below_m: f64) -> Option<f64> {
    let metres = |point: GeoPoint| {
        let north = (point.latitude_deg - at.latitude_deg).to_radians() * EARTH_RADIUS_M;
        let east = (point.longitude_deg - at.longitude_deg).to_radians()
            * EARTH_RADIUS_M
            * at.latitude_deg.to_radians().cos();
        (east, north)
    };
    let mut highest: Option<f64> = None;
    // Takes a straight piece of deck, and says how long it is. Of a slab, it is so many metres
    // from the end of the bridge that the piece begins.
    let mut take = |half_m: f64, a: Lies, b: Lies, slab_m: Option<f64>| {
        let (from, to) = (metres(a.0), metres(b.0));
        let along = (to.0 - from.0, to.1 - from.1);
        let length_m = length_2d(along.0, along.1);
        if length_m < 1e-3 {
            return 0.0;
        }
        let share = -(from.0 * along.0 + from.1 * along.1) / (length_m * length_m);
        let gone_m = slab_m.map_or(0.0, |slab_m| slab_m + share * length_m);
        if gone_m > APPROACH_M + TAIL_M {
            // Beyond the far end of a slab.
            return length_m;
        }
        let share = share.clamp(0.0, 1.0);
        let away_m = length_2d(from.0 + along.0 * share, from.1 + along.1 * share);
        let down_m = ((gone_m - APPROACH_M) / TAIL_M).max(0.0) * TAIL_DOWN_M;
        let height_m = f64::from(a.1) + f64::from(b.1 - a.1) * share - down_m;
        if away_m <= half_m
            && height_m <= below_m
            && highest.is_none_or(|other_m| height_m > other_m)
        {
            highest = Some(height_m);
        }
        length_m
    };
    for road in tile.roads.iter().filter(|road| !road.bridges.is_empty()) {
        let half_m = deck_half_width_m(road);
        for (first, last) in &road.bridges {
            let points = road.points.get(usize::from(*first)..=usize::from(*last));
            for pair in points.unwrap_or_default().windows(2) {
                let [a, b] = pair else { continue };
                let (a, b) = ((a.point, a.height_m), (b.point, b.height_m));
                let _ = take(half_m, a, b, None);
            }
        }
    }
    // Hardly any place is near the end of a bridge.
    let near: Vec<Lies> = bridge_ends(&tile.roads)
        .filter(|(end, _)| {
            let (east, north) = metres(*end);
            length_2d(east, north) < APPROACH_M + TAIL_M + WIDEST_HALF_M
        })
        .collect();
    if near.is_empty() {
        return highest;
    }
    for road in &tile.roads {
        for (index, runs_on) in approaches(road, &near) {
            let half_m = deck_half_width_m(road);
            let (mut here, mut gone_m) = (index, 0.0);
            while gone_m < APPROACH_M + TAIL_M {
                let next = if runs_on {
                    Some(here + 1)
                } else {
                    here.checked_sub(1)
                };
                let Some((to, next)) = next.and_then(|next| Some((lies(road, next)?, next))) else {
                    break;
                };
                let Some(from) = lies(road, here) else { break };
                gone_m += take(half_m, from, to, Some(gone_m));
                here = next;
            }
        }
    }
    highest
}

/// The earth's mean radius in metres, to measure a few metres by.
const EARTH_RADIUS_M: f64 = 6_371_009.0;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::RoadPoint;
    use crate::lights::tests::street;

    /// A street 10 m up over another one that crosses it, and the point
    /// where they do.
    fn crossing() -> (BuiltTile, GeoPoint) {
        let mut tile = street();
        let middle = tile.id.bounds().center();
        let at = GeoPoint::new(
            middle.longitude_rad.to_degrees(),
            middle.latitude_rad.to_degrees(),
        );
        let point = |east: f64, north: f64, height_m: f32| RoadPoint {
            point: GeoPoint::new(
                at.longitude_deg + east * 1e-5,
                at.latitude_deg + north * 1e-5,
            ),
            height_m,
        };
        tile.buildings.clear();
        tile.roads = vec![
            Road {
                points: vec![
                    point(-60.0, 0.0, 30.0),
                    point(-40.0, 0.0, 30.0),
                    point(40.0, 0.0, 30.0),
                    point(60.0, 0.0, 30.0),
                ],
                width_m: 8.0,
                kind: RoadKind::Minor,
                bridges: vec![(1, 2)],
                ..Road::default()
            },
            Road {
                points: vec![point(0.0, -60.0, 20.0), point(0.0, 60.0, 20.0)],
                width_m: 14.0,
                kind: RoadKind::Motorway,
                ..Road::default()
            },
        ];
        (tile, at)
    }

    fn heights(mesh: &BuiltMesh) -> Vec<f64> {
        mesh.positions
            .iter()
            .map(|[x, y, z]| {
                let at = mesh.center + DVec3::new(f64::from(*x), f64::from(*y), f64::from(*z));
                Geodetic::from_ecef(at).height_m
            })
            .collect()
    }

    #[test]
    fn a_bridge_is_a_closed_solid_that_faces_outwards() {
        let (tile, _) = crossing();
        let mesh = bridges_mesh(&tile);
        assert!(!mesh.is_empty());
        // Six times the volume by the divergence theorem, which is above
        // nothing only when the faces look out.
        let corner = |index: u32| {
            let [x, y, z] = mesh.positions[index as usize];
            DVec3::new(f64::from(x), f64::from(y), f64::from(z))
        };
        let volume: f64 = mesh
            .indices
            .chunks(3)
            .map(|t| corner(t[0]).dot(corner(t[1]).cross(corner(t[2]))) / 6.0)
            .sum();
        // About 74 m by 13.1 m by 0.9 m of deck, with parapets and columns.
        assert!((1_000.0..2_200.0).contains(&volume), "{volume} m3");
        let highest = heights(&mesh).into_iter().fold(f64::MIN, f64::max);
        assert!((highest - 31.0).abs() < 0.05, "{highest}");
    }

    #[test]
    fn no_column_stands_on_the_road_underneath() {
        let (mut tile, _) = crossing();
        let columns = |tile: &BuiltTile| {
            let low = heights(&bridges_mesh(tile));
            // Four corners at the foot, each in three faces.
            low.iter().filter(|height_m| **height_m < 10.0).count() / 12
        };
        // Three equal spans put columns 12 m from the middle.
        let beside = columns(&tile);
        assert!(beside > 0);
        tile.roads[1].width_m = 40.0;
        assert_eq!(columns(&tile), 0);
    }

    #[test]
    fn the_deck_over_a_place_is_found_from_above_and_not_from_below() {
        let (tile, at) = crossing();
        let deck_m = deck_height_m(&tile, at, 31.0).unwrap();
        assert!((deck_m - 30.0).abs() < 0.01);
        assert_eq!(deck_height_m(&tile, at, 25.0), None);
        let aside = GeoPoint::new(at.longitude_deg, at.latitude_deg + 20e-5);
        assert_eq!(deck_height_m(&tile, aside, 31.0), None);
        // Before the bridge begins a slab leads onto it, and before that there is ground.
        let before = |away: f64| GeoPoint::new(at.longitude_deg - away, at.latitude_deg);
        assert_eq!(deck_height_m(&tile, before(50e-5), 31.0), Some(30.0));
        // The slab goes down into the ground at its far end.
        let tail_m = deck_height_m(&tile, before(58e-5), 31.0).unwrap();
        assert!((29.0..29.9).contains(&tail_m), "{tail_m}");
        assert_eq!(deck_height_m(&tile, before(68e-5), 31.0), None);
    }

    #[test]
    fn a_road_that_goes_on_from_a_bridge_begins_with_a_slab() {
        let (mut tile, at) = crossing();
        // The bridge ends where its road does, and another road goes on from there.
        let mut on = tile.roads[0].clone();
        tile.roads[0].points.truncate(3);
        on.points.drain(..2);
        on.bridges.clear();
        on.points[1].height_m = 29.0;
        tile.roads.push(on);
        let east = |away: f64| GeoPoint::new(at.longitude_deg + away, at.latitude_deg);
        let after_m = deck_height_m(&tile, east(50e-5), 31.0).unwrap();
        assert!((after_m - 29.5).abs() < 0.05, "{after_m}");
        let with = bridges_mesh(&tile).indices.len();
        // One that passes far under the end is not led onto it.
        for point in &mut tile.roads[2].points {
            point.height_m -= 6.0;
        }
        assert_eq!(deck_height_m(&tile, east(50e-5), 31.0), None);
        assert!(bridges_mesh(&tile).indices.len() < with);
    }

    #[test]
    fn no_parapet_stands_between_two_tracks() {
        let (mut tile, _) = crossing();
        tile.roads.truncate(1);
        tile.roads[0].kind = RoadKind::Rail;
        tile.roads[0].width_m = 3.0;
        let one = bridges_mesh(&tile).indices.len();
        let mut beside = tile.roads[0].clone();
        for point in &mut beside.points {
            // About 4.4 m to the north.
            point.point.latitude_deg += 4e-5;
        }
        tile.roads.push(beside);
        let two = bridges_mesh(&tile).indices.len();
        assert!(two < one * 2, "{two} for two tracks and {one} for one");
    }

    #[test]
    fn a_road_that_joins_on_the_bridge_leaves_a_gap_in_the_parapet() {
        let (mut tile, _) = crossing();
        let tops = |tile: &BuiltTile| {
            heights(&bridges_mesh(tile))
                .iter()
                .filter(|height_m| **height_m > 30.5)
                .count()
        };
        let whole = tops(&tile);
        tile.roads[1].points[0].height_m = 30.0;
        tile.roads[1].points[1].height_m = 30.0;
        assert!(tops(&tile) > whole, "each parapet is in two pieces");
    }
}
