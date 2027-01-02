//! What stands on the tops of hills.

use super::bits::{
    BLUE, BRASS, CONCRETE, DARK, GREEN, PANE, RED, YELLOW, cut_at_ground, each, settle, stone,
    turned, turns, two_sided, upright,
};
use super::fits::{boxes, cans, labels, orbs, rings, rods};
use super::parts::{PANEL_BLUE, WARNING, strewn};
use super::{IRON, RUBBER, STEEL, WHITE, at};
use crate::glow::SIGNAL_RED;
use crate::solid::{Color, Solid, shade};
use ow_math::Vec3;
use std::f32::consts::TAU;

/// A tall mast with aerials and a red lamp.
pub(crate) fn radio_mast(it: &mut Solid, color: Color) {
    cans(it, CONCRETE, &[[0.0, 0.0, 0.0, 0.8, 0.2]]);
    for level in 0..9_u8 {
        let y = f32::from(level) * 1.1 + 0.2;
        let (a, b) = (
            0.45 - f32::from(level) * 0.03,
            0.42 - f32::from(level) * 0.03,
        );
        for number in 0..3_u8 {
            let ((s, k), (t, l)) = (
                (f32::from(number) * TAU / 3.0).sin_cos(),
                (f32::from(number + 1) * TAU / 3.0).sin_cos(),
            );
            rods(
                it,
                0.035,
                if level % 2 == 0 { color } else { WHITE },
                &[[s * a, y, k * a, s * b, y + 1.1, k * b]],
            );
            rods(
                it,
                0.016,
                if level % 2 == 0 { color } else { WHITE },
                &[
                    [s * a, y, k * a, t * b, y + 1.1, l * b],
                    [s * b, y + 1.1, k * b, t * b, y + 1.1, l * b],
                ],
            );
        }
    }
    for (sin, cos, _) in turns(3) {
        boxes(it, WHITE, &[[sin * 0.4, 7.6, cos * 0.4, 0.16, 1.3, 0.16]]);
    }
    it.turned(
        (at(0.35, 5.6, -0.1), at(0.5, 0.0, -1.0)),
        &[(0.0, 0.1), (0.05, 0.34), (0.25, 0.4)],
        16,
        WHITE,
    );
    it.turned(
        (at(-0.35, 4.2, -0.1), at(-0.6, 0.0, -1.0)),
        &[(0.0, 0.1), (0.05, 0.28), (0.2, 0.32)],
        16,
        WHITE,
    );
    rods(it, 0.02, WHITE, &[[0.0, 10.1, 0.0, 0.0, 11.6, 0.0]]);
    cans(it, SIGNAL_RED, &[[0.0, 10.1, 0.0, 0.1, 0.22]]);
    settle(it);
}

/// A small hut with dishes and a fence.
pub(crate) fn hut_for_a_mast(it: &mut Solid, color: Color) {
    boxes(it, CONCRETE, &[[0.0, 0.0, 0.0, 3.2, 0.12, 2.6]]);
    boxes(it, color, &[[0.0, 0.12, 0.2, 2.2, 2.1, 1.7]]);
    boxes(it, shade(color, 0.7), &[[0.0, 2.22, 0.2, 2.4, 0.12, 1.9]]);
    boxes(
        it,
        shade(GREEN, 0.6),
        &[[-0.4, 0.12, -0.66, 0.8, 1.8, 0.04]],
    );
    boxes(it, STEEL, &[[0.7, 1.2, -0.7, 0.6, 0.6, 0.2]]);
    labels(it, WARNING, &[[-0.4, 1.5, -0.69, 0.28, 0.2]]);
    for (x, r) in [(-0.6_f32, 0.42_f32), (0.55, 0.55)] {
        rods(it, 0.04, STEEL, &[[x, 2.3, 0.2, x, 3.0, 0.2]]);
        it.turned(
            (at(x, 3.0, 0.1), at(0.2, 0.25, -1.0)),
            &[(0.0, 0.08), (0.04, r * 0.75), (0.16, r)],
            18,
            WHITE,
        );
        rods(it, 0.012, STEEL, &[[x, 3.0, 0.1, x + 0.08, 3.15, -0.35]]);
    }
    cans(
        it,
        STEEL,
        &[
            [1.55, 0.1, 1.25, 0.03, 1.7],
            [-1.55, 0.1, 1.25, 0.03, 1.7],
            [1.55, 0.1, -1.25, 0.03, 1.7],
            [-1.55, 0.1, -1.25, 0.03, 1.7],
        ],
    );
    for level in 0..5_u8 {
        rods(
            it,
            0.007,
            STEEL,
            &[
                [
                    1.55,
                    0.3 + f32::from(level) * 0.35,
                    -1.25,
                    1.55,
                    0.3 + f32::from(level) * 0.35,
                    1.25,
                ],
                [
                    -1.55,
                    0.3 + f32::from(level) * 0.35,
                    -1.25,
                    -1.55,
                    0.3 + f32::from(level) * 0.35,
                    1.25,
                ],
            ],
        );
        rods(
            it,
            0.007,
            STEEL,
            &[[
                -1.55,
                0.3 + f32::from(level) * 0.35,
                1.25,
                1.55,
                0.3 + f32::from(level) * 0.35,
                1.25,
            ]],
        );
    }
}

