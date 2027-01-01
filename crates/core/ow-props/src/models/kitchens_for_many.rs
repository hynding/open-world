//! What large kitchens cook with.

use super::bits::{
    BLUE, CREAM, CRUST, DARK, GREEN, ORANGE, RED, YELLOW, each, gay, settle, upright,
};
use super::fits::{boxes, cans, labels, orbs, rings, rods};
use super::{IRON, STEEL, WHITE, at};
use crate::glow::GLOW;
use crate::solid::{Color, Solid, shade};
use ow_math::Vec3;

/// A deep fryer with two baskets.
pub(crate) fn deep_fryer(it: &mut Solid, color: Color) {
    boxes(it, color, &[[0.0, 0.1, 0.0, 0.8, 0.75, 0.75]]);
    boxes(
        it,
        IRON,
        &[
            [0.34, 0.0, 0.3, 0.06, 0.1, 0.06],
            [-0.34, 0.0, 0.3, 0.06, 0.1, 0.06],
            [0.34, 0.0, -0.3, 0.06, 0.1, 0.06],
            [-0.34, 0.0, -0.3, 0.06, 0.1, 0.06],
        ],
    );
    boxes(it, color, &[[0.0, 0.85, 0.33, 0.8, 0.35, 0.08]]);
    for x in [-0.19_f32, 0.19] {
        boxes(it, shade(color, 1.2), &[[x, 0.85, -0.05, 0.36, 0.03, 0.6]]);
        boxes(it, shade(CRUST, 0.6), &[[x, 0.87, -0.05, 0.3, 0.015, 0.54]]);
        boxes(
            it,
            shade(STEEL, 0.6),
            &[[x, 0.885, -0.08, 0.24, 0.05, 0.36]],
        );
        for (a, b, piece) in each(4, 5) {
            boxes(
                it,
                shade(YELLOW, 0.8 + f32::from(piece % 3) * 0.15),
                &[[
                    x + a * 0.055,
                    0.92 + f32::from(piece % 2) * 0.02,
                    b * 0.065 - 0.08,
                    0.016,
                    0.016,
                    0.09,
                ]],
            );
        }
        rods(it, 0.01, STEEL, &[[x, 0.93, -0.26, x, 1.0, -0.52]]);
        rods(it, 0.014, DARK, &[[x, 0.985, -0.47, x, 1.03, -0.6]]);
        boxes(
            it,
            shade(color, 0.85),
            &[[x, 0.16, -0.38, 0.36, 0.55, 0.02]],
        );
        boxes(it, STEEL, &[[x + 0.12, 0.5, -0.395, 0.03, 0.14, 0.02]]);
        cans(it, RED, &[[x, 0.74, -0.38, 0.025, 0.03]]);
    }
}

/// A large cooker with six flames.
pub(crate) fn large_cooker(it: &mut Solid, color: Color) {
    boxes(it, color, &[[0.0, 0.12, 0.0, 1.2, 0.76, 0.8]]);
    boxes(
        it,
        IRON,
        &[
            [0.52, 0.0, 0.33, 0.06, 0.12, 0.06],
            [-0.52, 0.0, 0.33, 0.06, 0.12, 0.06],
            [0.52, 0.0, -0.33, 0.06, 0.12, 0.06],
            [-0.52, 0.0, -0.33, 0.06, 0.12, 0.06],
        ],
    );
    boxes(it, DARK, &[[0.0, 0.88, 0.0, 1.16, 0.03, 0.76]]);
    for (x, z, number) in each(3, 2) {
        let (x, z) = (x * 0.38, z * 0.36);
        cans(it, IRON, &[[x, 0.9, z, 0.07, 0.03]]);
        upright(
            it,
            at(x, 0.93, z),
            &[(0.0, 0.1), (0.012, 0.085)],
            12,
            shade(BLUE, 3.0),
        );
        rods(
            it,
            0.01,
            IRON,
            &[
                [x - 0.16, 0.95, z, x + 0.16, 0.95, z],
                [x, 0.95, z - 0.16, x, 0.95, z + 0.16],
            ],
        );
        cans(it, shade(color, 1.2), &[[x * 0.95, 0.8, -0.41, 0.03, 0.03]]);
        if number == 0 {
            upright(
                it,
                at(x, 0.96, z),
                &[(0.0, 0.13), (0.24, 0.13), (0.25, 0.1)],
                14,
                STEEL,
            );
        }
        if number == 4 {
            upright(
                it,
                at(x, 0.96, z),
                &[(0.0, 0.1), (0.05, 0.15), (0.05, 0.13), (0.01, 0.09)],
                14,
                IRON,
            );
        }
        if number == 2 {
            upright(
                it,
                at(x, 0.96, z),
                &[(0.0, 0.1), (0.1, 0.14), (0.1, 0.12), (0.08, 0.12)],
                14,
                CRUST,
            );
        }
    }
    boxes(
        it,
        shade(color, 0.85),
        &[
            [-0.25, 0.2, -0.41, 0.6, 0.5, 0.03],
            [0.34, 0.2, -0.41, 0.46, 0.5, 0.03],
        ],
    );
    boxes(it, DARK, &[[-0.25, 0.35, -0.43, 0.4, 0.2, 0.01]]);
    rods(
        it,
        0.016,
        STEEL,
        &[
            [-0.5, 0.66, -0.45, 0.0, 0.66, -0.45],
            [0.15, 0.66, -0.45, 0.53, 0.66, -0.45],
        ],
    );
    boxes(
        it,
        color,
        &[
            [0.0, 0.88, 0.38, 1.2, 0.6, 0.05],
            [0.0, 1.46, 0.28, 1.2, 0.03, 0.25],
        ],
    );
    for (x, _, number) in each(4, 1) {
        cans(
            it,
            STEEL,
            &[[x * 0.24, 1.49, 0.28, 0.08, 0.06 + f32::from(number) * 0.02]],
        );
    }
}

