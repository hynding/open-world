//! What one sits on outside, and what is built in a garden.

use super::bits::{
    BASIN, BRASS, CLAY, CONCRETE, CREAM, CRUST, DARK, EARTH, LEAF, LINEN, PANE, RED, WALNUT,
    YELLOW, blades, corners, cube, cushion, drum, each, gable, leaf, orb, ring, rod, settle, slab,
    turned, turns, two_sided, upright,
};
use super::{IRON, STEEL, WHITE, WOOD, at};
use crate::glow::FIRE;
use crate::solid::{Color, Solid, shade};
use ow_math::Vec3;
use std::f32::consts::{FRAC_PI_2, PI, TAU};

/// A wide wooden garden chair.
pub(crate) fn lawn_chair(it: &mut Solid, color: Color) {
    for side in [-1.0_f32, 1.0] {
        slab(it, at(side * 0.29, 0.3, -0.36), at(0.05, 0.6, 0.12), color);
        slab(it, at(side * 0.33, 0.61, -0.1), at(0.14, 0.03, 0.74), color);
        turned(it, at(side * 0.25, 0.2, 0.08), (Vec3::X, 0.27), |it| {
            slab(it, Vec3::ZERO, at(0.04, 0.12, 0.95), color)
        });
        slab(it, at(side * 0.29, 0.3, 0.2), at(0.04, 0.6, 0.09), color);
    }
    for (_, z, number) in each(1, 5) {
        slab(
            it,
            at(0.0, 0.385 - 0.027 * f32::from(number), -0.08 + z * 0.1),
            at(0.5, 0.025, 0.09),
            color,
        );
    }
    for (x, _, number) in each(5, 1) {
        let high = 0.8 - 0.05 * x * x;
        turned(it, at(x * 0.11, 0.28, 0.2), (Vec3::X, 0.38), |it| {
            slab(
                it,
                at(0.0, high * 0.5, 0.0),
                at(0.1, high, 0.02),
                shade(color, 1.0 + 0.05 * f32::from(number % 2)),
            )
        });
    }
    settle(it);
}

/// A garden table with four chairs.
pub(crate) fn patio_set(it: &mut Solid, color: Color) {
    drum(it, at(0.0, 0.7, 0.0), (0.55, 0.03), color);
    for (sin, cos, _) in turns(4) {
        let (sin, cos) = ((sin + cos) * 0.707, (cos - sin) * 0.707);
        rod(
            it,
            at(sin * 0.42, 0.0, cos * 0.42),
            at(sin * 0.3, 0.7, cos * 0.3),
            0.018,
            IRON,
        );
    }
    for side in 0..4_u8 {
        turned(
            it,
            Vec3::ZERO,
            (Vec3::Y, f32::from(side) * FRAC_PI_2 + 0.1),
            |it| {
                turned(it, at(0.0, 0.0, 0.84), (Vec3::Y, 0.0), |it| {
                    slab(it, at(0.0, 0.44, 0.0), at(0.44, 0.03, 0.42), color);
                    cushion(it, at(0.0, 0.48, 0.0), at(0.4, 0.05, 0.38), LINEN);
                    for (x, z) in corners(0.19, 0.18) {
                        rod(it, at(x, 0.0, z), at(x, 0.44, z), 0.013, IRON);
                    }
                    for x in [-0.19, 0.19] {
                        rod(it, at(x, 0.44, 0.2), at(x, 0.9, 0.27), 0.013, IRON);
                    }
                    for y in [0.62, 0.74, 0.86] {
                        slab(
                            it,
                            at(0.0, y, 0.2 + (y - 0.44) * 0.15),
                            at(0.38, 0.06, 0.015),
                            color,
                        );
                    }
                });
            },
        );
    }
    upright(
        it,
        at(0.0, 0.73, 0.0),
        &[(0.0, 0.06), (0.12, 0.08), (0.13, 0.07)],
        12,
        CLAY,
    );
    blades(it, at(0.0, 0.84, 0.0), 12, (0.12, 0.16), 0.04, LEAF);
    settle(it);
}

