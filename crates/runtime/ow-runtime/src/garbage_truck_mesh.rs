//! A garbage truck that lifts bins with an arm on its right side.

use crate::bin_mesh::{REST, push_wheeled_bin};
use crate::car_mesh::{CAB_GLASS, push_pane};
use crate::primitives::{push_box, push_wheel, shade};
use ow_math::{Quat, Vec3};
use ow_port_render::MeshData;
use std::f32::consts::{FRAC_PI_2, PI};

/// Its width, height and length, in metres.
pub(crate) const GARBAGE_TRUCK_M: Vec3 = Vec3::new(2.5, 3.6, 9.0);
/// How far behind its front the arm is, in metres.
pub(crate) const ARM_BEHIND_FRONT_M: f32 = 2.75;
/// How far off the edge of the road its right side keeps, in metres.
pub(crate) const KEEPS_OFF_EDGE_M: f64 = 0.3;
/// How far from its side the bin is that it reaches for, in metres.
const REACH_M: f32 = 1.95;
/// The height of the frame, of the bottom of the body and of the edge of the hopper, in
/// metres.
const FRAME_M: (f32, f32) = (0.62, 1.05);
const HOPPER_M: f32 = 2.75;
/// Where the cab ends, and where the hopper does, from the front, in metres.
const CAB_M: f32 = 2.1;
const HOPPER_ENDS_M: f32 = 4.1;
/// The radius and the width of its wheels, and where its axles are from the front, in
/// metres.
const WHEEL_M: (f32, f32) = (0.52, 0.32);
const AXLES_M: [f32; 3] = [1.35, 6.3, 7.5];

const DARK: [f32; 4] = [0.035, 0.035, 0.04, 1.0];
const STEEL: [f32; 4] = [0.3, 0.31, 0.33, 1.0];
const LAMP: [f32; 4] = [0.95, 0.93, 0.8, 1.0];
const TAIL: [f32; 4] = [0.4, 0.02, 0.02, 1.0];
const AMBER: [f32; 4] = [0.8, 0.35, 0.02, 1.0];
/// The colour of the body behind the cab.
const BODY: [f32; 4] = [0.05, 0.2, 0.11, 1.0];

/// How many times as large as it is built one of a `size` in metres is.
fn by_its_own(size: Vec3) -> Vec3 {
    let own = GARBAGE_TRUCK_M;
    Vec3::new(size.x / own.x, size.y / own.y, size.z / own.z)
}

/// Where its arm is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Arm {
    /// Against its side.
    In,
    /// Out, with a bin in its grip.
    Out,
    /// Up, with the bin upside down over the hopper.
    Over,
}

/// Adds one that faces -Z. `size` is its width, height and length with its wheels on the
/// `floor`, in metres; the arm goes past its right side.
pub(crate) fn push_garbage_truck(
    mesh: &mut MeshData,
    size: Vec3,
    floor: f32,
    color: [f32; 4],
    arm: Arm,
) {
    let first = mesh.positions.len();
    push_as_built(mesh, color, arm);
    push_windows(mesh);
    let grown = by_its_own(size);
    for position in mesh.positions.iter_mut().skip(first) {
        position[0] *= grown.x;
        position[1] = floor + position[1] * grown.y;
        position[2] *= grown.z;
    }
}

/// Adds its windows. Each is told by how far out, up and back from its front it reaches, in
/// metres, and the way it faces.
fn push_windows(mesh: &mut MeshData) {
    let (out, long) = (GARBAGE_TRUCK_M.x * 0.5 + 0.012, GARBAGE_TRUCK_M.z);
    let wide = GARBAGE_TRUCK_M.x * 0.47;
    let panes = [
        ((-wide, wide), (1.75, 2.7), (0.064, 0.1), Vec3::Z * -1.0),
        ((-out, -out), (1.8, 2.65), (0.35, 1.45), Vec3::X * -1.0),
        ((out, out), (1.8, 2.65), (0.35, 1.45), Vec3::X),
    ];
    for (x, y, z, toward) in panes {
        let from = Vec3::new(x.0, y.0, z.0 - long * 0.5);
        let to = Vec3::new(x.1, y.1, z.1 - long * 0.5);
        push_pane(mesh, ((from + to) * 0.5, to - from), toward, CAB_GLASS);
    }
}