/// A shelf where dishes wait under warm lamps.
pub(crate) fn heat_lamp_pass(it: &mut Solid, color: Color) {
    boxes(
        it,
        color,
        &[
            [0.8, 0.0, 0.22, 0.05, 0.9, 0.05],
            [-0.8, 0.0, 0.22, 0.05, 0.9, 0.05],
            [0.8, 0.0, -0.22, 0.05, 0.9, 0.05],
            [-0.8, 0.0, -0.22, 0.05, 0.9, 0.05],
        ],
    );
    boxes(
        it,
        color,
        &[
            [0.0, 0.88, 0.0, 1.7, 0.05, 0.5],
            [0.0, 0.3, 0.0, 1.64, 0.03, 0.46],
        ],
    );
    boxes(
        it,
        color,
        &[
            [0.8, 0.93, 0.12, 0.04, 0.65, 0.04],
            [-0.8, 0.93, 0.12, 0.04, 0.65, 0.04],
        ],
    );
    boxes(it, color, &[[0.0, 1.56, 0.0, 1.7, 0.05, 0.4]]);
    for x in [-0.5_f32, 0.0, 0.5] {
        rods(it, 0.008, DARK, &[[x, 1.56, 0.0, x, 1.4, 0.0]]);
        upright(
            it,
            at(x, 1.28, 0.0),
            &[(0.0, 0.11), (0.07, 0.08), (0.13, 0.03)],
            14,
            RED,
        );
        cans(it, GLOW, &[[x, 1.275, 0.0, 0.06, 0.03]]);
        cans(it, WHITE, &[[x, 0.93, 0.0, 0.14, 0.015]]);
        orbs(it, CRUST, &[[x - 0.04, 0.965, 0.0, 0.1, 0.05, 0.08]]);
        orbs(
            it,
            shade(GREEN, 1.6),
            &[[x + 0.05, 0.96, 0.03, 0.07, 0.04, 0.07]],
        );
        orbs(it, YELLOW, &[[x + 0.03, 0.96, -0.05, 0.07, 0.04, 0.06]]);
    }
    for (x, _, _) in each(6, 1) {
        boxes(it, WHITE, &[[x * 0.22, 1.5, -0.21, 0.07, 0.1, 0.004]]);
    }
    rods(it, 0.006, STEEL, &[[-0.8, 1.6, -0.21, 0.8, 1.6, -0.21]]);
    for (x, _, number) in each(4, 1) {
        cans(
            it,
            WHITE,
            &[[x * 0.36, 0.33, 0.0, 0.14, 0.04 + f32::from(number) * 0.04]],
        );
    }
}

