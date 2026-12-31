//! Motorcycles, bicycles, electric scooters, skateboards and roller skates, drawn from tubes, wheels and boxes.
//!
//! All are the same figure and differ in size: what is narrower than a
//! motorcycle's bars is a bicycle, what is narrower
//! still a scooter, and what is as narrow as a foot is long a skateboard.

use crate::apart::Marks;
use crate::dirt_bike_mesh::push_dirt_bike;
use crate::primitives::{push_box, shade};
use crate::seats::SADDLE_UP_SHARE;
use ow_math::{Quat, Vec3};
use ow_port_render::MeshData;
use ow_vehicles::bike_part;
use std::f32::consts::TAU;

/// Two wheels at least this wide, in metres, are a motorcycle.
pub(crate) const MOTORCYCLE_FROM_M: f32 = 0.7;
/// A motorcycle at least this high, in metres, is a dirt bike.
pub(crate) const DIRT_BIKE_FROM_M: f32 = 1.5;
/// Two wheels narrower than this, in metres, are a scooter to stand on.
pub(crate) const SCOOTER_BELOW_M: f32 = 0.55;

/// Two wheels narrower than this, in metres, are a skateboard.
pub(crate) const SKATEBOARD_BELOW_M: f32 = 0.3;
/// What is as narrow as that and shorter than this, in metres, is a pair of roller skates.
pub(crate) const SKATES_BELOW_M: f32 = 0.5;

pub(crate) const TYRE: [f32; 4] = [0.025, 0.025, 0.028, 1.0];
pub(crate) const METAL: [f32; 4] = [0.45, 0.46, 0.48, 1.0];
pub(crate) const DARK: [f32; 4] = [0.05, 0.05, 0.055, 1.0];
pub(crate) const LEATHER: [f32; 4] = [0.03, 0.026, 0.024, 1.0];
const LAMP: [f32; 4] = [0.95, 0.93, 0.8, 1.0];
pub(crate) const TAIL: [f32; 4] = [0.7, 0.05, 0.04, 1.0];

/// How many corners a tyre and a tube have round them, and how many a tyre has
/// across.
const ROUND: u32 = 20;
const TUBE_SIDES: u32 = 6;
/// How many spokes a bicycle's wheel shows.
const SPOKES: u32 = 8;

/// How high the deck of a scooter is, and how far its bars are behind the
/// middle of its front wheel, in metres.
pub(crate) const SCOOTER_DECK_UP_M: f32 = 0.15;
const SCOOTER_BARS_BACK_M: f32 = 0.13;

/// Where the pedals of a bicycle turn, from the ground under its middle, in
/// metres. The cranks are left out: the feet go round, and the mesh does not.
const CRANK_M: Vec3 = Vec3::new(0.0, 0.29, -0.06);

/// A tube from one place to another, closed at both ends.
pub(crate) fn tube(mesh: &mut MeshData, from: Vec3, to: Vec3, radius: f32, color: [f32; 4]) {
    let along = (to - from).normalize_or(Vec3::Y);
    let across = if along.x.abs() < 0.9 {
        Vec3::X
    } else {
        Vec3::Y
    };
    let u = along.cross(across).normalize_or(Vec3::X);
    let v = along.cross(u);
    let mut vertex = |at: Vec3, normal: Vec3| {
        let index = mesh.positions.len() as u32;
        mesh.positions.push([at.x, at.y, at.z]);
        mesh.normals.push([normal.x, normal.y, normal.z]);
        mesh.colors.push(color);
        index
    };
    let corners: Vec<Vec3> = (0..TUBE_SIDES)
        .map(|side| {
            let (sin, cos) = (side as f32 / TUBE_SIDES as f32 * TAU).sin_cos();
            u * cos + v * sin
        })
        .collect();
    let mut indices = Vec::new();
    let ring = |vertex: &mut dyn FnMut(Vec3, Vec3) -> u32, end: Vec3, normal: Option<Vec3>| {
        corners
            .iter()
            .map(|out| vertex(end + *out * radius, normal.unwrap_or(*out)))
            .collect::<Vec<u32>>()
    };
    let (near, far) = (ring(&mut vertex, from, None), ring(&mut vertex, to, None));
    let ends = [
        (ring(&mut vertex, from, Some(-along)), false),
        (ring(&mut vertex, to, Some(along)), true),
    ];
    let sides = TUBE_SIDES as usize;
    for side in 0..sides {
        let next = (side + 1) % sides;
        let (a, b, c, d) = (near[side], near[next], far[side], far[next]);
        indices.extend([a, b, c, b, d, c]);
    }
    for (end, faces_on) in ends {
        for side in 1..sides - 1 {
            let (a, b, c) = (end[0], end[side], end[side + 1]);
            indices.extend(if faces_on { [a, b, c] } else { [a, c, b] });
        }
    }
    mesh.indices.extend(indices);
}

