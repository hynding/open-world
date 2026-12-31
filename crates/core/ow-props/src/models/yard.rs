//! Tools for the house and the garden. Each stands on what is under it at zero, its front away
//! from the hand.

use super::{IRON, RUBBER, STEEL, WHITE, WOOD, at, lathe, lying};
use crate::glow::LANTERN_GLASS;
use crate::solid::{Color, Solid, round, shade};
use ow_math::{Quat, Vec3};
use std::f32::consts::TAU;

const BRASS: Color = [0.62, 0.42, 0.12, 1.0];
const EARTH: Color = [0.09, 0.05, 0.025, 1.0];
const LEAF: Color = [0.06, 0.22, 0.05, 1.0];

/// A hammer hanging head up, as on a board of tools.
pub(crate) fn hammer(it: &mut Solid, color: Color) {
    lathe(
        it,
        &[
            (0.0, 0.017),
            (0.02, 0.019),
            (0.12, 0.016),
            (0.13, 0.011),
            (0.3, 0.01),
        ],
        9,
        color,
    );
    it.bevelled(at(0.0, 0.295, 0.0), at(0.036, 0.03, 0.028), 0.004, IRON);
    it.turned(
        (at(-0.015, 0.295, 0.0), -Vec3::X),
        &[(0.0, 0.01), (0.025, 0.01), (0.03, 0.015), (0.045, 0.014)],
        10,
        STEEL,
    );
    for z in [-0.008, 0.008] {
        it.pipe(
            &[
                at(0.015, 0.297, z * 0.6),
                at(0.045, 0.296, z),
                at(0.075, 0.275, z),
            ],
            0.0055,
            5,
            STEEL,
        );
    }
}

pub(crate) fn hand_saw(it: &mut Solid, color: Color) {
    it.plate(
        at(0.0, 0.0, 0.0),
        &[(-0.025, 0.5), (0.02, 0.5), (0.06, 0.12), (-0.055, 0.12)],
        0.003,
        (STEEL, STEEL),
    );
    for tooth in 0..18_u8 {
        let share = (f32::from(tooth) + 0.5) / 18.0;
        let (x, y) = (0.06 - 0.04 * share, 0.12 + 0.38 * share);
        it.face(
            &[
                at(x, y - 0.009, -0.001),
                at(x, y + 0.009, -0.001),
                at(x + 0.008, y, 0.0),
            ],
            IRON,
        );
        it.face(
            &[
                at(x + 0.008, y, 0.0),
                at(x, y + 0.009, 0.001),
                at(x, y - 0.009, 0.001),
            ],
            IRON,
        );
    }
    it.hoop(
        &round(at(0.0, 0.07, 0.0), Vec3::Z, (0.045, 0.055), 14),
        0.0135,
        7,
        color,
    );
    for (x, y) in [(-0.03, 0.115), (0.03, 0.115)] {
        lying(
            it,
            at(x, y, 0.016),
            &[(0.0, 0.006), (0.032, 0.006)],
            6,
            BRASS,
        );
    }
}

pub(crate) fn power_drill(it: &mut Solid, color: Color) {
    it.bevelled(at(0.0, 0.03, 0.03), at(0.075, 0.06, 0.12), 0.01, RUBBER);
    it.placed(
        at(0.0, 0.115, 0.03),
        Quat::from_axis_angle(Vec3::X, -0.12),
        |it| {
            it.bevelled(Vec3::ZERO, at(0.04, 0.13, 0.05), 0.012, color);
            it.block(at(0.0, 0.03, -0.029), at(0.014, 0.034, 0.012), RUBBER);
        },
    );
    lying(
        it,
        at(0.0, 0.2, 0.09),
        &[(0.0, 0.028), (0.01, 0.034), (0.13, 0.034), (0.14, 0.026)],
        12,
        color,
    );
    lying(
        it,
        at(0.0, 0.2, -0.05),
        &[(0.0, 0.024), (0.035, 0.02), (0.045, 0.009)],
        10,
        IRON,
    );
    lying(
        it,
        at(0.0, 0.2, -0.095),
        &[(0.0, 0.004), (0.08, 0.0035), (0.088, 0.0)],
        6,
        STEEL,
    );
}

