//! A food truck: a tall van with a kitchen in it and a long window on its
//! right side to sell through.

use crate::car_mesh::{CAB_GLASS, push_face, push_pane};
use crate::primitives::{push_box, push_wheel, shade};
use ow_math::Vec3;
use ow_port_render::MeshData;

/// A food truck's width, height and length, in metres.
pub(crate) const TRUCK_M: Vec3 = Vec3::new(2.1, 2.95, 6.0);
/// The top of the floor inside, from the ground, in metres.
pub(crate) const TRUCK_FLOOR_M: f32 = 0.44;
/// Where the window starts and ends along the truck, from its middle to the
/// back, and how high its sill and its top are, in metres.
const WINDOW_M: ((f32, f32), (f32, f32)) = ((-1.35, 1.35), (1.38, 2.5));
/// How thick the walls are, in metres.
const WALL_M: f32 = 0.05;
/// How high the body is off the ground, in metres.
const CLEAR_M: f32 = 0.36;
/// The length and height of the bonnet, in metres.
const BONNET_M: (f32, f32) = (0.55, 1.35);
/// How far out the awning goes, how far it rises, and how many stripes it
/// has.
const AWNING_M: (f32, f32) = (0.85, 0.14);
const STRIPES: u8 = 8;
/// How far over the window it begins, and how far its edge hangs down, in metres.
const AWNING_LIFT_M: f32 = 0.08;
const HEM_M: f32 = 0.1;
/// How far out the shelf under the window goes, in metres.
const SHELF_M: f32 = 0.28;
/// Where the top of the fan on the roof is: to the right of the middle, over the ground and behind
/// the middle, in metres.
pub(crate) const FAN_AT_M: Vec3 = Vec3::new(-0.375, TRUCK_M.y, 0.0);
/// How high the fan on the roof is, in metres.
const FAN_M: f32 = 0.2;
/// The radius and width of its wheels, in metres.
const WHEEL_M: (f32, f32) = (0.38, 0.24);

/// How many lamps hang under the awning.
pub(crate) const TRUCK_LAMPS: u8 = 7;

const DARK: [f32; 4] = [0.05, 0.05, 0.055, 1.0];
const STEEL: [f32; 4] = [0.42, 0.43, 0.45, 1.0];
const LINING: [f32; 4] = [0.6, 0.6, 0.58, 1.0];
const WHITE: [f32; 4] = [0.82, 0.8, 0.75, 1.0];
const LAMP: [f32; 4] = [0.95, 0.93, 0.8, 1.0];
const TAIL: [f32; 4] = [0.4, 0.02, 0.02, 1.0];
/// Sauces on the shelf, by their colours.
const SAUCES: [[f32; 4]; 3] = [
    [0.55, 0.03, 0.02, 1.0],
    [0.75, 0.5, 0.03, 1.0],
    [0.12, 0.3, 0.05, 1.0],
];

/// Adds a food truck that faces -Z. `size` is its width, height and length
/// with its wheels on the `floor`, in metres; the shelf and the awning go
/// past its right side.
pub(crate) fn push_food_truck(mesh: &mut MeshData, size: Vec3, floor: f32, color: [f32; 4]) {
    let first = mesh.positions.len();
    push_as_built(mesh, color);
    push_windows(mesh);
    let grown = Vec3::new(size.x / TRUCK_M.x, size.y / TRUCK_M.y, size.z / TRUCK_M.z);
    for position in mesh.positions.iter_mut().skip(first) {
        position[0] *= grown.x;
        position[1] = floor + position[1] * grown.y;
        position[2] *= grown.z;
    }
}

/// Where a lamp under the awning hangs, from the ground under the middle of the
/// truck, in metres.
pub(crate) fn truck_lamp(number: u8) -> Vec3 {
    let ((from, to), (_, lintel)) = WINDOW_M;
    let along = (f32::from(number) + 0.5) / f32::from(TRUCK_LAMPS);
    Vec3::new(
        TRUCK_M.x * 0.5 + AWNING_M.0 - 0.08,
        lintel + AWNING_LIFT_M + AWNING_M.1 - HEM_M - 0.03,
        from + (to - from) * along,
    )
}

