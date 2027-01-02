//! What stands in the courtyards of houses and flats.

use super::bits::{
    BASIN, BLUE, CLAY, CREAM, DARK, EARTH, LEAF, PANE, RED, YELLOW, at_each, each, gay, jet,
    settle, stone, stone_as, turned, turns, upright,
};
use super::fits::{beads, boxes, cans, labels, orbs, plain, rings, rods};
use super::parts::{BARK, PINK, VIOLET, crown, dotted, leafy, star, strewn};
use super::{IRON, WHITE, WOOD, at};
use crate::glow::LANTERN_GLASS;
use crate::solid::{Color, Solid, shade};
use ow_math::Vec3;
use std::f32::consts::{FRAC_PI_2, PI};

/// A low fountain of tiles in the form of a star.
pub(crate) fn tiled_star_fountain(it: &mut Solid, color: Color) {
    for turn in [0.0_f32, 0.785] {
        turned(it, Vec3::ZERO, (Vec3::Y, turn), |it| {
            boxes(it, color, &[[0.0, 0.0, 0.0, 1.5, 0.45, 1.5]]);
            boxes(it, CREAM, &[[0.0, 0.45, 0.0, 1.56, 0.06, 1.56]]);
            boxes(it, BASIN, &[[0.0, 0.512, 0.0, 1.3, 0.006, 1.3]]);
            for (x, _, number) in each(6, 1) {
                labels(
                    it,
                    if number % 2 == 0 { YELLOW } else { WHITE },
                    &[
                        [x * 0.24, 0.24, -0.755, 0.13, 0.22],
                        [x * 0.24, 0.24, 0.755, 0.13, 0.22],
                    ],
                );
            }
        });
    }
    upright(
        it,
        at(0.0, 0.5, 0.0),
        &[
            (0.0, 0.14),
            (0.45, 0.07),
            (0.55, 0.4),
            (0.62, 0.42),
            (0.6, 0.2),
        ],
        12,
        shade(color, 1.3),
    );
    cans(it, BASIN, &[[0.0, 1.11, 0.0, 0.36, 0.006]]);
    for (sin, cos, _) in turns(8) {
        jet(
            it,
            at(0.0, 1.2, 0.0),
            at(sin * 0.3, 1.12, cos * 0.3),
            0.18,
            0.01,
        );
        jet(
            it,
            at(sin * 0.4, 1.12, cos * 0.4),
            at(sin * 0.58, 0.52, cos * 0.58),
            0.03,
            0.012,
        );
    }
}

/// A bench of plaster and painted tiles.
pub(crate) fn tiled_bench(it: &mut Solid, color: Color) {
    boxes(it, CREAM, &[[0.0, 0.0, 0.05, 1.9, 0.45, 0.6]]);
    boxes(it, color, &[[0.0, 0.45, 0.05, 1.96, 0.05, 0.66]]);
    boxes(it, CREAM, &[[0.0, 0.5, 0.36, 1.9, 0.5, 0.16]]);
    it.turned(
        (at(0.0, 1.0, 0.28), Vec3::Z),
        &[(0.0, 0.45), (0.16, 0.45)],
        20,
        CREAM,
    );
    it.turned(
        (at(0.0, 1.0, 0.275), -Vec3::Z),
        &[(0.0, 0.3), (0.006, 0.3)],
        16,
        BLUE,
    );
    star(it, at(0.0, 1.0, 0.265), 0.24, color);
    for (x, y, number) in each(13, 3) {
        labels(
            it,
            if number % 2 == 0 { BLUE } else { WHITE },
            &[[x * 0.14, 0.225 + y * 0.13, -0.254, 0.12, 0.11]],
        );
    }
    boxes(
        it,
        CREAM,
        &[
            [0.95, 0.5, 0.05, 0.16, 0.25, 0.62],
            [-0.95, 0.5, 0.05, 0.16, 0.25, 0.62],
        ],
    );
}

