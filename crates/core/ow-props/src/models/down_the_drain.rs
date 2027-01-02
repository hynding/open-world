//! What lies and hangs in storm drains.

use super::bits::{
    BASIN, BLUE, CREAM, CRUST, DARK, GREEN, LEAF, LINEN, PANE, RED, YELLOW, each, leaf, settle,
    turned, two_sided, upright,
};
use super::fits::{beads, boxes, orbs, pegs, plain, rings, rods, wheels};
use super::parts::{PINK, SAGE, strewn, words};
use super::{STEEL, WHITE, at};
use crate::glow::FLAME;
use crate::solid::{Color, Solid, shade};
use ow_math::Vec3;

/// Cans, leaves and bottles the rain washed in.
pub(crate) fn washed_up_rubbish(it: &mut Solid, color: Color) {
    it.ball(at(0.0, 0.02, 0.0), at(0.9, 0.16, 0.6), 11, &|way| {
        shade(color, 0.7 + way.y * 0.4)
    });
    for number in 0..9_u8 {
        let (a, b) = strewn(number);
        let (x, z) = (a * 0.7 - 0.35, b * 0.4 - 0.2);
        let tone = [RED, PANE, GREEN, WHITE, BLUE][usize::from(number % 5)];
        it.turned(
            (at(x, 0.1, z), at(a - 0.5, 0.15, b - 0.5)),
            &[(0.0, 0.033), (0.11, 0.033), (0.13, 0.014), (0.16, 0.014)],
            7,
            tone,
        );
    }
    for number in 0..8_u8 {
        let (a, b) = strewn(number + 20);
        leaf(
            it,
            at(a * 0.8 - 0.4, 0.09, b * 0.5 - 0.25),
            at(a * 0.8 - 0.28, 0.11, b * 0.5 - 0.2),
            0.06,
            CRUST,
        );
    }
    settle(it);
}

/// A shopping cart that lies on its side.
pub(crate) fn cart_in_the_drain(it: &mut Solid, color: Color) {
    it.placed(
        at(0.0, 0.3, 0.0),
        ow_math::Quat::from_axis_angle(Vec3::Z, 1.45),
        |it| {
            for (x, _, _) in each(6, 1) {
                rods(
                    it,
                    0.006,
                    color,
                    &[
                        [x * 0.09, -0.2, -0.38, x * 0.09, 0.2, -0.42],
                        [x * 0.08, -0.2, 0.38, x * 0.09, 0.2, 0.38],
                    ],
                );
            }
            for (_, z, _) in each(1, 9) {
                rods(
                    it,
                    0.006,
                    color,
                    &[
                        [0.24, -0.2, z * 0.095, 0.27, 0.2, z * 0.1],
                        [-0.24, -0.2, z * 0.095, -0.27, 0.2, z * 0.1],
                    ],
                );
                rods(
                    it,
                    0.006,
                    color,
                    &[[-0.24, -0.2, z * 0.095, 0.24, -0.2, z * 0.095]],
                );
            }
            rods(
                it,
                0.012,
                color,
                &[
                    [0.27, 0.2, -0.42, 0.27, 0.2, 0.5],
                    [-0.27, 0.2, -0.42, -0.27, 0.2, 0.5],
                    [0.24, -0.2, -0.38, 0.24, -0.2, 0.38],
                    [-0.24, -0.2, -0.38, -0.24, -0.2, 0.38],
                    [0.2, -0.4, -0.35, 0.2, -0.38, 0.4],
                    [-0.2, -0.4, -0.35, -0.2, -0.38, 0.4],
                    [0.22, -0.2, 0.36, 0.2, -0.38, 0.4],
                    [-0.22, -0.2, 0.36, -0.2, -0.38, 0.4],
                ],
            );
            rods(it, 0.018, RED, &[[-0.27, 0.22, 0.5, 0.27, 0.22, 0.5]]);
            wheels(
                it,
                (0.05, 0.03),
                DARK,
                &[
                    [0.2, -0.45, 0.33],
                    [-0.2, -0.45, 0.33],
                    [0.2, -0.45, -0.33],
                    [-0.2, -0.45, -0.33],
                ],
            );
        },
    );
    for number in 0..5_u8 {
        let (a, b) = strewn(number);
        leaf(
            it,
            at(a * 0.5 - 0.25, 0.05, b * 0.6 - 0.3),
            at(a * 0.5, 0.02, b * 0.6 - 0.2),
            0.08,
            LEAF,
        );
    }
    settle(it);
}

