//! What stands in restaurants.

use super::bits::{
    BLUE, BRASS, CREAM, CRUST, DARK, GREEN, LEAF, ORANGE, PANE, RED, YELLOW, each, gay, turns,
    two_sided, upright,
};
use super::fits::{boxes, cans, labels, orbs, rods};
use super::parts::{VIOLET, words};
use super::{IRON, STEEL, WHITE, WOOD, at};
use crate::solid::{Color, Solid, shade};

/// Two soft benches with a table between them.
pub(crate) fn diner_booth(it: &mut Solid, color: Color) {
    for side in [-1.0_f32, 1.0] {
        boxes(it, DARK, &[[side * 0.72, 0.0, 0.0, 0.5, 0.12, 1.15]]);
        boxes(
            it,
            shade(color, 0.8),
            &[[side * 0.72, 0.12, 0.0, 0.55, 0.22, 1.2]],
        );
        it.bevelled(at(side * 0.7, 0.41, 0.0), at(0.56, 0.15, 1.2), 0.05, color);
        boxes(
            it,
            shade(color, 0.8),
            &[[side * 0.98, 0.12, 0.0, 0.12, 0.95, 1.2]],
        );
        for (_, z, _) in each(1, 5) {
            it.bevelled(
                at(side * 0.89, 0.78, z * 0.235),
                at(0.11, 0.56, 0.225),
                0.04,
                color,
            );
        }
        boxes(it, STEEL, &[[side * 0.97, 1.07, 0.0, 0.16, 0.03, 1.22]]);
    }
    cans(it, STEEL, &[[0.0, 0.0, 0.0, 0.28, 0.03]]);
    cans(it, STEEL, &[[0.0, 0.03, 0.0, 0.05, 0.67]]);
    boxes(it, WHITE, &[[0.0, 0.7, 0.0, 0.78, 0.04, 1.15]]);
    boxes(it, STEEL, &[[0.0, 0.705, 0.0, 0.8, 0.03, 1.17]]);
    boxes(it, STEEL, &[[0.0, 0.74, 0.42, 0.2, 0.12, 0.1]]);
    cans(it, RED, &[[-0.15, 0.74, 0.42, 0.03, 0.16]]);
    cans(it, shade(YELLOW, 1.1), &[[0.16, 0.74, 0.42, 0.028, 0.15]]);
    upright(
        it,
        at(-0.2, 0.74, -0.2),
        &[(0.0, 0.03), (0.08, 0.04)],
        10,
        WHITE,
    );
}

/// A counter with round stools before it.
pub(crate) fn diner_counter(it: &mut Solid, color: Color) {
    boxes(it, color, &[[0.0, 0.0, 0.15, 2.6, 0.95, 0.5]]);
    boxes(
        it,
        STEEL,
        &[
            [0.0, 0.15, -0.105, 2.6, 0.04, 0.02],
            [0.0, 0.5, -0.105, 2.6, 0.04, 0.02],
            [0.0, 0.8, -0.105, 2.6, 0.04, 0.02],
        ],
    );
    boxes(it, WHITE, &[[0.0, 0.95, 0.1, 2.7, 0.05, 0.7]]);
    boxes(it, STEEL, &[[0.0, 0.955, 0.1, 2.72, 0.035, 0.72]]);
    for (x, _, number) in each(4, 1) {
        let x = x * 0.64;
        cans(it, STEEL, &[[x, 0.0, -0.55, 0.2, 0.025]]);
        cans(it, STEEL, &[[x, 0.025, -0.55, 0.035, 0.6]]);
        upright(
            it,
            at(x, 0.25, -0.55),
            &[(0.0, 0.14), (0.01, 0.155), (0.02, 0.14)],
            12,
            STEEL,
        );
        upright(
            it,
            at(x, 0.6, -0.55),
            &[(0.0, 0.1), (0.04, 0.18), (0.07, 0.18)],
            16,
            STEEL,
        );
        upright(
            it,
            at(x, 0.67, -0.55),
            &[(0.0, 0.18), (0.05, 0.18), (0.08, 0.14)],
            16,
            shade(RED, 1.1),
        );
        if number != 2 {
            cans(it, WHITE, &[[x, 1.0, -0.05, 0.12, 0.012]]);
            cans(it, CRUST, &[[x, 1.012, -0.05, 0.07, 0.04]]);
            upright(
                it,
                at(x + 0.2, 1.0, 0.0),
                &[(0.0, 0.03), (0.09, 0.04)],
                10,
                WHITE,
            );
        }
    }
    boxes(it, STEEL, &[[0.32, 1.0, 0.15, 0.14, 0.13, 0.1]]);
    cans(it, RED, &[[0.45, 1.0, 0.15, 0.03, 0.16]]);
}

