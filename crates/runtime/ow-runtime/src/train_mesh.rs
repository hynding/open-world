//! Locomotives, cars of trains, and the gates of level crossings.

use crate::car_mesh::{push_face, push_line};
use crate::primitives::{push_box, push_wheel, shade};
use ow_math::Vec3;
use ow_port_render::MeshData;
use ow_session::StandIn;
use std::f32::consts::TAU;

const GLASS: [f32; 4] = [0.05, 0.08, 0.1, 1.0];
const DARK: [f32; 4] = [0.045, 0.045, 0.05, 1.0];
const STEEL: [f32; 4] = [0.3, 0.3, 0.31, 1.0];
const LAMP: [f32; 4] = [0.95, 0.93, 0.8, 1.0];
const TAIL: [f32; 4] = [0.5, 0.03, 0.02, 1.0];
const RAILING: [f32; 4] = [0.75, 0.73, 0.65, 1.0];
/// The blue band and the green one along passenger trains.
const BAND: [f32; 4] = [0.02, 0.12, 0.34, 1.0];
const SECOND_BAND: [f32; 4] = [0.1, 0.38, 0.2, 1.0];
/// What a freight locomotive has below and along its hood.
const FRAME: [f32; 4] = [0.05, 0.05, 0.055, 1.0];

/// The radius and width of the wheels, and how far apart they are across the
/// track, in metres.
const WHEEL_M: (f32, f32) = (0.46, 0.14);
const GAUGE_M: f32 = 1.45;
/// How far apart the axles of a truck are, in metres, and how far its middle is
/// from the end of the car, in metres.
const AXLES_M: f32 = 1.8;
const TRUCK_FROM_END_M: f32 = 2.6;
/// How high the couplers are and how high the floor of most cars, in metres.
const COUPLER_M: f32 = 0.85;
const FLOOR_M: f32 = 1.1;
/// How many windows a car has on a side on each deck.
const WINDOWS: u8 = 9;
/// How many sides what is round is drawn with.
const SIDES: u8 = 16;

/// The post of a level crossing: its height where the lights are, how far they are from the
/// middle, and their radius, in metres.
const LIGHTS_M: (f32, f32, f32) = (2.55, 0.38, 0.15);
const HOOD_M: f32 = 0.27;

/// A box that reaches from one corner to the other.
fn block(mesh: &mut MeshData, low: Vec3, high: Vec3, color: [f32; 4]) {
    push_box(mesh, (low + high) * 0.5, high - low, color);
}

/// The two trucks of a car, its frame and its couplers. Every measure is from the rails.
fn push_running_gear(mesh: &mut MeshData, long: f32, axles: u8) {
    for end in [-1.0_f32, 1.0] {
        let middle = end * (long * 0.5 - TRUCK_FROM_END_M - f32::from(axles - 2) * 0.6);
        let reach = AXLES_M * f32::from(axles - 1);
        for axle in 0..axles {
            let z = middle - reach * 0.5 + AXLES_M * f32::from(axle);
            for side in [-1.0_f32, 1.0] {
                let at = Vec3::new(side * GAUGE_M * 0.5, WHEEL_M.0, z);
                push_wheel(mesh, at, WHEEL_M.0, WHEEL_M.1, STEEL);
            }
        }
        for side in [-1.0_f32, 1.0] {
            let x = side * (GAUGE_M * 0.5 + 0.17);
            push_box(
                mesh,
                Vec3::new(x, 0.52, middle),
                Vec3::new(0.14, 0.32, reach + 0.9),
                DARK,
            );
        }
        push_box(
            mesh,
            Vec3::new(0.0, COUPLER_M, end * (long * 0.5 + 0.12)),
            Vec3::new(0.26, 0.26, 0.66),
            DARK,
        );
    }
}

/// What lies along the length of a car, given by its outline as seen from its nose: each
/// place is how far to the side and how high it is, in metres, clockwise from there.
fn push_along(
    mesh: &mut MeshData,
    outline: &[(f32, f32)],
    (from, to): (f32, f32),
    color: [f32; 4],
) {
    let count = outline.len();
    let place = |at: usize, z: f32| {
        let (x, y) = outline.get(at % count.max(1)).copied().unwrap_or_default();
        Vec3::new(x, y, z)
    };
    for at in 0..count {
        push_face(
            mesh,
            [
                place(at + 1, from),
                place(at, from),
                place(at, to),
                place(at + 1, to),
            ],
            color,
        );
    }
    let (wide, high) = outline
        .iter()
        .fold((0.0, 0.0), |sum, at| (sum.0 + at.0, sum.1 + at.1));
    let share = 1.0 / count.max(1) as f32;
    for (z, is_nose) in [(from, true), (to, false)] {
        let middle = Vec3::new(wide * share, high * share, z);
        for at in 0..count {
            let (a, b) = (place(at, z), place(at + 1, z));
            let corners = if is_nose {
                [middle, a, b, b]
            } else {
                [middle, b, a, a]
            };
            push_face(mesh, corners, color);
        }
    }
}

