//! Things for sport in the middle of a shop.

use super::bits::{
    BLUE, CREAM, DARK, GREEN, ORANGE, RED, YELLOW, board_outline, each, fan, gay, spoked, turned,
    two_sided,
};
use super::fits::{boxes, cans, hoops, labels, pegs, plain, rings, rods};
use super::parts::strewn;
use super::{STEEL, WHITE, WOOD, at};
use crate::glow::GLOW;
use crate::solid::{Color, Solid, shade};
use ow_math::Vec3;
use std::f32::consts::FRAC_PI_2;

/// A cage full of balls.
pub(crate) fn cage_of_balls(it: &mut Solid, color: Color) {
    boxes(it, color, &[[0.0, 0.0, 0.0, 1.4, 0.1, 0.84]]);
    rods(
        it,
        0.02,
        color,
        &[
            [0.68, 0.1, 0.4, 0.68, 1.15, 0.4],
            [-0.68, 0.1, 0.4, -0.68, 1.15, 0.4],
            [0.68, 0.1, -0.4, 0.68, 1.15, -0.4],
            [-0.68, 0.1, -0.4, -0.68, 1.15, -0.4],
        ],
    );
    for y in [0.45_f32, 0.8, 1.15] {
        rods(
            it,
            0.012,
            color,
            &[
                [-0.68, y, -0.4, 0.68, y, -0.4],
                [-0.68, y, 0.4, 0.68, y, 0.4],
                [-0.68, y, -0.4, -0.68, y, 0.4],
                [0.68, y, -0.4, 0.68, y, 0.4],
            ],
        );
    }
    for level in 0..4_u8 {
        for (x, z, number) in each(5, 3) {
            let tone = [ORANGE, WHITE, YELLOW, color, RED][usize::from((number + level) % 5)];
            if level < 3 || number % 2 == 0 {
                it.ball(
                    at(x * 0.26, 0.22 + f32::from(level) * 0.24, z * 0.26),
                    at(0.24, 0.24, 0.24),
                    7,
                    &|_| tone,
                );
            }
        }
    }
}

/// Rackets that hang round a post.
pub(crate) fn racket_island(it: &mut Solid, color: Color) {
    boxes(it, DARK, &[[0.0, 0.0, 0.0, 1.4, 0.1, 0.8]]);
    boxes(it, color, &[[0.0, 0.1, 0.0, 1.3, 1.3, 0.1]]);
    for side in [-1.0_f32, 1.0] {
        for (x, y, number) in each(4, 2) {
            let (x, y, z) = (x * 0.31, 0.8 + y * 0.58, side * 0.075);
            let tone = gay(number);
            hoops(it, Vec3::Z, (0.1, 0.01), tone, &[[x, y + 0.16, z]]);
            rods(it, 0.012, tone, &[[x, y + 0.06, z, x, y - 0.16, z]]);
            boxes(
                it,
                WHITE,
                &[
                    [x, y + 0.07, z, 0.003, 0.18, 0.003],
                    [x, y + 0.16, z, 0.18, 0.003, 0.003],
                ],
            );
        }
    }
    for (x, _, number) in each(6, 1) {
        for side in [-1.0_f32, 1.0] {
            pegs(
                it,
                shade(YELLOW, 1.1),
                &[[x * 0.21, 0.1, side * 0.24, 0.035, 0.2]],
            );
            boxes(
                it,
                gay(number),
                &[[x * 0.21, 0.3, side * 0.24, 0.05, 0.02, 0.05]],
            );
        }
    }
}

/// Dumbbells and plates on a stand.
pub(crate) fn weights_on_a_stand(it: &mut Solid, color: Color) {
    boxes(
        it,
        DARK,
        &[
            [0.62, 0.0, 0.0, 0.08, 0.06, 0.84],
            [-0.62, 0.0, 0.0, 0.08, 0.06, 0.84],
        ],
    );
    boxes(
        it,
        color,
        &[
            [0.62, 0.06, 0.0, 0.08, 1.0, 0.1],
            [-0.62, 0.06, 0.0, 0.08, 1.0, 0.1],
        ],
    );
    for level in 0..3_u8 {
        let y = 0.22 + f32::from(level) * 0.32;
        for side in [-1.0_f32, 1.0] {
            boxes(
                it,
                color,
                &[
                    [0.0, y, side * 0.22, 1.2, 0.04, 0.05],
                    [0.0, y + 0.03, side * 0.1, 1.2, 0.04, 0.05],
                ],
            );
            for (x, _, _) in each(4, 1) {
                let size = 0.055 + f32::from(2 - level) * 0.015;
                rods(
                    it,
                    size,
                    shade(DARK, 3.0),
                    &[
                        [
                            x * 0.29 - 0.1,
                            y + 0.09,
                            side * 0.17,
                            x * 0.29 - 0.03,
                            y + 0.09,
                            side * 0.17,
                        ],
                        [
                            x * 0.29 + 0.03,
                            y + 0.09,
                            side * 0.17,
                            x * 0.29 + 0.1,
                            y + 0.09,
                            side * 0.17,
                        ],
                    ],
                );
                rods(
                    it,
                    0.014,
                    STEEL,
                    &[[
                        x * 0.29 - 0.04,
                        y + 0.09,
                        side * 0.17,
                        x * 0.29 + 0.04,
                        y + 0.09,
                        side * 0.17,
                    ]],
                );
            }
        }
    }
}

