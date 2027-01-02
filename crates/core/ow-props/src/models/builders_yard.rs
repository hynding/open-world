//! What builders use besides machines.

use super::bits::{
    BLUE, BRASS, CONCRETE, CRUST, DARK, EARTH, ORANGE, PANE, RED, YELLOW, corners, each, settle,
    turned, turns, two_sided, upright,
};
use super::fits::{boxes, cans, labels, orbs, plain, rods, wheels};
use super::parts::WARNING;
use super::{IRON, STEEL, WHITE, WOOD, at};
use crate::solid::{Color, Solid, shade};
use ow_math::Vec3;

/// A pump on a trailer that pushes concrete up.
pub(crate) fn pump_for_concrete(it: &mut Solid, color: Color) {
    it.bevelled(at(0.0, 1.0, 0.3), at(1.3, 0.9, 2.2), 0.08, color);
    boxes(it, IRON, &[[0.0, 0.5, 0.1, 1.1, 0.14, 3.2]]);
    wheels(
        it,
        (0.34, 0.22),
        STEEL,
        &[[0.7, 0.34, 0.5], [-0.7, 0.34, 0.5]],
    );
    two_sided(
        it,
        &[
            at(-0.75, 1.25, -1.9),
            at(0.75, 1.25, -1.9),
            at(0.45, 0.6, -1.6),
            at(-0.45, 0.6, -1.6),
        ],
        shade(color, 0.8),
    );
    two_sided(
        it,
        &[
            at(-0.75, 1.25, -0.9),
            at(0.75, 1.25, -0.9),
            at(0.45, 0.6, -1.2),
            at(-0.45, 0.6, -1.2),
        ],
        shade(color, 0.8),
    );
    two_sided(
        it,
        &[
            at(-0.75, 1.25, -1.9),
            at(-0.75, 1.25, -0.9),
            at(-0.45, 0.6, -1.2),
            at(-0.45, 0.6, -1.6),
        ],
        shade(color, 0.8),
    );
    two_sided(
        it,
        &[
            at(0.75, 1.25, -1.9),
            at(0.75, 1.25, -0.9),
            at(0.45, 0.6, -1.2),
            at(0.45, 0.6, -1.6),
        ],
        shade(color, 0.8),
    );
    boxes(
        it,
        shade(CONCRETE, 0.7),
        &[[0.0, 1.05, -1.4, 1.2, 0.03, 0.8]],
    );
    it.pipe(
        &[
            at(0.0, 0.7, -1.1),
            at(0.0, 0.45, -0.6),
            at(0.9, 0.45, -0.6),
            at(1.3, 0.15, -0.8),
            at(1.6, 0.12, -1.8),
        ],
        0.1,
        6,
        STEEL,
    );
    rods(it, 0.05, IRON, &[[0.0, 0.55, 1.7, 0.0, 0.45, 2.5]]);
    for level in 0..4_u8 {
        boxes(
            it,
            DARK,
            &[
                [0.655, 0.9 + f32::from(level) * 0.12, 0.6, 0.01, 0.05, 1.0],
                [-0.655, 0.9 + f32::from(level) * 0.12, 0.6, 0.01, 0.05, 1.0],
            ],
        );
    }
    settle(it);
}

/// Yellow boards held up to pour a wall.
pub(crate) fn shutters_for_concrete(it: &mut Solid, color: Color) {
    for z in [-0.18_f32, 0.18] {
        for (x, _, number) in each(3, 1) {
            boxes(
                it,
                shade(color, 0.9 + f32::from(number) * 0.08),
                &[[x * 1.0, 0.0, z, 0.98, 2.2, 0.04]],
            );
        }
        for level in 0..3_u8 {
            boxes(
                it,
                shade(WOOD, 0.7),
                &[[0.0, 0.3 + f32::from(level) * 0.75, z * 1.6, 3.1, 0.1, 0.08]],
            );
        }
    }
    boxes(it, CONCRETE, &[[0.0, 0.0, 0.0, 2.9, 1.5, 0.3]]);
    for (x, _, _) in each(3, 1) {
        rods(
            it,
            0.035,
            STEEL,
            &[[x * 1.0, 1.7, 0.32, x * 1.0, 0.05, 1.4]],
        );
        boxes(it, IRON, &[[x * 1.0, 0.0, 1.45, 0.2, 0.03, 0.2]]);
        for level in 0..2_u8 {
            rods(
                it,
                0.015,
                STEEL,
                &[[
                    x * 1.0 + 0.3,
                    0.5 + f32::from(level) * 0.85,
                    -0.4,
                    x * 1.0 + 0.3,
                    0.5 + f32::from(level) * 0.85,
                    0.4,
                ]],
            );
        }
    }
    for (x, _, _) in each(12, 1) {
        rods(
            it,
            0.012,
            shade(CRUST, 0.7),
            &[[x * 0.24, 1.4, 0.0, x * 0.24, 2.7, 0.0]],
        );
    }
    settle(it);
}

