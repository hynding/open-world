//! Cutting the openings of pools, ponds, cuttings and caves out of the ground.

use crate::basin::Site;
use crate::{TerrainMesh, TerrainTile};
use ow_math::polygon::{signed_area_m2, triangulate};
use std::collections::HashMap;

/// A place in metres east and north of the south-west corner of a tile.
type At = (f64, f64);

/// Pieces smaller than this are left out, in square metres.
const LEAST_M2: f64 = 1e-5;

/// How far `p` is to the left of the way from `a` to `b`, times the length of that.
fn left_of(p: At, a: At, b: At) -> f64 {
    (b.0 - a.0) * (p.1 - a.1) - (b.1 - a.1) * (p.0 - a.0)
}

/// The part of a convex polygon to the left of the way from `a` to `b`, or to the right
/// of it if `sign` is -1.
pub(crate) fn half(polygon: &[At], a: At, b: At, sign: f64) -> Vec<At> {
    let mut kept = Vec::with_capacity(polygon.len() + 1);
    let Some(mut from) = polygon.last().copied() else {
        return kept;
    };
    let mut was = left_of(from, a, b) * sign;
    for to in polygon.iter().copied() {
        let is = left_of(to, a, b) * sign;
        if (was < 0.0) != (is < 0.0) {
            let share = was / (was - is);
            kept.push((
                from.0 + (to.0 - from.0) * share,
                from.1 + (to.1 - from.1) * share,
            ));
        }
        if is >= 0.0 {
            kept.push(to);
        }
        (from, was) = (to, is);
    }
    kept
}

/// What is left of a convex polygon outside a triangle, both counter-clockwise, as convex
/// polygons.
fn outside(polygon: Vec<At>, triangle: &[At; 3], left: &mut Vec<Vec<At>>) {
    let [a, b, c] = *triangle;
    let mut within = polygon;
    let mut pieces = Vec::new();
    for (from, to) in [(a, b), (b, c), (c, a)] {
        let beyond = half(&within, from, to, -1.0);
        if signed_area_m2(&beyond) > LEAST_M2 {
            pieces.push(beyond);
        }
        within = half(&within, from, to, 1.0);
        if signed_area_m2(&within) <= LEAST_M2 {
            break;
        }
    }
    left.extend(pieces);
}

/// The least and the most of some places, east and north.
pub(crate) fn reach(places: &[At]) -> [f64; 4] {
    places.iter().fold(
        [
            f64::INFINITY,
            f64::INFINITY,
            f64::NEG_INFINITY,
            f64::NEG_INFINITY,
        ],
        |[west, south, east, north], at| {
            [
                west.min(at.0),
                south.min(at.1),
                east.max(at.0),
                north.max(at.1),
            ]
        },
    )
}

fn apart(a: &[f64; 4], b: &[f64; 4]) -> bool {
    a[0] > b[2] || b[0] > a[2] || a[1] > b[3] || b[1] > a[3]
}

