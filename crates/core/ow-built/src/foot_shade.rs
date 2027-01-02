//! The soft shade where a wall meets the ground, and under a cornice.
//!
//! Less of the light from all around gets into a corner than onto an open wall or street. The
//! shade is a dark strip that ends in nothing, on the wall and on the ground before it. What is
//! at the foot lies along the ground as it is drawn, which the tile does not know.

use crate::court::{Ring, rings_of};
use crate::facade::Front;
use crate::mesh::{BuiltMesh, ROAD_LIFT_M, Site, local_corners, variation};
use crate::paint::Plan;
use crate::tile::{Building, BuiltTile, Roof};
use crate::trim::{cornice_m, has_no_top, widened};
use ow_geo::Geodetic;
use ow_math::polygon::signed_area_m2;
use ow_math::{DVec3, hypot};

/// How much of the light the shade takes at the corner itself, on the ground and on the wall.
const TAKES: (f32, f32) = (0.65, 0.5);
/// How far from the corner it is less than half as dark, and where it ends, in metres: out over
/// the ground, and up the wall.
const OUT_M: [f64; 2] = [0.28, 1.0];
const UP_M: [f64; 2] = [0.25, 0.9];
/// How much of it is left there.
const LEFT: f32 = 0.52;
/// How much light it takes under a cornice, and how far down the wall it goes for each metre the
/// cornice stands out.
const UNDER_CORNICE: f32 = 0.34;
const DOWN_FOR_OUT: f64 = 3.0;
/// How far it is before the wall, and over the ground, in metres: just over the pavements.
const BEFORE_M: f64 = 0.012;
const OVER_M: f64 = ROAD_LIFT_M + 0.03;
/// How long the pieces are it is laid along the ground in at most, in metres.
const PIECE_M: f64 = 2.5;
/// A building whose ground is farther under it than this, in metres, stands on something else,
/// such as a pier, that is level with it.
const HANGS_M: f64 = 0.6;
/// The wall of a house on stilts ends over ground that is further under it, in metres.
const STILTS_FROM_M: f64 = 0.15;
/// Buildings lower than this have none, in metres: they are slabs.
const LOWEST_M: f64 = 1.5;

/// One end of a band, from its first edge to its last: where it is, in Earth-centred metres,
/// and how much light is taken there.
type Rung = [(DVec3, f32); 3];

/// Adds the band between two ends. It faces whoever sees `from` on the right with its first edge
/// below or nearer.
fn add_band(mesh: &mut BuiltMesh, up: DVec3, from: &Rung, to: &Rung) {
    let mut put = |rung: &Rung| rung.map(|(at, takes)| mesh.vertex(at, up, [0.0, 0.0, 0.0, takes]));
    let (from, to) = (put(from), put(to));
    for (a, b) in [(0, 1), (1, 2)] {
        mesh.join([from[a], to[a], to[b]]);
        mesh.join([from[a], to[b], from[b]]);
    }
}

/// A building of which strips can be laid along the walls.
struct Laid<'a> {
    building: &'a Building,
    site: Site,
    height_m: f64,
    area_m2: f64,
    /// How many corners it has.
    count: usize,
    /// The lines its walls stand on: the outline, counter-clockwise seen from above, and that
    /// of each court.
    rings: Vec<Ring>,
    /// Whether that is the other way round than the tile has it.
    is_turned: bool,
}

impl<'a> Laid<'a> {
    /// `None` for what has no shade: slabs and decks.
    fn of(building: &'a Building) -> Option<Self> {
        let first = building.footprint.first().copied()?;
        let height_m = f64::from(building.height_m);
        let site = Site::at(first, f64::from(building.base_m));
        let mut corners = local_corners(building, &site);
        let area_m2 = signed_area_m2(&corners);
        let stands = building.roof != Roof::Deck && height_m >= LOWEST_M && area_m2.is_finite();
        if !stands || corners.len() < 3 {
            return None;
        }
        let is_turned = area_m2 < 0.0;
        if is_turned {
            corners.reverse();
        }
        Some(Self {
            building,
            site,
            height_m,
            area_m2: area_m2.abs(),
            count: corners.len(),
            rings: rings_of(building, &corners),
            is_turned,
        })
    }

    /// The wall of the outline that is wall `edge` of the tile's.
    fn wall(&self, edge: usize) -> usize {
        let count = self.count;
        if self.is_turned {
            (2 * count).saturating_sub(2 + edge) % count
        } else {
            edge
        }
    }

