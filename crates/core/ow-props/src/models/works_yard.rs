//! What stands in the yards of works.

use super::bits::{
    BLUE, DARK, GREEN, RED, YELLOW, corners, cut_at_ground, each, settle, stone, turned, turns,
    two_sided, upright,
};
use super::fits::{boxes, cans, labels, orbs, plain, rings, rods, wheels};
use super::parts::{WARNING, strewn, words};
use super::{IRON, RUBBER, STEEL, WHITE, WOOD, at};
use crate::solid::{Color, Solid, shade};
use ow_math::Vec3;
use std::f32::consts::TAU;

/// A great round tank with stairs round it.
pub(crate) fn round_tank_with_stairs(it: &mut Solid, color: Color) {
    upright(
        it,
        at(0.0, 0.0, 0.0),
        &[
            (0.0, 3.2),
            (3.6, 3.2),
            (3.65, 3.26),
            (3.72, 3.26),
            (3.95, 1.8),
            (4.1, 0.1),
        ],
        32,
        color,
    );
    for y in [1.2_f32, 2.4] {
        rings(
            it,
            Vec3::Y,
            (3.21, 0.03),
            shade(color, 0.8),
            &[[0.0, y, 0.0]],
        );
    }
    for step in 0..20_u8 {
        let a = f32::from(step) * 0.075 - 0.3;
        let (sin, cos) = a.sin_cos();
        let y = f32::from(step) * 0.185 + 0.1;
        plain(it, STEEL, &[[sin * 3.5, y, -cos * 3.5, 0.5, 0.04, 0.5]]);
        if step % 3 == 0 {
            rods(
                it,
                0.02,
                WARNING,
                &[[sin * 3.8, y, -cos * 3.8, sin * 3.8, y + 1.0, -cos * 3.8]],
            );
        }
    }
    for step in 0..6_u8 {
        let (a, b) = (
            f32::from(step) * 0.225 - 0.3,
            f32::from(step + 1) * 0.225 - 0.3,
        );
        rods(
            it,
            0.022,
            WARNING,
            &[[
                a.sin() * 3.8,
                f32::from(step) * 0.555 + 1.1,
                -a.cos() * 3.8,
                b.sin() * 3.8,
                f32::from(step + 1) * 0.555 + 1.1,
                -b.cos() * 3.8,
            ]],
        );
    }
    words(it, at(0.0, 2.3, -3.22), 1.1, "7", BLUE);
    it.pipe(
        &[
            at(-1.2, 0.5, -2.9),
            at(-1.3, 0.5, -3.7),
            at(-1.3, 0.15, -4.1),
        ],
        0.14,
        6,
        IRON,
    );
    rings(it, Vec3::Z, (0.2, 0.025), RED, &[[-1.3, 0.8, -3.6]]);
    settle(it);
}

/// Two tall silos with a ladder and a bridge.
pub(crate) fn two_tall_silos(it: &mut Solid, color: Color) {
    for x in [-1.25_f32, 1.25] {
        upright(
            it,
            at(x, 1.3, 0.0),
            &[(0.0, 0.25), (0.9, 1.1), (6.0, 1.1), (6.5, 0.3), (6.6, 0.2)],
            16,
            color,
        );
        for (sin, cos, _) in turns(4) {
            let (a, b) = ((sin + cos) * 0.75, (cos - sin) * 0.75);
            rods(it, 0.07, IRON, &[[x + a, 0.0, b, x + a, 2.4, b]]);
        }
        for ring in 0..4_u8 {
            cans(
                it,
                shade(color, 0.8),
                &[[x, 2.9 + f32::from(ring) * 1.2, 0.0, 1.12, 0.06]],
            );
        }
    }
    boxes(it, WARNING, &[[0.0, 7.35, 0.0, 2.6, 0.08, 0.7]]);
    rods(
        it,
        0.02,
        WARNING,
        &[
            [-1.3, 8.1, 0.35, 1.3, 8.1, 0.35],
            [-1.3, 8.1, -0.35, 1.3, 8.1, -0.35],
        ],
    );
    cans(
        it,
        WARNING,
        &[
            [1.25, 7.4, 0.35, 0.02, 0.7],
            [-1.25, 7.4, 0.35, 0.02, 0.7],
            [1.25, 7.4, -0.35, 0.02, 0.7],
            [-1.25, 7.4, -0.35, 0.02, 0.7],
        ],
    );
    rods(
        it,
        0.025,
        WARNING,
        &[
            [0.2, 0.0, -1.3, 0.2, 7.4, -1.15],
            [-0.2, 0.0, -1.3, -0.2, 7.4, -1.15],
        ],
    );
    for rung in 0..20_u8 {
        rods(
            it,
            0.014,
            WARNING,
            &[[
                -0.2,
                0.3 + f32::from(rung) * 0.36,
                -1.28,
                0.2,
                0.3 + f32::from(rung) * 0.36,
                -1.28,
            ]],
        );
    }
    settle(it);
}

