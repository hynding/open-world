//! Decorations of autumn and its scary night.

use super::bits::{
    BRASS, CREAM, DARK, LEAF, ORANGE, RED, YELLOW, blades, cube, each, leaf, orb, ring, rod,
    settle, slab, thick_leaf, turned, turns, two_sided, upright,
};
use super::parts::{PINK, VIOLET, drawn, frame, words};
use super::{WHITE, WOOD, at};
use crate::glow::{BREW, GLOW};
use crate::solid::{Color, Solid, shade};
use ow_math::Vec3;
use std::f32::consts::{PI, TAU};

/// A pumpkin with a face cut in it.
pub(crate) fn carved_pumpkin(it: &mut Solid, color: Color) {
    for (sin, cos, number) in turns(9) {
        orb(
            it,
            at(sin * 0.11, 0.2, cos * 0.11),
            at(0.27, 0.4, 0.27),
            10,
            shade(color, 0.92 + 0.08 * f32::from(number % 2)),
        );
    }
    it.pipe(
        &[at(0.0, 0.36, 0.0), at(0.01, 0.45, 0.0), at(0.05, 0.5, 0.01)],
        0.024,
        7,
        LEAF,
    );
    let heart = at(0.0, 0.2, 0.3);
    for side in [-1.0_f32, 1.0] {
        it.face_from(
            heart,
            &[
                at(side * 0.03, 0.24, -0.25),
                at(side * 0.12, 0.24, -0.235),
                at(side * 0.08, 0.32, -0.235),
            ],
            GLOW,
        );
    }
    it.face_from(
        heart,
        &[
            at(-0.02, 0.19, -0.256),
            at(0.02, 0.19, -0.256),
            at(0.0, 0.225, -0.256),
        ],
        GLOW,
    );
    for (a, b) in [
        ((-0.13, 0.15), (-0.07, 0.11)),
        ((-0.07, 0.11), (0.0, 0.1)),
        ((0.0, 0.1), (0.07, 0.11)),
        ((0.07, 0.11), (0.13, 0.15)),
    ] {
        let deep = |x: f32| -0.256 + x.abs() * 0.2;
        it.face_from(
            heart,
            &[
                at(a.0, a.1, deep(a.0)),
                at(b.0, b.1, deep(b.0)),
                at(b.0 * 0.95, b.1 + 0.05, deep(b.0)),
                at(a.0 * 0.95, a.1 + 0.05, deep(a.0)),
            ],
            GLOW,
        );
    }
    settle(it);
}

/// A ghost of cloth on a stake.
pub(crate) fn cloth_ghost(it: &mut Solid, color: Color) {
    rod(it, Vec3::ZERO, at(0.0, 1.5, 0.0), 0.015, WOOD);
    orb(it, at(0.0, 1.5, 0.0), cube(0.34), 14, color);
    for (sin, cos, number) in turns(14) {
        let (next_sin, next_cos) = ((f32::from(number) + 1.0) / 14.0 * TAU).sin_cos();
        let next_cos = -next_cos;
        let foot = |sin: f32, cos: f32, number: u8| {
            let wide = if number.is_multiple_of(2) { 0.55 } else { 0.42 };
            at(sin * wide, 0.28 + 0.14 * f32::from(number % 3), cos * wide)
        };
        let (a, b) = (
            at(sin * 0.16, 1.45, cos * 0.16),
            at(next_sin * 0.16, 1.45, next_cos * 0.16),
        );
        let (c, d) = (
            foot(next_sin, next_cos, (number + 1) % 14),
            foot(sin, cos, number),
        );
        two_sided(it, &[a, b, c], color);
        two_sided(it, &[a, c, d], shade(color, 0.92));
    }
    for side in [-1.0_f32, 1.0] {
        orb(
            it,
            at(side * 0.06, 1.53, -0.155),
            at(0.06, 0.09, 0.03),
            8,
            DARK,
        );
        thick_leaf(
            it,
            at(side * 0.14, 1.3, 0.0),
            at(side * 0.62, 1.12, -0.2),
            0.22,
            color,
        );
    }
    orb(it, at(0.0, 1.43, -0.155), at(0.05, 0.07, 0.03), 8, DARK);
}

/// Two gravestones for decoration.
pub(crate) fn toy_gravestones(it: &mut Solid, color: Color) {
    for (x, turn, high, lean) in [
        (-0.42_f32, 0.15_f32, 0.8, 0.05_f32),
        (0.42, -0.2, 0.62, -0.09),
    ] {
        turned(it, at(x, 0.0, 0.0), (Vec3::Y, turn), |it| {
            turned(it, Vec3::ZERO, (Vec3::Z, lean), |it| {
                let mut outline = vec![(-0.27, 0.0), (0.27, 0.0)];
                for step in 0..9_u8 {
                    let (sin, cos) = (f32::from(step) / 8.0 * PI).sin_cos();
                    outline.push((cos * 0.27, high - 0.2 + sin * 0.2));
                }
                it.plate(Vec3::ZERO, &outline, 0.12, (color, shade(color, 0.8)));
                words(
                    it,
                    at(0.0, high * 0.68, -0.063),
                    0.15,
                    if x < 0.0 { "R-I-P" } else { "BOO" },
                    DARK,
                );
                drawn(
                    it,
                    at(0.0, high * 0.35, -0.063),
                    &[(-0.1, 0.06), (0.02, 0.0), (-0.03, -0.08), (0.05, -0.14)],
                    0.012,
                    DARK,
                );
            });
        });
        for side in [-0.2, 0.0, 0.2] {
            blades(it, at(x + side, 0.0, -0.1), 5, (0.05, 0.16), 0.02, LEAF);
        }
    }
    settle(it);
}

