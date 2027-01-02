//! What stands in halls of many kinds.

use super::bits::{
    BLUE, BRASS, CLAY, CREAM, DARK, GREEN, ORANGE, PANE, RED, SAND, YELLOW, at_each, blades,
    corners, each, gay, turned, turns, two_sided, upright,
};
use super::fits::{boxes, cans, orbs, rings, rods};
use super::parts::{PINK, VIOLET, WARNING, strewn};
use super::{IRON, STEEL, WHITE, WOOD, at};
use crate::solid::{Color, Solid, shade};
use ow_math::Vec3;

/// A wall of water with fish.
pub(crate) fn aquarium_wall(it: &mut Solid, color: Color) {
    boxes(
        it,
        DARK,
        &[
            [0.0, 0.0, 0.2, 3.2, 0.5, 0.9],
            [0.0, 2.3, 0.2, 3.2, 0.3, 0.9],
        ],
    );
    boxes(
        it,
        DARK,
        &[
            [1.5, 0.5, 0.2, 0.2, 1.8, 0.9],
            [-1.5, 0.5, 0.2, 0.2, 1.8, 0.9],
        ],
    );
    boxes(it, color, &[[0.0, 0.5, 0.5, 2.8, 1.8, 0.2]]);
    boxes(it, SAND, &[[0.0, 0.5, 0.1, 2.8, 0.12, 0.6]]);
    for number in 0..14_u8 {
        let (a, b) = strewn(number);
        let (x, y, z) = (
            a * 2.4 - 1.2,
            0.85 + b * 1.25,
            f32::from(number % 3) * 0.15 - 0.1,
        );
        let size = 0.12 + f32::from(number % 4) * 0.04;
        orbs(
            it,
            shade(gay(number), 1.3),
            &[[x, y, z, size * 1.5, size * 0.8, size * 0.35]],
        );
        two_sided(
            it,
            &[
                at(x + size * 0.6, y, z),
                at(x + size * 1.1, y + size * 0.4, z),
                at(x + size * 1.1, y - size * 0.4, z),
            ],
            gay(number + 1),
        );
    }
    for (x, _, number) in each(5, 1) {
        let x = x * 0.5;
        if number % 2 == 0 {
            blades(it, at(x, 0.6, 0.2), 6, (0.1, 0.9), 0.06, GREEN);
        } else {
            it.ball(at(x, 0.72, 0.15), at(0.35, 0.3, 0.3), 8, &|_| {
                [PINK, ORANGE, VIOLET][usize::from(number % 3)]
            });
        }
    }
}

/// A chair for tattoos with a tray of inks.
pub(crate) fn tattoo_chair(it: &mut Solid, color: Color) {
    boxes(it, IRON, &[[0.0, 0.0, 0.0, 0.6, 0.06, 0.9]]);
    cans(it, STEEL, &[[0.0, 0.06, 0.0, 0.09, 0.4]]);
    it.bevelled(at(0.0, 0.54, 0.0), at(0.6, 0.14, 0.6), 0.05, color);
    turned(it, at(0.0, 0.56, 0.3), (Vec3::X, 0.5), |it| {
        it.bevelled(at(0.0, 0.42, 0.05), at(0.58, 0.85, 0.13), 0.05, color)
    });
    turned(it, at(0.0, 0.52, -0.3), (Vec3::X, 0.35), |it| {
        it.bevelled(at(0.0, -0.02, -0.38), at(0.5, 0.11, 0.75), 0.04, color)
    });
    for side in [-0.42_f32, 0.42] {
        boxes(it, color, &[[side, 0.78, 0.0, 0.12, 0.07, 0.5]]);
        rods(it, 0.02, STEEL, &[[side, 0.78, 0.1, side * 0.6, 0.5, 0.1]]);
    }
    cans(it, STEEL, &[[0.95, 0.0, -0.1, 0.2, 0.03]]);
    cans(it, STEEL, &[[0.95, 0.03, -0.1, 0.02, 0.85]]);
    boxes(it, STEEL, &[[0.95, 0.88, -0.1, 0.45, 0.03, 0.32]]);
    for (x, z, number) in each(5, 2) {
        cans(
            it,
            gay(number),
            &[[0.95 + x * 0.07, 0.91, -0.05 + z * 0.07, 0.02, 0.07]],
        );
    }
    boxes(it, DARK, &[[0.95, 0.91, -0.21, 0.2, 0.03, 0.03]]);
}