    fn up(&self) -> DVec3 {
        self.site.world(0.0, 0.0, 1.0) - self.site.world(0.0, 0.0, 0.0)
    }
}

/// The shade at the foot of the buildings of a tile, or of some of them. `lost_walls` names the
/// wall sections knocked out of a building or open, one bit each: such a building has shade on
/// the ground alone. `ground` gives the height of the ground as it is drawn at a latitude and
/// longitude in radians, in metres above the ellipsoid; where it is not known there is none.
pub fn foot_shade_mesh(
    tile: &BuiltTile,
    lost_walls: &dyn Fn(u32) -> u64,
    ground: &dyn Fn(f64, f64) -> Option<f64>,
) -> BuiltMesh {
    let mut mesh = BuiltMesh::new(tile);
    for (index, building) in tile.buildings.iter().enumerate() {
        let Some(laid) = Laid::of(building) else {
            continue;
        };
        let shops: Vec<usize> = tile
            .places
            .iter()
            .filter(|place| place.building as usize == index)
            .map(|place| laid.wall(usize::from(place.edge)))
            .collect();
        let is_open = lost_walls(index as u32) != 0;
        for ring in &laid.rings {
            let shops = ring.sides_with(&shops);
            add_foot(&mut mesh, &laid, (&ring.corners, is_open, &shops), ground);
        }
    }
    mesh
}

fn add_foot(
    mesh: &mut BuiltMesh,
    laid: &Laid<'_>,
    (corners, is_open, shops): (&[Plan], bool, &[usize]),
    ground: &dyn Fn(f64, f64) -> Option<f64>,
) {
    let (site, up) = (&laid.site, laid.up());
    let count = corners.len();
    let base_m = f64::from(laid.building.base_m);
    let outlines = [BEFORE_M, OUT_M[0], OUT_M[1]].map(|out_m| widened(corners, out_m));
    // A place on one of the outlines and how high the ground is there, over the base.
    let place = |outline: &[Plan], wall: usize, share: f64| -> Option<(Plan, f64)> {
        let (a, b) = (outline.get(wall)?, outline.get((wall + 1) % count)?);
        let at = (a.0 + (b.0 - a.0) * share, a.1 + (b.1 - a.1) * share);
        let place = Geodetic::from_ecef(site.world(at.0, at.1, 0.0));
        let over_m = ground(place.latitude_rad, place.longitude_rad)? - base_m;
        // Under a house on stilts the wall ends over the ground, and there is none.
        if laid.building.stilts.is_some() && over_m < -STILTS_FROM_M {
            return None;
        }
        Some((at, if over_m < -HANGS_M { 0.0 } else { over_m }))
    };
    for wall in 0..count {
        let (Some(a), Some(b)) = (corners.get(wall), corners.get((wall + 1) % count)) else {
            continue;
        };
        let pieces = (hypot(b.0 - a.0, b.1 - a.1) / PIECE_M).ceil().max(1.0);
        let is_bare = is_open || shops.contains(&wall);
        let mut before: Option<(Rung, Rung)> = None;
        for piece in 0..=pieces as usize {
            let share = piece as f64 / pieces;
            let on = |outline: usize| place(outlines.get(outline)?, wall, share);
            let (Some(foot), Some(half), Some(end)) = (on(0), on(1), on(2)) else {
                before = None;
                continue;
            };
            let lies = |(at, ground_m): (Plan, f64), takes: f32| {
                (site.world(at.0, at.1, ground_m + OVER_M), takes)
            };
            let over_ground = [
                lies(end, 0.0),
                lies(half, TAKES.0 * LEFT),
                lies(foot, TAKES.0),
            ];
            let ((east, north), ground_m) = foot;
            let stands = |up_m: f64, takes: f32| {
                let up_m = (ground_m + up_m).min(laid.height_m);
                (site.world(east, north, up_m), takes)
            };
            let on_wall = [
                stands(0.0, TAKES.1),
                stands(UP_M[0], TAKES.1 * LEFT),
                stands(UP_M[1], 0.0),
            ];
            if let Some((ground_before, wall_before)) = &before {
                add_band(mesh, up, ground_before, &over_ground);
                if !is_bare {
                    add_band(mesh, up, wall_before, &on_wall);
                }
            }
            before = Some((over_ground, on_wall));
        }
    }
}

