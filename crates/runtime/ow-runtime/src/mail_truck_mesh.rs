//! A mail truck: a small van like a box, with a short nose, a wide windscreen, a door to slide
//! on each side and a shutter at the back.

use crate::car_mesh::{CAB_GLASS, push_face, push_pane};
use crate::primitives::{push_box, push_wheel, shade};
use ow_math::Vec3;
use ow_port_render::MeshData;

/// Its width, height and length, in metres.
pub(crate) const MAIL_TRUCK_M: Vec3 = Vec3::new(1.95, 2.55, 4.5);
/// Where the nose, the windscreen's top and the cab end, from the front, in metres.
const NOSE_M: f32 = 0.75;
const SCREEN_M: f32 = 1.15;
const CAB_M: f32 = 2.05;
/// The heights of its floor, of the top of its nose and of its roof, in metres.
const FLOOR_M: f32 = 0.42;
const NOSE_TOP_M: f32 = 1.12;
const ROOF_M: f32 = 2.45;
/// How many steps the slope of the windscreen is made of.
const SCREEN_STEPS: u8 = 6;
/// The radius and the width of its wheels, and where its axles are from the front, in metres.
const WHEEL_M: (f32, f32) = (0.34, 0.2);
const AXLES_M: [f32; 2] = [0.85, 3.45];
/// How many slats the shutter at its back shows.
const SLATS: u8 = 6;

const DARK: [f32; 4] = [0.035, 0.035, 0.04, 1.0];
const STEEL: [f32; 4] = [0.4, 0.41, 0.43, 1.0];
const LAMP: [f32; 4] = [0.95, 0.93, 0.8, 1.0];
const TAIL: [f32; 4] = [0.4, 0.02, 0.02, 1.0];
const AMBER: [f32; 4] = [0.8, 0.35, 0.02, 1.0];
const BAND: [f32; 4] = [0.04, 0.1, 0.3, 1.0];

/// Adds one that faces -Z. `size` is its width, height and length with its wheels on the
/// `floor`, in metres.
pub(crate) fn push_mail_truck(mesh: &mut MeshData, size: Vec3, floor: f32, color: [f32; 4]) {
    let first = mesh.positions.len();
    push_as_built(mesh, color);
    push_windows(mesh);
    let own = MAIL_TRUCK_M;
    for position in mesh.positions.iter_mut().skip(first) {
        position[0] *= size.x / own.x;
        position[1] = floor + position[1] * size.y / own.y;
        position[2] *= size.z / own.z;
    }
}

/// Adds its windows. Each is told by how far out, up and back from its front it reaches, in
/// metres, and the way it faces.
fn push_windows(mesh: &mut MeshData) {
    let (out, long) = (MAIL_TRUCK_M.x * 0.5 - 0.06, MAIL_TRUCK_M.z);
    let (low, high) = (NOSE_TOP_M, ROOF_M - 0.12);
    // The windscreen leans back, from side to side between its pillars.
    let at = |x: f32, y: f32, z: f32| Vec3::new(x, y, z - long * 0.5);
    let wide = out - 0.05;
    push_face(
        mesh,
        [
            at(wide, low, NOSE_M + 0.03),
            at(-wide, low, NOSE_M + 0.03),
            at(-wide, high, SCREEN_M),
            at(wide, high, SCREEN_M),
        ],
        CAB_GLASS,
    );
    let along = (SCREEN_M + 0.1, CAB_M - 0.1);
    let panes = [
        ((-out, -out), (1.2, high), along, Vec3::X * -1.0),
        ((out, out), (1.2, high), along, Vec3::X),
    ];
    for (x, y, z, toward) in panes {
        let from = Vec3::new(x.0, y.0, z.0 - long * 0.5);
        let to = Vec3::new(x.1, y.1, z.1 - long * 0.5);
        push_pane(mesh, ((from + to) * 0.5, to - from), toward, CAB_GLASS);
    }
}

