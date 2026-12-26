//! How a rattlesnake is drawn: a tube along a line, with bands across its back.

use ow_math::Vec3;
use ow_port_render::MeshData;
use std::f32::consts::TAU;

/// How many corners a ring of the body has, and how many rings there are.
const SIDES: usize = 7;
const RINGS: usize = 44;
/// How many dark bands it has from head to tail.
const BANDS: f32 = 15.0;
/// How many times it goes round when coiled up.
const TURNS: f32 = 2.75;
/// The share of the body that is coiled, the rest of it being the neck.
const COILED: f32 = 0.78;

/// The points the neck of one that is coiled bends between, in shares of its size. It
/// starts where the coil ends.
const NECK: [Vec3; 4] = [
    Vec3::new(-0.42, 0.1, 0.0),
    Vec3::new(-0.42, 0.2, 0.36),
    Vec3::new(0.05, 0.8, 0.4),
    Vec3::new(0.0, 0.92, -0.45),
];

/// How thick it is at so much of the way from the tail, 0, to the nose, 1, as a share
/// of its thickest.
fn thick(share: f32) -> f32 {
    let tail = (share / 0.35).min(1.0).powf(0.7);
    let nose = ((1.0 - share) / 0.03).min(1.0).sqrt().max(0.3);
    let neck = 1.0 - 0.45 * (-((share - 0.9) / 0.03).powi(2)).exp();
    (0.12 + 0.88 * tail) * nose * neck
}

/// Where the line of one that lies stretched out runs, in shares of its size across,
/// up and along.
fn stretched(share: f32) -> Vec3 {
    let wave = (share * TAU * 1.8).sin() * (0.5 - 0.35 * share);
    Vec3::new(wave * 0.85, 0.5, 0.5 - share)
}

/// The same for one that is coiled up with its head raised and its tail out of the
/// middle.
fn coiled(share: f32) -> Vec3 {
    if share > COILED {
        // The neck goes on round the back, comes up off the coil and looks ahead.
        let on = (share - COILED) / (1.0 - COILED);
        let off = 1.0 - on;
        return NECK[0] * (off * off * off)
            + NECK[1] * (3.0 * off * off * on)
            + NECK[2] * (3.0 * off * on * on)
            + NECK[3] * (on * on * on);
    }
    let round = share / COILED;
    let turn = round * TURNS * TAU;
    let out = 0.12 + 0.3 * round;
    // The tail stands up out of the middle.
    let rises = (1.0 - round / 0.12).max(0.0);
    Vec3::new(
        turn.sin() * out,
        0.1 + 0.16 * (1.0 - round) + 0.6 * rises,
        turn.cos() * out,
    )
}

/// Adds a snake of `size` metres across, up and along that stands on `floor`.
pub(crate) fn push_snake(
    mesh: &mut MeshData,
    size: Vec3,
    floor: f32,
    color: [f32; 4],
    is_coiled: bool,
) {
    let along = if is_coiled { coiled } else { stretched };
    // As thick as it is long: about a thirtieth.
    let radius_m = if is_coiled {
        size.x * 0.075
    } else {
        size.y * 0.5
    };
    let at = |share: f32| {
        let shares = along(share);
        Vec3::new(
            shares.x * size.x,
            (floor + shares.y * size.y).max(floor + radius_m * thick(share)),
            shares.z * size.z,
        )
    };
    let first = mesh.positions.len() as u32;
    for ring in 0..RINGS {
        let share = ring as f32 / (RINGS - 1) as f32;
        let middle = at(share);
        let ahead = (at((share + 0.01).min(1.0)) - at((share - 0.01).max(0.0)))
            .normalize_or(Vec3::new(0.0, 0.0, -1.0));
        let right = ahead.cross(Vec3::Y).normalize_or(Vec3::X);
        let up = right.cross(ahead);
        let is_head = share > 0.93;
        let is_dark = !is_head && (share * BANDS).fract() < 0.45;
        for side in 0..SIDES {
            let (sin, cos) = (side as f32 / SIDES as f32 * TAU).sin_cos();
            // A head is broad and flat.
            let (wide, high) = if is_head { (1.25, 0.75) } else { (1.0, 0.9) };
            let out = right * (sin * wide) + up * (cos * high);
            mesh.positions
                .push((middle + out * (radius_m * thick(share))).to_array());
            mesh.normals.push(out.normalize_or(up).to_array());
            let light = match (cos > 0.2, is_dark) {
                (true, true) => 0.38,
                (true, false) => 1.0,
                (false, _) => 1.35,
            };
            let [r, g, b, a] = color;
            mesh.colors.push([r * light, g * light, b * light, a]);
        }
    }
    // It lies on the floor, wherever the corners of its rings came to be.
    let low = mesh.positions[first as usize..]
        .iter()
        .map(|at| at[1])
        .fold(f32::MAX, f32::min);
    for at in &mut mesh.positions[first as usize..] {
        at[1] += floor - low;
    }
    for ring in 0..RINGS as u32 - 1 {
        for side in 0..SIDES as u32 {
            let next = (side + 1) % SIDES as u32;
            let (a, b) = (
                first + ring * SIDES as u32,
                first + (ring + 1) * SIDES as u32,
            );
            mesh.indices
                .extend([a + side, a + next, b + next, a + side, b + next, b + side]);
        }
    }
    // The nose, flat and facing ahead.
    let ahead = (at(1.0) - at(0.99)).normalize_or(Vec3::new(0.0, 0.0, -1.0));
    let last = mesh.positions.len();
    let rim = last - SIDES;
    for corner in rim..last {
        let (at, [r, g, b, a]) = (mesh.positions[corner], mesh.colors[corner]);
        mesh.positions.push(at);
        mesh.normals.push(ahead.to_array());
        mesh.colors.push([r, g, b, a]);
    }
    let cap = last as u32;
    for side in 1..SIDES as u32 - 1 {
        mesh.indices.extend([cap, cap + side, cap + side + 1]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_side_of_a_snake_faces_out() {
        for is_coiled in [false, true] {
            let mut mesh = MeshData::default();
            let size = if is_coiled {
                Vec3::new(0.42, 0.3, 0.42)
            } else {
                Vec3::new(0.26, 0.055, 1.05)
            };
            push_snake(&mut mesh, size, 0.0, [0.3; 4], is_coiled);
            for (number, corners) in mesh.indices.chunks(3).enumerate() {
                let [a, b, c] =
                    [0, 1, 2].map(|i| Vec3::from_array(mesh.positions[corners[i] as usize]));
                let face = (b - a).cross(c - a);
                let normal = Vec3::from_array(mesh.normals[corners[0] as usize]);
                assert!(
                    face.dot(normal) > 0.0,
                    "coiled {is_coiled}, ring {} of {RINGS}",
                    number / (2 * SIDES)
                );
            }
        }
    }
}
