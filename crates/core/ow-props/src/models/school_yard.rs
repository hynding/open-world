//! What stands in the yards of schools.

use super::bits::{
    BLUE, BRASS, CONCRETE, CREAM, CRUST, DARK, EARTH, GREEN, LEAF, PANE, RED, blades, each, gay,
    settle, turned, upright,
};
use super::fits::{boxes, cans, labels, orbs, rings, rods};
use super::parts::{PANEL_BLUE, strewn, words};
use super::{IRON, RUBBER, STEEL, WHITE, WOOD, at};
use crate::glow::GLOW;
use crate::solid::{Color, Solid, shade};
use ow_math::Vec3;

/// A long table where a school eats outside.
pub(crate) fn long_lunch_table(it: &mut Solid, color: Color) {
    boxes(it, color, &[[0.0, 0.7, 0.0, 2.6, 0.05, 0.75]]);
    boxes(
        it,
        shade(color, 0.8),
        &[
            [0.0, 0.42, 0.75, 2.6, 0.05, 0.28],
            [0.0, 0.42, -0.75, 2.6, 0.05, 0.28],
        ],
    );
    for x in [-0.85_f32, 0.85] {
        rods(
            it,
            0.028,
            STEEL,
            &[[x, 0.02, 0.8, x, 0.7, 0.2], [x, 0.02, -0.8, x, 0.7, -0.2]],
        );
        rods(it, 0.028, STEEL, &[[x, 0.4, -0.8, x, 0.4, 0.8]]);
    }
    boxes(it, RED, &[[-0.6, 0.75, -0.15, 0.24, 0.16, 0.12]]);
    boxes(it, CRUST, &[[0.5, 0.75, 0.1, 0.3, 0.02, 0.24]]);
    orbs(it, GREEN, &[[0.45, 0.8, 0.1, 0.08, 0.08, 0.08]]);
    cans(it, BLUE, &[[0.8, 0.75, -0.2, 0.035, 0.1]]);
}

/// A classroom in a wooden hut.
pub(crate) fn portable_classroom(it: &mut Solid, color: Color) {
    boxes(it, shade(CONCRETE, 0.6), &[[0.0, 0.0, 0.5, 7.0, 0.4, 4.6]]);
    boxes(it, color, &[[0.0, 0.4, 0.5, 7.2, 2.5, 4.8]]);
    for (x, _, _) in each(19, 1) {
        boxes(
            it,
            shade(color, 0.88),
            &[[x * 0.39, 0.45, -1.91, 0.03, 2.4, 0.03]],
        );
    }
    boxes(it, shade(color, 0.6), &[[0.0, 2.9, 0.4, 7.6, 0.16, 5.4]]);
    boxes(it, BLUE, &[[2.3, 0.4, -1.93, 0.95, 2.05, 0.05]]);
    boxes(it, BRASS, &[[1.95, 1.35, -1.98, 0.05, 0.06, 0.06]]);
    for x in [-2.3_f32, -0.2] {
        boxes(it, WHITE, &[[x, 1.1, -1.93, 1.7, 1.2, 0.05]]);
        boxes(it, PANE, &[[x, 1.16, -1.95, 1.6, 1.08, 0.05]]);
        boxes(it, WHITE, &[[x, 1.16, -1.97, 0.05, 1.08, 0.05]]);
    }
    boxes(it, WOOD, &[[2.3, 0.3, -2.5, 1.5, 0.08, 1.1]]);
    for step in 0..2_u8 {
        boxes(
            it,
            WOOD,
            &[[
                2.3,
                f32::from(step) * 0.14,
                -3.5 + f32::from(step) * 0.28,
                1.5,
                0.06,
                0.3,
            ]],
        );
    }
    for x in [1.57_f32, 3.03] {
        rods(
            it,
            0.025,
            IRON,
            &[
                [x, 0.1, -3.5, x, 1.0, -3.5],
                [x, 1.0, -3.5, x, 1.35, -2.95],
                [x, 1.35, -2.95, x, 1.35, -2.0],
                [x, 0.3, -2.95, x, 1.35, -2.95],
            ],
        );
    }
    words(it, at(-1.2, 2.55, -1.935), 0.24, "ROOM 12", DARK);
}

