//! What people play with: sport, toys and music. Each stands on what is under it at zero, its
//! front away from the hand.

use super::{IRON, RUBBER, STEEL, WHITE, WOOD, at, lathe, lying};
use crate::solid::{Color, Solid, round, shade};
use ow_math::{Quat, Vec3};
use std::f32::consts::TAU;

const BRASS: Color = [0.62, 0.42, 0.12, 1.0];
const LEATHER: Color = [0.3, 0.13, 0.05, 1.0];
const STRING: Color = [0.7, 0.7, 0.66, 1.0];

/// An American football on a small stand.
pub(crate) fn gridiron_ball(it: &mut Solid, color: Color) {
    lathe(
        it,
        &[(0.0, 0.05), (0.012, 0.045), (0.02, 0.035)],
        10,
        RUBBER,
    );
    let rims = [
        (-0.14, 0.0),
        (-0.13, 0.024),
        (-0.095, 0.058),
        (-0.04, 0.083),
        (0.0, 0.087),
        (0.04, 0.083),
        (0.095, 0.058),
        (0.13, 0.024),
        (0.14, 0.0),
    ];
    it.turned((at(0.0, 0.1, 0.0), Vec3::X), &rims, 14, color);
    for x in [-0.082, 0.082] {
        it.turned(
            (at(x, 0.1, 0.0), Vec3::X),
            &[(-0.01, 0.069), (0.01, 0.069)],
            14,
            WHITE,
        );
    }
    it.block(at(0.0, 0.188, 0.0), at(0.09, 0.004, 0.006), WHITE);
    for lace in 0..5_u8 {
        it.block(
            at(-0.036 + 0.018 * f32::from(lace), 0.189, 0.0),
            at(0.005, 0.005, 0.03),
            WHITE,
        );
    }
}

/// A football of white and coloured panels on a small stand.
pub(crate) fn soccer_ball(it: &mut Solid, color: Color) {
    lathe(
        it,
        &[(0.0, 0.05), (0.012, 0.045), (0.02, 0.035)],
        10,
        RUBBER,
    );
    it.ball(at(0.0, 0.122, 0.0), Vec3::ONE * 0.22, 20, &|_| WHITE);
    // The twelve corners of an icosahedron have a dark panel each.
    let tall = std::f32::consts::GOLDEN_RATIO;
    for first in [-1.0_f32, 1.0] {
        for second in [-tall, tall] {
            for way in [
                at(0.0, first, second),
                at(first, second, 0.0),
                at(second, 0.0, first),
            ] {
                let way = way.normalize_or(Vec3::Y);
                it.turned(
                    (at(0.0, 0.122, 0.0) + way * 0.099, way),
                    &[(0.0, 0.041), (0.0125, 0.03)],
                    5,
                    color,
                );
            }
        }
    }
}

pub(crate) fn tennis_racket(it: &mut Solid, color: Color) {
    // Standing on its handle, its strings to the front.
    let head = at(0.0, 0.52, 0.0);
    it.hoop(&round(head, Vec3::Z, (0.115, 0.15), 24), 0.0085, 6, color);
    for line in 0..9_u8 {
        let share = (f32::from(line) - 4.0) / 5.0;
        let reach = (1.0 - share * share).sqrt();
        it.bar(
            at(share * 0.115, 0.52 - 0.15 * reach, 0.0),
            at(share * 0.115, 0.52 + 0.15 * reach, 0.0),
            0.0014,
            3,
            STRING,
        );
        it.bar(
            at(-0.115 * reach, 0.52 + share * 0.15, 0.0),
            at(0.115 * reach, 0.52 + share * 0.15, 0.0),
            0.0014,
            3,
            STRING,
        );
    }
    for x in [-1.0_f32, 1.0] {
        it.pipe(
            &[
                at(x * 0.01, 0.22, 0.0),
                at(x * 0.045, 0.33, 0.0),
                at(x * 0.07, 0.4, 0.0),
            ],
            0.0075,
            6,
            color,
        );
    }
    lathe(
        it,
        &[(0.0, 0.018), (0.01, 0.0155), (0.21, 0.014), (0.24, 0.012)],
        8,
        RUBBER,
    );
}

pub(crate) fn dumbbells(it: &mut Solid, color: Color) {
    for z in [-0.075, 0.075] {
        it.bar(at(-0.08, 0.055, z), at(0.08, 0.055, z), 0.014, 8, STEEL);
        for x in [-0.115, 0.115] {
            it.turned(
                (at(x, 0.055, z), Vec3::X),
                &[
                    (-0.035, 0.045),
                    (-0.027, 0.055),
                    (0.027, 0.055),
                    (0.035, 0.045),
                ],
                6,
                color,
            );
            it.turned(
                (at(x * 1.3, 0.055, z), Vec3::X),
                &[(-0.002, 0.024), (0.002, 0.024)],
                10,
                WHITE,
            );
        }
    }
}