/// Pots and pans hung from a frame.
pub(crate) fn hanging_pots(it: &mut Solid, color: Color) {
    boxes(
        it,
        IRON,
        &[
            [0.7, 0.0, 0.2, 0.05, 2.0, 0.05],
            [-0.7, 0.0, 0.2, 0.05, 2.0, 0.05],
        ],
    );
    boxes(
        it,
        IRON,
        &[
            [0.7, 0.0, 0.1, 0.05, 0.04, 0.6],
            [-0.7, 0.0, 0.1, 0.05, 0.04, 0.6],
        ],
    );
    rods(
        it,
        0.018,
        IRON,
        &[
            [-0.7, 2.0, 0.2, 0.7, 2.0, 0.2],
            [-0.7, 2.0, -0.2, 0.7, 2.0, -0.2],
        ],
    );
    rods(
        it,
        0.018,
        IRON,
        &[
            [0.7, 2.0, -0.2, 0.7, 2.0, 0.2],
            [-0.7, 2.0, -0.2, -0.7, 2.0, 0.2],
        ],
    );
    rods(it, 0.018, IRON, &[[-0.7, 1.3, 0.2, 0.7, 1.3, 0.2]]);
    for (x, _, number) in each(5, 1) {
        let (x, size) = (x * 0.26, 0.1 + f32::from(number % 3) * 0.025);
        it.turned(
            (at(x, 1.72 - size, -0.2), -Vec3::Z),
            &[
                (0.0, size),
                (0.02, size * 1.05),
                (0.07, size * 1.1),
                (0.07, size),
                (0.02, size * 0.9),
            ],
            14,
            if number % 2 == 0 { color } else { IRON },
        );
        rods(it, 0.01, IRON, &[[x, 1.72, -0.2, x, 1.98, -0.2]]);
    }
    for (x, _, number) in each(4, 1) {
        let x = x * 0.32;
        upright(
            it,
            at(x, 0.97, 0.2),
            &[(0.0, 0.11), (0.18, 0.12), (0.18, 0.1), (0.03, 0.09)],
            14,
            if number % 2 == 0 { STEEL } else { color },
        );
        rods(
            it,
            0.008,
            IRON,
            &[
                [x - 0.1, 1.14, 0.2, x, 1.3, 0.2],
                [x + 0.1, 1.14, 0.2, x, 1.3, 0.2],
            ],
        );
    }
}

/// A tall mixer for dough.
pub(crate) fn dough_mixer(it: &mut Solid, color: Color) {
    boxes(it, color, &[[0.0, 0.0, 0.1, 0.6, 0.14, 0.8]]);
    it.bevelled(at(0.0, 0.7, 0.34), at(0.36, 1.2, 0.3), 0.05, color);
    it.bevelled(at(0.0, 1.35, 0.05), at(0.4, 0.34, 0.86), 0.08, color);
    cans(it, STEEL, &[[0.0, 1.08, -0.15, 0.07, 0.12]]);
    upright(
        it,
        at(0.0, 0.45, -0.15),
        &[
            (0.0, 0.12),
            (0.08, 0.22),
            (0.4, 0.27),
            (0.42, 0.28),
            (0.42, 0.25),
            (0.2, 0.23),
        ],
        18,
        STEEL,
    );
    upright(
        it,
        at(0.0, 0.68, -0.15),
        &[(0.0, 0.22), (0.08, 0.2), (0.13, 0.1)],
        16,
        CREAM,
    );
    it.pipe(
        &[
            at(0.0, 1.1, -0.15),
            at(0.12, 1.0, -0.15),
            at(0.1, 0.8, -0.12),
            at(0.0, 0.72, -0.15),
        ],
        0.018,
        6,
        STEEL,
    );
    boxes(
        it,
        color,
        &[
            [0.28, 0.78, 0.02, 0.05, 0.06, 0.5],
            [-0.28, 0.78, 0.02, 0.05, 0.06, 0.5],
        ],
    );
    boxes(it, DARK, &[[0.2, 1.3, -0.05, 0.02, 0.14, 0.2]]);
    cans(it, RED, &[[0.215, 1.38, -0.1, 0.025, 0.03]]);
    cans(it, shade(GREEN, 2.0), &[[0.215, 1.38, 0.0, 0.025, 0.03]]);
    rings(it, Vec3::X, (0.1, 0.012), STEEL, &[[0.24, 0.6, 0.3]]);
}

