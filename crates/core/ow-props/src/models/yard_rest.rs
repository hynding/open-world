//! What people sit and lie on behind their houses.

use super::bits::{
    BLUE, CREAM, DARK, LEAF, ORANGE, PANE, RED, YELLOW, corners, cut_at_ground, each, settle,
    stone, turned, turns, two_sided, upright,
};
use super::fits::{beads, boxes, cans, orbs, rods};
use super::parts::{BARK, PINK, SAGE, crown, leafy};
use super::{IRON, WHITE, WOOD, at};
use crate::glow::FIRE;
use crate::solid::{Color, Solid, shade};
use ow_math::Vec3;
use std::f32::consts::{PI, TAU};

/// A large corner sofa with a low table.
pub(crate) fn corner_sofa_outdoors(it: &mut Solid, color: Color) {
    boxes(
        it,
        shade(WOOD, 0.8),
        &[
            [-0.2, 0.0, 0.75, 2.5, 0.23, 0.85],
            [-1.05, 0.0, -0.3, 0.85, 0.23, 1.25],
        ],
    );
    boxes(
        it,
        shade(WOOD, 0.8),
        &[
            [-0.2, 0.23, 1.13, 2.5, 0.45, 0.09],
            [-1.43, 0.23, 0.1, 0.09, 0.45, 2.0],
        ],
    );
    for (x, _, _) in each(3, 1) {
        it.bevelled(
            at(x * 0.8 - 0.2, 0.33, 0.7),
            at(0.78, 0.2, 0.74),
            0.05,
            color,
        );
        it.bevelled(
            at(x * 0.8 - 0.2, 0.62, 1.0),
            at(0.74, 0.42, 0.18),
            0.06,
            color,
        );
    }
    for z in [0.0_f32, -0.58] {
        it.bevelled(at(-1.0, 0.33, z), at(0.74, 0.2, 0.56), 0.05, color);
        it.bevelled(at(-1.3, 0.62, z), at(0.18, 0.42, 0.54), 0.06, color);
    }
    orbs(
        it,
        BLUE,
        &[
            [0.5, 0.58, 0.78, 0.42, 0.4, 0.18],
            [-0.95, 0.58, 0.78, 0.4, 0.4, 0.2],
        ],
    );
    orbs(it, ORANGE, &[[-1.15, 0.58, -0.3, 0.18, 0.38, 0.4]]);
    boxes(it, WOOD, &[[0.35, 0.3, -0.25, 1.1, 0.05, 0.65]]);
    boxes(
        it,
        shade(WOOD, 0.8),
        &[
            [0.35, 0.0, -0.25, 0.06, 0.3, 0.55],
            [-0.35, 0.0, -0.25, 0.06, 0.3, 0.55],
        ],
    );
    boxes(it, shade(WOOD, 0.8), &[[0.8, 0.0, -0.25, 0.06, 0.3, 0.55]]);
    cans(it, WHITE, &[[0.5, 0.35, -0.25, 0.1, 0.1]]);
    crown(it, at(0.5, 0.53, -0.25), at(0.25, 0.2, 0.25), 3, LEAF);
    cut_at_ground(it);
    settle(it);
}

/// A low table with a fire in its middle.
pub(crate) fn table_with_a_flame(it: &mut Solid, color: Color) {
    it.bevelled(
        at(0.0, 0.24, 0.0),
        at(1.3, 0.46, 0.75),
        0.03,
        shade(color, 0.8),
    );
    boxes(it, color, &[[0.0, 0.47, 0.0, 1.5, 0.06, 0.95]]);
    boxes(it, DARK, &[[0.0, 0.531, 0.0, 0.9, 0.004, 0.26]]);
    for (x, _, number) in each(9, 1) {
        beads(it, PANE, &[[x * 0.1, 0.55, 0.0, 0.08, 0.06, 0.08]]);
        upright(
            it,
            at(x * 0.09, 0.55, 0.0),
            &[
                (0.0, 0.03),
                (0.07, 0.045),
                (0.2 + f32::from(number * 7 % 5) * 0.02, 0.004),
            ],
            5,
            FIRE[usize::from(number % 3)],
        );
    }
    boxes(
        it,
        PANE,
        &[
            [0.0, 0.53, 0.2, 1.05, 0.28, 0.012],
            [0.0, 0.53, -0.2, 1.05, 0.28, 0.012],
        ],
    );
    boxes(
        it,
        PANE,
        &[
            [0.52, 0.53, 0.0, 0.012, 0.28, 0.4],
            [-0.52, 0.53, 0.0, 0.012, 0.28, 0.4],
        ],
    );
    settle(it);
}

