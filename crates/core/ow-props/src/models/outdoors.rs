//! For children outside.

use super::bits::{
    BLUE, DARK, GREEN, LINEN, ORANGE, RED, SAND, YELLOW, corners, cube, drum, each, gable, gay,
    label, label_side, orb, ring, rod, settle, slab, stone_as, turned, turns, two_sided, upright,
    wheel,
};
use super::{IRON, RUBBER, STEEL, WHITE, WOOD, at};
use crate::solid::{Color, Solid, round, shade};
use ow_math::Vec3;
use std::f32::consts::{FRAC_PI_2, TAU};

/// A basketball hoop on wheels.
pub(crate) fn basketball_hoop(it: &mut Solid, color: Color) {
    it.bevelled(at(0.0, 0.1, 0.45), at(0.75, 0.2, 1.0), 0.05, DARK);
    for x in [-0.32, 0.32] {
        wheel(it, at(x, 0.08, -0.06), (0.08, 0.05), STEEL);
    }
    rod(it, at(0.0, 0.15, 0.45), at(0.0, 2.9, 0.3), 0.05, IRON);
    for y in [2.75, 3.15] {
        rod(it, at(0.0, y - 0.1, 0.32), at(0.0, y, -0.25), 0.025, IRON);
    }
    rod(it, at(-0.25, 0.2, 0.1), at(0.0, 0.9, 0.4), 0.02, IRON);
    rod(it, at(0.25, 0.2, 0.1), at(0.0, 0.9, 0.4), 0.02, IRON);
    slab(it, at(0.0, 3.2, -0.28), at(1.2, 0.8, 0.04), WHITE);
    for (y, wide) in [(3.05, 0.5), (3.38, 0.5)] {
        label(it, (0.0, y), -0.302, (wide, 0.04), color);
    }
    for x in [-0.23, 0.23] {
        label(it, (x, 3.215), -0.302, (0.04, 0.3), color);
    }
    ring(it, at(0.0, 3.05, -0.54), Vec3::Y, 0.23, 0.012, color);
    for (sin, cos, _) in turns(12) {
        it.bar(
            at(sin * 0.23, 3.04, -0.54 + cos * 0.23),
            at(
                sin * 0.13 + cos * 0.05,
                2.65,
                -0.54 + cos * 0.13 - sin * 0.05,
            ),
            0.005,
            3,
            WHITE,
        );
        it.bar(
            at(sin * 0.23, 3.04, -0.54 + cos * 0.23),
            at(
                sin * 0.13 - cos * 0.05,
                2.65,
                -0.54 + cos * 0.13 + sin * 0.05,
            ),
            0.005,
            3,
            WHITE,
        );
    }
    settle(it);
}

/// A trampoline with a net.
pub(crate) fn trampoline(it: &mut Solid, color: Color) {
    drum(it, at(0.0, 0.7, 0.0), (1.25, 0.02), DARK);
    it.hoop(
        &round(at(0.0, 0.7, 0.0), Vec3::Y, (1.4, 1.4), 24),
        0.03,
        6,
        STEEL,
    );
    for (sin, cos, number) in turns(24) {
        let (next_sin, next_cos) = (TAU * (f32::from(number) + 1.0) / 24.0).sin_cos();
        two_sided(
            it,
            &[
                at(sin * 1.24, 0.74, cos * 1.24),
                at(sin * 1.46, 0.74, cos * 1.46),
                at(next_sin * 1.46, 0.74, -next_cos * 1.46),
                at(next_sin * 1.24, 0.74, -next_cos * 1.24),
            ],
            color,
        );
        for lift in [0.0, 0.5, 1.0] {
            it.bar(
                at(sin * 1.42, 0.95 + lift * 1.5, cos * 1.42),
                at(next_sin * 1.42, 0.95 + lift * 1.5, -next_cos * 1.42),
                0.006,
                3,
                DARK,
            );
        }
        it.bar(
            at(sin * 1.42, 0.74, cos * 1.42),
            at(sin * 1.42, 2.45, cos * 1.42),
            0.004,
            3,
            DARK,
        );
    }
    for (sin, cos, number) in turns(6) {
        rod(
            it,
            at(sin * 1.44, 0.02, cos * 1.44),
            at(sin * 1.44, 2.5, cos * 1.44),
            0.028,
            if number % 2 == 0 {
                color
            } else {
                shade(color, 1.3)
            },
        );
        orb(it, at(sin * 1.44, 2.52, cos * 1.44), cube(0.08), 7, YELLOW);
    }
    settle(it);
}

