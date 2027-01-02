//! More of what stands in rooms people walk into from the street: offices, clinics, schools,
//! churches, gyms, galleries and hotels. Each stands on the floor at zero, with its back to a
//! wall and its front away from the hand.

use super::{IRON, RUBBER, STEEL, WHITE, WOOD, at, lathe, lying};
use crate::glow::FLAME;
use crate::solid::{Color, Solid, round, shade};
use ow_math::{Quat, Vec3};
use std::f32::consts::TAU;

const BRASS: Color = [0.62, 0.42, 0.12, 1.0];
const SCREEN: Color = [0.09, 0.26, 0.4, 1.0];
const RED: Color = [0.55, 0.02, 0.02, 1.0];
const MARBLE: Color = [0.72, 0.7, 0.66, 1.0];
const BONE: Color = [0.75, 0.7, 0.56, 1.0];

/// Wheels under the four corners of something.
fn castors(it: &mut Solid, (x, z): (f32, f32)) {
    for (sx, sz) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
        let middle = at(sx * x, 0.035, sz * z);
        it.bar(
            middle - Vec3::X * 0.012,
            middle + Vec3::X * 0.012,
            0.035,
            10,
            RUBBER,
        );
        it.bar(middle, middle + Vec3::Y * 0.05, 0.01, 5, STEEL);
    }
}

pub(crate) fn filing_cabinet(it: &mut Solid, color: Color) {
    it.bevelled(at(0.0, 0.66, 0.01), at(0.47, 1.32, 0.6), 0.006, color);
    for drawer in 0..4_u8 {
        let y = 0.18 + 0.32 * f32::from(drawer);
        it.bevelled(
            at(0.0, y, -0.3),
            at(0.43, 0.3, 0.02),
            0.005,
            shade(color, 1.12),
        );
        it.bevelled(
            at(0.0, y + 0.03, -0.317),
            at(0.14, 0.022, 0.02),
            0.005,
            STEEL,
        );
        it.block(at(0.0, y + 0.085, -0.311), at(0.09, 0.035, 0.003), WHITE);
    }
    it.bar(
        at(0.18, 1.27, -0.305),
        at(0.18, 1.27, -0.316),
        0.01,
        8,
        STEEL,
    );
}

pub(crate) fn water_cooler(it: &mut Solid, color: Color) {
    let water = [0.24, 0.5, 0.66, 1.0];
    it.bevelled(at(0.0, 0.48, 0.0), at(0.32, 0.96, 0.32), 0.014, WHITE);
    it.block(at(0.0, 0.74, -0.155), at(0.24, 0.24, 0.014), RUBBER);
    for (x, tone) in [(-0.055, [0.05, 0.2, 0.6, 1.0]), (0.055, RED)] {
        it.bevelled(at(x, 0.81, -0.175), at(0.035, 0.05, 0.04), 0.006, tone);
        it.bar(at(x, 0.79, -0.18), at(x, 0.755, -0.18), 0.008, 6, STEEL);
    }
    it.bevelled(at(0.0, 0.63, -0.175), at(0.2, 0.014, 0.05), 0.004, STEEL);
    it.block(at(0.0, 0.3, -0.1605), at(0.26, 0.5, 0.004), color);
    lathe(
        it,
        &[
            (0.95, 0.06),
            (0.99, 0.07),
            (1.03, 0.135),
            (1.12, 0.137),
            (1.13, 0.13),
            (1.14, 0.137),
            (1.24, 0.137),
            (1.25, 0.13),
            (1.26, 0.137),
            (1.33, 0.137),
            (1.36, 0.1),
        ],
        18,
        water,
    );
    it.bar(
        at(0.19, 0.6, 0.0),
        at(0.19, 0.86, 0.0),
        0.034,
        10,
        shade(WHITE, 0.85),
    );
}

pub(crate) fn photocopier(it: &mut Solid, color: Color) {
    castors(it, (0.24, 0.24));
    it.bevelled(at(0.0, 0.45, 0.0), at(0.62, 0.74, 0.6), 0.012, color);
    for tray in 0..3_u8 {
        let y = 0.19 + 0.16 * f32::from(tray);
        it.bevelled(
            at(0.0, y, -0.302),
            at(0.56, 0.14, 0.014),
            0.004,
            shade(color, 1.1),
        );
        it.block(at(0.0, y + 0.02, -0.3105), at(0.14, 0.022, 0.004), IRON);
    }
    it.block(at(-0.05, 0.7, -0.301), at(0.44, 0.09, 0.006), IRON);
    it.block(at(-0.05, 0.68, -0.29), at(0.21, 0.012, 0.12), WHITE);
    it.bevelled(at(0.0, 0.9, 0.0), at(0.66, 0.16, 0.6), 0.014, color);
    it.bevelled(
        at(-0.03, 1.02, 0.02),
        at(0.56, 0.09, 0.5),
        0.02,
        shade(color, 0.6),
    );
    it.placed(
        at(0.2, 0.995, -0.33),
        Quat::from_axis_angle(Vec3::X, -0.6),
        |it| {
            it.bevelled(Vec3::ZERO, at(0.22, 0.13, 0.02), 0.004, IRON);
            it.block(at(0.0, 0.0, -0.011), at(0.18, 0.09, 0.002), SCREEN);
        },
    );
}

/// A white board on wheels with a plan drawn on it.
pub(crate) fn whiteboard(it: &mut Solid, color: Color) {
    for x in [-0.82, 0.82] {
        it.bar(at(x, 0.07, 0.0), at(x, 1.9, 0.0), 0.02, 7, STEEL);
        it.bar(at(x, 0.07, -0.24), at(x, 0.07, 0.24), 0.018, 7, STEEL);
        for z in [-0.23, 0.23] {
            it.bar(
                at(x - 0.012, 0.03, z),
                at(x + 0.012, 0.03, z),
                0.03,
                9,
                RUBBER,
            );
        }
    }
    it.bevelled(at(0.0, 1.35, 0.0), at(1.62, 1.06, 0.035), 0.006, STEEL);
    it.block(at(0.0, 1.35, -0.0185), at(1.56, 1.0, 0.003), WHITE);
    it.bevelled(at(0.0, 0.83, -0.05), at(1.2, 0.015, 0.08), 0.004, STEEL);
    let ink = shade(color, 0.8);
    for (x, y, wide) in [
        (-0.45, 1.68, 0.36),
        (0.0, 1.35, 0.3),
        (0.48, 1.6, 0.3),
        (0.45, 1.12, 0.36),
    ] {
        for (dx, dy, w, h) in [
            (0.0, 0.08, wide, 0.008),
            (0.0, -0.08, wide, 0.008),
            (wide * 0.5, 0.0, 0.008, 0.168),
            (-wide * 0.5, 0.0, 0.008, 0.168),
        ] {
            it.block(at(x + dx, y + dy, -0.0205), at(w, h, 0.002), ink);
        }
        it.block(
            at(x, y + 0.015, -0.0205),
            at(wide * 0.6, 0.012, 0.002),
            RUBBER,
        );
        it.block(
            at(x, y - 0.025, -0.0205),
            at(wide * 0.45, 0.012, 0.002),
            RUBBER,
        );
    }
    for (from, to) in [
        ((-0.27, 1.62), (-0.12, 1.44)),
        ((0.15, 1.42), (0.33, 1.56)),
        ((0.15, 1.3), (0.27, 1.18)),
    ] {
        it.bar(
            at(from.0, from.1, -0.021),
            at(to.0, to.1, -0.021),
            0.005,
            4,
            RED,
        );
    }
    for (x, tone) in [(-0.3, RED), (-0.12, ink), (0.06, RUBBER)] {
        it.bar(
            at(x, 0.846, -0.055),
            at(x + 0.12, 0.846, -0.055),
            0.009,
            7,
            tone,
        );
    }
}

