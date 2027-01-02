//! The wheeled bins of houses, and the truck's arm that lifts them.

use crate::primitives::{push_box, push_wheel, shade};
use ow_math::{Quat, Vec3};
use ow_port_render::MeshData;

const DARK: [f32; 4] = [0.02, 0.02, 0.022, 1.0];
/// What goes into the bin at the kerb that the arm takes, and into the other one, by the
/// colour of the bin: the rest, and what is made into something new or into compost.
pub(crate) const REST: [f32; 4] = [0.035, 0.036, 0.04, 1.0];
pub(crate) const SORTED: [[f32; 4]; 2] = [[0.02, 0.09, 0.3, 1.0], [0.03, 0.16, 0.06, 1.0]];

/// The width at the top, the depth at the top and the height of one, in metres.
const BIN_M: Vec3 = Vec3::new(
    ow_built::WHEELED_BIN_M.0 as f32,
    ow_built::WHEELED_BIN_M.2 as f32,
    ow_built::WHEELED_BIN_M.1 as f32,
);
/// How wide its foot is, as a share of its top.
const FOOT: f32 = 0.78;
/// How high its lid begins, in metres, and the radius and the width of its wheels.
const LID_FROM_M: f32 = 0.98;
const WHEEL_M: (f32, f32) = (0.1, 0.05);

/// Adds one with the middle of its foot at `at`, turned by `turn`. Unturned its front looks
/// along -Z, and its wheels and its handle are behind.
pub(crate) fn push_wheeled_bin(mesh: &mut MeshData, at: Vec3, turn: Quat, color: [f32; 4]) {
    let first = mesh.positions.len();
    let half = Vec3::new(BIN_M.x, 0.0, BIN_M.z) * 0.5;
    // The body, narrower below.
    let from = mesh.positions.len();
    let middle_m = (LID_FROM_M + 0.05) * 0.5;
    push_box(
        mesh,
        Vec3::new(0.0, middle_m, 0.0),
        Vec3::new(BIN_M.x * 0.94, LID_FROM_M - 0.05, BIN_M.z * 0.86),
        color,
    );
    for position in mesh.positions.iter_mut().skip(from) {
        if position[1] < middle_m {
            position[0] *= FOOT;
            position[2] *= FOOT;
        }
    }
    // The lid over its edge, and the bar it is pulled by.
    push_box(
        mesh,
        Vec3::new(0.0, (LID_FROM_M + BIN_M.y) * 0.5, -0.02),
        Vec3::new(BIN_M.x, BIN_M.y - LID_FROM_M, BIN_M.z * 0.92),
        shade(color, 1.25),
    );
    push_box(
        mesh,
        Vec3::new(0.0, LID_FROM_M - 0.03, half.z - 0.02),
        Vec3::new(BIN_M.x * 0.8, 0.04, 0.04),
        shade(color, 0.7),
    );
    for side in [-1.0_f32, 1.0] {
        let middle = Vec3::new(side * half.x * 0.78, WHEEL_M.0, half.z * 0.72);
        push_wheel(mesh, middle, WHEEL_M.0, WHEEL_M.1, DARK);
    }
    for position in mesh.positions.iter_mut().skip(first) {
        *position = (at + turn * Vec3::from_array(*position)).to_array();
    }
    for normal in mesh.normals.iter_mut().skip(first) {
        *normal = (turn * Vec3::from_array(*normal)).to_array();
    }
}