/// A play tower with a slide.
pub(crate) fn play_tower(it: &mut Solid, color: Color) {
    for (x, z) in corners(0.5, 0.5) {
        slab(it, at(x, 1.15, z + 0.5), at(0.09, 2.3, 0.09), color);
    }
    for (x, _, _) in each(8, 1) {
        slab(it, at(x * 0.135, 1.2, 0.5), at(0.125, 0.04, 1.05), WOOD);
    }
    for x in [-0.53, 0.53] {
        for (z, _, _) in each(6, 1) {
            slab(it, at(x, 1.5, 0.5 + z * 0.16), at(0.025, 0.56, 0.1), WOOD);
        }
    }
    gable(it, at(0.0, 2.3, 0.5), (1.3, 0.55, 1.3), GREEN);
    for side in [-1.0_f32, 1.0] {
        rod(
            it,
            at(side * 0.3, 0.0, 1.5),
            at(side * 0.3, 1.35, 1.03),
            0.03,
            color,
        );
        it.pipe(
            &[
                at(side * 0.24, 1.32, 0.02),
                at(side * 0.24, 1.15, -0.22),
                at(side * 0.24, 0.35, -1.25),
                at(side * 0.24, 0.24, -1.6),
            ],
            0.035,
            7,
            YELLOW,
        );
    }
    for step in 1..5_u8 {
        let share = f32::from(step) * 0.2;
        rod(
            it,
            at(-0.3, share * 1.35, 1.5 - share * 0.47),
            at(0.3, share * 1.35, 1.5 - share * 0.47),
            0.02,
            WOOD,
        );
    }
    for (from, to) in [
        ((1.24, 0.02), (1.07, -0.22)),
        ((1.07, -0.22), (0.27, -1.25)),
        ((0.27, -1.25), (0.18, -1.6)),
    ] {
        two_sided(
            it,
            &[
                at(-0.24, from.0, from.1),
                at(0.24, from.0, from.1),
                at(0.24, to.0, to.1),
                at(-0.24, to.0, to.1),
            ],
            YELLOW,
        );
    }
    slab(it, at(0.0, 0.09, -1.58), at(0.5, 0.18, 0.06), YELLOW);
    settle(it);
}

/// A paddling pool.
pub(crate) fn paddling_pool(it: &mut Solid, color: Color) {
    for (y, tone) in [(0.08, color), (0.2, YELLOW), (0.32, color)] {
        it.hoop(
            &round(at(0.0, y, 0.0), Vec3::Y, (0.82, 0.82), 26),
            0.085,
            9,
            tone,
        );
    }
    drum(it, at(0.0, 0.03, 0.0), (0.78, 0.22), [0.2, 0.55, 0.62, 1.0]);
    orb(it, at(0.25, 0.3, 0.1), at(0.13, 0.12, 0.2), 9, YELLOW);
    orb(it, at(0.25, 0.4, 0.03), cube(0.1), 8, YELLOW);
    orb(it, at(0.25, 0.39, -0.03), at(0.05, 0.02, 0.06), 6, ORANGE);
    orb(it, at(-0.3, 0.33, -0.2), cube(0.24), 12, RED);
    settle(it);
}

/// A sandpit.
pub(crate) fn sandpit(it: &mut Solid, color: Color) {
    for side in 0..4_u8 {
        turned(
            it,
            Vec3::ZERO,
            (Vec3::Y, f32::from(side) * FRAC_PI_2),
            |it| {
                slab(it, at(0.0, 0.12, -0.75), at(1.5, 0.24, 0.04), color);
                slab(
                    it,
                    at(0.0, 0.25, -0.72),
                    at(1.56, 0.03, 0.2),
                    shade(color, 1.2),
                );
            },
        );
    }
    it.block(at(0.0, 0.08, 0.0), at(1.46, 0.16, 1.46), SAND);
    stone_as(
        it,
        at(0.25, 0.15, 0.25),
        at(0.7, 0.34, 0.6),
        (4, 12, 0.08),
        SAND,
    );
    upright(
        it,
        at(-0.3, 0.16, -0.2),
        &[(0.0, 0.1), (0.13, 0.08), (0.135, 0.0)],
        12,
        shade(SAND, 0.85),
    );
    upright(
        it,
        at(-0.05, 0.16, -0.38),
        &[(0.0, 0.07), (0.15, 0.1), (0.15, 0.09), (0.02, 0.065)],
        12,
        RED,
    );
    rod(it, at(0.22, 0.28, -0.05), at(0.12, 0.62, -0.2), 0.012, BLUE);
    slab(it, at(0.235, 0.22, -0.02), at(0.1, 0.14, 0.015), BLUE);
    settle(it);
}

