//! More that lies on a beach.

use super::bits::{
    BLUE, BRASS, CREAM, DARK, GREEN, LEAF, ORANGE, PANE, SAND, YELLOW, board_outline,
    cut_at_ground, each, fan, limb, settle, turned, turns, two_sided, upright,
};
use super::fits::{beads, boxes, cans, labels, orbs, rings, rods, wheels};
use super::parts::{PINK, star, strewn, words};
use super::{IRON, STEEL, WHITE, WOOD, at};
use crate::glow::GLOW;
use crate::solid::{Color, Solid, shade};
use ow_math::Vec3;
use std::f32::consts::{FRAC_PI_2, TAU};

/// A mermaid built of sand with shells.
pub(crate) fn mermaid_of_sand(it: &mut Solid, color: Color) {
    upright(
        it,
        at(0.0, 0.0, 0.0),
        &[(0.0, 1.1), (0.06, 0.95), (0.1, 0.7)],
        12,
        shade(color, 0.95),
    );
    orbs(
        it,
        color,
        &[
            [0.0, 0.22, -0.55, 0.5, 0.4, 0.7],
            [0.0, 0.28, -1.0, 0.32, 0.32, 0.36],
        ],
    );
    limb(
        it,
        [at(0.0, 0.2, -0.3), at(0.14, 0.18, 0.5), at(0.02, 0.14, 1.1)],
        (0.25, 0.21, 0.08),
        shade(color, 1.05),
    );
    orbs(it, shade(color, 1.05), &[[0.22, 0.13, 1.28, 0.3, 0.1, 0.5]]);
    orbs(
        it,
        shade(color, 1.05),
        &[[-0.16, 0.13, 1.28, 0.3, 0.1, 0.5]],
    );
    for side in [-1.0_f32, 1.0] {
        rods(
            it,
            0.06,
            color,
            &[
                [side * 0.24, 0.28, -0.7, side * 0.5, 0.15, -0.45],
                [side * 0.5, 0.15, -0.45, side * 0.4, 0.13, -0.1],
            ],
        );
    }
    for (a, b, n) in each(5, 6) {
        if n % 2 == 0 {
            beads(
                it,
                shade(color, 0.8),
                &[[
                    0.06 + a * 0.075,
                    0.42 - a.abs() * 0.05 - b.abs() * 0.02,
                    0.15 + b * 0.12,
                    0.07,
                    0.03,
                    0.08,
                ]],
            );
        }
    }
    for number in 0..11_u8 {
        let a = f32::from(number) * 0.3 - 1.5;
        let (sin, cos) = a.sin_cos();
        rods(
            it,
            0.045,
            shade(color, 0.8 + f32::from(number % 2) * 0.1),
            &[
                [
                    sin * 0.08,
                    0.38,
                    -1.02 - cos * 0.08,
                    sin * 0.3,
                    0.2,
                    -1.08 - cos * 0.26,
                ],
                [
                    sin * 0.3,
                    0.2,
                    -1.08 - cos * 0.26,
                    sin * 0.6,
                    0.08,
                    -1.02 - cos * 0.5,
                ],
            ],
        );
    }
    for side in [-1.0_f32, 1.0] {
        boxes(
            it,
            shade(color, 0.6),
            &[[side * 0.07, 0.435, -0.98, 0.07, 0.008, 0.012]],
        );
        orbs(it, CREAM, &[[side * 0.12, 0.41, -0.62, 0.14, 0.08, 0.14]]);
    }
    boxes(
        it,
        shade(color, 0.65),
        &[[0.0, 0.435, -0.88, 0.09, 0.008, 0.014]],
    );
    turned(it, at(0.16, 0.4, -1.12), (Vec3::X, FRAC_PI_2), |it| {
        star(it, Vec3::ZERO, 0.08, PINK);
    });
    cut_at_ground(it);
    settle(it);
}

