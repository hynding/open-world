//! What stands on a square.

use super::bits::{
    BASIN, BRASS, CONCRETE, DARK, PANE, WALNUT, corners, cube, drum, each, label, orb, ring, rod,
    settle, slab, turned, turns, two_sided, upright,
};
use super::{IRON, WOOD, at};
use crate::glow::GLOW;
use crate::solid::{Color, Solid, round, shade};
use ow_math::Vec3;
use std::f32::consts::{FRAC_PI_2, PI};

/// An obelisk.
pub(crate) fn obelisk(it: &mut Solid, color: Color) {
    for (y, size) in [(0.1, 2.0), (0.3, 1.65), (0.5, 1.35)] {
        slab(it, at(0.0, y, 0.0), at(size, 0.2, size), shade(color, 0.9));
    }
    slab(it, at(0.0, 0.95, 0.0), at(0.95, 0.7, 0.95), color);
    let rim = |half: f32, y: f32| {
        [
            at(-half, y, -half),
            at(half, y, -half),
            at(half, y, half),
            at(-half, y, half),
        ]
    };
    for (low, high) in [((0.36, 1.3), (0.24, 4.6)), ((0.24, 4.6), (0.01, 5.0))] {
        let (a, b) = (rim(low.0, low.1), rim(high.0, high.1));
        for step in 0..4 {
            let next = (step + 1) % 4;
            it.face_from(
                at(0.0, 2.5, 0.0),
                &[a[step], a[next], b[next], b[step]],
                if low.1 > 4.0 { BRASS } else { color },
            );
        }
    }
    for (_, y, number) in each(1, 7) {
        let y = 2.9 + y * 0.4;
        label(
            it,
            (if number % 2 == 0 { -0.04 } else { 0.05 }, y),
            -0.36 + (y - 1.3) * 0.0364 - 0.001,
            (0.14, 0.1),
            shade(color, 0.55),
        );
    }
    label(it, (0.0, 0.98), -0.4775, (0.5, 0.3), BRASS);
    settle(it);
}

/// A statue of a horse.
pub(crate) fn horse_statue(it: &mut Solid, color: Color) {
    slab(it, at(0.0, 0.12, 0.0), at(1.3, 0.24, 2.4), CONCRETE);
    slab(
        it,
        at(0.0, 0.85, 0.0),
        at(1.0, 1.3, 2.05),
        shade(CONCRETE, 1.1),
    );
    slab(it, at(0.0, 1.54, 0.0), at(1.15, 0.12, 2.2), CONCRETE);
    label(it, (0.0, 0.95), -1.028, (0.5, 0.35), BRASS);
    turned(it, at(0.0, 2.72, 0.1), (Vec3::X, 0.24), |it| {
        orb(it, at(0.0, 0.0, 0.0), at(0.52, 0.58, 1.25), 14, color);
        orb(it, at(0.0, 0.05, 0.42), at(0.56, 0.62, 0.62), 12, color);
        orb(it, at(0.0, 0.02, -0.42), at(0.5, 0.62, 0.52), 12, color);
        it.turned(
            (at(0.0, 0.12, -0.5), at(0.0, 1.0, -0.62)),
            &[(0.0, 0.22), (0.35, 0.16), (0.72, 0.11)],
            12,
            color,
        );
        it.turned(
            (at(0.0, 0.76, -0.82), at(0.0, -0.55, -0.8)),
            &[(0.0, 0.12), (0.2, 0.13), (0.48, 0.07), (0.52, 0.05)],
            11,
            color,
        );
        for side in [-1.0_f32, 1.0] {
            it.turned(
                (at(side * 0.06, 0.84, -0.84), at(0.0, 1.0, 0.0)),
                &[(0.0, 0.03), (0.12, 0.004)],
                7,
                color,
            );
        }
        for step in 0..7_u8 {
            let share = f32::from(step) / 6.0;
            orb(
                it,
                at(0.0, 0.3 + share * 0.52, -0.42 - share * 0.34),
                at(0.06, 0.16, 0.16),
                7,
                shade(color, 0.7),
            );
        }
        it.pipe(
            &[
                at(0.0, 0.15, 0.68),
                at(0.0, 0.2, 0.86),
                at(0.0, -0.05, 1.02),
                at(0.0, -0.5, 1.05),
            ],
            0.07,
            8,
            shade(color, 0.7),
        );
    });
    for (x, path) in [
        (
            -0.16,
            [
                at(0.0, 2.6, 0.5),
                at(0.0, 2.15, 0.62),
                at(0.0, 1.85, 0.72),
                at(0.0, 1.62, 0.66),
            ],
        ),
        (
            0.16,
            [
                at(0.0, 2.6, 0.5),
                at(0.0, 2.15, 0.52),
                at(0.0, 1.85, 0.66),
                at(0.0, 1.62, 0.56),
            ],
        ),
        (
            -0.15,
            [
                at(0.0, 2.72, -0.35),
                at(0.0, 2.25, -0.38),
                at(0.0, 1.92, -0.36),
                at(0.0, 1.62, -0.38),
            ],
        ),
        (
            0.15,
            [
                at(0.0, 2.78, -0.4),
                at(0.0, 2.6, -0.78),
                at(0.0, 2.3, -0.82),
                at(0.0, 2.1, -0.68),
            ],
        ),
    ] {
        let path = path.map(|place| place + Vec3::X * x);
        it.pipe(&path, 0.075, 8, color);
        orb(it, path[3], at(0.17, 0.13, 0.19), 8, shade(color, 0.8));
        orb(it, path[0], at(0.26, 0.5, 0.36), 9, color);
    }
    settle(it);
}