/// Instruments that measure the weather.
pub(crate) fn weather_station(it: &mut Solid, color: Color) {
    for (sin, cos, _) in turns(3) {
        rods(
            it,
            0.025,
            STEEL,
            &[[0.0, 1.2, 0.0, sin * 0.7, 0.0, cos * 0.7]],
        );
    }
    cans(it, STEEL, &[[0.0, 0.9, 0.0, 0.03, 2.0]]);
    rods(it, 0.018, STEEL, &[[-0.5, 2.7, 0.0, 0.5, 2.7, 0.0]]);
    for (sin, cos, _) in turns(3) {
        orbs(
            it,
            IRON,
            &[[-0.5 + sin * 0.13, 2.95, cos * 0.13, 0.09, 0.07, 0.09]],
        );
        rods(
            it,
            0.008,
            IRON,
            &[[-0.5, 2.95, 0.0, -0.5 + sin * 0.13, 2.95, cos * 0.13]],
        );
    }
    cans(
        it,
        IRON,
        &[[-0.5, 2.7, 0.0, 0.02, 0.25], [0.5, 2.7, 0.0, 0.02, 0.22]],
    );
    rods(it, 0.01, IRON, &[[0.5, 2.94, -0.22, 0.5, 2.94, 0.25]]);
    two_sided(
        it,
        &[at(0.5, 2.84, 0.25), at(0.5, 2.94, 0.1), at(0.5, 3.04, 0.25)],
        IRON,
    );
    for plate in 0..6_u8 {
        upright(
            it,
            at(0.28, 1.6 + f32::from(plate) * 0.06, 0.0),
            &[(0.0, 0.13), (0.03, 0.1)],
            14,
            color,
        );
    }
    rods(it, 0.02, STEEL, &[[0.0, 1.75, 0.0, 0.28, 1.75, 0.0]]);
    turned(it, at(0.0, 1.4, -0.12), (Vec3::X, -0.8), |it| {
        boxes(it, PANEL_BLUE, &[[0.0, 0.0, 0.0, 0.5, 0.03, 0.35]]);
    });
    boxes(it, color, &[[0.0, 1.05, 0.12, 0.3, 0.4, 0.16]]);
    cans(it, color, &[[-0.6, 0.0, 0.5, 0.12, 0.5]]);
    cans(it, DARK, &[[-0.6, 0.5, 0.5, 0.09, 0.01]]);
    settle(it);
}

