//! Lights and signs of an airfield.

use super::bits::{CONCRETE, DARK, RED, YELLOW, each, settle, stone, turns};
use super::fits::{boxes, cans, labels, orbs, rings, rods, wheels};
use super::parts::{WARNING, words};
use super::{IRON, STEEL, WHITE, at};
use crate::glow::{GLOW, SIGNAL_RED};
use crate::solid::{Color, Solid, shade};
use ow_math::Vec3;

/// A cloth tube that shows the wind.
pub(crate) fn airfield_windsock(it: &mut Solid, color: Color) {
    cans(it, CONCRETE, &[[0.0, 0.0, 0.0, 0.35, 0.12]]);
    cans(it, WHITE, &[[0.0, 0.12, 0.0, 0.05, 4.9]]);
    rings(it, Vec3::X, (0.3, 0.02), STEEL, &[[0.3, 4.9, 0.0]]);
    rods(
        it,
        0.015,
        STEEL,
        &[
            [0.0, 4.9, 0.0, 0.3, 5.2, 0.0],
            [0.0, 4.9, 0.0, 0.3, 4.6, 0.0],
        ],
    );
    for ring in 0..5_u8 {
        let (from, out) = (f32::from(ring) * 0.42, 0.3 - f32::from(ring) * 0.035);
        it.turned(
            (at(0.3 + from, 4.9 - from * 0.14, 0.0), at(1.0, -0.14, 0.0)),
            &[(0.0, out), (0.43, out - 0.035)],
            14,
            if ring % 2 == 0 { color } else { WHITE },
        );
    }
}

/// A white arrow that tells pilots the wind.
pub(crate) fn wind_tee_and_circle(it: &mut Solid, color: Color) {
    cans(it, color, &[[0.0, 0.0, 0.0, 0.2, 0.7]]);
    boxes(
        it,
        color,
        &[
            [0.0, 0.8, 0.2, 0.5, 0.16, 3.4],
            [0.0, 0.8, -1.5, 2.6, 0.16, 0.5],
        ],
    );
    boxes(
        it,
        RED,
        &[
            [1.1, 0.81, -1.5, 0.42, 0.16, 0.52],
            [-1.1, 0.81, -1.5, 0.42, 0.16, 0.52],
        ],
    );
    for (sin, cos, _) in turns(12) {
        stone(
            it,
            at(sin * 2.1, 0.06, cos * 2.1),
            at(0.5, 0.18, 0.3),
            3,
            WHITE,
        );
    }
    settle(it);
}

/// A lit sign for taxiways.
pub(crate) fn taxiway_sign(it: &mut Solid, color: Color) {
    boxes(it, CONCRETE, &[[0.0, 0.0, 0.0, 2.2, 0.06, 0.5]]);
    boxes(
        it,
        IRON,
        &[
            [0.8, 0.06, 0.0, 0.08, 0.2, 0.08],
            [-0.8, 0.06, 0.0, 0.08, 0.2, 0.08],
        ],
    );
    boxes(it, DARK, &[[0.0, 0.25, 0.0, 2.0, 0.62, 0.22]]);
    boxes(it, color, &[[0.3, 0.29, -0.01, 1.34, 0.54, 0.22]]);
    boxes(it, DARK, &[[-0.68, 0.29, -0.01, 0.6, 0.54, 0.22]]);
    labels(it, GLOW, &[[0.0, 0.88, -0.05, 1.9, 0.03]]);
    words(it, at(0.3, 0.56, -0.125), 0.34, "B 21", DARK);
    words(
        it,
        at(-0.68, 0.56, -0.125),
        0.34,
        "A",
        [0.95, 0.72, 0.03, 1.0],
    );
}

/// A row of small lights by a runway.
pub(crate) fn runway_edge_lights(it: &mut Solid, color: Color) {
    for (x, _, number) in each(4, 1) {
        let x = x * 1.3;
        cans(it, CONCRETE, &[[x, 0.0, 0.0, 0.2, 0.04]]);
        cans(it, WARNING, &[[x, 0.04, 0.0, 0.03, 0.2]]);
        cans(it, color, &[[x, 0.24, 0.0, 0.07, 0.08]]);
        orbs(
            it,
            if number == 1 { SIGNAL_RED } else { GLOW },
            &[[x, 0.36, 0.0, 0.13, 0.14, 0.13]],
        );
    }
}

