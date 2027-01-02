//! What is tied to a roof or stands on it for work.

use super::bits::{
    BLUE, CLAY, CREAM, DARK, GREEN, ORANGE, SAND, YELLOW, each, settle, turned, two_sided, upright,
};
use super::fits::{boxes, cans, pegs, plain, rods};
use super::parts::{COPPER, words};
use super::{IRON, STEEL, WHITE, at};
use crate::solid::{Color, Solid, shade};
use ow_math::Vec3;
use std::f32::consts::{FRAC_PI_2, PI};

/// A mattress tied to a roof.
pub(crate) fn mattress_on_a_roof(it: &mut Solid, color: Color) {
    it.bevelled(at(0.0, 0.14, 0.0), at(1.38, 0.24, 1.95), 0.07, color);
    plain(
        it,
        shade(color, 0.75),
        &[
            [0.0, 0.235, 0.62, 1.38, 0.012, 0.012],
            [0.0, 0.235, -0.62, 1.38, 0.012, 0.012],
            [0.0, 0.235, 0.2, 1.38, 0.012, 0.012],
            [0.0, 0.235, -0.2, 1.38, 0.012, 0.012],
        ],
    );
    settle(it);
    plain(it, BLUE, &[[0.0, 0.125, 0.0, 1.386, 0.02, 1.9]]);
    plain(
        it,
        ORANGE,
        &[
            [0.0, 0.262, 0.42, 1.34, 0.006, 0.03],
            [0.0, 0.262, -0.42, 1.34, 0.006, 0.03],
        ],
    );
    plain(
        it,
        ORANGE,
        &[
            [0.695, 0.02, 0.42, 0.006, 0.23, 0.03],
            [-0.695, 0.02, 0.42, 0.006, 0.23, 0.03],
            [0.695, 0.02, -0.42, 0.006, 0.23, 0.03],
            [-0.695, 0.02, -0.42, 0.006, 0.23, 0.03],
        ],
    );
}

/// Rolled carpets on a roof.
pub(crate) fn carpets_on_a_roof(it: &mut Solid, color: Color) {
    boxes(
        it,
        DARK,
        &[
            [0.0, 0.0, 0.5, 1.05, 0.08, 0.1],
            [0.0, 0.0, -0.5, 1.05, 0.08, 0.1],
        ],
    );
    for (x, y, long, tint) in [
        (-0.34_f32, 0.19_f32, 2.3_f32, color),
        (-0.09, 0.19, 2.1, BLUE),
        (0.16, 0.19, 2.4, SAND),
        (-0.2, 0.39, 2.2, GREEN),
        (0.05, 0.39, 2.0, shade(color, 1.4)),
    ] {
        turned(it, at(x, y, 0.0), (Vec3::X, FRAC_PI_2), |it| {
            upright(
                it,
                at(0.0, -long * 0.5, 0.0),
                &[(0.0, 0.05), (0.0, 0.115), (long, 0.115), (long, 0.05)],
                12,
                tint,
            );
            upright(
                it,
                at(0.0, -long * 0.5 - 0.003, 0.0),
                &[
                    (0.0, 0.085),
                    (0.005, 0.09),
                    (long, 0.09),
                    (long + 0.006, 0.085),
                ],
                10,
                shade(tint, 0.55),
            );
            upright(
                it,
                at(0.0, -long * 0.3, 0.0),
                &[(0.0, 0.117), (0.03, 0.117)],
                12,
                CREAM,
            );
        });
    }
    rods(
        it,
        0.008,
        DARK,
        &[
            [-0.55, 0.08, 0.5, -0.3, 0.5, 0.5],
            [-0.55, 0.08, -0.5, -0.3, 0.5, -0.5],
            [-0.3, 0.5, 0.5, 0.13, 0.5, 0.5],
            [-0.3, 0.5, -0.5, 0.13, 0.5, -0.5],
            [0.13, 0.5, 0.5, 0.55, 0.08, 0.5],
            [0.13, 0.5, -0.5, 0.55, 0.08, -0.5],
        ],
    );
}