/// A long table with six chairs.
pub(crate) fn meeting_table(it: &mut Solid, color: Color) {
    it.bevelled(at(0.0, 0.735, 0.0), at(2.3, 0.04, 0.95), 0.014, color);
    for x in [-0.75, 0.75] {
        it.bevelled(at(x, 0.37, 0.0), at(0.09, 0.7, 0.5), 0.01, IRON);
        it.bevelled(at(x, 0.02, 0.0), at(0.12, 0.04, 0.74), 0.01, IRON);
    }
    it.bevelled(at(0.0, 0.765, 0.0), at(0.3, 0.025, 0.12), 0.008, RUBBER);
    for (x, z, turn) in [(-0.7, -0.24, 0.1), (0.05, 0.26, 3.0), (0.72, -0.22, -0.15)] {
        it.placed(
            at(x, 0.757, z),
            Quat::from_axis_angle(Vec3::Y, turn),
            |it| {
                it.block(at(0.0, 0.003, 0.0), at(0.21, 0.006, 0.3), WHITE);
                it.bar(
                    at(0.15, 0.005, -0.06),
                    at(0.15, 0.005, 0.08),
                    0.005,
                    5,
                    RUBBER,
                );
            },
        );
    }
    for (x, side) in [
        (-0.75, -1.0_f32),
        (0.0, -1.0),
        (0.75, -1.0),
        (-0.75, 1.0),
        (0.0, 1.0),
        (0.75, 1.0),
    ] {
        // Each looks at the table.
        let turn = if side < 0.0 { TAU * 0.5 } else { 0.0 };
        it.placed(
            at(x, 0.0, side * 0.72),
            Quat::from_axis_angle(Vec3::Y, turn),
            |it| {
                lathe(
                    it,
                    &[(0.0, 0.22), (0.02, 0.21), (0.04, 0.03), (0.42, 0.025)],
                    12,
                    STEEL,
                );
                it.bevelled(at(0.0, 0.45, 0.0), at(0.45, 0.07, 0.44), 0.025, IRON);
                it.bevelled(at(0.0, 0.72, 0.2), at(0.43, 0.42, 0.05), 0.02, IRON);
                it.block(at(0.0, 0.5, 0.215), at(0.06, 0.12, 0.02), STEEL);
            },
        );
    }
}

/// A machine that gives out cash.
pub(crate) fn cash_machine(it: &mut Solid, color: Color) {
    it.bevelled(at(0.0, 0.7, 0.05), at(0.6, 1.4, 0.5), 0.014, IRON);
    it.bevelled(at(0.0, 1.53, 0.03), at(0.62, 0.3, 0.54), 0.014, color);
    it.block(at(0.0, 1.55, -0.242), at(0.34, 0.09, 0.006), WHITE);
    it.bevelled(at(0.0, 0.93, -0.22), at(0.6, 0.06, 0.24), 0.01, STEEL);
    it.placed(
        at(0.0, 1.2, -0.2),
        Quat::from_axis_angle(Vec3::X, 0.15),
        |it| {
            it.bevelled(Vec3::ZERO, at(0.4, 0.3, 0.02), 0.006, RUBBER);
            it.block(at(0.0, 0.0, -0.011), at(0.34, 0.25, 0.002), SCREEN);
            it.block(at(0.0, 0.06, -0.0125), at(0.22, 0.03, 0.001), WHITE);
            for side in [-0.185, 0.185] {
                for button in 0..4_u8 {
                    it.block(
                        at(side, -0.09 + 0.06 * f32::from(button), -0.012),
                        at(0.02, 0.022, 0.006),
                        STEEL,
                    );
                }
            }
        },
    );
    for key in 0..12_u8 {
        let (column, row) = (f32::from(key % 3) - 1.0, f32::from(key / 3));
        it.block(
            at(-0.12 + column * 0.034, 0.964, -0.29 + row * 0.032),
            at(0.026, 0.01, 0.024),
            WHITE,
        );
    }
    it.block(
        at(0.17, 0.963, -0.24),
        at(0.12, 0.008, 0.03),
        [0.1, 0.6, 0.25, 1.0],
    );
    it.block(at(0.0, 0.77, -0.202), at(0.32, 0.05, 0.008), STEEL);
    it.block(at(0.0, 0.77, -0.207), at(0.28, 0.018, 0.004), RUBBER);
    it.block(
        at(0.0, 0.35, -0.202),
        at(0.5, 0.5, 0.006),
        shade(color, 0.6),
    );
}

/// Posts of brass with a rope between them to keep a queue in line.
pub(crate) fn queue_rope(it: &mut Solid, color: Color) {
    for x in [-0.7, 0.7] {
        it.turned(
            (at(x, 0.0, 0.0), Vec3::Y),
            &[
                (0.0, 0.16),
                (0.02, 0.15),
                (0.04, 0.03),
                (0.92, 0.024),
                (0.93, 0.036),
                (0.96, 0.036),
                (1.0, 0.012),
            ],
            14,
            BRASS,
        );
    }
    let rope: Vec<Vec3> = (0..11_u8)
        .map(|step| {
            let share = f32::from(step) / 5.0 - 1.0;
            at(share * 0.67, 0.68 + 0.2 * share * share, 0.0)
        })
        .collect();
    it.pipe(&rope, 0.021, 8, color);
}

pub(crate) fn drip_stand(it: &mut Solid, color: Color) {
    for leg in 0..5_u8 {
        let (sin, cos) = (TAU * f32::from(leg) / 5.0).sin_cos();
        it.bar(
            at(0.0, 0.1, 0.0),
            at(sin * 0.26, 0.065, cos * 0.26),
            0.013,
            6,
            STEEL,
        );
        it.ball(
            at(sin * 0.26, 0.032, cos * 0.26),
            Vec3::ONE * 0.064,
            7,
            &|_| RUBBER,
        );
    }
    it.bar(at(0.0, 0.08, 0.0), at(0.0, 1.95, 0.0), 0.012, 8, STEEL);
    it.pipe(
        &[
            at(-0.13, 1.9, 0.0),
            at(-0.11, 1.95, 0.0),
            at(0.11, 1.95, 0.0),
            at(0.13, 1.9, 0.0),
        ],
        0.007,
        5,
        STEEL,
    );
    it.bevelled(
        at(0.12, 1.77, 0.0),
        at(0.13, 0.22, 0.05),
        0.02,
        [0.55, 0.72, 0.76, 1.0],
    );
    it.block(at(0.12, 1.79, -0.026), at(0.09, 0.09, 0.002), WHITE);
    it.bevelled(at(0.0, 1.15, -0.05), at(0.16, 0.24, 0.1), 0.012, color);
    it.block(at(0.0, 1.2, -0.101), at(0.11, 0.06, 0.003), SCREEN);
    it.pipe(
        &[
            at(0.12, 1.66, 0.0),
            at(0.13, 1.45, -0.02),
            at(0.07, 1.3, -0.05),
            at(0.0, 1.27, -0.05),
        ],
        0.004,
        5,
        WHITE,
    );
    it.pipe(
        &[
            at(0.0, 1.03, -0.05),
            at(0.05, 0.92, -0.06),
            at(0.13, 0.88, -0.06),
            at(0.18, 0.78, -0.05),
        ],
        0.004,
        5,
        WHITE,
    );
}