/// A new bicycle on a step.
pub(crate) fn bicycle_on_a_step(it: &mut Solid, color: Color) {
    boxes(it, WHITE, &[[0.0, 0.0, 0.0, 1.46, 0.14, 0.84]]);
    labels(it, DARK, &[[0.0, 0.07, -0.422, 0.8, 0.07]]);
    for x in [-0.42_f32, 0.42] {
        spoked(it, at(x, 0.45, 0.0), Vec3::Z, 0.3, STEEL);
    }
    rods(
        it,
        0.018,
        color,
        &[
            [-0.42, 0.45, 0.0, -0.1, 0.43, 0.0],
            [-0.42, 0.45, 0.0, -0.17, 0.85, 0.0],
            [-0.1, 0.43, 0.0, -0.18, 0.95, 0.0],
            [-0.1, 0.43, 0.0, 0.29, 0.82, 0.0],
            [-0.17, 0.85, 0.0, 0.28, 0.9, 0.0],
            [0.28, 0.95, 0.0, 0.42, 0.45, 0.0],
        ],
    );
    boxes(it, DARK, &[[-0.19, 0.95, 0.0, 0.24, 0.05, 0.13]]);
    rods(
        it,
        0.014,
        DARK,
        &[
            [0.27, 0.95, 0.0, 0.28, 1.05, 0.0],
            [0.3, 1.05, -0.22, 0.3, 1.05, 0.22],
        ],
    );
    rings(it, Vec3::Z, (0.08, 0.01), DARK, &[[-0.1, 0.43, 0.03]]);
    rods(it, 0.01, STEEL, &[[-0.1, 0.43, 0.0, -0.02, 0.3, 0.06]]);
    boxes(
        it,
        DARK,
        &[
            [-0.02, 0.29, 0.09, 0.09, 0.02, 0.06],
            [-0.18, 0.55, -0.09, 0.09, 0.02, 0.06],
        ],
    );
    cans(
        it,
        shade(color, 1.2),
        &[[0.0, 0.14, 0.28, 0.06, 0.16], [0.12, 0.14, 0.3, 0.04, 0.2]],
    );
}

/// Surfboards that stand back to back.
pub(crate) fn surf_island(it: &mut Solid, color: Color) {
    boxes(it, WOOD, &[[0.0, 0.0, 0.0, 1.42, 0.12, 0.84]]);
    boxes(
        it,
        shade(WOOD, 1.3),
        &[
            [0.0, 0.12, 0.0, 1.36, 0.1, 0.2],
            [0.0, 0.9, 0.0, 1.36, 0.06, 0.1],
        ],
    );
    for side in [-1.0_f32, 1.0] {
        for (x, _, number) in each(4, 1) {
            let tone = [color, CREAM, YELLOW, color][usize::from(number)];
            turned(
                it,
                at(x * 0.34, 1.0, side * 0.22),
                (Vec3::X, FRAC_PI_2 - side * 0.1),
                |it| {
                    fan(it, Vec3::ZERO, &board_outline(1.72, 0.31), 0.04, tone);
                    plain(
                        it,
                        RED,
                        &[
                            [0.0, -0.024, 0.3, 0.28, 0.006, 0.05],
                            [0.0, 0.02, 0.3, 0.28, 0.006, 0.05],
                        ],
                    );
                },
            );
        }
    }
}

