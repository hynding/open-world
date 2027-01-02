//! What stands along the back wall of a garage.

use super::bits::{
    BLUE, BRASS, CLAY, CREAM, CRUST, DARK, GREEN, LEAF, ORANGE, RED, YELLOW, each, gay, spoked,
    turned, turns, two_sided, upright,
};
use super::fits::{beads, boxes, cans, orbs, pegs, plain, rings, rods, wheels};
use super::parts::{strewn, words};
use super::{IRON, STEEL, WHITE, WOOD, at};
use crate::glow::{GLOW, LAMPSHADE};
use crate::solid::{Color, Solid, shade};
use ow_math::Vec3;

/// A workbench with tools on a board.
pub(crate) fn bench_with_a_board(it: &mut Solid, color: Color) {
    boxes(it, color, &[[0.0, 0.84, 0.0, 1.6, 0.07, 0.56]]);
    boxes(
        it,
        shade(color, 0.8),
        &[
            [0.74, 0.0, 0.22, 0.08, 0.84, 0.08],
            [-0.74, 0.0, 0.22, 0.08, 0.84, 0.08],
            [0.74, 0.0, -0.22, 0.08, 0.84, 0.08],
            [-0.74, 0.0, -0.22, 0.08, 0.84, 0.08],
        ],
    );
    boxes(it, shade(color, 0.8), &[[0.0, 0.2, 0.0, 1.5, 0.04, 0.5]]);
    boxes(it, shade(color, 1.15), &[[0.0, 1.0, 0.27, 1.6, 0.8, 0.02]]);
    for (x, _, number) in each(7, 1) {
        let x = x * 0.21;
        rods(it, 0.012, WOOD, &[[x, 1.3, 0.25, x, 1.55, 0.25]]);
        if number % 3 == 0 {
            boxes(it, IRON, &[[x, 1.53, 0.25, 0.12, 0.04, 0.04]]);
        } else if number % 3 == 1 {
            two_sided(
                it,
                &[
                    at(x - 0.03, 1.1, 0.25),
                    at(x + 0.03, 1.1, 0.25),
                    at(x + 0.05, 1.34, 0.25),
                    at(x - 0.05, 1.34, 0.25),
                ],
                STEEL,
            );
        } else {
            rings(it, Vec3::Z, (0.04, 0.01), STEEL, &[[x, 1.56, 0.25]]);
        }
    }
    boxes(
        it,
        IRON,
        &[
            [-0.5, 0.91, -0.12, 0.16, 0.12, 0.2],
            [-0.5, 1.03, -0.17, 0.14, 0.05, 0.05],
            [-0.5, 1.03, -0.04, 0.14, 0.05, 0.05],
        ],
    );
    rods(
        it,
        0.01,
        STEEL,
        &[
            [-0.5, 1.0, -0.36, -0.5, 1.0, -0.2],
            [-0.56, 1.0, -0.34, -0.44, 1.0, -0.34],
        ],
    );
    boxes(it, RED, &[[0.3, 0.24, 0.0, 0.5, 0.26, 0.26]]);
    rods(it, 0.012, STEEL, &[[0.15, 0.54, 0.0, 0.45, 0.54, 0.0]]);
    cans(it, GREEN, &[[-0.4, 0.24, 0.0, 0.09, 0.2]]);
    boxes(it, LAMPSHADE, &[[0.0, 1.83, 0.12, 1.3, 0.04, 0.12]]);
    boxes(it, shade(color, 0.8), &[[0.0, 1.8, 0.2, 1.4, 0.1, 0.16]]);
}