pub(crate) fn wheelchair(it: &mut Solid, color: Color) {
    for x in [-1.0_f32, 1.0] {
        let hub = at(x * 0.28, 0.3, 0.12);
        it.hoop(&round(hub, Vec3::X, (0.285, 0.285), 24), 0.016, 6, RUBBER);
        it.hoop(
            &round(hub + Vec3::X * x * 0.03, Vec3::X, (0.25, 0.25), 20),
            0.007,
            5,
            STEEL,
        );
        it.bar(hub - Vec3::X * 0.025, hub + Vec3::X * 0.025, 0.03, 8, STEEL);
        for spoke in 0..8_u8 {
            let (sin, cos) = (TAU * f32::from(spoke) / 8.0).sin_cos();
            it.bar(hub, hub + at(0.0, sin * 0.28, cos * 0.28), 0.003, 3, STEEL);
        }
        it.bar(
            at(x * 0.24, 0.07, -0.34),
            at(x * 0.27, 0.07, -0.34),
            0.07,
            12,
            RUBBER,
        );
        it.pipe(
            &[
                at(x * 0.235, 0.95, 0.42),
                at(x * 0.235, 0.92, 0.3),
                at(x * 0.235, 0.3, 0.22),
                at(x * 0.235, 0.3, -0.3),
                at(x * 0.235, 0.12, -0.34),
            ],
            0.012,
            7,
            STEEL,
        );
        it.pipe(
            &[
                at(x * 0.235, 0.5, 0.24),
                at(x * 0.235, 0.5, -0.24),
                at(x * 0.2, 0.42, -0.34),
                at(x * 0.13, 0.14, -0.52),
            ],
            0.012,
            7,
            STEEL,
        );
        it.pipe(
            &[
                at(x * 0.235, 0.71, 0.25),
                at(x * 0.235, 0.71, -0.12),
                at(x * 0.235, 0.5, -0.15),
            ],
            0.011,
            6,
            STEEL,
        );
        it.bevelled(
            at(x * 0.235, 0.725, 0.05),
            at(0.045, 0.025, 0.28),
            0.008,
            RUBBER,
        );
        it.bevelled(
            at(x * 0.12, 0.13, -0.56),
            at(0.17, 0.018, 0.17),
            0.005,
            RUBBER,
        );
        it.bar(
            at(x * 0.235, 0.95, 0.38),
            at(x * 0.235, 0.95, 0.47),
            0.018,
            8,
            RUBBER,
        );
    }
    it.bevelled(at(0.0, 0.5, -0.02), at(0.45, 0.05, 0.44), 0.015, color);
    it.bevelled(at(0.0, 0.7, 0.265), at(0.45, 0.36, 0.035), 0.012, color);
}

/// A trolley with three shelves of what a nurse needs.
pub(crate) fn medical_trolley(it: &mut Solid, color: Color) {
    castors(it, (0.3, 0.18));
    for (x, z) in [(-0.32, -0.2), (0.32, -0.2), (-0.32, 0.2), (0.32, 0.2)] {
        it.bar(at(x, 0.07, z), at(x, 0.92, z), 0.012, 7, STEEL);
    }
    for y in [0.16, 0.5, 0.86] {
        it.bevelled(at(0.0, y, 0.0), at(0.66, 0.02, 0.42), 0.005, STEEL);
        it.bar(
            at(-0.32, y + 0.05, 0.2),
            at(0.32, y + 0.05, 0.2),
            0.006,
            5,
            STEEL,
        );
    }
    it.pipe(
        &[
            at(0.32, 0.88, -0.2),
            at(0.4, 0.94, -0.18),
            at(0.4, 0.94, 0.18),
            at(0.32, 0.88, 0.2),
        ],
        0.011,
        7,
        STEEL,
    );
    it.bevelled(at(-0.18, 0.92, 0.04), at(0.2, 0.1, 0.24), 0.01, color);
    it.block(at(-0.18, 0.92, -0.081), at(0.05, 0.016, 0.003), WHITE);
    it.block(at(-0.18, 0.92, -0.081), at(0.016, 0.05, 0.003), WHITE);
    for (x, high, tone) in [
        (0.03, 0.14, [0.5, 0.25, 0.06, 1.0]),
        (0.1, 0.11, WHITE),
        (0.17, 0.13, [0.1, 0.3, 0.5, 1.0]),
    ] {
        it.turned(
            (at(x, 0.87, 0.05), Vec3::Y),
            &[
                (0.0, 0.028),
                (high * 0.75, 0.028),
                (high * 0.8, 0.015),
                (high, 0.016),
            ],
            9,
            tone,
        );
    }
    it.bevelled(
        at(0.1, 0.885, -0.1),
        at(0.26, 0.03, 0.14),
        0.01,
        shade(STEEL, 1.3),
    );
    for (x, wide) in [(-0.16, 0.24), (0.13, 0.28)] {
        it.bevelled(at(x, 0.57, 0.0), at(wide, 0.12, 0.3), 0.01, WHITE);
        it.bevelled(
            at(x, 0.23, 0.0),
            at(wide, 0.12, 0.3),
            0.01,
            shade(color, 1.4),
        );
    }
}

/// A skeleton as doctors and schools have, hanging from its stand.
pub(crate) fn skeleton(it: &mut Solid, color: Color) {
    lathe(it, &[(0.0, 0.22), (0.02, 0.21), (0.03, 0.02)], 12, color);
    it.pipe(
        &[
            at(0.0, 0.02, 0.0),
            at(0.0, 0.2, 0.09),
            at(0.0, 1.78, 0.09),
            at(0.0, 1.8, 0.0),
        ],
        0.01,
        6,
        STEEL,
    );
    it.ball(at(0.0, 1.66, 0.0), at(0.15, 0.19, 0.19), 14, &|_| BONE);
    it.bevelled(at(0.0, 1.565, -0.045), at(0.085, 0.06, 0.09), 0.02, BONE);
    for x in [-1.0_f32, 1.0] {
        it.ball(
            at(x * 0.034, 1.665, -0.082),
            at(0.04, 0.04, 0.03),
            8,
            &|_| RUBBER,
        );
        it.pipe(
            &[
                at(0.0, 1.42, -0.05),
                at(x * 0.1, 1.45, -0.02),
                at(x * 0.17, 1.43, 0.01),
            ],
            0.009,
            5,
            BONE,
        );
        for (a, b, radius) in [
            (at(0.17, 1.41, 0.01), at(0.21, 1.12, 0.02), 0.013),
            (at(0.21, 1.11, 0.02), at(0.225, 0.86, -0.02), 0.009),
            (at(0.225, 0.85, -0.02), at(0.225, 0.7, -0.04), 0.017),
            (at(0.09, 0.9, 0.0), at(0.08, 0.5, -0.01), 0.017),
            (at(0.08, 0.49, -0.01), at(0.08, 0.13, 0.01), 0.013),
            (at(0.08, 0.11, 0.03), at(0.09, 0.095, -0.14), 0.02),
        ] {
            let side = |place: Vec3| at(place.x * x, place.y, place.z);
            it.bar(side(a), side(b), radius, 6, BONE);
            it.ball(side(a), Vec3::ONE * radius * 3.0, 6, &|_| BONE);
        }
        it.ball(at(x * 0.075, 0.96, 0.02), at(0.13, 0.17, 0.09), 8, &|_| {
            BONE
        });
    }
    it.bar(at(0.0, 0.92, 0.03), at(0.0, 1.56, 0.02), 0.014, 7, BONE);
    it.bar(at(0.0, 1.22, -0.075), at(0.0, 1.42, -0.05), 0.012, 5, BONE);
    for rib in 0..7_u8 {
        let y = 1.4 - 0.042 * f32::from(rib);
        let wide = 0.085 + 0.045 * (f32::from(rib) / 6.0 * 2.6).sin();
        it.hoop(
            &round(
                at(0.0, y, -0.02),
                at(0.0, 1.0, 0.25),
                (0.065 + 0.012 * wide / 0.13, wide),
                12,
            ),
            0.006,
            4,
            BONE,
        );
    }
}