/// A tall cage of steel bars for a pillar.
pub(crate) fn cage_of_steel_bars(it: &mut Solid, color: Color) {
    for (x, z, _) in each(3, 3) {
        if x != 0.0 || z != 0.0 {
            rods(
                it,
                0.022,
                color,
                &[[x * 0.22, 0.0, z * 0.22, x * 0.22, 3.4, z * 0.22]],
            );
        }
    }
    for ring in 0..13_u8 {
        let y = 0.15 + f32::from(ring) * 0.25;
        rods(
            it,
            0.012,
            shade(color, 1.2),
            &[
                [-0.25, y, 0.25, 0.25, y, 0.25],
                [-0.25, y, -0.25, 0.25, y, -0.25],
            ],
        );
        rods(
            it,
            0.012,
            shade(color, 1.2),
            &[
                [0.25, y, -0.25, 0.25, y, 0.25],
                [-0.25, y, -0.25, -0.25, y, 0.25],
            ],
        );
    }
    boxes(it, CONCRETE, &[[0.0, 0.0, 0.0, 1.0, 0.2, 1.0]]);
    for (x, z) in corners(0.23, 0.23) {
        cans(it, ORANGE, &[[x, 3.38, z, 0.04, 0.05]]);
    }
}

/// A wall of bricks that is half built, with a line.
pub(crate) fn wall_half_built(it: &mut Solid, color: Color) {
    for row in 0..9_u8 {
        let count = if row < 5 { 10 } else { 15 - row };
        for number in 0..count {
            let x = f32::from(number) * 0.25 - 1.25 + f32::from(row % 2) * 0.125;
            plain(
                it,
                shade(color, 0.8 + f32::from((number * 3 + row) % 5) * 0.1),
                &[[x, f32::from(row) * 0.085, 0.0, 0.235, 0.075, 0.12]],
            );
        }
    }
    boxes(it, CONCRETE, &[[0.0, 0.0, 0.0, 2.7, 0.03, 0.3]]);
    plain(
        it,
        shade(CONCRETE, 0.8),
        &[[-0.1, 0.03, 0.005, 2.3, 0.39, 0.1]],
    );
    cans(
        it,
        WOOD,
        &[[1.45, 0.0, 0.0, 0.03, 1.1], [-1.45, 0.0, 0.0, 0.03, 1.1]],
    );
    rods(it, 0.004, WHITE, &[[-1.45, 0.8, -0.08, 1.45, 0.8, -0.08]]);
    boxes(it, WOOD, &[[0.8, 0.0, -0.6, 0.5, 0.04, 0.5]]);
    orbs(it, CONCRETE, &[[0.8, 0.08, -0.6, 0.4, 0.12, 0.36]]);
    two_sided(
        it,
        &[
            at(0.9, 0.16, -0.65),
            at(1.05, 0.15, -0.55),
            at(1.08, 0.16, -0.7),
        ],
        STEEL,
    );
    rods(it, 0.015, WOOD, &[[0.9, 0.17, -0.65, 0.78, 0.2, -0.72]]);
    for (x, _, number) in each(3, 1) {
        plain(
            it,
            color,
            &[[
                -0.7 + x * 0.14,
                0.0,
                -0.55,
                0.12,
                0.08 + f32::from(number) * 0.08,
                0.24,
            ]],
        );
    }
    settle(it);
}

