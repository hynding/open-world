//! More for sport and for days out: what is played with, slept in and sat on by the sea. Each
//! stands on the ground at zero, its front away from the hand.

use super::bits::{
    BRASS, CREAM, DARK, LINEN, RED, WALNUT, YELLOW, cube, cushion, each, gay, knob, label, orb,
    patch, turned, turns, upright, wheel,
};
use super::{IRON, RUBBER, STEEL, WHITE, WOOD, at, lathe};
use crate::solid::{Color, Solid, round, shade};
use ow_math::Vec3;
use std::f32::consts::{FRAC_PI_2, PI};

/// A glove to catch with, and its ball.
pub(crate) fn baseball_glove(it: &mut Solid, color: Color) {
    orb(it, at(0.0, 0.09, 0.02), at(0.2, 0.18, 0.09), 14, color);
    orb(
        it,
        at(0.0, 0.1, -0.022),
        at(0.13, 0.12, 0.03),
        12,
        shade(color, 0.6),
    );
    for (x, high, lean) in [
        (-0.065_f32, 0.25, 0.22),
        (-0.022, 0.28, 0.07),
        (0.022, 0.275, -0.08),
        (0.062, 0.245, -0.22),
    ] {
        turned(it, at(x, 0.14, 0.02), (Vec3::Z, lean), |it| {
            it.turned(
                (Vec3::ZERO, at(0.0, 1.0, -0.12)),
                &[(0.0, 0.024), (high - 0.17, 0.023), (high - 0.145, 0.012)],
                10,
                color,
            );
        });
    }
    it.pipe(
        &[
            at(-0.08, 0.06, 0.0),
            at(-0.12, 0.12, -0.03),
            at(-0.105, 0.2, -0.04),
        ],
        0.024,
        10,
        color,
    );
    it.pipe(
        &[
            at(-0.1, 0.16, -0.045),
            at(-0.08, 0.2, -0.03),
            at(-0.06, 0.2, -0.01),
        ],
        0.004,
        5,
        WALNUT,
    );
    it.pipe(
        &[at(-0.1, 0.185, -0.045), at(-0.075, 0.225, -0.02)],
        0.004,
        5,
        WALNUT,
    );
    orb(it, at(0.012, 0.115, -0.055), cube(0.073), 14, WHITE);
    it.hoop(
        &round(
            at(0.012, 0.115, -0.068),
            at(0.3, 0.2, 1.0),
            (0.032, 0.032),
            14,
        ),
        0.002,
        4,
        RED,
    );
}

/// A bag with golf clubs.
pub(crate) fn golf_bag(it: &mut Solid, color: Color) {
    turned(it, at(0.0, 0.0, -0.04), (Vec3::X, 0.16), |it| {
        lathe(
            it,
            &[
                (0.02, 0.1),
                (0.05, 0.12),
                (0.75, 0.115),
                (0.8, 0.13),
                (0.86, 0.13),
                (0.86, 0.115),
                (0.7, 0.1),
            ],
            18,
            color,
        );
        lathe(it, &[(0.05, 0.123), (0.1, 0.123)], 18, DARK);
        it.bevelled(
            at(0.0, 0.3, -0.13),
            at(0.17, 0.32, 0.07),
            0.025,
            shade(color, 0.6),
        );
        it.bevelled(
            at(0.0, 0.62, -0.12),
            at(0.13, 0.17, 0.05),
            0.02,
            shade(color, 0.6),
        );
        for (sin, cos, number) in turns(7) {
            let foot = at(sin * 0.06, 0.7, cos * 0.06);
            let top = at(sin * 0.09, 1.02 + 0.03 * f32::from(number % 3), cos * 0.09);
            it.bar(foot, top, 0.005, 5, STEEL);
            if number % 3 == 0 {
                orb(it, top, at(0.1, 0.06, 0.07), 10, gay(number));
            } else {
                it.bevelled(
                    top + at(0.02, 0.01, 0.0),
                    at(0.075, 0.045, 0.014),
                    0.005,
                    STEEL,
                );
            }
        }
    });
    for x in [-0.07, 0.07] {
        it.bar(at(x, 0.62, 0.16), at(x * 2.2, 0.0, 0.34), 0.008, 6, STEEL);
    }
}

