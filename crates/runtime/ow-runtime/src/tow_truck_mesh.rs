//! How a tow truck is drawn: a cab with a hood, tool boxes along a low deck, a boom with its
//! cable, and a fork behind that lifts one end of a car.

use crate::apart::Marks;
use crate::car_mesh::{GLASS, TAIL, push_line, push_pane};
use crate::primitives::{push_box, shade};
use crate::van_mesh::{
    Body, DARK, PLATE, Plan, STEEL, push_fittings, push_rear_bumper, push_shell, push_wheels,
};
use ow_math::Vec3;
use ow_port_render::MeshData;
use ow_vehicles::FORK_M;

const AMBER: [f32; 4] = [0.95, 0.42, 0.02, 1.0];
/// How high the deck is, as a share of the height, and where the boxes beside it are along
/// the length.
const DECK_UP: f32 = 0.44;
const BOXES: (f32, f32) = (0.52, 0.985);
/// How high over the road the fork is held, in metres.
const FORK_UP_M: f32 = 0.42;

/// How its cab is laid out.
pub(crate) const TOW_TRUCK: Plan = Plan {
    levels: &[
        (0.15, 0.012, 0.88),
        (0.2, 0.0, 0.93),
        (0.43, 0.0, 0.94),
        (0.485, 0.02, 0.93),
        (0.54, 0.185, 0.92),
        (0.89, 0.27, 0.8),
        (0.94, 0.31, 0.7),
    ],
    back: 0.5,
    hood: (3, 4),
    screen: (4, 5),
    door: (0.25, 0.46),
    window: (0.56, 0.86),
    axles: (0.2, 0.82),
    wheel: 0.168,
};

/// Adds a tow truck so many metres wide, high and long that stands on `floor`, facing -Z. The
/// paint is that of the cab and the boxes.
pub(crate) fn push_tow_truck(
    mesh: &mut MeshData,
    (size, floor): (Vec3, f32),
    color: [f32; 4],
    marks: &mut Marks,
) {
    let plan = &TOW_TRUCK;
    let body = Body { plan, size, floor };
    push_shell(mesh, &body, color);
    push_fittings(mesh, &body, color, marks);
    let (w, h, l) = (size.x, size.y, size.z);
    let (from, to) = (body.z(BOXES.0), body.z(BOXES.1));
    let (middle, long) = ((from + to) * 0.5, to - from);
    let deck = body.y(DECK_UP);
    // The frame under the deck, the deck, and the boxes on either side of it.
    let frame = Vec3::new(0.0, body.y(0.28), middle);
    push_box(mesh, frame, Vec3::new(w * 0.45, h * 0.1, long), STEEL);
    push_box(
        mesh,
        Vec3::new(0.0, deck - 0.03, middle),
        Vec3::new(w * 0.96, 0.06, long),
        DARK,
    );
    let wheel = plan.wheel * h;
    let axle = body.z(plan.axles.1);
    for side in [-1.0_f32, 1.0] {
        let out = side * w * 0.39;
        let top = deck + h * 0.09;
        push_box(
            mesh,
            Vec3::new(out, (deck + top) * 0.5, middle),
            Vec3::new(w * 0.2, top - deck, long),
            color,
        );
        // Below the deck there is room for the wheel between them.
        let ends = [(from, axle - wheel * 1.25), (axle + wheel * 1.25, to)];
        for (front, back) in ends {
            let low = body.y(0.2);
            let place = Vec3::new(out, (low + deck) * 0.5, (front + back) * 0.5);
            push_box(
                mesh,
                place,
                Vec3::new(w * 0.2, deck - low, back - front),
                color,
            );
            let door = Vec3::new(side * (w * 0.49 + 0.004), place.y, place.z);
            let seen = Vec3::new(0.008, (deck - low) * 0.76, (back - front) * 0.8);
            push_box(mesh, door, seen, shade(color, 0.72));
        }
        let lamp = Vec3::new(side * w * 0.42, deck - 0.09, to + 0.012);
        push_box(mesh, lamp, Vec3::new(w * 0.11, 0.1, 0.03), TAIL);
        // The boom: two beams that rise toward the back, and what holds them up.
        let foot = Vec3::new(side * 0.17, deck, body.z(0.6));
        let head = Vec3::new(side * 0.06, body.y(0.93), body.z(0.98));
        push_line(mesh, 0.11, (foot, head), STEEL);
        let mast = Vec3::new(side * 0.17, deck, body.z(0.78));
        push_line(mesh, 0.09, (mast, foot + (head - foot) * 0.55), STEEL);
        // The arms of the fork.
        let near = Vec3::new(side * 0.42, floor + FORK_UP_M, l * 0.5 + FORK_M * 0.62);
        push_line(mesh, 0.09, (near, near + Vec3::Z * (FORK_M * 0.38)), STEEL);
    }
    // The cable with its hook, the winch, the beam of the fork, and lights that flash.
    let head = Vec3::new(0.0, body.y(0.92), body.z(0.98));
    push_line(mesh, 0.022, (head, head - Vec3::Y * (h * 0.27)), DARK);
    push_box(
        mesh,
        head - Vec3::Y * (h * 0.28),
        Vec3::new(0.06, 0.12, 0.09),
        AMBER,
    );
    push_box(
        mesh,
        Vec3::new(0.0, deck + 0.17, body.z(0.57)),
        Vec3::new(0.5, 0.3, 0.34),
        DARK,
    );
    let stem = Vec3::new(0.0, floor + FORK_UP_M, l * 0.5 - 0.3);
    push_line(
        mesh,
        0.13,
        (stem, stem + Vec3::Z * (0.3 + FORK_M * 0.62)),
        STEEL,
    );
    let across = Vec3::new(0.0, floor + FORK_UP_M, l * 0.5 + FORK_M * 0.62);
    push_box(mesh, across, Vec3::new(1.5, 0.1, 0.1), STEEL);
    let bar = Vec3::new(0.0, body.y(0.965), body.z(0.38));
    push_box(mesh, bar, Vec3::new(w * 0.56, h * 0.05, 0.22), AMBER);
    push_box(
        mesh,
        bar - Vec3::Y * 0.05,
        Vec3::new(w * 0.2, h * 0.04, 0.2),
        DARK,
    );
    let window = Vec3::new(0.0, body.y(0.72), body.z(plan.back) + 0.004);
    let pane = (window, Vec3::new(w * 0.55, h * 0.2, 0.012));
    push_pane(mesh, pane, Vec3::Z, GLASS);
    let bumper = Vec3::new(0.0, body.y(0.24), body.z(1.0) - 0.04);
    push_rear_bumper(mesh, bumper, (w * 0.8, h * 0.05), marks);
    let plate = Vec3::new(w * 0.24, body.y(0.32), body.z(1.0) - 0.04);
    push_box(mesh, plate, Vec3::new(0.3, 0.13, 0.012), PLATE);
    push_wheels(mesh, &body, w * 0.47, marks);
}
