//! What stands in fire stations.

use super::bits::{BRASS, CREAM, DARK, RED, YELLOW, cushion, settle, turns, upright};
use super::fits::{boxes, cans, labels, orbs, rings, rods};
use super::{IRON, STEEL, WHITE, at};
use crate::solid::{Color, Solid, shade};
use ow_math::Vec3;

/// Bottles of air for firefighters.
pub(crate) fn air_bottle_rack(it: &mut Solid, color: Color) {
    boxes(
        it,
        color,
        &[
            [0.6, 0.0, 0.22, 0.05, 1.5, 0.05],
            [-0.6, 0.0, 0.22, 0.05, 1.5, 0.05],
            [0.6, 0.0, -0.22, 0.05, 1.5, 0.05],
            [-0.6, 0.0, -0.22, 0.05, 1.5, 0.05],
        ],
    );
    for level in 0..3_u8 {
        let y = 0.15 + f32::from(level) * 0.48;
        boxes(
            it,
            color,
            &[
                [0.0, y, 0.2, 1.2, 0.05, 0.03],
                [0.0, y, -0.2, 1.2, 0.05, 0.03],
            ],
        );
        for spot in 0..5_u8 {
            let x = (f32::from(spot) - 2.0) * 0.22;
            it.turned(
                (at(x, y + 0.14, 0.27), -Vec3::Z),
                &[
                    (0.0, 0.04),
                    (0.04, 0.088),
                    (0.46, 0.088),
                    (0.53, 0.035),
                    (0.6, 0.03),
                ],
                12,
                if (spot + level) % 4 == 1 {
                    YELLOW
                } else {
                    shade(YELLOW, 0.75)
                },
            );
            cans(it, IRON, &[[x, y + 0.11, -0.32, 0.03, 0.06]]);
        }
    }
    boxes(it, color, &[[0.0, 1.5, 0.0, 1.25, 0.03, 0.5]]);
    boxes(it, YELLOW, &[[-0.3, 1.53, 0.0, 0.3, 0.16, 0.34]]);
    boxes(it, DARK, &[[0.2, 1.53, 0.0, 0.36, 0.1, 0.3]]);
}

/// A pole to slide down to the engines.
pub(crate) fn fire_pole(it: &mut Solid, color: Color) {
    cans(it, DARK, &[[0.0, 0.0, 0.0, 0.6, 0.12]]);
    cans(it, RED, &[[0.0, 0.12, 0.0, 0.5, 0.02]]);
    cans(it, color, &[[0.0, 0.14, 0.0, 0.045, 2.9]]);
    cans(
        it,
        IRON,
        &[[0.0, 0.14, 0.0, 0.12, 0.05], [0.0, 2.99, 0.0, 0.14, 0.05]],
    );
    rings(it, Vec3::Y, (0.62, 0.025), color, &[[0.0, 2.9, 0.0]]);
    for (sin, cos, _) in turns(4) {
        rods(
            it,
            0.02,
            color,
            &[[sin * 0.62, 2.9, cos * 0.62, sin * 0.1, 3.01, cos * 0.1]],
        );
    }
}

/// A bed with a locker for a firefighter.
pub(crate) fn crew_bunk(it: &mut Solid, color: Color) {
    boxes(
        it,
        IRON,
        &[
            [0.45, 0.0, 0.95, 0.05, 0.8, 0.05],
            [-0.45, 0.0, 0.95, 0.05, 0.8, 0.05],
            [0.45, 0.0, -0.95, 0.05, 0.5, 0.05],
            [-0.45, 0.0, -0.95, 0.05, 0.5, 0.05],
        ],
    );
    boxes(
        it,
        IRON,
        &[
            [0.0, 0.3, 0.0, 0.92, 0.07, 1.92],
            [0.0, 0.74, 0.95, 0.9, 0.05, 0.04],
            [0.0, 0.55, 0.95, 0.9, 0.05, 0.03],
        ],
    );
    it.bevelled(at(0.0, 0.45, 0.0), at(0.9, 0.18, 1.88), 0.05, WHITE);
    it.bevelled(at(0.0, 0.49, -0.25), at(0.94, 0.16, 1.38), 0.05, color);
    cushion(it, at(0.0, 0.59, 0.72), at(0.6, 0.13, 0.36), WHITE);
    boxes(it, shade(STEEL, 0.8), &[[0.85, 0.0, 0.7, 0.5, 1.8, 0.5]]);
    labels(
        it,
        DARK,
        &[
            [0.85, 1.6, 0.447, 0.3, 0.03],
            [0.85, 1.53, 0.447, 0.3, 0.03],
            [0.85, 1.46, 0.447, 0.3, 0.03],
        ],
    );
    boxes(it, DARK, &[[1.03, 0.9, 0.44, 0.03, 0.16, 0.02]]);
    boxes(
        it,
        DARK,
        &[
            [-0.15, 0.1, -0.9, 0.12, 0.2, 0.28],
            [0.05, 0.1, -0.9, 0.12, 0.2, 0.28],
        ],
    );
    boxes(
        it,
        DARK,
        &[
            [-0.15, 0.0, -0.95, 0.12, 0.1, 0.3],
            [0.05, 0.0, -0.95, 0.12, 0.1, 0.3],
        ],
    );
    boxes(it, RED, &[[0.85, 1.8, 0.7, 0.3, 0.14, 0.3]]);
}