/// A hammock on its frame.
pub(crate) fn hammock(it: &mut Solid, color: Color) {
    for side in [-1.0_f32, 1.0] {
        rod(
            it,
            at(side * 1.5, 1.15, 0.0),
            at(side * 1.0, 0.06, 0.0),
            0.035,
            WOOD,
        );
        rod(
            it,
            at(side * 0.95, 0.04, -0.5),
            at(side * 0.95, 0.04, 0.5),
            0.035,
            WOOD,
        );
        for z in [-0.35, -0.12, 0.12, 0.35] {
            it.bar(
                at(side * 1.48, 1.12, 0.0),
                at(side * 1.0, 0.72, z),
                0.006,
                4,
                CREAM,
            );
        }
        rod(
            it,
            at(side * 1.0, 0.72, -0.42),
            at(side * 1.0, 0.72, 0.42),
            0.016,
            WOOD,
        );
    }
    rod(it, at(-1.0, 0.05, 0.0), at(1.0, 0.05, 0.0), 0.035, WOOD);
    for (x, _, number) in each(10, 1) {
        let sag = |x: f32| 0.42 + 0.3 * x * x;
        let (from, to) = ((x - 0.5) * 0.2, (x + 0.5) * 0.2);
        for (z, _, strip) in each(4, 1) {
            let (near, far) = ((z - 0.5) * 0.2, (z + 0.5) * 0.2);
            let lift = |z: f32| z * z * 0.6;
            let tone = if (strip + number) % 2 == 0 {
                color
            } else {
                shade(color, 1.3)
            };
            let face = [
                at(from, sag(from) + lift(near), near),
                at(to, sag(to) + lift(near), near),
                at(to, sag(to) + lift(far), far),
                at(from, sag(from) + lift(far), far),
            ];
            it.face(&face, tone);
            it.face(&[face[3], face[2], face[1], face[0]], tone);
        }
    }
    cushion(it, at(0.72, 0.64, 0.0), at(0.24, 0.1, 0.44), LINEN);
    settle(it);
}

/// A heater for a terrace.
pub(crate) fn patio_heater(it: &mut Solid, color: Color) {
    upright(
        it,
        Vec3::ZERO,
        &[
            (0.0, 0.24),
            (0.03, 0.25),
            (0.5, 0.22),
            (0.72, 0.16),
            (0.74, 0.05),
        ],
        18,
        color,
    );
    rod(it, at(0.0, 0.7, 0.0), at(0.0, 1.9, 0.0), 0.035, color);
    upright(
        it,
        at(0.0, 1.85, 0.0),
        &[(0.0, 0.07), (0.05, 0.11), (0.08, 0.11)],
        14,
        color,
    );
    drum(it, at(0.0, 1.93, 0.0), (0.095, 0.2), FIRE[0]);
    for (sin, cos, _) in turns(8) {
        it.bar(
            at(sin * 0.11, 1.92, cos * 0.11),
            at(sin * 0.11, 2.14, cos * 0.11),
            0.005,
            4,
            STEEL,
        );
    }
    upright(
        it,
        at(0.0, 2.13, 0.0),
        &[
            (0.0, 0.1),
            (0.03, 0.43),
            (0.05, 0.43),
            (0.15, 0.08),
            (0.17, 0.03),
        ],
        20,
        color,
    );
    it.turned(
        (at(0.0, 0.45, -0.21), -Vec3::Z),
        &[(0.0, 0.03), (0.03, 0.028)],
        10,
        DARK,
    );
    settle(it);
}