/// Two hockey sticks that cross, and a puck.
pub(crate) fn hockey_sticks(it: &mut Solid, color: Color) {
    for side in [-1.0_f32, 1.0] {
        let z = side * 0.018;
        let (foot, top) = (at(side * 0.28, 0.063, z), at(-side * 0.22, 1.32, z));
        it.bar(foot, top, 0.014, 8, color);
        it.bar(
            top + (foot - top) * 0.0,
            top + (foot - top) * 0.16,
            0.0165,
            8,
            DARK,
        );
        turned(
            it,
            foot + at(side * 0.1, -0.012, 0.0),
            (Vec3::Z, side * 0.12),
            |it| {
                it.bevelled(Vec3::ZERO, at(0.28, 0.07, 0.016), 0.005, color);
                it.bevelled(
                    at(side * 0.04, 0.0, 0.0),
                    at(0.15, 0.074, 0.019),
                    0.004,
                    DARK,
                );
            },
        );
    }
    upright(
        it,
        at(0.0, 0.0, -0.08),
        &[(0.0, 0.036), (0.004, 0.038), (0.021, 0.038), (0.025, 0.036)],
        18,
        DARK,
    );
}

/// A board for the snow, stood up on a rest.
pub(crate) fn snowboard(it: &mut Solid, color: Color) {
    let mut shape = Vec::new();
    for step in 0..=8_u8 {
        let (sin, cos) = (f32::from(step) / 8.0 * PI).sin_cos();
        shape.push((cos * 0.14, 1.4 + sin * 0.13));
    }
    shape.push((-0.118, 0.76));
    for step in 0..=8_u8 {
        let (sin, cos) = (f32::from(step) / 8.0 * PI).sin_cos();
        shape.push((-cos * 0.14, 0.16 - sin * 0.13));
    }
    shape.push((0.118, 0.76));
    it.plate(at(0.0, 0.0, 0.0), &shape, 0.014, (color, DARK));
    label(it, (0.0, 1.2), -0.008, (0.16, 0.24), YELLOW);
    label(it, (0.0, 1.2), -0.01, (0.09, 0.16), shade(color, 0.4));
    label(it, (0.0, 0.26), -0.008, (0.18, 0.08), YELLOW);
    for y in [0.52, 0.94] {
        it.bevelled(at(0.0, y, -0.018), at(0.24, 0.1, 0.02), 0.006, IRON);
        it.bevelled(at(0.11, y, -0.075), at(0.02, 0.11, 0.12), 0.008, IRON);
        for x in [-0.06, 0.04] {
            it.pipe(
                &[
                    at(x, y - 0.055, -0.02),
                    at(x, y - 0.05, -0.09),
                    at(x, y + 0.05, -0.09),
                    at(x, y + 0.055, -0.02),
                ],
                0.009,
                6,
                shade(color, 0.5),
            );
        }
    }
    it.bevelled(at(0.0, 0.03, 0.04), at(0.26, 0.06, 0.2), 0.01, WOOD);
    it.bar(at(0.0, 0.05, 0.12), at(0.0, 0.6, 0.02), 0.012, 7, WOOD);
}