/// A great clay jar with a plant that hangs over.
pub(crate) fn great_oil_jar(it: &mut Solid, color: Color) {
    upright(
        it,
        at(0.0, 0.0, 0.0),
        &[
            (0.0, 0.2),
            (0.15, 0.32),
            (0.55, 0.48),
            (0.85, 0.46),
            (1.1, 0.28),
            (1.2, 0.25),
            (1.27, 0.32),
            (1.3, 0.32),
        ],
        20,
        color,
    );
    rings(
        it,
        Vec3::Y,
        (0.45, 0.015),
        shade(color, 0.7),
        &[[0.0, 0.85, 0.0]],
    );
    cans(it, EARTH, &[[0.0, 1.26, 0.0, 0.28, 0.02]]);
    for (sin, cos, number) in turns(14) {
        let far = 0.45 + f32::from(number % 3) * 0.08;
        it.pipe(
            &[
                at(sin * 0.15, 1.28, cos * 0.15),
                at(sin * far * 0.85, 1.4, cos * far * 0.85),
                at(
                    sin * (far + 0.1),
                    1.0 - f32::from(number % 4) * 0.1,
                    cos * (far + 0.1),
                ),
            ],
            0.01,
            6,
            shade(LEAF, 1.4),
        );
        beads(
            it,
            if number % 2 == 0 { PINK } else { LEAF },
            &[
                [sin * far * 0.9, 1.38, cos * far * 0.9, 0.14, 0.1, 0.14],
                [sin * (far + 0.1), 1.1, cos * (far + 0.1), 0.13, 0.12, 0.13],
            ],
        );
    }
}

/// Pots of flowers on three steps.
pub(crate) fn flower_pots_on_stairs(it: &mut Solid, color: Color) {
    for step in 0..3_u8 {
        let (y, z) = (f32::from(step + 1) * 0.26, f32::from(step) * 0.34 - 0.34);
        boxes(it, CREAM, &[[0.0, 0.0, z, 1.6, y, 0.34]]);
        boxes(it, BLUE, &[[0.0, y - 0.14, z - 0.172, 1.58, 0.1, 0.01]]);
        for (x, _, number) in each(4, 1) {
            let x = x * 0.38;
            upright(
                it,
                at(x, y, z),
                &[(0.0, 0.08), (0.16, 0.12), (0.19, 0.13), (0.19, 0.1)],
                12,
                if (number + step) % 3 == 0 {
                    BLUE
                } else {
                    color
                },
            );
            stone_as(
                it,
                at(x, y + 0.27, z),
                at(0.24, 0.2, 0.24),
                (number, 6, 0.25),
                LEAF,
            );
            for (way, piece) in at_each(5) {
                if way.y > -0.2 {
                    beads(
                        it,
                        gay(number + step + piece / 3),
                        &[[
                            x + way.x * 0.13,
                            y + 0.31 + way.y * 0.1,
                            z + way.z * 0.13,
                            0.07,
                            0.06,
                            0.07,
                        ]],
                    );
                }
            }
        }
    }
}

/// A tree of iron with candles in glasses.
pub(crate) fn iron_candle_tree(it: &mut Solid, color: Color) {
    upright(
        it,
        at(0.0, 0.0, 0.0),
        &[(0.0, 0.28), (0.04, 0.24), (0.1, 0.03)],
        14,
        color,
    );
    cans(it, color, &[[0.0, 0.08, 0.0, 0.025, 1.5]]);
    for (number, y, far) in [(0_u8, 0.8_f32, 0.42_f32), (1, 1.1, 0.34), (2, 1.4, 0.22)] {
        for (sin, cos, _) in turns(4) {
            let (s, k) = (f32::from(number) * 0.5).sin_cos();
            let (a, b) = (sin * k + cos * s, cos * k - sin * s);
            it.pipe(
                &[
                    at(0.0, y - 0.2, 0.0),
                    at(a * far * 0.6, y - 0.22, b * far * 0.6),
                    at(a * far, y, b * far),
                ],
                0.012,
                6,
                color,
            );
            cans(it, color, &[[a * far, y, b * far, 0.07, 0.012]]);
            cans(it, PANE, &[[a * far, y + 0.012, b * far, 0.045, 0.07]]);
            orbs(
                it,
                LANTERN_GLASS,
                &[[a * far, y + 0.11, b * far, 0.035, 0.06, 0.035]],
            );
        }
    }
}

