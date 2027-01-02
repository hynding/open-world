//! What stands where trucks are loaded.

use super::bits::{BLUE, BRASS, CREAM, CRUST, DARK, GREEN, RED, each, turned, upright};
use super::fits::{boxes, cans, labels, orbs, rings, rods, wheels};
use super::parts::{WARNING, strewn};
use super::{IRON, RUBBER, STEEL, WHITE, WOOD, at};
use crate::solid::{Color, Solid, shade};
use ow_math::Vec3;

/// A low dock with a ramp for goods.
pub(crate) fn loading_ramp(it: &mut Solid, color: Color) {
    boxes(it, color, &[[-0.9, 0.0, 0.1, 1.8, 0.9, 1.8]]);
    it.face(
        &[
            at(0.0, 0.9, -0.8),
            at(0.0, 0.9, 1.0),
            at(2.0, 0.0, 1.0),
            at(2.0, 0.0, -0.8),
        ],
        shade(color, 0.9),
    );
    it.face(
        &[at(0.0, 0.0, -0.8), at(0.0, 0.9, -0.8), at(2.0, 0.0, -0.8)],
        shade(color, 0.8),
    );
    it.face(
        &[at(0.0, 0.0, 1.0), at(2.0, 0.0, 1.0), at(0.0, 0.9, 1.0)],
        shade(color, 0.8),
    );
    it.face(
        &[
            at(0.0, 0.0, -0.8),
            at(2.0, 0.0, -0.8),
            at(2.0, 0.0, 1.0),
            at(0.0, 0.0, 1.0),
        ],
        shade(color, 0.8),
    );
    for (x, _, _) in each(2, 1) {
        boxes(it, RUBBER, &[[x * 1.2 - 0.9, 0.45, -0.85, 0.25, 0.4, 0.12]]);
    }
    for (x, _, number) in each(9, 1) {
        boxes(
            it,
            if number % 2 == 0 { WARNING } else { DARK },
            &[[x * 0.2 - 0.9, 0.84, -0.805, 0.2, 0.06, 0.01]],
        );
    }
    rods(
        it,
        0.02,
        WARNING,
        &[
            [-1.75, 0.9, 0.95, -1.75, 1.9, 0.95],
            [-1.75, 1.9, 0.95, 0.0, 1.9, 0.95],
            [0.0, 0.9, 0.95, 0.0, 1.9, 0.95],
            [0.0, 1.9, 0.95, 1.9, 1.0, 0.95],
            [1.9, 0.04, 0.95, 1.9, 1.0, 0.95],
            [-1.75, 1.4, 0.95, 0.0, 1.4, 0.95],
        ],
    );
}

/// A stack of empty pallets.
pub(crate) fn stack_of_pallets(it: &mut Solid, color: Color) {
    for level in 0..9_u8 {
        let (a, _) = strewn(level);
        turned(
            it,
            at(0.0, f32::from(level) * 0.145, 0.0),
            (Vec3::Y, (a - 0.5) * 0.08),
            |it| {
                for (x, _, _) in each(3, 1) {
                    it.block(at(x * 0.5, 0.05, 0.0), at(0.1, 0.1, 1.0), shade(color, 0.7));
                }
                for (_, z, number) in each(1, 6) {
                    it.block(
                        at(0.0, 0.11, z * 0.18),
                        at(1.15, 0.02, 0.12),
                        shade(color, 0.85 + 0.08 * f32::from((number + level) % 4)),
                    );
                }
            },
        );
    }
}

/// A pallet of goods wrapped in film.
pub(crate) fn wrapped_pallet(it: &mut Solid, color: Color) {
    for (x, _, _) in each(3, 1) {
        boxes(it, WOOD, &[[x * 0.48, 0.0, 0.0, 0.1, 0.1, 1.0]]);
    }
    boxes(it, WOOD, &[[0.0, 0.1, 0.0, 1.1, 0.03, 1.0]]);
    it.bevelled(at(0.0, 0.85, 0.0), at(1.06, 1.44, 0.96), 0.05, color);
    for level in 0..7_u8 {
        boxes(
            it,
            shade(color, 1.15 + f32::from(level % 2) * 0.2),
            &[[0.0, 0.22 + f32::from(level) * 0.19, 0.0, 1.075, 0.05, 0.975]],
        );
    }
    boxes(it, WHITE, &[[0.2, 0.9, -0.49, 0.24, 0.32, 0.01]]);
    boxes(
        it,
        DARK,
        &[
            [0.2, 1.12, -0.497, 0.16, 0.05, 0.004],
            [0.2, 0.95, -0.497, 0.18, 0.08, 0.004],
        ],
    );
    boxes(it, shade(color, 0.8), &[[0.0, 1.57, 0.0, 0.7, 0.02, 0.6]]);
}

