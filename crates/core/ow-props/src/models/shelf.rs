//! What shops sell for the house and what lies about in one: books, pots, things with a plug,
//! gifts and bottles from the bathroom. Each stands on what is under it at zero, its front away
//! from the hand.

use super::{IRON, RUBBER, STEEL, WHITE, WOOD, at, lathe, lying};
use crate::glow::{CANDLE_FLAME, LAMPSHADE};
use crate::solid::{Color, Solid, round, shade};
use ow_math::{Quat, Vec3};
use std::f32::consts::TAU;

const PAPER: Color = [0.78, 0.74, 0.64, 1.0];
const BRASS: Color = [0.62, 0.42, 0.12, 1.0];
const LIT: Color = [0.1, 0.3, 0.46, 1.0];
const LEAF: Color = [0.06, 0.2, 0.05, 1.0];
const RED: Color = [0.5, 0.03, 0.03, 1.0];
/// The covers of a few books that stand or lie together.
const COVERS: [Color; 5] = [
    [0.25, 0.035, 0.03, 1.0],
    [0.03, 0.09, 0.2, 1.0],
    [0.05, 0.16, 0.09, 1.0],
    [0.55, 0.34, 0.06, 1.0],
    [0.5, 0.47, 0.42, 1.0],
];

/// One book standing, its back away from the hand.
fn volume(it: &mut Solid, foot: Vec3, (thick, high, deep): (f32, f32, f32), color: Color) {
    it.block(
        foot + at(0.0, high * 0.5, 0.004),
        at(thick * 0.76, high * 0.95, deep - 0.012),
        PAPER,
    );
    for side in [-1.0_f32, 1.0] {
        let x = side * (thick * 0.5 - 0.0015);
        it.block(foot + at(x, high * 0.5, 0.0), at(0.003, high, deep), color);
    }
    it.block(
        foot + at(0.0, high * 0.5, -deep * 0.5),
        at(thick, high, 0.004),
        color,
    );
    it.block(
        foot + at(0.0, high * 0.78, -deep * 0.5 - 0.0024),
        at(thick * 0.8, 0.02, 0.001),
        BRASS,
    );
}

pub(crate) fn book(it: &mut Solid, color: Color) {
    // Its cover faces whoever looks for it, with a title and a picture.
    it.block(at(0.0, 0.11, 0.0), at(0.142, 0.212, 0.024), PAPER);
    for z in [-0.0135, 0.0135] {
        it.block(at(0.0, 0.11, z), at(0.15, 0.22, 0.003), color);
    }
    it.block(
        at(0.0755, 0.11, 0.0),
        at(0.004, 0.22, 0.03),
        shade(color, 0.7),
    );
    it.block(at(0.0, 0.17, -0.0155), at(0.11, 0.022, 0.001), WHITE);
    it.block(
        at(0.0, 0.14, -0.0155),
        at(0.08, 0.01, 0.001),
        shade(WHITE, 0.7),
    );
    it.block(
        at(0.0, 0.07, -0.0155),
        at(0.1, 0.08, 0.001),
        shade(color, 1.8),
    );
    it.ball(
        at(0.02, 0.085, -0.0155),
        at(0.034, 0.034, 0.002),
        8,
        &|_| BRASS,
    );
}

pub(crate) fn book_row(it: &mut Solid, color: Color) {
    let mut x = -0.17;
    for number in 0..9_u8 {
        let thick = 0.022 + 0.0065 * f32::from(number * 5 % 4);
        let high = 0.2 + 0.014 * f32::from(number * 7 % 5);
        let tone = if number.is_multiple_of(3) {
            color
        } else {
            COVERS[usize::from(number * 3 % 5)]
        };
        volume(it, at(x + thick * 0.5, 0.0, 0.0), (thick, high, 0.15), tone);
        x += thick + 0.002;
    }
    // The last one leans on the others.
    it.placed(
        at(x + 0.052, 0.003, 0.0),
        Quat::from_axis_angle(Vec3::Z, 0.22),
        |it| {
            volume(it, Vec3::ZERO, (0.026, 0.21, 0.145), shade(color, 0.6));
        },
    );
}

pub(crate) fn book_stack(it: &mut Solid, color: Color) {
    let mut y = 0.0;
    for number in 0..5_u8 {
        let thick = 0.024 + 0.007 * f32::from(number * 3 % 4);
        let tone = if number == 4 {
            color
        } else {
            COVERS[usize::from(number)]
        };
        let turn = 0.16 * (f32::from(number) * 2.3).sin();
        it.placed(
            at(0.0, y + thick * 0.5, 0.0),
            Quat::from_axis_angle(Vec3::Y, turn),
            |it| {
                it.placed(
                    Vec3::ZERO,
                    Quat::from_axis_angle(Vec3::Z, TAU * 0.25),
                    |it| {
                        volume(it, at(0.0, -0.1, 0.0), (thick, 0.2, 0.15), tone);
                    },
                );
            },
        );
        y += thick;
    }
}

pub(crate) fn magazines(it: &mut Solid, color: Color) {
    for number in 0..5_u8 {
        let tone = if number == 4 {
            color
        } else {
            shade(COVERS[usize::from(number)], 1.4)
        };
        let turn = 0.25 * (f32::from(number) * 1.9).sin();
        let y = 0.003 + 0.006 * f32::from(number);
        it.placed(
            at(0.0, y, 0.0),
            Quat::from_axis_angle(Vec3::Y, turn),
            |it| {
                it.block(Vec3::ZERO, at(0.21, 0.0055, 0.28), tone);
                it.block(at(0.0, 0.0032, 0.1), at(0.18, 0.001, 0.045), WHITE);
                it.block(
                    at(0.0, 0.0032, -0.03),
                    at(0.15, 0.001, 0.14),
                    shade(tone, 0.45),
                );
            },
        );
    }
}

