//! Bread, wine and care in the middle of a shop.

use super::bits::{BRASS, CRUST, DARK, GREEN, LINEN, PANE, each, gay, turns, two_sided, upright};
use super::fits::{boxes, labels, pegs, plain, rods};
use super::parts::{BARK, words};
use super::{WHITE, WOOD, at};
use crate::glow::GLOW;
use crate::solid::{Color, Solid, shade};
use ow_math::Vec3;

/// Bottles of wine in open crates.
pub(crate) fn wine_in_open_crates(it: &mut Solid, color: Color) {
    for (x, y, z) in [
        (-0.46_f32, 0.0_f32, 0.0_f32),
        (0.0, 0.0, 0.0),
        (0.46, 0.0, 0.0),
        (-0.23, 0.36, 0.0),
        (0.25, 0.36, 0.0),
    ] {
        boxes(
            it,
            color,
            &[
                [x, y, z, 0.44, 0.03, 0.8],
                [x, y + 0.03, -0.39, 0.44, 0.3, 0.02],
                [x, y + 0.03, 0.39, 0.44, 0.3, 0.02],
            ],
        );
        boxes(
            it,
            shade(color, 0.8),
            &[
                [x - 0.21, y + 0.03, z, 0.02, 0.3, 0.78],
                [x + 0.21, y + 0.03, z, 0.02, 0.3, 0.78],
            ],
        );
        labels(it, shade(color, 0.5), &[[x, y + 0.18, -0.402, 0.2, 0.1]]);
    }
    for (x, z, number) in each(6, 4) {
        let x = x * 0.14;
        let tone = if number % 3 == 0 {
            [0.1, 0.02, 0.04, 1.0]
        } else {
            GREEN
        };
        it.turned(
            (at(x + x.signum() * 0.02, 0.4, z * 0.17), Vec3::Y),
            &[(0.0, 0.037), (0.2, 0.037), (0.27, 0.014), (0.34, 0.014)],
            8,
            tone,
        );
    }
    boxes(it, DARK, &[[0.0, 1.06, 0.0, 0.5, 0.2, 0.02]]);
    rods(
        it,
        0.01,
        WOOD,
        &[
            [0.2, 0.7, 0.0, 0.2, 1.1, 0.0],
            [-0.2, 0.7, 0.0, -0.2, 1.1, 0.0],
        ],
    );
    words(it, at(0.0, 1.16, -0.012), 0.1, "WINE", WHITE);
}

/// A round table of warm bread.
pub(crate) fn table_of_warm_bread(it: &mut Solid, color: Color) {
    upright(
        it,
        at(0.0, 0.68, 0.0),
        &[(0.0, 0.43), (0.05, 0.43)],
        20,
        color,
    );
    boxes(
        it,
        shade(color, 0.8),
        &[
            [0.24, 0.0, 0.24, 0.08, 0.68, 0.08],
            [-0.24, 0.0, 0.24, 0.08, 0.68, 0.08],
            [0.24, 0.0, -0.24, 0.08, 0.68, 0.08],
            [-0.24, 0.0, -0.24, 0.08, 0.68, 0.08],
        ],
    );
    boxes(
        it,
        color,
        &[
            [0.55, 0.5, 0.0, 0.3, 0.05, 0.6],
            [-0.55, 0.5, 0.0, 0.3, 0.05, 0.6],
        ],
    );
    boxes(
        it,
        shade(color, 0.8),
        &[
            [0.65, 0.0, 0.22, 0.06, 0.5, 0.06],
            [-0.65, 0.0, 0.22, 0.06, 0.5, 0.06],
            [0.65, 0.0, -0.22, 0.06, 0.5, 0.06],
            [-0.65, 0.0, -0.22, 0.06, 0.5, 0.06],
        ],
    );
    two_sided(
        it,
        &[
            at(-0.3, 0.735, -0.3),
            at(0.3, 0.735, -0.3),
            at(0.3, 0.735, 0.3),
            at(-0.3, 0.735, 0.3),
        ],
        LINEN,
    );
    for (sin, cos, _) in turns(8) {
        it.ball(
            at(sin * 0.3, 0.78, cos * 0.3),
            at(0.19, 0.12, 0.15),
            9,
            &|_| CRUST,
        );
    }
    upright(
        it,
        at(0.0, 0.735, 0.0),
        &[(0.0, 0.12), (0.18, 0.15), (0.18, 0.13), (0.05, 0.1)],
        12,
        shade(BARK, 2.0),
    );
    for (sin, cos, number) in turns(7) {
        rods(
            it,
            0.03,
            shade(CRUST, 0.9 + f32::from(number % 3) * 0.15),
            &[[sin * 0.06, 0.8, cos * 0.06, sin * 0.12, 1.3, cos * 0.12]],
        );
    }
    for side in [-1.0_f32, 1.0] {
        for (_, z, _) in each(1, 3) {
            it.ball(
                at(side * 0.55, 0.6, z * 0.18),
                at(0.24, 0.12, 0.14),
                9,
                &|_| CRUST,
            );
        }
    }
}

/// Creams and soaps on glass shelves.
pub(crate) fn hair_and_skin_care(it: &mut Solid, color: Color) {
    boxes(
        it,
        color,
        &[
            [0.0, 0.0, 0.0, 1.42, 0.14, 0.82],
            [0.0, 1.36, 0.0, 1.42, 0.1, 0.5],
        ],
    );
    boxes(
        it,
        color,
        &[
            [0.69, 0.14, 0.0, 0.04, 1.22, 0.5],
            [-0.69, 0.14, 0.0, 0.04, 1.22, 0.5],
        ],
    );
    boxes(it, WHITE, &[[0.0, 0.14, 0.0, 1.34, 1.22, 0.03]]);
    boxes(it, GLOW, &[[0.0, 1.35, 0.0, 1.3, 0.01, 0.4]]);
    for level in 0..3_u8 {
        let y = 0.3 + f32::from(level) * 0.36;
        boxes(it, PANE, &[[0.0, y, 0.0, 1.34, 0.015, 0.5]]);
        for side in [-1.0_f32, 1.0] {
            for (x, _, number) in each(9, 1) {
                let kind = (number / 3 + level) % 3;
                let (x, z) = (x * 0.145, side * 0.14);
                if kind == 0 {
                    pegs(it, gay(number / 3), &[[x, y + 0.015, z, 0.03, 0.16]]);
                    pegs(it, WHITE, &[[x, y + 0.175, z, 0.012, 0.04]]);
                } else if kind == 1 {
                    pegs(it, WHITE, &[[x, y + 0.015, z, 0.045, 0.05]]);
                    pegs(it, BRASS, &[[x, y + 0.065, z, 0.047, 0.02]]);
                } else {
                    plain(
                        it,
                        gay(number / 3 + level),
                        &[[x, y + 0.015, z, 0.07, 0.15, 0.05]],
                    );
                }
            }
        }
    }
}
