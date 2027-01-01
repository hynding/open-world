//! What stands in salons.

use super::bits::{
    BASIN, BLUE, DARK, ORANGE, PANE, each, gay, ring, settle, stone, turned, turns, upright,
};
use super::fits::{boxes, cans, drawers, labels, orbs, rods};
use super::parts::{PINK, VIOLET};
use super::{IRON, STEEL, WHITE, WOOD, at};
use crate::glow::GLOW;
use crate::solid::{Color, Solid, shade};
use ow_math::Vec3;

/// A table for painting nails.
pub(crate) fn nail_table(it: &mut Solid, color: Color) {
    boxes(it, color, &[[0.0, 0.72, 0.0, 1.1, 0.04, 0.48]]);
    boxes(
        it,
        color,
        &[
            [0.42, 0.0, 0.02, 0.24, 0.72, 0.42],
            [-0.42, 0.0, 0.02, 0.24, 0.72, 0.42],
        ],
    );
    drawers(
        it,
        [0.32, 0.06, -0.19],
        (0.2, 0.6),
        (1, 4),
        shade(color, 0.9),
    );
    drawers(
        it,
        [-0.52, 0.06, -0.19],
        (0.2, 0.6),
        (1, 4),
        shade(color, 0.9),
    );
    boxes(it, shade(PINK, 1.3), &[[0.0, 0.76, -0.05, 0.26, 0.06, 0.1]]);
    boxes(it, WHITE, &[[0.3, 0.76, 0.05, 0.2, 0.11, 0.18]]);
    boxes(it, DARK, &[[0.3, 0.78, -0.045, 0.15, 0.06, 0.01]]);
    labels(it, shade(VIOLET, 3.0), &[[0.3, 0.81, -0.052, 0.12, 0.03]]);
    for (x, _, number) in each(7, 1) {
        cans(
            it,
            shade(gay(number), 1.2),
            &[[x * 0.045 - 0.28, 0.76, 0.16, 0.014, 0.045]],
        );
        cans(it, DARK, &[[x * 0.045 - 0.28, 0.805, 0.16, 0.008, 0.04]]);
    }
    cans(it, STEEL, &[[-0.48, 0.76, 0.1, 0.04, 0.02]]);
    rods(
        it,
        0.01,
        STEEL,
        &[
            [-0.48, 0.77, 0.1, -0.42, 1.15, 0.1],
            [-0.42, 1.15, 0.1, -0.18, 1.2, 0.0],
        ],
    );
    boxes(it, WHITE, &[[-0.12, 1.18, 0.0, 0.26, 0.03, 0.07]]);
    labels(it, GLOW, &[[-0.12, 1.179, 0.0, 0.22, 0.04]]);
    upright(
        it,
        at(-0.25, 0.76, -0.1),
        &[(0.0, 0.05), (0.04, 0.08)],
        12,
        shade(BASIN, 3.0),
    );
    settle(it);
}

/// A soft table with a hole for the face.
pub(crate) fn massage_table(it: &mut Solid, color: Color) {
    boxes(
        it,
        WOOD,
        &[
            [0.28, 0.0, 0.7, 0.05, 0.6, 0.05],
            [-0.28, 0.0, 0.7, 0.05, 0.6, 0.05],
            [0.28, 0.0, -0.7, 0.05, 0.6, 0.05],
            [-0.28, 0.0, -0.7, 0.05, 0.6, 0.05],
        ],
    );
    boxes(
        it,
        WOOD,
        &[
            [0.28, 0.2, 0.0, 0.03, 0.04, 1.4],
            [-0.28, 0.2, 0.0, 0.03, 0.04, 1.4],
        ],
    );
    boxes(
        it,
        WOOD,
        &[
            [0.0, 0.56, 0.7, 0.6, 0.05, 0.04],
            [0.0, 0.56, -0.7, 0.6, 0.05, 0.04],
        ],
    );
    it.bevelled(at(0.0, 0.66, 0.08), at(0.72, 0.11, 1.84), 0.04, color);
    ring(it, at(0.0, 0.69, -1.02), Vec3::Y, 0.12, 0.045, color);
    boxes(it, WHITE, &[[0.0, 0.715, 0.5, 0.74, 0.015, 0.8]]);
    it.bar(at(-0.3, 0.77, 0.7), at(0.3, 0.77, 0.7), 0.07, 12, color);
    for (x, _, number) in each(3, 1) {
        stone(
            it,
            at(x * 0.1, 0.73, 0.2),
            at(0.08, 0.04, 0.07),
            number + 4,
            DARK,
        );
    }
    boxes(it, WHITE, &[[0.2, 0.73, -0.5, 0.22, 0.08, 0.3]]);
    boxes(it, shade(color, 1.5), &[[0.2, 0.81, -0.5, 0.2, 0.05, 0.28]]);
}

