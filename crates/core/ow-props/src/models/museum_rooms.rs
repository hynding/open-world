//! What museums show.

use super::bits::{
    BLUE, BRASS, CLAY, COCOA, CONCRETE, CREAM, DARK, GREEN, PANE, RED, YELLOW, corners, each, gay,
    ring, settle, turns, upright,
};
use super::fits::{boxes, cans, labels, orbs, rings, rods, wheels};
use super::parts::VIOLET;
use super::{IRON, STEEL, WHITE, WOOD, at};
use crate::solid::{Color, Solid, shade};
use ow_math::Vec3;

/// Coloured plates that hang in balance.
pub(crate) fn hanging_mobile(it: &mut Solid, color: Color) {
    cans(it, IRON, &[[0.0, 0.0, 0.0, 0.45, 0.05]]);
    it.pipe(
        &[
            at(0.0, 0.05, 0.0),
            at(0.1, 1.3, 0.0),
            at(0.0, 2.3, 0.0),
            at(-0.25, 2.5, 0.0),
            at(-0.5, 2.45, 0.0),
        ],
        0.03,
        6,
        IRON,
    );
    rods(it, 0.006, DARK, &[[-0.5, 2.45, 0.0, -0.5, 2.2, 0.0]]);
    rods(
        it,
        0.008,
        DARK,
        &[
            [-1.15, 2.25, 0.05, 0.3, 2.12, -0.05],
            [-0.9, 1.9, 0.2, -0.1, 1.85, -0.35],
            [-1.5, 1.95, 0.1, -0.85, 2.05, 0.0],
        ],
    );
    rods(
        it,
        0.005,
        DARK,
        &[
            [0.3, 2.12, -0.05, 0.3, 1.7, -0.05],
            [-0.5, 2.19, 0.0, -0.5, 1.87, -0.08],
            [-1.15, 2.25, 0.05, -1.15, 2.0, 0.05],
            [-1.5, 1.95, 0.1, -1.5, 1.65, 0.1],
            [-0.85, 2.05, 0.0, -0.85, 1.6, 0.0],
            [-0.9, 1.9, 0.2, -0.9, 1.4, 0.2],
            [-0.1, 1.85, -0.35, -0.1, 1.4, -0.35],
        ],
    );
    for (x, y, z, size, tone) in [
        (0.3_f32, 1.55_f32, -0.05_f32, 0.3_f32, color),
        (-1.5, 1.52, 0.1, 0.24, YELLOW),
        (-0.85, 1.47, 0.0, 0.24, shade(BLUE, 1.5)),
        (-0.9, 1.22, 0.2, 0.34, DARK),
        (-0.1, 1.24, -0.35, 0.3, color),
    ] {
        it.turned(
            (at(x, y, z - 0.008), Vec3::Z),
            &[(0.0, size * 0.5), (0.016, size * 0.5)],
            14,
            tone,
        );
    }
    settle(it);
}

/// A large canvas with splashes of paint.
pub(crate) fn large_abstract_canvas(it: &mut Solid, color: Color) {
    boxes(it, WOOD, &[[0.0, 0.5, 0.03, 2.2, 1.5, 0.03]]);
    boxes(it, color, &[[0.0, 0.49, 0.0, 2.24, 1.52, 0.04]]);
    boxes(
        it,
        IRON,
        &[
            [0.7, 0.0, 0.1, 0.04, 1.6, 0.04],
            [-0.7, 0.0, 0.1, 0.04, 1.6, 0.04],
            [0.7, 0.0, 0.15, 0.05, 0.04, 0.5],
            [-0.7, 0.0, 0.15, 0.05, 0.04, 0.5],
        ],
    );
    for spot in 0..26_u8 {
        let (a, b) = (
            f32::from(spot % 13 * 7 % 13) / 13.0,
            f32::from(spot % 23 * 11 % 23) / 23.0,
        );
        let size = 0.1 + f32::from(spot % 5) * 0.06;
        it.turned(
            (at((a - 0.5) * 1.8, 0.72 + b * 1.05, -0.02), -Vec3::Z),
            &[
                (0.0, size * 0.62),
                (0.004 + f32::from(spot) * 0.0004, size * 0.6),
            ],
            11,
            if spot % 4 == 0 { DARK } else { gay(spot) },
        );
    }
    for line in 0..9_u8 {
        let (a, b) = (f32::from(line * 5 % 9) / 9.0, f32::from(line * 7 % 9) / 9.0);
        rods(
            it,
            0.008,
            if line % 2 == 0 { DARK } else { RED },
            &[[
                a * 2.0 - 0.95,
                0.65 + b * 1.1,
                -0.025,
                b * 1.8 - 0.8,
                1.75 - a * 1.0,
                -0.025,
            ]],
        );
    }
}

