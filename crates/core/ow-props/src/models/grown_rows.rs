//! What stands where plants are grown for sale.

use super::bits::{
    CONCRETE, DARK, EARTH, GREEN, LEAF, RED, SAND, YELLOW, corners, each, gay, settle, turns,
    two_sided, upright,
};
use super::fits::{beads, boxes, cans, orbs, plain, rings, rods, wheels};
use super::parts::{BARK, BRICK, PINK, crown};
use super::{IRON, RUBBER, STEEL, WOOD, at};
use crate::solid::{Color, Solid, shade};
use ow_math::Vec3;

/// Young trees in pots, in two rows.
pub(crate) fn potted_trees_in_rows(it: &mut Solid, color: Color) {
    for (x, z, number) in each(2, 4) {
        upright(
            it,
            at(x * 1.1, 0.0, z * 0.8),
            &[(0.0, 0.17), (0.32, 0.22), (0.32, 0.17)],
            8,
            shade(DARK, 1.6),
        );
        rods(
            it,
            0.025,
            BARK,
            &[[x * 1.1, 0.25, z * 0.8, x * 1.1, 1.2, z * 0.8]],
        );
        crown(
            it,
            at(x * 1.1, 1.4, z * 0.8),
            at(0.6, 0.85, 0.6),
            4,
            if number % 3 == 0 { LEAF } else { color },
        );
    }
    it.pipe(
        &[
            at(-0.25, 0.02, 1.5),
            at(-0.25, 0.02, 0.0),
            at(-0.25, 0.02, -1.6),
        ],
        0.02,
        6,
        DARK,
    );
    it.pipe(
        &[
            at(0.85, 0.02, 1.5),
            at(0.85, 0.02, 0.0),
            at(0.85, 0.02, -1.6),
        ],
        0.02,
        6,
        DARK,
    );
}

/// A long tunnel of clear film over young plants.
pub(crate) fn tunnel_of_film(it: &mut Solid, color: Color) {
    for z in 0..6_u8 {
        let z = f32::from(z) * 1.1 - 2.75;
        it.pipe(
            &[
                at(-1.5, 0.0, z),
                at(-1.45, 0.9, z),
                at(-1.05, 1.7, z),
                at(0.0, 2.1, z),
                at(1.05, 1.7, z),
                at(1.45, 0.9, z),
                at(1.5, 0.0, z),
            ],
            0.03,
            4,
            STEEL,
        );
    }
    for pair in [
        (-1.5_f32, 0.0_f32, -1.45_f32, 0.9_f32),
        (-1.45, 0.9, -1.05, 1.7),
        (-1.05, 1.7, 0.0, 2.1),
        (0.0, 2.1, 1.05, 1.7),
        (1.05, 1.7, 1.45, 0.9),
        (1.45, 0.9, 1.5, 0.0),
    ] {
        two_sided(
            it,
            &[
                at(pair.0, pair.1, -2.2),
                at(pair.2, pair.3, -2.2),
                at(pair.2, pair.3, 2.75),
                at(pair.0, pair.1, 2.75),
            ],
            color,
        );
    }
    boxes(
        it,
        EARTH,
        &[
            [0.75, 0.0, 0.0, 0.9, 0.18, 5.4],
            [-0.75, 0.0, 0.0, 0.9, 0.18, 5.4],
        ],
    );
    for number in 0..7_u8 {
        crown(
            it,
            at(0.75, 0.3, f32::from(number) * 0.8 - 2.4),
            at(0.7, 0.45, 0.8),
            1,
            LEAF,
        );
        crown(
            it,
            at(-0.75, 0.3, f32::from(number) * 0.8 - 2.4),
            at(0.7, 0.45, 0.8),
            1,
            LEAF,
        );
    }
    cans(
        it,
        WOOD,
        &[
            [0.45, 0.0, -2.75, 0.04, 1.95],
            [-0.45, 0.0, -2.75, 0.04, 1.95],
        ],
    );
}

