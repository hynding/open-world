//! What stands on a golf course.

use super::bits::{
    CONCRETE, CREAM, DARK, GREEN, RED, SAND, YELLOW, each, settle, turns, two_sided, upright,
};
use super::fits::{beads, boxes, cans, labels, orbs, rods};
use super::parts::{BRICK, PINK, strewn, words};
use super::{IRON, RUBBER, STEEL, WHITE, WOOD, at};
use crate::solid::{Color, Solid, shade};
use ow_math::Vec3;

/// A tee with a map of the hole and a ball washer.
pub(crate) fn first_tee(it: &mut Solid, color: Color) {
    boxes(it, GREEN, &[[0.0, 0.0, 0.3, 2.6, 0.08, 2.0]]);
    rods(
        it,
        0.04,
        color,
        &[
            [0.35, 0.0, 1.1, 0.35, 1.4, 1.1],
            [-0.35, 0.0, 1.1, -0.35, 1.4, 1.1],
        ],
    );
    boxes(it, color, &[[0.0, 0.75, 1.1, 0.95, 0.7, 0.05]]);
    labels(it, CREAM, &[[0.0, 1.1, 1.07, 0.85, 0.6]]);
    two_sided(
        it,
        &[
            at(0.25, 0.85, 1.065),
            at(-0.05, 0.88, 1.065),
            at(-0.3, 1.3, 1.065),
            at(-0.1, 1.34, 1.065),
        ],
        GREEN,
    );
    labels(it, SAND, &[[0.1, 1.2, 1.062, 0.12, 0.08]]);
    words(it, at(0.2, 1.32, 1.06), 0.1, "HOLE 4", DARK);
    orbs(
        it,
        WHITE,
        &[
            [0.7, 0.13, -0.4, 0.11, 0.11, 0.11],
            [-0.7, 0.13, -0.4, 0.11, 0.11, 0.11],
        ],
    );
    cans(
        it,
        IRON,
        &[
            [0.7, 0.08, -0.4, 0.012, 0.03],
            [-0.7, 0.08, -0.4, 0.012, 0.03],
        ],
    );
    cans(it, IRON, &[[1.05, 0.0, 0.8, 0.03, 0.9]]);
    it.bevelled(at(1.05, 0.98, 0.8), at(0.16, 0.24, 0.16), 0.03, RED);
    cans(it, RED, &[[1.05, 1.1, 0.8, 0.05, 0.06]]);
    boxes(it, WOOD, &[[-1.0, 0.08, 0.9, 0.8, 0.03, 0.3]]);
    boxes(
        it,
        WOOD,
        &[
            [-1.0, 0.36, 0.9, 0.9, 0.05, 0.32],
            [-1.35, 0.08, 0.9, 0.05, 0.3, 0.28],
            [-0.65, 0.08, 0.9, 0.05, 0.3, 0.28],
        ],
    );
}

/// A sand bunker with its rake.
pub(crate) fn sand_and_a_rake(it: &mut Solid, color: Color) {
    upright(
        it,
        at(0.0, 0.0, 0.0),
        &[(0.0, 1.9), (0.12, 1.6), (0.22, 1.45), (0.1, 1.25)],
        18,
        shade(GREEN, 0.9),
    );
    upright(
        it,
        at(0.0, 0.1, 0.0),
        &[(0.0, 1.32), (0.03, 1.25), (0.035, 0.6), (0.04, 0.05)],
        18,
        color,
    );
    for (x, _, _) in each(7, 1) {
        rods(
            it,
            0.008,
            shade(color, 0.8),
            &[[x * 0.1 - 0.3, 0.14, -0.7, x * 0.1 + 0.2, 0.14, 0.7]],
        );
    }
    rods(it, 0.015, WOOD, &[[0.35, 0.16, -0.5, 0.9, 0.3, 1.1]]);
    rods(it, 0.02, YELLOW, &[[0.1, 0.15, -0.42, 0.6, 0.15, -0.58]]);
    orbs(it, WHITE, &[[-0.5, 0.15, 0.2, 0.05, 0.05, 0.05]]);
    settle(it);
}