/// An old black vase with red figures.
pub(crate) fn greek_vase(it: &mut Solid, color: Color) {
    boxes(
        it,
        shade(CONCRETE, 1.4),
        &[[0.0, 0.0, 0.0, 0.42, 1.0, 0.42]],
    );
    upright(
        it,
        at(0.0, 1.0, 0.0),
        &[
            (0.0, 0.07),
            (0.03, 0.07),
            (0.05, 0.04),
            (0.12, 0.1),
            (0.25, 0.17),
        ],
        20,
        shade(CLAY, 1.1),
    );
    upright(
        it,
        at(0.0, 1.25, 0.0),
        &[(0.0, 0.17), (0.05, 0.19), (0.07, 0.192)],
        20,
        color,
    );
    upright(
        it,
        at(0.0, 1.32, 0.0),
        &[(0.0, 0.192), (0.12, 0.18)],
        20,
        shade(CLAY, 1.1),
    );
    upright(
        it,
        at(0.0, 1.44, 0.0),
        &[
            (0.0, 0.18),
            (0.06, 0.12),
            (0.1, 0.065),
            (0.22, 0.055),
            (0.25, 0.09),
            (0.28, 0.09),
        ],
        20,
        color,
    );
    for side in [-1.0_f32, 1.0] {
        it.pipe(
            &[
                at(side * 0.06, 1.64, 0.0),
                at(side * 0.16, 1.66, 0.0),
                at(side * 0.17, 1.58, 0.0),
                at(side * 0.15, 1.46, 0.0),
            ],
            0.014,
            6,
            color,
        );
    }
    for (sin, cos, number) in turns(9) {
        let (x, z) = (sin * 0.19, cos * 0.19);
        orbs(it, color, &[[x, 1.38, z, 0.03, 0.09, 0.03]]);
        orbs(it, color, &[[x, 1.435, z * 0.98, 0.025, 0.025, 0.025]]);
        rods(
            it,
            0.005,
            color,
            &[[
                x,
                1.35,
                z,
                (f32::from(number) * 0.7 + 0.3).sin() * 0.193,
                1.325,
                (f32::from(number) * 0.7 + 0.3).cos() * 0.193,
            ]],
        );
    }
}