/// A dartboard in its cabinet, at the height of eyes.
pub(crate) fn dartboard(it: &mut Solid, color: Color) {
    it.bevelled(at(0.0, 1.6, 0.02), at(0.56, 0.56, 0.05), 0.006, WALNUT);
    for side in [-1.0_f32, 1.0] {
        turned(it, at(side * 0.28, 1.6, 0.0), (Vec3::Y, side * 0.4), |it| {
            it.bevelled(
                at(side * 0.14, 0.0, 0.0),
                at(0.28, 0.56, 0.02),
                0.005,
                color,
            );
            label(it, (side * 0.14, 0.0), -0.0105, (0.2, 0.42), DARK);
        });
    }
    let front = at(0.0, 1.6, -0.005);
    it.turned((front, -Vec3::Z), &[(0.0, 0.225), (0.025, 0.225)], 24, DARK);
    for step in 0..20_u8 {
        let side = |step: u8, out: f32| {
            let (sin, cos) = ((f32::from(step) - 0.5) / 20.0 * PI * 2.0).sin_cos();
            at(sin * out, 1.6 + cos * out, -0.0325)
        };
        let is_even = step % 2 == 0;
        for (inner, outer, tone) in [
            (0.016, 0.095, if is_even { DARK } else { CREAM }),
            (
                0.095,
                0.108,
                if is_even {
                    RED
                } else {
                    [0.02, 0.25, 0.08, 1.0]
                },
            ),
            (0.108, 0.16, if is_even { DARK } else { CREAM }),
            (
                0.16,
                0.172,
                if is_even {
                    RED
                } else {
                    [0.02, 0.25, 0.08, 1.0]
                },
            ),
        ] {
            let ring = [
                side(step, inner),
                side(step + 1, inner),
                side(step + 1, outer),
                side(step, outer),
            ];
            it.face_from(at(0.0, 1.6, 1.0), &ring, tone);
        }
    }
    knob(it, (0.0, 1.6), -0.031, 0.016, RED);
    for (x, y) in [(0.05, 1.68), (-0.02, 1.62), (0.09, 1.57)] {
        it.bar(at(x, y, -0.03), at(x, y, -0.1), 0.004, 6, BRASS);
        for (wide, high) in [(0.034, 0.002), (0.002, 0.034)] {
            it.block(at(x, y, -0.125), at(wide, high, 0.045), color);
        }
    }
}

/// Ten pins and a ball.
pub(crate) fn bowling_set(it: &mut Solid, color: Color) {
    let pin = [
        (0.0, 0.026),
        (0.11, 0.059),
        (0.22, 0.03),
        (0.25, 0.023),
        (0.33, 0.032),
        (0.37, 0.016),
        (0.38, 0.0),
    ];
    for (row, count) in [4_u8, 3, 2, 1].into_iter().enumerate() {
        for (x, _, _) in each(count, 1) {
            let foot = at(x * 0.17, 0.0, 0.22 - 0.147 * row as f32);
            upright(it, foot, &pin, 12, WHITE);
            upright(
                it,
                foot,
                &[(0.235, 0.0275), (0.25, 0.0245), (0.262, 0.026)],
                12,
                RED,
            );
        }
    }
    orb(it, at(0.18, 0.108, -0.22), cube(0.216), 18, color);
    for (x, z) in [(0.16, -0.24), (0.19, -0.25), (0.17, -0.2)] {
        orb(it, at(x, 0.21, z), at(0.022, 0.008, 0.022), 8, DARK);
    }
}

/// A table for table tennis, with two bats.
pub(crate) fn tennis_table(it: &mut Solid, color: Color) {
    for (_, z, _) in each(1, 2) {
        it.bevelled(
            at(0.0, 0.745, z * 1.38),
            at(1.52, 0.03, 1.365),
            0.004,
            color,
        );
        for x in [-0.75, 0.75] {
            patch(it, (x, z * 1.38), 0.7605, (0.02, 1.365), WHITE);
        }
        patch(it, (0.0, z * 2.73), 0.7605, (1.52, 0.02), WHITE);
        patch(it, (0.0, z * 1.38), 0.7605, (0.006, 1.365), WHITE);
        for x in [-0.6, 0.6] {
            for far in [0.5, 2.2] {
                it.bar(at(x, 0.04, z * far), at(x, 0.73, z * far), 0.02, 7, IRON);
                wheel(it, at(x, 0.04, z * far), (0.04, 0.025), STEEL);
            }
            it.bar(at(x, 0.35, z * 0.5), at(x, 0.35, z * 2.2), 0.013, 6, IRON);
        }
        it.bar(
            at(-0.6, 0.35, z * 2.2),
            at(0.6, 0.35, z * 2.2),
            0.013,
            6,
            IRON,
        );
    }
    it.block(
        at(0.0, 0.838, 0.0),
        at(1.76, 0.13, 0.004),
        shade(LINEN, 0.5),
    );
    it.block(at(0.0, 0.905, 0.0), at(1.76, 0.014, 0.008), WHITE);
    for x in [-0.88, 0.88] {
        it.bar(at(x, 0.74, 0.0), at(x, 0.913, 0.0), 0.009, 6, IRON);
    }
    for (x, z, tone) in [(-0.35, -0.95, RED), (0.3, 0.9, DARK)] {
        upright(
            it,
            at(x, 0.761, z),
            &[(0.0, 0.078), (0.012, 0.078)],
            18,
            tone,
        );
        it.bevelled(
            at(x + 0.09, 0.768, z + 0.05),
            at(0.1, 0.018, 0.026),
            0.004,
            WOOD,
        );
    }
    orb(it, at(0.1, 0.78, -0.4), cube(0.04), 10, WHITE);
}

