//! What stands in rooms that people walk into from the street: offices, clinics, churches,
//! schools. Each stands on the floor at zero, its back to a wall or to whoever stands behind it.
//! Whoever sits on one looks away from the hand.

use super::{IRON, RUBBER, STEEL, WHITE, WOOD, at};
use crate::solid::{Color, Solid, shade};
use ow_math::{Quat, Vec3};
use std::f32::consts::TAU;

/// A screen that is on, a green board, leaves, earth, and the sheets of a clinic.
const SCREEN: Color = [0.09, 0.26, 0.4, 1.0];
const BOARD: Color = [0.03, 0.09, 0.065, 1.0];
const LEAF: Color = [0.06, 0.2, 0.05, 1.0];
const EARTH: Color = [0.06, 0.035, 0.02, 1.0];
const SHEET: Color = [0.72, 0.78, 0.8, 1.0];
/// Glass that shows the room, about as bright as its walls.
const GLASS: Color = [0.5, 0.56, 0.58, 1.0];

/// Four legs under something, so far to either side and to the front and the back.
fn legs(it: &mut Solid, middle: Vec3, (x, z): (f32, f32), high: f32, thick: f32, color: Color) {
    for (right, back) in [(-x, -z), (x, -z), (-x, z), (x, z)] {
        it.bevelled(
            at(middle.x + right, high * 0.5, middle.z + back),
            at(thick, high, thick),
            0.004,
            color,
        );
    }
}

/// A plain chair whose sitter looks along `turned` from the way away from the hand.
fn chair(it: &mut Solid, foot: Vec3, turned: f32, color: Color) {
    it.placed(foot, Quat::from_axis_angle(Vec3::Y, turned), |it| {
        legs(it, Vec3::ZERO, (0.18, 0.18), 0.43, 0.03, IRON);
        it.bevelled(at(0.0, 0.45, 0.0), at(0.42, 0.04, 0.42), 0.012, color);
        for x in [-0.18, 0.18] {
            it.block(at(x, 0.64, 0.195), at(0.025, 0.36, 0.025), IRON);
        }
        it.bevelled(at(0.0, 0.79, 0.19), at(0.42, 0.2, 0.03), 0.01, color);
    });
}

pub(crate) fn pew(it: &mut Solid, color: Color) {
    let dark = shade(color, 0.7);
    for x in [-0.875, 0.875] {
        it.bevelled(at(x, 0.44, 0.04), at(0.05, 0.88, 0.5), 0.014, dark);
        it.bevelled(at(x, 0.6, -0.14), at(0.07, 0.05, 0.34), 0.014, color);
    }
    it.bevelled(at(0.0, 0.43, -0.02), at(1.7, 0.04, 0.42), 0.012, color);
    it.block(at(0.0, 0.22, 0.12), at(1.7, 0.36, 0.025), dark);
    it.placed(
        at(0.0, 0.69, 0.21),
        Quat::from_axis_angle(Vec3::X, 0.12),
        |it| {
            it.bevelled(Vec3::ZERO, at(1.7, 0.5, 0.03), 0.008, color);
        },
    );
    it.bevelled(at(0.0, 0.93, 0.255), at(1.8, 0.04, 0.09), 0.012, dark);
    // A ledge with books for whoever sits behind.
    it.bevelled(at(0.0, 0.62, 0.3), at(1.6, 0.02, 0.09), 0.004, dark);
    for (x, tint) in [
        (-0.5, [0.2, 0.03, 0.03, 1.0]),
        (0.45, [0.03, 0.06, 0.16, 1.0]),
    ] {
        it.block(at(x, 0.7, 0.3), at(0.13, 0.15, 0.03), tint);
    }
}

