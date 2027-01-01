//! What stands in a park.

use super::bits::{
    BLUE, BRASS, CONCRETE, CREAM, CRUST, DARK, EARTH, GREEN, LEAF, RED, WALNUT, YELLOW, blades,
    cube, cushion, drum, each, label, orb, patch, rod, settle, slab, stone, stone_as, turned,
    turns, upright,
};
use super::{IRON, WHITE, WOOD, at};
use crate::glow::FIRE;
use crate::solid::{Color, Solid, round, shade};
use ow_math::Vec3;
use std::f32::consts::{FRAC_PI_2, TAU};

/// A seahorse on a spring to rock on.
pub(crate) fn spring_rider(it: &mut Solid, color: Color) {
    drum(it, Vec3::ZERO, (0.24, 0.04), IRON);
    let coil: Vec<Vec3> = (0..41_u8)
        .map(|step| {
            let share = f32::from(step) / 40.0;
            let (sin, cos) = (share * TAU * 5.0).sin_cos();
            at(sin * 0.09, 0.05 + share * 0.3, cos * 0.09)
        })
        .collect();
    it.pipe(&coil, 0.016, 6, RED);
    drum(it, at(0.0, 0.34, 0.0), (0.14, 0.04), IRON);
    let body = [
        (-0.33, 0.5),
        (-0.2, 0.4),
        (0.12, 0.4),
        (0.28, 0.52),
        (0.38, 0.74),
        (0.3, 0.72),
        (0.18, 0.62),
        (0.0, 0.58),
        (-0.14, 0.66),
        (-0.24, 0.74),
    ];
    turned(it, Vec3::ZERO, (Vec3::Y, -FRAC_PI_2), |it| {
        it.plate(Vec3::ZERO, &body, 0.1, (color, shade(color, 0.75)));
        it.plate(
            Vec3::ZERO,
            &[
                (-0.3, 0.52),
                (-0.16, 0.6),
                (-0.14, 0.86),
                (-0.22, 1.0),
                (-0.34, 1.0),
                (-0.42, 0.88),
                (-0.36, 0.78),
            ],
            0.1,
            (color, shade(color, 0.75)),
        );
        it.plate(
            Vec3::ZERO,
            &[(-0.36, 0.95), (-0.37, 0.86), (-0.56, 0.84), (-0.56, 0.9)],
            0.07,
            (color, shade(color, 0.75)),
        );
        for (x, y) in [(-0.1, 0.72), (-0.1, 0.84), (-0.16, 0.96)] {
            it.plate(
                at(x, y, 0.0),
                &[(0.0, -0.06), (0.08, 0.02), (0.0, 0.07), (-0.06, 0.0)],
                0.06,
                (YELLOW, YELLOW),
            );
        }
    });
    for side in [-1.0_f32, 1.0] {
        orb(
            it,
            at(side * 0.05, 0.92, -0.29),
            at(0.02, 0.05, 0.05),
            8,
            WHITE,
        );
        orb(
            it,
            at(side * 0.06, 0.92, -0.3),
            at(0.015, 0.025, 0.025),
            7,
            DARK,
        );
        rod(
            it,
            at(0.0, 0.76, -0.22),
            at(side * 0.19, 0.78, -0.2),
            0.017,
            RED,
        );
        rod(
            it,
            at(0.0, 0.46, -0.1),
            at(side * 0.2, 0.44, -0.1),
            0.02,
            RED,
        );
    }
    cushion(it, at(0.0, 0.6, 0.07), at(0.2, 0.05, 0.26), DARK);
    settle(it);
}