/// A roof of dark cloth over rows of plants.
pub(crate) fn house_of_shade_cloth(it: &mut Solid, color: Color) {
    for (x, z, _) in each(3, 3) {
        rods(
            it,
            0.045,
            WOOD,
            &[[x * 1.9, 0.0, z * 1.9, x * 1.9, 2.4, z * 1.9]],
        );
    }
    for (x, _, _) in each(8, 1) {
        plain(it, color, &[[x * 0.5, 2.42, 0.0, 0.32, 0.02, 4.0]]);
    }
    for z in [-1.9_f32, 0.0, 1.9] {
        rods(it, 0.02, STEEL, &[[-1.9, 2.4, z, 1.9, 2.4, z]]);
    }
    for (x, z, number) in each(4, 4) {
        let x = x * 0.95;
        let z = z * 0.95;
        upright(
            it,
            at(x, 0.0, z),
            &[(0.0, 0.13), (0.24, 0.18)],
            6,
            shade(BRICK, 1.1),
        );
        beads(
            it,
            [LEAF, GREEN, PINK, YELLOW][usize::from(number % 4)],
            &[[x, 0.42, z, 0.5, 0.45, 0.5]],
        );
        beads(it, LEAF, &[[x + 0.1, 0.36, z + 0.08, 0.4, 0.3, 0.4]]);
    }
}

/// Long tables of trays with seedlings.
pub(crate) fn tables_of_seedlings(it: &mut Solid, color: Color) {
    for (x, _, which) in each(2, 1) {
        let x = x * 1.5;
        boxes(it, STEEL, &[[x, 0.72, 0.0, 1.1, 0.05, 2.9]]);
        for (a, b) in corners(0.48, 1.35) {
            rods(it, 0.025, STEEL, &[[x + a, 0.0, b, x + a, 0.74, b]]);
        }
        for (a, b, number) in each(2, 4) {
            plain(it, DARK, &[[x + a * 0.52, 0.77, b * 0.7, 0.48, 0.06, 0.64]]);
            for (i, j, _) in each(3, 2) {
                beads(
                    it,
                    if (number + which) % 4 == 3 {
                        PINK
                    } else {
                        shade(color, 0.8 + f32::from(number % 3) * 0.2)
                    },
                    &[[
                        x + a * 0.52 + i * 0.15,
                        0.87,
                        b * 0.7 + j * 0.3,
                        0.15,
                        0.12,
                        0.26,
                    ]],
                );
            }
        }
    }
}

/// Wooden crates full of oranges under a ladder.
pub(crate) fn crates_of_oranges(it: &mut Solid, color: Color) {
    for (x, y, z, full) in [
        (-0.35_f32, 0.0_f32, 0.0_f32, false),
        (0.35, 0.0, 0.0, true),
        (-0.35, 0.34, 0.0, true),
        (0.3, 0.0, 0.62, true),
    ] {
        boxes(it, WOOD, &[[x, y, z, 0.6, 0.04, 0.42]]);
        for side in [-1.0_f32, 1.0] {
            for row in 0..3_u8 {
                plain(
                    it,
                    WOOD,
                    &[[
                        x,
                        y + 0.03 + f32::from(row) * 0.11,
                        z + side * 0.21,
                        0.62,
                        0.09,
                        0.02,
                    ]],
                );
            }
            plain(
                it,
                shade(WOOD, 0.85),
                &[[x + side * 0.3, y, z, 0.03, 0.33, 0.44]],
            );
        }
        if full {
            for (a, b, _) in each(4, 3) {
                orbs(
                    it,
                    color,
                    &[[x + a * 0.135, y + 0.33, z + b * 0.13, 0.13, 0.13, 0.13]],
                );
            }
        }
    }
    rods(
        it,
        0.025,
        WOOD,
        &[
            [0.2, 0.0, -0.7, 0.12, 2.0, -0.25],
            [-0.2, 0.0, -0.7, -0.12, 2.0, -0.25],
        ],
    );
    for rung in 0..6_u8 {
        rods(
            it,
            0.015,
            WOOD,
            &[[
                -0.17,
                0.3 + f32::from(rung) * 0.3,
                -0.63 + f32::from(rung) * 0.067,
                0.17,
                0.3 + f32::from(rung) * 0.3,
                -0.63 + f32::from(rung) * 0.067,
            ]],
        );
    }
    orbs(
        it,
        color,
        &[
            [0.8, 0.065, -0.2, 0.13, 0.13, 0.13],
            [0.65, 0.065, -0.45, 0.13, 0.13, 0.13],
        ],
    );
    settle(it);
}

