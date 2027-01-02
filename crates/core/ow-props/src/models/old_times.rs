//! Things of old times that museums show.

use super::bits::{
    BLUE, BRASS, CLAY, CREAM, DARK, GREEN, RED, YELLOW, corners, each, turns, two_sided, upright,
};
use super::fits::{boxes, cans, orbs, rings, rods};
use super::parts::strewn;
use super::{IRON, STEEL, WHITE, WOOD, at};
use crate::solid::{Color, Solid, shade};
use ow_math::Vec3;
use std::f32::consts::TAU;

/// The armour of a samurai on its stand.
pub(crate) fn samurai_armour(it: &mut Solid, color: Color) {
    boxes(it, shade(WOOD, 0.5), &[[0.0, 0.0, 0.0, 0.8, 0.35, 0.6]]);
    upright(
        it,
        at(0.0, 0.35, 0.0),
        &[(0.0, 0.3), (0.35, 0.24), (0.4, 0.22)],
        12,
        color,
    );
    for (sin, cos, number) in turns(8) {
        two_sided(
            it,
            &[
                at(sin * 0.24 - cos * 0.1, 0.75, cos * 0.2 + sin * 0.1),
                at(sin * 0.24 + cos * 0.1, 0.75, cos * 0.2 - sin * 0.1),
                at(sin * 0.36 + cos * 0.13, 0.4, cos * 0.32 - sin * 0.13),
                at(sin * 0.36 - cos * 0.13, 0.4, cos * 0.32 + sin * 0.13),
            ],
            if number % 2 == 0 { color } else { DARK },
        );
    }
    it.bevelled(at(0.0, 0.98, 0.0), at(0.5, 0.48, 0.3), 0.06, DARK);
    for level in 0..5_u8 {
        boxes(
            it,
            color,
            &[[
                0.0,
                0.78 + f32::from(level) * 0.09,
                -0.153,
                0.44,
                0.035,
                0.01,
            ]],
        );
    }
    for side in [-1.0_f32, 1.0] {
        for level in 0..4_u8 {
            boxes(
                it,
                if level % 2 == 0 { color } else { DARK },
                &[[
                    side * (0.34 + f32::from(level) * 0.015),
                    1.06 - f32::from(level) * 0.09,
                    0.0,
                    0.05,
                    0.09,
                    0.28,
                ]],
            );
        }
        rods(
            it,
            0.05,
            DARK,
            &[[side * 0.3, 1.1, 0.0, side * 0.38, 0.75, -0.15]],
        );
    }
    orbs(it, CLAY, &[[0.0, 1.42, 0.0, 0.22, 0.28, 0.22]]);
    orbs(it, DARK, &[[0.0, 1.58, 0.0, 0.3, 0.24, 0.32]]);
    upright(
        it,
        at(0.0, 1.5, 0.02),
        &[(0.0, 0.26), (0.08, 0.16)],
        12,
        DARK,
    );
    for side in [-1.0_f32, 1.0] {
        two_sided(
            it,
            &[
                at(side * 0.03, 1.56, -0.15),
                at(side * 0.2, 1.85, -0.16),
                at(side * 0.12, 1.56, -0.15),
            ],
            BRASS,
        );
    }
}

