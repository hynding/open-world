//! Large things that fill part of a hall.

use super::bits::{
    BLUE, BRASS, CREAM, DARK, GREEN, LEAF, ORANGE, PANE, RED, at_each, each, turned, upright,
};
use super::fits::{boxes, cans, drawers, labels, orbs, rings, rods};
use super::parts::strewn;
use super::{IRON, STEEL, WHITE, WOOD, at};
use crate::glow::SCREEN;
use crate::solid::{Color, Solid, shade};
use ow_math::Vec3;
use std::f32::consts::FRAC_PI_2;

/// A mountain in small with a railway.
pub(crate) fn model_of_a_mountain(it: &mut Solid, color: Color) {
    boxes(it, shade(WOOD, 0.6), &[[0.0, 0.0, 0.0, 2.6, 0.6, 1.8]]);
    for (x, z, wide, high, seed) in [
        (-0.5_f32, 0.2_f32, 1.4_f32, 1.1_f32, 1_u8),
        (0.45, 0.3, 1.2, 0.8, 2),
        (0.0, -0.2, 1.3, 0.55, 3),
    ] {
        upright(
            it,
            at(x, 0.6, z),
            &[
                (0.0, wide * 0.5),
                (high * 0.4, wide * 0.3),
                (high * 0.8, wide * 0.1),
                (high, 0.0),
            ],
            9,
            shade(color, 0.8 + f32::from(seed) * 0.1),
        );
        upright(
            it,
            at(x, 0.6 + high * 0.72, z),
            &[
                (0.0, wide * 0.135),
                (high * 0.1, wide * 0.09),
                (high * 0.3, 0.0),
            ],
            9,
            WHITE,
        );
    }
    boxes(it, GREEN, &[[0.0, 0.6, 0.0, 2.5, 0.02, 1.7]]);
    rings(it, Vec3::Y, (0.8, 0.012), IRON, &[[0.0, 0.64, 0.0]]);
    boxes(it, RED, &[[0.0, 0.64, -0.8, 0.25, 0.1, 0.08]]);
    boxes(it, BLUE, &[[0.28, 0.64, -0.75, 0.22, 0.1, 0.08]]);
    for number in 0..12_u8 {
        let (a, b) = strewn(number);
        upright(
            it,
            at(a * 2.3 - 1.15, 0.62, -0.55 - b * 0.25),
            &[(0.0, 0.05), (0.16, 0.0)],
            6,
            shade(LEAF, 1.3),
        );
    }
    for (x, _, _) in each(4, 1) {
        boxes(it, CREAM, &[[0.7 + x * 0.14, 0.62, -0.5, 0.09, 0.08, 0.09]]);
        upright(
            it,
            at(0.7 + x * 0.14, 0.7, -0.5),
            &[(0.0, 0.08), (0.06, 0.0)],
            4,
            RED,
        );
    }
}

/// A great globe of the stars.
pub(crate) fn globe_of_the_night_sky(it: &mut Solid, _color: Color) {
    boxes(
        it,
        WOOD,
        &[
            [0.5, 0.0, 0.5, 0.08, 0.75, 0.08],
            [-0.5, 0.0, 0.5, 0.08, 0.75, 0.08],
            [0.5, 0.0, -0.5, 0.08, 0.75, 0.08],
            [-0.5, 0.0, -0.5, 0.08, 0.75, 0.08],
        ],
    );
    upright(
        it,
        at(0.0, 0.75, 0.0),
        &[
            (0.0, 0.82),
            (0.06, 0.84),
            (0.1, 0.84),
            (0.1, 0.68),
            (0.0, 0.68),
        ],
        24,
        WOOD,
    );
    it.ball(at(0.0, 0.85, 0.0), at(1.24, 1.24, 1.24), 22, &|_| {
        [0.06, 0.09, 0.22, 1.0]
    });
    rings(it, Vec3::X, (0.65, 0.02), BRASS, &[[0.0, 0.85, 0.0]]);
    for (way, piece) in at_each(38) {
        if way.y > -0.1 {
            it.ball(
                at(0.0, 0.85, 0.0) + way * 0.62,
                Vec3::splat(0.02 + f32::from(piece % 4) * 0.012),
                5,
                &|_| BRASS,
            );
        }
    }
    boxes(
        it,
        WOOD,
        &[
            [0.0, 0.2, 0.0, 1.0, 0.06, 0.08],
            [0.0, 0.2, 0.0, 0.08, 0.06, 1.0],
        ],
    );
}

/// A bench behind glass for dangerous work.
pub(crate) fn chemistry_hood(it: &mut Solid, color: Color) {
    boxes(it, color, &[[0.0, 0.0, 0.1, 1.6, 0.85, 0.8]]);
    boxes(it, DARK, &[[0.0, 0.85, 0.1, 1.64, 0.05, 0.84]]);
    boxes(
        it,
        shade(color, 0.9),
        &[
            [0.0, 0.9, 0.46, 1.6, 1.3, 0.08],
            [0.0, 2.15, 0.1, 1.6, 0.25, 0.8],
        ],
    );
    boxes(
        it,
        color,
        &[
            [0.77, 0.9, 0.1, 0.06, 1.3, 0.8],
            [-0.77, 0.9, 0.1, 0.06, 1.3, 0.8],
        ],
    );
    boxes(it, PANE, &[[0.0, 1.35, -0.28, 1.46, 0.8, 0.02]]);
    boxes(it, STEEL, &[[0.0, 1.33, -0.29, 1.46, 0.03, 0.04]]);
    drawers(it, [-0.78, 0.1, -0.31], (1.56, 0.7), (2, 1), color);
    for (x, tone) in [(-0.45_f32, GREEN), (-0.15, ORANGE), (0.2, BLUE)] {
        upright(
            it,
            at(x, 0.9, 0.1),
            &[(0.0, 0.1), (0.1, 0.04), (0.2, 0.035)],
            12,
            PANE,
        );
        upright(
            it,
            at(x, 0.905, 0.1),
            &[(0.0, 0.095), (0.05, 0.07)],
            12,
            tone,
        );
    }
    rods(it, 0.012, STEEL, &[[0.5, 0.9, 0.2, 0.5, 1.5, 0.2]]);
    rings(it, Vec3::Y, (0.05, 0.006), STEEL, &[[0.42, 1.3, 0.2]]);
    cans(it, STEEL, &[[0.0, 2.4, 0.2, 0.12, 0.4]]);
}