/// A chess table with seats.
pub(crate) fn stone_chess_table(it: &mut Solid, color: Color) {
    upright(
        it,
        Vec3::ZERO,
        &[
            (0.0, 0.26),
            (0.05, 0.26),
            (0.1, 0.13),
            (0.62, 0.13),
            (0.7, 0.22),
        ],
        16,
        color,
    );
    slab(it, at(0.0, 0.73, 0.0), at(0.86, 0.07, 0.86), color);
    for (x, z, number) in each(8, 8) {
        if (number % 8 + number / 8) % 2 == 0 {
            patch(it, (x * 0.065, z * 0.065), 0.767, (0.065, 0.065), DARK);
        }
    }
    for (x, z, tone) in [
        (-1.5, -3.5, DARK),
        (0.5, -2.5, DARK),
        (2.5, -1.5, DARK),
        (-0.5, 0.5, WHITE),
        (1.5, 1.5, WHITE),
        (-2.5, 3.5, WHITE),
        (0.5, 3.5, WHITE),
    ] {
        upright(
            it,
            at(x * 0.065, 0.769, z * 0.065),
            &[(0.0, 0.02), (0.01, 0.02), (0.02, 0.01), (0.05, 0.008)],
            9,
            tone,
        );
        orb(it, at(x * 0.065, 0.829, z * 0.065), cube(0.024), 7, tone);
    }
    for (sin, cos, _) in turns(4) {
        upright(
            it,
            at(sin * 0.82, 0.0, cos * 0.82),
            &[
                (0.0, 0.2),
                (0.05, 0.2),
                (0.12, 0.12),
                (0.34, 0.12),
                (0.38, 0.19),
                (0.45, 0.19),
            ],
            14,
            color,
        );
    }
    settle(it);
}

/// A round bed of flowers.
pub(crate) fn flower_bed(it: &mut Solid, color: Color) {
    for (sin, cos, number) in turns(18) {
        turned(it, Vec3::ZERO, (Vec3::Y, (-sin).atan2(-cos)), |it| {
            slab(
                it,
                at(0.0, 0.08, -0.95),
                at(0.32, 0.16, 0.1),
                shade(CONCRETE, 0.9 + 0.1 * f32::from(number % 3)),
            )
        });
    }
    upright(
        it,
        Vec3::ZERO,
        &[(0.0, 0.92), (0.1, 0.92), (0.2, 0.3)],
        18,
        EARTH,
    );
    for (radius, count, tone) in [
        (0.78_f32, 15_u8, color),
        (0.56, 11, YELLOW),
        (0.33, 7, WHITE),
    ] {
        for (sin, cos, number) in turns(count) {
            let foot = at(sin * radius, 0.12, cos * radius);
            let high = 0.26 - radius * 0.12 + 0.02 * f32::from(number % 3);
            orb(
                it,
                foot + Vec3::Y * 0.04,
                at(0.18, 0.14, 0.18),
                6,
                shade(LEAF, 1.2),
            );
            orb(
                it,
                foot + Vec3::Y * high,
                at(0.13, 0.09, 0.13),
                7,
                shade(tone, 0.9 + 0.1 * f32::from(number % 2)),
            );
        }
    }
    blades(it, at(0.0, 0.18, 0.0), 22, (0.3, 0.6), 0.06, LEAF);
    settle(it);
}

/// An arched bridge over a pond.
pub(crate) fn arched_bridge(it: &mut Solid, color: Color) {
    let rise = |z: f32| 0.5 - 0.5 * (z / 1.5) * (z / 1.5);
    for (_, z, _) in each(1, 20) {
        let along = z * 0.15;
        turned(
            it,
            at(0.0, rise(along) + 0.03, along),
            (Vec3::X, along * 0.42),
            |it| slab(it, Vec3::ZERO, at(1.1, 0.04, 0.14), WOOD),
        );
    }
    for x in [-0.5, 0.5] {
        let arc = |lift: f32| -> Vec<Vec3> {
            (0..13_u8)
                .map(|step| {
                    let z = -1.5 + 0.25 * f32::from(step);
                    at(x, rise(z) + lift, z)
                })
                .collect()
        };
        it.pipe(&arc(-0.02), 0.05, 7, color);
        it.pipe(&arc(0.85), 0.035, 7, color);
        it.pipe(&arc(0.45), 0.022, 6, color);
        for (_, z, _) in each(1, 7) {
            let z = z * 0.48;
            slab(it, at(x, rise(z) + 0.43, z), at(0.07, 0.92, 0.07), color);
        }
    }
    settle(it);
}

