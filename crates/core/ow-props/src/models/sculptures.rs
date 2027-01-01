//! Sculptures that show nobody.

use super::bits::{
    BLUE, BRASS, CONCRETE, GREEN, RED, YELLOW, cube, drum, each, orb, plinth, rod, settle, slab,
    thick_leaf, turned, turns, two_sided, upright,
};
use super::{IRON, STEEL, WHITE, at};
use crate::solid::{Color, Solid, shade};
use ow_math::Vec3;
use std::f32::consts::{PI, TAU};

/// A sculpture of three sails.
pub(crate) fn sail_sculpture(it: &mut Solid, color: Color) {
    drum(it, Vec3::ZERO, (1.1, 0.2), CONCRETE);
    for (number, (x, z, high, turn)) in [
        (-0.35, 0.2, 3.6, 0.3),
        (0.15, -0.1, 4.4, 0.0),
        (0.5, 0.3, 2.9, -0.35),
    ]
    .into_iter()
    .enumerate()
    {
        turned(it, at(x, 0.18, z), (Vec3::Y, turn), |it| {
            for step in 0..8_u8 {
                let edge = |share: f32| {
                    (
                        at(-0.06, high * share, 0.0),
                        at(
                            0.85 * (1.0 - share).powf(0.7) * (0.55 + 0.45 * (1.0 - share)),
                            high * share,
                            0.28 * (1.0 - share),
                        ),
                    )
                };
                let (a, b) = (edge(f32::from(step) / 8.0), edge(f32::from(step + 1) / 8.0));
                let tone = shade(color, 1.0 - 0.12 * number as f32);
                two_sided(it, &[a.0, a.1, b.1, b.0], tone);
            }
            rod(
                it,
                at(-0.06, 0.0, 0.0),
                at(-0.06, high + 0.05, 0.0),
                0.035,
                STEEL,
            );
        });
    }
    settle(it);
}

/// A sculpture of a wave.
pub(crate) fn wave_sculpture(it: &mut Solid, color: Color) {
    slab(it, at(0.0, 0.12, 0.0), at(2.6, 0.24, 1.1), CONCRETE);
    for (_, z, number) in each(1, 5) {
        let reach = 1.0 - 0.07 * z.abs();
        let path: Vec<Vec3> = (0..12_u8)
            .map(|step| {
                let turn = -0.4 + 4.6 * f32::from(step) / 11.0;
                let out = 0.95 - 0.055 * f32::from(step);
                at(
                    0.1 - out * turn.cos() * reach,
                    0.95 + (out * turn.sin() - 0.25) * reach,
                    z * 0.17,
                )
            })
            .collect();
        let path: Vec<Vec3> = std::iter::once(at(-1.15, 0.2, z * 0.17))
            .chain(path)
            .collect();
        it.pipe(&path, 0.06, 8, shade(color, 0.8 + 0.22 * f32::from(number)));
    }
    settle(it);
}

/// A leaning arch of steel.
pub(crate) fn arch_sculpture(it: &mut Solid, color: Color) {
    for side in [-1.0_f32, 1.0] {
        slab(it, at(side * 1.3, 0.08, 0.0), at(0.7, 0.16, 0.7), CONCRETE);
    }
    let path: Vec<Vec3> = (0..17_u8)
        .map(|step| {
            let (sin, cos) = (PI * f32::from(step) / 16.0).sin_cos();
            at(-1.3 * cos, 0.1 + sin * 3.0, sin * 0.7)
        })
        .collect();
    for off in [-0.16, 0.0, 0.16] {
        let path: Vec<Vec3> = path.iter().map(|place| *place + Vec3::Z * off).collect();
        it.pipe(&path, 0.09, 8, color);
    }
    settle(it);
}

/// A sculpture of stacked cubes.
pub(crate) fn cube_sculpture(it: &mut Solid, color: Color) {
    drum(it, Vec3::ZERO, (0.8, 0.14), CONCRETE);
    for (number, (y, size)) in [
        (0.55, 0.78),
        (1.2, 0.64),
        (1.74, 0.52),
        (2.17, 0.4),
        (2.5, 0.3),
    ]
    .into_iter()
    .enumerate()
    {
        turned(
            it,
            at(0.04 * number as f32, y, 0.0),
            (Vec3::Y, 0.5 * number as f32),
            |it| {
                slab(
                    it,
                    Vec3::ZERO,
                    cube(size),
                    [color, YELLOW, RED, WHITE, color][number],
                );
            },
        );
    }
    settle(it);
}

