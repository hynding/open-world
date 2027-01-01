//! Furniture of living rooms and bedrooms.

use super::bits::{
    BLUE, BRASS, CLAY, CREAM, CRUST, DARK, GREEN, LEAF, LINEN, PANE, RED, YELLOW, corners, cushion,
    each, gay, settle, turned, turns, two_sided, upright,
};
use super::fits::{boxes, cans, drawers, labels, orbs, rods};
use super::parts::crown;
use super::{IRON, STEEL, WHITE, WOOD, at};
use crate::solid::{Color, Solid, shade};
use ow_math::Vec3;

/// A bed that is a sofa by day.
pub(crate) fn day_bed(it: &mut Solid, color: Color) {
    boxes(
        it,
        color,
        &[
            [0.98, 0.0, 0.0, 0.06, 0.8, 0.95],
            [-0.98, 0.0, 0.0, 0.06, 0.8, 0.95],
        ],
    );
    boxes(
        it,
        color,
        &[
            [0.0, 0.25, 0.45, 1.96, 0.5, 0.05],
            [0.0, 0.22, 0.0, 1.96, 0.1, 0.95],
        ],
    );
    it.bevelled(at(0.0, 0.42, -0.01), at(1.9, 0.2, 0.9), 0.05, LINEN);
    for (x, _, number) in each(3, 1) {
        cushion(
            it,
            at(x * 0.58, 0.68, 0.3),
            at(0.54, 0.42, 0.18),
            if number == 1 {
                YELLOW
            } else {
                shade(BLUE, 1.6)
            },
        );
    }
    boxes(
        it,
        LINEN,
        &[
            [0.82, 0.52, -0.05, 0.2, 0.2, 0.7],
            [-0.82, 0.52, -0.05, 0.2, 0.2, 0.7],
        ],
    );
    boxes(
        it,
        shade(RED, 0.8),
        &[[0.55, 0.525, -0.1, 0.45, 0.03, 0.92]],
    );
    drawers(
        it,
        [-0.9, 0.04, -0.45],
        (1.8, 0.2),
        (2, 1),
        shade(color, 1.2),
    );
}

/// A bed that folds down out of a cupboard.
pub(crate) fn wall_bed(it: &mut Solid, color: Color) {
    boxes(
        it,
        color,
        &[
            [0.85, 0.0, 0.25, 0.06, 2.2, 0.5],
            [-0.85, 0.0, 0.25, 0.06, 2.2, 0.5],
        ],
    );
    boxes(
        it,
        color,
        &[
            [0.0, 2.14, 0.25, 1.76, 0.06, 0.5],
            [0.0, 0.0, 0.48, 1.7, 2.2, 0.03],
        ],
    );
    boxes(
        it,
        shade(color, 0.9),
        &[[0.0, 0.28, -0.75, 1.56, 0.08, 2.0]],
    );
    it.bevelled(at(0.0, 0.47, -0.75), at(1.5, 0.22, 1.94), 0.06, WHITE);
    it.bevelled(
        at(0.0, 0.51, -1.0),
        at(1.56, 0.19, 1.46),
        0.06,
        [0.1, 0.25, 0.4, 1.0],
    );
    boxes(
        it,
        IRON,
        &[
            [0.7, 0.0, -1.65, 0.05, 0.28, 0.05],
            [-0.7, 0.0, -1.65, 0.05, 0.28, 0.05],
        ],
    );
    for x in [-0.37_f32, 0.37] {
        cushion(it, at(x, 0.65, 0.0), at(0.62, 0.15, 0.4), WHITE);
    }
    boxes(
        it,
        WOOD,
        &[
            [0.0, 1.3, 0.36, 1.6, 0.03, 0.22],
            [0.0, 1.7, 0.36, 1.6, 0.03, 0.22],
        ],
    );
    for (x, _, number) in each(9, 1) {
        boxes(
            it,
            shade(gay(number), 0.8),
            &[[
                x * 0.06 - 0.4,
                1.33,
                0.36,
                0.045,
                0.2 + f32::from(number % 3) * 0.03,
                0.16,
            ]],
        );
    }
    upright(
        it,
        at(0.5, 1.33, 0.36),
        &[(0.0, 0.06), (0.12, 0.08)],
        10,
        CLAY,
    );
    crown(
        it,
        at(0.5, 1.52, 0.36),
        at(0.24, 0.2, 0.2),
        5,
        shade(LEAF, 1.5),
    );
}

