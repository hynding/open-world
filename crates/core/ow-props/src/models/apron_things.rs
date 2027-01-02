//! What stands about aircraft on the ground.

use super::bits::{
    BLUE, CONCRETE, CREAM, DARK, GREEN, ORANGE, PANE, RED, SAND, YELLOW, settle, two_sided, upright,
};
use super::fits::{boxes, cans, labels, orbs, rings, rods, wheels};
use super::parts::{VIOLET, WARNING, strewn, words};
use super::{IRON, RUBBER, STEEL, WHITE, at};
use crate::solid::{Color, Solid, shade};
use ow_math::Vec3;

/// Two wedges that hold an aeroplane's wheel.
pub(crate) fn wheel_chocks(it: &mut Solid, color: Color) {
    for z in [-0.3_f32, 0.3] {
        let side = z.signum();
        for x in [-0.2_f32, 0.2] {
            it.face(
                &[
                    at(x, 0.0, z),
                    at(x, 0.0, z + side * 0.24),
                    at(x, 0.18, z + side * 0.2),
                ],
                color,
            );
        }
        two_sided(
            it,
            &[
                at(-0.2, 0.0, z),
                at(0.2, 0.0, z),
                at(0.2, 0.18, z + side * 0.2),
                at(-0.2, 0.18, z + side * 0.2),
            ],
            color,
        );
        two_sided(
            it,
            &[
                at(-0.2, 0.0, z + side * 0.24),
                at(0.2, 0.0, z + side * 0.24),
                at(0.2, 0.18, z + side * 0.2),
                at(-0.2, 0.18, z + side * 0.2),
            ],
            shade(color, 0.8),
        );
        for x in [-0.2_f32, 0.2] {
            it.face(
                &[
                    at(x, 0.0, z + side * 0.24),
                    at(x, 0.0, z),
                    at(x, 0.18, z + side * 0.2),
                ],
                color,
            );
        }
    }
    it.pipe(
        &[
            at(0.2, 0.05, -0.45),
            at(0.32, 0.02, -0.2),
            at(0.3, 0.02, 0.2),
            at(0.2, 0.05, 0.45),
        ],
        0.012,
        6,
        CREAM,
    );
}

/// Steps on wheels up to an aeroplane.
pub(crate) fn aircraft_stairs(it: &mut Solid, color: Color) {
    for step in 0..11_u8 {
        boxes(
            it,
            IRON,
            &[[
                0.0,
                0.3 + f32::from(step) * 0.2,
                -1.5 + f32::from(step) * 0.26,
                1.1,
                0.04,
                0.3,
            ]],
        );
    }
    boxes(it, IRON, &[[0.0, 2.5, 1.75, 1.3, 0.06, 1.0]]);
    for x in [-0.6_f32, 0.6] {
        it.face(
            &[
                at(x, 0.2, -1.7),
                at(x, 2.5, 1.3),
                at(x, 2.75, 1.2),
                at(x, 0.5, -1.75),
            ],
            color,
        );
        it.face(
            &[
                at(x, 0.5, -1.75),
                at(x, 2.75, 1.2),
                at(x, 2.5, 1.3),
                at(x, 0.2, -1.7),
            ],
            color,
        );
        rods(
            it,
            0.025,
            WARNING,
            &[
                [x, 1.4, -1.7, x, 3.5, 1.2],
                [x, 3.5, 1.2, x, 3.5, 2.2],
                [x, 0.4, -1.7, x, 1.4, -1.7],
                [x, 2.5, 1.3, x, 3.5, 1.2],
                [x, 2.5, 2.2, x, 3.5, 2.2],
                [x, 1.45, -0.25, x, 2.5, -0.25],
            ],
        );
        rods(
            it,
            0.05,
            shade(color, 0.7),
            &[[x, 0.45, 1.6, x, 2.5, 1.6], [x, 0.45, 1.6, x, 1.2, -0.5]],
        );
    }
    boxes(it, BLUE, &[[0.0, 0.3, 0.7, 1.3, 0.25, 2.2]]);
    wheels(
        it,
        (0.28, 0.18),
        STEEL,
        &[
            [0.62, 0.28, 0.9],
            [-0.62, 0.28, 0.9],
            [0.62, 0.28, -0.9],
            [-0.62, 0.28, -0.9],
        ],
    );
    wheels(
        it,
        (0.2, 0.12),
        STEEL,
        &[[0.5, 0.2, -1.0], [-0.5, 0.2, -1.0]],
    );
    settle(it);
}