/// A great reel of hose that waters fields.
pub(crate) fn reel_of_water_hose(it: &mut Solid, color: Color) {
    boxes(
        it,
        IRON,
        &[
            [0.55, 0.5, 0.0, 0.1, 0.12, 2.4],
            [-0.55, 0.5, 0.0, 0.1, 0.12, 2.4],
        ],
    );
    wheels(
        it,
        (0.42, 0.24),
        YELLOW,
        &[[0.8, 0.42, 0.2], [-0.8, 0.42, 0.2]],
    );
    for side in [-1.0_f32, 1.0] {
        rings(it, Vec3::X, (1.0, 0.05), color, &[[side * 0.42, 1.55, 0.2]]);
        for (sin, cos, _) in turns(4) {
            rods(
                it,
                0.03,
                color,
                &[[side * 0.42, 1.55, 0.2, side * 0.42, 1.55 + cos, 0.2 + sin]],
            );
        }
    }
    it.turned(
        (at(-0.38, 1.55, 0.2), Vec3::X),
        &[
            (0.0, 0.3),
            (0.0, 0.78),
            (0.12, 0.84),
            (0.25, 0.78),
            (0.38, 0.84),
            (0.5, 0.78),
            (0.64, 0.84),
            (0.76, 0.78),
            (0.76, 0.3),
        ],
        20,
        DARK,
    );
    rods(
        it,
        0.05,
        IRON,
        &[
            [0.5, 0.55, 0.2, 0.46, 1.55, 0.2],
            [-0.5, 0.55, 0.2, -0.46, 1.55, 0.2],
        ],
    );
    rods(it, 0.06, IRON, &[[0.0, 0.55, -1.0, 0.0, 0.45, -2.2]]);
    boxes(it, IRON, &[[0.0, 0.5, -1.1, 1.2, 0.12, 0.1]]);
    it.pipe(
        &[at(0.0, 0.75, 0.5), at(0.0, 0.4, 1.3), at(0.0, 0.1, 2.1)],
        0.05,
        6,
        DARK,
    );
    wheels(
        it,
        (0.2, 0.08),
        YELLOW,
        &[[0.3, 0.2, 2.4], [-0.3, 0.2, 2.4]],
    );
    it.pipe(
        &[at(0.0, 0.15, 2.3), at(0.0, 1.1, 2.4), at(0.0, 1.5, 2.9)],
        0.05,
        6,
        RED,
    );
    settle(it);
}

/// Three bays of blocks with bark, sand and stone.
pub(crate) fn bays_of_mulch(it: &mut Solid, color: Color) {
    for (x, _, _) in each(4, 1) {
        for (_, z, number) in each(1, 3) {
            boxes(
                it,
                shade(CONCRETE, 0.85 + f32::from(number) * 0.06),
                &[[x * 1.7, 0.0, z * 0.8, 0.35, 1.2, 0.78]],
            );
        }
    }
    for (x, _, number) in each(4, 1) {
        boxes(
            it,
            shade(CONCRETE, 0.85 + f32::from(number) * 0.05),
            &[[(x * 1.37), 0.0, 1.35, 1.36, 1.3, 0.35]],
        );
    }
    for (x, tone, high) in [
        (-1.7_f32, color, 1.0_f32),
        (0.0, SAND, 0.75),
        (1.7, CONCRETE, 0.85),
    ] {
        upright(
            it,
            at(x, 0.0, 0.5),
            &[(0.0, 0.66), (high * 0.5, 0.5), (high, 0.06)],
            10,
            tone,
        );
        upright(
            it,
            at(x, 0.0, -0.3),
            &[(0.0, 0.64), (high * 0.3, 0.3), (high * 0.45, 0.04)],
            9,
            tone,
        );
    }
}

/// A tall cart with shelves of flowers.
pub(crate) fn cart_with_plants(it: &mut Solid, color: Color) {
    for (x, z) in corners(0.6, 0.3) {
        rods(it, 0.02, color, &[[x, 0.15, z, x, 1.9, z]]);
        rings(it, Vec3::X, (0.07, 0.03), RUBBER, &[[x, 0.09, z]]);
    }
    for level in 0..3_u8 {
        let y = 0.2 + f32::from(level) * 0.56;
        boxes(it, color, &[[0.0, y, 0.0, 1.24, 0.035, 0.64]]);
        for (x, z, number) in each(4, 2) {
            plain(
                it,
                BRICK,
                &[[x * 0.3, y + 0.035, z * 0.3, 0.15, 0.12, 0.15]],
            );
            beads(it, LEAF, &[[x * 0.3, y + 0.21, z * 0.3, 0.26, 0.16, 0.26]]);
            beads(
                it,
                gay(number + level),
                &[[x * 0.3, y + 0.29, z * 0.3, 0.2, 0.1, 0.2]],
            );
        }
    }
    rods(it, 0.02, color, &[[0.6, 1.9, -0.3, 0.6, 1.9, 0.3]]);
    rods(it, 0.02, color, &[[-0.6, 1.9, -0.3, -0.6, 1.9, 0.3]]);
    settle(it);
}
