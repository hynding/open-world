//! What lies on the tables of homes.

use super::bits::{
    BLUE, CREAM, CRUST, DARK, GREEN, LEAF, ORANGE, PANE, RED, YELLOW, at_each, turned, turns,
    two_sided, upright,
};
use super::fits::{boxes, cans, labels, orbs, rods};
use super::parts::strewn;
use super::{IRON, STEEL, WHITE, at};
use crate::glow::CANDLE_FLAME;
use crate::solid::{Color, Solid, shade};
use ow_math::Vec3;
use std::f32::consts::FRAC_PI_2;

/// Plates, forks and glasses for four.
pub(crate) fn place_settings(it: &mut Solid, color: Color) {
    for side in 0..4_u8 {
        turned(
            it,
            Vec3::ZERO,
            (Vec3::Y, f32::from(side) * FRAC_PI_2),
            |it| {
                boxes(
                    it,
                    shade(BLUE, 2.0),
                    &[[0.0, 0.0, -0.38, 0.38, 0.004, 0.26]],
                );
                upright(
                    it,
                    at(0.0, 0.004, -0.38),
                    &[(0.0, 0.06), (0.008, 0.11), (0.016, 0.125), (0.012, 0.06)],
                    14,
                    color,
                );
                boxes(
                    it,
                    STEEL,
                    &[
                        [-0.15, 0.004, -0.38, 0.012, 0.006, 0.17],
                        [0.15, 0.004, -0.38, 0.012, 0.006, 0.18],
                        [0.175, 0.004, -0.38, 0.01, 0.006, 0.15],
                    ],
                );
                upright(
                    it,
                    at(0.13, 0.004, -0.22),
                    &[(0.0, 0.03), (0.09, 0.037), (0.09, 0.032), (0.02, 0.026)],
                    8,
                    PANE,
                );
            },
        );
    }
    cans(it, GREEN, &[[0.0, 0.0, 0.0, 0.04, 0.02]]);
}

/// A wooden bowl of salad.
pub(crate) fn bowl_of_salad(it: &mut Solid, color: Color) {
    upright(
        it,
        at(0.0, 0.0, 0.0),
        &[
            (0.0, 0.07),
            (0.03, 0.12),
            (0.09, 0.16),
            (0.09, 0.145),
            (0.05, 0.12),
        ],
        16,
        color,
    );
    for (way, piece) in at_each(13) {
        orbs(
            it,
            [shade(GREEN, 1.3), shade(LEAF, 1.6), RED, shade(GREEN, 1.7)][usize::from(piece % 4)],
            &[[
                way.x * 0.1,
                0.07 + way.y * 0.035,
                way.z * 0.1,
                0.09,
                0.04,
                0.07,
            ]],
        );
    }
    rods(
        it,
        0.006,
        shade(color, 1.4),
        &[
            [0.05, 0.1, 0.0, 0.16, 0.2, 0.06],
            [-0.05, 0.1, 0.0, -0.16, 0.2, 0.06],
        ],
    );
}

/// A pot of pasta with plates beside it.
pub(crate) fn pasta_pot_and_plates(it: &mut Solid, color: Color) {
    upright(
        it,
        at(-0.1, 0.0, 0.0),
        &[(0.0, 0.12), (0.12, 0.12), (0.12, 0.11), (0.09, 0.1)],
        16,
        color,
    );
    orbs(it, shade(YELLOW, 1.1), &[[-0.1, 0.1, 0.0, 0.2, 0.08, 0.2]]);
    orbs(it, shade(RED, 0.8), &[[-0.1, 0.135, 0.0, 0.1, 0.03, 0.1]]);
    boxes(
        it,
        IRON,
        &[
            [-0.24, 0.09, 0.0, 0.06, 0.015, 0.05],
            [-0.24, 0.09, -0.0, 0.06, 0.015, 0.05],
        ],
    );
    boxes(it, IRON, &[[0.04, 0.09, 0.0, 0.06, 0.015, 0.05]]);
    for level in 0..4_u8 {
        upright(
            it,
            at(0.22, f32::from(level) * 0.012, 0.0),
            &[(0.0, 0.07), (0.012, 0.12), (0.02, 0.125), (0.014, 0.07)],
            14,
            WHITE,
        );
    }
}