pub(crate) fn plates(it: &mut Solid, color: Color) {
    for number in 0..6_u8 {
        let y = 0.013 * f32::from(number);
        let rims = [
            (0.0, 0.07),
            (0.004, 0.08),
            (0.02, 0.13),
            (0.023, 0.13),
            (0.01, 0.078),
        ];
        let tone = if number.is_multiple_of(2) {
            WHITE
        } else {
            color
        };
        it.turned((at(0.0, y, 0.0), Vec3::Y), &rims, 18, tone);
    }
}

pub(crate) fn mug(it: &mut Solid, color: Color) {
    lathe(
        it,
        &[
            (0.0, 0.034),
            (0.004, 0.04),
            (0.095, 0.041),
            (0.095, 0.036),
            (0.08, 0.035),
        ],
        16,
        color,
    );
    let handle: Vec<Vec3> = (0..7_u8)
        .map(|step| {
            let (sin, cos) = (TAU * 0.5 * f32::from(step) / 6.0).sin_cos();
            at(0.038 + 0.03 * sin, 0.05 + 0.028 * cos, 0.0)
        })
        .collect();
    it.pipe(&handle, 0.006, 6, color);
    lathe(it, &[(0.04, 0.0412), (0.055, 0.0414)], 16, WHITE);
}

pub(crate) fn teapot(it: &mut Solid, color: Color) {
    lathe(
        it,
        &[
            (0.0, 0.05),
            (0.01, 0.056),
            (0.05, 0.082),
            (0.09, 0.076),
            (0.125, 0.046),
            (0.13, 0.048),
            (0.142, 0.03),
            (0.146, 0.01),
        ],
        16,
        color,
    );
    it.ball(at(0.0, 0.156, 0.0), Vec3::ONE * 0.024, 8, &|_| {
        shade(color, 0.6)
    });
    it.pipe(
        &[
            at(-0.066, 0.05, 0.0),
            at(-0.1, 0.07, 0.0),
            at(-0.118, 0.11, 0.0),
            at(-0.136, 0.128, 0.0),
        ],
        0.012,
        7,
        color,
    );
    it.pipe(
        &[
            at(0.062, 0.11, 0.0),
            at(0.105, 0.118, 0.0),
            at(0.12, 0.08, 0.0),
            at(0.1, 0.046, 0.0),
            at(0.07, 0.04, 0.0),
        ],
        0.0075,
        6,
        color,
    );
    lathe(it, &[(0.05, 0.0826), (0.058, 0.0822)], 16, WHITE);
}

pub(crate) fn frying_pan(it: &mut Solid, color: Color) {
    lathe(
        it,
        &[(0.0, 0.11), (0.045, 0.138), (0.047, 0.136), (0.008, 0.108)],
        20,
        IRON,
    );
    it.pipe(
        &[
            at(0.0, 0.03, 0.13),
            at(0.0, 0.05, 0.17),
            at(0.0, 0.062, 0.32),
        ],
        0.011,
        7,
        color,
    );
    it.bevelled(at(0.0, 0.034, 0.145), at(0.03, 0.012, 0.04), 0.003, STEEL);
}

pub(crate) fn cooking_pot(it: &mut Solid, color: Color) {
    lathe(
        it,
        &[(0.0, 0.1), (0.006, 0.112), (0.13, 0.112), (0.134, 0.116)],
        20,
        color,
    );
    lathe(
        it,
        &[(0.134, 0.116), (0.14, 0.11), (0.158, 0.06), (0.162, 0.012)],
        20,
        STEEL,
    );
    lathe(
        it,
        &[(0.16, 0.008), (0.172, 0.01), (0.178, 0.02), (0.186, 0.018)],
        10,
        RUBBER,
    );
    for x in [-1.0_f32, 1.0] {
        it.pipe(
            &[
                at(x * 0.11, 0.1, -0.035),
                at(x * 0.145, 0.105, -0.03),
                at(x * 0.145, 0.105, 0.03),
                at(x * 0.11, 0.1, 0.035),
            ],
            0.007,
            6,
            RUBBER,
        );
    }
}

pub(crate) fn knife_block(it: &mut Solid, color: Color) {
    it.placed(
        at(0.0, 0.1, 0.02),
        Quat::from_axis_angle(Vec3::X, 0.35),
        |it| {
            it.bevelled(Vec3::ZERO, at(0.11, 0.19, 0.09), 0.008, color);
            for knife in 0..5_u8 {
                let x = -0.036 + 0.036 * f32::from(knife % 3);
                let z = if knife < 3 { 0.02 } else { -0.02 };
                it.bevelled(at(x, 0.14, z), at(0.016, 0.09, 0.022), 0.004, RUBBER);
                it.block(at(x, 0.096, z), at(0.014, 0.006, 0.02), STEEL);
            }
        },
    );
    it.bevelled(
        at(0.0, 0.012, 0.0),
        at(0.12, 0.024, 0.15),
        0.004,
        shade(color, 0.7),
    );
}

