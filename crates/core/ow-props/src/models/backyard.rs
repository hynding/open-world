//! For water, washing and fire behind a house.

use super::bits::{
    BASIN, BLUE, BRASS, CONCRETE, CREAM, DARK, EARTH, GREEN, LEAF, LINEN, RED, YELLOW, blades,
    corners, cube, cushion, drum, each, leaf, orb, ring, rod, settle, slab, stone_as, turned,
    turns, two_sided, upright, wheel,
};
use super::{IRON, STEEL, WHITE, WOOD, at};
use crate::glow::FIRE;
use crate::solid::{Color, Solid, round, shade};
use ow_math::Vec3;
use std::f32::consts::{FRAC_PI_2, PI};

/// A hot tub.
pub(crate) fn hot_tub(it: &mut Solid, color: Color) {
    for (sin, cos, number) in turns(24) {
        let turn = (-sin).atan2(-cos);
        turned(it, Vec3::ZERO, (Vec3::Y, turn), |it| {
            it.block(
                at(0.0, 0.45, -0.98),
                at(0.255, 0.9, 0.06),
                shade(color, 0.9 + 0.1 * f32::from(number % 3)),
            )
        });
    }
    it.hoop(
        &round(at(0.0, 0.92, 0.0), Vec3::Y, (0.94, 0.94), 24),
        0.07,
        7,
        shade(color, 1.2),
    );
    drum(it, at(0.0, 0.3, 0.0), (0.9, 0.5), [0.16, 0.5, 0.56, 1.0]);
    for (sin, cos, number) in turns(13) {
        orb(
            it,
            at(
                sin * (0.25 + 0.045 * f32::from(number)),
                0.805,
                cos * (0.25 + 0.045 * f32::from(number)),
            ),
            at(0.14, 0.03, 0.14),
            6,
            WHITE,
        );
    }
    for y in [0.2, 0.68] {
        ring(it, at(0.0, y, 0.0), Vec3::Y, 1.01, 0.012, STEEL);
    }
    for step in 0..2_u8 {
        slab(
            it,
            at(
                0.0,
                0.14 + 0.25 * f32::from(step),
                -1.38 + 0.26 * f32::from(step),
            ),
            at(0.7, 0.28 + 0.5 * f32::from(step) * 0.5, 0.27),
            color,
        );
    }
    settle(it);
}

/// A clothes line with washing.
pub(crate) fn clothes_line(it: &mut Solid, color: Color) {
    rod(it, Vec3::ZERO, at(0.0, 1.95, 0.0), 0.028, color);
    for (sin, cos, _) in turns(4) {
        rod(
            it,
            at(0.0, 1.3, 0.0),
            at(sin * 1.1, 1.9, cos * 1.1),
            0.014,
            color,
        );
    }
    for r in [0.45, 0.75, 1.05] {
        let y = 1.3 + 0.545 * r;
        it.hoop(
            &[at(0.0, y, -r), at(r, y, 0.0), at(0.0, y, r), at(-r, y, 0.0)],
            0.004,
            4,
            WHITE,
        );
    }
    for (side, along, wide, high, tone) in [
        (0_u8, 0.3, 0.44, 0.62, WHITE),
        (0, 0.68, 0.34, 0.5, BLUE),
        (1, 0.4, 0.5, 0.75, [0.7, 0.3, 0.3, 1.0]),
        (2, 0.3, 0.3, 0.45, YELLOW),
        (2, 0.65, 0.36, 0.55, WHITE),
        (3, 0.45, 0.55, 0.6, GREEN),
    ] {
        turned(
            it,
            Vec3::ZERO,
            (Vec3::Y, f32::from(side) * FRAC_PI_2),
            |it| {
                let r = 1.05;
                let middle = at(r * along, 1.87 - high * 0.5, -r * (1.0 - along));
                turned(it, middle, (Vec3::Y, -PI * 0.25), |it| {
                    it.block(Vec3::ZERO, at(wide, high, 0.01), tone);
                    for x in [-0.4, 0.4] {
                        it.block(at(x * wide, high * 0.5, 0.0), at(0.012, 0.06, 0.02), WOOD);
                    }
                });
            },
        );
    }
    settle(it);
}

