//! Flowers that grow in beds.

use super::at;
use super::bits::{
    CREAM, LEAF, ORANGE, YELLOW, at_each, blades, cube, each, leaf, orb, petal, rod, settle,
    stone_as, turns, upright,
};
use super::parts::{PINK, SAGE, VIOLET, leafy};
use crate::solid::{Color, Solid, shade};
use ow_math::Vec3;

/// Irises.
pub(crate) fn iris_bed(it: &mut Solid, color: Color) {
    for (x, z, number) in each(4, 3) {
        let foot = at(x * 0.2 + 0.05 * z, 0.0, z * 0.2);
        for side in [-1.0_f32, 0.0, 1.0] {
            leaf(
                it,
                foot,
                foot + at(side * 0.07, 0.42, 0.03 * side),
                0.035,
                LEAF,
            );
        }
        let top = foot + at(0.02, 0.56 + 0.04 * f32::from(number % 3), 0.0);
        rod(it, foot, top, 0.006, LEAF);
        for (sin, cos, _) in turns(3) {
            leaf(
                it,
                top,
                top + at(sin * 0.09, -0.05, cos * 0.09),
                0.07,
                color,
            );
            leaf(
                it,
                top,
                top + at(-sin * 0.03, 0.09, -cos * 0.03),
                0.06,
                shade(color, 1.5),
            );
            orb(
                it,
                top + at(sin * 0.03, 0.0, cos * 0.03),
                cube(0.015),
                4,
                YELLOW,
            );
        }
    }
}

/// Blue African lilies.
pub(crate) fn african_lilies(it: &mut Solid, color: Color) {
    blades(it, Vec3::ZERO, 44, (0.5, 0.5), 0.045, LEAF);
    for (sin, cos, number) in turns(7) {
        let top = at(sin * 0.27, 0.85 + 0.07 * f32::from(number % 3), cos * 0.27);
        rod(it, at(sin * 0.1, 0.0, cos * 0.1), top, 0.009, LEAF);
        for (way, _) in at_each(15) {
            let out = top + way * 0.1;
            orb(
                it,
                out,
                at(0.045, 0.05, 0.045),
                5,
                shade(color, 1.0 + 0.3 * way.y.max(0.0)),
            );
        }
    }
}

/// Golden poppies.
pub(crate) fn golden_poppies(it: &mut Solid, color: Color) {
    for number in 0..20_u8 {
        let (sin, cos) = (f32::from(number) * 2.4).sin_cos();
        let out = 0.52 * ((f32::from(number) + 0.5) / 20.0).sqrt();
        let foot = at(sin * out, 0.0, cos * out);
        let top = foot + at(sin * 0.04, 0.26 + 0.03 * f32::from(number % 4), cos * 0.04);
        it.bar(foot, top, 0.004, 4, SAGE);
        upright(
            it,
            top,
            &[
                (0.0, 0.006),
                (0.02, 0.035),
                (0.06, 0.05),
                (0.06, 0.044),
                (0.02, 0.028),
            ],
            7,
            color,
        );
        blades(it, foot, 5, (0.1, 0.13), 0.02, SAGE);
    }
}

/// Daffodils.
pub(crate) fn daffodils(it: &mut Solid, color: Color) {
    for (x, z, number) in each(5, 3) {
        let foot = at(x * 0.17, 0.0, z * 0.18 + 0.03 * x);
        for side in [-1.0_f32, 1.0] {
            leaf(it, foot, foot + at(side * 0.06, 0.3, 0.02), 0.022, LEAF);
        }
        let top = foot + at(0.0, 0.36 + 0.03 * f32::from(number % 3), 0.0);
        rod(it, foot, top, 0.005, LEAF);
        for (sin, cos, _) in turns(6) {
            petal(
                it,
                top + at(0.0, 0.0, -0.01),
                top + at(sin * 0.06, cos * 0.06, -0.015),
                0.04,
                color,
            );
        }
        it.turned(
            (top, at(0.0, 0.15, -1.0)),
            &[
                (0.0, 0.016),
                (0.03, 0.02),
                (0.045, 0.028),
                (0.045, 0.022),
                (0.01, 0.012),
            ],
            9,
            [0.9, 0.35, 0.02, 1.0],
        );
    }
}

/// Marigolds.
pub(crate) fn marigolds(it: &mut Solid, color: Color) {
    for (x, z, number) in each(4, 3) {
        let foot = at(x * 0.22 + 0.06 * z, 0.0, z * 0.22);
        stone_as(
            it,
            foot + at(0.0, 0.1, 0.0),
            at(0.24, 0.2, 0.24),
            (number, 8, 0.25),
            LEAF,
        );
        leafy(
            it,
            foot + at(0.0, 0.1, 0.0),
            at(0.22, 0.18, 0.22),
            7,
            (0.08, LEAF),
        );
        let top = foot + at(0.0, 0.25, 0.0);
        orb(
            it,
            top,
            at(0.12, 0.08, 0.12),
            9,
            if number % 2 == 0 { color } else { YELLOW },
        );
        orb(
            it,
            top + at(0.0, 0.025, 0.0),
            at(0.08, 0.06, 0.08),
            7,
            if number % 2 == 0 {
                shade(color, 1.1)
            } else {
                color
            },
        );
    }
    settle(it);
}