/// A signpost for walkers.
pub(crate) fn trail_signs(it: &mut Solid, color: Color) {
    rod(it, Vec3::ZERO, at(0.0, 2.1, 0.0), 0.05, color);
    orb(it, at(0.0, 2.1, 0.0), at(0.14, 0.1, 0.14), 9, color);
    for (y, side, turn, tone) in [
        (1.85, 1.0_f32, 0.2, GREEN),
        (1.6, -1.0, 0.1, YELLOW),
        (1.35, 1.0, -0.35, BLUE),
    ] {
        turned(it, at(0.0, y, -0.06), (Vec3::Y, turn), |it| {
            it.plate(
                Vec3::ZERO,
                &[
                    (-side * 0.1, -0.085),
                    (side * 0.5, -0.085),
                    (side * 0.62, 0.0),
                    (side * 0.5, 0.085),
                    (-side * 0.1, 0.085),
                ],
                0.03,
                (shade(color, 1.3), color),
            );
            label(it, (side * 0.22, 0.015), -0.017, (0.38, 0.03), WHITE);
            label(it, (side * 0.16, -0.035), -0.017, (0.25, 0.018), WHITE);
            label(it, (side * 0.47, 0.0), -0.017, (0.06, 0.06), tone);
        });
    }
    stone(it, at(0.0, 0.04, 0.0), at(0.4, 0.18, 0.36), 4, CONCRETE);
    settle(it);
}

/// A campfire in a ring of stones.
pub(crate) fn campfire_ring(it: &mut Solid, color: Color) {
    drum(it, Vec3::ZERO, (0.42, 0.02), EARTH);
    for (sin, cos, number) in turns(11) {
        stone(
            it,
            at(sin * 0.46, 0.07, cos * 0.46),
            at(0.25, 0.17 + 0.03 * f32::from(number % 3), 0.2),
            number,
            color,
        );
    }
    for (sin, cos, _) in turns(6) {
        rod(
            it,
            at(sin * 0.33, 0.04, cos * 0.33),
            at(-sin * 0.04, 0.4, -cos * 0.04),
            0.035,
            WALNUT,
        );
    }
    for (sin, cos, number) in turns(7) {
        let high = 0.34 + 0.07 * f32::from(number % 3);
        it.turned(
            (
                at(sin * 0.1, 0.05, cos * 0.1),
                at(sin * 0.15, 1.0, cos * 0.15),
            ),
            &[(0.0, 0.05), (high * 0.35, 0.07), (high, 0.004)],
            7,
            FIRE[usize::from(number % 3)],
        );
    }
    it.turned(
        (at(0.0, 0.05, 0.0), Vec3::Y),
        &[(0.0, 0.07), (0.2, 0.1), (0.62, 0.004)],
        8,
        FIRE[2],
    );
    settle(it);
}

