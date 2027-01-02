//! Clothes, shoes and bags set out in the middle of a shop.

use super::bits::{
    BLUE, BRASS, CREAM, DARK, LINEN, PANE, RED, each, gay, turns, two_sided, upright,
};
use super::fits::{beads, boxes, cans, hoops, labels, orbs, plain, rings, rods};
use super::parts::{SAGE, strewn, words};
use super::{STEEL, WHITE, WOOD, at};
use crate::solid::{Color, Solid, shade};
use ow_math::Vec3;

/// A table with piles of jeans.
pub(crate) fn table_of_jeans(it: &mut Solid, color: Color) {
    boxes(it, WOOD, &[[0.0, 0.72, 0.0, 1.44, 0.06, 0.86]]);
    boxes(
        it,
        shade(WOOD, 0.8),
        &[
            [0.66, 0.0, 0.37, 0.07, 0.72, 0.07],
            [-0.66, 0.0, 0.37, 0.07, 0.72, 0.07],
            [0.66, 0.0, -0.37, 0.07, 0.72, 0.07],
            [-0.66, 0.0, -0.37, 0.07, 0.72, 0.07],
        ],
    );
    boxes(it, shade(WOOD, 0.9), &[[0.0, 0.2, 0.0, 1.34, 0.04, 0.78]]);
    for (x, z, number) in each(4, 2) {
        let (x, z) = (x * 0.35, z * 0.4);
        for level in 0..(3 + number % 3) {
            boxes(
                it,
                shade(color, 0.75 + f32::from(level % 3) * 0.2),
                &[[x, 0.78 + f32::from(level) * 0.045, z, 0.27, 0.04, 0.32]],
            );
        }
        labels(it, CREAM, &[[x + 0.08, 0.8, z - 0.162, 0.05, 0.03]]);
    }
    for (x, _, number) in each(5, 1) {
        for level in 0..4_u8 {
            boxes(
                it,
                if number % 2 == 0 { color } else { SAGE },
                &[[
                    x * 0.26,
                    0.24 + f32::from(level) * 0.05,
                    0.0,
                    0.22,
                    0.045,
                    0.6,
                ]],
            );
        }
    }
    boxes(it, WHITE, &[[0.55, 0.78, -0.3, 0.14, 0.2, 0.01]]);
}

/// A table with folded sweaters.
pub(crate) fn table_of_sweaters(it: &mut Solid, color: Color) {
    boxes(
        it,
        WHITE,
        &[
            [0.0, 0.0, 0.0, 1.3, 0.08, 0.7],
            [0.0, 0.08, 0.0, 1.2, 0.6, 0.6],
            [0.0, 0.68, 0.0, 1.44, 0.06, 0.86],
        ],
    );
    for (x, z, number) in each(4, 2) {
        let (x, z) = (x * 0.35, z * 0.4);
        for level in 0..4_u8 {
            it.bevelled(
                at(x, 0.775 + f32::from(level) * 0.065, z),
                at(0.29, 0.065, 0.33),
                0.02,
                if (number + level) % 3 == 0 {
                    LINEN
                } else if number % 2 == 0 {
                    color
                } else {
                    gay(number)
                },
            );
        }
    }
    for side in [-1.0_f32, 1.0] {
        orbs(it, color, &[[side * 0.2, 1.12, 0.0, 0.2, 0.09, 0.2]]);
    }
}

