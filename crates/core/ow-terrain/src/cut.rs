//! Cutting the openings of pools, ponds, cuttings and caves out of the ground.

use crate::basin::Site;
use crate::{TerrainMesh, TerrainTile};
use ow_math::polygon::{holds_point, signed_area_m2, triangulate};

/// A place in metres east and north of the south-west corner of a tile.
type At = (f64, f64);

/// Pieces smaller than this are left out, in square metres.
const LEAST_M2: f64 = 1e-5;

/// How far what is left of the ground is drawn over its edges, in metres. Where a piece ends in
/// the middle of the edge of another, a graphics card's rounding would leave a crack as thin as a
/// hair, through which the sky is seen. The ground is mostly looked at along its slope, so half a
/// millimetre is not enough.
const OVERLAP_M: f64 = 0.01;
/// How far a sharp corner is moved for that at the most, as a multiple of it.
const SHARPEST: f64 = 4.0;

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

/// A counter-clockwise convex polygon with each side moved outwards a little.
fn grown(polygon: &[At]) -> Vec<At> {
    let out = |from: At, to: At| {
        let way = (to.0 - from.0, to.1 - from.1);
        let long = way.0.hypot(way.1).max(1e-9);
        (way.1 / long, -way.0 / long)
    };
    let before = polygon.iter().cycle().skip(polygon.len().max(1) - 1);
    let after = polygon.iter().cycle().skip(1);
    before
        .zip(polygon)
        .zip(after)
        .map(|((before, at), after)| {
            let (one, two) = (out(*before, *at), out(*at, *after));
            let (east, north) = (one.0 + two.0, one.1 + two.1);
            let open = 1.0 + one.0 * two.0 + one.1 * two.1;
            let much = OVERLAP_M / open.max(1.0 / SHARPEST);
            (at.0 + east * much, at.1 + north * much)
        })
        .collect()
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
            let ends: Vec<u32> = grown(&piece)
                .into_iter()
                .map(|at| mesh.push_within(triangle, &corners, at))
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

/// What is left of a mesh out of which something was cut.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Cut {
    /// The triangles that are left, three numbers of vertices each.
    pub indices: Vec<u32>,
    /// The vertices to add after those there are, in their order: the three vertices each lies
    /// between, and the share of each of them, which add up to 1.
    pub added: Vec<([u32; 3], [f32; 3])>,
}

