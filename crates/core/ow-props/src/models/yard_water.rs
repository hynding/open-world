//! Water that runs, falls and stands in yards.

use super::bits::{
    BASIN, BLUE, COCOA, CONCRETE, CREAM, DARK, GREEN, LEAF, ORANGE, RED, SPRAY, YELLOW, blades,
    each, fan, jet, leaf, petal_flat, settle, stone, turned, turns, two_sided, upright,
};
use super::fits::{beads, boxes, cans, orbs, plain, rings, rods, wheels};
use super::parts::{PINK, words};
use super::{IRON, STEEL, WHITE, at};
use crate::solid::{Color, Solid, shade};
use ow_math::Vec3;

/// A wall of slate that water runs down.
pub(crate) fn wall_of_running_water(it: &mut Solid, color: Color) {
    boxes(it, shade(CONCRETE, 0.7), &[[0.0, 0.0, 0.0, 1.5, 0.3, 0.7]]);
    boxes(it, BASIN, &[[0.0, 0.3, 0.0, 1.36, 0.01, 0.56]]);
    boxes(it, color, &[[0.0, 0.3, 0.12, 1.2, 1.7, 0.14]]);
    boxes(it, shade(color, 1.4), &[[0.0, 2.0, 0.1, 1.3, 0.09, 0.28]]);
    for level in 0..9_u8 {
        boxes(
            it,
            shade(color, 1.1 + f32::from(level % 3) * 0.25),
            &[[
                0.0,
                0.36 + f32::from(level) * 0.18,
                0.05 - f32::from(level % 2) * 0.012,
                1.18,
                0.165,
                0.03,
            ]],
        );
    }
    for (x, _, number) in each(8, 1) {
        two_sided(
            it,
            &[
                at(x * 0.14 - 0.03, 1.99, 0.005),
                at(x * 0.14 + 0.03, 1.99, 0.005),
                at(x * 0.14 + 0.02, 0.31, -0.03),
                at(x * 0.14 - 0.02, 0.31, -0.03),
            ],
            SPRAY,
        );
        beads(
            it,
            SPRAY,
            &[[
                x * 0.14,
                0.32,
                -0.05,
                0.1 + f32::from(number % 3) * 0.03,
                0.03,
                0.08,
            ]],
        );
    }
    for (x, z, number) in each(6, 1) {
        stone(
            it,
            at(x * 0.2, 0.33, z - 0.25),
            at(0.15, 0.09, 0.12),
            number,
            shade(CONCRETE, 1.3),
        );
    }
}

/// Water that wells out of stacked slate.
pub(crate) fn fountain_of_stacked_slate(it: &mut Solid, color: Color) {
    for level in 0..11_u8 {
        let t = f32::from(level);
        turned(it, at(0.0, 0.2 + t * 0.09, 0.0), (Vec3::Y, t * 1.9), |it| {
            boxes(
                it,
                shade(color, 0.8 + f32::from(level % 4) * 0.2),
                &[[0.0, 0.0, 0.0, 0.62 - t * 0.025, 0.08, 0.5 - t * 0.018]],
            );
        });
    }
    for (sin, cos, _) in turns(6) {
        jet(
            it,
            at(0.0, 1.2, 0.0),
            at(sin * 0.36, 0.2, cos * 0.36),
            0.05,
            0.016,
        );
    }
    orbs(it, SPRAY, &[[0.0, 1.22, 0.0, 0.16, 0.1, 0.16]]);
    for (sin, cos, number) in turns(13) {
        stone(
            it,
            at(sin * 0.62, 0.08, cos * 0.62),
            at(0.3, 0.22, 0.26),
            number,
            shade(CONCRETE, 0.8 + f32::from(number % 3) * 0.25),
        );
    }
    cans(it, BASIN, &[[0.0, 0.0, 0.0, 0.55, 0.14]]);
    settle(it);
}

