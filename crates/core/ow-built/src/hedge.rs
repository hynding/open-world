//! What grows along the fronts of houses: clipped hedges and round shrubs, for whoever is
//! near enough to see them.
//!
//! The map knows only the few hedges somebody has drawn, so these are ours. They are not
//! solid, and everybody who holds the same tile sees the same ones.

use crate::entrance::{Streets, corners_of, front_of};
use crate::leaves::{SOLID_UV, leaf_uv};
use crate::mesh::{BuiltMesh, Site, linear, variation};
use crate::paint::{PAINT_FROM_LEVEL, Plan};
use crate::tile::{Building, BuiltTile, Roof};
use ow_math::{DVec3, SeededRng};
use std::collections::BTreeSet;
use std::f64::consts::{FRAC_PI_2, TAU};

/// The shares of buildings that have a hedge and that have shrubs; the rest have neither.
const WITH_HEDGE: f64 = 0.3;
const WITH_SHRUBS: f64 = 0.45;
/// How much room is left beside a door and at the end of a wall, in metres.
const CLEAR_M: f64 = 0.6;
/// The shortest hedge, how long one bush of it is and how thick it is, in metres.
const LEAST_M: f64 = 1.2;
const BUSH_M: f64 = 1.1;
const THICK_M: f64 = 0.55;
/// How far from the wall anything stands, how far the street has to be from the wall, and the
/// most the ground may rise or fall to there, in metres.
const FROM_WALL_M: f64 = 0.25;
const STREET_BEYOND_M: f64 = 8.0;
const LEVEL_WITHIN_M: f64 = 1.6;
/// The least and the most a hedge and a shrub are high, in metres, and how deep each goes
/// into the ground for where that falls away.
const HEDGE_HIGH_M: (f64, f64) = (0.6, 1.2);
const SHRUB_HIGH_M: (f64, f64) = (0.45, 1.1);
const SUNK_M: f64 = 0.8;
/// The most plants before one building.
const MOST: usize = 14;
/// How many sides a shrub has, and how much a corner is moved in or out at most, as a share.
const SIDES: usize = 6;
const LUMPY: f64 = 0.2;
/// How much brighter leaves are than their colour, for their picture takes as much away, and
/// how dark they are at the foot.
const LEAF_LIFT: f64 = 1.7;
const FOOT_TONE: f64 = 0.6;
/// Colours of leaves, and of shrubs in flower, as sRGB.
const LEAVES: [[u8; 3]; 4] = [[58, 92, 44], [76, 104, 50], [48, 80, 46], [92, 106, 66]];
const FLOWERS: [[u8; 3]; 4] = [
    [176, 54, 108],
    [206, 120, 60],
    [150, 112, 176],
    [222, 214, 196],
];
const FLOWERS_ONE_IN: usize = 5;

/// The hedges and shrubs along the fronts of a tile's buildings that nobody trades in. Its
/// texture coordinates are those of [`leaf_picture`](crate::leaf_picture). A tile that is only
/// seen from far off has none.
pub fn hedges_mesh(tile: &BuiltTile) -> BuiltMesh {
    let mut mesh = BuiltMesh::new(tile);
    if tile.id.level < PAINT_FROM_LEVEL {
        return mesh;
    }
    let Some(streets) = Streets::of(tile) else {
        return mesh;
    };
    let trades: BTreeSet<u32> = tile.places.iter().map(|place| place.building).collect();
    for (index, building) in (0_u32..).zip(&tile.buildings) {
        if building.roof != Roof::Deck && !trades.contains(&index) {
            plant(&mut mesh, &streets, building);
        }
    }
    mesh.uvs.resize(mesh.positions.len(), SOLID_UV);
    // They are clipped and stiff: the wind that bends trees leaves them be.
    for color in &mut mesh.colors {
        color[3] = 0.0;
    }
    mesh
}

/// Something that grows before a wall.
struct Bed<'a> {
    mesh: &'a mut BuiltMesh,
    site: Site,
    from: Plan,
    along: Plan,
    out: Plan,
}