/// An arch of plaster under bougainvillea.
pub(crate) fn arch_of_paper_flowers(it: &mut Solid, color: Color) {
    boxes(
        it,
        CREAM,
        &[
            [0.85, 0.0, 0.0, 0.36, 2.0, 0.36],
            [-0.85, 0.0, 0.0, 0.36, 2.0, 0.36],
        ],
    );
    for piece in 0..9_u8 {
        let a = PI * (f32::from(piece) + 0.5) / 9.0;
        turned(
            it,
            at(-a.cos() * 0.85, 2.0 + a.sin() * 0.75, 0.0),
            (Vec3::Z, FRAC_PI_2 - a),
            |it| {
                it.block(Vec3::ZERO, at(0.34, 0.36, 0.36), CREAM);
            },
        );
    }
    for number in 0..24_u8 {
        let (a, b) = strewn(number);
        let t = f32::from(number) / 23.0;
        let way = PI * t;
        let (x, y) = if number < 7 {
            (0.95, 0.4 + f32::from(number) * 0.28)
        } else {
            (way.cos() * 1.0, 2.05 + way.sin() * 0.95)
        };
        stone(
            it,
            at(x + (a - 0.5) * 0.2, y + (b - 0.5) * 0.2, (b - 0.5) * 0.4),
            at(0.5, 0.42, 0.5),
            number,
            if number % 3 == 0 { LEAF } else { color },
        );
    }
    it.pipe(
        &[
            at(1.05, 0.0, -0.1),
            at(1.08, 1.0, -0.12),
            at(1.0, 2.0, -0.1),
        ],
        0.04,
        6,
        BARK,
    );
    settle(it);
}

/// An old well with a wheel and a bucket.
pub(crate) fn well_with_a_wheel(it: &mut Solid, color: Color) {
    upright(
        it,
        at(0.0, 0.0, 0.0),
        &[
            (0.0, 0.72),
            (0.8, 0.7),
            (0.84, 0.78),
            (0.95, 0.78),
            (0.95, 0.55),
        ],
        16,
        color,
    );
    cans(it, DARK, &[[0.0, 0.7, 0.0, 0.55, 0.2]]);
    rods(
        it,
        0.04,
        IRON,
        &[
            [0.68, 0.9, 0.0, 0.6, 2.1, 0.0],
            [-0.68, 0.9, 0.0, -0.6, 2.1, 0.0],
        ],
    );
    it.pipe(
        &[
            at(-0.6, 2.1, 0.0),
            at(-0.3, 2.4, 0.0),
            at(0.0, 2.5, 0.0),
            at(0.3, 2.4, 0.0),
            at(0.6, 2.1, 0.0),
        ],
        0.035,
        6,
        IRON,
    );
    rings(it, Vec3::Z, (0.17, 0.025), IRON, &[[0.0, 2.15, 0.0]]);
    rods(
        it,
        0.02,
        IRON,
        &[
            [0.0, 2.5, 0.0, 0.0, 2.3, 0.0],
            [-0.17, 2.15, 0.0, 0.17, 2.15, 0.0],
            [0.0, 2.0, 0.0, 0.0, 2.32, 0.0],
        ],
    );
    rods(
        it,
        0.012,
        shade(CREAM, 0.7),
        &[
            [0.17, 2.15, 0.0, 0.17, 1.35, 0.0],
            [-0.17, 2.15, 0.0, -0.35, 0.98, -0.5],
        ],
    );
    upright(
        it,
        at(0.17, 1.05, 0.0),
        &[(0.0, 0.11), (0.26, 0.14), (0.27, 0.11)],
        12,
        WOOD,
    );
    rings(it, Vec3::Y, (0.13, 0.012), IRON, &[[0.17, 1.15, 0.0]]);
}