/// A steel table for chopping.
pub(crate) fn preparing_table(it: &mut Solid, color: Color) {
    boxes(
        it,
        color,
        &[
            [0.78, 0.0, 0.31, 0.05, 0.9, 0.05],
            [-0.78, 0.0, 0.31, 0.05, 0.9, 0.05],
            [0.78, 0.0, -0.31, 0.05, 0.9, 0.05],
            [-0.78, 0.0, -0.31, 0.05, 0.9, 0.05],
        ],
    );
    boxes(
        it,
        color,
        &[
            [0.0, 0.88, 0.0, 1.7, 0.05, 0.75],
            [0.0, 0.25, 0.0, 1.6, 0.03, 0.66],
        ],
    );
    boxes(it, shade(color, 1.2), &[[0.0, 0.93, 0.36, 1.7, 0.1, 0.02]]);
    boxes(it, WHITE, &[[-0.35, 0.93, -0.05, 0.5, 0.03, 0.34]]);
    boxes(it, RED, &[[0.7, 0.93, 0.0, 0.02, 0.03, 0.02]]);
    for (x, z, number) in each(4, 2) {
        orbs(
            it,
            if number % 2 == 0 {
                shade(RED, 1.3)
            } else {
                shade(GREEN, 1.6)
            },
            &[[x * 0.09 - 0.35, 0.99, z * 0.1 - 0.05, 0.07, 0.05, 0.07]],
        );
    }
    boxes(it, STEEL, &[[-0.05, 0.935, -0.05, 0.03, 0.01, 0.22]]);
    boxes(it, DARK, &[[-0.05, 0.935, -0.22, 0.03, 0.02, 0.12]]);
    for (x, _, number) in each(4, 1) {
        boxes(it, STEEL, &[[0.4 + x * 0.16, 0.93, 0.15, 0.15, 0.1, 0.26]]);
        boxes(
            it,
            shade(gay(number), 1.1),
            &[[0.4 + x * 0.16, 1.02, 0.15, 0.13, 0.02, 0.24]],
        );
    }
    for (x, _, number) in each(4, 1) {
        boxes(
            it,
            if number % 2 == 0 { WHITE } else { CREAM },
            &[[
                x * 0.38,
                0.28,
                0.0,
                0.32,
                0.2 + f32::from(number % 3) * 0.06,
                0.4,
            ]],
        );
    }
    upright(
        it,
        at(0.5, 0.93, -0.2),
        &[(0.0, 0.08), (0.1, 0.15), (0.1, 0.135), (0.02, 0.07)],
        14,
        STEEL,
    );
}

/// Three sinks in a row for dishes.
pub(crate) fn three_sinks(it: &mut Solid, color: Color) {
    boxes(
        it,
        IRON,
        &[
            [1.0, 0.0, 0.26, 0.05, 0.55, 0.05],
            [-1.0, 0.0, 0.26, 0.05, 0.55, 0.05],
            [1.0, 0.0, -0.26, 0.05, 0.55, 0.05],
            [-1.0, 0.0, -0.26, 0.05, 0.55, 0.05],
        ],
    );
    for (x, _, number) in each(3, 1) {
        let x = x * 0.48;
        boxes(it, color, &[[x, 0.5, 0.0, 0.46, 0.03, 0.6]]);
        boxes(
            it,
            color,
            &[
                [x, 0.5, 0.29, 0.48, 0.4, 0.03],
                [x, 0.5, -0.29, 0.48, 0.4, 0.03],
            ],
        );
        boxes(
            it,
            color,
            &[
                [x - 0.23, 0.5, 0.0, 0.025, 0.4, 0.6],
                [x + 0.23, 0.5, 0.0, 0.025, 0.4, 0.6],
            ],
        );
        boxes(
            it,
            if number == 0 { WHITE } else { shade(BLUE, 3.5) },
            &[[x, 0.78, 0.0, 0.43, 0.02, 0.55]],
        );
        for (a, b, piece) in each(4, 4) {
            if number > 0 {
                continue;
            }
            orbs(
                it,
                WHITE,
                &[[
                    a * 0.09 + x,
                    0.81,
                    b * 0.11,
                    0.1 + f32::from(piece % 3) * 0.02,
                    0.07,
                    0.1,
                ]],
            );
        }
    }
    boxes(
        it,
        color,
        &[
            [0.97, 0.88, 0.0, 0.5, 0.03, 0.64],
            [-0.97, 0.88, 0.0, 0.5, 0.03, 0.64],
        ],
    );
    boxes(it, color, &[[0.0, 0.88, 0.33, 2.44, 0.3, 0.03]]);
    it.pipe(
        &[
            at(-0.1, 0.95, 0.3),
            at(-0.1, 1.5, 0.3),
            at(-0.1, 1.62, 0.2),
            at(-0.1, 1.55, 0.05),
            at(-0.1, 1.25, 0.0),
        ],
        0.018,
        6,
        STEEL,
    );
    cans(it, DARK, &[[-0.1, 1.15, 0.0, 0.03, 0.12]]);
    it.pipe(
        &[
            at(0.25, 1.0, 0.3),
            at(0.25, 1.15, 0.25),
            at(0.25, 1.15, 0.05),
        ],
        0.014,
        6,
        STEEL,
    );
    for (x, _, _) in each(5, 1) {
        it.turned(
            (at(0.97 + x * 0.07, 1.03, 0.0), Vec3::X),
            &[(0.0, 0.12), (0.012, 0.12)],
            14,
            WHITE,
        );
    }
    boxes(
        it,
        shade(GREEN, 2.0),
        &[[-0.9, 0.91, 0.1, 0.12, 0.04, 0.08]],
    );
    upright(
        it,
        at(-1.08, 0.91, 0.15),
        &[(0.0, 0.035), (0.16, 0.035), (0.2, 0.012), (0.24, 0.012)],
        10,
        YELLOW,
    );
    settle(it);
}