pub(crate) fn toaster(it: &mut Solid, color: Color) {
    it.bevelled(at(0.0, 0.105, 0.0), at(0.3, 0.17, 0.17), 0.03, color);
    it.bevelled(at(0.0, 0.014, 0.0), at(0.28, 0.028, 0.15), 0.006, RUBBER);
    for z in [-0.033, 0.033] {
        it.block(at(0.0, 0.1905, z), at(0.21, 0.003, 0.028), RUBBER);
        it.bevelled(
            at(0.0, 0.2, z),
            at(0.12, 0.05, 0.014),
            0.006,
            [0.55, 0.32, 0.12, 1.0],
        );
    }
    it.bevelled(at(0.156, 0.13, 0.0), at(0.022, 0.018, 0.04), 0.005, RUBBER);
    lying(
        it,
        at(0.09, 0.075, -0.084),
        &[(0.0, 0.018), (0.012, 0.016)],
        10,
        STEEL,
    );
}

pub(crate) fn kettle(it: &mut Solid, color: Color) {
    lathe(it, &[(0.0, 0.082), (0.02, 0.082)], 16, RUBBER);
    lathe(
        it,
        &[
            (0.02, 0.078),
            (0.05, 0.08),
            (0.19, 0.058),
            (0.2, 0.05),
            (0.212, 0.012),
        ],
        16,
        color,
    );
    it.ball(at(0.0, 0.218, 0.0), at(0.026, 0.02, 0.026), 8, &|_| RUBBER);
    it.pipe(
        &[
            at(0.055, 0.19, 0.0),
            at(0.1, 0.2, 0.0),
            at(0.118, 0.17, 0.0),
            at(0.108, 0.07, 0.0),
            at(0.075, 0.05, 0.0),
        ],
        0.011,
        7,
        RUBBER,
    );
    it.pipe(
        &[
            at(-0.055, 0.15, 0.0),
            at(-0.083, 0.17, 0.0),
            at(-0.094, 0.182, 0.0),
        ],
        0.014,
        7,
        color,
    );
}

pub(crate) fn coffee_machine(it: &mut Solid, color: Color) {
    it.bevelled(at(0.0, 0.02, 0.0), at(0.24, 0.04, 0.28), 0.008, RUBBER);
    it.bevelled(at(0.0, 0.18, 0.09), at(0.23, 0.3, 0.1), 0.012, color);
    it.bevelled(at(0.0, 0.3, -0.02), at(0.23, 0.1, 0.24), 0.016, color);
    it.turned(
        (at(0.0, 0.045, -0.04), Vec3::Y),
        &[(0.0, 0.05), (0.05, 0.066), (0.1, 0.05), (0.12, 0.054)],
        14,
        [0.045, 0.02, 0.01, 1.0],
    );
    it.pipe(
        &[
            at(-0.055, 0.14, -0.06),
            at(-0.1, 0.14, -0.07),
            at(-0.1, 0.08, -0.07),
            at(-0.062, 0.07, -0.06),
        ],
        0.007,
        6,
        RUBBER,
    );
    it.bar(
        at(0.0, 0.21, -0.04),
        at(0.0, 0.26, -0.04),
        0.045,
        12,
        RUBBER,
    );
    it.block(at(-0.03, 0.31, -0.142), at(0.1, 0.035, 0.003), LIT);
    for x in [0.045, 0.08] {
        lying(
            it,
            at(x, 0.31, -0.14),
            &[(0.0, 0.012), (0.008, 0.01)],
            8,
            STEEL,
        );
    }
}

pub(crate) fn blender(it: &mut Solid, color: Color) {
    lathe(it, &[(0.0, 0.085), (0.08, 0.07), (0.1, 0.05)], 14, color);
    lathe(
        it,
        &[(0.1, 0.05), (0.12, 0.052), (0.29, 0.074)],
        14,
        [0.5, 0.62, 0.64, 1.0],
    );
    lathe(
        it,
        &[(0.12, 0.054), (0.2, 0.0645)],
        14,
        [0.6, 0.1, 0.2, 1.0],
    );
    lathe(
        it,
        &[(0.29, 0.077), (0.31, 0.075), (0.312, 0.03), (0.33, 0.028)],
        14,
        RUBBER,
    );
    it.pipe(
        &[
            at(0.066, 0.27, 0.0),
            at(0.11, 0.26, 0.0),
            at(0.1, 0.15, 0.0),
            at(0.054, 0.14, 0.0),
        ],
        0.009,
        6,
        RUBBER,
    );
    lying(
        it,
        at(0.0, 0.045, -0.07),
        &[(0.0, 0.018), (0.016, 0.015)],
        10,
        STEEL,
    );
}

pub(crate) fn microwave(it: &mut Solid, color: Color) {
    it.bevelled(at(0.0, 0.15, 0.0), at(0.5, 0.28, 0.36), 0.01, color);
    it.bevelled(
        at(-0.06, 0.15, -0.182),
        at(0.35, 0.24, 0.014),
        0.004,
        RUBBER,
    );
    it.block(
        at(-0.06, 0.15, -0.1895),
        at(0.27, 0.16, 0.002),
        [0.05, 0.06, 0.07, 1.0],
    );
    it.bar(at(0.1, 0.06, -0.2), at(0.1, 0.24, -0.2), 0.007, 7, STEEL);
    it.block(at(0.185, 0.23, -0.182), at(0.09, 0.035, 0.004), LIT);
    for key in 0..12_u8 {
        let (column, row) = (f32::from(key % 3) - 1.0, f32::from(key / 3));
        it.block(
            at(0.185 + 0.028 * column, 0.19 - 0.027 * row, -0.182),
            at(0.02, 0.018, 0.006),
            WHITE,
        );
    }
    for (x, z) in [(-0.2, -0.13), (0.2, -0.13), (-0.2, 0.13), (0.2, 0.13)] {
        it.block(at(x, 0.006, z), at(0.03, 0.012, 0.03), RUBBER);
    }
}

