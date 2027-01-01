//! What stands on the quay of a harbour.

use super::bits::{
    BLUE, CONCRETE, CREAM, DARK, GREEN, ORANGE, PANE, RED, WALNUT, YELLOW, awning, corners, cube,
    drum, each, gable, gay, label, orb, ring, rod, settle, slab, stone_as, turned, turns,
    two_sided, upright, wheel,
};
use super::{IRON, STEEL, WHITE, WOOD, at};
use crate::glow::GLOW;
use crate::solid::{Color, Solid, round, shade};
use ow_math::Vec3;
use std::f32::consts::FRAC_PI_2;

/// A small crane on a quay.
pub(crate) fn quay_crane(it: &mut Solid, color: Color) {
    slab(it, at(0.0, 0.15, 0.0), at(1.3, 0.3, 1.3), CONCRETE);
    upright(
        it,
        at(0.0, 0.3, 0.0),
        &[
            (0.0, 0.34),
            (0.08, 0.34),
            (0.1, 0.2),
            (2.3, 0.17),
            (2.35, 0.24),
            (2.5, 0.24),
        ],
        14,
        color,
    );
    it.pipe(
        &[
            at(0.0, 2.5, 0.25),
            at(0.0, 3.4, -0.1),
            at(0.0, 3.95, -0.9),
            at(0.0, 4.1, -2.6),
        ],
        0.11,
        9,
        color,
    );
    rod(it, at(0.0, 2.4, -0.15), at(0.0, 3.85, -1.3), 0.05, STEEL);
    slab(it, at(0.0, 1.35, 0.32), at(0.5, 0.5, 0.36), IRON);
    it.turned(
        (at(-0.3, 1.75, 0.36), Vec3::X),
        &[
            (0.0, 0.2),
            (0.05, 0.2),
            (0.06, 0.13),
            (0.54, 0.13),
            (0.55, 0.2),
            (0.6, 0.2),
        ],
        14,
        STEEL,
    );
    rod(it, at(0.0, 1.9, 0.3), at(0.0, 4.02, -1.4), 0.01, IRON);
    it.turned(
        (at(-0.05, 4.02, -2.6), Vec3::X),
        &[(0.0, 0.14), (0.03, 0.1), (0.07, 0.1), (0.1, 0.14)],
        12,
        IRON,
    );
    rod(it, at(0.0, 4.0, -2.72), at(0.0, 2.1, -2.72), 0.01, IRON);
    slab(it, at(0.0, 2.05, -2.72), at(0.16, 0.24, 0.12), RED);
    it.pipe(
        &[
            at(0.0, 1.93, -2.72),
            at(0.0, 1.8, -2.72),
            at(0.0, 1.7, -2.66),
            at(0.0, 1.66, -2.76),
            at(0.0, 1.74, -2.84),
        ],
        0.022,
        7,
        STEEL,
    );
    settle(it);
}

/// A hoist that lifts boats out of the water.
pub(crate) fn boat_hoist(it: &mut Solid, color: Color) {
    for side in [-1.0_f32, 1.0] {
        for z in [-1.9, 1.9] {
            slab(it, at(side * 2.1, 2.3, z), at(0.24, 3.7, 0.24), color);
            turned(it, at(side * 2.1, 0.45, z), (Vec3::Y, 0.0), |it| {
                wheel(it, Vec3::ZERO, (0.45, 0.34), YELLOW)
            });
            slab(it, at(side * 2.1, 0.62, z), at(0.44, 0.34, 0.2), color);
            rod(
                it,
                at(side * 1.9, 4.1, z),
                at(side * 1.35, 1.9, z),
                0.02,
                IRON,
            );
        }
        slab(it, at(side * 2.1, 4.15, 0.0), at(0.28, 0.3, 4.3), color);
        slab(it, at(side * 2.1, 0.95, 0.0), at(0.18, 0.2, 3.7), color);
        slab(it, at(side * 2.14, 1.4, 0.3), at(0.4, 0.7, 1.0), YELLOW);
    }
    slab(it, at(0.0, 4.15, 1.9), at(4.3, 0.34, 0.28), color);
    for z in [-1.9, 1.9] {
        it.pipe(
            &[
                at(-1.35, 1.9, z),
                at(-1.1, 1.15, z),
                at(-0.5, 0.75, z),
                at(0.5, 0.75, z),
                at(1.1, 1.15, z),
                at(1.35, 1.9, z),
            ],
            0.05,
            7,
            YELLOW,
        );
    }
    label(it, (0.0, 4.15), 1.757, (1.6, 0.18), WHITE);
    settle(it);
}

