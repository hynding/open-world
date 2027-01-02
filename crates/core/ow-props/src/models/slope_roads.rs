//! What holds the slopes beside roads and keeps off what falls from them.

use super::bits::{
    BASIN, CONCRETE, DARK, EARTH, LEAF, RED, SAND, each, settle, stone, stone_as, two_sided,
    upright,
};
use super::fits::{boxes, cans, labels, orbs, rods};
use super::parts::{crown, drawn, warning};
use super::{STEEL, WOOD, at};
use crate::solid::{Color, Solid, shade};

/// A wall of wire cages full of rock.
pub(crate) fn cages_of_rock(it: &mut Solid, color: Color) {
    for level in 0..2_u8 {
        let y = f32::from(level) * 0.8;
        for (x, _, number) in each(3, 1) {
            let x = x * 1.02;
            for (a, b, piece) in each(4, 3) {
                stone_as(
                    it,
                    at(x + a * 0.25, y + 0.4 + b * 0.25, 0.05),
                    at(0.3, 0.3, 0.74),
                    (number * 7 + piece + level * 3, 4, 0.2),
                    shade(color, 0.8 + f32::from(piece % 4) * 0.12),
                );
            }
            boxes(
                it,
                shade(color, 0.7),
                &[[x, y + 0.04, 0.05, 0.9, 0.72, 0.46]],
            );
            for side in [-0.5_f32, 0.5] {
                rods(
                    it,
                    0.012,
                    STEEL,
                    &[
                        [x + side, y, 0.36, x + side, y + 0.8, 0.36],
                        [x + side, y, -0.36, x + side, y + 0.8, -0.36],
                    ],
                );
                rods(
                    it,
                    0.012,
                    STEEL,
                    &[
                        [x + side, y, -0.36, x + side, y, 0.36],
                        [x + side, y + 0.8, -0.36, x + side, y + 0.8, 0.36],
                    ],
                );
            }
            for line in 0..4_u8 {
                let v = f32::from(line) * 0.25;
                rods(
                    it,
                    0.008,
                    STEEL,
                    &[
                        [x - 0.5, y + v, -0.37, x + 0.5, y + v, -0.37],
                        [
                            x - 0.5 + v * 1.25,
                            y,
                            -0.37,
                            x - 0.5 + v * 1.25,
                            y + 0.8,
                            -0.37,
                        ],
                    ],
                );
            }
        }
    }
    settle(it);
}

/// A wall of crossed beams that holds a slope.
pub(crate) fn timber_crib_wall(it: &mut Solid, color: Color) {
    for level in 0..7_u8 {
        let y = f32::from(level) * 0.24;
        boxes(
            it,
            color,
            &[[0.0, y, -0.38 + f32::from(level) * 0.04, 3.0, 0.18, 0.2]],
        );
        for (x, _, number) in each(4, 1) {
            boxes(
                it,
                shade(color, 0.75 + f32::from((number + level) % 3) * 0.12),
                &[[
                    x * 0.85,
                    y + 0.14,
                    -0.02 + f32::from(level) * 0.04,
                    0.18,
                    0.16,
                    0.9,
                ]],
            );
        }
    }
    boxes(it, EARTH, &[[0.0, 0.0, 0.15, 2.9, 1.5, 0.5]]);
    for (x, _, number) in each(6, 1) {
        crown(
            it,
            at(x * 0.48, 1.62, 0.1),
            at(0.5, 0.35 + f32::from(number % 3) * 0.1, 0.5),
            3,
            LEAF,
        );
    }
    settle(it);
}