fn plant(mesh: &mut BuiltMesh, streets: &Streets, building: &Building) {
    let Some(first) = building.footprint.first().copied() else {
        return;
    };
    let mut rng = SeededRng::new((f64::from(variation(first)) * 7e9) as u64);
    let draw = rng.next_f64();
    if draw >= WITH_HEDGE + WITH_SHRUBS {
        return;
    }
    let base_m = f64::from(building.base_m);
    let site = Site::at(first, base_m);
    let Some((wall, taken)) = front_of(streets, building, &corners_of(building, &site)) else {
        return;
    };
    let (street_m, height_m) = wall.road_m;
    if street_m < STREET_BEYOND_M || (height_m - base_m).abs() > LEVEL_WITHIN_M {
        return;
    }
    let mut bed = Bed {
        mesh,
        site,
        from: wall.from,
        along: wall.along,
        out: wall.out,
    };
    let is_free = |from: f64, to: f64| {
        from >= CLEAR_M
            && to <= wall.length_m - CLEAR_M
            && taken
                .iter()
                .all(|(start, end)| to < start - CLEAR_M || from > end + CLEAR_M)
    };
    let color = LEAVES[rng.index(LEAVES.len())];
    if draw < WITH_HEDGE {
        let high_m = rng.range(HEDGE_HIGH_M.0, HEDGE_HIGH_M.1);
        let mut from = CLEAR_M;
        let mut planted = 0;
        while from < wall.length_m && planted < MOST {
            // As far as it goes to the next door.
            let mut to = from;
            while is_free(from, to + BUSH_M) && planted < MOST {
                to += BUSH_M;
                planted += 1;
            }
            if to - from >= LEAST_M {
                bed.hedge((from, to), high_m, color);
            }
            from = to + BUSH_M * 0.5;
        }
        return;
    }
    let mut at = CLEAR_M;
    for _ in 0..MOST {
        let high_m = rng.range(SHRUB_HIGH_M.0, SHRUB_HIGH_M.1);
        let wide_m = high_m * rng.range(0.9, 1.3);
        at += wide_m * 0.5 + rng.range(0.0, 0.9);
        if is_free(at - wide_m * 0.5, at + wide_m * 0.5) {
            let color = if rng.index(FLOWERS_ONE_IN) == 0 {
                FLOWERS[rng.index(FLOWERS.len())]
            } else {
                color
            };
            bed.shrub(at, (wide_m, high_m), color, &mut rng);
        }
        at += wide_m * 0.5;
    }
}