/// A spiral of steel.
pub(crate) fn spiral_sculpture(it: &mut Solid, color: Color) {
    drum(it, Vec3::ZERO, (0.95, 0.16), CONCRETE);
    let path: Vec<Vec3> = (0..64_u8)
        .map(|step| {
            let share = f32::from(step) / 63.0;
            let (sin, cos) = (share * TAU * 3.0).sin_cos();
            let out = 0.78 * (1.0 - share * 0.9);
            at(sin * out, 0.14 + share * 3.2, cos * out)
        })
        .collect();
    it.pipe(&path, 0.065, 9, color);
    orb(it, at(0.0, 3.45, 0.06), cube(0.34), 14, STEEL);
    settle(it);
}

/// A knot of stone.
pub(crate) fn knot_sculpture(it: &mut Solid, color: Color) {
    plinth(it, (0.9, 0.7, 0.9), [0.1, 0.1, 0.11, 1.0]);
    let path: Vec<Vec3> = (0..72_u8)
        .map(|step| {
            let turn = TAU * f32::from(step) / 72.0;
            let out = 2.0 + (3.0 * turn).cos();
            at(
                (2.0 * turn).cos() * out,
                (2.0 * turn).sin() * out,
                (3.0 * turn).sin() * 1.2,
            ) * 0.25
                + Vec3::Y * 1.5
        })
        .collect();
    it.hoop(&path, 0.15, 10, color);
    settle(it);
}

/// Great stones, one on another.
pub(crate) fn balanced_stones(it: &mut Solid, color: Color) {
    for (number, (x, y, wide, high)) in [
        (0.0, 0.35, 1.3, 0.75),
        (0.12, 0.98, 0.9, 0.62),
        (-0.05, 1.5, 0.7, 0.5),
        (0.06, 1.98, 0.42, 0.55),
        (-0.02, 2.38, 0.5, 0.3),
    ]
    .into_iter()
    .enumerate()
    {
        orb(
            it,
            at(x, y, 0.0),
            at(wide, high, wide * 0.82),
            14,
            shade(color, [1.0, 0.7, 1.25, 0.85, 1.1][number]),
        );
    }
    settle(it);
}

/// A tall flower of steel.
pub(crate) fn steel_flower(it: &mut Solid, color: Color) {
    drum(it, Vec3::ZERO, (0.55, 0.12), CONCRETE);
    it.pipe(
        &[
            at(0.0, 0.1, 0.0),
            at(0.08, 0.9, 0.0),
            at(0.02, 1.8, 0.0),
            at(-0.04, 2.7, 0.0),
        ],
        0.05,
        9,
        GREEN,
    );
    for (from, to) in [
        (at(0.08, 0.8, 0.0), at(0.75, 1.25, 0.1)),
        (at(0.05, 1.3, 0.0), at(-0.6, 1.8, -0.1)),
    ] {
        thick_leaf(it, from, to, 0.3, GREEN);
    }
    turned(it, at(-0.04, 2.75, -0.02), (Vec3::X, -0.9), |it| {
        for (sin, cos, number) in turns(14) {
            let (long, up) = if number % 2 == 0 {
                (0.75, 0.12)
            } else {
                (0.58, 0.24)
            };
            thick_leaf(
                it,
                at(sin * 0.1, 0.0, cos * 0.1),
                at(sin * long, up, cos * long),
                0.26,
                if number % 2 == 0 {
                    color
                } else {
                    shade(color, 1.4)
                },
            );
        }
        orb(it, at(0.0, 0.08, 0.0), at(0.34, 0.24, 0.34), 12, YELLOW);
    });
    settle(it);
}

/// A wheel that turns in the wind.
pub(crate) fn wind_spinner(it: &mut Solid, color: Color) {
    drum(it, Vec3::ZERO, (0.4, 0.1), CONCRETE);
    upright(
        it,
        at(0.0, 0.08, 0.0),
        &[(0.0, 0.05), (2.4, 0.035)],
        9,
        IRON,
    );
    rod(it, at(0.0, 2.44, 0.06), at(0.0, 2.44, -0.2), 0.03, IRON);
    for (ring, z, count) in [(0.85, -0.08, 12_u8), (0.5, -0.18, 8)] {
        for (sin, cos, number) in turns(count) {
            let way = at(sin, -cos, 0.0);
            let side = at(cos, sin, 0.0);
            let middle = at(0.0, 2.44, z);
            let (root, tip) = (middle + way * 0.08, middle + way * ring);
            let lean = Vec3::Z * if count == 12 { 0.07 } else { -0.07 };
            two_sided(
                it,
                &[
                    root,
                    middle + way * (ring * 0.62) + side * 0.1 + lean,
                    tip,
                    middle + way * (ring * 0.62) - side * 0.1 - lean,
                ],
                if number % 2 == 0 {
                    color
                } else if count == 12 {
                    RED
                } else {
                    BLUE
                },
            );
        }
    }
    orb(it, at(0.0, 2.44, -0.2), cube(0.13), 10, BRASS);
    settle(it);
}