/// A nodding pump over an oil well.
pub(crate) fn oil_pump(it: &mut Solid, color: Color) {
    boxes(it, CONCRETE, &[[0.0, 0.0, 0.6, 1.6, 0.2, 5.2]]);
    boxes(
        it,
        shade(color, 0.8),
        &[
            [0.35, 0.2, 0.6, 0.16, 0.2, 5.0],
            [-0.35, 0.2, 0.6, 0.16, 0.2, 5.0],
        ],
    );
    rods(
        it,
        0.07,
        color,
        &[
            [0.55, 0.4, 0.3, 0.12, 3.3, 0.0],
            [-0.55, 0.4, 0.3, -0.12, 3.3, 0.0],
            [0.55, 0.4, -0.5, 0.12, 3.3, 0.0],
            [-0.55, 0.4, -0.5, -0.12, 3.3, 0.0],
        ],
    );
    turned(it, at(0.0, 3.4, 0.0), (Vec3::X, 0.14), |it| {
        boxes(it, color, &[[0.0, -0.1, 0.2, 0.24, 0.36, 4.6]]);
        boxes(it, shade(color, 1.2), &[[0.0, -0.14, 2.3, 0.4, 0.2, 0.2]]);
    });
    turned(it, at(0.0, 3.05, -2.1), (Vec3::X, 0.14), |it| {
        for piece in 0..7_u8 {
            let a = f32::from(piece) * 0.2 - 0.6;
            it.block(
                at(0.0, a.sin() * 1.1 + 0.15, 0.25 - a.cos() * 0.45),
                at(0.3, 0.26, 0.42),
                YELLOW,
            );
        }
    });
    rods(
        it,
        0.018,
        STEEL,
        &[
            [-0.08, 3.3, -2.35, -0.08, 1.5, -2.35],
            [0.08, 3.3, -2.35, 0.08, 1.5, -2.35],
        ],
    );
    cans(
        it,
        STEEL,
        &[[0.0, 0.2, -2.35, 0.16, 0.8], [0.0, 1.0, -2.35, 0.07, 0.5]],
    );
    it.pipe(
        &[at(0.0, 0.6, -2.35), at(0.9, 0.6, -2.35), at(1.0, 0.1, -2.2)],
        0.06,
        6,
        shade(color, 0.7),
    );
    rods(
        it,
        0.06,
        shade(color, 1.2),
        &[
            [0.42, 1.2, 2.0, 0.42, 3.05, 2.25],
            [-0.42, 1.2, 2.0, -0.42, 3.05, 2.25],
        ],
    );
    boxes(
        it,
        color,
        &[
            [0.5, 0.75, 1.75, 0.1, 1.3, 0.5],
            [-0.5, 0.75, 1.75, 0.1, 1.3, 0.5],
            [0.5, 0.55, 1.45, 0.16, 0.8, 0.9],
            [-0.5, 0.55, 1.45, 0.16, 0.8, 0.9],
        ],
    );
    boxes(it, shade(color, 1.1), &[[0.0, 0.6, 2.0, 0.6, 1.0, 0.8]]);
    boxes(it, IRON, &[[0.0, 0.5, 2.95, 0.7, 0.7, 0.6]]);
    rings(it, Vec3::X, (0.3, 0.03), RUBBER, &[[0.4, 1.0, 2.8]]);
    rods(
        it,
        0.02,
        WARNING,
        &[
            [-0.9, 1.1, 2.9, 0.9, 1.1, 2.9],
            [-0.9, 1.1, -2.9, 0.9, 1.1, -2.9],
        ],
    );
    cans(
        it,
        WARNING,
        &[
            [0.9, 0.0, 2.9, 0.025, 1.1],
            [-0.9, 0.0, 2.9, 0.025, 1.1],
            [0.9, 0.0, -2.9, 0.025, 1.1],
            [-0.9, 0.0, -2.9, 0.025, 1.1],
        ],
    );
    rods(
        it,
        0.02,
        WARNING,
        &[
            [0.9, 1.1, -2.9, 0.9, 1.1, 2.9],
            [-0.9, 1.1, -2.9, -0.9, 1.1, 2.9],
            [0.9, 0.6, -2.9, 0.9, 0.6, 2.9],
            [-0.9, 0.6, -2.9, -0.9, 0.6, 2.9],
        ],
    );
    settle(it);
}