/// A barrel for rain water.
pub(crate) fn rain_barrel(it: &mut Solid, color: Color) {
    for (x, z) in corners(0.2, 0.2) {
        slab(it, at(x, 0.12, z), at(0.16, 0.24, 0.16), CONCRETE);
    }
    upright(
        it,
        at(0.0, 0.24, 0.0),
        &[
            (0.0, 0.25),
            (0.2, 0.3),
            (0.45, 0.32),
            (0.7, 0.3),
            (0.9, 0.25),
            (0.9, 0.22),
            (0.84, 0.22),
        ],
        18,
        color,
    );
    for (y, r) in [(0.1, 0.281), (0.3, 0.312), (0.6, 0.312), (0.8, 0.281)] {
        ring(it, at(0.0, 0.24 + y, 0.0), Vec3::Y, r, 0.012, IRON);
    }
    drum(it, at(0.0, 1.07, 0.0), (0.215, 0.02), BASIN);
    it.pipe(
        &[
            at(0.0, 0.36, -0.28),
            at(0.0, 0.36, -0.37),
            at(0.0, 0.31, -0.4),
        ],
        0.018,
        7,
        BRASS,
    );
    it.pipe(
        &[
            at(0.1, 1.75, 0.3),
            at(0.1, 1.4, 0.3),
            at(0.05, 1.2, 0.12),
            at(0.05, 1.1, 0.08),
        ],
        0.04,
        8,
        WHITE,
    );
    settle(it);
}

/// A round grill on legs.
pub(crate) fn kettle_grill(it: &mut Solid, color: Color) {
    for (sin, cos, number) in turns(3) {
        rod(
            it,
            at(sin * 0.33, 0.0, cos * 0.33),
            at(sin * 0.16, 0.62, cos * 0.16),
            0.014,
            STEEL,
        );
        if number > 0 {
            wheel(it, at(sin * 0.34, 0.08, cos * 0.32), (0.08, 0.035), STEEL);
        }
    }
    drum(it, at(0.0, 0.2, 0.0), (0.2, 0.015), STEEL);
    upright(
        it,
        at(0.0, 0.55, 0.0),
        &[
            (0.0, 0.1),
            (0.06, 0.2),
            (0.15, 0.27),
            (0.24, 0.29),
            (0.245, 0.3),
            (0.255, 0.3),
        ],
        20,
        color,
    );
    upright(
        it,
        at(0.0, 0.81, 0.0),
        &[
            (0.0, 0.295),
            (0.1, 0.27),
            (0.18, 0.19),
            (0.23, 0.08),
            (0.235, 0.0),
        ],
        20,
        color,
    );
    it.pipe(
        &[
            at(-0.06, 1.03, 0.0),
            at(-0.04, 1.09, 0.0),
            at(0.04, 1.09, 0.0),
            at(0.06, 1.03, 0.0),
        ],
        0.011,
        7,
        WOOD,
    );
    it.pipe(
        &[
            at(-0.1, 0.74, -0.27),
            at(-0.08, 0.75, -0.34),
            at(0.08, 0.75, -0.34),
            at(0.1, 0.74, -0.27),
        ],
        0.011,
        7,
        WOOD,
    );
    slab(it, at(0.48, 0.78, 0.0), at(0.34, 0.025, 0.36), WOOD);
    for x in [0.38, 0.5, 0.58] {
        it.bar(at(x, 0.76, -0.2), at(x, 0.5, -0.2), 0.006, 5, STEEL);
    }
    rod(it, at(0.3, 0.76, 0.0), at(0.6, 0.76, 0.0), 0.01, STEEL);
    settle(it);
}