/// Pipes of many colours on a tall rack.
pub(crate) fn rack_of_pipes(it: &mut Solid, color: Color) {
    for z in [-2.0_f32, 0.0, 2.0] {
        boxes(
            it,
            shade(IRON, 2.0),
            &[
                [0.95, 0.0, z, 0.14, 3.4, 0.14],
                [-0.95, 0.0, z, 0.14, 3.4, 0.14],
            ],
        );
        boxes(
            it,
            shade(IRON, 2.0),
            &[
                [0.0, 2.1, z, 2.0, 0.14, 0.12],
                [0.0, 3.1, z, 2.0, 0.14, 0.12],
            ],
        );
    }
    for (x, y, r, tone) in [
        (-0.7_f32, 2.36_f32, 0.12_f32, color),
        (-0.35, 2.34, 0.1, YELLOW),
        (0.0, 2.36, 0.12, color),
        (0.4, 2.42, 0.18, GREEN),
        (0.75, 2.32, 0.08, RED),
        (-0.5, 3.44, 0.2, color),
        (0.0, 3.36, 0.12, BLUE),
        (0.5, 3.42, 0.18, WHITE),
    ] {
        it.bar(at(x, y, -2.7), at(x, y, 2.7), r, 9, tone);
        it.bar(at(x, y, 0.9), at(x, y, 1.0), r * 1.5, 9, shade(tone, 0.7));
    }
    it.pipe(
        &[
            at(0.0, 2.36, -1.0),
            at(0.0, 1.2, -1.0),
            at(0.0, 0.6, -1.0),
            at(0.0, 0.1, -1.0),
        ],
        0.1,
        6,
        color,
    );
    rings(it, Vec3::X, (0.2, 0.025), RED, &[[0.18, 1.3, -1.0]]);
}

/// A tall round chimney of brick.
pub(crate) fn chimney_of_brick(it: &mut Solid, color: Color) {
    boxes(it, shade(color, 0.9), &[[0.0, 0.0, 0.0, 1.9, 1.1, 1.9]]);
    upright(
        it,
        at(0.0, 1.1, 0.0),
        &[
            (0.0, 0.8),
            (7.0, 0.5),
            (7.1, 0.6),
            (7.4, 0.62),
            (7.5, 0.52),
            (7.5, 0.4),
        ],
        16,
        color,
    );
    for ring in 0..5_u8 {
        let y = 2.0 + f32::from(ring) * 1.25;
        rings(
            it,
            Vec3::Y,
            (0.8 - (y - 1.1) * 0.043, 0.025),
            IRON,
            &[[0.0, y, 0.0]],
        );
    }
    for n in [6.3_f32, 6.7] {
        rings(
            it,
            Vec3::Y,
            (0.8 - (n - 1.1) * 0.043, 0.05),
            WHITE,
            &[[0.0, n, 0.0]],
        );
    }
    boxes(it, DARK, &[[0.0, 0.0, -0.955, 0.6, 0.8, 0.02]]);
    rods(
        it,
        0.02,
        IRON,
        &[
            [0.18, 1.1, -0.85, 0.18, 8.4, -0.6],
            [-0.18, 1.1, -0.85, -0.18, 8.4, -0.6],
        ],
    );
    for rung in 0..16_u8 {
        let y = 1.5 + f32::from(rung) * 0.42;
        rods(
            it,
            0.012,
            IRON,
            &[[
                -0.18,
                y,
                -0.85 + (y - 1.1) * 0.034,
                0.18,
                y,
                -0.85 + (y - 1.1) * 0.034,
            ]],
        );
    }
}

