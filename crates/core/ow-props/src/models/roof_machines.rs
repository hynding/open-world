//! Machines on flat roofs.

use super::bits::{BLUE, CONCRETE, CRUST, DARK, RED, YELLOW, each, turns, two_sided, upright};
use super::fits::{boxes, cans, labels, orbs, rings, rods};
use super::parts::WARNING;
use super::{IRON, STEEL, WHITE, at};
use crate::glow::SIGNAL_RED;
use crate::solid::{Color, Solid, shade};
use ow_math::Vec3;
use std::f32::consts::TAU;

/// A large air conditioner for a roof.
pub(crate) fn roof_air_unit(it: &mut Solid, color: Color) {
    boxes(it, IRON, &[[0.0, 0.0, 0.0, 2.2, 0.14, 1.3]]);
    it.bevelled(at(0.0, 0.74, 0.0), at(2.3, 1.2, 1.4), 0.03, color);
    boxes(
        it,
        shade(color, 0.8),
        &[[-0.55, 0.3, -0.71, 0.95, 0.8, 0.03]],
    );
    for level in 0..8_u8 {
        boxes(
            it,
            shade(color, 0.5),
            &[[
                -0.55,
                0.34 + f32::from(level) * 0.095,
                -0.73,
                0.9,
                0.03,
                0.02,
            ]],
        );
    }
    labels(it, shade(color, 0.9), &[[0.65, 0.75, -0.705, 0.7, 0.95]]);
    boxes(it, DARK, &[[0.95, 0.7, -0.72, 0.03, 0.12, 0.02]]);
    labels(it, YELLOW, &[[0.5, 1.05, -0.71, 0.12, 0.1]]);
    for x in [-0.55_f32, 0.55] {
        upright(
            it,
            at(x, 1.34, 0.0),
            &[(0.0, 0.48), (0.12, 0.46), (0.12, 0.42), (0.02, 0.42)],
            18,
            IRON,
        );
        for (sin, cos, _) in turns(5) {
            two_sided(
                it,
                &[
                    at(x, 1.4, 0.0),
                    at(x + sin * 0.4 - cos * 0.08, 1.38, cos * 0.4 + sin * 0.08),
                    at(x + sin * 0.4 + cos * 0.08, 1.43, cos * 0.4 - sin * 0.08),
                ],
                shade(color, 0.6),
            );
        }
        for ring_m in [0.15_f32, 0.3, 0.43] {
            rings(it, Vec3::Y, (ring_m, 0.006), IRON, &[[x, 1.455, 0.0]]);
        }
    }
    rods(
        it,
        0.03,
        shade(CRUST, 0.6),
        &[
            [1.15, 0.3, 0.3, 1.35, 0.3, 0.3],
            [1.35, 0.3, 0.3, 1.35, 0.0, 0.3],
        ],
    );
}

/// A bent duct that runs over a roof.
pub(crate) fn roof_duct_run(it: &mut Solid, color: Color) {
    boxes(it, color, &[[0.0, 0.3, 0.4, 3.0, 0.5, 0.6]]);
    boxes(it, shade(color, 0.95), &[[1.2, 0.3, -0.35, 0.6, 0.5, 1.0]]);
    boxes(it, color, &[[-1.2, 0.0, 0.4, 0.6, 0.3, 0.6]]);
    for (x, _, _) in each(5, 1) {
        boxes(
            it,
            shade(color, 0.75),
            &[[x * 0.58, 0.28, 0.4, 0.05, 0.54, 0.64]],
        );
    }
    boxes(
        it,
        shade(color, 0.75),
        &[
            [1.2, 0.28, -0.15, 0.64, 0.54, 0.05],
            [1.2, 0.28, -0.6, 0.64, 0.54, 0.05],
        ],
    );
    for x in [-0.5_f32, 0.5] {
        boxes(
            it,
            IRON,
            &[
                [x, 0.0, 0.2, 0.05, 0.3, 0.05],
                [x, 0.0, 0.6, 0.05, 0.3, 0.05],
                [x, 0.27, 0.4, 0.06, 0.04, 0.5],
            ],
        );
    }
    boxes(it, DARK, &[[1.2, 0.36, -0.86, 0.5, 0.38, 0.02]]);
    for level in 0..4_u8 {
        boxes(
            it,
            shade(color, 0.6),
            &[[1.2, 0.4 + f32::from(level) * 0.09, -0.875, 0.5, 0.02, 0.03]],
        );
    }
}

