//! Tunnels: a roadway under the ground, with walls, a ceiling and a face at each end.
//!
//! The ground over a tunnel is the ground of the tile. Towards each end, where there is
//! too little of it to cover a ceiling, the roadway runs in a cutting that is open above,
//! and there the ground is taken out.

use crate::basin::{Maker, Site};
use crate::{TerrainTile, TerrainTileError};
use ow_math::hypot;
use ow_math::polygon::holds_point;
use ow_wire::{ByteReader, ByteWriter};

type At = (f64, f64);

/// Corners are stored in steps of this share of a tile's side: a centimetre in the finest.
const STEPS: f64 = 65_536.0;
/// A share of a tile's side that is nothing: less than a step.
const NEARLY: f64 = 1e-6;
/// Heights are stored as whole centimetres.
const CENTIMETRES_PER_METRE: f64 = 100.0;
/// The most sections a tunnel may have.
const MAX_SECTIONS: u64 = 4096;
/// How thick a wall is, and the face over an end of the ceiling, in metres.
const THICK_M: f64 = 0.5;
/// How far the wall of a cutting stands over the ground beside it, in metres, so that
/// nobody walks into it.
const PARAPET_M: f64 = 0.9;
/// How far the outer side of a wall goes into the ground, in metres.
const INTO_M: f64 = 1.5;
/// How far apart the lamps under the ceiling are, in metres, how large each is, along
/// and across, and how far it hangs under the ceiling.
const LAMPS_M: f64 = 12.0;
const LAMP_LONG_M: f64 = 1.6;
const LAMP_WIDE_M: f64 = 0.35;
const LAMP_UNDER_M: f64 = 0.08;
/// The colours of the road's bed, of the walls outside, of the walls, the
/// ceiling and the lamps inside, as linear red, green, blue and alpha.
const BED: [f32; 4] = [0.09, 0.09, 0.085, 1.0];
const CONCRETE: [f32; 4] = [0.4, 0.38, 0.33, 1.0];
const LINING: [f32; 4] = [0.55, 0.53, 0.46, 1.0];
const CEILING: [f32; 4] = [0.27, 0.26, 0.24, 1.0];
const LAMP: [f32; 4] = [1.0, 0.95, 0.85, 1.0];

/// A tunnel cut across: the two feet of its walls, and the ground there.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BoreSection {
    /// The foot of the left wall, looking along the tunnel, as shares of the tile's side
    /// east and north of its south-west corner. It may lie outside the tile.
    pub left: [f64; 2],
    /// The foot of the right wall, in the same way.
    pub right: [f64; 2],
    /// The height of the roadway, in metres above the ellipsoid.
    pub floor_m: f64,
    /// The height of the ground over the left wall and over the right, in metres above
    /// the ellipsoid.
    pub ground_m: [f64; 2],
    /// Whether it is open above from here to the next section.
    pub is_open: bool,
}

impl BoreSection {
    /// How far apart its walls are, in metres, in the tile that holds it.
    pub fn wide_m(&self, tile: &TerrainTile) -> f64 {
        let site = Site::of(tile.id());
        let [left, right] = [self.left, self.right].map(|at| site.at(at[0], at[1]));
        hypot(left.0 - right.0, left.1 - right.1)
    }
}

/// A tunnel.
///
/// A tile holds each that reaches into it, whole. The one that has the left foot of its
/// first section draws it.
#[derive(Debug, Clone, PartialEq)]
pub struct Bore {
    /// How high the ceiling is over the roadway, in metres.
    pub high_m: f64,
    /// Its sections in order, two or more.
    pub sections: Vec<BoreSection>,
}

/// What there is of a tunnel at a place.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct InBore {
    /// The height of the roadway, in metres above the ellipsoid.
    pub floor_m: f64,
    /// The height of the ceiling, in metres above the ellipsoid, or `None` where it is
    /// open above.
    pub ceiling_m: Option<f64>,
}

/// A section in metres from the tile's south-west corner.
#[derive(Clone, Copy)]
struct Cut {
    left: At,
    right: At,
    /// The outer sides of its walls.
    outer: [At; 2],
    of: BoreSection,
}

