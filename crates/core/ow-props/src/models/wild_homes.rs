//! Where small animals live.

use super::bits::{
    BLUE, CLAY, CONCRETE, CRUST, DARK, GREEN, LEAF, PANE, RED, SAND, YELLOW, each, settle, stone,
    turns, two_sided, upright,
};
use super::fits::{boxes, cans, labels, orbs, rods};
use super::parts::{BARK, crown};
use super::{IRON, WHITE, WOOD, at};
use crate::solid::{Color, Solid, shade};
use ow_math::Vec3;

/// A small house for bees and beetles.
pub(crate) fn insect_hotel(it: &mut Solid, color: Color) {
    boxes(
        it,
        color,
        &[
            [0.46, 0.0, 0.0, 0.05, 1.25, 0.24],
            [-0.46, 0.0, 0.0, 0.05, 1.25, 0.24],
        ],
    );
    boxes(it, shade(color, 0.8), &[[0.0, 0.25, 0.11, 0.9, 1.0, 0.02]]);
    for y in [0.25_f32, 0.62, 0.95, 1.22] {
        boxes(it, color, &[[0.0, y, 0.0, 0.9, 0.03, 0.24]]);
    }
    two_sided(
        it,
        &[
            at(-0.58, 1.2, -0.2),
            at(0.0, 1.55, -0.2),
            at(0.0, 1.55, 0.2),
            at(-0.58, 1.2, 0.2),
        ],
        shade(color, 1.2),
    );
    two_sided(
        it,
        &[
            at(0.58, 1.2, -0.2),
            at(0.0, 1.55, -0.2),
            at(0.0, 1.55, 0.2),
            at(0.58, 1.2, 0.2),
        ],
        shade(color, 1.2),
    );
    two_sided(
        it,
        &[
            at(-0.48, 1.24, 0.1),
            at(0.48, 1.24, 0.1),
            at(0.0, 1.52, 0.1),
        ],
        shade(color, 0.8),
    );
    boxes(
        it,
        color,
        &[
            [0.0, 0.28, 0.0, 0.03, 0.34, 0.22],
            [-0.1, 0.65, 0.0, 0.03, 0.3, 0.22],
        ],
    );
    for (x, y, number) in each(5, 4) {
        it.turned(
            (at(x * 0.075 - 0.22, 0.45 + y * 0.08, 0.08), -Vec3::Z),
            &[(0.0, 0.034), (0.16, 0.034), (0.165, 0.016)],
            7,
            shade(CRUST, 0.9 + 0.2 * f32::from(number % 3)),
        );
    }
    for (x, y, number) in each(3, 4) {
        it.turned(
            (at(x * 0.12 + 0.24, 0.45 + y * 0.08, 0.08), -Vec3::Z),
            &[(0.0, 0.038), (0.17, 0.038)],
            7,
            if number % 2 == 0 {
                shade(WOOD, 1.3)
            } else {
                BARK
            },
        );
    }
    for spot in 0..6_u8 {
        stone(
            it,
            at(
                -0.38 + f32::from(spot % 3) * 0.1,
                0.7 + f32::from(spot / 3) * 0.12,
                -0.02,
            ),
            at(0.1, 0.1, 0.16),
            spot,
            CRUST,
        );
    }
    for (x, y, number) in each(2, 2) {
        boxes(
            it,
            CLAY,
            &[[x * 0.25 + 0.18, 0.74 + y * 0.14, -0.01, 0.22, 0.1, 0.18]],
        );
        labels(
            it,
            DARK,
            &[
                [x * 0.25 + 0.13, 0.79 + y * 0.14, -0.102, 0.05, 0.04],
                [x * 0.25 + 0.23, 0.79 + y * 0.14, -0.102, 0.05, 0.04],
            ],
        );
        if number > 9 {
            boxes(it, CLAY, &[[0.0, 0.0, 0.0, 0.1, 0.1, 0.1]]);
        }
    }
    for spot in 0..14_u8 {
        it.bar(
            at(
                f32::from(spot) * 0.062 - 0.4,
                1.01 + f32::from(spot % 3) * 0.06,
                -0.1,
            ),
            at(
                f32::from(spot) * 0.062 - 0.4,
                1.01 + f32::from(spot % 3) * 0.06,
                0.08,
            ),
            0.026,
            6,
            shade(SAND, 1.0 + 0.2 * f32::from(spot % 2)),
        );
    }
    settle(it);
}

