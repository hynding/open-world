//! Carts, stalls and posts for streets.

use super::bits::{
    BLUE, BRASS, COCOA, CONCRETE, CREAM, CRUST, DARK, GREEN, LEAF, RED, WALNUT, YELLOW, corners,
    cube, cushion, drum, each, label, orb, ring, rod, settle, slab, turned, turns, two_sided,
    upright, wheel,
};
use super::{IRON, RUBBER, STEEL, WHITE, WOOD, at};
use crate::glow::GLOW;
use crate::solid::{Color, Solid, shade};
use ow_math::Vec3;
use std::f32::consts::{FRAC_PI_2, TAU};

/// A hot dog cart.
pub(crate) fn hot_dog_cart(it: &mut Solid, color: Color) {
    it.bevelled(at(0.0, 0.62, 0.0), at(1.5, 0.62, 0.75), 0.03, color);
    slab(it, at(0.0, 0.95, 0.0), at(1.6, 0.04, 0.85), STEEL);
    for z in [-0.4, 0.4] {
        turned(it, at(0.45, 0.28, z), (Vec3::Y, FRAC_PI_2), |it| {
            wheel(it, Vec3::ZERO, (0.28, 0.07), WHITE)
        });
    }
    rod(it, at(-0.6, 0.0, -0.3), at(-0.6, 0.35, -0.3), 0.025, IRON);
    rod(it, at(-0.6, 0.0, 0.3), at(-0.6, 0.35, 0.3), 0.025, IRON);
    it.pipe(
        &[
            at(-0.75, 0.8, -0.3),
            at(-1.0, 0.86, -0.28),
            at(-1.02, 0.86, 0.0),
            at(-1.0, 0.86, 0.28),
            at(-0.75, 0.8, 0.3),
        ],
        0.018,
        7,
        STEEL,
    );
    for x in [0.1, 0.5] {
        slab(it, at(x, 1.0, 0.1), at(0.34, 0.07, 0.45), IRON);
        for (_, z, _) in each(1, 4) {
            it.bar(
                at(x - 0.12, 1.05, 0.1 + z * 0.08),
                at(x + 0.12, 1.05, 0.1 + z * 0.08),
                0.022,
                7,
                [0.55, 0.17, 0.07, 1.0],
            );
        }
    }
    for (x, tone) in [(-0.55, RED), (-0.45, YELLOW)] {
        upright(
            it,
            at(x, 0.97, -0.25),
            &[(0.0, 0.035), (0.14, 0.035), (0.17, 0.012), (0.22, 0.004)],
            10,
            tone,
        );
    }
    rod(it, at(-0.3, 0.97, 0.1), at(-0.3, 2.3, 0.1), 0.025, WHITE);
    for (sin, cos, number) in turns(10) {
        let (next_sin, next_cos) = (TAU * (f32::from(number) + 1.0) / 10.0).sin_cos();
        let (a, b) = (
            at(-0.3 + sin * 1.05, 2.0, 0.1 + cos * 1.05),
            at(-0.3 + next_sin * 1.05, 2.0, 0.1 - next_cos * 1.05),
        );
        let tone = if number % 2 == 0 { color } else { YELLOW };
        two_sided(it, &[at(-0.3, 2.35, 0.1), a, b], tone);
        two_sided(it, &[a, a - Vec3::Y * 0.13, b - Vec3::Y * 0.13, b], tone);
    }
    label(it, (0.0, 0.66), -0.378, (0.95, 0.24), WHITE);
    it.bar(
        at(-0.3, 0.64, -0.385),
        at(0.3, 0.64, -0.385),
        0.06,
        10,
        CRUST,
    );
    it.bar(at(-0.34, 0.68, -0.4), at(0.34, 0.68, -0.4), 0.035, 9, RED);
    settle(it);
}