/// A large parasol on an arm.
pub(crate) fn tilted_parasol(it: &mut Solid, color: Color) {
    for turn in 0..2_u8 {
        turned(
            it,
            at(1.2, 0.05, 0.0),
            (Vec3::Y, f32::from(turn) * FRAC_PI_2),
            |it| slab(it, Vec3::ZERO, at(1.0, 0.1, 0.14), IRON),
        );
    }
    for (x, z) in corners(0.27, 0.27) {
        slab(it, at(1.2 + x, 0.07, z), at(0.4, 0.07, 0.4), CONCRETE);
    }
    rod(it, at(1.2, 0.1, 0.0), at(1.15, 2.6, 0.0), 0.045, IRON);
    rod(it, at(1.17, 1.5, 0.0), at(0.45, 2.66, 0.0), 0.025, IRON);
    rod(it, at(1.18, 2.58, 0.0), at(-0.35, 2.72, 0.0), 0.035, IRON);
    let top = at(-0.35, 2.66, 0.0);
    for (sin, cos, number) in turns(8) {
        let (next_sin, next_cos) = (TAU * (f32::from(number) + 1.0) / 8.0).sin_cos();
        let rim = |sin: f32, cos: f32, y: f32| at(top.x + sin * 1.35, y, -cos * 1.35);
        let (a, b) = (
            at(top.x + sin * 1.35, 2.2, cos * 1.35),
            rim(next_sin, next_cos, 2.2),
        );
        let tone = if number % 2 == 0 {
            color
        } else {
            shade(color, 1.15)
        };
        two_sided(it, &[top, a, b], tone);
        two_sided(it, &[a, at(a.x, 2.05, a.z), at(b.x, 2.05, b.z), b], tone);
        it.bar(top - Vec3::Y * 0.02, a - Vec3::Y * 0.02, 0.01, 4, WOOD);
    }
    settle(it);
}

/// A hanging chair like an egg.
pub(crate) fn rattan_egg_chair(it: &mut Solid, color: Color) {
    ring(it, at(0.0, 0.03, 0.08), Vec3::Y, 0.5, 0.03, IRON);
    it.pipe(
        &[
            at(0.0, 0.03, 0.58),
            at(0.0, 1.0, 0.62),
            at(0.0, 1.75, 0.45),
            at(0.0, 1.95, 0.1),
            at(0.0, 1.9, 0.0),
        ],
        0.032,
        8,
        IRON,
    );
    it.bar(at(0.0, 1.9, 0.0), at(0.0, 1.72, 0.0), 0.01, 5, STEEL);
    for step in 0..9_u8 {
        let turn = 0.75 + (TAU - 1.5) * f32::from(step) / 8.0;
        let (sin, cos) = turn.sin_cos();
        let path: Vec<Vec3> = [
            (0.0_f32, 1.72_f32),
            (0.28, 1.6),
            (0.43, 1.25),
            (0.42, 0.9),
            (0.28, 0.6),
            (0.06, 0.48),
        ]
        .into_iter()
        .map(|(out, y)| at(sin * out, y, -cos * out))
        .collect();
        it.pipe(&path, 0.014, 5, color);
    }
    for (out, y) in [
        (0.3, 1.58),
        (0.4, 1.4),
        (0.435, 1.2),
        (0.43, 1.0),
        (0.37, 0.76),
        (0.25, 0.57),
    ] {
        let arc: Vec<Vec3> = (0..11_u8)
            .map(|step| {
                let (sin, cos) = (0.75 + (TAU - 1.5) * f32::from(step) / 10.0).sin_cos();
                at(sin * out, y, -cos * out)
            })
            .collect();
        it.pipe(&arc, 0.012, 4, color);
    }
    orb(it, at(0.0, 0.72, 0.03), at(0.66, 0.2, 0.62), 12, LINEN);
    orb(it, at(0.0, 1.05, 0.26), at(0.5, 0.5, 0.18), 11, LINEN);
    settle(it);
}

