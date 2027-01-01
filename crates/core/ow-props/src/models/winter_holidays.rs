//! Decorations of the winter holidays.

use super::bits::{
    BLUE, BRASS, CREAM, DARK, GREEN, ORANGE, RED, YELLOW, cube, cushion, drum, label, orb, ring,
    rod, settle, slab, stone_as, thick_leaf, turned, turns, two_sided, upright,
};
use super::parts::{BARK, VIOLET, star};
use super::{WHITE, at};
use crate::glow::GLOW;
use crate::solid::{Color, Solid, shade};
use ow_math::Vec3;
use std::f32::consts::{FRAC_PI_2, PI};

/// A Christmas tree with lights.
pub(crate) fn christmas_tree(it: &mut Solid, color: Color) {
    upright(
        it,
        Vec3::ZERO,
        &[(0.0, 0.32), (0.06, 0.32), (0.1, 0.1), (0.5, 0.07)],
        12,
        RED,
    );
    for (row, (up, wide)) in [
        (0.35, 1.0),
        (0.8, 0.85),
        (1.22, 0.69),
        (1.6, 0.52),
        (1.93, 0.35),
    ]
    .into_iter()
    .enumerate()
    {
        for (sin, cos, number) in turns(13) {
            let lean = row as f32 * 0.4 + 0.1 * f32::from(number % 3);
            let (sin, cos) = (
                sin * lean.cos() + cos * lean.sin(),
                cos * lean.cos() - sin * lean.sin(),
            );
            let tip = at(sin * wide, up, cos * wide);
            let top = at(sin * 0.05, up + 0.62, cos * 0.05);
            let aside = at(cos, 0.0, -sin) * (wide * 0.3);
            let inner = tip * 0.55 + at(0.0, up * 0.45 + 0.2, 0.0);
            two_sided(
                it,
                &[top, inner - aside, tip],
                shade(color, 0.9 + 0.12 * f32::from(number % 3)),
            );
            two_sided(it, &[top, tip, inner + aside], shade(color, 1.1));
            if number % 2 == 0 {
                orb(
                    it,
                    tip + at(0.0, -0.02, 0.0),
                    cube(0.07),
                    5,
                    [RED, BRASS, BLUE][usize::from(number / 2 % 3)],
                );
            } else {
                orb(
                    it,
                    tip * 0.8 + at(0.0, up * 0.2 + 0.12, 0.0),
                    cube(0.045),
                    4,
                    GLOW,
                );
            }
        }
    }
    it.turned(
        (at(0.0, 0.4, 0.0), Vec3::Y),
        &[(0.0, 0.5), (2.0, 0.03)],
        9,
        shade(color, 0.5),
    );
    for side in [0.0_f32, PI] {
        turned(it, at(0.0, 2.62, 0.0), (Vec3::Y, side), |it| {
            star(it, Vec3::ZERO, 0.14, GLOW)
        });
    }
}

/// A pile of wrapped gifts.
pub(crate) fn pile_of_gifts(it: &mut Solid, color: Color) {
    for (x, y, z, size, turn, tone, band) in [
        (-0.3, 0.0, 0.0, at(0.5, 0.34, 0.42), 0.2_f32, color, CREAM),
        (
            0.28,
            0.0,
            0.05,
            at(0.4, 0.42, 0.4),
            -0.15,
            [0.03, 0.25, 0.1, 1.0],
            BRASS,
        ),
        (-0.25, 0.34, 0.02, at(0.34, 0.22, 0.3), -0.3, BLUE, WHITE),
        (0.02, 0.0, -0.4, at(0.3, 0.2, 0.26), 0.5, VIOLET, BRASS),
        (0.3, 0.42, 0.05, at(0.24, 0.2, 0.24), 0.4, CREAM, RED),
    ] {
        turned(it, at(x, y, z), (Vec3::Y, turn), |it| {
            it.bevelled(at(0.0, size.y * 0.5, 0.0), size, 0.008, tone);
            it.block(
                at(0.0, size.y * 0.5, 0.0),
                at(0.045, size.y + 0.008, size.z + 0.008),
                band,
            );
            it.block(
                at(0.0, size.y * 0.5, 0.0),
                at(size.x + 0.008, size.y + 0.008, 0.045),
                band,
            );
            for (sin, cos, _) in turns(4) {
                let from = at(0.0, size.y, 0.0);
                let out = at(sin, 0.0, cos);
                thick_leaf(it, from, from + out * 0.12 + Vec3::Y * 0.06, 0.07, band);
            }
        });
    }
    settle(it);
}

