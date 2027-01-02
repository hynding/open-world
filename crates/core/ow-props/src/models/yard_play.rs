//! What children play with behind a house.

use super::bits::{
    BASIN, BLUE, BRASS, CONCRETE, CREAM, CRUST, DARK, EARTH, GREEN, LEAF, ORANGE, PANE, RED, SAND,
    SPRAY, YELLOW, at_each, corners, cut_at_ground, each, fan, gable, gay, settle, stone, stone_as,
    turns, two_sided, upright,
};
use super::fits::{beads, boxes, cans, labels, orbs, rings, rods};
use super::parts::{PINK, words};
use super::{IRON, RUBBER, STEEL, WHITE, WOOD, at};
use crate::solid::{Color, Solid, shade};
use ow_math::Vec3;

/// A small wooden castle for children.
pub(crate) fn castle_of_boards(it: &mut Solid, color: Color) {
    for (x, z) in corners(0.85, 0.7) {
        boxes(it, shade(color, 0.85), &[[x, 0.0, z, 0.5, 1.9, 0.5]]);
        upright(
            it,
            at(x, 1.9, z),
            &[(0.0, 0.44), (0.6, 0.02)],
            4,
            if x > 0.0 { RED } else { BLUE },
        );
        rods(it, 0.01, WOOD, &[[x, 2.4, z, x, 2.8, z]]);
        two_sided(
            it,
            &[at(x, 2.78, z), at(x + 0.25, 2.7, z), at(x, 2.6, z)],
            YELLOW,
        );
    }
    boxes(
        it,
        color,
        &[
            [0.0, 0.0, 0.7, 1.3, 1.1, 0.12],
            [0.0, 0.0, -0.7, 1.3, 1.1, 0.12],
        ],
    );
    boxes(
        it,
        color,
        &[
            [0.85, 0.0, 0.0, 0.12, 1.1, 1.0],
            [-0.85, 0.0, 0.0, 0.12, 1.1, 1.0],
        ],
    );
    for (x, _, _) in each(4, 1) {
        boxes(
            it,
            color,
            &[
                [x * 0.33, 1.1, 0.7, 0.18, 0.18, 0.12],
                [x * 0.33, 1.1, -0.7, 0.18, 0.18, 0.12],
            ],
        );
    }
    boxes(it, DARK, &[[0.0, 0.0, -0.765, 0.6, 0.85, 0.02]]);
    boxes(
        it,
        DARK,
        &[
            [0.85, 1.2, -0.955, 0.12, 0.3, 0.01],
            [-0.85, 1.2, -0.955, 0.12, 0.3, 0.01],
        ],
    );
    for (x, _, _) in each(5, 1) {
        boxes(
            it,
            shade(color, 0.8),
            &[
                [x * 0.28, 0.02, 0.768, 0.02, 1.06, 0.012],
                [x * 0.28, 0.02, -0.768, 0.02, 1.06, 0.012],
            ],
        );
    }
    boxes(it, shade(color, 1.1), &[[0.0, 0.0, -1.1, 0.6, 0.04, 0.7]]);
}

/// A wire between two posts with a seat to ride on.
pub(crate) fn wire_to_ride_on(it: &mut Solid, color: Color) {
    for z in [-2.6_f32, 2.6] {
        cans(it, color, &[[0.0, 0.0, z, 0.12, 2.7]]);
        rods(
            it,
            0.05,
            color,
            &[
                [0.0, 2.0, z, 0.7, 0.0, z + z * 0.2],
                [-0.0, 2.0, z, -0.7, 0.0, z + z * 0.2],
            ],
        );
    }
    boxes(
        it,
        shade(color, 1.1),
        &[
            [0.0, 0.0, 2.05, 0.9, 0.7, 0.8],
            [0.0, 0.0, 1.5, 0.7, 0.35, 0.35],
        ],
    );
    rods(it, 0.012, STEEL, &[[0.0, 2.6, 2.6, 0.0, 2.3, -2.6]]);
    boxes(it, RED, &[[0.0, 2.36, 0.3, 0.07, 0.12, 0.22]]);
    rods(
        it,
        0.014,
        shade(CREAM, 0.7),
        &[[0.0, 2.36, 0.3, 0.0, 0.85, 0.35]],
    );
    cans(it, ORANGE, &[[0.0, 0.8, 0.35, 0.18, 0.05]]);
    rings(it, Vec3::Z, (0.2, 0.05), RUBBER, &[[0.0, 2.3, -2.4]]);
    settle(it);
}