/// Steel shelves full of boxes.
pub(crate) fn steel_shelves_of_boxes(it: &mut Solid, color: Color) {
    boxes(
        it,
        color,
        &[
            [0.72, 0.0, 0.24, 0.04, 1.9, 0.04],
            [-0.72, 0.0, 0.24, 0.04, 1.9, 0.04],
            [0.72, 0.0, -0.24, 0.04, 1.9, 0.04],
            [-0.72, 0.0, -0.24, 0.04, 1.9, 0.04],
        ],
    );
    for level in 0..4_u8 {
        let y = 0.12 + f32::from(level) * 0.57;
        boxes(it, color, &[[0.0, y, 0.0, 1.48, 0.03, 0.52]]);
        for (x, _, number) in each(3, 1) {
            let (a, b) = strewn(number + level * 3);
            let kind = (number * 2 + level) % 4;
            let x = x * 0.48;
            if level < 3 && kind < 2 {
                boxes(
                    it,
                    shade(CRUST, 1.3),
                    &[[x, y + 0.03, 0.0, 0.36 + a * 0.06, 0.26 + b * 0.18, 0.4]],
                );
                boxes(it, CREAM, &[[x, y + 0.14, -0.202, 0.14, 0.07, 0.004]]);
                boxes(
                    it,
                    shade(CRUST, 0.9),
                    &[[x, y + 0.29 + b * 0.18, 0.0, 0.05, 0.004, 0.402]],
                );
            } else if level < 3 && kind == 2 {
                boxes(it, shade(BLUE, 1.3), &[[x, y + 0.03, 0.0, 0.4, 0.28, 0.4]]);
                boxes(it, WHITE, &[[x, y + 0.31, 0.0, 0.43, 0.03, 0.43]]);
            } else if level < 3 {
                cans(
                    it,
                    STEEL,
                    &[
                        [x - 0.1, y + 0.03, -0.05, 0.08, 0.2],
                        [x + 0.1, y + 0.03, 0.05, 0.08, 0.2],
                    ],
                );
                pegs(
                    it,
                    RED,
                    &[
                        [x - 0.1, y + 0.08, -0.05, 0.082, 0.1],
                        [x + 0.1, y + 0.08, 0.05, 0.082, 0.1],
                    ],
                );
            }
        }
    }
}

/// Two bicycles hung from a rack.
pub(crate) fn bikes_on_a_rack(it: &mut Solid, color: Color) {
    boxes(
        it,
        IRON,
        &[
            [0.6, 0.0, 0.2, 0.06, 1.9, 0.06],
            [-0.6, 0.0, 0.2, 0.06, 1.9, 0.06],
            [0.6, 0.0, 0.05, 0.06, 0.05, 0.4],
            [-0.6, 0.0, 0.05, 0.06, 0.05, 0.4],
        ],
    );
    boxes(
        it,
        IRON,
        &[
            [0.0, 1.82, 0.2, 1.26, 0.06, 0.06],
            [0.0, 0.9, 0.2, 1.26, 0.06, 0.06],
        ],
    );
    for (level, tone) in [(0_u8, color), (1, RED)] {
        let y = 0.33 + f32::from(level) * 0.9;
        let z = -0.05;
        for x in [-0.5_f32, 0.5] {
            spoked(it, at(x, y, z), Vec3::Z, 0.31, STEEL);
        }
        rods(
            it,
            0.018,
            tone,
            &[
                [-0.5, y, z, -0.12, y - 0.03, z],
                [-0.5, y, z, -0.2, y + 0.4, z],
                [-0.12, y - 0.03, z, -0.21, y + 0.48, z],
                [-0.12, y - 0.03, z, 0.33, y + 0.36, z],
                [-0.2, y + 0.4, z, 0.32, y + 0.42, z],
                [0.32, y + 0.46, z, 0.5, y, z],
            ],
        );
        boxes(it, DARK, &[[-0.22, y + 0.48, z, 0.24, 0.05, 0.12]]);
        rods(
            it,
            0.014,
            DARK,
            &[[0.32, y + 0.5, z - 0.2, 0.32, y + 0.5, z + 0.15]],
        );
        rods(
            it,
            0.015,
            IRON,
            &[
                [0.2, y + 0.42, 0.2, 0.2, y + 0.4, z - 0.05],
                [-0.2, y + 0.42, 0.2, -0.2, y + 0.4, z - 0.05],
            ],
        );
    }
}