/// A crown under glass.
pub(crate) fn crown_case(it: &mut Solid, color: Color) {
    boxes(it, COCOA, &[[0.0, 0.0, 0.0, 0.6, 0.95, 0.6]]);
    boxes(it, shade(RED, 0.6), &[[0.0, 0.95, 0.0, 0.5, 0.04, 0.5]]);
    it.bevelled(
        at(0.0, 1.04, 0.0),
        at(0.34, 0.12, 0.34),
        0.05,
        [0.3, 0.02, 0.06, 1.0],
    );
    upright(
        it,
        at(0.0, 1.1, 0.0),
        &[(0.0, 0.11), (0.05, 0.115), (0.05, 0.105), (0.0, 0.1)],
        18,
        color,
    );
    for (sin, cos, number) in turns(8) {
        rods(
            it,
            0.01,
            color,
            &[[sin * 0.11, 1.14, cos * 0.11, sin * 0.125, 1.22, cos * 0.125]],
        );
        orbs(
            it,
            shade(gay(number), 1.3),
            &[[sin * 0.115, 1.125, cos * 0.115, 0.025, 0.025, 0.025]],
        );
        orbs(
            it,
            if number % 2 == 0 { WHITE } else { color },
            &[[sin * 0.125, 1.235, cos * 0.125, 0.035, 0.035, 0.035]],
        );
    }
    for (sin, cos, _) in turns(4) {
        rods(
            it,
            0.008,
            color,
            &[
                [sin * 0.125, 1.22, cos * 0.125, sin * 0.06, 1.3, cos * 0.06],
                [sin * 0.06, 1.3, cos * 0.06, 0.0, 1.28, 0.0],
            ],
        );
    }
    orbs(it, color, &[[0.0, 1.31, 0.0, 0.05, 0.05, 0.05]]);
    upright(
        it,
        at(0.0, 1.14, 0.0),
        &[(0.0, 0.1), (0.08, 0.1), (0.12, 0.03)],
        12,
        VIOLET,
    );
    boxes(
        it,
        BRASS,
        &[
            [0.28, 0.95, 0.28, 0.02, 0.6, 0.02],
            [-0.28, 0.95, 0.28, 0.02, 0.6, 0.02],
            [0.28, 0.95, -0.28, 0.02, 0.6, 0.02],
            [-0.28, 0.95, -0.28, 0.02, 0.6, 0.02],
        ],
    );
    boxes(
        it,
        BRASS,
        &[
            [0.0, 1.54, 0.28, 0.58, 0.02, 0.02],
            [0.0, 1.54, -0.28, 0.58, 0.02, 0.02],
        ],
    );
    boxes(
        it,
        BRASS,
        &[
            [0.28, 1.54, 0.0, 0.02, 0.02, 0.56],
            [-0.28, 1.54, 0.0, 0.02, 0.02, 0.56],
        ],
    );
}

/// An early aeroplane with two wings.
pub(crate) fn old_biplane(it: &mut Solid, color: Color) {
    it.turned(
        (at(0.0, 1.25, -1.9), Vec3::Z),
        &[
            (0.0, 0.3),
            (0.2, 0.42),
            (1.2, 0.44),
            (3.0, 0.3),
            (4.9, 0.08),
        ],
        12,
        color,
    );
    it.turned(
        (at(0.0, 1.25, -1.92), -Vec3::Z),
        &[(0.0, 0.3), (0.05, 0.2), (0.3, 0.06)],
        12,
        STEEL,
    );
    for (sin, cos, _) in turns(7) {
        it.bar(
            at(sin * 0.16, 1.25 + cos * 0.16, -1.97),
            at(sin * 0.44, 1.25 + cos * 0.44, -1.97),
            0.07,
            7,
            IRON,
        );
    }
    boxes(it, WOOD, &[[0.0, 0.2, -2.25, 0.16, 2.1, 0.04]]);
    boxes(
        it,
        color,
        &[
            [0.0, 0.95, -0.9, 6.4, 0.07, 1.1],
            [0.0, 2.3, -1.2, 6.8, 0.07, 1.1],
        ],
    );
    for x in [-2.4_f32, -1.2, 1.2, 2.4] {
        rods(
            it,
            0.025,
            WOOD,
            &[
                [x, 1.0, -1.25, x, 2.32, -1.55],
                [x, 1.0, -0.55, x, 2.32, -0.85],
            ],
        );
        rods(it, 0.006, STEEL, &[[x, 1.0, -0.9, x * 0.5, 2.32, -1.2]]);
    }
    rods(
        it,
        0.025,
        WOOD,
        &[
            [0.25, 1.6, -1.3, 0.5, 2.32, -1.5],
            [-0.25, 1.6, -1.3, -0.5, 2.32, -1.5],
            [0.25, 1.6, -0.7, 0.5, 2.32, -0.9],
            [-0.25, 1.6, -0.7, -0.5, 2.32, -0.9],
        ],
    );
    boxes(it, DARK, &[[0.0, 1.6, -0.1, 0.5, 0.1, 0.6]]);
    boxes(it, PANE, &[[0.0, 1.66, -0.42, 0.36, 0.2, 0.02]]);
    boxes(it, color, &[[0.0, 1.3, 2.7, 2.2, 0.04, 0.7]]);
    boxes(it, color, &[[0.0, 1.3, 2.8, 0.05, 0.8, 0.6]]);
    labels(
        it,
        WHITE,
        &[
            [2.6, 2.41, -1.2, 0.01, 0.01],
            [-2.6, 2.41, -1.2, 0.01, 0.01],
        ],
    );
    cans(
        it,
        WHITE,
        &[
            [-2.6, 2.37, -1.2, 0.4, 0.006],
            [2.6, 2.37, -1.2, 0.4, 0.006],
        ],
    );
    cans(
        it,
        BLUE,
        &[
            [-2.6, 2.376, -1.2, 0.28, 0.005],
            [2.6, 2.376, -1.2, 0.28, 0.005],
        ],
    );
    rods(
        it,
        0.03,
        IRON,
        &[
            [0.3, 0.95, -1.3, 0.75, 0.33, -1.3],
            [-0.3, 0.95, -1.3, -0.75, 0.33, -1.3],
        ],
    );
    rods(it, 0.025, IRON, &[[-0.8, 0.33, -1.3, 0.8, 0.33, -1.3]]);
    wheels(
        it,
        (0.33, 0.1),
        STEEL,
        &[[0.8, 0.33, -1.3], [-0.8, 0.33, -1.3]],
    );
    rods(it, 0.03, WOOD, &[[0.0, 1.1, 2.7, 0.0, 0.6, 3.05]]);
    settle(it);
}