/// A narrow box for bats high on a pole.
pub(crate) fn bat_house(it: &mut Solid, color: Color) {
    cans(it, WOOD, &[[0.0, 0.0, 0.05, 0.05, 3.6]]);
    boxes(it, color, &[[0.0, 2.9, -0.05, 0.5, 0.75, 0.14]]);
    boxes(
        it,
        shade(color, 1.2),
        &[[0.0, 3.65, -0.07, 0.6, 0.04, 0.26]],
    );
    boxes(it, DARK, &[[0.0, 2.895, -0.05, 0.44, 0.01, 0.09]]);
    boxes(it, shade(color, 0.8), &[[0.0, 2.65, 0.0, 0.46, 0.3, 0.025]]);
    boxes(
        it,
        shade(color, 0.6),
        &[
            [0.0, 3.2, -0.125, 0.48, 0.015, 0.005],
            [0.0, 3.2, 0.125, 0.48, 0.015, 0.005],
        ],
    );
    orbs(
        it,
        DARK,
        &[
            [0.1, 2.84, -0.05, 0.05, 0.1, 0.04],
            [-0.06, 2.85, -0.06, 0.05, 0.09, 0.04],
        ],
    );
}

/// A grey paper nest on a branch.
pub(crate) fn wasp_nest(it: &mut Solid, color: Color) {
    rods(
        it,
        0.05,
        BARK,
        &[
            [0.0, 0.0, 0.1, 0.0, 1.5, 0.1],
            [0.0, 1.5, 0.1, -0.1, 2.2, 0.05],
        ],
    );
    rods(
        it,
        0.035,
        BARK,
        &[
            [0.0, 1.5, 0.1, 0.7, 1.85, -0.1],
            [0.35, 1.68, 0.0, 0.5, 2.1, 0.2],
            [0.0, 1.0, 0.1, -0.4, 1.4, 0.2],
        ],
    );
    for level in 0..8_u8 {
        let t = f32::from(level) / 7.0;
        let wide = 0.05 + 0.13 * (t * 2.7 + 0.25).sin();
        upright(
            it,
            at(0.5, 1.3 + t * 0.36, -0.05),
            &[(0.0, wide * 0.9), (0.03, wide), (0.055, wide * 0.92)],
            12,
            shade(color, 0.8 + f32::from(level % 3) * 0.15),
        );
    }
    cans(it, DARK, &[[0.5, 1.292, -0.05, 0.025, 0.012]]);
    for (x, y, z) in [
        (0.3_f32, 1.35_f32, -0.2_f32),
        (0.62, 1.2, -0.25),
        (0.45, 1.5, -0.3),
    ] {
        orbs(it, YELLOW, &[[x, y, z, 0.03, 0.02, 0.02]]);
        boxes(it, PANE, &[[x, y + 0.01, z, 0.012, 0.004, 0.05]]);
    }
    for (x, y, z) in [
        (0.68_f32, 1.95_f32, -0.1_f32),
        (-0.1, 2.25, 0.05),
        (0.5, 2.15, 0.2),
        (-0.42, 1.45, 0.2),
    ] {
        crown(it, at(x, y, z), at(0.4, 0.3, 0.35), 5, shade(LEAF, 1.4));
    }
    settle(it);
}

/// A large web between two posts.
pub(crate) fn spider_web(it: &mut Solid, color: Color) {
    rods(
        it,
        0.03,
        BARK,
        &[
            [0.55, 0.0, 0.0, 0.5, 1.3, 0.0],
            [-0.55, 0.0, 0.0, -0.5, 1.3, 0.0],
        ],
    );
    rods(
        it,
        0.025,
        BARK,
        &[
            [-0.6, 1.15, 0.0, 0.6, 1.1, 0.0],
            [-0.55, 0.25, 0.0, 0.55, 0.2, 0.0],
        ],
    );
    for spot in 0..10_u8 {
        let a = f32::from(spot) * 0.6283;
        rods(
            it,
            0.0025,
            color,
            &[[0.0, 0.7, 0.0, a.cos() * 0.5, 0.7 + a.sin() * 0.42, 0.0]],
        );
        for ring in 1..7_u8 {
            let (far, next) = (f32::from(ring) * 0.068, a + 0.6283);
            it.bar(
                at(a.cos() * far * 1.15, 0.7 + a.sin() * far, 0.0),
                at(next.cos() * far * 1.15, 0.7 + next.sin() * far, 0.0),
                0.002,
                3,
                color,
            );
        }
    }
    orbs(
        it,
        DARK,
        &[
            [0.05, 0.75, -0.015, 0.05, 0.06, 0.035],
            [0.05, 0.79, -0.015, 0.03, 0.03, 0.03],
        ],
    );
    for spot in 0..4_u8 {
        let y = 0.72 + f32::from(spot) * 0.025;
        rods(
            it,
            0.003,
            DARK,
            &[
                [0.0, y, -0.02, 0.05, 0.76, -0.03],
                [0.1, y, -0.02, 0.05, 0.76, -0.03],
            ],
        );
    }
}