impl Cut {
    fn new(site: &Site, of: &BoreSection) -> Self {
        let left = site.at(of.left[0], of.left[1]);
        let right = site.at(of.right[0], of.right[1]);
        let across = (left.0 - right.0, left.1 - right.1);
        let share = THICK_M / hypot(across.0, across.1).max(1e-6);
        let out = (across.0 * share, across.1 * share);
        Self {
            left,
            right,
            outer: [
                (left.0 + out.0, left.1 + out.1),
                (right.0 - out.0, right.1 - out.1),
            ],
            of: *of,
        }
    }

    fn middle(&self) -> At {
        (
            (self.left.0 + self.right.0) * 0.5,
            (self.left.1 + self.right.1) * 0.5,
        )
    }

    /// How high the parapet on one side stands: left is 0 and right 1.
    fn top_m(&self, side: usize) -> f64 {
        let ground_m = self.of.ground_m.get(side).copied().unwrap_or_default();
        ground_m.max(self.of.floor_m) + PARAPET_M
    }

    /// How deep the outer side of the wall on one side goes.
    fn low_m(&self, side: usize) -> f64 {
        let ground_m = self.of.ground_m.get(side).copied().unwrap_or_default();
        ground_m.min(self.of.floor_m) - INTO_M
    }

    /// The inner and the outer edge of the wall on one side.
    fn wall(&self, side: usize) -> (At, At) {
        let [left, right] = self.outer;
        if side == 0 {
            (self.left, left)
        } else {
            (self.right, right)
        }
    }
}

impl Bore {
    /// Whether the left foot of its first section lies in the tile that holds it, which
    /// then draws it.
    pub(crate) fn begins_here(&self) -> bool {
        let within = |share: &f64| (0.0..1.0).contains(share);
        self.sections
            .first()
            .is_some_and(|section| section.left.iter().all(within))
    }

    fn cuts(&self, site: &Site) -> Vec<Cut> {
        self.sections.iter().map(|of| Cut::new(site, of)).collect()
    }

    /// What is taken out of the ground, as counter-clockwise triangles in metres from the
    /// tile's south-west corner.
    pub(crate) fn openings(&self, site: &Site) -> Vec<[At; 3]> {
        let mut triangles = Vec::new();
        for pair in self.cuts(site).windows(2) {
            let [near, far] = pair else { continue };
            if !near.of.is_open {
                continue;
            }
            let ([a, b], [d, c]) = (near.outer, far.outer);
            // Left of the way at either end, and right of it.
            triangles.extend([[b, c, d], [b, d, a]]);
        }
        triangles
    }

    /// Where its lamps are, and which way it runs there: each in metres from the tile's
    /// south-west corner, with a height in metres above the ellipsoid.
    pub(crate) fn lamps(&self, site: &Site) -> Vec<(At, f64, At)> {
        let mut lamps = Vec::new();
        // The first is half as far from the end as they are from each other.
        let mut since_m = LAMPS_M * 0.5;
        for pair in self.cuts(site).windows(2) {
            let [near, far] = pair else { continue };
            if near.of.is_open {
                continue;
            }
            let (from, to) = (near.middle(), far.middle());
            let along = (to.0 - from.0, to.1 - from.1);
            let long_m = hypot(along.0, along.1).max(1e-6);
            let mut at_m = LAMPS_M - since_m;
            while at_m < long_m {
                let share = at_m / long_m;
                let floor_m = near.of.floor_m + (far.of.floor_m - near.of.floor_m) * share;
                lamps.push((
                    (from.0 + along.0 * share, from.1 + along.1 * share),
                    floor_m + self.high_m - LAMP_UNDER_M,
                    (along.0 / long_m, along.1 / long_m),
                ));
                at_m += LAMPS_M;
            }
            since_m = long_m - (at_m - LAMPS_M);
        }
        lamps
    }