/// The outline of a tank or a boiler round a middle, clockwise from the nose.
fn round(radius: f32, middle_y: f32) -> Vec<(f32, f32)> {
    (0..SIDES)
        .map(|side| {
            let turn = f32::from(side) / f32::from(SIDES) * TAU;
            (-radius * turn.sin(), middle_y + radius * turn.cos())
        })
        .map(|(x, y)| (-x, y))
        .collect()
}

/// White lamps over red ones at an end.
fn push_lamps(mesh: &mut MeshData, (x, y, z): (f32, f32, f32)) {
    for side in [-1.0_f32, 1.0] {
        push_box(
            mesh,
            Vec3::new(side * x, y, z),
            Vec3::new(0.24, 0.2, 0.06),
            LAMP,
        );
        push_box(
            mesh,
            Vec3::new(side * x, y - 0.26, z),
            Vec3::new(0.2, 0.12, 0.06),
            TAIL,
        );
    }
}

/// Adds a locomotive or a car of a train to a mesh.
pub(crate) fn push_vehicle(
    mesh: &mut MeshData,
    kind: StandIn,
    size: Vec3,
    floor: f32,
    color: [f32; 4],
) {
    let first = mesh.positions.len();
    match kind {
        StandIn::Locomotive => push_locomotive(mesh, size, color),
        StandIn::FreightLocomotive => push_freight_locomotive(mesh, size, color),
        StandIn::PassengerCar => push_passenger_car(mesh, size, color, false),
        StandIn::CabCar => push_passenger_car(mesh, size, color, true),
        StandIn::TankCar => push_tank_car(mesh, size, color),
        StandIn::HopperCar => push_hopper_car(mesh, size, color),
        StandIn::ContainerCar => push_container_car(mesh, size, color),
        _ => push_box_car(mesh, size, color),
    }
    for position in mesh.positions.iter_mut().skip(first) {
        position[1] += floor;
    }
}

/// A smooth body with a sloping nose and a wide windscreen.
fn push_locomotive(mesh: &mut MeshData, size: Vec3, color: [f32; 4]) {
    let (w, h, l) = (size.x * 0.5, size.y, size.z);
    let (front, back) = (-l * 0.5, l * 0.5);
    push_running_gear(mesh, l, 2);
    let nose = front + 2.6;
    let body = [
        (-w, 0.75),
        (-w, h - 0.75),
        (-w + 0.55, h - 0.12),
        (w - 0.55, h - 0.12),
        (w, h - 0.75),
        (w, 0.75),
    ];
    push_along(mesh, &body, (nose, back), color);
    // The nose: from the roof over the screen down to the pilot.
    let rows = [
        (h - 0.12, nose, w - 0.55),
        (h - 0.75, nose - 0.55, w - 0.12),
        (2.25, nose - 1.75, w - 0.15),
        (1.75, front + 0.35, w - 0.3),
        (0.35, front + 0.1, w - 0.35),
    ];
    for (number, pair) in rows.windows(2).enumerate() {
        let [(high, z_high, x_high), (low, z_low, x_low)] = pair else {
            continue;
        };
        let is_screen = number == 1;
        let corner = |side: f32, is_high: bool| {
            if is_high {
                Vec3::new(side * x_high, *high, *z_high)
            } else {
                Vec3::new(side * x_low, *low, *z_low)
            }
        };
        push_face(
            mesh,
            [
                corner(1.0, true),
                corner(1.0, false),
                corner(-1.0, false),
                corner(-1.0, true),
            ],
            if is_screen { GLASS } else { color },
        );
        for side in [-1.0_f32, 1.0] {
            // The cheeks, back to the body.
            let (top, bottom) = (corner(side, true), corner(side, false));
            let top_back = Vec3::new(side * w, top.y.min(h - 0.75), nose);
            let bottom_back = Vec3::new(side * w, bottom.y.max(0.75), nose);
            let corners = if side > 0.0 {
                [top, top_back, bottom_back, bottom]
            } else {
                [bottom, bottom_back, top_back, top]
            };
            push_face(mesh, corners, color);
        }
    }
    for side in [-1.0_f32, 1.0] {
        let x = side * (w + 0.012);
        let strip =
            |mesh: &mut MeshData, (low, high): (f32, f32), (from, to): (f32, f32), color| {
                let at = Vec3::new(x, (low + high) * 0.5, (from + to) * 0.5);
                push_box(mesh, at, Vec3::new(0.03, high - low, to - from), color);
            };
        strip(mesh, (1.15, 1.75), (nose, back), BAND);
        strip(mesh, (1.8, 1.95), (nose, back), SECOND_BAND);
        // The window of the cab, its door, and the grilles of the engine room.
        strip(mesh, (2.45, 3.3), (nose + 0.25, nose + 1.15), GLASS);
        strip(
            mesh,
            (1.05, 3.35),
            (nose + 1.45, nose + 2.1),
            shade(color, 0.72),
        );
        strip(mesh, (2.4, 3.6), (nose + 4.0, back - 5.2), DARK);
        strip(mesh, (2.4, 3.6), (back - 3.6, back - 1.0), DARK);
    }
    // Fans and the exhaust on the roof, the tank for fuel below.
    for z in [back - 1.8, back - 3.7] {
        push_along(mesh, &round(0.02, h - 0.06), (z, z + 0.05), DARK);
        push_box(
            mesh,
            Vec3::new(0.0, h - 0.06, z),
            Vec3::new(1.4, 0.12, 1.4),
            DARK,
        );
    }
    push_box(
        mesh,
        Vec3::new(0.0, h - 0.04, 0.6),
        Vec3::new(0.7, 0.08, 1.6),
        STEEL,
    );
    push_box(
        mesh,
        Vec3::new(0.0, 0.62, 0.2),
        Vec3::new(w * 1.7, 0.72, 4.4),
        DARK,
    );
    push_lamps(mesh, (w - 0.75, 1.6, front + 0.3));
    push_box(
        mesh,
        Vec3::new(0.0, h - 0.3, nose - 0.12),
        Vec3::new(0.5, 0.2, 0.2),
        LAMP,
    );
    block(
        mesh,
        Vec3::new(-w + 0.45, 0.12, front + 0.05),
        Vec3::new(w - 0.45, 0.6, front + 0.25),
        DARK,
    );
}

