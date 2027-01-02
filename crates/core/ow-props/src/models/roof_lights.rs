//! Windows, tanks and ladders on flat roofs.

use super::bits::{CONCRETE, CRUST, DARK, PANE, YELLOW, each, turned, upright};
use super::fits::{boxes, labels, orbs, rings, rods};
use super::parts::WARNING;
use super::{IRON, STEEL, WHITE, at};
use crate::glow::LANTERN_GLASS;
use crate::solid::{Color, Solid, shade};
use ow_math::Vec3;
use std::f32::consts::FRAC_PI_2;

/// A skylight like a small pyramid.
pub(crate) fn pyramid_skylight(it: &mut Solid, color: Color) {
    boxes(it, color, &[[0.0, 0.0, 0.0, 2.1, 0.35, 2.1]]);
    for side in 0..4_u8 {
        turned(
            it,
            at(0.0, 0.35, 0.0),
            (Vec3::Y, f32::from(side) * FRAC_PI_2),
            |it| {
                it.face(
                    &[at(1.0, 0.0, -1.0), at(-1.0, 0.0, -1.0), at(0.0, 0.9, 0.0)],
                    PANE,
                );
                it.bar(at(-1.0, 0.0, -1.0), at(0.0, 0.9, 0.0), 0.03, 6, color);
                for x in [-0.5_f32, 0.0, 0.5] {
                    it.bar(at(x, 0.0, -1.0), at(x * 0.5, 0.45, -0.5), 0.018, 6, color);
                }
                it.bar(at(-0.5, 0.45, -0.5), at(0.5, 0.45, -0.5), 0.018, 6, color);
            },
        );
    }
}

/// A long roof window with two slopes.
pub(crate) fn long_skylight(it: &mut Solid, color: Color) {
    boxes(it, color, &[[0.0, 0.0, 0.0, 3.2, 0.3, 1.3]]);
    for side in [-1.0_f32, 1.0] {
        turned(
            it,
            at(0.0, 0.53, side * 0.3),
            (Vec3::X, side * 0.68),
            |it| {
                it.block(Vec3::ZERO, at(3.1, 0.03, 0.78), PANE);
                for (x, _, _) in each(6, 1) {
                    it.block(at(x * 0.61, 0.0, 0.0), at(0.05, 0.05, 0.78), color);
                }
            },
        );
    }
    boxes(it, color, &[[0.0, 0.75, 0.0, 3.16, 0.05, 0.08]]);
    it.face(
        &[at(1.55, 0.3, -0.6), at(1.55, 0.78, 0.0), at(1.55, 0.3, 0.6)],
        PANE,
    );
    it.face(
        &[
            at(-1.55, 0.3, 0.6),
            at(-1.55, 0.78, 0.0),
            at(-1.55, 0.3, -0.6),
        ],
        PANE,
    );
}

/// Glass tubes that heat water in the sun.
pub(crate) fn sun_tube_heater(it: &mut Solid, color: Color) {
    turned(it, at(0.0, 0.62, 0.0), (Vec3::X, -0.6), |it| {
        for (x, _, _) in each(14, 1) {
            it.turned(
                (at(x * 0.13, 0.0, -0.85), Vec3::Z),
                &[(0.0, 0.03), (0.02, 0.045), (1.7, 0.045)],
                7,
                color,
            );
        }
        it.block(at(0.0, -0.06, -0.8), at(1.9, 0.05, 0.05), STEEL);
        it.block(at(0.0, -0.06, 0.2), at(1.9, 0.05, 0.05), STEEL);
    });
    it.turned(
        (at(-1.0, 1.25, 0.8), Vec3::X),
        &[(0.0, 0.16), (0.04, 0.22), (1.96, 0.22), (2.0, 0.16)],
        16,
        WHITE,
    );
    boxes(
        it,
        STEEL,
        &[
            [0.85, 0.0, 0.8, 0.05, 1.1, 0.05],
            [-0.85, 0.0, 0.8, 0.05, 1.1, 0.05],
        ],
    );
    boxes(
        it,
        STEEL,
        &[
            [0.85, 0.0, -0.72, 0.05, 0.12, 0.05],
            [-0.85, 0.0, -0.72, 0.05, 0.12, 0.05],
        ],
    );
    rods(
        it,
        0.02,
        STEEL,
        &[
            [0.85, 0.05, 0.8, 0.85, 0.1, -0.7],
            [-0.85, 0.05, 0.8, -0.85, 0.1, -0.7],
        ],
    );
}

/// A small house for the motor of a lift.
pub(crate) fn lift_motor_house(it: &mut Solid, color: Color) {
    boxes(it, color, &[[0.0, 0.0, 0.0, 2.4, 2.2, 2.2]]);
    boxes(it, shade(color, 0.8), &[[0.0, 2.2, 0.0, 2.6, 0.12, 2.4]]);
    boxes(it, IRON, &[[-0.5, 0.0, -1.11, 0.9, 2.0, 0.04]]);
    boxes(it, STEEL, &[[-0.15, 1.0, -1.14, 0.05, 0.12, 0.04]]);
    labels(it, YELLOW, &[[-0.5, 1.5, -1.135, 0.25, 0.22]]);
    boxes(it, DARK, &[[0.65, 1.2, -1.11, 0.7, 0.6, 0.03]]);
    for level in 0..5_u8 {
        boxes(
            it,
            shade(color, 0.9),
            &[[
                0.65,
                1.22 + f32::from(level) * 0.115,
                -1.13,
                0.7,
                0.03,
                0.04,
            ]],
        );
    }
    orbs(it, LANTERN_GLASS, &[[-0.5, 2.1, -1.14, 0.16, 0.1, 0.08]]);
}