/// A red beach quad with a board on a rack.
pub(crate) fn quad_of_the_lifeguards(it: &mut Solid, color: Color) {
    wheels(
        it,
        (0.3, 0.24),
        STEEL,
        &[
            [0.48, 0.3, -0.62],
            [-0.48, 0.3, -0.62],
            [0.48, 0.3, 0.62],
            [-0.48, 0.3, 0.62],
        ],
    );
    it.bevelled(at(0.0, 0.62, 0.0), at(0.5, 0.3, 1.5), 0.08, color);
    boxes(
        it,
        color,
        &[
            [0.45, 0.62, -0.62, 0.34, 0.05, 0.62],
            [-0.45, 0.62, -0.62, 0.34, 0.05, 0.62],
            [0.45, 0.62, 0.62, 0.34, 0.05, 0.62],
            [-0.45, 0.62, 0.62, 0.34, 0.05, 0.62],
        ],
    );
    it.bevelled(at(0.0, 0.84, 0.3), at(0.34, 0.14, 0.75), 0.05, DARK);
    rods(it, 0.03, IRON, &[[0.0, 0.8, -0.45, 0.0, 1.1, -0.3]]);
    rods(it, 0.025, IRON, &[[-0.38, 1.12, -0.26, 0.38, 1.12, -0.26]]);
    orbs(
        it,
        GLOW,
        &[
            [0.16, 0.66, -0.78, 0.12, 0.1, 0.05],
            [-0.16, 0.66, -0.78, 0.12, 0.1, 0.05],
        ],
    );
    boxes(
        it,
        IRON,
        &[
            [0.0, 0.72, -0.68, 0.6, 0.03, 0.45],
            [0.0, 0.75, 0.8, 0.7, 0.03, 0.5],
        ],
    );
    turned(it, at(0.52, 1.0, 0.1), (Vec3::X, 1.5), |it| {
        fan(it, Vec3::ZERO, &board_outline(2.1, 0.5), 0.07, YELLOW);
    });
    rods(
        it,
        0.02,
        IRON,
        &[
            [0.3, 0.75, 0.8, 0.55, 0.98, 0.7],
            [0.3, 0.75, -0.8, 0.55, 0.98, -0.7],
        ],
    );
    orbs(it, ORANGE, &[[0.0, 0.9, 0.85, 0.35, 0.2, 0.3]]);
    labels(it, WHITE, &[[0.46, 0.674, -0.94, 0.2, 0.04]]);
    settle(it);
}

/// The boards and the sign of a surf school.
pub(crate) fn boards_and_a_chalk_sign(it: &mut Solid, color: Color) {
    boxes(
        it,
        WOOD,
        &[
            [1.3, 0.0, 0.3, 0.08, 1.2, 0.08],
            [-1.3, 0.0, 0.3, 0.08, 1.2, 0.08],
        ],
    );
    boxes(
        it,
        WOOD,
        &[
            [0.0, 0.9, 0.3, 2.7, 0.07, 0.07],
            [0.0, 0.9, -0.3, 2.7, 0.07, 0.07],
        ],
    );
    for (x, _, number) in each(5, 1) {
        let tone = [color, YELLOW, WHITE, PINK, GREEN][usize::from(number)];
        turned(it, at(x * 0.48, 1.17, 0.12), (Vec3::X, 1.45), |it| {
            fan(it, Vec3::ZERO, &board_outline(2.3, 0.44), 0.07, tone);
            boxes(it, DARK, &[[0.0, -0.045, 0.0, 0.03, 0.09, 1.8]]);
        });
    }
    two_sided(
        it,
        &[
            at(0.35, 0.0, -1.0),
            at(0.95, 0.0, -1.0),
            at(0.9, 1.0, -0.8),
            at(0.4, 1.0, -0.8),
        ],
        shade(WOOD, 0.7),
    );
    two_sided(
        it,
        &[
            at(0.35, 0.0, -0.55),
            at(0.95, 0.0, -0.55),
            at(0.9, 1.0, -0.78),
            at(0.4, 1.0, -0.78),
        ],
        shade(WOOD, 0.7),
    );
    turned(it, at(0.65, 0.5, -0.91), (Vec3::X, 0.2), |it| {
        labels(it, DARK, &[[0.0, 0.02, -0.01, 0.46, 0.8]]);
        words(it, at(0.0, 0.25, -0.02), 0.14, "SURF", WHITE);
        words(it, at(0.0, 0.02, -0.02), 0.1, "10 AM", YELLOW);
        it.pipe(
            &[
                at(0.18, -0.2, -0.02),
                at(0.06, -0.14, -0.02),
                at(-0.05, -0.22, -0.02),
                at(-0.18, -0.15, -0.02),
            ],
            0.008,
            6,
            BLUE,
        );
    });
    settle(it);
}

