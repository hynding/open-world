//! What one trains with.

use super::bits::{
    BLUE, CONCRETE, CREAM, DARK, PANE, RED, YELLOW, corners, cube, each, gay, orb, settle, stone,
    turns, upright,
};
use super::fits::{boxes, cans, labels, rings, rods};
use super::parts::{star, words};
use super::{IRON, RUBBER, STEEL, WHITE, WOOD, at};
use crate::solid::{Color, Solid, shade};
use ow_math::Vec3;

/// Two heavy ropes to shake.
pub(crate) fn battle_ropes(it: &mut Solid, color: Color) {
    boxes(it, IRON, &[[0.0, 0.0, 1.4, 0.5, 0.05, 0.5]]);
    boxes(it, YELLOW, &[[0.0, 0.05, 1.4, 0.1, 0.22, 0.1]]);
    rings(it, Vec3::Z, (0.07, 0.016), IRON, &[[0.0, 0.2, 1.32]]);
    for side in [-1.0_f32, 1.0] {
        for step in 0..17_u8 {
            let place = |step: u8| {
                let t = f32::from(step) / 17.0;
                at(
                    side * (0.05 + 0.34 * t) + 0.04 * (t * 19.0).sin(),
                    0.025 + 0.11 * (1.0 - t) * (1.0 - t) + 0.05 * (t * 16.0).sin().max(0.0),
                    1.3 - 3.0 * t,
                )
            };
            it.bar(
                place(step),
                place(step + 1),
                0.026,
                7,
                shade(color, if step % 2 == 0 { 1.0 } else { 1.5 }),
            );
        }
        rods(
            it,
            0.032,
            RED,
            &[[side * 0.43, 0.03, -1.7, side * 0.45, 0.03, -1.95]],
        );
    }
}

/// Three boxes to jump onto.
pub(crate) fn jumping_boxes(it: &mut Solid, color: Color) {
    boxes(
        it,
        color,
        &[
            [-0.62, 0.0, 0.0, 0.5, 0.45, 0.5],
            [0.0, 0.0, 0.02, 0.5, 0.6, 0.55],
            [0.64, 0.0, 0.0, 0.55, 0.75, 0.6],
        ],
    );
    labels(
        it,
        DARK,
        &[
            [-0.62, 0.22, -0.253, 0.3, 0.22],
            [0.0, 0.3, -0.257, 0.3, 0.24],
            [0.64, 0.38, -0.303, 0.3, 0.24],
        ],
    );
    words(it, at(-0.62, 0.22, -0.256), 0.13, "45", CREAM);
    words(it, at(0.0, 0.3, -0.26), 0.14, "60", CREAM);
    words(it, at(0.64, 0.38, -0.306), 0.14, "75", CREAM);
    boxes(
        it,
        DARK,
        &[
            [-0.62, 0.34, -0.252, 0.14, 0.05, 0.006],
            [0.0, 0.49, -0.257, 0.14, 0.05, 0.006],
            [0.64, 0.62, -0.302, 0.14, 0.05, 0.006],
        ],
    );
    boxes(
        it,
        DARK,
        &[
            [-0.62, 0.45, 0.0, 0.46, 0.012, 0.46],
            [0.0, 0.6, 0.02, 0.46, 0.012, 0.5],
            [0.64, 0.75, 0.0, 0.5, 0.012, 0.55],
        ],
    );
}