/// A tyre round an axle along X.
pub(crate) fn tyre(
    mesh: &mut MeshData,
    middle: Vec3,
    radius: f32,
    thick: (f32, f32),
    color: [f32; 4],
) {
    let (wide, deep) = (thick.0 * 0.5, thick.1 * 0.5);
    let base = mesh.positions.len() as u32;
    for step in 0..ROUND {
        let (sin, cos) = (step as f32 / ROUND as f32 * TAU).sin_cos();
        let out = Vec3::new(0.0, cos, sin);
        for side in 0..TUBE_SIDES {
            let (up, along) = ((side as f32 + 0.5) / TUBE_SIDES as f32 * TAU).sin_cos();
            let at = middle + out * (radius - deep + up * deep) + Vec3::X * (along * wide);
            let normal = (out * (up * wide) + Vec3::X * (along * deep)).normalize_or(out);
            mesh.positions.push([at.x, at.y, at.z]);
            mesh.normals.push([normal.x, normal.y, normal.z]);
            mesh.colors.push(color);
        }
    }
    for step in 0..ROUND {
        let on = (step + 1) % ROUND;
        for side in 0..TUBE_SIDES {
            let next = (side + 1) % TUBE_SIDES;
            let at = |step: u32, side: u32| base + step * TUBE_SIDES + side;
            let (a, b, c, d) = (at(step, side), at(step, next), at(on, side), at(on, next));
            mesh.indices.extend([a, b, c, b, d, c]);
        }
    }
}

/// Adds a motorcycle, a bicycle, a scooter, a skateboard or roller skates of a size to a mesh, its wheels on `floor`
/// and facing -Z, and marks the parts of a motorcycle.
pub(crate) fn push_bike(
    mesh: &mut MeshData,
    size: Vec3,
    floor: f32,
    color: [f32; 4],
    marks: &mut Marks,
) {
    if size.x >= MOTORCYCLE_FROM_M && size.y >= DIRT_BIKE_FROM_M {
        push_dirt_bike(mesh, size, floor, color, marks);
    } else if size.x >= MOTORCYCLE_FROM_M {
        push_motorcycle(mesh, size, floor, color, marks);
    } else if size.x < SKATEBOARD_BELOW_M && size.z < SKATES_BELOW_M {
        push_skates(mesh, size, floor, color);
    } else if size.x < SKATEBOARD_BELOW_M {
        push_skateboard(mesh, size, floor, color);
    } else if size.x < SCOOTER_BELOW_M {
        push_scooter(mesh, size, floor, color);
    } else {
        push_bicycle(mesh, size, floor, color);
    }
}