/// The skeleton of a whale on stands.
pub(crate) fn whale_skeleton(it: &mut Solid, color: Color) {
    for piece in 0..20_u8 {
        let z = f32::from(piece) * 0.33 - 2.2;
        let size = 0.2 - (f32::from(piece) - 8.0).abs() * 0.006;
        it.bevelled(
            at(0.0, 1.7 + (z * 0.5).sin() * 0.12, z),
            at(size * 1.3, size, 0.22),
            0.03,
            shade(color, 0.95),
        );
        two_sided(
            it,
            &[
                at(0.0, 1.75, z - 0.05),
                at(0.0, 1.75, z + 0.05),
                at(0.0, 2.05 - f32::from(piece) * 0.01, z + 0.12),
            ],
            color,
        );
    }
    for piece in 0..9_u8 {
        let (z, wide) = (
            f32::from(piece) * 0.3 - 1.9,
            0.62 - (f32::from(piece) - 3.0).abs() * 0.05,
        );
        it.pipe(
            &[
                at(0.05, 1.72, z),
                at(wide, 1.55, z + 0.1),
                at(wide * 1.05, 1.1, z + 0.2),
                at(wide * 0.5, 0.75, z + 0.25),
            ],
            0.03,
            6,
            color,
        );
        it.pipe(
            &[
                at(-0.05, 1.72, z),
                at(-wide, 1.55, z + 0.1),
                at(-wide * 1.05, 1.1, z + 0.2),
                at(-wide * 0.5, 0.75, z + 0.25),
            ],
            0.03,
            6,
            color,
        );
    }
    it.pipe(
        &[
            at(0.35, 1.45, -2.3),
            at(0.55, 1.35, -3.2),
            at(0.3, 1.3, -4.2),
            at(0.03, 1.3, -4.7),
        ],
        0.09,
        6,
        color,
    );
    it.pipe(
        &[
            at(-0.35, 1.45, -2.3),
            at(-0.55, 1.35, -3.2),
            at(-0.3, 1.3, -4.2),
            at(-0.03, 1.3, -4.7),
        ],
        0.09,
        6,
        color,
    );
    it.turned(
        (at(0.0, 1.8, -2.3), at(0.0, -0.12, -1.0)),
        &[
            (0.0, 0.3),
            (0.5, 0.42),
            (1.0, 0.25),
            (1.8, 0.12),
            (2.4, 0.03),
        ],
        12,
        color,
    );
    for side in [-1.0_f32, 1.0] {
        for finger in 0..4_u8 {
            rods(
                it,
                0.025,
                color,
                &[
                    [
                        side * 0.6,
                        1.3,
                        -1.9,
                        side * (1.0 + f32::from(finger) * 0.07),
                        1.0 - f32::from(finger) * 0.05,
                        -1.6 + f32::from(finger) * 0.15,
                    ],
                    [
                        side * (1.0 + f32::from(finger) * 0.07),
                        1.0 - f32::from(finger) * 0.05,
                        -1.6 + f32::from(finger) * 0.15,
                        side * (1.3 + f32::from(finger) * 0.05),
                        0.85,
                        -1.2 + f32::from(finger) * 0.2,
                    ],
                ],
            );
        }
    }
    for z in [-3.0_f32, -0.5, 2.5] {
        cans(it, IRON, &[[0.0, 0.0, z, 0.25, 0.04]]);
        rods(it, 0.03, IRON, &[[0.0, 0.0, z, 0.0, 1.65, z]]);
    }
}

/// The bones of a dinosaur with three horns.
pub(crate) fn horned_dinosaur(it: &mut Solid, color: Color) {
    boxes(it, DARK, &[[0.0, 0.0, 0.2, 2.2, 0.15, 5.0]]);
    for piece in 0..12_u8 {
        let z = f32::from(piece) * 0.28 - 0.9;
        let y = 1.65 - (z - 0.4).powi(2) * 0.11;
        it.bevelled(at(0.0, y, z), at(0.15, 0.15, 0.18), 0.03, color);
        if piece < 7 {
            it.pipe(
                &[
                    at(0.05, y, z),
                    at(0.52, y - 0.2, z),
                    at(0.58, y - 0.65, z + 0.05),
                    at(0.3, y - 0.95, z + 0.05),
                ],
                0.03,
                6,
                color,
            );
            it.pipe(
                &[
                    at(-0.05, y, z),
                    at(-0.52, y - 0.2, z),
                    at(-0.58, y - 0.65, z + 0.05),
                    at(-0.3, y - 0.95, z + 0.05),
                ],
                0.03,
                6,
                color,
            );
        }
    }
    for (z, high) in [(-0.7_f32, 1.1_f32), (1.0, 1.35)] {
        rods(
            it,
            0.07,
            color,
            &[
                [0.35, high, z, 0.55, 0.7, z - 0.1],
                [-0.35, high, z, -0.55, 0.7, z - 0.1],
                [0.55, 0.7, z - 0.1, 0.5, 0.25, z],
                [-0.55, 0.7, z - 0.1, -0.5, 0.25, z],
            ],
        );
        orbs(
            it,
            color,
            &[
                [0.5, 0.22, z - 0.08, 0.24, 0.14, 0.34],
                [-0.5, 0.22, z - 0.08, 0.24, 0.14, 0.34],
            ],
        );
        orbs(
            it,
            color,
            &[
                [0.55, 0.7, z - 0.1, 0.17, 0.17, 0.17],
                [-0.55, 0.7, z - 0.1, 0.17, 0.17, 0.17],
            ],
        );
    }
    it.ball(at(0.0, 1.35, -1.55), at(0.6, 0.6, 0.95), 14, &|way| {
        shade([0.5, 0.42, 0.3, 1.0], 1.0 + way.y * 0.15)
    });
    upright(
        it,
        at(0.0, 1.2, -2.2),
        &[(0.0, 0.02), (0.1, 0.12), (0.3, 0.14)],
        12,
        shade(color, 0.95),
    );
    for (sin, cos, number) in turns(12) {
        {
            let next = (f32::from(number) + 1.0) * TAU / 12.0;
            let (a, b) = (next.sin(), -next.cos());
            two_sided(
                it,
                &[
                    at(0.0, 1.55, -1.25),
                    at(sin * 0.72, 1.7 - cos * 0.68, -0.95),
                    at(a * 0.72, 1.7 - b * 0.68, -0.95),
                ],
                shade(color, 0.85),
            );
            orbs(
                it,
                color,
                &[[sin * 0.72, 1.7 - cos * 0.68, -0.95, 0.14, 0.14, 0.1]],
            );
        }
    }
    for (x, z, tall) in [
        (-0.22_f32, -1.75_f32, 0.85_f32),
        (0.22, -1.75, 0.85),
        (0.0, -2.1, 0.35),
    ] {
        it.turned(
            (at(x, 1.5, z), at(x * 0.5, 0.55, -1.0)),
            &[(0.0, 0.1), (tall * 0.6, 0.05), (tall, 0.0)],
            9,
            CREAM,
        );
    }
}

