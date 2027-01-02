//! What stands outside hospitals.

use super::bits::{
    BLUE, CONCRETE, CREAM, DARK, LEAF, RED, YELLOW, at_each, corners, each, gay, settle, two_sided,
    upright,
};
use super::fits::{boxes, cans, labels, orbs, rings, rods, wheels};
use super::parts::words;
use super::{IRON, RUBBER, STEEL, WHITE, at};
use crate::glow::GLOW;
use crate::solid::{Color, Solid, shade};
use ow_math::Vec3;

/// A tall white tank of oxygen.
pub(crate) fn oxygen_tank(it: &mut Solid, color: Color) {
    boxes(it, CONCRETE, &[[0.0, 0.0, 0.0, 3.0, 0.2, 2.4]]);
    for (a, b) in corners(0.6, 0.6) {
        boxes(it, STEEL, &[[a, 0.2, b, 0.14, 0.7, 0.14]]);
    }
    upright(
        it,
        at(0.0, 0.8, 0.0),
        &[
            (0.0, 0.3),
            (0.15, 0.75),
            (0.4, 0.95),
            (4.4, 0.95),
            (4.7, 0.75),
            (4.9, 0.3),
            (4.95, 0.05),
        ],
        24,
        color,
    );
    upright(
        it,
        at(0.0, 3.8, 0.0),
        &[(0.0, 0.96), (0.25, 0.96)],
        24,
        BLUE,
    );
    words(it, at(0.0, 3.3, -0.955), 0.28, "O2", BLUE);
    it.pipe(
        &[
            at(0.5, 0.9, -0.3),
            at(1.1, 0.7, -0.3),
            at(1.1, 1.4, -0.3),
            at(1.35, 1.4, -0.3),
            at(1.35, 0.2, -0.3),
        ],
        0.05,
        6,
        STEEL,
    );
    boxes(
        it,
        STEEL,
        &[
            [1.25, 0.4, 0.4, 0.3, 1.5, 0.05],
            [1.25, 0.4, -0.4, 0.3, 1.5, 0.05],
        ],
    );
    for (_, z, _) in each(1, 7) {
        boxes(
            it,
            shade(STEEL, 0.8),
            &[[1.25, 0.4, z * 0.12, 0.34, 1.5, 0.02]],
        );
    }
    rods(
        it,
        0.03,
        STEEL,
        &[
            [1.45, 0.2, 1.15, 1.45, 1.5, 1.15],
            [-1.45, 0.2, 1.15, -1.45, 1.5, 1.15],
            [1.45, 0.2, -1.15, 1.45, 1.5, -1.15],
            [-1.45, 0.2, -1.15, -1.45, 1.5, -1.15],
        ],
    );
    rods(
        it,
        0.02,
        STEEL,
        &[
            [-1.45, 1.5, 1.15, 1.45, 1.5, 1.15],
            [-1.45, 1.5, -1.15, 1.45, 1.5, -1.15],
        ],
    );
}

/// A lit red sign that shows the emergency door.
pub(crate) fn emergency_sign(it: &mut Solid, color: Color) {
    boxes(it, CONCRETE, &[[0.0, 0.0, 0.0, 2.5, 0.15, 0.6]]);
    boxes(
        it,
        IRON,
        &[
            [1.0, 0.15, 0.0, 0.14, 1.9, 0.14],
            [-1.0, 0.15, 0.0, 0.14, 1.9, 0.14],
        ],
    );
    boxes(it, color, &[[0.0, 1.3, 0.0, 2.5, 0.75, 0.3]]);
    labels(it, GLOW, &[[0.0, 1.9, -0.152, 2.3, 0.06]]);
    words(it, at(0.1, 1.63, -0.155), 0.28, "EMERGENCY", WHITE);
    boxes(it, WHITE, &[[0.0, 0.5, 0.0, 2.1, 0.7, 0.12]]);
    boxes(
        it,
        RED,
        &[
            [-0.75, 0.8, -0.065, 0.34, 0.1, 0.01],
            [-0.75, 0.68, -0.065, 0.1, 0.34, 0.01],
        ],
    );
    two_sided(
        it,
        &[
            at(0.5, 0.65, -0.066),
            at(0.5, 1.05, -0.066),
            at(0.85, 0.85, -0.066),
        ],
        RED,
    );
    boxes(it, RED, &[[0.2, 0.8, -0.065, 0.6, 0.1, 0.01]]);
}

/// Wheelchairs waiting in a row.
pub(crate) fn row_of_wheelchairs(it: &mut Solid, color: Color) {
    for (x, _, _) in each(2, 1) {
        let x = x * 0.82;
        for side in [-0.27_f32, 0.27] {
            rings(it, Vec3::X, (0.3, 0.018), RUBBER, &[[x + side, 0.31, 0.1]]);
            cans(it, STEEL, &[[x + side, 0.31, 0.1, 0.02, 0.02]]);
            rods(
                it,
                0.014,
                STEEL,
                &[
                    [x + side, 0.5, -0.25, x + side, 0.5, 0.25],
                    [x + side, 0.5, 0.25, x + side, 0.98, 0.36],
                    [x + side, 0.5, -0.25, x + side, 0.1, -0.4],
                    [x + side, 0.5, -0.1, x + side, 0.7, -0.1],
                ],
            );
            wheels(it, (0.08, 0.03), STEEL, &[[x + side, 0.08, -0.27]]);
            boxes(
                it,
                DARK,
                &[
                    [x + side, 0.7, 0.05, 0.05, 0.03, 0.28],
                    [x + side * 0.5, 0.1, -0.45, 0.16, 0.02, 0.18],
                ],
            );
        }
        boxes(
            it,
            color,
            &[
                [x, 0.48, 0.0, 0.48, 0.04, 0.44],
                [x, 0.54, 0.26, 0.48, 0.4, 0.03],
            ],
        );
    }
    settle(it);
}

