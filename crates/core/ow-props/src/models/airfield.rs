//! Lamps, signs and tools of an airfield.

use super::bits::{BRASS, CREAM, DARK, RED, YELLOW, settle, turned, turns, two_sided};
use super::fits::{boxes, labels, orbs, rods, wheels};
use super::parts::PANEL_BLUE;
use super::{IRON, RUBBER, STEEL, WHITE, WOOD, at};
use crate::solid::{Color, Solid};
use ow_math::Vec3;
use std::f32::consts::TAU;

/// A jet engine on a stand.
pub(crate) fn jet_engine_on_stand(it: &mut Solid, color: Color) {
    it.turned(
        (at(0.0, 1.35, -1.5), Vec3::Z),
        &[
            (0.0, 0.72),
            (0.1, 0.8),
            (0.9, 0.84),
            (1.5, 0.7),
            (1.6, 0.5),
            (2.3, 0.44),
            (2.6, 0.3),
            (3.0, 0.05),
        ],
        24,
        color,
    );
    it.turned(
        (at(0.0, 1.35, -1.52), -Vec3::Z),
        &[(0.0, 0.68), (0.01, 0.68)],
        24,
        DARK,
    );
    it.turned(
        (at(0.0, 1.35, -1.52), -Vec3::Z),
        &[(0.0, 0.2), (0.25, 0.02)],
        14,
        WHITE,
    );
    for number in 0..16_u8 {
        let (sin, cos) = (f32::from(number) * TAU / 16.0).sin_cos();
        two_sided(
            it,
            &[
                at(
                    sin * 0.15 - cos * 0.02,
                    1.35 + cos * 0.15 + sin * 0.02,
                    -1.56,
                ),
                at(sin * 0.66 - cos * 0.1, 1.35 + cos * 0.66 + sin * 0.1, -1.56),
                at(
                    sin * 0.66 + cos * 0.06,
                    1.35 + cos * 0.66 - sin * 0.06,
                    -1.53,
                ),
            ],
            STEEL,
        );
    }
    it.pipe(
        &[at(0.6, 1.2, 0.1), at(0.55, 0.95, 0.4), at(0.4, 1.0, 0.9)],
        0.03,
        6,
        BRASS,
    );
    boxes(it, YELLOW, &[[0.0, 0.25, 0.0, 1.3, 0.1, 2.6]]);
    boxes(
        it,
        YELLOW,
        &[
            [0.6, 0.35, 0.8, 0.1, 0.8, 0.1],
            [-0.6, 0.35, 0.8, 0.1, 0.8, 0.1],
            [0.6, 0.35, -0.8, 0.1, 0.8, 0.1],
            [-0.6, 0.35, -0.8, 0.1, 0.8, 0.1],
        ],
    );
    wheels(
        it,
        (0.14, 0.08),
        STEEL,
        &[
            [0.6, 0.14, 1.15],
            [-0.6, 0.14, 1.15],
            [0.6, 0.14, -1.15],
            [-0.6, 0.14, -1.15],
        ],
    );
}

/// A propeller on a wooden stand.
pub(crate) fn propeller_on_a_stand(it: &mut Solid, color: Color) {
    boxes(it, WOOD, &[[0.0, 0.0, 0.0, 1.1, 0.1, 0.7]]);
    rods(
        it,
        0.05,
        WOOD,
        &[
            [0.4, 0.1, 0.0, 0.1, 1.2, 0.0],
            [-0.4, 0.1, 0.0, -0.1, 1.2, 0.0],
        ],
    );
    it.turned(
        (at(0.0, 1.3, 0.1), -Vec3::Z),
        &[(0.0, 0.14), (0.2, 0.14), (0.4, 0.02)],
        14,
        RED,
    );
    for (sin, cos, _) in turns(3) {
        two_sided(
            it,
            &[
                at(sin * 0.1 - cos * 0.08, 1.3 + cos * 0.1 + sin * 0.08, -0.04),
                at(sin * 0.6 - cos * 0.12, 1.3 + cos * 0.6 + sin * 0.12, -0.08),
                at(
                    sin * 1.15 - cos * 0.05,
                    1.3 + cos * 1.15 + sin * 0.05,
                    -0.05,
                ),
                at(
                    sin * 1.15 + cos * 0.05,
                    1.3 + cos * 1.15 - sin * 0.05,
                    -0.03,
                ),
                at(sin * 0.6 + cos * 0.07, 1.3 + cos * 0.6 - sin * 0.07, -0.01),
                at(sin * 0.1 + cos * 0.08, 1.3 + cos * 0.1 - sin * 0.08, 0.0),
            ],
            color,
        );
        two_sided(
            it,
            &[
                at(
                    sin * 1.02 - cos * 0.07,
                    1.3 + cos * 1.02 + sin * 0.07,
                    -0.065,
                ),
                at(
                    sin * 1.15 - cos * 0.05,
                    1.3 + cos * 1.15 + sin * 0.05,
                    -0.06,
                ),
                at(
                    sin * 1.15 + cos * 0.05,
                    1.3 + cos * 1.15 - sin * 0.05,
                    -0.045,
                ),
                at(
                    sin * 1.02 + cos * 0.06,
                    1.3 + cos * 1.02 - sin * 0.06,
                    -0.04,
                ),
            ],
            YELLOW,
        );
    }
    settle(it);
}