/// A cabinet of bottles and glasses.
pub(crate) fn drinks_cabinet(it: &mut Solid, color: Color) {
    boxes(
        it,
        color,
        &[
            [0.42, 0.0, 0.17, 0.05, 0.2, 0.05],
            [-0.42, 0.0, 0.17, 0.05, 0.2, 0.05],
            [0.42, 0.0, -0.17, 0.05, 0.2, 0.05],
            [-0.42, 0.0, -0.17, 0.05, 0.2, 0.05],
        ],
    );
    boxes(
        it,
        color,
        &[
            [0.0, 0.2, 0.0, 1.0, 0.7, 0.45],
            [0.0, 1.5, 0.0, 1.0, 0.04, 0.42],
            [0.0, 0.9, 0.2, 1.0, 0.6, 0.03],
        ],
    );
    boxes(
        it,
        color,
        &[
            [0.485, 0.9, 0.0, 0.03, 0.62, 0.42],
            [-0.485, 0.9, 0.0, 0.03, 0.62, 0.42],
        ],
    );
    drawers(
        it,
        [-0.46, 0.24, -0.225],
        (0.92, 0.6),
        (2, 1),
        shade(color, 1.3),
    );
    labels(it, PANE, &[[0.0, 1.2, 0.18, 0.9, 0.5]]);
    boxes(it, shade(color, 1.2), &[[0.0, 1.2, 0.08, 0.95, 0.02, 0.2]]);
    for (x, _, number) in each(6, 1) {
        let tone = [
            shade(GREEN, 0.6),
            CRUST,
            PANE,
            RED,
            shade(YELLOW, 0.8),
            DARK,
        ][usize::from(number % 6)];
        upright(
            it,
            at(x * 0.13, 0.9, 0.05),
            &[(0.0, 0.035), (0.18, 0.035), (0.23, 0.012), (0.3, 0.012)],
            9,
            tone,
        );
        labels(it, CREAM, &[[x * 0.13, 1.0, 0.013, 0.05, 0.07]]);
    }
    for (x, _, _) in each(6, 1) {
        upright(
            it,
            at(x * 0.13, 1.22, 0.08),
            &[
                (0.0, 0.03),
                (0.006, 0.005),
                (0.07, 0.005),
                (0.1, 0.035),
                (0.17, 0.03),
            ],
            8,
            PANE,
        );
    }
    boxes(it, STEEL, &[[0.25, 0.9, -0.14, 0.28, 0.015, 0.12]]);
    cans(it, STEEL, &[[0.25, 0.915, -0.14, 0.04, 0.17]]);
}

/// A chest with blankets in it.
pub(crate) fn blanket_box(it: &mut Solid, color: Color) {
    boxes(it, color, &[[0.0, 0.0, 0.0, 1.1, 0.06, 0.5]]);
    boxes(
        it,
        color,
        &[
            [0.53, 0.06, 0.0, 0.04, 0.42, 0.48],
            [-0.53, 0.06, 0.0, 0.04, 0.42, 0.48],
        ],
    );
    boxes(
        it,
        color,
        &[
            [0.0, 0.06, 0.23, 1.1, 0.42, 0.03],
            [0.0, 0.06, -0.23, 1.1, 0.42, 0.03],
        ],
    );
    turned(it, at(0.0, 0.48, 0.24), (Vec3::X, 1.25), |it| {
        it.bevelled(at(0.0, 0.02, -0.25), at(1.14, 0.04, 0.52), 0.01, color);
    });
    it.bevelled(at(-0.2, 0.45, 0.0), at(0.56, 0.16, 0.38), 0.05, RED);
    it.bevelled(at(0.28, 0.44, 0.0), at(0.42, 0.14, 0.38), 0.05, CREAM);
    it.bevelled(
        at(-0.15, 0.56, 0.0),
        at(0.5, 0.09, 0.34),
        0.04,
        shade(BLUE, 1.5),
    );
    two_sided(
        it,
        &[
            at(-0.45, 0.52, -0.2),
            at(-0.05, 0.52, -0.2),
            at(-0.05, 0.2, -0.27),
            at(-0.45, 0.2, -0.27),
        ],
        shade(RED, 1.1),
    );
    boxes(
        it,
        BRASS,
        &[
            [0.0, 0.36, 0.248, 0.1, 0.08, 0.01],
            [0.0, 0.36, -0.248, 0.1, 0.08, 0.01],
        ],
    );
}

