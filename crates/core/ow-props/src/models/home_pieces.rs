//! More furniture of homes.

use super::bits::{
    BASIN, BLUE, BRASS, COCOA, CREAM, CRUST, DARK, EARTH, GREEN, LEAF, LINEN, ORANGE, PANE, RED,
    SAND, blades, each, gay, leaf, settle, turns, two_sided, upright,
};
use super::fits::{
    boxes, cans, drawers, hoops, orbs, packets, pegs, plain, rings, rods, shelving, wheels,
};
use super::parts::{SAGE, crown, strewn};
use super::{STEEL, WHITE, WOOD, at};
use crate::solid::{Color, Solid, shade};
use ow_math::Vec3;

/// A chest with a cushion on it.
pub(crate) fn chest_at_the_foot_of_a_bed(it: &mut Solid, color: Color) {
    boxes(it, color, &[[0.0, 0.06, 0.0, 1.1, 0.36, 0.44]]);
    boxes(
        it,
        shade(color, 0.7),
        &[
            [0.48, 0.0, 0.16, 0.06, 0.06, 0.06],
            [-0.48, 0.0, 0.16, 0.06, 0.06, 0.06],
            [0.48, 0.0, -0.16, 0.06, 0.06, 0.06],
            [-0.48, 0.0, -0.16, 0.06, 0.06, 0.06],
        ],
    );
    it.bevelled(at(0.0, 0.47, 0.0), at(1.06, 0.1, 0.42), 0.04, LINEN);
    boxes(
        it,
        BRASS,
        &[
            [0.36, 0.06, -0.223, 0.04, 0.36, 0.006],
            [-0.36, 0.06, -0.223, 0.04, 0.36, 0.006],
        ],
    );
    boxes(it, BRASS, &[[0.0, 0.3, -0.225, 0.08, 0.1, 0.012]]);
    it.bevelled(at(0.3, 0.57, 0.02), at(0.4, 0.1, 0.34), 0.04, SAGE);
}

/// A tall cupboard with a ladder.
pub(crate) fn tall_cupboard_of_books(it: &mut Solid, color: Color) {
    shelving(it, (1.5, 2.1, 0.34), 6, color);
    for level in 0..5_u8 {
        packets(
            it,
            (-0.7, 0.1 + f32::from(level % 2) * 0.3),
            (0.07 + f32::from(level) * 0.4, -0.02),
            (0.3, 0.22),
            (13, 3),
        );
        if level % 2 == 0 {
            upright(
                it,
                at(0.45, 0.07 + f32::from(level) * 0.4, -0.02),
                &[(0.0, 0.05), (0.1, 0.09), (0.2, 0.03), (0.24, 0.04)],
                9,
                gay(level),
            );
        } else {
            boxes(
                it,
                CREAM,
                &[[0.56, 0.07 + f32::from(level) * 0.4, 0.0, 0.2, 0.18, 0.04]],
            );
        }
    }
    rods(
        it,
        0.016,
        shade(WOOD, 1.5),
        &[
            [-0.5, 0.0, -0.42, -0.5, 1.9, -0.2],
            [-0.2, 0.0, -0.42, -0.2, 1.9, -0.2],
        ],
    );
    for step in 0..7_u8 {
        rods(
            it,
            0.012,
            shade(WOOD, 1.5),
            &[[
                -0.5,
                0.22 + f32::from(step) * 0.24,
                -0.395 + f32::from(step) * 0.028,
                -0.2,
                0.22 + f32::from(step) * 0.24,
                -0.395 + f32::from(step) * 0.028,
            ]],
        );
    }
    rods(it, 0.01, BRASS, &[[-0.74, 1.9, -0.2, 0.74, 1.9, -0.2]]);
}

