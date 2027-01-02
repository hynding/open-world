//! What there is on walks in the hills.

use super::bits::{
    BLUE, CONCRETE, CREAM, DARK, EARTH, PANE, RED, YELLOW, blades, cut_at_ground, settle, stone,
    stone_as, turned, turns, upright,
};
use super::fits::{boxes, cans, labels, orbs, rods};
use super::parts::{SAGE, strewn, words};
use super::{RUBBER, STEEL, WHITE, at};
use crate::solid::{Color, Solid, shade};
use ow_math::Vec3;

/// A narrow bridge of logs with a rail.
pub(crate) fn bridge_of_logs(it: &mut Solid, color: Color) {
    for x in [-0.4_f32, 0.0, 0.4] {
        rods(it, 0.16, shade(color, 0.9), &[[x, 0.3, -2.0, x, 0.3, 2.0]]);
    }
    for number in 0..16_u8 {
        boxes(
            it,
            shade(color, 0.9 + f32::from(number * 5 % 4) * 0.1),
            &[[0.0, 0.44, f32::from(number) * 0.25 - 1.87, 1.15, 0.05, 0.22]],
        );
    }
    cans(
        it,
        color,
        &[
            [0.58, 0.2, 1.8, 0.05, 1.3],
            [-0.58, 0.2, 1.8, 0.05, 1.3],
            [0.58, 0.2, -1.8, 0.05, 1.3],
            [-0.58, 0.2, -1.8, 0.05, 1.3],
        ],
    );
    cans(
        it,
        color,
        &[[0.58, 0.2, 0.0, 0.05, 1.3], [-0.58, 0.2, 0.0, 0.05, 1.3]],
    );
    rods(
        it,
        0.04,
        color,
        &[
            [0.58, 1.46, -1.9, 0.58, 1.46, 1.9],
            [-0.58, 1.46, -1.9, -0.58, 1.46, 1.9],
            [0.58, 0.95, -1.9, 0.58, 0.95, 1.9],
            [-0.58, 0.95, -1.9, -0.58, 0.95, 1.9],
        ],
    );
    boxes(
        it,
        shade(CONCRETE, 0.7),
        &[
            [0.0, 0.0, 1.9, 1.4, 0.2, 0.4],
            [0.0, 0.0, -1.9, 1.4, 0.2, 0.4],
        ],
    );
}

/// A box on a post with a book to sign.
pub(crate) fn box_with_a_visitors_book(it: &mut Solid, color: Color) {
    boxes(it, shade(color, 0.8), &[[0.0, 0.0, 0.0, 0.12, 1.0, 0.12]]);
    boxes(it, color, &[[0.0, 1.0, 0.0, 0.5, 0.28, 0.36]]);
    turned(it, at(0.0, 1.28, 0.18), (Vec3::X, 0.9), |it| {
        boxes(it, shade(color, 1.2), &[[0.0, 0.0, -0.2, 0.56, 0.03, 0.44]]);
    });
    boxes(it, WHITE, &[[0.0, 1.27, -0.02, 0.34, 0.03, 0.24]]);
    rods(it, 0.006, BLUE, &[[0.08, 1.31, -0.05, 0.16, 1.32, 0.04]]);
    labels(it, CREAM, &[[0.0, 1.13, -0.182, 0.36, 0.12]]);
    labels(it, DARK, &[[0.0, 1.13, -0.185, 0.26, 0.02]]);
}

/// A large pair of glasses to look at the view with.
pub(crate) fn looker_for_a_coin(it: &mut Solid, color: Color) {
    cans(it, CONCRETE, &[[0.0, 0.0, 0.0, 0.3, 0.08]]);
    upright(
        it,
        at(0.0, 0.08, 0.0),
        &[
            (0.0, 0.2),
            (0.1, 0.1),
            (0.9, 0.08),
            (1.0, 0.14),
            (1.05, 0.14),
        ],
        16,
        color,
    );
    boxes(it, color, &[[0.0, 1.13, 0.0, 0.1, 0.12, 0.1]]);
    it.bevelled(at(0.0, 1.42, 0.0), at(0.34, 0.38, 0.4), 0.08, color);
    for x in [-0.085_f32, 0.085] {
        it.turned(
            (at(x, 1.45, -0.18), -Vec3::Z),
            &[(0.0, 0.075), (0.16, 0.085), (0.165, 0.07)],
            14,
            STEEL,
        );
        it.turned(
            (at(x, 1.45, -0.34), -Vec3::Z),
            &[(0.0, 0.068), (0.008, 0.068)],
            14,
            PANE,
        );
        it.turned(
            (at(x, 1.45, 0.18), Vec3::Z),
            &[(0.0, 0.05), (0.09, 0.04)],
            10,
            RUBBER,
        );
    }
    boxes(it, STEEL, &[[0.19, 1.3, 0.0, 0.05, 0.16, 0.12]]);
    rods(
        it,
        0.015,
        STEEL,
        &[
            [0.17, 1.25, 0.12, 0.28, 1.2, 0.22],
            [-0.17, 1.25, 0.12, -0.28, 1.2, 0.22],
        ],
    );
    labels(it, CREAM, &[[0.0, 0.9, -0.1, 0.1, 0.12]]);
}

