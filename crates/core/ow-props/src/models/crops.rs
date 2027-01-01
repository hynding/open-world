//! Vegetables and fruit where they grow.

use super::bits::{
    CREAM, EARTH, GREEN, LEAF, RED, blades, cube, drum, each, leaf, orb, pot, ring, rod, settle,
    slab, stone, stone_as, turns, upright,
};
use super::parts::{BARK, SAGE, strewn};
use super::{STEEL, WOOD, at};
use crate::solid::{Color, Solid, round, shade};
use ow_math::Vec3;
use std::f32::consts::TAU;

/// Tomatoes in wire cages.
pub(crate) fn tomato_plants(it: &mut Solid, color: Color) {
    for (x, _, seed) in each(3, 1) {
        let foot = at(x * 0.6, 0.0, 0.0);
        for (up, wide) in [(0.3, 0.17), (0.65, 0.2), (1.0, 0.23)] {
            it.hoop(
                &round(foot + at(0.0, up, 0.0), Vec3::Y, (wide, wide), 10),
                0.006,
                4,
                STEEL,
            );
        }
        for (sin, cos, _) in turns(4) {
            rod(
                it,
                foot + at(sin * 0.15, 0.0, cos * 0.15),
                foot + at(sin * 0.24, 1.1, cos * 0.24),
                0.005,
                STEEL,
            );
        }
        rod(it, foot, foot + at(0.0, 1.05, 0.0), 0.012, LEAF);
        for step in 0..22_u8 {
            let (sin, cos) = (f32::from(step) * 2.4 + f32::from(seed)).sin_cos();
            let from = foot + at(0.0, 0.1 + 0.045 * f32::from(step), 0.0);
            leaf(
                it,
                from,
                from + at(sin * 0.25, 0.03, cos * 0.25),
                0.13,
                LEAF,
            );
            if step % 3 == 0 && step > 2 {
                let tone = if step > 15 { GREEN } else { color };
                orb(
                    it,
                    from + at(cos * 0.15, -0.05, -sin * 0.15),
                    cube(0.085),
                    6,
                    tone,
                );
            }
        }
    }
}

/// A patch of corn.
pub(crate) fn corn_rows(it: &mut Solid, color: Color) {
    for (x, z, number) in each(4, 3) {
        let foot = at(x * 0.38 + 0.05 * z, 0.0, z * 0.6);
        let high = 1.9 + 0.12 * f32::from(number % 4);
        rod(
            it,
            foot,
            foot + at(0.0, high, 0.0),
            0.018,
            [0.25, 0.38, 0.1, 1.0],
        );
        for step in 0..8_u8 {
            let (sin, cos) = (f32::from(step) * 2.7 + f32::from(number)).sin_cos();
            let from = foot + at(0.0, 0.25 + 0.19 * f32::from(step), 0.0);
            let bend = from + at(sin * 0.28, 0.22, cos * 0.28);
            leaf(it, from, bend, 0.08, color);
            leaf(
                it,
                bend,
                bend + at(sin * 0.28, -0.24, cos * 0.28),
                0.07,
                shade(color, 1.2),
            );
        }
        it.turned(
            (foot + at(0.03, 1.0, 0.0), at(0.35, 1.0, 0.0)),
            &[(0.0, 0.025), (0.08, 0.04), (0.24, 0.015)],
            8,
            [0.35, 0.45, 0.12, 1.0],
        );
        for (sin, cos, _) in turns(4) {
            it.bar(
                foot + at(0.0, high, 0.0),
                foot + at(sin * 0.1, high + 0.2, cos * 0.1),
                0.006,
                4,
                [0.6, 0.45, 0.15, 1.0],
            );
        }
    }
}