/// The lit sign of a pizza driver.
pub(crate) fn pizza_sign_on_a_roof(it: &mut Solid, color: Color) {
    boxes(it, DARK, &[[0.0, 0.0, 0.0, 0.8, 0.05, 0.26]]);
    two_sided(
        it,
        &[
            at(-0.4, 0.05, -0.13),
            at(0.4, 0.05, -0.13),
            at(0.3, 0.4, -0.03),
            at(-0.3, 0.4, -0.03),
        ],
        color,
    );
    two_sided(
        it,
        &[
            at(-0.4, 0.05, 0.13),
            at(-0.3, 0.4, 0.03),
            at(0.3, 0.4, 0.03),
            at(0.4, 0.05, 0.13),
        ],
        color,
    );
    two_sided(
        it,
        &[
            at(-0.4, 0.05, -0.13),
            at(-0.3, 0.4, -0.03),
            at(-0.3, 0.4, 0.03),
            at(-0.4, 0.05, 0.13),
        ],
        shade(color, 0.8),
    );
    two_sided(
        it,
        &[
            at(0.4, 0.05, -0.13),
            at(0.4, 0.05, 0.13),
            at(0.3, 0.4, 0.03),
            at(0.3, 0.4, -0.03),
        ],
        shade(color, 0.8),
    );
    boxes(it, color, &[[0.0, 0.39, 0.0, 0.6, 0.02, 0.07]]);
    for turn in [0.0, PI] {
        turned(it, at(0.0, 0.0, 0.0), (Vec3::Y, turn), |it| {
            turned(it, at(0.0, 0.2, -0.094), (Vec3::X, 0.278), |it| {
                words(it, at(0.0, 0.0, 0.0), 0.15, "PIZZA", WHITE);
            });
        });
    }
    plain(it, YELLOW, &[[0.0, 0.405, 0.0, 0.5, 0.02, 0.05]]);
}

/// The sign of a driving school.
pub(crate) fn driving_school_sign(it: &mut Solid, color: Color) {
    boxes(
        it,
        DARK,
        &[
            [0.34, 0.0, 0.0, 0.1, 0.05, 0.16],
            [-0.34, 0.0, 0.0, 0.1, 0.05, 0.16],
        ],
    );
    boxes(it, color, &[[0.0, 0.05, 0.0, 0.92, 0.26, 0.09]]);
    boxes(
        it,
        DARK,
        &[
            [0.0, 0.05, 0.0, 0.94, 0.025, 0.1],
            [0.0, 0.3, 0.0, 0.94, 0.025, 0.1],
        ],
    );
    for turn in [0.0, PI] {
        turned(it, Vec3::ZERO, (Vec3::Y, turn), |it| {
            words(it, at(0.0, 0.235, -0.05), 0.065, "DRIVING", DARK);
            words(it, at(0.0, 0.13, -0.05), 0.065, "SCHOOL", DARK);
        });
    }
}

/// Ladders on the rack of a van.
pub(crate) fn ladders_on_a_rack(it: &mut Solid, color: Color) {
    for z in [-1.1_f32, 0.0, 1.1] {
        boxes(it, IRON, &[[0.0, 0.14, z, 1.5, 0.04, 0.05]]);
        boxes(
            it,
            IRON,
            &[
                [0.7, 0.0, z, 0.05, 0.24, 0.05],
                [-0.7, 0.0, z, 0.05, 0.24, 0.05],
            ],
        );
    }
    rods(
        it,
        0.018,
        IRON,
        &[
            [0.7, 0.24, -1.15, 0.7, 0.24, 1.15],
            [-0.7, 0.24, -1.15, -0.7, 0.24, 1.15],
        ],
    );
    boxes(
        it,
        color,
        &[
            [0.1, 0.18, 0.0, 0.025, 0.08, 2.9],
            [-0.1, 0.18, 0.0, 0.025, 0.08, 2.9],
        ],
    );
    boxes(it, color, &[[-0.48, 0.18, 0.1, 0.025, 0.08, 2.9]]);
    for step in 0..10_u8 {
        let z = f32::from(step) * 0.29 - 1.3;
        rods(
            it,
            0.014,
            STEEL,
            &[
                [-0.1, 0.22, z, 0.1, 0.22, z],
                [-0.48, 0.22, z + 0.1, -0.1, 0.22, z + 0.1],
            ],
        );
    }
    boxes(
        it,
        STEEL,
        &[
            [0.34, 0.18, -0.1, 0.025, 0.07, 2.5],
            [-0.34, 0.18, -0.1, 0.025, 0.07, 2.5],
        ],
    );
    boxes(it, STEEL, &[[0.58, 0.18, -0.1, 0.025, 0.07, 2.5]]);
    for step in 0..9_u8 {
        let z = f32::from(step) * 0.28 - 1.2;
        rods(
            it,
            0.014,
            shade(STEEL, 0.8),
            &[[0.34, 0.215, z, 0.58, 0.215, z]],
        );
    }
    boxes(
        it,
        ORANGE,
        &[
            [0.0, 0.262, 1.1, 1.3, 0.006, 0.035],
            [0.0, 0.262, -1.1, 1.3, 0.006, 0.035],
        ],
    );
}