pub(crate) fn workplace(it: &mut Solid, color: Color) {
    // The desk is before whoever sits, a chair on wheels under them.
    it.bevelled(at(0.0, 0.73, -0.33), at(1.5, 0.03, 0.7), 0.008, color);
    for x in [-0.7, 0.7] {
        it.block(at(x, 0.36, -0.33), at(0.04, 0.72, 0.6), IRON);
    }
    it.block(at(0.0, 0.5, -0.62), at(1.36, 0.4, 0.02), shade(color, 0.7));
    it.bevelled(at(-0.48, 0.42, -0.3), at(0.38, 0.55, 0.52), 0.008, WHITE);
    for y in [0.26, 0.44, 0.6] {
        it.block(at(-0.48, y, -0.035), at(0.14, 0.012, 0.012), STEEL);
    }
    it.bevelled(at(0.05, 0.75, -0.5), at(0.24, 0.012, 0.16), 0.004, RUBBER);
    it.bar(
        at(0.05, 0.75, -0.52),
        at(0.05, 0.95, -0.52),
        0.016,
        8,
        RUBBER,
    );
    it.bevelled(at(0.05, 1.02, -0.5), at(0.56, 0.34, 0.025), 0.006, RUBBER);
    it.block(at(0.05, 1.02, -0.486), at(0.52, 0.3, 0.004), SCREEN);
    it.bevelled(at(0.05, 0.752, -0.22), at(0.42, 0.014, 0.14), 0.004, RUBBER);
    it.bevelled(at(0.36, 0.755, -0.2), at(0.06, 0.02, 0.1), 0.006, RUBBER);
    it.block(at(-0.5, 0.758, -0.3), at(0.21, 0.025, 0.3), WHITE);
    it.bar(
        at(0.6, 0.745, -0.4),
        at(0.6, 0.84, -0.4),
        0.038,
        12,
        shade(color, 1.3),
    );
    for leg in 0..5_u8 {
        let (sin, cos) = (TAU * f32::from(leg) / 5.0).sin_cos();
        it.bar(
            at(0.0, 0.1, 0.36),
            at(sin * 0.26, 0.05, 0.36 + cos * 0.26),
            0.018,
            6,
            RUBBER,
        );
        it.ball(
            at(sin * 0.26, 0.03, 0.36 + cos * 0.26),
            Vec3::ONE * 0.06,
            6,
            &|_| RUBBER,
        );
    }
    it.bar(at(0.0, 0.09, 0.36), at(0.0, 0.43, 0.36), 0.025, 8, STEEL);
    it.bevelled(at(0.0, 0.46, 0.34), at(0.48, 0.07, 0.46), 0.03, IRON);
    it.bevelled(at(0.0, 0.82, 0.59), at(0.44, 0.5, 0.06), 0.028, IRON);
    it.block(at(0.0, 0.54, 0.6), at(0.06, 0.2, 0.03), RUBBER);
}

pub(crate) fn school_desk(it: &mut Solid, color: Color) {
    legs(it, at(0.0, 0.0, -0.27), (0.29, 0.17), 0.68, 0.03, IRON);
    it.bevelled(at(0.0, 0.7, -0.27), at(0.66, 0.03, 0.46), 0.01, color);
    it.block(at(0.0, 0.62, -0.27), at(0.56, 0.02, 0.36), IRON);
    it.block(at(-0.08, 0.722, -0.24), at(0.21, 0.014, 0.28), WHITE);
    it.bar(
        at(0.12, 0.72, -0.14),
        at(0.17, 0.72, -0.28),
        0.005,
        6,
        [0.6, 0.38, 0.05, 1.0],
    );
    chair(it, at(0.0, 0.0, 0.28), 0.0, color);
}

pub(crate) fn table_for_two(it: &mut Solid, color: Color) {
    it.bar(at(0.0, 0.0, 0.0), at(0.0, 0.03, 0.0), 0.22, 16, IRON);
    it.bar(at(0.0, 0.03, 0.0), at(0.0, 0.72, 0.0), 0.03, 10, IRON);
    it.bevelled(at(0.0, 0.735, 0.0), at(0.72, 0.035, 0.72), 0.012, color);
    it.bar(at(0.0, 0.75, 0.0), at(0.0, 0.83, 0.0), 0.035, 10, WHITE);
    it.ball(at(0.0, 0.87, 0.0), at(0.13, 0.1, 0.13), 8, &|_| {
        [0.55, 0.08, 0.1, 1.0]
    });
    let quarter = TAU * 0.25;
    chair(it, at(-0.66, 0.0, 0.0), -quarter, shade(color, 0.75));
    chair(it, at(0.66, 0.0, 0.0), quarter, shade(color, 0.75));
}