/// A small tanker of fuel for aeroplanes.
pub(crate) fn fuel_bowser(it: &mut Solid, color: Color) {
    boxes(it, IRON, &[[0.0, 0.45, 0.0, 1.5, 0.12, 3.4]]);
    it.turned(
        (at(0.0, 1.2, -1.5), Vec3::Z),
        &[(0.0, 0.4), (0.1, 0.62), (2.9, 0.62), (3.0, 0.4)],
        20,
        color,
    );
    for z in [-0.9_f32, 0.0, 0.9] {
        it.turned(
            (at(0.0, 1.2, z), Vec3::Z),
            &[(0.0, 0.64), (0.06, 0.64)],
            20,
            shade(color, 0.8),
        );
    }
    words(it, at(-0.66, 1.2, 0.0), 0.3, "JET A", DARK);
    wheels(
        it,
        (0.38, 0.24),
        STEEL,
        &[
            [0.66, 0.38, 1.1],
            [-0.66, 0.38, 1.1],
            [0.66, 0.38, -1.1],
            [-0.66, 0.38, -1.1],
        ],
    );
    boxes(it, STEEL, &[[0.0, 0.6, 1.65, 1.2, 0.9, 0.12]]);
    rings(it, Vec3::Z, (0.22, 0.05), RUBBER, &[[0.25, 1.05, 1.55]]);
    boxes(it, RED, &[[-0.4, 1.1, 1.74, 0.3, 0.2, 0.04]]);
    upright(
        it,
        at(0.0, 1.8, 0.0),
        &[(0.0, 0.25), (0.1, 0.25), (0.14, 0.1)],
        12,
        STEEL,
    );
    rods(it, 0.03, IRON, &[[0.0, 0.5, -1.7, 0.0, 0.4, -2.5]]);
    settle(it);
}

/// A cart full of suitcases.
pub(crate) fn loaded_baggage_cart(it: &mut Solid, color: Color) {
    boxes(it, color, &[[0.0, 0.4, 0.0, 1.4, 0.08, 2.4]]);
    boxes(
        it,
        color,
        &[
            [0.68, 0.48, 1.1, 0.05, 1.3, 0.05],
            [-0.68, 0.48, 1.1, 0.05, 1.3, 0.05],
        ],
    );
    boxes(
        it,
        color,
        &[
            [0.68, 0.48, -1.1, 0.05, 1.3, 0.05],
            [-0.68, 0.48, -1.1, 0.05, 1.3, 0.05],
        ],
    );
    boxes(it, shade(color, 1.3), &[[0.0, 1.78, 0.0, 1.5, 0.05, 2.5]]);
    wheels(
        it,
        (0.2, 0.12),
        STEEL,
        &[
            [0.58, 0.2, 0.9],
            [-0.58, 0.2, 0.9],
            [0.58, 0.2, -0.9],
            [-0.58, 0.2, -0.9],
        ],
    );
    rods(it, 0.025, IRON, &[[0.0, 0.35, -1.2, 0.0, 0.25, -1.9]]);
    for number in 0..14_u8 {
        let (a, _) = strewn(number);
        let (level, place) = (number / 5, number % 5);
        let (x, z) = (
            if place % 2 == 0 { 0.32 } else { -0.34 },
            f32::from(place / 2) * 0.72 - 0.75,
        );
        it.bevelled(
            at(x, 0.68 + f32::from(level) * 0.38, z),
            at(0.56, 0.36, 0.5 + a * 0.16),
            0.05,
            [DARK, BLUE, RED, shade(SAND, 0.7), shade(GREEN, 0.7), VIOLET][usize::from(number % 6)],
        );
    }
    settle(it);
}