pub(crate) fn kettlebell(it: &mut Solid, color: Color) {
    lathe(
        it,
        &[
            (0.0, 0.06),
            (0.01, 0.078),
            (0.08, 0.1),
            (0.14, 0.08),
            (0.17, 0.045),
            (0.18, 0.02),
        ],
        14,
        color,
    );
    it.pipe(
        &[
            at(-0.045, 0.145, 0.0),
            at(-0.066, 0.2, 0.0),
            at(-0.045, 0.245, 0.0),
            at(0.045, 0.245, 0.0),
            at(0.066, 0.2, 0.0),
            at(0.045, 0.145, 0.0),
        ],
        0.0155,
        8,
        STEEL,
    );
    lying(
        it,
        at(0.0, 0.085, -0.085),
        &[(0.0, 0.045), (0.0155, 0.042)],
        14,
        WHITE,
    );
}

pub(crate) fn boxing_gloves(it: &mut Solid, color: Color) {
    for (x, turn) in [(-0.085, 0.2), (0.085, -0.2)] {
        it.placed(
            at(x, 0.0, 0.0),
            Quat::from_axis_angle(Vec3::Y, turn),
            |it| {
                lathe(it, &[(0.0, 0.05), (0.09, 0.045), (0.1, 0.05)], 12, WHITE);
                it.ball(at(0.0, 0.19, -0.01), at(0.135, 0.2, 0.15), 14, &|_| color);
                it.ball(
                    at(0.055 * -turn.signum(), 0.165, -0.05),
                    at(0.06, 0.12, 0.07),
                    9,
                    &|_| shade(color, 0.8),
                );
                it.block(at(0.0, 0.05, -0.047), at(0.06, 0.03, 0.004), color);
            },
        );
    }
}

/// A mat rolled up with a strap round either end.
pub(crate) fn yoga_mat(it: &mut Solid, color: Color) {
    let turns: Vec<Vec3> = (0..40_u8)
        .map(|step| {
            let turn = f32::from(step) * 0.55;
            let out = 0.012 + 0.0018 * f32::from(step);
            at(
                0.0,
                0.075 + out * 0.86 * turn.cos(),
                out * 0.86 * turn.sin(),
            )
        })
        .collect();
    it.bar(
        at(-0.305, 0.075, 0.0),
        at(0.305, 0.075, 0.0),
        0.073,
        18,
        color,
    );
    for x in [-0.306, 0.306] {
        let ring: Vec<Vec3> = turns.iter().map(|place| *place + Vec3::X * x).collect();
        it.pipe(&ring, 0.0025, 3, shade(color, 0.45));
    }
    for x in [-0.18, 0.18] {
        it.bar(
            at(x - 0.015, 0.075, 0.0),
            at(x + 0.015, 0.075, 0.0),
            0.075,
            18,
            RUBBER,
        );
    }
}

pub(crate) fn swim_fins(it: &mut Solid, color: Color) {
    for (x, lean) in [(-0.11, 0.04), (0.11, -0.04)] {
        it.placed(
            at(x, 0.0, 0.0),
            Quat::from_axis_angle(Vec3::Z, lean),
            |it| {
                it.plate(
                    at(0.0, 0.33, 0.0),
                    &[
                        (-0.045, -0.2),
                        (-0.1, 0.26),
                        (-0.05, 0.29),
                        (0.0, 0.27),
                        (0.05, 0.29),
                        (0.1, 0.26),
                        (0.045, -0.2),
                    ],
                    0.012,
                    (color, shade(color, 0.5)),
                );
                for rib in [-1.0_f32, 0.0, 1.0] {
                    it.bar(
                        at(rib * 0.035, 0.16, -0.006),
                        at(rib * 0.085, 0.58, -0.006),
                        0.005,
                        4,
                        shade(color, 0.5),
                    );
                }
                it.ball(at(0.0, 0.11, -0.005), at(0.115, 0.22, 0.085), 12, &|_| {
                    RUBBER
                });
            },
        );
    }
}

/// A short board to ride waves lying down.
pub(crate) fn bodyboard(it: &mut Solid, color: Color) {
    let outline = [
        (-0.2, 0.0),
        (-0.27, 0.3),
        (-0.26, 0.75),
        (-0.15, 0.99),
        (0.0, 1.03),
        (0.15, 0.99),
        (0.26, 0.75),
        (0.27, 0.3),
        (0.2, 0.0),
        (0.0, 0.05),
    ];
    let half: Vec<(f32, f32)> = outline
        .iter()
        .map(|(x, y)| (*x * 0.72, 0.52 + (*y - 0.52) * 0.74))
        .collect();
    it.plate(at(0.0, 0.0, 0.0), &outline, 0.05, (color, WHITE));
    it.plate(at(0.0, 0.0, 0.0), &half, 0.055, (shade(color, 1.7), WHITE));
    it.plate(
        at(0.0, 0.0, 0.0),
        &[(-0.12, 0.45), (0.0, 0.75), (0.12, 0.45), (0.0, 0.52)],
        0.06,
        (color, color),
    );
}