pub(crate) fn screwdrivers(it: &mut Solid, color: Color) {
    // Five in a rack, the longest first.
    it.bevelled(at(0.0, 0.2, 0.012), at(0.24, 0.022, 0.036), 0.004, IRON);
    it.block(at(0.0, 0.12, 0.034), at(0.24, 0.24, 0.006), IRON);
    for number in 0..5_u8 {
        let x = -0.09 + 0.045 * f32::from(number);
        let tone = if number % 2 == 0 {
            color
        } else {
            [0.75, 0.55, 0.04, 1.0]
        };
        let long = 0.16 - 0.022 * f32::from(number);
        it.turned(
            (at(x, 0.21, 0.01), Vec3::Y),
            &[(0.0, 0.009), (0.01, 0.015), (0.08, 0.016), (0.095, 0.009)],
            6,
            tone,
        );
        it.bar(
            at(x, 0.21, 0.01),
            at(x, 0.21 - long, 0.01),
            0.0038,
            5,
            STEEL,
        );
    }
}

/// A ladder that stands open by itself.
pub(crate) fn step_ladder(it: &mut Solid, color: Color) {
    for x in [-1.0_f32, 1.0] {
        it.bar(
            at(x * 0.27, 0.0, -0.36),
            at(x * 0.19, 1.55, 0.0),
            0.021,
            5,
            color,
        );
        it.bar(
            at(x * 0.25, 0.0, 0.36),
            at(x * 0.18, 1.52, 0.04),
            0.017,
            5,
            STEEL,
        );
        it.bar(
            at(x * 0.232, 0.72, -0.19),
            at(x * 0.217, 0.72, 0.19),
            0.006,
            4,
            STEEL,
        );
        for z in [-0.36, 0.36] {
            it.block(at(x * 0.262, 0.012, z), at(0.05, 0.024, 0.05), RUBBER);
        }
    }
    for step in 1..6_u8 {
        let share = f32::from(step) / 6.0;
        it.bevelled(
            at(0.0, 1.55 * share, -0.36 * (1.0 - share)),
            at(0.52 - 0.14 * share, 0.022, 0.09),
            0.004,
            STEEL,
        );
    }
    it.bevelled(at(0.0, 1.565, 0.02), at(0.42, 0.034, 0.2), 0.008, color);
    it.bar(at(-0.21, 0.4, 0.263), at(0.21, 0.4, 0.263), 0.009, 5, STEEL);
}

pub(crate) fn paint_roller(it: &mut Solid, color: Color) {
    // In its tray with paint.
    it.bevelled(at(0.0, 0.008, 0.0), at(0.3, 0.016, 0.36), 0.004, IRON);
    for x in [-0.147, 0.147] {
        it.block(at(x, 0.03, 0.0), at(0.006, 0.05, 0.36), IRON);
    }
    for z in [-0.177, 0.177] {
        it.block(at(0.0, 0.03, z), at(0.3, 0.05, 0.006), IRON);
    }
    it.block(at(0.0, 0.022, -0.08), at(0.286, 0.02, 0.18), color);
    it.bar(
        at(-0.11, 0.06, -0.04),
        at(0.11, 0.06, -0.04),
        0.03,
        14,
        shade(color, 1.1),
    );
    it.pipe(
        &[
            at(0.11, 0.06, -0.04),
            at(0.135, 0.062, -0.04),
            at(0.135, 0.075, 0.04),
            at(0.0, 0.085, 0.06),
            at(0.0, 0.1, 0.13),
        ],
        0.004,
        5,
        STEEL,
    );
    it.turned(
        (at(0.0, 0.1, 0.12), at(0.0, 0.18, 1.0)),
        &[(0.0, 0.011), (0.03, 0.016), (0.12, 0.015), (0.13, 0.008)],
        8,
        WOOD,
    );
}

pub(crate) fn pail(it: &mut Solid, color: Color) {
    lathe(
        it,
        &[
            (0.0, 0.1),
            (0.01, 0.105),
            (0.25, 0.14),
            (0.262, 0.147),
            (0.27, 0.14),
            (0.25, 0.133),
            (0.05, 0.1),
        ],
        18,
        color,
    );
    let over: Vec<Vec3> = (0..9_u8)
        .map(|step| {
            let (sin, cos) = (TAU * (0.5 * f32::from(step) / 8.0 - 0.25)).sin_cos();
            at(sin * 0.146, 0.245 + cos * 0.135, 0.0)
        })
        .collect();
    it.pipe(&over, 0.004, 5, STEEL);
    it.bar(
        at(-0.045, 0.378, 0.0),
        at(0.045, 0.378, 0.0),
        0.012,
        8,
        WHITE,
    );
}