fn push_as_built(mesh: &mut MeshData, color: [f32; 4], arm: Arm) {
    let half_w = GARBAGE_TRUCK_M.x * 0.5;
    let (top, long) = (GARBAGE_TRUCK_M.y, GARBAGE_TRUCK_M.z);
    // Boxes by the least and the most of them, with what is along it told from its front.
    let mut part = |x: (f32, f32), y: (f32, f32), z: (f32, f32), color: [f32; 4]| {
        let from = Vec3::new(x.0, y.0, z.0 - long * 0.5);
        let to = Vec3::new(x.1, y.1, z.1 - long * 0.5);
        push_box(mesh, (from + to) * 0.5, to - from, color);
    };
    let both = |half: f32| (-half, half);
    // The frame, the cab with its windows, and the bumper with its lamps.
    part(both(0.5), FRAME_M, (0.3, long - 0.1), DARK);
    part(both(half_w), (0.75, 2.95), (0.08, CAB_M), color);
    part(both(half_w * 0.55), (0.95, 1.45), (0.05, 0.1), DARK);
    part(both(half_w), (0.42, 0.75), (0.0, 0.4), STEEL);
    part(both(half_w * 0.5), (2.95, 3.05), (0.5, 0.75), AMBER);
    for side in [-1.0_f32, 1.0] {
        let mut beside = |x: (f32, f32), y: (f32, f32), z: (f32, f32), color: [f32; 4]| {
            let (a, b) = (side * x.0, side * x.1);
            part((a.min(b), a.max(b)), y, z, color);
        };
        beside((0.72, 1.08), (0.8, 1.0), (0.05, 0.1), LAMP);
        beside((0.95, 1.15), (0.9, 1.15), (long - 0.04, long), TAIL);
        // The hopper is open above; the arm goes along its right side, in a slot.
        beside(
            (half_w - 0.32, half_w - 0.2),
            (FRAME_M.1, HOPPER_M),
            (CAB_M + 0.12, HOPPER_ENDS_M),
            BODY,
        );
        // Ribs along the body.
        for rib in 0..4_u8 {
            let z = HOPPER_ENDS_M + 0.5 + f32::from(rib) * 1.1;
            let y = (FRAME_M.1, top - 0.12);
            beside((half_w - 0.02, half_w), y, (z, z + 0.1), shade(BODY, 0.75));
        }
    }
    let inner = half_w - 0.2;
    part(
        both(inner),
        (FRAME_M.1, HOPPER_M),
        (CAB_M + 0.12, CAB_M + 0.22),
        BODY,
    );
    part(
        both(inner - 0.1),
        (FRAME_M.1, FRAME_M.1 + 0.35),
        (CAB_M + 0.2, HOPPER_ENDS_M),
        DARK,
    );
    // The body, with a line of paint and the door at its back.
    part(
        both(half_w - 0.02),
        (FRAME_M.1, top - 0.1),
        (HOPPER_ENDS_M, long - 0.55),
        BODY,
    );
    part(
        both(half_w * 0.82),
        (top - 0.1, top),
        (HOPPER_ENDS_M, long - 0.7),
        BODY,
    );
    part(
        both(half_w - 0.01),
        (1.75, 2.0),
        (HOPPER_ENDS_M + 0.02, long - 0.56),
        color,
    );
    part(
        both(half_w * 0.94),
        (0.9, top - 0.25),
        (long - 0.55, long - 0.02),
        shade(BODY, 0.8),
    );
    // Its arm.
    let z = (ARM_BEHIND_FRONT_M - 0.12, ARM_BEHIND_FRONT_M + 0.12);
    let mast = (half_w - 0.2, half_w - 0.04);
    let grip_z = (ARM_BEHIND_FRONT_M - 0.42, ARM_BEHIND_FRONT_M + 0.42);
    let bin = match arm {
        Arm::In => {
            part(mast, (FRAME_M.0, 1.7), z, STEEL);
            part((half_w - 0.12, half_w), (0.7, 0.95), grip_z, AMBER);
            None
        }
        Arm::Out => {
            part(mast, (FRAME_M.0, 1.0), z, STEEL);
            let near = half_w + REACH_M - 0.42;
            part((half_w - 0.1, near), (0.68, 0.84), z, STEEL);
            part((near - 0.08, near), (0.55, 0.95), grip_z, AMBER);
            for at in [grip_z.0, grip_z.1 - 0.06] {
                part((near, near + 0.75), (0.62, 0.8), (at, at + 0.06), AMBER);
            }
            Some((
                Vec3::new(half_w + REACH_M, 0.0, 0.0),
                Quat::from_rotation_y(FRAC_PI_2),
            ))
        }
        Arm::Over => {
            part(mast, (FRAME_M.0, HOPPER_M + 0.55), z, STEEL);
            let up = (HOPPER_M + 0.4, HOPPER_M + 0.55);
            part((half_w - 0.4, half_w), up, grip_z, AMBER);
            // Its lid hangs open over the hopper.
            let tipped = Quat::from_rotation_z(PI * 0.78) * Quat::from_rotation_y(FRAC_PI_2);
            Some((Vec3::new(half_w - 0.1, HOPPER_M + 1.15, 0.0), tipped))
        }
    };
    for axle in AXLES_M {
        for side in [-1.0_f32, 1.0] {
            let x = side * (half_w - WHEEL_M.1 * 0.5 - 0.01);
            let middle = Vec3::new(x, WHEEL_M.0, axle - long * 0.5);
            push_wheel(mesh, middle, WHEEL_M.0, WHEEL_M.1, DARK);
            let hub = Vec3::new(x + side * 0.02, WHEEL_M.0, axle - long * 0.5);
            push_wheel(mesh, hub, WHEEL_M.0 * 0.5, WHEEL_M.1, STEEL);
        }
    }
    if let Some((at, turn)) = bin {
        let along = Vec3::new(0.0, 0.0, ARM_BEHIND_FRONT_M - long * 0.5);
        push_wheeled_bin(mesh, at + along, turn, REST);
    }
}

/// Where the bin that a truck reaches for stands, from the ground under the truck's middle:
/// metres to its right and ahead of it.
pub(crate) fn reached_m(size: Vec3) -> (f64, f64) {
    let grown = by_its_own(size);
    (
        f64::from((GARBAGE_TRUCK_M.x * 0.5 + REACH_M) * grown.x),
        f64::from((GARBAGE_TRUCK_M.z * 0.5 - ARM_BEHIND_FRONT_M) * grown.z),
    )
}
