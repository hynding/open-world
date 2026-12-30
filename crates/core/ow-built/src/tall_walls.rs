//! The walls of tall buildings that are cleaned from a platform on ropes.

use crate::entrance::corners_of;
use crate::facade::Front;
use crate::mesh::{Site, local_corners, variation};
use crate::paint::Plan;
use crate::tile::{Building, BuiltTile, GeoPoint, Roof};
use ow_math::hypot;
use ow_math::polygon::{holds_point, signed_area_m2};

/// The least a wall is high and long for a platform to hang before it, in metres.
const HIGH_FROM_M: f64 = 24.0;
const LONG_FROM_M: f64 = 9.0;
/// How far out from the wall and to the sides of its middle there has to be nothing else, in
/// metres.
const CLEAR_M: (f64, f64) = (3.5, 4.5);
/// How far apart the places looked at in front of a wall are, in metres.
const STEP_M: f64 = 1.5;
/// About how high a storey is, in metres.
const STOREY_M: f64 = 3.3;
/// How far over the foot of the wall the lowest place is, in metres: over the doors and the
/// awnings of the ground floor.
const LOWEST_M: f64 = 4.6;

/// A wall that is cleaned from a platform.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TallWall {
    /// The place of its building in its tile.
    pub building: u32,
    /// The middle of the foot of the wall.
    pub foot: GeoPoint,
    /// The height of the foot, in metres above the ellipsoid.
    pub base_m: f64,
    /// The compass direction the wall faces, in radians.
    pub faces_rad: f64,
    /// How long it is, in metres.
    pub length_m: f64,
    /// How high the roof is over the foot, in metres.
    pub roof_m: f64,
    /// How many storeys are cleaned, from the lowest one over the ground floor up.
    pub storeys: u32,
}

impl TallWall {
    /// How high over the foot of the wall whoever cleans one of its storeys stands, in metres.
    pub fn stands_m(&self, storey: u32) -> f64 {
        LOWEST_M + f64::from(storey.min(self.storeys.saturating_sub(1))) * STOREY_M
    }
}

/// The walls of a tile's tall buildings that are cleaned from a platform: of each building
/// with a flat roof and no balconies the longest one with nothing close before it.
pub fn tall_walls(tile: &BuiltTile) -> Vec<TallWall> {
    let buildings = tile.buildings.iter().enumerate();
    buildings
        .filter_map(|(index, building)| wall_of(tile, index, building))
        .collect()
}

fn wall_of(tile: &BuiltTile, index: usize, building: &Building) -> Option<TallWall> {
    let roof_m = f64::from(building.height_m);
    if building.roof != Roof::Flat || roof_m < HIGH_FROM_M {
        return None;
    }
    let first = *building.footprint.first()?;
    let site = Site::at(first, f64::from(building.base_m));
    let corners = corners_of(building, &site);
    let area_m2 = signed_area_m2(&corners).abs();
    let draw = f64::from(variation(first));
    let front = Front::of((building.purpose, building.style), roof_m, area_m2, draw);
    if !matches!(front, Front::Glass | Front::Brick) {
        return None;
    }
    let others: Vec<Vec<Plan>> = tile
        .buildings
        .iter()
        .enumerate()
        .filter(|(other, _)| *other != index)
        .map(|(_, other)| local_corners(other, &site))
        .collect();
    let is_free =
        |at: Plan| !holds_point(&corners, at) && others.iter().all(|other| !holds_point(other, at));
    let next = corners.iter().cycle().skip(1);
    let mut walls: Vec<(f64, Plan, Plan)> = corners
        .iter()
        .zip(next)
        .filter_map(|(from, to)| {
            let way = (to.0 - from.0, to.1 - from.1);
            let length_m = hypot(way.0, way.1);
            // The outline runs counter-clockwise, so that right of its way is outside.
            let out = (way.1 / length_m, -way.0 / length_m);
            let middle = ((from.0 + to.0) * 0.5, (from.1 + to.1) * 0.5);
            (length_m >= LONG_FROM_M).then_some((length_m, middle, out))
        })
        .collect();
    walls.sort_by(|a, b| b.0.total_cmp(&a.0));
    let (length_m, middle, out) = walls.into_iter().find(|(_, middle, out)| {
        let steps = |to_m: f64| {
            let count = (to_m / STEP_M).round() as i32;
            (0..=count).map(move |step| f64::from(step) * to_m / f64::from(count.max(1)))
        };
        steps(CLEAR_M.0 - 0.5).all(|out_m| {
            steps(CLEAR_M.1 * 2.0).all(|along_m| {
                let (out_m, along_m) = (out_m + 0.5, along_m - CLEAR_M.1);
                is_free((
                    middle.0 + out.0 * out_m - out.1 * along_m,
                    middle.1 + out.1 * out_m + out.0 * along_m,
                ))
            })
        })
    })?;
    let ground_m = building.highest_ground_m();
    let foot = ow_geo::Geodetic::from_ecef(site.world(middle.0, middle.1, ground_m));
    let over_m = roof_m - ground_m - LOWEST_M;
    let storeys = (over_m / STOREY_M).floor() as u32;
    (storeys >= 2).then(|| TallWall {
        building: index as u32,
        foot: GeoPoint::new(
            foot.longitude_rad.to_degrees(),
            foot.latitude_rad.to_degrees(),
        ),
        base_m: f64::from(building.base_m) + ground_m,
        faces_rad: out.0.atan2(out.1),
        length_m,
        roof_m: roof_m - ground_m,
        storeys,
    })
}
