//! What stands in libraries.

use super::bits::{BLUE, BRASS, DARK, GREEN, LINEN, RED, YELLOW, each, gay, settle, turned};
use super::fits::{boxes, cans, labels, orbs, rods, wheels};
use super::parts::words;
use super::{IRON, STEEL, WHITE, WOOD, at};
use crate::glow::GLOW;
use crate::solid::{Color, Solid, shade};
use ow_math::Vec3;

/// Drawers of cards that name every book.
pub(crate) fn card_catalogue(it: &mut Solid, color: Color) {
    boxes(it, shade(color, 0.8), &[[0.0, 0.0, 0.0, 1.1, 0.45, 0.42]]);
    boxes(
        it,
        color,
        &[
            [0.5, 0.0, 0.0, 0.06, 0.46, 0.44],
            [-0.5, 0.0, 0.0, 0.06, 0.46, 0.44],
        ],
    );
    boxes(
        it,
        color,
        &[
            [0.0, 0.45, 0.0, 1.16, 0.85, 0.46],
            [0.0, 1.3, 0.0, 1.22, 0.04, 0.52],
        ],
    );
    for (x, y, number) in each(6, 5) {
        let foot = 0.49 + (y + 2.0) * 0.162;
        boxes(
            it,
            shade(color, 1.15 + f32::from(number % 3) * 0.08),
            &[[x * 0.185, foot, -0.235, 0.17, 0.145, 0.02]],
        );
        labels(it, LINEN, &[[x * 0.185, foot + 0.1, -0.247, 0.07, 0.03]]);
        orbs(
            it,
            BRASS,
            &[[x * 0.185, foot + 0.045, -0.25, 0.03, 0.03, 0.03]],
        );
    }
    boxes(
        it,
        shade(color, 1.2),
        &[[0.277, 0.651, -0.34, 0.17, 0.13, 0.22]],
    );
    boxes(it, LINEN, &[[0.277, 0.68, -0.34, 0.13, 0.12, 0.19]]);
}

/// A screen for reading old newspapers on film.
pub(crate) fn film_reader(it: &mut Solid, color: Color) {
    boxes(it, WOOD, &[[0.0, 0.7, 0.0, 0.9, 0.04, 0.7]]);
    boxes(
        it,
        IRON,
        &[
            [0.4, 0.0, 0.3, 0.04, 0.7, 0.04],
            [-0.4, 0.0, 0.3, 0.04, 0.7, 0.04],
            [0.4, 0.0, -0.3, 0.04, 0.7, 0.04],
            [-0.4, 0.0, -0.3, 0.04, 0.7, 0.04],
        ],
    );
    boxes(
        it,
        color,
        &[
            [0.0, 0.74, 0.05, 0.6, 0.12, 0.5],
            [0.0, 1.22, 0.1, 0.62, 0.1, 0.5],
        ],
    );
    boxes(
        it,
        color,
        &[
            [0.29, 0.86, 0.1, 0.04, 0.36, 0.5],
            [-0.29, 0.86, 0.1, 0.04, 0.36, 0.5],
        ],
    );
    boxes(it, color, &[[0.0, 0.86, 0.32, 0.56, 0.4, 0.04]]);
    labels(it, shade(LINEN, 0.9), &[[0.0, 1.04, 0.29, 0.52, 0.34]]);
    for (x, y, number) in each(4, 7) {
        if number % 9 != 4 {
            boxes(
                it,
                shade(DARK, 3.0),
                &[[x * 0.125, 1.035 + y * 0.04, 0.288, 0.1, 0.014, 0.002]],
            );
        }
    }
    for x in [-0.36_f32, 0.36] {
        it.turned(
            (at(x, 0.92, -0.05), -Vec3::Z),
            &[(0.0, 0.09), (0.04, 0.09)],
            16,
            DARK,
        );
        cans(it, STEEL, &[[x, 0.76, -0.08, 0.012, 0.16]]);
    }
    cans(it, DARK, &[[0.2, 0.86, -0.15, 0.03, 0.03]]);
}