/// A round rail of dresses.
pub(crate) fn ring_of_dresses(it: &mut Solid, color: Color) {
    cans(
        it,
        STEEL,
        &[[0.0, 0.0, 0.0, 0.32, 0.03], [0.0, 0.03, 0.0, 0.025, 1.35]],
    );
    rings(it, Vec3::Y, (0.36, 0.015), STEEL, &[[0.0, 1.36, 0.0]]);
    rods(
        it,
        0.012,
        STEEL,
        &[
            [0.0, 1.36, 0.0, 0.36, 1.36, 0.0],
            [-0.0, 1.36, 0.0, -0.36, 1.36, 0.0],
        ],
    );
    for (sin, cos, number) in turns(18) {
        let tone = [color, CREAM, color, BLUE][usize::from(number % 4)];
        let (x, z) = (sin * 0.36, cos * 0.36);
        two_sided(
            it,
            &[
                at(x - sin * 0.09, 1.3, z - cos * 0.09),
                at(x + sin * 0.06, 1.3, z + cos * 0.06),
                at(x + sin * 0.07, 0.95, z + cos * 0.07),
                at(x - sin * 0.1, 0.95, z - cos * 0.1),
            ],
            tone,
        );
        two_sided(
            it,
            &[
                at(x - sin * 0.1, 0.95, z - cos * 0.1),
                at(x + sin * 0.07, 0.95, z + cos * 0.07),
                at(
                    x + sin * 0.06 + cos * 0.05,
                    0.45,
                    z + cos * 0.06 - sin * 0.05,
                ),
                at(
                    x - sin * 0.14 + cos * 0.05,
                    0.45,
                    z - cos * 0.14 - sin * 0.05,
                ),
            ],
            shade(tone, 0.85),
        );
    }
    boxes(
        it,
        STEEL,
        &[
            [0.62, 0.0, 0.0, 0.2, 0.03, 0.7],
            [-0.62, 0.0, 0.0, 0.2, 0.03, 0.7],
        ],
    );
    rods(
        it,
        0.02,
        STEEL,
        &[
            [0.62, 0.03, 0.0, 0.62, 1.1, 0.0],
            [-0.62, 0.03, 0.0, -0.62, 1.1, 0.0],
            [0.62, 1.1, -0.3, 0.62, 1.1, 0.3],
            [-0.62, 1.1, -0.3, -0.62, 1.1, 0.3],
        ],
    );
    for step in 0..7_u8 {
        let z = f32::from(step) * 0.09 - 0.27;
        boxes(
            it,
            if step % 2 == 0 { color } else { CREAM },
            &[
                [0.62, 0.5, z, 0.2, 0.55, 0.03],
                [-0.62, 0.5, z, 0.2, 0.55, 0.03],
            ],
        );
    }
}

/// Three dressed figures on a step.
pub(crate) fn three_on_a_step(it: &mut Solid, color: Color) {
    boxes(it, WHITE, &[[0.0, 0.0, 0.0, 1.44, 0.16, 0.86]]);
    for (x, _, number) in each(3, 1) {
        let (x, tone) = (x * 0.46, if number == 1 { RED } else { color });
        let z = if number == 1 { -0.12 } else { 0.1 };
        cans(it, STEEL, &[[x, 0.16, z, 0.13, 0.015]]);
        rods(
            it,
            0.05,
            shade(CREAM, 0.9),
            &[
                [0.07, 0.17, 0.0, 0.06, 0.8, 0.0],
                [-0.07, 0.17, 0.0, -0.06, 0.8, 0.0],
            ],
        );
        for side in [-1.0_f32, 1.0] {
            rods(
                it,
                0.055,
                shade(CREAM, 0.9),
                &[[x + side * 0.07, 0.17, z, x + side * 0.07, 0.95, z]],
            );
            rods(
                it,
                0.04,
                shade(CREAM, 0.9),
                &[[x + side * 0.19, 1.42, z, x + side * 0.22, 0.95, z - 0.06]],
            );
            rods(
                it,
                0.05,
                tone,
                &[[x + side * 0.17, 1.45, z, x + side * 0.22, 1.2, z - 0.01]],
            );
        }
        upright(
            it,
            at(x, 0.72, z),
            &[
                (0.0, 0.24),
                (0.28, 0.14),
                (0.5, 0.17),
                (0.76, 0.14),
                (0.8, 0.06),
            ],
            12,
            tone,
        );
        rods(it, 0.035, shade(CREAM, 0.9), &[[x, 1.5, z, x, 1.62, z]]);
        orbs(it, shade(CREAM, 0.9), &[[x, 1.7, z, 0.16, 0.22, 0.19]]);
    }
}