/// A stack of lobster traps.
pub(crate) fn lobster_trap_stack(it: &mut Solid, color: Color) {
    for (x, y, number) in each(2, 3) {
        let (x, y) = (x * 0.62, 0.17 + (y + 1.0) * 0.36);
        if number == 5 {
            continue;
        }
        for z in [-0.42, 0.0, 0.42] {
            it.pipe(
                &[
                    at(x - 0.27, y - 0.16, z),
                    at(x - 0.27, y + 0.05, z),
                    at(x - 0.15, y + 0.16, z),
                    at(x + 0.15, y + 0.16, z),
                    at(x + 0.27, y + 0.05, z),
                    at(x + 0.27, y - 0.16, z),
                ],
                0.016,
                4,
                color,
            );
        }
        for (slat, _, _) in each(5, 1) {
            it.block(
                at(x + slat * 0.12, y - 0.165, 0.0),
                at(0.05, 0.02, 0.92),
                color,
            );
            let high = if slat.abs() > 1.5 { 0.08 } else { 0.17 };
            it.block(
                at(x + slat * 0.12, y + high, 0.0),
                at(0.045, 0.018, 0.92),
                color,
            );
        }
        for z in [-0.43, 0.43] {
            it.plate(
                at(x, y - 0.02, z),
                &[
                    (-0.26, -0.14),
                    (0.26, -0.14),
                    (0.26, 0.06),
                    (0.14, 0.16),
                    (-0.14, 0.16),
                    (-0.26, 0.06),
                ],
                0.01,
                (GREEN, GREEN),
            );
        }
    }
    upright(
        it,
        at(0.32, 0.92, 0.1),
        &[(0.0, 0.05), (0.05, 0.1), (0.2, 0.1), (0.25, 0.05)],
        10,
        RED,
    );
    rod(it, at(0.32, 1.15, 0.1), at(0.32, 1.35, 0.1), 0.015, WHITE);
    settle(it);
}

/// A heap of net floats.
pub(crate) fn buoy_heap(it: &mut Solid, color: Color) {
    for (number, (x, y, z)) in [
        (-0.4, 0.17, 0.1),
        (0.0, 0.17, 0.3),
        (0.38, 0.17, 0.05),
        (0.05, 0.17, -0.28),
        (-0.35, 0.17, -0.35),
        (-0.18, 0.42, 0.02),
        (0.2, 0.42, -0.05),
        (0.02, 0.64, 0.05),
    ]
    .into_iter()
    .enumerate()
    {
        let tone = [color, WHITE, YELLOW, color, BLUE, YELLOW, color, WHITE][number];
        turned(
            it,
            at(x, y, z),
            (at(1.0, 0.0, 0.6), number as f32 * 1.1),
            |it| {
                it.turned(
                    (at(0.0, -0.17, 0.0), Vec3::Y),
                    &[
                        (0.0, 0.05),
                        (0.06, 0.15),
                        (0.17, 0.17),
                        (0.28, 0.15),
                        (0.34, 0.05),
                    ],
                    12,
                    tone,
                );
                it.turned(
                    (at(0.0, -0.03, 0.0), Vec3::Y),
                    &[(0.0, 0.172), (0.06, 0.172)],
                    12,
                    shade(tone, 0.6),
                );
            },
        );
    }
    it.pipe(
        &[
            at(-0.6, 0.02, 0.4),
            at(-0.1, 0.02, 0.6),
            at(0.4, 0.02, 0.45),
            at(0.7, 0.02, 0.1),
            at(0.5, 0.02, -0.4),
        ],
        0.018,
        6,
        CREAM,
    );
    settle(it);
}

