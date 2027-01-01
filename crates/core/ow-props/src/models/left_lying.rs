//! What people have dropped in the street.

use super::bits::{CRUST, DARK, GREEN, ORANGE, PANE, RED, settle, turned, two_sided, upright};
use super::fits::{boxes, cans, orbs, rods};
use super::parts::strewn;
use super::{STEEL, WHITE, WOOD, at};
use crate::solid::{Color, Solid, shade};
use ow_math::Vec3;
use std::f32::consts::TAU;

/// A torn bag with its shopping on the ground.
pub(crate) fn spilled_groceries(it: &mut Solid, color: Color) {
    turned(it, at(0.0, 0.1, 0.1), (at(0.2, 1.0, 1.0), 1.3), |it| {
        boxes(it, color, &[[0.0, -0.1, 0.0, 0.2, 0.32, 0.16]]);
    });
    for number in 0..6_u8 {
        let (a, b) = strewn(number);
        orbs(
            it,
            [ORANGE, RED, ORANGE, GREEN][usize::from(number % 4)],
            &[[a * 0.9 - 0.3, 0.04, -0.15 - b * 0.5, 0.08, 0.08, 0.08]],
        );
    }
    it.turned(
        (at(0.25, 0.04, -0.1), at(0.6, 0.0, -0.4)),
        &[(0.0, 0.035), (0.1, 0.035)],
        10,
        STEEL,
    );
    it.turned(
        (at(-0.3, 0.035, -0.3), at(0.9, 0.0, 0.3)),
        &[(0.0, 0.01), (0.04, 0.03), (0.35, 0.03), (0.4, 0.01)],
        7,
        CRUST,
    );
    boxes(it, WHITE, &[[0.35, 0.0, 0.1, 0.08, 0.07, 0.18]]);
    cans(it, shade(PANE, 1.3), &[[0.35, 0.0, -0.1, 0.16, 0.004]]);
    settle(it);
}

/// Broken glass on the ground.
pub(crate) fn broken_glass(it: &mut Solid, color: Color) {
    for number in 0..22_u8 {
        let (a, b) = strewn(number);
        let (x, z, s) = (
            a * 0.9 - 0.45,
            b * 0.7 - 0.35,
            0.02 + f32::from(number % 4) * 0.016,
        );
        two_sided(
            it,
            &[
                at(x, 0.002, z),
                at(x + s, 0.004 + f32::from(number % 3) * 0.006, z + s * 0.4),
                at(x + s * 0.3, 0.003, z + s * 1.3),
            ],
            if number % 3 == 0 { GREEN } else { color },
        );
    }
    it.turned(
        (at(0.05, 0.035, 0.0), at(1.0, 0.0, 0.3)),
        &[(0.0, 0.035), (0.09, 0.035), (0.14, 0.012), (0.2, 0.012)],
        9,
        GREEN,
    );
    settle(it);
}

/// An ice cream that fell on the ground.
pub(crate) fn dropped_ice_cream(it: &mut Solid, color: Color) {
    it.turned(
        (Vec3::ZERO, Vec3::Y),
        &[(0.0, 0.1), (0.008, 0.08), (0.02, 0.05)],
        11,
        color,
    );
    orbs(it, color, &[[0.0, 0.035, 0.0, 0.1, 0.07, 0.1]]);
    orbs(it, color, &[[0.09, 0.004, 0.05, 0.09, 0.01, 0.07]]);
    it.turned(
        (at(0.01, 0.06, 0.0), at(0.5, 0.8, 0.1)),
        &[(0.0, 0.035), (0.004, 0.036), (0.13, 0.004)],
        9,
        CRUST,
    );
    settle(it);
}

/// One shoe that somebody lost.
pub(crate) fn lost_shoe(it: &mut Solid, color: Color) {
    boxes(it, WHITE, &[[0.0, 0.0, 0.0, 0.09, 0.025, 0.27]]);
    it.bevelled(at(0.0, 0.055, 0.055), at(0.085, 0.07, 0.14), 0.02, color);
    it.bevelled(at(0.0, 0.042, -0.07), at(0.085, 0.045, 0.12), 0.02, color);
    for a in 0..3_u8 {
        rods(
            it,
            0.003,
            WHITE,
            &[[
                -0.03,
                0.07,
                -0.01 - f32::from(a) * 0.025,
                0.03,
                0.07,
                -0.02 - f32::from(a) * 0.025,
            ]],
        );
    }
}

/// Cans that cars have run over.
pub(crate) fn flattened_cans(it: &mut Solid, color: Color) {
    for number in 0..5_u8 {
        let (a, b) = strewn(number);
        turned(
            it,
            at(a * 0.7 - 0.35, 0.008, b * 0.5 - 0.25),
            (at(0.1, 1.0, a * 0.2), a * 6.0),
            |it| {
                boxes(
                    it,
                    if number % 2 == 0 { color } else { GREEN },
                    &[[0.0, -0.008, 0.0, 0.07, 0.012, 0.11]],
                );
                boxes(it, STEEL, &[[0.0, -0.006, -0.058, 0.065, 0.01, 0.012]]);
                boxes(it, STEEL, &[[0.0, -0.006, 0.058, 0.065, 0.01, 0.012]]);
            },
        );
    }
    settle(it);
}