/// A child's tricycle.
pub(crate) fn tricycle(it: &mut Solid, color: Color) {
    for (x, z, r) in [(0.0, -0.3, 0.17), (-0.2, 0.25, 0.11), (0.2, 0.25, 0.11)] {
        wheel(it, at(x, r, z), (r, 0.045), WHITE);
    }
    it.pipe(
        &[
            at(0.0, 0.44, -0.2),
            at(0.0, 0.3, -0.05),
            at(0.0, 0.22, 0.15),
            at(0.0, 0.14, 0.25),
        ],
        0.025,
        8,
        color,
    );
    rod(it, at(-0.2, 0.11, 0.25), at(0.2, 0.11, 0.25), 0.014, color);
    for x in [-0.045, 0.045] {
        rod(it, at(x, 0.17, -0.3), at(x, 0.42, -0.22), 0.012, color);
        rod(
            it,
            at(x, 0.17, -0.3),
            at(x * 2.6, 0.17 + x * 1.3, -0.3),
            0.009,
            STEEL,
        );
        slab(
            it,
            at(x * 2.6, 0.17 + x * 1.3, -0.3),
            at(0.07, 0.02, 0.08),
            RUBBER,
        );
    }
    rod(it, at(0.0, 0.4, -0.22), at(0.0, 0.57, -0.17), 0.014, STEEL);
    it.pipe(
        &[
            at(-0.2, 0.58, -0.08),
            at(-0.1, 0.58, -0.16),
            at(0.1, 0.58, -0.16),
            at(0.2, 0.58, -0.08),
        ],
        0.013,
        7,
        STEEL,
    );
    for x in [-0.2, 0.2] {
        rod(
            it,
            at(x, 0.58, -0.08),
            at(x * 1.15, 0.58, -0.01),
            0.017,
            BLUE,
        );
        for turn in 0..4_u8 {
            it.bar(
                at(x * 1.15, 0.58, -0.01),
                at(
                    x * 1.2,
                    0.45 + 0.015 * f32::from(turn),
                    0.01 + 0.02 * f32::from(turn),
                ),
                0.003,
                3,
                gay(turn),
            );
        }
    }
    it.bevelled(at(0.0, 0.36, 0.13), at(0.18, 0.05, 0.22), 0.02, DARK);
    slab(it, at(0.0, 0.16, 0.34), at(0.3, 0.02, 0.1), color);
    settle(it);
}

/// A child's bicycle on its stand.
pub(crate) fn child_bike(it: &mut Solid, color: Color) {
    for z in [-0.42, 0.42] {
        ring(it, at(0.0, 0.23, z), Vec3::X, 0.21, 0.022, RUBBER);
        for (sin, cos, _) in turns(8) {
            it.bar(
                at(0.0, 0.23, z),
                at(0.0, 0.23 + cos * 0.2, z + sin * 0.2),
                0.002,
                3,
                STEEL,
            );
        }
        it.turned(
            (at(-0.03, 0.23, z), Vec3::X),
            &[(0.0, 0.02), (0.06, 0.02)],
            8,
            STEEL,
        );
    }
    for (a, b) in [
        ((0.23, 0.42), (0.25, 0.08)),
        ((0.25, 0.08), (0.55, -0.28)),
        ((0.25, 0.08), (0.56, 0.18)),
        ((0.5, 0.16), (0.52, -0.29)),
        ((0.5, 0.16), (0.23, 0.42)),
        ((0.23, -0.42), (0.66, -0.26)),
    ] {
        rod(it, at(0.0, a.0, a.1), at(0.0, b.0, b.1), 0.016, color);
    }
    it.pipe(
        &[
            at(-0.22, 0.72, -0.2),
            at(-0.1, 0.69, -0.27),
            at(0.1, 0.69, -0.27),
            at(0.22, 0.72, -0.2),
        ],
        0.012,
        7,
        STEEL,
    );
    for x in [-0.2, 0.2] {
        rod(
            it,
            at(x, 0.72, -0.21),
            at(x * 1.25, 0.72, -0.17),
            0.018,
            WHITE,
        );
        rod(
            it,
            at(x * 0.2, 0.25, 0.08),
            at(x * 0.25, 0.25 + x * 0.55, 0.08),
            0.009,
            STEEL,
        );
        slab(
            it,
            at(x * 0.5, 0.25 + x * 0.55, 0.08),
            at(0.09, 0.02, 0.06),
            RUBBER,
        );
        ring(it, at(x * 0.72, 0.1, 0.42), Vec3::X, 0.06, 0.016, RUBBER);
        rod(
            it,
            at(0.0, 0.23, 0.42),
            at(x * 0.72, 0.1, 0.42),
            0.007,
            STEEL,
        );
    }
    it.bevelled(at(0.0, 0.6, 0.2), at(0.13, 0.05, 0.21), 0.02, DARK);
    slab(it, at(0.0, 0.6, -0.36), at(0.2, 0.13, 0.12), LINEN);
    settle(it);
}

