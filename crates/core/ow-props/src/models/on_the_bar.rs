//! Small things on a bar.

use super::bits::{
    BRASS, CREAM, DARK, GREEN, PANE, RED, YELLOW, bowl, each, gay, turned, turns, upright,
};
use super::fits::{boxes, cans, orbs, rings, rods};
use super::parts::{strewn, words};
use super::{STEEL, WHITE, WOOD, at};
use crate::solid::{Color, Solid, shade};
use ow_math::Vec3;

/// A shaker with a strainer.
pub(crate) fn cocktail_shaker(it: &mut Solid, color: Color) {
    upright(
        it,
        at(0.0, 0.0, 0.0),
        &[
            (0.0, 0.035),
            (0.14, 0.045),
            (0.145, 0.046),
            (0.16, 0.044),
            (0.2, 0.025),
            (0.205, 0.026),
            (0.235, 0.024),
            (0.24, 0.018),
        ],
        16,
        color,
    );
    cans(it, STEEL, &[[0.11, 0.01, 0.02, 0.036, 0.004]]);
    rods(it, 0.005, STEEL, &[[0.11, 0.012, 0.02, 0.11, 0.012, -0.12]]);
    rings(it, Vec3::Y, (0.038, 0.005), STEEL, &[[0.11, 0.012, 0.02]]);
}

/// A bucket of ice with a bottle.
pub(crate) fn ice_bucket(it: &mut Solid, color: Color) {
    upright(
        it,
        at(0.0, 0.0, 0.0),
        &[
            (0.0, 0.08),
            (0.02, 0.085),
            (0.2, 0.11),
            (0.205, 0.115),
            (0.205, 0.102),
            (0.15, 0.1),
        ],
        18,
        color,
    );
    for number in 0..14_u8 {
        let (x, z) = strewn(number);
        turned(
            it,
            at(x * 0.14 - 0.07, 0.175 + z * 0.02, z * 0.14 - 0.07),
            (Vec3::Y, x * 5.0),
            |it| it.block(Vec3::ZERO, at(0.035, 0.035, 0.035), PANE),
        );
    }
    turned(it, at(0.02, 0.1, 0.0), (Vec3::Z, -0.3), |it| {
        it.turned(
            (Vec3::ZERO, Vec3::Y),
            &[
                (0.0, 0.04),
                (0.14, 0.04),
                (0.21, 0.016),
                (0.28, 0.016),
                (0.29, 0.019),
            ],
            12,
            shade(GREEN, 0.6),
        )
    });
    rings(
        it,
        Vec3::X,
        (0.02, 0.004),
        shade(color, 0.8),
        &[[0.118, 0.165, 0.0], [-0.118, 0.165, 0.0]],
    );
}

/// A tray of small glasses.
pub(crate) fn shot_glasses(it: &mut Solid, _color: Color) {
    boxes(it, WOOD, &[[0.0, 0.0, 0.0, 0.36, 0.015, 0.2]]);
    for (x, z, number) in each(4, 2) {
        upright(
            it,
            at(x * 0.08, 0.015, z * 0.09),
            &[(0.0, 0.019), (0.055, 0.025), (0.055, 0.021), (0.045, 0.02)],
            9,
            PANE,
        );
        cans(
            it,
            shade(gay(number), 1.3),
            &[[x * 0.08, 0.05, z * 0.09, 0.0205, 0.004]],
        );
    }
}

/// Three mugs of beer.
pub(crate) fn beer_mugs(it: &mut Solid, color: Color) {
    for (x, z, number) in [(-0.11_f32, 0.0_f32, 0_u8), (0.03, 0.06, 1), (0.1, -0.08, 2)] {
        upright(
            it,
            at(x, 0.0, z),
            &[(0.0, 0.042), (0.13, 0.044)],
            12,
            shade(color, 1.0 - f32::from(number) * 0.15),
        );
        upright(
            it,
            at(x, 0.13, z),
            &[(0.0, 0.046), (0.02, 0.048), (0.03, 0.03)],
            12,
            CREAM,
        );
        it.pipe(
            &[
                at(x + 0.042, 0.11, z),
                at(x + 0.08, 0.1, z),
                at(x + 0.08, 0.04, z),
                at(x + 0.042, 0.03, z),
            ],
            0.007,
            6,
            PANE,
        );
        for (sin, cos, _) in turns(8) {
            boxes(
                it,
                PANE,
                &[[x + sin * 0.044, 0.01, z + cos * 0.044, 0.008, 0.11, 0.008]],
            );
        }
    }
}