/// A snowman with a hat and scarf.
pub(crate) fn snowman(it: &mut Solid, color: Color) {
    for (up, size) in [(0.36, 0.84), (0.95, 0.62), (1.42, 0.44)] {
        orb(it, at(0.0, up, 0.0), at(size, size * 0.94, size), 16, color);
    }
    it.turned(
        (at(0.0, 1.42, -0.2), -Vec3::Z),
        &[(0.0, 0.035), (0.2, 0.004)],
        9,
        ORANGE,
    );
    for (x, up, z) in [
        (-0.08, 1.5, -0.195),
        (0.08, 1.5, -0.195),
        (0.0, 1.05, -0.3),
        (0.0, 0.9, -0.312),
        (0.0, 0.76, -0.28),
    ] {
        orb(it, at(x, up, z), cube(0.045), 7, DARK);
    }
    for (x, y) in [
        (-0.09, 1.33),
        (-0.05, 1.3),
        (0.0, 1.29),
        (0.05, 1.3),
        (0.09, 1.33),
    ] {
        orb(it, at(x, y, -0.185), cube(0.025), 5, DARK);
    }
    ring(it, at(0.0, 1.22, 0.0), Vec3::Y, 0.17, 0.055, RED);
    it.bevelled(at(0.13, 1.05, -0.27), at(0.11, 0.36, 0.05), 0.015, RED);
    upright(
        it,
        at(0.0, 1.6, 0.0),
        &[(0.0, 0.27), (0.025, 0.27), (0.026, 0.17), (0.3, 0.18)],
        16,
        DARK,
    );
    drum(it, at(0.0, 1.63, 0.0), (0.178, 0.06), RED);
    for side in [-1.0_f32, 1.0] {
        let hand = at(side * 0.78, 1.3, -0.1);
        rod(it, at(side * 0.25, 1.02, 0.0), hand, 0.016, BARK);
        for (x, y) in [(0.1, 0.1), (0.13, 0.0), (0.02, 0.13)] {
            rod(it, hand, hand + at(side * x, y, 0.0), 0.009, BARK);
        }
    }
    settle(it);
}

/// Two large striped canes of candy.
pub(crate) fn candy_canes(it: &mut Solid, color: Color) {
    for side in [-1.0_f32, 1.0] {
        let place = |step: f32| {
            if step < 9.0 {
                at(side * 0.06, step * 0.12, 0.0)
            } else {
                let (sin, cos) = ((step - 9.0) * 0.45).sin_cos();
                at(side * (0.06 + 0.2 * (1.0 - cos)), 1.08 + 0.2 * sin, 0.0)
            }
        };
        for step in 0..17_u8 {
            let (a, b) = (place(f32::from(step)), place(f32::from(step) + 1.0));
            it.bar(
                a,
                b + (b - a) * 0.08,
                0.05,
                9,
                if step % 2 == 0 { color } else { WHITE },
            );
        }
    }
    for side in [-1.0_f32, 1.0] {
        thick_leaf(
            it,
            at(0.0, 0.62, -0.06),
            at(side * 0.25, 0.72, -0.1),
            0.15,
            GREEN,
        );
        thick_leaf(
            it,
            at(0.0, 0.62, -0.06),
            at(side * 0.14, 0.36, -0.08),
            0.1,
            GREEN,
        );
    }
    orb(it, at(0.0, 0.62, -0.08), cube(0.09), 9, GREEN);
    settle(it);
}

/// A large lamp with nine lights.
pub(crate) fn hanukkah_lamp(it: &mut Solid, color: Color) {
    upright(
        it,
        Vec3::ZERO,
        &[(0.0, 0.3), (0.04, 0.3), (0.1, 0.12), (0.2, 0.05)],
        16,
        color,
    );
    rod(it, at(0.0, 0.15, 0.0), at(0.0, 1.45, 0.0), 0.03, color);
    for number in 1..5_u8 {
        let out = 0.2 * f32::from(number);
        for side in [-1.0_f32, 1.0] {
            let path: Vec<Vec3> = (0..8_u8)
                .map(|step| {
                    let (sin, cos) = (f32::from(step) / 7.0 * FRAC_PI_2).sin_cos();
                    at(side * out * sin, 1.25 - out * cos, 0.0)
                })
                .collect();
            it.pipe(&path, 0.02, 6, color);
        }
    }
    for number in 0..9_u8 {
        let x = (f32::from(number) - 4.0) * 0.2;
        let foot = at(x, if number == 4 { 1.45 } else { 1.25 }, 0.0);
        upright(
            it,
            foot,
            &[(0.0, 0.03), (0.04, 0.05), (0.05, 0.05)],
            10,
            color,
        );
        drum(it, foot + Vec3::Y * 0.05, (0.018, 0.14), WHITE);
        it.turned(
            (foot + Vec3::Y * 0.19, Vec3::Y),
            &[(0.0, 0.006), (0.025, 0.02), (0.08, 0.002)],
            7,
            GLOW,
        );
    }
}

