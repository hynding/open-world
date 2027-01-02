//! How a car carrier is drawn: a cab with a hood, a rack behind it, and a long flat bed with
//! tracks for the wheels of the car that is winched onto it.

use crate::apart::Marks;
use crate::car_mesh::{GLASS, TAIL, push_line, push_pane};
use crate::primitives::push_box;
use crate::van_mesh::{
    Body, DARK, PLATE, Plan, STEEL, push_fittings, push_rear_bumper, push_shell, push_wheels,
};
use ow_math::Vec3;
use ow_port_render::MeshData;
use ow_vehicles::{CARRIER_BED_FROM, CARRIER_BED_UP_M};

const AMBER: [f32; 4] = [0.95, 0.42, 0.02, 1.0];
/// The plates of the bed, and the tracks on them.
const BED: [f32; 4] = [0.46, 0.47, 0.49, 1.0];
const TRACK: [f32; 4] = [0.2, 0.2, 0.21, 1.0];
/// How thick the bed is, and how far its rails stand out beside it, in metres.
const BED_THICK_M: f32 = 0.09;
const RAIL_M: f32 = 0.07;
/// How far from the middle the tracks are, and how wide, in metres.
const TRACK_OUT_M: f32 = 0.78;
const TRACK_WIDE_M: f32 = 0.42;
/// How far the sloping lip behind the bed comes down, in metres.
const LIP_DOWN_M: f32 = 0.2;

/// How its cab is laid out.
pub(crate) const CAR_CARRIER: Plan = Plan {
    levels: &[
        (0.19, 0.012, 0.88),
        (0.24, 0.0, 0.92),
        (0.46, 0.0, 0.93),
        (0.505, 0.018, 0.93),
        (0.55, 0.085, 0.92),
        (0.88, 0.14, 0.84),
        (0.93, 0.17, 0.76),
    ],
    back: 0.29,
    hood: (3, 4),
    screen: (4, 5),
    door: (0.13, 0.265),
    window: (0.58, 0.845),
    axles: (0.151, 0.752),
    wheel: 0.157,
};

/// Adds a car carrier so many metres wide, high and long that stands on `floor`, facing -Z.
/// The paint is that of the cab and of the rails beside the bed.
pub(crate) fn push_car_carrier(
    mesh: &mut MeshData,
    (size, floor): (Vec3, f32),
    color: [f32; 4],
    marks: &mut Marks,
) {
    let plan = &CAR_CARRIER;
    let body = Body { plan, size, floor };
    push_shell(mesh, &body, color);
    push_fittings(mesh, &body, color, marks);
    let (w, h) = (size.x, size.y);
    let (from, to) = (body.z(CARRIER_BED_FROM), body.z(1.0));
    let (middle, long) = ((from + to) * 0.5, to - from);
    let top = floor + CARRIER_BED_UP_M;
    // The frame, the bed, and the tracks on it.
    let frame = Vec3::new(0.0, body.y(0.27), (body.z(0.28) + to) * 0.5 - 0.1);
    let beam = Vec3::new(w * 0.36, h * 0.1, to - body.z(0.28) - 0.2);
    push_box(mesh, frame, beam, STEEL);
    let plates = Vec3::new(0.0, top - BED_THICK_M * 0.5 - 0.01, middle);
    push_box(
        mesh,
        plates,
        Vec3::new(w * 0.96, BED_THICK_M, long - 0.02),
        BED,
    );
    for side in [-1.0_f32, 1.0] {
        let track = Vec3::new(side * TRACK_OUT_M, top - 0.006, middle + 0.1);
        push_box(
            mesh,
            track,
            Vec3::new(TRACK_WIDE_M, 0.012, long - 0.3),
            TRACK,
        );
        let rail = Vec3::new(side * (w * 0.5 - RAIL_M * 0.5), top - 0.05, middle);
        push_box(mesh, rail, Vec3::new(RAIL_M, 0.17, long), color);
        // A tool box under it.
        let chest = Vec3::new(side * w * 0.38, body.y(0.245), body.z(0.45));
        push_box(mesh, chest, Vec3::new(w * 0.2, h * 0.14, 1.1), DARK);
        let lamp = Vec3::new(side * w * 0.42, top - 0.25, to - 0.01);
        push_box(mesh, lamp, Vec3::new(w * 0.11, 0.1, 0.04), TAIL);
        // The rack behind the cab.
        let foot = Vec3::new(side * w * 0.42, top, from + 0.05);
        let head = Vec3::new(side * w * 0.42, body.y(0.86), from + 0.05);
        push_line(mesh, 0.07, (foot, head), STEEL);
        let amber = Vec3::new(side * w * 0.3, body.y(0.9), from + 0.05);
        push_box(mesh, amber, Vec3::new(0.3, 0.1, 0.12), AMBER);
    }
    for up in [0.5, 0.68, 0.86] {
        let across = Vec3::new(0.0, body.y(up), from + 0.05);
        push_box(mesh, across, Vec3::new(w * 0.84, 0.06, 0.06), STEEL);
    }
    // The winch with its cable, which lies along the bed.
    let winch = Vec3::new(0.0, top + 0.12, from + 0.24);
    push_box(mesh, winch, Vec3::new(0.55, 0.24, 0.26), DARK);
    let cable = Vec3::new(0.0, top + 0.03, from + 0.36);
    push_line(mesh, 0.02, (cable, cable + Vec3::Z * 0.7), DARK);
    push_box(
        mesh,
        cable + Vec3::Z * 0.74,
        Vec3::new(0.07, 0.05, 0.12),
        AMBER,
    );
    // The lip that the wheels climb over.
    let lip = Vec3::new(0.0, top - LIP_DOWN_M * 0.5 - 0.02, to + 0.02);
    push_box(mesh, lip, Vec3::new(w * 0.9, LIP_DOWN_M, 0.06), STEEL);
    let window = Vec3::new(0.0, body.y(0.72), body.z(plan.back) + 0.004);
    let pane = (window, Vec3::new(w * 0.55, h * 0.18, 0.012));
    push_pane(mesh, pane, Vec3::Z, GLASS);
    let bumper = Vec3::new(0.0, body.y(0.21), to - 0.08);
    push_rear_bumper(mesh, bumper, (w * 0.8, h * 0.05), marks);
    let plate = Vec3::new(w * 0.2, body.y(0.28), to - 0.02);
    push_box(mesh, plate, Vec3::new(0.3, 0.13, 0.012), PLATE);
    push_wheels(mesh, &body, w * 0.47, marks);
}
