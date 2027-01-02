//! Toys, books and whatever else stands in the middle of a shop.

use super::bits::{
    BLUE, BRASS, CREAM, CRUST, DARK, GREEN, LEAF, PANE, RED, YELLOW, blades, each, flask, gay,
    leaf, orb, pot, turned, turns, two_sided, upright,
};
use super::fits::{beads, boxes, cans, hoops, orbs, packets, rings, rods, wheels};
use super::parts::{PINK, SAGE, crown, strewn, words};
use super::{IRON, STEEL, WHITE, WOOD, at};
use crate::glow::FLAME;
use crate::solid::{Color, Solid, shade};
use ow_math::Vec3;

/// Toys on a stepped island.
pub(crate) fn island_of_toys(it: &mut Solid, color: Color) {
    boxes(
        it,
        color,
        &[
            [0.0, 0.0, 0.0, 1.44, 0.3, 0.86],
            [0.0, 0.3, 0.0, 1.0, 0.35, 0.5],
        ],
    );
    boxes(
        it,
        YELLOW,
        &[
            [0.0, 0.3, 0.0, 1.46, 0.02, 0.88],
            [0.0, 0.65, 0.0, 1.02, 0.02, 0.52],
        ],
    );
    let bear = |it: &mut Solid, x: f32, y: f32, z: f32, tone: Color| {
        orbs(
            it,
            tone,
            &[
                [x, y + 0.09, z, 0.15, 0.18, 0.13],
                [x, y + 0.22, z, 0.13, 0.12, 0.12],
                [x - 0.05, y + 0.28, z, 0.05, 0.05, 0.03],
                [x + 0.05, y + 0.28, z, 0.05, 0.05, 0.03],
                [x - 0.07, y + 0.03, z - 0.07, 0.06, 0.06, 0.1],
                [x + 0.07, y + 0.03, z - 0.07, 0.06, 0.06, 0.1],
            ],
        );
        orbs(it, CREAM, &[[x, y + 0.2, z - 0.06, 0.06, 0.05, 0.04]]);
    };
    bear(it, -0.3, 0.67, 0.0, CRUST);
    bear(it, 0.3, 0.67, 0.0, PINK);
    boxes(
        it,
        BLUE,
        &[
            [0.0, 0.72, 0.0, 0.14, 0.09, 0.28],
            [0.0, 0.81, 0.04, 0.12, 0.07, 0.12],
        ],
    );
    wheels(
        it,
        (0.04, 0.02),
        YELLOW,
        &[
            [0.075, 0.71, -0.08],
            [-0.075, 0.71, -0.08],
            [0.075, 0.71, 0.08],
            [-0.075, 0.71, 0.08],
        ],
    );
    for (x, z, number) in each(6, 2) {
        let (x, z) = (x * 0.22, z * 0.66);
        if number % 3 == 0 {
            orbs(it, gay(number), &[[x, 0.4, z, 0.15, 0.15, 0.15]]);
        } else if number % 3 == 1 {
            boxes(
                it,
                gay(number),
                &[
                    [x, 0.32, z, 0.09, 0.09, 0.09],
                    [x + 0.02, 0.41, z, 0.08, 0.08, 0.08],
                ],
            );
        } else {
            cans(
                it,
                gay(number),
                &[
                    [x, 0.32, z, 0.06, 0.05],
                    [x, 0.37, z, 0.045, 0.05],
                    [x, 0.42, z, 0.03, 0.05],
                ],
            );
        }
    }
}

/// New books in piles.
pub(crate) fn table_of_new_books(it: &mut Solid, color: Color) {
    boxes(it, color, &[[0.0, 0.68, 0.0, 1.44, 0.06, 0.86]]);
    boxes(
        it,
        shade(color, 0.8),
        &[
            [0.64, 0.0, 0.35, 0.08, 0.68, 0.08],
            [-0.64, 0.0, 0.35, 0.08, 0.68, 0.08],
            [0.64, 0.0, -0.35, 0.08, 0.68, 0.08],
            [-0.64, 0.0, -0.35, 0.08, 0.68, 0.08],
        ],
    );
    boxes(it, shade(color, 0.8), &[[0.0, 0.15, 0.0, 1.3, 0.04, 0.7]]);
    for (x, z, number) in each(5, 3) {
        let (x, z) = (x * 0.27, z * 0.27);
        let many = 2 + (number * 5) % 4;
        for level in 0..many {
            let y = 0.74 + f32::from(level) * 0.035;
            boxes(it, CREAM, &[[x, y + 0.003, z, 0.17, 0.027, 0.23]]);
            boxes(
                it,
                gay(number),
                &[
                    [x, y + 0.03, z, 0.18, 0.005, 0.24],
                    [x - 0.09, y, z, 0.006, 0.033, 0.24],
                ],
            );
        }
        boxes(
            it,
            WHITE,
            &[[
                x,
                0.74 + f32::from(many) * 0.035,
                z - 0.03,
                0.1,
                0.002,
                0.04,
            ]],
        );
    }
    packets(it, (-0.6, 0.6), (0.19, -0.15), (0.26, 0.2), (12, 2));
    packets(it, (-0.6, 0.6), (0.19, 0.15), (0.26, 0.2), (12, 3));
    boxes(it, RED, &[[0.0, 0.74, 0.0, 0.3, 0.42, 0.012]]);
    words(it, at(0.0, 1.02, -0.007), 0.1, "NEW", WHITE);
}