/// The helmet of a football player.
pub(crate) fn football_helmet(it: &mut Solid, color: Color) {
    let shell = |way: Vec3| {
        if way.x.abs() < 0.13 && way.y > -0.1 {
            WHITE
        } else {
            color
        }
    };
    it.ball(at(0.0, 0.15, 0.02), at(0.24, 0.25, 0.29), 24, &shell);
    it.bevelled(at(0.0, 0.05, 0.05), at(0.2, 0.1, 0.19), 0.04, color);
    orb(it, at(0.0, 0.125, -0.1), at(0.17, 0.13, 0.08), 14, DARK);
    for y in [0.05_f32, 0.085, 0.12] {
        let bar = [
            at(-0.115, y + 0.025, -0.03),
            at(-0.09, y, -0.13),
            at(0.0, y - 0.006, -0.175),
            at(0.09, y, -0.13),
            at(0.115, y + 0.025, -0.03),
        ];
        it.pipe(&bar, 0.006, 6, STEEL);
    }
    for x in [-0.035, 0.035] {
        it.bar(at(x, 0.045, -0.168), at(x, 0.12, -0.168), 0.005, 6, STEEL);
    }
    for x in [-1.0_f32, 1.0] {
        it.turned(
            (at(x * 0.106, 0.12, 0.02), Vec3::X * x),
            &[(0.0, 0.03), (0.014, 0.026)],
            14,
            DARK,
        );
    }
}

/// A rope to skip with, its handles crossed.
pub(crate) fn skipping_rope(it: &mut Solid, color: Color) {
    for ring in 0..4_u8 {
        let share = f32::from(ring);
        let middle = at(0.0, 0.006 + 0.008 * share, 0.01 * (share * 2.0).sin());
        let wide = 0.11 - 0.005 * share;
        it.hoop(
            &round(middle, Vec3::Y, (wide, wide * 0.8), 24),
            0.0045,
            5,
            color,
        );
    }
    for side in [-1.0_f32, 1.0] {
        turned(
            it,
            at(side * 0.05, 0.046, 0.03),
            (Vec3::Y, side * 0.5),
            |it| {
                let grip = [
                    (0.0, 0.011),
                    (0.02, 0.014),
                    (0.11, 0.012),
                    (0.14, 0.016),
                    (0.145, 0.012),
                ];
                it.turned((at(0.0, 0.0, 0.05), -Vec3::Z), &grip, 12, WOOD);
                it.turned(
                    (at(0.0, 0.0, 0.02), -Vec3::Z),
                    &[(0.0, 0.0148), (0.02, 0.0144)],
                    12,
                    RED,
                );
            },
        );
    }
}

