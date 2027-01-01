//! What stands on laid tables.

use super::bits::{
    BASIN, BLUE, COCOA, CREAM, CRUST, DARK, GREEN, ORANGE, PANE, RED, YELLOW, bowl, each, gay,
    settle, turns, two_sided, upright,
};
use super::fits::{beads, boxes, cans, hoops, orbs, pegs, plain, rings, rods};
use super::parts::PINK;
use super::{IRON, STEEL, WHITE, WOOD, at};
use crate::glow::FLAME;
use crate::solid::{Color, Solid, shade};
use ow_math::Vec3;
use std::f32::consts::TAU;

/// Salt, pepper and napkins.
pub(crate) fn salt_pepper_and_napkins(it: &mut Solid, color: Color) {
    boxes(
        it,
        color,
        &[
            [0.0, 0.0, 0.03, 0.14, 0.1, 0.008],
            [0.0, 0.0, -0.03, 0.14, 0.1, 0.008],
        ],
    );
    boxes(it, color, &[[0.0, 0.0, 0.0, 0.14, 0.008, 0.07]]);
    boxes(
        it,
        shade(WHITE, 0.97),
        &[[0.0, 0.008, 0.0, 0.13, 0.1, 0.04]],
    );
    pegs(
        it,
        PANE,
        &[
            [-0.1, 0.0, 0.01, 0.018, 0.06],
            [-0.1, 0.0, -0.035, 0.018, 0.06],
        ],
    );
    pegs(
        it,
        STEEL,
        &[
            [-0.1, 0.06, 0.01, 0.019, 0.016],
            [-0.1, 0.06, -0.035, 0.019, 0.016],
        ],
    );
    pegs(it, WHITE, &[[-0.1, 0.003, 0.01, 0.0185, 0.035]]);
    pegs(
        it,
        shade(DARK, 3.0),
        &[[-0.1, 0.003, -0.035, 0.0185, 0.035]],
    );
    pegs(it, RED, &[[0.1, 0.0, 0.0, 0.022, 0.11]]);
    pegs(it, WHITE, &[[0.1, 0.11, 0.0, 0.012, 0.03]]);
}

/// A cake on a stand with a slice out.
pub(crate) fn cake_on_a_stand(it: &mut Solid, color: Color) {
    upright(
        it,
        at(0.0, 0.0, 0.0),
        &[
            (0.0, 0.07),
            (0.01, 0.065),
            (0.03, 0.02),
            (0.1, 0.02),
            (0.115, 0.15),
            (0.125, 0.15),
        ],
        16,
        WHITE,
    );
    for number in 0..7_u8 {
        let (a, b) = (
            f32::from(number) * TAU / 8.0,
            f32::from(number + 1) * TAU / 8.0,
        );
        let p = |turn: f32, out: f32, up: f32| at(turn.sin() * out, up, turn.cos() * out);
        it.face(
            &[
                p(a, 0.12, 0.125),
                p(b, 0.12, 0.125),
                p(b, 0.12, 0.23),
                p(a, 0.12, 0.23),
            ],
            color,
        );
        it.face(
            &[at(0.0, 0.23, 0.0), p(a, 0.12, 0.23), p(b, 0.12, 0.23)],
            CREAM,
        );
    }
    two_sided(
        it,
        &[
            at(0.0, 0.125, 0.0),
            at(0.0, 0.23, 0.0),
            at(0.0, 0.23, 0.12),
            at(0.0, 0.125, 0.12),
        ],
        COCOA,
    );
    two_sided(
        it,
        &[
            at(0.0, 0.125, 0.0),
            at(0.0, 0.23, 0.0),
            at(-0.085, 0.23, 0.085),
            at(-0.085, 0.125, 0.085),
        ],
        COCOA,
    );
    for (sin, cos, number) in turns(8) {
        if number != 4 && number != 5 {
            beads(
                it,
                RED,
                &[[sin * 0.095, 0.242, cos * 0.095, 0.025, 0.025, 0.025]],
            );
        }
    }
}

/// Warm rolls in a basket with a cloth.
pub(crate) fn basket_of_rolls(it: &mut Solid, color: Color) {
    it.turned(
        (Vec3::ZERO, Vec3::Y),
        &[
            (0.0, 0.1),
            (0.07, 0.14),
            (0.08, 0.145),
            (0.08, 0.13),
            (0.03, 0.1),
        ],
        14,
        color,
    );
    two_sided(
        it,
        &[
            at(-0.16, 0.085, -0.05),
            at(0.0, 0.09, -0.17),
            at(0.17, 0.08, 0.03),
            at(0.02, 0.09, 0.16),
        ],
        shade(RED, 1.3),
    );
    for (sin, cos, _) in turns(5) {
        it.ball(
            at(sin * 0.07, 0.11, cos * 0.07),
            at(0.09, 0.065, 0.075),
            8,
            &|_| CRUST,
        );
    }
    it.ball(at(0.0, 0.14, 0.0), at(0.09, 0.07, 0.08), 8, &|_| {
        shade(CRUST, 1.15)
    });
}

