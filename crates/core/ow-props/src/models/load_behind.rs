//! What is carried behind a car.

use super::bits::{DARK, GREEN, ORANGE, RED, settle, turned, upright};
use super::fits::{boxes, orbs, rods};
use super::parts::{TEAL, bicycle, star};
use super::{IRON, STEEL, WHITE, at};
use crate::solid::{Color, Solid};
use ow_math::Vec3;
use std::f32::consts::{FRAC_PI_2, PI};

/// Two bicycles on a rack behind a car.
pub(crate) fn bicycles_behind_a_car(it: &mut Solid, color: Color) {
    boxes(it, IRON, &[[0.0, 0.1, -0.3, 0.06, 0.06, 0.3]]);
    boxes(it, IRON, &[[0.0, 0.1, 0.05, 0.5, 0.05, 0.5]]);
    boxes(it, IRON, &[[0.0, 0.1, -0.18, 0.07, 1.15, 0.06]]);
    rods(
        it,
        0.014,
        IRON,
        &[
            [0.03, 1.15, -0.18, 0.1, 1.1, 0.3],
            [-0.03, 1.15, -0.18, -0.1, 1.1, 0.3],
        ],
    );
    for z in [-0.06_f32, 0.24] {
        boxes(it, STEEL, &[[0.0, 0.14, z, 1.5, 0.03, 0.07]]);
    }
    bicycle(it, at(0.0, 0.15, -0.06), FRAC_PI_2, color);
    bicycle(it, at(0.04, 0.15, 0.24), -FRAC_PI_2, TEAL);
    boxes(
        it,
        RED,
        &[
            [0.55, 0.1, 0.34, 0.2, 0.07, 0.02],
            [-0.55, 0.1, 0.34, 0.2, 0.07, 0.02],
        ],
    );
    settle(it);
}

/// A spare wheel under a cover.
pub(crate) fn spare_wheel_with_a_cover(it: &mut Solid, color: Color) {
    turned(it, at(0.0, 0.34, 0.0), (Vec3::X, FRAC_PI_2), |it| {
        upright(
            it,
            Vec3::ZERO,
            &[
                (-0.1, 0.14),
                (-0.08, 0.3),
                (-0.04, 0.34),
                (0.1, 0.34),
                (0.13, 0.31),
                (0.135, 0.0),
            ],
            20,
            color,
        )
    });
    star(it, at(0.0, 0.34, 0.14), 0.2, WHITE);
    turned(it, at(0.0, 0.34, 0.139), (Vec3::Y, PI), |it| {
        star(it, Vec3::ZERO, 0.2, WHITE)
    });
}

/// A tray with a cool box and a crate behind a car.
pub(crate) fn tray_behind_a_car(it: &mut Solid, color: Color) {
    boxes(it, IRON, &[[0.0, 0.0, -0.38, 0.06, 0.06, 0.24]]);
    boxes(it, IRON, &[[0.0, 0.03, 0.0, 1.25, 0.02, 0.56]]);
    rods(
        it,
        0.014,
        IRON,
        &[
            [-0.62, 0.2, 0.28, 0.62, 0.2, 0.28],
            [-0.62, 0.2, -0.28, 0.62, 0.2, -0.28],
        ],
    );
    rods(
        it,
        0.014,
        IRON,
        &[
            [0.62, 0.2, -0.28, 0.62, 0.2, 0.28],
            [-0.62, 0.2, -0.28, -0.62, 0.2, 0.28],
        ],
    );
    rods(
        it,
        0.012,
        IRON,
        &[
            [0.62, 0.04, 0.28, 0.62, 0.2, 0.28],
            [-0.62, 0.04, 0.28, -0.62, 0.2, 0.28],
            [0.62, 0.04, -0.28, 0.62, 0.2, -0.28],
            [-0.62, 0.04, -0.28, -0.62, 0.2, -0.28],
            [0.2, 0.04, 0.28, 0.2, 0.2, 0.28],
            [-0.2, 0.04, 0.28, -0.2, 0.2, 0.28],
            [0.2, 0.04, -0.28, 0.2, 0.2, -0.28],
            [-0.2, 0.04, -0.28, -0.2, 0.2, -0.28],
        ],
    );
    it.bevelled(at(-0.26, 0.23, 0.0), at(0.62, 0.36, 0.4), 0.04, color);
    it.bevelled(at(-0.26, 0.44, 0.0), at(0.65, 0.08, 0.43), 0.03, WHITE);
    boxes(it, STEEL, &[[-0.26, 0.36, 0.21, 0.1, 0.06, 0.02]]);
    boxes(it, DARK, &[[0.3, 0.05, 0.0, 0.42, 0.26, 0.4]]);
    boxes(
        it,
        GREEN,
        &[
            [0.2, 0.12, 0.03, 0.16, 0.28, 0.16],
            [0.38, 0.12, -0.08, 0.14, 0.24, 0.14],
        ],
    );
    orbs(it, ORANGE, &[[0.36, 0.36, 0.1, 0.15, 0.15, 0.15]]);
    boxes(
        it,
        RED,
        &[
            [0.5, 0.1, 0.29, 0.18, 0.06, 0.02],
            [-0.5, 0.1, 0.29, 0.18, 0.06, 0.02],
        ],
    );
}
