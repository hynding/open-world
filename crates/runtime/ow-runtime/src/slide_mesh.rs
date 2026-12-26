//! What a landslide leaves: stones, and the earth in a heap.

use crate::primitives::shade;
use ow_math::{SeededRng, Vec3};
use ow_port_render::MeshData;

/// How many quads a face of a stone has along each edge: an even number, for the
/// middle of a face to be a corner.
const FACE: u32 = 4;
/// How far a stone's corners are drawn in towards a ball, from 0, a box, to 1.
const ROUNDED: f32 = 0.6;
/// How many quads a heap has along its width and its depth.
const HEAP: (u32, u32) = (18, 10);
/// How far the lumps of a heap stand out, as a share of its height.
const LUMPS: f32 = 0.16;
/// How dark the damp hollows of a heap are, as a share of its colour.
const DAMP: f32 = 0.72;

/// Adds one flat triangle of a colour, so that every face shows its edges.
fn facet(mesh: &mut MeshData, corners: [Vec3; 3], color: [f32; 4]) {
    let [a, b, c] = corners;
    let normal = (b - a).cross(c - a).normalize_or(Vec3::Y);
    let first = mesh.positions.len() as u32;
    for at in corners {
        mesh.positions.push([at.x, at.y, at.z]);
        mesh.normals.push([normal.x, normal.y, normal.z]);
        mesh.colors.push(color);
    }
    mesh.indices.extend([first, first + 1, first + 2]);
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
    let mut rng = SeededRng::new(u64::from(size.x.to_bits()) << 32 | u64::from(size.z.to_bits()));
    for (out, u, v) in faces {
        let at = |row: u32, column: u32| {
            let along = |step: u32| step as f32 / FACE as f32 * 2.0 - 1.0;
            let on_box = out + u * along(column) + v * along(row);
            let on_ball = on_box.normalize_or(out);
            // The middle of every face still reaches the size.
            let drawn = on_box + (on_ball - on_box) * ROUNDED;
            middle + Vec3::new(drawn.x * size.x, drawn.y * size.y, drawn.z * size.z) * 0.5
        };
        for row in 0..FACE {
            for column in 0..FACE {
                let dyed = shade(color, rng.range(0.8, 1.12) as f32);
                let (a, b) = (at(row, column), at(row, column + 1));
                let (c, d) = (at(row + 1, column), at(row + 1, column + 1));
                facet(mesh, [a, b, d], dyed);
                facet(mesh, [a, d, c], dyed);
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
    let (wide, deep) = HEAP;
    let mut rng = SeededRng::new(u64::from(size.x.to_bits()));
    let mut places = Vec::new();
    for row in 0..=deep {
        for column in 0..=wide {
            let across = column as f32 / wide as f32 * 2.0 - 1.0;
            let back = row as f32 / deep as f32 * 2.0 - 1.0;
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
                back * size.z * 0.5,
            );
            places.push((at, shade(color, if lump < 0.0 { DAMP } else { 1.0 })));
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
            facet(mesh, [a.0, c.0, d.0], a.1);
            facet(mesh, [a.0, d.0, b.0], d.1);
        }
    }
}
