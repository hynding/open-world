//! Food that is sold ready to eat.

use super::bits::{
    BLUE, COCOA, CREAM, CRUST, DARK, GREEN, LEAF, ORANGE, PANE, RED, YELLOW, at_each, each, turned,
    turns, two_sided, upright,
};
use super::fits::{boxes, cans, labels, orbs, rings, rods};
use super::parts::{PINK, strewn};
use super::{WHITE, WOOD, at};
use crate::solid::{Color, Solid, shade};
use ow_math::Vec3;

/// Sandwiches in triangle boxes.
pub(crate) fn wrapped_sandwiches(it: &mut Solid, color: Color) {
    for (x, _, number) in each(3, 1) {
        let x = x * 0.1;
        for side in [-0.04_f32, 0.04] {
            two_sided(
                it,
                &[
                    at(x + side, 0.0, -0.06),
                    at(x + side, 0.0, 0.06),
                    at(x + side, 0.12, 0.06),
                ],
                PANE,
            );
        }
        two_sided(
            it,
            &[
                at(x - 0.035, 0.004, -0.045),
                at(x - 0.035, 0.004, 0.055),
                at(x - 0.035, 0.1, 0.055),
            ],
            shade(CRUST, 1.4),
        );
        boxes(it, CREAM, &[[x, 0.0, 0.058, 0.08, 0.12, 0.004]]);
        two_sided(
            it,
            &[
                at(x - 0.03, 0.01, -0.052),
                at(x + 0.03, 0.01, -0.052),
                at(x + 0.03, 0.11, 0.05),
                at(x - 0.03, 0.11, 0.05),
            ],
            color,
        );
        two_sided(
            it,
            &[
                at(x - 0.008, 0.008, -0.058),
                at(x + 0.008, 0.008, -0.058),
                at(x + 0.008, 0.11, 0.046),
                at(x - 0.008, 0.11, 0.046),
            ],
            if number == 1 { shade(GREEN, 1.3) } else { RED },
        );
    }
}

/// Hot soup in a paper cup with bread.
pub(crate) fn soup_in_a_cup(it: &mut Solid, color: Color) {
    upright(
        it,
        at(0.0, 0.0, 0.0),
        &[
            (0.0, 0.04),
            (0.09, 0.055),
            (0.095, 0.057),
            (0.095, 0.05),
            (0.085, 0.05),
        ],
        14,
        WHITE,
    );
    cans(it, color, &[[0.0, 0.093, 0.0, 0.05, 0.003]]);
    for (sin, cos, _) in turns(5) {
        boxes(
            it,
            shade(GREEN, 1.3),
            &[[sin * 0.025, 0.096, cos * 0.025, 0.01, 0.003, 0.01]],
        );
    }
    orbs(it, CRUST, &[[0.11, 0.025, 0.0, 0.09, 0.05, 0.07]]);
    rods(it, 0.005, WHITE, &[[0.0, 0.05, 0.0, 0.05, 0.14, 0.02]]);
}

/// Cut fruit in a clear cup.
pub(crate) fn fruit_cup(it: &mut Solid, _color: Color) {
    upright(
        it,
        at(0.0, 0.0, 0.0),
        &[(0.0, 0.035), (0.1, 0.05), (0.1, 0.046), (0.005, 0.03)],
        12,
        PANE,
    );
    for (way, piece) in at_each(12) {
        orbs(
            it,
            [RED, ORANGE, shade(GREEN, 1.6), YELLOW][usize::from(piece % 4)],
            &[[
                way.x * 0.032,
                0.1 + way.y * 0.018,
                way.z * 0.032,
                0.026,
                0.024,
                0.026,
            ]],
        );
    }
    rods(it, 0.003, WHITE, &[[0.01, 0.08, 0.0, 0.05, 0.17, -0.01]]);
}

/// Fried fish and chips in paper.
pub(crate) fn fish_and_chips(it: &mut Solid, _color: Color) {
    boxes(it, WHITE, &[[0.0, 0.0, 0.0, 0.2, 0.03, 0.14]]);
    two_sided(
        it,
        &[
            at(-0.12, 0.05, -0.09),
            at(0.12, 0.05, -0.09),
            at(0.1, 0.005, 0.0),
            at(-0.1, 0.005, 0.0),
        ],
        shade(CREAM, 0.95),
    );
    orbs(it, CRUST, &[[0.0, 0.05, 0.02, 0.19, 0.035, 0.07]]);
    for a in 0..10_u8 {
        let (b, d) = strewn(a);
        turned(
            it,
            at(b * 0.14 - 0.07, 0.045 + d * 0.01, -0.035),
            (Vec3::Y, d * 3.0),
            |it| {
                boxes(
                    it,
                    shade(YELLOW, 1.05),
                    &[[0.0, 0.0, 0.0, 0.07, 0.01, 0.01]],
                );
            },
        );
    }
    orbs(
        it,
        shade(YELLOW, 1.2),
        &[[0.08, 0.045, 0.05, 0.04, 0.03, 0.025]],
    );
}

