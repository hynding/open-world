//! What stands in banks and offices.

use super::bits::{
    BLUE, BRASS, CONCRETE, CRUST, DARK, GREEN, LINEN, PANE, RED, YELLOW, each, gay, settle, turned,
    turns, upright,
};
use super::fits::{boxes, cans, labels, rings, rods, shelving, wheels};
use super::parts::words;
use super::{IRON, STEEL, WHITE, at};
use crate::solid::{Color, Solid, shade};
use ow_math::Vec3;

/// A round door to a bank's vault.
pub(crate) fn vault_door(it: &mut Solid, color: Color) {
    boxes(it, IRON, &[[0.0, 0.0, 0.25, 2.7, 2.6, 0.2]]);
    it.turned(
        (at(0.0, 1.3, 0.16), -Vec3::Z),
        &[
            (0.0, 1.15),
            (0.14, 1.15),
            (0.16, 1.02),
            (0.3, 1.0),
            (0.32, 0.9),
        ],
        30,
        color,
    );
    rings(
        it,
        Vec3::Z,
        (1.05, 0.04),
        shade(STEEL, 0.7),
        &[[0.0, 1.3, 0.0]],
    );
    for (sin, cos, _) in turns(12) {
        it.bar(
            at(sin * 0.72, 1.3 + cos * 0.72, -0.16),
            at(sin * 1.02, 1.3 + cos * 1.02, -0.16),
            0.045,
            9,
            BRASS,
        );
    }
    rings(it, Vec3::Z, (0.32, 0.025), BRASS, &[[0.0, 1.3, -0.3]]);
    for (sin, cos, _) in turns(5) {
        rods(
            it,
            0.02,
            BRASS,
            &[[0.0, 1.3, -0.3, sin * 0.4, 1.3 + cos * 0.4, -0.3]],
        );
    }
    it.turned(
        (at(0.0, 1.3, -0.15), -Vec3::Z),
        &[(0.0, 0.1), (0.14, 0.08), (0.18, 0.06)],
        16,
        BRASS,
    );
    it.turned(
        (at(-0.45, 1.3, -0.15), -Vec3::Z),
        &[(0.0, 0.09), (0.05, 0.09), (0.06, 0.06), (0.1, 0.05)],
        18,
        DARK,
    );
    cans(
        it,
        STEEL,
        &[[1.28, 0.55, 0.0, 0.09, 0.4], [1.28, 1.65, 0.0, 0.09, 0.4]],
    );
    boxes(
        it,
        STEEL,
        &[
            [1.1, 0.65, 0.05, 0.4, 0.2, 0.12],
            [1.1, 1.75, 0.05, 0.4, 0.2, 0.12],
        ],
    );
}

/// A bank counter behind glass.
pub(crate) fn teller_window(it: &mut Solid, color: Color) {
    boxes(it, color, &[[0.0, 0.0, 0.0, 1.5, 1.0, 0.55]]);
    boxes(
        it,
        shade(color, 1.3),
        &[
            [-0.37, 0.12, -0.28, 0.62, 0.74, 0.02],
            [0.37, 0.12, -0.28, 0.62, 0.74, 0.02],
        ],
    );
    boxes(it, shade(CONCRETE, 1.4), &[[0.0, 1.0, 0.0, 1.6, 0.05, 0.7]]);
    boxes(
        it,
        BRASS,
        &[
            [0.76, 1.05, 0.0, 0.05, 1.0, 0.05],
            [-0.76, 1.05, 0.0, 0.05, 1.0, 0.05],
        ],
    );
    boxes(
        it,
        BRASS,
        &[
            [0.0, 2.02, 0.0, 1.57, 0.05, 0.06],
            [0.0, 1.05, 0.0, 1.5, 0.02, 0.03],
        ],
    );
    boxes(
        it,
        PANE,
        &[
            [-0.45, 1.07, 0.0, 0.58, 0.95, 0.015],
            [0.45, 1.07, 0.0, 0.58, 0.95, 0.015],
            [0.0, 1.35, 0.0, 0.32, 0.67, 0.015],
        ],
    );
    rings(it, Vec3::Z, (0.1, 0.012), BRASS, &[[0.0, 1.6, -0.012]]);
    boxes(it, STEEL, &[[0.0, 1.045, -0.05, 0.34, 0.02, 0.26]]);
    boxes(it, DARK, &[[0.45, 1.05, 0.22, 0.34, 0.28, 0.04]]);
    boxes(it, BLUE, &[[0.0, 2.07, 0.0, 0.6, 0.2, 0.04]]);
    words(it, at(0.0, 2.17, -0.022), 0.12, "OPEN", WHITE);
    boxes(
        it,
        shade(GREEN, 1.3),
        &[[0.05, 1.055, -0.12, 0.16, 0.03, 0.07]],
    );
    cans(it, STEEL, &[[-0.35, 1.05, -0.25, 0.03, 0.06]]);
    rods(it, 0.005, DARK, &[[-0.35, 1.1, -0.25, -0.28, 1.24, -0.22]]);
}