/// A box that keeps drinks cold, its lid ajar.
pub(crate) fn cool_box(it: &mut Solid, color: Color) {
    it.bevelled(at(0.0, 0.16, 0.0), at(0.52, 0.32, 0.32), 0.025, color);
    it.bevelled(
        at(0.0, 0.31, 0.0),
        at(0.47, 0.03, 0.27),
        0.004,
        [0.7, 0.8, 0.84, 1.0],
    );
    for (x, z, number) in each(5, 3) {
        turned(
            it,
            at(x * 0.085, 0.325, z * 0.08),
            (Vec3::Y, f32::from(number)),
            |it| {
                it.bevelled(Vec3::ZERO, cube(0.05), 0.008, [0.68, 0.8, 0.86, 1.0]);
            },
        );
    }
    for (x, tone) in [(-0.12, RED), (0.06, [0.05, 0.2, 0.08, 1.0])] {
        upright(
            it,
            at(x, 0.29, 0.02),
            &[(0.0, 0.032), (0.1, 0.032), (0.106, 0.026)],
            14,
            tone,
        );
    }
    turned(it, at(0.0, 0.33, 0.165), (Vec3::X, 1.2), |it| {
        it.bevelled(at(0.0, 0.02, -0.16), at(0.53, 0.05, 0.33), 0.015, WHITE);
    });
    for side in [-1.0_f32, 1.0] {
        let [top, front, back] = [(0.27, 0.27, 0.0), (0.3, 0.2, -0.1), (0.3, 0.2, 0.1)]
            .map(|(x, y, z)| at(side * x, y, z));
        for (from, to) in [(top, front), (front, back), (back, top)] {
            it.bar(from, to, 0.008, 6, WHITE);
        }
    }
    label(it, (0.0, 0.17), -0.1605, (0.2, 0.07), WHITE);
}

/// A small stove with a pot on it.
pub(crate) fn camp_stove(it: &mut Solid, color: Color) {
    lathe(
        it,
        &[
            (0.0, 0.05),
            (0.008, 0.056),
            (0.075, 0.056),
            (0.09, 0.04),
            (0.1, 0.012),
        ],
        18,
        color,
    );
    lathe(it, &[(0.03, 0.0568), (0.055, 0.0568)], 18, WHITE);
    lathe(
        it,
        &[(0.1, 0.01), (0.14, 0.012), (0.145, 0.035), (0.155, 0.035)],
        12,
        BRASS,
    );
    it.bar(at(0.01, 0.125, 0.0), at(0.055, 0.125, 0.0), 0.004, 5, STEEL);
    it.hoop(
        &round(at(0.065, 0.125, 0.0), Vec3::Z, (0.012, 0.012), 8),
        0.002,
        4,
        STEEL,
    );
    for (sin, cos, _) in turns(3) {
        it.pipe(
            &[
                at(sin * 0.012, 0.13, cos * 0.012),
                at(sin * 0.075, 0.15, cos * 0.075),
                at(sin * 0.08, 0.175, cos * 0.08),
                at(sin * 0.03, 0.172, cos * 0.03),
            ],
            0.0035,
            5,
            STEEL,
        );
    }
    lathe(
        it,
        &[
            (0.176, 0.075),
            (0.182, 0.08),
            (0.255, 0.08),
            (0.26, 0.083),
            (0.262, 0.078),
            (0.236, 0.074),
        ],
        20,
        STEEL,
    );
    lathe(
        it,
        &[(0.23, 0.072), (0.243, 0.075)],
        18,
        [0.45, 0.18, 0.04, 1.0],
    );
    for z in [-0.012, 0.012] {
        it.bar(at(0.078, 0.24, z), at(0.2, 0.25, z * 0.7), 0.003, 5, STEEL);
    }
}