/// The dragon's head of an old ship.
pub(crate) fn viking_boat_prow(it: &mut Solid, color: Color) {
    boxes(it, DARK, &[[0.0, 0.0, 0.3, 1.2, 0.12, 2.6]]);
    for level in 0..5_u8 {
        let y = 0.15 + f32::from(level) * 0.17;
        for side in [-1.0_f32, 1.0] {
            two_sided(
                it,
                &[
                    at(0.0, y + 0.2, -0.75 - f32::from(level) * 0.05),
                    at(0.0, y + 0.38, -0.8 - f32::from(level) * 0.05),
                    at(side * (0.25 + f32::from(level) * 0.07), y + 0.2, 1.4),
                    at(side * (0.2 + f32::from(level) * 0.07), y, 1.4),
                ],
                shade(color, 0.85 + 0.15 * f32::from(level % 2)),
            );
        }
    }
    it.pipe(
        &[
            at(0.0, 0.15, 1.3),
            at(0.0, 0.2, -0.4),
            at(0.0, 0.7, -0.85),
            at(0.0, 1.4, -1.0),
            at(0.0, 2.0, -0.85),
            at(0.0, 2.3, -1.05),
        ],
        0.1,
        6,
        color,
    );
    it.bevelled(at(0.0, 2.36, -1.25), at(0.2, 0.2, 0.42), 0.05, color);
    boxes(
        it,
        shade(color, 0.8),
        &[[0.0, 2.17, -1.35, 0.16, 0.06, 0.36]],
    );
    for (_, z, _) in each(1, 5) {
        boxes(
            it,
            CREAM,
            &[[0.0, 2.23, -1.35 + z * 0.06, 0.15, 0.03, 0.02]],
        );
    }
    orbs(
        it,
        YELLOW,
        &[
            [0.1, 2.42, -1.25, 0.03, 0.06, 0.06],
            [-0.1, 2.42, -1.25, 0.03, 0.06, 0.06],
        ],
    );
    two_sided(
        it,
        &[
            at(0.0, 2.42, -1.05),
            at(0.0, 2.75, -0.8),
            at(0.0, 2.3, -0.9),
        ],
        color,
    );
    for level in 0..5_u8 {
        two_sided(
            it,
            &[
                at(0.0, 2.2 - f32::from(level) * 0.22, -0.84),
                at(0.0, 2.15 - f32::from(level) * 0.22, -0.62),
                at(0.0, 2.05 - f32::from(level) * 0.22, -0.82),
            ],
            RED,
        );
    }
}

