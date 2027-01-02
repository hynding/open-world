//! What lies about a pool.

use super::bits::{
    BLUE, CREAM, DARK, GREEN, LINEN, ORANGE, PANE, SAND, YELLOW, each, settle, turns, two_sided,
    upright,
};
use super::fits::{boxes, cans, orbs, rings, rods};
use super::parts::{PINK, words};
use super::{IRON, STEEL, WHITE, WOOD, at};
use crate::solid::{Color, Solid, shade};
use ow_math::Vec3;

/// Towels rolled in a basket by the pool.
pub(crate) fn rolled_pool_towels(it: &mut Solid, color: Color) {
    boxes(it, WOOD, &[[0.0, 0.0, 0.0, 0.7, 0.05, 0.45]]);
    boxes(
        it,
        WOOD,
        &[
            [0.0, 0.05, 0.2, 0.7, 0.2, 0.02],
            [0.0, 0.05, -0.2, 0.7, 0.2, 0.02],
        ],
    );
    boxes(
        it,
        WOOD,
        &[
            [0.34, 0.05, 0.0, 0.02, 0.2, 0.42],
            [-0.34, 0.05, 0.0, 0.02, 0.2, 0.42],
        ],
    );
    for (x, y, number) in each(5, 2) {
        it.turned(
            (at(x * 0.13, 0.19 + y * 0.12, -0.2), Vec3::Z),
            &[(0.0, 0.06), (0.4, 0.06)],
            10,
            if number % 2 == 0 { color } else { WHITE },
        );
        it.turned(
            (at(x * 0.13, 0.19 + y * 0.12, -0.201), -Vec3::Z),
            &[(0.0, 0.025), (0.003, 0.025)],
            8,
            shade(color, 0.7),
        );
    }
}

/// A net and a brush for a pool on a wall rack.
pub(crate) fn pool_net_on_hooks(it: &mut Solid, color: Color) {
    boxes(
        it,
        WOOD,
        &[
            [0.8, 0.0, 0.0, 0.08, 1.2, 0.08],
            [-0.8, 0.0, 0.0, 0.08, 1.2, 0.08],
        ],
    );
    boxes(
        it,
        WOOD,
        &[
            [0.0, 0.9, 0.0, 1.7, 0.1, 0.04],
            [0.0, 0.9, -0.0, 1.7, 0.1, 0.04],
        ],
    );
    rods(it, 0.014, color, &[[-1.3, 0.97, -0.08, 1.3, 0.97, -0.08]]);
    rods(it, 0.014, BLUE, &[[-1.3, 0.87, -0.08, 1.2, 0.87, -0.08]]);
    it.pipe(
        &[
            at(1.3, 0.97, -0.08),
            at(1.4, 1.15, -0.08),
            at(1.75, 1.15, -0.08),
            at(1.75, 0.8, -0.08),
            at(1.4, 0.8, -0.08),
            at(1.3, 0.97, -0.08),
        ],
        0.012,
        6,
        BLUE,
    );
    two_sided(
        it,
        &[
            at(1.4, 1.15, -0.07),
            at(1.75, 1.15, -0.07),
            at(1.75, 0.8, -0.07),
            at(1.4, 0.8, -0.07),
        ],
        PANE,
    );
    boxes(it, WHITE, &[[1.25, 0.82, -0.1, 0.08, 0.1, 0.5]]);
    boxes(it, BLUE, &[[1.25, 0.78, -0.1, 0.05, 0.04, 0.48]]);
    rings(
        it,
        at(0.3, 0.0, 1.0),
        (0.3, 0.03),
        shade(BLUE, 2.0),
        &[[-0.3, 0.6, -0.1]],
    );
}

/// A large blown up flamingo.
pub(crate) fn inflatable_flamingo(it: &mut Solid, color: Color) {
    for (sin, cos, _) in turns(14) {
        orbs(
            it,
            color,
            &[[sin * 0.46, 0.18, 0.1 + cos * 0.5, 0.36, 0.34, 0.36]],
        );
    }
    it.pipe(
        &[
            at(0.0, 0.3, -0.45),
            at(0.0, 0.6, -0.62),
            at(0.0, 0.9, -0.55),
            at(0.0, 1.02, -0.4),
            at(0.0, 0.95, -0.28),
        ],
        0.09,
        6,
        color,
    );
    orbs(it, color, &[[0.0, 0.97, -0.34, 0.2, 0.2, 0.28]]);
    it.turned(
        (at(0.0, 0.93, -0.22), at(0.0, -0.6, 0.5)),
        &[(0.0, 0.07), (0.1, 0.06), (0.2, 0.01)],
        8,
        DARK,
    );
    orbs(
        it,
        DARK,
        &[
            [0.09, 1.0, -0.33, 0.03, 0.05, 0.05],
            [-0.09, 1.0, -0.33, 0.03, 0.05, 0.05],
        ],
    );
    two_sided(
        it,
        &[at(0.0, 0.3, 0.6), at(-0.15, 0.5, 0.8), at(0.15, 0.5, 0.8)],
        shade(color, 0.9),
    );
    for side in [-1.0_f32, 1.0] {
        orbs(
            it,
            shade(color, 0.9),
            &[[side * 0.5, 0.36, 0.15, 0.14, 0.3, 0.5]],
        );
    }
    settle(it);
}