/// A sleeping bag half unrolled, with its hood.
pub(crate) fn sleeping_bag(it: &mut Solid, color: Color) {
    it.bevelled(at(0.0, 0.045, 0.1), at(0.62, 0.09, 1.0), 0.04, color);
    for (_, z, _) in each(1, 7) {
        it.bevelled(
            at(0.0, 0.05, 0.1 + z * 0.135),
            at(0.625, 0.095, 0.012),
            0.004,
            shade(color, 0.6),
        );
    }
    it.bar(
        at(-0.31, 0.12, -0.42),
        at(0.31, 0.12, -0.42),
        0.12,
        16,
        color,
    );
    for x in [-1.0_f32, 1.0] {
        for (radius, tone) in [(0.09, LINEN), (0.055, shade(color, 0.6)), (0.025, LINEN)] {
            let out = 0.31 + (0.1 - radius) * 0.05;
            it.turned(
                (at(x * (out - 0.01), 0.12, -0.42), Vec3::X * x),
                &[(0.0, radius), (0.012, radius)],
                16,
                tone,
            );
        }
    }
    it.bevelled(at(0.0, 0.09, 0.55), at(0.5, 0.05, 0.3), 0.02, LINEN);
    cushion(it, at(0.0, 0.13, 0.56), at(0.4, 0.09, 0.24), WHITE);
}

/// A folding chair of cloth, with a place for a cup.
pub(crate) fn camp_chair(it: &mut Solid, color: Color) {
    for x in [-1.0_f32, 1.0] {
        it.bar(
            at(x * 0.3, 0.008, -0.25),
            at(x * 0.27, 0.4, 0.2),
            0.011,
            6,
            IRON,
        );
        it.bar(
            at(x * 0.3, 0.008, 0.25),
            at(x * 0.27, 0.42, -0.2),
            0.011,
            6,
            IRON,
        );
        it.bar(
            at(x * 0.3, 0.008, 0.25),
            at(x * 0.27, 0.92, 0.3),
            0.011,
            6,
            IRON,
        );
        it.bar(
            at(x * 0.27, 0.42, -0.2),
            at(x * 0.29, 0.62, -0.25),
            0.011,
            6,
            IRON,
        );
        it.bevelled(at(x * 0.29, 0.63, 0.0), at(0.09, 0.02, 0.54), 0.006, color);
        for z in [-0.25, 0.25] {
            upright(
                it,
                at(x * 0.3, 0.0, z),
                &[(0.0, 0.026), (0.02, 0.022)],
                10,
                RUBBER,
            );
        }
    }
    for z in [-0.24, 0.24] {
        it.bar(at(-0.3, 0.02, z), at(0.27, 0.4, z * 0.8), 0.01, 6, IRON);
        it.bar(at(0.3, 0.02, z), at(-0.27, 0.4, z * 0.8), 0.01, 6, IRON);
    }
    turned(it, at(0.0, 0.4, 0.0), (Vec3::X, 0.1), |it| {
        it.bevelled(Vec3::ZERO, at(0.54, 0.02, 0.46), 0.006, color);
    });
    turned(it, at(0.0, 0.67, 0.265), (Vec3::X, 0.12), |it| {
        it.bevelled(Vec3::ZERO, at(0.54, 0.5, 0.018), 0.006, color);
        it.block(at(0.0, 0.17, -0.0095), at(0.4, 0.05, 0.004), WHITE);
    });
    upright(
        it,
        at(0.29, 0.6, -0.17),
        &[(0.0, 0.034), (0.12, 0.036), (0.125, 0.03)],
        12,
        RED,
    );
}

/// A chair of wood and striped cloth for the beach.
pub(crate) fn deck_chair(it: &mut Solid, color: Color) {
    for x in [-0.29, 0.29] {
        it.bar(at(x, 0.02, -0.5), at(x, 0.95, 0.45), 0.018, 6, WOOD);
        it.bar(
            at(x * 0.88, 0.02, 0.4),
            at(x * 0.88, 0.46, -0.35),
            0.018,
            6,
            WOOD,
        );
        it.bar(
            at(x * 0.88, 0.42, -0.28),
            at(x * 0.88, 0.7, 0.2),
            0.013,
            6,
            WOOD,
        );
    }
    for place in [
        at(0.29, 0.95, 0.45),
        at(0.29, 0.03, -0.49),
        at(0.255, 0.03, 0.39),
        at(0.255, 0.45, -0.34),
    ] {
        it.bar(at(-place.x, place.y, place.z), place, 0.017, 7, WOOD);
    }
    // The cloth sags from bar to bar.
    let sag: Vec<Vec3> = (0..=8_u8)
        .map(|step| {
            let share = f32::from(step) / 8.0;
            at(
                0.0,
                0.46 + 0.49 * share - 0.42 * (share * PI).sin() * (1.0 - share * 0.55),
                -0.35 + 0.8 * share,
            )
        })
        .collect();
    for pair in sag.windows(2) {
        for (x, _, number) in each(7, 1) {
            let tone = if number % 2 == 0 { color } else { WHITE };
            let (left, right) = (x * 0.066 - 0.033, x * 0.066 + 0.033);
            let ring = [
                at(left, pair[0].y, pair[0].z),
                at(right, pair[0].y, pair[0].z),
                at(right, pair[1].y, pair[1].z),
                at(left, pair[1].y, pair[1].z),
            ];
            it.face_from(pair[0] - Vec3::Y * 9.0, &ring, tone);
            it.face_from(pair[0] + Vec3::Y * 9.0, &ring, shade(tone, 0.8));
        }
    }
}

