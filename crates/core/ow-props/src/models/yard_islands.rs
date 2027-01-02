//! Things for houses and yards in the middle of a shop.

use super::bits::{
    BLUE, BRASS, CLAY, CREAM, DARK, GREEN, LEAF, ORANGE, PANE, RED, blades, each, gay, two_sided,
    upright,
};
use super::fits::{boxes, cans, hoops, orbs, packets, plain, rings, rods};
use super::parts::{crown, words};
use super::{IRON, STEEL, WHITE, WOOD, at};
use crate::glow::GLOW;
use crate::solid::{Color, Solid, shade};
use ow_math::Vec3;

/// Tins of paint in a pyramid.
pub(crate) fn pyramid_of_paint(it: &mut Solid, color: Color) {
    boxes(it, WOOD, &[[0.0, 0.0, 0.0, 1.44, 0.08, 0.86]]);
    for level in 0..4_u8 {
        let wide = 5 - level;
        let deep = if level < 1 { 3 } else { 2 };
        for (x, z, number) in each(wide, deep) {
            let (x, z, y) = (x * 0.27, z * 0.27, 0.08 + f32::from(level) * 0.24);
            let tone = if level == 3 {
                color
            } else {
                gay(number + level)
            };
            it.turned(
                (at(x, y, z), Vec3::Y),
                &[(0.0, 0.11), (0.21, 0.11)],
                8,
                STEEL,
            );
            it.turned(
                (at(x, y + 0.04, z), Vec3::Y),
                &[(0.0, 0.113), (0.13, 0.113)],
                8,
                tone,
            );
            plain(it, shade(tone, 0.8), &[[x, y + 0.205, z, 0.09, 0.02, 0.09]]);
        }
    }
}

/// Small drawers of screws and nails.
pub(crate) fn aisle_of_screws(it: &mut Solid, color: Color) {
    boxes(
        it,
        color,
        &[
            [0.0, 0.0, 0.0, 1.44, 0.1, 0.84],
            [0.0, 0.1, 0.0, 1.4, 1.1, 0.5],
            [0.0, 1.2, 0.0, 1.44, 0.04, 0.6],
        ],
    );
    for side in [-1.0_f32, 1.0] {
        for (x, y, number) in each(8, 6) {
            let (x, y, z) = (x * 0.17, 0.65 + y * 0.17, side * 0.255);
            boxes(
                it,
                if number % 5 == 0 {
                    BLUE
                } else {
                    shade(DARK, 6.0)
                },
                &[[x, y - 0.07, z, 0.15, 0.14, 0.02]],
            );
            boxes(
                it,
                CREAM,
                &[[x, y - 0.02, z + side * 0.012, 0.07, 0.04, 0.004]],
            );
        }
    }
    for (x, _, number) in each(5, 1) {
        boxes(it, gay(number), &[[x * 0.26, 1.24, 0.0, 0.18, 0.1, 0.3]]);
    }
}

/// Drills and saws to try.
pub(crate) fn power_tools_on_show(it: &mut Solid, color: Color) {
    boxes(
        it,
        shade(DARK, 3.0),
        &[
            [0.0, 0.0, 0.0, 1.4, 0.8, 0.7],
            [0.0, 0.8, 0.0, 1.46, 0.05, 0.86],
        ],
    );
    boxes(it, color, &[[0.0, 0.3, 0.0, 1.42, 0.25, 0.72]]);
    boxes(it, color, &[[0.0, 0.85, 0.0, 1.3, 0.35, 0.04]]);
    for side in [-1.0_f32, 1.0] {
        for (x, _, number) in each(3, 1) {
            let (x, z) = (x * 0.44, side * 0.24);
            if number == 1 {
                rings(it, Vec3::X, (0.09, 0.008), STEEL, &[[x, 0.96, z]]);
                boxes(
                    it,
                    color,
                    &[
                        [x + 0.06, 0.9, z, 0.09, 0.12, 0.2],
                        [x + 0.06, 1.02, z, 0.04, 0.05, 0.2],
                    ],
                );
                boxes(it, STEEL, &[[x, 0.85, z, 0.2, 0.012, 0.3]]);
            } else {
                it.turned(
                    (at(x, 1.03, z - 0.12), Vec3::Z),
                    &[(0.0, 0.02), (0.05, 0.035), (0.08, 0.05), (0.24, 0.045)],
                    9,
                    color,
                );
                rods(it, 0.008, STEEL, &[[x, 1.03, z - 0.2, x, 1.03, z - 0.12]]);
                rods(it, 0.025, DARK, &[[x, 1.0, z + 0.07, x, 0.9, z + 0.09]]);
                boxes(it, DARK, &[[x, 0.85, z + 0.09, 0.09, 0.05, 0.12]]);
            }
        }
    }
    words(it, at(0.0, 0.42, -0.362), 0.12, "TOOLS", WHITE);
}