fn push_bicycle(mesh: &mut MeshData, size: Vec3, floor: f32, color: [f32; 4]) {
    let (w, h, l) = (size.x, size.y, size.z);
    let radius = l * 0.19;
    let at = |x: f32, y: f32, z: f32| Vec3::new(x, floor + y, z);
    let (front, back) = (-l * 0.5 + radius, l * 0.5 - radius);
    for z in [front, back] {
        let hub = at(0.0, radius, z);
        tyre(mesh, hub, radius, (0.035, 0.035), TYRE);
        for spoke in 0..SPOKES / 2 {
            let (sin, cos) = (spoke as f32 / SPOKES as f32 * TAU).sin_cos();
            let out = Vec3::new(0.0, cos, sin) * (radius - 0.03);
            tube(mesh, hub - out, hub + out, 0.004, METAL);
        }
        tube(
            mesh,
            hub - Vec3::X * 0.05,
            hub + Vec3::X * 0.05,
            0.02,
            METAL,
        );
    }
    let saddle_m = h * SADDLE_UP_SHARE;
    let seat_z = l * 0.12;
    let crank = at(0.0, CRANK_M.y, CRANK_M.z);
    let seat = at(0.0, saddle_m - 0.12, seat_z - 0.02);
    let head = at(0.0, saddle_m - 0.06, front + 0.2);
    let low = at(0.0, saddle_m - 0.2, front + 0.17);
    for (from, to, thick) in [
        (crank, seat, 0.017),
        (seat, head, 0.016),
        (low, crank, 0.02),
        (head, low, 0.021),
    ] {
        tube(mesh, from, to, thick, color);
    }
    for x in [-0.045, 0.045] {
        let hub = at(x, radius, back);
        tube(mesh, crank + Vec3::X * (x * 0.6), hub, 0.01, color);
        tube(mesh, seat + Vec3::X * (x * 0.4), hub, 0.009, color);
        tube(mesh, low + Vec3::X * x, at(x, radius, front), 0.012, color);
    }
    // The saddle on its post, and the bars on theirs.
    tube(mesh, seat, at(0.0, saddle_m - 0.03, seat_z), 0.013, METAL);
    let cushion = at(0.0, saddle_m - 0.02, seat_z);
    push_box(mesh, cushion, Vec3::new(0.13, 0.05, 0.25), LEATHER);
    let bars = at(0.0, h * 0.62, front + 0.17);
    tube(mesh, head, bars, 0.014, METAL);
    let half = w * 0.5;
    let grip = Vec3::new(0.0, 0.01, 0.1);
    for side in [-1.0, 1.0] {
        let end = bars + Vec3::X * (side * half) + grip;
        let from = end - Vec3::X * (side * 0.13);
        tube(mesh, bars, from, 0.012, METAL);
        tube(mesh, from, end, 0.017, DARK);
    }
    let gear = crank + Vec3::X * 0.055;
    tube(mesh, gear, gear + Vec3::X * 0.008, 0.09, METAL);
}

/// How thick the deck of a skateboard is and how large its wheels are across, in metres;
/// how much of its length its nose and its tail each take, and how far they turn up, in
/// radians.
const BOARD_M: f32 = 0.014;
const BOARD_WHEEL_M: f32 = 0.054;
const BOARD_ENDS: f32 = 0.17;
const BOARD_ENDS_UP_RAD: f32 = 0.32;

fn push_skateboard(mesh: &mut MeshData, size: Vec3, floor: f32, color: [f32; 4]) {
    let (w, h, l) = (size.x, size.y, size.z);
    let at = |x: f32, y: f32, z: f32| Vec3::new(x, floor + y, z);
    let flat_l = l * (1.0 - BOARD_ENDS * 2.0);
    let end_l = l * BOARD_ENDS / BOARD_ENDS_UP_RAD.cos();
    let deck_y = h - BOARD_M * 0.5;
    // The grip on top, and the painted wood under it.
    for (up, thick, color) in [(0.0, 0.004, DARK), (-0.006, 0.01, color)] {
        let middle = at(0.0, deck_y + up, 0.0);
        push_box(mesh, middle, Vec3::new(w, thick, flat_l), color);
        for end in [-1.0, 1.0] {
            let turned = Quat::from_rotation_x(-end * BOARD_ENDS_UP_RAD);
            let out = turned.rotate(Vec3::new(0.0, 0.0, end * end_l * 0.5));
            let mut piece = MeshData::default();
            let narrow = Vec3::new(w * 0.88, thick, end_l);
            push_box(&mut piece, Vec3::ZERO, narrow, color);
            let from = middle + Vec3::Z * (end * flat_l * 0.5) + out;
            let base = mesh.positions.len() as u32;
            for (position, normal) in piece.positions.iter().zip(&piece.normals) {
                let placed = from + turned.rotate(Vec3::from_array(*position));
                mesh.positions.push(placed.to_array());
                let normal = turned.rotate(Vec3::from_array(*normal));
                mesh.normals.push(normal.to_array());
            }
            mesh.colors.extend(&piece.colors);
            mesh.indices.extend(piece.indices.iter().map(|i| base + i));
        }
    }
    for z in [-flat_l * 0.36, flat_l * 0.36] {
        let axle = at(0.0, BOARD_WHEEL_M * 0.5, z);
        let foot = Vec3::new(0.05, h - BOARD_WHEEL_M * 0.5 - BOARD_M, 0.05);
        push_box(mesh, axle + Vec3::Y * (foot.y * 0.5), foot, METAL);
        let half = Vec3::X * (w * 0.4);
        tube(mesh, axle - half, axle + half, 0.006, METAL);
        for side in [-1.0, 1.0] {
            let out = axle + half * side;
            let wide = Vec3::X * (side * 0.032);
            tube(mesh, out - wide, out, BOARD_WHEEL_M * 0.5, LAMP);
        }
    }
}

