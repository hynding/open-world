//! Dishes for a feast.

use super::bits::{
    COCOA, CREAM, CRUST, DARK, GREEN, LEAF, ORANGE, PANE, RED, WALNUT, YELLOW, cube, cushion, dish,
    drum, each, leaf, orb, rod, settle, slab, stone_as, turned, turns, upright,
};
use super::{IRON, STEEL, WHITE, WOOD, at};
use crate::solid::{Color, Solid, shade};
use ow_math::Vec3;
use std::f32::consts::{FRAC_PI_2, TAU};

/// A lobster on a dish.
pub(crate) fn lobster(it: &mut Solid, color: Color) {
    dish(it, Vec3::ZERO, 0.17, WHITE);
    for part in 0..6_u8 {
        let share = f32::from(part);
        orb(
            it,
            at(0.0, 0.035, 0.0 + share * 0.022),
            at(0.062 - 0.005 * share, 0.04, 0.034),
            9,
            shade(color, 0.9 + 0.1 * f32::from(part % 2)),
        );
    }
    orb(it, at(0.0, 0.038, -0.045), at(0.066, 0.046, 0.1), 11, color);
    for side in [-1.0_f32, 1.0] {
        leaf(
            it,
            at(side * 0.01, 0.03, 0.12),
            at(side * 0.04, 0.03, 0.155),
            0.03,
            color,
        );
        it.pipe(
            &[
                at(side * 0.025, 0.035, -0.07),
                at(side * 0.07, 0.045, -0.085),
                at(side * 0.075, 0.04, -0.115),
            ],
            0.007,
            6,
            color,
        );
        orb(
            it,
            at(side * 0.072, 0.04, -0.135),
            at(0.038, 0.028, 0.065),
            8,
            color,
        );
        for leg in 0..3_u8 {
            let z = -0.05 + 0.025 * f32::from(leg);
            it.pipe(
                &[
                    at(side * 0.025, 0.035, z),
                    at(side * 0.06, 0.045, z + 0.005),
                    at(side * 0.085, 0.02, z + 0.015),
                ],
                0.004,
                5,
                color,
            );
        }
        it.pipe(
            &[
                at(side * 0.01, 0.05, -0.09),
                at(side * 0.03, 0.07, -0.14),
                at(side * 0.07, 0.06, -0.165),
            ],
            0.0018,
            4,
            color,
        );
        orb(it, at(side * 0.014, 0.055, -0.088), cube(0.009), 6, DARK);
    }
    for turn in [0.4_f32, 2.3] {
        let (sin, cos) = turn.sin_cos();
        it.turned(
            (at(cos * 0.12, 0.025, sin * 0.11), Vec3::Y),
            &[(0.0, 0.022), (0.014, 0.018)],
            10,
            YELLOW,
        );
    }
    settle(it);
}

/// Oysters on ice.
pub(crate) fn oysters(it: &mut Solid, color: Color) {
    dish(it, Vec3::ZERO, 0.17, STEEL);
    drum(
        it,
        at(0.0, 0.012, 0.0),
        (0.135, 0.014),
        [0.7, 0.8, 0.83, 1.0],
    );
    for (sin, cos, number) in turns(8) {
        let middle = at(sin * 0.1, 0.034, cos * 0.1);
        turned(it, middle, (Vec3::Y, (-sin).atan2(-cos)), |it| {
            stone_as(
                it,
                Vec3::ZERO,
                at(0.05, 0.022, 0.075),
                (number, 10, 0.16),
                color,
            );
            orb(it, at(0.0, 0.007, 0.002), at(0.036, 0.012, 0.056), 9, WHITE);
            orb(
                it,
                at(0.0, 0.012, 0.004),
                at(0.022, 0.008, 0.034),
                8,
                [0.5, 0.42, 0.33, 1.0],
            );
        });
    }
    for turn in 0..3_u8 {
        let (sin, cos) = (f32::from(turn) * 2.1).sin_cos();
        orb(
            it,
            at(sin * 0.022, 0.035, cos * 0.022),
            at(0.034, 0.026, 0.026),
            8,
            YELLOW,
        );
    }
    settle(it);
}