/// A woven garden sofa and table.
pub(crate) fn garden_sofa(it: &mut Solid, color: Color) {
    it.block(at(0.0, 0.17, 0.4), at(1.9, 0.26, 0.75), color);
    it.block(at(0.0, 0.48, 0.73), at(1.9, 0.5, 0.12), color);
    for x in [-0.88, 0.88] {
        it.block(at(x, 0.4, 0.37), at(0.14, 0.36, 0.7), color);
    }
    for row in 0..7_u8 {
        it.block(
            at(0.0, 0.07 + 0.033 * f32::from(row), 0.02),
            at(1.9, 0.012, 0.012),
            shade(color, 0.6),
        );
    }
    for x in [-0.405, 0.405] {
        cushion(it, at(x, 0.36, 0.34), at(0.79, 0.14, 0.62), LINEN);
        cushion(it, at(x, 0.62, 0.62), at(0.76, 0.42, 0.14), LINEN);
    }
    cushion(
        it,
        at(-0.6, 0.58, 0.46),
        at(0.36, 0.34, 0.12),
        [0.1, 0.4, 0.42, 1.0],
    );
    it.block(at(0.0, 0.16, -0.55), at(0.9, 0.24, 0.5), color);
    slab(it, at(0.0, 0.3, -0.55), at(0.98, 0.02, 0.58), PANE);
    drum(it, at(0.2, 0.31, -0.5), (0.035, 0.11), YELLOW);
    settle(it);
}

/// A bench made of half a log.
pub(crate) fn log_bench(it: &mut Solid, color: Color) {
    for x in [-0.55, 0.55] {
        it.turned(
            (at(x, 0.15, -0.2), Vec3::Z),
            &[(0.0, 0.15), (0.4, 0.15)],
            12,
            shade(color, 0.6),
        );
    }
    let half: Vec<(f32, f32)> = (0..9_u8)
        .map(|step| {
            let (sin, cos) = (PI + f32::from(step) * PI / 8.0).sin_cos();
            (cos * 0.22, sin * 0.17)
        })
        .collect();
    turned(it, at(0.0, 0.45, 0.0), (Vec3::Y, FRAC_PI_2), |it| {
        it.plate(Vec3::ZERO, &half, 1.7, (WOOD, shade(color, 0.6)));
        it.block(at(0.0, 0.002, 0.0), at(0.43, 0.006, 1.69), color);
    });
    settle(it);
}

/// A curved seat of stone.
pub(crate) fn stone_seat(it: &mut Solid, color: Color) {
    for step in 0..8_u8 {
        let turn = -0.72 + 1.44 * (f32::from(step) + 0.5) / 8.0;
        let (sin, cos) = turn.sin_cos();
        turned(
            it,
            at(sin * 1.2, 0.0, cos * 1.2 - 1.2),
            (Vec3::Y, turn),
            |it| {
                slab(it, at(0.0, 0.43, 0.0), at(0.24, 0.08, 0.44), color);
                slab(
                    it,
                    at(0.0, 0.72, 0.2),
                    at(0.24, 0.5, 0.07),
                    shade(color, 0.95),
                );
                if step % 3 == 0 || step == 7 {
                    slab(
                        it,
                        at(0.0, 0.2, 0.0),
                        at(0.16, 0.4, 0.34),
                        shade(color, 0.85),
                    );
                }
            },
        );
    }
    settle(it);
}

