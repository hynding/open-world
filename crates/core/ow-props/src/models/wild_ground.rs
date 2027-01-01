//! What lies and grows in wild places.

use super::at;
use super::bits::{
    CREAM, CRUST, DARK, EARTH, GREEN, LEAF, ORANGE, leaf, settle, stone, turns, upright,
};
use super::fits::{boxes, orbs, rods};
use super::parts::{SAGE, crown};
use crate::solid::{Color, Solid, shade};
use ow_math::Vec3;

/// Dry palm leaves blown down.
pub(crate) fn fallen_palm_fronds(it: &mut Solid, color: Color) {
    for (x, z, angle) in [
        (-0.2_f32, 0.1_f32, 0.3_f32),
        (0.35, -0.15, 2.2),
        (0.0, 0.4, 4.4),
    ] {
        let (along, side) = (
            at(angle.sin(), 0.0, angle.cos()),
            at(angle.cos(), 0.0, -angle.sin()),
        );
        let heart = at(x, 0.05, z);
        it.bar(
            heart - along * 0.9,
            heart + along * 0.1,
            0.022,
            6,
            shade(color, 1.3),
        );
        for step in 0..11_u8 {
            let way = (f32::from(step) - 5.0) * 0.27;
            let out = along * way.cos() + side * way.sin();
            leaf(
                it,
                heart + along * 0.08,
                heart
                    + along * 0.1
                    + out * (0.75 - way.abs() * 0.12)
                    + at(0.0, 0.05 + 0.06 * f32::from(step % 3), 0.0),
                0.05,
                shade(color, 0.85 + 0.15 * f32::from(step % 4)),
            );
        }
    }
    settle(it);
}

/// Strips of bark under a eucalyptus.
pub(crate) fn eucalyptus_bark(it: &mut Solid, color: Color) {
    for spot in 0..13_u8 {
        let (angle, far) = (
            f32::from(spot) * 2.4,
            0.1 + f32::from(spot * 5 % 13) * 0.055,
        );
        let heart = at(
            angle.sin() * far,
            0.035 + f32::from(spot % 3) * 0.02,
            angle.cos() * far,
        );
        let way = f32::from(spot) * 1.1;
        let half = at(way.sin(), 0.0, way.cos()) * (0.2 + f32::from(spot % 4) * 0.08);
        let bend = at(0.0, 0.04, 0.0);
        it.bar(
            heart - half,
            heart + bend,
            0.028,
            5,
            shade(color, 0.7 + 0.14 * f32::from(spot % 5)),
        );
        it.bar(
            heart + bend,
            heart + half,
            0.022,
            5,
            shade(color, 0.75 + 0.14 * f32::from(spot % 5)),
        );
    }
    for spot in 0..22_u8 {
        let (angle, far) = (f32::from(spot) * 1.9, f32::from(spot * 7 % 22) * 0.042);
        let heart = at(angle.sin() * far, 0.012, angle.cos() * far);
        leaf(
            it,
            heart,
            heart
                + at(
                    (angle * 1.7).sin() * 0.14,
                    0.015,
                    (angle * 1.7).cos() * 0.14,
                ),
            0.022,
            if spot % 3 == 0 {
                [0.45, 0.16, 0.08, 1.0]
            } else {
                SAGE
            },
        );
    }
    settle(it);
}