/// A ring for boxers with its ropes.
pub(crate) fn boxing_ring(it: &mut Solid, color: Color) {
    boxes(it, DARK, &[[0.0, 0.0, 0.0, 5.0, 0.55, 5.0]]);
    boxes(it, color, &[[0.0, 0.55, 0.0, 4.9, 0.05, 4.9]]);
    labels(it, WHITE, &[[0.0, 0.28, -2.503, 3.0, 0.3]]);
    words(it, at(0.0, 0.28, -2.507), 0.24, "BOXING", RED);
    for (number, (x, z)) in corners(2.2, 2.2).into_iter().enumerate() {
        cans(it, STEEL, &[[x, 0.6, z, 0.05, 1.35]]);
        let tone = if number % 3 == 0 {
            RED
        } else if number % 3 == 1 {
            WHITE
        } else {
            BLUE
        };
        boxes(it, tone, &[[x * 0.96, 0.85, z * 0.96, 0.18, 1.05, 0.18]]);
    }
    for (y, tone) in [(1.0_f32, RED), (1.32, WHITE), (1.64, shade(BLUE, 1.4))] {
        rods(
            it,
            0.022,
            tone,
            &[
                [-2.15, y, 2.15, 2.15, y, 2.15],
                [-2.15, y, -2.15, 2.15, y, -2.15],
            ],
        );
        rods(
            it,
            0.022,
            tone,
            &[
                [2.15, y, -2.15, 2.15, y, 2.15],
                [-2.15, y, -2.15, -2.15, y, 2.15],
            ],
        );
    }
    cans(it, WHITE, &[[0.0, 0.6, 0.0, 0.5, 0.004]]);
    star(it, at(0.0, 0.28, -2.51), 0.01, WHITE);
    boxes(
        it,
        IRON,
        &[
            [0.35, 0.0, -2.95, 0.04, 0.55, 0.9],
            [-0.35, 0.0, -2.95, 0.04, 0.55, 0.9],
        ],
    );
    for step in 0..3_u8 {
        boxes(
            it,
            IRON,
            &[[
                0.0,
                0.14 + f32::from(step) * 0.16,
                -3.25 + f32::from(step) * 0.28,
                0.7,
                0.04,
                0.28,
            ]],
        );
    }
    cans(it, RED, &[[1.8, 0.6, 1.8, 0.17, 0.42]]);
    cans(it, WHITE, &[[-1.8, 0.6, -1.8, 0.14, 0.3]]);
}

/// A hot wooden room with a stove.
pub(crate) fn sauna_cabin(it: &mut Solid, color: Color) {
    boxes(
        it,
        color,
        &[
            [0.0, 0.0, 0.0, 2.0, 0.08, 1.6],
            [0.0, 2.02, 0.0, 2.06, 0.08, 1.66],
        ],
    );
    boxes(it, shade(color, 0.9), &[[0.0, 0.08, 0.77, 2.0, 1.95, 0.06]]);
    boxes(
        it,
        shade(color, 0.95),
        &[
            [0.97, 0.08, 0.0, 0.06, 1.95, 1.6],
            [-0.97, 0.08, 0.0, 0.06, 1.95, 1.6],
        ],
    );
    for step in 0..9_u8 {
        boxes(
            it,
            shade(color, 0.7),
            &[
                [1.002, 0.22 + f32::from(step) * 0.2, 0.0, 0.006, 0.01, 1.6],
                [-1.002, 0.22 + f32::from(step) * 0.2, 0.0, 0.006, 0.01, 1.6],
            ],
        );
    }
    boxes(
        it,
        color,
        &[
            [-0.76, 0.08, -0.77, 0.48, 1.95, 0.06],
            [0.76, 0.08, -0.77, 0.48, 1.95, 0.06],
            [0.0, 1.9, -0.77, 1.04, 0.13, 0.06],
        ],
    );
    boxes(
        it,
        shade(color, 1.2),
        &[
            [0.48, 0.08, -0.79, 0.06, 1.84, 0.06],
            [-0.48, 0.08, -0.79, 0.06, 1.84, 0.06],
        ],
    );
    boxes(
        it,
        shade(PANE, 0.7),
        &[[0.0, 0.1, -0.78, 0.88, 1.78, 0.012]],
    );
    boxes(it, WOOD, &[[0.36, 0.85, -0.82, 0.04, 0.3, 0.05]]);
    boxes(
        it,
        shade(color, 1.2),
        &[
            [0.0, 0.45, 0.5, 1.85, 0.04, 0.5],
            [0.0, 0.9, 0.58, 1.85, 0.04, 0.4],
        ],
    );
    boxes(it, color, &[[0.0, 0.08, 0.28, 1.85, 0.37, 0.03]]);
    boxes(it, IRON, &[[-0.7, 0.08, -0.45, 0.4, 0.6, 0.4]]);
    for (x, z, number) in each(4, 4) {
        stone(
            it,
            at(-0.7 + x * 0.09, 0.71, -0.45 + z * 0.09),
            at(0.1, 0.09, 0.1),
            number,
            shade(CONCRETE, 0.5),
        );
    }
    upright(
        it,
        at(0.7, 0.94, 0.55),
        &[(0.0, 0.12), (0.2, 0.14)],
        12,
        WOOD,
    );
    rods(it, 0.012, WOOD, &[[0.7, 1.0, 0.55, 0.6, 1.25, 0.5]]);
    boxes(it, DARK, &[[0.76, 1.3, -0.805, 0.2, 0.12, 0.02]]);
    labels(it, shade(RED, 1.5), &[[0.76, 1.36, -0.817, 0.12, 0.05]]);
}