/// Takes the ground out of a tile's mesh where its pools and ponds are and where the ends
/// of its tunnels are open above, and where it runs through a cave. What is left of a
/// triangle lies as the triangle did.
pub(crate) fn cut_openings(mesh: &mut TerrainMesh, tile: &TerrainTile) {
    if tile.basins().is_empty() && tile.bores().is_empty() && tile.caves().is_empty() {
        return;
    }
    let site = Site::of(tile.id());
    let mut openings: Vec<([At; 3], [f64; 4])> = Vec::new();
    for basin in tile.basins() {
        let outline = basin.opening(&site);
        let corner = |index: usize| outline.get(index).copied().unwrap_or_default();
        for triangle in triangulate(&outline) {
            let corners = triangle.map(corner);
            if signed_area_m2(&corners) > LEAST_M2 {
                openings.push((corners, reach(&corners)));
            }
        }
    }
    let whole = site.reach();
    let bores = tile.bores().iter().flat_map(|bore| bore.openings(&site));
    let caves = tile.caves().iter();
    for corners in bores.chain(caves.flat_map(|cave| cave.openings(&site, tile))) {
        if signed_area_m2(&corners) > LEAST_M2 {
            openings.push((corners, reach(&corners)));
        }
    }
    openings.retain(|(_, extent)| !apart(extent, &whole));
    let mut indices = Vec::with_capacity(mesh.indices.len());
    let mut made: HashMap<[u64; 2], u32> = HashMap::new();
    for triangle in std::mem::take(&mut mesh.indices).as_chunks::<3>().0 {
        let corners = triangle.map(|index| {
            let [u, v] = mesh.uvs.get(index as usize).copied().unwrap_or_default();
            site.at(f64::from(u), 1.0 - f64::from(v))
        });
        let extent = reach(&corners);
        let mut pieces = vec![corners.to_vec()];
        let mut is_cut = false;
        for (opening, _) in openings.iter().filter(|(_, other)| !apart(other, &extent)) {
            let before = std::mem::take(&mut pieces);
            for piece in before {
                if apart(&reach(&piece), &reach(opening)) {
                    pieces.push(piece);
                    continue;
                }
                is_cut = true;
                outside(piece, opening, &mut pieces);
            }
        }
        if !is_cut {
            indices.extend(triangle);
            continue;
        }
        for piece in pieces {
            let ends: Vec<u32> = piece
                .iter()
                .map(|at| {
                    let known = corners
                        .iter()
                        .zip(triangle)
                        .find(|(corner, _)| *corner == at);
                    if let Some((_, index)) = known {
                        return *index;
                    }
                    *made
                        .entry([at.0.to_bits(), at.1.to_bits()])
                        .or_insert_with(|| mesh.push_within(triangle, &corners, *at))
                })
                .collect();
            let Some((first, rest)) = ends.split_first() else {
                continue;
            };
            for pair in rest.windows(2) {
                if let [second, third] = pair {
                    indices.extend([*first, *second, *third]);
                }
            }
        }
    }
    mesh.indices = indices;
}

impl TerrainMesh {
    /// Adds a vertex in a triangle, whose corners are given as places too, and returns its
    /// number.
    fn push_within(&mut self, triangle: &[u32; 3], corners: &[At; 3], at: At) -> u32 {
        let [a, b, c] = *corners;
        let whole = left_of(c, a, b);
        let shares = [
            left_of(at, b, c) / whole,
            left_of(at, c, a) / whole,
            left_of(at, a, b) / whole,
        ];
        fn mix<const N: usize>(
            all: &[[f32; N]],
            triangle: &[u32; 3],
            shares: [f64; 3],
        ) -> [f32; N] {
            let mut sum = [0.0; N];
            for (index, share) in triangle.iter().zip(shares) {
                let from = all.get(*index as usize).copied().unwrap_or([0.0; N]);
                for (part, of) in sum.iter_mut().zip(from) {
                    *part += of * share as f32;
                }
            }
            sum
        }
        let number = self.positions.len() as u32;
        let position = mix(&self.positions, triangle, shares);
        let normal = mix(&self.normals, triangle, shares);
        let uv = mix(&self.uvs, triangle, shares);
        self.positions.push(position);
        self.normals.push(normal);
        self.uvs.push(uv);
        number
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_triangle_is_taken_out_of_a_square() {
        let square = vec![(0.0, 0.0), (4.0, 0.0), (4.0, 4.0), (0.0, 4.0)];
        let whole = signed_area_m2(&square);
        // Within it, across a corner, over all of it, and beside it.
        for (triangle, taken) in [
            ([(1.0, 1.0), (3.0, 1.0), (1.0, 3.0)], 2.0),
            ([(-1.0, -1.0), (2.0, -1.0), (-1.0, 2.0)], 0.5),
            ([(-9.0, -9.0), (30.0, -9.0), (-9.0, 30.0)], 16.0),
            ([(5.0, 5.0), (6.0, 5.0), (5.0, 6.0)], 0.0),
        ] {
            let mut left = Vec::new();
            outside(square.clone(), &triangle, &mut left);
            let area: f64 = left.iter().map(|piece| signed_area_m2(piece)).sum();
            assert!((area - (whole - taken)).abs() < 1e-6, "{area} {taken}");
        }
    }
}