/// A low cupboard with records and a player.
pub(crate) fn corner_for_a_record_player(it: &mut Solid, color: Color) {
    boxes(
        it,
        color,
        &[
            [0.0, 0.14, 0.16, 1.2, 0.44, 0.03],
            [0.0, 0.12, 0.0, 1.2, 0.03, 0.38],
            [0.0, 0.56, 0.0, 1.2, 0.03, 0.38],
        ],
    );
    boxes(
        it,
        color,
        &[
            [0.585, 0.14, 0.0, 0.03, 0.42, 0.38],
            [-0.585, 0.14, 0.0, 0.03, 0.42, 0.38],
        ],
    );
    boxes(it, color, &[[0.0, 0.14, 0.0, 0.02, 0.42, 0.36]]);
    boxes(
        it,
        shade(color, 0.7),
        &[
            [0.5, 0.0, 0.14, 0.04, 0.12, 0.04],
            [-0.5, 0.0, 0.14, 0.04, 0.12, 0.04],
            [0.5, 0.0, -0.14, 0.04, 0.12, 0.04],
            [-0.5, 0.0, -0.14, 0.04, 0.12, 0.04],
        ],
    );
    packets(it, (-0.55, -0.03), (0.15, -0.01), (0.36, 0.3), (16, 2));
    packets(it, (0.03, 0.45), (0.15, -0.01), (0.36, 0.3), (12, 5));
    boxes(it, shade(WOOD, 1.4), &[[-0.3, 0.59, 0.0, 0.42, 0.1, 0.32]]);
    cans(it, DARK, &[[-0.34, 0.69, 0.0, 0.14, 0.01]]);
    cans(it, RED, &[[-0.34, 0.7, 0.0, 0.045, 0.004]]);
    rods(it, 0.006, STEEL, &[[-0.14, 0.72, 0.1, -0.24, 0.71, -0.03]]);
    boxes(it, shade(DARK, 3.0), &[[0.35, 0.59, 0.02, 0.2, 0.32, 0.22]]);
    it.turned(
        (at(0.35, 0.69, -0.085), -Vec3::Z),
        &[(0.0, 0.07), (0.01, 0.065)],
        13,
        DARK,
    );
    it.turned(
        (at(0.35, 0.83, -0.085), -Vec3::Z),
        &[(0.0, 0.035), (0.01, 0.03)],
        11,
        DARK,
    );
}

/// A small table with a puzzle half done.
pub(crate) fn table_for_a_puzzle(it: &mut Solid, color: Color) {
    upright(
        it,
        at(0.0, 0.52, 0.0),
        &[(0.0, 0.4), (0.04, 0.4)],
        20,
        color,
    );
    cans(it, shade(color, 0.8), &[[0.0, 0.03, 0.0, 0.04, 0.5]]);
    for (sin, cos, _) in turns(3) {
        rods(
            it,
            0.025,
            shade(color, 0.8),
            &[[0.0, 0.08, 0.0, sin * 0.3, 0.02, cos * 0.3]],
        );
    }
    for (x, z, number) in each(8, 6) {
        if number % 11 < 8 && number != 20 {
            plain(
                it,
                [PANE, GREEN, SAGE, PANE, CREAM][usize::from(number / 8 % 5)],
                &[[x * 0.05, 0.561, z * 0.05, 0.046, 0.006, 0.046]],
            );
        }
    }
    for number in 0..8_u8 {
        let (a, b) = strewn(number);
        let turn = a * 6.0;
        plain(
            it,
            gay(number),
            &[[
                turn.sin() * 0.3,
                0.561,
                turn.cos() * (0.25 + b * 0.06),
                0.04,
                0.006,
                0.04,
            ]],
        );
    }
}

