//! What hangs on the walls of a garage.

use super::bits::{
    BLUE, BRASS, CREAM, DARK, GREEN, RED, YELLOW, board_outline, each, fan, gay, settle, turned,
    two_sided,
};
use super::fits::{boxes, cans, orbs, pegs, plain, rings, rods};
use super::parts::words;
use super::{IRON, STEEL, WHITE, WOOD, at};
use crate::solid::{Color, Solid, shade};
use ow_math::Vec3;
use std::f32::consts::{FRAC_PI_2, TAU};

/// Two surfboards on a wall.
pub(crate) fn surfboards_on_a_wall(it: &mut Solid, color: Color) {
    for (y, tone) in [(0.24_f32, color), (0.72, CREAM)] {
        turned(
            it,
            at(0.0, y, -0.03),
            (at(1.0, 1.0, 1.0), TAU / 3.0),
            |it| {
                fan(it, Vec3::ZERO, &board_outline(1.85, 0.46), 0.045, tone);
                plain(it, RED, &[[0.0, -0.028, 0.0, 0.04, 0.006, 1.5]]);
            },
        );
        boxes(
            it,
            WOOD,
            &[
                [0.45, y - 0.26, 0.02, 0.06, 0.5, 0.06],
                [-0.45, y - 0.26, 0.02, 0.06, 0.5, 0.06],
                [0.45, y - 0.27, -0.05, 0.06, 0.05, 0.14],
                [-0.45, y - 0.27, -0.05, 0.06, 0.05, 0.14],
            ],
        );
    }
    settle(it);
}

/// Rakes and spades on hooks.
pub(crate) fn tools_for_the_yard_on_hooks(it: &mut Solid, color: Color) {
    boxes(it, color, &[[0.0, 1.35, 0.03, 1.4, 0.1, 0.03]]);
    for (x, _, number) in each(5, 1) {
        let x = x * 0.27;
        rods(
            it,
            0.013,
            shade(WOOD, 1.6),
            &[[x, 0.28, -0.03, x, 1.45, -0.03]],
        );
        boxes(it, IRON, &[[x, 1.37, -0.02, 0.03, 0.03, 0.1]]);
        if number % 3 == 0 {
            boxes(it, STEEL, &[[x, 0.0, -0.03, 0.2, 0.3, 0.015]]);
        } else if number % 3 == 1 {
            boxes(it, RED, &[[x, 0.2, -0.03, 0.3, 0.03, 0.03]]);
            for (a, _, _) in each(7, 1) {
                plain(it, RED, &[[x + a * 0.045, 0.1, -0.03, 0.012, 0.1, 0.012]]);
            }
        } else {
            two_sided(
                it,
                &[
                    at(x - 0.15, 0.05, -0.04),
                    at(x + 0.15, 0.05, -0.04),
                    at(x + 0.03, 0.36, -0.04),
                    at(x - 0.03, 0.36, -0.04),
                ],
                GREEN,
            );
        }
    }
    settle(it);
}

/// A ladder hung along a wall.
pub(crate) fn ladder_on_hooks(it: &mut Solid, color: Color) {
    boxes(
        it,
        color,
        &[
            [0.0, 0.05, -0.05, 2.0, 0.07, 0.03],
            [0.0, 0.37, -0.05, 2.0, 0.07, 0.03],
        ],
    );
    for (x, _, _) in each(7, 1) {
        rods(
            it,
            0.014,
            color,
            &[[x * 0.28, 0.1, -0.05, x * 0.28, 0.39, -0.05]],
        );
    }
    boxes(
        it,
        RED,
        &[
            [0.6, 0.0, 0.0, 0.04, 0.05, 0.12],
            [-0.6, 0.0, 0.0, 0.04, 0.05, 0.12],
            [0.6, 0.32, 0.0, 0.04, 0.05, 0.12],
            [-0.6, 0.32, 0.0, 0.04, 0.05, 0.12],
            [0.6, 0.0, 0.05, 0.05, 0.45, 0.02],
            [-0.6, 0.0, 0.05, 0.05, 0.45, 0.02],
        ],
    );
}

/// A garden hose on a wheel.
pub(crate) fn hose_on_a_wheel(it: &mut Solid, color: Color) {
    boxes(it, shade(DARK, 3.0), &[[0.0, 0.1, 0.08, 0.3, 0.36, 0.04]]);
    it.turned(
        (at(0.0, 0.3, 0.06), -Vec3::Z),
        &[(0.0, 0.26), (0.02, 0.26)],
        16,
        shade(DARK, 2.5),
    );
    for level in 0..3_u8 {
        rings(
            it,
            Vec3::Z,
            (0.17, 0.025),
            color,
            &[[0.0, 0.3, 0.02 - f32::from(level) * 0.045]],
        );
    }
    rings(
        it,
        Vec3::Z,
        (0.22, 0.024),
        color,
        &[[0.0, 0.3, -0.01], [0.0, 0.3, -0.06]],
    );
    it.turned(
        (at(0.0, 0.3, -0.1), -Vec3::Z),
        &[(0.0, 0.24), (0.015, 0.24)],
        16,
        shade(DARK, 2.5),
    );
    it.pipe(
        &[
            at(0.2, 0.2, -0.06),
            at(0.28, 0.05, -0.06),
            at(0.27, 0.0, -0.06),
        ],
        0.018,
        6,
        color,
    );
    cans(it, BRASS, &[[0.27, 0.0, -0.06, 0.02, 0.05]]);
    settle(it);
}