/// A counter where small plates go past.
pub(crate) fn sushi_belt(it: &mut Solid, color: Color) {
    boxes(it, color, &[[0.0, 0.0, 0.0, 2.6, 0.88, 0.9]]);
    boxes(it, shade(color, 1.3), &[[0.0, 0.88, -0.38, 2.7, 0.05, 0.5]]);
    boxes(it, DARK, &[[0.0, 0.93, 0.1, 2.6, 0.05, 0.36]]);
    boxes(
        it,
        STEEL,
        &[
            [0.0, 0.93, -0.1, 2.6, 0.09, 0.02],
            [0.0, 0.93, 0.3, 2.6, 0.09, 0.02],
        ],
    );
    for (x, _, number) in each(7, 1) {
        let x = x * 0.36;
        upright(
            it,
            at(x, 0.98, 0.1),
            &[(0.0, 0.07), (0.02, 0.12), (0.025, 0.12), (0.012, 0.06)],
            12,
            gay(number),
        );
        for side in [-0.035_f32, 0.035] {
            boxes(it, WHITE, &[[x + side, 0.995, 0.1, 0.035, 0.03, 0.075]]);
            boxes(
                it,
                if number % 3 == 0 {
                    ORANGE
                } else if number % 3 == 1 {
                    shade(RED, 1.2)
                } else {
                    DARK
                },
                &[[x + side, 1.025, 0.1, 0.04, 0.015, 0.085]],
            );
        }
        if number % 2 == 0 {
            upright(
                it,
                at(x, 0.98, 0.1),
                &[(0.0, 0.13), (0.05, 0.13), (0.1, 0.08), (0.12, 0.02)],
                12,
                PANE,
            );
        }
    }
    for (x, _, number) in each(4, 1) {
        boxes(it, DARK, &[[x * 0.66, 0.93, -0.42, 0.24, 0.012, 0.16]]);
        upright(
            it,
            at(x * 0.66 + 0.2, 0.93, -0.42),
            &[(0.0, 0.03), (0.08, 0.035)],
            10,
            shade(gay(number + 1), 0.6),
        );
        rods(
            it,
            0.004,
            WOOD,
            &[
                [0.05 + x * 0.66, 0.95, -0.5, 0.05 + x * 0.66, 0.95, -0.34],
                [
                    -(0.05 + x * 0.66),
                    0.95,
                    -0.5,
                    -(0.05 + x * 0.66),
                    0.95,
                    -0.34,
                ],
            ],
        );
    }
}

