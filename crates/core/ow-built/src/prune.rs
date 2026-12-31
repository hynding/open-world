//! Trees beside buildings: what of their leaves would grow through a wall is cut away.
//!
//! Rooms can be seen into and walked in, and the map puts many a tree nearer to a house than its
//! crown is wide.

use crate::mesh::{BuiltMesh, Site};
use crate::paint::Plan;
use crate::tile::{Building, Roof, Tree};

use ow_math::Vec3;
use ow_math::polygon::holds_point;

/// How far from a wall leaves are kept, in metres, for they move in the wind.
const CLEAR_M: f64 = 0.12;
/// How many metres a degree of latitude is, at the least.
const DEGREE_M: f64 = 110_500.0;

/// The buildings of a tile that trees are kept out of, each with the middle of the square on
/// the map that holds it, and half its size, in degrees of longitude and latitude.
pub(crate) struct Solid<'a> {
    all: Vec<(&'a Building, Plan, Plan)>,
}

impl<'a> Solid<'a> {
    pub(crate) fn of(buildings: &'a [Building]) -> Self {
        let of_one = |building: &'a Building| {
            let nothing = ((f64::MAX, f64::MAX), (f64::MIN, f64::MIN));
            let (least, most) = building
                .footprint
                .iter()
                .fold(nothing, |(least, most), at| {
                    let (x, y) = (at.longitude_deg, at.latitude_deg);
                    (
                        (least.0.min(x), least.1.min(y)),
                        (most.0.max(x), most.1.max(y)),
                    )
                });
            let middle = ((least.0 + most.0) * 0.5, (least.1 + most.1) * 0.5);
            let half = ((most.0 - least.0) * 0.5, (most.1 - least.1) * 0.5);
            (building, middle, half)
        };
        let solid = buildings
            .iter()
            .filter(|it| it.roof != Roof::Deck && it.footprint.len() > 2);
        Self {
            all: solid.map(of_one).collect(),
        }
    }

    /// Cuts what of a tree is inside of a building out of a mesh. The tree's triangles begin
    /// with the corner `first` of the mesh's list, and its vertices with the number `vertex`.
    pub(crate) fn prune(&self, mesh: &mut BuiltMesh, tree: &Tree, (vertex, first): (usize, usize)) {
        // Boughs and fronds reach a little farther than the crown is said to be wide.
        let reach_deg = f64::from(tree.crown_radius_m) * 1.5 / DEGREE_M;
        let slim = tree.point.latitude_deg.to_radians().cos().max(0.01);
        let near = self.all.iter().filter(|(_, middle, half)| {
            (middle.0 - tree.point.longitude_deg).abs() <= half.0 + reach_deg / slim
                && (middle.1 - tree.point.latitude_deg).abs() <= half.1 + reach_deg
        });
        let base_m = f64::from(tree.base_m);
        let site = Site::at(tree.point, base_m);
        let walls: Vec<(Vec<Plan>, f64)> = near
            .map(|(building, ..)| {
                let corners = building.footprint.iter().map(|corner| {
                    let (east, north, _) = site.local(*corner, base_m);
                    (east, north)
                });
                let top_m = f64::from(building.base_m) + f64::from(building.height_m) - base_m;
                (corners.collect(), top_m)
            })
            .collect();
        // A tree that the map has inside of a building is left as it is.
        let is_apart = |(corners, _): &&(Vec<Plan>, f64)| !is_in(corners, (0.0, 0.0), 0.0);
        let walls: Vec<_> = walls.iter().filter(is_apart).collect();
        if walls.is_empty() {
            return;
        }
        let center = mesh.center;
        let is_inside: Vec<bool> = mesh
            .positions
            .iter()
            .skip(vertex)
            .map(|at| {
                let (east, north, up) = site.within(center + Vec3::from_array(*at).as_dvec3());
                walls
                    .iter()
                    .any(|(corners, top_m)| up < *top_m && is_in(corners, (east, north), CLEAR_M))
            })
            .collect();
        if !is_inside.contains(&true) {
            return;
        }
        let kept: Vec<u32> = mesh
            .indices
            .get(first..)
            .unwrap_or_default()
            .as_chunks::<3>()
            .0
            .iter()
            .filter(|corners| {
                corners.iter().all(|index| {
                    let place = (*index as usize).checked_sub(vertex);
                    !place.is_some_and(|place| is_inside.get(place) == Some(&true))
                })
            })
            .flatten()
            .copied()
            .collect();
        mesh.indices.truncate(first);
        mesh.indices.extend(kept);
    }
}