/// Two mats with baskets of balls to practise on.
pub(crate) fn mats_to_practise_on(it: &mut Solid, color: Color) {
    for (x, _, number) in each(2, 1) {
        let x = x * 1.9;
        boxes(it, RUBBER, &[[x, 0.0, 0.0, 1.5, 0.03, 1.5]]);
        boxes(it, color, &[[x, 0.03, 0.0, 1.42, 0.012, 1.42]]);
        rods(it, 0.012, WHITE, &[[x, 0.04, 0.0, x, 0.09, 0.0]]);
        orbs(it, WHITE, &[[x, 0.11, 0.0, 0.045, 0.045, 0.045]]);
        upright(
            it,
            at(x - 0.55, 0.04, -0.3),
            &[(0.0, 0.1), (0.2, 0.14), (0.2, 0.12), (0.12, 0.1)],
            10,
            STEEL,
        );
        for (sin, cos, _) in turns(6) {
            beads(
                it,
                WHITE,
                &[[
                    x - 0.55 + sin * 0.06,
                    0.23,
                    -0.3 + cos * 0.06,
                    0.05,
                    0.05,
                    0.05,
                ]],
            );
        }
        if number == 0 {
            boxes(it, CONCRETE, &[[0.0, 0.0, 0.1, 0.1, 1.0, 1.6]]);
        }
    }
    rods(
        it,
        0.02,
        IRON,
        &[
            [0.15, 0.0, 0.6, 0.15, 0.75, 0.55],
            [-0.15, 0.0, 0.6, -0.15, 0.75, 0.55],
        ],
    );
    rods(it, 0.02, IRON, &[[-0.15, 0.75, 0.55, 0.15, 0.75, 0.55]]);
    rods(it, 0.012, STEEL, &[[0.08, 0.05, 0.45, 0.1, 1.05, 0.62]]);
    rods(it, 0.012, STEEL, &[[-0.06, 0.05, 0.45, -0.08, 1.0, 0.62]]);
    boxes(
        it,
        IRON,
        &[
            [0.08, 0.03, 0.42, 0.1, 0.05, 0.04],
            [-0.06, 0.03, 0.42, 0.09, 0.05, 0.04],
        ],
    );
    settle(it);
}

/// A net to drive golf balls into.
pub(crate) fn net_to_drive_into(it: &mut Solid, color: Color) {
    rods(
        it,
        0.035,
        STEEL,
        &[
            [1.4, 0.0, 0.0, 1.4, 2.5, 0.0],
            [-1.4, 0.0, 0.0, -1.4, 2.5, 0.0],
            [1.4, 2.5, 0.0, 1.2, 2.4, 1.0],
            [-1.4, 2.5, 0.0, -1.2, 2.4, 1.0],
            [1.4, 0.0, 0.0, 1.4, 0.0, 1.5],
            [-1.4, 0.0, 0.0, -1.4, 0.0, 1.5],
            [1.4, 0.0, 1.5, 1.2, 2.4, 1.0],
            [-1.4, 0.0, 1.5, -1.2, 2.4, 1.0],
        ],
    );
    rods(
        it,
        0.03,
        STEEL,
        &[
            [-1.4, 2.5, 0.0, 1.4, 2.5, 0.0],
            [-1.4, 2.5, -0.0, 1.4, 2.5, -0.0],
        ],
    );
    for (x, _, _) in each(12, 1) {
        rods(
            it,
            0.006,
            color,
            &[[x * 0.23, 0.05, 1.45, x * 0.2, 2.4, 1.0]],
        );
    }
    for level in 0..9_u8 {
        let t = f32::from(level) / 8.5;
        rods(
            it,
            0.006,
            color,
            &[[
                -1.4 + t * 0.2,
                0.1 + t * 2.3,
                1.45 - t * 0.45,
                1.4 - t * 0.2,
                0.1 + t * 2.3,
                1.45 - t * 0.45,
            ]],
        );
    }
    it.turned(
        (at(0.0, 1.2, 1.16), -Vec3::Z),
        &[(0.0, 0.5), (0.01, 0.5)],
        20,
        WHITE,
    );
    it.turned(
        (at(0.0, 1.2, 1.14), -Vec3::Z),
        &[(0.0, 0.34), (0.01, 0.34)],
        18,
        RED,
    );
    it.turned(
        (at(0.0, 1.2, 1.12), -Vec3::Z),
        &[(0.0, 0.16), (0.01, 0.16)],
        14,
        WHITE,
    );
    boxes(it, GREEN, &[[0.0, 0.0, -1.0, 1.0, 0.03, 1.0]]);
    orbs(it, WHITE, &[[0.0, 0.07, -1.0, 0.05, 0.05, 0.05]]);
    settle(it);
}

