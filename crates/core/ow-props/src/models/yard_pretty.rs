//! What makes a garden pretty.

use super::bits::{
    BLUE, BRASS, CONCRETE, CREAM, CRUST, DARK, EARTH, GREEN, LEAF, RED, YELLOW, at_each, each, gay,
    hull, orb, settle, stone_as, turned, turns, two_sided, upright,
};
use super::fits::{beads, boxes, cans, orbs, rings, rods};
use super::parts::{BARK, PINK, VIOLET, crown, strewn, words};
use super::{IRON, STEEL, WHITE, WOOD, at};
use crate::solid::{Color, Solid, shade};
use ow_math::Vec3;
use std::f32::consts::TAU;

/// Chimes that hang from a tall iron hook.
pub(crate) fn chimes_on_a_hook(it: &mut Solid, color: Color) {
    it.pipe(
        &[
            at(0.0, 0.0, 0.0),
            at(0.0, 1.75, 0.0),
            at(0.05, 1.9, 0.0),
            at(0.2, 1.95, 0.0),
            at(0.32, 1.86, 0.0),
            at(0.32, 1.78, 0.0),
        ],
        0.012,
        6,
        IRON,
    );
    rods(
        it,
        0.008,
        IRON,
        &[
            [-0.1, 0.0, 0.0, -0.1, 0.25, 0.0],
            [-0.1, 0.22, 0.0, 0.0, 0.22, 0.0],
        ],
    );
    cans(it, WOOD, &[[0.32, 1.7, 0.0, 0.08, 0.02]]);
    for (sin, cos, number) in turns(6) {
        let long = 0.35 + f32::from(number) * 0.05;
        rods(
            it,
            0.002,
            CREAM,
            &[[
                0.32 + sin * 0.06,
                1.7,
                cos * 0.06,
                0.32 + sin * 0.06,
                1.62,
                cos * 0.06,
            ]],
        );
        rods(
            it,
            0.011,
            color,
            &[[
                0.32 + sin * 0.06,
                1.62,
                cos * 0.06,
                0.32 + sin * 0.06,
                1.62 - long,
                cos * 0.06,
            ]],
        );
    }
    rods(it, 0.003, CREAM, &[[0.32, 1.7, 0.0, 0.32, 0.92, 0.0]]);
    cans(it, WOOD, &[[0.32, 1.38, 0.0, 0.035, 0.02]]);
    two_sided(
        it,
        &[
            at(0.26, 0.98, 0.0),
            at(0.38, 0.98, 0.0),
            at(0.36, 0.85, 0.0),
            at(0.28, 0.85, 0.0),
        ],
        WOOD,
    );
    settle(it);
}

/// A ball of blue glass on a pillar.
pub(crate) fn ball_of_blue_glass(it: &mut Solid, color: Color) {
    upright(
        it,
        at(0.0, 0.0, 0.0),
        &[
            (0.0, 0.24),
            (0.07, 0.24),
            (0.1, 0.15),
            (0.55, 0.11),
            (0.62, 0.17),
            (0.7, 0.19),
            (0.72, 0.12),
        ],
        14,
        CONCRETE,
    );
    orb(it, at(0.0, 0.92, 0.0), at(0.44, 0.44, 0.44), 20, color);
    orbs(
        it,
        shade(color, 4.0),
        &[[-0.08, 1.03, -0.16, 0.1, 0.08, 0.05]],
    );
    crown(it, at(-0.3, 0.12, 0.1), at(0.35, 0.3, 0.3), 4, LEAF);
    for (way, piece) in at_each(6) {
        if way.y > -0.3 {
            beads(
                it,
                gay(piece),
                &[[
                    -0.3 + way.x * 0.17,
                    0.17 + way.y * 0.14,
                    0.1 + way.z * 0.15,
                    0.06,
                    0.06,
                    0.06,
                ]],
            );
        }
    }
    settle(it);
}

/// Bright pinwheels that turn in the wind.
pub(crate) fn row_of_pinwheels(it: &mut Solid, color: Color) {
    for (x, _, number) in each(5, 1) {
        let (x, y) = (x * 0.3, 0.55 + f32::from(number * 2 % 3) * 0.14);
        let z = f32::from(number % 2) * 0.16;
        rods(it, 0.007, WOOD, &[[x, 0.0, z, x, y, z]]);
        for piece in 0..6_u8 {
            let (s, k) = (f32::from(piece) * TAU / 6.0 + x).sin_cos();
            let tone = if piece % 2 == 0 {
                [color, YELLOW, BLUE, GREEN, PINK][usize::from(number)]
            } else {
                WHITE
            };
            two_sided(
                it,
                &[
                    at(x, y, z - 0.02),
                    at(x + s * 0.15, y + k * 0.15, z - 0.02),
                    at(x + s * 0.1 + k * 0.08, y + k * 0.1 - s * 0.08, z - 0.06),
                ],
                tone,
            );
        }
        orbs(it, WHITE, &[[x, y, z - 0.05, 0.03, 0.03, 0.03]]);
    }
}

