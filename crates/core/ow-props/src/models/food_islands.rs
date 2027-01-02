//! Food set out in the middle of a shop.

use super::bits::{
    BLUE, CREAM, DARK, GREEN, ORANGE, PANE, RED, YELLOW, each, gay, two_sided, upright,
};
use super::fits::{beads, boxes, cans, labels, orbs, pegs, plain, rods};
use super::parts::{VIOLET, words};
use super::{STEEL, WHITE, WOOD, at};
use crate::glow::GLOW;
use crate::solid::{Color, Solid, shade};
use ow_math::Vec3;

/// Fruit piled on a slanting island.
pub(crate) fn island_of_fruit(it: &mut Solid, color: Color) {
    boxes(it, color, &[[0.0, 0.0, 0.0, 1.44, 0.5, 0.86]]);
    boxes(it, shade(color, 0.7), &[[0.0, 0.5, 0.0, 1.44, 0.32, 0.06]]);
    for side in [-1.0_f32, 1.0] {
        for (x, _, number) in each(3, 1) {
            let x = x * 0.47;
            let tone = [RED, ORANGE, YELLOW, GREEN, RED, VIOLET]
                [usize::from(number + if side > 0.0 { 3 } else { 0 })];
            two_sided(
                it,
                &[
                    at(x - 0.22, 0.52, side * 0.42),
                    at(x + 0.22, 0.52, side * 0.42),
                    at(x + 0.22, 0.76, side * 0.06),
                    at(x - 0.22, 0.76, side * 0.06),
                ],
                shade(WOOD, 1.3),
            );
            for (a, b, _) in each(4, 3) {
                beads(
                    it,
                    tone,
                    &[[
                        x + a * 0.105,
                        0.68 - b * 0.085,
                        side * (0.23 + b * 0.12),
                        0.1,
                        0.1,
                        0.1,
                    ]],
                );
            }
        }
    }
    boxes(
        it,
        color,
        &[
            [0.71, 0.5, 0.0, 0.02, 0.14, 0.84],
            [-0.71, 0.5, 0.0, 0.02, 0.14, 0.84],
        ],
    );
}

/// Vegetables in crates round an island.
pub(crate) fn island_of_vegetables(it: &mut Solid, color: Color) {
    boxes(it, DARK, &[[0.0, 0.0, 0.0, 1.3, 0.12, 0.7]]);
    for (x, z, number) in each(3, 2) {
        let (x, z) = (x * 0.47, z * 0.42);
        for level in 0..2_u8 {
            let (y, z) = (
                0.12 + f32::from(level) * 0.36,
                z * (1.0 - f32::from(level) * 0.25),
            );
            boxes(
                it,
                color,
                &[
                    [x, y, z, 0.45, 0.03, 0.36 - f32::from(level) * 0.06],
                    [
                        x,
                        y + 0.03,
                        z - 0.165 + f32::from(level) * 0.03,
                        0.45,
                        0.15,
                        0.02,
                    ],
                    [
                        x,
                        y + 0.03,
                        z + 0.165 - f32::from(level) * 0.03,
                        0.45,
                        0.15,
                        0.02,
                    ],
                ],
            );
            for (a, _, _) in each(3, 1) {
                let kind = (number + level) % 4;
                if kind == 0 {
                    orbs(
                        it,
                        shade(GREEN, 1.3),
                        &[[x + a * 0.14, y + 0.17, z, 0.14, 0.13, 0.2]],
                    );
                } else if kind == 1 {
                    rods(
                        it,
                        0.03,
                        ORANGE,
                        &[[
                            x + a * 0.12,
                            y + 0.17,
                            z - 0.12,
                            x + a * 0.12,
                            y + 0.17,
                            z + 0.12,
                        ]],
                    );
                } else if kind == 2 {
                    orbs(
                        it,
                        RED,
                        &[
                            [x + a * 0.14, y + 0.17, z - 0.06, 0.11, 0.1, 0.11],
                            [x + a * 0.14, y + 0.17, z + 0.06, 0.11, 0.1, 0.11],
                        ],
                    );
                } else {
                    orbs(it, VIOLET, &[[x + a * 0.13, y + 0.17, z, 0.1, 0.1, 0.22]]);
                }
            }
        }
    }
    boxes(it, shade(color, 0.7), &[[0.0, 0.6, 0.0, 1.3, 0.25, 0.12]]);
    boxes(it, DARK, &[[0.0, 0.88, 0.0, 0.6, 0.22, 0.02]]);
    words(it, at(0.0, 0.99, -0.012), 0.1, "FRESH", WHITE);
}