/// A row of pipes and turning vents.
pub(crate) fn row_of_roof_vents(it: &mut Solid, color: Color) {
    for (x, _, number) in each(4, 1) {
        let x = x * 0.55;
        upright(
            it,
            at(x, 0.0, 0.0),
            &[(0.0, 0.16), (0.03, 0.15), (0.06, 0.09)],
            12,
            shade(IRON, 3.0),
        );
        if number % 2 == 0 {
            cans(it, color, &[[x, 0.05, 0.0, 0.09, 0.4]]);
            it.ball(at(x, 0.6, 0.0), at(0.36, 0.34, 0.36), 14, &|way| {
                shade(
                    [0.66, 0.66, 0.64, 1.0],
                    if (way.x.atan2(way.z) * 9.0).sin() > 0.0 {
                        1.1
                    } else {
                        0.5
                    },
                )
            });
        } else {
            cans(it, color, &[[x, 0.05, 0.0, 0.07, 0.6]]);
            upright(it, at(x, 0.7, 0.0), &[(0.0, 0.15), (0.1, 0.03)], 12, color);
            for (sin, cos, _) in turns(3) {
                rods(
                    it,
                    0.008,
                    IRON,
                    &[[
                        x + sin * 0.07,
                        0.62,
                        cos * 0.07,
                        x + sin * 0.12,
                        0.71,
                        cos * 0.12,
                    ]],
                );
            }
        }
    }
}

/// A tower that cools water for a building.
pub(crate) fn roof_cooling_tower(it: &mut Solid, color: Color) {
    boxes(
        it,
        IRON,
        &[
            [0.9, 0.0, 0.9, 0.1, 0.35, 0.1],
            [-0.9, 0.0, 0.9, 0.1, 0.35, 0.1],
            [0.9, 0.0, -0.9, 0.1, 0.35, 0.1],
            [-0.9, 0.0, -0.9, 0.1, 0.35, 0.1],
        ],
    );
    it.bevelled(at(0.0, 1.35, 0.0), at(2.1, 2.0, 2.1), 0.03, color);
    for level in 0..9_u8 {
        boxes(
            it,
            shade(color, 0.55),
            &[
                [0.0, 0.5 + f32::from(level) * 0.12, 1.06, 1.9, 0.05, 0.05],
                [0.0, 0.5 + f32::from(level) * 0.12, -1.06, 1.9, 0.05, 0.05],
            ],
        );
    }
    for (x, _, _) in each(4, 1) {
        boxes(
            it,
            shade(color, 1.1),
            &[
                [x * 0.66, 0.4, 1.07, 0.04, 1.9, 0.03],
                [x * 0.66, 0.4, -1.07, 0.04, 1.9, 0.03],
            ],
        );
    }
    upright(
        it,
        at(0.0, 2.35, 0.0),
        &[(0.0, 0.9), (0.45, 0.8), (0.45, 0.74), (0.1, 0.78)],
        20,
        shade(color, 0.9),
    );
    for (sin, cos, _) in turns(6) {
        two_sided(
            it,
            &[
                at(0.0, 2.6, 0.0),
                at(sin * 0.72 - cos * 0.12, 2.56, cos * 0.72 + sin * 0.12),
                at(sin * 0.72 + cos * 0.12, 2.64, cos * 0.72 - sin * 0.12),
            ],
            shade(DARK, 3.0),
        );
    }
    it.pipe(
        &[
            at(1.05, 0.6, 0.5),
            at(1.4, 0.6, 0.5),
            at(1.4, 0.1, 0.5),
            at(1.4, 0.0, 0.5),
        ],
        0.08,
        6,
        BLUE,
    );
    rods(
        it,
        0.02,
        WARNING,
        &[
            [-0.9, 0.0, -1.12, -0.9, 2.4, -1.12],
            [-0.6, 0.0, -1.12, -0.6, 2.4, -1.12],
        ],
    );
    for level in 0..8_u8 {
        rods(
            it,
            0.014,
            WARNING,
            &[[
                -0.9,
                0.25 + f32::from(level) * 0.28,
                -1.12,
                -0.6,
                0.25 + f32::from(level) * 0.28,
                -1.12,
            ]],
        );
    }
}