pub(crate) fn hospital_scales(it: &mut Solid, color: Color) {
    it.bevelled(at(0.0, 0.035, -0.05), at(0.34, 0.07, 0.42), 0.012, color);
    it.block(at(0.0, 0.0715, -0.08), at(0.28, 0.004, 0.3), RUBBER);
    it.bar(at(0.0, 0.06, 0.13), at(0.0, 1.35, 0.13), 0.022, 8, color);
    it.bevelled(at(0.0, 1.38, 0.12), at(0.5, 0.05, 0.03), 0.006, STEEL);
    it.bevelled(at(0.0, 1.32, 0.12), at(0.46, 0.025, 0.03), 0.006, STEEL);
    it.bevelled(at(0.08, 1.38, 0.115), at(0.05, 0.075, 0.05), 0.008, RUBBER);
    it.bevelled(at(-0.13, 1.32, 0.115), at(0.04, 0.05, 0.05), 0.008, RUBBER);
    it.bar(at(0.0, 1.3, 0.14), at(0.0, 1.9, 0.14), 0.009, 6, STEEL);
    it.bevelled(at(0.0, 1.89, 0.02), at(0.03, 0.015, 0.26), 0.004, STEEL);
}

/// A stand to read from, with a book open on it.
pub(crate) fn lectern(it: &mut Solid, color: Color) {
    it.bevelled(
        at(0.0, 0.04, 0.0),
        at(0.6, 0.08, 0.5),
        0.012,
        shade(color, 0.7),
    );
    it.bevelled(at(0.0, 0.56, 0.0), at(0.44, 0.98, 0.34), 0.012, color);
    it.bevelled(
        at(0.0, 0.6, -0.174),
        at(0.34, 0.76, 0.012),
        0.004,
        shade(color, 1.2),
    );
    it.block(at(0.0, 0.66, -0.183), at(0.035, 0.36, 0.008), BRASS);
    it.block(at(0.0, 0.74, -0.183), at(0.17, 0.035, 0.008), BRASS);
    it.placed(
        at(0.0, 1.13, 0.0),
        Quat::from_axis_angle(Vec3::X, 0.42),
        |it| {
            it.bevelled(Vec3::ZERO, at(0.62, 0.035, 0.48), 0.01, shade(color, 0.8));
            it.bevelled(
                at(0.0, 0.03, 0.225),
                at(0.62, 0.05, 0.02),
                0.006,
                shade(color, 0.8),
            );
            for x in [-0.115, 0.115] {
                it.placed(
                    at(x, 0.034, 0.02),
                    Quat::from_axis_angle(Vec3::Z, -x * 0.8),
                    |it| {
                        it.bevelled(Vec3::ZERO, at(0.23, 0.026, 0.32), 0.005, WHITE);
                        for line in 0..7_u8 {
                            it.block(
                                at(0.0, 0.0135, -0.11 + 0.035 * f32::from(line)),
                                at(0.17, 0.001, 0.008),
                                IRON,
                            );
                        }
                    },
                );
            }
            it.block(at(0.0, 0.036, 0.09), at(0.012, 0.03, 0.34), RED);
        },
    );
}

/// Rows of small candles that people light.
pub(crate) fn candle_rack(it: &mut Solid, color: Color) {
    for x in [-0.42, 0.42] {
        it.bar(at(x, 0.0, -0.12), at(x, 0.72, -0.12), 0.013, 6, IRON);
        it.bar(at(x, 0.0, 0.16), at(x, 0.98, 0.16), 0.013, 6, IRON);
    }
    for row in 0..3_u8 {
        let (y, z) = (0.72 + 0.12 * f32::from(row), -0.1 + 0.12 * f32::from(row));
        it.bevelled(at(0.0, y, z), at(0.9, 0.02, 0.11), 0.004, IRON);
        for cup in 0..8_u8 {
            let x = -0.37 + 0.106 * f32::from(cup);
            let foot = (at(x, y + 0.01, z), Vec3::Y);
            it.turned(foot, &[(0.0, 0.026), (0.055, 0.032)], 9, color);
            if (cup * 5 + row * 3) % 7 < 5 {
                it.ball(at(x, y + 0.08, z), at(0.014, 0.04, 0.014), 5, &|_| FLAME);
            }
        }
    }
    it.bevelled(at(0.0, 0.42, 0.06), at(0.2, 0.18, 0.14), 0.008, BRASS);
    it.block(at(0.0, 0.512, 0.06), at(0.09, 0.004, 0.012), RUBBER);
}

/// A basin of stone on a foot of eight sides, with water in it.
pub(crate) fn font(it: &mut Solid, color: Color) {
    lathe(
        it,
        &[
            (0.0, 0.36),
            (0.1, 0.34),
            (0.12, 0.24),
            (0.18, 0.17),
            (0.62, 0.15),
            (0.7, 0.24),
            (0.8, 0.4),
            (0.98, 0.42),
            (1.0, 0.4),
            (1.0, 0.32),
            (0.92, 0.3),
        ],
        8,
        color,
    );
    it.turned(
        (at(0.0, 0.9, 0.0), Vec3::Y),
        &[(0.0, 0.31), (0.06, 0.31)],
        16,
        [0.2, 0.42, 0.5, 1.0],
    );
}

/// A head of marble on a pillar.
pub(crate) fn bust(it: &mut Solid, color: Color) {
    it.bevelled(at(0.0, 0.05, 0.0), at(0.44, 0.1, 0.44), 0.01, color);
    lathe(
        it,
        &[(0.1, 0.19), (0.14, 0.16), (0.9, 0.145), (0.94, 0.18)],
        18,
        color,
    );
    it.bevelled(at(0.0, 0.97, 0.0), at(0.42, 0.07, 0.42), 0.01, color);
    it.turned(
        (at(0.0, 1.0, 0.0), Vec3::Y),
        &[(0.0, 0.1), (0.03, 0.07), (0.08, 0.06)],
        14,
        MARBLE,
    );
    it.ball(at(0.0, 1.17, 0.01), at(0.42, 0.24, 0.22), 14, &|_| MARBLE);
    it.turned(
        (at(0.0, 1.22, 0.0), at(0.0, 1.0, -0.1)),
        &[(0.0, 0.085), (0.16, 0.06)],
        12,
        MARBLE,
    );
    it.ball(at(0.0, 1.46, -0.015), at(0.18, 0.25, 0.21), 16, &|_| MARBLE);
    it.ball(at(0.0, 1.38, -0.075), at(0.1, 0.09, 0.08), 9, &|_| MARBLE);
    it.turned(
        (at(0.0, 1.51, -0.105), at(0.0, -1.0, -0.4)),
        &[(0.0, 0.009), (0.06, 0.021), (0.065, 0.01)],
        6,
        MARBLE,
    );
    for curl in 0..16_u8 {
        let (sin, cos) = (TAU * f32::from(curl) * 0.382).sin_cos();
        let up = 0.4 + 0.6 * f32::from(curl) / 15.0;
        let out = (1.0 - up * up).max(0.0).sqrt();
        it.ball(
            at(sin * out * 0.093, 1.46 + up * 0.12, 0.012 + cos * out * 0.1),
            Vec3::ONE * 0.066,
            6,
            &|_| shade(MARBLE, 0.94),
        );
    }
    for x in [-1.0_f32, 1.0] {
        it.ball(
            at(x * 0.036, 1.485, -0.103),
            at(0.034, 0.018, 0.014),
            6,
            &|_| shade(MARBLE, 0.75),
        );
        it.ball(at(x * 0.09, 1.46, 0.0), at(0.02, 0.055, 0.035), 6, &|_| {
            MARBLE
        });
    }
}

/// Rings of bent metal that hold each other, on a plinth.
pub(crate) fn sculpture(it: &mut Solid, color: Color) {
    it.bevelled(at(0.0, 0.3, 0.0), at(0.7, 0.6, 0.7), 0.01, WHITE);
    it.block(at(0.0, 0.42, -0.351), at(0.14, 0.09, 0.003), IRON);
    let knot: Vec<Vec3> = (0..64_u8)
        .map(|step| {
            let turn = TAU * f32::from(step) / 64.0;
            let ((sin_2, cos_2), (sin_3, cos_3)) = ((turn * 2.0).sin_cos(), (turn * 3.0).sin_cos());
            let out = 0.26 + 0.12 * cos_3;
            at(out * cos_2, 1.07 + out * sin_2 * 1.05, 0.14 * sin_3)
        })
        .collect();
    it.hoop(&knot, 0.052, 10, color);
    it.bar(at(0.0, 0.59, 0.0), at(0.0, 0.72, 0.0), 0.03, 8, STEEL);
}