/// Sheets of newspaper blown about.
pub(crate) fn old_newspapers_blown(it: &mut Solid, color: Color) {
    for number in 0..5_u8 {
        let (a, b) = strewn(number);
        let (x, z) = (a * 1.1 - 0.55, b * 0.8 - 0.4);
        turned(it, at(x, 0.0, z), (Vec3::Y, a * 6.0), |it| {
            two_sided(
                it,
                &[
                    at(-0.14, 0.01, -0.2),
                    at(0.0, 0.03 + a * 0.05, -0.2),
                    at(0.0, 0.03 + b * 0.05, 0.2),
                    at(-0.14, 0.01, 0.2),
                ],
                color,
            );
            two_sided(
                it,
                &[
                    at(0.0, 0.03 + a * 0.05, -0.2),
                    at(0.15, 0.015, -0.2),
                    at(0.15, 0.03, 0.2),
                    at(0.0, 0.03 + b * 0.05, 0.2),
                ],
                shade(color, 0.93),
            );
            boxes(
                it,
                shade(DARK, 3.0),
                &[[-0.07, 0.025, -0.13, 0.1, 0.002, 0.03]],
            );
        });
    }
    boxes(it, color, &[[0.2, 0.0, 0.1, 0.28, 0.04, 0.2]]);
    settle(it);
}

/// A lost glove put on a small post.
pub(crate) fn lost_glove_on_post(it: &mut Solid, color: Color) {
    boxes(it, WOOD, &[[0.0, 0.0, 0.0, 0.09, 0.8, 0.09]]);
    it.bevelled(at(0.0, 0.86, 0.0), at(0.1, 0.14, 0.11), 0.03, color);
    for a in 0..4_u8 {
        rods(
            it,
            0.012,
            color,
            &[[
                -0.036 + f32::from(a) * 0.024,
                0.9,
                0.0,
                -0.042 + f32::from(a) * 0.028,
                1.0 - f32::from(a % 3) * 0.01,
                0.0,
            ]],
        );
    }
    rods(it, 0.013, color, &[[0.045, 0.86, 0.0, 0.08, 0.93, 0.0]]);
}

/// Yellow tape between two cones.
pub(crate) fn police_tape(it: &mut Solid, color: Color) {
    for x in [-1.1_f32, 1.1] {
        boxes(it, DARK, &[[x, 0.0, 0.0, 0.36, 0.03, 0.36]]);
        upright(
            it,
            at(x, 0.03, 0.0),
            &[(0.0, 0.14), (0.7, 0.03)],
            12,
            ORANGE,
        );
        upright(
            it,
            at(x, 0.35, 0.0),
            &[(0.0, 0.092), (0.14, 0.07)],
            12,
            WHITE,
        );
    }
    for a in 0..10_u8 {
        let (from, to) = (f32::from(a) / 5.0 - 1.0, f32::from(a + 1) / 5.0 - 1.0);
        let (low, next) = (0.5 + from * from * 0.15, 0.5 + to * to * 0.15);
        two_sided(
            it,
            &[
                at(from * 1.08, low, 0.0),
                at(to * 1.08, next, 0.0),
                at(to * 1.08, next + 0.08, 0.01),
                at(from * 1.08, low + 0.08, 0.01),
            ],
            color,
        );
        if a % 2 == 0 {
            two_sided(
                it,
                &[
                    at(from * 1.08 + 0.04, low + 0.025, -0.004),
                    at(to * 1.08 - 0.04, next + 0.025, -0.004),
                    at(to * 1.08 - 0.04, next + 0.055, -0.002),
                    at(from * 1.08 + 0.04, low + 0.055, -0.002),
                ],
                DARK,
            );
        }
    }
}

/// An umbrella the wind has broken.
pub(crate) fn lost_umbrella(it: &mut Solid, color: Color) {
    turned(it, at(0.0, 0.28, 0.0), (at(0.3, 0.0, 1.0), 1.9), |it| {
        for number in 0..8_u8 {
            let next = number + 1;
            let edge = |n: u8| {
                let (sin, cos) = (f32::from(n % 8) * TAU / 8.0).sin_cos();
                let far = if n % 8 == 2 { 0.3 } else { 0.48 };
                at(sin * far, if n % 8 == 2 { 0.35 } else { 0.0 }, cos * far)
            };
            two_sided(
                it,
                &[at(0.0, 0.2, 0.0), edge(number), edge(next)],
                shade(color, 0.9 + 0.1 * f32::from(number % 2)),
            );
            it.bar(at(0.0, 0.19, 0.0), edge(number), 0.005, 4, STEEL);
        }
        rods(it, 0.008, STEEL, &[[0.0, 0.24, 0.0, 0.0, -0.5, 0.0]]);
        rods(it, 0.016, WOOD, &[[0.0, -0.5, 0.0, 0.0, -0.62, 0.0]]);
    });
    settle(it);
}