/// An oven of brick for a garden.
pub(crate) fn brick_oven(it: &mut Solid, color: Color) {
    for x in [-0.42, 0.42] {
        slab(it, at(x, 0.42, 0.0), at(0.18, 0.84, 1.0), color);
    }
    slab(it, at(0.0, 0.42, 0.44), at(0.7, 0.84, 0.12), color);
    for (x, _, _) in each(5, 1) {
        it.turned(
            (at(x * 0.13, 0.1, 0.3), -Vec3::Z),
            &[(0.0, 0.06), (0.6, 0.06)],
            8,
            WOOD,
        );
    }
    slab(it, at(0.0, 0.89, 0.0), at(1.14, 0.1, 1.12), CONCRETE);
    upright(
        it,
        at(0.0, 0.94, 0.06),
        &[
            (0.0, 0.48),
            (0.2, 0.46),
            (0.4, 0.33),
            (0.5, 0.18),
            (0.54, 0.03),
        ],
        18,
        [0.62, 0.5, 0.38, 1.0],
    );
    for step in 0..7_u8 {
        let turn = -FRAC_PI_2 + PI * (f32::from(step) + 0.5) / 7.0;
        turned(it, at(0.0, 1.0, -0.43), (Vec3::Z, turn), |it| {
            slab(it, at(0.0, 0.25, 0.0), at(0.11, 0.1, 0.2), color)
        });
    }
    it.turned(
        (at(0.0, 1.0, -0.46), -Vec3::Z),
        &[(0.0, 0.2), (0.005, 0.2)],
        16,
        DARK,
    );
    for (x, high, tone) in [(-0.07, 0.13, 0_usize), (0.02, 0.17, 1), (0.09, 0.1, 2)] {
        it.turned(
            (at(x, 0.99, -0.475), Vec3::Y),
            &[(0.0, 0.03), (high * 0.4, 0.04), (high, 0.004)],
            7,
            FIRE[tone],
        );
    }
    slab(it, at(0.0, 1.55, 0.1), at(0.2, 0.4, 0.2), color);
    slab(it, at(0.0, 1.77, 0.1), at(0.28, 0.05, 0.28), CONCRETE);
    settle(it);
}

/// A raised bed with vegetables.
pub(crate) fn raised_bed(it: &mut Solid, color: Color) {
    for side in [-1.0_f32, 1.0] {
        for y in [0.09, 0.27] {
            slab(it, at(0.0, y, side * 0.45), at(1.7, 0.17, 0.05), color);
            slab(it, at(side * 0.83, y, 0.0), at(0.05, 0.17, 0.9), color);
        }
    }
    it.block(at(0.0, 0.16, 0.0), at(1.62, 0.32, 0.86), EARTH);
    for (x, _, number) in each(5, 1) {
        for z in [-0.24, 0.24] {
            let foot = at(x * 0.32, 0.32, z);
            match (number + u8::from(z > 0.0) * 2) % 4 {
                0 => {
                    orb(
                        it,
                        foot + Vec3::Y * 0.09,
                        cube(0.2),
                        9,
                        [0.3, 0.45, 0.15, 1.0],
                    );
                    blades(it, foot, 9, (0.18, 0.14), 0.13, [0.16, 0.34, 0.08, 1.0]);
                }
                1 => {
                    rod(it, foot, foot + Vec3::Y * 0.8, 0.01, WOOD);
                    for turn in 0..7_u8 {
                        let (sin, cos) = (f32::from(turn) * 2.2).sin_cos();
                        let on = foot + at(0.0, 0.15 + 0.09 * f32::from(turn), 0.0);
                        leaf(it, on, on + at(sin * 0.19, 0.04, cos * 0.19), 0.12, LEAF);
                        orb(
                            it,
                            on + at(cos * 0.06, 0.0, sin * 0.06),
                            cube(0.055),
                            7,
                            RED,
                        );
                    }
                }
                2 => blades(it, foot, 14, (0.13, 0.3), 0.03, [0.1, 0.35, 0.06, 1.0]),
                _ => {
                    blades(it, foot, 10, (0.16, 0.24), 0.08, [0.2, 0.12, 0.1, 1.0]);
                    orb(
                        it,
                        foot + Vec3::Y * 0.02,
                        cube(0.09),
                        7,
                        [0.35, 0.03, 0.12, 1.0],
                    );
                }
            }
        }
    }
    settle(it);
}

/// A lawn sprinkler.
pub(crate) fn lawn_sprinkler(it: &mut Solid, color: Color) {
    for side in [-1.0_f32, 1.0] {
        it.pipe(
            &[
                at(side * 0.12, 0.012, 0.18),
                at(side * 0.14, 0.012, 0.0),
                at(side * 0.12, 0.012, -0.18),
            ],
            0.012,
            6,
            IRON,
        );
        rod(
            it,
            at(side * 0.12, 0.012, 0.14),
            at(0.0, 0.07, 0.14),
            0.009,
            IRON,
        );
        rod(
            it,
            at(side * 0.12, 0.012, -0.14),
            at(0.0, 0.07, -0.14),
            0.009,
            IRON,
        );
    }
    rod(it, at(0.0, 0.07, -0.2), at(0.0, 0.07, 0.2), 0.016, color);
    for (_, z, _) in each(1, 9) {
        it.bar(
            at(0.0, 0.08, z * 0.04),
            at(0.0, 0.1, z * 0.045),
            0.005,
            5,
            BRASS,
        );
    }
    it.turned(
        (at(0.0, 0.07, 0.2), Vec3::Z),
        &[(0.0, 0.022), (0.04, 0.018)],
        9,
        YELLOW,
    );
    it.pipe(
        &[
            at(0.0, 0.07, 0.24),
            at(0.03, 0.03, 0.32),
            at(0.15, 0.014, 0.36),
            at(0.3, 0.014, 0.25),
        ],
        0.012,
        6,
        color,
    );
    settle(it);
}