/// A cab behind a low nose, a long hood narrower than the walkways beside it, and railings.
fn push_freight_locomotive(mesh: &mut MeshData, size: Vec3, color: [f32; 4]) {
    let (w, h, l) = (size.x * 0.5, size.y, size.z);
    let (front, back) = (-l * 0.5, l * 0.5);
    push_running_gear(mesh, l, 3);
    let deck = 1.55;
    block(
        mesh,
        Vec3::new(-w, 1.2, front + 0.1),
        Vec3::new(w, deck, back - 0.1),
        FRAME,
    );
    push_box(
        mesh,
        Vec3::new(0.0, 0.75, 0.3),
        Vec3::new(w * 1.75, 0.95, 5.6),
        FRAME,
    );
    let cab = (front + 2.7, front + 5.3);
    block(
        mesh,
        Vec3::new(-w * 0.62, deck, front + 1.0),
        Vec3::new(w * 0.62, 3.15, cab.0),
        color,
    );
    block(
        mesh,
        Vec3::new(-w, deck, cab.0),
        Vec3::new(w, h - 0.35, cab.1),
        color,
    );
    block(
        mesh,
        Vec3::new(-w + 0.1, h - 0.35, cab.0 - 0.1),
        Vec3::new(w - 0.1, h - 0.22, cab.1),
        shade(color, 0.8),
    );
    let hood = w * 0.62;
    let body = [
        (-hood, deck),
        (-hood, h - 0.55),
        (-hood + 0.25, h - 0.25),
        (hood - 0.25, h - 0.25),
        (hood, h - 0.55),
        (hood, deck),
    ];
    push_along(mesh, &body, (cab.1, back - 0.9), color);
    // A dark band low along the hood, doors in it, and the wide radiators at the back.
    for side in [-1.0_f32, 1.0] {
        let strip = |mesh: &mut MeshData,
                     x: f32,
                     (low, high): (f32, f32),
                     (from, to): (f32, f32),
                     color| {
            let at = Vec3::new(side * x, (low + high) * 0.5, (from + to) * 0.5);
            push_box(mesh, at, Vec3::new(0.03, high - low, to - from), color);
        };
        strip(
            mesh,
            hood + 0.012,
            (deck, deck + 0.7),
            (cab.1, back - 0.9),
            FRAME,
        );
        for door in 0..9_u8 {
            let z = cab.1 + 0.8 + f32::from(door) * 1.05;
            strip(
                mesh,
                hood + 0.02,
                (deck + 0.8, h - 0.75),
                (z, z + 0.04),
                shade(color, 0.55),
            );
        }
        let fans = Vec3::new(side * (hood + 0.25), h - 0.85, back - 3.2);
        push_box(mesh, fans, Vec3::new(0.5, 1.0, 3.6), DARK);
        strip(
            mesh,
            w + 0.012,
            (3.2, 3.95),
            (cab.0 + 0.35, cab.1 - 0.4),
            GLASS,
        );
        // Railings along the walkway, with a post to every so many metres.
        let x = side * (w - 0.06);
        let rail = |mesh: &mut MeshData, y: f32| {
            let ends = (Vec3::new(x, y, cab.1), Vec3::new(x, y, back - 0.2));
            push_line(mesh, 0.04, ends, RAILING);
        };
        rail(mesh, deck + 1.05);
        rail(mesh, deck + 0.55);
        for post in 0..8_u8 {
            let z = cab.1 + 0.3 + (back - 0.6 - cab.1) * f32::from(post) / 7.0;
            let ends = (Vec3::new(x, deck, z), Vec3::new(x, deck + 1.05, z));
            push_line(mesh, 0.04, ends, RAILING);
        }
        for (z, step) in [
            (front + 0.35, 0.0),
            (back - 0.35, 0.0),
            (front + 0.35, 0.45),
        ] {
            push_box(
                mesh,
                Vec3::new(side * (w - 0.2), 0.45 + step, z),
                Vec3::new(0.35, 0.05, 0.5),
                RAILING,
            );
        }
        let screen = Vec3::new(side * w * 0.5, 3.6, cab.0 - 0.012);
        push_box(mesh, screen, Vec3::new(w * 0.72, 0.7, 0.03), GLASS);
    }
    for fan in 0..3_u8 {
        let z = back - 2.0 - 1.35 * f32::from(fan);
        push_box(
            mesh,
            Vec3::new(0.0, h - 0.2, z),
            Vec3::new(1.1, 0.12, 1.1),
            DARK,
        );
    }
    push_box(
        mesh,
        Vec3::new(0.0, h - 0.12, -1.0),
        Vec3::new(0.6, 0.24, 1.3),
        DARK,
    );
    push_box(
        mesh,
        Vec3::new(0.0, h - 0.14, cab.0 + 0.8),
        Vec3::new(0.5, 0.16, 0.7),
        STEEL,
    );
    push_lamps(mesh, (0.3, 2.75, front + 0.98));
    push_lamps(mesh, (0.3, 3.4, back - 0.88));
    for (z, turn) in [(front + 0.05, -0.12), (back - 0.05, 0.12)] {
        block(
            mesh,
            Vec3::new(-w + 0.25, 0.12, z.min(z + turn)),
            Vec3::new(w - 0.25, 1.2, z.max(z + turn)),
            FRAME,
        );
    }
}