/// Valves on top of an oil well.
pub(crate) fn well_head(it: &mut Solid, color: Color) {
    boxes(it, CONCRETE, &[[0.0, 0.0, 0.0, 1.3, 0.12, 1.3]]);
    cans(
        it,
        color,
        &[[0.0, 0.12, 0.0, 0.2, 0.3], [0.0, 0.42, 0.0, 0.13, 1.2]],
    );
    for level in 0..4_u8 {
        cans(
            it,
            shade(color, 0.8),
            &[[0.0, 0.4 + f32::from(level) * 0.36, 0.0, 0.22, 0.06]],
        );
    }
    for (y, side) in [(0.75_f32, 1.0_f32), (1.15, -1.0)] {
        rods(it, 0.08, color, &[[0.0, y, 0.0, side * 0.55, y, 0.0]]);
        rings(it, Vec3::X, (0.16, 0.018), STEEL, &[[side * 0.72, y, 0.0]]);
        rods(
            it,
            0.02,
            STEEL,
            &[[side * 0.5, y, 0.0, side * 0.72, y, 0.0]],
        );
        rods(
            it,
            0.012,
            STEEL,
            &[[side * 0.72, y - 0.16, 0.0, side * 0.72, y + 0.16, 0.0]],
        );
    }
    rings(it, Vec3::Z, (0.2, 0.02), STEEL, &[[0.0, 0.95, -0.3]]);
    rods(it, 0.02, STEEL, &[[0.0, 0.95, -0.1, 0.0, 0.95, -0.3]]);
    rods(
        it,
        0.012,
        STEEL,
        &[
            [-0.2, 0.95, -0.3, 0.2, 0.95, -0.3],
            [0.0, 0.75, -0.3, 0.0, 1.15, -0.3],
        ],
    );
    cans(it, WHITE, &[[0.0, 1.62, 0.0, 0.05, 0.15]]);
    it.turned(
        (at(0.0, 1.85, 0.05), -Vec3::Z),
        &[(0.0, 0.11), (0.05, 0.11)],
        14,
        WHITE,
    );
    settle(it);
}

/// A large solar panel that turns to the sun.
pub(crate) fn sun_following_panels(it: &mut Solid, color: Color) {
    cans(it, CONCRETE, &[[0.0, 0.0, 0.0, 0.5, 0.2]]);
    cans(it, STEEL, &[[0.0, 0.2, 0.0, 0.13, 2.3]]);
    turned(it, at(0.0, 2.6, 0.0), (Vec3::X, -0.7), |it| {
        boxes(
            it,
            STEEL,
            &[
                [0.0, -0.1, 0.0, 3.9, 0.08, 0.12],
                [-1.2, -0.06, 0.0, 0.08, 0.06, 2.5],
                [1.2, -0.06, 0.0, 0.08, 0.06, 2.5],
            ],
        );
        for (x, z, _) in each(4, 3) {
            boxes(it, WHITE, &[[x, 0.0, z * 0.86, 0.96, 0.03, 0.82]]);
            boxes(it, color, &[[x, 0.03, z * 0.86, 0.9, 0.01, 0.76]]);
            rods(
                it,
                0.004,
                STEEL,
                &[
                    [x, 0.045, z * 0.86 - 0.38, x, 0.045, z * 0.86 + 0.38],
                    [x - 0.45, 0.045, z * 0.86, x + 0.45, 0.045, z * 0.86],
                ],
            );
        }
    });
    boxes(it, IRON, &[[0.0, 0.9, -0.18, 0.3, 0.5, 0.14]]);
    settle(it);
}