/// A garden shed.
pub(crate) fn garden_shed(it: &mut Solid, color: Color) {
    slab(it, at(0.0, 0.05, 0.0), at(2.2, 0.1, 1.8), WOOD);
    for (x, _, number) in each(11, 1) {
        let tone = shade(color, 1.0 - 0.06 * f32::from(number % 3));
        it.block(at(x * 0.19, 1.05, 0.82), at(0.185, 1.9, 0.03), tone);
        if !(3..8).contains(&number) {
            it.block(at(x * 0.19, 1.05, -0.82), at(0.185, 1.9, 0.03), tone);
        }
    }
    it.block(at(0.0, 1.94, -0.82), at(1.0, 0.13, 0.03), color);
    for (z, _, number) in each(9, 1) {
        for x in [-1.03, 1.03] {
            it.block(
                at(x, 1.05, z * 0.185),
                at(0.03, 1.9, 0.18),
                shade(color, 1.0 - 0.06 * f32::from(number % 3)),
            );
        }
    }
    for x in [-0.235, 0.235] {
        slab(
            it,
            at(x, 0.99, -0.83),
            at(0.46, 1.76, 0.03),
            shade(color, 1.25),
        );
        for y in [0.35, 1.6] {
            it.block(at(x, y, -0.848), at(0.42, 0.08, 0.012), shade(color, 1.45));
        }
    }
    slab(it, at(0.0, 1.0, -0.85), at(0.1, 0.05, 0.02), IRON);
    slab(it, at(1.05, 1.35, 0.1), at(0.02, 0.5, 0.6), WHITE);
    it.block(at(1.062, 1.35, 0.1), at(0.006, 0.42, 0.52), PANE);
    gable(it, at(0.0, 2.0, 0.0), (2.4, 0.6, 1.95), IRON);
    settle(it);
}

/// A small greenhouse.
pub(crate) fn greenhouse(it: &mut Solid, color: Color) {
    slab(
        it,
        at(0.0, 0.12, 0.0),
        at(1.9, 0.24, 2.5),
        [0.4, 0.16, 0.09, 1.0],
    );
    it.block(at(0.0, 0.25, 0.0), at(1.7, 0.02, 2.3), EARTH);
    for z in [-1.2, -0.4, 0.4, 1.2] {
        for side in [-1.0_f32, 1.0] {
            slab(it, at(side * 0.9, 0.95, z), at(0.05, 1.45, 0.05), color);
            turned(
                it,
                at(side * 0.45, 1.95, z),
                (Vec3::Z, -side * 0.56),
                |it| slab(it, Vec3::ZERO, at(1.06, 0.05, 0.05), color),
            );
        }
    }
    for (x, y) in [
        (-0.9, 1.68),
        (0.9, 1.68),
        (0.0, 2.23),
        (-0.9, 0.98),
        (0.9, 0.98),
    ] {
        slab(it, at(x, y, 0.0), at(0.04, 0.04, 2.45), color);
    }
    for z in [-1.2, 1.2] {
        slab(it, at(0.0, 1.68, z), at(1.8, 0.05, 0.04), color);
    }
    for x in [-0.38, 0.38] {
        slab(it, at(x, 0.95, -1.2), at(0.05, 1.45, 0.05), color);
    }
    for side in [-0.55, 0.55] {
        slab(it, at(side, 0.75, 0.1), at(0.5, 0.04, 2.0), WOOD);
        for (_, z, number) in each(1, 5) {
            let foot = at(side, 0.77, 0.1 + z * 0.4);
            upright(it, foot, &[(0.0, 0.07), (0.15, 0.09)], 9, CLAY);
            blades(
                it,
                foot + Vec3::Y * 0.13,
                6,
                (0.14, 0.2 + 0.06 * f32::from(number % 3)),
                0.06,
                LEAF,
            );
        }
    }
    for side in [-1.0_f32, 1.0] {
        it.block(at(side * 0.91, 0.62, 0.0), at(0.004, 0.68, 2.36), PANE);
    }
    settle(it);
}