pub(crate) fn radio(it: &mut Solid, color: Color) {
    it.bevelled(at(0.0, 0.09, 0.0), at(0.28, 0.16, 0.09), 0.014, color);
    for x in [-0.082, 0.082] {
        lying(
            it,
            at(x, 0.082, -0.043),
            &[(0.0, 0.05), (0.006, 0.048), (0.006, 0.04), (0.002, 0.03)],
            14,
            STEEL,
        );
        lying(
            it,
            at(x, 0.082, -0.043),
            &[(0.0, 0.018), (0.007, 0.012)],
            10,
            RUBBER,
        );
    }
    it.block(at(0.0, 0.142, -0.0455), at(0.16, 0.024, 0.003), PAPER);
    it.block(at(0.03, 0.142, -0.0475), at(0.003, 0.02, 0.002), RED);
    it.pipe(
        &[
            at(-0.12, 0.16, 0.0),
            at(-0.115, 0.2, 0.0),
            at(0.115, 0.2, 0.0),
            at(0.12, 0.16, 0.0),
        ],
        0.007,
        6,
        RUBBER,
    );
    it.bar(at(0.11, 0.17, 0.03), at(0.17, 0.36, 0.03), 0.0025, 5, STEEL);
}

/// A flat screen on two feet with a picture of the coast on it.
pub(crate) fn television(it: &mut Solid, color: Color) {
    it.bevelled(at(0.0, 0.37, 0.0), at(1.1, 0.64, 0.04), 0.008, color);
    it.block(
        at(0.0, 0.375, -0.0205),
        at(1.06, 0.595, 0.003),
        [0.16, 0.36, 0.55, 1.0],
    );
    it.block(
        at(0.0, 0.2, -0.0215),
        at(1.06, 0.245, 0.003),
        [0.05, 0.2, 0.3, 1.0],
    );
    it.block(
        at(0.0, 0.125, -0.0225),
        at(1.06, 0.095, 0.003),
        [0.62, 0.46, 0.27, 1.0],
    );
    it.ball(at(0.28, 0.52, -0.021), at(0.12, 0.12, 0.006), 12, &|_| {
        [0.95, 0.75, 0.35, 1.0]
    });
    for (x, wide, high) in [(-0.36, 0.34, 0.12), (-0.16, 0.3, 0.07)] {
        it.block(
            at(x, 0.32 + high * 0.5, -0.0215),
            at(wide, high, 0.002),
            [0.08, 0.16, 0.12, 1.0],
        );
    }
    for x in [-0.36, 0.36] {
        it.bar(at(x, 0.06, 0.0), at(x, 0.006, -0.1), 0.008, 6, STEEL);
        it.bar(at(x, 0.06, 0.0), at(x, 0.006, 0.1), 0.008, 6, STEEL);
    }
}

pub(crate) fn laptop(it: &mut Solid, color: Color) {
    it.bevelled(at(0.0, 0.009, 0.0), at(0.33, 0.018, 0.23), 0.004, color);
    it.block(at(0.0, 0.0185, 0.025), at(0.28, 0.002, 0.1), RUBBER);
    for row in 0..4_u8 {
        it.block(
            at(0.0, 0.02, -0.012 + 0.024 * f32::from(row)),
            at(0.27, 0.0016, 0.018),
            IRON,
        );
    }
    it.block(
        at(0.0, 0.0185, -0.068),
        at(0.1, 0.0015, 0.06),
        shade(color, 0.75),
    );
    // Open toward the way whoever uses it sits: its screen looks the way of its front.
    it.placed(
        at(0.0, 0.122, 0.148),
        Quat::from_axis_angle(Vec3::X, 0.3),
        |it| {
            it.bevelled(Vec3::ZERO, at(0.33, 0.22, 0.008), 0.003, color);
            it.block(at(0.0, 0.004, -0.0045), at(0.31, 0.194, 0.002), LIT);
            for (y, wide) in [(0.06, 0.18), (0.03, 0.24), (0.0, 0.2), (-0.03, 0.22)] {
                it.block(
                    at(-0.14 + wide * 0.5, y, -0.0058),
                    at(wide, 0.009, 0.001),
                    WHITE,
                );
            }
        },
    );
}

pub(crate) fn telephone(it: &mut Solid, color: Color) {
    it.placed(
        at(0.0, 0.035, 0.0),
        Quat::from_axis_angle(Vec3::X, -0.22),
        |it| {
            it.bevelled(Vec3::ZERO, at(0.19, 0.04, 0.2), 0.01, color);
            for key in 0..12_u8 {
                let (column, row) = (f32::from(key % 3) - 1.0, f32::from(key / 3) - 1.5);
                it.block(
                    at(0.042 + 0.026 * column, 0.022, -0.015 - 0.027 * row),
                    at(0.018, 0.006, 0.018),
                    WHITE,
                );
            }
            it.block(at(0.04, 0.021, 0.075), at(0.09, 0.003, 0.025), LIT);
            for z in [-0.07, 0.07] {
                it.bevelled(
                    at(-0.06, 0.036, z),
                    at(0.05, 0.036, 0.05),
                    0.012,
                    shade(color, 0.7),
                );
            }
            it.bevelled(
                at(-0.06, 0.058, 0.0),
                at(0.04, 0.022, 0.18),
                0.009,
                shade(color, 0.7),
            );
        },
    );
    it.bevelled(at(0.0, 0.008, 0.02), at(0.17, 0.016, 0.14), 0.004, RUBBER);
}