/// A frame with a loaded bar.
pub(crate) fn squat_rack(it: &mut Solid, color: Color) {
    boxes(
        it,
        color,
        &[
            [0.58, 0.0, 0.6, 0.08, 2.3, 0.08],
            [-0.58, 0.0, 0.6, 0.08, 2.3, 0.08],
            [0.58, 0.0, -0.6, 0.08, 2.3, 0.08],
            [-0.58, 0.0, -0.6, 0.08, 2.3, 0.08],
        ],
    );
    boxes(
        it,
        color,
        &[
            [0.58, 2.22, 0.0, 0.08, 0.08, 1.2],
            [-0.58, 2.22, 0.0, 0.08, 0.08, 1.2],
        ],
    );
    boxes(
        it,
        color,
        &[
            [0.0, 2.22, 0.6, 1.2, 0.08, 0.08],
            [0.0, 2.22, -0.6, 1.2, 0.08, 0.08],
        ],
    );
    boxes(
        it,
        color,
        &[
            [0.58, 0.0, 0.0, 0.08, 0.08, 1.4],
            [-0.58, 0.0, 0.0, 0.08, 0.08, 1.4],
        ],
    );
    boxes(
        it,
        WARNING,
        &[
            [0.58, 0.8, 0.0, 0.05, 0.05, 1.16],
            [-0.58, 0.8, 0.0, 0.05, 0.05, 1.16],
        ],
    );
    rods(it, 0.016, STEEL, &[[-1.1, 1.45, -0.68, 1.1, 1.45, -0.68]]);
    for side in [-1.0_f32, 1.0] {
        for (place, size, tone) in [
            (0.78_f32, 0.24_f32, RED),
            (0.84, 0.24, BLUE),
            (0.9, 0.17, DARK),
        ] {
            it.turned(
                (at(side * place, 1.45, -0.68), Vec3::X * side),
                &[(0.0, size), (0.05, size)],
                18,
                tone,
            );
        }
        boxes(it, STEEL, &[[side * 0.58, 1.38, -0.67, 0.06, 0.05, 0.12]]);
    }
}

/// An old fire pump drawn by men.
pub(crate) fn hand_drawn_fire_pump(it: &mut Solid, color: Color) {
    boxes(it, color, &[[0.0, 0.6, 0.0, 0.9, 0.5, 1.6]]);
    boxes(it, BRASS, &[[0.0, 1.1, 0.0, 0.94, 0.03, 1.64]]);
    for (x, z, size) in [
        (-0.6_f32, -0.75_f32, 0.42_f32),
        (0.6, -0.75, 0.42),
        (-0.6, 0.75, 0.5),
        (0.6, 0.75, 0.5),
    ] {
        rings(it, Vec3::X, (size - 0.03, 0.035), color, &[[x, size, z]]);
        for (sin, cos, _) in turns(8) {
            rods(
                it,
                0.016,
                YELLOW,
                &[[
                    x,
                    size,
                    z,
                    x,
                    size + sin * (size - 0.03),
                    z + cos * (size - 0.03),
                ]],
            );
        }
        orbs(it, BRASS, &[[x, size, z, 0.12, 0.12, 0.12]]);
    }
    rods(
        it,
        0.03,
        IRON,
        &[
            [-0.6, 0.42, -0.75, 0.6, 0.42, -0.75],
            [-0.6, 0.5, 0.75, 0.6, 0.5, 0.75],
        ],
    );
    cans(it, BRASS, &[[0.0, 1.13, -0.2, 0.16, 0.5]]);
    orbs(it, BRASS, &[[0.0, 1.7, -0.2, 0.32, 0.3, 0.32]]);
    rods(
        it,
        0.03,
        IRON,
        &[
            [0.0, 1.3, 0.3, 0.0, 1.75, 0.3],
            [0.0, 1.75, -1.0, 0.0, 1.75, 1.4],
        ],
    );
    rods(
        it,
        0.03,
        WOOD,
        &[
            [-0.8, 1.75, 1.3, 0.8, 1.75, 1.3],
            [-0.8, 1.75, -1.3, 0.8, 1.75, -1.3],
        ],
    );
    it.pipe(
        &[
            at(0.2, 1.4, -0.3),
            at(0.6, 1.3, -0.5),
            at(0.65, 0.9, -0.3),
            at(0.6, 1.1, 0.2),
            at(0.5, 1.2, 0.4),
        ],
        0.04,
        6,
        CREAM,
    );
    rods(it, 0.025, WOOD, &[[0.0, 0.45, -0.8, 0.0, 0.2, -2.1]]);
}