/// A hollow log an animal might live in.
pub(crate) fn hollow_log(it: &mut Solid, color: Color) {
    it.turned(
        (at(-0.95, 0.33, 0.0), Vec3::X),
        &[
            (0.0, 0.2),
            (0.0, 0.31),
            (0.5, 0.33),
            (1.2, 0.31),
            (1.85, 0.34),
            (1.9, 0.33),
            (1.9, 0.22),
            (0.4, 0.2),
            (0.0, 0.2),
        ],
        13,
        color,
    );
    for side in [-1.0_f32, 1.0] {
        it.turned(
            (at(side * 0.951, 0.33, 0.0), Vec3::X * side),
            &[(0.0, 0.22), (0.005, 0.22)],
            11,
            DARK,
        );
    }
    for step in 0..8_u8 {
        let a = f32::from(step) * 0.785;
        it.bar(
            at(-0.9, 0.33 + a.cos() * 0.315, a.sin() * 0.315),
            at(
                0.9,
                0.33 + (a + 0.15).cos() * 0.325,
                (a + 0.15).sin() * 0.325,
            ),
            0.022,
            5,
            shade(color, 0.75),
        );
    }
    it.bar(
        at(0.3, 0.55, -0.1),
        at(0.45, 0.95, -0.35),
        0.06,
        8,
        shade(color, 0.9),
    );
    for (x, y, z) in [
        (-0.3_f32, 0.62_f32, 0.05_f32),
        (0.05, 0.64, -0.05),
        (-0.55, 0.6, -0.12),
    ] {
        orbs(it, shade(GREEN, 1.2), &[[x, y, z, 0.4, 0.1, 0.26]]);
    }
    for (x, y, z) in [
        (0.62_f32, 0.35_f32, -0.34_f32),
        (0.72, 0.28, -0.34),
        (0.55, 0.26, -0.32),
    ] {
        orbs(it, shade(CRUST, 1.5), &[[x, y, z, 0.12, 0.04, 0.12]]);
    }
    for step in 0..12_u8 {
        let a = f32::from(step) * 0.52;
        leaf(
            it,
            at(a.cos() * 0.9, 0.0, a.sin() * 0.4),
            at(a.cos() * 1.05, 0.22, a.sin() * 0.55),
            0.03,
            shade(LEAF, 1.5),
        );
    }
    settle(it);
}

/// A dead tree with holes and bare branches.
pub(crate) fn dead_tree(it: &mut Solid, color: Color) {
    upright(
        it,
        at(0.0, 0.0, 0.0),
        &[
            (0.0, 0.42),
            (0.15, 0.3),
            (0.8, 0.25),
            (2.2, 0.2),
            (3.4, 0.14),
        ],
        11,
        color,
    );
    rods(
        it,
        0.1,
        color,
        &[
            [0.0, 3.3, 0.0, 0.12, 4.1, 0.05],
            [0.0, 2.2, 0.0, 0.75, 2.9, -0.2],
        ],
    );
    rods(
        it,
        0.06,
        color,
        &[
            [0.75, 2.9, -0.2, 1.1, 3.6, -0.1],
            [0.12, 4.1, 0.05, -0.1, 4.7, 0.1],
            [0.0, 2.7, 0.0, -0.7, 3.3, 0.2],
            [0.0, 1.7, 0.0, -0.5, 2.0, -0.35],
        ],
    );
    rods(
        it,
        0.03,
        shade(color, 1.1),
        &[
            [1.1, 3.6, -0.1, 1.05, 4.1, -0.25],
            [0.75, 2.9, -0.2, 1.25, 3.0, -0.4],
            [-0.7, 3.3, 0.2, -0.85, 3.8, 0.1],
            [-0.7, 3.3, 0.2, -1.1, 3.35, 0.4],
            [0.12, 4.1, 0.05, 0.5, 4.5, 0.2],
            [-0.5, 2.0, -0.35, -0.75, 2.35, -0.4],
        ],
    );
    for (y, x) in [(1.3_f32, 0.03_f32), (1.9, -0.05), (2.5, 0.02)] {
        it.turned(
            (at(x, y, -0.14), -Vec3::Z),
            &[(0.0, 0.05), (0.115, 0.045)],
            10,
            DARK,
        );
    }
    for (sin, cos, _) in turns(5) {
        rods(
            it,
            0.07,
            shade(color, 0.9),
            &[[sin * 0.25, 0.12, cos * 0.25, sin * 0.6, 0.02, cos * 0.6]],
        );
    }
    for step in 0..7_u8 {
        boxes(
            it,
            shade(color, 0.7),
            &[[
                0.18 - f32::from(step) * 0.01,
                0.5 + f32::from(step) * 0.35,
                -0.13,
                0.03,
                0.3,
                0.04,
            ]],
        );
    }
    settle(it);
}