/// An arch with roses.
pub(crate) fn garden_arch(it: &mut Solid, color: Color) {
    for z in [-0.22, 0.22] {
        it.pipe(
            &[
                at(-0.65, 0.0, z),
                at(-0.65, 1.6, z),
                at(-0.5, 1.98, z),
                at(-0.2, 2.18, z),
                at(0.2, 2.18, z),
                at(0.5, 1.98, z),
                at(0.65, 1.6, z),
                at(0.65, 0.0, z),
            ],
            0.022,
            7,
            color,
        );
    }
    for side in [-1.0_f32, 1.0] {
        for step in 0..7_u8 {
            let y = 0.15 + 0.24 * f32::from(step);
            it.bar(
                at(side * 0.65, y, -0.22),
                at(side * 0.65, y, 0.22),
                0.012,
                5,
                color,
            );
        }
        it.bar(
            at(side * 0.5, 1.98, -0.22),
            at(side * 0.5, 1.98, 0.22),
            0.012,
            5,
            color,
        );
    }
    for number in 0..22_u8 {
        let share = f32::from(number) / 21.0;
        let (x, y) = if share < 0.35 {
            (-0.65, share * 4.6)
        } else if share > 0.72 {
            (0.65, (1.0 - share) * 5.7)
        } else {
            let (sin, cos) = ((share - 0.535) * 8.0).sin_cos();
            (sin * 0.62, 1.6 + cos * 0.58)
        };
        let z = if number % 2 == 0 { -0.18 } else { 0.16 };
        orb(
            it,
            at(x, y, z),
            at(0.26, 0.24, 0.24),
            7,
            shade(LEAF, 0.9 + 0.15 * f32::from(number % 3)),
        );
        orb(
            it,
            at(x + 0.06, y + 0.05, z * 1.6),
            cube(0.085),
            7,
            if number % 3 == 0 {
                [0.8, 0.5, 0.5, 1.0]
            } else {
                RED
            },
        );
    }
    settle(it);
}

/// A pergola with a vine.
pub(crate) fn garden_pergola(it: &mut Solid, color: Color) {
    for (x, z) in corners(1.25, 1.0) {
        slab(it, at(x, 1.15, z), at(0.12, 2.3, 0.12), color);
        slab(it, at(x, 0.05, z), at(0.24, 0.1, 0.24), CONCRETE);
        rod(it, at(x, 1.9, z), at(x * 0.72, 2.3, z), 0.03, color);
    }
    for z in [-1.0, 1.0] {
        slab(it, at(0.0, 2.36, z), at(3.0, 0.14, 0.08), color);
    }
    for (x, _, _) in each(9, 1) {
        slab(it, at(x * 0.34, 2.48, 0.0), at(0.05, 0.12, 2.6), color);
    }
    it.pipe(
        &[
            at(1.25, 0.0, -0.92),
            at(1.18, 0.9, -0.9),
            at(1.28, 1.7, -0.9),
            at(1.1, 2.5, -0.8),
            at(0.2, 2.56, -0.4),
            at(-0.7, 2.56, 0.3),
        ],
        0.03,
        7,
        WALNUT,
    );
    for number in 0..18_u8 {
        let (a, b) = (f32::from(number) * 0.73, f32::from(number) * 1.9);
        orb(
            it,
            at(0.25 + a.sin() * 0.95, 2.6, -0.2 + b.sin() * 0.75),
            at(0.46, 0.2, 0.42),
            7,
            shade(LEAF, 0.8 + 0.2 * f32::from(number % 3)),
        );
    }
    for (x, z) in [(0.4, -0.5), (-0.2, 0.1), (0.9, -0.2)] {
        it.turned(
            (at(x, 2.5, z), -Vec3::Y),
            &[(0.0, 0.05), (0.06, 0.065), (0.2, 0.02)],
            7,
            [0.16, 0.03, 0.18, 1.0],
        );
    }
    settle(it);
}

