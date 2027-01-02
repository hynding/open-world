//! Pieces of a playground that no earlier set holds.

use super::bits::{
    BLUE, BRASS, CONCRETE, CREAM, DARK, GREEN, PANE, RED, SAND, YELLOW, at_each, each, gay, settle,
    turns, two_sided, upright,
};
use super::fits::{beads, boxes, cans, orbs, rings, rods};
use super::{STEEL, WHITE, WOOD, at};
use crate::solid::{Color, Solid, shade};
use ow_math::Vec3;

/// A wide round swing of net for lying in.
pub(crate) fn basket_swing(it: &mut Solid, color: Color) {
    for side in [-1.0_f32, 1.0] {
        rods(
            it,
            0.05,
            color,
            &[
                [side * 1.5, 2.4, 0.0, side * 1.75, 0.0, 0.95],
                [side * 1.5, 2.4, -0.0, side * 1.75, 0.0, -0.95],
            ],
        );
    }
    rods(it, 0.06, color, &[[-1.5, 2.4, 0.0, 1.5, 2.4, 0.0]]);
    rings(it, Vec3::Y, (0.58, 0.05), RED, &[[0.0, 0.5, 0.0]]);
    for (a, _, _) in each(6, 1) {
        let half = (0.33 - (a * 0.19).powi(2)).max(0.0).sqrt();
        rods(
            it,
            0.01,
            DARK,
            &[
                [a * 0.19, 0.47, -half, a * 0.19, 0.47, half],
                [-half, 0.47, a * 0.19, half, 0.47, a * 0.19],
            ],
        );
    }
    rods(
        it,
        0.012,
        STEEL,
        &[
            [0.5, 2.38, 0.0, 0.42, 0.5, 0.4],
            [-0.5, 2.38, 0.0, -0.42, 0.5, 0.4],
            [0.5, 2.38, -0.0, 0.42, 0.5, -0.4],
            [-0.5, 2.38, -0.0, -0.42, 0.5, -0.4],
        ],
    );
    settle(it);
}

/// A wooden ship to climb, with a mast and a slide.
pub(crate) fn ship_to_climb(it: &mut Solid, color: Color) {
    it.plate(
        at(0.0, 0.9, 0.72),
        &[
            (-1.9, 0.5),
            (-1.6, -0.8),
            (1.4, -0.8),
            (2.1, 0.75),
            (1.3, 0.35),
            (-1.0, 0.25),
        ],
        0.08,
        (color, shade(color, 0.8)),
    );
    it.plate(
        at(0.0, 0.9, -0.72),
        &[
            (-1.9, 0.5),
            (-1.6, -0.8),
            (1.4, -0.8),
            (2.1, 0.75),
            (1.3, 0.35),
            (-1.0, 0.25),
        ],
        0.08,
        (color, shade(color, 0.8)),
    );
    boxes(it, shade(color, 1.3), &[[0.0, 0.7, 0.0, 3.0, 0.06, 1.4]]);
    boxes(it, shade(color, 1.3), &[[-1.3, 1.15, 0.0, 1.0, 0.06, 1.4]]);
    for (x, _, _) in each(4, 1) {
        for z in [-0.765_f32, 0.765] {
            it.turned(
                (at(x * 0.7, 0.75, z), at(0.0, 0.0, z)),
                &[(0.0, 0.14), (0.01, 0.14)],
                12,
                YELLOW,
            );
            it.turned(
                (at(x * 0.7, 0.75, z * 1.014), at(0.0, 0.0, z)),
                &[(0.0, 0.1), (0.01, 0.1)],
                12,
                PANE,
            );
        }
    }
    cans(it, WOOD, &[[0.1, 0.7, 0.0, 0.07, 3.1]]);
    two_sided(
        it,
        &[
            at(-0.7, 3.3, 0.0),
            at(0.9, 3.3, 0.0),
            at(1.1, 2.0, -0.2),
            at(-0.9, 2.0, -0.2),
        ],
        WHITE,
    );
    two_sided(
        it,
        &[at(0.1, 3.8, 0.0), at(0.7, 3.65, 0.0), at(0.1, 3.5, 0.0)],
        RED,
    );
    cans(it, WOOD, &[[0.1, 3.2, 0.0, 0.16, 0.2]]);
    two_sided(
        it,
        &[
            at(-1.7, 1.25, -0.35),
            at(-1.7, 1.25, 0.35),
            at(-3.1, 0.1, 0.35),
            at(-3.1, 0.1, -0.35),
        ],
        YELLOW,
    );
    for side in [-1.0_f32, 1.0] {
        rods(
            it,
            0.05,
            YELLOW,
            &[[-1.7, 1.35, side * 0.38, -3.1, 0.2, side * 0.38]],
        );
    }
    rings(it, Vec3::X, (0.28, 0.035), BRASS, &[[-1.2, 1.75, 0.0]]);
    cans(it, WOOD, &[[-1.2, 1.2, 0.0, 0.03, 0.55]]);
    for (x, y, _) in each(4, 2) {
        rods(
            it,
            0.01,
            CREAM,
            &[[0.4 + x * 0.12, 0.75, -0.9, 0.1 + x * 0.03, 2.6, -0.1]],
        );
        rods(
            it,
            0.01,
            CREAM,
            &[[
                0.1,
                1.5 + y * 0.5,
                -0.55 + y * 0.2,
                0.7,
                1.3 + y * 0.5,
                -0.6 + y * 0.2,
            ]],
        );
    }
    settle(it);
}