pub(crate) fn hospital_bed(it: &mut Solid, color: Color) {
    legs(it, Vec3::ZERO, (0.4, 0.88), 0.45, 0.04, STEEL);
    it.bevelled(at(0.0, 0.48, 0.0), at(0.92, 0.08, 1.96), 0.01, STEEL);
    it.bevelled(at(0.0, 0.59, 0.0), at(0.88, 0.14, 1.92), 0.04, WHITE);
    it.bevelled(at(0.0, 0.62, -0.3), at(0.92, 0.12, 1.3), 0.04, color);
    it.bevelled(at(0.0, 0.69, 0.4), at(0.9, 0.03, 0.24), 0.012, SHEET);
    it.bevelled(at(0.0, 0.71, 0.74), at(0.62, 0.11, 0.36), 0.05, WHITE);
    for (z, high) in [(1.0, 1.05), (-1.0, 0.85)] {
        it.bevelled(
            at(0.0, high * 0.5 + 0.2, z),
            at(0.96, high - 0.4, 0.04),
            0.012,
            SHEET,
        );
        for x in [-0.48, 0.48] {
            it.bar(at(x, 0.0, z), at(x, high, z), 0.018, 8, STEEL);
        }
    }
}

pub(crate) fn treadmill(it: &mut Solid, color: Color) {
    it.bevelled(at(0.0, 0.09, 0.05), at(0.8, 0.14, 1.6), 0.02, IRON);
    it.block(at(0.0, 0.165, 0.1), at(0.52, 0.012, 1.46), RUBBER);
    for x in [-0.36, 0.36] {
        it.bevelled(at(x, 0.17, 0.05), at(0.08, 0.02, 1.58), 0.006, color);
        it.bar(at(x, 0.14, -0.6), at(x, 1.15, -0.72), 0.03, 8, STEEL);
        it.bar(at(x, 1.0, -0.7), at(x, 1.0, -0.2), 0.022, 8, RUBBER);
    }
    it.placed(
        at(0.0, 1.22, -0.72),
        Quat::from_axis_angle(Vec3::X, -0.35),
        |it| {
            it.bevelled(Vec3::ZERO, at(0.8, 0.32, 0.06), 0.02, IRON);
            it.block(at(0.0, 0.03, 0.032), at(0.46, 0.2, 0.006), SCREEN);
            it.block(at(0.0, -0.11, 0.032), at(0.5, 0.03, 0.006), color);
        },
    );
}

pub(crate) fn weight_rack(it: &mut Solid, color: Color) {
    for x in [-0.86, 0.86] {
        it.bevelled(at(x, 0.03, 0.0), at(0.07, 0.06, 0.6), 0.01, IRON);
        it.bevelled(at(x, 0.55, 0.12), at(0.06, 1.06, 0.1), 0.01, IRON);
    }
    for (row, (y, z, radius)) in [
        (0.3, -0.1, 0.085_f32),
        (0.65, 0.0, 0.07),
        (0.98, 0.1, 0.055),
    ]
    .into_iter()
    .enumerate()
    {
        it.bevelled(at(0.0, y, z), at(1.74, 0.035, 0.24), 0.008, STEEL);
        for number in 0..5_u8 {
            let x = -0.68 + 0.34 * f32::from(number);
            let y = y + 0.018 + radius;
            it.bar(at(x, y, z - 0.09), at(x, y, z + 0.09), 0.014, 6, STEEL);
            let tint = if (usize::from(number) + row).is_multiple_of(2) {
                color
            } else {
                RUBBER
            };
            for side in [-1.0_f32, 1.0] {
                it.bar(
                    at(x, y, z + 0.055 * side),
                    at(x, y, z + 0.125 * side),
                    radius,
                    10,
                    tint,
                );
            }
        }
    }
}

