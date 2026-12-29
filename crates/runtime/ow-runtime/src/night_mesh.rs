//! The bodies of the animals that go about at night: a raccoon, a bobcat, a mountain
//! lion, a skunk and an opossum, made of boxes as the other animals on four legs are.

use crate::primitives::{push_box, shade};
use ow_math::Vec3;
use ow_port_render::MeshData;

/// The middle of a box and its size, each as shares of the animal's width, height and
/// length, and its colour.
type Part = ((f32, f32, f32), (f32, f32, f32), [f32; 4]);

fn push_parts(mesh: &mut MeshData, size: Vec3, floor: f32, parts: &[Part]) {
    for ((x, y, z), (wide, high, long), color) in parts {
        push_box(
            mesh,
            Vec3::new(size.x * x, floor + size.y * y, size.z * z),
            Vec3::new(size.x * wide, size.y * high, size.z * long),
            *color,
        );
    }
}

/// A raccoon standing on the ground at `floor`: a high round back, a head held low
/// with a black mask between pale brows and muzzle, and a ringed tail.
pub(crate) fn push_raccoon(mesh: &mut MeshData, size: Vec3, floor: f32, color: [f32; 4]) {
    const PALE: [f32; 4] = [0.55, 0.53, 0.48, 1.0];
    const DARK: [f32; 4] = [0.02, 0.02, 0.022, 1.0];
    let legs = shade(color, 0.35);
    let mut parts: Vec<Part> = vec![
        ((0.0, 0.62, 0.04), (0.95, 0.52, 0.36), color),
        ((0.0, 0.56, -0.18), (0.8, 0.44, 0.16), shade(color, 0.9)),
        ((0.0, 0.56, -0.31), (0.76, 0.42, 0.13), color),
        ((0.0, 0.65, -0.378), (0.72, 0.09, 0.016), PALE),
        ((0.0, 0.55, -0.38), (0.74, 0.11, 0.02), DARK),
        ((0.0, 0.45, -0.42), (0.3, 0.17, 0.1), PALE),
        ((0.0, 0.49, -0.475), (0.12, 0.08, 0.02), DARK),
        ((-0.28, 0.82, -0.31), (0.2, 0.16, 0.03), PALE),
        ((0.28, 0.82, -0.31), (0.2, 0.16, 0.03), PALE),
    ];
    for (x, z) in [(-0.3, -0.18), (0.3, -0.18), (-0.32, 0.16), (0.32, 0.16)] {
        parts.push(((x, 0.2, z), (0.22, 0.4, 0.06), legs));
    }
    // The tail hangs down behind, dark and pale by turns.
    for ring in 0..6 {
        let along = ring as f32 / 6.0;
        let tint = if ring % 2 == 0 { PALE } else { DARK };
        parts.push((
            (0.0, 0.52 - 0.3 * along, 0.24 + 0.26 * along),
            (0.4 - 0.1 * along, 0.26 - 0.08 * along, 0.05),
            tint,
        ));
    }
    push_parts(mesh, size, floor, &parts);
}

/// A bobcat standing on the ground at `floor`: long hind legs, spots, a broad face with
/// a ruff, tufts on its ears and a tail cut short.
pub(crate) fn push_bobcat(mesh: &mut MeshData, size: Vec3, floor: f32, color: [f32; 4]) {
    const WHITE: [f32; 4] = [0.62, 0.58, 0.5, 1.0];
    const DARK: [f32; 4] = [0.03, 0.025, 0.02, 1.0];
    let spots = shade(color, 0.45);
    let mut parts: Vec<Part> = vec![
        ((0.0, 0.6, -0.02), (0.8, 0.28, 0.56), color),
        ((0.0, 0.62, 0.24), (0.84, 0.32, 0.2), color),
        ((0.0, 0.47, -0.02), (0.6, 0.06, 0.5), WHITE),
        ((0.0, 0.74, -0.31), (0.56, 0.26, 0.12), color),
        ((0.0, 0.82, -0.4), (0.8, 0.24, 0.16), color),
        ((-0.4, 0.75, -0.38), (0.14, 0.2, 0.1), WHITE),
        ((0.4, 0.75, -0.38), (0.14, 0.2, 0.1), WHITE),
        ((0.0, 0.77, -0.485), (0.36, 0.1, 0.03), WHITE),
        ((0.0, 0.81, -0.495), (0.12, 0.035, 0.02), DARK),
        ((-0.18, 0.86, -0.481), (0.12, 0.03, 0.01), DARK),
        ((0.18, 0.86, -0.481), (0.12, 0.03, 0.01), DARK),
        ((0.0, 0.7, 0.39), (0.24, 0.12, 0.14), color),
        ((0.0, 0.7, 0.47), (0.25, 0.12, 0.03), DARK),
    ];
    for x in [-0.27, 0.27] {
        parts.push(((x, 0.96, -0.38), (0.2, 0.08, 0.03), color));
        parts.push(((x, 1.0, -0.38), (0.06, 0.06, 0.02), DARK));
    }
    for (x, z, legs) in [
        (-0.28, -0.24, 0.48),
        (0.28, -0.24, 0.48),
        (-0.3, 0.27, 0.54),
        (0.3, 0.27, 0.54),
    ] {
        parts.push(((x, legs * 0.5, z), (0.24, legs, 0.075), shade(color, 0.85)));
        parts.push(((x, legs * 0.6, z), (0.25, 0.04, 0.078), spots));
    }
    for (y, z) in [
        (0.68, -0.2),
        (0.58, -0.12),
        (0.69, -0.03),
        (0.57, 0.06),
        (0.68, 0.14),
        (0.6, 0.24),
        (0.7, 0.29),
    ] {
        for x in [-0.41, 0.41] {
            parts.push(((x, y, z), (0.04, 0.045, 0.035), spots));
        }
    }
    push_parts(mesh, size, floor, &parts);
}