/// A long table of phones to try.
pub(crate) fn phones_to_try(it: &mut Solid, color: Color) {
    boxes(it, color, &[[0.0, 0.84, 0.0, 1.46, 0.05, 0.86]]);
    boxes(
        it,
        shade(color, 0.9),
        &[
            [0.6, 0.0, 0.0, 0.06, 0.84, 0.7],
            [-0.6, 0.0, 0.0, 0.06, 0.84, 0.7],
        ],
    );
    for (x, z, number) in each(5, 2) {
        let (x, z) = (x * 0.28, z * 0.5);
        boxes(it, DARK, &[[x, 0.89, z, 0.06, 0.07, 0.05]]);
        turned(it, at(x, 0.99, z - 0.01), (Vec3::X, 0.5), |it| {
            it.bevelled(Vec3::ZERO, at(0.085, 0.17, 0.01), 0.004, DARK);
            boxes(
                it,
                shade(gay(number), 1.3),
                &[[0.0, -0.075, -0.006, 0.075, 0.15, 0.003]],
            );
        });
    }
    boxes(it, DARK, &[[-0.25, 0.89, 0.0, 0.3, 0.012, 0.2]]);
    turned(it, at(-0.25, 1.0, 0.1), (Vec3::X, -0.25), |it| {
        it.bevelled(Vec3::ZERO, at(0.3, 0.2, 0.01), 0.004, STEEL);
        boxes(
            it,
            shade(BLUE, 1.5),
            &[[0.0, -0.09, -0.006, 0.28, 0.18, 0.002]],
        );
    });
    rings(it, Vec3::Z, (0.07, 0.012), DARK, &[[0.3, 1.0, 0.0]]);
    orbs(
        it,
        DARK,
        &[
            [0.3, 0.96, 0.0, 0.05, 0.06, 0.05],
            [-0.3, 0.96, 0.0, 0.05, 0.06, 0.05],
        ],
    );
}

/// Candles and scents on a round table.
pub(crate) fn candles_and_scents(it: &mut Solid, color: Color) {
    upright(
        it,
        at(0.0, 0.7, 0.0),
        &[(0.0, 0.43), (0.05, 0.43)],
        22,
        color,
    );
    upright(
        it,
        at(0.0, 0.0, 0.0),
        &[(0.0, 0.28), (0.05, 0.28), (0.1, 0.06), (0.7, 0.08)],
        12,
        shade(color, 0.8),
    );
    boxes(
        it,
        color,
        &[
            [0.55, 0.4, 0.0, 0.32, 0.04, 0.5],
            [-0.55, 0.4, 0.0, 0.32, 0.04, 0.5],
            [0.55, 0.0, 0.0, 0.05, 0.4, 0.3],
            [-0.55, 0.0, 0.0, 0.05, 0.4, 0.3],
        ],
    );
    for (sin, cos, number) in turns(11) {
        let high = 0.08 + f32::from(number % 3) * 0.06;
        cans(
            it,
            gay(number),
            &[[sin * 0.33, 0.75, cos * 0.33, 0.04, high]],
        );
        beads(
            it,
            if number % 2 == 0 { FLAME } else { DARK },
            &[[sin * 0.33, 0.77 + high, cos * 0.33, 0.015, 0.035, 0.015]],
        );
    }
    upright(
        it,
        at(0.0, 0.75, 0.0),
        &[(0.0, 0.1), (0.2, 0.14), (0.2, 0.13)],
        12,
        PANE,
    );
    for (sin, cos, number) in turns(5) {
        cans(
            it,
            CREAM,
            &[[
                sin * 0.06,
                0.76,
                cos * 0.06,
                0.025,
                0.16 + f32::from(number) * 0.02,
            ]],
        );
    }
    for (_, z, number) in each(1, 4) {
        flask(
            it,
            at(-0.55, 0.44, z * 0.12),
            (0.035, 0.16),
            (gay(number), BRASS),
        );
        flask(
            it,
            at(0.55, 0.44, z * 0.12),
            (0.035, 0.16),
            (gay(number + 2), BRASS),
        );
    }
}