/// A chair with a heap of clothes on it.
pub(crate) fn chair_heaped_with_clothes(it: &mut Solid, color: Color) {
    boxes(it, color, &[[0.0, 0.42, 0.0, 0.44, 0.05, 0.44]]);
    boxes(
        it,
        color,
        &[
            [0.18, 0.0, 0.18, 0.05, 0.42, 0.05],
            [-0.18, 0.0, 0.18, 0.05, 0.42, 0.05],
            [0.18, 0.0, -0.18, 0.05, 0.42, 0.05],
            [-0.18, 0.0, -0.18, 0.05, 0.42, 0.05],
        ],
    );
    boxes(
        it,
        color,
        &[
            [0.18, 0.47, 0.2, 0.05, 0.5, 0.04],
            [-0.18, 0.47, 0.2, 0.05, 0.5, 0.04],
        ],
    );
    boxes(
        it,
        color,
        &[
            [0.0, 0.86, 0.2, 0.42, 0.1, 0.04],
            [0.0, 0.66, 0.2, 0.36, 0.06, 0.03],
        ],
    );
    for number in 0..6_u8 {
        let (a, b) = strewn(number);
        it.bevelled(
            at(
                a * 0.16 - 0.08,
                0.5 + f32::from(number) * 0.055,
                b * 0.12 - 0.06,
            ),
            at(0.38 - f32::from(number) * 0.03, 0.09, 0.34),
            0.035,
            gay(number),
        );
    }
    two_sided(
        it,
        &[
            at(-0.2, 0.97, 0.17),
            at(0.1, 0.97, 0.17),
            at(0.12, 0.6, 0.14),
            at(-0.2, 0.55, 0.14),
        ],
        BLUE,
    );
    two_sided(
        it,
        &[
            at(-0.2, 0.97, 0.23),
            at(0.1, 0.97, 0.23),
            at(0.12, 0.5, 0.26),
            at(-0.2, 0.45, 0.26),
        ],
        BLUE,
    );
    two_sided(
        it,
        &[
            at(0.1, 0.52, -0.22),
            at(0.2, 0.52, -0.22),
            at(0.22, 0.16, -0.25),
            at(0.12, 0.2, -0.25),
        ],
        RED,
    );
}

/// A glass cabinet with small treasures.
pub(crate) fn cabinet_of_curiosities(it: &mut Solid, color: Color) {
    shelving(it, (0.8, 1.7, 0.34), 5, color);
    boxes(it, color, &[[0.0, 1.7, 0.0, 0.86, 0.06, 0.4]]);
    for level in 0..4_u8 {
        let y = 0.07 + f32::from(level) * 0.4;
        for (x, _, number) in each(3, 1) {
            let x = x * 0.24;
            if (number + level) % 4 == 0 {
                upright(
                    it,
                    at(x, y, 0.0),
                    &[(0.0, 0.04), (0.08, 0.07), (0.17, 0.025), (0.19, 0.035)],
                    9,
                    gay(number + level),
                );
            } else if (number + level) % 4 == 1 {
                orbs(it, CREAM, &[[x, y + 0.06, 0.0, 0.14, 0.12, 0.1]]);
                orbs(
                    it,
                    DARK,
                    &[
                        [x - 0.025, y + 0.07, -0.045, 0.025, 0.03, 0.02],
                        [x + 0.025, y + 0.07, -0.045, 0.025, 0.03, 0.02],
                    ],
                );
            } else if (number + level) % 4 == 2 {
                boxes(it, gay(level), &[[x, y, 0.0, 0.15, 0.2, 0.03]]);
                plain(it, CREAM, &[[x, y + 0.03, -0.017, 0.11, 0.14, 0.003]]);
            } else {
                cans(it, BRASS, &[[x, y, 0.0, 0.05, 0.02]]);
                hoops(it, Vec3::Z, (0.05, 0.007), BRASS, &[[x, y + 0.08, 0.0]]);
                orbs(it, BLUE, &[[x, y + 0.08, 0.0, 0.07, 0.07, 0.07]]);
            }
        }
    }
    boxes(
        it,
        PANE,
        &[
            [0.33, 0.05, -0.18, 0.008, 1.6, 0.006],
            [-0.33, 0.05, -0.18, 0.008, 1.6, 0.006],
        ],
    );
    boxes(it, BRASS, &[[0.02, 0.85, -0.19, 0.012, 0.08, 0.02]]);
}