/// A bear cut out of a trunk with a saw.
pub(crate) fn bear_cut_with_a_saw(it: &mut Solid, color: Color) {
    cans(it, BARK, &[[0.0, 0.0, 0.0, 0.32, 0.2]]);
    cans(it, WOOD, &[[0.0, 0.2, 0.0, 0.3, 0.01]]);
    orbs(
        it,
        color,
        &[
            [0.0, 0.62, 0.0, 0.52, 0.75, 0.44],
            [0.0, 1.1, -0.04, 0.34, 0.32, 0.32],
            [0.0, 1.05, -0.2, 0.16, 0.13, 0.16],
        ],
    );
    orbs(
        it,
        shade(color, 0.9),
        &[
            [0.13, 1.25, 0.0, 0.1, 0.1, 0.06],
            [-0.13, 1.25, 0.0, 0.1, 0.1, 0.06],
            [0.16, 0.3, -0.14, 0.2, 0.2, 0.3],
            [-0.16, 0.3, -0.14, 0.2, 0.2, 0.3],
            [0.27, 0.72, -0.14, 0.14, 0.4, 0.16],
            [-0.27, 0.72, -0.14, 0.14, 0.4, 0.16],
        ],
    );
    orbs(it, DARK, &[[0.0, 1.09, -0.28, 0.05, 0.04, 0.04]]);
    orbs(
        it,
        DARK,
        &[
            [0.07, 1.15, -0.185, 0.035, 0.04, 0.03],
            [-0.07, 1.15, -0.185, 0.035, 0.04, 0.03],
        ],
    );
    boxes(it, shade(WOOD, 1.2), &[[0.0, 0.48, -0.33, 0.5, 0.24, 0.04]]);
    words(it, at(0.0, 0.6, -0.355), 0.1, "HELLO", DARK);
    orbs(
        it,
        shade(color, 1.5),
        &[[0.0, 0.78, -0.19, 0.28, 0.3, 0.08]],
    );
}

/// A tall rooster made of scrap metal.
pub(crate) fn rooster_of_scrap(it: &mut Solid, color: Color) {
    cans(it, IRON, &[[0.0, 0.0, 0.05, 0.2, 0.02]]);
    rods(
        it,
        0.012,
        IRON,
        &[
            [0.05, 0.02, 0.05, 0.05, 0.45, 0.05],
            [-0.05, 0.02, 0.05, -0.05, 0.45, 0.05],
        ],
    );
    orbs(it, color, &[[0.0, 0.62, 0.05, 0.26, 0.36, 0.46]]);
    it.pipe(
        &[
            at(0.0, 0.7, -0.12),
            at(0.0, 0.92, -0.22),
            at(0.0, 1.08, -0.24),
        ],
        0.07,
        6,
        color,
    );
    orbs(
        it,
        shade(color, 1.3),
        &[[0.0, 1.13, -0.26, 0.13, 0.14, 0.16]],
    );
    two_sided(
        it,
        &[
            at(0.0, 1.14, -0.33),
            at(0.02, 1.1, -0.44),
            at(0.0, 1.07, -0.33),
        ],
        YELLOW,
    );
    for (y, z) in [(1.24_f32, -0.32_f32), (1.27, -0.26), (1.24, -0.19)] {
        orbs(it, RED, &[[0.0, y, z, 0.03, 0.1, 0.07]]);
    }
    orbs(it, RED, &[[0.0, 1.03, -0.34, 0.03, 0.1, 0.05]]);
    orbs(
        it,
        DARK,
        &[
            [0.06, 1.15, -0.3, 0.02, 0.03, 0.03],
            [-0.06, 1.15, -0.3, 0.02, 0.03, 0.03],
        ],
    );
    for number in 0..7_u8 {
        let t = f32::from(number) / 6.0;
        it.pipe(
            &[
                at((t - 0.5) * 0.1, 0.7, 0.25),
                at((t - 0.5) * 0.24, 0.95 + t * 0.15, 0.4 + t * 0.06),
                at((t - 0.5) * 0.3, 1.0 + t * 0.12, 0.62),
                at((t - 0.5) * 0.3, 0.72 + t * 0.1, 0.78),
            ],
            0.018,
            6,
            shade(gay(number), 0.7),
        );
    }
    two_sided(
        it,
        &[
            at(0.135, 0.72, -0.05),
            at(0.145, 0.7, 0.28),
            at(0.14, 0.5, 0.2),
            at(0.135, 0.52, -0.02),
        ],
        shade(color, 0.7),
    );
    two_sided(
        it,
        &[
            at(-0.135, 0.72, -0.05),
            at(-0.145, 0.7, 0.28),
            at(-0.14, 0.5, 0.2),
            at(-0.135, 0.52, -0.02),
        ],
        shade(color, 0.7),
    );
    settle(it);
}