/// Paella in its pan.
pub(crate) fn paella(it: &mut Solid, color: Color) {
    upright(
        it,
        Vec3::ZERO,
        &[(0.0, 0.18), (0.045, 0.215), (0.045, 0.205), (0.015, 0.18)],
        24,
        IRON,
    );
    drum(it, at(0.0, 0.012, 0.0), (0.196, 0.022), color);
    for side in [-1.0_f32, 1.0] {
        it.pipe(
            &[
                at(side * 0.21, 0.04, -0.035),
                at(side * 0.245, 0.055, -0.02),
                at(side * 0.245, 0.055, 0.02),
                at(side * 0.21, 0.04, 0.035),
            ],
            0.006,
            6,
            IRON,
        );
    }
    for number in 0..7_u8 {
        let (sin, cos) = (TAU * f32::from(number) / 7.0).sin_cos();
        it.pipe(
            &[
                at(sin * 0.09, 0.04, cos * 0.09),
                at(sin * 0.12 + cos * 0.02, 0.05, cos * 0.12 - sin * 0.02),
                at(sin * 0.15, 0.045, cos * 0.15),
                at(sin * 0.165 - cos * 0.025, 0.04, cos * 0.165 + sin * 0.025),
            ],
            0.009,
            6,
            [0.75, 0.25, 0.1, 1.0],
        );
        let (sin, cos) = (TAU * (f32::from(number) + 0.5) / 7.0).sin_cos();
        turned(
            it,
            at(sin * 0.155, 0.042, cos * 0.155),
            (Vec3::Y, f32::from(number)),
            |it| orb(it, Vec3::ZERO, at(0.022, 0.02, 0.045), 8, DARK),
        );
    }
    for number in 0..16_u8 {
        let (sin, cos) = (f32::from(number) * 2.4).sin_cos();
        let out = 0.045 * f32::from(number).sqrt();
        orb(
            it,
            at(sin * out, 0.036, cos * out),
            cube(0.013),
            6,
            if number % 3 == 0 { RED } else { GREEN },
        );
    }
    for (sin, cos, _) in turns(4) {
        it.turned(
            (at(sin * 0.05, 0.034, cos * 0.05), Vec3::Y),
            &[(0.0, 0.02), (0.012, 0.014)],
            8,
            YELLOW,
        );
    }
    settle(it);
}

/// Shrimps in a glass.
pub(crate) fn shrimp_cocktail(it: &mut Solid, color: Color) {
    upright(
        it,
        Vec3::ZERO,
        &[
            (0.0, 0.035),
            (0.006, 0.034),
            (0.012, 0.007),
            (0.06, 0.007),
            (0.075, 0.03),
            (0.13, 0.055),
            (0.13, 0.051),
            (0.11, 0.04),
        ],
        16,
        PANE,
    );
    orb(
        it,
        at(0.0, 0.118, 0.0),
        at(0.092, 0.04, 0.092),
        10,
        [0.6, 0.1, 0.04, 1.0],
    );
    for (sin, cos, _) in turns(6) {
        it.pipe(
            &[
                at(sin * 0.032, 0.112, cos * 0.032),
                at(sin * 0.038, 0.136, cos * 0.038),
                at(sin * 0.054, 0.148, cos * 0.054),
                at(sin * 0.071, 0.136, cos * 0.071),
                at(sin * 0.075, 0.112, cos * 0.075),
            ],
            0.0075,
            7,
            color,
        );
    }
    leaf(it, at(0.0, 0.13, 0.0), at(0.015, 0.18, 0.015), 0.03, LEAF);
    settle(it);
}