/// A hairy mammoth with long tusks.
pub(crate) fn mammoth(it: &mut Solid, color: Color) {
    orbs(
        it,
        color,
        &[
            [0.0, 1.75, 0.3, 1.5, 1.5, 2.3],
            [0.0, 2.2, -0.35, 1.2, 1.1, 1.1],
        ],
    );
    orbs(
        it,
        shade(color, 1.1),
        &[[0.0, 2.35, -1.15, 0.85, 1.05, 0.85]],
    );
    orbs(it, shade(color, 1.25), &[[0.0, 2.9, -1.1, 0.55, 0.4, 0.5]]);
    for (x, z) in corners(0.45, 0.75) {
        upright(
            it,
            at(x, 0.0, z + 0.25),
            &[(0.0, 0.22), (0.06, 0.21), (0.5, 0.18), (1.4, 0.28)],
            11,
            color,
        );
        for toe in [-0.1_f32, 0.0, 0.1] {
            orbs(it, CREAM, &[[x + toe, 0.05, z + 0.05, 0.07, 0.08, 0.06]]);
        }
    }
    for step in 0..18_u8 {
        let angle = f32::from(step) * 0.35;
        rods(
            it,
            0.05,
            shade(color, 0.85),
            &[[
                angle.sin() * 0.66,
                1.5,
                0.3 + angle.cos() * 1.05,
                angle.sin() * 0.74,
                0.85,
                0.3 + angle.cos() * 1.1,
            ]],
        );
    }
    it.pipe(
        &[
            at(0.0, 2.1, -1.5),
            at(0.0, 1.6, -1.75),
            at(0.0, 1.0, -1.78),
            at(0.0, 0.6, -1.7),
            at(0.0, 0.4, -1.9),
        ],
        0.1,
        6,
        color,
    );
    for side in [-1.0_f32, 1.0] {
        it.pipe(
            &[
                at(side * 0.25, 1.95, -1.45),
                at(side * 0.5, 1.4, -1.75),
                at(side * 0.65, 1.1, -2.15),
                at(side * 0.5, 1.2, -2.6),
                at(side * 0.2, 1.55, -2.75),
            ],
            0.06,
            6,
            CREAM,
        );
        orbs(
            it,
            shade(color, 0.8),
            &[[side * 0.5, 2.3, -0.95, 0.12, 0.5, 0.35]],
        );
        orbs(it, DARK, &[[side * 0.3, 2.5, -1.5, 0.07, 0.07, 0.05]]);
    }
    rods(
        it,
        0.03,
        shade(color, 0.7),
        &[[0.0, 2.0, 1.4, 0.0, 1.3, 1.5]],
    );
    settle(it);
}

