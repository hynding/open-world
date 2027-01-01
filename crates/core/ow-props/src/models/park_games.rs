//! Games played on grass.

use super::bits::{BLUE, CONCRETE, GREEN, RED, SAND, YELLOW, each, settle, turns, upright};
use super::fits::{boxes, cans, orbs, rings, rods};
use super::parts::words;
use super::{IRON, STEEL, WHITE, WOOD, at};
use crate::solid::{Color, Solid, shade};
use ow_math::Vec3;

/// A basket with chains to throw discs at.
pub(crate) fn disc_basket(it: &mut Solid, color: Color) {
    cans(it, CONCRETE, &[[0.0, 0.0, 0.0, 0.3, 0.03]]);
    cans(it, STEEL, &[[0.0, 0.03, 0.0, 0.03, 1.6]]);
    upright(
        it,
        at(0.0, 1.3, 0.0),
        &[(0.0, 0.31), (0.12, 0.31), (0.14, 0.29)],
        16,
        color,
    );
    words(it, at(0.0, 1.36, -0.3175), 0.09, "7", WHITE);
    for (sin, cos, _) in turns(12) {
        rods(
            it,
            0.007,
            STEEL,
            &[
                [sin * 0.27, 1.3, cos * 0.27, sin * 0.1, 0.95, cos * 0.1],
                [sin * 0.1, 0.95, cos * 0.1, sin * 0.04, 0.72, cos * 0.04],
            ],
        );
    }
    rings(it, Vec3::Y, (0.34, 0.012), STEEL, &[[0.0, 0.78, 0.0]]);
    rings(it, Vec3::Y, (0.34, 0.01), STEEL, &[[0.0, 0.6, 0.0]]);
    for (sin, cos, _) in turns(14) {
        rods(
            it,
            0.006,
            STEEL,
            &[
                [sin * 0.34, 0.78, cos * 0.34, sin * 0.34, 0.6, cos * 0.34],
                [sin * 0.34, 0.6, cos * 0.34, 0.0, 0.58, 0.0],
            ],
        );
    }
    upright(
        it,
        at(0.12, 0.61, 0.1),
        &[(0.0, 0.1), (0.02, 0.11), (0.025, 0.08)],
        14,
        shade(BLUE, 2.0),
    );
}

/// A lane of sand with balls to roll.
pub(crate) fn bocce_lane(it: &mut Solid, color: Color) {
    boxes(it, SAND, &[[0.0, 0.0, 0.0, 2.4, 0.05, 5.0]]);
    boxes(
        it,
        color,
        &[
            [1.25, 0.0, 0.0, 0.1, 0.16, 5.2],
            [-1.25, 0.0, 0.0, 0.1, 0.16, 5.2],
        ],
    );
    boxes(
        it,
        color,
        &[
            [0.0, 0.0, 2.55, 2.6, 0.16, 0.1],
            [0.0, 0.0, -2.55, 2.6, 0.16, 0.1],
        ],
    );
    for (x, z, number) in [
        (0.1_f32, -1.5_f32, 0_u8),
        (-0.3, -1.3, 1),
        (0.35, -1.7, 1),
        (-0.1, -1.05, 0),
        (0.6, -0.9, 0),
        (-0.6, -1.9, 1),
    ] {
        orbs(
            it,
            if number == 0 { RED } else { shade(GREEN, 1.4) },
            &[[x, 0.1, z, 0.11, 0.11, 0.11]],
        );
    }
    orbs(it, WHITE, &[[0.05, 0.075, -1.35, 0.05, 0.05, 0.05]]);
    boxes(it, WOOD, &[[1.05, 0.05, 2.1, 0.2, 0.1, 0.4]]);
}

/// A pit with a stake to throw horseshoes at.
pub(crate) fn horseshoe_stakes(it: &mut Solid, color: Color) {
    boxes(it, SAND, &[[0.0, 0.0, 0.2, 1.1, 0.1, 1.2]]);
    boxes(
        it,
        color,
        &[
            [0.0, 0.0, 0.85, 1.3, 0.6, 0.08],
            [0.0, 0.0, -0.45, 1.3, 0.14, 0.08],
        ],
    );
    boxes(
        it,
        color,
        &[
            [0.6, 0.0, 0.2, 0.08, 0.14, 1.3],
            [-0.6, 0.0, 0.2, 0.08, 0.14, 1.3],
        ],
    );
    cans(it, IRON, &[[0.0, 0.1, 0.25, 0.02, 0.36]]);
    for (x, y, z, turn) in [
        (0.02_f32, 0.12_f32, 0.2_f32, 0.3_f32),
        (-0.28, 0.115, 0.0, 2.0),
        (0.3, 0.115, 0.1, 4.0),
    ] {
        for step in 0..8_u8 {
            let place = |s: u8| {
                let a = turn + f32::from(s) * 0.6;
                at(x + a.sin() * 0.075, y, z + a.cos() * 0.09)
            };
            it.bar(place(step), place(step + 1), 0.011, 5, STEEL);
        }
    }
}