/// A roast turkey.
pub(crate) fn turkey(it: &mut Solid, color: Color) {
    dish(it, Vec3::ZERO, 0.25, WHITE);
    orb(it, at(0.0, 0.12, 0.02), at(0.26, 0.2, 0.32), 16, color);
    orb(
        it,
        at(0.0, 0.15, -0.06),
        at(0.2, 0.16, 0.2),
        14,
        shade(color, 1.12),
    );
    for side in [-1.0_f32, 1.0] {
        it.turned(
            (at(side * 0.11, 0.09, 0.0), at(side * 0.28, 0.25, 1.0)),
            &[(0.0, 0.045), (0.05, 0.055), (0.13, 0.03), (0.17, 0.016)],
            11,
            color,
        );
        it.turned(
            (at(side * 0.15, 0.13, 0.155), at(side * 0.28, 0.25, 1.0)),
            &[(0.0, 0.011), (0.045, 0.011), (0.05, 0.018), (0.06, 0.016)],
            8,
            CREAM,
        );
        orb(
            it,
            at(side * 0.14, 0.12, -0.06),
            at(0.06, 0.06, 0.15),
            9,
            color,
        );
    }
    for (sin, cos, number) in turns(10) {
        let place = at(sin * 0.2, 0.03, cos * 0.2);
        if number % 2 == 0 {
            orb(it, place, cube(0.045), 8, ORANGE);
        } else {
            leaf(
                it,
                place,
                place + at(sin * 0.05, 0.015, cos * 0.05),
                0.05,
                LEAF,
            );
        }
    }
    settle(it);
}

/// A ham with cloves.
pub(crate) fn glazed_ham(it: &mut Solid, color: Color) {
    slab(it, at(0.0, 0.012, 0.0), at(0.42, 0.024, 0.26), WOOD);
    it.turned(
        (at(-0.13, 0.1, 0.0), Vec3::X),
        &[
            (0.0, 0.07),
            (0.004, 0.08),
            (0.12, 0.085),
            (0.22, 0.055),
            (0.27, 0.025),
        ],
        18,
        color,
    );
    it.turned(
        (at(-0.1315, 0.1, 0.0), Vec3::X),
        &[(0.0, 0.068), (0.002, 0.07)],
        18,
        [0.75, 0.38, 0.33, 1.0],
    );
    it.turned(
        (at(-0.134, 0.11, 0.01), Vec3::X),
        &[(0.0, 0.016), (0.003, 0.016)],
        10,
        CREAM,
    );
    it.bar(at(0.13, 0.1, 0.0), at(0.19, 0.1, 0.0), 0.013, 8, CREAM);
    for (sin, cos, _) in turns(10) {
        for (x, r) in [
            (-0.09, 0.083),
            (-0.05, 0.085),
            (-0.01, 0.086),
            (0.03, 0.073),
        ] {
            if cos < 0.75 {
                orb(it, at(x, 0.1 - cos * r, sin * r), cube(0.008), 5, COCOA);
            }
        }
    }
    for (x, z) in [(-0.14, -0.1), (-0.165, -0.095), (-0.15, 0.1)] {
        drum(it, at(x, 0.024, z), (0.026, 0.01), YELLOW);
    }
    settle(it);
}

/// Ribs on a board.
pub(crate) fn ribs(it: &mut Solid, color: Color) {
    slab(it, at(0.0, 0.012, 0.0), at(0.42, 0.024, 0.26), WALNUT);
    for (x, _, number) in each(9, 1) {
        let bow = 0.012 * (4.0 - x.abs()) * 0.4;
        cushion(
            it,
            at(x * 0.032, 0.042 + bow, 0.0),
            at(0.037, 0.034, 0.16),
            shade(color, 0.85 + 0.12 * f32::from(number % 3)),
        );
        it.bar(
            at(x * 0.032, 0.042 + bow, -0.105),
            at(x * 0.032, 0.042 + bow, 0.1),
            0.006,
            6,
            CREAM,
        );
    }
    upright(
        it,
        at(0.17, 0.024, -0.08),
        &[(0.0, 0.02), (0.028, 0.03), (0.028, 0.026), (0.02, 0.024)],
        12,
        WHITE,
    );
    drum(
        it,
        at(0.17, 0.03, -0.08),
        (0.025, 0.014),
        [0.3, 0.04, 0.02, 1.0],
    );
    settle(it);
}