/// Low boxes of picture books for children.
pub(crate) fn book_bins(it: &mut Solid, color: Color) {
    boxes(
        it,
        color,
        &[
            [0.6, 0.0, 0.28, 0.05, 0.62, 0.05],
            [-0.6, 0.0, 0.28, 0.05, 0.62, 0.05],
            [0.6, 0.0, -0.28, 0.05, 0.62, 0.05],
            [-0.6, 0.0, -0.28, 0.05, 0.62, 0.05],
        ],
    );
    boxes(it, shade(color, 0.9), &[[0.0, 0.2, 0.0, 1.2, 0.03, 0.6]]);
    boxes(
        it,
        color,
        &[
            [0.0, 0.2, 0.29, 1.2, 0.28, 0.03],
            [0.0, 0.2, -0.29, 1.2, 0.28, 0.03],
        ],
    );
    boxes(
        it,
        color,
        &[
            [0.59, 0.2, 0.0, 0.03, 0.28, 0.6],
            [-0.59, 0.2, 0.0, 0.03, 0.28, 0.6],
            [0.2, 0.2, 0.0, 0.02, 0.28, 0.58],
            [-0.2, 0.2, 0.0, 0.02, 0.28, 0.58],
        ],
    );
    for (x, z, number) in each(3, 7) {
        turned(it, at(x * 0.395, 0.24, z * 0.075), (Vec3::X, 0.16), |it| {
            boxes(
                it,
                gay(number),
                &[[
                    0.0,
                    0.0,
                    0.0,
                    0.3 + f32::from(number % 3) * 0.02,
                    0.34 + f32::from(number % 4) * 0.03,
                    0.025,
                ]],
            );
            labels(
                it,
                shade(gay(number + 2), 1.2),
                &[[0.0, 0.26, -0.014, 0.18, 0.1]],
            );
        });
    }
}

/// A box to give books back.
pub(crate) fn book_return(it: &mut Solid, color: Color) {
    it.bevelled(at(0.0, 0.66, 0.0), at(0.8, 1.16, 0.7), 0.06, color);
    boxes(it, IRON, &[[0.0, 0.0, 0.0, 0.7, 0.09, 0.6]]);
    boxes(it, STEEL, &[[0.0, 0.92, -0.35, 0.6, 0.18, 0.03]]);
    boxes(it, DARK, &[[0.0, 0.97, -0.362, 0.52, 0.08, 0.015]]);
    boxes(it, STEEL, &[[0.0, 0.93, -0.41, 0.56, 0.02, 0.1]]);
    labels(it, WHITE, &[[0.0, 0.6, -0.353, 0.6, 0.4]]);
    labels(
        it,
        color,
        &[
            [-0.13, 0.6, -0.356, 0.2, 0.24],
            [0.13, 0.6, -0.356, 0.2, 0.24],
        ],
    );
    labels(it, WHITE, &[[0.0, 0.6, -0.358, 0.02, 0.3]]);
    words(it, at(0.0, 1.15, -0.353), 0.1, "BOOKS", WHITE);
}

/// A large atlas open on a stand.
pub(crate) fn atlas_stand(it: &mut Solid, color: Color) {
    for level in 0..5_u8 {
        boxes(
            it,
            color,
            &[[0.0, 0.1 + f32::from(level) * 0.17, 0.0, 0.75, 0.02, 0.5]],
        );
    }
    boxes(
        it,
        color,
        &[
            [0.37, 0.0, 0.24, 0.04, 1.0, 0.04],
            [-0.37, 0.0, 0.24, 0.04, 1.0, 0.04],
            [0.37, 0.0, -0.24, 0.04, 1.0, 0.04],
            [-0.37, 0.0, -0.24, 0.04, 1.0, 0.04],
        ],
    );
    boxes(it, shade(BLUE, 0.7), &[[-0.1, 0.12, 0.0, 0.44, 0.05, 0.36]]);
    boxes(it, shade(RED, 0.6), &[[0.05, 0.29, 0.0, 0.5, 0.05, 0.38]]);
    boxes(it, shade(GREEN, 0.6), &[[0.0, 0.46, 0.0, 0.46, 0.06, 0.36]]);
    turned(it, at(0.0, 1.06, 0.0), (Vec3::X, -0.4), |it| {
        it.bevelled(Vec3::ZERO, at(0.86, 0.03, 0.56), 0.01, color);
        boxes(it, color, &[[0.0, 0.01, -0.27, 0.86, 0.05, 0.02]]);
        for side in [-1.0_f32, 1.0] {
            boxes(
                it,
                shade(RED, 0.5),
                &[[side * 0.2, 0.015, 0.0, 0.39, 0.012, 0.46]],
            );
            boxes(it, WHITE, &[[side * 0.19, 0.027, 0.0, 0.36, 0.022, 0.43]]);
            boxes(
                it,
                shade(BLUE, 2.0),
                &[[side * 0.19, 0.049, 0.0, 0.32, 0.002, 0.38]],
            );
            orbs(
                it,
                shade(GREEN, 1.6),
                &[
                    [side * 0.19 - 0.03, 0.05, 0.05, 0.16, 0.006, 0.2],
                    [side * 0.19 + 0.06, 0.05, -0.1, 0.1, 0.006, 0.1],
                ],
            );
            orbs(
                it,
                YELLOW,
                &[[side * 0.19 - 0.05, 0.0505, 0.0, 0.08, 0.006, 0.1]],
            );
        }
    });
}