/// Steel walls that keep a trench open.
pub(crate) fn box_that_holds_a_trench(it: &mut Solid, color: Color) {
    boxes(
        it,
        color,
        &[
            [0.6, 0.0, 0.0, 0.1, 2.0, 3.0],
            [-0.6, 0.0, 0.0, 0.1, 2.0, 3.0],
        ],
    );
    for side in [-1.0_f32, 1.0] {
        for line in 0..5_u8 {
            boxes(
                it,
                shade(color, 0.8),
                &[[
                    side * 0.66,
                    f32::from(line) * 0.42 + 0.1,
                    0.0,
                    0.05,
                    0.08,
                    3.0,
                ]],
            );
        }
    }
    for z in [-1.2_f32, 1.2] {
        for y in [0.6_f32, 1.6] {
            it.bar(at(-0.6, y, z), at(0.6, y, z), 0.07, 9, WARNING);
        }
    }
    rods(
        it,
        0.02,
        WARNING,
        &[
            [0.2, 0.0, 0.9, 0.2, 2.6, 0.9],
            [-0.2, 0.0, 0.9, -0.2, 2.6, 0.9],
        ],
    );
    for rung in 0..8_u8 {
        rods(
            it,
            0.014,
            WARNING,
            &[[
                -0.2,
                0.2 + f32::from(rung) * 0.3,
                0.9,
                0.2,
                0.2 + f32::from(rung) * 0.3,
                0.9,
            ]],
        );
    }
    boxes(
        it,
        shade(EARTH, 1.6),
        &[
            [1.05, 0.0, 0.0, 0.7, 0.35, 3.0],
            [-1.05, 0.0, 0.0, 0.7, 0.35, 3.0],
        ],
    );
}

/// An instrument on three legs that measures land.
pub(crate) fn glass_that_measures(it: &mut Solid, color: Color) {
    for (sin, cos, _) in turns(3) {
        rods(
            it,
            0.024,
            color,
            &[[sin * 0.06, 1.3, cos * 0.06, sin * 0.5, 0.0, cos * 0.5]],
        );
        rods(
            it,
            0.012,
            IRON,
            &[[sin * 0.03, 1.28, cos * 0.03, sin * 0.3, 0.6, cos * 0.3]],
        );
    }
    cans(it, IRON, &[[0.0, 1.28, 0.0, 0.1, 0.04]]);
    boxes(it, color, &[[0.0, 1.33, 0.0, 0.22, 0.06, 0.18]]);
    boxes(
        it,
        color,
        &[
            [0.09, 1.39, 0.0, 0.04, 0.22, 0.12],
            [-0.09, 1.39, 0.0, 0.04, 0.22, 0.12],
        ],
    );
    it.turned(
        (at(0.0, 1.52, 0.12), -Vec3::Z),
        &[(0.0, 0.03), (0.06, 0.05), (0.2, 0.055), (0.26, 0.05)],
        12,
        DARK,
    );
    cans(it, color, &[[0.0, 1.61, 0.0, 0.05, 0.03]]);
    rods(it, 0.015, WHITE, &[[0.7, 0.0, -0.3, 0.7, 1.7, -0.3]]);
    for level in 0..5_u8 {
        cans(
            it,
            RED,
            &[[0.7, 0.2 + f32::from(level) * 0.3, -0.3, 0.018, 0.15]],
        );
    }
    settle(it);
}

/// A welding set with two bottles on a cart.
pub(crate) fn welder_and_bottles(it: &mut Solid, color: Color) {
    boxes(it, IRON, &[[0.0, 0.14, 0.0, 0.7, 0.04, 0.5]]);
    wheels(
        it,
        (0.14, 0.06),
        STEEL,
        &[[0.36, 0.14, 0.2], [-0.36, 0.14, 0.2]],
    );
    rods(
        it,
        0.02,
        IRON,
        &[
            [0.3, 0.16, 0.25, 0.3, 1.15, 0.35],
            [-0.3, 0.16, 0.25, -0.3, 1.15, 0.35],
        ],
    );
    rods(it, 0.02, IRON, &[[-0.3, 1.15, 0.35, 0.3, 1.15, 0.35]]);
    upright(
        it,
        at(-0.15, 0.18, 0.05),
        &[(0.0, 0.11), (0.95, 0.11), (1.08, 0.05), (1.15, 0.04)],
        12,
        color,
    );
    upright(
        it,
        at(0.14, 0.18, 0.05),
        &[(0.0, 0.11), (0.8, 0.11), (0.92, 0.05), (1.0, 0.04)],
        12,
        RED,
    );
    cans(
        it,
        BRASS,
        &[
            [-0.15, 1.33, 0.05, 0.03, 0.08],
            [0.14, 1.18, 0.05, 0.03, 0.08],
        ],
    );
    it.pipe(
        &[
            at(0.14, 1.22, 0.02),
            at(0.3, 1.0, -0.25),
            at(0.45, 0.4, -0.5),
            at(0.6, 0.03, -0.6),
        ],
        0.01,
        6,
        RED,
    );
    it.pipe(
        &[
            at(-0.15, 1.36, 0.02),
            at(0.2, 1.0, -0.3),
            at(0.4, 0.42, -0.55),
            at(0.6, 0.03, -0.64),
        ],
        0.01,
        6,
        BLUE,
    );
    rods(it, 0.012, BRASS, &[[0.6, 0.03, -0.62, 0.85, 0.05, -0.7]]);
    it.bevelled(at(-0.15, 0.3, -0.3), at(0.28, 0.34, 0.1), 0.05, DARK);
    labels(it, YELLOW, &[[-0.15, 0.38, -0.353, 0.14, 0.07]]);
    settle(it);
}