/// Noodles in soup with an egg.
pub(crate) fn bowl_of_noodle_soup(it: &mut Solid, color: Color) {
    upright(
        it,
        at(0.0, 0.0, 0.0),
        &[
            (0.0, 0.05),
            (0.03, 0.1),
            (0.07, 0.12),
            (0.07, 0.11),
            (0.05, 0.1),
        ],
        16,
        color,
    );
    cans(it, CRUST, &[[0.0, 0.058, 0.0, 0.108, 0.002]]);
    for a in 0..5_u8 {
        rings(
            it,
            Vec3::Y,
            (0.04, 0.005),
            CREAM,
            &[[
                -0.03 + f32::from(a % 3) * 0.02,
                0.062,
                -0.02 + f32::from(a / 3) * 0.03,
            ]],
        );
    }
    orbs(it, WHITE, &[[0.05, 0.062, -0.04, 0.05, 0.02, 0.04]]);
    orbs(it, YELLOW, &[[0.05, 0.07, -0.04, 0.025, 0.012, 0.022]]);
    boxes(it, DARK, &[[-0.07, 0.05, 0.05, 0.05, 0.05, 0.003]]);
    for (sin, cos, _) in turns(4) {
        cans(
            it,
            shade(GREEN, 1.5),
            &[[0.04 + sin * 0.02, 0.06, 0.05 + cos * 0.02, 0.007, 0.006]],
        );
    }
    rods(
        it,
        0.003,
        WOOD,
        &[
            [0.06, 0.065, 0.0, 0.19, 0.1, 0.05],
            [0.065, 0.065, 0.01, 0.19, 0.1, 0.065],
        ],
    );
}

/// Boxes of doughnuts with one open.
pub(crate) fn stack_of_doughnut_boxes(it: &mut Solid, color: Color) {
    boxes(
        it,
        color,
        &[
            [0.0, 0.0, 0.0, 0.3, 0.07, 0.22],
            [0.0, 0.07, 0.0, 0.3, 0.06, 0.22],
        ],
    );
    boxes(it, CREAM, &[[0.0, 0.128, 0.0, 0.28, 0.004, 0.2]]);
    for (x, z, number) in each(3, 2) {
        rings(
            it,
            Vec3::Y,
            (0.027, 0.015),
            [COCOA, PINK, CREAM][usize::from(number % 3)],
            &[[x * 0.09, 0.145, z * 0.09]],
        );
    }
    turned(it, at(0.0, 0.13, 0.11), (Vec3::X, 1.3), |it| {
        it.block(at(0.0, 0.0, -0.11), at(0.3, 0.005, 0.22), color)
    });
}

/// A roast chicken in its box.
pub(crate) fn rotisserie_box(it: &mut Solid, color: Color) {
    boxes(it, DARK, &[[0.0, 0.0, 0.0, 0.24, 0.03, 0.17]]);
    orbs(it, color, &[[0.0, 0.07, 0.0, 0.17, 0.1, 0.12]]);
    orbs(
        it,
        shade(color, 0.9),
        &[
            [0.07, 0.05, 0.05, 0.09, 0.045, 0.045],
            [0.07, 0.05, -0.05, 0.09, 0.045, 0.045],
        ],
    );
    rods(
        it,
        0.006,
        CREAM,
        &[
            [0.1, 0.05, 0.05, 0.125, 0.06, 0.055],
            [0.1, 0.05, -0.05, 0.125, 0.06, -0.055],
        ],
    );
    two_sided(
        it,
        &[
            at(-0.12, 0.03, -0.085),
            at(0.12, 0.03, -0.085),
            at(0.1, 0.13, -0.06),
            at(-0.1, 0.13, -0.06),
        ],
        PANE,
    );
    labels(it, WHITE, &[[0.0, 0.015, -0.086, 0.12, 0.02]]);
}

/// Two cups of ice cream with spoons.
pub(crate) fn cups_of_gelato(it: &mut Solid, color: Color) {
    for (x, one, two) in [(-0.06_f32, color, shade(PINK, 1.5)), (0.06, COCOA, CREAM)] {
        upright(
            it,
            at(x, 0.0, 0.0),
            &[(0.0, 0.03), (0.05, 0.042), (0.05, 0.038)],
            12,
            shade(BLUE, 2.0),
        );
        orbs(it, one, &[[x - 0.014, 0.06, 0.0, 0.05, 0.05, 0.055]]);
        orbs(it, two, &[[x + 0.016, 0.062, 0.005, 0.05, 0.05, 0.05]]);
        rods(
            it,
            0.003,
            RED,
            &[[x + 0.01, 0.06, -0.01, x + 0.05, 0.12, -0.03]],
        );
        two_sided(
            it,
            &[
                at(x - 0.02, 0.07, 0.01),
                at(x, 0.07, 0.015),
                at(x - 0.03, 0.13, 0.02),
            ],
            CRUST,
        );
    }
}

/// A tray of small bites for a party.
pub(crate) fn tray_of_canapes(it: &mut Solid, color: Color) {
    cans(it, color, &[[0.0, 0.0, 0.0, 0.19, 0.008]]);
    rings(it, Vec3::Y, (0.19, 0.006), color, &[[0.0, 0.01, 0.0]]);
    for (sin, cos, number) in turns(10) {
        let (x, z) = (sin * 0.14, cos * 0.14);
        cans(it, CRUST, &[[x, 0.008, z, 0.024, 0.01]]);
        orbs(
            it,
            [RED, shade(GREEN, 1.4), shade(PINK, 1.2)][usize::from(number % 3)],
            &[[x, 0.024, z, 0.032, 0.018, 0.032]],
        );
        rods(it, 0.0015, WOOD, &[[x, 0.02, z, x, 0.07, z]]);
    }
    for (sin, cos, _) in turns(5) {
        boxes(
            it,
            CREAM,
            &[[sin * 0.06, 0.008, cos * 0.06, 0.035, 0.02, 0.035]],
        );
        orbs(
            it,
            RED,
            &[[sin * 0.06, 0.034, cos * 0.06, 0.022, 0.016, 0.022]],
        );
    }
    orbs(it, shade(LEAF, 1.5), &[[0.0, 0.02, 0.0, 0.04, 0.03, 0.04]]);
}