/// An old wagon wheel among flowers.
pub(crate) fn wheel_of_an_old_wagon(it: &mut Solid, color: Color) {
    turned(it, at(0.0, 0.58, 0.0), (Vec3::X, 0.18), |it| {
        rings(it, Vec3::Z, (0.56, 0.035), color, &[[0.0, 0.0, 0.0]]);
        rings(it, Vec3::Z, (0.595, 0.012), IRON, &[[0.0, 0.0, 0.0]]);
        it.turned(
            (at(0.0, 0.0, -0.1), Vec3::Z),
            &[(0.0, 0.06), (0.03, 0.09), (0.17, 0.09), (0.2, 0.06)],
            12,
            color,
        );
        for (sin, cos, _) in turns(12) {
            rods(
                it,
                0.018,
                shade(color, 0.85),
                &[[sin * 0.08, cos * 0.08, 0.0, sin * 0.55, cos * 0.55, 0.0]],
            );
        }
    });
    for (x, _, number) in each(6, 1) {
        crown(
            it,
            at(x * 0.24, 0.13, -0.15 + f32::from(number % 2) * 0.12),
            at(0.32, 0.28, 0.28),
            2,
            LEAF,
        );
        for (way, piece) in at_each(5) {
            beads(
                it,
                gay(number + piece % 2),
                &[[
                    x * 0.24 + way.x * 0.15,
                    0.2 + way.y * 0.1,
                    -0.16 + f32::from(number % 2) * 0.12 + way.z * 0.13,
                    0.07,
                    0.07,
                    0.07,
                ]],
            );
        }
    }
    settle(it);
}

/// An old rowing boat planted with flowers.
pub(crate) fn boat_full_of_flowers(it: &mut Solid, color: Color) {
    hull(it, (1.1, 0.5, 2.6), (color, shade(WOOD, 0.7)));
    boxes(it, EARTH, &[[0.0, 0.3, 0.0, 0.72, 0.1, 1.6]]);
    for (x, z, number) in each(3, 6) {
        let (a, b) = strewn(number);
        stone_as(
            it,
            at(x * 0.24, 0.5 + a * 0.1, z * 0.28),
            at(0.34, 0.3, 0.34),
            (number, 6, 0.3),
            shade(LEAF, 0.9 + b * 0.6),
        );
        beads(
            it,
            gay(number),
            &[
                [x * 0.24, 0.72 + a * 0.1, z * 0.28, 0.13, 0.1, 0.13],
                [
                    x * 0.24 + 0.1,
                    0.66 + a * 0.1,
                    z * 0.28 - 0.1,
                    0.1,
                    0.09,
                    0.1,
                ],
            ],
        );
        beads(
            it,
            gay(number + 1),
            &[[x * 0.24 - 0.1, 0.66, z * 0.28 + 0.1, 0.1, 0.09, 0.1]],
        );
    }
    rods(it, 0.025, WOOD, &[[0.5, 0.5, 0.2, 0.95, 0.03, 0.9]]);
    settle(it);
}