/// Shelves of crisps with a way round.
pub(crate) fn aisle_of_crisps(it: &mut Solid, color: Color) {
    boxes(
        it,
        color,
        &[
            [0.0, 0.0, 0.0, 1.44, 0.12, 0.84],
            [0.0, 0.12, 0.0, 1.44, 1.24, 0.03],
            [0.0, 1.36, 0.0, 1.44, 0.1, 0.1],
        ],
    );
    for level in 0..3_u8 {
        let y = 0.12 + f32::from(level) * 0.41;
        boxes(
            it,
            STEEL,
            &[[0.0, y, 0.0, 1.42, 0.02, 0.8 - f32::from(level) * 0.06]],
        );
        for side in [-1.0_f32, 1.0] {
            for (x, _, number) in each(6, 1) {
                it.bevelled(
                    at(x * 0.23, y + 0.16, side * 0.2),
                    at(0.2, 0.27, 0.12),
                    0.05,
                    gay(number / 2 + level + if side > 0.0 { 2 } else { 0 }),
                );
                labels(
                    it,
                    CREAM,
                    &[[x * 0.23, y + 0.15, side * 0.2 - 0.062, 0.1, 0.1]],
                );
            }
        }
    }
}

/// Shelves of tins with a way round.
pub(crate) fn aisle_of_tins(it: &mut Solid, color: Color) {
    boxes(
        it,
        color,
        &[
            [0.0, 0.0, 0.0, 1.44, 0.12, 0.84],
            [0.0, 0.12, 0.0, 1.44, 1.24, 0.03],
            [0.0, 1.36, 0.0, 1.44, 0.1, 0.1],
        ],
    );
    for level in 0..3_u8 {
        let y = 0.12 + f32::from(level) * 0.41;
        boxes(it, STEEL, &[[0.0, y, 0.0, 1.42, 0.02, 0.78]]);
        for side in [-1.0_f32, 1.0] {
            for (x, _, number) in each(8, 1) {
                let tone = gay(number / 3 + level);
                pegs(it, tone, &[[x * 0.17, y + 0.02, side * 0.27, 0.055, 0.17]]);
                pegs(
                    it,
                    shade(STEEL, 1.2),
                    &[[x * 0.17, y + 0.19, side * 0.27, 0.052, 0.006]],
                );
            }
        }
    }
}

/// Shelves of cereal with a way round.
pub(crate) fn aisle_of_cereal(it: &mut Solid, color: Color) {
    boxes(
        it,
        color,
        &[
            [0.0, 0.0, 0.0, 1.44, 0.12, 0.84],
            [0.0, 0.12, 0.0, 1.44, 1.24, 0.03],
            [0.0, 1.36, 0.0, 1.44, 0.1, 0.1],
        ],
    );
    for level in 0..3_u8 {
        let y = 0.12 + f32::from(level) * 0.41;
        boxes(it, STEEL, &[[0.0, y, 0.0, 1.42, 0.02, 0.8]]);
        for side in [-1.0_f32, 1.0] {
            for (x, _, number) in each(7, 1) {
                let tone = gay(number + level * 2 + if side > 0.0 { 3 } else { 0 });
                plain(
                    it,
                    tone,
                    &[[x * 0.2, y + 0.02, side * 0.28, 0.17, 0.3, 0.07]],
                );
                labels(
                    it,
                    WHITE,
                    &[[x * 0.2, y + 0.22, side * 0.28 - 0.037, 0.12, 0.06]],
                );
                labels(
                    it,
                    YELLOW,
                    &[[x * 0.2, y + 0.11, side * 0.28 - 0.037, 0.09, 0.06]],
                );
            }
        }
    }
}

/// Packs of drinks stacked on a pallet.
pub(crate) fn drinks_on_a_pallet(it: &mut Solid, color: Color) {
    boxes(it, shade(WOOD, 1.4), &[[0.0, 0.1, 0.0, 1.4, 0.03, 0.84]]);
    boxes(
        it,
        WOOD,
        &[
            [0.6, 0.0, 0.0, 0.1, 0.1, 0.84],
            [-0.6, 0.0, 0.0, 0.1, 0.1, 0.84],
            [0.0, 0.0, 0.0, 0.1, 0.1, 0.84],
            [-0.0, 0.0, 0.0, 0.1, 0.1, 0.84],
        ],
    );
    for level in 0..4_u8 {
        let wide = if level == 3 { 2 } else { 4 };
        for (x, z, _) in each(wide, 2) {
            let (x, z, y) = (x * 0.34, z * 0.41, 0.13 + f32::from(level) * 0.24);
            boxes(
                it,
                shade(color, 0.85 + f32::from(level % 2) * 0.25),
                &[[x, y, z, 0.33, 0.23, 0.4]],
            );
            labels(it, WHITE, &[[x, y + 0.12, z - 0.202, 0.2, 0.09]]);
        }
    }
    boxes(it, YELLOW, &[[0.0, 1.09, 0.0, 0.5, 0.24, 0.02]]);
    words(it, at(0.0, 1.21, -0.012), 0.1, "2 FOR 1", RED);
}