/// A freezer with baskets on its lid.
pub(crate) fn deep_freezer_with_things_on_top(it: &mut Solid, color: Color) {
    boxes(
        it,
        color,
        &[
            [0.0, 0.04, 0.0, 1.3, 0.78, 0.58],
            [0.0, 0.83, 0.0, 1.34, 0.06, 0.6],
        ],
    );
    boxes(
        it,
        DARK,
        &[
            [0.58, 0.0, 0.24, 0.06, 0.04, 0.06],
            [-0.58, 0.0, 0.24, 0.06, 0.04, 0.06],
            [0.58, 0.0, -0.24, 0.06, 0.04, 0.06],
            [-0.58, 0.0, -0.24, 0.06, 0.04, 0.06],
        ],
    );
    boxes(it, DARK, &[[0.5, 0.12, -0.292, 0.2, 0.1, 0.01]]);
    boxes(it, GREEN, &[[0.5, 0.74, -0.292, 0.05, 0.03, 0.01]]);
    boxes(it, STEEL, &[[0.0, 0.8, -0.31, 0.3, 0.03, 0.03]]);
    boxes(it, BLUE, &[[-0.35, 0.89, 0.0, 0.46, 0.22, 0.4]]);
    for (x, z, number) in each(3, 2) {
        it.bevelled(
            at(-0.35 + x * 0.13, 1.13, z * 0.18),
            at(0.15, 0.1, 0.18),
            0.03,
            gay(number),
        );
    }
    boxes(it, shade(CRUST, 1.3), &[[0.32, 0.89, 0.02, 0.5, 0.3, 0.42]]);
    boxes(
        it,
        shade(CRUST, 1.3),
        &[[0.36, 1.19, 0.02, 0.36, 0.2, 0.34]],
    );
    words(it, at(0.32, 1.04, -0.192), 0.07, "ICE", RED);
}

/// Bins with wheels in a row.
pub(crate) fn row_of_house_bins(it: &mut Solid, color: Color) {
    for (x, tone) in [(-0.56_f32, color), (0.0, BLUE), (0.56, DARK)] {
        it.turned(
            (at(x, 0.08, 0.0), Vec3::Y),
            &[(0.0, 0.27), (0.86, 0.33)],
            4,
            tone,
        );
        it.bevelled(
            at(x, 0.98, -0.01),
            at(0.52, 0.09, 0.56),
            0.03,
            shade(tone, 1.3),
        );
        wheels(
            it,
            (0.1, 0.05),
            DARK,
            &[[x - 0.2, 0.1, 0.2], [x + 0.2, 0.1, 0.2]],
        );
        rods(
            it,
            0.015,
            DARK,
            &[[x - 0.2, 0.96, 0.28, x + 0.2, 0.96, 0.28]],
        );
        rings(it, Vec3::Z, (0.07, 0.01), WHITE, &[[x, 0.6, -0.25]]);
    }
}

/// Four tyres and a jack.
pub(crate) fn tower_of_tyres(it: &mut Solid, color: Color) {
    for level in 0..4_u8 {
        let y = f32::from(level) * 0.21;
        it.turned(
            (at(f32::from(level % 2) * 0.03, y, 0.0), Vec3::Y),
            &[
                (0.0, 0.2),
                (0.0, 0.28),
                (0.05, 0.32),
                (0.16, 0.32),
                (0.21, 0.28),
                (0.21, 0.2),
                (0.12, 0.19),
            ],
            18,
            color,
        );
        cans(
            it,
            STEEL,
            &[[f32::from(level % 2) * 0.03, y + 0.05, 0.0, 0.2, 0.1]],
        );
    }
    boxes(it, RED, &[[0.55, 0.05, -0.05, 0.2, 0.09, 0.5]]);
    wheels(
        it,
        (0.05, 0.04),
        STEEL,
        &[
            [0.46, 0.05, -0.22],
            [0.64, 0.05, -0.22],
            [0.46, 0.05, 0.15],
            [0.64, 0.05, 0.15],
        ],
    );
    cans(it, STEEL, &[[0.55, 0.14, -0.2, 0.05, 0.04]]);
    rods(it, 0.014, RED, &[[0.55, 0.1, 0.15, 0.55, 0.9, 0.26]]);
    rings(it, Vec3::X, (0.1, 0.012), STEEL, &[[0.42, 0.15, -0.15]]);
    rods(
        it,
        0.012,
        STEEL,
        &[
            [-0.5, 0.0, 0.1, -0.45, 0.95, 0.26],
            [-0.62, 0.7, 0.2, -0.3, 0.7, 0.2],
        ],
    );
}