/// A large ship's propeller.
pub(crate) fn giant_propeller(it: &mut Solid, color: Color) {
    slab(it, at(0.0, 0.12, 0.0), at(1.3, 0.24, 0.8), CONCRETE);
    slab(it, at(0.0, 0.5, 0.2), at(0.3, 0.9, 0.24), CONCRETE);
    it.turned(
        (at(0.0, 1.35, 0.3), -Vec3::Z),
        &[(0.0, 0.2), (0.35, 0.24), (0.55, 0.16), (0.68, 0.03)],
        16,
        color,
    );
    for blade in 0..4_u8 {
        turned(
            it,
            at(0.0, 1.35, 0.05),
            (Vec3::Z, FRAC_PI_2 * f32::from(blade) + 0.4),
            |it| {
                turned(it, Vec3::ZERO, (Vec3::Y, 0.45), |it| {
                    it.plate(
                        Vec3::ZERO,
                        &[
                            (-0.1, 0.16),
                            (-0.34, 0.55),
                            (-0.36, 0.85),
                            (-0.1, 1.05),
                            (0.2, 1.0),
                            (0.32, 0.75),
                            (0.26, 0.45),
                            (0.1, 0.16),
                        ],
                        0.045,
                        (color, shade(color, 1.25)),
                    );
                });
            },
        );
    }
    settle(it);
}

/// A heap of anchor chain.
pub(crate) fn chain_heap(it: &mut Solid, color: Color) {
    for number in 0..24_u8 {
        let share = f32::from(number) / 24.0;
        let (sin, cos) = (f32::from(number) * 1.15).sin_cos();
        let out = 0.52 * (1.0 - share * 0.75);
        let middle = at(sin * out, 0.08 + share * 0.3, cos * out);
        let tilt = at(if number % 2 == 0 { 0.9 } else { 0.1 }, 1.0, 0.3 * cos);
        it.hoop(
            &round(middle, tilt, (0.14, 0.1), 10),
            0.032,
            5,
            shade(color, 0.8 + 0.1 * f32::from(number % 4)),
        );
    }
    settle(it);
}

/// A marker of a channel.
pub(crate) fn channel_marker(it: &mut Solid, color: Color) {
    upright(it, Vec3::ZERO, &[(0.0, 0.16), (3.0, 0.14)], 12, WALNUT);
    slab(it, at(0.0, 2.55, -0.16), at(0.95, 0.95, 0.04), color);
    slab(it, at(0.0, 2.55, -0.186), at(0.82, 0.82, 0.012), WHITE);
    slab(it, at(0.0, 2.55, -0.195), at(0.76, 0.76, 0.01), color);
    for (x, high) in [(-0.12, 0.42), (0.14, 0.42)] {
        slab(it, at(x, 2.55, -0.203), at(0.08, high, 0.008), WHITE);
    }
    slab(it, at(0.14, 2.55, -0.203), at(0.22, 0.08, 0.008), WHITE);
    drum(it, at(0.0, 3.0, 0.0), (0.2, 0.06), IRON);
    upright(
        it,
        at(0.0, 3.06, 0.0),
        &[(0.0, 0.08), (0.12, 0.09), (0.2, 0.04)],
        12,
        GREEN,
    );
    turned(it, at(0.16, 3.16, 0.0), (Vec3::Z, 0.5), |it| {
        slab(it, Vec3::ZERO, at(0.02, 0.24, 0.26), DARK)
    });
    settle(it);
}