/// Cheeses on a cool island.
pub(crate) fn island_of_cheese(it: &mut Solid, color: Color) {
    boxes(it, color, &[[0.0, 0.0, 0.0, 1.44, 0.66, 0.86]]);
    boxes(it, STEEL, &[[0.0, 0.66, 0.0, 1.4, 0.05, 0.82]]);
    boxes(it, DARK, &[[0.0, 0.71, 0.0, 1.3, 0.01, 0.72]]);
    cans(
        it,
        YELLOW,
        &[
            [-0.45, 0.72, -0.12, 0.17, 0.12],
            [-0.45, 0.84, -0.12, 0.15, 0.1],
        ],
    );
    cans(
        it,
        CREAM,
        &[
            [0.05, 0.72, 0.15, 0.14, 0.08],
            [0.45, 0.72, 0.14, 0.11, 0.07],
            [0.45, 0.79, 0.14, 0.1, 0.06],
        ],
    );
    upright(
        it,
        at(0.42, 0.72, -0.2),
        &[(0.0, 0.1), (0.05, 0.13), (0.1, 0.1)],
        12,
        ORANGE,
    );
    it.turned(
        (at(0.05, 0.72, -0.18), Vec3::Y),
        &[(0.0, 0.15), (0.1, 0.15)],
        3,
        YELLOW,
    );
    for (x, _, number) in each(4, 1) {
        boxes(
            it,
            if number % 2 == 0 { CREAM } else { YELLOW },
            &[[x * 0.13 - 0.3, 0.72, 0.27, 0.11, 0.06, 0.08]],
        );
        labels(it, WHITE, &[[x * 0.33, 0.76, -0.37, 0.08, 0.05]]);
    }
    boxes(
        it,
        PANE,
        &[
            [0.71, 0.71, 0.0, 0.01, 0.2, 0.82],
            [-0.71, 0.71, 0.0, 0.01, 0.2, 0.82],
        ],
    );
    rods(
        it,
        0.012,
        STEEL,
        &[
            [0.7, 0.71, 0.0, 0.7, 1.15, 0.0],
            [-0.7, 0.71, 0.0, -0.7, 1.15, 0.0],
        ],
    );
    boxes(it, color, &[[0.0, 1.15, 0.0, 1.42, 0.05, 0.3]]);
    boxes(it, GLOW, &[[0.0, 1.14, 0.0, 1.2, 0.01, 0.1]]);
}

/// A long freezer of frozen food.
pub(crate) fn island_freezer(it: &mut Solid, color: Color) {
    boxes(it, color, &[[0.0, 0.05, 0.0, 1.46, 0.7, 0.86]]);
    boxes(it, DARK, &[[0.0, 0.0, 0.0, 1.36, 0.05, 0.76]]);
    boxes(it, BLUE, &[[0.0, 0.3, 0.0, 1.47, 0.12, 0.87]]);
    boxes(it, DARK, &[[0.0, 0.75, 0.0, 1.34, 0.005, 0.74]]);
    for (x, z, number) in each(6, 3) {
        boxes(
            it,
            gay(number),
            &[[x * 0.21, 0.755, z * 0.22, 0.18, 0.05, 0.18]],
        );
        boxes(it, WHITE, &[[x * 0.21, 0.805, z * 0.22, 0.1, 0.004, 0.06]]);
    }
    boxes(
        it,
        color,
        &[
            [0.71, 0.75, 0.0, 0.05, 0.14, 0.86],
            [-0.71, 0.75, 0.0, 0.05, 0.14, 0.86],
            [0.71, 0.75, -0.0, 0.05, 0.14, 0.86],
            [-0.71, 0.75, -0.0, 0.05, 0.14, 0.86],
        ],
    );
    boxes(
        it,
        color,
        &[
            [0.0, 0.75, -0.41, 1.4, 0.14, 0.04],
            [0.0, 0.75, 0.41, 1.4, 0.14, 0.04],
        ],
    );
    rods(it, 0.012, STEEL, &[[0.0, 0.9, -0.4, 0.0, 0.9, 0.4]]);
    words(it, at(0.0, 0.36, -0.437), 0.08, "FROZEN", WHITE);
}
