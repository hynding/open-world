//! What stands behind a bar.

use super::bits::{
    BLUE, COCOA, CONCRETE, CREAM, CRUST, DARK, GREEN, PANE, RED, YELLOW, each, gay, turned, upright,
};
use super::fits::{boxes, cans, drawers, labels, orbs, rods};
use super::parts::strewn;
use super::{IRON, STEEL, WOOD, at};
use crate::glow::GLOW;
use crate::solid::{Color, Solid, shade};
use ow_math::Vec3;

/// A mirrored wall of bottles behind a bar.
pub(crate) fn back_bar(it: &mut Solid, color: Color) {
    boxes(it, color, &[[0.0, 0.0, 0.0, 2.4, 0.9, 0.36]]);
    drawers(
        it,
        [-1.16, 0.1, -0.18],
        (2.32, 0.74),
        (4, 1),
        shade(color, 1.25),
    );
    boxes(it, shade(color, 0.7), &[[0.0, 0.9, 0.14, 2.4, 1.35, 0.06]]);
    labels(it, PANE, &[[0.0, 1.55, 0.105, 2.1, 1.15]]);
    boxes(
        it,
        color,
        &[
            [1.16, 0.9, 0.0, 0.09, 1.35, 0.34],
            [-1.16, 0.9, 0.0, 0.09, 1.35, 0.34],
        ],
    );
    boxes(it, shade(color, 1.2), &[[0.0, 2.2, 0.0, 2.5, 0.1, 0.4]]);
    boxes(
        it,
        shade(CONCRETE, 0.3),
        &[[0.0, 0.9, 0.0, 2.44, 0.04, 0.38]],
    );
    boxes(
        it,
        PANE,
        &[
            [0.0, 1.28, 0.0, 2.2, 0.02, 0.2],
            [0.0, 1.68, 0.0, 2.2, 0.02, 0.2],
        ],
    );
    boxes(
        it,
        GLOW,
        &[
            [0.0, 1.265, -0.09, 2.2, 0.015, 0.015],
            [0.0, 1.665, -0.09, 2.2, 0.015, 0.015],
        ],
    );
    for (x, y, number) in each(13, 3) {
        let tone = [CRUST, GREEN, PANE, COCOA, shade(YELLOW, 0.8), RED][usize::from(number % 6)];
        upright(
            it,
            at(x * 0.16, 1.32 + y * 0.385, 0.0),
            &[
                (0.0, 0.034),
                (0.16, 0.034),
                (0.2, 0.013),
                (0.25 + f32::from(number % 3) * 0.02, 0.013),
            ],
            7,
            tone,
        );
    }
}

/// A low fridge of bottles with a glass door.
pub(crate) fn beer_fridge(it: &mut Solid, color: Color) {
    boxes(it, color, &[[0.0, 0.0, 0.05, 1.3, 0.9, 0.45]]);
    boxes(it, GLOW, &[[0.0, 0.84, -0.2, 1.2, 0.02, 0.03]]);
    for (x, y, number) in each(12, 3) {
        cans(
            it,
            shade(gay(number / 12), 0.7),
            &[[x * 0.1, 0.38 + y * 0.26, -0.2, 0.03, 0.2]],
        );
    }
    boxes(
        it,
        STEEL,
        &[
            [0.0, 0.1, -0.2, 1.24, 0.02, 0.08],
            [0.0, 0.36, -0.2, 1.24, 0.02, 0.08],
            [0.0, 0.6, -0.2, 1.24, 0.02, 0.08],
        ],
    );
    boxes(
        it,
        shade(color, 1.6),
        &[
            [0.62, 0.06, -0.24, 0.05, 0.8, 0.03],
            [-0.62, 0.06, -0.24, 0.05, 0.8, 0.03],
        ],
    );
    boxes(
        it,
        shade(color, 1.6),
        &[
            [0.0, 0.06, -0.24, 1.28, 0.05, 0.03],
            [0.0, 0.82, -0.24, 1.28, 0.05, 0.03],
            [0.0, 0.06, -0.24, 0.06, 0.8, 0.03],
        ],
    );
    boxes(
        it,
        STEEL,
        &[
            [0.07, 0.4, -0.27, 0.02, 0.24, 0.02],
            [-0.07, 0.4, -0.27, 0.02, 0.24, 0.02],
        ],
    );
}