/// A fountain with three bowls.
pub(crate) fn stone_fountain(it: &mut Solid, color: Color) {
    upright(
        it,
        Vec3::ZERO,
        &[
            (0.0, 0.75),
            (0.04, 0.78),
            (0.3, 0.74),
            (0.36, 0.8),
            (0.4, 0.8),
            (0.4, 0.7),
            (0.3, 0.68),
        ],
        24,
        color,
    );
    drum(it, at(0.0, 0.28, 0.0), (0.7, 0.05), BASIN);
    upright(
        it,
        at(0.0, 0.3, 0.0),
        &[
            (0.0, 0.16),
            (0.08, 0.12),
            (0.4, 0.07),
            (0.5, 0.1),
            (0.58, 0.42),
            (0.64, 0.44),
            (0.6, 0.38),
        ],
        20,
        color,
    );
    drum(it, at(0.0, 0.88, 0.0), (0.38, 0.025), BASIN);
    upright(
        it,
        at(0.0, 0.9, 0.0),
        &[
            (0.0, 0.07),
            (0.26, 0.045),
            (0.32, 0.06),
            (0.38, 0.22),
            (0.42, 0.23),
            (0.4, 0.19),
        ],
        16,
        color,
    );
    drum(it, at(0.0, 1.27, 0.0), (0.19, 0.02), BASIN);
    upright(
        it,
        at(0.0, 1.28, 0.0),
        &[
            (0.0, 0.035),
            (0.08, 0.03),
            (0.14, 0.06),
            (0.22, 0.03),
            (0.25, 0.005),
        ],
        12,
        color,
    );
    for (sin, cos, _) in turns(10) {
        it.pipe(
            &[
                at(sin * 0.2, 1.3, cos * 0.2),
                at(sin * 0.28, 1.18, cos * 0.28),
                at(sin * 0.3, 0.92, cos * 0.3),
            ],
            0.006,
            4,
            PANE,
        );
        it.pipe(
            &[
                at(sin * 0.42, 0.93, cos * 0.42),
                at(sin * 0.5, 0.75, cos * 0.5),
                at(sin * 0.52, 0.33, cos * 0.52),
            ],
            0.007,
            4,
            PANE,
        );
    }
    settle(it);
}

/// A wishing well.
pub(crate) fn wishing_well(it: &mut Solid, color: Color) {
    for row in 0..4_u8 {
        for (sin, cos, number) in turns(10) {
            let turn = (-sin).atan2(-cos) + 0.31 * f32::from(row % 2);
            turned(it, Vec3::ZERO, (Vec3::Y, turn), |it| {
                slab(
                    it,
                    at(0.0, 0.09 + 0.175 * f32::from(row), -0.52),
                    at(0.32, 0.165, 0.18),
                    shade(color, 0.8 + 0.1 * f32::from((number * 3 + row) % 4)),
                )
            });
        }
    }
    drum(it, at(0.0, 0.3, 0.0), (0.46, 0.03), BASIN);
    for x in [-0.52, 0.52] {
        slab(it, at(x, 1.15, 0.0), at(0.08, 1.3, 0.08), WOOD);
    }
    it.turned(
        (at(-0.62, 1.45, 0.0), Vec3::X),
        &[(0.0, 0.05), (1.24, 0.05)],
        10,
        WOOD,
    );
    it.pipe(
        &[
            at(0.62, 1.45, 0.0),
            at(0.72, 1.45, 0.0),
            at(0.73, 1.32, 0.0),
            at(0.84, 1.3, 0.0),
        ],
        0.014,
        6,
        IRON,
    );
    it.bar(at(0.0, 1.42, 0.0), at(0.0, 1.06, 0.0), 0.008, 5, CREAM);
    upright(
        it,
        at(0.0, 0.8, 0.0),
        &[(0.0, 0.09), (0.2, 0.12), (0.2, 0.105), (0.03, 0.08)],
        12,
        WOOD,
    );
    it.pipe(
        &[
            at(-0.11, 0.98, 0.0),
            at(0.0, 1.08, 0.0),
            at(0.11, 0.98, 0.0),
        ],
        0.007,
        5,
        IRON,
    );
    gable(it, at(0.0, 1.75, 0.0), (1.5, 0.5, 1.15), CRUST);
    settle(it);
}