pub(crate) fn armchair(it: &mut Solid, color: Color) {
    legs(it, Vec3::ZERO, (0.34, 0.34), 0.1, 0.05, WOOD);
    it.bevelled(
        at(0.0, 0.2, 0.0),
        at(0.82, 0.22, 0.8),
        0.04,
        shade(color, 0.85),
    );
    it.bevelled(at(0.0, 0.37, -0.06), at(0.54, 0.16, 0.62), 0.05, color);
    it.bevelled(at(0.0, 0.55, 0.32), at(0.84, 0.62, 0.2), 0.07, color);
    for x in [-0.35, 0.35] {
        it.bevelled(at(x, 0.4, -0.04), at(0.15, 0.4, 0.74), 0.05, color);
    }
}

pub(crate) fn waiting_bench(it: &mut Solid, color: Color) {
    for x in [-0.6, 0.6] {
        it.bevelled(at(x, 0.02, 0.0), at(0.06, 0.04, 0.56), 0.008, IRON);
        it.block(at(x, 0.21, 0.0), at(0.05, 0.36, 0.05), IRON);
    }
    it.block(at(0.0, 0.38, 0.0), at(1.7, 0.04, 0.06), IRON);
    for x in [-0.58, 0.0, 0.58] {
        it.bevelled(at(x, 0.43, -0.04), at(0.52, 0.06, 0.46), 0.024, color);
        it.placed(
            at(x, 0.67, 0.22),
            Quat::from_axis_angle(Vec3::X, 0.14),
            |it| {
                it.bevelled(Vec3::ZERO, at(0.52, 0.4, 0.05), 0.02, color);
            },
        );
    }
}

pub(crate) fn potted_plant(it: &mut Solid, color: Color) {
    let pot = [
        (0.0, 0.14),
        (0.02, 0.15),
        (0.36, 0.2),
        (0.4, 0.21),
        (0.4, 0.18),
        (0.36, 0.17),
    ];
    it.turned((Vec3::ZERO, Vec3::Y), &pot, 14, color);
    it.bar(at(0.0, 0.3, 0.0), at(0.0, 0.37, 0.0), 0.168, 14, EARTH);
    // Long leaves in three rounds, each higher and more upright than the last.
    for (round, (count, out, top)) in [(7_u8, 0.3, 1.0), (6, 0.22, 1.3), (4, 0.1, 1.5)]
        .into_iter()
        .enumerate()
    {
        for leaf in 0..count {
            let turn = TAU * (f32::from(leaf) + 0.37 * round as f32) / f32::from(count);
            let (sin, cos) = turn.sin_cos();
            let (foot, tip) = (
                at(sin * 0.03, 0.36, cos * 0.03),
                at(sin * out, top, cos * out),
            );
            let bend = foot.lerp(tip, 0.55) + at(-sin * 0.03, 0.06, -cos * 0.03);
            let tint = shade(LEAF, 0.8 + 0.2 * f32::from(leaf % 3));
            it.turned(
                (foot, bend - foot),
                &[(0.0, 0.008), ((bend - foot).length(), 0.034)],
                4,
                tint,
            );
            it.turned(
                (bend, tip - bend),
                &[(0.0, 0.034), ((tip - bend).length(), 0.002)],
                4,
                tint,
            );
        }
    }
}

pub(crate) fn painting(it: &mut Solid, color: Color) {
    // Its foot is on the floor like that of all others, and it hangs at the height of eyes.
    it.bevelled(
        at(0.0, 1.55, 0.005),
        at(1.3, 0.95, 0.04),
        0.01,
        shade(WOOD, 0.45),
    );
    it.block(at(0.0, 1.55, -0.02), at(1.18, 0.83, 0.012), WHITE);
    it.block(
        at(0.0, 1.55, -0.027),
        at(1.0, 0.65, 0.008),
        shade(color, 1.2),
    );
    // Hills, the sea and a sun, in tones of its own colour.
    it.block(
        at(0.0, 1.32, -0.032),
        at(1.0, 0.19, 0.006),
        shade(color, 0.45),
    );
    for (x, wide, high) in [(-0.38, 0.24, 0.2), (0.0, 0.3, 0.1), (0.3, 0.4, 0.16)] {
        let middle = at(x, 1.41 + high * 0.5, -0.0305);
        it.bevelled(middle, at(wide, high, 0.004), 0.001, shade(color, 0.7));
    }
    it.bar(
        at(0.24, 1.75, -0.0305),
        at(0.24, 1.75, -0.036),
        0.06,
        14,
        [0.8, 0.5, 0.14, 1.0],
    );
    // What says who painted it.
    it.block(at(0.8, 1.3, 0.015), at(0.16, 0.1, 0.015), WHITE);
}