pub(crate) fn camera(it: &mut Solid, color: Color) {
    it.bevelled(at(0.0, 0.045, 0.0), at(0.135, 0.085, 0.045), 0.01, color);
    it.bevelled(at(0.0, 0.097, 0.0), at(0.05, 0.03, 0.045), 0.008, color);
    lying(
        it,
        at(0.0, 0.045, -0.02),
        &[
            (0.0, 0.034),
            (0.035, 0.034),
            (0.038, 0.036),
            (0.055, 0.036),
            (0.055, 0.028),
            (0.046, 0.02),
        ],
        14,
        RUBBER,
    );
    it.ball(at(0.0, 0.045, -0.064), at(0.042, 0.042, 0.014), 10, &|_| {
        [0.04, 0.06, 0.16, 1.0]
    });
    it.block(at(0.0, 0.05, 0.0), at(0.137, 0.004, 0.046), STEEL);
    it.bar(
        at(0.045, 0.085, 0.0),
        at(0.045, 0.098, 0.0),
        0.01,
        10,
        STEEL,
    );
    it.bar(
        at(-0.045, 0.085, 0.0),
        at(-0.045, 0.095, 0.0),
        0.012,
        10,
        RUBBER,
    );
}

/// Headphones on a stand.
pub(crate) fn headphones(it: &mut Solid, color: Color) {
    lathe(
        it,
        &[(0.0, 0.055), (0.01, 0.055), (0.012, 0.01), (0.23, 0.01)],
        14,
        WOOD,
    );
    let over: Vec<Vec3> = (0..11_u8)
        .map(|step| {
            let (sin, cos) = (TAU * (0.5 * f32::from(step) / 10.0 - 0.25)).sin_cos();
            at(sin * 0.085, 0.155 + cos * 0.09, 0.0)
        })
        .collect();
    it.pipe(&over, 0.0085, 7, color);
    for side in [-1.0_f32, 1.0] {
        let along = Vec3::X * side;
        it.turned(
            (at(side * 0.055, 0.13, 0.0), along),
            &[(0.0, 0.03), (0.0, 0.042), (0.02, 0.042)],
            12,
            RUBBER,
        );
        it.turned(
            (at(side * 0.075, 0.13, 0.0), along),
            &[(0.0, 0.04), (0.016, 0.034)],
            12,
            color,
        );
    }
}

pub(crate) fn record_player(it: &mut Solid, color: Color) {
    it.bevelled(at(0.0, 0.055, 0.0), at(0.44, 0.09, 0.34), 0.006, color);
    it.turned(
        (at(-0.05, 0.1, 0.0), Vec3::Y),
        &[(0.0, 0.15), (0.012, 0.15)],
        24,
        STEEL,
    );
    it.turned(
        (at(-0.05, 0.112, 0.0), Vec3::Y),
        &[(0.0, 0.148), (0.003, 0.148)],
        24,
        RUBBER,
    );
    it.turned(
        (at(-0.05, 0.115, 0.0), Vec3::Y),
        &[(0.0, 0.05), (0.001, 0.05)],
        16,
        RED,
    );
    it.turned(
        (at(0.16, 0.1, 0.11), Vec3::Y),
        &[(0.0, 0.03), (0.03, 0.026)],
        12,
        STEEL,
    );
    it.pipe(
        &[
            at(0.16, 0.135, 0.13),
            at(0.16, 0.137, -0.04),
            at(0.06, 0.128, -0.1),
        ],
        0.005,
        6,
        STEEL,
    );
    it.bevelled(
        at(0.05, 0.124, -0.105),
        at(0.026, 0.014, 0.034),
        0.003,
        RUBBER,
    );
    for x in [0.13, 0.18] {
        it.bar(at(x, 0.1, -0.13), at(x, 0.112, -0.13), 0.013, 9, STEEL);
    }
    for (x, z) in [(-0.18, -0.13), (0.18, -0.13), (-0.18, 0.13), (0.18, 0.13)] {
        it.block(at(x, 0.006, z), at(0.04, 0.012, 0.04), RUBBER);
    }
}

pub(crate) fn speaker(it: &mut Solid, color: Color) {
    it.bevelled(at(0.0, 0.25, 0.0), at(0.26, 0.5, 0.26), 0.008, color);
    it.block(at(0.0, 0.25, -0.131), at(0.23, 0.47, 0.004), RUBBER);
    for (y, radius) in [(0.16, 0.092), (0.36, 0.052), (0.45, 0.02)] {
        lying(
            it,
            at(0.0, y, -0.132),
            &[
                (0.0, radius),
                (0.008, radius * 0.96),
                (0.006, radius * 0.82),
                (0.002, radius * 0.4),
            ],
            18,
            IRON,
        );
        it.ball(
            at(0.0, y, -0.134),
            at(radius * 0.7, radius * 0.7, 0.02),
            8,
            &|_| STEEL,
        );
    }
}

pub(crate) fn table_lamp(it: &mut Solid, color: Color) {
    lathe(
        it,
        &[
            (0.0, 0.07),
            (0.012, 0.068),
            (0.03, 0.03),
            (0.08, 0.055),
            (0.14, 0.05),
            (0.2, 0.014),
            (0.28, 0.01),
        ],
        14,
        color,
    );
    lathe(
        it,
        &[(0.25, 0.14), (0.42, 0.09), (0.42, 0.086), (0.252, 0.135)],
        18,
        LAMPSHADE,
    );
}