/// A small tent with a lamp beside it.
pub(crate) fn tent_on_show(it: &mut Solid, color: Color) {
    boxes(it, shade(GREEN, 0.8), &[[0.0, 0.0, 0.0, 1.46, 0.05, 0.88]]);
    two_sided(
        it,
        &[
            at(-0.6, 0.05, -0.4),
            at(0.0, 0.8, -0.3),
            at(0.0, 0.8, 0.38),
            at(-0.6, 0.05, 0.4),
        ],
        color,
    );
    two_sided(
        it,
        &[
            at(0.6, 0.05, -0.4),
            at(0.0, 0.8, -0.3),
            at(0.0, 0.8, 0.38),
            at(0.6, 0.05, 0.4),
        ],
        shade(color, 0.85),
    );
    two_sided(
        it,
        &[at(-0.6, 0.05, 0.4), at(0.6, 0.05, 0.4), at(0.0, 0.8, 0.38)],
        shade(color, 0.7),
    );
    two_sided(
        it,
        &[
            at(-0.6, 0.05, -0.4),
            at(-0.2, 0.05, -0.4),
            at(0.0, 0.8, -0.3),
        ],
        CREAM,
    );
    two_sided(
        it,
        &[
            at(0.6, 0.05, -0.4),
            at(0.35, 0.05, -0.4),
            at(0.0, 0.8, -0.3),
        ],
        CREAM,
    );
    rods(
        it,
        0.012,
        STEEL,
        &[
            [-0.62, 0.05, -0.38, 0.0, 0.84, -0.3],
            [0.62, 0.05, -0.38, 0.0, 0.84, -0.3],
            [0.0, 0.82, -0.3, 0.0, 0.82, 0.38],
        ],
    );
    it.turned(
        (at(0.05, 0.13, -0.25), Vec3::Z),
        &[(0.0, 0.05), (0.04, 0.09), (0.5, 0.09), (0.55, 0.05)],
        10,
        BLUE,
    );
    cans(it, GLOW, &[[0.6, 0.07, -0.32, 0.04, 0.1]]);
    cans(
        it,
        DARK,
        &[
            [0.6, 0.05, -0.32, 0.05, 0.02],
            [0.6, 0.17, -0.32, 0.05, 0.03],
        ],
    );
}

/// Trainers on a lit island.
pub(crate) fn trainers_on_an_island(it: &mut Solid, color: Color) {
    boxes(it, DARK, &[[0.0, 0.0, 0.0, 1.4, 0.06, 0.8]]);
    boxes(
        it,
        color,
        &[
            [0.0, 0.06, 0.0, 1.2, 0.5, 0.6],
            [0.0, 0.56, 0.0, 1.44, 0.06, 0.86],
            [0.0, 0.62, 0.0, 0.8, 0.3, 0.36],
            [0.0, 0.92, 0.0, 0.9, 0.05, 0.44],
        ],
    );
    boxes(it, GLOW, &[[0.0, 0.545, 0.0, 1.38, 0.012, 0.8]]);
    let shoe = |it: &mut Solid, x: f32, y: f32, z: f32, tone: Color| {
        it.bevelled(at(x, y + 0.02, z), at(0.27, 0.035, 0.095), 0.012, WHITE);
        it.bevelled(
            at(x + 0.05, y + 0.075, z),
            at(0.14, 0.085, 0.085),
            0.025,
            tone,
        );
        it.bevelled(
            at(x - 0.06, y + 0.055, z),
            at(0.13, 0.05, 0.085),
            0.02,
            tone,
        );
    };
    for (x, _, number) in each(4, 1) {
        shoe(it, x * 0.34, 0.62, -0.32, gay(number));
        shoe(it, x * 0.34, 0.62, 0.32, gay(number + 2));
    }
    for (x, _, number) in each(3, 1) {
        shoe(
            it,
            x * 0.29,
            0.97,
            if number == 1 { -0.1 } else { 0.06 },
            [RED, color, BLUE][usize::from(number)],
        );
    }
}

/// Mats and rollers in a bin.
pub(crate) fn mats_and_rollers(it: &mut Solid, color: Color) {
    boxes(
        it,
        shade(WOOD, 1.5),
        &[
            [0.0, 0.0, 0.0, 1.4, 0.06, 0.8],
            [0.0, 0.06, -0.38, 1.4, 0.42, 0.03],
            [0.0, 0.06, 0.38, 1.4, 0.42, 0.03],
        ],
    );
    boxes(
        it,
        shade(WOOD, 1.5),
        &[
            [0.68, 0.06, 0.0, 0.03, 0.42, 0.76],
            [-0.68, 0.06, 0.0, 0.03, 0.42, 0.76],
        ],
    );
    for (x, z, number) in each(6, 3) {
        let (a, b) = strewn(number);
        let tone = if number % 3 == 0 { color } else { gay(number) };
        rods(
            it,
            0.06,
            tone,
            &[[
                x * 0.21,
                0.08,
                z * 0.22,
                x * 0.21 + a * 0.04,
                0.78 + b * 0.2,
                z * 0.22 + a * 0.04,
            ]],
        );
        rods(
            it,
            0.03,
            DARK,
            &[[
                x * 0.21 + a * 0.04,
                0.78 + b * 0.2,
                z * 0.22 + a * 0.04,
                x * 0.21 + a * 0.041,
                0.783 + b * 0.2,
                z * 0.22 + a * 0.041,
            ]],
        );
    }
}
