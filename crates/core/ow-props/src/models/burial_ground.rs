//! What stands in cemeteries.

use super::bits::{
    BRASS, CONCRETE, CREAM, EARTH, LEAF, RED, at_each, corners, each, gay, settle, stone, turned,
    two_sided, upright,
};
use super::fits::{boxes, cans, labels, orbs, rings, rods};
use super::parts::words;
use super::{STEEL, at};
use crate::glow::LANTERN_GLASS;
use crate::solid::{Color, Solid, shade};
use ow_math::Vec3;
use std::f32::consts::PI;

/// A small house of stone for a family's dead.
pub(crate) fn mausoleum(it: &mut Solid, color: Color) {
    boxes(
        it,
        shade(color, 0.9),
        &[
            [0.0, 0.0, 0.0, 3.4, 0.2, 3.6],
            [0.0, 0.2, -1.5, 2.6, 0.15, 0.5],
        ],
    );
    boxes(it, color, &[[0.0, 0.2, 0.3, 2.8, 2.6, 2.7]]);
    for x in [-1.15_f32, -0.5, 0.5, 1.15] {
        upright(
            it,
            at(x, 0.2, -1.35),
            &[
                (0.0, 0.2),
                (0.1, 0.2),
                (0.12, 0.14),
                (2.35, 0.12),
                (2.4, 0.19),
                (2.55, 0.19),
            ],
            14,
            shade(color, 1.12),
        );
    }
    boxes(it, shade(color, 1.05), &[[0.0, 2.78, 0.1, 3.2, 0.3, 3.2]]);
    it.face(
        &[
            at(1.7, 3.08, -1.55),
            at(-1.7, 3.08, -1.55),
            at(0.0, 3.85, -1.55),
        ],
        color,
    );
    it.face(
        &[
            at(-1.7, 3.08, 1.75),
            at(1.7, 3.08, 1.75),
            at(0.0, 3.85, 1.75),
        ],
        color,
    );
    for side in [-1.0_f32, 1.0] {
        two_sided(
            it,
            &[
                at(side * 1.75, 3.06, -1.6),
                at(side * 1.75, 3.06, 1.8),
                at(0.0, 3.9, 1.8),
                at(0.0, 3.9, -1.6),
            ],
            shade(color, 0.75),
        );
    }
    boxes(it, shade(BRASS, 0.5), &[[0.0, 0.3, -1.06, 0.9, 1.9, 0.04]]);
    for (x, _, _) in each(4, 1) {
        boxes(
            it,
            shade(BRASS, 0.3),
            &[[x * 0.22, 0.4, -1.09, 0.03, 1.7, 0.03]],
        );
    }
    words(
        it,
        at(0.0, 2.93, -1.51),
        0.16,
        "IN PEACE",
        shade(color, 0.4),
    );
}

/// A grave with an angel.
pub(crate) fn praying_angel_grave(it: &mut Solid, color: Color) {
    boxes(
        it,
        shade(color, 0.85),
        &[
            [0.0, 0.0, 0.0, 0.9, 0.2, 0.7],
            [0.0, 0.2, 0.0, 0.7, 0.5, 0.5],
        ],
    );
    labels(it, shade(color, 0.5), &[[0.0, 0.45, -0.255, 0.5, 0.2]]);
    upright(
        it,
        at(0.0, 0.7, 0.0),
        &[
            (0.0, 0.24),
            (0.25, 0.2),
            (0.6, 0.13),
            (0.8, 0.15),
            (0.92, 0.07),
            (0.98, 0.05),
        ],
        12,
        color,
    );
    orbs(it, color, &[[0.0, 1.78, 0.0, 0.17, 0.22, 0.18]]);
    rods(
        it,
        0.045,
        color,
        &[
            [0.15, 1.5, 0.0, 0.1, 1.35, -0.18],
            [-0.15, 1.5, 0.0, -0.1, 1.35, -0.18],
        ],
    );
    rods(
        it,
        0.035,
        color,
        &[
            [0.1, 1.35, -0.18, 0.0, 1.5, -0.2],
            [-0.1, 1.35, -0.18, -0.0, 1.5, -0.2],
        ],
    );
    for side in [-1.0_f32, 1.0] {
        two_sided(
            it,
            &[
                at(side * 0.05, 1.5, 0.1),
                at(side * 0.3, 1.95, 0.22),
                at(side * 0.42, 1.7, 0.24),
                at(side * 0.38, 1.2, 0.22),
                at(side * 0.2, 0.85, 0.16),
                at(side * 0.07, 1.1, 0.11),
            ],
            shade(color, 1.05),
        );
    }
}