/// A fan that blows out the air of a kitchen.
pub(crate) fn kitchen_exhaust_fan(it: &mut Solid, color: Color) {
    boxes(it, shade(color, 0.7), &[[0.0, 0.0, 0.0, 0.7, 0.35, 0.7]]);
    upright(
        it,
        at(0.0, 0.35, 0.0),
        &[
            (0.0, 0.3),
            (0.08, 0.5),
            (0.2, 0.52),
            (0.32, 0.42),
            (0.5, 0.3),
            (0.56, 0.12),
        ],
        18,
        color,
    );
    cans(it, shade(color, 0.5), &[[0.0, 0.9, 0.0, 0.1, 0.05]]);
    boxes(it, shade(CRUST, 0.3), &[[0.38, 0.1, 0.0, 0.06, 0.16, 0.4]]);
    rods(it, 0.02, IRON, &[[-0.3, 0.3, 0.3, -0.7, 0.05, 0.3]]);
}

/// Pipes on low stands across a roof.
pub(crate) fn roof_pipes(it: &mut Solid, color: Color) {
    rods(it, 0.05, color, &[[-1.6, 0.22, -0.3, 1.6, 0.22, -0.3]]);
    rods(it, 0.035, WHITE, &[[-1.6, 0.2, -0.14, 1.6, 0.2, -0.14]]);
    rods(
        it,
        0.06,
        STEEL,
        &[
            [-1.6, 0.23, 0.02, 1.1, 0.23, 0.02],
            [1.1, 0.23, 0.02, 1.1, 0.0, 0.02],
        ],
    );
    rods(it, 0.045, BLUE, &[[-1.6, 0.21, 0.24, 1.6, 0.21, 0.24]]);
    for (x, _, _) in each(3, 1) {
        boxes(it, IRON, &[[x * 1.2, 0.1, 0.0, 0.06, 0.05, 0.8]]);
        boxes(
            it,
            CONCRETE,
            &[
                [x * 1.2, 0.0, 0.3, 0.2, 0.1, 0.2],
                [x * 1.2, 0.0, -0.3, 0.2, 0.1, 0.2],
            ],
        );
    }
    upright(
        it,
        at(0.3, 0.3, 0.24),
        &[(0.0, 0.012), (0.1, 0.012), (0.1, 0.09), (0.12, 0.09)],
        12,
        RED,
    );
}