/// Helmets and pads on a board.
pub(crate) fn helmets_and_pads_on_hooks(it: &mut Solid, color: Color) {
    boxes(it, shade(WOOD, 1.4), &[[0.0, 0.36, 0.08, 1.2, 0.14, 0.03]]);
    for (x, _, number) in each(4, 1) {
        let x = x * 0.3;
        boxes(it, BRASS, &[[x, 0.4, 0.03, 0.02, 0.02, 0.1]]);
        if number % 2 == 0 {
            orbs(
                it,
                if number == 0 { color } else { BLUE },
                &[[x, 0.33, -0.03, 0.22, 0.18, 0.26]],
            );
            boxes(it, DARK, &[[x, 0.26, -0.03, 0.2, 0.02, 0.24]]);
        } else {
            rods(it, 0.006, DARK, &[[x, 0.41, 0.0, x, 0.25, 0.0]]);
            it.bevelled(
                at(x, 0.18, 0.0),
                at(0.14, 0.2, 0.08),
                0.03,
                if number == 1 { color } else { DARK },
            );
            boxes(it, shade(DARK, 3.0), &[[x, 0.12, -0.045, 0.09, 0.1, 0.01]]);
        }
    }
    settle(it);
}

/// A wall shelf of paint and oil.
pub(crate) fn shelf_of_paint_and_oil(it: &mut Solid, color: Color) {
    boxes(it, color, &[[0.0, 0.1, 0.0, 1.3, 0.03, 0.24]]);
    boxes(
        it,
        shade(color, 0.8),
        &[
            [0.5, 0.0, 0.08, 0.03, 0.12, 0.06],
            [-0.5, 0.0, 0.08, 0.03, 0.12, 0.06],
        ],
    );
    boxes(it, shade(color, 0.8), &[[0.0, 0.0, 0.11, 1.2, 0.1, 0.02]]);
    for (x, _, number) in each(6, 1) {
        let x = x * 0.2;
        if number % 3 == 2 {
            boxes(it, gay(number), &[[x, 0.13, 0.0, 0.11, 0.2, 0.07]]);
            pegs(it, DARK, &[[x + 0.03, 0.33, 0.0, 0.018, 0.03]]);
        } else {
            pegs(it, STEEL, &[[x, 0.13, 0.0, 0.08, 0.17]]);
            pegs(it, gay(number), &[[x, 0.16, 0.0, 0.082, 0.1]]);
            plain(it, gay(number), &[[x, 0.3, 0.0, 0.1, 0.006, 0.1]]);
        }
    }
}

/// Old number plates on a wall.
pub(crate) fn number_plates_on_a_wall(it: &mut Solid, color: Color) {
    for (x, y, number) in each(3, 3) {
        let (x, y) = (x * 0.36, 0.3 + y * 0.2);
        let tone = [color, CREAM, YELLOW, GREEN][usize::from(number * 3 % 4)];
        let ink = if number * 3 % 4 == 1 { RED } else { WHITE };
        it.block(at(x, y, 0.0), at(0.31, 0.155, 0.006), tone);
        words(
            it,
            at(x, y, -0.004),
            0.06,
            [
                "SEA 41", "BX 702", "OLD 1", "AB 365", "7 KITE", "GO 88", "HAM 5", "T 1968",
                "ZIG 20",
            ][usize::from(number)],
            if tone == YELLOW { DARK } else { ink },
        );
    }
    settle(it);
}

/// A kayak on two arms.
pub(crate) fn kayak_on_a_wall(it: &mut Solid, color: Color) {
    it.placed(
        at(0.0, 0.24, -0.02),
        ow_math::Quat::from_axis_angle(Vec3::Y, FRAC_PI_2),
        |it| {
            it.turned(
                (at(0.0, 0.0, -1.15), Vec3::Z),
                &[
                    (0.0, 0.01),
                    (0.3, 0.11),
                    (0.75, 0.155),
                    (1.55, 0.155),
                    (2.0, 0.11),
                    (2.3, 0.01),
                ],
                10,
                color,
            );
        },
    );
    orbs(it, DARK, &[[0.0, 0.38, -0.03, 0.6, 0.06, 0.2]]);
    boxes(
        it,
        IRON,
        &[
            [0.5, 0.05, 0.12, 0.05, 0.4, 0.03],
            [-0.5, 0.05, 0.12, 0.05, 0.4, 0.03],
            [0.5, 0.05, -0.03, 0.05, 0.03, 0.32],
            [-0.5, 0.05, -0.03, 0.05, 0.03, 0.32],
        ],
    );
    rods(it, 0.013, STEEL, &[[-0.9, 0.52, 0.08, 0.9, 0.52, 0.08]]);
    orbs(
        it,
        BLUE,
        &[
            [0.9, 0.52, 0.08, 0.36, 0.14, 0.04],
            [-0.9, 0.52, 0.08, 0.36, 0.14, 0.04],
        ],
    );
    settle(it);
}