pub(crate) fn roller_skates(it: &mut Solid, color: Color) {
    for x in [-0.075, 0.075] {
        it.bevelled(at(x, 0.07, 0.0), at(0.07, 0.016, 0.28), 0.004, STEEL);
        for z in [-0.09, 0.09] {
            it.bar(
                at(x - 0.052, 0.03, z),
                at(x + 0.052, 0.03, z),
                0.008,
                5,
                STEEL,
            );
            for side in [-1.0_f32, 1.0] {
                it.bar(
                    at(x + side * 0.03, 0.03, z),
                    at(x + side * 0.058, 0.03, z),
                    0.03,
                    10,
                    shade(color, 1.6),
                );
            }
        }
        it.ball(at(x, 0.115, -0.07), at(0.09, 0.085, 0.15), 10, &|_| color);
        it.bevelled(at(x, 0.125, 0.055), at(0.08, 0.1, 0.17), 0.024, color);
        it.turned(
            (at(x, 0.13, 0.075), Vec3::Y),
            &[(0.0, 0.04), (0.15, 0.048), (0.15, 0.038), (0.13, 0.036)],
            12,
            color,
        );
        it.ball(at(x, 0.055, -0.145), at(0.04, 0.04, 0.03), 7, &|_| RUBBER);
        for lace in 0..5_u8 {
            it.block(
                at(
                    x,
                    0.155 + 0.026 * f32::from(lace),
                    -0.014 + 0.007 * f32::from(lace),
                ),
                at(0.05, 0.006, 0.03),
                WHITE,
            );
        }
    }
}

pub(crate) fn kick_scooter(it: &mut Solid, color: Color) {
    it.bevelled(at(0.0, 0.12, 0.06), at(0.13, 0.03, 0.56), 0.008, color);
    it.block(at(0.0, 0.1365, 0.06), at(0.1, 0.003, 0.48), RUBBER);
    for z in [-0.4, 0.4] {
        it.turned(
            (at(0.0, 0.1, z), Vec3::X),
            &[(-0.016, 0.08), (-0.012, 0.1), (0.012, 0.1), (0.016, 0.08)],
            18,
            RUBBER,
        );
        it.turned(
            (at(0.0, 0.1, z), Vec3::X),
            &[(-0.018, 0.05), (0.018, 0.05)],
            12,
            STEEL,
        );
    }
    it.pipe(
        &[
            at(0.0, 0.12, -0.2),
            at(0.0, 0.17, -0.27),
            at(0.0, 0.3, -0.33),
        ],
        0.02,
        8,
        color,
    );
    it.bar(at(0.0, 0.1, -0.4), at(0.0, 1.0, -0.27), 0.017, 8, STEEL);
    it.bar(at(-0.22, 1.0, -0.27), at(0.22, 1.0, -0.27), 0.012, 8, STEEL);
    for x in [-1.0_f32, 1.0] {
        it.bar(
            at(x * 0.12, 1.0, -0.27),
            at(x * 0.24, 1.0, -0.27),
            0.017,
            8,
            RUBBER,
        );
    }
    it.bevelled(at(0.0, 0.215, 0.36), at(0.06, 0.012, 0.14), 0.003, color);
}

/// A bear stuffed with wool, sitting.
pub(crate) fn teddy_bear(it: &mut Solid, color: Color) {
    let pale = shade(color, 1.7);
    it.ball(at(0.0, 0.125, 0.0), at(0.18, 0.22, 0.16), 14, &|_| color);
    it.ball(at(0.0, 0.12, -0.05), at(0.11, 0.14, 0.08), 10, &|_| pale);
    it.ball(at(0.0, 0.285, -0.005), at(0.16, 0.145, 0.145), 14, &|_| {
        color
    });
    it.ball(at(0.0, 0.265, -0.07), at(0.075, 0.06, 0.05), 9, &|_| pale);
    it.ball(at(0.0, 0.278, -0.094), at(0.026, 0.018, 0.014), 6, &|_| {
        RUBBER
    });
    for x in [-1.0_f32, 1.0] {
        it.ball(
            at(x * 0.062, 0.352, 0.0),
            at(0.058, 0.058, 0.03),
            9,
            &|_| color,
        );
        it.ball(
            at(x * 0.062, 0.352, -0.011),
            at(0.034, 0.034, 0.016),
            7,
            &|_| pale,
        );
        it.ball(at(x * 0.03, 0.305, -0.068), Vec3::ONE * 0.016, 6, &|_| {
            RUBBER
        });
        it.placed(
            at(x * 0.095, 0.165, -0.03),
            Quat::from_axis_angle(Vec3::Z, x * 0.6),
            |it| {
                it.ball(Vec3::ZERO, at(0.06, 0.14, 0.065), 9, &|_| color);
            },
        );
        it.ball(
            at(x * 0.062, 0.038, -0.09),
            at(0.072, 0.075, 0.15),
            9,
            &|_| color,
        );
        it.ball(
            at(x * 0.062, 0.042, -0.158),
            at(0.052, 0.055, 0.02),
            8,
            &|_| pale,
        );
    }
}