/// Adds a mountain lion: a long low body all of one colour, a small round head, strong
/// legs, and a tail nearly as long as the body that hangs down and turns up at its dark
/// end.
pub(crate) fn push_mountain_lion(mesh: &mut MeshData, size: Vec3, floor: f32, color: [f32; 4]) {
    const PALE: [f32; 4] = [0.6, 0.52, 0.42, 1.0];
    const DARK: [f32; 4] = [0.035, 0.028, 0.022, 1.0];
    let under = shade(color, 0.85);
    let mut parts: Vec<Part> = vec![
        ((0.0, 0.66, -0.13), (0.76, 0.3, 0.36), color),
        ((0.0, 0.7, -0.24), (0.84, 0.36, 0.13), color),
        ((0.0, 0.67, 0.07), (0.84, 0.36, 0.14), color),
        ((0.0, 0.5, -0.1), (0.6, 0.06, 0.36), PALE),
        ((0.0, 0.78, -0.33), (0.5, 0.26, 0.1), color),
        ((0.0, 0.86, -0.41), (0.66, 0.22, 0.12), color),
        ((0.0, 0.81, -0.48), (0.36, 0.12, 0.05), PALE),
        ((0.0, 0.855, -0.5), (0.14, 0.035, 0.015), DARK),
        // Dark beside the muzzle.
        ((-0.2, 0.82, -0.475), (0.08, 0.08, 0.03), DARK),
        ((0.2, 0.82, -0.475), (0.08, 0.08, 0.03), DARK),
        ((-0.17, 0.9, -0.471), (0.1, 0.025, 0.008), DARK),
        ((0.17, 0.9, -0.471), (0.1, 0.025, 0.008), DARK),
        // The tail, from the rump down and up again.
        ((0.0, 0.7, 0.17), (0.2, 0.1, 0.1), color),
        ((0.0, 0.58, 0.24), (0.17, 0.2, 0.07), color),
        ((0.0, 0.42, 0.3), (0.16, 0.2, 0.07), color),
        ((0.0, 0.31, 0.38), (0.16, 0.09, 0.12), color),
        ((0.0, 0.34, 0.46), (0.17, 0.1, 0.07), DARK),
    ];
    for x in [-0.24, 0.24] {
        parts.push(((x, 0.98, -0.39), (0.2, 0.07, 0.025), under));
    }
    for (x, z, legs) in [
        (-0.28, -0.25, 0.54),
        (0.28, -0.25, 0.54),
        (-0.3, 0.09, 0.58),
        (0.3, 0.09, 0.58),
    ] {
        parts.push(((x, legs * 0.5, z), (0.26, legs, 0.065), under));
        parts.push(((x, 0.035, z - 0.015), (0.3, 0.07, 0.09), under));
    }
    push_parts(mesh, size, floor, &parts);
}