/// Pots, pans and plates on an island.
pub(crate) fn pots_and_pans_island(it: &mut Solid, color: Color) {
    boxes(
        it,
        shade(WOOD, 1.5),
        &[
            [0.0, 0.0, 0.0, 1.4, 0.08, 0.8],
            [0.0, 0.08, 0.0, 1.3, 0.5, 0.06],
            [0.0, 0.58, 0.0, 1.44, 0.05, 0.84],
        ],
    );
    for (x, z, number) in each(3, 2) {
        let (x, z) = (x * 0.44, z * 0.42);
        let wide = 0.16 - f32::from(number % 3) * 0.02;
        upright(
            it,
            at(x, 0.63, z),
            &[
                (0.0, wide * 0.9),
                (0.01, wide),
                (0.15, wide),
                (0.15, wide * 0.92),
                (0.14, wide * 0.9),
            ],
            11,
            color,
        );
        rods(
            it,
            0.012,
            DARK,
            &[[x - wide - 0.05, 0.74, z, x + wide + 0.05, 0.74, z]],
        );
        beads(it, DARK, &[[x, 0.8, z, 0.04, 0.04, 0.04]]);
        upright(
            it,
            at(x, 0.78, z),
            &[(0.0, wide), (0.02, 0.03)],
            12,
            shade(color, 0.8),
        );
    }
    for side in [-1.0_f32, 1.0] {
        for (x, _, number) in each(4, 1) {
            upright(
                it,
                at(x * 0.32, 0.08, side * 0.2),
                &[
                    (0.0, 0.07),
                    (0.02, 0.12),
                    (0.03, 0.12),
                    (0.03, 0.1),
                    (0.05, 0.12),
                    (0.06, 0.12),
                    (0.06, 0.1),
                    (0.08, 0.12),
                    (0.09, 0.12),
                    (0.08, 0.08),
                ],
                10,
                if number % 2 == 0 { WHITE } else { color },
            );
        }
    }
}

/// Pens, paper and notebooks.
pub(crate) fn aisle_of_paper(it: &mut Solid, color: Color) {
    boxes(
        it,
        color,
        &[
            [0.0, 0.0, 0.0, 1.44, 0.1, 0.84],
            [0.0, 0.1, 0.0, 1.44, 1.2, 0.04],
        ],
    );
    for side in [-1.0_f32, 1.0] {
        for level in 0..2_u8 {
            let y = 0.1 + f32::from(level) * 0.38;
            boxes(it, STEEL, &[[0.0, y, side * 0.22, 1.42, 0.02, 0.4]]);
            packets(
                it,
                (-0.68, 0.68),
                (y + 0.02, side * 0.2),
                (0.28, 0.24),
                (14, 3),
            );
        }
        boxes(it, STEEL, &[[0.0, 0.88, side * 0.18, 1.42, 0.02, 0.32]]);
        for (x, _, number) in each(7, 1) {
            cans(
                it,
                gay(number),
                &[[x * 0.19, 0.9, side * 0.24, 0.045, 0.09]],
            );
            for pen in 0..4_u8 {
                let (a, b) = strewn(pen + number);
                rods(
                    it,
                    0.005,
                    gay(pen),
                    &[[
                        x * 0.19,
                        0.92,
                        side * 0.24,
                        x * 0.19 + a * 0.06 - 0.03,
                        1.06,
                        side * 0.24 + b * 0.06 - 0.03,
                    ]],
                );
            }
        }
    }
}

/// Small souvenirs and shells.
pub(crate) fn souvenirs_on_an_island(it: &mut Solid, color: Color) {
    boxes(
        it,
        color,
        &[
            [0.0, 0.0, 0.0, 1.4, 0.5, 0.8],
            [0.0, 0.5, 0.0, 1.46, 0.04, 0.86],
            [0.0, 0.54, 0.0, 1.0, 0.25, 0.44],
            [0.0, 0.79, 0.0, 1.06, 0.03, 0.5],
        ],
    );
    for (x, z, number) in each(7, 2) {
        let (x, z) = (x * 0.2, z * 0.68);
        if number % 2 == 0 {
            cans(it, gay(number), &[[x, 0.54, z, 0.04, 0.1]]);
            hoops(
                it,
                Vec3::Z,
                (0.03, 0.007),
                gay(number),
                &[[x + 0.05, 0.59, z]],
            );
        } else {
            cans(it, WHITE, &[[x, 0.54, z, 0.05, 0.02]]);
            beads(it, PANE, &[[x, 0.6, z, 0.09, 0.09, 0.09]]);
        }
    }
    for (x, _, number) in each(5, 1) {
        let x = x * 0.2;
        if number % 2 == 0 {
            two_sided(
                it,
                &[
                    at(x, 0.84, 0.0),
                    at(x + 0.06, 1.1, 0.01),
                    at(x - 0.05, 1.05, 0.01),
                ],
                WHITE,
            );
            it.bevelled(at(x, 0.84, 0.0), at(0.17, 0.05, 0.05), 0.015, BLUE);
        } else {
            upright(
                it,
                at(x, 0.82, 0.0),
                &[(0.0, 0.05), (0.05, 0.07), (0.1, 0.04), (0.14, 0.01)],
                9,
                CREAM,
            );
        }
    }
    boxes(it, BLUE, &[[0.0, 0.24, -0.402, 0.9, 0.14, 0.004]]);
    words(it, at(0.0, 0.31, -0.406), 0.1, "GIFTS", WHITE);
}