/// Meat that turns beside the fire.
pub(crate) fn meat_spit(it: &mut Solid, color: Color) {
    boxes(it, STEEL, &[[0.0, 0.0, 0.0, 0.75, 0.85, 0.7]]);
    boxes(it, shade(STEEL, 1.2), &[[0.0, 0.85, 0.0, 0.8, 0.04, 0.75]]);
    boxes(it, shade(STEEL, 0.7), &[[0.0, 0.89, 0.28, 0.6, 1.05, 0.08]]);
    for level in 0..4_u8 {
        boxes(
            it,
            IRON,
            &[[0.0, 0.98 + f32::from(level) * 0.22, 0.235, 0.5, 0.16, 0.02]],
        );
        boxes(
            it,
            shade(ORANGE, 1.4),
            &[[0.0, 1.0 + f32::from(level) * 0.22, 0.222, 0.42, 0.11, 0.015]],
        );
    }
    boxes(it, STEEL, &[[0.0, 1.9, 0.05, 0.6, 0.04, 0.5]]);
    cans(it, STEEL, &[[0.0, 0.89, -0.06, 0.22, 0.03]]);
    cans(it, STEEL, &[[0.0, 0.9, -0.06, 0.016, 1.0]]);
    for level in 0..11_u8 {
        let (low, grown) = (
            0.96 + f32::from(level) * 0.068,
            0.1 + f32::from(level) * 0.009,
        );
        upright(
            it,
            at(f32::from(level % 2) * 0.008, low, -0.06),
            &[(0.0, grown), (0.035, grown + 0.02), (0.07, grown)],
            13,
            shade(color, 0.8 + f32::from(level % 3) * 0.22),
        );
    }
    orbs(it, shade(RED, 1.3), &[[0.0, 1.76, -0.06, 0.1, 0.09, 0.1]]);
    boxes(it, DARK, &[[0.3, 0.895, -0.28, 0.03, 0.02, 0.14]]);
    boxes(it, STEEL, &[[0.3, 0.895, -0.05, 0.035, 0.008, 0.3]]);
    boxes(it, DARK, &[[-0.3, 0.89, -0.2, 0.12, 0.06, 0.12]]);
}

/// A tall oven with trays of bread.
pub(crate) fn bread_oven(it: &mut Solid, color: Color) {
    boxes(it, color, &[[0.0, 0.08, 0.05, 1.0, 1.85, 0.85]]);
    boxes(it, IRON, &[[0.0, 0.0, 0.05, 0.94, 0.08, 0.78]]);
    boxes(it, DARK, &[[-0.08, 0.3, -0.385, 0.62, 1.25, 0.02]]);
    for level in 0..6_u8 {
        let y = 0.36 + f32::from(level) * 0.19;
        boxes(it, STEEL, &[[-0.08, y, -0.4, 0.58, 0.012, 0.02]]);
        for (x, _, number) in each(4, 1) {
            orbs(
                it,
                shade(CRUST, 1.1 + f32::from(number % 2) * 0.3),
                &[[x * 0.14 - 0.08, y + 0.05, -0.4, 0.13, 0.08, 0.05]],
            );
        }
    }
    boxes(
        it,
        shade(color, 1.2),
        &[
            [-0.08, 0.24, -0.42, 0.74, 0.06, 0.03],
            [-0.08, 1.55, -0.42, 0.74, 0.06, 0.03],
            [-0.43, 0.3, -0.42, 0.05, 1.25, 0.03],
            [0.27, 0.3, -0.42, 0.05, 1.25, 0.03],
        ],
    );
    rods(it, 0.018, STEEL, &[[0.27, 0.7, -0.47, 0.27, 1.2, -0.47]]);
    boxes(it, DARK, &[[0.4, 1.15, -0.38, 0.13, 0.5, 0.03]]);
    labels(it, shade(ORANGE, 1.3), &[[0.4, 1.55, -0.397, 0.09, 0.05]]);
    cans(it, RED, &[[0.4, 1.35, -0.41, 0.025, 0.03]]);
    cans(it, STEEL, &[[0.4, 1.25, -0.41, 0.025, 0.03]]);
    boxes(it, shade(color, 0.9), &[[0.0, 1.93, 0.0, 0.5, 0.12, 0.5]]);
}