/// Whether a place is within an outline or nearer to it than so many metres.
fn is_in(corners: &[Plan], at: Plan, within_m: f64) -> bool {
    if holds_point(corners, at) {
        return true;
    }
    let next = corners.iter().cycle().skip(1);
    corners.iter().zip(next).any(|(from, to)| {
        let (x, y) = (to.0 - from.0, to.1 - from.1);
        let (east, north) = (at.0 - from.0, at.1 - from.1);
        let share = (east * x + north * y) / (x * x + y * y).max(1e-9);
        let share = share.clamp(0.0, 1.0);
        let (east, north) = (east - x * share, north - y * share);
        east * east + north * north < within_m * within_m
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tile::tests::sample;
    use crate::{TreeLook, TreeSpecies, trees_look_as};
    use ow_geo::Geodetic;

    #[test]
    fn no_leaf_is_in_a_house_beside_a_tree() {
        let mut tile = sample();
        tile.trees.truncate(1);
        let house = tile.buildings[0].clone();
        let site = Site::at(house.footprint[0], f64::from(house.base_m));
        let corners: Vec<Plan> = house
            .footprint
            .iter()
            .map(|corner| {
                let (east, north, _) = site.local(*corner, f64::from(house.base_m));
                (east, north)
            })
            .collect();
        // A metre from the middle of its first wall, outside.
        let (from, to) = (corners[0], corners[1]);
        let long_m = (to.0 - from.0).hypot(to.1 - from.1);
        let aside = ((to.1 - from.1) / long_m, (from.0 - to.0) / long_m);
        let middle = ((from.0 + to.0) * 0.5, (from.1 + to.1) * 0.5);
        let by = |side: f64| (middle.0 + aside.0 * side, middle.1 + aside.1 * side);
        let foot = [1.0, -1.0].map(by);
        let foot = foot
            .into_iter()
            .find(|at| !holds_point(&corners, *at))
            .unwrap();
        let place = Geodetic::from_ecef(site.world(foot.0, foot.1, 0.0));
        let look = |tile: &crate::BuiltTile| trees_look_as(tile, &|_| TreeLook::Standing, 200.0);
        for species in [TreeSpecies::LaurelFig, TreeSpecies::CanaryPine] {
            let tree = &mut tile.trees[0];
            tree.point = crate::GeoPoint::new(place.longitude_deg(), place.latitude_deg());
            tree.base_m = house.base_m;
            (tree.height_m, tree.crown_radius_m) = (house.height_m + 4.0, 3.5);
            tree.species = species;
            let beside = look(&tile);
            let mut alone = tile.clone();
            alone.buildings.clear();
            let alone = look(&alone);
            let inside = |mesh: &BuiltMesh| {
                let corners_in = mesh.indices.iter().filter(|index| {
                    let at = Vec3::from_array(mesh.positions[**index as usize]);
                    let (east, north, up) = site.within(mesh.center + at.as_dvec3());
                    up < f64::from(house.height_m) && holds_point(&corners, (east, north))
                });
                corners_in.count()
            };
            assert!(inside(&alone) > 20);
            assert_eq!(inside(&beside), 0);
            assert!(beside.triangle_count() * 3 > alone.triangle_count());
        }
    }
}