/// Where the ankles of whoever has roller skates on are: how far each is from the middle and
/// how far ahead of it, in metres.
pub(crate) const SKATES_ANKLES_M: (f32, f32) = (0.091, 0.052);
/// How far the toe of a skate is from the ankle and how far the heel, how wide the boot is,
/// and how high over the sole it reaches, in metres.
const SKATE_TOE_M: f32 = 0.19;
const SKATE_HEEL_M: f32 = 0.09;
const SKATE_WIDE_M: f32 = 0.1;
const SKATE_HIGH_M: f32 = 0.2;
const SKATE_WHEEL_M: f32 = 0.058;

/// Adds a boot on wheels round each foot: they hide the shoes in them.
fn push_skates(mesh: &mut MeshData, size: Vec3, floor: f32, color: [f32; 4]) {
    let sole = size.y;
    let (out_m, ahead_m) = SKATES_ANKLES_M;
    for side in [-1.0, 1.0] {
        let at = |x: f32, y: f32, z: f32| Vec3::new(side * out_m + x, floor + y, z - ahead_m);
        let long = SKATE_TOE_M + SKATE_HEEL_M;
        let middle = (SKATE_HEEL_M - SKATE_TOE_M) * 0.5;
        push_box(
            mesh,
            at(0.0, sole - 0.008, middle),
            Vec3::new(SKATE_WIDE_M * 0.9, 0.016, long),
            DARK,
        );
        // Over the toes, and round the ankle.
        push_box(
            mesh,
            at(0.0, sole + 0.045, middle),
            Vec3::new(SKATE_WIDE_M, 0.09, long),
            color,
        );
        push_box(
            mesh,
            at(0.0, sole + SKATE_HIGH_M * 0.5, 0.0),
            Vec3::new(SKATE_WIDE_M * 1.1, SKATE_HIGH_M, 0.14),
            color,
        );
        for lace in 0..4_u8 {
            let up = f32::from(lace);
            push_box(
                mesh,
                at(0.0, sole + 0.095 + up * 0.028, -0.075 - (3.0 - up) * 0.006),
                Vec3::new(SKATE_WIDE_M * 0.6, 0.007, 0.03),
                DARK,
            );
        }
        // The stop at the toes.
        let stop = at(0.0, sole * 0.5, -SKATE_TOE_M + 0.01);
        tube(mesh, stop, stop + Vec3::Y * (sole * 0.5), 0.02, TAIL);
        for z in [-0.115, 0.045] {
            let axle = at(0.0, SKATE_WHEEL_M * 0.5, z);
            let half = Vec3::X * 0.056;
            tube(mesh, axle - half, axle + half, 0.006, METAL);
            push_box(
                mesh,
                axle + Vec3::Y * (sole - SKATE_WHEEL_M * 0.5) * 0.5,
                Vec3::new(0.03, sole - SKATE_WHEEL_M * 0.5, 0.03),
                METAL,
            );
            for end in [-1.0, 1.0] {
                let out = axle + half * end;
                let wide = Vec3::X * (end * 0.034);
                tube(mesh, out - wide, out, SKATE_WHEEL_M * 0.5, TAIL);
            }
        }
    }
}