/// A small harbor light.
pub(crate) fn harbor_light(it: &mut Solid, color: Color) {
    drum(it, Vec3::ZERO, (1.25, 0.25), CONCRETE);
    for (y, low, high, tone) in [
        (0.25, 0.95, 0.86, color),
        (1.25, 0.86, 0.78, RED),
        (2.25, 0.78, 0.7, color),
        (3.25, 0.7, 0.62, RED),
    ] {
        upright(it, at(0.0, y, 0.0), &[(0.0, low), (1.0, high)], 18, tone);
    }
    drum(it, at(0.0, 4.25, 0.0), (0.95, 0.1), IRON);
    for (sin, cos, _) in turns(10) {
        rod(
            it,
            at(sin * 0.9, 4.35, cos * 0.9),
            at(sin * 0.9, 4.8, cos * 0.9),
            0.012,
            IRON,
        );
        rod(
            it,
            at(sin * 0.47, 4.35, cos * 0.47),
            at(sin * 0.47, 5.15, cos * 0.47),
            0.02,
            IRON,
        );
    }
    ring(it, at(0.0, 4.8, 0.0), Vec3::Y, 0.9, 0.018, IRON);
    upright(
        it,
        at(0.0, 4.35, 0.0),
        &[(0.0, 0.44), (0.8, 0.44)],
        16,
        PANE,
    );
    upright(it, at(0.0, 4.35, 0.0), &[(0.0, 0.2), (0.85, 0.2)], 12, GLOW);
    upright(
        it,
        at(0.0, 5.13, 0.0),
        &[
            (0.0, 0.58),
            (0.06, 0.56),
            (0.42, 0.08),
            (0.5, 0.08),
            (0.56, 0.02),
        ],
        16,
        RED,
    );
    upright(
        it,
        at(0.0, 4.55, 0.0),
        &[(0.0, 0.446), (0.3, 0.446)],
        16,
        GLOW,
    );
    slab(it, at(0.0, 1.0, -0.86), at(0.62, 1.5, 0.16), GREEN);
    for y in [2.4, 3.5] {
        label(it, (0.0, y), -0.76 + (y - 2.4) * 0.085, (0.28, 0.4), DARK);
    }
    settle(it);
}

/// A hut that sells boat trips.
pub(crate) fn ticket_hut(it: &mut Solid, color: Color) {
    slab(it, at(0.0, 0.5, 0.0), at(2.0, 1.0, 1.6), color);
    for (x, z) in corners(0.95, 0.75) {
        slab(it, at(x, 1.6, z), at(0.1, 1.3, 0.1), WHITE);
    }
    slab(it, at(0.0, 1.6, 0.76), at(1.85, 1.2, 0.05), color);
    for side in [-1.0_f32, 1.0] {
        slab(it, at(side * 0.96, 1.6, 0.0), at(0.05, 1.2, 1.45), color);
    }
    slab(it, at(0.0, 1.04, -0.82), at(2.1, 0.06, 0.42), WOOD);
    slab(it, at(0.0, 1.3, 0.1), at(0.5, 0.5, 0.3), IRON);
    awning(it, at(0.0, 2.75, 0.0), (2.5, 2.3, 0.45), (BLUE, WHITE));
    slab(it, at(0.0, 2.2, 0.0), at(2.05, 0.08, 1.65), WHITE);
    label(it, (0.0, 0.5), -0.803, (1.4, 0.5), WHITE);
    for (x, _, number) in each(3, 1) {
        label(it, (x * 0.4, 0.5), -0.807, (0.28, 0.34), gay(number + 1));
    }
    slab(it, at(1.3, 0.55, -0.7), at(0.5, 0.9, 0.05), YELLOW);
    label(it, (1.3, 0.6), -0.728, (0.38, 0.5), DARK);
    slab(it, at(1.3, 0.12, -0.6), at(0.08, 0.24, 0.3), WOOD);
    settle(it);
}