/// A table to iron and sew at.
pub(crate) fn folding_table_with_a_machine(it: &mut Solid, color: Color) {
    boxes(it, color, &[[0.0, 0.72, 0.0, 1.2, 0.04, 0.54]]);
    rods(
        it,
        0.014,
        STEEL,
        &[
            [0.5, 0.0, 0.22, 0.46, 0.72, 0.18],
            [-0.5, 0.0, 0.22, -0.46, 0.72, 0.18],
            [0.5, 0.0, -0.22, 0.46, 0.72, -0.18],
            [-0.5, 0.0, -0.22, -0.46, 0.72, -0.18],
        ],
    );
    boxes(it, CREAM, &[[-0.3, 0.76, 0.02, 0.36, 0.07, 0.16]]);
    boxes(
        it,
        CREAM,
        &[
            [-0.16, 0.83, 0.02, 0.08, 0.2, 0.12],
            [-0.3, 0.98, 0.02, 0.36, 0.09, 0.11],
        ],
    );
    boxes(it, CREAM, &[[-0.44, 0.9, 0.02, 0.08, 0.1, 0.1]]);
    rods(it, 0.004, STEEL, &[[-0.44, 0.9, 0.0, -0.44, 0.83, 0.0]]);
    cans(it, RED, &[[-0.2, 1.07, 0.02, 0.016, 0.05]]);
    rings(it, Vec3::X, (0.05, 0.01), DARK, &[[-0.11, 0.96, 0.02]]);
    two_sided(
        it,
        &[
            at(-0.58, 0.765, -0.2),
            at(-0.2, 0.765, -0.24),
            at(-0.3, 0.842, 0.0),
            at(-0.5, 0.842, 0.0),
        ],
        BLUE,
    );
    two_sided(
        it,
        &[
            at(-0.58, 0.765, -0.2),
            at(-0.2, 0.765, -0.24),
            at(-0.18, 0.4, -0.3),
            at(-0.56, 0.36, -0.28),
        ],
        BLUE,
    );
    boxes(it, STEEL, &[[0.35, 0.76, -0.05, 0.12, 0.03, 0.24]]);
    boxes(it, BLUE, &[[0.35, 0.79, -0.03, 0.1, 0.06, 0.18]]);
    boxes(it, DARK, &[[0.35, 0.88, -0.03, 0.03, 0.03, 0.16]]);
    for level in 0..3_u8 {
        it.bevelled(
            at(0.06, 0.78 + f32::from(level) * 0.045, 0.06),
            at(0.24, 0.045, 0.26),
            0.015,
            gay(level + 1),
        );
    }
}

/// A trough of plants for a room.
pub(crate) fn bath_of_plants(it: &mut Solid, color: Color) {
    boxes(it, color, &[[0.0, 0.22, 0.0, 1.1, 0.26, 0.3]]);
    boxes(
        it,
        WOOD,
        &[
            [0.48, 0.0, 0.1, 0.05, 0.22, 0.05],
            [-0.48, 0.0, 0.1, 0.05, 0.22, 0.05],
            [0.48, 0.0, -0.1, 0.05, 0.22, 0.05],
            [-0.48, 0.0, -0.1, 0.05, 0.22, 0.05],
        ],
    );
    boxes(it, EARTH, &[[0.0, 0.478, 0.0, 1.04, 0.01, 0.25]]);
    for (x, _, number) in each(6, 1) {
        let x = x * 0.17;
        if number % 3 == 0 {
            blades(it, at(x, 0.48, 0.0), 11, (0.1, 0.55), 0.05, GREEN);
        } else if number % 3 == 1 {
            crown(
                it,
                at(x, 0.6, 0.0),
                at(0.24, 0.24, 0.24),
                3,
                shade(LEAF, 1.5),
            );
        } else {
            for (sin, cos, _) in turns(7) {
                leaf(
                    it,
                    at(x, 0.48, 0.0),
                    at(x + sin * 0.16, 0.78, cos * 0.14),
                    0.1,
                    SAGE,
                );
            }
        }
    }
}