pub(crate) fn blackboard(it: &mut Solid, color: Color) {
    it.bevelled(at(0.0, 1.5, 0.01), at(3.0, 1.3, 0.04), 0.008, color);
    it.block(at(0.0, 1.5, -0.013), at(2.88, 1.18, 0.01), BOARD);
    it.bevelled(at(0.0, 0.86, -0.045), at(2.8, 0.025, 0.09), 0.006, color);
    for (x, long) in [(-0.9, 0.09), (-0.7, 0.07), (0.6, 0.08)] {
        it.block(at(x, 0.88, -0.05), at(long, 0.014, 0.014), WHITE);
    }
    // A few lines and a drawing in chalk.
    let chalk = shade(WHITE, 0.75);
    for (y, wide) in [(1.9, 1.0), (1.76, 0.8), (1.62, 0.92), (1.48, 0.6)] {
        it.block(
            at(-1.25 + wide * 0.5, y, -0.0195),
            at(wide, 0.022, 0.003),
            chalk,
        );
    }
    for (a, b) in [
        ((0.4, 1.2), (1.2, 1.2)),
        ((1.2, 1.2), (0.8, 1.85)),
        ((0.8, 1.85), (0.4, 1.2)),
    ] {
        it.bar(at(a.0, a.1, -0.02), at(b.0, b.1, -0.02), 0.01, 4, chalk);
    }
}

pub(crate) fn altar(it: &mut Solid, color: Color) {
    it.bevelled(
        at(0.0, 0.05, 0.0),
        at(2.0, 0.1, 0.96),
        0.01,
        shade(color, 0.7),
    );
    it.bevelled(at(0.0, 0.5, 0.0), at(1.6, 0.8, 0.66), 0.012, color);
    it.bevelled(
        at(0.0, 0.93, 0.0),
        at(1.8, 0.06, 0.8),
        0.014,
        shade(color, 1.15),
    );
    // A cloth down its front, two candles and a bowl of flowers.
    it.block(at(0.0, 0.968, 0.0), at(0.62, 0.016, 0.82), WHITE);
    it.block(at(0.0, 0.7, -0.408), at(0.62, 0.52, 0.012), WHITE);
    for x in [-0.66, 0.66] {
        it.bar(
            at(x, 0.955, 0.0),
            at(x, 0.99, 0.0),
            0.06,
            12,
            [0.62, 0.42, 0.12, 1.0],
        );
        it.bar(at(x, 0.99, 0.0), at(x, 1.26, 0.0), 0.028, 10, WHITE);
        it.ball(at(x, 1.29, 0.0), at(0.024, 0.06, 0.024), 6, &|_| {
            [1.0, 0.7, 0.2, 1.0]
        });
    }
    for (x, z, tint) in [
        (-0.08, 0.02, [0.7, 0.2, 0.25, 1.0]),
        (0.07, -0.04, [0.8, 0.65, 0.2, 1.0]),
        (0.02, 0.09, [0.75, 0.72, 0.68, 1.0]),
    ] {
        it.ball(at(x, 1.06, z), at(0.17, 0.15, 0.17), 8, &|_| tint);
    }
}