/// A board with bread, cheese and a knife.
pub(crate) fn board_of_bread_and_cheese(it: &mut Solid, color: Color) {
    boxes(it, color, &[[0.0, 0.0, 0.0, 0.46, 0.02, 0.28]]);
    it.turned(
        (at(-0.2, 0.065, 0.05), Vec3::X),
        &[(0.0, 0.02), (0.04, 0.05), (0.2, 0.05), (0.24, 0.045)],
        9,
        CRUST,
    );
    for a in 0..3_u8 {
        it.turned(
            (
                at(
                    0.06 + f32::from(a) * 0.025,
                    0.045,
                    0.05 + f32::from(a) * 0.005,
                ),
                at(1.0, 0.5, 0.0),
            ),
            &[(0.0, 0.047), (0.014, 0.047)],
            9,
            CREAM,
        );
    }
    two_sided(
        it,
        &[
            at(-0.1, 0.021, -0.08),
            at(0.06, 0.021, -0.05),
            at(0.06, 0.021, -0.11),
        ],
        YELLOW,
    );
    two_sided(
        it,
        &[
            at(-0.1, 0.07, -0.08),
            at(0.06, 0.07, -0.05),
            at(0.06, 0.07, -0.11),
        ],
        YELLOW,
    );
    two_sided(
        it,
        &[
            at(-0.1, 0.021, -0.08),
            at(0.06, 0.021, -0.05),
            at(0.06, 0.07, -0.05),
            at(-0.1, 0.07, -0.08),
        ],
        YELLOW,
    );
    two_sided(
        it,
        &[
            at(-0.1, 0.021, -0.08),
            at(0.06, 0.021, -0.11),
            at(0.06, 0.07, -0.11),
            at(-0.1, 0.07, -0.08),
        ],
        YELLOW,
    );
    two_sided(
        it,
        &[
            at(0.06, 0.021, -0.05),
            at(0.06, 0.021, -0.11),
            at(0.06, 0.07, -0.11),
            at(0.06, 0.07, -0.05),
        ],
        CREAM,
    );
    boxes(it, STEEL, &[[0.13, 0.02, -0.09, 0.12, 0.004, 0.02]]);
    boxes(it, DARK, &[[0.22, 0.02, -0.09, 0.08, 0.014, 0.02]]);
}

/// A pot of tea with two cups and biscuits.
pub(crate) fn tea_for_two(it: &mut Solid, color: Color) {
    upright(
        it,
        at(0.0, 0.0, 0.0),
        &[
            (0.0, 0.05),
            (0.03, 0.08),
            (0.08, 0.08),
            (0.12, 0.045),
            (0.135, 0.015),
            (0.15, 0.02),
            (0.16, 0.005),
        ],
        14,
        color,
    );
    it.pipe(
        &[
            at(0.07, 0.05, 0.0),
            at(0.12, 0.07, 0.0),
            at(0.14, 0.12, 0.0),
        ],
        0.01,
        6,
        color,
    );
    it.pipe(
        &[
            at(-0.07, 0.1, 0.0),
            at(-0.12, 0.1, 0.0),
            at(-0.12, 0.05, 0.0),
            at(-0.07, 0.03, 0.0),
        ],
        0.008,
        6,
        color,
    );
    for (x, z) in [(-0.2_f32, -0.12_f32), (0.18, -0.15)] {
        upright(
            it,
            at(x, 0.0, z),
            &[(0.0, 0.04), (0.008, 0.065), (0.006, 0.03)],
            12,
            WHITE,
        );
        upright(
            it,
            at(x, 0.008, z),
            &[(0.0, 0.022), (0.05, 0.037), (0.05, 0.032), (0.035, 0.028)],
            12,
            color,
        );
        cans(it, shade(CRUST, 0.6), &[[x, 0.043, z, 0.03, 0.002]]);
    }
    upright(
        it,
        at(0.03, 0.0, -0.24),
        &[(0.0, 0.05), (0.008, 0.08), (0.005, 0.05)],
        12,
        WHITE,
    );
    for (sin, cos, _) in turns(5) {
        cans(
            it,
            CRUST,
            &[[0.03 + sin * 0.035, 0.008, -0.24 + cos * 0.035, 0.025, 0.01]],
        );
    }
}