/// A white dome that lets smoke out.
pub(crate) fn smoke_vent_dome(it: &mut Solid, color: Color) {
    boxes(it, STEEL, &[[0.0, 0.0, 0.0, 1.3, 0.3, 1.3]]);
    turned(it, at(0.0, 0.3, 0.6), (Vec3::X, 0.0), |it| {
        it.bevelled(
            at(0.0, 0.05, -0.6),
            at(1.36, 0.1, 1.36),
            0.02,
            shade(color, 0.9),
        );
        it.bevelled(at(0.0, 0.16, -0.6), at(1.2, 0.18, 1.2), 0.085, color);
    });
    rods(it, 0.015, STEEL, &[[-0.5, 0.2, -0.68, 0.5, 0.2, -0.68]]);
}

/// A hatch with the top of a ladder.
pub(crate) fn roof_hatch_and_ladder(it: &mut Solid, color: Color) {
    boxes(it, color, &[[0.0, 0.0, 0.0, 1.1, 0.35, 1.0]]);
    boxes(it, DARK, &[[0.0, 0.345, 0.0, 0.9, 0.01, 0.8]]);
    turned(it, at(0.0, 0.36, 0.5), (Vec3::X, 1.25), |it| {
        it.bevelled(
            at(0.0, 0.03, -0.5),
            at(1.14, 0.06, 1.04),
            0.02,
            shade(color, 1.2),
        )
    });
    rods(
        it,
        0.022,
        WARNING,
        &[
            [0.22, 0.3, -0.3, 0.22, 1.3, -0.3],
            [-0.22, 0.3, -0.3, -0.22, 1.3, -0.3],
        ],
    );
    rods(
        it,
        0.022,
        WARNING,
        &[
            [0.22, 1.3, -0.3, 0.22, 1.3, -0.65],
            [-0.22, 1.3, -0.3, -0.22, 1.3, -0.65],
        ],
    );
    rods(
        it,
        0.022,
        WARNING,
        &[
            [0.22, 1.3, -0.65, 0.22, 0.0, -0.65],
            [-0.22, 1.3, -0.65, -0.22, 0.0, -0.65],
        ],
    );
}

/// An arm that lowers window cleaners.
pub(crate) fn window_cleaners_arm(it: &mut Solid, color: Color) {
    boxes(it, CONCRETE, &[[0.0, 0.0, 0.9, 1.2, 0.3, 0.7]]);
    boxes(it, color, &[[0.0, 0.3, 0.9, 0.3, 1.3, 0.3]]);
    boxes(it, shade(color, 0.9), &[[0.0, 1.5, -0.2, 0.2, 0.22, 2.6]]);
    rods(it, 0.03, color, &[[0.0, 0.7, 0.75, 0.0, 1.5, -0.3]]);
    rods(it, 0.008, STEEL, &[[0.0, 1.5, -1.4, 0.0, 0.9, -1.4]]);
    rings(it, Vec3::X, (0.12, 0.03), IRON, &[[0.0, 1.44, -1.4]]);
    boxes(it, DARK, &[[0.0, 1.72, 0.9, 0.3, 0.25, 0.5]]);
    for (x, _, number) in each(4, 1) {
        boxes(
            it,
            if number % 2 == 0 { WARNING } else { DARK },
            &[[x * 0.25, 0.3, 0.54, 0.25, 0.08, 0.01]],
        );
    }
}

/// A black water tank on a frame.
pub(crate) fn roof_water_drum(it: &mut Solid, color: Color) {
    boxes(
        it,
        shade(CRUST, 0.5),
        &[
            [0.42, 0.0, 0.42, 0.08, 0.7, 0.08],
            [-0.42, 0.0, 0.42, 0.08, 0.7, 0.08],
            [0.42, 0.0, -0.42, 0.08, 0.7, 0.08],
            [-0.42, 0.0, -0.42, 0.08, 0.7, 0.08],
        ],
    );
    boxes(it, shade(CRUST, 0.5), &[[0.0, 0.7, 0.0, 1.0, 0.08, 1.0]]);
    upright(
        it,
        at(0.0, 0.78, 0.0),
        &[
            (0.0, 0.48),
            (0.06, 0.52),
            (0.3, 0.52),
            (0.32, 0.5),
            (0.36, 0.52),
            (0.66, 0.52),
            (0.68, 0.5),
            (0.72, 0.52),
            (0.98, 0.5),
            (1.18, 0.22),
            (1.2, 0.2),
            (1.26, 0.2),
        ],
        18,
        color,
    );
    it.pipe(
        &[
            at(0.5, 0.85, 0.0),
            at(0.62, 0.85, 0.0),
            at(0.62, 0.1, 0.0),
            at(0.62, 0.0, 0.0),
        ],
        0.02,
        6,
        WHITE,
    );
}