/// A metal detector, a small spade and a find.
pub(crate) fn finder_of_lost_coins(it: &mut Solid, color: Color) {
    rings(it, Vec3::Y, (0.14, 0.02), color, &[[0.0, 0.03, -0.5]]);
    cans(it, color, &[[0.0, 0.02, -0.5, 0.05, 0.03]]);
    rods(it, 0.014, STEEL, &[[0.0, 0.04, -0.48, 0.0, 0.75, 0.35]]);
    it.pipe(
        &[at(0.0, 0.75, 0.35), at(0.0, 0.85, 0.45), at(0.0, 0.78, 0.6)],
        0.016,
        6,
        color,
    );
    boxes(it, color, &[[0.0, 0.62, 0.2, 0.1, 0.1, 0.14]]);
    boxes(it, GREEN, &[[0.0, 0.7, 0.13, 0.07, 0.03, 0.005]]);
    two_sided(
        it,
        &[
            at(0.32, 0.02, 0.2),
            at(0.48, 0.02, 0.2),
            at(0.46, 0.03, -0.02),
            at(0.4, 0.03, -0.08),
            at(0.34, 0.03, -0.02),
        ],
        STEEL,
    );
    rods(it, 0.014, WOOD, &[[0.4, 0.03, 0.2, 0.4, 0.06, 0.6]]);
    upright(
        it,
        at(-0.32, 0.0, -0.35),
        &[(0.0, 0.18), (0.08, 0.08), (0.1, 0.01)],
        9,
        shade(SAND, 0.9),
    );
    for number in 0..4_u8 {
        let (a, b) = strewn(number);
        cans(
            it,
            BRASS,
            &[[
                -0.3 + a * 0.16 - 0.08,
                0.09,
                -0.38 + b * 0.12 - 0.06,
                0.018,
                0.006,
            ]],
        );
    }
    settle(it);
}

/// A hut that someone built of driftwood.
pub(crate) fn hut_of_driftwood(it: &mut Solid, color: Color) {
    for (sin, cos, number) in turns(15) {
        if (2..=13).contains(&number) {
            let (a, _) = strewn(number);
            rods(
                it,
                0.05,
                shade(color, 0.8 + a * 0.35),
                &[[
                    sin * 1.15,
                    0.0,
                    cos * 1.15,
                    sin * -0.08,
                    1.9 + a * 0.3,
                    cos * -0.08,
                ]],
            );
        }
    }
    rods(it, 0.06, color, &[[-0.75, 0.0, -1.2, -0.5, 1.3, -0.7]]);
    rods(it, 0.06, color, &[[0.75, 0.0, -1.2, 0.55, 1.3, -0.7]]);
    rods(
        it,
        0.05,
        shade(color, 0.9),
        &[[-0.75, 1.25, -0.72, 0.8, 1.3, -0.72]],
    );
    for ring in 0..3_u8 {
        let y = 0.4 + f32::from(ring) * 0.45;
        let r = 1.15 * (1.0 - y / 2.1);
        for (sin, cos, number) in turns(7) {
            if number % 6 != 0 {
                let a = f32::from(number + 1) * TAU / 7.0;
                rods(
                    it,
                    0.03,
                    shade(color, 1.15),
                    &[[
                        sin * r * 1.08,
                        y,
                        cos * r * 1.08,
                        a.sin() * r * 1.08,
                        y + 0.1,
                        -a.cos() * r * 1.08,
                    ]],
                );
            }
        }
    }
    it.pipe(
        &[
            at(0.55, 1.3, -0.75),
            at(0.58, 0.9, -0.78),
            at(0.55, 0.6, -0.76),
        ],
        0.012,
        6,
        CREAM,
    );
    beads(
        it,
        WHITE,
        &[
            [0.56, 0.9, -0.78, 0.08, 0.08, 0.05],
            [-0.56, 0.9, -0.78, 0.08, 0.08, 0.05],
        ],
    );
    it.pipe(
        &[
            at(-0.9, 0.9, -0.4),
            at(-0.6, 0.5, -0.9),
            at(-0.8, 0.1, -1.1),
        ],
        0.05,
        6,
        shade(LEAF, 0.6),
    );
    settle(it);
}