/// A belt that pours gravel on a heap.
pub(crate) fn belt_and_heap(it: &mut Solid, color: Color) {
    upright(
        it,
        at(0.0, 0.0, 2.0),
        &[(0.0, 1.9), (0.5, 1.5), (1.2, 0.7), (1.7, 0.08)],
        14,
        color,
    );
    turned(it, at(0.0, 1.5, -0.6), (Vec3::X, -0.45), |it| {
        boxes(
            it,
            YELLOW,
            &[
                [0.36, -0.1, 0.0, 0.06, 0.2, 5.0],
                [-0.36, -0.1, 0.0, 0.06, 0.2, 5.0],
            ],
        );
        boxes(it, RUBBER, &[[0.0, 0.06, 0.0, 0.6, 0.03, 5.0]]);
        boxes(it, RUBBER, &[[0.0, -0.12, 0.0, 0.6, 0.03, 5.0]]);
        for (_, _, n) in each(1, 9) {
            stone(
                it,
                at(0.0, 0.14, f32::from(n) * 0.54 - 2.2),
                at(0.4, 0.14, 0.5),
                n,
                color,
            );
        }
    });
    rods(
        it,
        0.05,
        IRON,
        &[
            [0.36, 0.05, -0.9, 0.36, 1.55, -0.5],
            [-0.36, 0.05, -0.9, -0.36, 1.55, -0.5],
            [0.36, 0.05, -0.3, 0.36, 1.6, -0.5],
            [-0.36, 0.05, -0.3, -0.36, 1.6, -0.5],
        ],
    );
    wheels(
        it,
        (0.3, 0.18),
        STEEL,
        &[[0.5, 0.3, -0.6], [-0.5, 0.3, -0.6]],
    );
    two_sided(
        it,
        &[
            at(-0.7, 1.0, -3.2),
            at(0.7, 1.0, -3.2),
            at(0.35, 0.5, -2.7),
            at(-0.35, 0.5, -2.7),
        ],
        shade(YELLOW, 0.8),
    );
    two_sided(
        it,
        &[
            at(-0.7, 1.0, -2.2),
            at(0.7, 1.0, -2.2),
            at(0.35, 0.5, -2.5),
            at(-0.35, 0.5, -2.5),
        ],
        shade(YELLOW, 0.8),
    );
    two_sided(
        it,
        &[
            at(-0.7, 1.0, -3.2),
            at(-0.7, 1.0, -2.2),
            at(-0.35, 0.5, -2.5),
            at(-0.35, 0.5, -2.7),
        ],
        shade(YELLOW, 0.8),
    );
    two_sided(
        it,
        &[
            at(0.7, 1.0, -3.2),
            at(0.7, 1.0, -2.2),
            at(0.35, 0.5, -2.5),
            at(0.35, 0.5, -2.7),
        ],
        shade(YELLOW, 0.8),
    );
    rods(
        it,
        0.04,
        IRON,
        &[
            [0.5, 0.8, -2.3, 0.5, 0.0, -2.3],
            [-0.5, 0.8, -2.3, -0.5, 0.0, -2.3],
            [0.5, 0.8, -3.1, 0.5, 0.0, -3.1],
            [-0.5, 0.8, -3.1, -0.5, 0.0, -3.1],
        ],
    );
    settle(it);
}

/// Rusty scrap in a great heap.
pub(crate) fn heap_of_scrap(it: &mut Solid, color: Color) {
    upright(
        it,
        at(0.0, 0.0, 0.0),
        &[(0.0, 2.0), (0.5, 1.6), (1.1, 0.8), (1.5, 0.1)],
        12,
        shade(color, 0.6),
    );
    for number in 0..52_u8 {
        let (a, b) = strewn(number);
        let (sin, cos) = (a * TAU).sin_cos();
        let far = b.sqrt() * 1.85;
        let y = (1.6 - far * 0.82).max(0.1);
        let tone = [
            color,
            STEEL,
            shade(color, 1.5),
            BLUE,
            shade(color, 0.7),
            RED,
            IRON,
        ][usize::from(number % 7)];
        turned(
            it,
            at(sin * far, y, cos * far),
            (at(cos, 0.3, -sin), a * 9.0),
            |it| {
                let long = 0.4 + b * 0.5;
                if number % 3 == 0 {
                    rods(it, 0.05, tone, &[[-long, 0.05, 0.0, long, 0.05, 0.0]]);
                } else {
                    it.block(Vec3::ZERO, at(long, 0.1 + a * 0.2, 0.3 + a * 0.3), tone);
                }
            },
        );
    }
    rings(it, Vec3::X, (0.3, 0.1), RUBBER, &[[1.3, 0.6, -0.6]]);
    rings(
        it,
        at(0.5, 1.0, 0.4),
        (0.33, 0.03),
        STEEL,
        &[[-0.5, 1.5, -0.3]],
    );
    cut_at_ground(it);
    settle(it);
}