/// A ball of lamps that shows the stars.
pub(crate) fn planetarium_projector(it: &mut Solid, color: Color) {
    upright(
        it,
        at(0.0, 0.0, 0.0),
        &[(0.0, 0.6), (0.15, 0.55), (0.2, 0.2), (0.7, 0.15)],
        16,
        color,
    );
    boxes(
        it,
        IRON,
        &[
            [0.5, 0.7, 0.0, 0.08, 0.9, 0.3],
            [-0.5, 0.7, 0.0, 0.08, 0.9, 0.3],
        ],
    );
    boxes(it, IRON, &[[0.0, 0.7, 0.0, 1.08, 0.08, 0.3]]);
    for y in [-0.42_f32, 0.42] {
        let middle = at(0.0, 1.5 + y, y * 0.5);
        it.ball(middle, at(0.62, 0.62, 0.62), 16, &|_| [0.1, 0.1, 0.12, 1.0]);
        for (way, piece) in at_each(22) {
            it.ball(
                middle + way * 0.31,
                Vec3::splat(0.035 + f32::from(piece % 3) * 0.012),
                5,
                &|_| PANE,
            );
        }
    }
    it.turned(
        (at(0.0, 1.25, -0.13), at(0.0, 0.9, 0.45)),
        &[(0.0, 0.2), (0.55, 0.2)],
        12,
        STEEL,
    );
}

/// Old typewriters in a row on a desk.
pub(crate) fn row_of_typewriters(it: &mut Solid, color: Color) {
    boxes(it, shade(WOOD, 0.6), &[[0.0, 0.7, 0.0, 2.2, 0.05, 0.7]]);
    boxes(
        it,
        shade(WOOD, 0.5),
        &[
            [1.0, 0.0, 0.28, 0.07, 0.7, 0.07],
            [-1.0, 0.0, 0.28, 0.07, 0.7, 0.07],
            [1.0, 0.0, -0.28, 0.07, 0.7, 0.07],
            [-1.0, 0.0, -0.28, 0.07, 0.7, 0.07],
        ],
    );
    for (x, _, number) in each(4, 1) {
        let x = x * 0.54;
        let tone = if number == 0 {
            color
        } else {
            shade([DARK, CLAY, BLUE, GREEN][usize::from(number)], 0.9)
        };
        boxes(
            it,
            tone,
            &[
                [x, 0.75, 0.05, 0.36, 0.09, 0.34],
                [x, 0.84, 0.12, 0.34, 0.07, 0.18],
            ],
        );
        it.turned(
            (at(x - 0.21, 0.95, 0.14), Vec3::X),
            &[(0.0, 0.03), (0.42, 0.03)],
            8,
            DARK,
        );
        boxes(it, WHITE, &[[x, 0.96, 0.16, 0.22, 0.2, 0.005]]);
        for (a, b, _) in each(7, 3) {
            boxes(
                it,
                CREAM,
                &[[x + a * 0.04, 0.84, -0.06 + b * 0.035, 0.024, 0.012, 0.022]],
            );
        }
    }
}

/// A wooden loom with half a carpet.
pub(crate) fn weaving_loom(it: &mut Solid, color: Color) {
    boxes(
        it,
        color,
        &[
            [0.8, 0.0, 0.5, 0.09, 1.6, 0.09],
            [-0.8, 0.0, 0.5, 0.09, 1.6, 0.09],
            [0.8, 0.0, -0.5, 0.09, 1.6, 0.09],
            [-0.8, 0.0, -0.5, 0.09, 1.6, 0.09],
        ],
    );
    boxes(
        it,
        color,
        &[
            [0.0, 1.5, 0.5, 1.7, 0.09, 0.09],
            [0.0, 1.5, -0.5, 1.7, 0.09, 0.09],
        ],
    );
    boxes(
        it,
        color,
        &[
            [0.0, 0.55, 0.5, 1.7, 0.09, 0.09],
            [0.0, 0.55, -0.5, 1.7, 0.09, 0.09],
        ],
    );
    for (x, _, _) in each(24, 1) {
        two_sided(
            it,
            &[
                at(x * 0.055 - 0.004, 0.66, 0.5),
                at(x * 0.055 + 0.004, 0.66, 0.5),
                at(x * 0.055 + 0.004, 0.7, -0.5),
                at(x * 0.055 - 0.004, 0.7, -0.5),
            ],
            CREAM,
        );
    }
    for (_, z, number) in each(1, 10) {
        boxes(
            it,
            shade(gay(number / 2 + number % 2), 1.1),
            &[[0.0, 0.69, -0.28 + z * 0.045, 1.3, 0.012, 0.044]],
        );
    }
    boxes(it, shade(color, 1.2), &[[0.0, 0.62, 0.05, 1.5, 0.2, 0.04]]);
    boxes(it, color, &[[0.0, 0.4, -0.95, 1.3, 0.05, 0.3]]);
    boxes(
        it,
        color,
        &[
            [0.55, 0.0, -0.95, 0.06, 0.4, 0.28],
            [-0.55, 0.0, -0.95, 0.06, 0.4, 0.28],
        ],
    );
    it.turned(
        (at(0.3, 0.73, -0.02), at(1.0, 0.0, 0.2)),
        &[(0.0, 0.005), (0.06, 0.03), (0.24, 0.03), (0.3, 0.005)],
        8,
        RED,
    );
}

