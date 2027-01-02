//! What stands about road works: cones, a barrier and a sign.

use crate::car_mesh::push_face;
use crate::primitives::push_box;
use ow_math::Vec3;
use ow_port_render::MeshData;

const RUBBER: [f32; 4] = [0.03, 0.03, 0.03, 1.0];
const WHITE: [f32; 4] = [0.85, 0.85, 0.85, 1.0];
/// The dark stripes of tape.
const TAPE_DARK: [f32; 4] = [0.02, 0.02, 0.02, 1.0];
const METAL: [f32; 4] = [0.4, 0.4, 0.42, 1.0];
const AMBER: [f32; 4] = [1.0, 0.62, 0.05, 1.0];
/// How many sides a cone has.
const SIDES: u8 = 10;
/// How high the foot of a cone is, as a share of its height, and how wide it is
/// at the foot and at the top, as shares of its width.
const FOOT: f32 = 0.06;
const CONE_WIDE: (f32, f32) = (0.72, 0.13);
/// Where its white band is, as shares of its height.
const BAND: (f32, f32) = (0.48, 0.72);
/// How many stripes the board of a barrier has.
const STRIPES: u8 = 8;
/// How thick a board is, in metres.
const BOARD_M: f32 = 0.04;

/// Adds a traffic cone `size` metres large.
pub(crate) fn push_cone(mesh: &mut MeshData, size: Vec3, floor: f32, color: [f32; 4]) {
    let foot = size.y * FOOT;
    push_box(
        mesh,
        Vec3::new(0.0, floor + foot * 0.5, 0.0),
        Vec3::new(size.x, foot, size.z),
        RUBBER,
    );
    let wide = |share: f32| {
        let along = (share - FOOT) / (1.0 - FOOT);
        size.x * 0.5 * (CONE_WIDE.0 + (CONE_WIDE.1 - CONE_WIDE.0) * along)
    };
    let at = |side: u8, share: f32| {
        let (sin, cos) = (f32::from(side) / f32::from(SIDES) * std::f32::consts::TAU).sin_cos();
        let out = wide(share);
        Vec3::new(sin * out, floor + size.y * share, cos * out)
    };
    for side in 0..SIDES {
        let next = side + 1;
        for (low, high, dyed) in [
            (FOOT, BAND.0, color),
            (BAND.0, BAND.1, WHITE),
            (BAND.1, 1.0, color),
        ] {
            let corners = [at(side, low), at(next, low), at(next, high), at(side, high)];
            push_face(mesh, corners, dyed);
        }
        let top = Vec3::new(0.0, floor + size.y, 0.0);
        push_face(mesh, [at(side, 1.0), at(next, 1.0), top, top], RUBBER);
    }
}

/// Two posts on feet with striped tape between them, along X.
pub(crate) fn push_tape(mesh: &mut MeshData, size: Vec3, floor: f32, color: [f32; 4]) {
    /// How many stripes the tape has, how wide it is and how far it sags, in metres.
    const PIECES: u8 = 12;
    const WIDE_M: f32 = 0.09;
    const SAGS_M: f32 = 0.07;
    let half_m = size.x * 0.5;
    for side in [-1.0, 1.0] {
        let post = Vec3::new(side * half_m, floor + size.y * 0.5, 0.0);
        push_box(mesh, post, Vec3::new(0.035, size.y, 0.035), METAL);
        let foot = Vec3::new(side * half_m, floor + 0.02, 0.0);
        push_box(mesh, foot, Vec3::new(size.z, 0.04, size.z), METAL);
    }
    let long = size.x / f32::from(PIECES);
    for piece in 0..PIECES {
        let at = (f32::from(piece) + 0.5) / f32::from(PIECES) * 2.0 - 1.0;
        let high = floor + size.y - WIDE_M - SAGS_M * (1.0 - at * at);
        let paint = if piece % 2 == 0 { color } else { TAPE_DARK };
        push_box(
            mesh,
            Vec3::new(at * half_m, high, 0.0),
            Vec3::new(long, WIDE_M, 0.006),
            paint,
        );
    }
}