/// A stand with hats on every arm.
pub(crate) fn hats_on_a_tree(it: &mut Solid, color: Color) {
    boxes(it, WOOD, &[[0.0, 0.0, 0.0, 1.4, 0.08, 0.8]]);
    cans(it, shade(WOOD, 1.2), &[[0.0, 0.08, 0.0, 0.035, 1.5]]);
    for (sin, cos, number) in turns(12) {
        let level = f32::from(number % 3);
        let out = 0.34 - level * 0.05;
        let (x, y, z) = (sin * out * 1.6, 0.55 + level * 0.42, cos * out * 0.85);
        let tone = [color, DARK, CREAM, color, RED][usize::from(number % 5)];
        rods(it, 0.012, BRASS, &[[0.0, y - 0.1, 0.0, x, y, z]]);
        upright(
            it,
            at(x, y, z),
            &[
                (0.0, 0.13),
                (0.01, 0.15),
                (0.02, 0.09),
                (0.09, 0.085),
                (0.11, 0.05),
            ],
            12,
            tone,
        );
    }
    upright(
        it,
        at(0.0, 1.58, 0.0),
        &[
            (0.0, 0.17),
            (0.015, 0.19),
            (0.03, 0.1),
            (0.12, 0.09),
            (0.14, 0.05),
        ],
        14,
        color,
    );
    for (x, _, _) in each(4, 1) {
        boxes(
            it,
            shade(color, 0.8),
            &[[x * 0.34, 0.08, -0.25, 0.26, 0.16, 0.2]],
        );
    }
}

/// Shoes set out on three steps.
pub(crate) fn shoes_on_steps(it: &mut Solid, color: Color) {
    boxes(
        it,
        color,
        &[
            [0.0, 0.0, 0.0, 1.44, 0.3, 0.86],
            [0.0, 0.3, 0.0, 1.2, 0.25, 0.58],
            [0.0, 0.55, 0.0, 0.9, 0.25, 0.3],
        ],
    );
    for (x, _, number) in each(5, 1) {
        let x = x * 0.27;
        let tone = gay(number);
        for z in [-0.36_f32, 0.36] {
            boxes(
                it,
                DARK,
                &[
                    [0.04, 0.3, 0.0, 0.01, 0.005, 0.1],
                    [-0.04, 0.3, 0.0, 0.01, 0.005, 0.1],
                ],
            );
            plain(
                it,
                tone,
                &[
                    [x - 0.045, 0.3, z, 0.07, 0.05, 0.12],
                    [x + 0.045, 0.3, z, 0.07, 0.05, 0.12],
                ],
            );
            beads(
                it,
                tone,
                &[
                    [x - 0.045, 0.36, z + 0.03, 0.07, 0.07, 0.07],
                    [x + 0.045, 0.36, z + 0.03, 0.07, 0.07, 0.07],
                ],
            );
        }
    }
    for (x, _, number) in each(4, 1) {
        let x = x * 0.27;
        for z in [-0.22_f32, 0.22] {
            plain(
                it,
                gay(number + 2),
                &[
                    [x - 0.045, 0.55, z, 0.07, 0.06, 0.13],
                    [x + 0.045, 0.55, z, 0.07, 0.06, 0.13],
                ],
            );
            plain(
                it,
                WHITE,
                &[
                    [x - 0.045, 0.55, z - 0.01, 0.075, 0.018, 0.15],
                    [x + 0.045, 0.55, z - 0.01, 0.075, 0.018, 0.15],
                ],
            );
        }
    }
    for (x, _, number) in each(3, 1) {
        let x = x * 0.28;
        plain(
            it,
            if number == 1 { RED } else { DARK },
            &[
                [x - 0.05, 0.8, 0.0, 0.08, 0.24, 0.1],
                [x + 0.05, 0.8, 0.0, 0.08, 0.24, 0.1],
                [x - 0.05, 0.8, -0.07, 0.08, 0.07, 0.1],
                [x + 0.05, 0.8, -0.07, 0.08, 0.07, 0.1],
            ],
        );
    }
}

/// Handbags on blocks of different heights.
pub(crate) fn bags_on_blocks(it: &mut Solid, color: Color) {
    boxes(it, WHITE, &[[0.0, 0.0, 0.0, 1.4, 0.1, 0.8]]);
    for (x, z, high, number) in [
        (-0.45_f32, -0.15_f32, 0.55_f32, 0_u8),
        (0.0, 0.1, 0.9, 1),
        (0.45, -0.12, 0.7, 2),
        (-0.42, 0.24, 0.35, 3),
        (0.42, 0.24, 0.4, 4),
    ] {
        boxes(it, CREAM, &[[x, 0.1, z, 0.32, high, 0.28]]);
        let (y, tone) = (
            high + 0.1,
            [color, RED, color, BLUE, SAGE][usize::from(number)],
        );
        it.bevelled(at(x, y + 0.1, z), at(0.26, 0.2, 0.11), 0.03, tone);
        boxes(it, BRASS, &[[x, y + 0.13, z - 0.058, 0.04, 0.03, 0.006]]);
        for step in 0..5_u8 {
            let (a, b) = (f32::from(step) * 0.628, f32::from(step + 1) * 0.628);
            rods(
                it,
                0.008,
                tone,
                &[[
                    x + a.cos() * 0.09,
                    y + 0.19 + a.sin() * 0.13,
                    z,
                    x + b.cos() * 0.09,
                    y + 0.19 + b.sin() * 0.13,
                    z,
                ]],
            );
        }
    }
}