fn push_scooter(mesh: &mut MeshData, size: Vec3, floor: f32, color: [f32; 4]) {
    let (w, h, l) = (size.x, size.y, size.z);
    let radius = 0.115;
    let at = |x: f32, y: f32, z: f32| Vec3::new(x, floor + y, z);
    let (front, back) = (-l * 0.5 + radius, l * 0.5 - radius);
    for z in [front, back] {
        let hub = at(0.0, radius, z);
        tyre(mesh, hub, radius, (0.05, 0.045), TYRE);
        tube(
            mesh,
            hub - Vec3::X * 0.03,
            hub + Vec3::X * 0.03,
            0.065,
            METAL,
        );
    }
    // The deck, the battery under it, and the neck up to the stem.
    let deck_l = back - front - radius * 2.0 - 0.06;
    let deck = at(0.0, SCOOTER_DECK_UP_M - 0.015, 0.02);
    push_box(mesh, deck, Vec3::new(0.17, 0.03, deck_l), DARK);
    push_box(
        mesh,
        deck - Vec3::Y * 0.035,
        Vec3::new(0.14, 0.04, deck_l - 0.04),
        color,
    );
    let head = at(0.0, radius * 2.0 + 0.09, front + 0.05);
    tube(mesh, deck - Vec3::Z * (deck_l * 0.5), head, 0.026, color);
    for x in [-0.05, 0.05] {
        let hub = at(x, radius, front);
        tube(mesh, hub, head + Vec3::X * (x * 0.5), 0.014, METAL);
        let tail = deck + Vec3::new(x, 0.0, deck_l * 0.5);
        tube(mesh, tail, at(x, radius, back), 0.014, METAL);
    }
    push_box(
        mesh,
        at(0.0, radius * 2.0 + 0.015, back),
        Vec3::new(0.07, 0.012, 0.16),
        DARK,
    );
    let light = at(0.0, radius * 2.0 - 0.02, back + 0.075);
    push_box(mesh, light, Vec3::new(0.05, 0.03, 0.015), TAIL);
    let bars = at(0.0, h - 0.02, front + SCOOTER_BARS_BACK_M);
    tube(mesh, head, bars, 0.021, color);
    let lamp = bars - Vec3::new(0.0, 0.07, 0.03);
    push_box(mesh, lamp, Vec3::new(0.05, 0.05, 0.03), LAMP);
    for side in [-1.0, 1.0] {
        let end = bars + Vec3::X * (side * w * 0.5);
        let from = end - Vec3::X * (side * 0.11);
        tube(mesh, bars, from, 0.012, METAL);
        tube(mesh, from, end, 0.016, DARK);
    }
}

