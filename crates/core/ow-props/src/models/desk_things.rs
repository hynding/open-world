//! What lies on desks and sideboards.

use super::bits::{
    BLUE, BRASS, COCOA, CREAM, CRUST, DARK, GREEN, LEAF, PANE, RED, YELLOW, at_each, gay, settle,
    turned, turns, upright,
};
use super::fits::{boxes, cans, labels, orbs, rings, rods};
use super::parts::{PINK, strewn};
use super::{STEEL, WHITE, at};
use crate::solid::{Color, Solid, shade};
use ow_math::Vec3;

/// An open notebook, a pen and a mug.
pub(crate) fn notebook_and_mug(it: &mut Solid, color: Color) {
    for side in [-1.0_f32, 1.0] {
        boxes(it, WHITE, &[[side * 0.08, 0.004, 0.0, 0.15, 0.008, 0.21]]);
    }
    boxes(it, color, &[[0.0, 0.0, 0.0, 0.33, 0.004, 0.23]]);
    for level in 0..6_u8 {
        boxes(
            it,
            color,
            &[
                [
                    0.08,
                    0.012,
                    -0.07 + f32::from(level) * 0.028,
                    0.12,
                    0.0006,
                    0.003,
                ],
                [
                    -0.08,
                    0.012,
                    -0.07 + f32::from(level) * 0.028,
                    0.12,
                    0.0006,
                    0.003,
                ],
            ],
        );
    }
    rods(it, 0.004, RED, &[[0.05, 0.018, -0.05, 0.14, 0.018, 0.06]]);
    upright(
        it,
        at(0.25, 0.0, 0.05),
        &[(0.0, 0.035), (0.09, 0.04), (0.09, 0.034), (0.07, 0.033)],
        12,
        WHITE,
    );
    rings(it, Vec3::Z, (0.025, 0.006), WHITE, &[[0.3, 0.045, 0.05]]);
}

/// A pot of pens and scissors.
pub(crate) fn pens_in_a_pot(it: &mut Solid, color: Color) {
    upright(
        it,
        at(0.0, 0.0, 0.0),
        &[(0.0, 0.038), (0.1, 0.04), (0.1, 0.035), (0.02, 0.034)],
        12,
        color,
    );
    for (sin, cos, number) in turns(7) {
        rods(
            it,
            0.004,
            gay(number),
            &[[
                sin * 0.015,
                0.01,
                cos * 0.015,
                sin * 0.034,
                0.17 + f32::from(number % 3) * 0.02,
                cos * 0.034,
            ]],
        );
    }
    boxes(it, CREAM, &[[0.1, 0.0, 0.0, 0.08, 0.04, 0.08]]);
    boxes(it, YELLOW, &[[0.1, 0.04, 0.0, 0.075, 0.004, 0.075]]);
}

/// Letters nobody has opened yet.
pub(crate) fn pile_of_post(it: &mut Solid, _color: Color) {
    for number in 0..6_u8 {
        let (a, b) = strewn(number);
        turned(
            it,
            at(a * 0.06 - 0.03, 0.003 + f32::from(number) * 0.005, b * 0.05),
            (Vec3::Y, a - 0.5),
            |it| {
                boxes(
                    it,
                    if number % 3 == 1 {
                        shade(CRUST, 1.2)
                    } else {
                        WHITE
                    },
                    &[[0.0, 0.0, 0.0, 0.22, 0.004, 0.11]],
                );
                boxes(
                    it,
                    gay(number),
                    &[[0.085, 0.004, 0.035, 0.025, 0.001, 0.028]],
                );
                boxes(
                    it,
                    DARK,
                    &[
                        [-0.01, 0.004, -0.01, 0.08, 0.0008, 0.004],
                        [-0.01, 0.004, -0.025, 0.06, 0.0008, 0.004],
                    ],
                );
            },
        );
    }
}

/// A dish with keys and coins.
pub(crate) fn bowl_of_keys(it: &mut Solid, color: Color) {
    upright(
        it,
        at(0.0, 0.0, 0.0),
        &[
            (0.0, 0.05),
            (0.015, 0.09),
            (0.04, 0.11),
            (0.04, 0.1),
            (0.02, 0.08),
        ],
        14,
        color,
    );
    rings(it, Vec3::Y, (0.02, 0.004), STEEL, &[[0.02, 0.035, 0.01]]);
    for (a, b) in [(0.06_f32, 0.03_f32), (-0.02, 0.05), (0.03, -0.05)] {
        boxes(
            it,
            BRASS,
            &[[0.02 + a * 0.6, 0.036, 0.01 + b * 0.6, 0.05, 0.004, 0.012]],
        );
    }
    for (way, _) in at_each(5) {
        cans(
            it,
            BRASS,
            &[[way.x * 0.05, 0.028, way.z * 0.05, 0.012, 0.003]],
        );
    }
    boxes(it, RED, &[[-0.045, 0.03, -0.03, 0.04, 0.015, 0.025]]);
}

