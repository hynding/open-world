//! For exercise outdoors.

use super::bits::{
    CREAM, DARK, YELLOW, cube, cushion, drum, each, label, orb, ring, rod, settle, slab, turned,
    upright,
};
use super::{IRON, STEEL, WHITE, WOOD, at};
use crate::solid::{Color, Solid, shade};
use ow_math::Vec3;
use std::f32::consts::TAU;

/// Rings to swing along.
pub(crate) fn hanging_rings(it: &mut Solid, color: Color) {
    for side in [-1.0_f32, 1.0] {
        for z in [-0.9, 0.9] {
            rod(
                it,
                at(side * 2.1, 0.0, z),
                at(side * 1.9, 3.2, 0.0),
                0.055,
                color,
            );
        }
        rod(
            it,
            at(side * 2.02, 1.2, -0.56),
            at(side * 2.02, 1.2, 0.56),
            0.035,
            color,
        );
    }
    rod(it, at(-2.0, 3.2, 0.0), at(2.0, 3.2, 0.0), 0.06, color);
    for (x, _, _) in each(4, 1) {
        rod(
            it,
            at(x * 0.95, 3.18, 0.0),
            at(x * 0.95, 2.28, 0.0),
            0.01,
            STEEL,
        );
        ring(it, at(x * 0.95, 2.16, 0.0), Vec3::Z, 0.11, 0.015, STEEL);
    }
    settle(it);
}

/// Parallel bars.
pub(crate) fn parallel_bars(it: &mut Solid, color: Color) {
    for side in [-1.0_f32, 1.0] {
        rod(
            it,
            at(side * 0.28, 1.35, -1.3),
            at(side * 0.28, 1.35, 1.3),
            0.03,
            WOOD,
        );
        for z in [-0.9, 0.9] {
            rod(
                it,
                at(side * 0.28, 0.0, z),
                at(side * 0.28, 1.35, z),
                0.04,
                color,
            );
            drum(it, at(side * 0.28, 0.0, z), (0.1, 0.03), IRON);
        }
    }
    settle(it);
}

/// Three bars to pull up on.
pub(crate) fn high_bars(it: &mut Solid, color: Color) {
    let high = [1.5, 2.0, 2.4, 2.4];
    for (x, _, number) in each(4, 1) {
        let high = high[usize::from(number)];
        rod(
            it,
            at(x * 1.15, 0.0, 0.0),
            at(x * 1.15, high + 0.08, 0.0),
            0.05,
            color,
        );
        orb(it, at(x * 1.15, high + 0.1, 0.0), cube(0.12), 8, color);
        drum(it, at(x * 1.15, 0.0, 0.0), (0.14, 0.04), IRON);
    }
    for (x, y) in [(-1.15, 1.45), (0.0, 1.95), (1.15, 2.35)] {
        rod(it, at(x - 0.58, y, 0.0), at(x + 0.58, y, 0.0), 0.022, STEEL);
    }
    settle(it);
}

/// Ropes to climb.
pub(crate) fn climbing_rope_frame(it: &mut Solid, color: Color) {
    for side in [-1.0_f32, 1.0] {
        for z in [-0.9, 0.9] {
            rod(
                it,
                at(side * 1.25, 0.0, z),
                at(side * 1.15, 3.3, 0.0),
                0.07,
                color,
            );
        }
    }
    rod(it, at(-1.4, 3.3, 0.0), at(1.4, 3.3, 0.0), 0.08, color);
    for (x, _, _) in each(3, 1) {
        rod(
            it,
            at(x * 0.7, 3.3, 0.0),
            at(x * 0.7, 0.4, 0.0),
            0.026,
            CREAM,
        );
        orb(it, at(x * 0.7, 0.38, 0.0), at(0.11, 0.14, 0.11), 8, CREAM);
        ring(it, at(x * 0.7, 3.3, 0.0), Vec3::X, 0.095, 0.02, IRON);
    }
    settle(it);
}

/// A low beam to walk along.
pub(crate) fn balance_beam(it: &mut Solid, color: Color) {
    slab(it, at(0.0, 0.34, 0.0), at(3.2, 0.14, 0.14), color);
    for x in [-1.3, 0.0, 1.3] {
        slab(it, at(x, 0.14, 0.0), at(0.12, 0.28, 0.14), IRON);
        slab(it, at(x, 0.02, 0.0), at(0.14, 0.04, 0.6), IRON);
    }
    settle(it);
}