pub(crate) fn lantern(it: &mut Solid, color: Color) {
    lathe(
        it,
        &[(0.0, 0.07), (0.03, 0.075), (0.05, 0.05), (0.055, 0.05)],
        14,
        color,
    );
    lathe(
        it,
        &[(0.055, 0.043), (0.1, 0.055), (0.17, 0.04)],
        12,
        LANTERN_GLASS,
    );
    lathe(
        it,
        &[
            (0.17, 0.05),
            (0.18, 0.062),
            (0.2, 0.035),
            (0.23, 0.03),
            (0.235, 0.012),
        ],
        14,
        color,
    );
    for side in 0..4_u8 {
        let (sin, cos) = (TAU * (f32::from(side) + 0.5) / 4.0).sin_cos();
        it.bar(
            at(sin * 0.06, 0.045, cos * 0.06),
            at(sin * 0.056, 0.18, cos * 0.056),
            0.004,
            5,
            color,
        );
    }
    it.pipe(
        &[
            at(-0.06, 0.18, 0.0),
            at(-0.075, 0.26, 0.0),
            at(0.0, 0.33, 0.0),
            at(0.075, 0.26, 0.0),
            at(0.06, 0.18, 0.0),
        ],
        0.0035,
        5,
        STEEL,
    );
}

pub(crate) fn watering_can(it: &mut Solid, color: Color) {
    it.turned(
        (at(0.0, 0.0, 0.04), Vec3::Y),
        &[(0.0, 0.1), (0.01, 0.105), (0.2, 0.095), (0.21, 0.08)],
        16,
        color,
    );
    it.pipe(
        &[
            at(0.0, 0.05, -0.05),
            at(0.0, 0.12, -0.13),
            at(0.0, 0.27, -0.24),
        ],
        0.016,
        8,
        color,
    );
    it.turned(
        (at(0.0, 0.262, -0.234), at(0.0, 0.75, -0.6)),
        &[(0.0, 0.016), (0.04, 0.042), (0.05, 0.042)],
        12,
        BRASS,
    );
    it.pipe(
        &[
            at(0.0, 0.2, -0.03),
            at(0.0, 0.31, 0.02),
            at(0.0, 0.32, 0.12),
            at(0.0, 0.22, 0.2),
            at(0.0, 0.07, 0.143),
        ],
        0.009,
        7,
        shade(color, 0.7),
    );
}

pub(crate) fn garden_rake(it: &mut Solid, color: Color) {
    it.bar(at(0.0, 0.14, 0.0), at(0.0, 1.6, 0.0), 0.014, 8, WOOD);
    it.bar(at(0.0, 0.1, 0.0), at(0.0, 0.24, 0.0), 0.018, 8, STEEL);
    for tine in 0..11_u8 {
        let aside = (f32::from(tine) - 5.0) / 5.0;
        it.pipe(
            &[
                at(aside * 0.02, 0.16, 0.0),
                at(aside * 0.23, 0.02, 0.0),
                at(aside * 0.235, 0.004, -0.03),
            ],
            0.004,
            4,
            color,
        );
    }
    it.bar(at(-0.14, 0.085, 0.0), at(0.14, 0.085, 0.0), 0.005, 5, color);
}

pub(crate) fn wheelbarrow(it: &mut Solid, color: Color) {
    // The tray, wider at its rim, heaped with earth.
    let (low, high) = (0.3, 0.55);
    let foot =
        [(-0.16, -0.32), (0.16, -0.32), (0.16, 0.2), (-0.16, 0.2)].map(|(x, z)| at(x, low, z));
    let rim = [(-0.3, -0.5), (0.3, -0.5), (0.3, 0.3), (-0.3, 0.3)].map(|(x, z)| at(x, high, z));
    let middle = at(0.0, 0.43, -0.08);
    for side in 0..4 {
        let next = (side + 1) % 4;
        it.face_from(
            middle,
            &[foot[side], foot[next], rim[next], rim[side]],
            color,
        );
    }
    it.face_from(middle, &foot, color);
    it.face_from(middle, &rim, EARTH);
    it.hoop(&rim, 0.012, 6, shade(color, 0.6));
    it.ball(at(0.0, 0.55, -0.1), at(0.5, 0.2, 0.66), 12, &|_| EARTH);
    for x in [-1.0_f32, 1.0] {
        it.pipe(
            &[
                at(x * 0.05, 0.19, -0.62),
                at(x * 0.17, 0.3, -0.3),
                at(x * 0.2, 0.3, 0.22),
                at(x * 0.27, 0.56, 0.7),
            ],
            0.016,
            7,
            IRON,
        );
        it.bar(
            at(x * 0.262, 0.53, 0.64),
            at(x * 0.285, 0.605, 0.78),
            0.021,
            8,
            RUBBER,
        );
        it.pipe(
            &[
                at(x * 0.19, 0.3, 0.05),
                at(x * 0.2, 0.01, 0.12),
                at(x * 0.2, 0.01, 0.2),
                at(x * 0.19, 0.3, 0.25),
            ],
            0.013,
            6,
            IRON,
        );
    }
    it.turned(
        (at(0.0, 0.19, -0.62), Vec3::X),
        &[(-0.04, 0.15), (-0.03, 0.19), (0.03, 0.19), (0.04, 0.15)],
        18,
        RUBBER,
    );
    it.bar(
        at(-0.055, 0.19, -0.62),
        at(0.055, 0.19, -0.62),
        0.05,
        10,
        STEEL,
    );
}

