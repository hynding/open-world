//! What a landslide leaves: stones, and the earth in a heap.

use crate::primitives::shade;
use ow_math::{SeededRng, Vec3};
use ow_port_render::MeshData;

/// How many quads a face of a stone has along each edge: an even number, for the
/// middle of a face to be a corner.
const FACE: u32 = 4;
/// How far a stone's corners are drawn in towards a ball, from 0, a box, to 1.
const ROUNDED: f32 = 0.72;
/// How far a corner may be knocked in, as a share of the way to the middle.
const KNOCKED: f32 = 0.2;
/// How many quads a heap has for each metre along its width and its depth, and
/// the fewest and the most there are along each.
const HEAP_PER_M: f32 = 1.4;
const HEAP: ((u32, u32), (u32, u32)) = ((8, 18), (6, 10));
/// How far the lumps of a heap stand out, as a share of its height.
const LUMPS: f32 = 0.16;
/// How much less far its toe reaches at the sides, as a share of its depth.
const TONGUE: f32 = 0.6;
/// How dark the damp hollows of a heap are, as a share of its colour.
const DAMP: f32 = 0.72;

/// Adds one flat triangle, so that every face shows its edges, with a colour
/// for each corner.
fn facet(mesh: &mut MeshData, corners: [Vec3; 3], colors: [[f32; 4]; 3]) {
    let [a, b, c] = corners;
    let normal = (b - a).cross(c - a).normalize_or(Vec3::Y);
    let first = mesh.positions.len() as u32;
    for (at, color) in corners.into_iter().zip(colors) {
        mesh.positions.push([at.x, at.y, at.z]);
        mesh.normals.push([normal.x, normal.y, normal.z]);
        mesh.colors.push(color);
    }
    mesh.indices.extend([first, first + 1, first + 2]);
}

/// How far a corner of the box `at` is knocked in, from 0 to 1.
fn knock(at: Vec3, seed: u64) -> f32 {
    let step = |along: f32| ((along + 1.0) * FACE as f32).round() as u64;
    let number = step(at.x) << 16 | step(at.y) << 8 | step(at.z);
    SeededRng::new(seed ^ number << 24).next_f64() as f32
}

/// Adds a stone `size` metres large whose lowest point is at `floor`.
pub(crate) fn push_stone(mesh: &mut MeshData, size: Vec3, floor: f32, color: [f32; 4]) {
    let middle = Vec3::new(0.0, floor + size.y * 0.5, 0.0);
    let faces = [
        (Vec3::X, Vec3::Y, Vec3::Z),
        (-Vec3::X, Vec3::Z, Vec3::Y),
        (Vec3::Y, Vec3::Z, Vec3::X),
        (-Vec3::Y, Vec3::X, Vec3::Z),
        (Vec3::Z, Vec3::X, Vec3::Y),
        (-Vec3::Z, Vec3::Y, Vec3::X),
    ];
    let seed = u64::from(size.x.to_bits()) << 32 | u64::from(size.z.to_bits());
    let mut rng = SeededRng::new(seed);
    for (out, u, v) in faces {
        let at = |row: u32, column: u32| {
            let along = |step: u32| step as f32 / FACE as f32 * 2.0 - 1.0;
            let on_box = out + u * along(column) + v * along(row);
            let on_ball = on_box.normalize_or(out);
            let drawn = on_box + (on_ball - on_box) * ROUNDED;
            // Corners of neighbouring faces are the same place and are knocked
            // in alike. The middle of every face still reaches the size.
            let is_middle = row * 2 == FACE && column * 2 == FACE;
            let drawn = if is_middle {
                drawn
            } else {
                drawn * (1.0 - KNOCKED * knock(on_box, seed))
            };
            middle + Vec3::new(drawn.x * size.x, drawn.y * size.y, drawn.z * size.z) * 0.5
        };
        for row in 0..FACE {
            for column in 0..FACE {
                let dyed = shade(color, rng.range(0.88, 1.08) as f32);
                let (a, b) = (at(row, column), at(row, column + 1));
                let (c, d) = (at(row + 1, column), at(row + 1, column + 1));
                facet(mesh, [a, b, d], [dyed; 3]);
                facet(mesh, [a, d, c], [dyed; 3]);
            }
        }
    }
}

/// How high a heap is at a place, as shares: `across` from -1 to 1 along its
/// width and `back` from -1 at its toe to 1.
fn heap_height(across: f32, back: f32) -> f32 {
    let side = (1.0 - across * across).max(0.0).sqrt();
    // It climbs from the toe to its crest and falls a little behind it.
    let along = if back < 0.35 {
        ((back + 1.0) / 1.35).powf(1.2)
    } else {
        1.0 - (back - 0.35) * 0.5
    };
    side.powf(0.8) * along
}

/// Adds a heap of earth `size` metres large, highest towards +Z.
pub(crate) fn push_heap(mesh: &mut MeshData, size: Vec3, floor: f32, color: [f32; 4]) {
    let quads = |long_m: f32, (least, most): (u32, u32)| {
        // An even number, for one row to run along the middle.
        ((long_m * HEAP_PER_M) as u32 / 2 * 2).clamp(least, most)
    };
    let (wide, deep) = (quads(size.x, HEAP.0), quads(size.z, HEAP.1));
    let mut rng = SeededRng::new(u64::from(size.x.to_bits()));
    let mut places = Vec::new();
    for row in 0..=deep {
        for column in 0..=wide {
            let across = column as f32 / wide as f32 * 2.0 - 1.0;
            let back = row as f32 / deep as f32 * 2.0 - 1.0;
            // Its toe is a tongue, farthest out in the middle.
            let toe = 1.0 - (1.0 - back) * (1.0 - TONGUE * across * across);
            let is_edge = row == 0 || row == deep || column == 0 || column == wide;
            let high = heap_height(across, back);
            let lump = if is_edge {
                0.0
            } else {
                rng.range(-1.0, 1.0) as f32 * LUMPS * high
            };
            // The crest itself is as high as is said, and nothing higher.
            let up = (high * (1.0 - LUMPS) + lump).clamp(0.0, 1.0);
            let up = if row == deep * 7 / 10 && column == wide / 2 {
                1.0
            } else {
                up
            };
            let at = Vec3::new(
                across * size.x * 0.5,
                floor + up * size.y,
                toe * size.z * 0.5,
            );
            places.push((
                at,
                shade(
                    color,
                    1.0 - (1.0 - DAMP) * (0.5 - lump / (2.0 * LUMPS)).clamp(0.0, 1.0),
                ),
            ));
        }
    }
    let at = |row: u32, column: u32| places.get((row * (wide + 1) + column) as usize).copied();
    for row in 0..deep {
        for column in 0..wide {
            let corners = (
                at(row, column),
                at(row, column + 1),
                at(row + 1, column),
                at(row + 1, column + 1),
            );
            let (Some(a), Some(b), Some(c), Some(d)) = corners else {
                continue;
            };
            facet(mesh, [a.0, c.0, d.0], [a.1, c.1, d.1]);
            facet(mesh, [a.0, d.0, b.0], [a.1, d.1, b.1]);
        }
    }
}