/// A round tub of cold water with steps.
pub(crate) fn small_cold_pool(it: &mut Solid, color: Color) {
    cans(it, BASIN, &[[0.0, 0.0, 0.0, 0.78, 0.96]]);
    for (sin, cos, number) in turns(22) {
        turned(
            it,
            at(sin * 0.84, 0.0, cos * 0.84),
            (Vec3::Y, sin.atan2(cos)),
            |it| {
                plain(
                    it,
                    shade(color, 0.9 + f32::from(number * 5 % 3) * 0.12),
                    &[[0.0, 0.0, 0.0, 0.235, 1.08, 0.06]],
                );
            },
        );
    }
    for y in [0.2_f32, 0.82] {
        rings(it, Vec3::Y, (0.885, 0.014), STEEL, &[[0.0, y, 0.0]]);
    }
    boxes(
        it,
        color,
        &[
            [0.0, 0.0, -1.15, 0.7, 0.28, 0.35],
            [0.0, 0.28, -1.05, 0.7, 0.26, 0.2],
        ],
    );
    boxes(
        it,
        shade(color, 0.9),
        &[
            [0.0, 0.28, -1.15, 0.74, 0.04, 0.4],
            [0.0, 0.54, -1.05, 0.74, 0.04, 0.26],
        ],
    );
    rods(
        it,
        0.02,
        STEEL,
        &[
            [0.3, 0.3, -1.25, 0.3, 1.45, -1.05],
            [-0.3, 0.3, -1.25, -0.3, 1.45, -1.05],
            [0.3, 1.45, -1.05, 0.3, 1.35, -0.75],
            [-0.3, 1.45, -1.05, -0.3, 1.35, -0.75],
        ],
    );
    boxes(it, WHITE, &[[0.55, 1.08, -0.55, 0.3, 0.06, 0.2]]);
    settle(it);
}

/// A slide of air and water for a yard.
pub(crate) fn water_slide_of_air(it: &mut Solid, color: Color) {
    it.bevelled(at(0.0, 0.14, -1.0), at(2.3, 0.26, 1.8), 0.1, color);
    boxes(it, BASIN, &[[0.0, 0.24, -1.0, 1.8, 0.05, 1.3]]);
    for side in [-1.0_f32, 1.0] {
        it.pipe(
            &[
                at(side * 0.95, 0.3, -0.6),
                at(side * 0.95, 0.9, 0.2),
                at(side * 0.95, 1.95, 1.0),
                at(side * 0.95, 2.1, 1.5),
            ],
            0.2,
            8,
            YELLOW,
        );
        cans(it, RED, &[[side * 0.95, 0.0, 1.5, 0.22, 2.5]]);
        orbs(it, YELLOW, &[[side * 0.95, 2.6, 1.5, 0.46, 0.4, 0.46]]);
    }
    two_sided(
        it,
        &[
            at(-0.95, 0.3, -0.6),
            at(0.95, 0.3, -0.6),
            at(0.95, 0.9, 0.2),
            at(-0.95, 0.9, 0.2),
        ],
        color,
    );
    two_sided(
        it,
        &[
            at(-0.95, 0.9, 0.2),
            at(0.95, 0.9, 0.2),
            at(0.95, 1.95, 1.0),
            at(-0.95, 1.95, 1.0),
        ],
        shade(color, 1.2),
    );
    two_sided(
        it,
        &[
            at(-0.95, 1.95, 1.0),
            at(0.95, 1.95, 1.0),
            at(0.95, 2.0, 1.5),
            at(-0.95, 2.0, 1.5),
        ],
        color,
    );
    it.pipe(
        &[
            at(-0.95, 2.5, 1.5),
            at(-0.5, 3.0, 1.5),
            at(0.5, 3.0, 1.5),
            at(0.95, 2.5, 1.5),
        ],
        0.14,
        8,
        RED,
    );
    boxes(it, shade(color, 0.8), &[[0.0, 0.0, 1.5, 1.9, 2.0, 0.25]]);
    for x in [-0.5_f32, 0.0, 0.5] {
        jet(it, at(x, 2.9, 1.4), at(x, 1.3, 0.4), 0.1, 0.02);
    }
    settle(it);
}

/// Rings that spray water on a soft floor.
pub(crate) fn ground_that_sprays(it: &mut Solid, color: Color) {
    upright(
        it,
        at(0.0, 0.0, 0.0),
        &[(0.0, 1.5), (0.05, 1.45)],
        24,
        shade(color, 0.7),
    );
    for (sin, cos, number) in turns(8) {
        cans(it, color, &[[sin * 1.0, 0.05, cos * 1.0, 0.11, 0.01]]);
        jet(
            it,
            at(sin * 1.0, 0.05, cos * 1.0),
            at(sin * 0.35, 0.06, cos * 0.35),
            0.7 + f32::from(number % 2) * 0.35,
            0.022,
        );
    }
    rings(it, Vec3::Z, (0.7, 0.06), ORANGE, &[[0.0, 0.75, 0.0]]);
    rings(it, Vec3::Z, (0.5, 0.05), YELLOW, &[[0.0, 0.75, 0.3]]);
    for (sin, cos, _) in turns(7) {
        jet(
            it,
            at(sin * 0.66, 0.75 + cos * 0.66, 0.0),
            at(sin * 0.3, 0.4 + cos * 0.4, 0.15),
            0.06,
            0.014,
        );
    }
    settle(it);
}

