//! The soft shade where a wall meets the ground, and under a cornice.
//!
//! Less of the light from all around gets into a corner than onto an open wall or street. The
//! shade is a dark strip that ends in nothing, on the wall and on the ground before it. It is a
//! mesh of its own, made with what else is only seen from near.

use crate::facade::{Front, is_house};
use crate::mesh::{BuiltMesh, Site, local_corners, variation};
use crate::paint::Plan;
use crate::tile::{Building, BuiltTile, Roof};
use crate::trim::{cornice_m, widened};
use ow_math::polygon::signed_area_m2;

/// How much of the light the shade takes at the corner itself, on the ground and on the wall.
const TAKES: (f32, f32) = (0.6, 0.46);
/// How far from the corner it is less than half as dark, and where it ends, in metres: out over
/// the ground, and up the wall.
const OUT_M: [f64; 2] = [0.28, 1.0];
const UP_M: [f64; 2] = [0.25, 0.9];
/// How much of it is left there.
const LEFT: f32 = 0.48;
/// How much light it takes under a cornice, and how far down the wall it goes for each metre the
/// cornice stands out.
const UNDER_CORNICE: f32 = 0.34;
const DOWN_FOR_OUT: f64 = 3.0;
/// How far it is before the wall and over the ground, in metres.
const BEFORE_M: f64 = 0.012;
const OVER_M: f64 = 0.02;
/// Buildings lower than this have none, in metres: they are slabs.
const LOWEST_M: f64 = 1.5;

/// An outline at a height for each of its corners, in metres, and how much light is taken there.
struct Edge<'a> {
    outline: &'a [Plan],
    up_m: &'a dyn Fn(usize) -> f64,
    takes: f32,
}

/// Adds a band between two edges that go round a building counter-clockwise, seen from outside
/// or from above where the first is the lower or the outer one. `less` says which walls have
/// none.
fn add_band(
    mesh: &mut BuiltMesh,
    site: &Site,
    [low, high]: [&Edge<'_>; 2],
    less: &dyn Fn(usize) -> bool,
) {
    let count = low.outline.len().min(high.outline.len());
    let up = site.world(0.0, 0.0, 1.0) - site.world(0.0, 0.0, 0.0);
    for wall in (0..count).filter(|wall| !less(*wall)) {
        let mut corner = |edge: &Edge<'_>, index: usize| {
            let index = index % count;
            let (east, north) = edge.outline.get(index).copied().unwrap_or_default();
            let at = site.world(east, north, (edge.up_m)(index));
            mesh.vertex(at, up, [0.0, 0.0, 0.0, edge.takes])
        };
        let [a, b] = [corner(low, wall), corner(low, wall + 1)];
        let [c, d] = [corner(high, wall + 1), corner(high, wall)];
        mesh.join([a, b, c]);
        mesh.join([a, c, d]);
    }
}

/// The shade at the foot of a tile's buildings and under their cornices. `lost_walls` names the
/// wall sections knocked out of a building or open, one bit each: such a building has shade on
/// the ground alone.
pub fn foot_shade_mesh(tile: &BuiltTile, lost_walls: &dyn Fn(u32) -> u64) -> BuiltMesh {
    let mut mesh = BuiltMesh::new(tile);
    for (index, building) in tile.buildings.iter().enumerate() {
        let shops: Vec<usize> = tile
            .places
            .iter()
            .filter(|place| place.building as usize == index)
            .map(|place| usize::from(place.edge))
            .collect();
        add_shade(&mut mesh, building, lost_walls(index as u32) != 0, &shops);
    }
    mesh
}