/// A pot of melted cheese and bread on forks.
pub(crate) fn pot_of_melted_cheese(it: &mut Solid, color: Color) {
    rods(
        it,
        0.006,
        IRON,
        &[
            [0.09, 0.0, 0.09, 0.06, 0.08, 0.06],
            [-0.09, 0.0, 0.09, -0.06, 0.08, 0.06],
            [0.09, 0.0, -0.09, 0.06, 0.08, -0.06],
            [-0.09, 0.0, -0.09, -0.06, 0.08, -0.06],
        ],
    );
    cans(it, IRON, &[[0.0, 0.0, 0.0, 0.035, 0.03]]);
    orbs(it, FLAME, &[[0.0, 0.045, 0.0, 0.02, 0.035, 0.02]]);
    it.turned(
        (at(0.0, 0.08, 0.0), Vec3::Y),
        &[
            (0.0, 0.07),
            (0.05, 0.1),
            (0.09, 0.095),
            (0.09, 0.085),
            (0.075, 0.084),
            (0.075, 0.0),
        ],
        14,
        color,
    );
    cans(it, YELLOW, &[[0.0, 0.152, 0.0, 0.083, 0.004]]);
    rods(it, 0.013, color, &[[0.09, 0.13, 0.0, 0.17, 0.15, 0.0]]);
    for (sin, cos, number) in turns(3) {
        rods(
            it,
            0.003,
            STEEL,
            &[[sin * 0.03, 0.17, cos * 0.03, sin * 0.13, 0.26, cos * 0.13]],
        );
        rods(
            it,
            0.006,
            gay(number),
            &[[sin * 0.13, 0.26, cos * 0.13, sin * 0.16, 0.29, cos * 0.16]],
        );
        boxes(
            it,
            CRUST,
            &[[sin * 0.03, 0.15, cos * 0.03, 0.025, 0.025, 0.025]],
        );
    }
    for (x, _, number) in each(4, 1) {
        boxes(
            it,
            CRUST,
            &[[
                -0.15 + x * 0.01,
                f32::from(number % 2) * 0.022,
                x * 0.04,
                0.03,
                0.022,
                0.03,
            ]],
        );
    }
}

/// Sushi on a board with sticks.
pub(crate) fn sushi_on_a_board(it: &mut Solid, color: Color) {
    boxes(it, color, &[[0.0, 0.015, 0.0, 0.3, 0.015, 0.16]]);
    boxes(
        it,
        color,
        &[
            [0.1, 0.0, 0.0, 0.02, 0.015, 0.15],
            [-0.1, 0.0, 0.0, 0.02, 0.015, 0.15],
        ],
    );
    for (x, z, number) in each(5, 2) {
        let (x, z) = (x * 0.05 - 0.02, z * 0.06);
        if z < 0.0 {
            pegs(it, shade(DARK, 1.5), &[[x, 0.03, z, 0.019, 0.026]]);
            pegs(it, WHITE, &[[x, 0.0565, z, 0.0165, 0.001]]);
            pegs(
                it,
                [ORANGE, GREEN, RED][usize::from(number % 3)],
                &[[x, 0.0575, z, 0.008, 0.001]],
            );
        } else {
            boxes(it, WHITE, &[[x, 0.03, z, 0.03, 0.018, 0.05]]);
            boxes(
                it,
                [ORANGE, RED, PINK, ORANGE, RED][usize::from(number % 5)],
                &[[x, 0.048, z, 0.032, 0.008, 0.056]],
            );
        }
    }
    rods(
        it,
        0.003,
        shade(WOOD, 1.6),
        &[
            [-0.14, 0.004, -0.11, 0.14, 0.004, -0.105],
            [-0.14, 0.004, 0.11, 0.14, 0.004, 0.105],
        ],
    );
    bowl(it, at(0.19, 0.0, 0.03), (0.035, 0.02), DARK);
    orbs(
        it,
        shade(GREEN, 1.6),
        &[[0.125, 0.038, 0.04, 0.02, 0.015, 0.02]],
    );
}