/// A cart of flowers.
pub(crate) fn flower_cart(it: &mut Solid, color: Color) {
    for side in [-1.0_f32, 1.0] {
        ring(it, at(side * 0.5, 0.42, 0.25), Vec3::X, 0.4, 0.025, WALNUT);
        for (sin, cos, _) in turns(8) {
            it.bar(
                at(side * 0.5, 0.42, 0.25),
                at(side * 0.5, 0.42 + cos * 0.39, 0.25 + sin * 0.39),
                0.014,
                5,
                WALNUT,
            );
        }
        slab(it, at(side * 0.35, 0.62, -0.1), at(0.05, 0.06, 1.9), color);
        rod(
            it,
            at(side * 0.38, 0.0, -0.6),
            at(side * 0.38, 0.62, -0.6),
            0.025,
            color,
        );
        rod(
            it,
            at(side * 0.4, 0.7, 0.55),
            at(side * 0.4, 1.9, 0.55),
            0.02,
            color,
        );
        rod(
            it,
            at(side * 0.4, 0.7, -0.55),
            at(side * 0.4, 1.9, -0.55),
            0.02,
            color,
        );
    }
    rod(it, at(-0.55, 0.42, 0.25), at(0.55, 0.42, 0.25), 0.03, IRON);
    slab(it, at(0.0, 0.68, 0.0), at(0.9, 0.06, 1.3), color);
    slab(
        it,
        at(0.0, 0.86, 0.25),
        at(0.86, 0.32, 0.75),
        shade(color, 0.85),
    );
    for (x, z, number) in each(3, 4) {
        let foot = at(x * 0.28, if z > 0.0 { 1.0 } else { 0.71 }, z * 0.3);
        upright(it, foot, &[(0.0, 0.08), (0.17, 0.11)], 9, STEEL);
        orb(it, foot + Vec3::Y * 0.22, at(0.24, 0.14, 0.24), 7, LEAF);
        for (sin, cos, _) in turns(5) {
            orb(
                it,
                foot + at(sin * 0.08, 0.28, cos * 0.08),
                cube(0.095),
                5,
                [
                    RED,
                    YELLOW,
                    WHITE,
                    [0.7, 0.25, 0.45, 1.0],
                    [0.3, 0.1, 0.45, 1.0],
                ][usize::from((number * 2) % 5)],
            );
        }
    }
    for (z, _, number) in each(6, 1) {
        slab(
            it,
            at(0.0, 1.95, z * 0.22),
            at(1.05, 0.03, 0.22),
            if number % 2 == 0 { WHITE } else { color },
        );
    }
    settle(it);
}

/// A kiosk for newspapers.
pub(crate) fn newspaper_kiosk(it: &mut Solid, color: Color) {
    upright(it, Vec3::ZERO, &[(0.0, 1.05), (0.12, 1.05)], 8, CONCRETE);
    for (sin, cos, number) in turns(8) {
        let turn = (-sin).atan2(-cos);
        turned(it, Vec3::ZERO, (Vec3::Y, turn), |it| {
            let front = number == 0;
            slab(it, at(0.0, 0.58, -0.88), at(0.74, 0.92, 0.05), color);
            if !front {
                slab(it, at(0.0, 1.55, -0.88), at(0.74, 1.05, 0.05), color);
                label(it, (0.0, 1.55), -0.907, (0.62, 0.9), DARK);
                for (x, y, paper) in each(3, 3) {
                    label(
                        it,
                        (x * 0.19, 1.55 + y * 0.28),
                        -0.912,
                        (0.16, 0.24),
                        [WHITE, RED, CREAM, BLUE, YELLOW][usize::from((paper * 2 + number) % 5)],
                    );
                }
            } else {
                slab(it, at(0.0, 1.06, -0.98), at(0.8, 0.04, 0.32), WOOD);
                for x in [-0.25, 0.0, 0.25] {
                    slab(it, at(x, 1.1, -0.98), at(0.2, 0.05, 0.26), WHITE);
                }
                label(it, (0.0, 1.55), -0.85, (0.72, 0.95), [0.5, 0.4, 0.2, 1.0]);
            }
        });
    }
    upright(
        it,
        at(0.0, 2.08, 0.0),
        &[
            (0.0, 1.2),
            (0.06, 1.22),
            (0.14, 1.0),
            (0.34, 0.75),
            (0.5, 0.3),
            (0.56, 0.1),
            (0.72, 0.08),
            (0.84, 0.01),
        ],
        16,
        color,
    );
    for (sin, cos, _) in turns(8) {
        rod(
            it,
            at(sin * 0.96, 0.12, cos * 0.96),
            at(sin * 0.96, 2.1, cos * 0.96),
            0.02,
            BRASS,
        );
    }
    settle(it);
}