/// Hoops, mallets and balls for croquet.
pub(crate) fn croquet_set(it: &mut Solid, color: Color) {
    for (x, z) in [(-0.7_f32, -0.5_f32), (0.2, -0.1), (0.8, 0.5)] {
        rods(
            it,
            0.008,
            WHITE,
            &[
                [x - 0.07, 0.0, z, x - 0.07, 0.3, z],
                [x + 0.07, 0.0, z, x + 0.07, 0.3, z],
                [x - 0.07, 0.3, z, x + 0.07, 0.3, z],
            ],
        );
    }
    cans(it, color, &[[0.0, 0.0, 0.7, 0.02, 0.6]]);
    for (y, tone) in [(0.3_f32, RED), (0.37, YELLOW), (0.44, BLUE), (0.51, GREEN)] {
        cans(it, tone, &[[0.0, y, 0.7, 0.023, 0.05]]);
    }
    for (x, z, tone) in [
        (-0.3_f32, -0.5_f32, RED),
        (0.35, 0.3, shade(BLUE, 1.5)),
        (0.6, -0.4, YELLOW),
    ] {
        orbs(it, tone, &[[x, 0.046, z, 0.092, 0.092, 0.092]]);
    }
    for (x, tone) in [(-0.45_f32, RED), (-0.35, BLUE)] {
        it.bar(at(x, 0.03, -0.1), at(x + 0.05, 0.03, 0.8), 0.012, 7, color);
        it.bar(
            at(x - 0.1, 0.035, -0.1),
            at(x + 0.1, 0.035, -0.1),
            0.035,
            9,
            shade(color, 1.2),
        );
        rods(
            it,
            0.037,
            tone,
            &[[x - 0.02, 0.037, -0.1, x + 0.02, 0.037, -0.1]],
        );
    }
}

/// A net with rackets for badminton.
pub(crate) fn badminton_net(it: &mut Solid, color: Color) {
    boxes(
        it,
        IRON,
        &[
            [2.5, 0.0, 0.0, 0.04, 0.03, 1.1],
            [-2.5, 0.0, 0.0, 0.04, 0.03, 1.1],
        ],
    );
    cans(
        it,
        IRON,
        &[[2.5, 0.0, 0.0, 0.02, 1.56], [-2.5, 0.0, 0.0, 0.02, 1.56]],
    );
    boxes(it, WHITE, &[[0.0, 1.5, 0.0, 5.0, 0.06, 0.012]]);
    rods(
        it,
        0.004,
        shade(color, 0.6),
        &[[-2.5, 0.78, 0.0, 2.5, 0.78, 0.0]],
    );
    for spot in 0..40_u8 {
        rods(
            it,
            0.0025,
            shade(color, 0.5),
            &[[
                f32::from(spot) * 0.125 - 2.44,
                0.78,
                0.0,
                f32::from(spot) * 0.125 - 2.44,
                1.5,
                0.0,
            ]],
        );
    }
    for level in 0..5_u8 {
        rods(
            it,
            0.0025,
            shade(color, 0.5),
            &[[
                -2.5,
                0.9 + f32::from(level) * 0.12,
                0.0,
                2.5,
                0.9 + f32::from(level) * 0.12,
                0.0,
            ]],
        );
    }
    for (x, tone) in [(-0.6_f32, RED), (-0.2, shade(BLUE, 1.5))] {
        rods(it, 0.008, tone, &[[x, 0.01, -0.9, x, 0.01, -0.5]]);
        for step in 0..12_u8 {
            let place = |s: u8| {
                let a = f32::from(s) / 12.0 * std::f32::consts::TAU;
                at(x + a.sin() * 0.1, 0.012, -0.38 + a.cos() * 0.125)
            };
            it.bar(place(step), place(step + 1), 0.006, 5, tone);
        }
        rods(
            it,
            0.002,
            WHITE,
            &[
                [x - 0.05, 0.012, -0.49, x - 0.05, 0.012, -0.27],
                [x, 0.012, -0.5, x, 0.012, -0.26],
                [x + 0.05, 0.012, -0.49, x + 0.05, 0.012, -0.27],
                [x - 0.095, 0.012, -0.38, x + 0.095, 0.012, -0.38],
            ],
        );
    }
    upright(
        it,
        at(0.15, 0.0, -0.6),
        &[(0.0, 0.015), (0.02, 0.02), (0.07, 0.035)],
        8,
        WHITE,
    );
    settle(it);
}