/// A car with two rows of windows, sides that lean in above and below, and doors low between.
fn push_passenger_car(mesh: &mut MeshData, size: Vec3, color: [f32; 4], has_cab: bool) {
    let (w, h, l) = (size.x * 0.5, size.y, size.z);
    let (front, back) = (-l * 0.5, l * 0.5);
    push_running_gear(mesh, l, 2);
    let from = if has_cab { front + 0.35 } else { front };
    let body = [
        (-w + 0.28, 0.45),
        (-w, 1.0),
        (-w, h - 1.5),
        (-w + 0.42, h),
        (w - 0.42, h),
        (w, h - 1.5),
        (w, 1.0),
        (w - 0.28, 0.45),
    ];
    let low = [(-w + 0.28, 0.45), (-w, 1.0), (w, 1.0), (w - 0.28, 0.45)];
    // The lower deck hangs between the trucks.
    let hangs = l * 0.5 - TRUCK_FROM_END_M * 2.0 - 0.2;
    push_along(mesh, &low, (-hangs, hangs), shade(color, 0.85));
    let above: Vec<(f32, f32)> = body
        .iter()
        .copied()
        .map(|(x, y)| if y < 1.0 { (x, 1.0) } else { (x, y) })
        .filter(|(x, y)| *y > 1.0 || x.abs() == w)
        .collect();
    push_along(mesh, &above, (from, back), color);
    for side in [-1.0_f32, 1.0] {
        let strip =
            |mesh: &mut MeshData, (low, high): (f32, f32), (from, to): (f32, f32), color| {
                let at = Vec3::new(side * (w + 0.012), (low + high) * 0.5, (from + to) * 0.5);
                push_box(mesh, at, Vec3::new(0.03, high - low, to - from), color);
            };
        strip(mesh, (2.3, 2.62), (from, back), BAND);
        strip(mesh, (2.66, 2.78), (from, back), SECOND_BAND);
        let apart = (hangs * 2.0) / f32::from(WINDOWS);
        for window in 0..WINDOWS {
            let z = -hangs + apart * (f32::from(window) + 0.5);
            // Two of them on the lower deck are doors.
            let is_door = window == 2 || window == WINDOWS - 3;
            if is_door {
                strip(mesh, (1.02, 2.95), (z - 0.75, z - 0.03), shade(color, 0.6));
                strip(mesh, (1.02, 2.95), (z + 0.03, z + 0.75), shade(color, 0.6));
                strip(mesh, (1.9, 2.75), (z - 0.6, z - 0.15), GLASS);
                strip(mesh, (1.9, 2.75), (z + 0.15, z + 0.6), GLASS);
            } else {
                strip(mesh, (1.35, 2.1), (z - apart * 0.4, z + apart * 0.4), GLASS);
            }
            // The upper deck's follow the lean of the sides.
            let lean = |y: f32| w - 0.42 * ((y - (h - 1.5)) / 1.5) + 0.015;
            let (y0, y1) = (h - 1.42, h - 0.6);
            let (z0, z1) = (z - apart * 0.42, z + apart * 0.42);
            let place = |y: f32, z: f32| Vec3::new(side * lean(y), y, z);
            let corners = [place(y0, z0), place(y1, z0), place(y1, z1), place(y0, z1)];
            let corners = if side > 0.0 {
                corners
            } else {
                let [a, b, c, d] = corners;
                [d, c, b, a]
            };
            push_face(mesh, corners, GLASS);
        }
    }
    // The way through to the next car.
    let end = |mesh: &mut MeshData, z: f32| {
        push_box(mesh, Vec3::new(0.0, 2.1, z), Vec3::new(1.0, 2.0, 0.3), DARK);
    };
    end(mesh, back);
    if has_cab {
        push_box(
            mesh,
            Vec3::new(0.0, 3.55, from - 0.02),
            Vec3::new(w * 1.6, 0.8, 0.08),
            GLASS,
        );
        push_box(
            mesh,
            Vec3::new(0.0, 1.55, from - 0.12),
            Vec3::new(w * 1.9, 1.1, 0.26),
            BAND,
        );
        push_box(
            mesh,
            Vec3::new(0.0, 0.6, from - 0.05),
            Vec3::new(w * 1.7, 0.8, 0.2),
            DARK,
        );
        push_lamps(mesh, (w * 0.62, 1.75, from - 0.27));
        push_box(
            mesh,
            Vec3::new(0.0, h - 0.18, from - 0.04),
            Vec3::new(0.5, 0.18, 0.12),
            LAMP,
        );
    } else {
        end(mesh, front);
    }
}