/// Breakfast on a tray.
pub(crate) fn breakfast_tray(it: &mut Solid, color: Color) {
    boxes(it, color, &[[0.0, 0.0, 0.0, 0.5, 0.015, 0.34]]);
    boxes(
        it,
        shade(color, 0.8),
        &[
            [0.0, 0.0, 0.165, 0.5, 0.045, 0.012],
            [0.0, 0.0, -0.165, 0.5, 0.045, 0.012],
        ],
    );
    boxes(
        it,
        shade(color, 0.8),
        &[
            [0.245, 0.0, 0.0, 0.012, 0.045, 0.34],
            [-0.245, 0.0, 0.0, 0.012, 0.045, 0.34],
        ],
    );
    upright(
        it,
        at(-0.1, 0.015, 0.0),
        &[(0.0, 0.07), (0.012, 0.11), (0.008, 0.07)],
        14,
        WHITE,
    );
    orbs(it, WHITE, &[[-0.12, 0.03, 0.01, 0.11, 0.012, 0.1]]);
    orbs(it, YELLOW, &[[-0.12, 0.037, 0.01, 0.035, 0.02, 0.035]]);
    boxes(it, CRUST, &[[-0.05, 0.025, -0.04, 0.07, 0.015, 0.08]]);
    upright(
        it,
        at(0.14, 0.015, 0.07),
        &[(0.0, 0.025), (0.09, 0.032)],
        10,
        ORANGE,
    );
    upright(
        it,
        at(0.15, 0.015, -0.07),
        &[(0.0, 0.028), (0.07, 0.035), (0.07, 0.03)],
        10,
        WHITE,
    );
    two_sided(
        it,
        &[
            at(0.02, 0.018, -0.13),
            at(0.2, 0.018, -0.13),
            at(0.2, 0.018, -0.155),
            at(0.02, 0.018, -0.155),
        ],
        CREAM,
    );
}

/// Wine, two glasses and a candle.
pub(crate) fn candle_and_wine(it: &mut Solid, color: Color) {
    upright(
        it,
        at(0.0, 0.0, 0.05),
        &[(0.0, 0.038), (0.2, 0.038), (0.25, 0.014), (0.32, 0.014)],
        12,
        shade(GREEN, 0.6),
    );
    labels(it, CREAM, &[[0.0, 0.11, 0.01, 0.05, 0.07]]);
    for x in [-0.12_f32, 0.13] {
        upright(
            it,
            at(x, 0.0, -0.05),
            &[
                (0.0, 0.035),
                (0.005, 0.03),
                (0.01, 0.005),
                (0.09, 0.005),
                (0.12, 0.035),
                (0.17, 0.04),
                (0.2, 0.034),
            ],
            10,
            PANE,
        );
        cans(it, shade(color, 2.0), &[[x, 0.115, -0.05, 0.034, 0.035]]);
    }
    cans(it, CREAM, &[[0.02, 0.0, -0.14, 0.03, 0.06]]);
    cans(it, CANDLE_FLAME, &[[0.02, 0.06, -0.14, 0.007, 0.025]]);
}

/// Cards and chips from a game.
pub(crate) fn cards_and_chips(it: &mut Solid, color: Color) {
    cans(it, color, &[[0.0, 0.0, 0.0, 0.34, 0.004]]);
    for number in 0..9_u8 {
        let (a, b) = strewn(number);
        turned(
            it,
            at(
                a * 0.4 - 0.2,
                0.006 + f32::from(number) * 0.0006,
                b * 0.4 - 0.2,
            ),
            (Vec3::Y, a * 5.0),
            |it| {
                boxes(
                    it,
                    if number % 3 == 0 { BLUE } else { WHITE },
                    &[[0.0, 0.0, 0.0, 0.065, 0.001, 0.09]],
                );
                if number % 3 != 0 {
                    boxes(it, RED, &[[0.0, 0.001, 0.0, 0.02, 0.0006, 0.02]]);
                }
            },
        );
    }
    for (x, z, high, tone) in [
        (0.22_f32, 0.1_f32, 7_u8, RED),
        (0.16, 0.15, 4, WHITE),
        (-0.2, -0.16, 6, BLUE),
        (-0.22, 0.14, 3, GREEN),
    ] {
        for level in 0..high {
            cans(
                it,
                shade(tone, 0.85 + f32::from(level % 2) * 0.3),
                &[[x, 0.004 + f32::from(level) * 0.006, z, 0.022, 0.005]],
            );
        }
    }
}

/// A bowl of cereal with milk and a spoon.
pub(crate) fn bowl_of_cereal(it: &mut Solid, color: Color) {
    upright(
        it,
        at(-0.05, 0.0, 0.0),
        &[
            (0.0, 0.045),
            (0.03, 0.07),
            (0.07, 0.085),
            (0.07, 0.077),
            (0.05, 0.07),
        ],
        14,
        color,
    );
    cans(it, WHITE, &[[-0.05, 0.055, 0.0, 0.074, 0.002]]);
    for (way, piece) in at_each(9) {
        orbs(
            it,
            if piece % 3 == 0 { RED } else { CRUST },
            &[[-0.05 + way.x * 0.05, 0.06, way.z * 0.05, 0.02, 0.012, 0.02]],
        );
    }
    rods(it, 0.004, STEEL, &[[-0.05, 0.05, 0.0, 0.06, 0.11, 0.03]]);
    upright(
        it,
        at(0.12, 0.0, 0.06),
        &[(0.0, 0.035), (0.12, 0.03), (0.15, 0.025), (0.17, 0.03)],
        10,
        WHITE,
    );
}