/// A wide polished stone with flowers.
pub(crate) fn family_grave(it: &mut Solid, color: Color) {
    boxes(it, shade(color, 1.6), &[[0.0, 0.0, 0.1, 2.1, 0.15, 1.0]]);
    boxes(it, color, &[[0.0, 0.15, 0.2, 1.5, 1.1, 0.18]]);
    boxes(
        it,
        shade(color, 1.3),
        &[
            [0.9, 0.15, 0.2, 0.26, 0.9, 0.26],
            [-0.9, 0.15, 0.2, 0.26, 0.9, 0.26],
        ],
    );
    it.face(
        &[
            at(0.75, 1.25, 0.11),
            at(-0.75, 1.25, 0.11),
            at(-0.4, 1.42, 0.11),
            at(0.4, 1.42, 0.11),
        ],
        color,
    );
    it.face(
        &[
            at(-0.75, 1.25, 0.29),
            at(0.75, 1.25, 0.29),
            at(0.4, 1.42, 0.29),
            at(-0.4, 1.42, 0.29),
        ],
        color,
    );
    it.face(
        &[
            at(0.4, 1.42, 0.11),
            at(-0.4, 1.42, 0.11),
            at(-0.4, 1.42, 0.29),
            at(0.4, 1.42, 0.29),
        ],
        color,
    );
    words(it, at(0.0, 1.0, 0.1), 0.14, "ALWAYS LOVED", BRASS);
    for level in 0..3_u8 {
        labels(
            it,
            shade(CREAM, 0.7),
            &[
                [0.36, 0.5 + f32::from(level) * 0.12, 0.105, 0.5, 0.03],
                [-0.36, 0.5 + f32::from(level) * 0.12, 0.105, 0.5, 0.03],
            ],
        );
    }
    for x in [-0.55_f32, 0.55] {
        cans(it, STEEL, &[[x, 0.15, -0.15, 0.09, 0.2]]);
        for (way, piece) in at_each(7) {
            orbs(
                it,
                gay(piece + 1),
                &[[
                    x + way.x * 0.14,
                    0.46 + way.y * 0.1,
                    -0.15 + way.z * 0.14,
                    0.11,
                    0.1,
                    0.11,
                ]],
            );
        }
    }
}

/// An old cross with a ring.
pub(crate) fn celtic_cross(it: &mut Solid, color: Color) {
    boxes(
        it,
        shade(color, 0.9),
        &[
            [0.0, 0.0, 0.0, 0.9, 0.2, 0.6],
            [0.0, 0.2, 0.0, 0.6, 0.25, 0.42],
        ],
    );
    boxes(
        it,
        color,
        &[
            [0.0, 0.45, 0.0, 0.24, 1.7, 0.16],
            [0.0, 1.45, 0.0, 0.95, 0.24, 0.16],
        ],
    );
    rings(
        it,
        Vec3::Z,
        (0.32, 0.05),
        shade(color, 0.9),
        &[[0.0, 1.57, 0.0]],
    );
    for (x, y) in [
        (0.0_f32, 1.57_f32),
        (0.36, 1.57),
        (-0.36, 1.57),
        (0.0, 1.95),
        (0.0, 1.1),
    ] {
        orbs(it, shade(color, 1.15), &[[x, y, -0.08, 0.12, 0.12, 0.06]]);
    }
    orbs(
        it,
        LEAF,
        &[
            [0.2, 0.25, -0.15, 0.4, 0.25, 0.3],
            [-0.15, 0.5, 0.08, 0.2, 0.4, 0.2],
        ],
    );
}