/// A cauldron that bubbles green.
pub(crate) fn bubbling_cauldron(it: &mut Solid, color: Color) {
    for (sin, cos, _) in turns(3) {
        rod(
            it,
            at(sin * 0.25, 0.2, cos * 0.25),
            at(sin * 0.34, 0.0, cos * 0.34),
            0.035,
            color,
        );
    }
    upright(
        it,
        at(0.0, 0.1, 0.0),
        &[
            (0.0, 0.1),
            (0.06, 0.28),
            (0.2, 0.39),
            (0.35, 0.4),
            (0.48, 0.32),
            (0.52, 0.37),
            (0.56, 0.37),
            (0.56, 0.31),
            (0.5, 0.3),
        ],
        20,
        color,
    );
    let brew = BREW;
    it.turned(
        (at(0.0, 0.6, 0.0), Vec3::Y),
        &[(0.0, 0.3), (0.03, 0.3)],
        18,
        brew,
    );
    for (x, z, size) in [
        (0.0, 0.0, 0.16),
        (0.14, 0.08, 0.1),
        (-0.13, 0.1, 0.12),
        (-0.05, -0.17, 0.11),
        (0.15, -0.11, 0.08),
        (0.05, 0.2, 0.07),
    ] {
        orb(it, at(x, 0.64, z), cube(size), 8, brew);
    }
    for side in [-1.0, 1.0] {
        ring(it, at(side * 0.42, 0.42, 0.0), Vec3::Z, 0.065, 0.013, color);
    }
    for turn in 0..6_u8 {
        let (sin, cos) = (f32::from(turn) * 1.047).sin_cos();
        rod(
            it,
            at(sin * 0.08, 0.02, cos * 0.08),
            at(sin * 0.5, 0.05, cos * 0.5),
            0.035,
            WOOD,
        );
    }
    settle(it);
}

/// A giant spider of fur.
pub(crate) fn giant_spider(it: &mut Solid, color: Color) {
    orb(it, at(0.0, 0.52, 0.32), at(0.62, 0.52, 0.72), 14, color);
    orb(
        it,
        at(0.0, 0.46, -0.18),
        at(0.38, 0.32, 0.42),
        12,
        shade(color, 1.5),
    );
    for side in [-1.0_f32, 1.0] {
        for (number, (out, along)) in [(0.95, -0.85), (1.15, -0.35), (1.15, 0.3), (0.95, 0.95)]
            .into_iter()
            .enumerate()
        {
            let root = at(side * 0.15, 0.45, -0.28 + 0.09 * number as f32);
            it.pipe(
                &[
                    root,
                    at(side * out * 0.5, 0.95, along * 0.5 - 0.1),
                    at(side * out, 0.0, along),
                ],
                0.032,
                6,
                color,
            );
        }
        for (x, y) in [(0.05, 0.52), (0.1, 0.48), (0.04, 0.46)] {
            orb(it, at(side * x, y, -0.375 + x * 0.3), cube(0.05), 6, RED);
        }
        it.turned(
            (at(side * 0.06, 0.38, -0.35), at(0.0, -0.9, -0.4)),
            &[(0.0, 0.025), (0.13, 0.003)],
            6,
            CREAM,
        );
    }
    for (x, z) in [
        (-0.1, 0.2),
        (0.1, 0.2),
        (0.0, 0.38),
        (-0.08, 0.5),
        (0.08, 0.5),
    ] {
        orb(it, at(x, 0.755, z), at(0.1, 0.03, 0.12), 6, ORANGE);
    }
    settle(it);
}

