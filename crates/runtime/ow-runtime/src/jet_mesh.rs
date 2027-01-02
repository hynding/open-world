//! A light jet of no real make: a rounded body with a row of windows, a low swept wing, two
//! engines beside its tail and the tailplane on top of the fin.

use crate::apart::Marks;
use crate::car_mesh::GLASS;
use crate::loft::{Oval, oval, push_loft};
use crate::plane_mesh::push_wing;
use crate::primitives::{push_box, shade};
use crate::rigging_mesh::push_jet_legs;
use ow_math::Vec3;
use ow_port_render::MeshData;
use ow_vehicles::plane_part;

/// The size it is drawn from: its wing span and length in metres. Everything below is in
/// metres for a jet of that size, forward of its balance point being negative.
pub(crate) const DRAWN_AT: (f32, f32) = (14.0, 14.4);
/// How high the wing is over the balance point where it is solid, in metres, and how deep it
/// is there from front to back.
pub(crate) const JET_WING_UP_M: f32 = -0.36;
pub(crate) const JET_WING_DEEP_M: f32 = 2.2;
/// How high over the balance point the top of the fin is, in metres.
const FIN_TOP_M: f32 = 2.72;
const METAL: [f32; 4] = [0.5, 0.51, 0.53, 1.0];
const DARK: [f32; 4] = [0.03, 0.03, 0.035, 1.0];
/// The stripe along its sides.
const STRIPE: [f32; 4] = [0.35, 0.05, 0.06, 1.0];

const BODY: [Oval; 14] = [
    oval(-7.0, (0.04, 0.04), -0.22),
    oval(-6.8, (0.22, 0.2), -0.2),
    oval(-6.3, (0.42, 0.38), -0.15),
    oval(-5.6, (0.6, 0.54), -0.07),
    oval(-5.25, (0.67, 0.64), 0.0),
    oval(-4.75, (0.75, 0.77), 0.06),
    oval(-4.1, (0.79, 0.84), 0.06),
    oval(-2.0, (0.8, 0.85), 0.05),
    oval(2.2, (0.8, 0.85), 0.05),
    oval(3.6, (0.72, 0.74), 0.13),
    oval(5.0, (0.52, 0.54), 0.28),
    oval(6.4, (0.28, 0.31), 0.44),
    oval(7.2, (0.12, 0.14), 0.54),
    oval(7.3, (0.06, 0.07), 0.55),
];
/// The pieces of the body whose upper front is the windscreen.
const WINDSCREEN: std::ops::RangeInclusive<usize> = 3..=5;

/// Where the middle of an engine is: how far out, how high and how far back, in metres.
const ENGINE_AT: (f32, f32, f32) = (1.28, 0.5, 3.9);
const ENGINE: [Oval; 6] = [
    oval(-1.5, (0.34, 0.34), 0.0),
    oval(-1.3, (0.42, 0.42), 0.0),
    oval(-0.4, (0.45, 0.45), 0.0),
    oval(0.7, (0.4, 0.4), 0.0),
    oval(1.35, (0.29, 0.29), 0.0),
    oval(1.4, (0.27, 0.27), 0.0),
];

/// The body of a jet of `size`, as a box: its middle from the origin and its size, in metres.
pub(crate) fn body(size: Vec3) -> (Vec3, Vec3) {
    let long = size.z / DRAWN_AT.1;
    (
        Vec3::new(0.0, 0.06, -0.3 * long),
        Vec3::new(1.5, 1.6, 12.0 * long),
    )
}

