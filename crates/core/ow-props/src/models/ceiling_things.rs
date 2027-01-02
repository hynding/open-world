//! What else there is on a ceiling.

use super::bits::{BRASS, DARK, GREEN, RED, each, gay, settle, turned, turns, two_sided};
use super::fits::{boxes, cans, plain, rods};
use super::parts::{PINK, strewn, words};
use super::{STEEL, WHITE, WOOD, at};
use crate::solid::{Color, Solid, shade};
use ow_math::Vec3;

/// A wide pipe of air with its grilles.
pub(crate) fn round_air_pipe(it: &mut Solid, color: Color) {
    it.turned(
        (at(-1.2, 0.2, 0.0), Vec3::X),
        &[(0.0, 0.16), (2.4, 0.16)],
        14,
        color,
    );
    for (x, _, _) in each(5, 1) {
        it.turned(
            (at(x * 0.58 - 0.015, 0.2, 0.0), Vec3::X),
            &[(0.0, 0.17), (0.03, 0.17)],
            14,
            shade(color, 0.8),
        );
    }
    for side in [-1.0_f32, 1.0] {
        boxes(
            it,
            shade(color, 0.8),
            &[[side * 0.58, 0.02, 0.0, 0.3, 0.05, 0.12]],
        );
        plain(it, DARK, &[[side * 0.58, 0.015, 0.0, 0.26, 0.01, 0.09]]);
        rods(
            it,
            0.008,
            STEEL,
            &[[side * 0.9, 0.34, 0.0, side * 0.9, 0.46, 0.0]],
        );
    }
    settle(it);
}

/// A square outlet for cool air.
pub(crate) fn air_outlet_in_the_ceiling(it: &mut Solid, color: Color) {
    boxes(it, color, &[[0.0, 0.03, 0.0, 0.8, 0.04, 0.8]]);
    for level in 0..3_u8 {
        let wide = 0.66 - f32::from(level) * 0.2;
        for (x, z, along, deep) in [
            (0.0_f32, -0.5_f32, 1.0_f32, 0.06_f32),
            (0.0, 0.5, 1.0, 0.06),
            (-0.5, 0.0, 0.06, 1.0),
            (0.5, 0.0, 0.06, 1.0),
        ] {
            plain(
                it,
                shade(color, 0.8),
                &[[
                    x * wide,
                    0.005 + f32::from(level) * 0.006,
                    z * wide,
                    wide * along,
                    0.03,
                    wide * deep,
                ]],
            );
        }
    }
    plain(it, DARK, &[[0.0, 0.025, 0.0, 0.7, 0.006, 0.7]]);
    boxes(it, GREEN, &[[0.34, 0.018, -0.34, 0.03, 0.012, 0.02]]);
    settle(it);
}

/// A smoke alarm and a sprinkler.
pub(crate) fn smoke_alarm_and_sprinkler(it: &mut Solid, color: Color) {
    it.turned(
        (at(-0.12, 0.0, 0.0), Vec3::Y),
        &[(0.0, 0.05), (0.015, 0.07), (0.045, 0.075)],
        16,
        color,
    );
    cans(it, RED, &[[-0.12, -0.003, -0.03, 0.005, 0.004]]);
    cans(it, color, &[[0.16, 0.03, 0.0, 0.035, 0.015]]);
    cans(
        it,
        BRASS,
        &[
            [0.16, -0.01, 0.0, 0.01, 0.04],
            [0.16, -0.02, 0.0, 0.024, 0.004],
        ],
    );
    settle(it);
}

/// A sign that says SALE on two wires.
pub(crate) fn sign_on_two_wires(it: &mut Solid, color: Color) {
    rods(
        it,
        0.003,
        STEEL,
        &[
            [0.4, 0.22, 0.0, 0.4, 0.42, 0.0],
            [-0.4, 0.22, 0.0, -0.4, 0.42, 0.0],
        ],
    );
    boxes(it, color, &[[0.0, 0.0, 0.0, 1.0, 0.24, 0.02]]);
    words(it, at(0.0, 0.12, -0.012), 0.15, "SALE", WHITE);
    turned(it, Vec3::ZERO, (Vec3::Y, std::f32::consts::PI), |it| {
        words(it, at(0.0, 0.12, -0.012), 0.15, "SALE", WHITE);
    });
}

/// Paper stars on threads.
pub(crate) fn paper_stars_on_threads(it: &mut Solid, color: Color) {
    boxes(it, shade(WOOD, 1.4), &[[0.0, 0.5, 0.0, 0.9, 0.015, 0.03]]);
    for (x, _, number) in each(5, 1) {
        let y = 0.1 + f32::from(number * 3 % 5) * 0.07;
        let x = x * 0.2;
        rods(it, 0.002, WHITE, &[[x, y, x * 0.001, x, 0.5, 0.0]]);
        let tone = if number % 2 == 0 { color } else { PINK };
        for (sin, cos, _) in turns(5) {
            two_sided(
                it,
                &[
                    at(x, y, 0.012),
                    at(
                        x + sin * 0.02 - cos * 0.022,
                        y + cos * 0.02 + sin * 0.022,
                        0.0,
                    ),
                    at(x + sin * 0.075, y + cos * 0.075, 0.0),
                    at(
                        x + sin * 0.02 + cos * 0.022,
                        y + cos * 0.02 - sin * 0.022,
                        0.0,
                    ),
                ],
                tone,
            );
        }
    }
    settle(it);
}

/// Balloons that float at the ceiling.
pub(crate) fn balloons_at_the_ceiling(it: &mut Solid, color: Color) {
    for (x, z, number) in each(3, 2) {
        let (a, b) = strewn(number);
        let (x, z) = (x * 0.24 + a * 0.06, z * 0.24 + b * 0.06);
        let tone = if number % 2 == 0 { color } else { gay(number) };
        it.turned(
            (at(x, 0.5, z), Vec3::Y),
            &[
                (0.0, 0.01),
                (0.06, 0.07),
                (0.16, 0.12),
                (0.25, 0.1),
                (0.3, 0.0),
            ],
            10,
            tone,
        );
        rods(
            it,
            0.002,
            WHITE,
            &[[x, 0.5, z, x + a * 0.1 - 0.05, 0.0 + b * 0.2, z]],
        );
    }
    settle(it);
}