/// A striped parasol stuck in the sand, with a towel under it.
pub(crate) fn beach_parasol(it: &mut Solid, color: Color) {
    let (foot, top) = (at(0.0, 0.0, 0.35), at(0.12, 2.0, 0.2));
    it.bar(foot, top, 0.016, 8, WHITE);
    upright(
        it,
        at(0.0, 0.0, 0.35),
        &[(0.0, 0.16), (0.03, 0.11), (0.06, 0.02)],
        12,
        [0.68, 0.52, 0.32, 1.0],
    );
    let count = 16_u8;
    let tilt = at(0.14, 1.0, -0.12).normalize_or(Vec3::Y);
    let rim = |out: f32, down: f32| round(top - tilt * down, tilt, (out, out), u32::from(count));
    let (inner, outer, hem) = (rim(0.5, 0.12), rim(0.95, 0.42), rim(0.95, 0.52));
    for step in 0..count {
        let (a, b) = (usize::from(step), usize::from((step + 1) % count));
        let tone = if step / 2 % 2 == 0 { color } else { WHITE };
        let tip = top + tilt * 0.02;
        for ring in [
            vec![tip, inner[a], inner[b]],
            vec![inner[a], inner[b], outer[b], outer[a]],
            vec![outer[a], outer[b], hem[b], hem[a]],
        ] {
            let under = top - tilt * 0.8;
            it.face_from(under, &ring, tone);
            it.face_from(
                top + tilt * 9.0 + (ring[0] - top) * 40.0,
                &ring,
                shade(tone, 0.6),
            );
        }
    }
    orb(it, top + tilt * 0.03, cube(0.05), 8, color);
    it.bevelled(
        at(0.1, 0.012, -0.3),
        at(0.75, 0.024, 1.5),
        0.006,
        shade(color, 0.6),
    );
    for (_, z, _) in each(1, 3) {
        patch(it, (0.1, -0.3 + z * 0.4), 0.0245, (0.75, 0.1), WHITE);
    }
}