/// A bench that goes right round a tree.
pub(crate) fn bench_round_a_tree(it: &mut Solid, color: Color) {
    for number in 0..8_u8 {
        turned(
            it,
            Vec3::ZERO,
            (Vec3::Y, f32::from(number) * TAU / 8.0),
            |it| {
                boxes(
                    it,
                    color,
                    &[
                        [0.0, 0.42, -0.72, 0.6, 0.04, 0.16],
                        [0.0, 0.42, -0.9, 0.74, 0.04, 0.16],
                    ],
                );
                boxes(
                    it,
                    shade(color, 0.9),
                    &[
                        [0.0, 0.62, -0.56, 0.46, 0.12, 0.03],
                        [0.0, 0.8, -0.53, 0.44, 0.12, 0.03],
                    ],
                );
                boxes(
                    it,
                    shade(color, 0.7),
                    &[
                        [0.0, 0.0, -0.95, 0.07, 0.42, 0.06],
                        [0.0, 0.0, -0.58, 0.07, 0.9, 0.05],
                    ],
                );
            },
        );
    }
    upright(
        it,
        at(0.0, 0.0, 0.0),
        &[(0.0, 0.32), (0.3, 0.2), (2.2, 0.16)],
        10,
        shade(BARK, 1.3),
    );
    for (sin, cos, _) in turns(4) {
        rods(
            it,
            0.07,
            shade(BARK, 1.3),
            &[[0.0, 2.0, 0.0, sin * 0.8, 2.9, cos * 0.8]],
        );
    }
    crown(it, at(0.0, 3.3, 0.0), at(2.8, 1.8, 2.7), 11, LEAF);
    leafy(
        it,
        at(0.0, 3.3, 0.0),
        at(2.9, 1.9, 2.8),
        60,
        (0.24, shade(LEAF, 1.5)),
    );
}

/// Two rocking chairs and a small table.
pub(crate) fn pair_of_rockers(it: &mut Solid, color: Color) {
    for side in [-1.0_f32, 1.0] {
        turned(it, at(side * 0.62, 0.0, 0.0), (Vec3::Y, side * 0.2), |it| {
            boxes(it, color, &[[0.0, 0.4, 0.0, 0.54, 0.04, 0.5]]);
            for (x, _, _) in each(6, 1) {
                boxes(
                    it,
                    color,
                    &[[x * 0.09, 0.44, 0.27 + 0.03, 0.06, 0.75, 0.025]],
                );
            }
            boxes(it, color, &[[0.0, 1.14, 0.3, 0.56, 0.1, 0.04]]);
            boxes(
                it,
                color,
                &[
                    [0.29, 0.62, 0.0, 0.07, 0.03, 0.5],
                    [-0.29, 0.62, 0.0, 0.07, 0.03, 0.5],
                ],
            );
            rods(
                it,
                0.022,
                color,
                &[
                    [0.27, 0.06, -0.22, 0.27, 0.62, -0.22],
                    [-0.27, 0.06, -0.22, -0.27, 0.62, -0.22],
                    [0.27, 0.06, 0.24, 0.27, 1.1, 0.3],
                    [-0.27, 0.06, 0.24, -0.27, 1.1, 0.3],
                ],
            );
            for s in [-0.27_f32, 0.27] {
                it.pipe(
                    &[
                        at(s, 0.09, -0.45),
                        at(s, 0.03, -0.2),
                        at(s, 0.03, 0.2),
                        at(s, 0.1, 0.5),
                    ],
                    0.02,
                    6,
                    color,
                );
            }
        });
    }
    cans(it, shade(color, 0.9), &[[0.0, 0.44, -0.1, 0.2, 0.03]]);
    cans(it, shade(color, 0.9), &[[0.0, 0.0, -0.1, 0.03, 0.44]]);
    cans(it, shade(color, 0.9), &[[0.0, 0.0, -0.1, 0.14, 0.03]]);
    cans(it, YELLOW, &[[0.05, 0.47, -0.1, 0.035, 0.12]]);
}