/// Steps of rough stone up a bank.
pub(crate) fn steps_of_rough_stone(it: &mut Solid, color: Color) {
    for step in 0..5_u8 {
        let (y, z) = (f32::from(step) * 0.2, f32::from(step) * 0.38 - 0.8);
        stone(
            it,
            at(-0.28, y + 0.08, z),
            at(0.8, 0.3, 0.6),
            step,
            shade(color, 0.9 + f32::from(step % 3) * 0.12),
        );
        stone(
            it,
            at(0.36, y + 0.07, z),
            at(0.75, 0.3, 0.56),
            step + 9,
            shade(color, 0.8 + f32::from(step % 2) * 0.2),
        );
        boxes(
            it,
            shade(color, 0.8),
            &[[0.0, 0.0, z + 0.1, 1.2, y + 0.14, 0.42]],
        );
    }
    for side in [-1.0_f32, 1.0] {
        for step in 0..4_u8 {
            stone(
                it,
                at(
                    side * 0.85,
                    f32::from(step) * 0.24 + 0.15,
                    f32::from(step) * 0.48 - 0.7,
                ),
                at(0.5, 0.5, 0.55),
                step + 20,
                shade(color, 0.7),
            );
            blades(
                it,
                at(
                    side * 0.95,
                    f32::from(step) * 0.24 + 0.2,
                    f32::from(step) * 0.48 - 0.5,
                ),
                7,
                (0.15, 0.35),
                0.03,
                SAGE,
            );
        }
    }
    cut_at_ground(it);
    settle(it);
}

/// A great boulder with chalk marks and a mat.
pub(crate) fn boulder_with_chalk_marks(it: &mut Solid, color: Color) {
    stone_as(
        it,
        at(0.0, 1.2, 0.3),
        at(3.0, 2.6, 2.2),
        (3, 11, 0.14),
        color,
    );
    stone_as(
        it,
        at(1.3, 0.4, -0.2),
        at(1.2, 0.9, 1.0),
        (7, 9, 0.16),
        shade(color, 0.85),
    );
    for (x, y) in [
        (-0.5_f32, 0.9_f32),
        (-0.15, 1.25),
        (0.25, 1.5),
        (-0.35, 1.7),
        (0.1, 2.0),
    ] {
        orbs(
            it,
            WHITE,
            &[[x, y, -0.84 + (y - 1.2) * (y - 1.2) * 0.55, 0.2, 0.1, 0.1]],
        );
    }
    it.bevelled(at(-0.4, 0.07, -1.5), at(1.5, 0.13, 1.05), 0.03, BLUE);
    boxes(it, RED, &[[-0.4, 0.135, -1.5, 0.2, 0.01, 1.05]]);
    cans(it, WHITE, &[[0.7, 0.0, -1.5, 0.08, 0.16]]);
    settle(it);
}

/// A ramp of boards for mountain bikes.
pub(crate) fn jump_for_mountain_bikes(it: &mut Solid, color: Color) {
    for number in 0..11_u8 {
        let t = f32::from(number) / 10.0;
        boxes(
            it,
            shade(color, 0.85 + f32::from(number * 3 % 4) * 0.1),
            &[[0.0, t * t * 0.85, t * 2.2 - 1.1, 1.2, 0.05, 0.2]],
        );
    }
    for (t, high) in [(0.5_f32, 0.2_f32), (0.75, 0.46), (0.98, 0.8)] {
        boxes(
            it,
            shade(color, 0.7),
            &[
                [0.5, 0.0, t * 2.2 - 1.1, 0.09, high, 0.09],
                [-0.5, 0.0, t * 2.2 - 1.1, 0.09, high, 0.09],
            ],
        );
        boxes(
            it,
            shade(color, 0.7),
            &[[0.0, high * 0.5, t * 2.2 - 1.1, 1.1, 0.07, 0.06]],
        );
    }
    rods(
        it,
        0.04,
        shade(color, 0.7),
        &[
            [0.5, 0.05, 0.1, 0.5, 0.8, 1.05],
            [-0.5, 0.05, 0.1, -0.5, 0.8, 1.05],
        ],
    );
    stone(
        it,
        at(0.0, 0.3, 2.6),
        at(1.9, 0.7, 1.5),
        3,
        shade(EARTH, 2.0),
    );
    settle(it);
}