/// A small stone with fresh flowers.
pub(crate) fn grave_with_flowers(it: &mut Solid, color: Color) {
    boxes(it, color, &[[0.0, 0.0, 0.3, 0.7, 0.75, 0.14]]);
    it.turned(
        (at(0.0, 0.75, 0.23), Vec3::Z),
        &[(0.0, 0.35), (0.14, 0.35)],
        20,
        color,
    );
    labels(it, shade(color, 0.5), &[[0.0, 0.62, 0.222, 0.4, 0.3]]);
    boxes(it, EARTH, &[[0.0, 0.0, -0.4, 0.8, 0.05, 1.2]]);
    for (way, piece) in at_each(16) {
        orbs(
            it,
            shade(gay(piece), 1.3),
            &[[
                way.x * 0.25,
                0.14 + way.y * 0.08,
                -0.1 + way.z * 0.2,
                0.13,
                0.1,
                0.13,
            ]],
        );
    }
    rings(
        it,
        at(0.0, 1.0, 0.5),
        (0.2, 0.04),
        LEAF,
        &[[0.0, 0.12, -0.7]],
    );
    cans(it, RED, &[[0.28, 0.05, -0.55, 0.035, 0.1]]);
    settle(it);
}

/// A stone bench with a name on it.
pub(crate) fn memorial_bench(it: &mut Solid, color: Color) {
    boxes(it, shade(color, 0.9), &[[0.0, 0.0, 0.0, 1.7, 0.06, 0.6]]);
    boxes(
        it,
        color,
        &[
            [0.58, 0.06, 0.0, 0.2, 0.36, 0.4],
            [-0.58, 0.06, 0.0, 0.2, 0.36, 0.4],
        ],
    );
    it.bevelled(
        at(0.0, 0.47, 0.0),
        at(1.6, 0.11, 0.5),
        0.03,
        shade(color, 1.1),
    );
    words(
        it,
        at(0.0, 0.47, -0.253),
        0.07,
        "SIT WITH US",
        shade(color, 0.4),
    );
    boxes(it, LEAF, &[[0.3, 0.525, 0.05, 0.3, 0.02, 0.05]]);
    orbs(it, RED, &[[0.18, 0.55, 0.05, 0.09, 0.07, 0.09]]);
}

/// An iron arch over the way in.
pub(crate) fn cemetery_gateway(it: &mut Solid, color: Color) {
    boxes(
        it,
        CONCRETE,
        &[
            [1.9, 0.0, 0.0, 0.6, 2.4, 0.6],
            [-1.9, 0.0, 0.0, 0.6, 2.4, 0.6],
        ],
    );
    boxes(
        it,
        shade(CONCRETE, 1.15),
        &[
            [1.9, 2.4, 0.0, 0.75, 0.15, 0.75],
            [-1.9, 2.4, 0.0, 0.75, 0.15, 0.75],
        ],
    );
    stone(it, at(1.9, 2.7, 0.0), at(0.4, 0.4, 0.4), 2, CONCRETE);
    stone(it, at(-1.9, 2.7, 0.0), at(0.4, 0.4, 0.4), 3, CONCRETE);
    for piece in 0..12_u8 {
        let (a, b) = (
            PI * f32::from(piece) / 12.0,
            PI * f32::from(piece + 1) / 12.0,
        );
        rods(
            it,
            0.035,
            color,
            &[
                [
                    -a.cos() * 1.7,
                    2.45 + a.sin() * 0.9,
                    0.0,
                    -b.cos() * 1.7,
                    2.45 + b.sin() * 0.9,
                    0.0,
                ],
                [
                    -a.cos() * 1.5,
                    2.45 + a.sin() * 0.6,
                    0.0,
                    -b.cos() * 1.5,
                    2.45 + b.sin() * 0.6,
                    0.0,
                ],
            ],
        );
        if piece % 2 == 0 {
            rods(
                it,
                0.015,
                color,
                &[[
                    -a.cos() * 1.7,
                    2.45 + a.sin() * 0.9,
                    0.0,
                    -b.cos() * 1.5,
                    2.45 + b.sin() * 0.6,
                    0.0,
                ]],
            );
        }
    }
    for side in [-1.0_f32, 1.0] {
        turned(
            it,
            at(side * 1.58, 0.0, 0.0),
            (Vec3::Y, side * -1.0),
            |it| {
                for a in 0..8_u8 {
                    let x = -side * f32::from(a) * 0.19;
                    rods(
                        it,
                        0.014,
                        color,
                        &[[x, 0.1, 0.0, x, 1.75 + f32::from(a) * 0.05, 0.0]],
                    );
                }
                rods(
                    it,
                    0.025,
                    color,
                    &[
                        [0.0, 0.25, 0.0, -side * 1.35, 0.25, 0.0],
                        [0.0, 1.6, 0.0, -side * 1.35, 1.6, 0.0],
                    ],
                );
            },
        );
    }
}