/// A tree blown over with its roots in the air.
pub(crate) fn uprooted_tree(it: &mut Solid, color: Color) {
    it.bar(at(-0.5, 0.75, 0.0), at(3.2, 0.3, 0.1), 0.24, 11, color);
    it.bar(at(3.2, 0.3, 0.1), at(4.3, 0.45, 0.15), 0.15, 9, color);
    stone(
        it,
        at(-0.75, 0.8, 0.0),
        at(0.6, 1.6, 1.7),
        4,
        shade(EARTH, 2.0),
    );
    for (sin, cos, number) in turns(13) {
        let long = 0.8 + f32::from(number % 4) * 0.16;
        it.bar(
            at(-0.75, 0.9 + cos * 0.4, sin * 0.4),
            at(
                -1.0 - f32::from(number % 3) * 0.1,
                (0.9 + cos * long).max(0.05),
                sin * long,
            ),
            0.05,
            6,
            shade(color, 1.3),
        );
    }
    rods(
        it,
        0.08,
        color,
        &[
            [2.0, 0.45, 0.05, 2.6, 1.3, -0.5],
            [2.6, 0.4, 0.1, 3.0, 1.0, 0.8],
            [1.4, 0.5, 0.0, 1.7, 1.1, 0.5],
        ],
    );
    rods(
        it,
        0.04,
        color,
        &[
            [2.6, 1.3, -0.5, 3.3, 1.7, -0.7],
            [3.0, 1.0, 0.8, 3.7, 1.3, 1.0],
            [2.6, 1.3, -0.5, 2.7, 1.9, -0.3],
        ],
    );
    crown(
        it,
        at(3.5, 1.0, -0.4),
        at(1.5, 1.1, 1.3),
        7,
        shade(LEAF, 1.2),
    );
    crown(
        it,
        at(4.2, 0.75, 0.6),
        at(1.3, 1.0, 1.2),
        7,
        shade(LEAF, 1.4),
    );
    crown(it, at(2.9, 1.5, -0.5), at(0.9, 0.8, 0.8), 6, LEAF);
    settle(it);
}

/// A rotting log with mushrooms on it.
pub(crate) fn mushroom_log(it: &mut Solid, color: Color) {
    it.bar(at(-0.7, 0.17, 0.05), at(0.7, 0.18, -0.05), 0.17, 11, color);
    for step in 0..5_u8 {
        let a = f32::from(step) * 1.2;
        it.bar(
            at(-0.66, 0.17 + a.cos() * 0.16, 0.05 + a.sin() * 0.16),
            at(0.66, 0.18 + a.cos() * 0.16, -0.05 + a.sin() * 0.16),
            0.02,
            5,
            shade(color, 0.7),
        );
    }
    orbs(
        it,
        shade(GREEN, 1.3),
        &[
            [-0.35, 0.32, 0.03, 0.5, 0.08, 0.24],
            [0.4, 0.33, -0.03, 0.36, 0.07, 0.2],
        ],
    );
    for spot in 0..12_u8 {
        let (x, side) = (
            f32::from(spot * 5 % 12) * 0.1 - 0.55,
            f32::from(spot % 3) - 1.0,
        );
        let (y, z) = (0.33 - side.abs() * 0.05, side * 0.09 - 0.02);
        rods(it, 0.012, CREAM, &[[x, y - 0.03, z, x, y + 0.07, z]]);
        upright(
            it,
            at(x, y + 0.06, z),
            &[(0.0, 0.04), (0.012, 0.045), (0.035, 0.03), (0.045, 0.008)],
            9,
            if spot % 2 == 0 {
                shade(CRUST, 1.6)
            } else {
                CREAM
            },
        );
    }
    for spot in 0..4_u8 {
        orbs(
            it,
            ORANGE,
            &[[
                f32::from(spot) * 0.13 - 0.1,
                0.16 + f32::from(spot % 2) * 0.07,
                -0.18,
                0.12,
                0.025,
                0.1,
            ]],
        );
    }
    settle(it);
}