/// A stand to have shoes shined.
pub(crate) fn shoeshine_stand(it: &mut Solid, color: Color) {
    slab(it, at(0.0, 0.3, 0.2), at(0.8, 0.6, 0.8), WALNUT);
    slab(it, at(0.0, 0.14, -0.4), at(0.8, 0.28, 0.4), WALNUT);
    cushion(it, at(0.0, 0.85, 0.2), at(0.54, 0.12, 0.5), color);
    slab(it, at(0.0, 0.7, 0.2), at(0.56, 0.2, 0.52), WOOD);
    cushion(it, at(0.0, 1.2, 0.44), at(0.56, 0.64, 0.1), color);
    for x in [-0.32, 0.32] {
        slab(it, at(x, 1.05, 0.18), at(0.07, 0.06, 0.5), WOOD);
        rod(it, at(x, 0.6, -0.02), at(x, 1.05, -0.02), 0.022, BRASS);
        rod(
            it,
            at(x * 0.4, 0.28, -0.35),
            at(x * 0.4, 0.5, -0.35),
            0.018,
            BRASS,
        );
        slab(it, at(x * 0.4, 0.51, -0.37), at(0.1, 0.025, 0.24), BRASS);
    }
    slab(it, at(0.0, 0.3, -0.21), at(0.5, 0.2, 0.02), BRASS);
    for (x, tone) in [(-0.28, COCOA), (-0.19, DARK), (0.28, CRUST)] {
        drum(it, at(x, 0.28, -0.48), (0.035, 0.03), tone);
    }
    slab(it, at(0.3, 0.63, -0.1), at(0.07, 0.05, 0.16), WOOD);
    settle(it);
}

/// A bunch of balloons on a stand.
pub(crate) fn balloon_stand(it: &mut Solid, color: Color) {
    drum(it, Vec3::ZERO, (0.24, 0.1), IRON);
    rod(it, at(0.0, 0.1, 0.0), at(0.0, 1.05, 0.0), 0.02, STEEL);
    for number in 0..17_u8 {
        let up = 1.0 - 1.45 * (f32::from(number) + 0.5) / 17.0;
        let out = (1.0 - up * up).sqrt();
        let (sin, cos) = (f32::from(number) * 2.4).sin_cos();
        let middle = at(sin * out * 0.42, 2.05 + up * 0.48, cos * out * 0.42);
        let tone =
            [color, YELLOW, BLUE, GREEN, WHITE, [0.7, 0.2, 0.45, 1.0]][usize::from(number % 6)];
        orb(it, middle, at(0.29, 0.34, 0.29), 10, tone);
        it.turned(
            (middle - Vec3::Y * 0.19, Vec3::Y),
            &[(0.0, 0.02), (0.03, 0.006)],
            6,
            tone,
        );
        it.bar(
            middle - Vec3::Y * 0.19,
            at(0.0, 1.03, 0.0),
            0.0025,
            3,
            WHITE,
        );
    }
    settle(it);
}

/// A popcorn cart on tall wheels.
pub(crate) fn popcorn_cart(it: &mut Solid, color: Color) {
    for x in [-0.42, 0.42] {
        ring(it, at(x, 0.36, 0.12), Vec3::X, 0.34, 0.02, color);
        for (sin, cos, _) in turns(8) {
            it.bar(
                at(x, 0.36, 0.12),
                at(x, 0.36 + cos * 0.33, 0.12 + sin * 0.33),
                0.01,
                5,
                YELLOW,
            );
        }
        rod(
            it,
            at(x * 0.8, 0.0, -0.38),
            at(x * 0.8, 0.72, -0.38),
            0.02,
            IRON,
        );
    }
    rod(it, at(-0.46, 0.36, 0.12), at(0.46, 0.36, 0.12), 0.02, IRON);
    it.bevelled(at(0.0, 0.84, -0.05), at(0.72, 0.28, 0.85), 0.03, color);
    for (x, z) in corners(0.3, 0.32) {
        slab(it, at(x, 1.3, z - 0.05), at(0.035, 0.66, 0.035), BRASS);
    }
    it.block(at(0.0, 1.1, -0.05), at(0.56, 0.22, 0.6), CREAM);
    for (x, z, number) in each(6, 6) {
        orb(
            it,
            at(
                x * 0.09,
                1.215 + 0.012 * f32::from(number % 3),
                -0.05 + z * 0.095,
            ),
            cube(0.085),
            5,
            if number % 4 == 0 { YELLOW } else { WHITE },
        );
    }
    upright(
        it,
        at(0.0, 1.38, -0.05),
        &[(0.0, 0.07), (0.12, 0.1), (0.13, 0.03), (0.24, 0.02)],
        12,
        STEEL,
    );
    slab(it, at(0.0, 1.68, -0.05), at(0.78, 0.12, 0.82), color);
    slab(it, at(0.0, 1.76, -0.05), at(0.6, 0.06, 0.64), YELLOW);
    label(it, (0.0, 1.68), -0.463, (0.6, 0.07), YELLOW);
    it.pipe(
        &[
            at(-0.25, 0.86, 0.35),
            at(-0.25, 0.95, 0.68),
            at(-0.15, 0.97, 0.72),
            at(0.15, 0.97, 0.72),
            at(0.25, 0.95, 0.68),
            at(0.25, 0.86, 0.35),
        ],
        0.016,
        7,
        BRASS,
    );
    settle(it);
}