/// A wall with small doors for ashes.
pub(crate) fn wall_of_urns(it: &mut Solid, color: Color) {
    boxes(
        it,
        shade(color, 0.9),
        &[
            [0.0, 0.0, 0.0, 3.0, 0.2, 0.7],
            [0.0, 2.2, 0.0, 3.0, 0.14, 0.7],
        ],
    );
    boxes(it, color, &[[0.0, 0.2, 0.03, 2.8, 2.0, 0.5]]);
    for (x, y, number) in each(7, 5) {
        boxes(
            it,
            shade(color, 1.1 + f32::from(number * 7 % 5) * 0.03),
            &[[x * 0.39, 1.03 + y * 0.38, -0.23, 0.36, 0.35, 0.03]],
        );
        boxes(
            it,
            shade(BRASS, 0.7),
            &[[x * 0.39, 1.18 + y * 0.38, -0.25, 0.2, 0.08, 0.01]],
        );
        if number % 4 == 1 {
            cans(
                it,
                STEEL,
                &[[x * 0.39 + 0.13, 1.05 + y * 0.38, -0.28, 0.02, 0.08]],
            );
            orbs(
                it,
                gay(number),
                &[[x * 0.39 + 0.13, 1.16 + y * 0.38, -0.28, 0.09, 0.08, 0.09]],
            );
        }
    }
}

/// Three lanterns with candles on a stone.
pub(crate) fn grave_lanterns(it: &mut Solid, color: Color) {
    boxes(it, CONCRETE, &[[0.0, 0.0, 0.0, 1.0, 0.1, 0.45]]);
    for (x, tall, tone) in [
        (-0.3_f32, 0.3_f32, color),
        (0.02, 0.4, color),
        (0.32, 0.26, RED),
    ] {
        boxes(
            it,
            tone,
            &[
                [x, 0.1, 0.0, 0.18, 0.03, 0.18],
                [x, 0.1 + tall, 0.0, 0.2, 0.03, 0.2],
            ],
        );
        for (a, b) in corners(0.08, 0.08) {
            boxes(it, tone, &[[x + a, 0.1, b, 0.015, tall, 0.015]]);
        }
        orbs(
            it,
            LANTERN_GLASS,
            &[[x, 0.18 + tall * 0.3, 0.0, 0.07, tall * 0.4, 0.07]],
        );
        upright(
            it,
            at(x, 0.13 + tall, 0.0),
            &[(0.0, 0.12), (0.07, 0.03)],
            4,
            tone,
        );
        rings(it, Vec3::Z, (0.04, 0.006), tone, &[[x, 0.23 + tall, 0.0]]);
    }
}