/// A trunk where woodpeckers keep acorns.
pub(crate) fn acorn_tree(it: &mut Solid, color: Color) {
    upright(
        it,
        at(0.0, 0.0, 0.0),
        &[
            (0.0, 0.36),
            (0.2, 0.28),
            (1.6, 0.25),
            (2.4, 0.24),
            (2.55, 0.1),
        ],
        14,
        color,
    );
    for level in 0..9_u8 {
        for spot in 0..5_u8 {
            let a = (f32::from(spot) - 2.0) * 0.42 + f32::from(level % 2) * 0.2;
            let y = 0.6 + f32::from(level) * 0.19;
            let (x, z) = (a.sin() * 0.262, -a.cos() * 0.262);
            orbs(
                it,
                if (spot + level) % 4 == 1 {
                    DARK
                } else {
                    shade(CRUST, 1.5)
                },
                &[[x, y, z, 0.055, 0.06, 0.05]],
            );
        }
    }
    orbs(
        it,
        shade(DARK, 2.0),
        &[[0.06, 1.75, -0.33, 0.1, 0.22, 0.12]],
    );
    orbs(
        it,
        shade(RED, 1.3),
        &[[0.06, 1.88, -0.36, 0.08, 0.07, 0.09]],
    );
    orbs(it, WHITE, &[[0.06, 1.84, -0.41, 0.05, 0.05, 0.04]]);
    rods(it, 0.009, DARK, &[[0.06, 1.85, -0.42, 0.05, 1.84, -0.5]]);
    rods(
        it,
        0.012,
        shade(DARK, 2.0),
        &[[0.06, 1.66, -0.31, 0.06, 1.5, -0.28]],
    );
}

/// A heap of sticks where a wood rat lives.
pub(crate) fn pack_rat_nest(it: &mut Solid, color: Color) {
    for spot in 0..60_u8 {
        let (a, t) = (f32::from(spot) * 2.4, f32::from(spot) / 60.0);
        let far = 0.62 * (1.0 - t).sqrt();
        let heart = at(a.sin() * far * 0.9, 0.05 + 0.62 * t, a.cos() * far * 0.9);
        let way = at((a * 1.7).sin(), 0.35 * (a * 0.9).sin(), (a * 1.7).cos())
            * (0.16 + f32::from(spot % 5) * 0.05);
        it.bar(
            heart - way,
            heart + way,
            0.012 + f32::from(spot % 3) * 0.005,
            5,
            shade(color, 0.6 + 0.16 * f32::from(spot % 6)),
        );
    }
    stone(
        it,
        at(0.0, 0.22, 0.0),
        at(0.95, 0.6, 0.95),
        3,
        shade(color, 0.45),
    );
    it.turned(
        (at(0.05, 0.14, -0.42), -Vec3::Z),
        &[(0.0, 0.11), (0.09, 0.1)],
        10,
        DARK,
    );
    orbs(
        it,
        shade(CRUST, 0.7),
        &[[0.05, 0.12, -0.58, 0.1, 0.1, 0.16]],
    );
    orbs(
        it,
        DARK,
        &[
            [0.03, 0.15, -0.655, 0.015, 0.015, 0.015],
            [0.07, 0.15, -0.655, 0.015, 0.015, 0.015],
        ],
    );
    settle(it);
}