/// A case of glass on a foot with something old in it.
pub(crate) fn display_case(it: &mut Solid, color: Color) {
    it.bevelled(at(0.0, 0.42, 0.0), at(0.7, 0.84, 0.6), 0.01, color);
    it.block(
        at(0.0, 0.843, 0.0),
        at(0.64, 0.01, 0.54),
        [0.45, 0.4, 0.32, 1.0],
    );
    for (x, z) in [
        (-0.335, -0.285),
        (0.335, -0.285),
        (-0.335, 0.285),
        (0.335, 0.285),
    ] {
        it.block(at(x, 1.17, z), at(0.02, 0.66, 0.02), IRON);
    }
    for y in [0.85, 1.5] {
        for z in [-0.285, 0.285] {
            it.block(at(0.0, y, z), at(0.69, 0.02, 0.02), IRON);
        }
        for x in [-0.335, 0.335] {
            it.block(at(x, y, 0.0), at(0.02, 0.02, 0.59), IRON);
        }
    }
    let clay = [0.42, 0.16, 0.06, 1.0];
    it.turned(
        (at(0.0, 0.85, 0.02), Vec3::Y),
        &[
            (0.0, 0.06),
            (0.02, 0.05),
            (0.1, 0.11),
            (0.22, 0.14),
            (0.32, 0.1),
            (0.38, 0.05),
            (0.42, 0.075),
        ],
        18,
        clay,
    );
    it.turned(
        (at(0.0, 0.85, 0.02), Vec3::Y),
        &[(0.19, 0.137), (0.25, 0.136)],
        18,
        RUBBER,
    );
    for x in [-1.0_f32, 1.0] {
        it.pipe(
            &[
                at(x * 0.06, 1.24, 0.02),
                at(x * 0.15, 1.22, 0.02),
                at(x * 0.12, 1.1, 0.02),
            ],
            0.011,
            6,
            clay,
        );
    }
    it.block(at(0.0, 0.87, -0.22), at(0.16, 0.04, 0.03), WHITE);
}

pub(crate) fn exercise_bike(it: &mut Solid, color: Color) {
    for z in [-0.42, 0.45] {
        it.bar(at(-0.24, 0.035, z), at(0.24, 0.035, z), 0.032, 8, IRON);
    }
    it.bar(at(0.0, 0.06, -0.42), at(0.0, 0.06, 0.45), 0.03, 8, IRON);
    it.turned(
        (at(0.0, 0.32, -0.3), Vec3::X),
        &[(-0.03, 0.2), (-0.025, 0.24), (0.025, 0.24), (0.03, 0.2)],
        24,
        color,
    );
    it.turned(
        (at(0.0, 0.32, -0.3), Vec3::X),
        &[(-0.034, 0.07), (0.034, 0.07)],
        12,
        STEEL,
    );
    it.pipe(
        &[at(0.0, 0.06, 0.2), at(0.0, 0.42, 0.06), at(0.0, 0.95, -0.3)],
        0.036,
        8,
        IRON,
    );
    it.pipe(&[at(0.0, 0.4, 0.08), at(0.0, 0.92, 0.3)], 0.026, 8, STEEL);
    it.ball(at(0.0, 0.95, 0.31), at(0.18, 0.09, 0.28), 12, &|_| RUBBER);
    it.pipe(
        &[at(0.0, 0.94, -0.29), at(0.0, 1.12, -0.36)],
        0.022,
        8,
        STEEL,
    );
    it.pipe(
        &[
            at(-0.2, 1.16, -0.12),
            at(-0.22, 1.14, -0.32),
            at(0.0, 1.1, -0.36),
            at(0.22, 1.14, -0.32),
            at(0.2, 1.16, -0.12),
        ],
        0.016,
        7,
        RUBBER,
    );
    it.placed(
        at(0.0, 1.22, -0.37),
        Quat::from_axis_angle(Vec3::X, -0.4),
        |it| {
            it.bevelled(Vec3::ZERO, at(0.22, 0.15, 0.03), 0.01, IRON);
            it.block(at(0.0, 0.0, 0.016), at(0.18, 0.11, 0.002), SCREEN);
        },
    );
    it.bar(at(-0.08, 0.33, 0.02), at(0.08, 0.33, 0.02), 0.05, 12, STEEL);
    for (x, sign) in [(-0.1, 1.0_f32), (0.1, -1.0)] {
        it.bar(
            at(x, 0.33, 0.02),
            at(x, 0.33 + sign * 0.11, 0.02 - sign * 0.09),
            0.012,
            6,
            STEEL,
        );
        it.bevelled(
            at(x * 1.55, 0.33 + sign * 0.11, 0.02 - sign * 0.09),
            at(0.1, 0.025, 0.08),
            0.006,
            RUBBER,
        );
    }
}

pub(crate) fn weight_bench(it: &mut Solid, color: Color) {
    it.bevelled(at(0.0, 0.43, -0.12), at(0.3, 0.08, 1.15), 0.025, color);
    it.bar(at(0.0, 0.2, -0.6), at(0.0, 0.2, 0.42), 0.03, 8, IRON);
    for z in [-0.6, 0.42] {
        it.bar(at(0.0, 0.03, z), at(0.0, 0.4, z), 0.03, 8, IRON);
        it.bar(at(-0.28, 0.03, z), at(0.28, 0.03, z), 0.028, 8, IRON);
    }
    for x in [-0.5, 0.5] {
        it.bar(at(x, 0.0, 0.42), at(x, 1.1, 0.42), 0.03, 8, IRON);
        it.bar(at(x, 0.03, 0.2), at(x, 0.03, 0.64), 0.028, 8, IRON);
        it.pipe(
            &[at(x, 0.98, 0.42), at(x, 0.98, 0.33), at(x, 1.04, 0.32)],
            0.014,
            6,
            STEEL,
        );
    }
    it.bar(at(-0.5, 0.24, 0.42), at(0.5, 0.24, 0.42), 0.026, 8, IRON);
    it.bar(at(-0.95, 1.02, 0.36), at(0.95, 1.02, 0.36), 0.014, 8, STEEL);
    for side in [-1.0_f32, 1.0] {
        for (x, radius, tone) in [
            (0.64, 0.225, RUBBER),
            (0.69, 0.225, color),
            (0.735, 0.15, RUBBER),
        ] {
            it.turned(
                (at(side * x, 1.02, 0.36), Vec3::X),
                &[
                    (-0.021, radius * 0.94),
                    (-0.015, radius),
                    (0.015, radius),
                    (0.021, radius * 0.94),
                ],
                20,
                tone,
            );
        }
        it.bar(
            at(side * 0.76, 1.02, 0.36),
            at(side * 0.78, 1.02, 0.36),
            0.03,
            8,
            STEEL,
        );
    }
}

/// A bag to box with that hangs from its own frame.
pub(crate) fn punching_bag(it: &mut Solid, color: Color) {
    it.pipe(
        &[
            at(0.0, 0.03, 0.5),
            at(0.0, 1.95, 0.5),
            at(0.0, 2.1, 0.38),
            at(0.0, 2.1, -0.02),
        ],
        0.035,
        8,
        IRON,
    );
    for x in [-1.0_f32, 1.0] {
        it.bar(at(0.0, 0.03, 0.5), at(x * 0.42, 0.03, -0.34), 0.03, 7, IRON);
        for z in [-0.12, 0.12] {
            it.bar(at(0.0, 2.05, 0.0), at(x * 0.12, 1.75, z), 0.005, 4, STEEL);
        }
    }
    it.bar(at(0.0, 2.1, 0.0), at(0.0, 2.03, 0.0), 0.009, 5, STEEL);
    lathe(
        it,
        &[(0.62, 0.13), (0.65, 0.17), (1.72, 0.17), (1.75, 0.14)],
        18,
        color,
    );
    for (low, high) in [(0.72, 0.76), (1.6, 1.64)] {
        lathe(it, &[(low, 0.173), (high, 0.173)], 18, WHITE);
    }
}