/// Adds a barrier `size` metres large: two striped boards on legs, with a lamp
/// at each end.
pub(crate) fn push_barrier(mesh: &mut MeshData, size: Vec3, floor: f32, color: [f32; 4]) {
    let lamp = size.y * 0.16;
    let top = size.y - lamp;
    for side in [-1.0, 1.0] {
        let x = side * (size.x * 0.5 - 0.12);
        push_box(
            mesh,
            Vec3::new(x, floor + top * 0.5, BOARD_M),
            Vec3::new(0.05, top, 0.05),
            METAL,
        );
        push_box(
            mesh,
            Vec3::new(x, floor + 0.03, 0.0),
            Vec3::new(0.08, 0.06, size.z),
            METAL,
        );
        push_box(
            mesh,
            Vec3::new(x, floor + top + lamp * 0.5, BOARD_M * 0.5),
            Vec3::new(lamp, lamp, 0.08),
            AMBER,
        );
    }
    for (up, high) in [(0.8, 0.28), (0.42, 0.28)] {
        let wide = size.x / f32::from(STRIPES);
        for stripe in 0..STRIPES {
            push_box(
                mesh,
                Vec3::new(
                    (f32::from(stripe) + 0.5) * wide - size.x * 0.5,
                    floor + top * up,
                    -BOARD_M * 0.5,
                ),
                Vec3::new(wide, top * high, BOARD_M),
                if stripe % 2 == 0 { color } else { WHITE },
            );
        }
    }
}

/// Adds a diamond on legs `size` metres large that warns of works.
pub(crate) fn push_works_sign(mesh: &mut MeshData, size: Vec3, floor: f32, color: [f32; 4]) {
    let half = size.x * 0.5;
    let middle = floor + size.y - half;
    let diamond = |mesh: &mut MeshData, half: f32, z: f32, dyed: [f32; 4]| {
        let corners = [
            Vec3::new(0.0, middle - half, z),
            Vec3::new(-half, middle, z),
            Vec3::new(0.0, middle + half, z),
            Vec3::new(half, middle, z),
        ];
        push_face(mesh, corners, dyed);
        let [a, b, c, d] = corners.map(|at| at + Vec3::new(0.0, 0.0, 0.004));
        push_face(mesh, [d, c, b, a], METAL);
    };
    diamond(mesh, half, 0.0, RUBBER);
    diamond(mesh, half * 0.93, -0.006, color);
    // Someone who digs, and the heap.
    let mark = |mesh: &mut MeshData, x: f32, y: f32, wide: f32, high: f32| {
        push_box(
            mesh,
            Vec3::new(x * half, middle + y * half, -0.012),
            Vec3::new(wide * half, high * half, 0.006),
            RUBBER,
        );
    };
    for (x, y, wide, high) in [
        (0.12, 0.4, 0.15, 0.15),
        (0.1, 0.14, 0.18, 0.34),
        (0.2, -0.2, 0.09, 0.38),
        (0.03, -0.2, 0.09, 0.38),
        (-0.1, 0.12, 0.3, 0.07),
        (-0.26, -0.1, 0.07, 0.5),
        (-0.36, -0.33, 0.3, 0.12),
    ] {
        mark(mesh, x, y, wide, high);
    }
    for side in [-1.0, 1.0] {
        push_box(
            mesh,
            Vec3::new(side * half * 0.4, floor + size.y * 0.25, 0.03),
            Vec3::new(0.04, size.y * 0.5, 0.04),
            METAL,
        );
    }
    push_box(
        mesh,
        Vec3::new(0.0, floor + 0.03, 0.0),
        Vec3::new(size.x * 0.6, 0.06, size.z),
        METAL,
    );
}