/// A row of taps for beer.
pub(crate) fn tall_beer_taps(it: &mut Solid, color: Color) {
    boxes(it, color, &[[0.0, 0.32, 0.0, 0.9, 0.12, 0.14]]);
    boxes(
        it,
        color,
        &[
            [0.34, 0.0, 0.0, 0.09, 0.34, 0.11],
            [-0.34, 0.0, 0.0, 0.09, 0.34, 0.11],
        ],
    );
    boxes(it, STEEL, &[[0.0, 0.0, -0.06, 0.9, 0.03, 0.3]]);
    for (x, _, number) in each(6, 1) {
        rods(
            it,
            0.012,
            STEEL,
            &[
                [x * 0.14, 0.36, -0.07, x * 0.14, 0.34, -0.15],
                [x * 0.14, 0.34, -0.15, x * 0.14, 0.25, -0.15],
            ],
        );
        boxes(
            it,
            gay(number),
            &[[x * 0.14, 0.42, -0.05, 0.035, 0.18, 0.03]],
        );
        cans(it, color, &[[x * 0.14, 0.4, -0.05, 0.012, 0.04]]);
    }
    for (x, _, number) in each(4, 1) {
        upright(
            it,
            at(x * 0.2, 0.03, -0.14),
            &[(0.0, 0.03), (0.11, 0.038), (0.11, 0.03)],
            9,
            if number % 2 == 0 {
                shade(YELLOW, 0.9)
            } else {
                COCOA
            },
        );
    }
    for (x, _, _) in each(4, 1) {
        cans(it, CREAM, &[[x * 0.2, 0.14, -0.14, 0.036, 0.02]]);
    }
}

/// Glasses hung over a bar.
pub(crate) fn hanging_glasses(it: &mut Solid, color: Color) {
    boxes(
        it,
        IRON,
        &[
            [0.85, 0.0, 0.2, 0.04, 2.2, 0.04],
            [-0.85, 0.0, 0.2, 0.04, 2.2, 0.04],
            [0.85, 0.0, -0.2, 0.04, 2.2, 0.04],
            [-0.85, 0.0, -0.2, 0.04, 2.2, 0.04],
        ],
    );
    boxes(it, color, &[[0.0, 2.14, 0.0, 1.8, 0.06, 0.5]]);
    boxes(it, color, &[[0.0, 1.0, 0.0, 1.8, 0.06, 0.5]]);
    for (x, _, _) in each(9, 1) {
        boxes(it, IRON, &[[x * 0.19, 2.1, 0.0, 0.02, 0.04, 0.42]]);
    }
    for (x, z, _) in each(8, 3) {
        upright(
            it,
            at(x * 0.19, 1.88, z * 0.14),
            &[
                (0.0, 0.032),
                (0.05, 0.04),
                (0.12, 0.006),
                (0.2, 0.006),
                (0.21, 0.034),
            ],
            6,
            PANE,
        );
    }
    for (x, _, number) in each(7, 1) {
        upright(
            it,
            at(x * 0.2, 1.06, 0.1),
            &[(0.0, 0.035), (0.18, 0.035), (0.22, 0.013), (0.28, 0.013)],
            8,
            if number % 2 == 0 { GREEN } else { CRUST },
        );
    }
}