/// Cheese and grapes on a board.
pub(crate) fn cheese_board(it: &mut Solid, color: Color) {
    slab(it, at(0.0, 0.012, 0.0), at(0.42, 0.024, 0.28), WOOD);
    it.turned(
        (at(-0.12, 0.024, 0.05), Vec3::Y),
        &[(0.0, 0.062), (0.038, 0.062)],
        18,
        CREAM,
    );
    turned(it, at(0.05, 0.057, 0.06), (Vec3::X, FRAC_PI_2), |it| {
        it.plate(
            Vec3::ZERO,
            &[(-0.06, -0.04), (0.06, -0.04), (0.0, 0.07)],
            0.06,
            (color, color),
        )
    });
    for (x, y, z) in [(0.02, 0.06, 0.02), (0.07, 0.05, 0.02), (0.05, 0.075, 0.018)] {
        orb(it, at(x, y, z), cube(0.014), 6, shade(color, 0.55));
    }
    for step in 0..4_u8 {
        turned(
            it,
            at(-0.15 + 0.032 * f32::from(step), 0.034, -0.085),
            (Vec3::Z, 0.3),
            |it| it.block(Vec3::ZERO, at(0.05, 0.004, 0.05), CRUST),
        );
    }
    for number in 0..20_u8 {
        let (sin, cos) = (f32::from(number) * 2.4).sin_cos();
        let out = 0.0095 * f32::from(number).sqrt();
        orb(
            it,
            at(
                0.145 + sin * out,
                0.055 - 0.0012 * f32::from(number),
                -0.03 + cos * out * 1.5,
            ),
            cube(0.021),
            7,
            [0.22, 0.04, 0.2, 1.0],
        );
    }
    slab(it, at(0.04, 0.03, -0.09), at(0.1, 0.004, 0.018), STEEL);
    rod(
        it,
        at(0.09, 0.033, -0.09),
        at(0.16, 0.033, -0.09),
        0.008,
        WALNUT,
    );
    settle(it);
}

/// Lasagna in its dish.
pub(crate) fn lasagna(it: &mut Solid, color: Color) {
    for (x, z, size) in [
        (0.0, -0.095, at(0.34, 0.07, 0.012)),
        (0.0, 0.095, at(0.34, 0.07, 0.012)),
        (-0.164, 0.0, at(0.012, 0.07, 0.19)),
        (0.164, 0.0, at(0.012, 0.07, 0.19)),
    ] {
        slab(it, at(x, 0.035, z), size, [0.1, 0.25, 0.35, 1.0]);
    }
    it.block(
        at(0.0, 0.006, 0.0),
        at(0.33, 0.012, 0.19),
        [0.1, 0.25, 0.35, 1.0],
    );
    for layer in 0..4_u8 {
        it.block(
            at(-0.04, 0.018 + 0.0125 * f32::from(layer), 0.0),
            at(0.24, 0.0125, 0.178),
            if layer % 2 == 0 { color } else { CREAM },
        );
    }
    stone_as(
        it,
        at(-0.04, 0.062, 0.0),
        at(0.24, 0.022, 0.178),
        (4, 14, 0.1),
        [0.75, 0.45, 0.1, 1.0],
    );
    for (x, z, number) in each(4, 3) {
        orb(
            it,
            at(-0.04 + x * 0.045, 0.07, z * 0.045),
            at(0.022, 0.008, 0.02),
            6,
            if number % 2 == 0 { color } else { CRUST },
        );
    }
    for x in [-0.185, 0.185] {
        slab(
            it,
            at(x, 0.06, 0.0),
            at(0.04, 0.014, 0.09),
            [0.1, 0.25, 0.35, 1.0],
        );
    }
    settle(it);
}
