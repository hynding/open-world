//! A street sweeper: a small truck with round brushes by its front wheels, a mouth under its
//! middle, and a hopper for what it takes up.

use crate::car_mesh::{CAB_GLASS, push_pane};
use crate::primitives::{push_box, push_wheel, shade};
use ow_math::Vec3;
use ow_port_render::MeshData;

/// Its width, height and length, in metres.
pub(crate) const SWEEPER_M: Vec3 = Vec3::new(2.2, 2.9, 5.6);
/// Where the cab and the hopper end, from the front, in metres.
const CAB_M: f32 = 1.9;
const HOPPER_ENDS_M: f32 = 5.35;
/// The height of the bottom of the cab, and of the hopper's top, in metres.
const FLOOR_M: f32 = 0.55;
const HOPPER_M: f32 = 2.55;
/// The radius and the width of its wheels, and where its axles are from the front, in metres.
const WHEEL_M: (f32, f32) = (0.42, 0.28);
const AXLES_M: [f32; 2] = [1.15, 4.35];
/// The radius of a round brush, how far its middle is from the middle of the sweeper and from
/// its front, in metres.
const BRUSH_M: f32 = 0.42;
const BRUSH_AT_M: (f32, f32) = (0.72, 2.45);
/// How many boxes a brush is made of, each across it and turned from the last.
const BRUSH_ARMS: u8 = 4;

const DARK: [f32; 4] = [0.035, 0.035, 0.04, 1.0];
const STEEL: [f32; 4] = [0.3, 0.31, 0.33, 1.0];
const LAMP: [f32; 4] = [0.95, 0.93, 0.8, 1.0];
const TAIL: [f32; 4] = [0.4, 0.02, 0.02, 1.0];
const AMBER: [f32; 4] = [0.8, 0.35, 0.02, 1.0];
const BRISTLES: [f32; 4] = [0.55, 0.36, 0.06, 1.0];

/// Adds one that faces -Z. `size` is its width, height and length with its wheels on the
/// `floor`, in metres.
pub(crate) fn push_sweeper(mesh: &mut MeshData, size: Vec3, floor: f32, color: [f32; 4]) {
    let first = mesh.positions.len();
    push_as_built(mesh, color);
    push_windows(mesh);
    let own = SWEEPER_M;
    for position in mesh.positions.iter_mut().skip(first) {
        position[0] *= size.x / own.x;
        position[1] = floor + position[1] * size.y / own.y;
        position[2] *= size.z / own.z;
    }
}

/// Adds its windows. Each is told by how far out, up and back from its front it reaches, in
/// metres, and the way it faces.
fn push_windows(mesh: &mut MeshData) {
    let (out, long) = (SWEEPER_M.x * 0.45, SWEEPER_M.z);
    let (up, along) = ((1.2, 2.35), (0.1, CAB_M - 0.15));
    let panes = [
        ((-out, out), up, (along.0, along.0), Vec3::Z * -1.0),
        ((-out, out), up, (along.1, along.1), Vec3::Z),
        ((-out, -out), up, along, Vec3::X * -1.0),
        ((out, out), up, along, Vec3::X),
    ];
    for (x, y, z, toward) in panes {
        let from = Vec3::new(x.0, y.0, z.0 - long * 0.5);
        let to = Vec3::new(x.1, y.1, z.1 - long * 0.5);
        push_pane(mesh, ((from + to) * 0.5, to - from), toward, CAB_GLASS);
    }
}