/// A lidded bowl of soup with a ladle.
pub(crate) fn pot_of_soup_with_a_ladle(it: &mut Solid, color: Color) {
    upright(
        it,
        at(0.0, 0.0, 0.0),
        &[
            (0.0, 0.07),
            (0.015, 0.05),
            (0.04, 0.09),
            (0.09, 0.125),
            (0.13, 0.125),
        ],
        16,
        color,
    );
    upright(
        it,
        at(0.0, 0.13, 0.0),
        &[
            (0.0, 0.128),
            (0.01, 0.12),
            (0.04, 0.06),
            (0.05, 0.02),
            (0.07, 0.022),
            (0.08, 0.01),
        ],
        16,
        WHITE,
    );
    rings(
        it,
        Vec3::Z,
        (0.02, 0.006),
        color,
        &[[0.135, 0.11, 0.0], [-0.135, 0.11, 0.0]],
    );
    rods(
        it,
        0.006,
        STEEL,
        &[
            [0.07, 0.14, -0.06, 0.15, 0.25, -0.1],
            [0.15, 0.25, -0.1, 0.17, 0.24, -0.11],
        ],
    );
    rings(it, Vec3::Y, (0.126, 0.004), YELLOW, &[[0.0, 0.125, 0.0]]);
}

/// Flowers that float in a low bowl.
pub(crate) fn flowers_in_a_low_bowl(it: &mut Solid, color: Color) {
    it.turned(
        (Vec3::ZERO, Vec3::Y),
        &[
            (0.0, 0.08),
            (0.05, 0.14),
            (0.05, 0.13),
            (0.035, 0.12),
            (0.035, 0.0),
        ],
        16,
        color,
    );
    cans(it, BASIN, &[[0.0, 0.034, 0.0, 0.12, 0.003]]);
    for (x, z, tone) in [
        (-0.05_f32, -0.02_f32, PINK),
        (0.055, 0.03, WHITE),
        (0.02, -0.07, PINK),
        (-0.01, 0.065, YELLOW),
    ] {
        for (sin, cos, _) in turns(6) {
            two_sided(
                it,
                &[
                    at(x, 0.042, z),
                    at(
                        x + sin * 0.025 - cos * 0.012,
                        0.052,
                        z + cos * 0.025 + sin * 0.012,
                    ),
                    at(x + sin * 0.042, 0.056, z + cos * 0.042),
                    at(
                        x + sin * 0.025 + cos * 0.012,
                        0.052,
                        z + cos * 0.025 - sin * 0.012,
                    ),
                ],
                tone,
            );
        }
        beads(it, YELLOW, &[[x, 0.05, z, 0.016, 0.014, 0.016]]);
    }
}

/// A pizza in its box with slices gone.
pub(crate) fn half_eaten_pizza(it: &mut Solid, color: Color) {
    boxes(it, color, &[[0.0, 0.0, 0.0, 0.36, 0.006, 0.36]]);
    boxes(
        it,
        color,
        &[
            [0.178, 0.0, 0.0, 0.004, 0.04, 0.36],
            [-0.178, 0.0, 0.0, 0.004, 0.04, 0.36],
        ],
    );
    boxes(
        it,
        color,
        &[
            [0.0, 0.0, 0.178, 0.36, 0.04, 0.004],
            [0.0, 0.0, -0.178, 0.36, 0.04, 0.004],
        ],
    );
    two_sided(
        it,
        &[
            at(-0.18, 0.04, 0.18),
            at(0.18, 0.04, 0.18),
            at(0.18, 0.36, 0.235),
            at(-0.18, 0.36, 0.235),
        ],
        color,
    );
    it.turned(
        (at(0.0, 0.006, 0.0), Vec3::Y),
        &[(0.0, 0.003), (0.0031, 0.1)],
        9,
        shade(color, 0.8),
    );
    for number in 0..5_u8 {
        let (a, b) = (
            f32::from(number) * TAU / 8.0,
            f32::from(number + 1) * TAU / 8.0 - 0.03,
        );
        let p = |turn: f32, out: f32, up: f32| at(turn.sin() * out, up, turn.cos() * out);
        it.face(
            &[
                p(0.5 * (a + b), 0.008, 0.02),
                p(a, 0.14, 0.02),
                p(b, 0.14, 0.02),
            ],
            YELLOW,
        );
        it.face(
            &[
                p(a, 0.14, 0.03),
                p(a, 0.16, 0.03),
                p(b, 0.16, 0.03),
                p(b, 0.14, 0.03),
            ],
            CRUST,
        );
        it.face(
            &[
                p(a, 0.16, 0.006),
                p(b, 0.16, 0.006),
                p(b, 0.16, 0.03),
                p(a, 0.16, 0.03),
            ],
            CRUST,
        );
        it.face(
            &[
                p(b, 0.14, 0.03),
                p(a, 0.14, 0.03),
                p(a, 0.14, 0.02),
                p(b, 0.14, 0.02),
            ],
            CRUST,
        );
        for out in [0.06_f32, 0.11] {
            let m = p(0.5 * (a + b), out, 0.02);
            pegs(it, RED, &[[m.x, 0.02, m.z, 0.014, 0.003]]);
        }
    }
}