pub(crate) fn toy_car(it: &mut Solid, color: Color) {
    it.bevelled(at(0.0, 0.042, 0.0), at(0.09, 0.04, 0.2), 0.01, color);
    it.bevelled(
        at(0.0, 0.076, 0.012),
        at(0.078, 0.036, 0.1),
        0.012,
        [0.12, 0.2, 0.26, 1.0],
    );
    it.bevelled(at(0.0, 0.0935, 0.012), at(0.07, 0.008, 0.08), 0.003, color);
    for z in [-0.06, 0.06] {
        it.bar(at(-0.05, 0.021, z), at(0.05, 0.021, z), 0.021, 12, RUBBER);
        it.bar(at(-0.0515, 0.021, z), at(0.0515, 0.021, z), 0.01, 8, STEEL);
    }
    for x in [-0.03, 0.03] {
        it.ball(at(x, 0.045, -0.1), at(0.018, 0.016, 0.008), 6, &|_| {
            [0.9, 0.85, 0.6, 1.0]
        });
        it.block(
            at(x, 0.045, 0.1),
            at(0.02, 0.01, 0.004),
            [0.5, 0.02, 0.02, 1.0],
        );
    }
    it.block(at(0.0, 0.0625, -0.06), at(0.02, 0.0015, 0.07), WHITE);
}

pub(crate) fn toy_train(it: &mut Solid, color: Color) {
    let wheels = |it: &mut Solid, z: f32| {
        for x in [-1.0_f32, 1.0] {
            it.bar(
                at(x * 0.03, 0.018, z),
                at(x * 0.042, 0.018, z),
                0.018,
                10,
                RUBBER,
            );
        }
    };
    // The engine, its boiler to the front, and a wagon with bricks.
    it.bevelled(
        at(0.0, 0.034, -0.09),
        at(0.068, 0.018, 0.17),
        0.004,
        shade(color, 0.6),
    );
    lying(
        it,
        at(0.0, 0.069, -0.05),
        &[(0.0, 0.028), (0.11, 0.028), (0.118, 0.022)],
        12,
        color,
    );
    it.bevelled(at(0.0, 0.085, -0.026), at(0.066, 0.085, 0.05), 0.005, color);
    it.bevelled(at(0.0, 0.132, -0.026), at(0.08, 0.01, 0.066), 0.003, BRASS);
    it.turned(
        (at(0.0, 0.09, -0.135), Vec3::Y),
        &[(0.0, 0.009), (0.03, 0.01), (0.04, 0.016)],
        8,
        BRASS,
    );
    for z in [-0.145, -0.09, -0.035] {
        wheels(it, z);
    }
    it.bar(at(0.0, 0.03, -0.01), at(0.0, 0.03, 0.04), 0.004, 5, STEEL);
    it.bevelled(at(0.0, 0.05, 0.1), at(0.068, 0.044, 0.13), 0.004, WOOD);
    for (x, z, tone) in [
        (-0.016, 0.07, color),
        (0.016, 0.1, [0.1, 0.3, 0.6, 1.0]),
        (-0.014, 0.13, [0.75, 0.55, 0.08, 1.0]),
    ] {
        it.placed(
            at(x, 0.08, z),
            Quat::from_axis_angle(Vec3::Y, z * 9.0),
            |it| {
                it.bevelled(Vec3::ZERO, Vec3::ONE * 0.03, 0.003, tone);
            },
        );
    }
    for z in [0.06, 0.14] {
        wheels(it, z);
    }
}

pub(crate) fn toy_robot(it: &mut Solid, color: Color) {
    let lit = [0.95, 0.75, 0.2, 1.0];
    for x in [-1.0_f32, 1.0] {
        it.bevelled(
            at(x * 0.034, 0.012, -0.008),
            at(0.05, 0.024, 0.08),
            0.005,
            shade(color, 0.5),
        );
        it.bar(
            at(x * 0.034, 0.02, 0.0),
            at(x * 0.034, 0.09, 0.0),
            0.014,
            8,
            STEEL,
        );
        it.bar(
            at(x * 0.06, 0.16, 0.0),
            at(x * 0.088, 0.16, 0.0),
            0.014,
            8,
            STEEL,
        );
        it.pipe(
            &[
                at(x * 0.086, 0.165, 0.0),
                at(x * 0.092, 0.12, -0.005),
                at(x * 0.086, 0.09, -0.04),
            ],
            0.01,
            7,
            STEEL,
        );
        it.ball(
            at(x * 0.086, 0.087, -0.046),
            at(0.03, 0.03, 0.03),
            8,
            &|_| shade(color, 0.5),
        );
        lying(
            it,
            at(x * 0.022, 0.235, -0.034),
            &[(0.0, 0.013), (0.008, 0.011)],
            10,
            lit,
        );
        it.bar(
            at(x * 0.046, 0.23, 0.0),
            at(x * 0.056, 0.23, 0.0),
            0.012,
            8,
            STEEL,
        );
    }
    it.bevelled(at(0.0, 0.135, 0.0), at(0.12, 0.1, 0.08), 0.008, color);
    it.bar(at(0.0, 0.18, 0.0), at(0.0, 0.2, 0.0), 0.02, 9, STEEL);
    it.bevelled(at(0.0, 0.228, 0.0), at(0.095, 0.065, 0.07), 0.008, color);
    it.block(at(0.0, 0.212, -0.036), at(0.04, 0.008, 0.004), RUBBER);
    it.bevelled(at(0.0, 0.145, -0.041), at(0.08, 0.05, 0.006), 0.002, IRON);
    for (dial, tone) in [
        (-0.024, [0.6, 0.05, 0.05, 1.0]),
        (0.0, lit),
        (0.024, [0.1, 0.5, 0.2, 1.0]),
    ] {
        lying(
            it,
            at(dial, 0.145, -0.043),
            &[(0.0, 0.009), (0.005, 0.007)],
            8,
            tone,
        );
    }
    it.bar(at(0.0, 0.26, 0.0), at(0.0, 0.3, 0.0), 0.002, 4, STEEL);
    it.ball(at(0.0, 0.305, 0.0), Vec3::ONE * 0.014, 6, &|_| lit);
}