/// A red sleigh full of gifts.
pub(crate) fn red_sleigh(it: &mut Solid, color: Color) {
    for x in [-0.42, 0.42] {
        it.pipe(
            &[
                at(x, 0.04, 0.9),
                at(x, 0.03, 0.0),
                at(x, 0.04, -0.9),
                at(x, 0.16, -1.15),
                at(x, 0.38, -1.22),
                at(x, 0.5, -1.1),
                at(x, 0.45, -1.0),
            ],
            0.022,
            7,
            BRASS,
        );
        for z in [-0.5, 0.45] {
            rod(it, at(x, 0.04, z), at(x * 0.9, 0.36, z), 0.018, BRASS);
        }
    }
    slab(it, at(0.0, 0.36, 0.0), at(0.84, 0.06, 1.6), color);
    let side = [
        (-0.85, 0.36),
        (0.75, 0.36),
        (1.0, 0.85),
        (0.9, 0.98),
        (0.55, 0.62),
        (-0.2, 0.55),
        (-0.6, 0.85),
        (-0.95, 1.15),
        (-1.05, 0.95),
    ];
    for x in [-0.44, 0.44] {
        turned(it, at(x, 0.0, 0.0), (Vec3::Y, FRAC_PI_2), |it| {
            it.plate(Vec3::ZERO, &side, 0.04, (color, BRASS))
        });
    }
    slab(it, at(0.0, 0.75, 0.82), at(0.84, 0.74, 0.05), color);
    slab(it, at(0.0, 0.6, -0.84), at(0.84, 0.5, 0.05), color);
    cushion(it, at(0.0, 0.55, -0.3), at(0.78, 0.14, 0.36), GREEN);
    stone_as(
        it,
        at(0.0, 0.75, 0.4),
        at(0.75, 0.75, 0.7),
        (3, 10, 0.1),
        [0.3, 0.12, 0.05, 1.0],
    );
    for (x, y, z, tone) in [
        (-0.22, 1.1, 0.35, BLUE),
        (0.1, 1.15, 0.45, GREEN),
        (0.24, 1.02, 0.25, YELLOW),
    ] {
        turned(it, at(x, y, z), (at(0.3, 1.0, 0.2), x * 3.0), |it| {
            it.bevelled(Vec3::ZERO, cube(0.24), 0.01, tone);
            it.block(Vec3::ZERO, at(0.04, 0.248, 0.248), WHITE);
            it.block(Vec3::ZERO, at(0.248, 0.248, 0.04), WHITE);
        });
    }
    settle(it);
}

/// A reindeer made of lights.
pub(crate) fn wire_reindeer(it: &mut Solid, color: Color) {
    let back = [at(0.0, 0.8, 0.42), at(0.0, 0.86, 0.1), at(0.0, 0.82, -0.3)];
    it.pipe(&back, 0.016, 5, color);
    let neck = at(0.0, 1.2, -0.52);
    for x in [-0.12_f32, 0.12] {
        it.pipe(
            &[at(x, 0.72, 0.42), at(x, 0.7, 0.0), at(x, 0.7, -0.32)],
            0.014,
            5,
            color,
        );
        it.pipe(
            &[at(x, 0.55, 0.38), at(x, 0.5, 0.0), at(x, 0.55, -0.3)],
            0.014,
            5,
            color,
        );
        for (z, lean) in [(0.38, 0.06), (-0.3, -0.06)] {
            it.pipe(
                &[at(x, 0.72, z), at(x, 0.4, z + lean), at(x, 0.0, z)],
                0.016,
                5,
                color,
            );
        }
        it.pipe(
            &[at(x, 0.7, -0.32), at(x * 0.5, 1.0, -0.46), neck],
            0.014,
            5,
            color,
        );
        for z in [0.42, 0.2, 0.0, -0.2, -0.32] {
            it.pipe(
                &[
                    at(0.0, 0.84, z),
                    at(x, 0.7, z),
                    at(x, 0.53, z),
                    at(0.0, 0.46, z),
                ],
                0.01,
                4,
                color,
            );
        }
        it.pipe(
            &[
                neck,
                at(x * 0.4, 1.3, -0.66),
                at(x * 0.3, 1.2, -0.84),
                at(0.0, 1.12, -0.82),
            ],
            0.014,
            5,
            color,
        );
        it.pipe(
            &[
                neck + at(0.0, 0.1, 0.0),
                at(x * 1.6, 1.52, -0.46),
                at(x * 2.0, 1.75, -0.56),
            ],
            0.012,
            5,
            [0.9, 0.55, 0.2, 1.0],
        );
        rod(
            it,
            at(x * 1.5, 1.5, -0.46),
            at(x * 2.6, 1.58, -0.6),
            0.01,
            [0.9, 0.55, 0.2, 1.0],
        );
        rod(
            it,
            at(x * 1.8, 1.63, -0.51),
            at(x * 1.1, 1.78, -0.62),
            0.01,
            [0.9, 0.55, 0.2, 1.0],
        );
        rod(
            it,
            neck + at(0.0, 0.08, 0.0),
            at(x * 1.1, 1.34, -0.5),
            0.01,
            color,
        );
    }
    rod(it, at(0.0, 0.8, 0.42), at(0.0, 0.88, 0.52), 0.014, color);
    orb(it, at(0.0, 1.17, -0.85), cube(0.055), 7, RED);
    settle(it);
}