/// Cuts an opening out of a mesh whose vertices lie at `places`, in metres east and north of
/// some point, however high they are. The opening is a simple polygon, counter-clockwise from
/// above. `None` when none of the mesh is in it.
pub fn cut_out(places: &[(f64, f64)], indices: &[u32], opening: &[(f64, f64)]) -> Option<Cut> {
    let corner = |index: usize| opening.get(index).copied().unwrap_or_default();
    let parts: Vec<([At; 3], [f64; 4])> = triangulate(opening)
        .into_iter()
        .map(|triangle| triangle.map(corner))
        .filter(|corners| signed_area_m2(corners) > LEAST_M2)
        .map(|corners| (corners, reach(&corners)))
        .collect();
    let whole = reach(opening);
    let mut cut = Cut::default();
    let mut is_cut = false;
    for triangle in indices.as_chunks::<3>().0 {
        let at = |index: u32| places.get(index as usize).copied().unwrap_or_default();
        let corners = triangle.map(at);
        let extent = reach(&corners);
        if apart(&extent, &whole) {
            cut.indices.extend(triangle);
            continue;
        }
        let area_m2 = signed_area_m2(&corners);
        if area_m2.abs() <= LEAST_M2 {
            // What stands upright goes as a whole, or not at all.
            let middle = corners.iter().fold((0.0, 0.0), |sum: At, at| {
                (sum.0 + at.0 / 3.0, sum.1 + at.1 / 3.0)
            });
            if holds_point(opening, middle) {
                is_cut = true;
            } else {
                cut.indices.extend(triangle);
            }
            continue;
        }
        // What faces down goes round the other way.
        let is_turned = area_m2 < 0.0;
        let [a, b, c] = corners;
        let mut pieces = vec![if is_turned {
            vec![a, c, b]
        } else {
            vec![a, b, c]
        }];
        let mut is_whole = true;
        for (part, _) in parts.iter().filter(|(_, other)| !apart(other, &extent)) {
            for piece in std::mem::take(&mut pieces) {
                if apart(&reach(&piece), &reach(part)) {
                    pieces.push(piece);
                    continue;
                }
                let area_m2 = signed_area_m2(&piece);
                let before = pieces.len();
                outside(piece.clone(), part, &mut pieces);
                let left_m2: f64 = pieces
                    .iter()
                    .skip(before)
                    .map(|piece| signed_area_m2(piece))
                    .sum();
                if area_m2 - left_m2 <= LEAST_M2 {
                    // They only touch.
                    pieces.truncate(before);
                    pieces.push(piece);
                } else {
                    is_whole = false;
                }
            }
        }
        if is_whole {
            cut.indices.extend(triangle);
            continue;
        }
        is_cut = true;
        let double_m2 = left_of(c, a, b);
        for piece in pieces {
            let first = (places.len() + cut.added.len()) as u32;
            let ends = grown(&piece);
            for at in &ends {
                let shares = [
                    left_of(*at, b, c) / double_m2,
                    left_of(*at, c, a) / double_m2,
                    left_of(*at, a, b) / double_m2,
                ];
                cut.added
                    .push((*triangle, shares.map(|share| share as f32)));
            }
            for next in 1..(ends.len() as u32).saturating_sub(1) {
                let (second, third) = (first + next, first + next + 1);
                cut.indices.extend(if is_turned {
                    [first, third, second]
                } else {
                    [first, second, third]
                });
            }
        }
    }
    is_cut.then_some(cut)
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
    fn a_piece_grows_by_the_same_on_every_side_but_at_sharp_corners() {
        let square = grown(&[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)]);
        let side = 1.0 + 2.0 * OVERLAP_M;
        assert!((signed_area_m2(&square) - side * side).abs() < 1e-9);
        let needle = [(0.0, 0.0), (10.0, 0.0), (10.0, 0.001)];
        for (at, was) in grown(&needle).iter().zip(needle) {
            let moved_m = (at.0 - was.0).hypot(at.1 - was.1);
            assert!(moved_m < 2.0 * SHARPEST * OVERLAP_M, "{moved_m}");
        }
    }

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

    #[test]
    fn an_opening_is_cut_out_of_what_lies_over_and_under_it() {
        // Two squares of 10 m, one over the other and the lower facing down, and a wall
        // through the middle and one at the edge.
        let square = [(0.0, 0.0), (10.0, 0.0), (10.0, 10.0), (0.0, 10.0)];
        let walls = [(4.0, 5.0), (6.0, 5.0), (0.0, 0.0), (0.0, 10.0)];
        let places: Vec<At> = [&square[..], &square, &walls].concat();
        let indices = [0, 1, 2, 0, 2, 3, 4, 6, 5, 4, 7, 6, 8, 9, 9, 10, 11, 11];
        let opening = [(3.0, 3.0), (7.0, 3.0), (8.0, 5.0), (7.0, 7.0), (3.0, 7.0)];
        let opens_m2 = signed_area_m2(&opening);
        let cut = cut_out(&places, &indices, &opening).unwrap();
        let mut all = places.clone();
        for (triangle, shares) in &cut.added {
            let part = |of: fn(&At) -> f64| -> f64 {
                triangle
                    .iter()
                    .zip(shares)
                    .map(|(index, share)| of(&places[*index as usize]) * f64::from(*share))
                    .sum()
            };
            assert!((shares.iter().sum::<f32>() - 1.0).abs() < 1e-5);
            all.push((part(|at| at.0), part(|at| at.1)));
        }
        let (mut up_m2, mut down_m2) = (0.0, 0.0);
        for triangle in cut.indices.as_chunks::<3>().0 {
            let area_m2 = signed_area_m2(&triangle.map(|index| all[index as usize]));
            if area_m2 > 0.0 {
                up_m2 += area_m2;
            } else {
                down_m2 -= area_m2;
            }
        }
        // They overlap by a centimetre at their edges.
        for area_m2 in [up_m2, down_m2] {
            let more_m2 = area_m2 - (100.0 - opens_m2);
            assert!((0.0..2.5).contains(&more_m2), "{more_m2}");
        }
        let has = |index: u32| cut.indices.contains(&index);
        assert!(!has(8) && has(10), "only the wall in the opening goes");
        let beside = opening.map(|(east, north)| (east + 20.0, north));
        assert_eq!(cut_out(&places, &indices, &beside), None);
    }
}