/// A large spiral shell turned to stone.
pub(crate) fn giant_ammonite(it: &mut Solid, color: Color) {
    boxes(it, COCOA, &[[0.0, 0.0, 0.0, 0.8, 0.5, 0.5]]);
    boxes(it, IRON, &[[0.0, 0.5, 0.0, 0.3, 0.05, 0.3]]);
    let heart = at(0.0, 1.12, 0.0);
    for step in 0..44_u8 {
        let (one, two) = (f32::from(step) * 0.36, f32::from(step + 1) * 0.36);
        let place = |angle: f32| heart + at(angle.cos(), angle.sin(), 0.0) * (0.03 + angle * 0.03);
        let thick = 0.02 + one * 0.0092;
        it.bar(
            place(one),
            place(two),
            thick * if step % 2 == 0 { 1.06 } else { 0.92 },
            10,
            shade(color, if step % 2 == 0 { 1.1 } else { 0.8 }),
        );
    }
    labels(it, WHITE, &[[0.0, 0.3, -0.253, 0.4, 0.16]]);
    settle(it);
}

/// A small town under glass.
pub(crate) fn model_town(it: &mut Solid, color: Color) {
    boxes(
        it,
        color,
        &[
            [0.8, 0.0, 0.5, 0.07, 0.7, 0.07],
            [-0.8, 0.0, 0.5, 0.07, 0.7, 0.07],
            [0.8, 0.0, -0.5, 0.07, 0.7, 0.07],
            [-0.8, 0.0, -0.5, 0.07, 0.7, 0.07],
        ],
    );
    boxes(it, color, &[[0.0, 0.7, 0.0, 1.8, 0.12, 1.2]]);
    boxes(it, shade(GREEN, 0.9), &[[0.0, 0.82, 0.0, 1.7, 0.01, 1.1]]);
    for (x, z, number) in each(8, 5) {
        if number % 9 == 3 {
            orbs(
                it,
                shade(GREEN, 1.6),
                &[
                    [x * 0.19, 0.86, z * 0.19, 0.07, 0.08, 0.07],
                    [x * 0.19 + 0.05, 0.85, z * 0.19 + 0.04, 0.06, 0.06, 0.06],
                ],
            );
        } else {
            let high = 0.05 + f32::from(number * 5 % 7) * 0.035;
            boxes(
                it,
                if number % 3 == 0 {
                    shade(CLAY, 1.3)
                } else if number % 3 == 1 {
                    CREAM
                } else {
                    shade(WHITE, 0.8)
                },
                &[[x * 0.19, 0.83, z * 0.19, 0.11, high, 0.12]],
            );
            boxes(
                it,
                IRON,
                &[[x * 0.19, 0.83 + high, z * 0.19, 0.09, 0.012, 0.1]],
            );
        }
    }
    for z in [-0.285_f32, -0.095, 0.095, 0.285] {
        boxes(it, shade(DARK, 4.0), &[[0.0, 0.83, z, 1.7, 0.003, 0.05]]);
    }
    boxes(it, shade(BLUE, 2.0), &[[0.0, 0.83, -0.5, 1.7, 0.004, 0.1]]);
    boxes(
        it,
        BRASS,
        &[
            [0.87, 0.82, 0.57, 0.025, 0.5, 0.025],
            [-0.87, 0.82, 0.57, 0.025, 0.5, 0.025],
            [0.87, 0.82, -0.57, 0.025, 0.5, 0.025],
            [-0.87, 0.82, -0.57, 0.025, 0.5, 0.025],
        ],
    );
    boxes(
        it,
        BRASS,
        &[
            [0.0, 1.3, 0.57, 1.76, 0.025, 0.025],
            [0.0, 1.3, -0.57, 1.76, 0.025, 0.025],
        ],
    );
    boxes(
        it,
        BRASS,
        &[
            [0.87, 1.3, 0.0, 0.025, 0.025, 1.16],
            [-0.87, 1.3, 0.0, 0.025, 0.025, 1.16],
        ],
    );
}