/// A tower of bricks with rounded tops that hold each other.
pub(crate) fn toy_bricks(it: &mut Solid, color: Color) {
    let tones = [
        color,
        [0.05, 0.16, 0.5, 1.0],
        [0.75, 0.55, 0.04, 1.0],
        [0.06, 0.32, 0.12, 1.0],
        WHITE,
    ];
    let bricks = [
        (0.0, 0.0, 0.0, 0.0),
        (0.09, 0.0, 0.015, 0.0),
        (-0.045, 0.0, 0.07, 1.3),
        (0.045, 1.0, 0.0, 0.0),
        (0.0, 2.0, 0.0, 0.0),
        (0.012, 3.0, 0.0, 0.0),
        (0.1, 0.0, -0.06, 0.6),
    ];
    for (number, (x, row, z, turn)) in bricks.into_iter().enumerate() {
        let tone = tones[number % 5];
        it.placed(
            at(x, row * 0.04, z),
            Quat::from_axis_angle(Vec3::Y, turn),
            |it| {
                it.bevelled(at(0.0, 0.02, 0.0), at(0.08, 0.04, 0.04), 0.002, tone);
                for stud in 0..8_u8 {
                    let (sx, sz) = (f32::from(stud % 4) - 1.5, f32::from(stud / 4) - 0.5);
                    it.turned(
                        (at(sx * 0.02, 0.039, sz * 0.02), Vec3::Y),
                        &[(0.0, 0.0065), (0.008, 0.0065)],
                        6,
                        tone,
                    );
                }
            },
        );
    }
}

/// A globe that leans on its foot.
pub(crate) fn globe(it: &mut Solid, color: Color) {
    lathe(
        it,
        &[(0.0, 0.09), (0.015, 0.085), (0.025, 0.02), (0.07, 0.014)],
        14,
        color,
    );
    it.placed(
        at(0.0, 0.22, 0.0),
        Quat::from_axis_angle(Vec3::Z, -0.41),
        |it| {
            it.ball(Vec3::ZERO, Vec3::ONE * 0.28, 28, &|way| {
                let turn = way.x.atan2(way.z);
                let land = (turn * 2.0 + 0.6).sin()
                    + (turn * 3.0 + way.y * 5.0).sin() * 0.7
                    + (way.y * 4.0 - turn).cos() * 0.6;
                if way.y.abs() > 0.92 {
                    WHITE
                } else if land > 0.75 {
                    [0.2, 0.36, 0.1, 1.0]
                } else {
                    [0.05, 0.2, 0.42, 1.0]
                }
            });
            let arm: Vec<Vec3> = (0..11_u8)
                .map(|step| {
                    let (sin, cos) = (TAU * 0.5 * f32::from(step) / 10.0).sin_cos();
                    at(sin * 0.155, -cos * 0.155, 0.0)
                })
                .collect();
            it.pipe(&arm, 0.006, 6, BRASS);
        },
    );
}