/// A cage where pupils lock their bicycles.
pub(crate) fn bike_cage(it: &mut Solid, color: Color) {
    boxes(
        it,
        color,
        &[
            [1.9, 0.0, 1.0, 0.07, 2.1, 0.07],
            [-1.9, 0.0, 1.0, 0.07, 2.1, 0.07],
            [1.9, 0.0, -1.0, 0.07, 2.1, 0.07],
            [-1.9, 0.0, -1.0, 0.07, 2.1, 0.07],
        ],
    );
    turned(it, at(0.0, 2.2, 0.0), (Vec3::X, -0.08), |it| {
        it.block(Vec3::ZERO, at(4.1, 0.05, 2.4), PANEL_BLUE)
    });
    for (x, _, _) in each(14, 1) {
        rods(
            it,
            0.009,
            color,
            &[[x * 0.27, 0.1, 1.0, x * 0.21, 2.0, 1.0]],
        );
    }
    rods(
        it,
        0.009,
        color,
        &[
            [1.9, 0.7, -1.0, 1.9, 0.7, 1.0],
            [-1.9, 0.7, -1.0, -1.9, 0.7, 1.0],
        ],
    );
    rods(
        it,
        0.009,
        color,
        &[
            [1.9, 1.4, -1.0, 1.9, 1.4, 1.0],
            [-1.9, 1.4, -1.0, -1.9, 1.4, 1.0],
        ],
    );
    for (x, _, number) in each(3, 1) {
        let x = x * 1.05;
        rings(
            it,
            Vec3::X,
            (0.31, 0.018),
            RUBBER,
            &[[x, 0.33, -0.35], [x, 0.33, 0.55]],
        );
        rods(
            it,
            0.018,
            gay(number),
            &[
                [x, 0.33, 0.55, x, 0.75, 0.35],
                [x, 0.75, 0.35, x, 0.8, -0.2],
                [x, 0.8, -0.2, x, 0.33, -0.35],
                [x, 0.3, 0.1, x, 0.8, -0.2],
                [x, 0.3, 0.1, x, 0.75, 0.35],
                [x, 0.33, 0.55, x, 0.3, 0.1],
                [x, 0.8, -0.2, x, 1.0, -0.22],
            ],
        );
        boxes(it, DARK, &[[x, 0.84, 0.36, 0.12, 0.05, 0.22]]);
        rods(
            it,
            0.012,
            DARK,
            &[[x - 0.24, 1.0, -0.22, x + 0.24, 1.0, -0.22]],
        );
        rods(
            it,
            0.02,
            STEEL,
            &[
                [x - 0.1, 0.0, -0.35, x - 0.1, 0.55, -0.35],
                [x - 0.1, 0.55, -0.35, x - 0.1, 0.0, -0.05],
            ],
        );
    }
    settle(it);
}

/// Squares painted for hopping.
pub(crate) fn hopscotch_squares(it: &mut Solid, color: Color) {
    for (number, (x, z)) in (0..10_u8).zip([
        (0.0_f32, -1.9_f32),
        (0.0, -1.45),
        (-0.23, -1.0),
        (0.23, -1.0),
        (0.0, -0.55),
        (-0.23, -0.1),
        (0.23, -0.1),
        (0.0, 0.35),
        (-0.23, 0.8),
        (0.23, 0.8),
    ]) {
        boxes(
            it,
            shade(gay(number), 1.2),
            &[[x, 0.0, z, 0.43, 0.006, 0.43]],
        );
        boxes(it, color, &[[x, 0.006, z, 0.34, 0.004, 0.34]]);
        boxes(
            it,
            gay(number),
            &[[x, 0.01, z, 0.07 + f32::from(number % 3) * 0.03, 0.004, 0.2]],
        );
    }
    cans(it, gay(3), &[[0.0, 0.0, 1.25, 0.3, 0.006]]);
    cans(it, color, &[[0.0, 0.006, 1.25, 0.25, 0.004]]);
}

/// A tall wall for throwing a ball against.
pub(crate) fn handball_wall(it: &mut Solid, color: Color) {
    boxes(it, color, &[[0.0, 0.0, 0.3, 4.6, 3.6, 0.3]]);
    boxes(it, shade(color, 0.8), &[[0.0, 3.6, 0.3, 4.7, 0.1, 0.4]]);
    boxes(it, BLUE, &[[0.0, 0.0, 0.146, 4.6, 0.9, 0.01]]);
    boxes(
        it,
        WHITE,
        &[
            [2.2, 0.0, -1.4, 0.06, 0.01, 3.0],
            [-2.2, 0.0, -1.4, 0.06, 0.01, 3.0],
        ],
    );
    boxes(
        it,
        WHITE,
        &[
            [0.0, 0.0, -2.9, 4.46, 0.01, 0.06],
            [0.0, 0.9, 0.145, 4.6, 0.06, 0.012],
        ],
    );
    orbs(it, RED, &[[0.8, 0.11, -1.1, 0.22, 0.22, 0.22]]);
}