/// A strap between two posts to balance on.
pub(crate) fn strap_to_walk_on(it: &mut Solid, color: Color) {
    for z in [-2.2_f32, 2.2] {
        cans(it, shade(WOOD, 0.7), &[[0.0, 0.0, z, 0.13, 1.5]]);
        cans(it, SAND, &[[0.0, 0.4, z, 0.145, 0.2]]);
        rings(it, Vec3::Y, (0.15, 0.012), IRON, &[[0.0, 0.5, z]]);
    }
    boxes(it, color, &[[0.0, 0.5, 0.0, 0.06, 0.012, 4.2]]);
    boxes(it, color, &[[0.0, 1.35, 0.0, 0.03, 0.01, 4.2]]);
    for number in 0..5_u8 {
        rods(
            it,
            0.01,
            CREAM,
            &[[
                0.0,
                1.35,
                f32::from(number) * 0.7 - 1.4,
                0.0,
                1.02,
                f32::from(number) * 0.7 - 1.4,
            ]],
        );
        rings(
            it,
            Vec3::Z,
            (0.05, 0.012),
            BLUE,
            &[[0.0, 0.97, f32::from(number) * 0.7 - 1.4]],
        );
    }
    boxes(
        it,
        BLUE,
        &[
            [0.0, 0.0, 0.8, 1.0, 0.05, 1.3],
            [0.0, 0.0, -0.8, 1.0, 0.05, 1.3],
        ],
    );
}

/// A small kitchen for mud pies.
pub(crate) fn kitchen_for_mud(it: &mut Solid, color: Color) {
    boxes(it, color, &[[0.0, 0.55, 0.0, 1.25, 0.05, 0.5]]);
    boxes(
        it,
        shade(color, 0.8),
        &[
            [0.57, 0.0, 0.2, 0.07, 0.55, 0.07],
            [-0.57, 0.0, 0.2, 0.07, 0.55, 0.07],
            [0.57, 0.0, -0.2, 0.07, 0.55, 0.07],
            [-0.57, 0.0, -0.2, 0.07, 0.55, 0.07],
        ],
    );
    boxes(
        it,
        shade(color, 0.9),
        &[
            [0.0, 0.2, 0.0, 1.15, 0.04, 0.42],
            [0.0, 0.6, 0.23, 1.25, 0.6, 0.04],
            [0.0, 1.0, 0.16, 1.2, 0.035, 0.18],
        ],
    );
    upright(
        it,
        at(-0.3, 0.57, 0.0),
        &[(0.0, 0.1), (0.05, 0.2), (0.06, 0.22)],
        14,
        STEEL,
    );
    cans(it, BASIN, &[[-0.3, 0.6, 0.0, 0.16, 0.01]]);
    cans(
        it,
        DARK,
        &[
            [0.2, 0.6, 0.02, 0.09, 0.012],
            [-0.2, 0.6, 0.02, 0.09, 0.012],
        ],
    );
    cans(it, DARK, &[[0.42, 0.6, 0.02, 0.09, 0.012]]);
    upright(
        it,
        at(0.2, 0.61, 0.02),
        &[(0.0, 0.08), (0.1, 0.09), (0.1, 0.1)],
        12,
        STEEL,
    );
    orbs(
        it,
        shade(EARTH, 1.3),
        &[[0.2, 0.72, 0.02, 0.16, 0.08, 0.16]],
    );
    rods(it, 0.01, STEEL, &[[0.2, 0.7, -0.06, 0.2, 0.72, -0.28]]);
    rods(
        it,
        0.012,
        STEEL,
        &[
            [-0.3, 0.85, 0.2, -0.3, 0.85, 0.05],
            [-0.3, 0.85, 0.05, -0.3, 0.78, 0.03],
        ],
    );
    for (x, _, number) in each(4, 1) {
        cans(it, gay(number), &[[x * 0.25, 1.035, 0.15, 0.04, 0.08]]);
    }
    for (x, _, _) in each(4, 1) {
        rods(
            it,
            0.007,
            STEEL,
            &[[x * 0.1 + 0.2, 0.95, 0.2, x * 0.1 + 0.2, 0.75, 0.19]],
        );
    }
    it.turned(
        (at(0.05, 0.24, 0.0), Vec3::Y),
        &[(0.0, 0.1), (0.22, 0.14), (0.23, 0.12)],
        12,
        RED,
    );
    orbs(it, EARTH, &[[-0.35, 0.27, 0.05, 0.3, 0.1, 0.25]]);
}