/// A steel sink full of ice.
pub(crate) fn ice_well(it: &mut Solid, color: Color) {
    boxes(
        it,
        color,
        &[
            [0.4, 0.0, 0.24, 0.05, 0.8, 0.05],
            [-0.4, 0.0, 0.24, 0.05, 0.8, 0.05],
            [0.4, 0.0, -0.24, 0.05, 0.8, 0.05],
            [-0.4, 0.0, -0.24, 0.05, 0.8, 0.05],
        ],
    );
    boxes(
        it,
        color,
        &[
            [0.0, 0.5, 0.28, 0.9, 0.4, 0.03],
            [0.0, 0.5, -0.28, 0.9, 0.4, 0.03],
            [0.0, 0.5, 0.0, 0.9, 0.03, 0.56],
        ],
    );
    boxes(
        it,
        color,
        &[
            [0.44, 0.5, 0.0, 0.03, 0.4, 0.56],
            [-0.44, 0.5, 0.0, 0.03, 0.4, 0.56],
        ],
    );
    for number in 0..38_u8 {
        let (x, z) = strewn(number);
        turned(
            it,
            at(x * 0.78 - 0.39, 0.8 + z * 0.05, z * 0.46 - 0.23),
            (Vec3::Y, x * 6.0),
            |it| it.block(Vec3::ZERO, at(0.07, 0.06, 0.07), shade(PANE, 1.1 + x * 0.4)),
        );
    }
    for (x, tone) in [(-0.25_f32, GREEN), (0.02, CRUST), (0.28, GREEN)] {
        turned(it, at(x, 0.84, 0.05), (Vec3::X, -0.5), |it| {
            it.turned(
                (Vec3::ZERO, Vec3::Y),
                &[(0.0, 0.04), (0.14, 0.04), (0.19, 0.014), (0.26, 0.014)],
                8,
                tone,
            )
        });
    }
    boxes(it, STEEL, &[[-0.1, 0.86, -0.1, 0.1, 0.02, 0.16]]);
    boxes(
        it,
        shade(color, 0.8),
        &[[0.0, 0.6, -0.36, 0.86, 0.03, 0.14]],
    );
    for (x, _, number) in each(6, 1) {
        cans(
            it,
            shade(gay(number), 0.8),
            &[[x * 0.13, 0.63, -0.36, 0.035, 0.22]],
        );
    }
}

/// A board where drinks are mixed.
pub(crate) fn cocktail_station(it: &mut Solid, color: Color) {
    boxes(it, color, &[[0.0, 0.0, 0.05, 1.3, 0.9, 0.5]]);
    boxes(
        it,
        shade(CONCRETE, 0.3),
        &[[0.0, 0.9, 0.0, 1.4, 0.05, 0.62]],
    );
    upright(
        it,
        at(-0.5, 0.95, 0.0),
        &[(0.0, 0.045), (0.14, 0.055), (0.2, 0.03), (0.24, 0.03)],
        12,
        STEEL,
    );
    upright(
        it,
        at(-0.34, 0.95, -0.1),
        &[(0.0, 0.04), (0.14, 0.05), (0.14, 0.043), (0.02, 0.035)],
        10,
        PANE,
    );
    boxes(it, DARK, &[[0.0, 0.95, -0.15, 0.5, 0.015, 0.2]]);
    for (x, _, number) in each(3, 1) {
        upright(
            it,
            at(x * 0.15, 0.965, -0.15),
            &[
                (0.0, 0.03),
                (0.006, 0.006),
                (0.07, 0.006),
                (0.12, 0.05),
                (0.12, 0.045),
            ],
            10,
            PANE,
        );
        orbs(
            it,
            shade(gay(number + 2), 1.3),
            &[[x * 0.15, 1.07, -0.15, 0.07, 0.03, 0.07]],
        );
    }
    boxes(it, WOOD, &[[0.45, 0.95, -0.08, 0.24, 0.02, 0.18]]);
    for (x, _, number) in each(3, 1) {
        orbs(
            it,
            if number == 1 {
                shade(GREEN, 1.6)
            } else {
                YELLOW
            },
            &[[0.45 + x * 0.07, 0.995, -0.08, 0.06, 0.05, 0.06]],
        );
    }
    for (x, _, number) in each(8, 1) {
        upright(
            it,
            at(x * 0.16, 0.95, 0.2),
            &[(0.0, 0.03), (0.17, 0.03), (0.2, 0.012), (0.26, 0.012)],
            7,
            shade(gay(number), 0.8),
        );
    }
    drawers(
        it,
        [-0.62, 0.08, -0.2],
        (1.24, 0.76),
        (3, 1),
        shade(color, 1.2),
    );
}