/// Two bicycles in a dock to borrow.
pub(crate) fn bike_share(it: &mut Solid, color: Color) {
    slab(it, at(0.0, 0.03, -0.55), at(1.7, 0.06, 0.45), IRON);
    for x in [-0.42, 0.42] {
        it.bevelled(at(x, 0.42, -0.6), at(0.16, 0.76, 0.22), 0.03, color);
        label(it, (x, 0.66), -0.713, (0.08, 0.06), GREEN);
        for z in [-0.34, 0.7] {
            ring(it, at(x, 0.33, z), Vec3::X, 0.31, 0.025, RUBBER);
            for (sin, cos, _) in turns(8) {
                it.bar(
                    at(x, 0.33, z),
                    at(x, 0.33 + cos * 0.3, z + sin * 0.3),
                    0.002,
                    3,
                    STEEL,
                );
            }
        }
        for (a, b, thick) in [
            ((0.33, 0.7), (0.36, 0.2), 0.018),
            ((0.36, 0.2), (0.6, -0.15), 0.035),
            ((0.36, 0.2), (0.85, 0.34), 0.022),
            ((0.33, 0.7), (0.66, 0.29), 0.012),
            ((0.33, -0.34), (0.98, -0.1), 0.02),
        ] {
            rod(it, at(x, a.0, a.1), at(x, b.0, b.1), thick, color);
        }
        it.bevelled(at(x, 0.9, 0.36), at(0.16, 0.06, 0.25), 0.025, DARK);
        it.pipe(
            &[
                at(x - 0.26, 1.02, 0.03),
                at(x - 0.14, 1.0, -0.09),
                at(x + 0.14, 1.0, -0.09),
                at(x + 0.26, 1.02, 0.03),
            ],
            0.014,
            7,
            IRON,
        );
        slab(it, at(x, 0.84, -0.27), at(0.34, 0.2, 0.22), IRON);
        rod(
            it,
            at(x - 0.14, 0.36, 0.2),
            at(x + 0.14, 0.36, 0.2),
            0.012,
            STEEL,
        );
        slab(it, at(x, 0.62, 0.72), at(0.05, 0.05, 0.34), color);
    }
    it.bevelled(at(-0.9, 0.75, -0.6), at(0.3, 1.5, 0.16), 0.02, color);
    label(
        it,
        (-0.9, 1.2),
        -0.683,
        (0.22, 0.32),
        [0.12, 0.42, 0.55, 1.0],
    );
    settle(it);
}

/// A charging post for two cars.
pub(crate) fn car_charger(it: &mut Solid, color: Color) {
    slab(it, at(0.0, 0.04, 0.0), at(0.5, 0.08, 0.36), CONCRETE);
    it.bevelled(at(0.0, 0.9, 0.0), at(0.36, 1.66, 0.22), 0.04, color);
    label(it, (0.0, 1.45), -0.1125, (0.26, 0.28), DARK);
    label(it, (0.0, 1.45), -0.1155, (0.22, 0.24), GLOW);
    label(it, (0.0, 1.12), -0.1125, (0.3, 0.05), GREEN);
    it.plate(
        at(0.0, 0.92, -0.113),
        &[
            (0.03, 0.09),
            (-0.05, -0.01),
            (-0.005, -0.01),
            (-0.03, -0.09),
            (0.05, 0.015),
            (0.005, 0.015),
        ],
        0.006,
        (GREEN, GREEN),
    );
    for side in [-1.0_f32, 1.0] {
        it.bevelled(at(side * 0.2, 1.05, 0.0), at(0.06, 0.24, 0.1), 0.015, DARK);
        it.pipe(
            &[
                at(side * 0.2, 0.96, -0.02),
                at(side * 0.25, 0.6, -0.06),
                at(side * 0.3, 0.25, -0.04),
                at(side * 0.3, 0.16, 0.04),
                at(side * 0.27, 0.3, 0.1),
                at(side * 0.17, 0.5, 0.06),
            ],
            0.014,
            7,
            DARK,
        );
    }
    settle(it);
}