/// A kite with its tail, on a stand.
pub(crate) fn kite(it: &mut Solid, color: Color) {
    upright(
        it,
        at(0.0, 0.0, 0.06),
        &[(0.0, 0.1), (0.015, 0.1), (0.02, 0.02)],
        16,
        WOOD,
    );
    it.bar(at(0.0, 0.01, 0.06), at(0.0, 0.8, 0.02), 0.008, 6, WOOD);
    let heart = at(0.0, 0.95, 0.0);
    let tips = [
        at(0.0, 0.35, 0.0),
        at(0.36, 0.95, 0.0),
        at(0.0, 1.25, 0.0),
        at(-0.36, 0.95, 0.0),
    ];
    let bend = at(0.0, 0.0, -0.05);
    for (number, pair) in [(0, 1), (1, 2), (2, 3), (3, 0)].into_iter().enumerate() {
        let tone = [color, YELLOW, shade(color, 0.5), CREAM][number];
        let ring = [heart + bend, tips[pair.0], tips[pair.1]];
        it.face_from(at(0.0, 0.9, 1.0), &ring, tone);
        it.face_from(at(0.0, 0.9, -1.0), &ring, shade(tone, 0.7));
    }
    it.bar(tips[0], tips[2], 0.004, 5, WALNUT);
    it.pipe(&[tips[3], heart, tips[1]], 0.004, 5, WALNUT);
    let tail: Vec<Vec3> = (0..9_u8)
        .map(|step| {
            let share = f32::from(step) / 8.0;
            at(
                0.12 * (share * 7.0).sin(),
                0.35 - 0.32 * share,
                -0.02 - 0.06 * share,
            )
        })
        .collect();
    it.pipe(&tail, 0.003, 4, WHITE);
    for (number, place) in tail.iter().enumerate().skip(1).step_by(2) {
        for side in [-1.0_f32, 1.0] {
            let ring = [
                *place,
                *place + at(side * 0.05, 0.02, 0.0),
                *place + at(side * 0.05, -0.02, 0.0),
            ];
            it.face_from(*place + Vec3::Z, &ring, gay(number as u8));
            it.face_from(*place - Vec3::Z, &ring, gay(number as u8));
        }
    }
}

/// A big pistol for water.
pub(crate) fn water_pistol(it: &mut Solid, color: Color) {
    it.bevelled(at(0.0, 0.17, 0.0), at(0.05, 0.075, 0.3), 0.012, color);
    it.turned(
        (at(0.0, 0.17, -0.14), -Vec3::Z),
        &[(0.0, 0.026), (0.05, 0.02), (0.055, 0.026), (0.075, 0.024)],
        14,
        YELLOW,
    );
    it.turned(
        (at(0.0, 0.24, 0.12), -Vec3::Z),
        &[(0.0, 0.03), (0.02, 0.046), (0.16, 0.046), (0.19, 0.02)],
        16,
        [0.2, 0.5, 0.75, 1.0],
    );
    it.turned(
        (at(0.0, 0.24, 0.118), Vec3::Z),
        &[(0.0, 0.022), (0.022, 0.022)],
        12,
        RED,
    );
    turned(it, at(0.0, 0.0775, 0.1), (Vec3::X, -0.2), |it| {
        it.bevelled(Vec3::ZERO, at(0.042, 0.15, 0.055), 0.012, color);
    });
    it.pipe(
        &[
            at(0.0, 0.135, 0.06),
            at(0.0, 0.09, 0.055),
            at(0.0, 0.085, 0.01),
            at(0.0, 0.135, -0.005),
        ],
        0.006,
        6,
        color,
    );
    it.bar(at(0.0, 0.125, 0.045), at(0.0, 0.098, 0.035), 0.006, 6, RED);
    it.bevelled(at(0.0, 0.115, -0.09), at(0.046, 0.04, 0.11), 0.012, YELLOW);
    it.bevelled(
        at(0.0, 0.005, 0.11),
        at(0.09, 0.01, 0.14),
        0.003,
        shade(color, 0.5),
    );
}

/// Two flying discs, one leaning on the other.
pub(crate) fn flying_disc(it: &mut Solid, color: Color) {
    let rims = [
        (0.0, 0.128),
        (0.006, 0.136),
        (0.022, 0.13),
        (0.029, 0.1),
        (0.031, 0.02),
    ];
    upright(it, Vec3::ZERO, &rims, 28, color);
    for (radius, high) in [(0.075, 0.0326), (0.05, 0.0334)] {
        upright(
            it,
            Vec3::ZERO,
            &[(0.028, radius), (high, radius - 0.004)],
            24,
            if radius > 0.06 { WHITE } else { color },
        );
    }
    turned(
        it,
        at(0.0, 0.1275, 0.09),
        (Vec3::X, -FRAC_PI_2 + 0.32),
        |it| {
            upright(it, Vec3::ZERO, &rims, 28, shade(color, 0.5));
            upright(
                it,
                Vec3::ZERO,
                &[(0.028, 0.08), (0.0335, 0.076)],
                24,
                YELLOW,
            );
        },
    );
}