/// A wall of nail polish in every colour.
pub(crate) fn polish_rack(it: &mut Solid, color: Color) {
    boxes(
        it,
        color,
        &[
            [0.0, 0.0, 0.1, 1.0, 0.1, 0.3],
            [0.0, 0.1, 0.2, 1.0, 1.6, 0.03],
        ],
    );
    for (x, y, number) in each(12, 9) {
        let foot = 0.3 + (y + 4.0) * 0.16;
        if x < -5.0 {
            boxes(it, PANE, &[[0.0, foot - 0.015, 0.14, 0.98, 0.015, 0.1]]);
        }
        let tone = gay(number / 3 + number / 12);
        boxes(
            it,
            shade(tone, 0.6 + f32::from(number % 3) * 0.35),
            &[[x * 0.076, foot, 0.14, 0.034, 0.05, 0.034]],
        );
        boxes(
            it,
            DARK,
            &[[x * 0.076, foot + 0.05, 0.14, 0.018, 0.045, 0.018]],
        );
    }
}

/// Wigs on four heads.
pub(crate) fn wig_heads(it: &mut Solid, color: Color) {
    boxes(it, color, &[[0.0, 0.75, 0.0, 1.5, 0.05, 0.4]]);
    boxes(
        it,
        IRON,
        &[
            [0.7, 0.0, 0.16, 0.04, 0.75, 0.04],
            [-0.7, 0.0, 0.16, 0.04, 0.75, 0.04],
            [0.7, 0.0, -0.16, 0.04, 0.75, 0.04],
            [-0.7, 0.0, -0.16, 0.04, 0.75, 0.04],
        ],
    );
    for (x, tone, long) in [
        (-0.54_f32, [0.5, 0.3, 0.08, 1.0], 0.3_f32),
        (-0.18, [0.25, 0.04, 0.02, 1.0], 0.14),
        (0.18, DARK, 0.34),
        (0.54, [0.7, 0.2, 0.45, 1.0], 0.18),
    ] {
        upright(
            it,
            at(x, 0.8, 0.0),
            &[(0.0, 0.09), (0.03, 0.09), (0.08, 0.05), (0.16, 0.05)],
            12,
            shade(WHITE, 0.9),
        );
        orbs(it, shade(WHITE, 0.9), &[[x, 1.05, -0.01, 0.15, 0.21, 0.18]]);
        orbs(
            it,
            shade(WHITE, 0.9),
            &[[x, 1.03, -0.105, 0.025, 0.05, 0.03]],
        );
        orbs(it, tone, &[[x, 1.1, 0.03, 0.2, 0.2, 0.2]]);
        orbs(
            it,
            tone,
            &[
                [0.07, 0.0, 0.0, 0.01, 0.01, 0.01],
                [-0.07, 0.0, 0.0, 0.01, 0.01, 0.01],
            ],
        );
        for (sin, cos, _) in turns(11) {
            if cos < -0.55 {
                continue;
            }
            rods(
                it,
                0.03,
                shade(tone, 1.15),
                &[[
                    x + sin * 0.085,
                    1.1,
                    0.02 + cos * 0.085,
                    x + sin * 0.105,
                    1.1 - long,
                    0.02 + cos * 0.1,
                ]],
            );
        }
    }
    settle(it);
}

/// A chair with a basin to wash hair.
pub(crate) fn hair_wash_chair(it: &mut Solid, color: Color) {
    boxes(it, IRON, &[[0.0, 0.0, -0.1, 0.6, 0.06, 0.9]]);
    boxes(it, IRON, &[[0.0, 0.06, -0.1, 0.2, 0.3, 0.3]]);
    it.bevelled(at(0.0, 0.43, -0.15), at(0.58, 0.14, 0.58), 0.05, color);
    turned(it, at(0.0, 0.5, 0.12), (Vec3::X, 0.3), |it| {
        it.bevelled(at(0.0, 0.25, 0.05), at(0.56, 0.55, 0.12), 0.05, color);
    });
    turned(it, at(0.0, 0.42, -0.45), (Vec3::X, 0.35), |it| {
        it.bevelled(at(0.0, 0.0, -0.18), at(0.5, 0.1, 0.44), 0.04, color);
    });
    boxes(
        it,
        STEEL,
        &[
            [0.33, 0.6, -0.12, 0.07, 0.05, 0.5],
            [-0.33, 0.6, -0.12, 0.07, 0.05, 0.5],
            [0.33, 0.1, 0.05, 0.05, 0.5, 0.06],
            [-0.33, 0.1, 0.05, 0.05, 0.5, 0.06],
        ],
    );
    boxes(it, WHITE, &[[0.0, 0.0, 0.68, 0.4, 0.85, 0.34]]);
    upright(
        it,
        at(0.0, 0.78, 0.6),
        &[
            (0.0, 0.15),
            (0.12, 0.29),
            (0.16, 0.29),
            (0.16, 0.25),
            (0.06, 0.13),
        ],
        16,
        WHITE,
    );
    cans(it, STEEL, &[[0.0, 0.88, 0.8, 0.025, 0.12]]);
    it.pipe(
        &[at(0.0, 1.0, 0.8), at(0.0, 1.05, 0.74), at(0.0, 1.02, 0.66)],
        0.014,
        6,
        STEEL,
    );
    cans(
        it,
        DARK,
        &[
            [-0.18, 0.94, 0.78, 0.03, 0.17],
            [-0.11, 0.94, 0.8, 0.03, 0.15],
        ],
    );
    boxes(it, shade(BLUE, 2.0), &[[0.18, 0.94, 0.76, 0.14, 0.05, 0.2]]);
}