/// The body of a guitar and its neck, standing on its end, for one with `pickups` or a hole.
pub(crate) fn guitar(it: &mut Solid, color: Color) {
    let side = [
        (0.0, 0.0),
        (0.12, 0.01),
        (0.175, 0.06),
        (0.185, 0.13),
        (0.155, 0.2),
        (0.125, 0.25),
        (0.135, 0.32),
        (0.13, 0.38),
        (0.085, 0.435),
        (0.03, 0.45),
    ];
    let outline: Vec<(f32, f32)> = side
        .iter()
        .copied()
        .chain(side.iter().rev().map(|(x, y)| (-x, *y)))
        .collect();
    it.plate(
        at(0.0, 0.0, 0.0),
        &outline,
        0.095,
        (color, shade(color, 0.4)),
    );
    lying(
        it,
        at(0.0, 0.29, -0.0465),
        &[(0.0, 0.054), (0.003, 0.054)],
        18,
        shade(WOOD, 0.6),
    );
    lying(
        it,
        at(0.0, 0.29, -0.0495),
        &[(0.0, 0.045), (0.001, 0.045)],
        18,
        RUBBER,
    );
    it.bevelled(
        at(0.0, 0.13, -0.052),
        at(0.15, 0.024, 0.012),
        0.003,
        shade(WOOD, 0.3),
    );
    it.bevelled(
        at(0.0, 0.64, -0.05),
        at(0.052, 0.5, 0.026),
        0.006,
        shade(WOOD, 0.45),
    );
    for fret in 0..10_u8 {
        it.block(
            at(0.0, 0.46 + 0.042 * f32::from(fret), -0.0635),
            at(0.05, 0.003, 0.002),
            STEEL,
        );
    }
    it.placed(
        at(0.0, 0.95, -0.038),
        Quat::from_axis_angle(Vec3::X, 0.18),
        |it| {
            it.bevelled(Vec3::ZERO, at(0.075, 0.15, 0.018), 0.004, shade(WOOD, 0.5));
            for peg in 0..6_u8 {
                let (x, y) = (
                    if peg < 3 { -1.0 } else { 1.0 },
                    0.045 * (f32::from(peg % 3) - 1.0),
                );
                it.bar(
                    at(x * 0.034, y, 0.0),
                    at(x * 0.056, y, 0.0),
                    0.007,
                    6,
                    STEEL,
                );
            }
        },
    );
    for string in 0..6_u8 {
        let x = (f32::from(string) - 2.5) * 0.0075;
        it.bar(at(x, 0.13, -0.06), at(x, 0.89, -0.066), 0.0009, 3, STRING);
    }
}

pub(crate) fn drum_kit(it: &mut Solid, color: Color) {
    let drum = |it: &mut Solid, foot: Vec3, way: Vec3, long: f32, radius: f32| {
        it.turned((foot, way), &[(0.0, radius), (long, radius)], 20, color);
        for end in [0.0, long] {
            it.turned(
                (foot + way * (end - 0.012), way),
                &[(0.0, radius + 0.008), (0.024, radius + 0.008)],
                20,
                STEEL,
            );
            it.turned(
                (foot + way * (end - 0.014), way),
                &[(0.0, radius - 0.01), (0.028, radius - 0.01)],
                20,
                WHITE,
            );
        }
    };
    drum(it, at(0.0, 0.28, 0.02), -Vec3::Z, 0.36, 0.27);
    drum(it, at(-0.19, 0.62, -0.1), Vec3::Y, 0.18, 0.14);
    drum(it, at(0.19, 0.62, -0.1), Vec3::Y, 0.18, 0.15);
    drum(it, at(0.5, 0.2, 0.15), Vec3::Y, 0.38, 0.19);
    drum(it, at(-0.42, 0.55, 0.2), Vec3::Y, 0.13, 0.17);
    for x in [-0.12, 0.12] {
        it.bar(at(x, 0.5, -0.14), at(x * 1.4, 0.68, -0.12), 0.012, 6, STEEL);
    }
    let stand = |it: &mut Solid, foot: Vec3, high: f32| {
        for leg in 0..3_u8 {
            let (sin, cos) = (TAU * f32::from(leg) / 3.0).sin_cos();
            it.bar(
                foot + Vec3::Y * 0.25,
                foot + at(sin * 0.17, 0.01, cos * 0.17),
                0.008,
                5,
                STEEL,
            );
        }
        it.bar(foot + Vec3::Y * 0.1, foot + Vec3::Y * high, 0.009, 6, STEEL);
    };
    stand(it, at(-0.42, 0.0, 0.2), 0.56);
    for (x, z, high, radius) in [(-0.62, -0.08, 0.92, 0.18), (0.55, -0.22, 1.14, 0.22)] {
        stand(it, at(x, 0.0, z), high);
        it.turned(
            (at(x, high - 0.01, z), at(-x * 0.12, 1.0, 0.1)),
            &[(0.0, radius), (0.012, radius * 0.4), (0.03, radius * 0.12)],
            20,
            BRASS,
        );
    }
    for (x, z) in [(0.35, 0.15), (0.6, 0.3), (0.6, 0.02)] {
        it.bar(at(x, 0.0, z), at(x, 0.35, z), 0.009, 6, STEEL);
    }
    // The stool behind.
    stand(it, at(0.0, 0.0, 0.56), 0.46);
    it.turned(
        (at(0.0, 0.45, 0.56), Vec3::Y),
        &[(0.0, 0.15), (0.05, 0.16), (0.07, 0.14)],
        16,
        RUBBER,
    );
}