fn push_as_built(mesh: &mut MeshData, color: [f32; 4]) {
    let half_w = MAIL_TRUCK_M.x * 0.5;
    let (top, long) = (MAIL_TRUCK_M.y, MAIL_TRUCK_M.z);
    // Boxes by the least and the most of them, with what is along it told from its front.
    let mut part = |x: (f32, f32), y: (f32, f32), z: (f32, f32), color: [f32; 4]| {
        let from = Vec3::new(x.0, y.0, z.0 - long * 0.5);
        let to = Vec3::new(x.1, y.1, z.1 - long * 0.5);
        push_box(mesh, (from + to) * 0.5, to - from, color);
    };
    let both = |half: f32| (-half, half);
    let side_w = half_w - 0.03;
    // The frame, the nose with its grille, and the bumpers.
    part(both(0.6), (0.28, 0.5), (0.15, long - 0.1), DARK);
    part(both(side_w), (FLOOR_M, NOSE_TOP_M), (0.08, NOSE_M), color);
    part(both(0.45), (0.62, 0.86), (0.06, 0.1), DARK);
    part(both(half_w - 0.05), (0.34, 0.52), (0.0, 0.14), STEEL);
    part(both(half_w - 0.05), (0.34, 0.52), (long - 0.1, long), STEEL);
    // The windscreen leans back in steps so small that they look like a slope.
    let rise = (ROOF_M - 0.12 - NOSE_TOP_M) / f32::from(SCREEN_STEPS);
    let lean = (SCREEN_M - NOSE_M) / f32::from(SCREEN_STEPS);
    for step in 0..SCREEN_STEPS {
        let (up, back) = (f32::from(step) * rise, f32::from(step) * lean);
        let y = (NOSE_TOP_M + up, NOSE_TOP_M + up + rise);
        for x in [(-side_w, 0.1 - side_w), (side_w - 0.1, side_w)] {
            part(x, y, (NOSE_M + back, SCREEN_M + 0.1), color);
        }
    }
    // The cab below its windows, the box behind it, and one roof over both.
    part(both(side_w), (FLOOR_M, 1.2), (NOSE_M, CAB_M), color);
    part(both(side_w), (FLOOR_M, ROOF_M), (CAB_M, long - 0.06), color);
    part(
        both(side_w),
        (ROOF_M - 0.12, ROOF_M),
        (SCREEN_M - 0.1, CAB_M),
        color,
    );
    part(both(0.4), (ROOF_M, top), (2.5, 3.1), shade(color, 0.7));
    // The shutter at the back, with its slats and its handle.
    let slat = (ROOF_M - 0.25 - FLOOR_M - 0.15) / f32::from(SLATS);
    for step in 0..SLATS {
        let from = FLOOR_M + 0.15 + f32::from(step) * slat;
        let y = (from, from + slat - 0.02);
        part(
            both(side_w - 0.14),
            y,
            (long - 0.06, long - 0.03),
            shade(color, 0.82),
        );
    }
    part(both(0.12), (0.72, 0.76), (long - 0.03, long), DARK);
    for side in [-1.0_f32, 1.0] {
        let mut beside = |x: (f32, f32), y: (f32, f32), z: (f32, f32), color: [f32; 4]| {
            let (a, b) = (side * x.0, side * x.1);
            part((a.min(b), a.max(b)), y, z, color);
        };
        beside((0.62, 0.86), (0.66, 0.86), (0.05, 0.1), LAMP);
        beside((0.86, 0.93), (0.66, 0.86), (0.05, 0.1), AMBER);
        beside((0.8, 0.92), (0.75, 1.1), (long - 0.06, long - 0.02), TAIL);
        // The pillars round the window of the door, and the rail it slides on.
        for z in [SCREEN_M, CAB_M - 0.1] {
            beside(
                (side_w - 0.06, side_w),
                (1.2, ROOF_M - 0.12),
                (z, z + 0.1),
                color,
            );
        }
        beside(
            (side_w, half_w),
            (1.16, 1.2),
            (NOSE_M + 0.3, CAB_M + 0.9),
            STEEL,
        );
        // The mirror on its arm, and a band along the side.
        beside((side_w, half_w), (1.75, 1.8), (0.85, 0.9), DARK);
        beside((half_w - 0.02, half_w), (1.45, 1.85), (0.78, 0.86), DARK);
        beside(
            (side_w, side_w + 0.006),
            (0.98, 1.06),
            (0.12, long - 0.1),
            BAND,
        );
    }
    for side in [-1.0_f32, 1.0] {
        for axle in AXLES_M {
            let x = side * (half_w - WHEEL_M.1 * 0.5 - 0.01);
            let middle = Vec3::new(x, WHEEL_M.0, axle - long * 0.5);
            push_wheel(mesh, middle, WHEEL_M.0, WHEEL_M.1, DARK);
            let hub = middle + Vec3::X * (side * 0.015);
            push_wheel(mesh, hub, WHEEL_M.0 * 0.5, WHEEL_M.1, STEEL);
        }
    }
}