/// A bamboo that fills with water and tips over.
pub(crate) fn bamboo_that_tips(it: &mut Solid, color: Color) {
    upright(
        it,
        at(0.0, 0.0, -0.45),
        &[
            (0.0, 0.25),
            (0.1, 0.34),
            (0.34, 0.32),
            (0.36, 0.24),
            (0.28, 0.2),
        ],
        12,
        shade(CONCRETE, 0.7),
    );
    cans(it, BASIN, &[[0.0, 0.25, -0.45, 0.22, 0.05]]);
    rods(
        it,
        0.035,
        shade(color, 0.8),
        &[
            [0.1, 0.0, 0.05, 0.1, 0.72, 0.05],
            [-0.1, 0.0, 0.05, -0.1, 0.72, 0.05],
        ],
    );
    rods(it, 0.015, IRON, &[[-0.14, 0.58, 0.05, 0.14, 0.58, 0.05]]);
    it.pipe(
        &[
            at(0.0, 0.72, 0.55),
            at(0.0, 0.58, 0.05),
            at(0.0, 0.44, -0.42),
        ],
        0.045,
        6,
        color,
    );
    for (y, z) in [(0.65_f32, 0.3_f32), (0.5, -0.2)] {
        it.turned(
            (at(0.0, y - 0.005, z - 0.02), at(0.0, 0.3, 1.0)),
            &[(0.0, 0.05), (0.03, 0.05)],
            9,
            shade(color, 0.7),
        );
    }
    cans(it, color, &[[0.0, 0.0, 0.75, 0.05, 1.15]]);
    it.pipe(&[at(0.0, 1.0, 0.75), at(0.0, 0.9, 0.5)], 0.035, 6, color);
    it.pipe(
        &[at(0.0, 0.88, 0.48), at(0.0, 0.8, 0.46), at(0.0, 0.7, 0.46)],
        0.012,
        6,
        SPRAY,
    );
    it.pipe(
        &[
            at(0.0, 0.42, -0.46),
            at(0.0, 0.36, -0.5),
            at(0.0, 0.28, -0.5),
        ],
        0.012,
        6,
        SPRAY,
    );
    for (sin, cos, number) in turns(9) {
        stone(
            it,
            at(sin * 0.55, 0.07, cos * 0.5 - 0.3),
            at(0.24, 0.17, 0.22),
            number + 3,
            shade(CONCRETE, 0.8 + f32::from(number % 3) * 0.2),
        );
    }
    for (sin, cos, _) in turns(6) {
        leaf(
            it,
            at(0.45, 0.1, 0.5),
            at(0.45 + sin * 0.3, 0.45, 0.5 + cos * 0.3),
            0.1,
            LEAF,
        );
    }
    settle(it);
}

/// A small pond with lilies and a stone frog.
pub(crate) fn pond_with_frogs(it: &mut Solid, color: Color) {
    fan(
        it,
        at(0.0, 0.05, 0.0),
        &[
            (-1.1, -0.1),
            (-0.7, -0.75),
            (0.2, -0.8),
            (0.95, -0.4),
            (1.1, 0.25),
            (0.5, 0.75),
            (-0.5, 0.6),
        ],
        0.09,
        color,
    );
    for (number, x, z) in [
        (0_u8, -1.15_f32, -0.1_f32),
        (1, -0.95, -0.5),
        (2, -0.5, -0.85),
        (3, 0.0, -0.88),
        (4, 0.5, -0.78),
        (5, 0.95, -0.5),
        (6, 1.18, 0.0),
        (7, 1.05, 0.45),
        (8, 0.6, 0.8),
        (9, 0.1, 0.8),
        (10, -0.4, 0.72),
        (11, -0.9, 0.35),
    ] {
        stone(
            it,
            at(x, 0.09, z),
            at(0.46, 0.24, 0.36),
            number,
            shade(CONCRETE, 0.75 + f32::from(number * 5 % 4) * 0.12),
        );
    }
    for (x, z) in [(-0.4_f32, 0.0_f32), (0.1, -0.35), (0.5, 0.15), (-0.1, 0.3)] {
        cans(it, shade(LEAF, 1.6), &[[x, 0.095, z, 0.16, 0.012]]);
    }
    for (sin, cos, _) in turns(6) {
        petal_flat(
            it,
            at(0.5, 0.12, 0.15),
            at(0.5 + sin * 0.1, 0.18, 0.15 + cos * 0.1),
            0.05,
            PINK,
        );
    }
    orbs(it, shade(GREEN, 1.4), &[[0.95, 0.3, -0.5, 0.26, 0.2, 0.3]]);
    for side in [-1.0_f32, 1.0] {
        orbs(
            it,
            shade(GREEN, 1.4),
            &[[0.95 + side * 0.07, 0.41, -0.58, 0.08, 0.08, 0.08]],
        );
        orbs(
            it,
            DARK,
            &[[0.95 + side * 0.075, 0.42, -0.61, 0.04, 0.04, 0.03]],
        );
        orbs(
            it,
            GREEN,
            &[[0.95 + side * 0.13, 0.24, -0.42, 0.12, 0.1, 0.22]],
        );
    }
    blades(it, at(-0.95, 0.1, 0.45), 16, (0.25, 0.9), 0.03, LEAF);
    for (sin, cos, _) in turns(3) {
        cans(
            it,
            shade(COCOA, 1.5),
            &[[-0.95 + sin * 0.1, 0.75, 0.45 + cos * 0.1, 0.025, 0.18]],
        );
    }
    settle(it);
}