/// A small green with a hole and a flag.
pub(crate) fn green_to_putt_on(it: &mut Solid, color: Color) {
    fan(
        it,
        at(0.0, 0.04, 0.0),
        &[
            (-0.9, -1.4),
            (0.1, -1.6),
            (0.8, -1.2),
            (0.9, -0.2),
            (0.65, 0.7),
            (0.95, 1.4),
            (0.2, 1.75),
            (-0.8, 1.4),
            (-1.0, 0.4),
            (-0.7, -0.4),
        ],
        0.08,
        color,
    );
    for (number, x, z) in [
        (0_u8, -1.0_f32, -1.3_f32),
        (1, -0.95, -0.4),
        (2, -1.1, 0.5),
        (3, 1.05, 0.7),
        (4, 1.0, -0.7),
    ] {
        stone(it, at(x, 0.1, z), at(0.35, 0.25, 0.4), number, CONCRETE);
    }
    cans(it, DARK, &[[0.1, 0.075, 1.1, 0.06, 0.01]]);
    rods(it, 0.012, WHITE, &[[0.1, 0.08, 1.1, 0.1, 1.3, 1.1]]);
    two_sided(
        it,
        &[at(0.1, 1.28, 1.1), at(0.45, 1.18, 1.1), at(0.1, 1.05, 1.1)],
        RED,
    );
    beads(
        it,
        WHITE,
        &[
            [-0.2, 0.1, -0.9, 0.045, 0.045, 0.045],
            [0.2, 0.1, 0.6, 0.045, 0.045, 0.045],
            [-0.35, 0.1, -1.1, 0.045, 0.045, 0.045],
        ],
    );
    rods(it, 0.012, STEEL, &[[-0.5, 0.12, -1.1, -0.75, 0.95, -1.0]]);
    boxes(it, STEEL, &[[-0.5, 0.08, -1.12, 0.12, 0.03, 0.03]]);
    settle(it);
}