fn push_box_car(mesh: &mut MeshData, size: Vec3, color: [f32; 4]) {
    let (w, h, l) = (size.x * 0.5, size.y, size.z);
    let end = l * 0.5 - 0.15;
    push_running_gear(mesh, l, 2);
    block(
        mesh,
        Vec3::new(-w * 0.9, 0.85, -end),
        Vec3::new(w * 0.9, FLOOR_M, end),
        DARK,
    );
    let body = [
        (-w + 0.05, FLOOR_M),
        (-w + 0.05, h - 0.25),
        (0.0, h),
        (w - 0.05, h - 0.25),
        (w - 0.05, FLOOR_M),
    ];
    push_along(mesh, &body, (-end, end), color);
    for side in [-1.0_f32, 1.0] {
        let x = side * (w - 0.03);
        for rib in 0..10_u8 {
            let z = -end + 0.3 + (end * 2.0 - 0.6) * f32::from(rib) / 9.0;
            if z.abs() > 1.7 {
                let middle = (FLOOR_M + h - 0.25) * 0.5;
                let size = Vec3::new(0.06, h - 0.3 - FLOOR_M, 0.12);
                push_box(mesh, Vec3::new(x, middle, z), size, shade(color, 0.85));
            }
        }
        push_box(
            mesh,
            Vec3::new(x, (FLOOR_M + h - 0.4) * 0.5, 0.0),
            Vec3::new(0.09, h - 0.5 - FLOOR_M, 3.0),
            shade(color, 1.18),
        );
        push_box(
            mesh,
            Vec3::new(x, h - 0.4, 0.8),
            Vec3::new(0.1, 0.08, 4.8),
            STEEL,
        );
        let ladder = Vec3::new(x + side * 0.03, 2.2, end - 0.35);
        for step in 0..6_u8 {
            let up = Vec3::Y * (f32::from(step) * 0.42 - 0.9);
            push_box(mesh, ladder + up, Vec3::new(0.05, 0.05, 0.45), STEEL);
        }
    }
}