/// A wind turbine for one house.
pub(crate) fn small_wind_turbine(it: &mut Solid, color: Color) {
    cans(it, CONCRETE, &[[0.0, 0.0, 0.0, 0.4, 0.15]]);
    upright(
        it,
        at(0.0, 0.15, 0.0),
        &[(0.0, 0.12), (6.2, 0.07)],
        12,
        color,
    );
    it.turned(
        (at(0.0, 6.5, -0.45), Vec3::Z),
        &[(0.0, 0.02), (0.1, 0.14), (0.6, 0.15), (0.9, 0.06)],
        12,
        color,
    );
    for (sin, cos, _) in turns(3) {
        two_sided(
            it,
            &[
                at(sin * 0.1 - cos * 0.05, 6.5 + cos * 0.1 + sin * 0.05, -0.36),
                at(sin * 0.5 - cos * 0.13, 6.5 + cos * 0.5 + sin * 0.13, -0.4),
                at(sin * 1.5 - cos * 0.03, 6.5 + cos * 1.5 + sin * 0.03, -0.37),
                at(sin * 1.5 + cos * 0.03, 6.5 + cos * 1.5 - sin * 0.03, -0.36),
                at(sin * 0.1 + cos * 0.06, 6.5 + cos * 0.1 - sin * 0.06, -0.33),
            ],
            color,
        );
    }
    rods(it, 0.03, color, &[[0.0, 6.5, 0.4, 0.0, 6.5, 1.3]]);
    two_sided(
        it,
        &[
            at(0.0, 6.3, 1.1),
            at(0.0, 6.5, 1.0),
            at(0.0, 6.9, 1.35),
            at(0.0, 6.85, 1.6),
            at(0.0, 6.2, 1.55),
        ],
        RED,
    );
    settle(it);
}

/// A heap of stones with a mark of the height.
pub(crate) fn stone_of_the_summit(it: &mut Solid, color: Color) {
    for number in 0..26_u8 {
        let (a, b) = strewn(number);
        let level = f32::from(number) / 26.0;
        let (sin, cos) = (a * TAU).sin_cos();
        let far = (1.0 - level) * 0.72;
        stone(
            it,
            at(sin * far, 0.12 + level * 0.8, cos * far),
            at(0.42, 0.3, 0.4),
            number,
            shade(CONCRETE, 0.7 + b * 0.5),
        );
    }
    cans(it, color, &[[0.0, 0.8, 0.0, 0.16, 0.75]]);
    cans(it, BRASS, &[[0.0, 1.55, 0.0, 0.1, 0.02]]);
    labels(it, BRASS, &[[0.0, 1.3, -0.165, 0.2, 0.13]]);
    cut_at_ground(it);
    settle(it);
}

/// A small round house to watch the stars from.
pub(crate) fn dome_for_stars(it: &mut Solid, color: Color) {
    upright(
        it,
        at(0.0, 0.0, 0.0),
        &[(0.0, 1.9), (2.0, 1.9), (2.1, 2.0), (2.2, 2.0)],
        24,
        shade(color, 0.9),
    );
    upright(
        it,
        at(0.0, 2.2, 0.0),
        &[
            (0.0, 1.95),
            (0.5, 1.88),
            (1.0, 1.64),
            (1.4, 1.28),
            (1.75, 0.76),
            (1.95, 0.05),
        ],
        24,
        color,
    );
    for piece in 0..7_u8 {
        let (a, b) = (
            f32::from(piece) * 0.2 + 0.12,
            f32::from(piece + 1) * 0.2 + 0.12,
        );
        two_sided(
            it,
            &[
                at(-0.38, 2.2 + a.sin() * 2.0, -a.cos() * 2.0),
                at(0.38, 2.2 + a.sin() * 2.0, -a.cos() * 2.0),
                at(0.38, 2.2 + b.sin() * 2.0, -b.cos() * 2.0),
                at(-0.38, 2.2 + b.sin() * 2.0, -b.cos() * 2.0),
            ],
            DARK,
        );
    }
    it.turned(
        (at(0.0, 3.2, -1.1), at(0.0, 0.6, -0.8)),
        &[(0.0, 0.2), (1.1, 0.24)],
        14,
        WHITE,
    );
    it.turned(
        (at(0.0, 3.87, -1.99), at(0.0, 0.6, -0.8)),
        &[(0.0, 0.21), (0.01, 0.21)],
        14,
        PANE,
    );
    boxes(it, shade(BLUE, 0.6), &[[1.1, 0.0, -1.52, 0.8, 1.8, 0.1]]);
    boxes(it, CONCRETE, &[[1.3, 0.0, -1.9, 1.0, 0.15, 0.6]]);
    settle(it);
}