pub(crate) fn hose_reel(it: &mut Solid, color: Color) {
    for x in [-0.17, 0.17] {
        it.pipe(
            &[at(x, 0.012, -0.2), at(x, 0.3, 0.0), at(x, 0.012, 0.2)],
            0.012,
            6,
            IRON,
        );
        it.turned(
            (at(x, 0.3, 0.0), Vec3::X),
            &[(-0.006, 0.23), (0.006, 0.23)],
            20,
            shade(color, 0.6),
        );
    }
    it.bar(at(-0.2, 0.3, 0.0), at(0.22, 0.3, 0.0), 0.012, 7, STEEL);
    for turn in 0..7_u8 {
        let x = -0.132 + 0.044 * f32::from(turn);
        let wide = if turn % 2 == 0 { 0.185 } else { 0.175 };
        it.hoop(
            &round(at(x, 0.3, 0.0), Vec3::X, (wide, wide), 16),
            0.021,
            6,
            color,
        );
    }
    it.pipe(
        &[
            at(0.1, 0.3, -0.185),
            at(0.1, 0.14, -0.21),
            at(0.06, 0.03, -0.25),
            at(-0.05, 0.02, -0.29),
        ],
        0.012,
        6,
        color,
    );
    it.turned(
        (at(-0.05, 0.02, -0.29), at(-1.0, 0.0, -0.35)),
        &[(0.0, 0.014), (0.05, 0.016), (0.09, 0.008)],
        8,
        BRASS,
    );
    it.pipe(
        &[
            at(0.2, 0.3, 0.0),
            at(0.215, 0.38, 0.03),
            at(0.26, 0.38, 0.03),
        ],
        0.008,
        6,
        STEEL,
    );
}

pub(crate) fn garden_gnome(it: &mut Solid, color: Color) {
    let skin = [0.62, 0.36, 0.24, 1.0];
    for x in [-0.04, 0.04] {
        it.ball(at(x, 0.025, -0.02), at(0.06, 0.05, 0.11), 8, &|_| IRON);
    }
    lathe(
        it,
        &[(0.02, 0.07), (0.1, 0.085), (0.2, 0.06), (0.22, 0.04)],
        12,
        [0.05, 0.14, 0.4, 1.0],
    );
    lathe(it, &[(0.105, 0.088), (0.125, 0.086)], 12, IRON);
    it.ball(at(0.0, 0.255, 0.0), Vec3::ONE * 0.11, 10, &|_| skin);
    it.ball(at(0.0, 0.2, -0.035), at(0.1, 0.13, 0.07), 10, &|_| WHITE);
    it.ball(at(0.0, 0.252, -0.057), at(0.026, 0.024, 0.026), 7, &|_| {
        shade(skin, 1.3)
    });
    for x in [-1.0_f32, 1.0] {
        it.ball(at(x * 0.022, 0.273, -0.047), Vec3::ONE * 0.011, 5, &|_| {
            RUBBER
        });
        it.pipe(
            &[
                at(x * 0.055, 0.195, 0.0),
                at(x * 0.1, 0.15, -0.01),
                at(x * 0.07, 0.11, -0.065),
            ],
            0.02,
            7,
            [0.05, 0.14, 0.4, 1.0],
        );
        it.ball(at(x * 0.065, 0.108, -0.072), Vec3::ONE * 0.036, 7, &|_| {
            skin
        });
    }
    it.turned(
        (at(0.0, 0.275, 0.004), at(0.0, 1.0, 0.12)),
        &[(0.0, 0.062), (0.03, 0.055), (0.19, 0.006)],
        12,
        color,
    );
}