/// A roller with the cover of a pool.
pub(crate) fn roller_for_a_pool_cover(it: &mut Solid, color: Color) {
    for side in [-1.0_f32, 1.0] {
        rods(
            it,
            0.025,
            STEEL,
            &[
                [side * 1.5, 0.05, 0.3, side * 1.5, 0.6, 0.0],
                [side * 1.5, 0.05, -0.3, side * 1.5, 0.6, -0.0],
            ],
        );
        wheels(
            it,
            (0.06, 0.05),
            WHITE,
            &[[side * 1.5, 0.06, 0.3], [side * 1.5, 0.06, -0.3]],
        );
    }
    it.turned(
        (at(-1.35, 0.6, 0.0), Vec3::X),
        &[(0.0, 0.24), (2.7, 0.24)],
        14,
        color,
    );
    for number in 0..9_u8 {
        it.turned(
            (at(f32::from(number) * 0.3 - 1.28, 0.6, 0.0), Vec3::X),
            &[(0.0, 0.245), (0.14, 0.245)],
            14,
            shade(color, 1.4),
        );
    }
    rods(it, 0.03, STEEL, &[[-1.55, 0.6, 0.0, 1.55, 0.6, 0.0]]);
    rings(it, Vec3::X, (0.2, 0.015), STEEL, &[[1.6, 0.6, 0.0]]);
    rods(
        it,
        0.012,
        STEEL,
        &[
            [1.6, 0.4, 0.0, 1.6, 0.8, 0.0],
            [1.6, 0.6, -0.2, 1.6, 0.6, 0.2],
        ],
    );
    two_sided(
        it,
        &[
            at(-1.35, 0.5, -0.22),
            at(1.35, 0.5, -0.22),
            at(1.35, 0.04, -0.5),
            at(-1.35, 0.04, -0.5),
        ],
        color,
    );
}

/// The rails one climbs out of a pool by.
pub(crate) fn ladder_and_rail_of_a_pool(it: &mut Solid, color: Color) {
    boxes(it, CREAM, &[[0.0, 0.0, 0.3, 1.1, 0.06, 0.9]]);
    for x in [-0.25_f32, 0.25] {
        it.pipe(
            &[
                at(x, 0.06, 0.55),
                at(x, 0.7, 0.5),
                at(x, 0.86, 0.3),
                at(x, 0.86, 0.05),
                at(x, 0.7, -0.12),
                at(x, 0.07, -0.14),
            ],
            0.024,
            6,
            color,
        );
        cans(
            it,
            shade(color, 0.8),
            &[[x, 0.06, 0.55, 0.05, 0.03], [x, 0.06, -0.1, 0.05, 0.03]],
        );
    }
    boxes(it, BLUE, &[[0.0, 0.06, 0.6, 0.5, 0.012, 0.2]]);
    words(it, at(0.0, 0.03, -0.155), 0.05, "DEEP", BLUE);
    rings(
        it,
        at(0.0, 1.0, 0.3),
        (0.34, 0.05),
        RED,
        &[[0.9, 0.36, 0.3]],
    );
    cans(it, WHITE, &[[0.9, 0.0, 0.36, 0.04, 0.5]]);
    settle(it);
}