/// A chair of cloth that hangs on a frame.
pub(crate) fn hanging_chair_on_a_frame(it: &mut Solid, color: Color) {
    it.pipe(
        &[
            at(0.0, 0.04, 0.9),
            at(0.0, 1.2, 0.85),
            at(0.0, 2.0, 0.5),
            at(0.0, 2.1, 0.0),
        ],
        0.03,
        6,
        IRON,
    );
    for (sin, cos, _) in turns(4) {
        let (s, k) = ((sin + cos) * 0.72, (cos - sin) * 0.72);
        rods(it, 0.025, IRON, &[[0.0, 0.03, 0.1, s, 0.03, k + 0.1]]);
    }
    boxes(it, WOOD, &[[0.0, 1.55, 0.0, 0.9, 0.05, 0.05]]);
    rods(
        it,
        0.01,
        CREAM,
        &[
            [0.0, 2.1, 0.0, -0.42, 1.6, 0.0],
            [0.0, 2.1, 0.0, 0.42, 1.6, 0.0],
        ],
    );
    two_sided(
        it,
        &[
            at(-0.42, 1.56, 0.0),
            at(0.42, 1.56, 0.0),
            at(0.4, 1.0, 0.18),
            at(-0.4, 1.0, 0.18),
        ],
        color,
    );
    two_sided(
        it,
        &[
            at(-0.4, 1.0, 0.18),
            at(0.4, 1.0, 0.18),
            at(0.36, 0.55, 0.05),
            at(-0.36, 0.55, 0.05),
        ],
        shade(color, 0.9),
    );
    two_sided(
        it,
        &[
            at(-0.36, 0.55, 0.05),
            at(0.36, 0.55, 0.05),
            at(0.38, 0.6, -0.35),
            at(-0.38, 0.6, -0.35),
        ],
        color,
    );
    two_sided(
        it,
        &[
            at(-0.42, 1.56, 0.0),
            at(-0.4, 1.0, 0.18),
            at(-0.36, 0.55, 0.05),
            at(-0.38, 0.6, -0.35),
        ],
        shade(color, 0.85),
    );
    two_sided(
        it,
        &[
            at(0.42, 1.56, 0.0),
            at(0.4, 1.0, 0.18),
            at(0.36, 0.55, 0.05),
            at(0.38, 0.6, -0.35),
        ],
        shade(color, 0.85),
    );
    orbs(it, RED, &[[0.0, 0.8, 0.05, 0.4, 0.36, 0.18]]);
    settle(it);
}

/// A wide bed that hangs from a wooden frame.
pub(crate) fn bed_that_swings(it: &mut Solid, color: Color) {
    boxes(
        it,
        shade(WOOD, 0.7),
        &[
            [1.15, 0.0, 0.6, 0.12, 2.2, 0.12],
            [-1.15, 0.0, 0.6, 0.12, 2.2, 0.12],
            [1.15, 0.0, -0.6, 0.12, 2.2, 0.12],
            [-1.15, 0.0, -0.6, 0.12, 2.2, 0.12],
        ],
    );
    boxes(
        it,
        shade(WOOD, 0.7),
        &[
            [0.0, 2.2, 0.6, 2.6, 0.14, 0.14],
            [0.0, 2.2, -0.6, 2.6, 0.14, 0.14],
        ],
    );
    boxes(
        it,
        shade(WOOD, 0.7),
        &[
            [1.15, 2.2, 0.0, 0.14, 0.14, 1.3],
            [-1.15, 2.2, 0.0, 0.14, 0.14, 1.3],
        ],
    );
    rods(
        it,
        0.014,
        shade(CREAM, 0.7),
        &[
            [0.92, 0.45, 0.4, 1.0, 2.2, 0.6],
            [-0.92, 0.45, 0.4, -1.0, 2.2, 0.6],
            [0.92, 0.45, -0.4, 1.0, 2.2, -0.6],
            [-0.92, 0.45, -0.4, -1.0, 2.2, -0.6],
        ],
    );
    boxes(it, WOOD, &[[0.0, 0.38, 0.0, 1.95, 0.1, 0.95]]);
    it.bevelled(at(0.0, 0.57, 0.0), at(1.85, 0.2, 0.88), 0.06, color);
    for (x, tone) in [(-0.6_f32, BLUE), (-0.2, CREAM), (0.25, SAGE), (0.65, BLUE)] {
        orbs(it, tone, &[[x, 0.82, 0.3, 0.42, 0.36, 0.18]]);
    }
    two_sided(
        it,
        &[
            at(-1.2, 2.36, -0.65),
            at(1.2, 2.36, -0.65),
            at(1.2, 2.36, 0.65),
            at(-1.2, 2.36, 0.65),
        ],
        shade(color, 0.95),
    );
    for (x, z) in corners(1.1, 0.66) {
        two_sided(
            it,
            &[
                at(x - 0.14, 2.34, z),
                at(x + 0.12, 2.34, z),
                at(x + 0.06, 0.4, z),
                at(x - 0.06, 0.4, z),
            ],
            shade(color, 0.95),
        );
    }
}