/// Adds a skunk: a low black body with two white stripes along its back that meet at the
/// neck, a small head with a white line down it, and a broad tail held up.
pub(crate) fn push_skunk(mesh: &mut MeshData, size: Vec3, floor: f32, color: [f32; 4]) {
    const WHITE: [f32; 4] = [0.8, 0.79, 0.75, 1.0];
    let mut parts: Vec<Part> = vec![
        ((0.0, 0.42, 0.02), (0.9, 0.38, 0.4), color),
        ((0.0, 0.4, 0.17), (0.98, 0.42, 0.16), color),
        ((0.0, 0.36, -0.24), (0.7, 0.28, 0.16), color),
        ((0.0, 0.33, -0.36), (0.58, 0.24, 0.14), color),
        ((0.0, 0.29, -0.45), (0.3, 0.13, 0.07), color),
        ((0.0, 0.3, -0.49), (0.12, 0.05, 0.02), shade(color, 3.0)),
        // The line down its face, and the stripes from the neck to the tail.
        ((0.0, 0.456, -0.36), (0.1, 0.02, 0.14), WHITE),
        ((0.0, 0.51, -0.23), (0.5, 0.03, 0.12), WHITE),
        ((-0.24, 0.62, 0.02), (0.17, 0.03, 0.4), WHITE),
        ((0.24, 0.62, 0.02), (0.17, 0.03, 0.4), WHITE),
        ((-0.26, 0.62, 0.2), (0.15, 0.03, 0.1), WHITE),
        ((0.26, 0.62, 0.2), (0.15, 0.03, 0.1), WHITE),
        // The tail goes up and over.
        ((0.0, 0.62, 0.28), (0.5, 0.3, 0.1), color),
        ((0.0, 0.8, 0.33), (0.72, 0.3, 0.14), color),
        ((0.0, 0.93, 0.365), (0.6, 0.14, 0.2), WHITE),
        ((-0.3, 0.78, 0.36), (0.14, 0.3, 0.1), WHITE),
        ((0.3, 0.78, 0.36), (0.14, 0.3, 0.1), WHITE),
    ];
    for x in [-0.22, 0.22] {
        parts.push(((x, 0.46, -0.33), (0.12, 0.06, 0.03), color));
    }
    for (x, z) in [(-0.3, -0.15), (0.3, -0.15), (-0.34, 0.18), (0.34, 0.18)] {
        parts.push(((x, 0.12, z), (0.2, 0.24, 0.07), color));
    }
    push_parts(mesh, size, floor, &parts);
}

/// Adds an opossum: a shaggy grey body, a long white face that ends in a pink nose, dark
/// ears and legs, and a bare tail that drags behind it.
pub(crate) fn push_opossum(mesh: &mut MeshData, size: Vec3, floor: f32, color: [f32; 4]) {
    const WHITE: [f32; 4] = [0.74, 0.71, 0.65, 1.0];
    const DARK: [f32; 4] = [0.025, 0.022, 0.022, 1.0];
    const PINK: [f32; 4] = [0.6, 0.33, 0.3, 1.0];
    let mut parts: Vec<Part> = vec![
        ((0.0, 0.6, -0.04), (0.92, 0.56, 0.3), color),
        ((0.0, 0.58, 0.1), (0.98, 0.6, 0.12), shade(color, 0.85)),
        ((0.0, 0.92, -0.02), (0.4, 0.06, 0.28), shade(color, 0.5)),
        ((0.0, 0.56, -0.22), (0.72, 0.44, 0.1), color),
        ((0.0, 0.54, -0.32), (0.66, 0.42, 0.12), WHITE),
        ((0.0, 0.46, -0.41), (0.4, 0.26, 0.08), WHITE),
        ((0.0, 0.42, -0.465), (0.22, 0.16, 0.05), WHITE),
        ((0.0, 0.43, -0.495), (0.14, 0.1, 0.012), PINK),
        ((-0.2, 0.6, -0.384), (0.1, 0.08, 0.01), DARK),
        ((0.2, 0.6, -0.384), (0.1, 0.08, 0.01), DARK),
        ((-0.28, 0.8, -0.29), (0.2, 0.2, 0.02), DARK),
        ((0.28, 0.8, -0.29), (0.2, 0.2, 0.02), DARK),
        // The tail, down to the ground and along it.
        ((0.0, 0.44, 0.19), (0.2, 0.2, 0.08), PINK),
        ((0.0, 0.26, 0.26), (0.16, 0.18, 0.09), PINK),
        ((0.0, 0.12, 0.35), (0.14, 0.12, 0.12), PINK),
        ((0.0, 0.08, 0.45), (0.1, 0.1, 0.1), PINK),
    ];
    for (x, z) in [(-0.3, -0.18), (0.3, -0.18), (-0.34, 0.1), (0.34, 0.1)] {
        parts.push(((x, 0.18, z), (0.2, 0.36, 0.05), DARK));
        parts.push(((x, 0.04, z - 0.02), (0.22, 0.08, 0.06), PINK));
    }
    push_parts(mesh, size, floor, &parts);
}