pub(crate) fn wall_clock(it: &mut Solid, color: Color) {
    let middle = at(0.0, 0.15, 0.02);
    lying(
        it,
        middle,
        &[(0.0, 0.15), (0.034, 0.15), (0.036, 0.138), (0.028, 0.132)],
        24,
        color,
    );
    lying(it, middle, &[(0.0, 0.133), (0.029, 0.133)], 24, WHITE);
    let face = middle - Vec3::Z * 0.0305;
    for hour in 0..12_u8 {
        let turn = TAU * f32::from(hour) / 12.0;
        it.placed(face, Quat::from_axis_angle(Vec3::Z, turn), |it| {
            let long = if hour.is_multiple_of(3) { 0.026 } else { 0.014 };
            it.block(
                at(0.0, 0.125 - long * 0.5, 0.0),
                at(0.005, long, 0.003),
                RUBBER,
            );
        });
    }
    // Ten past ten, as clocks in shops say.
    for (turn, long, wide) in [(-1.05, 0.098, 0.005), (0.97, 0.066, 0.008)] {
        it.placed(
            face - Vec3::Z * 0.003,
            Quat::from_axis_angle(Vec3::Z, turn),
            |it| {
                it.block(at(0.0, long * 0.42, 0.0), at(wide, long, 0.002), RUBBER);
            },
        );
    }
}

pub(crate) fn alarm_clock(it: &mut Solid, color: Color) {
    let middle = at(0.0, 0.072, 0.03);
    lying(
        it,
        middle,
        &[
            (0.0, 0.05),
            (0.008, 0.058),
            (0.05, 0.058),
            (0.052, 0.05),
            (0.047, 0.05),
        ],
        18,
        color,
    );
    lying(it, middle, &[(0.0, 0.05), (0.048, 0.05)], 18, WHITE);
    for (turn, long) in [(-1.05, 0.042), (0.97, 0.028)] {
        it.placed(
            at(0.0, 0.072, -0.0195),
            Quat::from_axis_angle(Vec3::Z, turn),
            |it| {
                it.block(at(0.0, long * 0.4, 0.0), at(0.004, long, 0.002), RUBBER);
            },
        );
    }
    for x in [-1.0_f32, 1.0] {
        let bell = (at(x * 0.034, 0.121, 0.005), at(x * 0.45, 1.0, 0.0));
        it.turned(
            bell,
            &[(0.0, 0.028), (0.01, 0.024), (0.018, 0.01)],
            10,
            BRASS,
        );
        it.bar(
            at(x * 0.03, 0.026, 0.005),
            at(x * 0.045, 0.0, 0.005),
            0.005,
            6,
            STEEL,
        );
    }
    it.pipe(
        &[
            at(-0.03, 0.138, 0.005),
            at(0.0, 0.158, 0.005),
            at(0.03, 0.138, 0.005),
        ],
        0.003,
        5,
        STEEL,
    );
}

pub(crate) fn vase(it: &mut Solid, color: Color) {
    lathe(
        it,
        &[
            (0.0, 0.045),
            (0.02, 0.055),
            (0.1, 0.082),
            (0.17, 0.06),
            (0.22, 0.03),
            (0.25, 0.042),
            (0.25, 0.037),
            (0.22, 0.026),
        ],
        16,
        color,
    );
    lathe(it, &[(0.095, 0.0825), (0.107, 0.0815)], 16, WHITE);
}

/// Flowers in a glass, with the main colour in their heads.
pub(crate) fn bouquet(it: &mut Solid, color: Color) {
    lathe(
        it,
        &[(0.0, 0.034), (0.01, 0.04), (0.15, 0.05), (0.15, 0.046)],
        12,
        [0.42, 0.56, 0.58, 1.0],
    );
    for flower in 0..11_u8 {
        let turn = f32::from(flower) * 2.4;
        let out = 0.034 * f32::from(flower).sqrt();
        let head = at(turn.sin() * out, 0.36 - out * 0.7, turn.cos() * out);
        it.bar(
            at(turn.sin() * 0.02, 0.1, turn.cos() * 0.02),
            head,
            0.0025,
            4,
            LEAF,
        );
        let tone = match flower % 4 {
            0 => WHITE,
            1 => shade(color, 1.4),
            _ => color,
        };
        it.ball(head, at(0.062, 0.05, 0.062), 7, &|way| {
            if way.y > 0.75 {
                BRASS
            } else {
                shade(tone, 0.8 + 0.2 * way.y)
            }
        });
        if flower % 2 == 0 {
            it.ball(
                head.lerp(at(0.0, 0.1, 0.0), 0.35) + at(0.02, 0.0, 0.0),
                at(0.06, 0.012, 0.03),
                6,
                &|_| LEAF,
            );
        }
    }
}

pub(crate) fn candles(it: &mut Solid, color: Color) {
    lathe(it, &[(0.0, 0.1), (0.008, 0.11), (0.012, 0.106)], 18, BRASS);
    for (x, z, high, radius) in [
        (-0.04, 0.02, 0.15, 0.028),
        (0.035, 0.03, 0.1, 0.03),
        (0.0, -0.045, 0.065, 0.03),
    ] {
        let foot = at(x, 0.01, z);
        it.turned(
            (foot, Vec3::Y),
            &[(0.0, radius), (high, radius), (high - 0.006, radius * 0.7)],
            12,
            color,
        );
        it.bar(
            foot + Vec3::Y * high,
            foot + Vec3::Y * (high + 0.012),
            0.0015,
            4,
            RUBBER,
        );
        it.ball(
            foot + Vec3::Y * (high + 0.022),
            at(0.011, 0.028, 0.011),
            6,
            &|_| CANDLE_FLAME,
        );
    }
}