/// A red feeder with two small birds.
pub(crate) fn hummingbird_feeder(it: &mut Solid, color: Color) {
    it.pipe(
        &[
            at(0.0, 0.0, 0.0),
            at(0.0, 1.6, 0.0),
            at(0.06, 1.78, 0.0),
            at(0.2, 1.8, 0.0),
            at(0.26, 1.72, 0.0),
        ],
        0.012,
        6,
        IRON,
    );
    rods(it, 0.004, IRON, &[[0.26, 1.72, 0.0, 0.26, 1.62, 0.0]]);
    upright(
        it,
        at(0.26, 1.42, 0.0),
        &[(0.0, 0.04), (0.16, 0.045), (0.2, 0.015)],
        10,
        PANE,
    );
    upright(
        it,
        at(0.26, 1.42, 0.0),
        &[(0.0, 0.042), (0.09, 0.046)],
        10,
        shade(RED, 1.6),
    );
    upright(
        it,
        at(0.26, 1.38, 0.0),
        &[(0.0, 0.06), (0.02, 0.09), (0.04, 0.05)],
        12,
        color,
    );
    for (sin, cos, _) in turns(4) {
        cans(
            it,
            YELLOW,
            &[[0.26 + sin * 0.07, 1.405, cos * 0.07, 0.012, 0.012]],
        );
    }
    for side in [-1.0_f32, 1.0] {
        let x = 0.26 + side * 0.17;
        orbs(
            it,
            shade(GREEN, 1.7),
            &[[x, 1.45, -0.02, 0.07, 0.045, 0.035]],
        );
        orbs(
            it,
            shade(RED, 1.3),
            &[[x - side * 0.035, 1.475, -0.02, 0.035, 0.035, 0.035]],
        );
        rods(
            it,
            0.002,
            DARK,
            &[[x - side * 0.05, 1.475, -0.02, x - side * 0.09, 1.43, -0.02]],
        );
        two_sided(
            it,
            &[
                at(x, 1.46, -0.02),
                at(x + side * 0.03, 1.5, -0.11),
                at(x + side * 0.05, 1.47, -0.06),
            ],
            shade(GREEN, 2.2),
        );
        two_sided(
            it,
            &[
                at(x, 1.46, -0.02),
                at(x + side * 0.03, 1.5, 0.07),
                at(x + side * 0.05, 1.47, 0.02),
            ],
            shade(GREEN, 2.2),
        );
    }
}

/// Mud nests of swallows under a beam.
pub(crate) fn swallow_nests(it: &mut Solid, color: Color) {
    boxes(it, CONCRETE, &[[0.0, 2.3, 0.0, 1.8, 0.25, 0.6]]);
    boxes(it, shade(CONCRETE, 0.9), &[[0.0, 0.0, 0.2, 0.4, 2.3, 0.2]]);
    for spot in 0..6_u8 {
        let x = (f32::from(spot) - 2.5) * 0.27;
        orbs(
            it,
            shade(color, 0.85 + f32::from(spot % 3) * 0.15),
            &[[x, 2.2, -0.2, 0.24, 0.22, 0.22]],
        );
        it.turned(
            (at(x, 2.19, -0.28), at(0.0, -0.35, -1.0)),
            &[(0.0, 0.06), (0.07, 0.045)],
            9,
            shade(color, 1.1),
        );
        it.turned(
            (at(x, 2.166, -0.348), at(0.0, -0.35, -1.0)),
            &[(0.0, 0.033), (0.004, 0.033)],
            9,
            DARK,
        );
    }
    orbs(
        it,
        shade(BLUE, 0.5),
        &[[0.14, 2.15, -0.4, 0.06, 0.06, 0.08]],
    );
    orbs(it, WHITE, &[[0.14, 2.13, -0.42, 0.045, 0.04, 0.05]]);
    two_sided(
        it,
        &[
            at(-0.6, 1.8, -0.5),
            at(-0.35, 1.9, -0.55),
            at(-0.55, 1.84, -0.58),
        ],
        shade(BLUE, 0.5),
    );
    two_sided(
        it,
        &[
            at(-0.6, 1.8, -0.5),
            at(-0.85, 1.9, -0.45),
            at(-0.62, 1.84, -0.58),
        ],
        shade(BLUE, 0.5),
    );
    orbs(
        it,
        shade(BLUE, 0.5),
        &[[-0.6, 1.8, -0.54, 0.05, 0.05, 0.13]],
    );
}
