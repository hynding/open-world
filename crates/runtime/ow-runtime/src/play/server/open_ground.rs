//! Finds room for something wide to stand: away from buildings, trees and
//! traffic, on ground that is nearly level and holds no pool.

use super::PlayServer;
use super::craft::Craft;
use super::town::inside;
use ow_built::{Building, GeoPoint, Nearby, RoadKind};
use ow_geo::{Geodetic, LocalFrame};
use ow_math::{DVec3, hypot};
use std::f64::consts::TAU;

/// How far round is looked, in metres, and in what steps.
const LOOKED_WITHIN_M: f64 = 160.0;
const LOOKED_EVERY_M: f64 = 8.0;
/// How many ways round are looked at each distance.
const WAYS: u32 = 16;
/// How far from the middle the ground has to be level, in metres, and the most
/// it may rise or fall on the way, in metres: a slope of 12 degrees.
const LEVEL_M: (f64, f64) = (3.0, 0.65);
/// The most the ground at the edge may be higher than the middle, in metres.
const EDGE_RISES_M: f64 = 1.0;

/// What came of looking for room.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) enum Room {
    /// Some of what is there has not arrived yet.
    Unknown,
    /// There is none.
    Nowhere,
    /// Here, at the height of the ground.
    At(Geodetic),
}

/// How far a point is from the stretch between two others, in metres.
pub(super) fn from_side_m(point: (f64, f64), a: (f64, f64), b: (f64, f64)) -> f64 {
    let (along_x, along_y) = (b.0 - a.0, b.1 - a.1);
    let length_2 = along_x * along_x + along_y * along_y;
    let share = if length_2 > 0.0 {
        (((point.0 - a.0) * along_x + (point.1 - a.1) * along_y) / length_2).clamp(0.0, 1.0)
    } else {
        0.0
    };
    hypot(
        a.0 + share * along_x - point.0,
        a.1 + share * along_y - point.1,
    )
}

/// A stretch of road: from, to and half its width, all in metres.
type Side = ((f64, f64), (f64, f64), f64);

/// What takes up room around a place, in metres east and north of it.
#[derive(Debug, Default)]
struct Taken {
    /// The outlines of buildings.
    outlines: Vec<Vec<(f64, f64)>>,
    /// The stretches of roads and tracks.
    roads: Vec<Side>,
    trees: Vec<(f64, f64)>,
}

impl Taken {
    /// True when nothing is within `clear_m` of a point.
    fn is_free(&self, point: (f64, f64), clear_m: f64) -> bool {
        let clear_of_side = |a, b, half_m: f64| from_side_m(point, a, b) > clear_m + half_m;
        self.outlines.iter().all(|corners| {
            !inside(corners, point)
                && corners
                    .iter()
                    .zip(corners.iter().cycle().skip(1))
                    .all(|(a, b)| clear_of_side(*a, *b, 0.0))
        }) && self
            .roads
            .iter()
            .all(|(a, b, half_m)| clear_of_side(*a, *b, *half_m))
            && self
                .trees
                .iter()
                .all(|tree| clear_of_side(*tree, *tree, 0.0))
    }
}

/// The level frame at the sea under or over a place.
pub(super) fn level(at: Geodetic) -> LocalFrame {
    LocalFrame::at(Geodetic::new(at.latitude_rad, at.longitude_rad, 0.0))
}

/// A point of the map in metres east and north in a frame.
pub(super) fn flat(frame: &LocalFrame, point: GeoPoint) -> (f64, f64) {
    let at = Geodetic::from_degrees(point.latitude_deg, point.longitude_deg, 0.0);
    let local = frame.to_local(at.to_ecef());
    (local.x, -local.z)
}

/// The corners of a building in metres east and north in a frame.
fn outline(building: &Building, frame: &LocalFrame) -> Vec<(f64, f64)> {
    let corners = building.footprint.iter();
    corners.map(|corner| flat(frame, *corner)).collect()
}

/// What takes up room around a frame, looked up once for many places.
pub(super) struct Clear(Taken);