/// An old engine that ran on steam.
pub(crate) fn steam_engine(it: &mut Solid, color: Color) {
    boxes(it, DARK, &[[0.0, 0.0, 0.0, 1.6, 0.2, 3.4]]);
    it.turned(
        (at(-0.3, 1.0, -1.5), Vec3::Z),
        &[(0.0, 0.3), (0.06, 0.46), (1.8, 0.46), (1.86, 0.3)],
        18,
        color,
    );
    for z in [-1.2_f32, -0.6, 0.0] {
        it.turned(
            (at(-0.3, 1.0, z), Vec3::Z),
            &[(0.0, 0.48), (0.05, 0.48)],
            18,
            BRASS,
        );
    }
    boxes(
        it,
        IRON,
        &[
            [-0.3, 0.2, 0.1, 0.6, 0.45, 0.2],
            [-0.3, 0.2, -0.1, 0.6, 0.45, 0.2],
        ],
    );
    cans(it, IRON, &[[-0.3, 1.4, -1.2, 0.12, 1.1]]);
    upright(
        it,
        at(-0.3, 2.45, -1.2),
        &[(0.0, 0.12), (0.12, 0.2), (0.14, 0.2)],
        14,
        BRASS,
    );
    rings(it, Vec3::X, (0.7, 0.06), RED, &[[0.55, 0.9, 0.9]]);
    for (sin, cos, _) in turns(6) {
        rods(
            it,
            0.03,
            RED,
            &[[0.55, 0.9, 0.9, 0.55, 0.9 + sin * 0.68, 0.9 + cos * 0.68]],
        );
    }
    rods(
        it,
        0.05,
        STEEL,
        &[
            [-0.5, 0.9, 0.9, 0.65, 0.9, 0.9],
            [0.3, 0.9, 0.9, 0.3, 0.95, -0.3],
        ],
    );
    it.turned(
        (at(0.3, 0.95, -0.9), Vec3::Z),
        &[(0.0, 0.17), (0.6, 0.17)],
        14,
        BRASS,
    );
    boxes(
        it,
        IRON,
        &[
            [0.42, 0.2, 0.9, 0.12, 0.65, 0.25],
            [-0.42, 0.2, 0.9, 0.12, 0.65, 0.25],
        ],
    );
    cans(it, BRASS, &[[-0.3, 1.45, -0.3, 0.06, 0.25]]);
    orbs(it, BRASS, &[[-0.3, 1.75, -0.3, 0.18, 0.18, 0.18]]);
    cans(it, WHITE, &[[-0.3, 1.44, 0.2, 0.08, 0.02]]);
}

/// A craft that landed on the moon.
pub(crate) fn moon_lander(it: &mut Solid, color: Color) {
    for (sin, cos, _) in turns(4) {
        let (x, z) = (sin * 1.5, cos * 1.5);
        upright(
            it,
            at(x, 0.0, z),
            &[(0.0, 0.26), (0.05, 0.3), (0.08, 0.12)],
            14,
            color,
        );
        rods(
            it,
            0.045,
            color,
            &[
                [x, 0.08, z, sin * 0.75, 1.5, cos * 0.75],
                [
                    x,
                    0.6,
                    z,
                    sin * 0.7 + cos * 0.3,
                    0.75,
                    cos * 0.7 + sin * 0.3,
                ],
                [
                    x,
                    0.6,
                    z,
                    sin * 0.7 - cos * 0.3,
                    0.75,
                    cos * 0.7 - sin * 0.3,
                ],
            ],
        );
    }
    upright(
        it,
        at(0.0, 0.7, 0.0),
        &[(0.0, 0.85), (0.75, 0.85)],
        8,
        color,
    );
    upright(it, at(0.0, 0.3, 0.0), &[(0.0, 0.36), (0.4, 0.14)], 14, IRON);
    it.bevelled(
        at(0.0, 1.9, 0.0),
        at(1.2, 0.9, 1.1),
        0.25,
        shade(STEEL, 1.2),
    );
    it.turned(
        (at(0.0, 1.85, -0.5), -Vec3::Z),
        &[(0.0, 0.5), (0.25, 0.42)],
        14,
        STEEL,
    );
    boxes(it, DARK, &[[0.0, 1.5, -0.76, 0.42, 0.45, 0.02]]);
    for side in [-1.0_f32, 1.0] {
        two_sided(
            it,
            &[
                at(side * 0.12, 2.15, -0.78),
                at(side * 0.35, 2.15, -0.72),
                at(side * 0.14, 1.98, -0.78),
            ],
            DARK,
        );
    }
    for (a, b) in corners(0.72, 0.55) {
        boxes(it, STEEL, &[[a, 1.75, b, 0.2, 0.16, 0.2]]);
    }
    rings(it, Vec3::Y, (0.22, 0.02), BRASS, &[[0.3, 2.6, 0.2]]);
    cans(it, STEEL, &[[0.3, 2.3, 0.2, 0.02, 0.35]]);
    cans(it, STEEL, &[[-0.3, 2.3, 0.1, 0.18, 0.15]]);
    for step in 0..6_u8 {
        rods(
            it,
            0.015,
            STEEL,
            &[[
                -0.16,
                0.25 + f32::from(step) * 0.2,
                -1.4 + f32::from(step) * 0.11,
                0.16,
                0.25 + f32::from(step) * 0.2,
                -1.4 + f32::from(step) * 0.11,
            ]],
        );
    }
}