/// A long table laid under a roof of vines.
pub(crate) fn long_table_under_vines(it: &mut Solid, color: Color) {
    boxes(it, color, &[[0.0, 0.72, 0.0, 2.9, 0.06, 0.85]]);
    boxes(
        it,
        shade(color, 0.8),
        &[
            [1.25, 0.0, 0.3, 0.09, 0.72, 0.09],
            [-1.25, 0.0, 0.3, 0.09, 0.72, 0.09],
            [1.25, 0.0, -0.3, 0.09, 0.72, 0.09],
            [-1.25, 0.0, -0.3, 0.09, 0.72, 0.09],
        ],
    );
    boxes(
        it,
        shade(color, 0.9),
        &[
            [0.0, 0.42, 0.75, 2.7, 0.05, 0.3],
            [0.0, 0.42, -0.75, 2.7, 0.05, 0.3],
        ],
    );
    boxes(
        it,
        shade(color, 0.8),
        &[
            [1.1, 0.0, 0.75, 0.07, 0.42, 0.24],
            [-1.1, 0.0, 0.75, 0.07, 0.42, 0.24],
            [1.1, 0.0, -0.75, 0.07, 0.42, 0.24],
            [-1.1, 0.0, -0.75, 0.07, 0.42, 0.24],
        ],
    );
    boxes(
        it,
        shade(color, 0.7),
        &[
            [1.65, 0.0, 1.15, 0.1, 2.4, 0.1],
            [-1.65, 0.0, 1.15, 0.1, 2.4, 0.1],
            [1.65, 0.0, -1.15, 0.1, 2.4, 0.1],
            [-1.65, 0.0, -1.15, 0.1, 2.4, 0.1],
        ],
    );
    boxes(
        it,
        shade(color, 0.7),
        &[
            [1.65, 2.4, 0.0, 0.1, 0.12, 2.6],
            [-1.65, 2.4, 0.0, 0.1, 0.12, 2.6],
        ],
    );
    for (x, _, _) in each(6, 1) {
        plain(
            it,
            shade(color, 0.75),
            &[[x * 0.58, 2.52, 0.0, 0.06, 0.08, 2.8]],
        );
    }
    for number in 0..16_u8 {
        let (a, b) = strewn(number);
        stone_as(
            it,
            at((a - 0.5) * 3.2, 2.66, (b - 0.5) * 2.4),
            at(0.75, 0.22, 0.7),
            (number, 6, 0.25),
            shade(LEAF, 0.9 + b * 0.8),
        );
        if number % 6 == 0 {
            orbs(
                it,
                VIOLET,
                &[[(a - 0.5) * 3.0, 2.4, (b - 0.5) * 2.2, 0.12, 0.26, 0.12]],
            );
        }
    }
    for (x, z, number) in each(4, 2) {
        cans(it, WHITE, &[[x * 0.65, 0.78, z * 0.52, 0.11, 0.012]]);
        cans(
            it,
            if number % 2 == 0 { PANE } else { RED },
            &[[x * 0.65 + 0.16, 0.78, z * 0.4, 0.03, 0.1]],
        );
    }
    upright(
        it,
        at(0.0, 0.78, 0.0),
        &[(0.0, 0.07), (0.15, 0.1), (0.24, 0.06)],
        10,
        CLAY,
    );
    beads(
        it,
        YELLOW,
        &[
            [-0.05, 1.07, 0.0, 0.1, 0.1, 0.1],
            [0.06, 1.09, 0.03, 0.1, 0.1, 0.1],
            [0.0, 1.12, -0.05, 0.1, 0.1, 0.1],
        ],
    );
}

/// A lemon tree in a large blue pot.
pub(crate) fn lemon_in_a_blue_pot(it: &mut Solid, color: Color) {
    upright(
        it,
        at(0.0, 0.0, 0.0),
        &[
            (0.0, 0.26),
            (0.1, 0.3),
            (0.5, 0.4),
            (0.58, 0.44),
            (0.64, 0.44),
            (0.64, 0.36),
        ],
        20,
        color,
    );
    rings(it, Vec3::Y, (0.41, 0.012), WHITE, &[[0.0, 0.5, 0.0]]);
    cans(it, EARTH, &[[0.0, 0.6, 0.0, 0.37, 0.02]]);
    cans(it, shade(BARK, 1.5), &[[0.0, 0.6, 0.0, 0.035, 0.7]]);
    crown(
        it,
        at(0.0, 1.65, 0.0),
        at(1.05, 0.95, 1.05),
        8,
        shade(LEAF, 1.1),
    );
    leafy(
        it,
        at(0.0, 1.65, 0.0),
        at(1.1, 1.0, 1.1),
        46,
        (0.11, shade(LEAF, 1.7)),
    );
    dotted(
        it,
        at(0.0, 1.62, 0.0),
        at(1.12, 0.95, 1.12),
        18,
        (0.1, YELLOW),
    );
}