/// A table with water, wheels and cups.
pub(crate) fn table_for_water_play(it: &mut Solid, color: Color) {
    boxes(
        it,
        WHITE,
        &[
            [0.42, 0.0, 0.25, 0.07, 0.45, 0.07],
            [-0.42, 0.0, 0.25, 0.07, 0.45, 0.07],
            [0.42, 0.0, -0.25, 0.07, 0.45, 0.07],
            [-0.42, 0.0, -0.25, 0.07, 0.45, 0.07],
        ],
    );
    it.bevelled(at(0.0, 0.52, 0.0), at(1.1, 0.16, 0.72), 0.05, color);
    boxes(it, BASIN, &[[0.0, 0.605, 0.0, 1.0, 0.01, 0.62]]);
    cans(it, YELLOW, &[[-0.25, 0.6, 0.1, 0.05, 0.6]]);
    upright(
        it,
        at(-0.25, 1.15, 0.1),
        &[(0.0, 0.04), (0.1, 0.16), (0.1, 0.14)],
        12,
        YELLOW,
    );
    it.pipe(
        &[
            at(-0.25, 1.15, -0.05),
            at(-0.25, 0.9, -0.08),
            at(-0.25, 0.62, -0.08),
        ],
        0.018,
        6,
        SPRAY,
    );
    rings(it, Vec3::Z, (0.12, 0.02), RED, &[[0.25, 0.85, 0.12]]);
    for (sin, cos, _) in turns(5) {
        two_sided(
            it,
            &[
                at(0.25, 0.85, 0.1),
                at(
                    0.25 + sin * 0.17 - cos * 0.04,
                    0.85 + cos * 0.17 + sin * 0.04,
                    0.1,
                ),
                at(
                    0.25 + sin * 0.17 + cos * 0.04,
                    0.85 + cos * 0.17 - sin * 0.04,
                    0.1,
                ),
            ],
            RED,
        );
    }
    boxes(it, GREEN, &[[0.25, 0.6, 0.16, 0.05, 0.34, 0.03]]);
    orbs(it, ORANGE, &[[0.05, 0.65, -0.15, 0.12, 0.08, 0.1]]);
    orbs(it, ORANGE, &[[0.05, 0.71, -0.18, 0.06, 0.06, 0.06]]);
    cans(it, RED, &[[0.35, 0.61, -0.15, 0.05, 0.09]]);
}

/// Two small goals with a ball between them.
pub(crate) fn row_of_little_goals(it: &mut Solid, color: Color) {
    for side in [-1.0_f32, 1.0] {
        rods(
            it,
            0.025,
            color,
            &[
                [-0.6, 0.0, side * 1.5, -0.6, 0.8, side * 1.5],
                [0.6, 0.0, side * 1.5, 0.6, 0.8, side * 1.5],
                [-0.6, 0.8, side * 1.5, 0.6, 0.8, side * 1.5],
                [-0.6, 0.02, side * 2.0, 0.6, 0.02, side * 2.0],
            ],
        );
        rods(
            it,
            0.02,
            color,
            &[
                [0.6, 0.8, side * 1.5, 0.6, 0.02, side * 2.0],
                [-0.6, 0.8, side * 1.5, -0.6, 0.02, side * 2.0],
                [0.6, 0.02, side * 1.5, 0.6, 0.02, side * 2.0],
                [-0.6, 0.02, side * 1.5, -0.6, 0.02, side * 2.0],
            ],
        );
        for line in 0..8_u8 {
            let x = f32::from(line) * 0.16 - 0.56;
            rods(
                it,
                0.005,
                shade(color, 0.8),
                &[[x, 0.8, side * 1.5, x, 0.02, side * 2.0]],
            );
        }
        for line in 1..5_u8 {
            let t = f32::from(line) * 0.2;
            rods(
                it,
                0.005,
                shade(color, 0.8),
                &[[
                    -0.6,
                    0.8 - t * 0.78,
                    side * (1.5 + t * 0.5),
                    0.6,
                    0.8 - t * 0.78,
                    side * (1.5 + t * 0.5),
                ]],
            );
        }
    }
    orbs(it, WHITE, &[[0.15, 0.11, 0.3, 0.22, 0.22, 0.22]]);
    for (way, _) in at_each(7) {
        beads(
            it,
            DARK,
            &[[
                0.15 + way.x * 0.1,
                0.11 + way.y * 0.1,
                0.3 + way.z * 0.1,
                0.06,
                0.06,
                0.06,
            ]],
        );
    }
    for z in [-0.5_f32, 0.8] {
        upright(
            it,
            at(-0.5, 0.0, z),
            &[(0.0, 0.1), (0.02, 0.1), (0.05, 0.05), (0.08, 0.03)],
            10,
            ORANGE,
        );
    }
    settle(it);
}