/// A mast of antennas with a red lamp.
pub(crate) fn roof_antenna_mast(it: &mut Solid, color: Color) {
    for (sin, cos, _) in turns(3) {
        rods(
            it,
            0.03,
            color,
            &[[sin * 0.5, 0.0, cos * 0.5, sin * 0.1, 5.6, cos * 0.1]],
        );
    }
    for level in 0..9_u8 {
        let (y, far) = (
            0.5 + f32::from(level) * 0.6,
            0.46 - f32::from(level) * 0.042,
        );
        for (sin, cos, number) in turns(3) {
            let next = (f32::from(number) + 1.0) * TAU / 3.0;
            let (a, b) = ((next).sin(), -(next).cos());
            rods(
                it,
                0.012,
                color,
                &[[sin * far, y, cos * far, a * far, y + 0.3, b * far]],
            );
        }
    }
    cans(it, color, &[[0.0, 5.5, 0.0, 0.03, 1.2]]);
    orbs(it, SIGNAL_RED, &[[0.0, 6.75, 0.0, 0.12, 0.16, 0.12]]);
    for (sin, cos, number) in turns(3) {
        boxes(
            it,
            WHITE,
            &[[
                sin * 0.35,
                4.2 + f32::from(number) * 0.1,
                cos * 0.35,
                0.16,
                0.9,
                0.1,
            ]],
        );
        rods(
            it,
            0.02,
            IRON,
            &[[0.0, 4.6, 0.0, sin * 0.35, 4.6, cos * 0.35]],
        );
    }
    it.turned(
        (at(0.0, 3.4, -0.35), -Vec3::Z),
        &[(0.0, 0.1), (0.1, 0.36), (0.14, 0.36)],
        16,
        WHITE,
    );
}

/// Satellite dishes side by side.
pub(crate) fn roof_dish_cluster(it: &mut Solid, color: Color) {
    for (x, z, size, number) in [
        (-0.7_f32, 0.0_f32, 0.55_f32, 0_u8),
        (0.35, 0.1, 0.7, 1),
        (1.15, -0.2, 0.4, 2),
    ] {
        boxes(it, CONCRETE, &[[x, 0.0, z, 0.5, 0.1, 0.5]]);
        cans(it, STEEL, &[[x, 0.1, z, 0.035, size + 0.2]]);
        let (foot, way) = (at(x, size + 0.3, z), at(0.15, 0.7, -0.7));
        it.turned(
            (foot, way),
            &[
                (0.0, size * 0.12),
                (size * 0.08, size * 0.5),
                (size * 0.24, size * 0.86),
                (size * 0.42, size),
                (size * 0.42, size * 0.96),
                (size * 0.26, size * 0.82),
                (size * 0.12, size * 0.45),
            ],
            16,
            shade(color, 1.0 - 0.1 * f32::from(number)),
        );
        let tip = foot + way.normalize_or(Vec3::Y) * size;
        it.bar(foot + at(0.0, 0.0, size * 0.1), tip, 0.014, 6, STEEL);
        it.ball(tip, at(0.1, 0.1, 0.1), 8, &|_| DARK);
    }
}

/// Four heat pumps in a row.
pub(crate) fn heat_pump_row(it: &mut Solid, color: Color) {
    for (x, _, _) in each(4, 1) {
        let x = x * 1.0;
        boxes(
            it,
            CONCRETE,
            &[
                [x, 0.0, 0.1, 0.7, 0.1, 0.08],
                [x, 0.0, -0.1, 0.7, 0.1, 0.08],
            ],
        );
        it.bevelled(at(x, 0.5, 0.0), at(0.86, 0.78, 0.34), 0.03, color);
        it.turned(
            (at(x - 0.12, 0.52, -0.168), -Vec3::Z),
            &[(0.0, 0.3), (0.012, 0.3)],
            18,
            DARK,
        );
        for a in 0..5_u8 {
            boxes(
                it,
                shade(color, 0.9),
                &[[
                    x - 0.12,
                    0.26 + f32::from(a) * 0.13,
                    -0.186,
                    0.5,
                    0.008,
                    0.01,
                ]],
            );
        }
        for (a, _, _) in each(5, 1) {
            boxes(
                it,
                shade(color, 0.9),
                &[[x - 0.12 + a * 0.12, 0.25, -0.186, 0.008, 0.54, 0.01]],
            );
        }
        rods(
            it,
            0.016,
            shade(WHITE, 0.5),
            &[[x + 0.4, 0.3, 0.17, x + 0.4, 0.06, 0.3]],
        );
    }
    rods(
        it,
        0.03,
        shade(WHITE, 0.5),
        &[[-1.9, 0.06, 0.3, 1.95, 0.06, 0.3]],
    );
}