pub(crate) fn barber_chair(it: &mut Solid, color: Color) {
    it.bar(at(0.0, 0.0, 0.05), at(0.0, 0.04, 0.05), 0.29, 18, STEEL);
    it.bar(at(0.0, 0.04, 0.05), at(0.0, 0.38, 0.05), 0.06, 12, STEEL);
    it.bevelled(at(0.0, 0.44, 0.0), at(0.52, 0.13, 0.52), 0.04, color);
    it.placed(
        at(0.0, 0.76, 0.28),
        Quat::from_axis_angle(Vec3::X, 0.1),
        |it| {
            it.bevelled(Vec3::ZERO, at(0.5, 0.54, 0.1), 0.04, color);
            it.bevelled(at(0.0, 0.38, 0.01), at(0.26, 0.16, 0.08), 0.03, color);
        },
    );
    for x in [-0.3, 0.3] {
        it.bevelled(at(x, 0.62, 0.04), at(0.07, 0.05, 0.42), 0.02, RUBBER);
        it.block(at(x, 0.52, 0.1), at(0.03, 0.18, 0.06), STEEL);
    }
    it.bevelled(at(0.0, 0.18, -0.4), at(0.4, 0.03, 0.16), 0.01, STEEL);
    it.bar(at(0.0, 0.3, -0.1), at(0.0, 0.18, -0.36), 0.02, 6, STEEL);
}

pub(crate) fn mirror(it: &mut Solid, color: Color) {
    it.bevelled(at(0.0, 0.42, 0.02), at(1.1, 0.84, 0.32), 0.01, color);
    it.bevelled(
        at(0.0, 0.86, 0.0),
        at(1.16, 0.04, 0.4),
        0.01,
        shade(color, 0.6),
    );
    it.bevelled(
        at(0.0, 1.5, 0.17),
        at(0.92, 1.16, 0.04),
        0.012,
        shade(color, 0.6),
    );
    it.block(at(0.0, 1.5, 0.146), at(0.84, 1.08, 0.01), GLASS);
    for (x, high, tint) in [
        (-0.42, 0.2, [0.12, 0.3, 0.42, 1.0]),
        (-0.33, 0.15, [0.6, 0.2, 0.3, 1.0]),
        (0.4, 0.18, WHITE),
    ] {
        it.bar(at(x, 0.88, 0.02), at(x, 0.88 + high, 0.02), 0.03, 10, tint);
    }
    it.block(at(0.12, 0.89, -0.06), at(0.2, 0.02, 0.05), RUBBER);
}

pub(crate) fn reception(it: &mut Solid, color: Color) {
    let dark = shade(color, 0.6);
    it.bevelled(at(0.0, 0.05, 0.0), at(2.3, 0.1, 0.5), 0.006, IRON);
    it.bevelled(at(0.0, 0.52, -0.2), at(2.36, 0.88, 0.08), 0.01, color);
    for x in [-1.16, 1.16] {
        it.bevelled(at(x, 0.52, 0.03), at(0.05, 0.88, 0.5), 0.008, color);
    }
    for x in [-0.78, 0.0, 0.78] {
        it.bevelled(
            at(x, 0.54, -0.246),
            at(0.72, 0.66, 0.018),
            0.006,
            shade(color, 1.18),
        );
    }
    it.bevelled(at(0.0, 1.0, -0.19), at(2.4, 0.045, 0.24), 0.012, dark);
    it.bevelled(at(0.0, 0.74, 0.08), at(2.28, 0.035, 0.48), 0.008, dark);
    it.bevelled(at(-0.5, 0.93, 0.02), at(0.5, 0.31, 0.025), 0.006, RUBBER);
    it.block(at(-0.5, 0.93, 0.035), at(0.46, 0.27, 0.004), SCREEN);
    it.block(at(-0.5, 0.768, 0.0), at(0.18, 0.02, 0.12), RUBBER);
    it.bevelled(at(0.55, 0.79, 0.08), at(0.2, 0.06, 0.18), 0.012, RUBBER);
    // A bell and leaflets for whoever comes in.
    let bell = [
        (0.0, 0.045),
        (0.012, 0.045),
        (0.03, 0.034),
        (0.042, 0.012),
        (0.05, 0.008),
    ];
    it.turned(
        (at(0.0, 1.02, -0.2), Vec3::Y),
        &bell,
        12,
        [0.6, 0.42, 0.14, 1.0],
    );
    for (x, tint) in [(0.72, [0.1, 0.3, 0.45, 1.0]), (0.86, [0.5, 0.16, 0.1, 1.0])] {
        it.placed(
            at(x, 1.11, -0.19),
            Quat::from_axis_angle(Vec3::X, 0.25),
            |it| {
                it.block(Vec3::ZERO, at(0.11, 0.18, 0.02), tint);
            },
        );
    }
}