/// Cutters and spreaders for wrecked cars.
pub(crate) fn rescue_tools(it: &mut Solid, color: Color) {
    boxes(
        it,
        color,
        &[
            [0.0, 0.0, 0.0, 1.5, 0.05, 0.7],
            [0.0, 0.8, 0.0, 1.5, 0.05, 0.7],
        ],
    );
    boxes(
        it,
        color,
        &[
            [0.71, 0.0, 0.31, 0.05, 0.8, 0.05],
            [-0.71, 0.0, 0.31, 0.05, 0.8, 0.05],
            [0.71, 0.0, -0.31, 0.05, 0.8, 0.05],
            [-0.71, 0.0, -0.31, 0.05, 0.8, 0.05],
        ],
    );
    for (x, tone) in [(-0.45_f32, RED), (0.12, YELLOW)] {
        it.bar(at(x, 0.95, 0.28), at(x, 0.95, -0.02), 0.085, 12, tone);
        it.bar(at(x, 0.95, 0.3), at(x, 0.95, 0.28), 0.06, 12, DARK);
        it.pipe(
            &[
                at(x, 0.99, 0.2),
                at(x, 1.14, 0.18),
                at(x, 1.14, 0.06),
                at(x, 0.99, 0.04),
            ],
            0.016,
            6,
            IRON,
        );
        for side in [-1.0_f32, 1.0] {
            boxes(
                it,
                STEEL,
                &[[x + side * 0.1, 0.93, -0.14, 0.05, 0.045, 0.12]],
            );
            rods(
                it,
                0.02,
                STEEL,
                &[
                    [x + side * 0.03, 0.95, 0.0, x + side * 0.15, 0.95, -0.16],
                    [x + side * 0.15, 0.95, -0.16, x + side * 0.055, 0.95, -0.33],
                ],
            );
        }
    }
    it.bar(at(0.5, 0.93, 0.25), at(0.5, 0.93, -0.25), 0.06, 12, RED);
    it.bar(at(0.5, 0.93, -0.25), at(0.5, 0.93, -0.33), 0.035, 12, STEEL);
    boxes(it, RED, &[[-0.4, 0.05, 0.0, 0.5, 0.4, 0.42]]);
    boxes(it, STEEL, &[[-0.4, 0.45, 0.0, 0.5, 0.03, 0.3]]);
    rings(
        it,
        Vec3::Y,
        (0.17, 0.03),
        DARK,
        &[[0.3, 0.09, 0.0], [0.3, 0.15, 0.0], [0.3, 0.21, 0.0]],
    );
}

/// Wet hoses hung over a rack.
pub(crate) fn hose_drying_rack(it: &mut Solid, color: Color) {
    boxes(
        it,
        color,
        &[
            [0.8, 0.0, 0.5, 0.08, 1.9, 0.08],
            [-0.8, 0.0, 0.5, 0.08, 1.9, 0.08],
            [0.8, 0.0, -0.5, 0.08, 1.9, 0.08],
            [-0.8, 0.0, -0.5, 0.08, 1.9, 0.08],
        ],
    );
    boxes(
        it,
        color,
        &[
            [0.8, 1.82, 0.0, 0.08, 0.08, 1.1],
            [-0.8, 1.82, 0.0, 0.08, 0.08, 1.1],
        ],
    );
    rods(
        it,
        0.03,
        color,
        &[
            [-0.8, 1.94, 0.35, 0.8, 1.94, 0.35],
            [-0.8, 1.94, -0.35, 0.8, 1.94, -0.35],
        ],
    );
    for spot in 0..6_u8 {
        let x = (f32::from(spot) - 2.5) * 0.24;
        let tone = if spot % 3 == 1 {
            RED
        } else if spot % 3 == 2 {
            YELLOW
        } else {
            CREAM
        };
        let low = 0.3 + f32::from(spot % 4) * 0.18;
        for z in [-0.35_f32, 0.35] {
            boxes(
                it,
                shade(tone, 0.8),
                &[
                    [x, low, z - 0.05, 0.09, 1.68 - low, 0.014],
                    [x, low + 0.1, z + 0.045, 0.09, 1.58 - low, 0.014],
                ],
            );
            cans(it, BRASS, &[[x, low - 0.08, z - 0.045, 0.035, 0.09]]);
        }
        boxes(
            it,
            shade(tone, 0.8),
            &[
                [x, 1.975, -0.35, 0.09, 0.014, 0.11],
                [x, 1.975, 0.35, 0.09, 0.014, 0.11],
            ],
        );
    }
}

/// Boots and trousers ready to jump into.
pub(crate) fn ready_boots(it: &mut Solid, color: Color) {
    for x in [-0.14_f32, 0.14] {
        orbs(it, DARK, &[[x, 0.06, -0.1, 0.13, 0.13, 0.3]]);
        upright(
            it,
            at(x, 0.0, 0.02),
            &[(0.0, 0.075), (0.28, 0.08)],
            10,
            DARK,
        );
        for fold in 0..4_u8 {
            upright(
                it,
                at(x, 0.24 + f32::from(fold) * 0.055, 0.02),
                &[(0.0, 0.09), (0.027, 0.115), (0.055, 0.09)],
                12,
                shade(color, 0.7 + f32::from(fold % 2) * 0.2),
            );
        }
        rings(
            it,
            Vec3::Y,
            (0.092, 0.012),
            shade(STEEL, 1.5),
            &[[x, 0.27, 0.02]],
        );
    }
    rings(
        it,
        Vec3::Y,
        (0.15, 0.03),
        shade(color, 0.8),
        &[[0.0, 0.47, 0.03]],
    );
    it.pipe(
        &[
            at(-0.14, 0.48, 0.1),
            at(-0.2, 0.55, 0.18),
            at(-0.22, 0.3, 0.3),
            at(-0.18, 0.02, 0.34),
        ],
        0.016,
        6,
        RED,
    );
    it.pipe(
        &[
            at(0.14, 0.48, 0.1),
            at(0.2, 0.55, 0.18),
            at(0.22, 0.3, 0.3),
            at(0.18, 0.02, 0.34),
        ],
        0.016,
        6,
        RED,
    );
    settle(it);
}