/// A basket of washing with pegs.
pub(crate) fn peg_basket(it: &mut Solid, color: Color) {
    upright(
        it,
        Vec3::ZERO,
        &[
            (0.0, 0.2),
            (0.26, 0.27),
            (0.28, 0.28),
            (0.28, 0.26),
            (0.05, 0.19),
        ],
        20,
        color,
    );
    for y in [0.07, 0.14, 0.21] {
        ring(
            it,
            at(0.0, y, 0.0),
            Vec3::Y,
            0.2 + y * 0.27,
            0.007,
            shade(color, 0.7),
        );
    }
    for (x, z, size, tone) in [
        (-0.06, 0.03, 0.34, WHITE),
        (0.1, -0.06, 0.26, BLUE),
        (0.04, 0.12, 0.22, [0.7, 0.3, 0.3, 1.0]),
    ] {
        stone_as(it, at(x, 0.26, z), at(size, 0.2, size), (5, 10, 0.16), tone);
    }
    for x in [-0.27, 0.27] {
        it.pipe(
            &[
                at(x, 0.26, -0.07),
                at(x * 1.14, 0.33, -0.04),
                at(x * 1.14, 0.33, 0.04),
                at(x, 0.26, 0.07),
            ],
            0.01,
            6,
            color,
        );
    }
    for (sin, cos, number) in turns(7) {
        slab(
            it,
            at(sin * 0.15, 0.37 + 0.005 * f32::from(number), cos * 0.13),
            at(0.012, 0.014, 0.075),
            WOOD,
        );
    }
    settle(it);
}

/// A tent to sleep in.
pub(crate) fn sleeping_tent(it: &mut Solid, color: Color) {
    it.block(at(0.0, 0.015, 0.0), at(1.9, 0.03, 2.3), IRON);
    for side in [-1.0_f32, 1.0] {
        two_sided(
            it,
            &[
                at(side * 0.95, 0.03, -1.1),
                at(side * 0.95, 0.03, 1.1),
                at(side * 0.5, 0.85, 1.0),
                at(side * 0.5, 0.85, -1.0),
            ],
            color,
        );
        two_sided(
            it,
            &[
                at(side * 0.5, 0.85, -1.0),
                at(side * 0.5, 0.85, 1.0),
                at(0.0, 1.2, 1.0),
                at(0.0, 1.2, -1.0),
            ],
            shade(color, 1.15),
        );
        two_sided(
            it,
            &[
                at(side * 0.95, 0.03, 1.1),
                at(0.0, 0.03, 1.1),
                at(0.0, 1.2, 1.0),
                at(side * 0.5, 0.85, 1.0),
            ],
            shade(color, 0.85),
        );
        two_sided(
            it,
            &[
                at(side * 0.95, 0.03, -1.1),
                at(side * 0.45, 0.03, -1.1),
                at(side * 0.06, 1.15, -1.0),
                at(side * 0.5, 0.85, -1.0),
            ],
            shade(color, 0.85),
        );
        for z in [-1.06, 1.06] {
            it.pipe(
                &[
                    at(side * 0.97, 0.03, z),
                    at(side * 0.52, 0.87, z * 0.96),
                    at(0.0, 1.22, z * 0.96),
                ],
                0.012,
                5,
                STEEL,
            );
            it.bar(
                at(side * 0.5, 0.85, z * 0.95),
                at(side * 1.25, 0.02, z * 1.25),
                0.005,
                4,
                CREAM,
            );
            it.bar(
                at(side * 1.25, 0.0, z * 1.25),
                at(side * 1.27, 0.1, z * 1.26),
                0.009,
                4,
                IRON,
            );
        }
    }
    it.bevelled(at(-0.35, 0.09, 0.05), at(0.62, 0.12, 1.8), 0.04, BLUE);
    cushion(it, at(-0.35, 0.18, 0.75), at(0.45, 0.1, 0.28), LINEN);
    settle(it);
}