/// A row of grape vines.
pub(crate) fn grape_vines(it: &mut Solid, color: Color) {
    for x in [-1.1, 0.0, 1.1] {
        slab(it, at(x, 0.75, 0.0), at(0.08, 1.5, 0.08), WOOD);
    }
    for up in [0.75, 1.1, 1.45] {
        rod(it, at(-1.1, up, 0.0), at(1.1, up, 0.0), 0.004, STEEL);
    }
    for x in [-0.55, 0.55] {
        it.pipe(
            &[
                at(x, 0.0, 0.0),
                at(x + 0.05, 0.4, 0.03),
                at(x - 0.02, 0.75, 0.0),
            ],
            0.04,
            7,
            BARK,
        );
        it.pipe(
            &[
                at(x - 0.5, 0.8, 0.0),
                at(x, 0.76, 0.0),
                at(x + 0.5, 0.8, 0.0),
            ],
            0.02,
            6,
            BARK,
        );
    }
    for number in 0..90_u8 {
        let (a, b) = strewn(number);
        let from = at(a * 2.1 - 1.05, 0.8 + b * 0.75, 0.0);
        let (sin, cos) = (f32::from(number) * 2.4).sin_cos();
        leaf(
            it,
            from,
            from + at(sin * 0.13, -0.08, cos * 0.2),
            0.17,
            LEAF,
        );
    }
    for (x, _, number) in each(8, 1) {
        let top = at(x * 0.26, 0.76, if number % 2 == 0 { -0.1 } else { 0.1 });
        for step in 0..12_u8 {
            let (sin, cos) = (f32::from(step) * 2.4).sin_cos();
            let share = f32::from(step) / 12.0;
            let out = 0.04 * (1.0 - share);
            orb(
                it,
                top + at(sin * out, -0.17 * share, cos * out),
                cube(0.036),
                4,
                color,
            );
        }
    }
    settle(it);
}

/// Pumpkins on their vines.
pub(crate) fn pumpkin_patch(it: &mut Solid, color: Color) {
    for (x, z, size, seed) in [
        (-0.55, 0.05, 0.46, 0_u8),
        (0.15, -0.38, 0.34, 1),
        (0.6, 0.3, 0.4, 2),
    ] {
        for (sin, cos, number) in turns(9) {
            orb(
                it,
                at(x + sin * size * 0.22, size * 0.37, z + cos * size * 0.22),
                at(size * 0.62, size * 0.74, size * 0.62),
                8,
                shade(color, 0.92 + 0.08 * f32::from((number + seed) % 2)),
            );
        }
        it.pipe(
            &[
                at(x, size * 0.6, z),
                at(x, size * 0.84, z),
                at(x + 0.05, size * 0.95, z),
            ],
            0.022,
            6,
            LEAF,
        );
    }
    it.pipe(
        &[
            at(-0.8, 0.03, -0.3),
            at(-0.35, 0.05, -0.25),
            at(0.0, 0.03, 0.15),
            at(0.5, 0.04, 0.0),
            at(0.85, 0.03, 0.1),
        ],
        0.012,
        5,
        LEAF,
    );
    for number in 0..17_u8 {
        let (a, b) = strewn(number);
        let top = at(
            a * 1.7 - 0.85,
            0.2 + 0.08 * f32::from(number % 3),
            b * 1.2 - 0.6,
        );
        rod(it, at(top.x, 0.0, top.z), top, 0.007, LEAF);
        let (sin, cos) = (f32::from(number) * 2.4).sin_cos();
        for turn in [-1.0_f32, 0.0, 1.0] {
            leaf(
                it,
                top,
                top + at(sin + turn * cos, -0.1, cos - turn * sin) * 0.17,
                0.16,
                LEAF,
            );
        }
    }
}

/// Rows of lettuce.
pub(crate) fn lettuce_rows(it: &mut Solid, color: Color) {
    for z in [-0.4, 0.0, 0.4] {
        it.turned(
            (at(-0.95, 0.0, z), Vec3::X),
            &[(0.0, 0.1), (1.9, 0.1)],
            8,
            EARTH,
        );
    }
    for (x, z, number) in each(6, 3) {
        let foot = at(x * 0.31, 0.09, z * 0.4);
        let tone = if number / 6 == 1 {
            [0.3, 0.06, 0.08, 1.0]
        } else {
            color
        };
        for (count, out, high) in [(7_u8, 0.13, 0.07), (5, 0.08, 0.11)] {
            for (sin, cos, _) in turns(count) {
                leaf(it, foot, foot + at(sin * out, high, cos * out), 0.12, tone);
            }
        }
        orb(
            it,
            foot + at(0.0, 0.05, 0.0),
            cube(0.09),
            6,
            shade(tone, 1.2),
        );
    }
    settle(it);
}

/// A spiral bed of herbs.
pub(crate) fn herb_spiral(it: &mut Solid, color: Color) {
    for step in 0..30_u8 {
        let share = f32::from(step) / 30.0;
        let (sin, cos) = (share * TAU * 1.9).sin_cos();
        let out = 0.85 * (1.0 - share * 0.8);
        let high = 0.15 + share * 0.6;
        stone_as(
            it,
            at(sin * out, high * 0.5, cos * out),
            at(0.3, high, 0.26),
            (step, 7, 0.14),
            shade(color, 0.9 + 0.05 * f32::from(step % 4)),
        );
    }
    for step in 0..14_u8 {
        let share = f32::from(step) / 14.0;
        let (sin, cos) = (share * TAU * 1.75 + 0.3).sin_cos();
        let out = 0.66 * (1.0 - share * 0.9);
        let foot = at(sin * out, 0.08 + share * 0.6, cos * out);
        orb(it, foot, at(0.34, 0.14, 0.34), 7, EARTH);
        let tone =
            [LEAF, SAGE, [0.2, 0.45, 0.08, 1.0], [0.14, 0.1, 0.16, 1.0]][usize::from(step % 4)];
        blades(it, foot + at(0.0, 0.04, 0.0), 14, (0.14, 0.18), 0.04, tone);
    }
    settle(it);
}