/// A piano against a wall, its keys to whoever stands before it, with its stool.
pub(crate) fn piano(it: &mut Solid, color: Color) {
    it.bevelled(at(0.0, 0.6, 0.27), at(1.46, 1.2, 0.26), 0.01, color);
    it.bevelled(at(0.0, 1.215, 0.255), at(1.52, 0.03, 0.31), 0.008, color);
    for x in [-0.72, 0.72] {
        it.bevelled(at(x, 0.4, -0.02), at(0.06, 0.8, 0.36), 0.01, color);
    }
    it.bevelled(at(0.0, 0.67, -0.01), at(1.42, 0.08, 0.34), 0.008, color);
    it.block(at(0.0, 0.715, -0.075), at(1.32, 0.016, 0.15), WHITE);
    for key in 0..52_u8 {
        let x = -0.647 + 0.02538 * f32::from(key);
        if key < 51 {
            it.block(
                at(x + 0.0127, 0.7236, -0.075),
                at(0.0012, 0.002, 0.15),
                IRON,
            );
        }
        if !matches!(key % 7, 1 | 4) && key < 51 {
            it.block(at(x + 0.0127, 0.73, -0.045), at(0.013, 0.014, 0.09), RUBBER);
        }
    }
    it.placed(
        at(0.0, 0.98, 0.12),
        Quat::from_axis_angle(Vec3::X, 0.16),
        |it| {
            it.bevelled(Vec3::ZERO, at(0.7, 0.26, 0.014), 0.004, shade(color, 1.3));
            for x in [-0.11, 0.11] {
                it.block(at(x, 0.0, -0.009), at(0.21, 0.24, 0.003), WHITE);
                for row in 0..5_u8 {
                    it.block(
                        at(x, -0.08 + 0.04 * f32::from(row), -0.011),
                        at(0.17, 0.006, 0.001),
                        IRON,
                    );
                }
            }
        },
    );
    for x in [-0.06, 0.06] {
        it.bevelled(at(x, 0.05, 0.1), at(0.03, 0.012, 0.13), 0.004, BRASS);
    }
    it.bevelled(at(0.0, 0.5, -0.36), at(0.62, 0.07, 0.26), 0.02, LEATHER);
    for (x, z) in [(-0.27, -0.45), (0.27, -0.45), (-0.27, -0.27), (0.27, -0.27)] {
        it.bevelled(at(x, 0.23, z), at(0.04, 0.46, 0.04), 0.006, color);
    }
}

pub(crate) fn chess_set(it: &mut Solid, color: Color) {
    it.bevelled(
        at(0.0, 0.012, 0.0),
        at(0.4, 0.024, 0.4),
        0.004,
        shade(color, 0.6),
    );
    for square in 0..64_u8 {
        let (column, row) = (square % 8, square / 8);
        let (x, z) = (
            (f32::from(column) - 3.5) * 0.045,
            (f32::from(row) - 3.5) * 0.045,
        );
        if (column + row) % 2 == 0 {
            it.block(at(x, 0.0245, z), at(0.045, 0.002, 0.045), CREAM);
        }
        if (2..6).contains(&row) {
            continue;
        }
        let tone = if row < 2 {
            shade(color, 0.35)
        } else {
            [0.75, 0.66, 0.5, 1.0]
        };
        let high = match (row, column) {
            (1 | 6, _) => 0.036,
            (_, 0 | 7) => 0.042,
            (_, 3 | 4) => 0.068,
            _ => 0.052,
        };
        it.turned(
            (at(x, 0.025, z), Vec3::Y),
            &[
                (0.0, 0.015),
                (0.006, 0.013),
                (high * 0.65, 0.006),
                (high * 0.8, 0.011),
                (high, 0.004),
            ],
            6,
            tone,
        );
    }
}

const CREAM: Color = [0.8, 0.7, 0.5, 1.0];