/// A water bike on a trailer for the sand.
pub(crate) fn water_bike_on_its_trailer(it: &mut Solid, color: Color) {
    rods(
        it,
        0.03,
        STEEL,
        &[
            [0.35, 0.35, 1.0, 0.35, 0.35, -0.8],
            [-0.35, 0.35, 1.0, -0.35, 0.35, -0.8],
            [0.35, 0.35, -0.8, 0.0, 0.35, -1.7],
            [-0.35, 0.35, -0.8, -0.0, 0.35, -1.7],
        ],
    );
    wheels(
        it,
        (0.26, 0.2),
        STEEL,
        &[[0.58, 0.26, 0.35], [-0.58, 0.26, 0.35]],
    );
    rods(it, 0.025, STEEL, &[[-0.6, 0.28, 0.35, 0.6, 0.28, 0.35]]);
    rods(it, 0.025, STEEL, &[[0.0, 0.0, -1.6, 0.0, 0.4, -1.6]]);
    it.bevelled(at(0.0, 0.55, 0.1), at(0.85, 0.3, 2.3), 0.12, WHITE);
    orbs(it, color, &[[0.0, 0.75, -0.35, 0.7, 0.5, 1.5]]);
    it.bevelled(at(0.0, 0.9, 0.55), at(0.35, 0.18, 0.95), 0.06, DARK);
    rods(it, 0.025, IRON, &[[-0.35, 1.14, -0.1, 0.35, 1.14, -0.1]]);
    rods(it, 0.05, DARK, &[[0.0, 0.9, -0.25, 0.0, 1.14, -0.1]]);
    two_sided(
        it,
        &[
            at(-0.22, 0.98, -0.45),
            at(0.22, 0.98, -0.45),
            at(0.15, 1.2, -0.25),
            at(-0.15, 1.2, -0.25),
        ],
        PANE,
    );
    boxes(
        it,
        color,
        &[
            [0.43, 0.55, 0.2, 0.02, 0.08, 1.4],
            [-0.43, 0.55, 0.2, 0.02, 0.08, 1.4],
        ],
    );
    settle(it);
}