/// Coloured pipes that sound when they are struck.
pub(crate) fn pipes_that_sing(it: &mut Solid, color: Color) {
    cans(
        it,
        WOOD,
        &[[1.0, 0.0, 0.0, 0.06, 1.9], [-1.0, 0.0, 0.0, 0.06, 1.9]],
    );
    rods(
        it,
        0.03,
        WOOD,
        &[
            [-1.0, 1.75, 0.0, 1.0, 1.75, 0.0],
            [-1.0, 1.75, -0.0, 1.0, 1.75, -0.0],
        ],
    );
    for (x, _, number) in each(8, 1) {
        let long = 1.3 - f32::from(number) * 0.1;
        upright(
            it,
            at(x * 0.22, 1.68 - long, 0.0),
            &[(0.0, 0.06), (long, 0.06)],
            9,
            if number == 0 { color } else { gay(number) },
        );
        rods(
            it,
            0.006,
            DARK,
            &[[x * 0.22, 1.68, 0.0, x * 0.22, 1.76, 0.0]],
        );
    }
    rods(it, 0.012, WOOD, &[[1.08, 1.0, -0.05, 1.14, 0.6, -0.09]]);
    orbs(it, RED, &[[1.15, 0.58, -0.09, 0.1, 0.1, 0.1]]);
}

/// Two horns that carry a whisper across a lawn.
pub(crate) fn tube_to_talk_through(it: &mut Solid, color: Color) {
    for side in [-1.0_f32, 1.0] {
        it.pipe(
            &[
                at(side * 1.2, 0.0, 0.0),
                at(side * 1.2, 0.7, 0.0),
                at(side * 1.2, 1.0, -0.08),
                at(side * 1.2, 1.1, -0.2),
            ],
            0.05,
            6,
            color,
        );
        it.turned(
            (at(side * 1.2, 1.1, -0.18), at(0.0, 0.15, -1.0)),
            &[
                (0.0, 0.05),
                (0.14, 0.09),
                (0.24, 0.18),
                (0.24, 0.15),
                (0.05, 0.03),
            ],
            14,
            if side < 0.0 { color } else { GREEN },
        );
    }
    boxes(it, CONCRETE, &[[0.0, 0.0, 0.0, 2.6, 0.04, 0.25]]);
}