/// A wall of small locked boxes.
pub(crate) fn deposit_boxes(it: &mut Solid, color: Color) {
    boxes(it, IRON, &[[0.0, 0.0, 0.0, 1.6, 2.1, 0.5]]);
    for (x, y, number) in each(6, 9) {
        let tone = shade(color, 0.85 + 0.1 * f32::from(number % 3));
        boxes(
            it,
            tone,
            &[[
                x * 0.26,
                0.14 + (y + 4.0) * 0.215,
                -0.255,
                0.24,
                0.195,
                0.02,
            ]],
        );
        labels(
            it,
            DARK,
            &[[
                x * 0.26 + 0.06,
                0.24 + (y + 4.0) * 0.215,
                -0.267,
                0.02,
                0.03,
            ]],
        );
        labels(
            it,
            shade(WHITE, 0.8),
            &[[
                x * 0.26 - 0.05,
                0.24 + (y + 4.0) * 0.215,
                -0.267,
                0.07,
                0.035,
            ]],
        );
    }
}

/// A machine that counts coins.
pub(crate) fn coin_counter(it: &mut Solid, color: Color) {
    boxes(it, color, &[[0.0, 0.0, 0.0, 0.6, 1.0, 0.5]]);
    turned(it, at(0.0, 1.05, -0.02), (Vec3::X, -0.35), |it| {
        it.bevelled(Vec3::ZERO, at(0.6, 0.14, 0.52), 0.03, shade(color, 1.5));
        boxes(it, STEEL, &[[-0.1, 0.065, -0.02, 0.34, 0.02, 0.34]]);
        for (x, z, number) in each(5, 5) {
            cans(
                it,
                if number % 3 == 0 {
                    shade(STEEL, 1.5)
                } else {
                    BRASS
                },
                &[[x * 0.055 - 0.1, 0.085, z * 0.055 - 0.02, 0.024, 0.008]],
            );
        }
    });
    boxes(it, color, &[[0.16, 1.05, 0.2, 0.26, 0.38, 0.08]]);
    labels(it, shade(GREEN, 1.5), &[[0.16, 1.3, 0.155, 0.2, 0.14]]);
    boxes(
        it,
        DARK,
        &[
            [-0.14, 0.5, -0.26, 0.2, 0.16, 0.02],
            [0.16, 0.5, -0.255, 0.14, 0.08, 0.02],
        ],
    );
    boxes(it, shade(PANE, 0.7), &[[-0.14, 0.5, -0.3, 0.2, 0.1, 0.06]]);
    labels(it, YELLOW, &[[0.0, 0.86, -0.255, 0.5, 0.12]]);
    words(it, at(0.0, 0.86, -0.258), 0.09, "COINS", DARK);
}

/// A cart with sacks of money.
pub(crate) fn money_cart(it: &mut Solid, color: Color) {
    boxes(it, color, &[[0.0, 0.15, 0.0, 0.6, 0.05, 0.9]]);
    wheels(
        it,
        (0.07, 0.05),
        STEEL,
        &[
            [0.24, 0.08, 0.35],
            [-0.24, 0.08, 0.35],
            [0.24, 0.08, -0.35],
            [-0.24, 0.08, -0.35],
        ],
    );
    rods(
        it,
        0.016,
        color,
        &[
            [0.28, 0.2, 0.42, 0.28, 0.95, 0.42],
            [-0.28, 0.2, 0.42, -0.28, 0.95, 0.42],
            [0.28, 0.2, -0.42, 0.28, 0.95, -0.42],
            [-0.28, 0.2, -0.42, -0.28, 0.95, -0.42],
        ],
    );
    rods(
        it,
        0.016,
        color,
        &[
            [-0.28, 0.95, 0.42, 0.28, 0.95, 0.42],
            [-0.28, 0.95, -0.42, 0.28, 0.95, -0.42],
        ],
    );
    rods(
        it,
        0.014,
        color,
        &[
            [0.28, 0.95, -0.42, 0.28, 0.95, 0.42],
            [-0.28, 0.95, -0.42, -0.28, 0.95, 0.42],
            [0.28, 0.6, -0.42, 0.28, 0.6, 0.42],
            [-0.28, 0.6, -0.42, -0.28, 0.6, 0.42],
        ],
    );
    for (x, y, z, turn) in [
        (-0.12, 0.2, -0.2, 0.1_f32),
        (0.13, 0.2, 0.05, -0.2),
        (-0.1, 0.2, 0.26, 0.3),
        (0.02, 0.52, -0.06, 0.2),
    ] {
        upright(
            it,
            at(x, y, z),
            &[
                (0.0, 0.1),
                (0.05, 0.15),
                (0.22, 0.14),
                (0.31, 0.06),
                (0.34, 0.04),
                (0.39, 0.08),
            ],
            11,
            shade(LINEN, 0.75),
        );
        cans(it, CRUST, &[[x, y + 0.31, z, 0.05, 0.02]]);
        labels(
            it,
            GREEN,
            &[[x + turn * 0.01, y + 0.15, z - 0.155, 0.09, 0.1]],
        );
    }
    for (x, _, number) in each(3, 1) {
        boxes(
            it,
            shade(GREEN, 1.4),
            &[[
                x * 0.11 + 0.1,
                0.2,
                -0.33,
                0.09,
                0.06 + f32::from(number) * 0.03,
                0.16,
            ]],
        );
        boxes(
            it,
            WHITE,
            &[[x * 0.11 + 0.1, 0.22, -0.33, 0.092, 0.02, 0.162]],
        );
    }
    settle(it);
}