/// Boxes of things for the holidays.
pub(crate) fn boxes_for_the_holidays(it: &mut Solid, color: Color) {
    boxes(
        it,
        color,
        &[
            [-0.4, 0.0, 0.0, 0.7, 0.4, 0.5],
            [0.38, 0.0, 0.02, 0.6, 0.34, 0.46],
            [-0.35, 0.4, 0.0, 0.6, 0.32, 0.44],
        ],
    );
    plain(
        it,
        CREAM,
        &[
            [-0.4, 0.18, -0.252, 0.1, 0.1, 0.004],
            [0.38, 0.1, -0.212, 0.3, 0.16, 0.004],
        ],
    );
    two_sided(
        it,
        &[
            at(0.08, 0.34, -0.21),
            at(0.68, 0.34, -0.21),
            at(0.72, 0.46, -0.36),
            at(0.04, 0.46, -0.36),
        ],
        shade(color, 1.1),
    );
    two_sided(
        it,
        &[
            at(0.08, 0.34, 0.25),
            at(0.68, 0.34, 0.25),
            at(0.7, 0.5, 0.28),
            at(0.06, 0.5, 0.28),
        ],
        shade(color, 1.1),
    );
    for number in 0..7_u8 {
        let (a, b) = strewn(number);
        orbs(
            it,
            gay(number),
            &[[0.18 + a * 0.4, 0.37, -0.1 + b * 0.26, 0.11, 0.11, 0.11]],
        );
    }
    upright(
        it,
        at(-0.35, 0.72, 0.0),
        &[
            (0.0, 0.18),
            (0.2, 0.1),
            (0.2, 0.14),
            (0.38, 0.07),
            (0.38, 0.1),
            (0.58, 0.0),
        ],
        8,
        GREEN,
    );
    for (sin, cos, number) in turns(6) {
        beads(
            it,
            gay(number),
            &[[-0.35 + sin * 0.14, 0.8, cos * 0.14, 0.04, 0.04, 0.04]],
        );
    }
    orbs(it, YELLOW, &[[-0.35, 1.3, 0.0, 0.07, 0.07, 0.03]]);
    rings(it, Vec3::Z, (0.17, 0.03), LEAF, &[[0.6, 0.52, 0.18]]);
    boxes(it, RED, &[[0.6, 0.3, 0.15, 0.08, 0.08, 0.03]]);
}

/// A lawnmower with a can of fuel.
pub(crate) fn mower_and_its_can(it: &mut Solid, color: Color) {
    it.bevelled(at(0.0, 0.2, 0.05), at(0.5, 0.16, 0.56), 0.05, color);
    wheels(
        it,
        (0.09, 0.05),
        WHITE,
        &[
            [0.27, 0.09, 0.2],
            [-0.27, 0.09, 0.2],
            [0.27, 0.09, -0.2],
            [-0.27, 0.09, -0.2],
        ],
    );
    wheels(
        it,
        (0.09, 0.05),
        WHITE,
        &[[-0.27, 0.09, -0.15], [0.27, 0.09, -0.15]],
    );
    cans(it, DARK, &[[0.0, 0.28, 0.0, 0.13, 0.14]]);
    boxes(it, shade(color, 0.7), &[[0.0, 0.42, 0.0, 0.18, 0.05, 0.18]]);
    rods(
        it,
        0.012,
        DARK,
        &[
            [0.2, 0.25, 0.25, 0.2, 0.95, 0.32],
            [-0.2, 0.25, 0.25, -0.2, 0.95, 0.32],
        ],
    );
    rods(it, 0.014, DARK, &[[-0.2, 0.95, 0.32, 0.2, 0.95, 0.32]]);
    boxes(it, RED, &[[0.6, 0.0, 0.05, 0.22, 0.32, 0.3]]);
    cans(it, YELLOW, &[[0.6, 0.32, -0.05, 0.03, 0.06]]);
    rods(it, 0.012, RED, &[[0.6, 0.36, 0.1, 0.6, 0.36, 0.18]]);
    it.turned(
        (at(-0.58, 0.0, 0.08), Vec3::Y),
        &[(0.0, 0.14), (0.34, 0.16)],
        12,
        GREEN,
    );
    two_sided(
        it,
        &[
            at(-0.7, 0.34, -0.04),
            at(-0.46, 0.34, -0.04),
            at(-0.46, 0.37, 0.2),
            at(-0.7, 0.37, 0.2),
        ],
        shade(LEAF, 1.3),
    );
}