/// Spades, rakes and gloves round a stand.
pub(crate) fn tools_for_the_garden(it: &mut Solid, color: Color) {
    boxes(it, WOOD, &[[0.0, 0.0, 0.0, 1.4, 0.12, 0.8]]);
    boxes(
        it,
        color,
        &[
            [0.0, 0.12, 0.0, 1.3, 0.5, 0.3],
            [0.0, 1.02, 0.0, 1.3, 0.05, 0.36],
        ],
    );
    boxes(
        it,
        color,
        &[
            [0.63, 0.12, 0.0, 0.05, 0.92, 0.3],
            [-0.63, 0.12, 0.0, 0.05, 0.92, 0.3],
        ],
    );
    for side in [-1.0_f32, 1.0] {
        for (x, _, number) in each(6, 1) {
            let (x, z) = (x * 0.2, side * 0.22);
            rods(it, 0.014, shade(WOOD, 1.8), &[[x, 0.3, z, x, 1.5, z * 0.9]]);
            if number % 3 == 0 {
                boxes(it, STEEL, &[[x, 0.12, z, 0.15, 0.22, 0.015]]);
            } else if number % 3 == 1 {
                boxes(it, RED, &[[x, 0.22, z, 0.2, 0.03, 0.03]]);
                for (a, _, _) in each(5, 1) {
                    boxes(it, RED, &[[x + a * 0.045, 0.13, z, 0.012, 0.1, 0.012]]);
                }
            } else {
                two_sided(
                    it,
                    &[
                        at(x - 0.1, 0.12, z),
                        at(x + 0.1, 0.12, z),
                        at(x + 0.02, 0.4, z),
                        at(x - 0.02, 0.4, z),
                    ],
                    GREEN,
                );
            }
        }
    }
    for (x, _, number) in each(5, 1) {
        boxes(it, gay(number), &[[x * 0.25, 1.07, 0.0, 0.12, 0.08, 0.2]]);
    }
}

/// Light bulbs, some of them lit.
pub(crate) fn aisle_of_lamps(it: &mut Solid, color: Color) {
    boxes(
        it,
        color,
        &[
            [0.0, 0.0, 0.0, 1.44, 0.12, 0.84],
            [0.0, 0.12, 0.0, 1.44, 1.3, 0.05],
            [0.0, 1.42, 0.0, 1.44, 0.06, 0.5],
        ],
    );
    for side in [-1.0_f32, 1.0] {
        for (x, _, number) in each(5, 1) {
            rods(
                it,
                0.004,
                DARK,
                &[[x * 0.27, 1.42, side * 0.19, x * 0.27, 1.3, side * 0.19]],
            );
            cans(it, BRASS, &[[x * 0.27, 1.24, side * 0.19, 0.02, 0.06]]);
            orbs(
                it,
                if number % 2 == 0 { GLOW } else { PANE },
                &[[x * 0.27, 1.18, side * 0.19, 0.1, 0.12, 0.1]],
            );
        }
        for level in 0..3_u8 {
            let y = 0.12 + f32::from(level) * 0.29;
            boxes(it, STEEL, &[[0.0, y, side * 0.22, 1.42, 0.02, 0.38]]);
            packets(
                it,
                (-0.68, 0.68),
                (y + 0.02, side * 0.24),
                (0.2, 0.2),
                (9, 1),
            );
        }
    }
}