/// A wheel for clay with a half made pot.
pub(crate) fn potters_wheel(it: &mut Solid, color: Color) {
    boxes(it, color, &[[0.0, 0.2, 0.0, 0.8, 0.35, 0.7]]);
    boxes(
        it,
        IRON,
        &[
            [0.34, 0.0, 0.28, 0.05, 0.2, 0.05],
            [-0.34, 0.0, 0.28, 0.05, 0.2, 0.05],
            [0.34, 0.0, -0.28, 0.05, 0.2, 0.05],
            [-0.34, 0.0, -0.28, 0.05, 0.2, 0.05],
        ],
    );
    boxes(
        it,
        color,
        &[
            [0.0, 0.55, 0.34, 0.8, 0.12, 0.03],
            [0.0, 0.55, -0.34, 0.8, 0.12, 0.03],
        ],
    );
    boxes(
        it,
        color,
        &[
            [0.39, 0.55, 0.0, 0.03, 0.12, 0.7],
            [-0.39, 0.55, 0.0, 0.03, 0.12, 0.7],
        ],
    );
    cans(it, STEEL, &[[0.0, 0.58, 0.0, 0.2, 0.03]]);
    upright(
        it,
        at(0.0, 0.61, 0.0),
        &[
            (0.0, 0.09),
            (0.06, 0.13),
            (0.14, 0.14),
            (0.2, 0.11),
            (0.24, 0.12),
            (0.24, 0.1),
            (0.1, 0.1),
        ],
        18,
        CLAY,
    );
    boxes(it, WOOD, &[[0.0, 0.4, 0.75, 0.4, 0.05, 0.3]]);
    for (a, b) in corners(0.15, 0.1) {
        rods(
            it,
            0.018,
            WOOD,
            &[[a, 0.42, 0.75 + b, a * 1.2, 0.0, 0.75 + b * 1.3]],
        );
    }
    orbs(it, CLAY, &[[0.28, 0.62, 0.2, 0.14, 0.1, 0.12]]);
}

/// Tall lockers with a bench before them.
pub(crate) fn row_of_lockers_and_bench(it: &mut Solid, color: Color) {
    boxes(it, color, &[[0.0, 0.1, 0.3, 2.4, 1.9, 0.45]]);
    boxes(it, DARK, &[[0.0, 0.0, 0.32, 2.36, 0.1, 0.4]]);
    for (x, _, number) in each(8, 1) {
        boxes(
            it,
            shade(color, 1.08 + f32::from(number % 2) * 0.06),
            &[[x * 0.3, 0.13, 0.07, 0.285, 1.84, 0.02]],
        );
        for a in 0..3_u8 {
            boxes(
                it,
                DARK,
                &[[
                    x * 0.3,
                    1.72 + f32::from(a) * 0.05,
                    0.056,
                    0.16,
                    0.015,
                    0.01,
                ]],
            );
        }
        boxes(it, STEEL, &[[x * 0.3 + 0.09, 1.0, 0.05, 0.025, 0.1, 0.02]]);
    }
    boxes(it, WOOD, &[[0.0, 0.42, -0.7, 2.0, 0.05, 0.3]]);
    boxes(
        it,
        IRON,
        &[
            [0.8, 0.0, -0.7, 0.06, 0.42, 0.25],
            [-0.8, 0.0, -0.7, 0.06, 0.42, 0.25],
        ],
    );
    two_sided(
        it,
        &[
            at(-0.8, 0.475, -0.85),
            at(-0.4, 0.475, -0.85),
            at(-0.4, 0.475, -0.55),
            at(-0.8, 0.475, -0.55),
        ],
        WHITE,
    );
    boxes(it, RED, &[[0.5, 0.47, -0.7, 0.4, 0.22, 0.22]]);
}
