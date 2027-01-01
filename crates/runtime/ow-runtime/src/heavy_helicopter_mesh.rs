//! A heavy helicopter of no real make: a wide cabin with two engines on top, a tail with a
//! rotor of four blades, and three wheels. Its main rotor is drawn apart because it turns.

use crate::apart::Marks;
use crate::car_mesh::{GLASS, push_line};
use crate::loft::{Oval, oval, push_loft};
use crate::plane_mesh::push_wing;
use crate::primitives::{push_box, push_wheel, shade};
use ow_math::{Quat, Vec3};
use ow_port_render::MeshData;
use ow_vehicles::helicopter_part;

/// The size it is drawn from: its height from the wheels to the rotor and its length, in
/// metres. Everything below is in metres for one of that size.
const DRAWN_AT: (f32, f32) = (4.9, 15.6);
const METAL: [f32; 4] = [0.3, 0.31, 0.33, 1.0];
const DARK: [f32; 4] = [0.04, 0.04, 0.045, 1.0];
const BLADE: [f32; 4] = [0.09, 0.09, 0.1, 1.0];
const TIP: [f32; 4] = [0.85, 0.7, 0.1, 1.0];
const BAND: [f32; 4] = [0.85, 0.85, 0.83, 1.0];
/// How many blades its main rotor has.
const BLADES: u8 = 4;

const BODY: [Oval; 12] = [
    oval(-5.0, (0.12, 0.12), -0.62),
    oval(-4.85, (0.55, 0.38), -0.58),
    oval(-4.5, (0.86, 0.6), -0.45),
    oval(-3.9, (1.06, 0.88), -0.24),
    oval(-3.2, (1.16, 1.06), -0.1),
    oval(-2.2, (1.2, 1.1), -0.08),
    oval(1.9, (1.2, 1.1), -0.08),
    oval(3.0, (0.95, 0.85), 0.14),
    oval(4.2, (0.5, 0.5), 0.45),
    oval(5.2, (0.34, 0.36), 0.56),
    oval(9.2, (0.2, 0.24), 0.78),
    oval(9.9, (0.12, 0.16), 0.84),
];
/// The pieces of the body that are glass in front of the crew.
const WINDSCREEN: std::ops::RangeInclusive<usize> = 1..=3;
/// The cowl over the engines and the gearbox.
const COWL: [Oval; 6] = [
    oval(-2.3, (0.3, 0.2), 1.12),
    oval(-1.9, (0.72, 0.42), 1.2),
    oval(-0.8, (0.84, 0.6), 1.26),
    oval(1.2, (0.8, 0.58), 1.24),
    oval(2.6, (0.5, 0.36), 1.05),
    oval(3.3, (0.2, 0.15), 0.9),
];
/// Where the small rotor turns: how far to the left, how high and how far back, in metres, and
/// how long its blades are.
const TAIL_ROTOR_AT: Vec3 = Vec3::new(-0.34, 1.62, 10.0);
const TAIL_BLADE_M: f32 = 1.2;

/// The cabin of one of `size` that stands `ground_drop` metres over the ground, as a box: its
/// middle from the origin and its size, in metres.
pub(crate) fn body(size: Vec3, ground_drop: f32) -> (Vec3, Vec3) {
    let (tall, long) = (size.y / DRAWN_AT.0, size.z / DRAWN_AT.1);
    (
        Vec3::new(0.0, (size.y * 0.4) - ground_drop, -0.9 * long),
        Vec3::new(2.3, 2.1 * tall, 7.4 * long),
    )
}