/// Pipes, taps and hoses.
pub(crate) fn aisle_of_pipes(it: &mut Solid, color: Color) {
    boxes(
        it,
        color,
        &[
            [0.0, 0.0, 0.0, 1.44, 0.1, 0.84],
            [0.0, 0.1, 0.0, 1.44, 1.25, 0.04],
        ],
    );
    for side in [-1.0_f32, 1.0] {
        for (x, _, number) in each(7, 1) {
            rods(
                it,
                0.025,
                [STEEL, CLAY, WHITE][usize::from(number % 3)],
                &[[
                    x * 0.09 - 0.38,
                    0.1,
                    side * 0.24,
                    x * 0.09 - 0.38,
                    1.3,
                    side * 0.08,
                ]],
            );
        }
        for (_, y, number) in each(1, 3) {
            hoops(
                it,
                Vec3::Z,
                (0.1, 0.025),
                [GREEN, BLUE, ORANGE][usize::from(number)],
                &[
                    [0.25, 0.7 + y * 0.4, side * 0.06],
                    [0.25, 0.7 + y * 0.4, side * 0.11],
                ],
            );
            cans(
                it,
                STEEL,
                &[[0.55, 0.62 + y * 0.4, side * 0.14, 0.02, 0.12]],
            );
            rods(
                it,
                0.016,
                STEEL,
                &[
                    [
                        0.55,
                        0.74 + y * 0.4,
                        side * 0.14,
                        0.55,
                        0.74 + y * 0.4,
                        side * 0.28,
                    ],
                    [
                        0.48,
                        0.76 + y * 0.4,
                        side * 0.14,
                        0.62,
                        0.76 + y * 0.4,
                        side * 0.14,
                    ],
                ],
            );
            boxes(
                it,
                STEEL,
                &[[0.55, 0.6 + y * 0.4, side * 0.09, 0.1, 0.1, 0.1]],
            );
        }
    }
}

/// Reels of rope and chain.
pub(crate) fn ropes_and_chains(it: &mut Solid, color: Color) {
    boxes(
        it,
        color,
        &[
            [0.68, 0.0, 0.0, 0.05, 1.3, 0.1],
            [-0.68, 0.0, 0.0, 0.05, 1.3, 0.1],
            [0.68, 0.0, 0.0, 0.05, 0.06, 0.84],
            [-0.68, 0.0, 0.0, 0.05, 0.06, 0.84],
        ],
    );
    for level in 0..3_u8 {
        let y = 0.25 + f32::from(level) * 0.42;
        rods(it, 0.015, STEEL, &[[-0.68, y, 0.0, 0.68, y, 0.0]]);
        for (x, _, number) in each(3, 1) {
            let x = x * 0.42;
            let tone = [CREAM, STEEL, color, BLUE, DARK][usize::from((number + level) % 5)];
            for side in [-1.0_f32, 1.0] {
                it.turned(
                    (at(x + side * 0.13, y, 0.0), Vec3::X),
                    &[(-0.01, 0.19), (0.01, 0.19)],
                    7,
                    shade(WOOD, 1.5),
                );
            }
            for ring in 0..3_u8 {
                hoops(
                    it,
                    Vec3::X,
                    (0.13, 0.026),
                    tone,
                    &[[x - 0.08 + f32::from(ring) * 0.08, y, 0.0]],
                );
            }
        }
    }
}