/// A frame with weights on cables.
pub(crate) fn cable_machine(it: &mut Solid, color: Color) {
    boxes(
        it,
        color,
        &[
            [0.0, 0.0, 0.1, 2.6, 0.06, 0.6],
            [0.0, 2.2, 0.1, 2.7, 0.1, 0.12],
        ],
    );
    for side in [-1.0_f32, 1.0] {
        boxes(
            it,
            color,
            &[
                [side * 1.25, 0.06, -0.1, 0.07, 2.15, 0.07],
                [side * 1.25, 0.06, 0.34, 0.07, 2.15, 0.07],
            ],
        );
        rods(
            it,
            0.012,
            STEEL,
            &[
                [1.1, 0.06, 0.1, 1.1, 2.2, 0.1],
                [-1.1, 0.06, 0.1, -1.1, 2.2, 0.1],
                [1.1, 0.06, -0.1, 1.1, 2.2, -0.1],
                [-1.1, 0.06, -0.1, -1.1, 2.2, -0.1],
            ],
        );
        for plate in 0..13_u8 {
            boxes(
                it,
                if plate < 8 { IRON } else { shade(IRON, 0.7) },
                &[[
                    side * 1.25,
                    0.1 + f32::from(plate) * 0.055,
                    0.12,
                    0.28,
                    0.048,
                    0.14,
                ]],
            );
        }
        boxes(it, YELLOW, &[[side * 1.25, 0.54, 0.02, 0.05, 0.02, 0.1]]);
        boxes(it, RED, &[[side * 1.25, 1.35, -0.17, 0.1, 0.16, 0.1]]);
        it.bar(
            at(side * 1.25 - 0.015, 1.43, -0.25),
            at(side * 1.25 + 0.015, 1.43, -0.25),
            0.05,
            12,
            STEEL,
        );
        rods(
            it,
            0.006,
            DARK,
            &[
                [side * 1.2, 1.4, -0.27, side * 0.9, 1.2, -0.42],
                [side * 1.25, 0.8, 0.12, side * 1.25, 2.2, 0.12],
            ],
        );
        rods(
            it,
            0.016,
            STEEL,
            &[[
                side * 0.9 - 0.06,
                1.17,
                -0.42,
                side * 0.9 + 0.06,
                1.17,
                -0.42,
            ]],
        );
        rods(
            it,
            0.006,
            STEEL,
            &[
                [side * 0.9, 1.22, -0.42, side * 0.9 - 0.06, 1.17, -0.42],
                [side * 0.9, 1.22, -0.42, side * 0.9 + 0.06, 1.17, -0.42],
            ],
        );
    }
    rods(it, 0.018, STEEL, &[[-0.5, 2.05, 0.1, 0.5, 2.05, 0.1]]);
    rods(
        it,
        0.018,
        STEEL,
        &[
            [0.5, 2.05, 0.1, 0.65, 1.95, 0.0],
            [-0.5, 2.05, 0.1, -0.65, 1.95, 0.0],
            [0.4, 2.05, 0.1, 0.4, 2.2, 0.1],
            [-0.4, 2.05, 0.1, -0.4, 2.2, 0.1],
        ],
    );
}

/// Heavy balls on a rack.
pub(crate) fn medicine_balls(it: &mut Solid, color: Color) {
    boxes(
        it,
        color,
        &[
            [0.5, 0.0, 0.0, 0.05, 0.04, 0.55],
            [-0.5, 0.0, 0.0, 0.05, 0.04, 0.55],
            [0.5, 0.04, 0.1, 0.05, 1.2, 0.05],
            [-0.5, 0.04, 0.1, 0.05, 1.2, 0.05],
        ],
    );
    for level in 0..3_u8 {
        let y = 0.28 + f32::from(level) * 0.4;
        rods(
            it,
            0.016,
            STEEL,
            &[[-0.5, y, 0.1, 0.5, y, 0.1], [-0.5, y, -0.1, 0.5, y, -0.1]],
        );
        for spot in 0..3_u8 {
            let x = (f32::from(spot) - 1.0) * 0.3;
            orb(
                it,
                at(x, y + 0.13, 0.0),
                cube(0.28),
                14,
                gay(spot + level * 2),
            );
            upright(
                it,
                at(x, y + 0.122, 0.0),
                &[(0.0, 0.1405), (0.016, 0.1405)],
                14,
                DARK,
            );
        }
    }
}