/// Adds a jet so many metres across, high and long whose wheels are at `floor`, and marks its
/// parts. It faces -Z and is painted `color`. Its legs are left out where it is said to have no
/// `wheels` down: they are drawn apart, for they move.
pub(crate) fn push_jet(
    mesh: &mut MeshData,
    size: Vec3,
    floor: f32,
    color: [f32; 4],
    wheels: bool,
    marks: &mut Marks,
) {
    let first = mesh.positions.len();
    let under = shade(color, 0.8);
    push_loft(mesh, &BODY, (0.0, 1.0), |number, (aside, up)| {
        let is_screen = WINDSCREEN.contains(&number)
            && up > 0.3
            && up < 0.93
            && (number < 5 || aside.abs() > 0.5);
        if is_screen {
            GLASS
        } else if number > 1 && (-0.2..0.02).contains(&up) {
            STRIPE
        } else if up < -0.2 {
            under
        } else {
            color
        }
    });
    let at = |side: f32, x: f32, y: f32, z: f32| Vec3::new(side * x, y, z);
    for side in [-1.0_f32, 1.0] {
        let part = |left: usize, right: usize| if side < 0.0 { left } else { right };
        // The windows of the cabin, and the edge of the door on the left.
        for window in 0..6_u8 {
            let z = -2.9 + f32::from(window) * 0.78;
            push_box(
                mesh,
                at(side, 0.735, 0.4, z),
                Vec3::new(0.06, 0.3, 0.26),
                GLASS,
            );
        }
        if side < 0.0 {
            for z in [-4.25, -3.55] {
                push_box(
                    mesh,
                    at(side, 0.77, 0.05, z),
                    Vec3::new(0.06, 1.1, 0.025),
                    shade(color, 0.4),
                );
            }
        }
        // The wing, a little up towards its tip, where a small one stands on it.
        let thick = Vec3::new(0.0, 0.26, 0.0);
        push_wing(
            mesh,
            [at(side, 0.0, -0.55, -2.0), at(side, 0.0, -0.55, 1.4)],
            [at(side, 3.9, -0.36, -0.55), at(side, 3.9, -0.36, 1.37)],
            thick,
            color,
        );
        let from = mesh.positions.len();
        push_wing(
            mesh,
            [at(side, 3.9, -0.36, -0.55), at(side, 3.9, -0.36, 1.37)],
            [at(side, 6.9, -0.2, 0.55), at(side, 6.9, -0.2, 1.33)],
            thick * 0.65,
            color,
        );
        push_wing(
            mesh,
            [at(side, 6.88, -0.2, 0.6), at(side, 6.88, -0.2, 1.33)],
            [at(side, 7.0, 0.42, 1.1), at(side, 7.0, 0.42, 1.5)],
            Vec3::new(0.06, 0.0, 0.0),
            STRIPE,
        );
        marks.mark(
            part(plane_part::LEFT_WING, plane_part::RIGHT_WING),
            from,
            mesh,
        );
        // An engine on its stub, dark inside at both ends.
        let from = mesh.positions.len();
        let (out, up, back) = ENGINE_AT;
        push_box(
            mesh,
            at(side, 0.85, up, back),
            Vec3::new(0.5, 0.12, 1.1),
            color,
        );
        let ovals = ENGINE.map(|one| oval(one.z + back, one.half, up));
        push_loft(mesh, &ovals, (side * out, 1.0), |number, (_, up)| {
            if number == ENGINE.len() || up == 0.0 && number == 0 {
                DARK
            } else if number == 0 || number >= 3 {
                METAL
            } else {
                color
            }
        });
        marks.mark(
            part(plane_part::PROPELLER, plane_part::RIGHT_ENGINE),
            from,
            mesh,
        );
        let from = mesh.positions.len();
        push_wing(
            mesh,
            [
                at(side, 0.0, FIN_TOP_M, 5.9),
                at(side, 0.0, FIN_TOP_M, 7.25),
            ],
            [at(side, 2.5, 2.76, 6.65), at(side, 2.5, 2.76, 7.35)],
            thick * 0.4,
            color,
        );
        marks.mark(
            part(plane_part::LEFT_TAIL, plane_part::RIGHT_TAIL),
            from,
            mesh,
        );
    }
    let from = mesh.positions.len();
    push_wing(
        mesh,
        [Vec3::new(0.0, 0.5, 4.0), Vec3::new(0.0, 0.6, 7.0)],
        [
            Vec3::new(0.0, FIN_TOP_M, 5.9),
            Vec3::new(0.0, FIN_TOP_M, 7.2),
        ],
        Vec3::new(0.16, 0.0, 0.0),
        color,
    );
    marks.mark(plane_part::FIN, from, mesh);
    if wheels {
        push_jet_legs(mesh, floor, marks);
    }
    let scale = Vec3::new(size.x / DRAWN_AT.0, 1.0, size.z / DRAWN_AT.1);
    for position in mesh.positions.iter_mut().skip(first) {
        let [x, y, z] = *position;
        *position = [x * scale.x, y, z * scale.z];
    }
}