/// A small frame standing on a table with a picture of two people in it.
pub(crate) fn photo_frame(it: &mut Solid, color: Color) {
    it.placed(
        at(0.0, 0.098, 0.015),
        Quat::from_axis_angle(Vec3::X, 0.2),
        |it| {
            it.bevelled(Vec3::ZERO, at(0.16, 0.2, 0.014), 0.004, color);
            it.block(at(0.0, 0.0, -0.0075), at(0.125, 0.165, 0.002), WHITE);
            it.block(at(0.0, 0.0, -0.0088), at(0.1, 0.14, 0.001), LIT);
            for (x, tone) in [(-0.02, RED), (0.022, [0.1, 0.2, 0.1, 1.0])] {
                it.ball(at(x, 0.012, -0.009), at(0.026, 0.032, 0.003), 8, &|_| {
                    [0.45, 0.27, 0.17, 1.0]
                });
                it.block(at(x, -0.036, -0.0095), at(0.038, 0.066, 0.002), tone);
            }
        },
    );
    it.bar(at(0.0, 0.12, 0.024), at(0.0, 0.004, 0.09), 0.005, 5, color);
}

pub(crate) fn umbrella(it: &mut Solid, color: Color) {
    // Rolled up, standing on its tip.
    lathe(it, &[(0.0, 0.003), (0.06, 0.006)], 8, STEEL);
    for fold in 0..8_u8 {
        let turn = TAU * f32::from(fold) / 8.0;
        let out = at(turn.sin() * 0.017, 0.0, turn.cos() * 0.017);
        let tone = shade(color, if fold % 2 == 0 { 1.0 } else { 0.7 });
        it.turned(
            (at(0.0, 0.05, 0.0) + out * 0.2, Vec3::Y * 0.6 + out * 0.8),
            &[(0.0, 0.004), (0.35, 0.013), (0.6, 0.007)],
            5,
            tone,
        );
    }
    lathe(it, &[(0.36, 0.029), (0.38, 0.03)], 10, shade(color, 0.5));
    it.pipe(
        &[
            at(0.0, 0.6, 0.0),
            at(0.0, 0.8, 0.0),
            at(0.015, 0.835, 0.0),
            at(0.045, 0.845, 0.0),
            at(0.075, 0.83, 0.0),
            at(0.082, 0.79, 0.0),
        ],
        0.0095,
        7,
        WOOD,
    );
}

pub(crate) fn suitcase(it: &mut Solid, color: Color) {
    it.bevelled(at(0.0, 0.35, 0.0), at(0.44, 0.6, 0.24), 0.035, color);
    for rib in 0..5_u8 {
        let x = -0.15 + 0.075 * f32::from(rib);
        it.bevelled(
            at(x, 0.35, -0.12),
            at(0.024, 0.52, 0.014),
            0.005,
            shade(color, 1.2),
        );
    }
    it.block(at(0.0, 0.35, 0.02), at(0.445, 0.605, 0.008), RUBBER);
    for (x, z) in [(-0.17, -0.08), (0.17, -0.08), (-0.17, 0.08), (0.17, 0.08)] {
        it.bar(
            at(x - 0.012, 0.028, z),
            at(x + 0.012, 0.028, z),
            0.028,
            10,
            RUBBER,
        );
        it.block(at(x, 0.05, z), at(0.034, 0.02, 0.034), STEEL);
    }
    it.pipe(
        &[
            at(-0.09, 0.64, 0.09),
            at(-0.09, 0.96, 0.09),
            at(0.09, 0.96, 0.09),
            at(0.09, 0.64, 0.09),
        ],
        0.009,
        6,
        STEEL,
    );
    it.bevelled(at(0.0, 0.96, 0.09), at(0.2, 0.03, 0.03), 0.01, RUBBER);
    it.pipe(
        &[
            at(-0.06, 0.65, 0.0),
            at(-0.05, 0.68, 0.0),
            at(0.05, 0.68, 0.0),
            at(0.06, 0.65, 0.0),
        ],
        0.008,
        6,
        RUBBER,
    );
}

pub(crate) fn gift(it: &mut Solid, color: Color) {
    let ribbon = if color[0] > 0.45 {
        WHITE
    } else {
        [0.6, 0.06, 0.06, 1.0]
    };
    it.bevelled(at(0.0, 0.07, 0.0), at(0.2, 0.14, 0.2), 0.004, color);
    it.bevelled(
        at(0.0, 0.155, 0.0),
        at(0.212, 0.036, 0.212),
        0.004,
        shade(color, 1.15),
    );
    it.block(at(0.0, 0.0875, 0.0), at(0.03, 0.176, 0.215), ribbon);
    it.block(at(0.0, 0.0875, 0.0), at(0.215, 0.176, 0.03), ribbon);
    for side in [-1.0_f32, 1.0] {
        let loop_of = round(at(side * 0.038, 0.194, 0.0), Vec3::Z, (0.02, 0.036), 10);
        it.hoop(&loop_of, 0.006, 5, ribbon);
    }
    it.ball(at(0.0, 0.184, 0.0), at(0.026, 0.022, 0.026), 6, &|_| ribbon);
}