    /// What there is of it at a place, as shares of the tile's side.
    pub(crate) fn at(&self, site: &Site, u: f64, v: f64) -> Option<InBore> {
        // Whoever asks is hardly ever near it, and to cut it across takes a while.
        let is_beside = |axis: usize, share: f64| {
            let feet = || self.sections.iter().flat_map(|of| [of.left, of.right]);
            let sides = || feet().filter_map(|foot| foot.get(axis).copied());
            sides().all(|side| side > share + NEARLY) || sides().all(|side| side < share - NEARLY)
        };
        if is_beside(0, u) || is_beside(1, v) {
            return None;
        }
        let at = site.at(u, v);
        self.cuts(site).windows(2).find_map(|pair| {
            let [near, far] = pair else { return None };
            if !holds_point(&[near.right, far.right, far.left, near.left], at) {
                return None;
            }
            let (from, to) = (near.middle(), far.middle());
            let along = (to.0 - from.0, to.1 - from.1);
            let square = (along.0 * along.0 + along.1 * along.1).max(1e-9);
            let share = ((at.0 - from.0) * along.0 + (at.1 - from.1) * along.1) / square;
            let floor_m =
                near.of.floor_m + (far.of.floor_m - near.of.floor_m) * share.clamp(0.0, 1.0);
            Some(InBore {
                floor_m,
                ceiling_m: (!near.of.is_open).then_some(floor_m + self.high_m),
            })
        })
    }

    pub(crate) fn write(&self, w: &mut ByteWriter) {
        let centimetres = |metres: f64| (metres * CENTIMETRES_PER_METRE).round() as i64;
        let steps = |share: f64| (share * STEPS).round() as i64;
        w.signed_varint(centimetres(self.high_m));
        w.varint(self.sections.len() as u64);
        for section in &self.sections {
            w.u8(u8::from(section.is_open));
            for share in section.left.iter().chain(&section.right) {
                w.signed_varint(steps(*share));
            }
            for height_m in [section.floor_m, section.ground_m[0], section.ground_m[1]] {
                w.signed_varint(centimetres(height_m));
            }
        }
    }

    pub(crate) fn read(r: &mut ByteReader<'_>) -> Result<Self, TerrainTileError> {
        let high_m = r.signed_varint()? as f64 / CENTIMETRES_PER_METRE;
        let count = r.varint()?;
        if !(2..=MAX_SECTIONS).contains(&count) || high_m <= 0.0 {
            return Err(TerrainTileError::BadBore);
        }
        let mut sections = Vec::with_capacity(count as usize);
        for _ in 0..count {
            let is_open = r.u8()? & 1 != 0;
            let mut shares = [0.0; 4];
            for share in &mut shares {
                *share = r.signed_varint()? as f64 / STEPS;
            }
            let mut heights_m = [0.0; 3];
            for height_m in &mut heights_m {
                *height_m = r.signed_varint()? as f64 / CENTIMETRES_PER_METRE;
            }
            let [a, b, c, d] = shares;
            let [floor_m, left_m, right_m] = heights_m;
            sections.push(BoreSection {
                left: [a, b],
                right: [c, d],
                floor_m,
                ground_m: [left_m, right_m],
                is_open,
            });
        }
        Ok(Self { high_m, sections })
    }
}