/// A cold counter of salads to help oneself.
pub(crate) fn salad_bar(it: &mut Solid, color: Color) {
    boxes(it, color, &[[0.0, 0.1, 0.0, 2.2, 0.72, 1.0]]);
    boxes(
        it,
        IRON,
        &[
            [0.9, 0.0, 0.35, 0.1, 0.1, 0.1],
            [-0.9, 0.0, 0.35, 0.1, 0.1, 0.1],
            [0.9, 0.0, -0.35, 0.1, 0.1, 0.1],
            [-0.9, 0.0, -0.35, 0.1, 0.1, 0.1],
        ],
    );
    boxes(it, STEEL, &[[0.0, 0.82, 0.0, 2.3, 0.04, 1.1]]);
    boxes(it, WHITE, &[[0.0, 0.8, 0.0, 2.1, 0.065, 0.7]]);
    for (x, z, number) in each(6, 2) {
        let (x, z) = (x * 0.34, z * 0.32);
        boxes(it, STEEL, &[[x, 0.86, z, 0.3, 0.012, 0.28]]);
        boxes(
            it,
            if number % 6 == 0 {
                shade(GREEN, 1.7)
            } else if number % 6 == 1 {
                shade(RED, 1.2)
            } else if number % 6 == 2 {
                YELLOW
            } else if number % 6 == 3 {
                ORANGE
            } else if number % 6 == 4 {
                CREAM
            } else {
                shade(DARK, 4.0)
            },
            &[[x, 0.87, z, 0.26, 0.03, 0.24]],
        );
        for (a, b, piece) in each(3, 3) {
            if piece % 2 == 0 {
                boxes(
                    it,
                    if number % 6 == 0 {
                        shade(GREEN, 2.3)
                    } else if number % 6 == 1 {
                        shade(RED, 1.6)
                    } else if number % 6 == 2 {
                        shade(YELLOW, 0.8)
                    } else if number % 6 == 3 {
                        shade(ORANGE, 1.3)
                    } else if number % 6 == 4 {
                        WHITE
                    } else {
                        VIOLET
                    },
                    &[[x + a * 0.075, 0.89, z + b * 0.07, 0.05, 0.03, 0.05]],
                );
            }
        }
    }
    boxes(
        it,
        STEEL,
        &[
            [1.05, 0.86, 0.0, 0.04, 0.55, 0.04],
            [-1.05, 0.86, 0.0, 0.04, 0.55, 0.04],
        ],
    );
    two_sided(
        it,
        &[
            at(-1.1, 1.4, 0.0),
            at(1.1, 1.4, 0.0),
            at(1.1, 1.22, -0.5),
            at(-1.1, 1.22, -0.5),
        ],
        PANE,
    );
    two_sided(
        it,
        &[
            at(-1.1, 1.4, 0.0),
            at(1.1, 1.4, 0.0),
            at(1.1, 1.22, 0.5),
            at(-1.1, 1.22, 0.5),
        ],
        PANE,
    );
    cans(it, WHITE, &[[-0.95, 0.86, -0.44, 0.12, 0.12]]);
}

/// A machine that pours fizzy drinks.
pub(crate) fn drinks_fountain(it: &mut Solid, color: Color) {
    boxes(it, WOOD, &[[0.0, 0.0, 0.0, 1.2, 0.85, 0.65]]);
    boxes(it, IRON, &[[0.0, 0.85, 0.0, 1.26, 0.05, 0.7]]);
    boxes(it, color, &[[0.0, 0.9, 0.1, 0.95, 0.75, 0.42]]);
    boxes(it, color, &[[0.0, 1.38, -0.12, 0.95, 0.27, 0.2]]);
    boxes(it, STEEL, &[[0.0, 0.9, -0.14, 0.95, 0.05, 0.2]]);
    boxes(
        it,
        shade(STEEL, 0.8),
        &[[0.0, 0.95, -0.112, 0.9, 0.42, 0.02]],
    );
    for (x, _, number) in each(6, 1) {
        labels(it, gay(number + 1), &[[x * 0.15, 1.53, -0.222, 0.13, 0.17]]);
        upright(
            it,
            at(x * 0.15, 1.28, -0.16),
            &[(0.0, 0.018), (0.1, 0.028)],
            8,
            DARK,
        );
        boxes(it, IRON, &[[x * 0.15, 1.3, -0.2, 0.03, 0.07, 0.02]]);
    }
    upright(
        it,
        at(-0.38, 0.95, -0.16),
        &[(0.0, 0.032), (0.12, 0.042)],
        10,
        WHITE,
    );
    upright(
        it,
        at(-0.37, 1.07, -0.16),
        &[(0.0, 0.04), (0.01, 0.04)],
        10,
        RED,
    );
    for tower in 0..3_u8 {
        upright(
            it,
            at(0.54, 0.9, -0.2 + f32::from(tower) * 0.14),
            &[(0.0, 0.032), (0.3, 0.05), (0.31, 0.05)],
            10,
            WHITE,
        );
    }
}