/// A small tractor that pulls baggage carts.
pub(crate) fn baggage_tug(it: &mut Solid, color: Color) {
    it.bevelled(at(0.0, 0.58, -0.5), at(1.3, 0.55, 1.3), 0.06, color);
    it.bevelled(at(0.0, 0.48, 0.75), at(1.3, 0.36, 1.2), 0.06, color);
    wheels(
        it,
        (0.3, 0.2),
        STEEL,
        &[[0.58, 0.3, -0.7], [-0.58, 0.3, -0.7]],
    );
    wheels(
        it,
        (0.34, 0.22),
        STEEL,
        &[[0.58, 0.34, 0.85], [-0.58, 0.34, 0.85]],
    );
    boxes(
        it,
        DARK,
        &[
            [0.0, 0.66, 0.5, 1.0, 0.12, 0.45],
            [0.0, 0.78, 0.78, 1.0, 0.5, 0.12],
        ],
    );
    rods(
        it,
        0.03,
        DARK,
        &[
            [0.6, 0.6, 1.25, 0.6, 1.85, 1.1],
            [-0.6, 0.6, 1.25, -0.6, 1.85, 1.1],
        ],
    );
    rods(
        it,
        0.03,
        DARK,
        &[
            [0.6, 0.8, -0.1, 0.6, 1.85, 0.0],
            [-0.6, 0.8, -0.1, -0.6, 1.85, 0.0],
        ],
    );
    boxes(it, color, &[[0.0, 1.85, 0.5, 1.35, 0.06, 1.4]]);
    rings(
        it,
        at(0.0, 0.7, 0.7),
        (0.18, 0.016),
        DARK,
        &[[-0.3, 1.05, 0.1]],
    );
    labels(
        it,
        SAND,
        &[
            [0.45, 0.65, -1.155, 0.18, 0.12],
            [-0.45, 0.65, -1.155, 0.18, 0.12],
        ],
    );
    orbs(it, ORANGE, &[[0.4, 1.96, 0.5, 0.14, 0.12, 0.14]]);
    boxes(it, IRON, &[[0.0, 0.35, 1.38, 0.2, 0.12, 0.2]]);
    settle(it);
}

/// A cart that gives an aeroplane power.
pub(crate) fn ground_power_cart(it: &mut Solid, color: Color) {
    it.bevelled(at(0.0, 0.85, 0.0), at(1.1, 1.0, 1.9), 0.05, color);
    wheels(
        it,
        (0.22, 0.14),
        STEEL,
        &[
            [0.5, 0.22, 0.65],
            [-0.5, 0.22, 0.65],
            [0.5, 0.22, -0.65],
            [-0.5, 0.22, -0.65],
        ],
    );
    for level in 0..6_u8 {
        boxes(
            it,
            DARK,
            &[[0.0, 0.55 + f32::from(level) * 0.1, -0.955, 0.8, 0.03, 0.02]],
        );
        boxes(
            it,
            DARK,
            &[
                [0.555, 0.6 + f32::from(level) * 0.1, 0.4, 0.01, 0.03, 0.7],
                [-0.555, 0.6 + f32::from(level) * 0.1, 0.4, 0.01, 0.03, 0.7],
            ],
        );
    }
    labels(it, YELLOW, &[[-0.3, 1.22, -0.96, 0.3, 0.1]]);
    cans(it, STEEL, &[[0.3, 1.35, 0.5, 0.05, 0.35]]);
    it.pipe(
        &[
            at(-0.5, 1.0, -0.5),
            at(-0.8, 0.9, -0.6),
            at(-0.85, 0.1, -0.7),
            at(-0.6, 0.05, -1.2),
            at(0.0, 0.05, -1.4),
            at(0.5, 0.05, -1.3),
        ],
        0.035,
        6,
        RUBBER,
    );
    boxes(it, RED, &[[0.55, 0.02, -1.3, 0.2, 0.1, 0.12]]);
    settle(it);
}

/// A long bar that pushes aeroplanes.
pub(crate) fn tow_bar(it: &mut Solid, color: Color) {
    rods(it, 0.05, color, &[[0.0, 0.3, -1.8, 0.0, 0.3, 1.8]]);
    rods(
        it,
        0.025,
        color,
        &[
            [0.02, 0.3, 1.5, 0.22, 0.3, 2.0],
            [-0.02, 0.3, 1.5, -0.22, 0.3, 2.0],
        ],
    );
    wheels(
        it,
        (0.14, 0.07),
        STEEL,
        &[[0.22, 0.14, 0.1], [-0.22, 0.14, 0.1]],
    );
    rods(
        it,
        0.03,
        IRON,
        &[
            [-0.22, 0.14, 0.1, 0.22, 0.14, 0.1],
            [0.0, 0.14, 0.1, 0.0, 0.3, 0.1],
        ],
    );
    rings(it, Vec3::Y, (0.09, 0.025), IRON, &[[0.0, 0.3, -1.9]]);
    boxes(it, WHITE, &[[0.0, 0.22, -0.9, 0.12, 0.16, 0.5]]);
}