/// Poles under climbing beans with a way in.
pub(crate) fn tent_of_beans(it: &mut Solid, color: Color) {
    for (sin, cos, number) in turns(9) {
        if number > 0 {
            rods(
                it,
                0.014,
                WOOD,
                &[[sin * 0.95, 0.0, cos * -0.95, -sin * 0.06, 2.15, cos * 0.06]],
            );
            for level in 0..6_u8 {
                let t = f32::from(level) * 0.15 + 0.05;
                let r = 0.95 - t * 0.98;
                stone_as(
                    it,
                    at(sin * r, t * 2.1 + 0.05, -cos * r),
                    at(0.4 - t * 0.15, 0.34, 0.4 - t * 0.15),
                    (number + level, 6, 0.3),
                    shade(color, 0.85 + f32::from((number + level) % 4) * 0.17),
                );
                if (number + level) % 3 == 0 {
                    beads(
                        it,
                        if level % 2 == 0 { RED } else { PINK },
                        &[[
                            sin * (r + 0.2),
                            t * 2.1 + 0.12,
                            -cos * (r + 0.2),
                            0.08,
                            0.08,
                            0.08,
                        ]],
                    );
                    rods(
                        it,
                        0.01,
                        shade(LEAF, 2.0),
                        &[[
                            sin * (r + 0.19),
                            t * 2.1,
                            -cos * (r + 0.19),
                            sin * (r + 0.2),
                            t * 2.1 - 0.17,
                            -cos * (r + 0.2),
                        ]],
                    );
                }
            }
        }
    }
    rings(it, Vec3::Y, (0.07, 0.02), CREAM, &[[0.0, 2.06, 0.0]]);
    cut_at_ground(it);
    settle(it);
}

/// A playhouse with a porch and window boxes.
pub(crate) fn playhouse_with_a_porch(it: &mut Solid, color: Color) {
    boxes(it, shade(WOOD, 0.8), &[[0.0, 0.0, -0.2, 1.8, 0.12, 2.1]]);
    boxes(it, color, &[[0.0, 0.12, 0.2, 1.6, 1.2, 1.2]]);
    gable(it, at(0.0, 1.3, -0.15), (2.0, 0.65, 2.1), shade(RED, 0.8));
    boxes(
        it,
        WHITE,
        &[
            [0.78, 0.12, -1.1, 0.08, 1.2, 0.08],
            [-0.78, 0.12, -1.1, 0.08, 1.2, 0.08],
        ],
    );
    boxes(it, WHITE, &[[-0.35, 0.12, -0.415, 0.5, 0.95, 0.03]]);
    boxes(it, CRUST, &[[-0.35, 0.14, -0.43, 0.42, 0.88, 0.02]]);
    orbs(it, BRASS, &[[-0.2, 0.55, -0.45, 0.05, 0.05, 0.05]]);
    boxes(it, WHITE, &[[0.38, 0.55, -0.415, 0.55, 0.5, 0.03]]);
    boxes(it, PANE, &[[0.38, 0.59, -0.43, 0.47, 0.42, 0.02]]);
    labels(it, WHITE, &[[0.38, 0.8, -0.445, 0.03, 0.42]]);
    boxes(it, WOOD, &[[0.38, 0.42, -0.47, 0.6, 0.1, 0.12]]);
    for (x, _, number) in each(5, 1) {
        beads(
            it,
            gay(number),
            &[[0.38 + x * 0.11, 0.56, -0.47, 0.1, 0.1, 0.1]],
        );
    }
    for side in [-1.0_f32, 1.0] {
        for (x, _, _) in each(3, 1) {
            boxes(
                it,
                WHITE,
                &[[side * 0.52 + x * 0.14, 0.12, -1.1, 0.04, 0.42, 0.03]],
            );
        }
        boxes(it, WHITE, &[[side * 0.52, 0.52, -1.1, 0.5, 0.05, 0.05]]);
    }
    boxes(it, WHITE, &[[-0.35, 1.35, -1.215, 0.5, 0.18, 0.02]]);
    words(it, at(-0.35, 1.44, -1.235), 0.1, "PLAY", BLUE);
}