pub(crate) fn rowing_machine(it: &mut Solid, color: Color) {
    it.bevelled(at(0.0, 0.3, 0.25), at(0.06, 0.06, 1.55), 0.01, STEEL);
    it.bar(at(-0.25, 0.03, 0.98), at(0.25, 0.03, 0.98), 0.025, 7, IRON);
    it.bar(at(0.0, 0.03, 0.98), at(0.0, 0.3, 0.96), 0.022, 7, IRON);
    it.bar(at(-0.3, 0.03, -0.85), at(0.3, 0.03, -0.85), 0.025, 7, IRON);
    for x in [-0.1, 0.1] {
        it.bar(at(x, 0.03, -0.85), at(x, 0.36, -0.55), 0.02, 7, IRON);
        it.placed(
            at(x * 1.5, 0.31, -0.42),
            Quat::from_axis_angle(Vec3::X, 0.75),
            |it| {
                it.bevelled(Vec3::ZERO, at(0.12, 0.03, 0.32), 0.008, RUBBER);
                it.block(at(0.0, 0.03, 0.0), at(0.13, 0.03, 0.05), color);
            },
        );
    }
    it.turned(
        (at(0.0, 0.42, -0.78), Vec3::X),
        &[(-0.08, 0.22), (-0.06, 0.26), (0.06, 0.26), (0.08, 0.22)],
        24,
        color,
    );
    it.turned(
        (at(0.0, 0.42, -0.78), Vec3::X),
        &[(-0.085, 0.12), (0.085, 0.12)],
        16,
        IRON,
    );
    it.bevelled(at(0.0, 0.365, 0.35), at(0.12, 0.05, 0.2), 0.01, IRON);
    it.ball(at(0.0, 0.42, 0.35), at(0.34, 0.09, 0.26), 12, &|_| RUBBER);
    it.bar(
        at(-0.25, 0.52, -0.45),
        at(0.25, 0.52, -0.45),
        0.016,
        8,
        RUBBER,
    );
    it.bar(at(0.0, 0.52, -0.45), at(0.0, 0.5, -0.55), 0.006, 5, STEEL);
    it.bar(at(0.0, 0.62, -0.72), at(0.0, 0.88, -0.62), 0.014, 6, STEEL);
    it.placed(
        at(0.0, 0.92, -0.6),
        Quat::from_axis_angle(Vec3::X, -0.35),
        |it| {
            it.bevelled(Vec3::ZERO, at(0.19, 0.14, 0.03), 0.008, IRON);
            it.block(at(0.0, 0.0, 0.016), at(0.15, 0.1, 0.002), SCREEN);
        },
    );
}

/// Three large balls to sit and stretch on, in a rack.
pub(crate) fn gym_balls(it: &mut Solid, color: Color) {
    let tones = [color, shade(color, 0.4), [0.5, 0.5, 0.52, 1.0]];
    for (number, y) in [0.33, 0.93, 1.53].into_iter().enumerate() {
        it.ball(at(0.0, y, 0.0), Vec3::ONE * 0.55, 18, &|way| {
            shade(
                tones[number],
                if (way.y * 9.0).sin().abs() < 0.2 {
                    0.75
                } else {
                    1.0
                },
            )
        });
        it.hoop(
            &round(at(0.0, y - 0.17, 0.0), Vec3::Y, (0.225, 0.225), 18),
            0.012,
            5,
            STEEL,
        );
    }
    for (x, z) in [(-0.24, 0.2), (0.24, 0.2), (0.0, 0.31)] {
        it.bar(at(x, 0.0, z), at(x, 1.7, z), 0.015, 6, STEEL);
        for y in [0.16, 0.76, 1.36] {
            it.bar(at(x, y, z), at(x * 0.68, y, z * 0.7), 0.009, 5, STEEL);
        }
    }
}

/// A trolley for bags as hotels have, with a rail to hang coats on.
pub(crate) fn luggage_trolley(it: &mut Solid, color: Color) {
    castors(it, (0.44, 0.24));
    it.bevelled(at(0.0, 0.12, 0.0), at(1.05, 0.06, 0.6), 0.012, BRASS);
    it.block(at(0.0, 0.153, 0.0), at(0.98, 0.008, 0.53), color);
    for z in [-0.27, 0.27] {
        let bow: Vec<Vec3> = [
            (-0.49, 0.15),
            (-0.49, 1.35),
            (-0.42, 1.6),
            (-0.22, 1.74),
            (0.22, 1.74),
            (0.42, 1.6),
            (0.49, 1.35),
            (0.49, 0.15),
        ]
        .map(|(x, y)| at(x, y, z))
        .to_vec();
        it.pipe(&bow, 0.016, 7, BRASS);
    }
    for x in [-0.2, 0.2] {
        it.bar(at(x, 1.74, -0.27), at(x, 1.74, 0.27), 0.014, 6, BRASS);
    }
    it.bar(at(-0.2, 1.74, 0.0), at(0.2, 1.74, 0.0), 0.014, 6, BRASS);
    for (x, size, tone) in [
        (-0.24, at(0.4, 0.5, 0.24), [0.1, 0.16, 0.26, 1.0]),
        (0.22, at(0.36, 0.36, 0.3), [0.3, 0.13, 0.05, 1.0]),
    ] {
        it.bevelled(at(x, 0.157 + size.y * 0.5, 0.0), size, 0.03, tone);
        it.pipe(
            &[
                at(x - 0.06, 0.157 + size.y, 0.0),
                at(x - 0.05, 0.195 + size.y, 0.0),
                at(x + 0.05, 0.195 + size.y, 0.0),
                at(x + 0.06, 0.157 + size.y, 0.0),
            ],
            0.009,
            6,
            RUBBER,
        );
        for y in [0.32, 0.68] {
            it.block(
                at(x, 0.157 + size.y * y, 0.0),
                at(size.x + 0.006, 0.02, size.z + 0.006),
                shade(tone, 0.5),
            );
        }
    }
}

/// A row of lockers, one of them open.
pub(crate) fn lockers(it: &mut Solid, color: Color) {
    it.bevelled(
        at(0.0, 0.93, 0.02),
        at(1.2, 1.86, 0.44),
        0.006,
        shade(color, 0.7),
    );
    for locker in 0..8_u8 {
        let (x, y) = (
            -0.45 + 0.3 * f32::from(locker % 4),
            0.5 + 0.88 * f32::from(locker / 4),
        );
        if locker == 6 {
            it.block(at(x, y, -0.199), at(0.27, 0.84, 0.004), shade(color, 0.12));
            it.bevelled(at(x - 0.14, y, -0.33), at(0.014, 0.84, 0.27), 0.003, color);
            it.bevelled(
                at(x, y - 0.32, -0.19),
                at(0.22, 0.18, 0.05),
                0.02,
                [0.55, 0.12, 0.1, 1.0],
            );
            continue;
        }
        it.bevelled(at(x, y, -0.205), at(0.28, 0.85, 0.016), 0.004, color);
        for slot in 0..3_u8 {
            it.block(
                at(x, y + 0.27 + 0.035 * f32::from(slot), -0.2135),
                at(0.14, 0.012, 0.003),
                shade(color, 0.25),
            );
        }
        it.bevelled(at(x + 0.1, y, -0.218), at(0.025, 0.07, 0.014), 0.004, STEEL);
        it.block(at(x, y + 0.19, -0.2135), at(0.06, 0.03, 0.003), WHITE);
    }
}