/// A cabinet of hot towels.
pub(crate) fn towel_warmer(it: &mut Solid, color: Color) {
    boxes(it, shade(color, 0.8), &[[0.0, 0.0, 0.0, 0.5, 0.7, 0.42]]);
    drawers(
        it,
        [-0.22, 0.05, -0.21],
        (0.44, 0.6),
        (1, 2),
        shade(color, 0.9),
    );
    boxes(
        it,
        color,
        &[
            [0.0, 0.7, 0.17, 0.5, 0.46, 0.04],
            [0.0, 0.7, 0.0, 0.5, 0.05, 0.38],
            [0.0, 1.12, 0.0, 0.5, 0.05, 0.38],
        ],
    );
    boxes(
        it,
        color,
        &[
            [0.24, 0.7, 0.0, 0.03, 0.46, 0.38],
            [-0.24, 0.7, 0.0, 0.03, 0.46, 0.38],
        ],
    );
    boxes(it, STEEL, &[[0.0, 0.92, 0.0, 0.44, 0.01, 0.34]]);
    for (x, level, number) in each(4, 2) {
        for row in 0..2_u8 {
            it.bar(
                at(
                    x * 0.1,
                    0.795 + (level + 0.5) * 0.18 + f32::from(row) * 0.072,
                    -0.16,
                ),
                at(
                    x * 0.1,
                    0.795 + (level + 0.5) * 0.18 + f32::from(row) * 0.072,
                    0.14,
                ),
                0.037,
                9,
                if number % 3 == 0 {
                    shade(BLUE, 2.5)
                } else {
                    WHITE
                },
            );
        }
    }
    boxes(it, color, &[[-0.26, 0.72, -0.42, 0.03, 0.42, 0.46]]);
    labels(
        it,
        shade(ORANGE, 1.3),
        &[[0.15, 1.145, -0.193, 0.06, 0.025]],
    );
}

/// A soft chair with a bath for the feet.
pub(crate) fn foot_bath_chair(it: &mut Solid, color: Color) {
    boxes(it, WHITE, &[[0.0, 0.0, -0.05, 0.75, 0.4, 1.0]]);
    it.bevelled(at(0.0, 0.5, 0.22), at(0.6, 0.18, 0.56), 0.07, color);
    turned(it, at(0.0, 0.55, 0.45), (Vec3::X, 0.18), |it| {
        it.bevelled(at(0.0, 0.38, 0.05), at(0.6, 0.8, 0.16), 0.07, color);
        it.bevelled(
            at(0.0, 0.7, -0.05),
            at(0.36, 0.18, 0.1),
            0.04,
            shade(color, 1.3),
        );
    });
    boxes(
        it,
        shade(color, 0.8),
        &[
            [0.37, 0.58, 0.2, 0.14, 0.1, 0.6],
            [-0.37, 0.58, 0.2, 0.14, 0.1, 0.6],
            [0.37, 0.3, 0.2, 0.12, 0.3, 0.5],
            [-0.37, 0.3, 0.2, 0.12, 0.3, 0.5],
        ],
    );
    upright(
        it,
        at(0.0, 0.1, -0.72),
        &[
            (0.0, 0.3),
            (0.22, 0.37),
            (0.28, 0.37),
            (0.28, 0.32),
            (0.1, 0.28),
        ],
        18,
        WHITE,
    );
    cans(it, shade(BLUE, 3.5), &[[0.0, 0.28, -0.72, 0.31, 0.03]]);
    boxes(it, color, &[[0.0, 0.38, -0.34, 0.26, 0.08, 0.14]]);
    cans(it, STEEL, &[[0.2, 0.4, -0.4, 0.02, 0.12]]);
    orbs(
        it,
        WHITE,
        &[
            [-0.1, 0.33, -0.75, 0.08, 0.05, 0.08],
            [0.05, 0.33, -0.85, 0.1, 0.05, 0.08],
            [0.14, 0.33, -0.66, 0.07, 0.05, 0.07],
        ],
    );
    cans(it, DARK, &[[0.37, 0.68, 0.0, 0.04, 0.02]]);
}