/// Two gas bottles on a trolley for welding.
pub(crate) fn gas_bottle_trolley(it: &mut Solid, color: Color) {
    for (x, tone) in [(-0.14_f32, color), (0.14, GREEN)] {
        upright(
            it,
            at(x, 0.08, 0.0),
            &[
                (0.0, 0.1),
                (0.02, 0.12),
                (1.15, 0.12),
                (1.27, 0.05),
                (1.3, 0.035),
                (1.38, 0.035),
            ],
            14,
            tone,
        );
        cans(it, BRASS, &[[x, 1.44, 0.0, 0.025, 0.1]]);
        it.turned(
            (at(x, 1.5, -0.05), -Vec3::Z),
            &[(0.0, 0.035), (0.02, 0.035)],
            10,
            WHITE,
        );
    }
    boxes(it, IRON, &[[0.0, 0.05, 0.0, 0.6, 0.03, 0.34]]);
    rods(
        it,
        0.016,
        IRON,
        &[
            [0.28, 0.08, 0.16, 0.28, 1.25, 0.22],
            [-0.28, 0.08, 0.16, -0.28, 1.25, 0.22],
        ],
    );
    rods(
        it,
        0.016,
        IRON,
        &[
            [-0.28, 1.25, 0.22, 0.28, 1.25, 0.22],
            [-0.28, 0.7, 0.2, 0.28, 0.7, 0.2],
        ],
    );
    wheels(
        it,
        (0.15, 0.06),
        STEEL,
        &[[0.34, 0.15, 0.16], [-0.34, 0.15, 0.16]],
    );
    boxes(it, IRON, &[[0.0, 0.8, -0.13, 0.54, 0.04, 0.01]]);
    rings(
        it,
        Vec3::Z,
        (0.16, 0.018),
        DARK,
        &[[0.0, 0.95, 0.24], [0.0, 0.95, 0.27]],
    );
}

/// A cage on wheels full of white linen.
pub(crate) fn linen_cage(it: &mut Solid, color: Color) {
    wheels(
        it,
        (0.06, 0.04),
        STEEL,
        &[
            [0.36, 0.06, 0.28],
            [-0.36, 0.06, 0.28],
            [0.36, 0.06, -0.28],
            [-0.36, 0.06, -0.28],
        ],
    );
    boxes(it, color, &[[0.0, 0.13, 0.0, 0.8, 0.03, 0.64]]);
    for (x, _, _) in each(8, 1) {
        rods(
            it,
            0.007,
            color,
            &[
                [x * 0.11, 0.16, 0.31, x * 0.11, 1.5, 0.31],
                [x * 0.11, 0.16, -0.31, x * 0.11, 1.5, -0.31],
            ],
        );
    }
    for (_, z, _) in each(1, 6) {
        rods(
            it,
            0.007,
            color,
            &[
                [0.39, 0.16, z * 0.12, 0.39, 1.5, z * 0.12],
                [-0.39, 0.16, z * 0.12, -0.39, 1.5, z * 0.12],
            ],
        );
    }
    for level in 0..4_u8 {
        rods(
            it,
            0.009,
            color,
            &[
                [
                    -0.39,
                    0.3 + f32::from(level) * 0.4,
                    0.31,
                    0.39,
                    0.3 + f32::from(level) * 0.4,
                    0.31,
                ],
                [
                    -0.39,
                    0.3 + f32::from(level) * 0.4,
                    -0.31,
                    0.39,
                    0.3 + f32::from(level) * 0.4,
                    -0.31,
                ],
            ],
        );
        rods(
            it,
            0.009,
            color,
            &[
                [
                    0.39,
                    0.3 + f32::from(level) * 0.4,
                    -0.31,
                    0.39,
                    0.3 + f32::from(level) * 0.4,
                    0.31,
                ],
                [
                    -0.39,
                    0.3 + f32::from(level) * 0.4,
                    -0.31,
                    -0.39,
                    0.3 + f32::from(level) * 0.4,
                    0.31,
                ],
            ],
        );
    }
    for number in 0..11_u8 {
        let (x, z) = strewn(number);
        orbs(
            it,
            if number % 4 == 1 {
                shade(BLUE, 3.0)
            } else {
                WHITE
            },
            &[[
                x * 0.4 - 0.2,
                0.3 + f32::from(number) * 0.1,
                z * 0.22 - 0.11,
                0.42,
                0.28,
                0.36,
            ]],
        );
    }
}