/// A glass case of jewels to walk round.
pub(crate) fn jewellery_island(it: &mut Solid, color: Color) {
    boxes(
        it,
        color,
        &[
            [0.0, 0.0, 0.0, 1.4, 0.7, 0.8],
            [0.0, 1.05, 0.0, 1.44, 0.03, 0.84],
        ],
    );
    boxes(it, DARK, &[[0.0, 0.7, 0.0, 1.34, 0.02, 0.74]]);
    boxes(
        it,
        BRASS,
        &[
            [0.7, 0.7, 0.4, 0.025, 0.36, 0.025],
            [-0.7, 0.7, 0.4, 0.025, 0.36, 0.025],
            [0.7, 0.7, -0.4, 0.025, 0.36, 0.025],
            [-0.7, 0.7, -0.4, 0.025, 0.36, 0.025],
        ],
    );
    for (x, z, number) in each(6, 2) {
        let (x, z) = (x * 0.21, z * 0.3);
        plain(it, LINEN, &[[x, 0.72, z, 0.15, 0.03, 0.15]]);
        if number % 3 == 0 {
            hoops(it, Vec3::Y, (0.04, 0.006), BRASS, &[[x, 0.76, z]]);
        } else if number % 3 == 1 {
            beads(
                it,
                WHITE,
                &[
                    [x - 0.03, 0.77, z, 0.025, 0.025, 0.025],
                    [x, 0.775, z - 0.03, 0.03, 0.03, 0.03],
                    [x + 0.03, 0.77, z, 0.025, 0.025, 0.025],
                ],
            );
        } else {
            upright(
                it,
                at(x, 0.75, z),
                &[(0.0, 0.04), (0.12, 0.025), (0.14, 0.03)],
                7,
                LINEN,
            );
            hoops(it, Vec3::Y, (0.035, 0.005), BRASS, &[[x, 0.84, z]]);
        }
    }
    boxes(
        it,
        PANE,
        &[
            [0.0, 0.72, -0.41, 1.36, 0.005, 0.01],
            [0.0, 0.72, 0.41, 1.36, 0.005, 0.01],
        ],
    );
    upright(
        it,
        at(0.0, 1.08, 0.0),
        &[(0.0, 0.07), (0.02, 0.03), (0.12, 0.025)],
        10,
        color,
    );
    orbs(it, CREAM, &[[0.0, 1.27, 0.0, 0.12, 0.15, 0.13]]);
}

/// Bins of socks and scarves.
pub(crate) fn bins_of_socks(it: &mut Solid, color: Color) {
    boxes(it, STEEL, &[[0.0, 0.0, 0.0, 1.42, 0.06, 0.84]]);
    for (x, z, number) in each(3, 2) {
        let (x, z) = (x * 0.47, z * 0.41);
        boxes(
            it,
            if number % 2 == 0 {
                color
            } else {
                shade(color, 0.7)
            },
            &[[x, 0.3, z, 0.44, 0.32, 0.38]],
        );
        rods(it, 0.015, STEEL, &[[x, 0.06, z, x, 0.3, z]]);
        for lump in 0..7_u8 {
            let (a, b) = strewn(lump + number * 7);
            it.bevelled(
                at(x + a * 0.3 - 0.15, 0.64 + b * 0.04, z + b * 0.24 - 0.12),
                at(0.13, 0.07, 0.1),
                0.02,
                gay(lump + number),
            );
        }
    }
    rods(it, 0.012, STEEL, &[[0.0, 0.62, 0.0, 0.0, 1.15, 0.0]]);
    boxes(it, RED, &[[0.0, 1.15, 0.0, 0.5, 0.2, 0.02]]);
    words(it, at(0.0, 1.25, -0.011), 0.09, "SOCKS", WHITE);
}
