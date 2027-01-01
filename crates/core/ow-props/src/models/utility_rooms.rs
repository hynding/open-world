//! What is in garages and under stairs.

use super::bits::{
    BLUE, CRUST, DARK, GREEN, ORANGE, PANE, RED, YELLOW, each, gay, settle, turned, turns, upright,
};
use super::fits::{boxes, cans, labels, orbs, rods, shelving, wheels};
use super::{IRON, STEEL, WHITE, WOOD, at};
use crate::solid::{Color, Solid, shade};
use ow_math::Vec3;

/// Shelves of boxes with labels.
pub(crate) fn storage_boxes(it: &mut Solid, color: Color) {
    shelving(it, (1.6, 2.0, 0.5), 4, color);
    for (x, y, number) in each(3, 4) {
        let (x, foot) = (x * 0.5, 0.09 + (y + 1.5) * 0.62);
        if y > 1.0 {
            boxes(it, CRUST, &[[x, foot, 0.0, 0.42, 0.25, 0.4]]);
            continue;
        }
        boxes(
            it,
            if number % 4 == 1 {
                CRUST
            } else {
                shade(PANE, 1.1)
            },
            &[[x, foot, 0.0, 0.44, 0.34, 0.42]],
        );
        boxes(
            it,
            shade(gay(number), 0.9),
            &[[x, foot + 0.34, 0.0, 0.47, 0.04, 0.45]],
        );
        labels(it, WHITE, &[[x, foot + 0.2, -0.212, 0.18, 0.1]]);
    }
}

/// A deep sink with a washboard.
pub(crate) fn laundry_sink(it: &mut Solid, color: Color) {
    boxes(
        it,
        color,
        &[
            [0.24, 0.0, 0.22, 0.04, 0.5, 0.04],
            [-0.24, 0.0, 0.22, 0.04, 0.5, 0.04],
            [0.24, 0.0, -0.22, 0.04, 0.5, 0.04],
            [-0.24, 0.0, -0.22, 0.04, 0.5, 0.04],
        ],
    );
    boxes(it, color, &[[0.0, 0.5, 0.0, 0.62, 0.04, 0.56]]);
    boxes(
        it,
        color,
        &[
            [0.0, 0.5, 0.27, 0.64, 0.36, 0.04],
            [0.0, 0.5, -0.27, 0.64, 0.36, 0.04],
        ],
    );
    boxes(
        it,
        color,
        &[
            [0.31, 0.5, 0.0, 0.04, 0.36, 0.56],
            [-0.31, 0.5, 0.0, 0.04, 0.36, 0.56],
        ],
    );
    boxes(it, shade(BLUE, 3.5), &[[0.0, 0.72, 0.0, 0.58, 0.02, 0.5]]);
    it.pipe(
        &[
            at(0.0, 0.86, 0.28),
            at(0.0, 1.1, 0.26),
            at(0.0, 1.12, 0.12),
            at(0.0, 1.03, 0.08),
        ],
        0.016,
        6,
        STEEL,
    );
    turned(it, at(0.14, 0.78, -0.02), (Vec3::X, 0.3), |it| {
        boxes(it, shade(WOOD, 1.3), &[[0.0, -0.1, 0.0, 0.26, 0.42, 0.02]]);
        for (_, y, _) in each(1, 7) {
            it.bar(
                at(-0.1, 0.1 + y * 0.035, -0.014),
                at(0.1, 0.1 + y * 0.035, -0.014),
                0.01,
                6,
                STEEL,
            );
        }
    });
    cans(it, WHITE, &[[-0.22, 0.86, 0.27, 0.035, 0.14]]);
    boxes(
        it,
        shade(GREEN, 1.8),
        &[[-0.1, 0.86, -0.27, 0.1, 0.03, 0.05]],
    );
    orbs(it, RED, &[[-0.15, 0.75, -0.05, 0.2, 0.09, 0.2]]);
}