/// Shelves that lean like a ladder.
pub(crate) fn ladder_shelf(it: &mut Solid, color: Color) {
    rods(
        it,
        0.018,
        color,
        &[
            [0.35, 0.0, -0.3, 0.35, 1.9, 0.2],
            [-0.35, 0.0, -0.3, -0.35, 1.9, 0.2],
        ],
    );
    rods(
        it,
        0.018,
        color,
        &[
            [0.35, 0.0, 0.2, 0.35, 1.9, 0.2],
            [-0.35, 0.0, 0.2, -0.35, 1.9, 0.2],
        ],
    );
    for level in 0..5_u8 {
        let y = 0.3 + f32::from(level) * 0.36;
        let near = -0.3 + y * 0.263;
        boxes(
            it,
            color,
            &[[0.0, y, (near + 0.22) * 0.5, 0.74, 0.025, 0.22 - near]],
        );
        let z = (near + 0.24) * 0.5;
        if level == 0 {
            boxes(it, CREAM, &[[0.0, y + 0.025, z, 0.5, 0.2, 0.28]]);
        }
        if level == 1 {
            for (x, _, number) in each(7, 1) {
                boxes(
                    it,
                    shade(gay(number), 0.8),
                    &[[
                        x * 0.05 - 0.1,
                        y + 0.025,
                        z,
                        0.04,
                        0.2 + f32::from(number % 3) * 0.02,
                        0.17,
                    ]],
                );
            }
        }
        if level == 2 {
            upright(
                it,
                at(-0.15, y + 0.025, z),
                &[(0.0, 0.06), (0.12, 0.08)],
                10,
                CLAY,
            );
        }
        if level == 2 {
            crown(
                it,
                at(-0.15, y + 0.22, z),
                at(0.22, 0.2, 0.2),
                5,
                shade(LEAF, 1.5),
            );
        }
        if level == 2 {
            boxes(it, DARK, &[[0.15, y + 0.025, z + 0.04, 0.16, 0.2, 0.02]]);
        }
        if level == 3 {
            upright(
                it,
                at(0.1, y + 0.025, z),
                &[(0.0, 0.05), (0.1, 0.07), (0.2, 0.03), (0.24, 0.035)],
                12,
                WHITE,
            );
        }
        if level == 4 {
            boxes(it, RED, &[[-0.1, y + 0.025, z, 0.2, 0.06, 0.12]]);
        }
    }
    settle(it);
}

/// Shelves made of cubes.
pub(crate) fn cube_shelves(it: &mut Solid, color: Color) {
    boxes(it, shade(color, 0.85), &[[0.0, 0.0, 0.18, 1.5, 1.5, 0.02]]);
    for line in 0..5_u8 {
        boxes(
            it,
            color,
            &[
                [0.0, f32::from(line) * 0.365, 0.0, 1.5, 0.04, 0.38],
                [f32::from(line) * 0.365 - 0.73, 0.0, 0.0, 0.04, 1.5, 0.38],
            ],
        );
    }
    for (x, y, number) in each(4, 4) {
        let (x, foot) = (x * 0.365, 0.04 + (y + 1.5) * 0.365);
        match number % 5 {
            0 => it.block(at(x, foot + 0.14, -0.01), at(0.31, 0.28, 0.33), gay(number)),
            1 => {
                for spot in 0..6_u8 {
                    boxes(
                        it,
                        shade(gay(spot + number), 0.8),
                        &[[
                            x - 0.12 + f32::from(spot) * 0.045,
                            foot,
                            -0.02,
                            0.036,
                            0.22 + f32::from(spot % 3) * 0.03,
                            0.2,
                        ]],
                    );
                }
            }
            2 => {
                upright(
                    it,
                    at(x, foot, 0.0),
                    &[(0.0, 0.05), (0.1, 0.09), (0.2, 0.03), (0.25, 0.04)],
                    12,
                    shade(gay(number), 0.9),
                );
            }
            3 => it.block(at(x, foot + 0.07, 0.0), at(0.26, 0.14, 0.24), CRUST),
            _ => {
                orbs(
                    it,
                    shade(GREEN, 1.6),
                    &[[x, foot + 0.17, 0.0, 0.2, 0.16, 0.2]],
                );
                cans(it, CLAY, &[[x, foot, 0.0, 0.06, 0.1]]);
            }
        }
    }
}