fn push_tank_car(mesh: &mut MeshData, size: Vec3, color: [f32; 4]) {
    let (w, h, l) = (size.x * 0.5, size.y, size.z);
    let end = l * 0.5 - 0.15;
    push_running_gear(mesh, l, 2);
    block(
        mesh,
        Vec3::new(-0.45, 0.8, -end),
        Vec3::new(0.45, 1.05, end),
        DARK,
    );
    let radius = (h - 0.4 - FLOOR_M) * 0.5;
    let middle = FLOOR_M + radius;
    push_along(mesh, &round(radius, middle), (-end + 1.5, end - 1.5), color);
    for (from, to) in [(-end + 1.15, -end + 1.5), (end - 1.5, end - 1.15)] {
        push_along(mesh, &round(radius * 0.86, middle), (from, to), color);
    }
    // The dome with its valves, the platform about it, and a ladder on both sides.
    push_box(
        mesh,
        Vec3::new(0.0, h - 0.25, 0.0),
        Vec3::new(0.8, 0.5, 0.8),
        shade(color, 0.8),
    );
    push_box(
        mesh,
        Vec3::new(0.0, h - 0.42, 0.0),
        Vec3::new(1.9, 0.05, 2.2),
        STEEL,
    );
    for side in [-1.0_f32, 1.0] {
        let ends = (
            Vec3::new(side * (w - 0.1), FLOOR_M - 0.1, 0.3),
            Vec3::new(side * 0.9, h - 0.4, 0.3),
        );
        push_line(mesh, 0.05, ends, STEEL);
        let other = (ends.0 - Vec3::Z * 0.6, ends.1 - Vec3::Z * 0.6);
        push_line(mesh, 0.05, other, STEEL);
        block(
            mesh,
            Vec3::new((side * (w - 0.35)).min(side * w), FLOOR_M - 0.15, -end),
            Vec3::new((side * (w - 0.35)).max(side * w), FLOOR_M - 0.08, end),
            DARK,
        );
    }
    for z in [-end + 2.4, end - 2.4] {
        push_box(
            mesh,
            Vec3::new(0.0, FLOOR_M + 0.1, z),
            Vec3::new(w * 1.5, 0.7, 0.4),
            DARK,
        );
    }
}

fn push_hopper_car(mesh: &mut MeshData, size: Vec3, color: [f32; 4]) {
    let (w, h, l) = (size.x * 0.5, size.y, size.z);
    let end = l * 0.5 - 0.15;
    push_running_gear(mesh, l, 2);
    block(
        mesh,
        Vec3::new(-0.35, 0.8, -end),
        Vec3::new(0.35, 1.05, end),
        DARK,
    );
    // A body with ends that slope in, and three chutes below.
    let slope = 2.4;
    let body = [
        (-w + 0.05, 1.6),
        (-w, 2.3),
        (-w + 0.15, h - 0.45),
        (-w + 0.7, h - 0.08),
        (w - 0.7, h - 0.08),
        (w - 0.15, h - 0.45),
        (w, 2.3),
        (w - 0.05, 1.6),
    ];
    push_along(mesh, &body, (-end + slope, end - slope), color);
    for side in [-1.0_f32, 1.0] {
        let place = |x: f32, y: f32, z: f32| Vec3::new(x, y, side * z);
        let (inner, outer) = (end - slope, end - 0.3);
        // A wedge from the bottom of the body up and out to the roof.
        let top = |x: f32| place(x, h - 0.45, outer);
        let bottom = |x: f32| place(x, 1.6, inner);
        let wall = |x: f32| place(x, h - 0.45, inner);
        let mut face = |corners: [Vec3; 4]| {
            let [a, b, c, d] = corners;
            push_face(
                mesh,
                if side > 0.0 {
                    [a, b, c, d]
                } else {
                    [d, c, b, a]
                },
                color,
            );
        };
        let x = w - 0.15;
        face([bottom(-x), bottom(x), top(x), top(-x)]);
        face([wall(-x), top(-x), top(x), wall(x)]);
        face([bottom(x), wall(x), top(x), top(x)]);
        face([bottom(-x), top(-x), wall(-x), wall(-x)]);
        for post in [-1.0_f32, 1.0] {
            let ends = (
                place(post * (w - 0.2), 1.0, outer),
                place(post * (w - 0.2), h - 0.45, outer),
            );
            push_line(mesh, 0.12, ends, shade(color, 0.7));
        }
        block(
            mesh,
            Vec3::new(-w + 0.1, 0.98, (side * outer).min(side * (outer - 1.8))),
            Vec3::new(w - 0.1, 1.08, (side * outer).max(side * (outer - 1.8))),
            shade(color, 0.7),
        );
        for rib in 0..9_u8 {
            let z = -inner + inner * 2.0 * f32::from(rib) / 8.0;
            let at = Vec3::new(side * w, (2.0 + h - 0.5) * 0.5, z);
            push_box(mesh, at, Vec3::new(0.08, h - 2.5, 0.1), shade(color, 0.85));
        }
    }
    for chute in [-1.0_f32, 0.0, 1.0] {
        push_box(
            mesh,
            Vec3::new(0.0, 1.05, chute * (end - slope) * 0.62),
            Vec3::new(w * 1.3, 1.15, 1.6),
            shade(color, 0.7),
        );
    }
    push_box(
        mesh,
        Vec3::new(0.0, h - 0.05, 0.0),
        Vec3::new(0.7, 0.1, end * 1.7),
        STEEL,
    );
}