/// Washing that dries on a rack.
pub(crate) fn clothes_airer(it: &mut Solid, color: Color) {
    rods(
        it,
        0.012,
        color,
        &[
            [-0.5, 0.0, -0.35, -0.5, 1.0, 0.3],
            [0.5, 0.0, -0.35, 0.5, 1.0, 0.3],
            [-0.5, 0.0, 0.35, -0.5, 1.0, -0.3],
            [0.5, 0.0, 0.35, 0.5, 1.0, -0.3],
        ],
    );
    rods(
        it,
        0.012,
        color,
        &[
            [-0.5, 0.05, 0.32, 0.5, 0.05, 0.32],
            [-0.5, 0.05, -0.32, 0.5, 0.05, -0.32],
        ],
    );
    for (_, z, _) in each(1, 7) {
        rods(it, 0.005, color, &[[-0.5, 1.0, z * 0.1, 0.5, 1.0, z * 0.1]]);
    }
    for (x, z, wide, long, tone) in [
        (-0.25_f32, -0.3_f32, 0.38_f32, 0.5_f32, RED),
        (0.22, -0.3, 0.34, 0.36, WHITE),
        (0.0, -0.1, 0.6, 0.6, shade(BLUE, 2.0)),
        (-0.2, 0.1, 0.4, 0.45, YELLOW),
        (0.25, 0.2, 0.36, 0.55, WHITE),
        (0.0, 0.3, 0.5, 0.4, shade(GREEN, 1.6)),
    ] {
        boxes(
            it,
            tone,
            &[
                [x, 1.0 - long, z - 0.012, wide, long, 0.01],
                [x, 1.0 - long * 0.8, z + 0.012, wide, long * 0.8, 0.01],
            ],
        );
        boxes(it, tone, &[[x, 1.0, z, wide, 0.012, 0.034]]);
    }
    settle(it);
}

/// A bicycle hung by its front wheel.
pub(crate) fn bicycle_hook(it: &mut Solid, color: Color) {
    boxes(it, WOOD, &[[0.0, 0.0, 0.16, 0.5, 2.25, 0.03]]);
    rods(
        it,
        0.012,
        IRON,
        &[
            [0.0, 2.1, 0.15, 0.0, 2.1, -0.05],
            [0.0, 2.1, -0.05, 0.0, 2.16, -0.05],
        ],
    );
    for (y, z) in [(1.76_f32, -0.22_f32), (0.7, -0.22)] {
        it.hoop(
            &crate::solid::round(at(0.0, y, z), Vec3::X, (0.33, 0.33), 20),
            0.02,
            6,
            DARK,
        );
        for (sin, cos, _) in turns(8) {
            rods(
                it,
                0.003,
                STEEL,
                &[[0.0, y, z, 0.0, y + cos * 0.33, z + sin * 0.33]],
            );
        }
    }
    rods(
        it,
        0.018,
        color,
        &[
            [0.0, 0.7, -0.22, 0.0, 1.1, -0.2],
            [0.0, 1.1, -0.2, 0.0, 1.6, -0.5],
            [0.0, 0.95, -0.5, 0.0, 1.6, -0.52],
            [0.0, 1.1, -0.2, 0.0, 0.9, -0.62],
            [0.0, 0.7, -0.22, 0.0, 0.95, -0.5],
            [0.0, 1.76, -0.22, 0.0, 1.6, -0.6],
        ],
    );
    boxes(it, DARK, &[[0.0, 0.78, -0.68, 0.12, 0.24, 0.05]]);
    rods(it, 0.014, DARK, &[[-0.25, 1.62, -0.62, 0.25, 1.62, -0.62]]);
    it.turned(
        (at(-0.02, 1.1, -0.2), -Vec3::X),
        &[(0.0, 0.09), (0.01, 0.09)],
        14,
        STEEL,
    );
}