/// A bench to do sit-ups on.
pub(crate) fn sit_up_bench(it: &mut Solid, color: Color) {
    turned(it, at(0.0, 0.5, 0.1), (Vec3::X, 0.2), |it| {
        for side in [-1.0_f32, 1.0] {
            slab(it, at(side * 0.12, 0.0, 0.0), at(0.2, 0.05, 1.5), WOOD);
        }
    });
    rod(it, at(0.0, 0.0, 0.7), at(0.0, 0.34, 0.7), 0.045, color);
    rod(it, at(0.0, 0.0, -0.5), at(0.0, 0.95, -0.72), 0.045, color);
    for y in [0.72, 0.93] {
        rod(
            it,
            at(-0.3, y, -0.67 - (y - 0.72) * 0.24),
            at(0.3, y, -0.67 - (y - 0.72) * 0.24),
            0.025,
            color,
        );
        for side in [-1.0_f32, 1.0] {
            it.bar(
                at(side * 0.14, y, -0.67 - (y - 0.72) * 0.24),
                at(side * 0.3, y, -0.67 - (y - 0.72) * 0.24),
                0.045,
                9,
                DARK,
            );
        }
    }
    settle(it);
}

/// Posts to step from one to the next.
pub(crate) fn step_posts(it: &mut Solid, color: Color) {
    for (number, (x, z, high)) in [
        (-1.3, 0.0, 0.25),
        (-0.85, 0.35, 0.4),
        (-0.4, 0.0, 0.55),
        (0.05, -0.3, 0.45),
        (0.5, 0.05, 0.62),
        (0.95, 0.35, 0.4),
        (1.35, 0.0, 0.25),
    ]
    .into_iter()
    .enumerate()
    {
        upright(
            it,
            at(x, 0.0, z),
            &[(0.0, 0.16), (high - 0.02, 0.15), (high, 0.13)],
            13,
            shade(color, 0.85 + 0.1 * (number % 3) as f32),
        );
        drum(it, at(x, high - 0.005, z), (0.11, 0.012), CREAM);
    }
    settle(it);
}

/// A rowing machine outdoors.
pub(crate) fn outdoor_rower(it: &mut Solid, color: Color) {
    slab(it, at(0.0, 0.1, 0.05), at(0.14, 0.1, 1.5), color);
    upright(
        it,
        at(0.0, 0.0, 0.05),
        &[(0.0, 0.3), (0.03, 0.3), (0.06, 0.1)],
        14,
        IRON,
    );
    rod(it, at(0.0, 0.1, 0.5), at(0.0, 0.48, 0.5), 0.05, color);
    cushion(it, at(0.0, 0.5, 0.5), at(0.36, 0.08, 0.32), DARK);
    for side in [-1.0_f32, 1.0] {
        it.pipe(
            &[
                at(side * 0.12, 0.15, -0.5),
                at(side * 0.3, 0.5, -0.4),
                at(side * 0.3, 0.9, -0.1),
            ],
            0.026,
            7,
            color,
        );
        it.bar(
            at(side * 0.3, 0.83, -0.15),
            at(side * 0.3, 0.96, -0.06),
            0.032,
            8,
            DARK,
        );
        turned(it, at(side * 0.17, 0.25, -0.6), (Vec3::X, 0.7), |it| {
            slab(it, Vec3::ZERO, at(0.12, 0.02, 0.28), IRON)
        });
    }
    slab(it, at(0.0, 0.7, -0.72), at(0.05, 1.2, 0.05), color);
    slab(it, at(0.0, 1.25, -0.76), at(0.4, 0.36, 0.02), WHITE);
    label(it, (0.0, 1.25), -0.773, (0.32, 0.28), color);
    settle(it);
}

/// A post with wheels to stretch arms.
pub(crate) fn stretch_post(it: &mut Solid, color: Color) {
    rod(it, Vec3::ZERO, at(0.0, 1.75, 0.0), 0.06, color);
    drum(it, Vec3::ZERO, (0.2, 0.04), IRON);
    orb(it, at(0.0, 1.78, 0.0), cube(0.15), 9, color);
    for side in [-1.0_f32, 1.0] {
        rod(
            it,
            at(0.0, 1.3, 0.0),
            at(side * 0.5, 1.3, -0.08),
            0.03,
            color,
        );
        turned(it, at(side * 0.5, 1.3, -0.14), (Vec3::Y, 0.0), |it| {
            ring(it, Vec3::ZERO, Vec3::Z, 0.34, 0.02, YELLOW);
            for turn in 0..3_u8 {
                let (sin, cos) = (f32::from(turn) * TAU / 6.0).sin_cos();
                rod(
                    it,
                    at(sin * 0.34, cos * 0.34, 0.0),
                    at(sin * -0.34, cos * -0.34, 0.0),
                    0.014,
                    YELLOW,
                );
            }
            rod(it, at(0.0, 0.34, 0.0), at(0.0, 0.34, -0.12), 0.018, DARK);
            rod(it, at(0.0, -0.34, 0.0), at(0.0, -0.34, -0.12), 0.018, DARK);
            it.turned(
                (at(0.0, 0.0, 0.08), -Vec3::Z),
                &[(0.0, 0.05), (0.1, 0.05)],
                10,
                color,
            );
        });
    }
    settle(it);
}
