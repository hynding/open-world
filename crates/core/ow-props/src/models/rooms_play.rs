//! For a child's room.

use super::bits::{
    BLUE, CREAM, DARK, GREEN, LINEN, RED, YELLOW, corners, cube, cushion, drum, each, gay, knob,
    label, orb, pull, ring, rod, settle, slab, turned, turns, two_sided, upright,
};
use super::{IRON, STEEL, WHITE, WOOD, at};
use crate::solid::{Color, Solid, shade};
use ow_math::Vec3;
use std::f32::consts::FRAC_PI_2;

/// A table to change a baby on.
pub(crate) fn changing_table(it: &mut Solid, color: Color) {
    for (x, z) in corners(0.42, 0.24) {
        slab(it, at(x, 0.5, z), at(0.045, 1.0, 0.045), color);
    }
    for y in [0.15, 0.5, 0.86] {
        slab(it, at(0.0, y, 0.0), at(0.86, 0.025, 0.5), color);
    }
    cushion(
        it,
        at(0.0, 0.9, 0.0),
        at(0.72, 0.07, 0.42),
        [0.35, 0.58, 0.62, 1.0],
    );
    for z in [-0.24, 0.24] {
        slab(it, at(0.0, 0.97, z), at(0.84, 0.05, 0.025), color);
    }
    for (x, tone) in [(-0.22, CREAM), (0.2, [0.6, 0.3, 0.35, 1.0])] {
        for step in 0..3_u8 {
            cushion(
                it,
                at(x, 0.55 + 0.06 * f32::from(step), 0.0),
                at(0.3, 0.06, 0.34),
                shade(tone, 1.0 - 0.1 * f32::from(step % 2)),
            );
        }
    }
    it.bevelled(at(0.0, 0.26, 0.0), at(0.6, 0.18, 0.36), 0.02, WOOD);
    settle(it);
}

/// A playpen with toys.
pub(crate) fn playpen(it: &mut Solid, color: Color) {
    it.block(
        at(0.0, 0.04, 0.0),
        at(1.1, 0.05, 1.1),
        [0.4, 0.6, 0.62, 1.0],
    );
    for side in 0..4_u8 {
        turned(
            it,
            Vec3::ZERO,
            (Vec3::Y, f32::from(side) * FRAC_PI_2),
            |it| {
                for y in [0.06, 0.7] {
                    slab(it, at(0.0, y, -0.57), at(1.18, 0.045, 0.045), color);
                }
                for (x, _, _) in each(11, 1) {
                    it.bar(
                        at(x * 0.1, 0.06, -0.57),
                        at(x * 0.1, 0.7, -0.57),
                        0.01,
                        6,
                        color,
                    );
                }
            },
        );
    }
    for (x, z, tone) in [(-0.2, 0.1, RED), (-0.08, 0.14, BLUE), (-0.14, 0.24, YELLOW)] {
        slab(it, at(x, 0.115, z), cube(0.1), tone);
    }
    slab(it, at(-0.14, 0.215, 0.15), cube(0.1), GREEN);
    orb(it, at(0.25, 0.18, -0.2), cube(0.22), 12, RED);
    settle(it);
}

/// A toy kitchen.
pub(crate) fn toy_kitchen(it: &mut Solid, color: Color) {
    it.bevelled(at(0.0, 0.26, 0.0), at(0.7, 0.5, 0.3), 0.01, color);
    slab(it, at(0.0, 0.52, 0.0), at(0.74, 0.03, 0.33), WOOD);
    slab(it, at(0.0, 0.78, 0.14), at(0.7, 0.5, 0.025), color);
    slab(it, at(0.0, 0.98, 0.07), at(0.7, 0.025, 0.14), WOOD);
    label(it, (-0.17, 0.27), -0.152, (0.28, 0.3), WHITE);
    label(it, (-0.17, 0.28), -0.156, (0.2, 0.16), DARK);
    pull(it, (-0.27, 0.4), (-0.07, 0.4), -0.155, STEEL);
    label(it, (0.18, 0.27), -0.152, (0.28, 0.4), CREAM);
    knob(it, (0.08, 0.28), -0.154, 0.016, WOOD);
    for (x, z) in [(-0.25, 0.04), (-0.1, -0.06)] {
        drum(it, at(x, 0.534, z), (0.055, 0.008), DARK);
        ring(it, at(x, 0.545, z), Vec3::Y, 0.03, 0.004, RED);
    }
    upright(
        it,
        at(0.18, 0.527, 0.0),
        &[(0.0, 0.05), (0.03, 0.09), (0.03, 0.08), (0.012, 0.04)],
        16,
        STEEL,
    );
    it.pipe(
        &[
            at(0.18, 0.53, 0.11),
            at(0.18, 0.66, 0.11),
            at(0.18, 0.68, 0.07),
            at(0.18, 0.65, 0.04),
        ],
        0.009,
        7,
        STEEL,
    );
    for (x, tone) in [(-0.25, RED), (-0.12, YELLOW), (0.0, BLUE)] {
        drum(it, at(x, 0.993, 0.06), (0.04, 0.07), tone);
    }
    for (x, _, number) in each(4, 1) {
        knob(it, (-0.17 + x * 0.06, 0.47), -0.15, 0.013, gay(number));
    }
    settle(it);
}