impl Bed<'_> {
    /// A place so far along the wall, out from it and above its foot, in metres.
    fn at(&self, along_m: f64, out_m: f64, up_m: f64) -> DVec3 {
        self.site.world(
            self.from.0 + self.along.0 * along_m + self.out.0 * out_m,
            self.from.1 + self.along.1 * along_m + self.out.1 * out_m,
            up_m,
        )
    }

    fn vertex(&mut self, at: DVec3, normal: DVec3, color: [f32; 4], uv: [f32; 2]) -> Option<u32> {
        let vertex = self.mesh.vertex(at, normal, color)?;
        self.mesh.uvs.resize(vertex as usize, SOLID_UV);
        self.mesh.uvs.push(uv);
        Some(vertex)
    }

    /// A clipped hedge from one place along the wall to another.
    fn hedge(&mut self, (from, to): (f64, f64), high_m: f64, color: [u8; 3]) {
        let (near, far) = (FROM_WALL_M, FROM_WALL_M + THICK_M);
        let (dark, bright) = (
            linear(color, (LEAF_LIFT * FOOT_TONE) as f32),
            linear(color, LEAF_LIFT as f32),
        );
        let down = (high_m + SUNK_M) / BUSH_M;
        let face = |bed: &mut Self, corners: [DVec3; 4], tones: [[f32; 4]; 4], down: f64| {
            let normal = (corners[1] - corners[0]).cross(corners[3] - corners[0]);
            let uvs = [
                leaf_uv(0.0, down),
                leaf_uv(1.0, down),
                leaf_uv(1.0, 0.0),
                leaf_uv(0.0, 0.0),
            ];
            let mut ring = [None; 4];
            for (index, slot) in ring.iter_mut().enumerate() {
                *slot = bed.vertex(corners[index], normal, tones[index], uvs[index]);
            }
            let [a, b, c, d] = ring;
            bed.mesh.join([a, b, c]);
            bed.mesh.join([a, c, d]);
        };
        let upright = [dark, dark, bright, bright];
        let low = -SUNK_M;
        let count = ((to - from) / BUSH_M).round().max(1.0) as u32;
        let step = (to - from) / f64::from(count);
        for bush in 0..count {
            let (start, end) = (
                from + step * f64::from(bush),
                from + step * f64::from(bush + 1),
            );
            // Corners run counter-clockwise round the building, so its wall goes from left
            // to right for whoever looks at it.
            let front = [
                self.at(start, far, low),
                self.at(end, far, low),
                self.at(end, far, high_m),
                self.at(start, far, high_m),
            ];
            face(self, front, upright, down);
            let top = [
                self.at(start, far, high_m),
                self.at(end, far, high_m),
                self.at(end, near, high_m),
                self.at(start, near, high_m),
            ];
            face(self, top, [bright; 4], THICK_M / BUSH_M);
        }
        for (at, [a, b]) in [(from, [near, far]), (to, [far, near])] {
            let end = [
                self.at(at, a, low),
                self.at(at, b, low),
                self.at(at, b, high_m),
                self.at(at, a, high_m),
            ];
            face(self, end, upright, down);
        }
    }

    /// A round shrub so far along the wall.
    fn shrub(
        &mut self,
        along_m: f64,
        (wide_m, high_m): (f64, f64),
        color: [u8; 3],
        rng: &mut SeededRng,
    ) {
        let half = wide_m * 0.5;
        let out_m = FROM_WALL_M + half;
        let turn = rng.range(0.0, TAU);
        let middle = self.at(along_m, out_m, 0.0);
        // Two rings and a top; what is under the ground is left out.
        let mut rings: Vec<Vec<Option<u32>>> = Vec::new();
        for (ring, tilt) in [-0.25, 0.4].into_iter().enumerate() {
            let (up, out) = (tilt * FRAC_PI_2).sin_cos();
            let tone = if ring == 0 { FOOT_TONE } else { 0.9 };
            let color = linear(color, (LEAF_LIFT * tone) as f32);
            let row = (0..SIDES)
                .map(|side| {
                    let angle = turn + TAU * (side as f64 + ring as f64 * 0.5) / SIDES as f64;
                    let (sin, cos) = angle.sin_cos();
                    let bump = 1.0 + rng.range(-LUMPY, LUMPY);
                    let up_m = if ring == 0 {
                        -SUNK_M
                    } else {
                        high_m * (0.45 + 0.4 * up)
                    };
                    let at = self.at(
                        along_m + cos * out * half * bump,
                        // Clockwise, for out is to the right of along.
                        out_m - sin * out * half * bump,
                        up_m,
                    );
                    let normal = at - middle;
                    self.vertex(
                        at,
                        normal,
                        color,
                        leaf_uv((side % 2) as f64, 1.0 - 0.6 * ring as f64),
                    )
                })
                .collect();
            rings.push(row);
        }
        let top = self.at(along_m, out_m, high_m);
        let bright = linear(color, (LEAF_LIFT * 1.15) as f32);
        let top = self.vertex(top, top - middle, bright, leaf_uv(0.5, 0.0));
        let [low, high] = &rings[..] else {
            return;
        };
        let pick = |ring: &[Option<u32>], side: usize| ring.get(side % SIDES).copied().flatten();
        for side in 0..SIDES {
            let (a, b) = (pick(low, side), pick(low, side + 1));
            let (c, d) = (pick(high, side + 1), pick(high, side));
            self.mesh.join([a, b, c]);
            self.mesh.join([a, c, d]);
            self.mesh.join([d, c, top]);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tile::tests::sample;
    use ow_math::Vec3;

    /// Streets of houses 10 m north of a street, each a little east of the last, so that they
    /// differ.
    fn plants() -> Vec<BuiltMesh> {
        (0..40)
            .map(|index| {
                let mut tile = sample();
                tile.places.clear();
                for building in &mut tile.buildings {
                    for corner in &mut building.footprint {
                        corner.longitude_deg += f64::from(index) * 1e-6;
                    }
                }
                hedges_mesh(&tile)
            })
            .collect()
    }

    #[test]
    fn many_houses_have_a_hedge_or_shrubs_and_some_have_none() {
        let all = plants();
        let bare = all.iter().filter(|mesh| mesh.is_empty()).count();
        assert!((3..25).contains(&bare), "{bare} of 40 have none");
        assert_eq!(all, plants());
        for mesh in all.iter().filter(|mesh| !mesh.is_empty()) {
            assert!(mesh.triangle_count() < 400, "{}", mesh.triangle_count());
            assert_eq!(mesh.uvs.len(), mesh.positions.len());
            let at = |i: u32| Vec3::from_array(mesh.positions[i as usize]);
            for face in mesh.indices.as_chunks::<3>().0 {
                let [a, b, c] = face.map(at);
                let normals = face.map(|i| Vec3::from_array(mesh.normals[i as usize]));
                let normal = normals[0] + normals[1] + normals[2];
                assert!((b - a).cross(c - a).dot(normal) > 0.0, "it faces inwards");
            }
        }
    }

    #[test]
    fn a_shop_and_a_tile_far_off_have_none() {
        assert!(hedges_mesh(&sample()).is_empty());
        let mut far = sample();
        far.places.clear();
        far.id.level = PAINT_FROM_LEVEL - 1;
        assert!(hedges_mesh(&far).is_empty());
    }
}