/// A cart with a board top and baskets.
pub(crate) fn kitchen_cart(it: &mut Solid, color: Color) {
    boxes(it, shade(color, 1.4), &[[0.0, 0.84, 0.0, 0.8, 0.05, 0.48]]);
    boxes(
        it,
        WHITE,
        &[
            [0.36, 0.08, 0.19, 0.05, 0.76, 0.05],
            [-0.36, 0.08, 0.19, 0.05, 0.76, 0.05],
            [0.36, 0.08, -0.19, 0.05, 0.76, 0.05],
            [-0.36, 0.08, -0.19, 0.05, 0.76, 0.05],
        ],
    );
    wheels(
        it,
        (0.04, 0.03),
        DARK,
        &[
            [0.36, 0.04, 0.19],
            [-0.36, 0.04, 0.19],
            [0.36, 0.04, -0.19],
            [-0.36, 0.04, -0.19],
        ],
    );
    boxes(
        it,
        WHITE,
        &[
            [0.0, 0.46, 0.0, 0.72, 0.03, 0.42],
            [0.0, 0.12, 0.0, 0.72, 0.03, 0.42],
        ],
    );
    drawers(it, [-0.34, 0.68, -0.2], (0.68, 0.15), (2, 1), color);
    for (x, _, number) in each(2, 1) {
        boxes(
            it,
            shade(CRUST, 1.2),
            &[[x * 0.35, 0.15, 0.0, 0.32, 0.18, 0.36]],
        );
        for a in 0..4_u8 {
            let (s, t) = strewn(a + number * 4);
            orbs(
                it,
                [ORANGE, GREEN][usize::from(number)],
                &[[
                    x * 0.35 + s * 0.18 - 0.09,
                    0.35,
                    t * 0.2 - 0.1,
                    0.09,
                    0.09,
                    0.09,
                ]],
            );
        }
    }
    cans(it, STEEL, &[[-0.2, 0.49, 0.0, 0.12, 0.14]]);
    for level in 0..4_u8 {
        cans(
            it,
            WHITE,
            &[[0.2, 0.49 + f32::from(level) * 0.015, 0.0, 0.12, 0.012]],
        );
    }
    boxes(
        it,
        WHITE,
        &[
            [0.43, 0.76, 0.0, 0.03, 0.03, 0.4],
            [-0.43, 0.76, 0.0, 0.03, 0.03, 0.4],
        ],
    );
    boxes(it, CREAM, &[[-0.1, 0.89, 0.0, 0.34, 0.02, 0.22]]);
    it.ball(at(-0.1, 0.94, 0.0), at(0.24, 0.1, 0.13), 10, &|_| CRUST);
}