/// Somebody's blanket, candles and a book.
pub(crate) fn candles_by_a_blanket(it: &mut Solid, color: Color) {
    it.bevelled(at(0.0, 0.03, 0.0), at(1.0, 0.06, 0.5), 0.025, color);
    it.bevelled(at(0.36, 0.1, 0.0), at(0.26, 0.1, 0.4), 0.04, LINEN);
    it.bevelled(
        at(-0.15, 0.075, 0.08),
        at(0.6, 0.04, 0.35),
        0.018,
        shade(color, 0.7),
    );
    for (x, high) in [(-0.35_f32, 0.07_f32), (-0.27, 0.11), (-0.42, 0.05)] {
        pegs(it, CREAM, &[[x, 0.0, -0.33, 0.025, high]]);
        beads(it, FLAME, &[[x, high + 0.025, -0.33, 0.014, 0.035, 0.014]]);
    }
    boxes(it, BLUE, &[[0.05, 0.06, -0.12, 0.15, 0.025, 0.2]]);
    boxes(it, CREAM, &[[0.05, 0.065, -0.12, 0.14, 0.014, 0.205]]);
    pegs(it, STEEL, &[[-0.1, 0.0, -0.34, 0.04, 0.11]]);
}

/// Roots that grew in through the wall.
pub(crate) fn roots_from_above(it: &mut Solid, color: Color) {
    for number in 0..13_u8 {
        let (a, b) = strewn(number);
        let x = f32::from(number) * 0.075 - 0.45;
        let low = a * 0.7;
        it.pipe(
            &[
                at(x * 0.4, 1.3, 0.05),
                at(x, 1.1, -0.04),
                at(x + b * 0.1 - 0.05, 0.7 + low * 0.3, -0.03 - b * 0.08),
                at(x + a * 0.16 - 0.08, low, -0.02),
            ],
            0.014,
            6,
            color,
        );
        rods(
            it,
            0.005,
            shade(color, 0.8),
            &[[x, 0.9, -0.03, x + 0.1 - a * 0.2, 0.6, -0.1]],
        );
    }
    boxes(it, shade(color, 0.6), &[[0.0, 1.26, 0.05, 0.6, 0.1, 0.05]]);
    settle(it);
}

/// A fish sprayed on the concrete.
pub(crate) fn fish_painted_on_the_wall(it: &mut Solid, color: Color) {
    let line = |it: &mut Solid, path: &[(f32, f32)], wide: f32, tone: Color| {
        super::parts::drawn(it, at(0.0, 0.4, 0.0), path, wide, tone)
    };
    it.turned(
        (at(0.05, 0.4, 0.006), -Vec3::Z),
        &[(0.0, 0.27), (0.004, 0.27)],
        16,
        color,
    );
    two_sided(
        it,
        &[
            at(-0.15, 0.42, -0.002),
            at(-0.5, 0.68, -0.002),
            at(-0.42, 0.4, -0.002),
        ],
        color,
    );
    two_sided(
        it,
        &[
            at(-0.15, 0.38, -0.002),
            at(-0.42, 0.4, -0.002),
            at(-0.5, 0.14, -0.002),
        ],
        color,
    );
    line(
        it,
        &[
            (-0.32, 0.0),
            (-0.2, 0.2),
            (0.0, 0.27),
            (0.18, 0.18),
            (0.4, -0.02),
            (0.5, -0.24),
        ],
        0.03,
        DARK,
    );
    line(
        it,
        &[
            (-0.32, 0.0),
            (-0.2, -0.2),
            (0.0, -0.27),
            (0.18, -0.18),
            (0.4, 0.05),
            (0.5, 0.26),
            (0.43, 0.02),
            (0.5, -0.24),
        ],
        0.03,
        DARK,
    );
    line(it, &[(-0.3, -0.05), (-0.16, -0.06)], 0.025, DARK);
    it.turned(
        (at(0.16, 0.48, -0.002), -Vec3::Z),
        &[(0.0, 0.045), (0.004, 0.045)],
        12,
        WHITE,
    );
    it.turned(
        (at(0.17, 0.48, -0.006), -Vec3::Z),
        &[(0.0, 0.02), (0.003, 0.02)],
        9,
        DARK,
    );
    settle(it);
}

/// A name sprayed in bright letters.
pub(crate) fn name_on_the_wall(it: &mut Solid, color: Color) {
    words(it, at(0.015, 0.27, 0.0), 0.44, "ZOK", DARK);
    words(it, at(0.0, 0.29, -0.003), 0.44, "ZOK", color);
    for (x, _, number) in each(4, 1) {
        boxes(
            it,
            YELLOW,
            &[[
                x * 0.22,
                0.0 + f32::from(number % 2) * 0.02,
                0.0,
                0.014,
                0.1,
                0.003,
            ]],
        );
    }
    super::parts::drawn(
        it,
        at(0.0, 0.57, 0.0),
        &[(-0.4, 0.0), (-0.1, 0.05), (0.15, -0.02), (0.42, 0.04)],
        0.025,
        BLUE,
    );
}