/// A tall wooden toy soldier.
pub(crate) fn toy_soldier(it: &mut Solid, color: Color) {
    it.bevelled(at(0.0, 0.06, 0.0), at(0.6, 0.12, 0.5), 0.02, GREEN);
    for x in [-0.11, 0.11] {
        slab(it, at(x, 0.18, -0.03), at(0.17, 0.12, 0.3), DARK);
        upright(
            it,
            at(x, 0.18, 0.0),
            &[(0.0, 0.095), (0.62, 0.1)],
            12,
            WHITE,
        );
        drum(it, at(x, 0.2, 0.0), (0.105, 0.22), DARK);
    }
    upright(
        it,
        at(0.0, 0.78, 0.0),
        &[
            (0.0, 0.24),
            (0.06, 0.24),
            (0.07, 0.2),
            (0.5, 0.25),
            (0.56, 0.14),
        ],
        16,
        color,
    );
    drum(it, at(0.0, 0.88, 0.0), (0.225, 0.05), BRASS);
    for side in [-1.0_f32, 1.0] {
        upright(
            it,
            at(side * 0.33, 0.82, 0.0),
            &[(0.0, 0.05), (0.1, 0.07), (0.42, 0.085), (0.48, 0.04)],
            10,
            color,
        );
        orb(it, at(side * 0.33, 0.8, 0.0), cube(0.12), 8, WHITE);
        it.turned(
            (at(side * 0.28, 1.3, 0.0), Vec3::Y),
            &[(0.0, 0.11), (0.04, 0.11)],
            12,
            BRASS,
        );
        for up in [1.0, 1.1, 1.2] {
            orb(it, at(side * 0.07, up, -0.235), cube(0.035), 6, BRASS);
        }
    }
    upright(
        it,
        at(0.0, 1.34, 0.0),
        &[(0.0, 0.1), (0.05, 0.14), (0.28, 0.14), (0.32, 0.1)],
        14,
        [0.72, 0.48, 0.34, 1.0],
    );
    for x in [-0.05, 0.05] {
        orb(it, at(x, 1.55, -0.135), cube(0.03), 6, DARK);
        thick_leaf(
            it,
            at(0.0, 1.47, -0.145),
            at(x * 2.2, 1.44, -0.14),
            0.04,
            DARK,
        );
    }
    label(it, (0.0, 1.41), -0.145, (0.09, 0.05), WHITE);
    it.bevelled(at(0.0, 1.35, -0.13), at(0.14, 0.09, 0.04), 0.01, WHITE);
    upright(
        it,
        at(0.0, 1.64, 0.0),
        &[
            (0.0, 0.17),
            (0.03, 0.17),
            (0.04, 0.155),
            (0.38, 0.17),
            (0.4, 0.12),
        ],
        16,
        DARK,
    );
    orb(it, at(0.0, 1.85, -0.165), at(0.09, 0.11, 0.03), 9, BRASS);
    upright(
        it,
        at(0.0, 2.03, -0.06),
        &[(0.0, 0.02), (0.1, 0.05), (0.22, 0.01)],
        8,
        RED,
    );
}