/// One of the first motor cars.
pub(crate) fn first_motor_car(it: &mut Solid, color: Color) {
    for (x, z) in corners(0.72, 1.15) {
        ring(it, at(x, 0.42, z), Vec3::X, 0.38, 0.04, DARK);
        for (sin, cos, _) in turns(8) {
            rods(
                it,
                0.012,
                YELLOW,
                &[[x, 0.42, z, x, 0.42 + sin * 0.37, z + cos * 0.37]],
            );
        }
        it.bar(at(x - 0.06, 0.42, z), at(x + 0.06, 0.42, z), 0.06, 8, BRASS);
    }
    rods(
        it,
        0.025,
        IRON,
        &[
            [-0.7, 0.42, 1.15, 0.7, 0.42, 1.15],
            [-0.7, 0.42, -1.15, 0.7, 0.42, -1.15],
        ],
    );
    boxes(it, IRON, &[[0.0, 0.5, 0.0, 0.8, 0.08, 2.9]]);
    boxes(
        it,
        color,
        &[
            [0.0, 0.58, -1.0, 0.7, 0.45, 0.8],
            [0.0, 0.58, 0.5, 1.05, 0.3, 1.5],
        ],
    );
    boxes(it, BRASS, &[[0.0, 0.58, -1.42, 0.6, 0.48, 0.06]]);
    labels(it, DARK, &[[0.0, 0.82, -1.452, 0.48, 0.38]]);
    boxes(
        it,
        DARK,
        &[
            [0.0, 0.88, 0.25, 1.0, 0.14, 0.5],
            [0.0, 0.95, 0.5, 1.0, 0.45, 0.12],
            [0.0, 0.88, 1.0, 1.0, 0.14, 0.45],
            [0.0, 0.95, 1.24, 1.0, 0.45, 0.1],
        ],
    );
    boxes(it, color, &[[0.0, 0.58, -0.5, 0.9, 0.4, 0.05]]);
    boxes(it, PANE, &[[0.0, 1.1, -0.48, 0.9, 0.4, 0.015]]);
    boxes(
        it,
        BRASS,
        &[
            [0.46, 0.95, -0.48, 0.025, 0.56, 0.025],
            [-0.46, 0.95, -0.48, 0.025, 0.56, 0.025],
        ],
    );
    rings(
        it,
        Vec3::new(0.0, 0.8, -0.6),
        (0.18, 0.016),
        WOOD,
        &[[-0.25, 1.12, -0.15]],
    );
    rods(it, 0.018, BRASS, &[[-0.25, 0.7, -0.55, -0.25, 1.12, -0.15]]);
    for x in [-0.42_f32, 0.42] {
        it.turned(
            (at(x, 0.85, -1.4), -Vec3::Z),
            &[(0.0, 0.06), (0.1, 0.12), (0.14, 0.12)],
            14,
            BRASS,
        );
    }
    boxes(
        it,
        color,
        &[
            [0.72, 0.8, 1.15, 0.2, 0.03, 0.7],
            [-0.72, 0.8, 1.15, 0.2, 0.03, 0.7],
            [0.72, 0.8, -1.15, 0.2, 0.03, 0.7],
            [-0.72, 0.8, -1.15, 0.2, 0.03, 0.7],
        ],
    );
    boxes(it, DARK, &[[0.0, 1.95, 0.7, 1.15, 0.05, 1.7]]);
    rods(
        it,
        0.015,
        BRASS,
        &[
            [0.5, 0.88, 0.62, 0.54, 1.96, 0.68],
            [-0.5, 0.88, 0.62, -0.54, 1.96, 0.68],
            [0.5, 0.88, -0.62, 0.54, 1.96, -0.68],
            [-0.5, 0.88, -0.62, -0.54, 1.96, -0.68],
        ],
    );
    boxes(
        it,
        IRON,
        &[
            [0.68, 0.42, 0.0, 0.24, 0.03, 1.4],
            [-0.68, 0.42, 0.0, 0.24, 0.03, 1.4],
        ],
    );
    settle(it);
}