/// A rusty pipe with a wheel to shut it.
pub(crate) fn pipe_with_a_wheel(it: &mut Solid, color: Color) {
    it.turned(
        (at(0.0, 0.0, 0.1), Vec3::Y),
        &[
            (0.0, 0.1),
            (0.04, 0.1),
            (0.04, 0.075),
            (0.7, 0.075),
            (0.7, 0.1),
            (0.76, 0.1),
            (0.76, 0.075),
            (1.5, 0.075),
        ],
        11,
        shade(color, 0.7),
    );
    it.turned(
        (at(0.0, 0.85, 0.06), -Vec3::Z),
        &[(0.0, 0.06), (0.1, 0.05), (0.12, 0.02), (0.2, 0.02)],
        9,
        color,
    );
    rings(it, Vec3::Z, (0.13, 0.016), RED, &[[0.0, 0.85, -0.13]]);
    rods(
        it,
        0.01,
        RED,
        &[
            [-0.12, 0.85, -0.13, 0.12, 0.85, -0.13],
            [0.0, 0.73, -0.13, 0.0, 0.97, -0.13],
        ],
    );
    boxes(
        it,
        shade(color, 0.5),
        &[
            [0.0, 0.3, 0.15, 0.3, 0.05, 0.06],
            [0.0, 1.3, 0.15, 0.3, 0.05, 0.06],
        ],
    );
    two_sided(
        it,
        &[
            at(0.05, 0.0, 0.0),
            at(0.14, 0.0, -0.1),
            at(0.02, 0.0, -0.14),
            at(-0.07, 0.0, -0.02),
        ],
        BASIN,
    );
}

/// Two rats by a heap of paper.
pub(crate) fn rats_nest_in_a_pipe(it: &mut Solid, color: Color) {
    for number in 0..12_u8 {
        let (a, b) = strewn(number);
        turned(
            it,
            at(a * 0.4 - 0.1, 0.03 + b * 0.07, b * 0.36 - 0.1),
            (at(a, 1.0, b), a * 5.0),
            |it| {
                plain(it, shade(CREAM, 0.8), &[[0.0, 0.0, 0.0, 0.16, 0.004, 0.12]]);
            },
        );
    }
    for (x, z, turn) in [(-0.25_f32, -0.12_f32, 0.6_f32), (0.1, -0.22, -0.9)] {
        it.placed(
            at(x, 0.0, z),
            ow_math::Quat::from_axis_angle(Vec3::Y, turn),
            |it| {
                orbs(
                    it,
                    color,
                    &[
                        [0.0, 0.05, 0.0, 0.09, 0.09, 0.17],
                        [0.0, 0.055, -0.1, 0.055, 0.055, 0.08],
                    ],
                );
                beads(
                    it,
                    shade(PINK, 0.8),
                    &[
                        [0.025, 0.085, -0.085, 0.025, 0.03, 0.01],
                        [-0.025, 0.085, -0.085, 0.025, 0.03, 0.01],
                    ],
                );
                beads(
                    it,
                    DARK,
                    &[
                        [0.018, 0.065, -0.125, 0.008, 0.008, 0.008],
                        [-0.018, 0.065, -0.125, 0.008, 0.008, 0.008],
                    ],
                );
                it.pipe(
                    &[
                        at(0.0, 0.04, 0.08),
                        at(0.04, 0.012, 0.15),
                        at(0.0, 0.01, 0.22),
                        at(0.05, 0.008, 0.3),
                    ],
                    0.006,
                    6,
                    shade(PINK, 0.6),
                );
            },
        );
    }
    settle(it);
}

/// Pale mushrooms in a damp corner.
pub(crate) fn mushrooms_in_the_damp(it: &mut Solid, color: Color) {
    it.ball(at(0.0, 0.0, 0.0), at(0.5, 0.06, 0.34), 10, &|_| {
        shade(SAGE, 0.6)
    });
    for number in 0..9_u8 {
        let (a, b) = strewn(number);
        let (x, z, high) = (a * 0.38 - 0.19, b * 0.24 - 0.12, 0.05 + a * 0.1);
        pegs(it, CREAM, &[[x, 0.0, z, 0.01, high]]);
        upright(
            it,
            at(x, high - 0.01, z),
            &[
                (0.0, 0.03 + b * 0.02),
                (0.02, 0.026 + b * 0.02),
                (0.035, 0.008),
            ],
            9,
            color,
        );
    }
    settle(it);
}

/// A wet skateboard and one shoe.
pub(crate) fn skateboard_somebody_lost(it: &mut Solid, color: Color) {
    turned(it, at(0.0, 0.1, 0.0), (at(0.0, 0.0, 1.0), 0.18), |it| {
        it.bevelled(Vec3::ZERO, at(0.72, 0.018, 0.2), 0.008, color);
        plain(it, DARK, &[[0.0, 0.01, 0.0, 0.7, 0.003, 0.19]]);
        for x in [-0.24_f32, 0.24] {
            for z in [-0.08_f32, 0.08] {
                it.turned(
                    (at(x, -0.055, z - 0.015), Vec3::Z),
                    &[(0.0, 0.028), (0.03, 0.028)],
                    9,
                    CREAM,
                );
            }
            boxes(it, STEEL, &[[x, -0.05, 0.0, 0.03, 0.04, 0.16]]);
        }
    });
    it.bevelled(at(0.25, 0.035, -0.28), at(0.26, 0.05, 0.09), 0.018, RED);
    boxes(it, WHITE, &[[0.25, 0.0, -0.28, 0.28, 0.018, 0.1]]);
    it.bevelled(at(0.33, 0.07, -0.28), at(0.1, 0.07, 0.08), 0.018, RED);
    settle(it);
}