/// Floodlights on a trailer for the apron.
pub(crate) fn apron_floodlights(it: &mut Solid, color: Color) {
    it.bevelled(at(0.0, 0.7, 0.0), at(1.1, 0.6, 1.6), 0.05, YELLOW);
    wheels(
        it,
        (0.26, 0.16),
        STEEL,
        &[[0.62, 0.26, 0.0], [-0.62, 0.26, 0.0]],
    );
    rods(it, 0.03, IRON, &[[0.0, 0.4, -0.8, 0.0, 0.35, -1.6]]);
    rods(
        it,
        0.03,
        IRON,
        &[
            [0.5, 0.4, 0.7, 1.0, 0.02, 1.1],
            [-0.5, 0.4, 0.7, -1.0, 0.02, 1.1],
        ],
    );
    cans(it, color, &[[0.0, 1.0, 0.4, 0.07, 3.2]]);
    boxes(it, color, &[[0.0, 4.2, 0.4, 1.5, 0.06, 0.06]]);
    for (x, y, _) in each(3, 2) {
        boxes(
            it,
            shade(color, 0.6),
            &[[x * 0.5, 4.35 + y * 0.34, 0.36, 0.42, 0.3, 0.14]],
        );
        labels(it, GLOW, &[[x * 0.5, 4.5 + y * 0.34, 0.285, 0.36, 0.24]]);
    }
    settle(it);
}

/// A turning radar on a tower.
pub(crate) fn airfield_radar(it: &mut Solid, color: Color) {
    rods(
        it,
        0.06,
        STEEL,
        &[
            [1.0, 0.0, 1.0, 0.7, 4.0, 0.7],
            [-1.0, 0.0, 1.0, -0.7, 4.0, 0.7],
            [1.0, 0.0, -1.0, 0.7, 4.0, -0.7],
            [-1.0, 0.0, -1.0, -0.7, 4.0, -0.7],
        ],
    );
    for level in 0..3_u8 {
        let (y, far) = (f32::from(level) * 1.3, 1.0 - f32::from(level) * 0.1);
        rods(
            it,
            0.03,
            STEEL,
            &[
                [-far, y, far, far - 0.1, y + 1.3, far - 0.1],
                [-far, y, -far, far - 0.1, y + 1.3, -(far - 0.1)],
            ],
        );
        rods(
            it,
            0.03,
            STEEL,
            &[
                [far, y, -far, far - 0.1, y + 1.3, far - 0.1],
                [-far, y, -far, -(far - 0.1), y + 1.3, far - 0.1],
            ],
        );
    }
    boxes(it, color, &[[0.0, 4.0, 0.0, 1.8, 0.12, 1.8]]);
    rods(
        it,
        0.02,
        WARNING,
        &[
            [0.88, 4.1, 0.88, 0.88, 4.9, 0.88],
            [-0.88, 4.1, 0.88, -0.88, 4.9, 0.88],
            [0.88, 4.1, -0.88, 0.88, 4.9, -0.88],
            [-0.88, 4.1, -0.88, -0.88, 4.9, -0.88],
        ],
    );
    rods(
        it,
        0.02,
        WARNING,
        &[
            [-0.88, 4.9, 0.88, 0.88, 4.9, 0.88],
            [-0.88, 4.9, -0.88, 0.88, 4.9, -0.88],
        ],
    );
    rods(
        it,
        0.02,
        WARNING,
        &[
            [0.88, 4.9, -0.88, 0.88, 4.9, 0.88],
            [-0.88, 4.9, -0.88, -0.88, 4.9, 0.88],
        ],
    );
    cans(it, WHITE, &[[0.0, 4.1, 0.0, 0.3, 0.7]]);
    for level in 0..7_u8 {
        let (v, half) = (
            f32::from(level) * 0.21 - 0.63,
            1.5 - (f32::from(level) - 3.0).abs() * 0.08,
        );
        for piece in 0..8_u8 {
            let (a, b) = (
                f32::from(piece) / 4.0 - 1.0,
                f32::from(piece + 1) / 4.0 - 1.0,
            );
            rods(
                it,
                0.02,
                color,
                &[[
                    a * half,
                    5.6 + v,
                    a * a * 0.35 + v * v * 0.3 - 0.2,
                    b * half,
                    5.6 + v,
                    b * b * 0.35 + v * v * 0.3 - 0.2,
                ]],
            );
        }
    }
    for (x, _, _) in each(5, 1) {
        let x = x * 0.66;
        rods(
            it,
            0.03,
            color,
            &[
                [x, 4.96, x * x * 0.155 - 0.08, x, 5.6, x * x * 0.155 - 0.2],
                [x, 5.6, x * x * 0.155 - 0.2, x, 6.24, x * x * 0.155 - 0.08],
            ],
        );
    }
    rods(
        it,
        0.04,
        IRON,
        &[
            [0.0, 4.8, 0.0, 0.0, 5.6, -0.15],
            [0.0, 4.9, 0.0, 0.0, 5.2, -1.1],
        ],
    );
    boxes(it, IRON, &[[0.0, 5.15, -1.15, 0.2, 0.2, 0.15]]);
    settle(it);
}