/// A tall cabinet of tools on wheels.
pub(crate) fn red_tool_cabinet(it: &mut Solid, color: Color) {
    boxes(
        it,
        color,
        &[
            [0.0, 0.1, 0.0, 0.9, 0.7, 0.5],
            [0.0, 0.82, 0.0, 0.86, 0.5, 0.36],
        ],
    );
    wheels(
        it,
        (0.05, 0.03),
        STEEL,
        &[
            [0.36, 0.05, 0.18],
            [-0.36, 0.05, 0.18],
            [0.36, 0.05, -0.18],
            [-0.36, 0.05, -0.18],
        ],
    );
    for level in 0..4_u8 {
        let y = 0.13 + f32::from(level) * 0.165;
        boxes(
            it,
            shade(color, 1.2),
            &[
                [0.0, y, -0.256, 0.84, 0.145, 0.012],
                [0.0, y + 0.1, -0.27, 0.6, 0.02, 0.02],
            ],
        );
    }
    for level in 0..3_u8 {
        let y = 0.85 + f32::from(level) * 0.14;
        boxes(it, shade(color, 1.2), &[[0.0, y, -0.186, 0.8, 0.12, 0.012]]);
        boxes(it, STEEL, &[[0.0, y + 0.08, -0.2, 0.5, 0.018, 0.02]]);
    }
    boxes(it, DARK, &[[0.0, 1.32, 0.0, 0.84, 0.02, 0.34]]);
    rods(it, 0.012, STEEL, &[[-0.3, 1.35, -0.05, 0.1, 1.35, 0.02]]);
    rings(it, Vec3::Y, (0.035, 0.01), STEEL, &[[-0.33, 1.35, -0.05]]);
    boxes(it, YELLOW, &[[0.25, 1.34, 0.02, 0.18, 0.12, 0.12]]);
    boxes(it, DARK, &[[0.25, 1.46, 0.02, 0.03, 0.05, 0.1]]);
}

/// A washer and a dryer with baskets.
pub(crate) fn washer_dryer_and_baskets(it: &mut Solid, color: Color) {
    for x in [-0.33_f32, 0.33] {
        boxes(it, color, &[[x, 0.02, 0.0, 0.62, 0.86, 0.58]]);
        rings(it, Vec3::Z, (0.17, 0.02), STEEL, &[[x, 0.45, -0.3]]);
        it.turned(
            (at(x, 0.45, -0.295), -Vec3::Z),
            &[(0.0, 0.16), (0.012, 0.15)],
            16,
            DARK,
        );
        boxes(it, shade(DARK, 3.0), &[[x, 0.76, -0.292, 0.56, 0.09, 0.01]]);
        cans(it, STEEL, &[[x + 0.18, 0.88, 0.1, 0.02, 0.002]]);
        boxes(it, BLUE, &[[x - 0.15, 0.78, -0.298, 0.1, 0.04, 0.004]]);
        plain(it, DARK, &[[x, 0.0, 0.0, 0.5, 0.03, 0.5]]);
    }
    it.turned(
        (at(-0.3, 0.88, 0.0), Vec3::Y),
        &[(0.0, 0.16), (0.22, 0.21), (0.22, 0.19)],
        12,
        WHITE,
    );
    for number in 0..5_u8 {
        let (a, b) = strewn(number);
        it.bevelled(
            at(-0.38 + a * 0.16, 1.09, b * 0.16 - 0.08),
            at(0.17, 0.09, 0.15),
            0.03,
            gay(number),
        );
    }
    cans(it, BLUE, &[[0.2, 0.88, 0.12, 0.05, 0.24]]);
    boxes(it, ORANGE, &[[0.38, 0.88, 0.1, 0.16, 0.2, 0.08]]);
}