/// A sled with weights to push.
pub(crate) fn push_sled(it: &mut Solid, color: Color) {
    boxes(
        it,
        color,
        &[
            [0.3, 0.0, 0.0, 0.08, 0.05, 1.1],
            [-0.3, 0.0, 0.0, 0.08, 0.05, 1.1],
        ],
    );
    boxes(
        it,
        color,
        &[
            [0.3, 0.05, -0.5, 0.08, 0.1, 0.1],
            [-0.3, 0.05, -0.5, 0.08, 0.1, 0.1],
        ],
    );
    boxes(
        it,
        color,
        &[
            [0.0, 0.05, 0.0, 0.6, 0.06, 0.5],
            [0.0, 0.05, 0.35, 0.6, 0.06, 0.08],
            [0.0, 0.05, -0.4, 0.6, 0.06, 0.08],
        ],
    );
    cans(
        it,
        STEEL,
        &[
            [0.28, 0.05, 0.35, 0.025, 0.95],
            [-0.28, 0.05, 0.35, 0.025, 0.95],
            [0.28, 0.05, -0.4, 0.025, 0.95],
            [-0.28, 0.05, -0.4, 0.025, 0.95],
        ],
    );
    cans(it, STEEL, &[[0.0, 0.1, 0.0, 0.025, 0.5]]);
    for plate in 0..4_u8 {
        upright(
            it,
            at(0.0, 0.11 + f32::from(plate) * 0.06, 0.0),
            &[(0.0, 0.2), (0.01, 0.225), (0.045, 0.225), (0.055, 0.2)],
            18,
            if plate % 2 == 0 { DARK } else { IRON },
        );
    }
    cans(
        it,
        RUBBER,
        &[
            [0.28, 0.65, 0.35, 0.032, 0.3],
            [-0.28, 0.65, 0.35, 0.032, 0.3],
        ],
    );
    settle(it);
}

/// A wooden tub of ice and water.
pub(crate) fn ice_bath(it: &mut Solid, color: Color) {
    upright(
        it,
        at(0.0, 0.0, 0.0),
        &[(0.0, 0.6), (0.8, 0.68), (0.8, 0.6), (0.1, 0.54)],
        20,
        color,
    );
    for (sin, cos, _) in turns(20) {
        rods(
            it,
            0.01,
            shade(color, 0.6),
            &[[sin * 0.605, 0.02, cos * 0.605, sin * 0.68, 0.78, cos * 0.68]],
        );
    }
    upright(
        it,
        at(0.0, 0.15, 0.0),
        &[(0.0, 0.622), (0.04, 0.627)],
        20,
        IRON,
    );
    upright(
        it,
        at(0.0, 0.6, 0.0),
        &[(0.0, 0.667), (0.04, 0.672)],
        20,
        IRON,
    );
    cans(it, shade(BLUE, 3.0), &[[0.0, 0.6, 0.0, 0.58, 0.05]]);
    for (x, z, number) in each(6, 6) {
        if x * x + z * z < 8.0 && number % 5 != 2 {
            stone(
                it,
                at(x * 0.17 + 0.03, 0.65, z * 0.17),
                at(0.14, 0.09, 0.13),
                number,
                WHITE,
            );
        }
    }
    for step in 0..2_u8 {
        boxes(
            it,
            color,
            &[[
                0.0,
                0.2 + f32::from(step) * 0.22,
                -1.05 + f32::from(step) * 0.22,
                0.6,
                0.04,
                0.24,
            ]],
        );
    }
    boxes(
        it,
        color,
        &[
            [0.28, 0.0, -0.94, 0.04, 0.4, 0.4],
            [-0.28, 0.0, -0.94, 0.04, 0.4, 0.4],
        ],
    );
}