/// A golf bag that stands on two legs.
pub(crate) fn bag_on_its_legs(it: &mut Solid, color: Color) {
    it.turned(
        (at(0.0, 0.0, 0.0), at(0.0, 1.0, 0.25)),
        &[
            (0.0, 0.13),
            (0.05, 0.15),
            (0.8, 0.15),
            (0.88, 0.17),
            (0.9, 0.17),
            (0.9, 0.1),
        ],
        12,
        color,
    );
    rods(
        it,
        0.012,
        STEEL,
        &[
            [0.08, 0.7, 0.12, 0.25, 0.0, -0.45],
            [-0.08, 0.7, 0.12, -0.25, 0.0, -0.45],
        ],
    );
    it.bevelled(
        at(0.0, 0.3, -0.07),
        at(0.22, 0.34, 0.12),
        0.04,
        shade(color, 0.7),
    );
    it.pipe(
        &[
            at(-0.14, 0.8, 0.2),
            at(-0.28, 0.55, 0.2),
            at(-0.14, 0.25, 0.08),
        ],
        0.02,
        6,
        WHITE,
    );
    for number in 0..7_u8 {
        let (a, b) = strewn(number);
        let (x, z) = ((a - 0.5) * 0.18, 0.22 + (b - 0.5) * 0.12);
        let high = 1.15 + a * 0.15;
        rods(it, 0.007, STEEL, &[[x, 0.85, z, x, high, z + 0.1]]);
        if number < 3 {
            orbs(
                it,
                if number == 0 { RED } else { DARK },
                &[[x, high + 0.03, z + 0.06, 0.09, 0.08, 0.14]],
            );
        } else {
            boxes(it, STEEL, &[[x + 0.03, high, z + 0.1, 0.09, 0.05, 0.02]]);
        }
    }
    two_sided(
        it,
        &[
            at(0.1, 0.85, 0.05),
            at(0.2, 0.85, 0.05),
            at(0.2, 0.5, -0.05),
            at(0.1, 0.5, -0.05),
        ],
        WHITE,
    );
    settle(it);
}

/// A hole of small golf with a windmill.
pub(crate) fn small_windmill_hole(it: &mut Solid, color: Color) {
    boxes(it, BRICK, &[[0.0, 0.0, 0.0, 1.5, 0.1, 4.0]]);
    boxes(it, GREEN, &[[0.0, 0.1, 0.0, 1.3, 0.02, 3.8]]);
    upright(it, at(0.0, 0.1, 0.3), &[(0.0, 0.6), (1.3, 0.42)], 8, WHITE);
    upright(it, at(0.0, 1.4, 0.3), &[(0.0, 0.55), (0.5, 0.05)], 8, color);
    boxes(it, DARK, &[[0.0, 0.12, -0.28, 0.3, 0.3, 0.1]]);
    boxes(it, DARK, &[[0.0, 0.8, -0.2, 0.18, 0.24, 0.04]]);
    cans(it, IRON, &[[0.0, 1.25, -0.24, 0.03, 0.03]]);
    for (sin, cos, _) in turns(4) {
        let (s, k) = ((sin + cos) * 0.707, (cos - sin) * 0.707);
        rods(
            it,
            0.02,
            WOOD,
            &[[0.0, 1.3, -0.3, s * 0.85, 1.3 + k * 0.85, -0.3]],
        );
        two_sided(
            it,
            &[
                at(s * 0.2, 1.3 + k * 0.2, -0.31),
                at(s * 0.85, 1.3 + k * 0.85, -0.31),
                at(s * 0.85 + k * 0.2, 1.3 + k * 0.85 - s * 0.2, -0.31),
                at(s * 0.2 + k * 0.2, 1.3 + k * 0.2 - s * 0.2, -0.31),
            ],
            color,
        );
    }
    cans(it, DARK, &[[0.0, 0.121, 1.6, 0.07, 0.004]]);
    rods(it, 0.012, WHITE, &[[0.0, 0.12, 1.6, 0.0, 0.9, 1.6]]);
    two_sided(
        it,
        &[at(0.0, 0.9, 1.6), at(0.3, 0.8, 1.6), at(0.0, 0.7, 1.6)],
        YELLOW,
    );
    orbs(it, PINK, &[[0.1, 0.15, -1.6, 0.05, 0.05, 0.05]]);
    settle(it);
}