/// Old cars pressed flat and stacked.
pub(crate) fn cars_pressed_flat(it: &mut Solid, color: Color) {
    for level in 0..4_u8 {
        let y = f32::from(level) * 0.44;
        let tone = [color, BLUE, shade(WHITE, 0.7), shade(GREEN, 0.7)][usize::from(level)];
        turned(
            it,
            at(
                f32::from(level % 2) * 0.14 - 0.07,
                y,
                f32::from(level * 2 % 3) * 0.12,
            ),
            (Vec3::Y, f32::from(level) * 0.07 - 0.1),
            |it| {
                it.bevelled(at(0.0, 0.17, 0.0), at(1.75, 0.26, 4.1), 0.07, tone);
                it.bevelled(
                    at(0.05, 0.35, 0.3),
                    at(1.45, 0.14, 2.0),
                    0.05,
                    shade(tone, 0.8),
                );
                boxes(it, DARK, &[[0.05, 0.33, -0.72, 1.2, 0.09, 0.1]]);
                boxes(
                    it,
                    STEEL,
                    &[
                        [0.6, 0.14, -2.06, 0.28, 0.1, 0.03],
                        [-0.6, 0.14, -2.06, 0.28, 0.1, 0.03],
                    ],
                );
                boxes(
                    it,
                    shade(STEEL, 0.7),
                    &[[0.0, 0.08, -2.07, 1.6, 0.05, 0.05]],
                );
                for (x, z) in corners(0.8, 1.3) {
                    orbs(it, RUBBER, &[[x, 0.14, z, 0.22, 0.26, 0.6]]);
                }
            },
        );
    }
    settle(it);
}

/// Heavy rolls of sheet steel on beams.
pub(crate) fn rolls_of_steel(it: &mut Solid, color: Color) {
    boxes(
        it,
        shade(WOOD, 0.6),
        &[
            [0.35, 0.0, 0.0, 0.18, 0.14, 3.4],
            [-0.35, 0.0, 0.0, 0.18, 0.14, 3.4],
        ],
    );
    for (y, z) in [
        (0.72_f32, -1.1_f32),
        (0.72, 0.05),
        (0.72, 1.2),
        (1.68, -0.52),
    ] {
        it.turned(
            (at(-0.6, y, z), Vec3::X),
            &[(0.0, 0.3), (0.0, 0.57), (1.2, 0.57), (1.2, 0.3)],
            22,
            color,
        );
        for side in [-1.0_f32, 1.0] {
            it.turned(
                (at(side * 0.601, y, z), at(side, 0.0, 0.0)),
                &[(0.0, 0.3), (0.004, 0.3)],
                16,
                DARK,
            );
        }
        it.turned(
            (at(-0.02, y, z), Vec3::X),
            &[(0.0, 0.575), (0.1, 0.575)],
            22,
            YELLOW,
        );
    }
}

/// Two white tanks in cages on pallets.
pub(crate) fn cubes_of_liquid(it: &mut Solid, color: Color) {
    for (x, _, number) in each(2, 1) {
        let x = x * 1.25;
        boxes(it, shade(WOOD, 0.8), &[[x, 0.0, 0.0, 1.05, 0.14, 1.05]]);
        it.bevelled(
            at(x, 0.66, 0.0),
            at(0.98, 0.98, 0.98),
            0.07,
            if number == 0 {
                color
            } else {
                shade(color, 0.85)
            },
        );
        cans(it, BLUE, &[[x, 1.14, 0.0, 0.12, 0.06]]);
        for line in 0..5_u8 {
            let v = f32::from(line) * 0.24 - 0.48;
            for z in [-0.51_f32, 0.51] {
                rods(
                    it,
                    0.012,
                    STEEL,
                    &[
                        [x + v, 0.14, z, x + v, 1.16, z],
                        [x - 0.51, 0.2 + (v + 0.48), z, x + 0.51, 0.2 + (v + 0.48), z],
                    ],
                );
            }
            for side in [-0.51_f32, 0.51] {
                rods(
                    it,
                    0.012,
                    STEEL,
                    &[
                        [x + side, 0.14, v, x + side, 1.16, v],
                        [
                            x + side,
                            0.2 + (v + 0.48),
                            -0.51,
                            x + side,
                            0.2 + (v + 0.48),
                            0.51,
                        ],
                    ],
                );
            }
        }
        cans(it, RED, &[[x, 0.2, -0.56, 0.05, 0.1]]);
        labels(it, WHITE, &[[x, 0.8, -0.53, 0.3, 0.26]]);
    }
}