fn add_shade(mesh: &mut BuiltMesh, building: &Building, is_open: bool, shops: &[usize]) {
    let Some(first) = building.footprint.first().copied() else {
        return;
    };
    let height_m = f64::from(building.height_m);
    let site = Site::at(first, f64::from(building.base_m));
    let mut corners = local_corners(building, &site);
    let mut ground_m: Vec<f64> = building.ground_m.iter().copied().map(f64::from).collect();
    let area_m2 = signed_area_m2(&corners);
    let count = corners.len();
    let stands = building.roof != Roof::Deck && height_m >= LOWEST_M && area_m2.is_finite();
    if !stands || count < 3 {
        return;
    }
    let mut fronts = shops.to_vec();
    if area_m2 < 0.0 {
        corners.reverse();
        ground_m.reverse();
        for wall in &mut fronts {
            *wall = (2 * count).saturating_sub(2 + *wall) % count;
        }
    }
    // Shops count their floors from the base, and the ground there is level with it.
    if !shops.is_empty() {
        ground_m.clear();
    }
    let ground = |corner: usize| ground_m.get(corner).copied().unwrap_or(0.0);
    let ground = |corner: usize| ground(corner).min(height_m);
    let nowhere = |_: usize| false;
    let on_ground = |corner: usize| ground(corner) + OVER_M;
    let outlines = OUT_M.map(|out_m| widened(&corners, out_m));
    let [half_out, all_out] = &outlines;
    let level = |outline, takes| Edge {
        outline,
        up_m: &on_ground,
        takes,
    };
    let foot = level(&corners, TAKES.0);
    let half = level(half_out, TAKES.0 * LEFT);
    let end = level(all_out, 0.0);
    add_band(mesh, &site, [&end, &half], &nowhere);
    add_band(mesh, &site, [&half, &foot], &nowhere);
    if is_open {
        return;
    }
    let before = widened(&corners, BEFORE_M);
    let on_wall = |up_m, takes| Edge {
        outline: &before,
        up_m,
        takes,
    };
    let up = UP_M.map(|up_m| move |corner: usize| (ground(corner) + up_m).min(height_m));
    let [half_up, all_up] = &up;
    let foot = on_wall(&ground, TAKES.1);
    let half = on_wall(half_up, TAKES.1 * LEFT);
    let end = on_wall(all_up, 0.0);
    let is_shop = |wall: usize| fronts.contains(&wall);
    add_band(mesh, &site, [&foot, &half], &is_shop);
    add_band(mesh, &site, [&half, &end], &is_shop);

    let area_m2 = area_m2.abs();
    if building.roof != Roof::Flat || is_house(building.purpose, height_m, area_m2) {
        return;
    }
    let draw = f64::from(variation(first));
    let front = Front::of(building.purpose, height_m, area_m2, draw);
    let (out_m, tall_m) = cornice_m(front);
    let top_m = height_m - tall_m;
    let down_m = (out_m * DOWN_FOR_OUT).min(top_m / 2.0);
    let (at_top, below) = (|_: usize| top_m, |_: usize| top_m - down_m);
    let (top, end) = (on_wall(&at_top, UNDER_CORNICE), on_wall(&below, 0.0));
    add_band(mesh, &site, [&end, &top], &nowhere);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tile::tests::sample;
    use ow_math::Vec3;

    #[test]
    fn shade_goes_round_every_building_faces_out_and_ends_in_nothing() {
        let tile = sample();
        let mesh = foot_shade_mesh(&tile, &|_| 0);
        assert!(!mesh.is_empty());
        assert_eq!(mesh.colors.len(), mesh.positions.len());
        let (least, most) = mesh
            .colors
            .iter()
            .fold((1.0_f32, 0.0_f32), |(low, high), color| {
                (low.min(color[3]), high.max(color[3]))
            });
        assert!(least == 0.0 && most == TAKES.0, "{least} to {most}");
        // Strips on the ground face up, and those on walls are upright.
        let up = mesh.center.normalize_or(ow_math::DVec3::Y).as_vec3();
        let at = |index: u32| Vec3::from_array(mesh.positions[index as usize]);
        for corners in mesh.indices.as_chunks::<3>().0 {
            let [a, b, c] = corners.map(at);
            let turned = (b - a).cross(c - a);
            let Some(way) = turned.try_normalize() else {
                continue;
            };
            assert!(way.dot(up) > -0.05, "{way:?} looks down");
        }
    }

    #[test]
    fn an_open_wall_has_none_hanging_over_the_hole() {
        let tile = sample();
        let whole = foot_shade_mesh(&tile, &|_| 0).triangle_count();
        let open = foot_shade_mesh(&tile, &|_| 1).triangle_count();
        assert!(open > 0 && open < whole, "{open} of {whole}");
    }
}