pub(crate) fn pill_bottle(it: &mut Solid, color: Color) {
    lathe(
        it,
        &[(0.0, 0.024), (0.004, 0.026), (0.07, 0.026), (0.078, 0.021)],
        12,
        color,
    );
    lathe(it, &[(0.078, 0.026), (0.1, 0.026)], 12, WHITE);
    lathe(it, &[(0.014, 0.0265), (0.058, 0.0265)], 12, WHITE);
    it.block(at(0.0, 0.043, -0.0262), at(0.02, 0.006, 0.003), RED);
    it.block(at(0.0, 0.03, -0.0262), at(0.024, 0.004, 0.003), IRON);
}

pub(crate) fn soap_bottle(it: &mut Solid, color: Color) {
    lathe(
        it,
        &[
            (0.0, 0.032),
            (0.006, 0.036),
            (0.12, 0.036),
            (0.14, 0.016),
            (0.155, 0.015),
        ],
        12,
        color,
    );
    lathe(
        it,
        &[(0.155, 0.018), (0.17, 0.018), (0.17, 0.006), (0.19, 0.005)],
        10,
        WHITE,
    );
    it.bevelled(
        at(0.0, 0.195, -0.014),
        at(0.018, 0.012, 0.055),
        0.004,
        WHITE,
    );
    lathe(it, &[(0.035, 0.0365), (0.095, 0.0365)], 12, WHITE);
    it.ball(at(0.0, 0.066, -0.0355), at(0.024, 0.034, 0.005), 7, &|_| {
        color
    });
}

pub(crate) fn tissues(it: &mut Solid, color: Color) {
    it.bevelled(at(0.0, 0.04, 0.0), at(0.23, 0.08, 0.12), 0.003, color);
    it.ball(at(0.0, 0.08, 0.0), at(0.13, 0.006, 0.05), 12, &|_| {
        shade(color, 0.4)
    });
    for (turn, high) in [(0.3, 0.07), (-0.4, 0.055)] {
        it.placed(
            at(0.0, 0.078, 0.0),
            Quat::from_axis_angle(Vec3::Y, turn),
            |it| {
                it.turned(
                    (Vec3::ZERO, Vec3::Y),
                    &[(0.0, 0.014), (high * 0.6, 0.036), (high, 0.012)],
                    5,
                    WHITE,
                );
            },
        );
    }
    it.block(at(0.0, 0.04, -0.0605), at(0.12, 0.024, 0.002), WHITE);
}

pub(crate) fn cactus(it: &mut Solid, color: Color) {
    lathe(
        it,
        &[
            (0.0, 0.04),
            (0.075, 0.055),
            (0.08, 0.06),
            (0.09, 0.06),
            (0.09, 0.05),
            (0.08, 0.05),
        ],
        12,
        color,
    );
    let green = |way: Vec3| {
        shade(
            [0.08, 0.24, 0.08, 1.0],
            0.9 + 0.35 * (way.x.atan2(way.z) * 8.0).sin(),
        )
    };
    it.ball(at(0.0, 0.16, 0.0), at(0.08, 0.18, 0.08), 16, &green);
    for (x, y, high) in [(0.055, 0.17, 0.08), (-0.052, 0.19, 0.065)] {
        it.bar(
            at(x * 0.5, y - 0.01, 0.0),
            at(x, y, 0.0),
            0.012,
            6,
            green(Vec3::X),
        );
        it.ball(at(x, y + 0.02, 0.0), at(0.032, high, 0.032), 9, &green);
    }
    it.ball(at(0.0, 0.255, 0.0), at(0.03, 0.022, 0.03), 6, &|_| {
        [0.7, 0.12, 0.3, 1.0]
    });
}

pub(crate) fn fish_tank(it: &mut Solid, color: Color) {
    it.bevelled(at(0.0, 0.02, 0.0), at(0.62, 0.04, 0.32), 0.006, color);
    it.bevelled(at(0.0, 0.41, 0.0), at(0.62, 0.035, 0.32), 0.006, color);
    it.block(
        at(0.0, 0.21, 0.01),
        at(0.59, 0.36, 0.27),
        [0.1, 0.36, 0.46, 1.0],
    );
    it.block(
        at(0.0, 0.055, -0.012),
        at(0.6, 0.035, 0.28),
        [0.6, 0.5, 0.32, 1.0],
    );
    // What swims shows on the pane, the front and the back alike.
    for (x, y, tone) in [
        (-0.17, 0.27, [0.9, 0.32, 0.04, 1.0]),
        (0.06, 0.18, [0.9, 0.32, 0.04, 1.0]),
        (0.19, 0.3, [0.85, 0.75, 0.1, 1.0]),
    ] {
        it.ball(at(x, y, -0.128), at(0.075, 0.038, 0.014), 8, &|way| {
            if way.x.abs() < 0.2 { WHITE } else { tone }
        });
        it.placed(
            at(x + 0.044, y, -0.128),
            Quat::from_axis_angle(Vec3::Z, 0.785),
            |it| {
                it.block(Vec3::ZERO, at(0.024, 0.024, 0.006), tone);
            },
        );
    }
    for (x, high) in [(-0.25, 0.22), (-0.22, 0.15), (0.12, 0.13), (0.25, 0.2)] {
        it.turned(
            (at(x, 0.06, -0.128), Vec3::Y),
            &[(0.0, 0.004), (high * 0.5, 0.012), (high, 0.002)],
            5,
            LEAF,
        );
    }
}
