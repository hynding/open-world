//! What stands where films are made.

use super::bits::{BLUE, DARK, SAND, YELLOW, corners, each, settle, turned, upright};
use super::fits::{boxes, cans, labels, rings, rods, wheels};
use super::parts::{arrow, star, words};
use super::{IRON, STEEL, WHITE, WOOD, at};
use crate::glow::GLOW;
use crate::solid::{Color, Solid, shade};
use ow_math::Vec3;

/// A great lamp on a cart that sweeps the sky.
pub(crate) fn lamp_that_sweeps_the_sky(it: &mut Solid, color: Color) {
    boxes(it, shade(color, 0.7), &[[0.0, 0.5, 0.0, 1.5, 0.16, 2.2]]);
    wheels(
        it,
        (0.32, 0.16),
        STEEL,
        &[
            [0.85, 0.32, 0.75],
            [-0.85, 0.32, 0.75],
            [0.85, 0.32, -0.75],
            [-0.85, 0.32, -0.75],
        ],
    );
    rods(it, 0.04, IRON, &[[0.0, 0.5, -1.1, 0.0, 0.3, -2.0]]);
    boxes(
        it,
        color,
        &[
            [0.78, 0.66, 0.0, 0.1, 1.1, 0.3],
            [-0.78, 0.66, 0.0, 0.1, 1.1, 0.3],
        ],
    );
    turned(it, at(0.0, 1.65, 0.0), (Vec3::X, 0.75), |it| {
        it.turned(
            (at(0.0, 0.0, 0.45), -Vec3::Z),
            &[(0.0, 0.3), (0.15, 0.62), (1.0, 0.7), (1.05, 0.7)],
            20,
            color,
        );
        it.turned(
            (at(0.0, 0.0, -0.61), -Vec3::Z),
            &[(0.0, 0.64), (0.01, 0.64)],
            20,
            GLOW,
        );
        for (x, _, _) in each(5, 1) {
            rods(
                it,
                0.012,
                IRON,
                &[[x * 0.24, -0.6, -0.66, x * 0.24, 0.6, -0.66]],
            );
        }
    });
    it.bevelled(at(0.0, 0.9, 0.8), at(0.8, 0.5, 0.5), 0.04, YELLOW);
    settle(it);
}

/// A yellow sign that shows a film crew the way.
pub(crate) fn sign_for_a_film_crew(it: &mut Solid, color: Color) {
    cans(it, shade(SAND, 0.7), &[[0.0, 0.0, 0.03, 0.2, 0.1]]);
    rods(it, 0.02, STEEL, &[[0.0, 0.0, 0.03, 0.0, 1.5, 0.03]]);
    boxes(it, color, &[[0.0, 1.05, 0.0, 0.62, 0.46, 0.012]]);
    words(it, at(0.0, 1.35, -0.01), 0.18, "SET", DARK);
    arrow(
        it,
        at(0.0, 1.16, -0.01),
        &[(-0.2, 0.0), (0.16, 0.0)],
        0.05,
        DARK,
    );
    it.bevelled(at(0.0, 0.12, -0.12), at(0.4, 0.14, 0.2), 0.05, SAND);
}

/// A water tower over a film studio.
pub(crate) fn tower_of_water_for_a_studio(it: &mut Solid, color: Color) {
    for (x, z) in corners(1.3, 1.3) {
        rods(
            it,
            0.08,
            STEEL,
            &[[x * 1.15, 0.0, z * 1.15, x * 0.8, 5.6, z * 0.8]],
        );
    }
    for level in 0..3_u8 {
        let (y, a) = (f32::from(level) * 1.8, 1.48 - f32::from(level) * 0.14);
        let b = a - 0.14;
        rods(
            it,
            0.03,
            STEEL,
            &[
                [-a, y, a, b, y + 1.75, b],
                [-a, y, -a, b, y + 1.75, -b],
                [a, y, a, -b, y + 1.75, b],
                [a, y, -a, -b, y + 1.75, -b],
            ],
        );
        rods(
            it,
            0.03,
            STEEL,
            &[
                [a, y, -a, b, y + 1.75, b],
                [-a, y, -a, -b, y + 1.75, b],
                [a, y, a, b, y + 1.75, -b],
                [-a, y, a, -b, y + 1.75, -b],
            ],
        );
        rods(
            it,
            0.035,
            STEEL,
            &[
                [-a, y + 0.1, a, a, y + 0.1, a],
                [-a, y + 0.1, -a, a, y + 0.1, -a],
            ],
        );
    }
    upright(
        it,
        at(0.0, 5.5, 0.0),
        &[
            (0.0, 0.3),
            (0.3, 1.2),
            (0.5, 1.5),
            (2.3, 1.5),
            (2.4, 1.6),
            (2.45, 1.55),
            (3.1, 0.15),
            (3.3, 0.05),
        ],
        22,
        color,
    );
    rings(it, Vec3::Y, (1.55, 0.03), STEEL, &[[0.0, 5.95, 0.0]]);
    cans(it, STEEL, &[[0.0, 0.0, 0.0, 0.14, 5.7]]);
    star(it, at(0.0, 6.9, -1.53), 0.55, BLUE);
    settle(it);
}

/// Three canvas chairs for a crew.
pub(crate) fn row_of_canvas_chairs(it: &mut Solid, color: Color) {
    for (x, _, number) in each(3, 1) {
        turned(
            it,
            at(x * 0.85, 0.0, f32::from(number % 2) * 0.2),
            (Vec3::Y, x * 0.15),
            |it| {
                boxes(
                    it,
                    color,
                    &[
                        [0.0, 0.68, 0.0, 0.5, 0.03, 0.4],
                        [0.0, 0.98, 0.2, 0.5, 0.26, 0.02],
                    ],
                );
                boxes(
                    it,
                    WOOD,
                    &[
                        [0.27, 0.9, 0.0, 0.05, 0.03, 0.46],
                        [-0.27, 0.9, 0.0, 0.05, 0.03, 0.46],
                    ],
                );
                rods(
                    it,
                    0.016,
                    WOOD,
                    &[
                        [0.27, 0.68, 0.2, 0.27, 1.24, 0.2],
                        [-0.27, 0.68, 0.2, -0.27, 1.24, 0.2],
                        [0.27, 0.68, -0.18, 0.27, 0.9, -0.18],
                        [-0.27, 0.68, -0.18, -0.27, 0.9, -0.18],
                    ],
                );
                rods(
                    it,
                    0.016,
                    WOOD,
                    &[
                        [-0.25, 0.0, 0.2, 0.25, 0.68, 0.2],
                        [-0.25, 0.0, -0.2, 0.25, 0.68, -0.2],
                        [0.25, 0.0, 0.2, -0.25, 0.68, 0.2],
                        [0.25, 0.0, -0.2, -0.25, 0.68, -0.2],
                    ],
                );
                boxes(it, WOOD, &[[0.0, 0.2, -0.22, 0.5, 0.03, 0.06]]);
                labels(
                    it,
                    if number == 1 { YELLOW } else { WHITE },
                    &[[0.0, 1.1, 0.188, 0.3, 0.06]],
                );
            },
        );
    }
    settle(it);
}