/// A table with a green cloth, six pockets and balls set for the first shot.
pub(crate) fn pool_table(it: &mut Solid, color: Color) {
    for (x, z) in [(-0.6, -1.05), (0.6, -1.05), (-0.6, 1.05), (0.6, 1.05)] {
        it.turned(
            (at(x, 0.0, z), Vec3::Y),
            &[(0.0, 0.06), (0.05, 0.05), (0.5, 0.075), (0.62, 0.075)],
            10,
            color,
        );
    }
    it.bevelled(at(0.0, 0.68, 0.0), at(1.38, 0.18, 2.5), 0.012, color);
    it.block(
        at(0.0, 0.771, 0.0),
        at(1.2, 0.008, 2.3),
        [0.02, 0.24, 0.12, 1.0],
    );
    for x in [-0.645, 0.645] {
        for z in [-0.6, 0.6] {
            it.bevelled(
                at(x, 0.79, z),
                at(0.13, 0.05, 1.08),
                0.01,
                shade(color, 0.8),
            );
        }
    }
    for z in [-1.2, 1.2] {
        it.bevelled(
            at(0.0, 0.79, z),
            at(1.1, 0.05, 0.12),
            0.01,
            shade(color, 0.8),
        );
    }
    for (x, z) in [
        (-0.63, -1.19),
        (0.63, -1.19),
        (-0.65, 0.0),
        (0.65, 0.0),
        (-0.63, 1.19),
        (0.63, 1.19),
    ] {
        it.turned(
            (at(x, 0.755, z), Vec3::Y),
            &[(0.0, 0.066), (0.055, 0.066)],
            12,
            RUBBER,
        );
    }
    let tones = [
        [0.7, 0.5, 0.02, 1.0],
        [0.02, 0.08, 0.45, 1.0],
        [0.55, 0.03, 0.03, 1.0],
        [0.2, 0.04, 0.3, 1.0],
        [0.8, 0.25, 0.03, 1.0],
        [0.02, 0.25, 0.08, 1.0],
        RUBBER,
    ];
    let mut number = 0;
    for row in 0..5_u8 {
        for place in 0..=row {
            let x = (f32::from(place) - f32::from(row) * 0.5) * 0.058;
            it.ball(
                at(x, 0.803, -0.55 - 0.05 * f32::from(row)),
                Vec3::ONE * 0.057,
                8,
                &|_| tones[number % 7],
            );
            number += 1;
        }
    }
    it.ball(at(0.0, 0.803, 0.6), Vec3::ONE * 0.057, 10, &|_| WHITE);
    it.turned(
        (at(0.08, 0.815, 0.68), at(0.06, 0.03, 1.0)),
        &[(0.0, 0.006), (1.2 * 0.44, 0.014)],
        7,
        WOOD,
    );
}

pub(crate) fn easel(it: &mut Solid, color: Color) {
    for x in [-1.0_f32, 1.0] {
        it.bar(
            at(x * 0.3, 0.0, -0.12),
            at(x * 0.05, 1.7, 0.06),
            0.014,
            6,
            WOOD,
        );
    }
    it.bar(at(0.0, 0.0, 0.45), at(0.0, 1.62, 0.07), 0.014, 6, WOOD);
    it.bevelled(at(0.0, 0.68, -0.07), at(0.62, 0.03, 0.07), 0.006, WOOD);
    it.placed(
        at(0.0, 1.02, -0.055),
        Quat::from_axis_angle(Vec3::X, 0.1),
        |it| {
            it.bevelled(Vec3::ZERO, at(0.72, 0.62, 0.025), 0.004, WHITE);
            it.block(
                at(0.0, 0.14, -0.0135),
                at(0.66, 0.28, 0.002),
                shade(color, 1.7),
            );
            it.block(
                at(0.0, -0.14, -0.0135),
                at(0.66, 0.28, 0.002),
                shade(color, 0.5),
            );
            it.ball(at(0.16, 0.14, -0.014), at(0.12, 0.12, 0.006), 12, &|_| {
                [0.9, 0.45, 0.1, 1.0]
            });
            for (x, wide) in [(0.16, 0.13), (0.13, 0.08), (0.19, 0.1)] {
                it.ball(
                    at(x, -0.06 - wide * 0.8, -0.0145),
                    at(wide, 0.014, 0.004),
                    8,
                    &|_| [0.9, 0.6, 0.25, 1.0],
                );
            }
            it.placed(
                at(-0.18, 0.0, -0.0145),
                Quat::from_axis_angle(Vec3::Z, 0.785),
                |it| {
                    it.block(Vec3::ZERO, at(0.16, 0.16, 0.002), color);
                },
            );
        },
    );
}

pub(crate) fn telescope(it: &mut Solid, color: Color) {
    for leg in 0..3_u8 {
        let (sin, cos) = (TAU * (f32::from(leg) / 3.0 + 0.5)).sin_cos();
        it.bar(
            at(0.0, 0.95, 0.0),
            at(sin * 0.42, 0.0, cos * 0.42),
            0.015,
            6,
            WOOD,
        );
        it.bar(
            at(0.0, 0.45, 0.0),
            at(sin * 0.21, 0.48, cos * 0.21),
            0.006,
            5,
            STEEL,
        );
    }
    it.turned(
        (at(0.0, 0.93, 0.0), Vec3::Y),
        &[(0.0, 0.04), (0.06, 0.035), (0.1, 0.02)],
        10,
        RUBBER,
    );
    let (from, way) = (at(0.0, 0.92, 0.36), at(0.0, 0.42, -1.0));
    it.turned(
        (from, way),
        &[
            (0.0, 0.016),
            (0.05, 0.018),
            (0.06, 0.03),
            (0.2, 0.03),
            (0.21, 0.045),
            (0.75, 0.045),
            (0.76, 0.055),
            (0.88, 0.055),
            (0.88, 0.046),
            (0.8, 0.044),
        ],
        14,
        color,
    );
    it.turned((from, way), &[(0.3, 0.048), (0.33, 0.048)], 14, BRASS);
    it.turned(
        (from + at(0.0, 0.07, 0.0), way),
        &[(0.2, 0.011), (0.45, 0.014)],
        8,
        RUBBER,
    );
}