/// A bin with trays stacked on top.
pub(crate) fn tray_stand(it: &mut Solid, color: Color) {
    boxes(it, color, &[[0.0, 0.0, 0.0, 0.7, 1.15, 0.6]]);
    boxes(it, shade(color, 0.5), &[[0.0, 1.15, 0.0, 0.74, 0.03, 0.64]]);
    boxes(it, DARK, &[[0.0, 0.78, -0.302, 0.44, 0.24, 0.02]]);
    boxes(
        it,
        shade(color, 1.3),
        &[[0.0, 0.12, -0.305, 0.58, 0.58, 0.02]],
    );
    labels(it, WHITE, &[[0.0, 0.73, -0.316, 0.44, 0.07]]);
    words(it, at(0.0, 0.73, -0.32), 0.05, "THANKS", DARK);
    for level in 0..7_u8 {
        boxes(
            it,
            if level % 3 == 0 {
                shade(ORANGE, 0.7)
            } else {
                shade(CRUST, 0.7)
            },
            &[[
                f32::from(level % 2) * 0.012,
                1.18 + f32::from(level) * 0.024,
                0.0,
                0.5,
                0.018,
                0.38,
            ]],
        );
    }
}

/// A stand of sauces, straws and napkins.
pub(crate) fn sauce_stand(it: &mut Solid, color: Color) {
    boxes(it, WOOD, &[[0.0, 0.0, 0.0, 1.0, 0.9, 0.5]]);
    boxes(it, color, &[[0.0, 0.9, 0.0, 1.06, 0.04, 0.56]]);
    for (x, tone) in [(-0.4_f32, RED), (-0.26, YELLOW), (-0.12, shade(CRUST, 0.6))] {
        cans(it, STEEL, &[[x, 0.94, 0.1, 0.055, 0.2]]);
        upright(
            it,
            at(x, 1.14, 0.1),
            &[(0.0, 0.05), (0.05, 0.02), (0.09, 0.02)],
            10,
            tone,
        );
        rods(it, 0.01, tone, &[[x, 1.2, 0.1, x, 1.19, 0.0]]);
    }
    boxes(it, IRON, &[[0.08, 0.94, 0.1, 0.16, 0.15, 0.14]]);
    labels(it, WHITE, &[[0.08, 1.02, 0.028, 0.1, 0.1]]);
    upright(
        it,
        at(0.3, 0.94, 0.12),
        &[(0.0, 0.05), (0.16, 0.055)],
        10,
        PANE,
    );
    for (sin, cos, number) in turns(7) {
        rods(
            it,
            0.005,
            gay(number),
            &[[
                0.3 + sin * 0.02,
                0.96,
                0.12 + cos * 0.02,
                0.3 + sin * 0.045,
                1.17,
                0.12 + cos * 0.045,
            ]],
        );
    }
    for (x, _, number) in each(3, 1) {
        boxes(it, IRON, &[[0.3 + x * 0.09, 0.94, -0.14, 0.08, 0.07, 0.14]]);
        for spot in 0..3_u8 {
            boxes(
                it,
                if number == 1 { WHITE } else { CREAM },
                &[[
                    0.28 + x * 0.09 + f32::from(spot) * 0.018,
                    0.96,
                    -0.14,
                    0.01,
                    0.1,
                    0.012,
                ]],
            );
        }
    }
    for (x, _, _) in each(4, 1) {
        upright(
            it,
            at(x * 0.1 - 0.27, 0.94, -0.16),
            &[(0.0, 0.025), (0.03, 0.035)],
            8,
            WHITE,
        );
    }
}