/// Tall hollyhocks.
pub(crate) fn hollyhocks(it: &mut Solid, color: Color) {
    for (x, z, number) in each(3, 2) {
        let foot = at(x * 0.34 + 0.12 * z, 0.0, z * 0.3);
        let high = 1.75 + 0.12 * f32::from(number % 3);
        it.bar(foot, foot + at(0.0, high, 0.0), 0.014, 5, LEAF);
        for (sin, cos, _) in turns(5) {
            leaf(
                it,
                foot + at(0.0, 0.15, 0.0),
                foot + at(sin * 0.28, 0.22, cos * 0.28),
                0.2,
                LEAF,
            );
        }
        let tone = [color, CREAM, PINK][usize::from(number % 3)];
        for step in 0..9_u8 {
            let share = f32::from(step) / 9.0;
            let (sin, cos) = (f32::from(step) * 2.4).sin_cos();
            let from = foot + at(sin * 0.02, 0.65 + (high - 0.7) * share, cos * 0.02);
            let wide = 0.075 * (1.1 - share * 0.8);
            it.turned(
                (from, at(sin, 0.25, cos)),
                &[(0.0, 0.01), (0.05, wide), (0.05, wide * 0.85), (0.02, 0.01)],
                6,
                tone,
            );
        }
    }
}

/// Red geraniums.
pub(crate) fn geranium_bed(it: &mut Solid, color: Color) {
    for (x, z, number) in each(4, 2) {
        let foot = at(x * 0.25, 0.0, z * 0.26 + 0.05 * x);
        for (sin, cos, _) in turns(7) {
            orb(
                it,
                foot + at(sin * 0.1, 0.12 + 0.04 * sin, cos * 0.1),
                at(0.12, 0.03, 0.12),
                5,
                LEAF,
            );
        }
        for (sin, cos, step) in turns(3) {
            let top = foot + at(sin * 0.07, 0.28 + 0.03 * f32::from(step), cos * 0.07);
            it.bar(foot, top, 0.005, 4, LEAF);
            let tone = if number % 4 == 3 { PINK } else { color };
            for (way, petal) in at_each(6) {
                orb(
                    it,
                    top + way * 0.032,
                    cube(0.055),
                    4,
                    shade(tone, 0.85 + 0.1 * f32::from(petal % 3)),
                );
            }
        }
    }
}

/// Foxgloves.
pub(crate) fn foxgloves(it: &mut Solid, color: Color) {
    for (x, z, number) in each(3, 2) {
        let foot = at(x * 0.26 + 0.08 * z, 0.0, z * 0.26);
        let high = 1.05 + 0.1 * f32::from(number % 3);
        rod(it, foot, foot + at(0.0, high, 0.0), 0.009, LEAF);
        blades(it, foot, 8, (0.22, 0.2), 0.08, SAGE);
        for step in 0..11_u8 {
            let share = f32::from(step) / 11.0;
            let (sin, cos) = (f32::from(step) * 1.9).sin_cos();
            let from = foot + at(0.0, 0.42 + (high - 0.44) * share, 0.0);
            let big = 1.1 - share * 0.75;
            it.turned(
                (from, at(sin, -0.75, cos)),
                &[
                    (0.01, 0.01),
                    (0.03 * big, 0.022 * big),
                    (0.085 * big, 0.03 * big),
                ],
                6,
                shade(color, 0.9 + 0.3 * share),
            );
        }
    }
}

/// Large dahlias.
pub(crate) fn dahlias(it: &mut Solid, color: Color) {
    for (x, z, number) in each(3, 2) {
        let foot = at(x * 0.34 + 0.1 * z, 0.0, z * 0.32);
        let top = foot + at(0.0, 0.72 + 0.07 * f32::from(number % 3), -0.05);
        rod(it, foot, top, 0.01, LEAF);
        for step in 0..6_u8 {
            let (sin, cos) = (f32::from(step) * 2.4).sin_cos();
            let from = foot + at(0.0, 0.12 + 0.08 * f32::from(step), 0.0);
            leaf(it, from, from + at(sin * 0.2, 0.05, cos * 0.2), 0.11, LEAF);
        }
        let tone = [color, ORANGE, PINK, CREAM, VIOLET, YELLOW][usize::from(number)];
        for (count, out, lift) in [(12_u8, 0.13, 0.0), (10, 0.1, 0.03), (7, 0.06, 0.055)] {
            for (sin, cos, _) in turns(count) {
                let heart = top + at(0.0, 0.0, -lift);
                petal(
                    it,
                    heart,
                    heart + at(sin * out, cos * out, -lift),
                    0.05,
                    shade(tone, 0.85 + lift * 5.0),
                );
            }
        }
    }
}