/// A net of steel that catches falling rocks.
pub(crate) fn rock_fall_net(it: &mut Solid, color: Color) {
    cans(
        it,
        CONCRETE,
        &[[1.9, 0.0, 0.0, 0.28, 0.12], [-1.9, 0.0, 0.0, 0.28, 0.12]],
    );
    rods(
        it,
        0.06,
        color,
        &[
            [1.9, 0.1, 0.0, 1.9, 2.6, -0.25],
            [-1.9, 0.1, 0.0, -1.9, 2.6, -0.25],
        ],
    );
    rods(
        it,
        0.012,
        color,
        &[
            [1.9, 2.55, -0.25, 2.3, 0.0, 1.1],
            [-1.9, 2.55, -0.25, -2.3, 0.0, 1.1],
        ],
    );
    rods(
        it,
        0.02,
        color,
        &[
            [-1.9, 2.55, -0.25, 1.9, 2.55, -0.25],
            [-1.9, 0.15, 0.0, 1.9, 0.15, 0.0],
        ],
    );
    for line in 0..14_u8 {
        let x = f32::from(line) * 0.28 - 1.9;
        rods(
            it,
            0.007,
            shade(color, 0.8),
            &[[
                x,
                0.15,
                0.0,
                (x + 0.9).min(1.9),
                0.15 + (1.9 - x).min(0.9) * 2.66,
                (1.9 - x).min(0.9) * -0.277,
            ]],
        );
        rods(
            it,
            0.007,
            shade(color, 0.8),
            &[[
                x + 0.26,
                0.15,
                0.0,
                (x - 0.64).max(-1.9),
                0.15 + (x + 2.16).min(0.9) * 2.66,
                (x + 2.16).min(0.9) * -0.277,
            ]],
        );
    }
    stone(
        it,
        at(-0.7, 0.3, 0.3),
        at(0.7, 0.6, 0.6),
        3,
        shade(CONCRETE, 0.7),
    );
    stone(
        it,
        at(0.4, 0.2, 0.35),
        at(0.5, 0.4, 0.5),
        8,
        shade(CONCRETE, 0.8),
    );
    stone(
        it,
        at(1.2, 0.15, 0.3),
        at(0.35, 0.3, 0.3),
        9,
        shade(CONCRETE, 0.8),
    );
    settle(it);
}

/// Three white posts at the edge of a road.
pub(crate) fn white_road_posts(it: &mut Solid, color: Color) {
    for (x, _, _) in each(3, 1) {
        let x = x * 1.3;
        boxes(it, color, &[[x, 0.0, 0.0, 0.18, 0.85, 0.18]]);
        upright(it, at(x, 0.85, 0.0), &[(0.0, 0.127), (0.1, 0.02)], 4, color);
        labels(it, DARK, &[[x, 0.6, -0.092, 0.18, 0.1]]);
        labels(it, RED, &[[x, 0.72, -0.093, 0.08, 0.08]]);
    }
}

/// A sign that warns of falling rocks.
pub(crate) fn falling_rocks_sign(it: &mut Solid, color: Color) {
    warning(it, color);
    drawn(
        it,
        at(0.0, 2.35, -0.006),
        &[(-0.3, -0.28), (-0.1, 0.0), (-0.16, 0.12), (0.02, 0.36)],
        0.045,
        DARK,
    );
    for (x, y, size) in [
        (0.08_f32, 0.12_f32, 0.12_f32),
        (0.2, -0.04, 0.1),
        (0.06, -0.14, 0.09),
        (0.16, -0.24, 0.12),
    ] {
        labels(it, DARK, &[[x, 2.35 + y, -0.008, size, size]]);
    }
}

/// Sandbags that lead rain past a house.
pub(crate) fn sandbag_channel(it: &mut Solid, color: Color) {
    for side in [-1.0_f32, 1.0] {
        for (z, y, number) in each(7, 3) {
            let turn = f32::from(number % 2) * 0.12;
            it.bevelled(
                at(
                    side * (0.62 + (1.0 - y) * 0.06),
                    0.27 + y * 0.17,
                    z * 0.5 + turn,
                ),
                at(0.36, 0.18, 0.5),
                0.05,
                shade(color, 0.8 + f32::from(number * 5 % 7) * 0.05),
            );
        }
    }
    boxes(it, shade(EARTH, 1.5), &[[0.0, 0.0, 0.0, 1.0, 0.05, 3.5]]);
    boxes(it, BASIN, &[[0.0, 0.05, 0.0, 0.8, 0.02, 3.4]]);
    orbs(it, color, &[[0.62, 0.18, -1.5, 0.3, 0.2, 0.3]]);
    settle(it);
}