/// A steel gate across a fire road.
pub(crate) fn canyon_gate(it: &mut Solid, color: Color) {
    boxes(
        it,
        YELLOW,
        &[
            [2.05, 0.0, 0.0, 0.18, 1.35, 0.18],
            [-2.05, 0.0, 0.0, 0.18, 1.35, 0.18],
        ],
    );
    rods(
        it,
        0.05,
        color,
        &[
            [-2.0, 1.05, 0.0, 2.0, 1.05, 0.0],
            [-2.0, 0.5, 0.0, 2.0, 0.5, 0.0],
        ],
    );
    rods(
        it,
        0.035,
        color,
        &[
            [1.95, 0.5, 0.0, 0.0, 1.05, 0.0],
            [-1.95, 0.5, 0.0, -0.0, 1.05, 0.0],
            [0.65, 0.5, 0.0, 0.65, 1.05, 0.0],
            [-0.65, 0.5, 0.0, -0.65, 1.05, 0.0],
        ],
    );
    boxes(it, color, &[[1.8, 0.7, -0.1, 0.3, 0.3, 0.16]]);
    boxes(it, WHITE, &[[-0.5, 0.6, -0.07, 0.6, 0.42, 0.02]]);
    words(it, at(-0.5, 0.86, -0.085), 0.1, "CLOSED", RED);
    words(it, at(-0.5, 0.72, -0.085), 0.07, "AT NIGHT", RED);
    labels(it, RED, &[[0.7, 1.05, -0.055, 0.5, 0.07]]);
}

/// Flat stones to rest on round a cold fire.
pub(crate) fn resting_stones(it: &mut Solid, color: Color) {
    for (sin, cos, number) in turns(4) {
        let (x, z) = (sin * 1.1, cos * 1.1);
        stone(it, at(x, 0.2, z), at(0.85, 0.44, 0.75), number, color);
        stone(
            it,
            at(x, 0.42, z),
            at(0.75, 0.12, 0.65),
            number + 5,
            shade(color, 1.2),
        );
    }
    for (sin, cos, number) in turns(9) {
        stone(
            it,
            at(sin * 0.42, 0.08, cos * 0.42),
            at(0.24, 0.2, 0.22),
            number,
            shade(CONCRETE, 0.5),
        );
    }
    cans(it, shade(DARK, 3.0), &[[0.0, 0.0, 0.0, 0.38, 0.05]]);
    for (sin, cos, _) in turns(3) {
        rods(
            it,
            0.035,
            [0.03, 0.025, 0.022, 1.0],
            &[[sin * 0.28, 0.06, cos * 0.28, -sin * 0.12, 0.13, -cos * 0.12]],
        );
    }
    settle(it);
}

/// A bronze model of the hills on a stone.
pub(crate) fn map_cast_in_bronze(it: &mut Solid, color: Color) {
    boxes(it, shade(CONCRETE, 0.8), &[[0.0, 0.0, 0.0, 0.9, 0.7, 0.7]]);
    turned(it, at(0.0, 0.72, 0.0), (Vec3::X, -0.25), |it| {
        boxes(it, shade(color, 0.8), &[[0.0, 0.0, 0.0, 1.2, 0.06, 0.9]]);
        for number in 0..14_u8 {
            let (a, b) = strewn(number);
            stone(
                it,
                at((a - 0.5) * 0.95, 0.07, b * 0.38),
                at(0.3, 0.1 + b * 0.16, 0.26),
                number,
                color,
            );
        }
        boxes(it, BLUE, &[[0.0, 0.055, -0.3, 1.1, 0.012, 0.22]]);
        labels(it, WHITE, &[[0.0, 0.03, -0.455, 0.5, 0.03]]);
    });
    settle(it);
}