/// A tall stone with very old writing.
pub(crate) fn stone_tablet(it: &mut Solid, color: Color) {
    boxes(it, DARK, &[[0.0, 0.0, 0.0, 1.0, 0.3, 0.6]]);
    boxes(it, color, &[[0.0, 0.3, 0.0, 0.8, 1.3, 0.22]]);
    it.turned(
        (at(0.0, 1.6, -0.11), Vec3::Z),
        &[(0.0, 0.4), (0.22, 0.4)],
        20,
        color,
    );
    for (x, y, number) in each(9, 12) {
        let (a, b) = strewn(number);
        boxes(
            it,
            shade(color, 0.55),
            &[[
                x * 0.075,
                0.95 + y * 0.1,
                -0.112,
                0.02 + a * 0.03,
                0.015 + b * 0.05,
                0.005,
            ]],
        );
    }
    rings(
        it,
        Vec3::Z,
        (0.14, 0.015),
        shade(color, 0.6),
        &[[0.0, 1.75, -0.112]],
    );
    for (sin, cos, _) in turns(8) {
        boxes(
            it,
            shade(color, 0.6),
            &[[sin * 0.22, 1.74 + cos * 0.22, -0.112, 0.03, 0.03, 0.005]],
        );
    }
}

/// A tall pole carved with animals.
pub(crate) fn totem_pole(it: &mut Solid, color: Color) {
    cans(it, DARK, &[[0.0, 0.0, 0.0, 0.6, 0.12]]);
    for (level, tone) in [(0_u8, color), (1, CLAY), (2, color)] {
        let y = 0.12 + f32::from(level) * 1.05;
        upright(
            it,
            at(0.0, y, 0.0),
            &[(0.0, 0.33), (0.95, 0.3), (1.05, 0.26)],
            14,
            tone,
        );
        orbs(
            it,
            WHITE,
            &[
                [0.12, y + 0.75, -0.27, 0.16, 0.13, 0.08],
                [-0.12, y + 0.75, -0.27, 0.16, 0.13, 0.08],
            ],
        );
        orbs(
            it,
            DARK,
            &[
                [0.12, y + 0.75, -0.305, 0.07, 0.07, 0.05],
                [-0.12, y + 0.75, -0.305, 0.07, 0.07, 0.05],
            ],
        );
        it.turned(
            (at(0.0, y + 0.55, -0.25), at(0.0, -0.25, -1.0)),
            &[(0.0, 0.11), (0.3, 0.03)],
            7,
            if level == 1 { YELLOW } else { BLUE },
        );
        boxes(it, RED, &[[0.0, y + 0.25, -0.31, 0.34, 0.08, 0.05]]);
        boxes(it, WHITE, &[[0.0, y + 0.28, -0.335, 0.28, 0.03, 0.02]]);
        boxes(
            it,
            GREEN,
            &[
                [0.2, y + 0.05, -0.25, 0.09, 0.14, 0.09],
                [-0.2, y + 0.05, -0.25, 0.09, 0.14, 0.09],
            ],
        );
    }
    for side in [-1.0_f32, 1.0] {
        two_sided(
            it,
            &[
                at(side * 0.2, 3.1, 0.0),
                at(side * 1.0, 3.35, 0.05),
                at(side * 1.05, 3.1, 0.05),
                at(side * 0.85, 2.85, 0.03),
                at(side * 0.2, 2.75, 0.0),
            ],
            RED,
        );
        two_sided(
            it,
            &[
                at(side * 0.5, 3.1, -0.01),
                at(side * 0.9, 3.25, 0.035),
                at(side * 0.9, 3.1, 0.035),
                at(side * 0.5, 2.95, -0.01),
            ],
            WHITE,
        );
    }
}