/// Balls, bats and a board in a rack.
pub(crate) fn sports_rack(it: &mut Solid, color: Color) {
    boxes(
        it,
        color,
        &[
            [0.55, 0.0, 0.2, 0.04, 1.5, 0.04],
            [-0.55, 0.0, 0.2, 0.04, 1.5, 0.04],
            [0.55, 0.0, -0.2, 0.04, 1.5, 0.04],
            [-0.55, 0.0, -0.2, 0.04, 1.5, 0.04],
        ],
    );
    for y in [0.1_f32, 0.55, 1.0, 1.46] {
        rods(
            it,
            0.01,
            color,
            &[
                [-0.55, y, 0.2, 0.55, y, 0.2],
                [-0.55, y, -0.2, 0.55, y, -0.2],
            ],
        );
        rods(
            it,
            0.01,
            color,
            &[
                [0.55, y, -0.2, 0.55, y, 0.2],
                [-0.55, y, -0.2, -0.55, y, 0.2],
            ],
        );
        if y < 1.1 {
            for (x, _, _) in each(7, 1) {
                rods(it, 0.006, color, &[[x * 0.17, y, -0.2, x * 0.17, y, 0.2]]);
            }
        }
    }
    for (x, y, size, tone) in [
        (-0.4_f32, 0.1_f32, 0.24_f32, ORANGE),
        (-0.13, 0.1, 0.22, WHITE),
        (0.13, 0.1, 0.21, YELLOW),
        (0.4, 0.1, 0.24, CRUST),
        (-0.38, 0.55, 0.22, WHITE),
        (-0.1, 0.55, 0.21, shade(BLUE, 1.6)),
        (0.15, 0.55, 0.14, shade(GREEN, 2.0)),
        (0.3, 0.55, 0.14, RED),
    ] {
        orbs(
            it,
            tone,
            &[[x, y + size * 0.5 + 0.01, 0.0, size, size, size]],
        );
    }
    boxes(
        it,
        DARK,
        &[
            [0.12, 1.01, 0.0, 0.18, 0.12, 0.3],
            [-0.12, 1.01, 0.0, 0.18, 0.12, 0.3],
        ],
    );
    orbs(it, shade(RED, 1.2), &[[-0.38, 1.13, 0.0, 0.26, 0.22, 0.32]]);
    rods(
        it,
        0.025,
        shade(WOOD, 1.3),
        &[
            [0.45, 1.02, 0.12, 0.47, 1.9, 0.1],
            [0.38, 1.02, 0.12, 0.36, 1.85, 0.1],
        ],
    );
    boxes(it, shade(BLUE, 1.6), &[[0.0, 1.49, 0.0, 0.8, 0.03, 0.22]]);
    wheels(
        it,
        (0.03, 0.03),
        WHITE,
        &[
            [0.25, 1.48, 0.08],
            [-0.25, 1.48, 0.08],
            [0.25, 1.48, -0.08],
            [-0.25, 1.48, -0.08],
        ],
    );
}

/// Tools hung in a row on a wall.
pub(crate) fn wall_of_garden_tools(it: &mut Solid, color: Color) {
    boxes(it, color, &[[0.0, 0.0, 0.12, 1.6, 2.0, 0.03]]);
    boxes(it, shade(color, 0.7), &[[0.0, 1.65, 0.09, 1.6, 0.1, 0.03]]);
    for (x, _, number) in each(7, 1) {
        let x = x * 0.21;
        rods(
            it,
            0.014,
            shade(WOOD, 1.4),
            &[[x, 0.55, 0.04, x, 1.85, 0.04]],
        );
        rods(
            it,
            0.006,
            STEEL,
            &[
                [x - 0.03, 1.7, 0.09, x - 0.03, 1.7, 0.0],
                [x + 0.03, 1.7, 0.09, x + 0.03, 1.7, 0.0],
            ],
        );
        match number {
            0 => {
                boxes(it, STEEL, &[[x, 0.3, 0.04, 0.2, 0.28, 0.02]]);
            }
            1 => {
                for (a, _, _) in each(5, 1) {
                    rods(
                        it,
                        0.006,
                        STEEL,
                        &[[x + a * 0.03, 0.55, 0.04, x + a * 0.05, 0.25, 0.0]],
                    );
                }
            }
            2 => {
                boxes(it, STEEL, &[[x, 0.5, 0.04, 0.03, 0.05, 0.03]]);
                boxes(it, STEEL, &[[x, 0.4, -0.02, 0.18, 0.12, 0.01]]);
            }
            3 => {
                boxes(it, RED, &[[x, 0.5, 0.04, 0.34, 0.05, 0.05]]);
                for (a, _, _) in each(8, 1) {
                    rods(
                        it,
                        0.005,
                        STEEL,
                        &[[x + a * 0.045, 0.5, 0.04, x + a * 0.045, 0.42, 0.0]],
                    );
                }
            }
            4 => {
                boxes(it, shade(CRUST, 1.5), &[[x, 0.2, 0.04, 0.3, 0.35, 0.06]]);
            }
            5 => {
                for (a, _, _) in each(4, 1) {
                    rods(
                        it,
                        0.007,
                        STEEL,
                        &[[x + a * 0.05, 0.55, 0.04, x + a * 0.05, 0.22, 0.02]],
                    );
                }
                boxes(it, STEEL, &[[x, 0.54, 0.04, 0.18, 0.025, 0.025]]);
            }
            _ => {
                boxes(it, STEEL, &[[x - 0.05, 0.5, 0.04, 0.2, 0.1, 0.03]]);
            }
        }
    }
}