/// Nets hung up to dry.
pub(crate) fn net_rack(it: &mut Solid, color: Color) {
    for x in [-1.3, 0.0, 1.3] {
        for side in [-1.0_f32, 1.0] {
            rod(it, at(x, 0.0, side * 0.5), at(x, 1.9, 0.0), 0.04, WOOD);
        }
    }
    rod(it, at(-1.5, 1.88, 0.0), at(1.5, 1.88, 0.0), 0.045, WOOD);
    let hang = |x: f32| 0.55 + 0.25 * (x * 2.6).sin().abs();
    for (x, _, _) in each(17, 1) {
        let x = x * 0.165;
        for side in [-1.0_f32, 1.0] {
            rod(
                it,
                at(x, 1.9, side * 0.05),
                at(x + 0.05, hang(x), side * 0.38),
                0.007,
                color,
            );
        }
    }
    for row in 0..7_u8 {
        let share = f32::from(row) / 6.0;
        for side in [-1.0_f32, 1.0] {
            let path: Vec<Vec3> = (0..9_u8)
                .map(|step| {
                    let x = -1.32 + 0.33 * f32::from(step);
                    at(
                        x,
                        1.9 + (hang(x) - 1.9) * share,
                        side * (0.05 + 0.33 * share),
                    )
                })
                .collect();
            it.pipe(&path, 0.007, 4, color);
        }
    }
    for (x, _, number) in each(7, 1) {
        orb(
            it,
            at(x * 0.38, 1.95, -0.07),
            cube(0.12),
            7,
            if number % 2 == 0 { ORANGE } else { CREAM },
        );
    }
    settle(it);
}

/// Sails rolled up on a rack.
pub(crate) fn sail_rack(it: &mut Solid, color: Color) {
    for x in [-1.0, 1.0] {
        for z in [-0.28, 0.28] {
            slab(it, at(x, 0.7, z), at(0.07, 1.4, 0.07), WOOD);
        }
        for y in [0.2, 0.65, 1.1] {
            slab(it, at(x, y, 0.0), at(0.07, 0.07, 0.62), WOOD);
        }
    }
    for (_, y, number) in each(1, 3) {
        for side in [-1.0_f32, 1.0] {
            let middle = at(0.0, 0.36 + (y + 1.0) * 0.45, side * 0.13);
            let tone = if (number + u8::from(side > 0.0)) % 3 == 0 {
                BLUE
            } else {
                color
            };
            it.bar(
                middle - Vec3::X * 1.35,
                middle + Vec3::X * 1.3,
                0.115,
                11,
                tone,
            );
            for x in [-0.8, -0.2, 0.4, 0.9] {
                it.turned(
                    (middle + Vec3::X * x, Vec3::X),
                    &[(0.0, 0.12), (0.04, 0.12)],
                    11,
                    RED,
                );
            }
        }
    }
    settle(it);
}

/// A board with the tides.
pub(crate) fn tide_board(it: &mut Solid, color: Color) {
    for x in [-0.55, 0.55] {
        slab(it, at(x, 1.05, 0.02), at(0.1, 2.1, 0.1), WALNUT);
    }
    slab(it, at(0.0, 1.5, -0.04), at(1.3, 1.0, 0.05), color);
    gable(it, at(0.0, 2.05, 0.0), (1.6, 0.3, 0.4), BLUE);
    label(it, (0.0, 1.9), -0.068, (1.1, 0.12), BLUE);
    for (_, y, number) in each(1, 5) {
        label(it, (-0.38, 1.47 + y * 0.13), -0.068, (0.34, 0.05), DARK);
        label(
            it,
            (0.1, 1.47 + y * 0.13),
            -0.068,
            (0.3 - 0.04 * f32::from(number % 3), 0.05),
            BLUE,
        );
        label(it, (0.46, 1.47 + y * 0.13), -0.068, (0.14, 0.05), RED);
    }
    settle(it);
}

/// Baskets of oysters.
pub(crate) fn oyster_baskets(it: &mut Solid, color: Color) {
    for (x, z, y) in [(-0.33, 0.0, 0.0), (0.33, 0.05, 0.0), (0.0, 0.08, 0.38)] {
        let foot = at(x, y, z);
        for level in 0..5_u8 {
            let y = 0.064 * f32::from(level);
            upright(
                it,
                foot + Vec3::Y * y,
                &[(0.0, 0.25), (0.03, 0.272), (0.06, 0.25)],
                14,
                shade(color, if level % 2 == 0 { 1.0 } else { 0.75 }),
            );
        }
        for number in 0..9_u8 {
            let (sin, cos) = (f32::from(number) * 2.4).sin_cos();
            let out = 0.062 * f32::from(number).sqrt();
            stone_as(
                it,
                foot + at(sin * out, 0.33, cos * out),
                at(0.13, 0.06, 0.1),
                (number, 6, 0.3),
                shade(CONCRETE, 0.7 + 0.12 * f32::from(number % 3)),
            );
        }
    }
    settle(it);
}