/// A hand pump with a run of water to play in.
pub(crate) fn pump_and_water_run(it: &mut Solid, color: Color) {
    cans(it, color, &[[1.4, 0.0, 0.1, 0.09, 1.0]]);
    orbs(it, color, &[[1.4, 1.0, 0.1, 0.2, 0.14, 0.2]]);
    it.pipe(
        &[at(1.4, 0.8, 0.1), at(1.2, 0.8, 0.1), at(1.1, 0.68, 0.1)],
        0.04,
        6,
        color,
    );
    it.pipe(
        &[at(1.42, 1.02, 0.1), at(1.62, 1.1, 0.1), at(1.85, 0.7, 0.1)],
        0.03,
        6,
        RED,
    );
    for (x, y, z, turn) in [
        (0.7_f32, 0.42_f32, 0.1_f32, 0.12_f32),
        (-0.45, 0.24, 0.0, -0.18),
    ] {
        it.placed(
            at(x, y, z),
            ow_math::Quat::from_axis_angle(Vec3::Y, turn),
            |it| {
                boxes(
                    it,
                    WOOD,
                    &[
                        [0.0, 0.0, 0.17, 1.3, 0.16, 0.05],
                        [0.0, 0.0, -0.17, 1.3, 0.16, 0.05],
                    ],
                );
                boxes(it, WOOD, &[[0.0, -0.03, 0.0, 1.3, 0.04, 0.36]]);
                boxes(it, BLUE, &[[0.0, 0.05, 0.0, 1.3, 0.03, 0.3]]);
            },
        );
    }
    for (x, high) in [(1.2_f32, 0.38_f32), (0.2, 0.38), (-0.05, 0.2), (-1.0, 0.2)] {
        boxes(
            it,
            shade(WOOD, 0.8),
            &[
                [x, 0.0, 0.17, 0.1, high, 0.1],
                [x, 0.0, -0.17, 0.1, high, 0.1],
            ],
        );
    }
    upright(
        it,
        at(-1.6, 0.0, 0.0),
        &[(0.0, 0.7), (0.1, 0.62), (0.1, 0.5), (0.05, 0.4)],
        14,
        SAND,
    );
    upright(
        it,
        at(-1.6, 0.05, 0.0),
        &[(0.0, 0.45), (0.03, 0.44)],
        14,
        BLUE,
    );
    two_sided(
        it,
        &[
            at(-0.45, 0.28, -0.16),
            at(-0.45, 0.28, 0.16),
            at(-0.45, 0.5, 0.16),
            at(-0.45, 0.5, -0.16),
        ],
        RED,
    );
    orbs(it, YELLOW, &[[-1.6, 0.12, 0.1, 0.12, 0.08, 0.2]]);
    settle(it);
}

/// A stone tortoise as large as a table.
pub(crate) fn tortoise_to_climb(it: &mut Solid, color: Color) {
    upright(
        it,
        at(0.0, 0.12, 0.0),
        &[
            (0.0, 0.72),
            (0.18, 0.7),
            (0.42, 0.5),
            (0.58, 0.22),
            (0.6, 0.03),
        ],
        14,
        color,
    );
    for (way, _) in at_each(20) {
        if way.y > 0.25 {
            beads(
                it,
                shade(color, 1.3),
                &[[
                    way.x * 0.66,
                    0.14 + way.y * 0.46,
                    way.z * 0.66,
                    0.24,
                    0.06,
                    0.24,
                ]],
            );
        }
    }
    upright(
        it,
        at(0.0, 0.06, 0.0),
        &[(0.0, 0.6), (0.1, 0.68)],
        14,
        shade(CREAM, 0.8),
    );
    orbs(
        it,
        shade(color, 0.8),
        &[
            [0.52, 0.1, 0.5, 0.3, 0.2, 0.34],
            [-0.52, 0.1, 0.5, 0.3, 0.2, 0.34],
            [0.52, 0.1, -0.5, 0.3, 0.2, 0.34],
            [-0.52, 0.1, -0.5, 0.3, 0.2, 0.34],
        ],
    );
    orbs(it, shade(color, 0.8), &[[0.0, 0.36, -0.85, 0.32, 0.3, 0.4]]);
    orbs(
        it,
        DARK,
        &[
            [0.1, 0.43, -1.0, 0.05, 0.06, 0.05],
            [-0.1, 0.43, -1.0, 0.05, 0.06, 0.05],
        ],
    );
    upright(
        it,
        at(0.0, 0.15, 0.65),
        &[(0.0, 0.1), (0.1, 0.02)],
        7,
        shade(color, 0.8),
    );
}