/// A tank and a pump for clean water.
pub(crate) fn water_softener(it: &mut Solid, color: Color) {
    upright(
        it,
        at(-0.2, 0.0, 0.0),
        &[(0.0, 0.16), (1.1, 0.16), (1.25, 0.12)],
        16,
        color,
    );
    boxes(it, DARK, &[[-0.2, 1.25, 0.0, 0.2, 0.16, 0.18]]);
    labels(it, shade(GREEN, 2.0), &[[-0.2, 1.34, -0.093, 0.1, 0.06]]);
    boxes(it, shade(color, 1.3), &[[0.22, 0.0, 0.0, 0.4, 0.8, 0.42]]);
    boxes(it, DARK, &[[0.22, 0.8, 0.0, 0.36, 0.03, 0.38]]);
    labels(it, WHITE, &[[0.22, 0.5, -0.213, 0.2, 0.16]]);
    it.pipe(
        &[
            at(-0.12, 1.3, 0.08),
            at(-0.1, 1.3, 0.2),
            at(0.1, 1.3, 0.24),
            at(0.42, 1.3, 0.24),
        ],
        0.018,
        6,
        STEEL,
    );
    it.pipe(
        &[
            at(-0.28, 1.3, -0.05),
            at(-0.05, 1.32, -0.1),
            at(0.1, 0.95, -0.05),
            at(0.2, 0.82, 0.0),
        ],
        0.012,
        6,
        WHITE,
    );
    boxes(it, WHITE, &[[0.55, 0.0, 0.1, 0.28, 0.1, 0.36]]);
    boxes(it, shade(WHITE, 0.9), &[[0.55, 0.1, 0.1, 0.27, 0.1, 0.35]]);
}

/// A bench with shoes under it.
pub(crate) fn shoe_bench(it: &mut Solid, color: Color) {
    boxes(
        it,
        color,
        &[
            [0.48, 0.0, 0.0, 0.04, 0.44, 0.36],
            [-0.48, 0.0, 0.0, 0.04, 0.44, 0.36],
        ],
    );
    boxes(
        it,
        color,
        &[
            [0.0, 0.15, 0.0, 0.94, 0.025, 0.34],
            [0.0, 0.42, 0.0, 1.0, 0.03, 0.36],
        ],
    );
    it.bevelled(
        at(0.0, 0.485, 0.0),
        at(0.98, 0.07, 0.34),
        0.03,
        [0.3, 0.35, 0.4, 1.0],
    );
    for (x, level, number) in each(4, 2) {
        let (x, y) = (x * 0.23, if level < 0.0 { 0.0 } else { 0.175 });
        for side in [-0.045_f32, 0.045] {
            orbs(
                it,
                shade(gay(number), 0.7),
                &[[x + side, y + 0.035, -0.05, 0.075, 0.07, 0.2]],
            );
            orbs(
                it,
                shade(gay(number), 0.6),
                &[[x + side, y + 0.065, 0.06, 0.075, 0.12, 0.1]],
            );
            boxes(it, WHITE, &[[x + side, y, 0.0, 0.07, 0.016, 0.24]]);
        }
    }
}