fn push_as_built(mesh: &mut MeshData, color: [f32; 4]) {
    let half_w = SWEEPER_M.x * 0.5;
    let (top, long) = (SWEEPER_M.y, SWEEPER_M.z);
    // Boxes by the least and the most of them, with what is along it told from its front.
    let mut part = |x: (f32, f32), y: (f32, f32), z: (f32, f32), color: [f32; 4]| {
        let from = Vec3::new(x.0, y.0, z.0 - long * 0.5);
        let to = Vec3::new(x.1, y.1, z.1 - long * 0.5);
        push_box(mesh, (from + to) * 0.5, to - from, color);
    };
    let both = |half: f32| (-half, half);
    // The frame, and the cab, which is nearly all glass.
    part(both(0.5), (0.45, 0.8), (0.2, long - 0.1), DARK);
    part(
        both(half_w * 0.94),
        (FLOOR_M, 1.2),
        (0.06, CAB_M - 0.05),
        color,
    );
    part(both(half_w * 0.94), (2.35, 2.5), (0.04, CAB_M), color);
    part(both(half_w * 0.9), (0.42, 0.62), (0.0, 0.3), STEEL);
    // The hopper, with its door, the pipe that goes up into it, and the box of its fan.
    part(
        both(half_w * 0.96),
        (1.05, HOPPER_M),
        (CAB_M + 0.15, HOPPER_ENDS_M),
        color,
    );
    part(
        both(half_w * 0.8),
        (1.2, HOPPER_M - 0.12),
        (HOPPER_ENDS_M, long),
        shade(color, 0.8),
    );
    part(
        both(half_w * 0.5),
        (HOPPER_M, top - 0.12),
        (CAB_M + 0.4, CAB_M + 1.6),
        shade(color, 0.7),
    );
    part((0.35, 0.65), (0.35, 1.1), (2.95, 3.25), DARK);
    // The mouth close over the road, and a broom as wide as the sweeper behind it.
    part(both(half_w * 0.88), (0.06, 0.34), (2.95, 3.35), STEEL);
    part(both(half_w * 0.88), (0.02, 0.4), (3.45, 3.72), BRISTLES);
    // The lamp that turns on its roof.
    part((-0.12, 0.12), (HOPPER_M - 0.05, top), (1.3, 1.54), AMBER);
    for side in [-1.0_f32, 1.0] {
        let mut beside = |x: (f32, f32), y: (f32, f32), z: (f32, f32), color: [f32; 4]| {
            let (a, b) = (side * x.0, side * x.1);
            part((a.min(b), a.max(b)), y, z, color);
        };
        // Lamps, the pillars and the mirrors of the cab.
        beside((0.62, 0.92), (0.75, 0.95), (0.03, 0.08), LAMP);
        beside((0.8, 1.0), (0.85, 1.1), (long - 0.03, long), TAIL);
        for z in [0.08, 0.95, CAB_M - 0.2] {
            let x = (half_w * 0.86, half_w * 0.94);
            beside(x, (1.2, 2.35), (z, z + 0.08), color);
        }
        beside((half_w - 0.06, half_w), (1.55, 1.95), (0.02, 0.1), DARK);
        // A band in amber and one in white along the hopper.
        let x = (half_w * 0.96, half_w * 0.96 + 0.006);
        beside(x, (1.35, 1.5), (CAB_M + 0.2, HOPPER_ENDS_M - 0.05), AMBER);
        beside(x, (1.5, 1.6), (CAB_M + 0.2, HOPPER_ENDS_M - 0.05), LAMP);
        // The arm of a round brush.
        let x = (BRUSH_AT_M.0 - 0.08, BRUSH_AT_M.0 + 0.08);
        beside(
            x,
            (0.36, 0.95),
            (BRUSH_AT_M.1 - 0.08, BRUSH_AT_M.1 + 0.08),
            STEEL,
        );
    }
    for side in [-1.0_f32, 1.0] {
        let middle = Vec3::new(side * BRUSH_AT_M.0, 0.0, BRUSH_AT_M.1 - long * 0.5);
        push_round_brush(mesh, middle);
        for axle in AXLES_M {
            let x = side * (half_w - WHEEL_M.1 * 0.5 - 0.02);
            let middle = Vec3::new(x, WHEEL_M.0, axle - long * 0.5);
            push_wheel(mesh, middle, WHEEL_M.0, WHEEL_M.1, DARK);
            let hub = middle + Vec3::X * (side * 0.02);
            push_wheel(mesh, hub, WHEEL_M.0 * 0.5, WHEEL_M.1, STEEL);
        }
    }
}

/// Adds a brush that lies on the ground round a point there: bristles under a plate.
fn push_round_brush(mesh: &mut MeshData, middle: Vec3) {
    let side_m = BRUSH_M * 2.0;
    for arm in 0..BRUSH_ARMS {
        let turn_rad = f32::from(arm) * std::f32::consts::PI / f32::from(BRUSH_ARMS);
        let first = mesh.positions.len();
        let across = side_m * 0.42;
        push_box(
            mesh,
            Vec3::Y * 0.12,
            Vec3::new(side_m, 0.22, across),
            BRISTLES,
        );
        push_box(
            mesh,
            Vec3::Y * 0.27,
            Vec3::new(side_m * 0.72, 0.08, across * 0.72),
            DARK,
        );
        let turn = ow_math::Quat::from_rotation_y(turn_rad);
        let last = mesh.positions.len();
        for at in first..last {
            if let Some(position) = mesh.positions.get_mut(at) {
                *position = (turn * Vec3::from(*position) + middle).into();
            }
            if let Some(normal) = mesh.normals.get_mut(at) {
                *normal = (turn * Vec3::from(*normal)).into();
            }
        }
    }
}
