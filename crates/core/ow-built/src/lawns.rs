//! Lawns in the parks with room for some people to meet on.

use crate::car_park::{dot, each_area, point_at};
use crate::grounds::{places_on, seed_of};
use crate::paint::{Footing, Plan};
use crate::tile::{BuiltTile, GeoPoint, PavedKind, RoadKind};
use ow_geo::{Geodetic, LocalFrame};
use ow_math::{DVec3, SeededRng, hypot};

/// How much room a meeting has round its middle, in metres.
pub const MEETS_IN_M: f64 = 6.0;
/// How far from the trunk of a tree and from anything else that stands there its edge stays, in
/// metres.
const CLEAR_M: f64 = 1.0;
/// The most lawns of a tile that people meet on.
const MOST: usize = 3;

/// A lawn that people meet on.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Lawn {
    /// The middle of where they meet.
    pub point: GeoPoint,
    /// How high the ground is there by the outline of the lawn, in metres above the ellipsoid.
    pub ground_m: f64,
    /// The compass direction they face, in radians.
    pub heading_rad: f64,
}

/// A line between two places, and how far to each side of it something reaches, in metres.
type Line = (Plan, Plan, f64);

/// How far a place is from a line between two others, in metres.
fn off_line(at: (f64, f64), a: (f64, f64), b: (f64, f64)) -> f64 {
    let way = (b.0 - a.0, b.1 - a.1);
    let long = dot(way, way).max(1e-9);
    let share = (dot((at.0 - a.0, at.1 - a.1), way) / long).clamp(0.0, 1.0);
    hypot(at.0 - a.0 - way.0 * share, at.1 - a.1 - way.1 * share)
}

/// The lawns of a tile with room for a meeting between its trees, paths and houses, at most one
/// in each park or field.
pub fn lawns(tile: &BuiltTile) -> Vec<Lawn> {
    let is_lawn = |kind: PavedKind| matches!(kind, PavedKind::Mown | PavedKind::Field);
    let mut found = Vec::new();
    if !tile.areas.iter().any(|area| is_lawn(area.kind)) {
        return found;
    }
    let frame = LocalFrame::at(tile.id.bounds().center());
    let local = |point: GeoPoint| {
        let at = Geodetic::from_degrees(point.latitude_deg, point.longitude_deg, 0.0);
        let at: DVec3 = frame.to_local(at.to_ecef());
        (at.x, -at.z)
    };
    // What stands there, each with the room it takes.
    let trees = tile.trees.iter().map(|tree| (local(tree.point), 0.5));
    let things = (tile.standing.iter()).map(|thing| (local(thing.point), 1.0));
    let stands: Vec<((f64, f64), f64)> = trees.chain(things).collect();
    let mut lines: Vec<Line> = Vec::new();
    for road in tile.roads.iter().filter(|road| road.kind != RoadKind::Rail) {
        for ends in road.points.windows(2) {
            let half_m = f64::from(road.width_m) * 0.5;
            lines.push((local(ends[0].point), local(ends[1].point), half_m));
        }
    }
    for wall in &tile.barriers {
        for ends in wall.points.windows(2) {
            lines.push((local(ends[0].point), local(ends[1].point), 0.0));
        }
    }
    let footing = |corners: &mut dyn Iterator<Item = GeoPoint>| {
        let corners: Vec<(f64, f64)> = corners.map(local).collect();
        let next = corners.iter().cycle().skip(1);
        let sides = corners.iter().zip(next).map(|(a, b)| (*a, *b, 0.0));
        (sides.collect::<Vec<_>>(), Footing::new(corners.clone()))
    };
    // Something else may lie on the grass, such as a court or a playground.
    let mut taken = Vec::new();
    for building in &tile.buildings {
        let (sides, inside) = footing(&mut building.footprint.iter().copied());
        lines.extend(sides);
        taken.push(inside);
    }
    for area in tile.areas.iter().filter(|area| !is_lawn(area.kind)) {
        let (sides, inside) = footing(&mut area.outline.iter().map(|corner| corner.point));
        lines.extend(sides);
        taken.push(inside);
    }
    let bounds = tile.id.bounds();
    each_area(tile, &mut |_, laid, frame| {
        if !is_lawn(laid.area.kind) || found.len() >= MOST {
            return;
        }
        let mut rng = SeededRng::new(seed_of(laid)).fork(7);
        let mut places = places_on(laid, MEETS_IN_M, &mut rng);
        // Another one each time, so that not all meet in the corners of their parks.
        let first = rng.index(places.len().max(1)).min(places.len());
        places.rotate_left(first);
        let is_free = |at: &(f64, f64)| {
            let point = point_at(frame, *at);
            let here = Geodetic::from_degrees(point.latitude_deg, point.longitude_deg, 0.0);
            let room_m = MEETS_IN_M + CLEAR_M;
            bounds.contains(here.latitude_rad, here.longitude_rad)
                && stands
                    .iter()
                    .all(|(other, wide_m)| hypot(at.0 - other.0, at.1 - other.1) > room_m + wide_m)
                && lines
                    .iter()
                    .all(|(a, b, half_m)| off_line(*at, *a, *b) > room_m + half_m)
                && !taken.iter().any(|inside| inside.holds(*at))
        };
        let Some(at) = places.into_iter().find(is_free) else {
            return;
        };
        let (height_m, rise) = laid.plane();
        found.push(Lawn {
            point: point_at(frame, at),
            ground_m: height_m + dot(rise, at),
            heading_rad: laid.along.0.atan2(laid.along.1),
        });
    });
    found
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lights::tests::street;
    use crate::species::TreeSpecies;
    use crate::tile::{PavedArea, RoadPoint, Tree};

    fn park(kind: PavedKind, half_m: f64) -> BuiltTile {
        let mut tile = street();
        let middle = tile.id.bounds().center();
        let corner = |east: f64, north: f64| RoadPoint {
            point: GeoPoint::new(
                middle.longitude_rad.to_degrees() + east * half_m / 92_300.0,
                middle.latitude_rad.to_degrees() + north * half_m / 110_900.0,
            ),
            height_m: 20.0,
        };
        tile.roads.clear();
        tile.areas.push(PavedArea {
            kind,
            outline: vec![
                corner(-1.0, -1.0),
                corner(1.0, -1.0),
                corner(1.0, 1.0),
                corner(-1.0, 1.0),
            ],
        });
        tile
    }

    #[test]
    fn people_meet_on_a_lawn_with_room_and_not_under_its_trees() {
        let open = lawns(&park(PavedKind::Mown, 30.0));
        assert_eq!(open.len(), 1);
        assert!((open[0].ground_m - 20.0).abs() < 0.5);
        assert!(lawns(&park(PavedKind::CarPark, 30.0)).is_empty());
        let mut wooded = park(PavedKind::Mown, 30.0);
        for east in -8..=8 {
            for north in -8..=8 {
                let middle = open[0].point;
                wooded.trees.push(Tree {
                    point: GeoPoint::new(
                        middle.longitude_deg + f64::from(east) * 9.0 / 92_300.0,
                        middle.latitude_deg + f64::from(north) * 9.0 / 110_900.0,
                    ),
                    base_m: 20.0,
                    height_m: 8.0,
                    crown_radius_m: 3.0,
                    species: TreeSpecies::default(),
                });
            }
        }
        assert!(lawns(&wooded).is_empty());
    }
}