/// A work platform on wheels for mechanics.
pub(crate) fn maintenance_steps(it: &mut Solid, color: Color) {
    boxes(it, IRON, &[[0.0, 1.8, 0.5, 1.6, 0.06, 1.1]]);
    rods(
        it,
        0.03,
        color,
        &[
            [0.78, 0.1, 0.5, 0.78, 1.8, 0.5],
            [-0.78, 0.1, 0.5, -0.78, 1.8, 0.5],
            [0.78, 0.1, -0.5, 0.78, 1.8, -0.5],
            [-0.78, 0.1, -0.5, -0.78, 1.8, -0.5],
        ],
    );
    for step in 0..7_u8 {
        boxes(
            it,
            IRON,
            &[[
                0.0,
                0.25 + f32::from(step) * 0.25,
                -1.2 + f32::from(step) * 0.17,
                0.8,
                0.04,
                0.2,
            ]],
        );
    }
    rods(
        it,
        0.03,
        color,
        &[
            [0.42, 0.1, -1.3, 0.42, 1.8, -0.05],
            [-0.42, 0.1, -1.3, -0.42, 1.8, -0.05],
        ],
    );
    rods(
        it,
        0.022,
        color,
        &[
            [0.42, 1.0, -1.3, 0.78, 2.8, 0.0],
            [-0.42, 1.0, -1.3, -0.78, 2.8, 0.0],
        ],
    );
    rods(
        it,
        0.022,
        color,
        &[
            [0.78, 1.8, 0.0, 0.78, 2.8, 0.0],
            [-0.78, 1.8, 0.0, -0.78, 2.8, 0.0],
        ],
    );
    rods(
        it,
        0.022,
        color,
        &[
            [0.78, 2.8, 0.0, 0.78, 2.8, 1.05],
            [-0.78, 2.8, 0.0, -0.78, 2.8, 1.05],
        ],
    );
    rods(
        it,
        0.022,
        color,
        &[
            [0.78, 1.8, 1.05, 0.78, 2.8, 1.05],
            [-0.78, 1.8, 1.05, -0.78, 2.8, 1.05],
        ],
    );
    rods(
        it,
        0.022,
        color,
        &[
            [-0.78, 2.8, 1.05, 0.78, 2.8, 1.05],
            [-0.78, 2.3, 1.05, 0.78, 2.3, 1.05],
        ],
    );
    wheels(
        it,
        (0.1, 0.06),
        STEEL,
        &[
            [0.78, 0.1, 0.5],
            [-0.78, 0.1, 0.5],
            [0.78, 0.1, -0.5],
            [-0.78, 0.1, -0.5],
        ],
    );
    boxes(it, RED, &[[0.4, 1.86, 0.8, 0.4, 0.2, 0.22]]);
}

/// A large extinguisher on wheels.
pub(crate) fn fire_bottle_on_wheels(it: &mut Solid, color: Color) {
    turned(it, at(0.0, 0.2, 0.1), (Vec3::X, -0.25), |it| {
        it.turned(
            (at(0.0, 0.0, 0.0), Vec3::Y),
            &[
                (0.0, 0.2),
                (0.03, 0.22),
                (0.95, 0.22),
                (1.08, 0.08),
                (1.16, 0.05),
            ],
            18,
            color,
        );
        rods(
            it,
            0.02,
            IRON,
            &[
                [0.16, 0.05, 0.2, 0.16, 1.35, 0.22],
                [-0.16, 0.05, 0.2, -0.16, 1.35, 0.22],
            ],
        );
        rods(it, 0.02, IRON, &[[-0.16, 1.35, 0.22, 0.16, 1.35, 0.22]]);
        labels(it, WHITE, &[[0.0, 0.6, -0.222, 0.22, 0.3]]);
        it.pipe(
            &[
                at(0.0, 1.14, -0.02),
                at(0.2, 1.1, -0.1),
                at(0.27, 0.6, -0.1),
                at(0.27, 0.3, -0.1),
            ],
            0.02,
            6,
            RUBBER,
        );
    });
    wheels(
        it,
        (0.24, 0.08),
        STEEL,
        &[[0.3, 0.24, 0.15], [-0.3, 0.24, 0.15]],
    );
    settle(it);
}

/// A bench and a board where pilots wait.
pub(crate) fn pilots_bench(it: &mut Solid, color: Color) {
    boxes(
        it,
        color,
        &[
            [0.0, 0.42, -0.1, 1.9, 0.05, 0.36],
            [0.0, 0.68, 0.1, 1.9, 0.22, 0.04],
        ],
    );
    boxes(
        it,
        IRON,
        &[
            [0.75, 0.0, 0.0, 0.06, 0.9, 0.3],
            [-0.75, 0.0, 0.0, 0.06, 0.9, 0.3],
        ],
    );
    rods(
        it,
        0.03,
        WOOD,
        &[
            [0.9, 0.0, 0.25, 0.9, 2.3, 0.25],
            [-0.9, 0.0, 0.25, -0.9, 2.3, 0.25],
        ],
    );
    boxes(it, WOOD, &[[0.0, 1.3, 0.25, 1.9, 0.95, 0.04]]);
    boxes(it, PANEL_BLUE, &[[0.0, 1.35, 0.22, 1.8, 0.85, 0.02]]);
    labels(it, CREAM, &[[-0.5, 1.8, 0.205, 0.6, 0.5]]);
    for level in 0..5_u8 {
        labels(
            it,
            WHITE,
            &[[0.4, 1.45 + f32::from(level) * 0.15, 0.205, 0.7, 0.04]],
        );
    }
    boxes(it, DARK, &[[-0.5, 0.47, -0.1, 0.4, 0.26, 0.2]]);
    orbs(it, WHITE, &[[0.2, 0.58, -0.1, 0.2, 0.22, 0.22]]);
    boxes(it, DARK, &[[0.2, 0.6, -0.2, 0.15, 0.07, 0.04]]);
}
