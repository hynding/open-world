//! How a surfboard is drawn: pointed at the nose, rounded at the tail, with a
//! stripe down its middle.

use crate::car_mesh::push_face;
use crate::primitives::shade;
use ow_math::Vec3;
use ow_port_render::MeshData;

/// The board, its stripe and its nose, as linear red, green, blue and alpha.
const BOARD: [f32; 4] = [0.93, 0.9, 0.8, 1.0];
const STRIPE: [f32; 4] = [0.75, 0.12, 0.08, 1.0];
/// Half the width of the stripe, as a share of the board's.
const STRIPE_SHARE: f32 = 0.05;
/// Half the width of the board from its nose to its tail, each with how far
/// along it is, as shares of its size.
const OUTLINE: [(f32, f32); 10] = [
    (0.0, 0.0),
    (0.03, 0.11),
    (0.1, 0.24),
    (0.22, 0.38),
    (0.42, 0.49),
    (0.55, 0.5),
    (0.74, 0.44),
    (0.88, 0.33),
    (0.96, 0.21),
    (1.0, 0.0),
];

/// Adds a board of `size` in metres, its width, thickness and length, that lies
/// on `floor` with its nose towards -Z.
pub(crate) fn push_surfboard(mesh: &mut MeshData, size: Vec3, floor: f32) {
    let at = |(along, half): (f32, f32), side: f32, up: f32| {
        Vec3::new(
            half * side * size.x,
            floor + up * size.y,
            (along - 0.5) * size.z,
        )
    };
    for pair in OUTLINE.windows(2) {
        let &[from, to] = pair else { continue };
        let line = |(along, half): (f32, f32)| (along, half.min(STRIPE_SHARE));
        // The top: a stripe with the board on both sides of it, and the bottom.
        let mut top = |a: Vec3, b: Vec3, c: Vec3, d: Vec3, color| {
            push_face(mesh, [a, b, c, d], color);
        };
        let (near, far) = (line(from), line(to));
        top(
            at(near, -1.0, 1.0),
            at(far, -1.0, 1.0),
            at(far, 1.0, 1.0),
            at(near, 1.0, 1.0),
            STRIPE,
        );
        top(
            at(near, 1.0, 1.0),
            at(far, 1.0, 1.0),
            at(to, 1.0, 1.0),
            at(from, 1.0, 1.0),
            BOARD,
        );
        top(
            at(from, -1.0, 1.0),
            at(to, -1.0, 1.0),
            at(far, -1.0, 1.0),
            at(near, -1.0, 1.0),
            BOARD,
        );
        top(
            at(from, 1.0, 0.0),
            at(to, 1.0, 0.0),
            at(to, -1.0, 0.0),
            at(from, -1.0, 0.0),
            shade(BOARD, 0.8),
        );
        // Its rails.
        top(
            at(from, 1.0, 1.0),
            at(to, 1.0, 1.0),
            at(to, 1.0, 0.0),
            at(from, 1.0, 0.0),
            shade(BOARD, 0.9),
        );
        top(
            at(from, -1.0, 0.0),
            at(to, -1.0, 0.0),
            at(to, -1.0, 1.0),
            at(from, -1.0, 1.0),
            shade(BOARD, 0.9),
        );
    }
}