/// A tipi to play in.
pub(crate) fn play_tipi(it: &mut Solid, color: Color) {
    for (x, z) in corners(0.6, 0.6) {
        it.bar(
            at(x, 0.0, z),
            at(-x * 0.16, 1.75, -z * 0.16),
            0.016,
            7,
            WOOD,
        );
    }
    let on = |x: f32, z: f32, share: f32| {
        at(
            x * (1.0 - share * 1.13) * 0.96,
            share * 1.72,
            z * (1.0 - share * 1.13) * 0.96,
        )
    };
    for (a, b) in [
        ((0.6, -0.6), (0.6, 0.6)),
        ((0.6, 0.6), (-0.6, 0.6)),
        ((-0.6, 0.6), (-0.6, -0.6)),
    ] {
        for (low, high, tone) in [(0.01, 0.14, [0.1, 0.35, 0.38, 1.0]), (0.14, 0.8, color)] {
            two_sided(
                it,
                &[
                    on(a.0, a.1, low),
                    on(b.0, b.1, low),
                    on(b.0, b.1, high),
                    on(a.0, a.1, high),
                ],
                tone,
            );
        }
    }
    for side in [-1.0_f32, 1.0] {
        two_sided(
            it,
            &[
                on(side * 0.6, -0.6, 0.01),
                on(side * 0.38, -0.62, 0.01),
                on(side * 0.1, -0.6, 0.55),
                on(0.0, -0.6, 0.62),
                on(0.0, -0.6, 0.8),
                on(side * 0.6, -0.6, 0.8),
            ],
            color,
        );
    }
    it.block(
        at(0.0, 0.012, 0.0),
        at(1.1, 0.02, 1.1),
        [0.5, 0.25, 0.2, 1.0],
    );
    for (x, z, tone) in [(-0.2, 0.25, BLUE), (0.22, 0.2, YELLOW)] {
        cushion(it, at(x, 0.12, z), at(0.34, 0.16, 0.32), tone);
    }
    settle(it);
}

/// A bed up a ladder with a desk below.
pub(crate) fn loft_bed(it: &mut Solid, color: Color) {
    for (x, z) in corners(0.98, 0.48) {
        slab(it, at(x, 0.95, z), at(0.08, 1.9, 0.08), color);
    }
    slab(it, at(0.0, 1.45, 0.0), at(1.96, 0.1, 0.96), color);
    cushion(it, at(0.0, 1.56, 0.0), at(1.86, 0.16, 0.86), WHITE);
    cushion(it, at(0.2, 1.63, 0.0), at(1.4, 0.1, 0.9), BLUE);
    cushion(it, at(-0.72, 1.67, 0.0), at(0.34, 0.12, 0.6), LINEN);
    for y in [1.72, 1.86] {
        slab(it, at(0.25, y, -0.48), at(1.45, 0.06, 0.03), color);
        slab(it, at(0.0, y, 0.48), at(1.95, 0.06, 0.03), color);
    }
    slab(it, at(0.1, 0.72, 0.18), at(1.7, 0.035, 0.55), color);
    slab(
        it,
        at(0.65, 0.36, 0.18),
        at(0.5, 0.7, 0.5),
        shade(color, 1.2),
    );
    for y in [0.2, 0.4, 0.6] {
        knob(it, (0.65, y), -0.07, 0.015, IRON);
    }
    slab(it, at(0.1, 1.1, 0.4), at(1.5, 0.03, 0.16), color);
    for (x, _, number) in each(9, 1) {
        slab(
            it,
            at(x * 0.045 + 0.1, 1.21, 0.4),
            at(0.035, 0.18 + 0.02 * f32::from(number % 3), 0.13),
            gay(number),
        );
    }
    for x in [-0.9, -0.55] {
        rod(it, at(x, 0.0, -0.72), at(x, 1.86, -0.5), 0.02, color);
    }
    for step in 1..6_u8 {
        let y = 0.28 * f32::from(step);
        rod(
            it,
            at(-0.9, y, -0.72 + y * 0.118),
            at(-0.55, y, -0.72 + y * 0.118),
            0.016,
            color,
        );
    }
    settle(it);
}