/// The shade under the cornices of a tile's buildings. A building with a wall knocked out has
/// none, as `lost_walls` says for [`foot_shade_mesh`].
pub fn cornice_shade_mesh(tile: &BuiltTile, lost_walls: &dyn Fn(u32) -> u64) -> BuiltMesh {
    let mut mesh = BuiltMesh::new(tile);
    for (index, building) in tile.buildings.iter().enumerate() {
        let is_open = lost_walls(index as u32) != 0;
        if let Some(laid) = Laid::of(building).filter(|_| !is_open) {
            add_under_cornice(&mut mesh, &laid);
        }
    }
    mesh
}

fn add_under_cornice(mesh: &mut BuiltMesh, laid: &Laid<'_>) {
    let (building, height_m, area_m2) = (laid.building, laid.height_m, laid.area_m2);
    if building.roof != Roof::Flat || has_no_top(building, height_m, area_m2) {
        return;
    }
    let Some(first) = building.footprint.first().copied() else {
        return;
    };
    let front = Front::of(
        (building.purpose, building.style),
        height_m,
        area_m2,
        f64::from(variation(first)),
    );
    let (out_m, tall_m) = cornice_m(front);
    let top_m = height_m - tall_m;
    let down_m = (out_m * DOWN_FOR_OUT).min(top_m / 2.0);
    for ring in &laid.rings {
        let rungs: Vec<Rung> = widened(&ring.corners, BEFORE_M)
            .into_iter()
            .map(|(east, north)| {
                let at = |down_m: f64, takes| (laid.site.world(east, north, top_m - down_m), takes);
                [
                    at(down_m, 0.0),
                    at(down_m / 2.0, UNDER_CORNICE / 2.0),
                    at(0.0, UNDER_CORNICE),
                ]
            })
            .collect();
        let next = rungs.iter().cycle().skip(1);
        for (from, to) in rungs.iter().zip(next) {
            add_band(mesh, laid.up(), from, to);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tile::tests::sample;
    use ow_math::Vec3;

    /// Ground level with the base of the first building.
    fn level(tile: &BuiltTile) -> impl Fn(f64, f64) -> Option<f64> {
        let base_m = f64::from(tile.buildings[0].base_m);
        move |_, _| Some(base_m)
    }

    #[test]
    fn shade_goes_round_every_building_faces_out_and_ends_in_nothing() {
        let tile = sample();
        for (mesh, takes) in [
            (foot_shade_mesh(&tile, &|_| 0, &level(&tile)), TAKES.0),
            (cornice_shade_mesh(&tile, &|_| 0), UNDER_CORNICE),
        ] {
            if takes == TAKES.0 {
                assert!(!mesh.is_empty());
            } else if mesh.is_empty() {
                continue;
            }
            assert_eq!(mesh.colors.len(), mesh.positions.len());
            let (least, most) = mesh
                .colors
                .iter()
                .fold((1.0_f32, 0.0_f32), |(low, high), color| {
                    (low.min(color[3]), high.max(color[3]))
                });
            assert!(least == 0.0 && most == takes, "{least} to {most}");
            // Strips on the ground face up, and those on walls are upright.
            let up = mesh.center.normalize_or(DVec3::Y).as_vec3();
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
    }

    #[test]
    fn it_lies_on_ground_that_is_higher_than_the_base() {
        let tile = sample();
        let base_m = f64::from(tile.buildings[0].base_m);
        let mesh = foot_shade_mesh(&tile, &|_| 0, &|_, _| Some(base_m + 0.9));
        let lowest_m = mesh
            .positions
            .iter()
            .map(|at| Geodetic::from_ecef(mesh.center + Vec3::from_array(*at).as_dvec3()).height_m)
            .fold(f64::INFINITY, f64::min);
        assert!((lowest_m - base_m - 0.9).abs() < 0.12, "{lowest_m}");
        // On a pier the ground is far below, and unknown ground has no shade.
        assert!(!foot_shade_mesh(&tile, &|_| 0, &|_, _| Some(-3.0)).is_empty());
        assert!(foot_shade_mesh(&tile, &|_| 0, &|_, _| None).is_empty());
    }

    #[test]
    fn an_open_wall_has_none_hanging_over_the_hole() {
        let tile = sample();
        let whole = foot_shade_mesh(&tile, &|_| 0, &level(&tile)).triangle_count();
        let open = foot_shade_mesh(&tile, &|_| 1, &level(&tile)).triangle_count();
        assert!(open > 0 && open < whole, "{open} of {whole}");
    }
}