/// A new grill with its tools.
pub(crate) fn grill_on_show(it: &mut Solid, color: Color) {
    boxes(it, GREEN, &[[0.0, 0.0, 0.0, 1.46, 0.04, 0.88]]);
    boxes(
        it,
        IRON,
        &[
            [0.32, 0.04, 0.2, 0.05, 0.5, 0.05],
            [-0.32, 0.04, 0.2, 0.05, 0.5, 0.05],
            [0.32, 0.04, -0.2, 0.05, 0.5, 0.05],
            [-0.32, 0.04, -0.2, 0.05, 0.5, 0.05],
        ],
    );
    boxes(
        it,
        IRON,
        &[
            [0.0, 0.2, 0.0, 0.7, 0.03, 0.44],
            [0.0, 0.54, 0.0, 0.72, 0.2, 0.5],
        ],
    );
    it.turned(
        (at(-0.34, 0.76, 0.0), Vec3::X),
        &[(0.0, 0.2), (0.02, 0.25), (0.66, 0.25), (0.68, 0.2)],
        16,
        color,
    );
    boxes(
        it,
        STEEL,
        &[
            [0.53, 0.7, 0.0, 0.3, 0.03, 0.46],
            [-0.53, 0.7, 0.0, 0.3, 0.03, 0.46],
        ],
    );
    rods(it, 0.015, STEEL, &[[-0.25, 0.82, -0.27, 0.25, 0.82, -0.27]]);
    rods(
        it,
        0.01,
        STEEL,
        &[
            [0.25, 0.82, -0.27, 0.25, 0.82, -0.2],
            [-0.25, 0.82, -0.27, -0.25, 0.82, -0.2],
        ],
    );
    for (x, _, _) in each(4, 1) {
        cans(it, STEEL, &[[x * 0.13, 0.64, -0.28, 0.02, 0.03]]);
    }
    cans(it, WHITE, &[[0.0, 0.23, 0.0, 0.14, 0.28]]);
    rods(
        it,
        0.008,
        WOOD,
        &[
            [0.5, 0.73, 0.15, 0.5, 1.02, 0.15],
            [0.58, 0.73, 0.15, 0.58, 1.0, 0.15],
        ],
    );
    cans(
        it,
        RED,
        &[
            [-0.5, 0.73, 0.1, 0.035, 0.18],
            [-0.58, 0.73, 0.06, 0.035, 0.16],
        ],
    );
}

/// Seeds, pots and young plants.
pub(crate) fn seeds_and_pots(it: &mut Solid, color: Color) {
    boxes(
        it,
        shade(WOOD, 1.5),
        &[
            [0.0, 0.0, 0.0, 1.4, 0.06, 0.8],
            [0.0, 0.5, 0.0, 1.44, 0.05, 0.84],
        ],
    );
    boxes(
        it,
        shade(WOOD, 1.3),
        &[
            [0.66, 0.06, 0.36, 0.06, 0.44, 0.06],
            [-0.66, 0.06, 0.36, 0.06, 0.44, 0.06],
            [0.66, 0.06, -0.36, 0.06, 0.44, 0.06],
            [-0.66, 0.06, -0.36, 0.06, 0.44, 0.06],
        ],
    );
    for (x, z, number) in each(5, 2) {
        let (x, z) = (x * 0.27, z * 0.38);
        upright(
            it,
            at(x, 0.55, z),
            &[
                (0.0, 0.07),
                (0.11, 0.09),
                (0.11, 0.1),
                (0.14, 0.1),
                (0.13, 0.08),
                (0.12, 0.0),
            ],
            8,
            color,
        );
        if number % 2 == 0 {
            blades(it, at(x, 0.67, z), 5, (0.1, 0.2), 0.03, LEAF);
        } else {
            crown(
                it,
                at(x, 0.76, z),
                at(0.16, 0.16, 0.16),
                2,
                shade(LEAF, 1.5),
            );
        }
    }
    boxes(it, shade(WOOD, 1.5), &[[0.0, 0.55, 0.0, 1.1, 0.6, 0.03]]);
    for (x, y, number) in each(7, 3) {
        for z in [-0.02_f32, 0.02] {
            boxes(
                it,
                gay(number),
                &[[x * 0.15, 0.83 + y * 0.16, z, 0.1, 0.13, 0.006]],
            );
        }
    }
    for (x, _, _) in each(3, 1) {
        for level in 0..3_u8 {
            upright(
                it,
                at(x * 0.42, 0.06 + f32::from(level) * 0.05, 0.0),
                &[(0.0, 0.1), (0.1, 0.14), (0.12, 0.14)],
                8,
                color,
            );
        }
    }
}