/// A small sofa for a dog, and a dog asleep.
pub(crate) fn sofa_for_a_dog(it: &mut Solid, color: Color) {
    it.bevelled(at(0.0, 0.11, 0.0), at(0.8, 0.14, 0.56), 0.05, color);
    it.bevelled(at(0.0, 0.25, 0.24), at(0.84, 0.28, 0.12), 0.05, color);
    for side in [-1.0_f32, 1.0] {
        it.bevelled(
            at(side * 0.38, 0.21, 0.0),
            at(0.12, 0.22, 0.56),
            0.05,
            color,
        );
    }
    boxes(
        it,
        WOOD,
        &[
            [0.33, 0.0, 0.2, 0.05, 0.05, 0.05],
            [-0.33, 0.0, 0.2, 0.05, 0.05, 0.05],
            [0.33, 0.0, -0.2, 0.05, 0.05, 0.05],
            [-0.33, 0.0, -0.2, 0.05, 0.05, 0.05],
        ],
    );
    orbs(it, CRUST, &[[0.0, 0.24, 0.02, 0.46, 0.18, 0.3]]);
    orbs(
        it,
        CRUST,
        &[
            [0.2, 0.23, -0.12, 0.17, 0.13, 0.18],
            [0.22, 0.215, -0.22, 0.07, 0.06, 0.09],
        ],
    );
    orbs(
        it,
        shade(COCOA, 2.0),
        &[
            [0.13, 0.24, -0.1, 0.05, 0.11, 0.1],
            [0.27, 0.24, -0.1, 0.05, 0.11, 0.1],
        ],
    );
    orbs(it, DARK, &[[0.22, 0.225, -0.265, 0.025, 0.02, 0.02]]);
    it.pipe(
        &[
            at(-0.2, 0.22, 0.06),
            at(-0.27, 0.21, -0.06),
            at(-0.22, 0.2, -0.18),
            at(-0.1, 0.2, -0.2),
        ],
        0.016,
        6,
        CRUST,
    );
}

/// A ladder that holds towels.
pub(crate) fn ladder_with_towels(it: &mut Solid, color: Color) {
    rods(
        it,
        0.02,
        color,
        &[
            [0.22, 0.0, -0.18, 0.18, 1.7, 0.16],
            [-0.22, 0.0, -0.18, -0.18, 1.7, 0.16],
        ],
    );
    for step in 0..5_u8 {
        let t = 0.18 + f32::from(step) * 0.19;
        rods(
            it,
            0.014,
            color,
            &[[
                -0.21,
                t * 1.7,
                t * 0.34 - 0.18,
                0.21,
                t * 1.7,
                t * 0.34 - 0.18,
            ]],
        );
        if step % 2 == 1 {
            let y = t * 1.7;
            let z = t * 0.34 - 0.18;
            two_sided(
                it,
                &[
                    at(-0.15, y + 0.016, z - 0.02),
                    at(0.13, y + 0.016, z - 0.02),
                    at(0.13, y - 0.4, z - 0.05),
                    at(-0.15, y - 0.4, z - 0.05),
                ],
                [RED, LINEN, BLUE][usize::from(step / 2)],
            );
            two_sided(
                it,
                &[
                    at(-0.15, y + 0.016, z - 0.02),
                    at(0.13, y + 0.016, z - 0.02),
                    at(0.13, y - 0.25, z + 0.05),
                    at(-0.15, y - 0.25, z + 0.05),
                ],
                [RED, LINEN, BLUE][usize::from(step / 2)],
            );
        }
    }
}

/// Painted plates on a wall.
pub(crate) fn gallery_of_small_plates(it: &mut Solid, color: Color) {
    for (x, y, r, number) in [
        (-0.32_f32, 0.42_f32, 0.15_f32, 0_u8),
        (0.0, 0.5, 0.18, 1),
        (0.33, 0.43, 0.14, 2),
        (-0.16, 0.16, 0.13, 3),
        (0.17, 0.17, 0.14, 4),
    ] {
        let tone = if number % 2 == 0 { color } else { WHITE };
        it.turned(
            (at(x, y, 0.0), -Vec3::Z),
            &[
                (0.0, r * 0.6),
                (0.02, r),
                (0.024, r * 0.97),
                (0.014, r * 0.65),
                (0.014, 0.0),
            ],
            16,
            tone,
        );
        hoops(
            it,
            Vec3::Z,
            (r * 0.82, 0.004),
            if number % 2 == 0 { WHITE } else { BLUE },
            &[[x, y, -0.023]],
        );
        for (sin, cos, _) in turns(6) {
            plain(
                it,
                if number % 2 == 0 { BLUE } else { color },
                &[[
                    x + sin * r * 0.35,
                    y + cos * r * 0.35 - 0.01,
                    -0.017,
                    r * 0.16,
                    r * 0.16,
                    0.003,
                ]],
            );
        }
    }
    settle(it);
}