/// A large desk with a leather top.
pub(crate) fn boss_desk(it: &mut Solid, color: Color) {
    boxes(
        it,
        color,
        &[
            [0.7, 0.0, 0.0, 0.5, 0.72, 0.85],
            [-0.7, 0.0, 0.0, 0.5, 0.72, 0.85],
        ],
    );
    boxes(it, color, &[[0.0, 0.1, -0.3, 1.0, 0.62, 0.04]]);
    boxes(it, shade(color, 1.2), &[[0.0, 0.72, 0.0, 2.0, 0.06, 1.0]]);
    boxes(it, shade(GREEN, 0.5), &[[0.0, 0.78, 0.0, 1.5, 0.005, 0.7]]);
    boxes(
        it,
        shade(color, 1.3),
        &[
            [0.7, 0.1, -0.43, 0.36, 0.52, 0.02],
            [-0.7, 0.1, -0.43, 0.36, 0.52, 0.02],
        ],
    );
    boxes(
        it,
        shade(color, 1.3),
        &[[0.0, 0.18, -0.33, 0.8, 0.46, 0.02]],
    );
    cans(it, BRASS, &[[-0.7, 0.78, 0.1, 0.09, 0.02]]);
    cans(it, BRASS, &[[-0.7, 0.8, 0.1, 0.012, 0.3]]);
    it.turned(
        (at(-0.7, 1.2, 0.1), -Vec3::X),
        &[(-0.17, 0.02), (-0.16, 0.07), (0.16, 0.07), (0.17, 0.02)],
        12,
        GREEN,
    );
    boxes(it, LINEN, &[[0.1, 0.785, 0.2, 0.3, 0.03, 0.22]]);
    boxes(it, DARK, &[[0.65, 0.78, 0.1, 0.2, 0.05, 0.2]]);
    boxes(it, BRASS, &[[0.0, 0.78, -0.38, 0.3, 0.05, 0.04]]);
    boxes(it, RED, &[[0.5, 0.785, -0.15, 0.2, 0.04, 0.28]]);
    boxes(it, BLUE, &[[0.51, 0.825, -0.14, 0.19, 0.03, 0.26]]);
}

/// Shelves of ring binders.
pub(crate) fn file_shelves(it: &mut Solid, color: Color) {
    shelving(it, (1.0, 2.0, 0.35), 5, color);
    for (x, y, number) in each(10, 5) {
        if number % 11 == 7 {
            continue;
        }
        let foot = 0.12 + (y + 2.0) * 0.385;
        boxes(
            it,
            shade(gay(number / 4), 0.7),
            &[[x * 0.088, foot, -0.03, 0.078, 0.3, 0.26]],
        );
        labels(it, WHITE, &[[x * 0.088, foot + 0.17, -0.162, 0.05, 0.11]]);
    }
}

/// Small open boxes for letters.
pub(crate) fn pigeonholes(it: &mut Solid, color: Color) {
    boxes(it, shade(color, 0.7), &[[0.0, 0.0, 0.16, 1.4, 1.8, 0.02]]);
    boxes(
        it,
        color,
        &[
            [0.7, 0.0, 0.0, 0.03, 1.8, 0.34],
            [-0.7, 0.0, 0.0, 0.03, 1.8, 0.34],
        ],
    );
    for level in 0..8_u8 {
        boxes(
            it,
            color,
            &[[0.0, 0.28 + f32::from(level) * 0.215, 0.0, 1.4, 0.02, 0.34]],
        );
    }
    for (x, _, _) in each(6, 1) {
        boxes(it, color, &[[x * 0.234, 0.28, 0.0, 0.016, 1.5, 0.33]]);
    }
    boxes(it, shade(color, 0.8), &[[0.0, 0.0, 0.0, 1.38, 0.28, 0.32]]);
    for (x, y, number) in each(6, 7) {
        if number % 3 == 1 {
            continue;
        }
        let foot = 0.3 + (y + 3.0) * 0.215;
        boxes(
            it,
            shade(WHITE, 0.9),
            &[[
                x * 0.226,
                foot,
                -0.02,
                0.15,
                0.02 + f32::from(number % 4) * 0.018,
                0.24,
            ]],
        );
        labels(
            it,
            if number % 2 == 0 {
                shade(CRUST, 1.5)
            } else {
                shade(BLUE, 1.5)
            },
            &[[x * 0.226, foot + 0.012, -0.142, 0.12, 0.02]],
        );
    }
}