/// Strawberries in stacked pots.
pub(crate) fn strawberry_tower(it: &mut Solid, color: Color) {
    for row in 0..4_u8 {
        let (up, wide) = (f32::from(row) * 0.3, 0.3 - f32::from(row) * 0.03);
        pot(it, at(0.0, up, 0.0), (wide, 0.3), color);
        for (sin, cos, number) in turns(6) {
            let from = at(sin * wide * 0.85, up + 0.28, cos * wide * 0.85);
            for turn in [-0.7_f32, 0.0, 0.7] {
                leaf(
                    it,
                    from,
                    from + at((sin + turn * cos) * 0.13, 0.05, (cos - turn * sin) * 0.13),
                    0.09,
                    LEAF,
                );
            }
            if (number + row) % 2 == 0 {
                let tip = from + at(sin * 0.1, -0.08, cos * 0.1);
                rod(it, from, tip, 0.003, LEAF);
                it.turned(
                    (tip, -Vec3::Y),
                    &[(0.0, 0.01), (0.012, 0.025), (0.05, 0.004)],
                    7,
                    RED,
                );
            }
        }
    }
}

/// Beans on poles.
pub(crate) fn bean_poles(it: &mut Solid, color: Color) {
    for (sin, cos, number) in turns(6) {
        let (foot, tip) = (
            at(sin * 0.5, 0.0, cos * 0.5),
            at(-sin * 0.05, 2.1, -cos * 0.05),
        );
        rod(it, foot, tip, 0.014, WOOD);
        let path: Vec<Vec3> = (0..14_u8)
            .map(|step| {
                let share = f32::from(step) / 14.0;
                let (s, c) = (f32::from(step) * 1.5).sin_cos();
                foot + (tip - foot) * share + at(s * 0.035, 0.0, c * 0.035)
            })
            .collect();
        it.pipe(&path, 0.007, 4, LEAF);
        for (step, place) in path.iter().enumerate().skip(1) {
            let (s, c) = (step as f32 * 2.4 + f32::from(number)).sin_cos();
            leaf(
                it,
                *place,
                *place + at(s * 0.16, -0.02, c * 0.16),
                0.13,
                color,
            );
            if step % 4 == 2 {
                it.bar(
                    *place,
                    *place + at(c * 0.06, -0.18, -s * 0.06),
                    0.009,
                    5,
                    [0.25, 0.45, 0.1, 1.0],
                );
            }
        }
    }
    ring(it, at(0.0, 1.9, 0.0), Vec3::Y, 0.06, 0.01, CREAM);
}

/// Potatoes grown in a sack.
pub(crate) fn potato_sack(it: &mut Solid, color: Color) {
    upright(
        it,
        Vec3::ZERO,
        &[
            (0.0, 0.24),
            (0.06, 0.28),
            (0.4, 0.27),
            (0.46, 0.31),
            (0.5, 0.3),
            (0.46, 0.25),
        ],
        14,
        color,
    );
    drum(it, at(0.0, 0.4, 0.0), (0.25, 0.05), EARTH);
    for number in 0..26_u8 {
        let (sin, cos) = (f32::from(number) * 2.4).sin_cos();
        let out = 0.28 * (f32::from(number) / 26.0).sqrt();
        let top = at(sin * out, 0.85 - out * 0.8, cos * out);
        rod(
            it,
            at(sin * out * 0.5, 0.44, cos * out * 0.5),
            top,
            0.007,
            LEAF,
        );
        leaf(it, top, top + at(sin * 0.13, -0.03, cos * 0.13), 0.1, LEAF);
        leaf(it, top, top + at(cos * 0.1, 0.02, -sin * 0.1), 0.08, LEAF);
    }
    for (x, z, number) in [(0.34, -0.2, 1_u8), (0.22, -0.34, 2), (0.42, -0.06, 3)] {
        stone(
            it,
            at(x, 0.05, z),
            at(0.13, 0.1, 0.1),
            number,
            [0.5, 0.33, 0.16, 1.0],
        );
    }
    settle(it);
}