/// A machine that washes glasses.
pub(crate) fn glass_washer(it: &mut Solid, color: Color) {
    boxes(it, color, &[[0.0, 0.06, 0.03, 0.6, 0.76, 0.54]]);
    boxes(
        it,
        IRON,
        &[
            [0.25, 0.0, 0.2, 0.05, 0.06, 0.05],
            [-0.25, 0.0, 0.2, 0.05, 0.06, 0.05],
            [0.25, 0.0, -0.2, 0.05, 0.06, 0.05],
            [-0.25, 0.0, -0.2, 0.05, 0.06, 0.05],
        ],
    );
    boxes(
        it,
        shade(color, 1.2),
        &[[0.0, 0.14, -0.25, 0.56, 0.5, 0.03]],
    );
    rods(it, 0.012, STEEL, &[[-0.2, 0.6, -0.3, 0.2, 0.6, -0.3]]);
    boxes(it, DARK, &[[0.0, 0.68, -0.245, 0.54, 0.1, 0.02]]);
    cans(it, shade(GREEN, 2.0), &[[0.2, 0.72, -0.26, 0.012, 0.015]]);
    boxes(it, shade(BLUE, 1.4), &[[0.0, 0.82, 0.0, 0.5, 0.1, 0.46]]);
    for (x, z, _) in each(5, 4) {
        upright(
            it,
            at(x * 0.095, 0.84, z * 0.1),
            &[(0.0, 0.034), (0.12, 0.038), (0.125, 0.03)],
            7,
            PANE,
        );
    }
}

/// A wall of wine bottles lying down.
pub(crate) fn wine_wall(it: &mut Solid, color: Color) {
    boxes(
        it,
        color,
        &[
            [1.02, 0.0, 0.0, 0.05, 2.2, 0.34],
            [-1.02, 0.0, 0.0, 0.05, 2.2, 0.34],
        ],
    );
    boxes(
        it,
        color,
        &[
            [0.0, 0.0, 0.15, 2.05, 2.2, 0.03],
            [0.0, 0.0, 0.0, 2.05, 0.1, 0.34],
            [0.0, 2.17, 0.0, 2.1, 0.05, 0.36],
        ],
    );
    for row in 0..9_u8 {
        boxes(
            it,
            shade(color, 1.3),
            &[[0.0, 0.28 + f32::from(row) * 0.205, 0.0, 2.0, 0.02, 0.3]],
        );
    }
    for (x, y, number) in each(10, 8) {
        if number % 11 == 5 {
            continue;
        }
        it.turned(
            (at(x * 0.198, 1.155 + y * 0.205, 0.12), -Vec3::Z),
            &[(0.16, 0.036), (0.22, 0.013), (0.29, 0.013)],
            5,
            if number % 4 == 1 {
                CRUST
            } else {
                shade(GREEN, 0.5)
            },
        );
    }
}

/// Crates of empty bottles by the bar.
pub(crate) fn crate_of_empties(it: &mut Solid, color: Color) {
    for level in 0..3_u8 {
        let y = f32::from(level) * 0.27;
        boxes(
            it,
            shade(color, 1.0 + f32::from(level) * 0.3),
            &[
                [0.2, y, 0.0, 0.02, 0.25, 0.3],
                [-0.2, y, 0.0, 0.02, 0.25, 0.3],
            ],
        );
        boxes(
            it,
            shade(color, 1.0 + f32::from(level) * 0.3),
            &[
                [0.0, y, 0.15, 0.42, 0.25, 0.02],
                [0.0, y, -0.15, 0.42, 0.25, 0.02],
            ],
        );
        boxes(it, color, &[[0.0, y, 0.0, 0.4, 0.02, 0.3]]);
    }
    for (x, z, number) in each(5, 4) {
        if number % 6 != 2 {
            upright(
                it,
                at(x * 0.075, 0.57, z * 0.07),
                &[(0.0, 0.03), (0.15, 0.03), (0.19, 0.013), (0.25, 0.013)],
                7,
                if number % 3 == 0 {
                    shade(GREEN, 0.7)
                } else {
                    shade(CRUST, 0.6)
                },
            );
        }
    }
}