/// Adds a heavy helicopter without its main rotor. `size` is the rotor's width, the height from
/// the wheels to the rotor and the length, in metres. Its parts are marked.
pub(crate) fn push_heavy_helicopter(
    mesh: &mut MeshData,
    size: Vec3,
    floor: f32,
    color: [f32; 4],
    marks: &mut Marks,
) {
    let first = mesh.positions.len();
    let under = shade(color, 0.75);
    push_loft(mesh, &BODY, (0.0, 0.72), |number, (aside, up)| {
        if WINDSCREEN.contains(&number) && up > -0.25 && up < 0.9 && aside.abs() > 0.1 {
            GLASS
        } else if (4..8).contains(&number) && (-0.35..-0.1).contains(&up) {
            BAND
        } else if up < -0.6 {
            under
        } else {
            color
        }
    });
    push_loft(mesh, &COWL, (0.0, 0.85), |_, _| shade(color, 0.88));
    // The mast.
    let top = size.y + floor;
    push_box(
        mesh,
        Vec3::new(0.0, (1.7 + top) * 0.5, 0.0),
        Vec3::new(0.3, top - 1.7, 0.3),
        METAL,
    );
    for side in [-1.0_f32, 1.0] {
        // Windows of the cabin, the rails of its door and the mouth and the pipe of an engine.
        for window in 0..4_u8 {
            push_box(
                mesh,
                Vec3::new(side * 1.17, 0.3, -2.1 + f32::from(window) * 1.05),
                Vec3::new(0.07, 0.52, 0.66),
                GLASS,
            );
        }
        for up in [-0.85, 0.72] {
            push_box(
                mesh,
                Vec3::new(side * 1.19, up, 0.0),
                Vec3::new(0.07, 0.05, 3.2),
                METAL,
            );
        }
        push_wheel(mesh, Vec3::new(side * 0.5, 1.3, -1.86), 0.02, 0.5, DARK);
        push_box(
            mesh,
            Vec3::new(side * 0.42, 1.28, -1.98),
            Vec3::new(0.42, 0.36, 0.14),
            DARK,
        );
        push_line(
            mesh,
            0.34,
            (
                Vec3::new(side * 0.72, 1.3, 1.1),
                Vec3::new(side * 1.05, 1.4, 1.7),
            ),
            METAL,
        );
        // The stub a main wheel stands on.
        let from = mesh.positions.len();
        push_box(
            mesh,
            Vec3::new(side * 1.38, -0.8, 1.2),
            Vec3::new(0.62, 0.5, 1.7),
            under,
        );
        let hub = Vec3::new(side * 1.55, floor + 0.36, 1.4);
        push_line(mesh, 0.11, (Vec3::new(hub.x, -0.9, 1.4), hub), METAL);
        push_wheel(mesh, hub, 0.36, 0.24, DARK);
        push_wheel(mesh, hub, 0.17, 0.27, METAL);
        let wheel = if side < 0.0 {
            helicopter_part::LEFT_SKID
        } else {
            helicopter_part::RIGHT_SKID
        };
        marks.mark(wheel, from, mesh);
    }
    let nose = Vec3::new(0.0, floor + 0.26, -3.5);
    push_line(mesh, 0.1, (Vec3::new(0.0, -1.0, -3.5), nose), METAL);
    for side in [-0.13, 0.13] {
        push_wheel(mesh, nose + Vec3::X * side, 0.26, 0.13, DARK);
    }

    let from = mesh.positions.len();
    push_wing(
        mesh,
        [Vec3::new(0.0, 0.7, 8.7), Vec3::new(0.0, 0.7, 9.9)],
        [Vec3::new(0.0, 2.5, 9.7), Vec3::new(0.0, 2.5, 10.55)],
        Vec3::new(0.2, 0.0, 0.0),
        color,
    );
    for side in [-1.0_f32, 1.0] {
        push_wing(
            mesh,
            [Vec3::new(0.0, 0.85, 8.0), Vec3::new(0.0, 0.85, 8.9)],
            [
                Vec3::new(side * 1.7, 0.85, 8.2),
                Vec3::new(side * 1.7, 0.85, 8.85),
            ],
            Vec3::new(0.0, 0.1, 0.0),
            color,
        );
    }
    marks.mark(helicopter_part::FINS, from, mesh);
    let from = mesh.positions.len();
    push_box(
        mesh,
        TAIL_ROTOR_AT + Vec3::X * 0.14,
        Vec3::new(0.36, 0.16, 0.16),
        METAL,
    );
    for blade in [
        Vec3::new(0.04, TAIL_BLADE_M * 2.0, 0.2),
        Vec3::new(0.04, 0.2, TAIL_BLADE_M * 2.0),
    ] {
        push_box(mesh, TAIL_ROTOR_AT, blade, BLADE);
    }
    marks.mark(helicopter_part::TAIL_ROTOR, from, mesh);

    let long = size.z / DRAWN_AT.1;
    for position in mesh.positions.iter_mut().skip(first) {
        position[2] *= long;
    }
}

/// The main rotor: four blades and their hub, turning about its origin. `width_m` is from tip
/// to tip.
pub(crate) fn heavy_rotor_mesh(width_m: f32) -> MeshData {
    let mut mesh = MeshData::default();
    push_box(&mut mesh, Vec3::ZERO, Vec3::new(0.8, 0.16, 0.8), METAL);
    let chord = width_m * 0.027;
    let (tip, root) = (width_m * 0.025, 0.35);
    let blade = width_m * 0.5 - tip - root;
    for number in 0..BLADES {
        let first = mesh.positions.len();
        push_box(
            &mut mesh,
            Vec3::new(root + blade * 0.5, 0.0, 0.0),
            Vec3::new(blade, 0.05, chord),
            BLADE,
        );
        push_box(
            &mut mesh,
            Vec3::new(width_m * 0.5 - tip * 0.5, 0.0, 0.0),
            Vec3::new(tip, 0.05, chord),
            TIP,
        );
        let turned =
            Quat::from_rotation_y(f32::from(number) / f32::from(BLADES) * std::f32::consts::TAU);
        for position in mesh.positions.iter_mut().skip(first) {
            *position = turned.rotate(Vec3::from_array(*position)).to_array();
        }
        for normal in mesh.normals.iter_mut().skip(first) {
            *normal = turned.rotate(Vec3::from_array(*normal)).to_array();
        }
    }
    mesh
}