/// A motorbike half taken apart.
pub(crate) fn half_mended_motorbike(it: &mut Solid, color: Color) {
    boxes(it, shade(DARK, 2.0), &[[0.0, 0.0, 0.0, 1.5, 0.01, 0.6]]);
    rings(it, Vec3::Z, (0.24, 0.05), DARK, &[[-0.5, 0.29, 0.0]]);
    rings(it, Vec3::Z, (0.14, 0.012), STEEL, &[[-0.5, 0.29, 0.0]]);
    rods(
        it,
        0.012,
        STEEL,
        &[
            [-0.5, 0.29, -0.06, -0.5, 0.29, 0.06],
            [-0.66, 0.29, 0.0, -0.34, 0.29, 0.0],
            [-0.5, 0.13, 0.0, -0.5, 0.45, 0.0],
        ],
    );
    boxes(it, STEEL, &[[0.02, 0.24, 0.0, 0.3, 0.26, 0.22]]);
    it.turned(
        (at(0.05, 0.48, 0.0), at(0.25, 1.0, 0.0)),
        &[
            (0.0, 0.08),
            (0.05, 0.1),
            (0.07, 0.08),
            (0.12, 0.1),
            (0.14, 0.08),
            (0.2, 0.09),
        ],
        10,
        STEEL,
    );
    it.bevelled(at(0.12, 0.8, 0.0), at(0.42, 0.18, 0.2), 0.06, color);
    it.bevelled(at(-0.28, 0.77, 0.0), at(0.44, 0.08, 0.2), 0.03, DARK);
    rods(
        it,
        0.025,
        IRON,
        &[
            [-0.5, 0.29, 0.1, 0.1, 0.24, 0.1],
            [-0.35, 0.7, 0.0, 0.1, 0.24, 0.0],
            [0.34, 0.84, 0.0, 0.44, 0.45, 0.0],
            [-0.35, 0.7, 0.0, 0.34, 0.84, 0.0],
        ],
    );
    rods(
        it,
        0.018,
        STEEL,
        &[
            [0.34, 0.9, -0.3, 0.36, 0.95, 0.0],
            [0.36, 0.95, 0.0, 0.34, 0.9, 0.28],
            [0.1, 0.3, -0.14, -0.5, 0.24, -0.16],
        ],
    );
    orbs(it, WHITE, &[[0.44, 0.82, 0.0, 0.14, 0.16, 0.16]]);
    boxes(it, shade(WOOD, 1.5), &[[0.42, 0.01, 0.0, 0.2, 0.4, 0.24]]);
    rings(it, Vec3::Y, (0.24, 0.045), DARK, &[[0.46, 0.05, -0.02]]);
    cans(it, RED, &[[-0.15, 0.01, -0.22, 0.07, 0.08]]);
}