impl Clear {
    /// Whether no building, pier, road or tree is within `clear_m` metres of a place.
    pub(super) fn is_free(&self, frame: &LocalFrame, at: Geodetic, clear_m: f64) -> bool {
        let local = frame.to_local(at.to_ecef());
        self.0.is_free((local.x, -local.z), clear_m)
    }

    /// Whether a place in Earth-centred metres is inside a building or on a pier.
    pub(super) fn is_indoors(&self, frame: &LocalFrame, at: DVec3) -> bool {
        let local = frame.to_local(at);
        let here = (local.x, -local.z);
        let mut outlines = self.0.outlines.iter();
        outlines.any(|corners| inside(corners, here))
    }

    /// The trees, at the height of the frame in Earth-centred metres.
    pub(super) fn trees(&self, frame: &LocalFrame) -> impl Iterator<Item = DVec3> {
        let trees = self.0.trees.iter();
        trees.map(|(east, north)| frame.to_world(DVec3::new(*east, 0.0, -north)))
    }

    /// Whether no tree is within `clear_m` metres of a place.
    pub(super) fn is_free_of_trees(&self, frame: &LocalFrame, at: Geodetic, clear_m: f64) -> bool {
        let local = frame.to_local(at.to_ecef());
        let here = (local.x, -local.z);
        let mut trees = self.0.trees.iter();
        trees.all(|tree| from_side_m(here, *tree, *tree) > clear_m)
    }
}

impl PlayServer {
    /// Everything that takes up room within `reach_m` metres of the origin of a level frame.
    pub(super) fn clear_around(&self, frame: &LocalFrame, reach_m: f64) -> Clear {
        let at = Geodetic::from_ecef(frame.to_world(DVec3::ZERO));
        Clear(self.taken_around(at, reach_m))
    }

    /// The first place with nothing within `clear_m` metres of it: `first`,
    /// or else the nearest to it that is found by looking round.
    pub(super) fn room_near(&self, first: Geodetic, clear_m: f64) -> Room {
        let frame = level(first);
        let place = |(east, north): (f64, f64)| {
            Geodetic::from_ecef(frame.to_world(DVec3::new(east, 0.0, -north)))
        };
        let round = |radius_m: f64| {
            (0..WAYS).map(move |way| {
                let angle = f64::from(way) / f64::from(WAYS) * TAU;
                (radius_m * angle.sin(), radius_m * angle.cos())
            })
        };
        let steps = (LOOKED_WITHIN_M / LOOKED_EVERY_M) as u32;
        let spots = std::iter::once((0.0, 0.0))
            .chain((1..=steps).flat_map(|step| round(f64::from(step) * LOOKED_EVERY_M)));
        // Only worked out once the ground is there.
        let mut taken = None;
        for spot in spots {
            let ring_at = |radius_m: f64| {
                round(radius_m)
                    .step_by(4)
                    .map(move |(east, north)| (spot.0 + east, spot.1 + north))
            };
            let ground_m = |at: (f64, f64)| {
                let at = place(at);
                self.ground
                    .is_ready_at(at.latitude_rad, at.longitude_rad)
                    .then(|| self.ground.height_m(at.latitude_rad, at.longitude_rad))
                    .flatten()
            };
            let (Some(height_m), Some(near), Some(edge)) = (
                ground_m(spot),
                ring_at(LEVEL_M.0)
                    .map(ground_m)
                    .collect::<Option<Vec<f64>>>(),
                ring_at(clear_m).map(ground_m).collect::<Option<Vec<f64>>>(),
            ) else {
                return Room::Unknown;
            };
            let level = near.iter().all(|at_m| (at_m - height_m).abs() < LEVEL_M.1)
                && edge.iter().all(|at_m| at_m - height_m < EDGE_RISES_M);
            if !level {
                continue;
            }
            let taken =
                taken.get_or_insert_with(|| self.taken_around(first, LOOKED_WITHIN_M + clear_m));
            let at = place(spot);
            if taken.is_free(spot, clear_m) && !self.is_by_a_pool(at, clear_m) {
                return Room::At(Geodetic::new(at.latitude_rad, at.longitude_rad, height_m));
            }
        }
        Room::Nowhere
    }