/// A small iron table with two folding chairs.
pub(crate) fn cafe_pair(it: &mut Solid, color: Color) {
    cans(it, color, &[[0.0, 0.7, 0.0, 0.32, 0.025]]);
    rods(
        it,
        0.014,
        color,
        &[
            [0.05, 0.7, 0.05, 0.26, 0.0, 0.26],
            [-0.05, 0.7, 0.05, -0.26, 0.0, 0.26],
            [0.05, 0.7, -0.05, 0.26, 0.0, -0.26],
            [-0.05, 0.7, -0.05, -0.26, 0.0, -0.26],
        ],
    );
    for side in [-1.0_f32, 1.0] {
        rods(
            it,
            0.012,
            color,
            &[
                [side * 0.4, 0.45, 0.18, side * 0.8, 0.0, 0.18],
                [side * 0.4, 0.45, -0.18, side * 0.8, 0.0, -0.18],
                [side * 0.78, 0.45, 0.18, side * 0.45, 0.0, 0.18],
                [side * 0.78, 0.45, -0.18, side * 0.45, 0.0, -0.18],
                [side * 0.8, 0.45, 0.18, side * 0.92, 0.9, 0.18],
                [side * 0.8, 0.45, -0.18, side * 0.92, 0.9, -0.18],
            ],
        );
        for bar in 0..5_u8 {
            boxes(
                it,
                shade(color, 1.2),
                &[[
                    side * (0.42 + f32::from(bar) * 0.09),
                    0.45,
                    0.0,
                    0.07,
                    0.016,
                    0.4,
                ]],
            );
        }
        boxes(
            it,
            shade(color, 1.2),
            &[
                [side * 0.87, 0.68, 0.0, 0.02, 0.07, 0.4],
                [side * 0.91, 0.82, 0.0, 0.02, 0.07, 0.4],
            ],
        );
    }
    cans(
        it,
        WHITE,
        &[
            [-0.1, 0.725, 0.08, 0.045, 0.06],
            [0.12, 0.725, -0.06, 0.045, 0.06],
        ],
    );
    cans(it, PANE, &[[0.02, 0.725, 0.15, 0.04, 0.14]]);
    orbs(it, PINK, &[[0.02, 0.93, 0.15, 0.12, 0.1, 0.12]]);
    settle(it);
}

/// A round seat of stone round a fire bowl.
pub(crate) fn sunken_seats(it: &mut Solid, color: Color) {
    for number in 0..9_u8 {
        let a = f32::from(number) * 0.56 - 2.24;
        turned(it, Vec3::ZERO, (Vec3::Y, a + PI), |it| {
            boxes(it, color, &[[0.0, 0.0, -1.6, 1.0, 0.42, 0.55]]);
            it.bevelled(
                at(0.0, 0.47, -1.58),
                at(0.94, 0.1, 0.5),
                0.03,
                if number % 2 == 0 { ORANGE } else { CREAM },
            );
            boxes(
                it,
                shade(color, 0.85),
                &[[0.0, 0.0, -1.94, 1.15, 0.8, 0.18]],
            );
        });
    }
    upright(
        it,
        at(0.0, 0.0, 0.0),
        &[
            (0.0, 0.25),
            (0.1, 0.2),
            (0.2, 0.45),
            (0.36, 0.55),
            (0.36, 0.48),
            (0.25, 0.3),
        ],
        18,
        IRON,
    );
    for (sin, cos, number) in turns(5) {
        stone(
            it,
            at(sin * 0.2, 0.34, cos * 0.2),
            at(0.18, 0.14, 0.18),
            number,
            shade(DARK, 4.0),
        );
    }
    settle(it);
}

/// A wide net to lie on over a wooden frame.
pub(crate) fn lounge_net_in_a_frame(it: &mut Solid, color: Color) {
    boxes(
        it,
        shade(WOOD, 0.8),
        &[
            [0.0, 0.25, 1.05, 2.3, 0.16, 0.14],
            [0.0, 0.25, -1.05, 2.3, 0.16, 0.14],
        ],
    );
    boxes(
        it,
        shade(WOOD, 0.8),
        &[
            [1.1, 0.25, 0.0, 0.14, 0.16, 2.0],
            [-1.1, 0.25, 0.0, 0.14, 0.16, 2.0],
        ],
    );
    boxes(
        it,
        shade(WOOD, 0.8),
        &[
            [1.1, 0.0, 1.05, 0.16, 0.25, 0.16],
            [-1.1, 0.0, 1.05, 0.16, 0.25, 0.16],
            [1.1, 0.0, -1.05, 0.16, 0.25, 0.16],
            [-1.1, 0.0, -1.05, 0.16, 0.25, 0.16],
        ],
    );
    for line in 0..14_u8 {
        let v = f32::from(line) * 0.15 - 0.975;
        rods(
            it,
            0.008,
            color,
            &[
                [v, 0.38, -1.0, v, 0.33, 0.0],
                [v, 0.33, 0.0, v, 0.38, 1.0],
                [-1.05, 0.38, v, 0.0, 0.33, v],
                [0.0, 0.33, v, 1.05, 0.38, v],
            ],
        );
    }
    orbs(it, RED, &[[-0.6, 0.46, 0.7, 0.5, 0.16, 0.34]]);
    orbs(it, BLUE, &[[0.1, 0.46, 0.74, 0.46, 0.16, 0.32]]);
}