/// Spring mushrooms to hop across.
pub(crate) fn mushrooms_to_hop_on(it: &mut Solid, color: Color) {
    for (number, x, z, high) in [
        (0_u8, -1.1_f32, 0.2_f32, 0.25_f32),
        (1, -0.55, -0.15, 0.4),
        (2, 0.0, 0.2, 0.55),
        (3, 0.55, -0.1, 0.4),
        (4, 1.1, 0.25, 0.25),
    ] {
        cans(it, CREAM, &[[x, 0.0, z, 0.1, high]]);
        upright(
            it,
            at(x, high, z),
            &[
                (0.0, 0.24),
                (0.04, 0.28),
                (0.12, 0.24),
                (0.17, 0.12),
                (0.18, 0.02),
            ],
            14,
            if number % 2 == 0 { color } else { YELLOW },
        );
        for (sin, cos, _) in turns(5) {
            beads(
                it,
                WHITE,
                &[[
                    x + sin * 0.17,
                    high + 0.145,
                    z + cos * 0.17,
                    0.07,
                    0.03,
                    0.07,
                ]],
            );
        }
    }
}

/// A rocket of bars to climb up inside.
pub(crate) fn rocket_to_climb(it: &mut Solid, color: Color) {
    for (sin, cos, number) in turns(8) {
        it.pipe(
            &[
                at(sin * 0.75, 0.0, cos * 0.75),
                at(sin * 0.95, 1.0, cos * 0.95),
                at(sin * 0.85, 2.2, cos * 0.85),
                at(sin * 0.5, 3.2, cos * 0.5),
                at(0.0, 4.0, 0.0),
            ],
            0.03,
            6,
            if number % 2 == 0 { color } else { RED },
        );
    }
    for (y, r) in [
        (0.95_f32, 0.95_f32),
        (1.6, 0.92),
        (2.2, 0.85),
        (2.75, 0.69),
        (3.2, 0.5),
    ] {
        rings(it, Vec3::Y, (r, 0.025), BLUE, &[[0.0, y, 0.0]]);
    }
    for (sin, cos, _) in turns(4) {
        two_sided(
            it,
            &[
                at(sin * 0.85, 0.8, cos * 0.85),
                at(sin * 1.4, 0.0, cos * 1.4),
                at(sin * 1.15, 0.0, cos * 1.15),
                at(sin * 0.78, 0.2, cos * 0.78),
            ],
            RED,
        );
    }
    cans(it, YELLOW, &[[0.0, 1.55, 0.0, 0.9, 0.05]]);
    upright(
        it,
        at(0.0, 3.9, 0.0),
        &[(0.0, 0.14), (0.3, 0.05), (0.6, 0.01)],
        10,
        RED,
    );
    settle(it);
}

/// Three bright sails that shade a play yard.
pub(crate) fn sails_over_the_sand(it: &mut Solid, color: Color) {
    cans(
        it,
        STEEL,
        &[[1.9, 0.0, -1.5, 0.07, 3.1], [-1.9, 0.0, -1.5, 0.07, 3.1]],
    );
    cans(
        it,
        STEEL,
        &[[1.9, 0.0, 1.5, 0.07, 2.5], [-1.9, 0.0, 1.5, 0.07, 2.5]],
    );
    cans(it, STEEL, &[[0.0, 0.0, 1.9, 0.07, 3.3]]);
    two_sided(
        it,
        &[
            at(1.9, 3.05, -1.5),
            at(-1.9, 3.05, -1.5),
            at(-0.3, 2.75, -0.1),
            at(0.3, 2.75, -0.1),
        ],
        color,
    );
    two_sided(
        it,
        &[at(1.9, 2.95, -1.5), at(1.9, 2.45, 1.5), at(0.5, 2.55, 0.6)],
        BLUE,
    );
    two_sided(
        it,
        &[
            at(-1.9, 2.9, -1.5),
            at(-1.9, 2.45, 1.5),
            at(-0.5, 2.55, 0.6),
        ],
        RED,
    );
    two_sided(
        it,
        &[
            at(1.9, 2.4, 1.5),
            at(0.0, 3.25, 1.9),
            at(-1.9, 2.4, 1.5),
            at(0.0, 2.6, 0.5),
        ],
        color,
    );
}