/// Adds everything solid of a tunnel.
pub(crate) fn add_bore(maker: &mut Maker<'_>, bore: &Bore, site: &Site) {
    let cuts = bore.cuts(site);
    for pair in cuts.windows(2) {
        let [near, far] = pair else { continue };
        let floors = (near.of.floor_m, far.of.floor_m);
        maker.quad(
            [
                (near.right, floors.0),
                (far.right, floors.1),
                (far.left, floors.1),
                (near.left, floors.0),
            ],
            BED,
        );
        if near.of.is_open {
            for side in 0..2 {
                add_wall(maker, near, far, side);
            }
            continue;
        }
        let ceilings = (floors.0 + bore.high_m, floors.1 + bore.high_m);
        for side in 0..2 {
            let (from, to) = (near.wall(side).0, far.wall(side).0);
            maker.quad(
                turned(
                    [
                        (from, floors.0),
                        (to, floors.1),
                        (to, ceilings.1),
                        (from, ceilings.0),
                    ],
                    side == 1,
                ),
                LINING,
            );
        }
        maker.quad(
            [
                (near.left, ceilings.0),
                (far.left, ceilings.1),
                (far.right, ceilings.1),
                (near.right, ceilings.0),
            ],
            CEILING,
        );
    }
    for (at, height_m, along) in bore.lamps(site) {
        let corner = |ahead_m: f64, left_m: f64| {
            let place = (
                at.0 + along.0 * ahead_m - along.1 * left_m,
                at.1 + along.1 * ahead_m + along.0 * left_m,
            );
            (place, height_m)
        };
        let (long, wide) = (LAMP_LONG_M * 0.5, LAMP_WIDE_M * 0.5);
        maker.quad(
            [
                corner(-long, wide),
                corner(long, wide),
                corner(long, -wide),
                corner(-long, -wide),
            ],
            LAMP,
        );
    }
    // The face over each end of the ceiling, and the ends of the walls.
    for (index, pair) in cuts.windows(2).enumerate() {
        let [near, far] = pair else { continue };
        if near.of.is_open {
            continue;
        }
        let is_open = |index: Option<usize>| {
            index
                .and_then(|index| cuts.get(index))
                .is_none_or(|cut| cut.of.is_open)
        };
        if is_open(index.checked_sub(1)) {
            add_face(maker, near, far, bore.high_m, true);
        }
        if index + 2 >= cuts.len() || far.of.is_open {
            add_face(maker, far, near, bore.high_m, false);
        }
    }
    if let (Some(first), Some(last)) = (cuts.first(), cuts.last()) {
        add_end(maker, first, true);
        add_end(maker, last, false);
    }
}

/// The same four corners seen from the other side, if `turn`.
fn turned([a, b, c, d]: [(At, f64); 4], turn: bool) -> [(At, f64); 4] {
    if turn { [b, a, d, c] } else { [a, b, c, d] }
}

/// Adds the wall on one side of a cutting: inside, on top and outside.
fn add_wall(maker: &mut Maker<'_>, near: &Cut, far: &Cut, side: usize) {
    let ((a, a_out), (b, b_out)) = (near.wall(side), far.wall(side));
    let (top, low) = (
        (near.top_m(side), far.top_m(side)),
        (near.low_m(side), far.low_m(side)),
    );
    let turn = side == 1;
    let floors = (near.of.floor_m, far.of.floor_m);
    let inside = [(a, floors.0), (b, floors.1), (b, top.1), (a, top.0)];
    let over = [(a, top.0), (b, top.1), (b_out, top.1), (a_out, top.0)];
    let outside = [
        (b_out, low.1),
        (a_out, low.0),
        (a_out, top.0),
        (b_out, top.1),
    ];
    for corners in [inside, over, outside] {
        maker.quad(turned(corners, turn), CONCRETE);
    }
}

/// Adds the end of both walls of a cutting. `is_first` is whether the way goes on from
/// here, and does not end here.
fn add_end(maker: &mut Maker<'_>, cut: &Cut, is_first: bool) {
    for side in 0..2 {
        let ((inner, outer), top_m, low_m) = (cut.wall(side), cut.top_m(side), cut.low_m(side));
        let corners = [
            (outer, low_m),
            (inner, low_m),
            (inner, top_m),
            (outer, top_m),
        ];
        maker.quad(turned(corners, (side == 1) == is_first), CONCRETE);
    }
}