/// A small aeroplane tied to the ground.
pub(crate) fn aeroplane_tied_down(it: &mut Solid, color: Color) {
    it.turned(
        (at(0.0, 1.25, -2.3), Vec3::Z),
        &[
            (0.0, 0.18),
            (0.06, 0.38),
            (0.9, 0.5),
            (1.3, 0.55),
            (2.3, 0.56),
            (3.2, 0.36),
            (5.2, 0.1),
        ],
        14,
        color,
    );
    boxes(it, color, &[[0.0, 1.85, -0.5, 9.4, 0.1, 1.3]]);
    boxes(
        it,
        RED,
        &[
            [4.4, 1.845, -0.5, 0.5, 0.11, 1.32],
            [-4.4, 1.845, -0.5, 0.5, 0.11, 1.32],
        ],
    );
    boxes(
        it,
        shade(color, 0.92),
        &[
            [2.8, 1.84, 0.2, 2.6, 0.09, 0.2],
            [-2.8, 1.84, 0.2, 2.6, 0.09, 0.2],
        ],
    );
    rods(
        it,
        0.035,
        color,
        &[
            [0.5, 0.85, -0.6, 2.6, 1.85, -0.6],
            [-0.5, 0.85, -0.6, -2.6, 1.85, -0.6],
        ],
    );
    boxes(
        it,
        shade(PANE, 0.6),
        &[
            [0.0, 1.5, -1.0, 0.95, 0.36, 0.9],
            [0.0, 1.55, -0.1, 1.0, 0.28, 0.8],
        ],
    );
    boxes(it, color, &[[0.0, 1.3, 2.6, 3.0, 0.06, 0.8]]);
    two_sided(
        it,
        &[
            at(0.0, 1.3, 1.6),
            at(0.0, 2.4, 2.7),
            at(0.0, 2.4, 3.0),
            at(0.0, 1.3, 3.0),
        ],
        color,
    );
    two_sided(
        it,
        &[
            at(0.01, 2.1, 2.45),
            at(0.01, 2.4, 2.7),
            at(0.01, 2.4, 3.0),
            at(0.01, 2.1, 3.0),
        ],
        RED,
    );
    boxes(it, RED, &[[0.0, 1.18, -0.9, 1.07, 0.1, 2.0]]);
    orbs(it, RED, &[[0.0, 1.25, -2.4, 0.3, 0.3, 0.4]]);
    boxes(it, DARK, &[[0.0, 0.4, -2.42, 0.1, 1.7, 0.03]]);
    rods(
        it,
        0.04,
        color,
        &[
            [0.3, 0.95, -0.3, 1.05, 0.25, -0.2],
            [-0.3, 0.95, -0.3, -1.05, 0.25, -0.2],
        ],
    );
    wheels(
        it,
        (0.22, 0.12),
        WHITE,
        &[[1.1, 0.22, -0.2], [-1.1, 0.22, -0.2]],
    );
    rods(it, 0.03, color, &[[0.0, 0.9, -1.8, 0.0, 0.2, -1.9]]);
    wheels(it, (0.18, 0.1), WHITE, &[[0.0, 0.18, -1.9]]);
    rods(
        it,
        0.012,
        CREAM,
        &[
            [3.4, 1.85, -0.5, 3.7, 0.0, -0.5],
            [-3.4, 1.85, -0.5, -3.7, 0.0, -0.5],
        ],
    );
    rods(it, 0.012, CREAM, &[[0.0, 1.2, 2.7, 0.0, 0.0, 3.1]]);
    cans(
        it,
        CONCRETE,
        &[[3.7, 0.0, -0.5, 0.12, 0.04], [-3.7, 0.0, -0.5, 0.12, 0.04]],
    );
}