/// A statue on a column.
pub(crate) fn hero_statue(it: &mut Solid, color: Color) {
    for (y, size) in [(0.12, 1.7), (0.36, 1.35)] {
        slab(it, at(0.0, y, 0.0), at(size, 0.24, size), CONCRETE);
    }
    upright(
        it,
        at(0.0, 0.48, 0.0),
        &[
            (0.0, 0.48),
            (0.12, 0.5),
            (0.2, 0.38),
            (2.4, 0.33),
            (2.48, 0.42),
            (2.6, 0.5),
            (2.7, 0.5),
        ],
        18,
        shade(CONCRETE, 1.15),
    );
    for side in [-1.0_f32, 1.0] {
        it.turned(
            (
                at(side * 0.1, 3.2, if side > 0.0 { -0.08 } else { 0.08 }),
                at(0.0, 1.0, 0.0),
            ),
            &[(0.0, 0.07), (0.4, 0.085), (0.8, 0.11)],
            10,
            color,
        );
        orb(
            it,
            at(side * 0.1, 3.22, if side > 0.0 { -0.13 } else { 0.03 }),
            at(0.14, 0.12, 0.3),
            8,
            color,
        );
    }
    it.turned(
        (at(0.0, 3.85, 0.0), Vec3::Y),
        &[
            (0.0, 0.2),
            (0.25, 0.18),
            (0.55, 0.24),
            (0.68, 0.14),
            (0.75, 0.07),
        ],
        13,
        color,
    );
    orb(it, at(0.0, 4.74, 0.0), at(0.24, 0.3, 0.26), 12, color);
    it.pipe(
        &[
            at(0.22, 4.42, 0.0),
            at(0.42, 4.6, -0.12),
            at(0.48, 4.95, -0.28),
        ],
        0.065,
        8,
        color,
    );
    orb(it, at(0.48, 4.98, -0.3), cube(0.13), 8, color);
    it.pipe(
        &[
            at(-0.22, 4.42, 0.0),
            at(-0.34, 4.18, 0.02),
            at(-0.28, 3.95, -0.14),
        ],
        0.065,
        8,
        color,
    );
    two_sided(
        it,
        &[
            at(-0.24, 4.5, 0.12),
            at(0.24, 4.5, 0.12),
            at(0.42, 3.3, 0.42),
            at(-0.42, 3.3, 0.36),
        ],
        shade(color, 0.75),
    );
    label(it, (0.0, 0.36), -0.678, (0.6, 0.14), BRASS);
    settle(it);
}

/// A wide fountain for a square.
pub(crate) fn plaza_fountain(it: &mut Solid, color: Color) {
    upright(
        it,
        Vec3::ZERO,
        &[
            (0.0, 2.2),
            (0.1, 2.25),
            (0.15, 2.1),
            (0.5, 2.1),
            (0.55, 2.2),
            (0.62, 2.2),
            (0.62, 1.98),
            (0.3, 1.95),
        ],
        24,
        color,
    );
    drum(it, at(0.0, 0.3, 0.0), (1.97, 0.15), BASIN);
    upright(
        it,
        at(0.0, 0.4, 0.0),
        &[
            (0.0, 0.42),
            (0.15, 0.3),
            (0.9, 0.2),
            (1.0, 0.3),
            (1.15, 0.98),
            (1.25, 1.02),
            (1.25, 0.93),
            (1.12, 0.85),
        ],
        20,
        color,
    );
    drum(it, at(0.0, 1.5, 0.0), (0.92, 0.06), BASIN);
    upright(
        it,
        at(0.0, 1.5, 0.0),
        &[
            (0.0, 0.2),
            (0.5, 0.12),
            (0.6, 0.16),
            (0.68, 0.42),
            (0.74, 0.44),
            (0.72, 0.36),
        ],
        16,
        color,
    );
    it.turned(
        (at(0.0, 2.15, 0.0), Vec3::Y),
        &[(0.0, 0.09), (0.5, 0.06), (1.0, 0.01)],
        8,
        [0.6, 0.72, 0.75, 1.0],
    );
    for (sin, cos, number) in turns(16) {
        it.pipe(
            &[
                at(sin * 1.0, 1.6, cos * 1.0),
                at(sin * 1.12, 1.35, cos * 1.12),
                at(sin * 1.18, 0.85, cos * 1.18),
                at(sin * 1.2, 0.4, cos * 1.2),
            ],
            0.018,
            4,
            [0.6, 0.72, 0.75, 1.0],
        );
        if number % 2 == 0 {
            it.pipe(
                &[
                    at(sin * 0.4, 2.2, cos * 0.4),
                    at(sin * 0.5, 2.05, cos * 0.5),
                    at(sin * 0.54, 1.55, cos * 0.54),
                ],
                0.014,
                4,
                [0.6, 0.72, 0.75, 1.0],
            );
        }
    }
    settle(it);
}