/// New doors and windows that lean on a frame.
pub(crate) fn doors_and_windows_waiting(it: &mut Solid, color: Color) {
    boxes(
        it,
        WOOD,
        &[
            [1.1, 0.0, 0.35, 0.09, 1.6, 0.09],
            [-1.1, 0.0, 0.35, 0.09, 1.6, 0.09],
        ],
    );
    boxes(it, WOOD, &[[0.0, 1.5, 0.35, 2.3, 0.09, 0.09]]);
    boxes(
        it,
        WOOD,
        &[
            [1.1, 0.0, 0.0, 0.09, 0.09, 1.2],
            [-1.1, 0.0, 0.0, 0.09, 0.09, 1.2],
        ],
    );
    for number in 0..3_u8 {
        let z = -0.3 + f32::from(number) * 0.11;
        turned(it, at(-0.55, 0.09, z), (Vec3::X, 0.16), |it| {
            boxes(
                it,
                if number == 0 { color } else { CRUST },
                &[[0.0, 0.0, 0.0, 0.82, 2.0, 0.045]],
            );
            if number == 0 {
                for (x, y, _) in each(2, 2) {
                    labels(
                        it,
                        shade(color, 0.8),
                        &[[x * 0.36, 1.0 + y * 0.9, -0.026, 0.28, 0.7]],
                    );
                }
                orbs(it, BRASS, &[[0.33, 1.0, -0.05, 0.06, 0.06, 0.06]]);
            }
        });
        turned(it, at(0.55, 0.09, z), (Vec3::X, 0.16), |it| {
            boxes(it, WHITE, &[[0.0, 0.0, 0.0, 1.0, 1.2, 0.05]]);
            if number == 0 {
                labels(it, shade(PANE, 0.7), &[[0.0, 0.6, -0.028, 0.88, 1.08]]);
                labels(
                    it,
                    WHITE,
                    &[[0.0, 0.6, -0.031, 0.05, 1.1], [0.0, 0.6, -0.031, 0.9, 0.05]],
                );
                labels(
                    it,
                    RED,
                    &[
                        [0.25, 0.9, -0.032, 0.2, 0.03],
                        [-0.25, 0.3, -0.032, 0.2, 0.03],
                    ],
                );
            }
        });
    }
    settle(it);
}

/// Planks over a ditch with rails on both sides.
pub(crate) fn bridge_of_planks(it: &mut Solid, color: Color) {
    boxes(it, EARTH, &[[0.0, 0.0, 0.0, 1.9, 0.03, 0.8]]);
    boxes(
        it,
        shade(EARTH, 2.0),
        &[
            [0.0, 0.0, 0.9, 1.9, 0.16, 1.0],
            [0.0, 0.0, -0.9, 1.9, 0.16, 1.0],
        ],
    );
    for (x, _, number) in each(5, 1) {
        boxes(
            it,
            shade(color, 0.85 + f32::from(number * 2 % 3) * 0.12),
            &[[x * 0.24, 0.17, 0.0, 0.22, 0.05, 2.6]],
        );
    }
    for (x, z) in corners(0.63, 1.15) {
        boxes(it, shade(color, 0.9), &[[x, 0.1, z, 0.07, 1.1, 0.07]]);
    }
    boxes(
        it,
        shade(color, 0.9),
        &[
            [0.63, 1.1, 0.0, 0.07, 0.07, 2.5],
            [-0.63, 1.1, 0.0, 0.07, 0.07, 2.5],
            [0.63, 0.65, 0.0, 0.05, 0.07, 2.4],
            [-0.63, 0.65, 0.0, 0.05, 0.07, 2.4],
        ],
    );
    boxes(
        it,
        WARNING,
        &[
            [0.67, 0.66, 0.0, 0.01, 0.05, 0.6],
            [-0.67, 0.66, 0.0, 0.01, 0.05, 0.6],
        ],
    );
}