/// A sign that keeps a place for ambulances.
pub(crate) fn ambulance_only_sign(it: &mut Solid, color: Color) {
    cans(it, STEEL, &[[0.0, 0.0, 0.0, 0.03, 2.3]]);
    boxes(it, WHITE, &[[0.0, 1.5, -0.03, 0.6, 0.8, 0.02]]);
    boxes(it, color, &[[0.0, 2.05, -0.042, 0.54, 0.2, 0.008]]);
    words(it, at(0.0, 2.15, -0.048), 0.08, "AMBULANCE", WHITE);
    words(it, at(0.0, 1.9, -0.044), 0.12, "ONLY", color);
    boxes(
        it,
        color,
        &[
            [0.0, 1.66, -0.042, 0.2, 0.07, 0.008],
            [0.0, 1.595, -0.042, 0.07, 0.2, 0.008],
        ],
    );
}

/// A roof over the way to a hospital's door.
pub(crate) fn hospital_canopy(it: &mut Solid, color: Color) {
    boxes(
        it,
        STEEL,
        &[
            [1.5, 0.0, 1.3, 0.16, 2.8, 0.16],
            [-1.5, 0.0, 1.3, 0.16, 2.8, 0.16],
            [1.5, 0.0, -1.3, 0.16, 2.8, 0.16],
            [-1.5, 0.0, -1.3, 0.16, 2.8, 0.16],
        ],
    );
    boxes(it, color, &[[0.0, 2.8, 0.0, 3.8, 0.25, 3.4]]);
    boxes(it, RED, &[[0.0, 2.86, -1.705, 3.8, 0.13, 0.01]]);
    for (x, z, _) in each(2, 2) {
        boxes(
            it,
            shade(WHITE, 1.1),
            &[[x * 1.6, 2.78, z * 1.5, 0.5, 0.03, 0.5]],
        );
    }
    rods(
        it,
        0.025,
        STEEL,
        &[
            [1.5, 0.9, -1.3, 1.5, 0.9, 1.3],
            [-1.5, 0.9, -1.3, -1.5, 0.9, 1.3],
        ],
    );
}

/// Red bins for waste of the sick.
pub(crate) fn red_waste_bins(it: &mut Solid, color: Color) {
    for (x, tone) in [(-0.62_f32, color), (0.0, color), (0.62, YELLOW)] {
        upright(it, at(x, 0.06, 0.0), &[(0.0, 0.33), (0.85, 0.39)], 4, tone);
        boxes(it, shade(tone, 0.8), &[[x, 0.92, 0.0, 0.6, 0.06, 0.62]]);
        boxes(it, DARK, &[[x, 0.97, 0.33, 0.4, 0.03, 0.05]]);
        labels(it, WHITE, &[[x, 0.6, -0.3, 0.2, 0.2]]);
        boxes(
            it,
            DARK,
            &[
                [x, 0.58, -0.304, 0.1, 0.05, 0.004],
                [x, 0.53, -0.304, 0.05, 0.14, 0.004],
            ],
        );
    }
    settle(it);
}

/// A sign that asks people not to smoke.
pub(crate) fn smoke_free_sign(it: &mut Solid, color: Color) {
    cans(it, STEEL, &[[0.0, 0.0, 0.0, 0.025, 1.9]]);
    boxes(it, color, &[[0.0, 1.3, -0.03, 0.46, 0.6, 0.015]]);
    rings(it, Vec3::Z, (0.14, 0.018), RED, &[[0.0, 1.66, -0.042]]);
    boxes(it, DARK, &[[0.0, 1.65, -0.042, 0.17, 0.025, 0.006]]);
    rods(it, 0.012, RED, &[[-0.09, 1.75, -0.046, 0.09, 1.57, -0.046]]);
    words(it, at(0.0, 1.4, -0.041), 0.075, "NO SMOKING", RED);
}

/// Flowers and balloons for somebody ill.
pub(crate) fn flowers_and_balloons(it: &mut Solid, color: Color) {
    upright(
        it,
        at(0.0, 0.0, 0.0),
        &[(0.0, 0.08), (0.2, 0.11), (0.22, 0.11), (0.22, 0.09)],
        14,
        WHITE,
    );
    for (way, piece) in at_each(14) {
        rods(
            it,
            0.004,
            LEAF,
            &[[
                0.0,
                0.2,
                0.0,
                way.x * 0.17,
                0.42 + way.y * 0.08,
                way.z * 0.17,
            ]],
        );
        orbs(
            it,
            shade(gay(piece), 1.2),
            &[[
                way.x * 0.17,
                0.43 + way.y * 0.08,
                way.z * 0.17,
                0.1,
                0.08,
                0.1,
            ]],
        );
    }
    for (x, y, z, tone) in [
        (-0.2_f32, 1.3_f32, 0.0_f32, color),
        (0.16, 1.45, 0.08, YELLOW),
        (0.05, 1.15, -0.12, BLUE),
    ] {
        rods(it, 0.003, WHITE, &[[0.0, 0.25, 0.0, x, y - 0.16, z]]);
        upright(
            it,
            at(x, y - 0.18, z),
            &[
                (0.0, 0.01),
                (0.04, 0.05),
                (0.14, 0.13),
                (0.24, 0.16),
                (0.33, 0.13),
                (0.38, 0.05),
            ],
            14,
            tone,
        );
    }
    boxes(it, CREAM, &[[0.2, 0.0, -0.1, 0.16, 0.1, 0.01]]);
}