/// A long seat to lie back on.
pub(crate) fn chaise_longue(it: &mut Solid, color: Color) {
    for (x, z) in corners(0.24, 0.6) {
        upright(it, at(x, 0.0, z), &[(0.0, 0.02), (0.16, 0.035)], 8, WOOD);
    }
    boxes(it, WOOD, &[[0.0, 0.16, 0.0, 0.64, 0.06, 1.55]]);
    it.bevelled(at(0.0, 0.32, -0.1), at(0.66, 0.2, 1.4), 0.07, color);
    turned(it, at(0.0, 0.36, 0.55), (Vec3::X, 0.45), |it| {
        it.bevelled(at(0.0, 0.3, 0.0), at(0.66, 0.68, 0.16), 0.07, color);
    });
    it.bar(
        at(-0.33, 0.82, 0.86),
        at(0.33, 0.82, 0.86),
        0.1,
        12,
        shade(color, 1.15),
    );
    it.bar(at(-0.26, 0.49, 0.38), at(0.26, 0.49, 0.38), 0.08, 12, CREAM);
    for (x, z, _) in each(3, 4) {
        orbs(
            it,
            shade(color, 0.6),
            &[[x * 0.18, 0.425, z * 0.26 - 0.2, 0.03, 0.02, 0.03]],
        );
    }
}

/// A round chair hung from a stand.
pub(crate) fn hanging_chair(it: &mut Solid, color: Color) {
    cans(it, IRON, &[[0.0, 0.0, 0.1, 0.5, 0.04]]);
    it.pipe(
        &[
            at(0.0, 0.04, 0.55),
            at(0.0, 1.4, 0.62),
            at(0.0, 1.85, 0.5),
            at(0.0, 2.02, 0.2),
            at(0.0, 2.02, 0.0),
        ],
        0.03,
        6,
        IRON,
    );
    rods(it, 0.008, STEEL, &[[0.0, 2.0, 0.0, 0.0, 1.72, 0.0]]);
    for (sin, cos, _) in turns(9) {
        if cos < -0.5 {
            continue;
        }
        it.pipe(
            &[
                at(0.0, 1.72, 0.0),
                at(sin * 0.36, 1.5, cos * 0.36),
                at(sin * 0.48, 1.05, cos * 0.48),
                at(sin * 0.38, 0.62, cos * 0.38),
                at(0.0, 0.46, 0.0),
            ],
            0.014,
            6,
            color,
        );
    }
    it.pipe(
        &[
            at(-0.48, 1.05, -0.05),
            at(-0.4, 0.68, -0.3),
            at(0.0, 0.58, -0.42),
            at(0.4, 0.68, -0.3),
            at(0.48, 1.05, -0.05),
        ],
        0.018,
        6,
        color,
    );
    it.pipe(
        &[
            at(-0.48, 1.05, -0.05),
            at(-0.3, 1.5, -0.12),
            at(0.0, 1.7, -0.02),
            at(0.3, 1.5, -0.12),
            at(0.48, 1.05, -0.05),
        ],
        0.018,
        6,
        color,
    );
    orbs(it, CREAM, &[[0.0, 0.64, 0.0, 0.68, 0.18, 0.6]]);
    orbs(it, shade(CREAM, 0.95), &[[0.0, 0.98, 0.22, 0.56, 0.5, 0.2]]);
}