/// Pine cones and needles on the ground.
pub(crate) fn pine_cones(it: &mut Solid, color: Color) {
    for spot in 0..40_u8 {
        let (angle, far) = (f32::from(spot) * 2.4, f32::from(spot * 3 % 40) * 0.011);
        let heart = at(angle.sin() * far, 0.006, angle.cos() * far);
        it.bar(
            heart,
            heart
                + at(
                    (angle * 2.3).sin() * 0.13,
                    0.004,
                    (angle * 2.3).cos() * 0.13,
                ),
            0.0022,
            3,
            shade(CRUST, 0.8 + 0.1 * f32::from(spot % 5)),
        );
    }
    for (x, z, size) in [
        (-0.14_f32, 0.05_f32, 1.0_f32),
        (0.12, -0.1, 0.85),
        (0.16, 0.16, 0.7),
    ] {
        for ring in 0..6_u8 {
            let t = f32::from(ring) / 6.0;
            let wide = size * (0.035 + 0.03 * (t * 2.6 + 0.5).sin());
            upright(
                it,
                at(x, size * 0.02 * f32::from(ring), z),
                &[
                    (0.0, wide * 0.75),
                    (size * 0.016, wide),
                    (size * 0.024, wide * 0.5),
                ],
                8,
                shade(color, 1.0 + f32::from(ring % 2) * 0.35),
            );
        }
    }
}

/// Round stones along a dry creek.
pub(crate) fn dry_creek_stones(it: &mut Solid, color: Color) {
    for spot in 0..30_u8 {
        let (along, across) = (
            f32::from(spot) * 0.1 - 1.45,
            (f32::from(spot) * 2.1).sin() * 0.42,
        );
        let size = 0.13 + f32::from(spot * 7 % 11) * 0.022;
        stone(
            it,
            at(across + (along * 1.3).sin() * 0.25, size * 0.22, along),
            at(size * 1.2, size * 0.7, size),
            spot,
            shade(color, 0.7 + f32::from(spot % 5) * 0.13),
        );
    }
    for spot in 0..5_u8 {
        let z = f32::from(spot) * 0.6 - 1.2;
        for blade in 0..5_u8 {
            let a = f32::from(blade) * 1.3;
            leaf(
                it,
                at(0.62 + (z * 1.3).sin() * 0.25, 0.0, z),
                at(
                    0.62 + (z * 1.3).sin() * 0.25 + a.sin() * 0.14,
                    0.26,
                    z + a.cos() * 0.14,
                ),
                0.02,
                SAGE,
            );
        }
    }
    settle(it);
}

/// Tall thistles in flower.
pub(crate) fn thistle_patch(it: &mut Solid, color: Color) {
    for spot in 0..6_u8 {
        let (angle, far) = (f32::from(spot) * 2.4, 0.08 + f32::from(spot) * 0.06);
        let (x, z, high) = (
            angle.sin() * far,
            angle.cos() * far,
            0.6 + f32::from(spot * 3 % 5) * 0.12,
        );
        rods(it, 0.012, SAGE, &[[x, 0.0, z, x * 1.3, high, z * 1.3]]);
        for step in 0..5_u8 {
            let (a, y) = (
                f32::from(step) * 2.1 + angle,
                high * (0.12 + f32::from(step) * 0.16),
            );
            leaf(
                it,
                at(x * 1.1, y, z * 1.1),
                at(x * 1.1 + a.sin() * 0.2, y + 0.07, z * 1.1 + a.cos() * 0.2),
                0.05,
                shade(SAGE, 1.1),
            );
        }
        upright(
            it,
            at(x * 1.3, high - 0.02, z * 1.3),
            &[(0.0, 0.02), (0.03, 0.038), (0.06, 0.025)],
            8,
            SAGE,
        );
        upright(
            it,
            at(x * 1.3, high + 0.03, z * 1.3),
            &[(0.0, 0.022), (0.05, 0.045), (0.055, 0.0)],
            8,
            color,
        );
    }
}