/// Adds the face over an end of the ceiling at `at`, which goes so far back towards
/// `inward` as it is thick. `is_first` is whether the way goes in here.
fn add_face(maker: &mut Maker<'_>, at: &Cut, inward: &Cut, high_m: f64, is_first: bool) {
    let (from, to) = (at.middle(), inward.middle());
    let along = (to.0 - from.0, to.1 - from.1);
    let share = THICK_M / hypot(along.0, along.1).max(1e-6);
    let back = |place: At| (place.0 + along.0 * share, place.1 + along.1 * share);
    let top_m = at.top_m(0).max(at.top_m(1));
    let ceiling_m = at.of.floor_m + high_m;
    let [left, right] = at.outer;
    // The face over the ceiling, and beside it as high as the walls inside.
    for (one, other, low_m) in [
        (at.left, at.right, ceiling_m),
        (left, at.left, at.of.floor_m),
        (at.right, right, at.of.floor_m),
    ] {
        maker.quad(
            turned(
                [(one, low_m), (other, low_m), (other, top_m), (one, top_m)],
                !is_first,
            ),
            CONCRETE,
        );
    }
    let low_m = at.low_m(0).min(at.low_m(1));
    let behind = [
        (back(right), low_m.max(ceiling_m)),
        (back(left), low_m.max(ceiling_m)),
        (back(left), top_m),
        (back(right), top_m),
    ];
    maker.quad(turned(behind, !is_first), CONCRETE);
    let over = [
        (left, top_m),
        (right, top_m),
        (back(right), top_m),
        (back(left), top_m),
    ];
    maker.quad(turned(over, !is_first), CONCRETE);
    for (place, turn) in [(left, false), (right, true)] {
        let side = [
            (back(place), ceiling_m),
            (place, ceiling_m),
            (place, top_m),
            (back(place), top_m),
        ];
        maker.quad(turned(side, turn != !is_first), CONCRETE);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{build_basin_mesh, build_mesh};
    use ow_geo::TileId;
    use ow_math::DVec3;

    /// A tile of level ground 20 m high, with a tunnel 60 m long to the east under it,
    /// 10 m wide with its floor at 12 m, whose first and last 10 m are open.
    fn with_bore() -> (TerrainTile, Site) {
        let id = TileId::containing(16, 0.5935, -2.0682);
        let site = Site::of(id);
        let [_, _, wide_m, high_m] = site.reach();
        let sections = (0..7)
            .map(|step| {
                let east = (100.0 + 10.0 * f64::from(step)) / wide_m;
                BoreSection {
                    left: [east, 210.0 / high_m],
                    right: [east, 200.0 / high_m],
                    floor_m: 12.0,
                    ground_m: [20.0; 2],
                    is_open: step == 0 || step >= 5,
                }
            })
            .collect();
        let bore = Bore {
            high_m: 5.0,
            sections,
        };
        let tile = TerrainTile::flat(id, 65, 20.0)
            .unwrap()
            .with_bores(vec![bore]);
        (tile, site)
    }

    /// How far down from 100 m over a place each thing that faces up is, and how far each
    /// that faces down, as heights in metres.
    fn over_and_under(tile: &TerrainTile, site: &Site, at: At) -> (Vec<f64>, Vec<f64>) {
        let foot = site.place(at, 0.0).to_ecef();
        let up = (site.place(at, 100.0).to_ecef() - foot) / 100.0;
        let mut found = (Vec::new(), Vec::new());
        let ground = build_mesh(tile, 0.0, 1.0);
        let solid = build_basin_mesh(tile).unwrap();
        for (center, positions, indices) in [
            (ground.center, &ground.positions, &ground.indices),
            (solid.center, &solid.solid.positions, &solid.solid.indices),
        ] {
            for corners in indices.as_chunks::<3>().0 {
                let [a, b, c] = corners.map(|index| {
                    let [x, y, z] = positions[index as usize].map(f64::from);
                    center + DVec3::new(x, y, z) - foot
                });
                let normal = (b - a).cross(c - a);
                let facing = normal.dot(up);
                if facing.abs() < 1e-6 {
                    continue;
                }
                let height_m = a.dot(normal) / facing;
                let hit = up * height_m;
                let inside = [(a, b), (b, c), (c, a)]
                    .iter()
                    .all(|(p, q)| (*q - *p).cross(hit - *p).dot(normal) >= 0.0);
                if inside && facing > 0.0 {
                    found.0.push(height_m);
                } else if inside {
                    found.1.push(height_m);
                }
            }
        }
        found.0.sort_by(f64::total_cmp);
        found
    }

    fn near(found: &[f64], wanted: &[f64]) -> bool {
        found.len() == wanted.len() && found.iter().zip(wanted).all(|(a, b)| (a - b).abs() < 0.05)
    }

    #[test]
    fn a_tunnel_reads_back_and_a_tile_without_one_is_as_it_was() {
        let (tile, _) = with_bore();
        let bytes = tile.encode();
        let read = TerrainTile::decode(&bytes).unwrap();
        assert_eq!(read.bores()[0].sections.len(), 7);
        assert!(
            (read.bores()[0].sections[3].left[0] - tile.bores()[0].sections[3].left[0]).abs()
                < 1e-4
        );
        assert_eq!(read, TerrainTile::decode(&read.encode()).unwrap());
        assert!(TerrainTile::decode(&bytes[..bytes.len() - 1]).is_err());
        assert_eq!(tile.with_bores(Vec::new()).encode()[4], 1);
    }

    #[test]
    fn the_ground_goes_on_over_a_tunnel_and_is_open_over_its_ends() {
        let (tile, site) = with_bore();
        let (over, under) = over_and_under(&tile, &site, (133.3, 204.4));
        assert!(near(&over, &[12.0, 20.0]), "{over:?}");
        assert!(near(&under, &[17.0]), "{under:?}");
        // Four of 10 m from the first end of the ceiling to the other, with three lamps.
        let lamps = tile.tunnel_lamps();
        assert_eq!(lamps.len(), 3);
        let first = site.place((116.0, 205.0), 16.92).to_ecef();
        assert!(lamps[0].distance(first) < 0.1);
        let (over, under) = over_and_under(&tile, &site, (105.3, 204.4));
        assert!(
            near(&over, &[12.0]) && under.is_empty(),
            "{over:?} {under:?}"
        );
        // The walls of the open part stand over the ground.
        for north in [199.7, 210.3] {
            let (over, _) = over_and_under(&tile, &site, (105.3, north));
            assert!(near(&over, &[20.9]), "{over:?}");
        }
        let (over, _) = over_and_under(&tile, &site, (133.3, 211.5));
        assert!(near(&over, &[20.0]), "{over:?}");
    }

    #[test]
    fn a_place_in_a_tunnel_knows_its_floor_and_its_ceiling() {
        let (tile, site) = with_bore();
        let [_, _, wide_m, high_m] = site.reach();
        let at = |east: f64, north: f64| tile.bore_at(east / wide_m, north / high_m);
        let inside = at(133.0, 205.0).unwrap();
        assert!((inside.floor_m - 12.0).abs() < 1e-6);
        assert!(inside.ceiling_m.is_some_and(|m| (m - 17.0).abs() < 1e-6));
        assert_eq!(at(105.0, 205.0).unwrap().ceiling_m, None);
        assert!(at(133.0, 212.0).is_none() && at(90.0, 205.0).is_none());
    }

    #[test]
    fn every_wall_faces_the_side_it_is_seen_from() {
        let (tile, site) = with_bore();
        let solid = build_basin_mesh(&tile).unwrap();
        let foot = site.place((130.0, 205.0), 0.0).to_ecef();
        let north = (site.place((130.0, 206.0), 0.0).to_ecef() - foot).normalize_or(DVec3::Z);
        let up = (site.place((130.0, 205.0), 1.0).to_ecef() - foot).normalize_or(DVec3::Z);
        for (position, normal) in solid.solid.positions.iter().zip(&solid.solid.normals) {
            let [x, y, z] = position.map(f64::from);
            let at = solid.center + DVec3::new(x, y, z) - foot;
            let [x, y, z] = normal.map(f64::from);
            let normal = DVec3::new(x, y, z);
            let off_m = at.dot(north);
            // The inner sides face the middle, and the outer sides away from it.
            if normal.dot(up).abs() < 0.1 && normal.dot(north).abs() > 0.9 {
                let is_inner = off_m.abs() < 5.1;
                assert_eq!(normal.dot(north) * off_m < 0.0, is_inner, "{off_m}");
            }
        }
    }
}
