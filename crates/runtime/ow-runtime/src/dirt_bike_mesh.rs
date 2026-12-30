//! How a dirt bike is drawn: long springs, a high saddle and mudguards that stand clear of
//! knobbly tyres. It is the figure of a motorcycle and stands higher than one.

use crate::apart::Marks;
use crate::bike_mesh::{DARK, LEATHER, METAL, TAIL, TYRE, tube, tyre};
use crate::primitives::{push_box, shade};
use crate::seats::SADDLE_UP_SHARE;
use ow_math::{Quat, Vec3};
use ow_port_render::MeshData;
use ow_vehicles::bike_part;
use std::f32::consts::TAU;

const PLASTIC: [f32; 4] = [0.8, 0.8, 0.78, 1.0];
/// The radius of its front and its back wheel, in metres, and how many knobs each shows.
const WHEELS_M: (f32, f32) = (0.36, 0.34);
const KNOBS: u32 = 18;
const SPOKES: u32 = 10;

/// Adds a dirt bike of a size to a mesh, its wheels on `floor` and facing -Z, and marks its
/// parts.
pub(crate) fn push_dirt_bike(
    mesh: &mut MeshData,
    size: Vec3,
    floor: f32,
    color: [f32; 4],
    marks: &mut Marks,
) {
    let (w, h, l) = (size.x, size.y, size.z);
    let at = |x: f32, y: f32, z: f32| Vec3::new(x, floor + y, z);
    let (front_m, back_m) = WHEELS_M;
    let (front, back) = (-l * 0.5 + front_m, l * 0.5 - back_m);
    for (z, radius, wide, part) in [
        (front, front_m, 0.085, bike_part::FRONT_WHEEL),
        (back, back_m, 0.115, bike_part::REAR_WHEEL),
    ] {
        let hub = at(0.0, radius, z);
        let first = mesh.positions.len();
        tyre(mesh, hub, radius - 0.012, (wide, 0.085), TYRE);
        for knob in 0..KNOBS {
            let turned = Quat::from_rotation_x(knob as f32 / KNOBS as f32 * TAU);
            let out = hub + turned.rotate(Vec3::Y * (radius - 0.012));
            let half = turned.rotate(Vec3::Z * 0.018);
            let aside = if knob % 2 == 0 { 0.28 } else { -0.28 };
            let out = out + Vec3::X * (aside * wide);
            tube(mesh, out - half, out + half, 0.012, TYRE);
        }
        for spoke in 0..SPOKES / 2 {
            let (sin, cos) = (spoke as f32 / SPOKES as f32 * TAU).sin_cos();
            let out = Vec3::new(0.0, cos, sin) * (radius - 0.09);
            tube(mesh, hub - out, hub + out, 0.006, METAL);
        }
        let half = Vec3::X * 0.09;
        tube(mesh, hub - half, hub + half, 0.04, METAL);
        marks.mark(part, first, mesh);
    }
    let saddle_m = h * SADDLE_UP_SHARE;
    // The fork, its upper legs thicker, and the arms of the back wheel with their spring.
    let top = at(0.0, saddle_m + 0.1, front + 0.36);
    for x in [-0.09, 0.09] {
        let foot = at(x, front_m, front);
        let head = top + Vec3::X * x;
        let knee = foot + (head - foot) * 0.45;
        tube(mesh, foot, knee, 0.03, DARK);
        tube(mesh, knee, head, 0.022, METAL);
        tube(mesh, at(x, 0.4, 0.14), at(x, back_m, back), 0.026, METAL);
        // The frame round the engine, and what carries the saddle.
        tube(mesh, at(x, 0.3, -0.24), at(x, 0.32, 0.16), 0.018, color);
        tube(
            mesh,
            at(x, 0.32, 0.16),
            at(x, saddle_m - 0.07, 0.2),
            0.018,
            color,
        );
        tube(
            mesh,
            at(x, 0.52, 0.2),
            at(x, saddle_m - 0.05, 0.62),
            0.014,
            color,
        );
    }
    let neck = at(0.0, saddle_m + 0.02, front + 0.42);
    tube(mesh, neck, at(0.0, 0.3, -0.25), 0.024, color);
    tube(mesh, at(0.0, 0.42, 0.22), at(0.0, 0.68, 0.17), 0.04, TAIL);
    // The engine with its cylinder and head, and the pipe that goes up beside the saddle.
    push_box(mesh, at(0.0, 0.4, -0.03), Vec3::new(0.24, 0.2, 0.32), DARK);
    for fin in 0..4 {
        let up = 0.53 + fin as f32 * 0.035;
        push_box(mesh, at(0.0, up, -0.09), Vec3::new(0.17, 0.018, 0.2), METAL);
    }
    let first = mesh.positions.len();
    let bends = [
        at(0.03, 0.6, -0.2),
        at(0.11, 0.48, -0.27),
        at(0.14, 0.45, 0.02),
        at(0.14, 0.58, 0.3),
    ];
    for pair in bends.windows(2) {
        let &[from, to] = pair else { continue };
        tube(mesh, from, to, 0.021, METAL);
    }
    tube(mesh, bends[3], at(0.15, saddle_m - 0.1, 0.72), 0.045, METAL);
    marks.mark(bike_part::EXHAUST, first, mesh);
    // The tank between its shrouds, the long flat saddle, and the number on each side.
    push_box(
        mesh,
        at(0.0, saddle_m - 0.02, -0.2),
        Vec3::new(0.2, 0.16, 0.34),
        color,
    );
    for side in [-1.0, 1.0] {
        let shroud = at(side * 0.13, saddle_m - 0.09, -0.3);
        push_box(
            mesh,
            shroud,
            Vec3::new(0.035, 0.26, 0.26),
            shade(color, 1.1),
        );
        let number = at(side * 0.12, saddle_m - 0.14, 0.4);
        push_box(mesh, number, Vec3::new(0.02, 0.17, 0.26), PLASTIC);
    }
    push_box(
        mesh,
        at(0.0, saddle_m - 0.035, 0.2),
        Vec3::new(0.2, 0.07, 0.7),
        LEATHER,
    );
    let first = mesh.positions.len();
    let tail = [
        at(0.0, saddle_m - 0.05, 0.52),
        at(0.0, saddle_m + 0.01, 0.94),
    ];
    for x in [-0.055, 0.0, 0.055] {
        tube(
            mesh,
            tail[0] + Vec3::X * x,
            tail[1] + Vec3::X * x,
            0.024,
            color,
        );
    }
    push_box(
        mesh,
        tail[1] + Vec3::Z * 0.02,
        Vec3::new(0.08, 0.035, 0.02),
        TAIL,
    );
    marks.mark(bike_part::TAIL, first, mesh);
    // The front mudguard stands high over its wheel.
    let first = mesh.positions.len();
    let guard = [
        at(0.0, front_m * 2.0 + 0.1, front + 0.3),
        at(0.0, front_m * 2.0 + 0.12, front),
        at(0.0, front_m * 2.0 + 0.04, front - 0.3),
    ];
    for pair in guard.windows(2) {
        let &[from, to] = pair else { continue };
        for x in [-0.05, 0.0, 0.05] {
            let aside = Vec3::X * x;
            tube(mesh, from + aside, to + aside, 0.022, color);
        }
    }
    marks.mark(bike_part::MUDGUARD, first, mesh);
    // A plate for the number with a small lamp, and wide bars with a brace.
    let first = mesh.positions.len();
    let plate = top + Vec3::new(0.0, 0.02, -0.08);
    push_box(mesh, plate, Vec3::new(0.2, 0.22, 0.025), PLASTIC);
    push_box(
        mesh,
        plate - Vec3::new(0.0, 0.04, 0.02),
        Vec3::new(0.12, 0.08, 0.03),
        DARK,
    );
    marks.mark(bike_part::HEADLAMP, first, mesh);
    let bars = top + Vec3::new(0.0, 0.09, 0.03);
    tube(mesh, top, bars, 0.026, DARK);
    for side in [-1.0, 1.0] {
        let end = bars + Vec3::new(side * w * 0.5, 0.03, 0.1);
        let from = bars + Vec3::new(side * (w * 0.5 - 0.13), 0.04, 0.06);
        tube(mesh, bars, from, 0.013, METAL);
        tube(mesh, from, end, 0.018, DARK);
        let peg = at(side * 0.13, 0.38, 0.16);
        tube(mesh, peg, peg + Vec3::X * (side * 0.13), 0.016, METAL);
    }
}