/// Dry corn stalks with pumpkins.
pub(crate) fn corn_and_pumpkins(it: &mut Solid, color: Color) {
    for (sin, cos, number) in turns(11) {
        let foot = at(sin * 0.2, 0.0, cos * 0.2);
        let top = at(sin * 0.3, 1.9 + 0.12 * f32::from(number % 4), cos * 0.3);
        rod(
            it,
            foot,
            top,
            0.016,
            shade(color, 0.9 + 0.1 * f32::from(number % 3)),
        );
        for step in 0..4_u8 {
            let from = foot + (top - foot) * (0.3 + 0.2 * f32::from(step));
            let (a, b) = (f32::from(step) * 2.2 + f32::from(number)).sin_cos();
            leaf(
                it,
                from,
                from + at(a * 0.3, 0.06 - 0.1 * f32::from(step % 2), b * 0.3),
                0.07,
                color,
            );
        }
    }
    it.turned(
        (at(0.0, 0.95, 0.0), Vec3::Y),
        &[(0.0, 0.29), (0.1, 0.29)],
        14,
        RED,
    );
    for (x, z, size) in [(-0.45, -0.35, 0.36), (0.05, -0.5, 0.42), (0.48, -0.3, 0.3)] {
        for (sin, cos, _) in turns(7) {
            orb(
                it,
                at(x + sin * size * 0.22, size * 0.4, z + cos * size * 0.22),
                at(size * 0.6, size * 0.8, size * 0.6),
                7,
                ORANGE,
            );
        }
        rod(
            it,
            at(x, size * 0.7, z),
            at(x + 0.03, size * 1.0, z),
            0.018,
            LEAF,
        );
    }
    settle(it);
}

/// An altar with candles and marigolds.
pub(crate) fn remembrance_altar(it: &mut Solid, color: Color) {
    for (row, (wide, deep, up)) in [(1.8, 1.2, 0.32), (1.5, 0.8, 0.64), (1.2, 0.4, 0.96)]
        .into_iter()
        .enumerate()
    {
        let back = 0.6 - deep * 0.5;
        it.bevelled(
            at(0.0, up * 0.5, back),
            at(wide, up, deep),
            0.01,
            [color, ORANGE, VIOLET][row],
        );
        for (x, _, number) in each(9, 1) {
            let tone = if number % 2 == 0 { YELLOW } else { PINK };
            let place = at(x * wide / 9.0, up - 0.001, back - deep * 0.5 - 0.006);
            two_sided(
                it,
                &[
                    place + at(-wide / 20.0, 0.0, 0.0),
                    place + at(wide / 20.0, 0.0, 0.0),
                    place + at(0.0, -0.14, 0.0),
                ],
                tone,
            );
        }
        for (x, _, number) in each(7, 1) {
            let foot = at(x * wide / 7.4, up, back - deep * 0.5 + 0.1);
            if number % 2 == 0 {
                rod(it, foot, foot + Vec3::Y * 0.12, 0.028, WHITE);
                it.turned(
                    (foot + Vec3::Y * 0.12, Vec3::Y),
                    &[(0.0, 0.005), (0.02, 0.014), (0.06, 0.002)],
                    6,
                    GLOW,
                );
            } else {
                orb(
                    it,
                    foot + at(0.0, 0.04, 0.0),
                    at(0.14, 0.1, 0.14),
                    6,
                    [0.9, 0.4, 0.01, 1.0],
                );
            }
        }
    }
    for side in [-1.0_f32, 1.0] {
        frame(
            it,
            at(side * 0.3, 1.14, 0.45),
            (0.28, 0.34),
            (0.035, 0.03),
            BRASS,
        );
        it.block(at(side * 0.3, 1.14, 0.455), at(0.24, 0.3, 0.015), CREAM);
        orb(it, at(side * 0.3, 1.17, 0.44), at(0.1, 0.13, 0.02), 8, DARK);
    }
    for step in 0..17_u8 {
        let (sin, cos) = (f32::from(step) / 16.0 * PI).sin_cos();
        orb(
            it,
            at(-cos * 0.88, 0.95 + sin * 0.95, 0.5),
            cube(0.16),
            5,
            if step % 3 == 0 { YELLOW } else { ORANGE },
        );
    }
    for x in [-0.88, 0.88] {
        rod(it, at(x, 0.0, 0.5), at(x, 0.95, 0.5), 0.02, WOOD);
    }
    settle(it);
}

/// A crooked sign that says beware.
pub(crate) fn haunted_sign(it: &mut Solid, color: Color) {
    turned(it, Vec3::ZERO, (Vec3::Z, 0.08), |it| {
        slab(it, at(0.0, 0.65, 0.03), at(0.1, 1.3, 0.08), color);
        turned(it, at(0.0, 1.05, -0.03), (Vec3::Z, -0.16), |it| {
            it.plate(
                Vec3::ZERO,
                &[
                    (-0.5, -0.13),
                    (0.42, -0.14),
                    (0.56, -0.02),
                    (0.45, 0.13),
                    (-0.48, 0.14),
                    (-0.42, 0.02),
                ],
                0.035,
                (shade(color, 1.5), color),
            );
            words(
                it,
                at(-0.03, 0.0, -0.019),
                0.17,
                "BEWARE",
                [0.35, 0.9, 0.1, 1.0],
            );
        });
        turned(it, at(0.0, 0.7, -0.03), (Vec3::Z, 0.1), |it| {
            it.plate(
                Vec3::ZERO,
                &[
                    (-0.55, 0.0),
                    (-0.4, -0.12),
                    (0.36, -0.11),
                    (0.34, 0.11),
                    (-0.4, 0.12),
                ],
                0.035,
                (shade(color, 1.3), color),
            );
            words(it, at(0.0, 0.0, -0.019), 0.13, "KEEP OUT", ORANGE);
        });
    });
    settle(it);
}