/// A tower of large wooden blocks.
pub(crate) fn giant_tumbling_tower(it: &mut Solid, color: Color) {
    for level in 0..14_u8 {
        let y = f32::from(level) * 0.09;
        for spot in 0..3_u8 {
            if (level * 5 + spot * 3) % 11 == 4 {
                continue;
            }
            let off = (f32::from(spot) - 1.0) * 0.15 + f32::from((level + spot) % 3) * 0.006;
            let size = if level % 2 == 0 {
                at(0.145, 0.088, 0.45)
            } else {
                at(0.45, 0.088, 0.145)
            };
            let middle = if level % 2 == 0 {
                at(off, y + 0.045, 0.0)
            } else {
                at(0.0, y + 0.045, off)
            };
            it.bevelled(
                middle,
                size,
                0.006,
                shade(color, 0.85 + 0.1 * f32::from((level + spot * 2) % 4)),
            );
        }
    }
    boxes(
        it,
        color,
        &[
            [0.5, 0.0, -0.1, 0.145, 0.088, 0.45],
            [-0.45, 0.0, 0.3, 0.45, 0.088, 0.145],
        ],
    );
}

/// A tall game of four in a row.
pub(crate) fn four_in_a_row(it: &mut Solid, color: Color) {
    boxes(
        it,
        color,
        &[
            [0.62, 0.0, 0.0, 0.08, 1.3, 0.1],
            [-0.62, 0.0, 0.0, 0.08, 1.3, 0.1],
        ],
    );
    boxes(
        it,
        color,
        &[
            [0.62, 0.0, 0.0, 0.1, 0.06, 0.6],
            [-0.62, 0.0, 0.0, 0.1, 0.06, 0.6],
        ],
    );
    for column in 0..8_u8 {
        boxes(
            it,
            color,
            &[[
                (f32::from(column) - 3.5) * 0.16,
                0.28,
                0.0,
                0.035,
                0.98,
                0.07,
            ]],
        );
    }
    for row in 0..7_u8 {
        boxes(
            it,
            color,
            &[[0.0, 0.28 + f32::from(row) * 0.155, 0.0, 1.2, 0.035, 0.07]],
        );
    }
    for (x, y, number) in each(7, 6) {
        let heap = [3_u8, 1, 4, 5, 2, 1, 0][usize::from(number % 7)];
        if f32::from(heap) <= y + 2.5 {
            continue;
        }
        it.turned(
            (at(x * 0.16, 0.375 + (y + 2.5) * 0.155, 0.018), -Vec3::Z),
            &[(0.0, 0.066), (0.036, 0.066)],
            12,
            if (number * 3 + number / 7) % 2 == 0 {
                RED
            } else {
                YELLOW
            },
        );
    }
}

/// A ball on a rope round a pole.
pub(crate) fn tetherball_pole(it: &mut Solid, color: Color) {
    cans(it, CONCRETE, &[[0.0, 0.0, 0.0, 0.35, 0.05]]);
    cans(it, STEEL, &[[0.0, 0.05, 0.0, 0.03, 2.9]]);
    rods(
        it,
        0.008,
        WHITE,
        &[
            [0.0, 2.92, 0.0, 0.25, 1.9, -0.1],
            [0.25, 1.9, -0.1, 0.32, 1.12, -0.15],
        ],
    );
    orbs(it, color, &[[0.33, 1.0, -0.15, 0.24, 0.24, 0.24]]);
}

/// Two balls on a string to throw at a ladder.
pub(crate) fn ladder_toss(it: &mut Solid, color: Color) {
    rods(
        it,
        0.018,
        color,
        &[
            [0.33, 0.0, 0.0, 0.33, 1.05, 0.0],
            [-0.33, 0.0, 0.0, -0.33, 1.05, 0.0],
        ],
    );
    rods(
        it,
        0.018,
        color,
        &[
            [0.33, 0.0, -0.3, 0.33, 0.0, 0.3],
            [-0.33, 0.0, -0.3, -0.33, 0.0, 0.3],
        ],
    );
    for (y, tone) in [(0.35_f32, shade(BLUE, 1.6)), (0.7, YELLOW), (1.05, RED)] {
        rods(it, 0.018, tone, &[[-0.33, y, 0.0, 0.33, y, 0.0]]);
    }
    for (x, y, tone) in [(-0.1_f32, 0.7_f32, RED), (0.15, 1.05, shade(BLUE, 1.5))] {
        it.pipe(
            &[
                at(x, y - 0.2, -0.025),
                at(x + 0.01, y, -0.025),
                at(x + 0.03, y + 0.02, 0.0),
                at(x + 0.05, y, 0.0),
                at(x + 0.06, y - 0.14, 0.025),
            ],
            0.004,
            6,
            WHITE,
        );
        orbs(
            it,
            tone,
            &[
                [x, y - 0.22, -0.025, 0.05, 0.05, 0.05],
                [x + 0.06, y - 0.16, 0.025, 0.05, 0.05, 0.05],
            ],
        );
    }
    orbs(
        it,
        RED,
        &[
            [-0.3, 0.025, -0.5, 0.05, 0.05, 0.05],
            [-0.1, 0.025, -0.58, 0.05, 0.05, 0.05],
        ],
    );
    rods(it, 0.004, WHITE, &[[-0.3, 0.02, -0.5, -0.1, 0.02, -0.58]]);
    settle(it);
}