/// A sundial.
pub(crate) fn sundial(it: &mut Solid, color: Color) {
    slab(it, at(0.0, 0.05, 0.0), at(0.5, 0.1, 0.5), color);
    upright(
        it,
        at(0.0, 0.1, 0.0),
        &[
            (0.0, 0.18),
            (0.08, 0.13),
            (0.6, 0.1),
            (0.72, 0.15),
            (0.78, 0.24),
            (0.84, 0.24),
        ],
        16,
        color,
    );
    drum(it, at(0.0, 0.94, 0.0), (0.2, 0.012), BRASS);
    for (sin, cos, number) in turns(12) {
        if number != 6 {
            it.bar(
                at(sin * 0.14, 0.954, cos * 0.14),
                at(sin * 0.185, 0.954, cos * 0.185),
                0.004,
                4,
                DARK,
            );
        }
    }
    turned(it, at(0.0, 0.952, 0.0), (Vec3::Y, FRAC_PI_2), |it| {
        it.plate(
            Vec3::ZERO,
            &[(-0.12, 0.0), (0.12, 0.0), (0.12, 0.13)],
            0.008,
            (BRASS, BRASS),
        )
    });
}

/// A trellis with a climbing plant.
pub(crate) fn trellis(it: &mut Solid, color: Color) {
    slab(it, at(0.0, 0.18, 0.0), at(1.3, 0.36, 0.36), WOOD);
    it.block(at(0.0, 0.355, 0.0), at(1.2, 0.02, 0.28), EARTH);
    for (x, _, _) in each(6, 1) {
        slab(it, at(x * 0.22, 1.1, 0.1), at(0.035, 1.6, 0.02), color);
    }
    for (_, y, _) in each(1, 6) {
        slab(
            it,
            at(0.0, 1.16 + y * 0.25, 0.085),
            at(1.2, 0.035, 0.02),
            color,
        );
    }
    for number in 0..26_u8 {
        let (a, b) = (f32::from(number) * 2.39, f32::from(number) / 26.0);
        let x = a.sin() * (0.5 - 0.2 * b);
        let from = at(x, 0.45 + b * 1.3, 0.06);
        for (dx, dy) in [(0.12, 0.08), (-0.12, 0.05), (0.03, -0.13)] {
            leaf(
                it,
                from,
                from + at(dx, dy, -0.07),
                0.12,
                shade(LEAF, 0.9 + 0.2 * f32::from(number % 3)),
            );
        }
        if number % 2 == 0 {
            orb(
                it,
                from + at(0.04, 0.05, -0.09),
                cube(0.07),
                6,
                [0.55, 0.05, 0.3, 1.0],
            );
        }
    }
    settle(it);
}

/// A store for firewood.
pub(crate) fn log_store(it: &mut Solid, color: Color) {
    for (x, z) in corners(0.72, 0.24) {
        slab(
            it,
            at(x, 0.7 - z * 0.3, z),
            at(0.07, 1.4 - z * 0.6, 0.07),
            color,
        );
    }
    for y in [0.1, 0.13] {
        slab(it, at(0.0, y, 0.0), at(1.5, 0.03, 0.5), color);
    }
    turned(it, at(0.0, 1.45, 0.0), (Vec3::X, 0.28), |it| {
        slab(it, Vec3::ZERO, at(1.7, 0.04, 0.76), IRON)
    });
    for row in 0..8_u8 {
        for (x, _, number) in each(10 - row % 2, 1) {
            let y = 0.21 + 0.118 * f32::from(row);
            it.turned(
                (at(x * 0.136, y, 0.2), -Vec3::Z),
                &[
                    (0.0, 0.062),
                    (0.41 + 0.01 * f32::from((number + row) % 3), 0.062),
                ],
                6,
                if (number * 3 + row) % 4 == 0 {
                    CRUST
                } else {
                    WOOD
                },
            );
        }
    }
    settle(it);
}