fn push_motorcycle(
    mesh: &mut MeshData,
    size: Vec3,
    floor: f32,
    color: [f32; 4],
    marks: &mut Marks,
) {
    let (w, h, l) = (size.x, size.y, size.z);
    let radius = h * 0.235;
    let at = |x: f32, y: f32, z: f32| Vec3::new(x, floor + y, z);
    let (front, back) = (-l * 0.5 + radius, l * 0.5 - radius);
    for (z, wide, part) in [
        (front, 0.11, bike_part::FRONT_WHEEL),
        (back, 0.15, bike_part::REAR_WHEEL),
    ] {
        let hub = at(0.0, radius, z);
        let first = mesh.positions.len();
        tyre(mesh, hub, radius, (wide, 0.1), TYRE);
        for spoke in 0..5 {
            let (sin, cos) = (spoke as f32 / 5.0 * TAU).sin_cos();
            let out = Vec3::new(0.0, cos, sin) * (radius - 0.07);
            tube(mesh, hub, hub + out, 0.02, METAL);
        }
        tube(
            mesh,
            hub - Vec3::X * 0.09,
            hub + Vec3::X * 0.09,
            0.045,
            METAL,
        );
        marks.mark(part, first, mesh);
    }
    let saddle_m = h * SADDLE_UP_SHARE;
    // The fork, from the front wheel up to the bars.
    let top = at(0.0, h * 0.6, front + 0.34);
    for x in [-0.09, 0.09] {
        let foot = at(x, radius, front);
        tube(mesh, foot, top + Vec3::X * x, 0.024, METAL);
        // The arms of the back wheel.
        let hub = at(x, radius, back);
        tube(mesh, at(x, radius + 0.06, 0.1), hub, 0.026, DARK);
        tube(mesh, at(x, saddle_m - 0.1, 0.42), hub, 0.022, METAL);
    }
    // Engine, exhaust and the frame round them.
    let engine = at(0.0, radius + 0.06, -0.06);
    push_box(mesh, engine, Vec3::new(0.3, 0.32, 0.42), METAL);
    push_box(
        mesh,
        engine + Vec3::new(0.0, 0.0, -0.02),
        Vec3::new(0.4, 0.16, 0.2),
        DARK,
    );
    tube(
        mesh,
        at(0.0, h * 0.56, front + 0.42),
        at(0.0, radius + 0.1, 0.18),
        0.03,
        DARK,
    );
    let pipe = at(0.17, radius * 0.75, 0.1);
    let first = mesh.positions.len();
    tube(mesh, at(0.12, radius + 0.1, -0.24), pipe, 0.025, METAL);
    tube(mesh, pipe, at(0.2, radius + 0.03, back + 0.1), 0.045, METAL);
    marks.mark(bike_part::EXHAUST, first, mesh);
    // The tank, rounded off by tubes along its edges, the seat and the tail.
    let tank = at(0.0, saddle_m + 0.02, -0.17);
    push_box(mesh, tank, Vec3::new(0.24, 0.2, 0.44), color);
    for x in [-0.09, 0.09] {
        let along = Vec3::new(x, 0.08, 0.0);
        let half = Vec3::Z * 0.25;
        tube(mesh, tank + along - half, tank + along + half, 0.05, color);
    }
    let seat = at(0.0, saddle_m - 0.03, l * 0.17);
    push_box(mesh, seat, Vec3::new(0.27, 0.08, 0.62), LEATHER);
    let tail = at(0.0, saddle_m - 0.02, l * 0.35);
    let first = mesh.positions.len();
    push_box(mesh, tail, Vec3::new(0.18, 0.12, 0.22), color);
    let light = tail + Vec3::Z * 0.12;
    push_box(mesh, light, Vec3::new(0.12, 0.05, 0.02), TAIL);
    marks.mark(bike_part::TAIL, first, mesh);
    // The mudguards follow the wheels.
    for (z, wide, from, to) in [(front, 0.13, -0.5, 0.7), (back, 0.17, -0.9, 0.7)] {
        let hub = at(0.0, radius, z);
        let first = mesh.positions.len();
        let steps = 5;
        for step in 0..steps {
            let angle = |step: i32| from + (to - from) * step as f32 / steps as f32;
            let place = |step: i32| {
                let turned = Quat::from_rotation_x(angle(step));
                hub + turned.rotate(Vec3::Y * (radius + 0.035))
            };
            for x in [-wide * 0.3, 0.0, wide * 0.3] {
                let aside = Vec3::X * x;
                let (a, b) = (place(step) + aside, place(step + 1) + aside);
                tube(mesh, a, b, 0.022, shade(color, 0.9));
            }
        }
        if z < 0.0 {
            marks.mark(bike_part::MUDGUARD, first, mesh);
        }
    }
    // Lamp and bars.
    let lamp = top + Vec3::new(0.0, -0.05, -0.1);
    let first = mesh.positions.len();
    tube(mesh, lamp, lamp - Vec3::Z * 0.1, 0.09, DARK);
    let glass = lamp - Vec3::Z * 0.1;
    tube(mesh, glass, glass - Vec3::Z * 0.01, 0.075, LAMP);
    marks.mark(bike_part::HEADLAMP, first, mesh);
    let bars = at(0.0, h * 0.63, front + 0.36);
    tube(mesh, top, bars, 0.03, DARK);
    for side in [-1.0, 1.0] {
        let end = bars + Vec3::new(side * w * 0.5, 0.0, 0.1);
        let from = bars + Vec3::new(side * (w * 0.5 - 0.14), 0.01, 0.06);
        tube(mesh, bars, from, 0.014, METAL);
        tube(mesh, from, end, 0.019, DARK);
        let peg = at(side * 0.16, radius - 0.02, 0.14);
        tube(mesh, peg, peg + Vec3::X * (side * 0.12), 0.016, METAL);
    }
}