/// An old cannon.
pub(crate) fn old_cannon(it: &mut Solid, color: Color) {
    it.turned(
        (at(0.0, 0.78, 0.62), at(0.0, 0.12, -1.0)),
        &[
            (0.0, 0.05),
            (0.04, 0.13),
            (0.1, 0.15),
            (0.5, 0.14),
            (0.52, 0.16),
            (0.58, 0.16),
            (0.6, 0.13),
            (1.5, 0.09),
            (1.54, 0.12),
            (1.64, 0.12),
            (1.64, 0.06),
            (1.5, 0.055),
        ],
        16,
        color,
    );
    orb(it, at(0.0, 0.77, 0.66), cube(0.1), 9, color);
    for side in [-1.0_f32, 1.0] {
        ring(it, at(side * 0.38, 0.5, 0.0), Vec3::X, 0.46, 0.035, WALNUT);
        it.turned(
            (at(side * 0.38 - 0.06, 0.5, 0.0), Vec3::X),
            &[(0.0, 0.08), (0.12, 0.08)],
            12,
            IRON,
        );
        for (sin, cos, _) in turns(10) {
            it.bar(
                at(side * 0.38, 0.5, 0.0),
                at(side * 0.38, 0.5 + cos * 0.45, sin * 0.45),
                0.02,
                5,
                WOOD,
            );
        }
        turned(it, at(side * 0.19, 0.44, 0.6), (Vec3::X, 0.34), |it| {
            slab(it, Vec3::ZERO, at(0.08, 0.18, 1.5), WALNUT)
        });
    }
    rod(it, at(-0.45, 0.5, 0.0), at(0.45, 0.5, 0.0), 0.04, IRON);
    for (x, y, z) in [
        (0.62, 0.07, 0.6),
        (0.76, 0.07, 0.6),
        (0.69, 0.07, 0.72),
        (0.69, 0.18, 0.64),
    ] {
        orb(it, at(x, y, z), cube(0.14), 10, IRON);
    }
    settle(it);
}

/// A small clock tower.
pub(crate) fn clock_tower(it: &mut Solid, color: Color) {
    slab(it, at(0.0, 0.15, 0.0), at(1.7, 0.3, 1.7), CONCRETE);
    slab(it, at(0.0, 2.1, 0.0), at(1.2, 3.6, 1.2), color);
    for (x, z) in corners(0.58, 0.58) {
        slab(it, at(x, 2.1, z), at(0.16, 3.6, 0.16), CONCRETE);
    }
    slab(it, at(0.0, 3.95, 0.0), at(1.5, 0.14, 1.5), CONCRETE);
    slab(it, at(0.0, 4.6, 0.0), at(1.25, 1.2, 1.25), color);
    for side in 0..4_u8 {
        turned(
            it,
            Vec3::ZERO,
            (Vec3::Y, f32::from(side) * FRAC_PI_2),
            |it| {
                it.turned(
                    (at(0.0, 4.62, -0.626), -Vec3::Z),
                    &[(0.0, 0.46), (0.03, 0.46), (0.03, 0.41), (0.02, 0.41)],
                    20,
                    IRON,
                );
                it.turned(
                    (at(0.0, 4.62, -0.65), -Vec3::Z),
                    &[(0.0, 0.4), (0.002, 0.4)],
                    20,
                    GLOW,
                );
                for (sin, cos, _) in turns(12) {
                    label(
                        it,
                        (sin * 0.34, 4.62 + cos * 0.34),
                        -0.655,
                        (0.03, 0.05),
                        DARK,
                    );
                }
                it.bar(at(0.0, 4.62, -0.66), at(0.12, 4.78, -0.66), 0.014, 5, DARK);
                it.bar(at(0.0, 4.62, -0.66), at(-0.05, 4.93, -0.66), 0.01, 5, DARK);
                label(it, (0.0, 2.3), -0.603, (0.34, 1.1), DARK);
            },
        );
    }
    slab(it, at(0.0, 5.27, 0.0), at(1.5, 0.14, 1.5), CONCRETE);
    upright(
        it,
        at(0.0, 5.34, 0.0),
        &[
            (0.0, 0.92),
            (0.05, 0.92),
            (0.75, 0.25),
            (1.1, 0.06),
            (1.4, 0.01),
        ],
        8,
        [0.12, 0.3, 0.27, 1.0],
    );
    settle(it);
}