    /// Whether no building or pier is within `clear_m` metres of a place.
    pub(super) fn is_clear_of_buildings(&self, at: Geodetic, clear_m: f64) -> bool {
        let nearby = Nearby::new(at, clear_m);
        let tiles = self.ground.built_tiles_near(at, clear_m);
        let buildings = tiles.flat_map(|tile| &tile.buildings);
        // Hardly any is near enough to be looked at closely.
        let mut near = buildings
            .filter(|building| nearby.may_meet(&building.footprint))
            .peekable();
        if near.peek().is_none() {
            return true;
        }
        let taken = Taken {
            outlines: near.map(|building| outline(building, &level(at))).collect(),
            ..Taken::default()
        };
        taken.is_free((0.0, 0.0), clear_m)
    }

    /// Whether no building, road, tree or parked aircraft is within `clear_m` metres of a place.
    pub(super) fn is_open(&self, at: Geodetic, clear_m: f64) -> bool {
        self.taken_around(at, clear_m).is_free((0.0, 0.0), clear_m)
    }

    /// Everything that takes up room within `within_m` metres of a place, in a level frame
    /// there. More may be in it.
    fn taken_around(&self, at: Geodetic, within_m: f64) -> Taken {
        let frame = level(at);
        let flat = |point: &GeoPoint| flat(&frame, *point);
        let nearby = Nearby::new(at, within_m);
        let mut taken = Taken::default();
        for tile in self.ground.built_tiles() {
            let buildings = tile.buildings.iter();
            let near = buildings.filter(|building| nearby.may_meet(&building.footprint));
            taken
                .outlines
                .extend(near.map(|building| outline(building, &frame)));
            for road in tile.roads.iter().filter(|road| road.kind != RoadKind::Path) {
                let half_m = f64::from(road.width_m) / 2.0;
                let nearby = Nearby::new(at, within_m + half_m);
                for pair in road.points.windows(2) {
                    if let [a, b] = pair
                        && nearby.may_meet([&a.point, &b.point])
                    {
                        taken.roads.push((flat(&a.point), flat(&b.point), half_m));
                    }
                }
            }
            let trees = tile.trees.iter().filter(|tree| nearby.has(tree.point));
            taken.trees.extend(trees.map(|tree| flat(&tree.point)));
        }
        for unit in &self.crafts {
            // One in the air takes up nothing of the ground under it.
            if unit.rider.is_some() && !unit.craft.is_on_ground() {
                continue;
            }
            let half_m = match unit.craft {
                Craft::Plane { make, .. } => self.gear.plane_of(make).span_m / 2.0,
                Craft::Helicopter { make, .. } => self.gear.helicopter_of(make).length_m / 2.0,
                _ => continue,
            };
            let local = frame.to_local(unit.place.to_ecef());
            let corner =
                |east: f64, north: f64| (local.x + east * half_m, -local.z + north * half_m);
            taken.outlines.push(vec![
                corner(-1.0, -1.0),
                corner(1.0, -1.0),
                corner(1.0, 1.0),
                corner(-1.0, 1.0),
            ]);
        }
        taken
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nothing_stands_in_a_building_on_a_road_or_under_a_tree() {
        let taken = Taken {
            outlines: vec![vec![(0.0, 0.0), (40.0, 0.0), (40.0, 40.0), (0.0, 40.0)]],
            roads: vec![((-50.0, -10.0), (50.0, -10.0), 4.0)],
            trees: vec![(-30.0, 20.0)],
        };
        // In the middle of the building, farther from its walls than asked.
        assert!(!taken.is_free((20.0, 20.0), 7.0));
        assert!(!taken.is_free((45.0, 20.0), 7.0));
        assert!(taken.is_free((48.0, 20.0), 7.0));
        assert!(!taken.is_free((-20.0, -20.0), 7.0));
        assert!(taken.is_free((-20.0, -22.0), 7.0));
        assert!(!taken.is_free((-30.0, 14.0), 7.0));
        assert!(taken.is_free((-15.0, 20.0), 7.0));
    }
}