/// A barrel full of ropes.
pub(crate) fn rope_barrel(it: &mut Solid, color: Color) {
    upright(
        it,
        Vec3::ZERO,
        &[
            (0.0, 0.27),
            (0.2, 0.32),
            (0.42, 0.34),
            (0.64, 0.32),
            (0.82, 0.27),
            (0.82, 0.24),
            (0.7, 0.23),
        ],
        18,
        color,
    );
    for y in [0.14, 0.3, 0.54, 0.7] {
        let wide = 0.345 - (y - 0.42_f32).abs() * 0.13;
        upright(
            it,
            at(0.0, y - 0.015, 0.0),
            &[(0.0, wide), (0.03, wide)],
            18,
            IRON,
        );
    }
    for (x, z, tone) in [
        (-0.07, 0.03, CREAM),
        (0.08, -0.05, BLUE),
        (0.02, 0.1, ORANGE),
    ] {
        for turn in 0..2_u8 {
            ring(
                it,
                at(x, 0.8 + 0.035 * f32::from(turn), z),
                at(x, 1.0, z),
                0.13,
                0.019,
                tone,
            );
        }
    }
    it.pipe(
        &[
            at(0.1, 0.84, -0.1),
            at(0.25, 0.9, -0.18),
            at(0.34, 0.75, -0.22),
            at(0.38, 0.35, -0.24),
            at(0.42, 0.03, -0.3),
            at(0.6, 0.02, -0.34),
        ],
        0.018,
        6,
        BLUE,
    );
    settle(it);
}

/// A stone with an iron ring.
pub(crate) fn mooring_ring_stone(it: &mut Solid, color: Color) {
    stone_as(
        it,
        at(0.0, 0.3, 0.0),
        at(0.95, 0.64, 0.75),
        (5, 10, 0.1),
        color,
    );
    drum(it, at(0.0, 0.56, 0.0), (0.1, 0.06), IRON);
    orb(it, at(0.0, 0.66, 0.0), at(0.08, 0.14, 0.08), 8, IRON);
    ring(
        it,
        at(0.0, 0.6, -0.13),
        at(0.0, 1.0, -0.5),
        0.15,
        0.024,
        IRON,
    );
    it.pipe(
        &[
            at(0.0, 0.57, -0.28),
            at(0.1, 0.5, -0.42),
            at(0.16, 0.25, -0.5),
            at(0.28, 0.06, -0.58),
            at(0.45, 0.02, -0.61),
            at(0.65, 0.02, -0.6),
        ],
        0.022,
        6,
        CREAM,
    );
    settle(it);
}

/// A bell on a frame.
pub(crate) fn harbor_bell(it: &mut Solid, color: Color) {
    for side in [-1.0_f32, 1.0] {
        slab(it, at(side * 0.55, 1.0, 0.0), at(0.12, 2.0, 0.12), WALNUT);
        slab(it, at(side * 0.55, 0.06, 0.0), at(0.16, 0.12, 0.8), WALNUT);
        rod(
            it,
            at(side * 0.55, 0.1, -0.35),
            at(side * 0.55, 0.75, 0.0),
            0.035,
            WALNUT,
        );
    }
    slab(it, at(0.0, 1.98, 0.0), at(1.4, 0.14, 0.16), WALNUT);
    rod(it, at(0.0, 1.75, 0.0), at(0.0, 1.95, 0.0), 0.04, IRON);
    it.turned(
        (at(0.0, 1.8, 0.0), -Vec3::Y),
        &[
            (0.0, 0.05),
            (0.04, 0.13),
            (0.14, 0.18),
            (0.38, 0.23),
            (0.5, 0.32),
            (0.53, 0.32),
            (0.5, 0.27),
            (0.2, 0.15),
        ],
        18,
        color,
    );
    rod(it, at(0.0, 1.6, 0.0), at(0.0, 1.2, 0.0), 0.014, IRON);
    orb(it, at(0.0, 1.2, 0.0), cube(0.09), 9, IRON);
    rod(it, at(0.0, 1.16, 0.0), at(0.0, 0.75, 0.0), 0.012, CREAM);
    orb(it, at(0.0, 0.74, 0.0), at(0.05, 0.1, 0.05), 7, RED);
    settle(it);
}