/// A school bell on a post.
pub(crate) fn yard_school_bell(it: &mut Solid, color: Color) {
    boxes(it, CONCRETE, &[[0.0, 0.0, 0.0, 0.6, 0.15, 0.6]]);
    boxes(
        it,
        WOOD,
        &[
            [0.32, 0.15, 0.0, 0.1, 1.9, 0.1],
            [-0.32, 0.15, 0.0, 0.1, 1.9, 0.1],
        ],
    );
    boxes(it, WOOD, &[[0.0, 2.05, 0.0, 0.95, 0.12, 0.14]]);
    upright(
        it,
        at(0.0, 1.45, 0.0),
        &[
            (0.0, 0.24),
            (0.04, 0.23),
            (0.1, 0.18),
            (0.34, 0.13),
            (0.42, 0.05),
            (0.5, 0.03),
            (0.6, 0.03),
        ],
        16,
        color,
    );
    orbs(it, IRON, &[[0.0, 1.45, 0.0, 0.09, 0.1, 0.09]]);
    rods(it, 0.01, CREAM, &[[0.0, 1.42, 0.0, 0.0, 0.8, -0.1]]);
}

/// A bed of plants with names made by a class.
pub(crate) fn class_garden(it: &mut Solid, color: Color) {
    boxes(
        it,
        color,
        &[
            [0.0, 0.0, 0.6, 2.4, 0.3, 0.08],
            [0.0, 0.0, -0.6, 2.4, 0.3, 0.08],
        ],
    );
    boxes(
        it,
        color,
        &[
            [1.16, 0.0, 0.0, 0.08, 0.3, 1.2],
            [-1.16, 0.0, 0.0, 0.08, 0.3, 1.2],
        ],
    );
    boxes(it, EARTH, &[[0.0, 0.2, 0.0, 2.26, 0.05, 1.14]]);
    for (x, z, number) in each(6, 3) {
        let foot = at(x * 0.37, 0.25, z * 0.34);
        if number % 3 == 0 {
            it.ball(foot + at(0.0, 0.09, 0.0), at(0.24, 0.2, 0.24), 7, &|way| {
                shade(GREEN, 1.2 + way.y * 0.4)
            });
        } else {
            blades(it, foot, 4, (0.1, 0.3), 0.05, shade(GREEN, 1.3));
            rods(
                it,
                0.008,
                LEAF,
                &[[x * 0.37, 0.25, z * 0.34, x * 0.37, 0.62, z * 0.34]],
            );
            orbs(
                it,
                shade(gay(number), 1.2),
                &[[x * 0.37, 0.64, z * 0.34, 0.13, 0.1, 0.13]],
            );
        }
        if z < -0.5 {
            boxes(it, WOOD, &[[x * 0.37, 0.25, -0.5, 0.02, 0.25, 0.02]]);
            boxes(
                it,
                shade(gay(number), 1.3),
                &[[x * 0.37, 0.45, -0.515, 0.2, 0.13, 0.01]],
            );
        }
    }
    upright(
        it,
        at(1.0, 0.3, -0.45),
        &[(0.0, 0.08), (0.2, 0.1), (0.2, 0.08)],
        12,
        RED,
    );
}

/// A sign with letters in front of a school.
pub(crate) fn school_marquee(it: &mut Solid, color: Color) {
    boxes(
        it,
        color,
        &[
            [1.2, 0.0, 0.0, 0.45, 1.9, 0.45],
            [-1.2, 0.0, 0.0, 0.45, 1.9, 0.45],
        ],
    );
    boxes(it, color, &[[0.0, 0.0, 0.0, 2.4, 0.6, 0.4]]);
    boxes(
        it,
        shade(color, 1.3),
        &[
            [1.2, 1.9, 0.0, 0.55, 0.1, 0.55],
            [-1.2, 1.9, 0.0, 0.55, 0.1, 0.55],
        ],
    );
    boxes(it, DARK, &[[0.0, 0.7, 0.0, 2.0, 1.15, 0.25]]);
    labels(it, GLOW, &[[0.0, 1.27, -0.13, 1.86, 1.0]]);
    words(it, at(0.0, 1.55, -0.136), 0.2, "WELCOME BACK", DARK);
    words(it, at(0.0, 1.27, -0.136), 0.16, "BOOK FAIR FRIDAY", RED);
    words(it, at(0.0, 1.0, -0.136), 0.16, "GO SEA LIONS", BLUE);
}

/// Stumps of wood to step along.
pub(crate) fn balance_stumps(it: &mut Solid, color: Color) {
    for number in 0..7_u8 {
        let (a, _) = strewn(number);
        let (x, z, high) = (
            f32::from(number) * 0.55 - 1.65,
            if number % 2 == 0 { 0.22 } else { -0.22 },
            0.18 + f32::from(number % 4) * 0.1,
        );
        cans(it, shade(color, 0.7), &[[x, 0.0, z, 0.17 + a * 0.04, high]]);
        cans(
            it,
            shade(color, 1.5),
            &[[x, high, z, 0.15 + a * 0.04, 0.01]],
        );
        cans(it, shade(color, 1.1), &[[x, high + 0.01, z, 0.07, 0.004]]);
    }
}