/// A sculpture of a whale's tail.
pub(crate) fn whale_sculpture(it: &mut Solid, color: Color) {
    drum(it, Vec3::ZERO, (0.95, 0.3), CONCRETE);
    upright(
        it,
        at(0.0, 0.3, 0.0),
        &[(0.0, 0.55), (0.5, 0.4), (1.1, 0.24), (1.6, 0.14)],
        14,
        color,
    );
    for side in [-1.0_f32, 1.0] {
        let fluke = [
            (0.0, 1.75),
            (side * 0.35, 1.95),
            (side * 0.85, 2.45),
            (side * 1.25, 2.6),
            (side * 1.0, 2.75),
            (side * 0.55, 2.55),
            (side * 0.0, 2.3),
        ];
        it.plate(Vec3::ZERO, &fluke, 0.14, (color, shade(color, 0.8)));
        for (x, _, _) in each(3, 1) {
            orb(
                it,
                at(side * (0.5 + x * 0.18), 0.34, -0.45 + x.abs() * 0.1),
                at(0.3, 0.16, 0.24),
                8,
                PANE,
            );
        }
    }
    label(it, (0.0, 0.16), -0.95, (0.4, 0.12), BRASS);
    settle(it);
}

/// A sculpture of a ball cut open.
pub(crate) fn sphere_sculpture(it: &mut Solid, color: Color) {
    slab(it, at(0.0, 0.2, 0.0), at(1.4, 0.4, 1.4), CONCRETE);
    orb(it, at(0.0, 1.45, 0.0), cube(1.3), 18, BRASS);
    for step in 0..7_u8 {
        let turn = f32::from(step) * PI / 7.0;
        let (sin, cos) = turn.sin_cos();
        it.hoop(
            &round(at(0.0, 1.45, 0.0), at(sin, 0.0, cos), (1.0, 1.0), 20),
            0.05,
            7,
            color,
        );
    }
    settle(it);
}

/// Tall chess pieces on a board.
pub(crate) fn giant_chess(it: &mut Solid, color: Color) {
    for (x, z, number) in each(6, 6) {
        it.block(
            at(x * 0.6, 0.03, z * 0.6),
            at(0.6, 0.06, 0.6),
            if (number % 6 + number / 6) % 2 == 0 {
                DARK
            } else {
                color
            },
        );
    }
    for (x, z, kind, tone) in [
        (-2.5, -2.5, 0_u8, DARK),
        (0.5, -2.5, 1, DARK),
        (1.5, -1.5, 2, DARK),
        (-1.5, -0.5, 2, DARK),
        (2.5, 2.5, 0, color),
        (-0.5, 2.5, 1, color),
        (0.5, 0.5, 2, color),
        (-1.5, 1.5, 2, color),
    ] {
        let foot = at(x * 0.6, 0.06, z * 0.6);
        match kind {
            0 => {
                upright(
                    it,
                    foot,
                    &[
                        (0.0, 0.2),
                        (0.08, 0.2),
                        (0.16, 0.12),
                        (0.5, 0.11),
                        (0.56, 0.18),
                        (0.72, 0.18),
                        (0.72, 0.12),
                        (0.66, 0.12),
                    ],
                    12,
                    tone,
                );
            }
            1 => {
                upright(
                    it,
                    foot,
                    &[
                        (0.0, 0.2),
                        (0.08, 0.2),
                        (0.18, 0.11),
                        (0.7, 0.08),
                        (0.76, 0.14),
                        (0.8, 0.09),
                        (0.98, 0.15),
                        (1.02, 0.06),
                    ],
                    12,
                    tone,
                );
                slab(it, foot + Vec3::Y * 1.12, at(0.05, 0.2, 0.05), tone);
                slab(it, foot + Vec3::Y * 1.13, at(0.16, 0.05, 0.05), tone);
            }
            _ => {
                upright(
                    it,
                    foot,
                    &[
                        (0.0, 0.17),
                        (0.07, 0.17),
                        (0.14, 0.1),
                        (0.36, 0.07),
                        (0.4, 0.12),
                    ],
                    12,
                    tone,
                );
                orb(it, foot + Vec3::Y * 0.5, cube(0.22), 10, tone);
            }
        }
    }
    settle(it);
}