/// House plants on a tiled table.
pub(crate) fn plants_on_a_table(it: &mut Solid, color: Color) {
    boxes(it, IRON, &[[0.0, 0.6, 0.0, 1.44, 0.04, 0.86]]);
    boxes(
        it,
        IRON,
        &[
            [0.68, 0.0, 0.38, 0.04, 0.6, 0.04],
            [-0.68, 0.0, 0.38, 0.04, 0.6, 0.04],
            [0.68, 0.0, -0.38, 0.04, 0.6, 0.04],
            [-0.68, 0.0, -0.38, 0.04, 0.6, 0.04],
        ],
    );
    boxes(it, IRON, &[[0.0, 0.14, 0.0, 1.36, 0.03, 0.78]]);
    for (x, z, number) in each(4, 2) {
        let (x, z) = (x * 0.35, z * 0.42);
        upright(
            it,
            at(x, 0.64, z),
            &[
                (0.0, 0.08),
                (0.14, 0.11),
                (0.14, 0.12),
                (0.17, 0.12),
                (0.16, 0.1),
                (0.15, 0.0),
            ],
            9,
            if number % 3 == 1 { WHITE } else { color },
        );
        match number % 4 {
            0 => blades(it, at(x, 0.78, z), 10, (0.08, 0.5), 0.05, GREEN),
            1 => crown(
                it,
                at(x, 0.92, z),
                at(0.28, 0.26, 0.28),
                3,
                shade(LEAF, 1.5),
            ),
            2 => orb(
                it,
                at(x, 0.88, z),
                at(0.14, 0.22, 0.14),
                9,
                shade(GREEN, 1.2),
            ),
            _ => {
                for (sin, cos, _) in turns(7) {
                    leaf(
                        it,
                        at(x, 0.8, z),
                        at(x + sin * 0.2, 1.0, z + cos * 0.2),
                        0.11,
                        LEAF,
                    );
                }
            }
        }
    }
    for (x, _, _) in each(3, 1) {
        pot(it, at(x * 0.42, 0.17, 0.0), (0.16, 0.22), color);
        blades(it, at(x * 0.42, 0.36, 0.0), 8, (0.16, 0.2), 0.04, SAGE);
    }
}

/// Bins of records to look through.
pub(crate) fn records_in_bins(it: &mut Solid, color: Color) {
    boxes(it, color, &[[0.0, 0.5, 0.0, 1.44, 0.04, 0.86]]);
    boxes(
        it,
        shade(color, 0.8),
        &[
            [0.66, 0.0, 0.36, 0.06, 0.5, 0.06],
            [-0.66, 0.0, 0.36, 0.06, 0.5, 0.06],
            [0.66, 0.0, -0.36, 0.06, 0.5, 0.06],
            [-0.66, 0.0, -0.36, 0.06, 0.5, 0.06],
        ],
    );
    for (x, z, number) in each(4, 2) {
        let (x, z) = (x * 0.35, z * 0.42);
        boxes(
            it,
            color,
            &[
                [x, 0.54, z - 0.19, 0.34, 0.2, 0.02],
                [x, 0.54, z + 0.19, 0.34, 0.2, 0.02],
                [x - 0.165, 0.54, z, 0.015, 0.2, 0.38],
            ],
        );
        for sleeve in 0..7_u8 {
            let a = z - 0.15 + f32::from(sleeve) * 0.045;
            two_sided(
                it,
                &[
                    at(x - 0.14, 0.55, a),
                    at(x + 0.15, 0.55, a),
                    at(x + 0.15, 0.84, a + 0.05),
                    at(x - 0.14, 0.84, a + 0.05),
                ],
                gay(sleeve + number * 3),
            );
        }
    }
    packets(it, (-0.62, 0.62), (0.06, 0.0), (0.3, 0.3), (20, 1));
    boxes(it, shade(color, 0.8), &[[0.0, 0.02, 0.0, 1.3, 0.04, 0.5]]);
}