/// A desk with walls to read in peace.
pub(crate) fn study_booth(it: &mut Solid, color: Color) {
    boxes(
        it,
        color,
        &[
            [0.5, 0.0, 0.0, 0.04, 1.35, 0.75],
            [-0.5, 0.0, 0.0, 0.04, 1.35, 0.75],
        ],
    );
    boxes(
        it,
        color,
        &[
            [0.0, 0.7, 0.0, 0.96, 0.04, 0.72],
            [0.0, 0.3, 0.34, 0.96, 1.05, 0.03],
            [0.0, 1.1, 0.2, 0.96, 0.03, 0.26],
        ],
    );
    boxes(it, IRON, &[[0.0, 1.07, 0.1, 0.5, 0.03, 0.05]]);
    labels(it, GLOW, &[[0.0, 1.069, 0.1, 0.4, 0.03]]);
    for (x, _, number) in each(6, 1) {
        boxes(
            it,
            shade(gay(number), 0.7),
            &[[
                x * 0.05 - 0.2,
                1.13,
                0.2,
                0.04,
                0.18 + f32::from(number % 3) * 0.02,
                0.15,
            ]],
        );
    }
    boxes(it, WHITE, &[[0.0, 0.74, -0.08, 0.3, 0.015, 0.22]]);
    boxes(it, BLUE, &[[0.28, 0.74, 0.0, 0.18, 0.05, 0.24]]);
}

/// Wooden steps to reach the top shelf.
pub(crate) fn library_steps(it: &mut Solid, color: Color) {
    for step in 0..4_u8 {
        let (y, z) = (
            0.24 * (f32::from(step) + 1.0),
            -0.36 + f32::from(step) * 0.22,
        );
        boxes(
            it,
            shade(color, 1.2),
            &[[0.0, y - 0.03, z, 0.5, 0.03, 0.24]],
        );
        boxes(
            it,
            color,
            &[
                [0.23, 0.0, z, 0.035, y - 0.03, 0.2],
                [-0.23, 0.0, z, 0.035, y - 0.03, 0.2],
            ],
        );
    }
    rods(
        it,
        0.018,
        color,
        &[
            [0.24, 0.9, 0.32, 0.24, 1.75, 0.32],
            [-0.24, 0.9, 0.32, -0.24, 1.75, 0.32],
            [0.24, 0.25, -0.44, 0.24, 1.0, -0.44],
            [-0.24, 0.25, -0.44, -0.24, 1.0, -0.44],
            [0.24, 1.0, -0.44, 0.24, 1.75, 0.32],
            [-0.24, 1.0, -0.44, -0.24, 1.75, 0.32],
        ],
    );
    rods(it, 0.018, color, &[[-0.24, 1.75, 0.32, 0.24, 1.75, 0.32]]);
    wheels(
        it,
        (0.04, 0.03),
        BRASS,
        &[
            [0.28, 0.04, 0.28],
            [-0.28, 0.04, 0.28],
            [0.28, 0.04, -0.28],
            [-0.28, 0.04, -0.28],
        ],
    );
    settle(it);
}