/// Three pots of earth with something green coming up, on a tray.
pub(crate) fn seedlings(it: &mut Solid, color: Color) {
    it.bevelled(at(0.0, 0.008, 0.0), at(0.4, 0.016, 0.14), 0.004, IRON);
    for (number, x) in [-0.125, 0.0, 0.125].into_iter().enumerate() {
        let foot = (at(x, 0.014, 0.0), Vec3::Y);
        it.turned(
            foot,
            &[(0.0, 0.036), (0.075, 0.05), (0.077, 0.056), (0.095, 0.056)],
            12,
            color,
        );
        it.turned(foot, &[(0.09, 0.05), (0.097, 0.05)], 12, EARTH);
        for leaf in 0..7_u8 {
            let turn = TAU * f32::from(leaf) / 7.0 + number as f32;
            let (out, high) = (
                0.05 + 0.012 * f32::from(leaf % 2),
                0.2 + 0.03 * number as f32 - 0.02 * f32::from(leaf % 3),
            );
            let (from, to) = (
                at(x, 0.11, 0.0),
                at(x + turn.sin() * out, high, turn.cos() * out),
            );
            it.turned(
                (from, to - from),
                &[
                    (0.0, 0.003),
                    ((to - from).length() * 0.7, 0.014),
                    ((to - from).length(), 0.001),
                ],
                4,
                shade(LEAF, 0.9 + 0.2 * f32::from(leaf % 3)),
            );
        }
    }
}

pub(crate) fn traffic_cone(it: &mut Solid, color: Color) {
    it.bevelled(at(0.0, 0.015, 0.0), at(0.36, 0.03, 0.36), 0.008, RUBBER);
    lathe(it, &[(0.03, 0.13), (0.7, 0.024), (0.705, 0.018)], 16, color);
    for (low, high) in [(0.27, 0.39), (0.48, 0.56)] {
        let radius = |up: f32| 0.13 - (up - 0.03) * 0.1582 + 0.0025;
        lathe(it, &[(low, radius(low)), (high, radius(high))], 16, WHITE);
    }
}

/// A stack of flat boards on blocks to be lifted by a fork.
pub(crate) fn pallet(it: &mut Solid, color: Color) {
    for board in 0..7_u8 {
        let z = -0.45 + 0.15 * f32::from(board);
        it.bevelled(
            at(0.0, 0.133, z),
            at(1.2, 0.02, 0.1),
            0.003,
            shade(color, 0.9 + 0.08 * f32::from(board % 3)),
        );
    }
    for x in [-0.54, 0.0, 0.54] {
        it.bevelled(
            at(x, 0.113, 0.0),
            at(0.1, 0.02, 1.0),
            0.003,
            shade(color, 0.85),
        );
        it.bevelled(
            at(x, 0.01, 0.0),
            at(0.1, 0.02, 1.0),
            0.003,
            shade(color, 0.8),
        );
        for z in [-0.44, 0.0, 0.44] {
            it.bevelled(
                at(x, 0.061, z),
                at(0.1, 0.084, 0.12),
                0.003,
                shade(color, 0.75),
            );
        }
    }
}

pub(crate) fn oil_drum(it: &mut Solid, color: Color) {
    lathe(
        it,
        &[
            (0.0, 0.285),
            (0.012, 0.292),
            (0.02, 0.282),
            (0.28, 0.282),
            (0.295, 0.292),
            (0.31, 0.282),
            (0.57, 0.282),
            (0.585, 0.292),
            (0.6, 0.282),
            (0.86, 0.282),
            (0.87, 0.292),
            (0.88, 0.285),
            (0.88, 0.272),
            (0.865, 0.27),
        ],
        22,
        color,
    );
    for (x, z, radius) in [(0.16, 0.0, 0.035), (-0.17, 0.05, 0.02)] {
        it.turned(
            (at(x, 0.862, z), Vec3::Y),
            &[(0.0, radius), (0.018, radius * 0.9)],
            10,
            STEEL,
        );
    }
    lying(
        it,
        at(0.0, 0.44, -0.2805),
        &[(0.0, 0.09), (0.004, 0.09)],
        4,
        [0.8, 0.55, 0.04, 1.0],
    );
}