/// A cut glass decanter with two tumblers.
pub(crate) fn whiskey_decanter(it: &mut Solid, color: Color) {
    boxes(it, DARK, &[[0.0, 0.0, 0.0, 0.34, 0.012, 0.2]]);
    upright(
        it,
        at(-0.06, 0.012, 0.02),
        &[
            (0.0, 0.05),
            (0.005, 0.055),
            (0.1, 0.055),
            (0.13, 0.02),
            (0.17, 0.018),
            (0.18, 0.026),
        ],
        8,
        PANE,
    );
    upright(
        it,
        at(-0.06, 0.02, 0.02),
        &[(0.0, 0.056), (0.05, 0.056)],
        8,
        color,
    );
    orbs(it, PANE, &[[-0.06, 0.215, 0.02, 0.045, 0.05, 0.045]]);
    for (x, z) in [(0.06_f32, -0.03_f32), (0.12, 0.05)] {
        upright(
            it,
            at(x, 0.012, z),
            &[(0.0, 0.032), (0.075, 0.036), (0.075, 0.031), (0.03, 0.03)],
            8,
            PANE,
        );
        upright(
            it,
            at(x, 0.016, z),
            &[(0.0, 0.033), (0.022, 0.0335)],
            8,
            color,
        );
    }
}

/// Six bottles of beer.
pub(crate) fn row_of_beer_bottles(it: &mut Solid, color: Color) {
    for (x, _, number) in each(6, 1) {
        upright(
            it,
            at(x * 0.075, 0.0, 0.0),
            &[
                (0.0, 0.03),
                (0.12, 0.031),
                (0.17, 0.013),
                (0.225, 0.012),
                (0.23, 0.015),
                (0.238, 0.014),
            ],
            10,
            if number % 2 == 0 {
                color
            } else {
                shade(GREEN, 0.8)
            },
        );
        cans(
            it,
            shade(gay(number), 1.2),
            &[[x * 0.075, 0.04, 0.0, 0.0318, 0.06]],
        );
    }
}

/// Lemons and limes cut for drinks.
pub(crate) fn sliced_lemons(it: &mut Solid, color: Color) {
    boxes(it, WOOD, &[[0.0, 0.0, 0.0, 0.32, 0.018, 0.2]]);
    for (x, z, number) in [
        (-0.1_f32, 0.03_f32, 0_u8),
        (-0.05, -0.04, 1),
        (0.01, 0.03, 0),
        (-0.12, -0.05, 0),
        (0.04, -0.04, 1),
    ] {
        cans(
            it,
            if number == 0 {
                color
            } else {
                shade(GREEN, 2.0)
            },
            &[[x, 0.018, z, 0.032, 0.008]],
        );
        cans(it, CREAM, &[[x, 0.0255, z, 0.026, 0.002]]);
    }
    orbs(it, color, &[[0.11, 0.045, 0.03, 0.07, 0.055, 0.055]]);
    orbs(
        it,
        shade(GREEN, 1.6),
        &[[0.1, 0.043, -0.045, 0.06, 0.05, 0.05]],
    );
    boxes(it, STEEL, &[[-0.02, 0.018, 0.08, 0.2, 0.004, 0.02]]);
    boxes(it, DARK, &[[0.12, 0.018, 0.08, 0.09, 0.014, 0.02]]);
}

/// Bowls of nuts, olives and crisps.
pub(crate) fn bar_nuts(it: &mut Solid, color: Color) {
    for (x, z, number) in [
        (-0.13_f32, 0.0_f32, 0_u8),
        (0.03, 0.05, 1),
        (0.13, -0.05, 2),
    ] {
        bowl(
            it,
            at(x, 0.0, z),
            (0.065, 0.045),
            if number == 1 { WHITE } else { DARK },
        );
        let tone = [color, shade(GREEN, 1.2), shade(YELLOW, 1.1)][usize::from(number)];
        for (sin, cos, piece) in turns(7) {
            orbs(
                it,
                tone,
                &[[
                    x + sin * 0.03,
                    0.042,
                    z + cos * 0.03,
                    0.026,
                    0.022 + f32::from(piece % 2) * 0.008,
                    0.02,
                ]],
            );
        }
        orbs(it, tone, &[[x, 0.05, z, 0.03, 0.026, 0.026]]);
    }
}

/// A jar with coins and notes in it.
pub(crate) fn tip_jar(it: &mut Solid, color: Color) {
    upright(
        it,
        at(0.0, 0.0, 0.0),
        &[
            (0.0, 0.05),
            (0.01, 0.055),
            (0.12, 0.055),
            (0.14, 0.045),
            (0.155, 0.046),
            (0.155, 0.04),
        ],
        14,
        color,
    );
    upright(
        it,
        at(0.0, 0.01, 0.0),
        &[(0.0, 0.056), (0.03, 0.056)],
        14,
        BRASS,
    );
    boxes(
        it,
        shade(GREEN, 2.5),
        &[
            [0.0, 0.13, 0.01, 0.05, 0.08, 0.004],
            [0.015, 0.13, -0.015, 0.004, 0.07, 0.05],
        ],
    );
    boxes(it, WHITE, &[[0.0, 0.05, -0.056, 0.07, 0.05, 0.004]]);
    words(it, at(0.0, 0.075, -0.06), 0.018, "TIPS", RED);
}