/// Tents, bags and a lamp for camping.
pub(crate) fn camping_things_on_a_shelf(it: &mut Solid, color: Color) {
    boxes(
        it,
        WOOD,
        &[
            [0.62, 0.0, 0.0, 0.05, 1.5, 0.46],
            [-0.62, 0.0, 0.0, 0.05, 1.5, 0.46],
        ],
    );
    boxes(
        it,
        WOOD,
        &[
            [0.0, 0.1, 0.0, 1.2, 0.03, 0.46],
            [0.0, 0.6, 0.0, 1.2, 0.03, 0.46],
            [0.0, 1.1, 0.0, 1.2, 0.03, 0.46],
        ],
    );
    for (x, _, number) in each(3, 1) {
        it.turned(
            (at(x * 0.38, 0.27, -0.2), Vec3::Z),
            &[(0.0, 0.08), (0.03, 0.13), (0.4, 0.13), (0.43, 0.08)],
            12,
            [color, ORANGE, BLUE][usize::from(number)],
        );
    }
    boxes(it, color, &[[-0.35, 0.63, 0.0, 0.42, 0.26, 0.36]]);
    boxes(it, WHITE, &[[-0.35, 0.89, 0.0, 0.44, 0.05, 0.38]]);
    boxes(it, DARK, &[[0.2, 0.63, 0.0, 0.44, 0.1, 0.3]]);
    rings(
        it,
        Vec3::Y,
        (0.08, 0.01),
        IRON,
        &[
            [0.1, 0.74, 0.0],
            [-0.1, 0.74, 0.0],
            [0.3, 0.74, 0.0],
            [-0.3, 0.74, 0.0],
        ],
    );
    cans(it, GLOW, &[[0.48, 0.68, 0.0, 0.05, 0.1]]);
    cans(
        it,
        DARK,
        &[[0.48, 0.63, 0.0, 0.06, 0.05], [0.48, 0.78, 0.0, 0.06, 0.03]],
    );
    it.bevelled(at(-0.3, 1.34, 0.0), at(0.4, 0.42, 0.26), 0.08, color);
    boxes(
        it,
        shade(color, 0.7),
        &[[-0.3, 1.2, -0.15, 0.26, 0.18, 0.06]],
    );
    cans(it, RED, &[[0.2, 1.13, 0.0, 0.09, 0.22]]);
    cans(it, STEEL, &[[0.2, 1.35, 0.0, 0.03, 0.05]]);
}

/// Drums, a guitar and an amplifier.
pub(crate) fn band_in_the_garage(it: &mut Solid, color: Color) {
    it.turned(
        (at(-0.35, 0.3, -0.18), Vec3::Z),
        &[(0.0, 0.28), (0.02, 0.3), (0.36, 0.3), (0.38, 0.28)],
        18,
        RED,
    );
    it.turned(
        (at(-0.35, 0.3, -0.19), Vec3::Z),
        &[(0.0, 0.27), (0.012, 0.27)],
        18,
        CREAM,
    );
    cans(
        it,
        RED,
        &[
            [-0.5, 0.62, 0.0, 0.13, 0.16],
            [-0.22, 0.62, 0.0, 0.12, 0.15],
            [-0.68, 0.3, 0.0, 0.15, 0.2],
        ],
    );
    cans(
        it,
        CREAM,
        &[
            [-0.5, 0.78, 0.0, 0.125, 0.01],
            [-0.22, 0.77, 0.0, 0.115, 0.01],
            [-0.68, 0.5, 0.0, 0.145, 0.01],
        ],
    );
    rods(it, 0.01, STEEL, &[[0.0, 0.0, 0.1, 0.0, 1.0, 0.1]]);
    upright(
        it,
        at(0.0, 1.0, 0.1),
        &[(0.0, 0.2), (0.03, 0.03)],
        16,
        BRASS,
    );
    boxes(
        it,
        color,
        &[
            [0.5, 0.0, 0.05, 0.5, 0.52, 0.32],
            [0.5, 0.54, 0.05, 0.4, 0.22, 0.26],
        ],
    );
    boxes(
        it,
        shade(color, 2.0),
        &[[0.5, 0.06, -0.115, 0.42, 0.32, 0.01]],
    );
    boxes(it, BRASS, &[[0.5, 0.42, -0.115, 0.42, 0.06, 0.01]]);
    turned(it, at(0.28, 0.02, -0.2), (at(-1.0, 0.0, 0.16), 0.2), |it| {
        boxes(it, YELLOW, &[[0.0, 0.0, 0.0, 0.28, 0.36, 0.05]]);
        boxes(
            it,
            WOOD,
            &[
                [0.0, 0.36, 0.0, 0.05, 0.5, 0.03],
                [0.0, 0.86, 0.0, 0.08, 0.14, 0.03],
            ],
        );
        boxes(it, DARK, &[[0.0, 0.1, -0.03, 0.1, 0.16, 0.006]]);
    });
}