/// An easel, a stool and tubes of paint.
pub(crate) fn painting_by_the_window(it: &mut Solid, color: Color) {
    rods(
        it,
        0.02,
        color,
        &[
            [-0.28, 0.0, -0.08, -0.06, 1.6, 0.08],
            [0.28, 0.0, -0.08, 0.06, 1.6, 0.08],
            [0.0, 0.0, 0.36, 0.0, 1.5, 0.09],
        ],
    );
    boxes(it, color, &[[0.0, 0.62, -0.02, 0.66, 0.03, 0.1]]);
    boxes(it, LINEN, &[[0.0, 0.65, 0.02, 0.62, 0.7, 0.025]]);
    plain(
        it,
        shade(BLUE, 2.0),
        &[[0.0, 1.02, 0.004, 0.56, 0.29, 0.004]],
    );
    plain(it, SAND, &[[0.0, 0.7, 0.004, 0.56, 0.14, 0.004]]);
    plain(
        it,
        shade(BASIN, 2.0),
        &[[0.0, 0.84, 0.004, 0.56, 0.18, 0.004]],
    );
    two_sided(
        it,
        &[at(0.1, 0.9, 0.0), at(0.2, 0.9, 0.0), at(0.15, 1.1, 0.0)],
        WHITE,
    );
    two_sided(
        it,
        &[
            at(0.05, 0.87, 0.0),
            at(0.24, 0.87, 0.0),
            at(0.2, 0.91, 0.0),
            at(0.09, 0.91, 0.0),
        ],
        RED,
    );
    boxes(
        it,
        shade(WOOD, 1.5),
        &[[0.6, 0.46, -0.05, 0.34, 0.03, 0.34]],
    );
    boxes(
        it,
        shade(WOOD, 1.3),
        &[
            [0.46, 0.0, 0.08, 0.03, 0.46, 0.03],
            [0.46, 0.0, -0.08, 0.03, 0.46, 0.03],
            [0.74, 0.0, 0.08, 0.03, 0.46, 0.03],
            [0.74, 0.0, -0.08, 0.03, 0.46, 0.03],
        ],
    );
    for (x, z, number) in each(3, 2) {
        pegs(
            it,
            gay(number),
            &[[0.6 + x * 0.09, 0.49, -0.05 + z * 0.1, 0.025, 0.06]],
        );
    }
}

/// Bottles and glasses held on a wall.
pub(crate) fn wine_and_glasses_on_a_wall(it: &mut Solid, color: Color) {
    boxes(it, color, &[[0.0, 0.1, 0.08, 0.9, 0.6, 0.03]]);
    boxes(it, color, &[[0.0, 0.1, -0.02, 0.9, 0.03, 0.2]]);
    for (x, y, number) in each(4, 2) {
        it.turned(
            (at(x * 0.21, 0.35 + y * 0.18 + 0.1, 0.1), at(0.0, 0.1, -1.0)),
            &[(0.0, 0.037), (0.19, 0.037), (0.24, 0.014), (0.31, 0.014)],
            9,
            if number % 3 == 0 {
                GREEN
            } else {
                [0.1, 0.02, 0.04, 1.0]
            },
        );
        hoops(
            it,
            Vec3::Z,
            (0.042, 0.005),
            BRASS,
            &[[x * 0.21, 0.46 + y * 0.18, -0.03]],
        );
    }
    for (x, _, _) in each(5, 1) {
        let x = x * 0.14;
        it.turned(
            (at(x, 0.098, -0.04), -Vec3::Y),
            &[
                (0.0, 0.03),
                (0.005, 0.005),
                (0.05, 0.005),
                (0.06, 0.025),
                (0.098, 0.03),
            ],
            9,
            PANE,
        );
    }
    settle(it);
}