fn push_container_car(mesh: &mut MeshData, size: Vec3, color: [f32; 4]) {
    let (w, h, l) = (size.x * 0.5, size.y, size.z);
    let end = l * 0.5 - 0.15;
    push_running_gear(mesh, l, 2);
    let well = l * 0.5 - TRUCK_FROM_END_M * 2.0 + 1.35;
    for side in [-1.0_f32, 1.0] {
        let x = side * (w - 0.06);
        push_box(
            mesh,
            Vec3::new(x, 0.85, 0.0),
            Vec3::new(0.12, 0.9, well * 2.0),
            DARK,
        );
        block(
            mesh,
            Vec3::new(-w + 0.15, 1.0, (side * well).min(side * end)),
            Vec3::new(w - 0.15, 1.25, (side * well).max(side * end)),
            DARK,
        );
    }
    block(
        mesh,
        Vec3::new(-w, 0.35, -well),
        Vec3::new(w, 0.45, well),
        DARK,
    );
    let tall = (h - 0.5) * 0.5;
    let half = 1.22;
    // The one above is of another line.
    let above = [color[2], color[1], color[0], 1.0];
    for (number, (paint, long)) in [(color, well - 0.12), (above, well - 0.05)]
        .into_iter()
        .enumerate()
    {
        let from = 0.47 + tall * number as f32;
        let (low, high) = (from + 0.02, from + tall - 0.02);
        block(
            mesh,
            Vec3::new(-half, low, -long),
            Vec3::new(half, high, long),
            paint,
        );
        for side in [-1.0_f32, 1.0] {
            for rib in 0..14_u8 {
                let z = -long + 0.3 + (long * 2.0 - 0.6) * f32::from(rib) / 13.0;
                let at = Vec3::new(side * (half + 0.012), (low + high) * 0.5, z);
                push_box(
                    mesh,
                    at,
                    Vec3::new(0.03, high - low - 0.3, 0.16),
                    shade(paint, 0.82),
                );
            }
        }
    }
}

/// The post of a level crossing with its crossed boards and its two lights towards +Z.
/// `left` says which light is lit, if one is.
pub(crate) fn push_crossing_signal(mesh: &mut MeshData, high: f32, floor: f32, left: Option<bool>) {
    let first = mesh.positions.len();
    const WHITE: [f32; 4] = [0.85, 0.85, 0.82, 1.0];
    const RED: [f32; 4] = [0.95, 0.03, 0.02, 1.0];
    const UNLIT: [f32; 4] = [0.16, 0.02, 0.02, 1.0];
    push_box(
        mesh,
        Vec3::new(0.0, high * 0.5, 0.0),
        Vec3::new(0.12, high, 0.12),
        STEEL,
    );
    push_box(
        mesh,
        Vec3::new(0.0, 0.1, 0.0),
        Vec3::new(0.5, 0.2, 0.5),
        [0.4, 0.4, 0.38, 1.0],
    );
    // The machine that turns the arm.
    push_box(
        mesh,
        Vec3::new(0.0, 1.05, -0.14),
        Vec3::new(0.42, 0.5, 0.36),
        STEEL,
    );
    for turn in [-1.0_f32, 1.0] {
        let at = Vec3::new(0.0, high - 0.45, 0.09 + 0.02 * turn);
        let reach = Vec3::new(0.52, 0.4 * turn, 0.0);
        push_face_line(mesh, (at - reach, at + reach), 0.2, WHITE);
    }
    push_box(
        mesh,
        Vec3::new(0.0, LIGHTS_M.0, 0.08),
        Vec3::new(LIGHTS_M.1 * 2.0, 0.07, 0.07),
        STEEL,
    );
    for side in [-1.0_f32, 1.0] {
        let is_lit = left == Some(side < 0.0);
        let at = Vec3::new(side * LIGHTS_M.1, LIGHTS_M.0, 0.0);
        let disc = |radius: f32| -> Vec<(f32, f32)> {
            round(radius, at.y)
                .into_iter()
                .map(|(x, y)| (x + at.x, y))
                .collect()
        };
        push_along(mesh, &disc(HOOD_M), (0.1, 0.13), DARK);
        push_along(
            mesh,
            &disc(LIGHTS_M.2),
            (0.13, 0.17),
            if is_lit { RED } else { UNLIT },
        );
        push_box(
            mesh,
            Vec3::new(at.x, at.y + LIGHTS_M.2 + 0.04, 0.24),
            Vec3::new(0.3, 0.03, 0.24),
            DARK,
        );
    }
    for position in mesh.positions.iter_mut().skip(first) {
        position[1] += floor;
    }
}