/// Three small framed pictures of a family.
pub(crate) fn framed_family(it: &mut Solid, color: Color) {
    for (x, z, high, turn) in [
        (-0.14_f32, 0.0_f32, 0.2_f32, 0.25_f32),
        (0.02, 0.04, 0.26, 0.0),
        (0.18, -0.01, 0.17, -0.3),
    ] {
        turned(it, at(x, 0.0, z), (Vec3::Y, turn), |it| {
            turned(it, Vec3::ZERO, (Vec3::X, 0.18), |it| {
                boxes(it, color, &[[0.0, 0.0, 0.0, high * 0.8, high, 0.012]]);
                labels(
                    it,
                    shade(BLUE, 2.5),
                    &[[0.0, high * 0.5, -0.0075, high * 0.6, high * 0.76]],
                );
                for side in [-0.15_f32, 0.15] {
                    orbs(
                        it,
                        CRUST,
                        &[[
                            side * high,
                            high * 0.52,
                            -0.009,
                            high * 0.16,
                            high * 0.18,
                            0.006,
                        ]],
                    );
                    boxes(
                        it,
                        if side < 0.0 { RED } else { GREEN },
                        &[[
                            side * high,
                            high * 0.14,
                            -0.01,
                            high * 0.24,
                            high * 0.28,
                            0.003,
                        ]],
                    );
                }
            })
        });
    }
    settle(it);
}

/// A book left open with glasses on it.
pub(crate) fn reading_glasses_on_book(it: &mut Solid, color: Color) {
    boxes(it, color, &[[0.0, 0.0, 0.0, 0.32, 0.006, 0.23]]);
    for side in [-1.0_f32, 1.0] {
        for a in 0..3_u8 {
            boxes(
                it,
                CREAM,
                &[[
                    side * (0.078 - f32::from(a) * 0.004),
                    0.006 + f32::from(a) * 0.008,
                    0.0,
                    0.15 - f32::from(a) * 0.008,
                    0.008,
                    0.22,
                ]],
            );
        }
        for level in 0..7_u8 {
            boxes(
                it,
                shade(DARK, 3.0),
                &[[
                    side * 0.074,
                    0.0302,
                    -0.08 + f32::from(level) * 0.025,
                    0.11,
                    0.0006,
                    0.004,
                ]],
            );
        }
    }
    rings(
        it,
        Vec3::Y,
        (0.024, 0.003),
        DARK,
        &[[0.03, 0.04, 0.0], [-0.03, 0.04, 0.0]],
    );
    rods(it, 0.003, DARK, &[[-0.008, 0.042, 0.0, 0.008, 0.042, 0.0]]);
    rods(
        it,
        0.003,
        DARK,
        &[
            [0.054, 0.04, 0.0, 0.05, 0.036, 0.12],
            [-0.054, 0.04, 0.0, -0.05, 0.036, 0.12],
        ],
    );
}

/// Sunflowers in a jug.
pub(crate) fn vase_of_sunflowers(it: &mut Solid, color: Color) {
    upright(
        it,
        at(0.0, 0.0, 0.0),
        &[
            (0.0, 0.05),
            (0.08, 0.075),
            (0.16, 0.05),
            (0.2, 0.06),
            (0.2, 0.05),
        ],
        14,
        color,
    );
    for (sin, cos, number) in turns(5) {
        let (x, y, z) = (sin * 0.11, 0.34 + f32::from(number % 3) * 0.05, cos * 0.1);
        rods(it, 0.005, shade(LEAF, 1.4), &[[0.0, 0.15, 0.0, x, y, z]]);
        it.turned(
            (at(x, y, z), at(sin * 0.7, 0.35, cos * 0.7 - 0.3)),
            &[(0.0, 0.035), (0.006, 0.075), (0.012, 0.035)],
            10,
            YELLOW,
        );
        it.turned(
            (at(x, y, z), at(sin * 0.7, 0.35, cos * 0.7 - 0.3)),
            &[(0.01, 0.036), (0.018, 0.03)],
            8,
            COCOA,
        );
    }
}

/// Shells from the beach in a dish.
pub(crate) fn small_sea_shells_dish(it: &mut Solid, color: Color) {
    upright(
        it,
        at(0.0, 0.0, 0.0),
        &[
            (0.0, 0.05),
            (0.01, 0.1),
            (0.03, 0.12),
            (0.03, 0.11),
            (0.012, 0.09),
        ],
        14,
        PANE,
    );
    for (way, piece) in at_each(10) {
        it.turned(
            (at(way.x * 0.07, 0.015, way.z * 0.07), at(way.z, 0.8, way.x)),
            &[(0.0, 0.022), (0.012, 0.018), (0.04, 0.002)],
            7,
            [color, shade(PINK, 1.5), WHITE][usize::from(piece % 3)],
        );
    }
}

/// A newspaper folded on the table.
pub(crate) fn folded_newspaper(it: &mut Solid, color: Color) {
    boxes(it, color, &[[0.0, 0.0, 0.0, 0.3, 0.014, 0.2]]);
    boxes(it, DARK, &[[0.0, 0.014, 0.075, 0.24, 0.0008, 0.025]]);
    boxes(
        it,
        shade(DARK, 4.0),
        &[[-0.07, 0.014, 0.0, 0.11, 0.0008, 0.09]],
    );
    for level in 0..5_u8 {
        boxes(
            it,
            shade(DARK, 3.0),
            &[[
                0.07,
                0.014,
                -0.075 + f32::from(level) * 0.026,
                0.11,
                0.0008,
                0.01,
            ]],
        );
    }
    boxes(
        it,
        shade(color, 0.9),
        &[[0.0, 0.0, -0.005, 0.304, 0.012, 0.2]],
    );
}