/// A board of cork with notices pinned to it.
pub(crate) fn notice_board(it: &mut Solid, color: Color) {
    it.bevelled(at(0.0, 1.5, 0.0), at(1.5, 0.95, 0.03), 0.006, WOOD);
    it.block(
        at(0.0, 1.5, -0.0155),
        at(1.43, 0.88, 0.003),
        [0.42, 0.24, 0.1, 1.0],
    );
    let notes = [
        (-0.52, 1.7, 0.21, 0.29, WHITE),
        (-0.24, 1.72, 0.21, 0.24, color),
        (0.06, 1.68, 0.25, 0.34, [0.75, 0.7, 0.5, 1.0]),
        (0.4, 1.73, 0.29, 0.21, WHITE),
        (-0.5, 1.3, 0.29, 0.21, [0.7, 0.55, 0.12, 1.0]),
        (-0.13, 1.27, 0.21, 0.27, WHITE),
        (0.2, 1.24, 0.17, 0.17, [0.5, 0.65, 0.75, 1.0]),
        (0.5, 1.33, 0.21, 0.3, shade(color, 1.5)),
    ];
    for (number, (x, y, wide, high, tone)) in notes.into_iter().enumerate() {
        it.placed(
            at(x, y, -0.0185),
            Quat::from_axis_angle(Vec3::Z, 0.05 * (number as f32 * 2.3).sin()),
            |it| {
                it.block(Vec3::ZERO, at(wide, high, 0.002), tone);
                it.block(
                    at(0.0, high * 0.3, -0.0015),
                    at(wide * 0.75, high * 0.13, 0.001),
                    shade(tone, 0.3),
                );
                for line in 0..3_u8 {
                    it.block(
                        at(0.0, high * (0.08 - 0.14 * f32::from(line)), -0.0015),
                        at(wide * 0.7, 0.008, 0.001),
                        shade(tone, 0.5),
                    );
                }
                it.ball(at(0.0, high * 0.46, -0.005), Vec3::ONE * 0.018, 6, &|_| {
                    if number % 2 == 0 {
                        RED
                    } else {
                        [0.05, 0.2, 0.55, 1.0]
                    }
                });
            },
        );
    }
}

pub(crate) fn fire_extinguisher(it: &mut Solid, color: Color) {
    lathe(
        it,
        &[
            (0.0, 0.075),
            (0.01, 0.08),
            (0.38, 0.08),
            (0.44, 0.05),
            (0.46, 0.024),
            (0.5, 0.022),
        ],
        16,
        color,
    );
    lathe(it, &[(0.16, 0.081), (0.31, 0.081)], 16, WHITE);
    it.block(at(0.0, 0.25, -0.0805), at(0.07, 0.05, 0.004), RUBBER);
    it.bevelled(at(0.0, 0.52, 0.0), at(0.04, 0.05, 0.05), 0.008, STEEL);
    it.pipe(
        &[
            at(0.0, 0.53, 0.02),
            at(0.0, 0.55, -0.05),
            at(0.0, 0.54, -0.12),
        ],
        0.008,
        6,
        RUBBER,
    );
    it.pipe(
        &[
            at(0.0, 0.55, 0.02),
            at(0.0, 0.59, -0.04),
            at(0.0, 0.59, -0.12),
        ],
        0.008,
        6,
        color,
    );
    it.pipe(
        &[
            at(0.02, 0.5, 0.0),
            at(0.1, 0.46, 0.0),
            at(0.106, 0.3, 0.0),
            at(0.095, 0.16, 0.0),
        ],
        0.011,
        7,
        RUBBER,
    );
    it.turned(
        (at(0.095, 0.17, 0.0), -Vec3::Y),
        &[(0.0, 0.012), (0.09, 0.022)],
        8,
        RUBBER,
    );
    lying(
        it,
        at(0.0, 0.485, -0.02),
        &[(0.0, 0.018), (0.014, 0.018)],
        10,
        WHITE,
    );
}

/// A map of the world on a wall.
pub(crate) fn world_map(it: &mut Solid, color: Color) {
    it.block(at(0.0, 1.55, 0.0), at(1.9, 1.1, 0.012), WHITE);
    it.block(at(0.0, 1.55, -0.0068), at(1.82, 1.02, 0.002), color);
    for y in [1.0, 2.1] {
        it.bar(at(-0.97, y, 0.0), at(0.97, y, 0.0), 0.016, 7, WOOD);
    }
    let land = |it: &mut Solid, middle: (f32, f32), size: (f32, f32), turn: f32, tone: Color| {
        it.placed(
            at(middle.0, 1.55 + middle.1, -0.0085),
            Quat::from_axis_angle(Vec3::Z, turn),
            |it| {
                it.ball(Vec3::ZERO, at(size.0, size.1, 0.004), 10, &|_| tone);
            },
        );
    };
    // Seen from before it east is to the right of whoever looks, which is the left of the hand.
    let (green, sand, red, yellow) = (
        [0.15, 0.36, 0.12, 1.0],
        [0.6, 0.45, 0.2, 1.0],
        [0.5, 0.18, 0.12, 1.0],
        [0.68, 0.55, 0.14, 1.0],
    );
    for (middle, size, turn, tone) in [
        ((0.55, 0.22), (0.42, 0.3), 0.2, green),
        ((0.5, 0.05), (0.14, 0.2), 0.5, green),
        ((0.4, -0.17), (0.2, 0.36), -0.2, yellow),
        ((0.28, 0.38), (0.18, 0.14), 0.0, WHITE),
        ((0.0, 0.23), (0.24, 0.16), 0.1, red),
        ((-0.02, -0.06), (0.26, 0.4), 0.1, sand),
        ((0.03, 0.05), (0.3, 0.16), 0.0, sand),
        ((-0.4, 0.25), (0.66, 0.3), -0.05, yellow),
        ((-0.36, 0.05), (0.14, 0.2), 0.0, red),
        ((-0.52, 0.03), (0.14, 0.18), 0.6, green),
        ((-0.66, -0.22), (0.26, 0.17), 0.1, sand),
        ((0.0, -0.47), (1.5, 0.05), 0.0, WHITE),
    ] {
        land(it, middle, size, turn, tone);
    }
}

/// A hood to dry hair under, with its chair.
pub(crate) fn hair_dryer(it: &mut Solid, color: Color) {
    lathe(
        it,
        &[(0.0, 0.24), (0.025, 0.23), (0.04, 0.04), (0.36, 0.035)],
        16,
        STEEL,
    );
    it.bevelled(at(0.0, 0.42, 0.0), at(0.52, 0.13, 0.5), 0.04, color);
    it.placed(
        at(0.0, 0.7, 0.24),
        Quat::from_axis_angle(Vec3::X, 0.1),
        |it| {
            it.bevelled(Vec3::ZERO, at(0.5, 0.48, 0.1), 0.04, color);
        },
    );
    for x in [-0.29, 0.29] {
        it.bevelled(at(x, 0.62, 0.0), at(0.07, 0.05, 0.4), 0.02, RUBBER);
        it.bar(at(x, 0.42, 0.05), at(x, 0.6, 0.05), 0.014, 6, STEEL);
    }
    it.pipe(
        &[
            at(0.0, 0.5, 0.33),
            at(0.0, 1.55, 0.36),
            at(0.0, 1.62, 0.25),
            at(0.0, 1.6, 0.12),
        ],
        0.02,
        8,
        STEEL,
    );
    it.turned(
        (at(0.0, 1.22, 0.03), at(0.0, 1.0, 0.15)),
        &[
            (0.0, 0.18),
            (0.02, 0.2),
            (0.2, 0.19),
            (0.32, 0.12),
            (0.36, 0.05),
        ],
        20,
        WHITE,
    );
    it.turned(
        (at(0.0, 1.22, 0.03), at(0.0, 1.0, 0.15)),
        &[(0.05, 0.203), (0.08, 0.203)],
        20,
        color,
    );
}