/// A curved kite on the sand with its board.
pub(crate) fn kite_and_its_board(it: &mut Solid, color: Color) {
    for step in 0..10_u8 {
        let (a, b) = (f32::from(step) * 0.3 - 1.5, f32::from(step + 1) * 0.3 - 1.5);
        let tone = if step % 3 == 1 { WHITE } else { color };
        two_sided(
            it,
            &[
                at(a.sin() * 1.6, a.cos() * 1.3 + 0.05, 0.2 + a.cos() * 0.15),
                at(b.sin() * 1.6, b.cos() * 1.3 + 0.05, 0.2 + b.cos() * 0.15),
                at(b.sin() * 1.5, b.cos() * 1.25 + 0.05, 0.55 + b.cos() * 0.45),
                at(a.sin() * 1.5, a.cos() * 1.25 + 0.05, 0.55 + a.cos() * 0.45),
            ],
            tone,
        );
    }
    it.pipe(
        &[
            at(-1.6, 0.14, 0.21),
            at(-1.35, 0.75, 0.28),
            at(-0.75, 1.2, 0.34),
            at(0.0, 1.35, 0.36),
            at(0.75, 1.2, 0.34),
            at(1.35, 0.75, 0.28),
            at(1.6, 0.14, 0.21),
        ],
        0.09,
        8,
        shade(color, 1.2),
    );
    it.pipe(
        &[
            at(-1.55, 0.15, 0.2),
            at(-0.3, 0.03, -0.7),
            at(0.0, 0.03, -1.0),
        ],
        0.006,
        6,
        DARK,
    );
    it.pipe(
        &[
            at(1.55, 0.15, 0.2),
            at(0.3, 0.03, -0.7),
            at(0.0, 0.03, -1.0),
        ],
        0.006,
        6,
        DARK,
    );
    rods(it, 0.02, DARK, &[[-0.28, 0.03, -1.0, 0.28, 0.03, -1.0]]);
    it.bevelled(at(0.9, 0.06, -0.8), at(1.3, 0.04, 0.42), 0.01, ORANGE);
    boxes(
        it,
        DARK,
        &[
            [0.65, 0.08, -0.8, 0.1, 0.07, 0.26],
            [1.15, 0.08, -0.8, 0.1, 0.07, 0.26],
        ],
    );
    cut_at_ground(it);
    settle(it);
}

/// Washed up kelp with bulbs and a crate.
pub(crate) fn heap_of_seaweed(it: &mut Solid, color: Color) {
    upright(
        it,
        at(0.0, 0.0, 0.0),
        &[(0.0, 0.6), (0.1, 0.45), (0.17, 0.1)],
        9,
        shade(color, 0.8),
    );
    for number in 0..16_u8 {
        let (a, b) = strewn(number);
        let (sin, cos) = (a * TAU).sin_cos();
        let r = 0.5 + b * 0.5;
        it.pipe(
            &[
                at(sin * 0.1, 0.18, cos * 0.1),
                at(sin * r * 0.6, 0.15, cos * r * 0.6),
                at(sin * r + cos * 0.15, 0.03, cos * r - sin * 0.15),
            ],
            0.018,
            6,
            color,
        );
        orbs(
            it,
            shade(color, 1.5),
            &[[
                sin * r + cos * 0.15,
                0.05,
                cos * r - sin * 0.15,
                0.08,
                0.08,
                0.08,
            ]],
        );
        two_sided(
            it,
            &[
                at(sin * r * 0.5, 0.17, cos * r * 0.5),
                at(sin * r * 0.9 + cos * 0.1, 0.05, cos * r * 0.9 - sin * 0.1),
                at(sin * r * 1.1, 0.03, cos * r * 1.1),
                at(
                    sin * r * 0.85 - cos * 0.08,
                    0.07,
                    cos * r * 0.85 + sin * 0.08,
                ),
            ],
            shade(color, 1.3),
        );
    }
    turned(it, at(0.3, 0.1, 0.2), (at(1.0, 0.4, 0.0), 0.35), |it| {
        boxes(
            it,
            WOOD,
            &[
                [0.0, 0.0, 0.2, 0.5, 0.26, 0.02],
                [0.0, 0.0, -0.2, 0.5, 0.26, 0.02],
            ],
        );
        boxes(
            it,
            WOOD,
            &[
                [0.24, 0.0, 0.0, 0.02, 0.26, 0.4],
                [-0.24, 0.0, 0.0, 0.02, 0.26, 0.4],
            ],
        );
        boxes(it, WOOD, &[[0.0, 0.0, 0.0, 0.5, 0.02, 0.4]]);
    });
    settle(it);
}