/// A small wagon to pull.
pub(crate) fn pull_wagon(it: &mut Solid, color: Color) {
    it.block(at(0.0, 0.24, 0.0), at(0.44, 0.02, 0.84), color);
    for x in [-0.22, 0.22] {
        slab(it, at(x, 0.31, 0.0), at(0.02, 0.15, 0.86), color);
        label_side(it, x * 1.05, (0.31, 0.0), (0.4, 0.05), WHITE);
        for z in [-0.28, 0.28] {
            wheel(it, at(x * 1.02, 0.1, z), (0.1, 0.045), WHITE);
        }
    }
    for z in [-0.42, 0.42] {
        slab(it, at(0.0, 0.31, z), at(0.44, 0.15, 0.02), color);
    }
    for z in [-0.28, 0.28] {
        rod(it, at(-0.22, 0.1, z), at(0.22, 0.1, z), 0.012, IRON);
        slab(it, at(0.0, 0.17, z), at(0.2, 0.12, 0.06), IRON);
    }
    rod(it, at(0.0, 0.16, -0.42), at(0.0, 0.72, -0.8), 0.011, IRON);
    it.hoop(
        &round(at(0.0, 0.76, -0.83), at(0.0, 0.5, 0.75), (0.07, 0.05), 10),
        0.011,
        5,
        IRON,
    );
    orb(it, at(0.06, 0.36, 0.14), cube(0.2), 11, BLUE);
    settle(it);
}

/// A small ramp to jump from.
pub(crate) fn skate_ramp(it: &mut Solid, color: Color) {
    let side: Vec<(f32, f32)> = (0..9_u8)
        .map(|step| {
            let x = f32::from(step) / 8.0;
            (-0.75 + 1.3 * x, 0.02 + 0.55 * x * x)
        })
        .chain([(0.75, 0.57), (0.75, 0.0), (-0.75, 0.0)])
        .collect();
    for x in [-0.55, 0.55] {
        turned(it, at(x, 0.0, 0.0), (Vec3::Y, -FRAC_PI_2), |it| {
            for pair in side[..9].windows(2) {
                let (a, b) = (pair[0], pair[1]);
                it.plate(
                    Vec3::ZERO,
                    &[(a.0, 0.0), (b.0, 0.0), b, a],
                    0.03,
                    (color, color),
                );
            }
            it.block(at(0.65, 0.285, 0.0), at(0.2, 0.57, 0.03), color);
        });
    }
    for pair in side[..10].windows(2) {
        let (a, b) = (pair[0], pair[1]);
        two_sided(
            it,
            &[
                at(-0.58, a.1 + 0.012, a.0),
                at(0.58, a.1 + 0.012, a.0),
                at(0.58, b.1 + 0.012, b.0),
                at(-0.58, b.1 + 0.012, b.0),
            ],
            shade(color, 1.3),
        );
    }
    for y in [0.15, 0.4] {
        slab(it, at(0.0, y, 0.74), at(1.1, 0.08, 0.03), WOOD);
    }
    rod(it, at(-0.58, 0.58, 0.56), at(0.58, 0.58, 0.56), 0.02, STEEL);
    settle(it);
}