/// A basin to wash hair in with a chair that leans back to it.
pub(crate) fn wash_basin(it: &mut Solid, color: Color) {
    it.bevelled(
        at(0.0, 0.42, 0.42),
        at(0.5, 0.84, 0.36),
        0.014,
        shade(WHITE, 0.8),
    );
    it.ball(at(0.0, 0.88, 0.36), at(0.56, 0.26, 0.5), 18, &|way| {
        if way.y > 0.55 {
            shade(WHITE, 0.55)
        } else {
            WHITE
        }
    });
    it.pipe(
        &[
            at(0.12, 0.95, 0.56),
            at(0.12, 1.12, 0.54),
            at(0.1, 1.1, 0.42),
        ],
        0.012,
        7,
        STEEL,
    );
    it.bevelled(at(0.0, 0.28, -0.3), at(0.5, 0.3, 0.5), 0.02, IRON);
    it.bevelled(at(0.0, 0.46, -0.3), at(0.54, 0.1, 0.54), 0.035, color);
    it.placed(
        at(0.0, 0.72, 0.04),
        Quat::from_axis_angle(Vec3::X, 0.45),
        |it| {
            it.bevelled(Vec3::ZERO, at(0.52, 0.52, 0.09), 0.035, color);
        },
    );
    for x in [-0.29, 0.29] {
        it.bevelled(at(x, 0.62, -0.25), at(0.07, 0.06, 0.44), 0.02, color);
        it.block(at(x, 0.45, -0.25), at(0.04, 0.3, 0.06), STEEL);
    }
}

/// Towels rolled on a rack of three shelves.
pub(crate) fn towel_rack(it: &mut Solid, color: Color) {
    for x in [-0.42, 0.42] {
        it.bevelled(at(x, 0.65, 0.0), at(0.03, 1.3, 0.34), 0.006, WOOD);
    }
    for shelf in 0..4_u8 {
        it.bevelled(
            at(0.0, 0.08 + 0.4 * f32::from(shelf), 0.0),
            at(0.84, 0.024, 0.33),
            0.005,
            WOOD,
        );
    }
    for towel in 0..15_u8 {
        let (column, row) = (f32::from(towel % 5) - 2.0, towel / 5);
        let tone = if (towel % 5 + row).is_multiple_of(2) {
            color
        } else {
            WHITE
        };
        let y = 0.092 + 0.4 * f32::from(row);
        lying(
            it,
            at(column * 0.155, y + 0.074, 0.14),
            &[(0.0, 0.068), (0.012, 0.074), (0.268, 0.074), (0.28, 0.068)],
            12,
            tone,
        );
        lying(
            it,
            at(column * 0.155, y + 0.074, -0.139),
            &[(0.0, 0.034), (0.003, 0.034)],
            10,
            shade(tone, 0.7),
        );
    }
    it.bevelled(at(-0.2, 1.34, 0.0), at(0.3, 0.07, 0.25), 0.02, color);
}

/// A flag on a pole that stands in a room, its cloth hanging in folds.
pub(crate) fn hall_flag(it: &mut Solid, color: Color) {
    lathe(
        it,
        &[(0.0, 0.16), (0.03, 0.14), (0.06, 0.03), (2.2, 0.014)],
        12,
        WOOD,
    );
    it.turned(
        (at(0.0, 2.2, 0.0), Vec3::Y),
        &[(0.0, 0.012), (0.03, 0.026), (0.1, 0.002)],
        8,
        BRASS,
    );
    for fold in 0..6_u8 {
        let share = f32::from(fold);
        let (x, z) = (0.03 + 0.055 * share, 0.03 * (share * 2.1).sin());
        let tone = [color, WHITE, shade(color, 0.6)][usize::from(fold % 3)];
        let long = 0.95 - 0.05 * share;
        it.turned(
            (
                at(x + 0.01, 2.1 - 0.03 * share - long, z),
                at(-0.015, long, 0.0),
            ),
            &[(0.0, 0.05), (long * 0.6, 0.042), (long, 0.012)],
            8,
            tone,
        );
    }
    it.bar(at(0.0, 2.1, 0.0), at(0.02, 1.2, 0.0), 0.007, 5, BRASS);
}

/// The wide door of a fire station: five sections, the third of glass, with a handle at its foot.
pub(crate) fn station_door(it: &mut Solid, color: Color) {
    const HIGH_M: f32 = 0.72;
    it.block(at(0.0, 1.8, 0.012), at(3.8, 3.6, 0.036), shade(color, 0.7));
    for row in 0..5_u8 {
        let y = HIGH_M * (f32::from(row) + 0.5);
        it.bevelled(at(0.0, y, -0.016), at(3.78, 0.7, 0.02), 0.006, color);
        for column in 0..5_u8 {
            let x = -1.5 + 0.75 * f32::from(column);
            let pane = if row == 2 { SCREEN } else { shade(color, 1.15) };
            it.bevelled(at(x, y, -0.026), at(0.64, 0.48, 0.012), 0.004, pane);
        }
    }
    it.bar(
        at(-0.16, 0.36, -0.03),
        at(0.16, 0.36, -0.03),
        0.01,
        7,
        STEEL,
    );
}

/// Four hooks of a fire crew: a coat over trousers on each, boots under it and a helmet above.
pub(crate) fn turnout_rack(it: &mut Solid, color: Color) {
    const TAN: Color = [0.42, 0.29, 0.13, 1.0];
    const BAND: Color = [0.72, 0.76, 0.1, 1.0];
    it.bevelled(at(0.0, 1.0, 0.235), at(2.0, 2.0, 0.03), 0.006, WHITE);
    it.bevelled(at(0.0, 1.66, 0.0), at(2.0, 0.03, 0.44), 0.006, STEEL);
    it.bevelled(at(0.0, 0.2, 0.0), at(2.0, 0.03, 0.44), 0.006, STEEL);
    for end in [-0.985_f32, 0.985] {
        it.bevelled(at(end, 1.0, 0.0), at(0.03, 2.0, 0.5), 0.004, STEEL);
    }
    for hook in 0..4_u8 {
        let x = -0.72 + 0.48 * f32::from(hook);
        // A coat with its sleeves down, two bright bands round it.
        it.bevelled(at(x, 1.2, 0.08), at(0.3, 0.66, 0.2), 0.05, TAN);
        for side in [-1.0_f32, 1.0] {
            it.bevelled(
                at(x + side * 0.19, 1.2, 0.08),
                at(0.09, 0.6, 0.14),
                0.03,
                shade(TAN, 0.85),
            );
            it.bevelled(
                at(x + side * 0.075, 0.68, 0.08),
                at(0.13, 0.42, 0.17),
                0.03,
                shade(TAN, 0.9),
            );
            it.bevelled(
                at(x + side * 0.075, 0.3, 0.02),
                at(0.1, 0.17, 0.26),
                0.03,
                RUBBER,
            );
        }
        for y in [1.0, 1.34] {
            it.bevelled(at(x, y, 0.08), at(0.31, 0.05, 0.21), 0.01, BAND);
        }
        // The helmet on the shelf, its brim longer behind.
        fire_helmet(it, at(x, 1.68, 0.0), color);
    }
}

/// A fire helmet that stands so.
fn fire_helmet(it: &mut Solid, foot: Vec3, color: Color) {
    it.turned(
        (foot, Vec3::Y),
        &[
            (0.0, 0.17),
            (0.02, 0.17),
            (0.03, 0.125),
            (0.1, 0.115),
            (0.16, 0.07),
            (0.18, 0.004),
        ],
        12,
        color,
    );
    it.bevelled(
        foot + at(0.0, 0.1, -0.115),
        at(0.09, 0.1, 0.012),
        0.004,
        BRASS,
    );
}