/// A house built of playing cards.
pub(crate) fn house_of_cards(it: &mut Solid, color: Color) {
    for level in 0..3_u8 {
        let many = 3 - level;
        let y = f32::from(level) * 0.082;
        for (x, _, number) in each(many, 1) {
            let x = x * 0.07;
            two_sided(
                it,
                &[
                    at(x - 0.032, y, -0.03),
                    at(x - 0.032, y, 0.03),
                    at(x - 0.001, y + 0.08, 0.03),
                    at(x - 0.001, y + 0.08, -0.03),
                ],
                if number % 2 == 0 { color } else { BLUE },
            );
            two_sided(
                it,
                &[
                    at(x + 0.032, y, -0.03),
                    at(x + 0.032, y, 0.03),
                    at(x + 0.001, y + 0.08, 0.03),
                    at(x + 0.001, y + 0.08, -0.03),
                ],
                if number % 2 == 1 { color } else { BLUE },
            );
        }
        for (x, _, _) in each(many - 1, 1) {
            plain(it, WHITE, &[[x * 0.07, y + 0.08, 0.0, 0.088, 0.0015, 0.06]]);
        }
    }
    plain(
        it,
        WHITE,
        &[
            [0.15, 0.0, -0.03, 0.06, 0.003, 0.088],
            [0.16, 0.003, 0.03, 0.088, 0.0015, 0.06],
        ],
    );
}

/// Wool and needles in a basket.
pub(crate) fn knitting_in_a_basket(it: &mut Solid, color: Color) {
    it.turned(
        (Vec3::ZERO, Vec3::Y),
        &[
            (0.0, 0.11),
            (0.09, 0.14),
            (0.1, 0.145),
            (0.1, 0.13),
            (0.03, 0.11),
        ],
        14,
        color,
    );
    for (x, z, tone) in [
        (-0.05_f32, 0.04_f32, RED),
        (0.06, 0.03, BLUE),
        (0.0, -0.05, CREAM),
    ] {
        it.ball(at(x, 0.1, z), at(0.1, 0.1, 0.1), 9, &|_| tone);
        hoops(it, Vec3::X, (0.05, 0.004), shade(tone, 0.8), &[[x, 0.1, z]]);
        hoops(it, Vec3::Z, (0.05, 0.004), shade(tone, 0.8), &[[x, 0.1, z]]);
    }
    rods(
        it,
        0.003,
        STEEL,
        &[
            [-0.1, 0.07, -0.04, 0.1, 0.24, -0.06],
            [0.08, 0.07, -0.06, -0.07, 0.24, -0.02],
        ],
    );
    two_sided(
        it,
        &[
            at(-0.07, 0.15, -0.09),
            at(0.06, 0.16, -0.1),
            at(0.09, 0.07, -0.155),
            at(-0.06, 0.05, -0.155),
        ],
        RED,
    );
}

/// Two remotes, glasses and a bowl of popcorn.
pub(crate) fn remote_and_glasses(it: &mut Solid, color: Color) {
    boxes(
        it,
        color,
        &[
            [-0.14, 0.0, 0.0, 0.045, 0.02, 0.18],
            [-0.08, 0.0, 0.02, 0.04, 0.018, 0.15],
        ],
    );
    for (x, z, number) in each(2, 5) {
        plain(
            it,
            if number == 0 { RED } else { shade(WHITE, 0.8) },
            &[[-0.14 + x * 0.016, 0.02, z * 0.028, 0.009, 0.003, 0.012]],
        );
    }
    plain(
        it,
        shade(WHITE, 0.7),
        &[[-0.08, 0.018, 0.02, 0.02, 0.003, 0.1]],
    );
    bowl(it, at(0.1, 0.0, 0.03), (0.1, 0.07), RED);
    for number in 0..14_u8 {
        let (sin, cos) = (f32::from(number) * 2.4).sin_cos();
        let r = f32::from(number).sqrt() * 0.021;
        beads(
            it,
            CREAM,
            &[[
                0.1 + sin * r,
                0.07 + 0.015 * (1.0 - r * 10.0),
                0.03 + cos * r,
                0.034,
                0.03,
                0.034,
            ]],
        );
    }
    hoops(
        it,
        Vec3::Z,
        (0.02, 0.003),
        DARK,
        &[[-0.03, 0.023, -0.11], [0.02, 0.023, -0.11]],
    );
    rods(
        it,
        0.002,
        DARK,
        &[
            [0.045, 0.025, -0.11, 0.045, 0.025, -0.02],
            [-0.045, 0.025, -0.11, -0.045, 0.025, -0.02],
        ],
    );
    plain(it, DARK, &[[-0.005, 0.025, -0.11, 0.012, 0.003, 0.003]]);
    settle(it);
}