/// A flat board from one place to another, seen from both sides.
fn push_face_line(mesh: &mut MeshData, (from, to): (Vec3, Vec3), wide: f32, color: [f32; 4]) {
    let way = (to - from).normalize_or(Vec3::X);
    let across = Vec3::new(-way.y, way.x, 0.0) * wide * 0.5;
    let corners = [from - across, to - across, to + across, from + across];
    push_face(mesh, corners, color);
    let [a, b, c, d] = corners;
    push_face(mesh, [d, c, b, a], color);
}

/// The disc of a light of a crossing as it glows, a little before the one that is drawn with
/// the post.
pub(crate) fn crossing_light_mesh(is_left: bool, floor: f32) -> MeshData {
    let mut mesh = MeshData::default();
    let side = if is_left { -1.0 } else { 1.0 };
    let middle = Vec3::new(side * LIGHTS_M.1, floor + LIGHTS_M.0, 0.18);
    let place = |at: u8| {
        let turn = f32::from(at) / f32::from(SIDES) * TAU;
        middle + Vec3::new(turn.cos(), turn.sin(), 0.0) * LIGHTS_M.2
    };
    for at in 0..SIDES {
        let (a, b) = (place(at), place(at + 1));
        push_face(&mut mesh, [middle, a, b, b], [1.0, 0.05, 0.03, 1.0]);
    }
    mesh
}

/// The arm of a crossing, which reaches out towards -X from where it turns, in red and white,
/// with a weight behind.
pub(crate) fn push_crossing_arm(mesh: &mut MeshData, size: Vec3) {
    const RED: [f32; 4] = [0.7, 0.04, 0.03, 1.0];
    const WHITE: [f32; 4] = [0.88, 0.88, 0.85, 1.0];
    const STRIPE_M: f32 = 0.55;
    let stripes = (size.x / STRIPE_M).ceil().max(1.0);
    let each = size.x / stripes;
    for stripe in 0..stripes as u16 {
        let x = -(f32::from(stripe) + 0.5) * each;
        let color = if stripe.is_multiple_of(2) { RED } else { WHITE };
        push_box(
            mesh,
            Vec3::new(x, 0.0, -0.36),
            Vec3::new(each, size.y, size.z),
            color,
        );
    }
    push_box(
        mesh,
        Vec3::new(0.35, 0.0, -0.36),
        Vec3::new(0.7, 0.14, 0.1),
        STEEL,
    );
    push_box(
        mesh,
        Vec3::new(0.7, 0.0, -0.36),
        Vec3::new(0.25, 0.42, 0.2),
        DARK,
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    /// How far apart what is lowest and highest on an axis are.
    fn reach(mesh: &MeshData, axis: usize) -> (f32, f32) {
        let places = mesh.positions.iter().map(|at| at[axis]);
        places.fold((f32::MAX, f32::MIN), |(low, high), at| {
            (low.min(at), high.max(at))
        })
    }

    #[test]
    fn every_car_is_as_wide_and_high_as_it_is_said_and_stands_on_the_rails() {
        for kind in StandIn::ALL
            .iter()
            .copied()
            .filter(|kind| kind.is_of_train())
        {
            let size = Vec3::new(3.0, 4.7, 18.0);
            let mut mesh = MeshData::default();
            push_vehicle(&mut mesh, kind, size, 0.0, [0.5, 0.4, 0.3, 1.0]);
            let ((left, right), (low, high)) = (reach(&mesh, 0), reach(&mesh, 1));
            assert!(
                right - left < size.x + 0.25,
                "{kind:?} is {} wide",
                right - left
            );
            assert!(low.abs() < 0.02, "{kind:?} stands at {low}");
            assert!((high - size.y).abs() < 0.12, "{kind:?} is {high} high");
            let (front, back) = reach(&mesh, 2);
            // The couplers of two cars meet between them.
            assert!(
                back - front < size.z + 0.95,
                "{kind:?} is {} long",
                back - front
            );
            assert!(
                mesh.indices.len() / 3 < 2_600,
                "{kind:?}: {}",
                mesh.indices.len() / 3
            );
        }
    }

    #[test]
    fn the_arm_reaches_over_the_road_from_where_it_turns() {
        let mut mesh = MeshData::default();
        push_crossing_arm(&mut mesh, Vec3::new(5.0, 0.11, 0.05));
        let (left, right) = reach(&mesh, 0);
        assert!((left + 5.0).abs() < 1e-4 && right < 1.0);
    }
}