/// A bandstand.
pub(crate) fn bandstand(it: &mut Solid, color: Color) {
    upright(
        it,
        Vec3::ZERO,
        &[(0.0, 2.1), (0.5, 2.1), (0.5, 2.18), (0.56, 2.18)],
        8,
        color,
    );
    for (sin, cos, number) in turns(8) {
        let (sin, cos) = (sin * 0.924 + cos * 0.383, cos * 0.924 - sin * 0.383);
        rod(
            it,
            at(sin * 1.95, 0.5, cos * 1.95),
            at(sin * 1.95, 2.95, cos * 1.95),
            0.06,
            color,
        );
        let (next_sin, next_cos) = {
            let (s, c) = (TAU * (f32::from(number) + 1.0) / 8.0).sin_cos();
            (s * 0.924 - c * 0.383, -c * 0.924 - s * 0.383)
        };
        let (a, b) = (
            at(sin * 1.95, 0.0, cos * 1.95),
            at(next_sin * 1.95, 0.0, next_cos * 1.95),
        );
        rod(it, a + Vec3::Y * 2.9, b + Vec3::Y * 2.9, 0.05, color);
        let gate = (a.z + b.z) < -3.0;
        if !gate {
            rod(it, a + Vec3::Y * 1.35, b + Vec3::Y * 1.35, 0.03, color);
            for step in 1..6_u8 {
                let on = a + (b - a) * (f32::from(step) / 6.0);
                it.bar(on + Vec3::Y * 0.55, on + Vec3::Y * 1.35, 0.014, 5, color);
            }
        }
    }
    upright(
        it,
        at(0.0, 2.92, 0.0),
        &[
            (0.0, 2.2),
            (0.06, 2.25),
            (0.75, 0.9),
            (1.05, 0.25),
            (1.1, 0.12),
            (1.3, 0.1),
            (1.45, 0.01),
        ],
        8,
        [0.12, 0.3, 0.27, 1.0],
    );
    slab(it, at(0.0, 0.14, -2.3), at(1.4, 0.28, 0.5), color);
    settle(it);
}

/// A round seat under a small roof.
pub(crate) fn shelter_seat(it: &mut Solid, color: Color) {
    upright(it, Vec3::ZERO, &[(0.0, 1.35), (0.08, 1.35)], 16, CONCRETE);
    rod(it, at(0.0, 0.08, 0.0), at(0.0, 2.4, 0.0), 0.11, color);
    for (sin, cos, _) in turns(8) {
        rod(
            it,
            at(sin * 0.08, 1.75, cos * 0.08),
            at(sin * 1.0, 2.33, cos * 1.0),
            0.03,
            color,
        );
        slab(
            it,
            at(sin * 0.62, 0.27, cos * 0.62),
            at(0.08, 0.38, 0.08),
            IRON,
        );
    }
    for radius in [0.5, 0.62, 0.74] {
        it.hoop(
            &round(at(0.0, 0.48, 0.0), Vec3::Y, (radius, radius), 16),
            0.05,
            6,
            color,
        );
    }
    upright(
        it,
        at(0.0, 2.3, 0.0),
        &[(0.0, 1.5), (0.05, 1.52), (0.6, 0.12), (0.7, 0.05)],
        16,
        CRUST,
    );
    settle(it);
}

/// A stone with a map of a park.
pub(crate) fn park_map_stone(it: &mut Solid, color: Color) {
    stone_as(
        it,
        at(0.0, 0.42, 0.1),
        at(1.3, 0.9, 0.7),
        (7, 14, 0.14),
        color,
    );
    turned(it, at(0.0, 0.72, -0.16), (Vec3::X, 0.95), |it| {
        slab(it, Vec3::ZERO, at(0.86, 0.6, 0.05), BRASS);
        label(it, (0.0, 0.0), -0.027, (0.78, 0.52), [0.3, 0.5, 0.25, 1.0]);
        label(it, (0.2, 0.08), -0.031, (0.22, 0.16), BLUE);
        label(it, (-0.1, 0.0), -0.031, (0.03, 0.5), CREAM);
        label(it, (0.0, -0.1), -0.031, (0.76, 0.03), CREAM);
        for (x, y) in [(-0.28, 0.14), (-0.25, -0.18), (0.1, -0.2), (0.3, -0.19)] {
            it.turned(
                (at(x, y, -0.029), -Vec3::Z),
                &[(0.0, 0.035), (0.006, 0.035)],
                9,
                LEAF,
            );
        }
        it.turned(
            (at(-0.1, -0.1, -0.031), -Vec3::Z),
            &[(0.0, 0.025), (0.01, 0.02)],
            9,
            RED,
        );
    });
    settle(it);
}