/// A mobile over a cradle.
pub(crate) fn baby_mobile(it: &mut Solid, color: Color) {
    for z in [-0.42, 0.42] {
        it.pipe(
            &[
                at(-0.3, 0.1, z),
                at(-0.15, 0.03, z),
                at(0.15, 0.03, z),
                at(0.3, 0.1, z),
            ],
            0.022,
            7,
            WOOD,
        );
        slab(it, at(0.0, 0.34, z), at(0.5, 0.56, 0.03), color);
    }
    for x in [-0.25, 0.25] {
        slab(it, at(x, 0.36, 0.0), at(0.03, 0.34, 0.84), color);
    }
    it.block(at(0.0, 0.2, 0.0), at(0.48, 0.03, 0.82), color);
    cushion(it, at(0.0, 0.27, 0.0), at(0.45, 0.12, 0.78), WHITE);
    cushion(it, at(0.0, 0.34, -0.12), at(0.44, 0.08, 0.52), YELLOW);
    it.pipe(
        &[
            at(0.0, 0.55, 0.44),
            at(0.0, 1.05, 0.44),
            at(0.0, 1.17, 0.38),
            at(0.0, 1.2, 0.2),
            at(0.0, 1.16, 0.05),
        ],
        0.012,
        7,
        WOOD,
    );
    ring(it, at(0.0, 1.1, 0.05), Vec3::Y, 0.15, 0.008, WOOD);
    for (sin, cos, number) in turns(5) {
        let top = at(sin * 0.15, 1.1, 0.05 + cos * 0.15);
        it.bar(at(0.0, 1.16, 0.05), top, 0.002, 3, WHITE);
        it.bar(top, top - Vec3::Y * 0.2, 0.002, 3, WHITE);
        orb(
            it,
            top - Vec3::Y * 0.22,
            at(0.07, 0.06, 0.07),
            8,
            gay(number),
        );
    }
    settle(it);
}

/// A heap of cushions with books.
pub(crate) fn reading_nook(it: &mut Solid, color: Color) {
    drum(it, Vec3::ZERO, (0.62, 0.05), color);
    for (x, z, turn, tone) in [
        (-0.25, 0.3, 0.2, BLUE),
        (0.25, 0.28, -0.3, YELLOW),
        (0.0, 0.1, 0.1, [0.6, 0.25, 0.25, 1.0]),
        (-0.35, -0.05, 1.2, GREEN),
    ] {
        turned(it, at(x, 0.13, z), (Vec3::Y, turn), |it| {
            cushion(it, Vec3::ZERO, at(0.42, 0.16, 0.4), tone)
        });
    }
    turned(it, at(0.05, 0.3, 0.38), (Vec3::X, 0.9), |it| {
        cushion(it, Vec3::ZERO, at(0.45, 0.16, 0.42), LINEN)
    });
    for (step, tone) in (0_u8..).zip([RED, GREEN, BLUE, CREAM]) {
        turned(
            it,
            at(0.36, 0.065 + 0.035 * f32::from(step), -0.2),
            (Vec3::Y, 0.35 * f32::from(step)),
            |it| slab(it, Vec3::ZERO, at(0.2, 0.032, 0.27), tone),
        );
    }
    for side in [-1.0_f32, 1.0] {
        turned(
            it,
            at(-0.02 + side * 0.075, 0.24, -0.02),
            (Vec3::Z, side * 0.15),
            |it| slab(it, Vec3::ZERO, at(0.15, 0.015, 0.22), WHITE),
        );
    }
    settle(it);
}