/// A gold throne with red cushions.
pub(crate) fn theatre_throne(it: &mut Solid, color: Color) {
    boxes(it, RED, &[[0.0, 0.0, -0.2, 1.6, 0.15, 1.6]]);
    boxes(it, color, &[[0.0, 0.55, 0.0, 0.8, 0.12, 0.7]]);
    boxes(
        it,
        color,
        &[
            [0.36, 0.15, 0.3, 0.1, 0.42, 0.1],
            [-0.36, 0.15, 0.3, 0.1, 0.42, 0.1],
            [0.36, 0.15, -0.3, 0.1, 0.42, 0.1],
            [-0.36, 0.15, -0.3, 0.1, 0.42, 0.1],
        ],
    );
    it.bevelled(at(0.0, 0.72, -0.02), at(0.66, 0.12, 0.58), 0.05, RED);
    boxes(it, color, &[[0.0, 0.67, 0.33, 0.8, 1.2, 0.1]]);
    it.bevelled(at(0.0, 1.25, 0.26), at(0.56, 0.9, 0.08), 0.03, RED);
    it.turned(
        (at(0.0, 1.87, 0.28), Vec3::Z),
        &[(0.0, 0.4), (0.1, 0.4)],
        18,
        color,
    );
    orbs(
        it,
        color,
        &[
            [0.4, 1.95, 0.33, 0.16, 0.2, 0.16],
            [-0.4, 1.95, 0.33, 0.16, 0.2, 0.16],
        ],
    );
    boxes(
        it,
        color,
        &[
            [0.38, 0.95, -0.02, 0.1, 0.08, 0.7],
            [-0.38, 0.95, -0.02, 0.1, 0.08, 0.7],
        ],
    );
    boxes(
        it,
        color,
        &[
            [0.38, 0.67, -0.3, 0.08, 0.3, 0.08],
            [-0.38, 0.67, -0.3, 0.08, 0.3, 0.08],
        ],
    );
    orbs(
        it,
        color,
        &[
            [0.38, 1.0, -0.36, 0.14, 0.14, 0.14],
            [-0.38, 1.0, -0.36, 0.14, 0.14, 0.14],
        ],
    );
    orbs(it, RED, &[[0.0, 2.05, 0.25, 0.14, 0.18, 0.08]]);
}

/// A tower of screens that all show pictures.
pub(crate) fn tall_totem_of_screens(it: &mut Solid, color: Color) {
    boxes(it, color, &[[0.0, 0.0, 0.0, 1.3, 0.15, 1.3]]);
    for level in 0..4_u8 {
        let y = 0.15 + f32::from(level) * 0.75;
        for side in 0..4_u8 {
            turned(
                it,
                Vec3::ZERO,
                (
                    Vec3::Y,
                    f32::from(side) * FRAC_PI_2 + f32::from(level) * 0.12,
                ),
                |it| {
                    boxes(it, color, &[[0.0, y, -0.4, 0.95, 0.68, 0.12]]);
                    labels(it, SCREEN, &[[0.0, y + 0.34, -0.465, 0.86, 0.58]]);
                },
            );
        }
    }
    cans(it, IRON, &[[0.0, 0.15, 0.0, 0.2, 3.0]]);
}

/// An old press that printed by hand.
pub(crate) fn iron_printing_press(it: &mut Solid, color: Color) {
    boxes(
        it,
        color,
        &[
            [0.5, 0.0, 0.1, 0.18, 1.9, 0.3],
            [-0.5, 0.0, 0.1, 0.18, 1.9, 0.3],
        ],
    );
    boxes(it, color, &[[0.0, 1.75, 0.1, 1.25, 0.25, 0.34]]);
    upright(
        it,
        at(0.0, 2.0, 0.1),
        &[(0.0, 0.1), (0.1, 0.04), (0.2, 0.1), (0.25, 0.0)],
        12,
        BRASS,
    );
    boxes(it, color, &[[0.0, 0.7, -0.1, 0.75, 0.08, 1.6]]);
    boxes(
        it,
        WOOD,
        &[
            [0.0, 0.0, 0.6, 0.6, 0.7, 0.12],
            [0.0, 0.0, -0.6, 0.6, 0.7, 0.12],
        ],
    );
    cans(it, STEEL, &[[0.0, 1.15, 0.1, 0.08, 0.6]]);
    boxes(it, color, &[[0.0, 1.08, 0.1, 0.7, 0.08, 0.55]]);
    boxes(it, CREAM, &[[0.0, 0.78, -0.55, 0.6, 0.02, 0.5]]);
    for level in 0..6_u8 {
        boxes(
            it,
            DARK,
            &[[0.0, 0.8, -0.73 + f32::from(level) * 0.07, 0.46, 0.004, 0.03]],
        );
    }
    rods(it, 0.03, STEEL, &[[0.1, 1.35, 0.0, 0.75, 1.35, -0.5]]);
    orbs(it, WOOD, &[[0.78, 1.35, -0.52, 0.1, 0.1, 0.16]]);
}