/// Adds its windows. Each is told by how far out, up and back from its front it reaches, in
/// metres, and the way it faces.
fn push_windows(mesh: &mut MeshData) {
    let (half_w, long) = (TRUCK_M.x * 0.5, TRUCK_M.z);
    let (wide, out, front) = (half_w * 0.88, half_w + 0.01, BONNET_M.0);
    let along = (front + 0.16, front + 0.86);
    let panes = [
        (
            (-wide, wide),
            (1.5, 2.42),
            (front - 0.02, front - 0.02),
            Vec3::Z * -1.0,
        ),
        ((-out, -out), (1.5, 2.3), along, Vec3::X * -1.0),
        ((out, out), (1.5, 2.3), along, Vec3::X),
    ];
    for (x, y, z, toward) in panes {
        let from = Vec3::new(x.0, y.0, z.0 - long * 0.5);
        let to = Vec3::new(x.1, y.1, z.1 - long * 0.5);
        push_pane(mesh, ((from + to) * 0.5, to - from), toward, CAB_GLASS);
    }
}

/// The truck at its own size with its wheels at a height of 0.
fn push_as_built(mesh: &mut MeshData, color: [f32; 4]) {
    let (half_w, top, half_l) = (TRUCK_M.x * 0.5, TRUCK_M.y - FAN_M, TRUCK_M.z * 0.5);
    let ((window_from, window_to), (sill, lintel)) = WINDOW_M;
    let front = -half_l + BONNET_M.0;
    // A box by the least and the most of it.
    let mut part = |from: (f32, f32, f32), to: (f32, f32, f32), color: [f32; 4]| {
        let (from, to) = (
            Vec3::new(from.0, from.1, from.2),
            Vec3::new(to.0, to.1, to.2),
        );
        push_box(mesh, (from + to) * 0.5, to - from, color);
    };
    let inner = half_w - WALL_M;
    // The left wall, the back, the roof, the floor and the front.
    part((-half_w, CLEAR_M, front), (-inner, top, half_l), color);
    part(
        (-inner, CLEAR_M, half_l - WALL_M),
        (inner, top, half_l),
        color,
    );
    part((-inner, top - WALL_M, front), (inner, top, half_l), WHITE);
    part(
        (-inner, CLEAR_M, front),
        (inner, TRUCK_FLOOR_M, half_l),
        DARK,
    );
    part(
        (-inner, CLEAR_M, front),
        (inner, top, front + WALL_M),
        color,
    );
    // The right wall, round the window.
    let mut right = |z: (f32, f32), y: (f32, f32)| {
        part((inner, y.0, z.0), (half_w, y.1, z.1), color);
    };
    right((front, window_from), (CLEAR_M, top));
    right((window_to, half_l), (CLEAR_M, top));
    right((window_from, window_to), (CLEAR_M, sill));
    right((window_from, window_to), (lintel, top));
    // The bonnet, with its grille, its lamps and the bumper.
    part(
        (-half_w * 0.94, CLEAR_M, -half_l + 0.06),
        (half_w * 0.94, BONNET_M.1, front),
        color,
    );
    part(
        (-half_w * 0.5, 0.62, -half_l + 0.04),
        (half_w * 0.5, 1.08, -half_l + 0.07),
        DARK,
    );
    part(
        (-half_w, CLEAR_M, -half_l),
        (half_w, CLEAR_M + 0.18, -half_l + 0.14),
        STEEL,
    );
    part(
        (-half_w, CLEAR_M, half_l - 0.02),
        (half_w, CLEAR_M + 0.14, half_l + 0.02),
        STEEL,
    );
    for side in [-1.0_f32, 1.0] {
        // A box on one side, by how far out it starts and ends.
        let mut beside = |x: (f32, f32), y: (f32, f32), z: (f32, f32), color: [f32; 4]| {
            let (a, b) = (side * x.0, side * x.1);
            part((a.min(b), y.0, z.0), (a.max(b), y.1, z.1), color);
        };
        let lamp_z = (-half_l + 0.03, -half_l + 0.07);
        beside((0.6, 0.88), (0.74, 0.98), lamp_z, LAMP);
        let tail_z = (half_l - 0.01, half_l + 0.02);
        beside((0.82, 0.98), (0.85, 1.2), tail_z, TAIL);
        // The mirror.
        let mirror_z = (front + 0.02, front + 0.08);
        beside((half_w, half_w + 0.2), (1.6, 1.95), mirror_z, DARK);
        // A line of paint along the body.
        let along = (front + 0.02, half_l - 0.02);
        beside((half_w, half_w + 0.008), (0.98, 1.12), along, WHITE);
    }
    // The kitchen against the far wall: a bench, what cooks on it, and the
    // hood over it.
    let kitchen = |far: f32| (-inner + far, window_from - 0.2, window_to + 0.6);
    let (x, from, to) = kitchen(0.0);
    part((x, TRUCK_FLOOR_M, from), (x + 0.55, 1.34, to), STEEL);
    part((x, 1.34, from), (x + 0.02, 2.2, to), LINING);
    part((x, 2.2, from), (x + 0.6, 2.62, to), shade(STEEL, 0.8));
    for (number, z) in [-0.9_f32, -0.35, 0.3, 0.8].into_iter().enumerate() {
        let high = 0.12 + 0.07 * (number % 3) as f32;
        let pot = shade(STEEL, 0.5 + 0.15 * (number % 2) as f32);
        part((x + 0.12, 1.34, z), (x + 0.42, 1.34 + high, z + 0.32), pot);
    }
    // The shelf outside, with sauces and napkins on it.
    part(
        (half_w - 0.02, sill - 0.04, window_from),
        (half_w + SHELF_M, sill, window_to),
        STEEL,
    );
    for (number, sauce) in SAUCES.into_iter().enumerate() {
        let z = window_from + 0.14 + number as f32 * 0.09;
        let x = half_w + SHELF_M - 0.12;
        part((x, sill, z), (x + 0.055, sill + 0.17, z + 0.055), sauce);
    }
    let x = half_w + SHELF_M - 0.2;
    part(
        (x, sill, window_to - 0.3),
        (x + 0.13, sill + 0.12, window_to - 0.16),
        WHITE,
    );
    // The list of what there is, behind the window, and its lines of chalk.
    let list = (window_to + 0.2, window_to + 1.1);
    part((half_w, 1.2, list.0), (half_w + 0.02, 2.35, list.1), DARK);
    for line in 0..7_u8 {
        let y = 2.22 - f32::from(line) * 0.145;
        let short = 0.12 * f32::from((line * 5 + 2) % 4);
        let (from, to) = if line == 0 {
            (list.0 + 0.2, list.1 - 0.2)
        } else {
            (list.0 + 0.08, list.1 - 0.12 - short)
        };
        part(
            (half_w + 0.02, y, from),
            (half_w + 0.026, y + 0.045, to),
            WHITE,
        );
    }
    // What the roof carries: the fan over the kitchen.
    let (fan, half) = (FAN_AT_M, 0.35);
    part(
        (fan.x - half, top, fan.z - half),
        (fan.x + half, top + FAN_M, fan.z + half),
        STEEL,
    );
    // The awning, in stripes, seen from above and from below.
    let long = (window_to - window_from) / f32::from(STRIPES);
    let (out, rises) = AWNING_M;
    for stripe in 0..STRIPES {
        let z = window_from + f32::from(stripe) * long;
        let cloth = if stripe % 2 == 0 { WHITE } else { color };
        let at =
            |out: f32, up: f32, z: f32| Vec3::new(half_w + out, lintel + AWNING_LIFT_M + up, z);
        let (a, b) = (at(0.0, 0.0, z), at(out, rises, z));
        let (c, d) = (at(out, rises, z + long), at(0.0, 0.0, z + long));
        push_face(mesh, [a, d, c, b], cloth);
        push_face(mesh, [a, b, c, d], shade(cloth, 0.6));
        let hem = Vec3::new(0.0, HEM_M, 0.0);
        push_face(mesh, [b - hem, b, c, c - hem], cloth);
        push_face(mesh, [b - hem, c - hem, c, b], shade(cloth, 0.6));
    }
    let (radius, wide) = WHEEL_M;
    for side in [-1.0, 1.0] {
        for along in [-0.3, 0.3] {
            let middle = Vec3::new(
                side * (half_w - wide * 0.5 + 0.01),
                radius,
                TRUCK_M.z * along,
            );
            push_wheel(mesh, middle, radius, wide, DARK);
        }
    }
}