/// A slope under a blue sheet and sandbags.
pub(crate) fn covered_slope(it: &mut Solid, color: Color) {
    for strip in 0..6_u8 {
        let (a, b) = (
            f32::from(strip) * 0.5 - 1.5,
            f32::from(strip + 1) * 0.5 - 1.5,
        );
        let wave = f32::from(strip % 2) * 0.06;
        two_sided(
            it,
            &[
                at(-1.6, (a + 1.5) * 0.45 + 0.05 + wave, a),
                at(1.6, (a + 1.5) * 0.45 + 0.05 + wave, a),
                at(1.6, (b + 1.5) * 0.45 + 0.05 + (0.06 - wave), b),
                at(-1.6, (b + 1.5) * 0.45 + 0.05 + (0.06 - wave), b),
            ],
            shade(color, 0.85 + f32::from(strip % 2) * 0.25),
        );
    }
    two_sided(
        it,
        &[
            at(-1.6, 0.0, -1.5),
            at(-1.6, 0.05, -1.5),
            at(-1.6, 1.4, 1.5),
            at(-1.6, 0.0, 1.5),
        ],
        shade(color, 0.6),
    );
    two_sided(
        it,
        &[
            at(1.6, 0.0, -1.5),
            at(1.6, 0.05, -1.5),
            at(1.6, 1.4, 1.5),
            at(1.6, 0.0, 1.5),
        ],
        shade(color, 0.6),
    );
    two_sided(
        it,
        &[
            at(-1.6, 0.0, 1.5),
            at(-1.6, 1.4, 1.5),
            at(1.6, 1.4, 1.5),
            at(1.6, 0.0, 1.5),
        ],
        shade(color, 0.5),
    );
    for (x, z, _) in each(4, 3) {
        it.bevelled(
            at(x * 0.95, z * 1.1 * 0.45 + 0.83, z * 1.1),
            at(0.42, 0.16, 0.26),
            0.05,
            shade(SAND, 0.8),
        );
    }
}

/// A ribbed pipe that brings water down.
pub(crate) fn pipe_down_a_slope(it: &mut Solid, color: Color) {
    for step in 0..18_u8 {
        let t = f32::from(step) * 0.17;
        it.turned(
            (at(0.0, 0.3 + t * 0.55, t - 1.4), at(0.0, 0.48, 0.88)),
            &[(0.0, 0.24), (0.05, 0.28), (0.12, 0.28), (0.19, 0.24)],
            12,
            color,
        );
    }
    it.turned(
        (at(0.0, 0.31, -1.42), at(0.0, -0.48, -0.88)),
        &[(0.0, 0.2), (0.005, 0.2)],
        12,
        DARK,
    );
    for (x, z, number) in each(4, 2) {
        stone(
            it,
            at(x * 0.3, 0.1, z * 0.4 - 1.8),
            at(0.34, 0.24, 0.36),
            number,
            shade(color, 5.0),
        );
    }
    boxes(
        it,
        shade(WOOD, 0.6),
        &[
            [0.34, 0.0, 0.3, 0.08, 1.3, 0.08],
            [-0.34, 0.0, 0.3, 0.08, 1.3, 0.08],
        ],
    );
    boxes(it, shade(WOOD, 0.6), &[[0.0, 1.2, 0.3, 0.76, 0.1, 0.08]]);
    settle(it);
}

/// Steps cut into a slope, held by logs.
pub(crate) fn uphill_steps_of_logs(it: &mut Solid, color: Color) {
    for step in 0..6_u8 {
        let (y, z) = (f32::from(step) * 0.2, f32::from(step) * 0.42 - 1.1);
        boxes(
            it,
            shade(EARTH, 2.2),
            &[[0.0, 0.0, z + 0.25, 1.3, y + 0.16, 0.44]],
        );
        rods(it, 0.09, color, &[[-0.75, y + 0.11, z, 0.75, y + 0.11, z]]);
        for side in [-1.0_f32, 1.0] {
            cans(
                it,
                shade(WOOD, 0.9),
                &[[side * 0.62, y, -(0.0) + z - 0.12, 0.035, 0.3]],
            );
        }
    }
    rods(
        it,
        0.04,
        color,
        &[
            [0.85, 0.0, -1.1, 0.85, 1.1, -1.1],
            [-0.85, 0.0, -1.1, -0.85, 1.1, -1.1],
            [0.85, 0.0, 1.0, 0.85, 2.1, 1.0],
            [-0.85, 0.0, 1.0, -0.85, 2.1, 1.0],
            [0.85, 1.1, -1.1, 0.85, 2.1, 1.0],
            [-0.85, 1.1, -1.1, -0.85, 2.1, 1.0],
        ],
    );
    settle(it);
}