/// Fish hung up to dry.
pub(crate) fn fish_drying_rack(it: &mut Solid, color: Color) {
    for side in [-1.0_f32, 1.0] {
        for z in [-0.4, 0.4] {
            rod(
                it,
                at(side * 0.9, 0.0, z),
                at(side * 0.9, 1.75, z * 0.3),
                0.035,
                color,
            );
        }
        rod(
            it,
            at(side * 0.9, 1.0, -0.3),
            at(side * 0.9, 1.0, 0.3),
            0.025,
            color,
        );
    }
    for (y, z) in [(1.68, 0.0), (1.0, -0.24), (1.0, 0.24)] {
        rod(it, at(-1.02, y, z), at(1.02, y, z), 0.022, color);
        for (x, _, number) in each(6, 1) {
            let top = at(x * 0.27, y - 0.02, z);
            let tone = shade([0.5, 0.42, 0.3, 1.0], 0.8 + 0.12 * f32::from(number % 3));
            it.turned(
                (top, -Vec3::Y),
                &[
                    (0.0, 0.012),
                    (0.05, 0.02),
                    (0.15, 0.05),
                    (0.32, 0.045),
                    (0.42, 0.012),
                ],
                8,
                tone,
            );
            it.plate(
                top + Vec3::Y * 0.0,
                &[(-0.05, 0.05), (0.0, -0.06), (0.05, 0.05), (0.0, 0.02)],
                0.008,
                (tone, tone),
            );
        }
    }
    settle(it);
}

/// A mast with signal flags.
pub(crate) fn signal_mast(it: &mut Solid, color: Color) {
    drum(it, Vec3::ZERO, (0.34, 0.18), CONCRETE);
    upright(
        it,
        at(0.0, 0.1, 0.0),
        &[
            (0.0, 0.08),
            (5.6, 0.045),
            (5.66, 0.09),
            (5.72, 0.09),
            (5.78, 0.03),
        ],
        10,
        color,
    );
    rod(it, at(-1.15, 4.2, 0.0), at(1.15, 4.2, 0.0), 0.035, color);
    for side in [-1.0_f32, 1.0] {
        rod(
            it,
            at(side * 1.1, 4.2, 0.0),
            at(side * 0.14, 0.9, 0.0),
            0.007,
            CREAM,
        );
        rod(
            it,
            at(side * 1.1, 4.2, 0.0),
            at(0.0, 5.5, 0.0),
            0.007,
            CREAM,
        );
        for step in 0..4_u8 {
            let share = (f32::from(step) + 0.35) / 4.4;
            let (x, y) = (side * (1.1 - 0.96 * share), 4.15 - 3.25 * share);
            let (one, other) = [(RED, WHITE), (BLUE, YELLOW), (YELLOW, DARK), (WHITE, BLUE)]
                [usize::from((step + u8::from(side > 0.0) * 2) % 4)];
            let wave = 0.05 * f32::from(step % 2);
            two_sided(
                it,
                &[
                    at(x, y, 0.0),
                    at(x - side * 0.1, y - 0.42, 0.0),
                    at(x + side * 0.14, y - 0.42, 0.1 + wave),
                    at(x + side * 0.26, y, 0.08 + wave),
                ],
                one,
            );
            two_sided(
                it,
                &[
                    at(x + side * 0.26, y, 0.08 + wave),
                    at(x + side * 0.14, y - 0.42, 0.1 + wave),
                    at(x + side * 0.4, y - 0.42, 0.04),
                    at(x + side * 0.52, y, 0.02),
                ],
                other,
            );
        }
    }
    settle(it);
}