/// Pipes and rods on the rack of a van.
pub(crate) fn pipes_on_a_rack(it: &mut Solid, color: Color) {
    for z in [-1.1_f32, 0.0, 1.1] {
        boxes(it, IRON, &[[0.0, 0.14, z, 1.5, 0.04, 0.05]]);
        boxes(
            it,
            IRON,
            &[
                [0.7, 0.0, z, 0.05, 0.24, 0.05],
                [-0.7, 0.0, z, 0.05, 0.24, 0.05],
            ],
        );
    }
    turned(it, at(-0.48, 0.29, 0.0), (Vec3::X, FRAC_PI_2), |it| {
        upright(it, at(0.0, -1.5, 0.0), &[(0.0, 0.1), (3.0, 0.1)], 12, color);
        upright(
            it,
            at(0.0, -1.53, 0.0),
            &[(0.0, 0.09), (0.01, 0.11), (0.1, 0.11)],
            12,
            DARK,
        );
        upright(
            it,
            at(0.0, 1.43, 0.0),
            &[(0.0, 0.11), (0.09, 0.11), (0.1, 0.09)],
            12,
            DARK,
        );
    });
    for (x, y, number) in each(5, 2) {
        let tint = if number % 3 == 0 {
            COPPER
        } else if number % 3 == 1 {
            STEEL
        } else {
            shade(color, 0.8)
        };
        rods(
            it,
            0.027,
            tint,
            &[[
                x * 0.07 - 0.02,
                0.215 + y * 0.055,
                -1.35 + f32::from(number) * 0.02,
                x * 0.07 - 0.02,
                0.215 + y * 0.055,
                1.3,
            ]],
        );
    }
    for step in 0..4_u8 {
        let x = f32::from(step) * 0.09 + 0.32;
        rods(
            it,
            0.04,
            shade(CLAY, 0.9),
            &[[x, 0.225, -1.2, x, 0.225, 1.25]],
        );
    }
    boxes(
        it,
        ORANGE,
        &[
            [0.1, 0.31, 0.75, 1.1, 0.008, 0.035],
            [0.1, 0.31, -0.75, 1.1, 0.008, 0.035],
        ],
    );
}

/// The cooling machine of a truck.
pub(crate) fn cooler_over_a_cab(it: &mut Solid, color: Color) {
    it.bevelled(at(0.0, 0.4, 0.08), at(1.75, 0.8, 0.46), 0.1, color);
    plain(
        it,
        DARK,
        &[
            [0.5, 0.22, -0.155, 0.5, 0.34, 0.03],
            [-0.5, 0.22, -0.155, 0.5, 0.34, 0.03],
        ],
    );
    for row in 0..6_u8 {
        let y = 0.25 + f32::from(row) * 0.05;
        plain(
            it,
            shade(color, 0.6),
            &[
                [0.5, y, -0.175, 0.48, 0.014, 0.02],
                [-0.5, y, -0.175, 0.48, 0.014, 0.02],
            ],
        );
    }
    boxes(it, BLUE, &[[0.0, 0.6, -0.154, 1.3, 0.05, 0.012]]);
    words(it, at(0.0, 0.42, -0.157), 0.1, "COLD", BLUE);
    cans(
        it,
        STEEL,
        &[[0.5, 0.78, 0.1, 0.15, 0.05], [-0.5, 0.78, 0.1, 0.15, 0.05]],
    );
    pegs(
        it,
        DARK,
        &[
            [0.5, 0.825, 0.1, 0.11, 0.01],
            [-0.5, 0.825, 0.1, 0.11, 0.01],
        ],
    );
    boxes(
        it,
        STEEL,
        &[
            [0.7, 0.0, 0.1, 0.08, 0.05, 0.4],
            [-0.7, 0.0, 0.1, 0.08, 0.05, 0.4],
        ],
    );
}