/// An old bath on feet planted with flowers.
pub(crate) fn bath_full_of_flowers(it: &mut Solid, color: Color) {
    it.bevelled(at(0.0, 0.36, 0.0), at(0.68, 0.42, 1.4), 0.16, color);
    boxes(
        it,
        color,
        &[
            [0.0, 0.55, 0.72, 0.74, 0.05, 0.06],
            [0.0, 0.55, -0.72, 0.74, 0.05, 0.06],
        ],
    );
    boxes(
        it,
        color,
        &[
            [0.36, 0.55, 0.0, 0.06, 0.05, 1.46],
            [-0.36, 0.55, 0.0, 0.06, 0.05, 1.46],
        ],
    );
    orbs(
        it,
        BRASS,
        &[
            [0.26, 0.09, 0.5, 0.1, 0.18, 0.12],
            [-0.26, 0.09, 0.5, 0.1, 0.18, 0.12],
            [0.26, 0.09, -0.5, 0.1, 0.18, 0.12],
            [-0.26, 0.09, -0.5, 0.1, 0.18, 0.12],
        ],
    );
    boxes(it, EARTH, &[[0.0, 0.56, 0.0, 0.58, 0.02, 1.3]]);
    for (x, z, number) in each(2, 5) {
        let (a, b) = strewn(number);
        stone_as(
            it,
            at(x * 0.3, 0.66 + a * 0.08, z * 0.26),
            at(0.36, 0.3, 0.34),
            (number, 6, 0.3),
            shade(LEAF, 0.9 + b * 0.6),
        );
        beads(
            it,
            if number % 3 == 0 { PINK } else { VIOLET },
            &[
                [x * 0.3, 0.84 + a * 0.08, z * 0.26, 0.12, 0.1, 0.12],
                [x * 0.3 + 0.12, 0.76, z * 0.26 - 0.08, 0.1, 0.09, 0.1],
                [x * 0.3 - 0.12, 0.74, z * 0.26 + 0.08, 0.1, 0.09, 0.1],
            ],
        );
    }
    it.pipe(
        &[
            at(-0.1, 0.56, 0.7),
            at(-0.1, 0.85, 0.7),
            at(-0.1, 0.92, 0.62),
            at(-0.1, 0.88, 0.54),
        ],
        0.018,
        6,
        STEEL,
    );
}

/// An old painted bicycle with baskets of flowers.
pub(crate) fn bicycle_with_flowers(it: &mut Solid, color: Color) {
    for z in [-0.55_f32, 0.55] {
        rings(it, Vec3::X, (0.33, 0.016), color, &[[0.0, 0.34, z]]);
        for (sin, cos, _) in turns(8) {
            rods(
                it,
                0.004,
                shade(color, 0.9),
                &[[0.0, 0.34, z, 0.0, 0.34 + cos * 0.33, z + sin * 0.33]],
            );
        }
        orbs(it, color, &[[0.0, 0.34, z, 0.1, 0.07, 0.07]]);
    }
    rods(
        it,
        0.018,
        color,
        &[
            [0.0, 0.34, 0.55, 0.0, 0.8, 0.2],
            [0.0, 0.8, 0.2, 0.0, 0.32, 0.05],
            [0.0, 0.32, 0.05, 0.0, 0.34, 0.55],
            [0.0, 0.8, 0.2, 0.0, 0.82, -0.38],
            [0.0, 0.32, 0.05, 0.0, 0.74, -0.38],
            [0.0, 0.95, -0.34, 0.0, 0.34, -0.55],
        ],
    );
    rods(
        it,
        0.014,
        STEEL,
        &[
            [0.0, 1.0, -0.34, 0.26, 1.04, -0.2],
            [-0.0, 1.0, -0.34, -0.26, 1.04, -0.2],
        ],
    );
    boxes(it, IRON, &[[0.0, 0.86, 0.24, 0.15, 0.05, 0.26]]);
    rods(it, 0.012, STEEL, &[[0.0, 0.8, 0.2, 0.0, 0.88, 0.24]]);
    boxes(
        it,
        CRUST,
        &[
            [0.0, 0.75, -0.62, 0.34, 0.2, 0.26],
            [0.0, 0.7, 0.62, 0.32, 0.18, 0.34],
        ],
    );
    for (z, seed) in [(-0.62_f32, 0_u8), (0.62, 3)] {
        crown(
            it,
            at(0.0, 0.98, z),
            at(0.38, 0.24, 0.34),
            3,
            shade(LEAF, 1.2),
        );
        for (way, piece) in at_each(10) {
            if way.y > -0.3 {
                beads(
                    it,
                    gay(piece + seed),
                    &[[
                        way.x * 0.2,
                        1.0 + way.y * 0.13,
                        z + way.z * 0.18,
                        0.09,
                        0.08,
                        0.09,
                    ]],
                );
            }
        }
    }
    rods(it, 0.01, STEEL, &[[0.0, 0.3, 0.1, 0.2, 0.0, 0.14]]);
    settle(it);
}