/// A rack of large water bottles.
pub(crate) fn water_jug_rack(it: &mut Solid, color: Color) {
    boxes(
        it,
        IRON,
        &[
            [0.62, 0.0, 0.2, 0.04, 1.4, 0.04],
            [-0.62, 0.0, 0.2, 0.04, 1.4, 0.04],
            [0.62, 0.0, -0.2, 0.04, 1.4, 0.04],
            [-0.62, 0.0, -0.2, 0.04, 1.4, 0.04],
        ],
    );
    for level in 0..3_u8 {
        let y = 0.1 + f32::from(level) * 0.44;
        boxes(
            it,
            IRON,
            &[
                [0.0, y, 0.2, 1.26, 0.03, 0.03],
                [0.0, y, -0.2, 1.26, 0.03, 0.03],
            ],
        );
        for (x, _, _) in each(4, 1) {
            let foot = at(x * 0.3, y + 0.14, 0.26);
            it.turned(
                (foot, -Vec3::Z),
                &[
                    (0.0, 0.12),
                    (0.02, 0.135),
                    (0.3, 0.135),
                    (0.38, 0.12),
                    (0.44, 0.035),
                    (0.5, 0.035),
                ],
                12,
                color,
            );
            it.turned(
                (foot - Vec3::Z * 0.49, -Vec3::Z),
                &[(0.0, 0.038), (0.025, 0.038)],
                9,
                BLUE,
            );
        }
    }
}

/// Sacks of flour and rice on a pallet.
pub(crate) fn stack_of_sacks(it: &mut Solid, color: Color) {
    for (x, _, _) in each(3, 1) {
        boxes(it, WOOD, &[[x * 0.48, 0.0, 0.0, 0.1, 0.1, 0.9]]);
    }
    boxes(it, WOOD, &[[0.0, 0.1, 0.0, 1.1, 0.03, 0.9]]);
    for level in 0..5_u8 {
        for (x, z, number) in each(2, 2) {
            if level == 4 && number % 3 == 0 {
                continue;
            }
            let (a, b) = strewn(number + level * 5);
            it.bevelled(
                at(
                    x * 0.52 + a * 0.03,
                    0.2 + f32::from(level) * 0.14,
                    z * 0.42 + b * 0.03,
                ),
                at(0.52, 0.15, 0.42),
                0.06,
                shade(color, 0.85 + a * 0.3),
            );
            labels(
                it,
                shade(RED, 1.2),
                &[[
                    x * 0.52,
                    0.2 + f32::from(level) * 0.14,
                    z * 0.42 - 0.215 + b * 0.03,
                    0.14,
                    0.04,
                ]],
            );
        }
    }
}

/// A belt of rollers that boxes slide on.
pub(crate) fn roller_conveyor(it: &mut Solid, color: Color) {
    boxes(
        it,
        color,
        &[
            [0.28, 0.7, 0.0, 0.03, 0.1, 2.6],
            [-0.28, 0.7, 0.0, 0.03, 0.1, 2.6],
        ],
    );
    boxes(
        it,
        IRON,
        &[
            [0.28, 0.0, 1.1, 0.04, 0.72, 0.04],
            [-0.28, 0.0, 1.1, 0.04, 0.72, 0.04],
            [0.28, 0.0, -1.1, 0.04, 0.72, 0.04],
            [-0.28, 0.0, -1.1, 0.04, 0.72, 0.04],
        ],
    );
    for (_, z, _) in each(1, 17) {
        it.turned(
            (at(-0.265, 0.77, z * 0.15), Vec3::X),
            &[(0.0, 0.025), (0.53, 0.025)],
            8,
            STEEL,
        );
    }
    boxes(
        it,
        CRUST,
        &[
            [0.0, 0.795, -0.6, 0.36, 0.26, 0.4],
            [0.03, 0.795, 0.5, 0.42, 0.2, 0.5],
        ],
    );
    boxes(it, CREAM, &[[0.0, 0.8, -0.6, 0.05, 0.257, 0.403]]);
}