/// A round table laid for a feast.
pub(crate) fn banquet_table(it: &mut Solid, color: Color) {
    upright(
        it,
        at(0.0, 0.0, 0.0),
        &[(0.0, 0.96), (0.74, 0.9)],
        20,
        color,
    );
    upright(
        it,
        at(0.0, 0.74, 0.0),
        &[(0.0, 0.9), (0.01, 0.9)],
        20,
        shade(color, 1.05),
    );
    for (sin, cos, number) in turns(6) {
        cans(it, WHITE, &[[sin * 0.65, 0.75, cos * 0.65, 0.13, 0.012]]);
        cans(
            it,
            if number % 2 == 0 { BRASS } else { BLUE },
            &[[sin * 0.65, 0.762, cos * 0.65, 0.08, 0.006]],
        );
        upright(
            it,
            at(sin * 0.43 + cos * 0.1, 0.75, cos * 0.43 - sin * 0.1),
            &[
                (0.0, 0.03),
                (0.008, 0.006),
                (0.1, 0.006),
                (0.13, 0.035),
                (0.2, 0.03),
            ],
            8,
            PANE,
        );
    }
    upright(
        it,
        at(0.0, 0.75, 0.0),
        &[(0.0, 0.1), (0.02, 0.03), (0.2, 0.03), (0.24, 0.12)],
        12,
        BRASS,
    );
    for (sin, cos, number) in turns(8) {
        orbs(
            it,
            gay(number + 1),
            &[[
                sin * 0.1,
                1.05 + f32::from(number % 3) * 0.03,
                cos * 0.1,
                0.12,
                0.11,
                0.12,
            ]],
        );
    }
    orbs(it, WHITE, &[[0.0, 1.14, 0.0, 0.14, 0.12, 0.14]]);
    for (sin, cos, _) in turns(5) {
        rods(
            it,
            0.008,
            LEAF,
            &[[sin * 0.08, 1.0, cos * 0.08, sin * 0.2, 0.96, cos * 0.2]],
        );
    }
}

/// A table with a grill set in the middle.
pub(crate) fn grill_table(it: &mut Solid, color: Color) {
    boxes(
        it,
        color,
        &[
            [0.55, 0.0, 0.35, 0.07, 0.7, 0.07],
            [-0.55, 0.0, 0.35, 0.07, 0.7, 0.07],
            [0.55, 0.0, -0.35, 0.07, 0.7, 0.07],
            [-0.55, 0.0, -0.35, 0.07, 0.7, 0.07],
        ],
    );
    boxes(it, shade(color, 1.2), &[[0.0, 0.7, 0.0, 1.3, 0.05, 0.9]]);
    cans(it, STEEL, &[[0.0, 0.74, 0.0, 0.24, 0.03]]);
    cans(it, DARK, &[[0.0, 0.765, 0.0, 0.2, 0.01]]);
    for spot in 0..8_u8 {
        rods(
            it,
            0.006,
            STEEL,
            &[[
                -0.19,
                0.785,
                f32::from(spot) * 0.045 - 0.157,
                0.19,
                0.785,
                f32::from(spot) * 0.045 - 0.157,
            ]],
        );
    }
    for (x, z, number) in each(3, 2) {
        boxes(
            it,
            if number % 2 == 0 {
                shade(RED, 0.8)
            } else {
                shade(CRUST, 0.7)
            },
            &[[x * 0.1, 0.79, z * 0.1, 0.08, 0.015, 0.05]],
        );
    }
    rods(
        it,
        0.04,
        STEEL,
        &[
            [0.0, 0.74, 0.4, 0.0, 1.45, 0.4],
            [0.0, 1.45, 0.4, 0.0, 1.45, 0.0],
        ],
    );
    upright(
        it,
        at(0.0, 1.32, 0.0),
        &[(0.0, 0.2), (0.03, 0.2), (0.12, 0.06)],
        16,
        STEEL,
    );
    for (x, z, number) in each(2, 2) {
        cans(it, WHITE, &[[x * 0.86, 0.75, z * 0.62, 0.1, 0.012]]);
        rods(
            it,
            0.004,
            WOOD,
            &[
                [0.31, 0.76, z * 0.62 - 0.08, 0.31, 0.76, z * 0.62 + 0.1],
                [-0.31, 0.76, z * 0.62 - 0.08, -0.31, 0.76, z * 0.62 + 0.1],
            ],
        );
        upright(
            it,
            at(x * 0.56 + 0.02, 0.75, z * 0.5),
            &[(0.0, 0.03), (0.04, 0.05)],
            10,
            DARK,
        );
        cans(it, gay(number), &[[x * 0.86, 0.762, z * 0.62, 0.05, 0.02]]);
    }
}