/// Foam noodles and a swim ring.
pub(crate) fn ring_and_noodles(it: &mut Solid, color: Color) {
    for (number, tone) in (0..4_u8).zip([ORANGE, shade(GREEN, 1.5), PINK, shade(BLUE, 1.8)]) {
        let x = f32::from(number) * 0.11 - 0.2;
        it.turned(
            (
                at(x, 0.0, 0.05),
                at(0.04 * f32::from(number) - 0.05, 1.0, 0.12),
            ),
            &[(0.0, 0.035), (1.5, 0.035)],
            8,
            tone,
        );
    }
    rings(
        it,
        at(0.0, 0.35, -1.0),
        (0.34, 0.1),
        color,
        &[[0.1, 0.42, -0.14]],
    );
    for (sin, cos, _) in turns(4) {
        orbs(
            it,
            WHITE,
            &[[
                0.1 + sin * 0.34,
                0.42 + cos * 0.33,
                -0.14 + cos * 0.1,
                0.21,
                0.21,
                0.2,
            ]],
        );
    }
    cans(it, IRON, &[[0.0, 0.0, 0.1, 0.3, 0.03]]);
    settle(it);
}

/// A board with the rules of a pool.
pub(crate) fn pool_rules_board(it: &mut Solid, color: Color) {
    boxes(
        it,
        STEEL,
        &[
            [0.38, 0.0, 0.0, 0.05, 1.7, 0.05],
            [-0.38, 0.0, 0.0, 0.05, 1.7, 0.05],
        ],
    );
    boxes(it, color, &[[0.0, 0.75, -0.03, 0.9, 0.9, 0.02]]);
    words(it, at(0.0, 1.53, -0.042), 0.11, "POOL RULES", WHITE);
    for a in 0..6_u8 {
        boxes(
            it,
            WHITE,
            &[[0.06, 1.35 - f32::from(a) * 0.09, -0.042, 0.6, 0.03, 0.004]],
        );
        orbs(
            it,
            YELLOW,
            &[[-0.34, 1.365 - f32::from(a) * 0.09, -0.042, 0.04, 0.04, 0.01]],
        );
    }
}

/// A round bed with a roof by a pool.
pub(crate) fn outdoor_daybed(it: &mut Solid, color: Color) {
    upright(
        it,
        at(0.0, 0.0, 0.0),
        &[(0.0, 0.9), (0.3, 0.95), (0.32, 0.9)],
        20,
        color,
    );
    upright(
        it,
        at(0.0, 0.3, 0.0),
        &[(0.0, 0.88), (0.1, 0.9), (0.17, 0.82), (0.17, 0.1)],
        20,
        LINEN,
    );
    for piece in 0..7_u8 {
        let (a, b) = (
            0.03 + 3.08 * f32::from(piece) / 7.0,
            0.03 + 3.08 * f32::from(piece + 1) / 7.0,
        );
        let roof = |turn: f32, lean: f32| {
            at(
                turn.cos() * 0.95,
                0.35 + turn.sin() * lean.cos() * 1.25,
                0.1 + turn.sin() * lean.sin() * 0.85,
            )
        };
        for level in 0..4_u8 {
            let (low, high) = (
                0.15 + f32::from(level) * 0.33,
                0.48 + f32::from(level) * 0.33,
            );
            two_sided(
                it,
                &[roof(a, low), roof(b, low), roof(b, high), roof(a, high)],
                shade(CREAM, 0.9 + 0.05 * f32::from(level)),
            );
        }
    }
    for (x, tone) in [(-0.4_f32, BLUE), (0.1, ORANGE), (0.5, shade(BLUE, 2.0))] {
        it.bevelled(at(x, 0.6, 0.42), at(0.4, 0.34, 0.16), 0.06, tone);
    }
}

/// A small table with cold drinks and a hat.
pub(crate) fn side_table_with_drinks(it: &mut Solid, color: Color) {
    cans(it, color, &[[0.0, 0.42, 0.0, 0.28, 0.025]]);
    rods(
        it,
        0.014,
        color,
        &[
            [0.15, 0.0, 0.15, 0.1, 0.42, 0.1],
            [-0.15, 0.0, 0.15, -0.1, 0.42, 0.1],
            [0.15, 0.0, -0.15, 0.1, 0.42, -0.1],
            [-0.15, 0.0, -0.15, -0.1, 0.42, -0.1],
        ],
    );
    for (x, z, tone) in [(-0.1_f32, -0.05_f32, ORANGE), (0.08, -0.12, PINK)] {
        upright(
            it,
            at(x, 0.445, z),
            &[(0.0, 0.03), (0.13, 0.037), (0.13, 0.032), (0.11, 0.031)],
            10,
            PANE,
        );
        cans(it, tone, &[[x, 0.45, z, 0.03, 0.1]]);
        rods(it, 0.004, WHITE, &[[x, 0.47, z, x + 0.03, 0.65, z]]);
        orbs(it, YELLOW, &[[x - 0.035, 0.575, z, 0.05, 0.05, 0.01]]);
    }
    upright(
        it,
        at(0.05, 0.445, 0.1),
        &[
            (0.0, 0.15),
            (0.01, 0.15),
            (0.012, 0.08),
            (0.08, 0.07),
            (0.1, 0.04),
        ],
        16,
        SAND,
    );
}