/// A big vacuum with its hose, and a broom.
pub(crate) fn workshop_shop_vacuum(it: &mut Solid, color: Color) {
    upright(
        it,
        at(0.0, 0.08, 0.0),
        &[(0.0, 0.2), (0.3, 0.22), (0.32, 0.24)],
        16,
        DARK,
    );
    upright(
        it,
        at(0.0, 0.4, 0.0),
        &[(0.0, 0.24), (0.12, 0.22), (0.2, 0.12), (0.22, 0.0)],
        16,
        color,
    );
    wheels(
        it,
        (0.04, 0.03),
        STEEL,
        &[
            [0.16, 0.04, 0.16],
            [-0.16, 0.04, 0.16],
            [0.16, 0.04, -0.16],
            [-0.16, 0.04, -0.16],
        ],
    );
    it.pipe(
        &[
            at(0.0, 0.36, -0.22),
            at(-0.1, 0.3, -0.32),
            at(-0.34, 0.12, -0.24),
            at(-0.44, 0.1, 0.0),
            at(-0.42, 0.5, 0.15),
            at(-0.42, 0.85, 0.2),
        ],
        0.03,
        6,
        DARK,
    );
    boxes(it, DARK, &[[-0.42, 0.84, 0.2, 0.26, 0.04, 0.07]]);
    rods(
        it,
        0.013,
        shade(WOOD, 1.5),
        &[[0.45, 0.15, 0.05, 0.42, 1.4, 0.22]],
    );
    boxes(it, WOOD, &[[0.45, 0.1, 0.04, 0.34, 0.06, 0.06]]);
    two_sided(
        it,
        &[
            at(0.28, 0.1, 0.0),
            at(0.62, 0.1, 0.0),
            at(0.65, 0.0, -0.02),
            at(0.25, 0.0, -0.02),
        ],
        YELLOW,
    );
    two_sided(
        it,
        &[
            at(0.28, 0.1, 0.07),
            at(0.62, 0.1, 0.07),
            at(0.65, 0.0, 0.09),
            at(0.25, 0.0, 0.09),
        ],
        shade(YELLOW, 0.8),
    );
}

/// Old furniture under a sheet.
pub(crate) fn old_things_under_a_sheet(it: &mut Solid, color: Color) {
    it.bevelled(at(-0.25, 0.4, 0.0), at(0.95, 0.78, 0.55), 0.12, color);
    it.bevelled(
        at(-0.45, 0.85, 0.05),
        at(0.5, 0.35, 0.4),
        0.12,
        shade(color, 1.05),
    );
    for (x, _, number) in each(7, 1) {
        two_sided(
            it,
            &[
                at(
                    -0.25 + x * 0.15 - 0.08,
                    0.0,
                    -0.33 - f32::from(number % 2) * 0.04,
                ),
                at(
                    -0.25 + x * 0.15 + 0.08,
                    0.0,
                    -0.33 - f32::from(number % 2) * 0.03,
                ),
                at(-0.25 + x * 0.14, 0.7, -0.265),
            ],
            shade(color, 0.8),
        );
    }
    boxes(
        it,
        WOOD,
        &[
            [0.0, 0.0, 0.2, 0.01, 0.02, 0.01],
            [-0.0, 0.0, 0.2, 0.01, 0.02, 0.01],
            [0.0, 0.0, -0.2, 0.01, 0.02, 0.01],
            [-0.0, 0.0, -0.2, 0.01, 0.02, 0.01],
        ],
    );
    boxes(
        it,
        WOOD,
        &[
            [0.56, 0.0, 0.18, 0.05, 0.45, 0.05],
            [0.56, 0.0, -0.18, 0.05, 0.45, 0.05],
            [0.3, 0.0, 0.18, 0.05, 0.45, 0.05],
            [0.3, 0.0, -0.18, 0.05, 0.45, 0.05],
        ],
    );
    boxes(it, shade(WOOD, 1.3), &[[0.43, 0.45, 0.0, 0.36, 0.05, 0.42]]);
    boxes(it, shade(WOOD, 1.3), &[[0.43, 0.5, 0.19, 0.36, 0.5, 0.04]]);
    boxes(it, CLAY, &[[0.43, 0.5, -0.02, 0.2, 0.14, 0.2]]);
}
