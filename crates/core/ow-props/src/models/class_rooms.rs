//! What stands in schools.

use super::bits::{
    BASIN, BLUE, BRASS, CLAY, CONCRETE, CREAM, CRUST, DARK, GREEN, ORANGE, PANE, RED, YELLOW, each,
    gay, ring, settle, turned, turns, upright,
};
use super::fits::{boxes, cans, drawers, labels, orbs, rods};
use super::{IRON, STEEL, WHITE, WOOD, at};
use crate::solid::{Color, Solid, shade};
use ow_math::Vec3;

/// A bench with flasks and a burner.
pub(crate) fn science_bench(it: &mut Solid, color: Color) {
    boxes(
        it,
        WOOD,
        &[
            [0.6, 0.0, 0.0, 0.5, 0.84, 0.6],
            [-0.6, 0.0, 0.0, 0.5, 0.84, 0.6],
        ],
    );
    boxes(it, WOOD, &[[0.0, 0.1, 0.25, 0.8, 0.7, 0.03]]);
    boxes(it, color, &[[0.0, 0.84, 0.0, 1.9, 0.05, 0.8]]);
    boxes(it, STEEL, &[[0.65, 0.885, 0.1, 0.4, 0.012, 0.36]]);
    boxes(
        it,
        shade(BASIN, 0.4),
        &[[0.65, 0.892, 0.1, 0.34, 0.008, 0.3]],
    );
    it.pipe(
        &[
            at(0.65, 0.89, 0.3),
            at(0.65, 1.2, 0.3),
            at(0.65, 1.26, 0.22),
            at(0.65, 1.2, 0.14),
        ],
        0.014,
        6,
        STEEL,
    );
    for (x, tone) in [
        (-0.7_f32, shade(GREEN, 1.6)),
        (-0.5, shade(RED, 1.4)),
        (-0.28, shade(BLUE, 1.8)),
    ] {
        upright(
            it,
            at(x, 0.89, 0.18),
            &[
                (0.0, 0.07),
                (0.01, 0.075),
                (0.13, 0.02),
                (0.2, 0.02),
                (0.205, 0.026),
            ],
            12,
            PANE,
        );
        upright(
            it,
            at(x, 0.893, 0.18),
            &[(0.0, 0.071), (0.05, 0.058)],
            12,
            tone,
        );
    }
    cans(it, IRON, &[[0.0, 0.89, -0.05, 0.05, 0.02]]);
    cans(it, BRASS, &[[0.0, 0.91, -0.05, 0.014, 0.13]]);
    it.turned(
        (at(0.0, 1.04, -0.05), Vec3::Y),
        &[(0.0, 0.014), (0.03, 0.02), (0.1, 0.0)],
        8,
        shade(BLUE, 3.0),
    );
    boxes(
        it,
        WOOD,
        &[
            [0.1, 0.89, -0.25, 0.02, 0.16, 0.05],
            [-0.1, 0.89, -0.25, 0.02, 0.16, 0.05],
        ],
    );
    boxes(it, WOOD, &[[0.0, 1.05, -0.25, 0.22, 0.015, 0.05]]);
    for (x, _, number) in each(5, 1) {
        cans(it, gay(number), &[[x * 0.038, 0.94, -0.25, 0.009, 0.14]]);
    }
    drawers(
        it,
        [0.39, 0.1, -0.3],
        (0.42, 0.66),
        (1, 3),
        shade(WOOD, 1.3),
    );
    drawers(
        it,
        [-0.81, 0.1, -0.3],
        (0.42, 0.66),
        (1, 3),
        shade(WOOD, 1.3),
    );
}

/// A table with paint pots and wet pictures.
pub(crate) fn art_table(it: &mut Solid, color: Color) {
    boxes(
        it,
        IRON,
        &[
            [0.6, 0.0, 0.35, 0.04, 0.58, 0.04],
            [-0.6, 0.0, 0.35, 0.04, 0.58, 0.04],
            [0.6, 0.0, -0.35, 0.04, 0.58, 0.04],
            [-0.6, 0.0, -0.35, 0.04, 0.58, 0.04],
        ],
    );
    boxes(it, color, &[[0.0, 0.58, 0.0, 1.4, 0.04, 0.9]]);
    for (x, z, number) in each(3, 2) {
        boxes(it, WHITE, &[[x * 0.44, 0.62, z * 0.44, 0.32, 0.004, 0.26]]);
        orbs(
            it,
            gay(number),
            &[[x * 0.44 - 0.05, 0.626, z * 0.44, 0.12, 0.006, 0.1]],
        );
        orbs(
            it,
            gay(number + 2),
            &[[x * 0.44 + 0.07, 0.6265, z * 0.44 + 0.04, 0.09, 0.006, 0.09]],
        );
        orbs(
            it,
            gay(number + 3),
            &[[x * 0.44 + 0.02, 0.627, z * 0.44 - 0.06, 0.14, 0.006, 0.05]],
        );
    }
    for (x, _, number) in each(6, 1) {
        cans(it, WHITE, &[[x * 0.1, 0.62, 0.0, 0.035, 0.07]]);
        cans(it, gay(number), &[[x * 0.1, 0.688, 0.0, 0.028, 0.006]]);
        rods(
            it,
            0.005,
            WOOD,
            &[[x * 0.1, 0.67, 0.0, x * 0.1 + 0.03, 0.84, 0.02]],
        );
    }
    cans(it, shade(BLUE, 2.0), &[[-0.62, 0.62, 0.0, 0.045, 0.1]]);
}

/// Hooks and boxes for children's coats.
pub(crate) fn coat_cubbies(it: &mut Solid, color: Color) {
    boxes(
        it,
        color,
        &[
            [0.0, 0.0, 0.0, 1.8, 0.32, 0.38],
            [0.0, 1.2, 0.0, 1.8, 0.03, 0.36],
            [0.0, 1.45, 0.0, 1.8, 0.03, 0.36],
        ],
    );
    boxes(it, shade(color, 0.8), &[[0.0, 0.32, 0.17, 1.8, 1.15, 0.02]]);
    for (x, _, number) in each(7, 1) {
        boxes(it, color, &[[x * 0.294, 0.32, 0.0, 0.025, 1.15, 0.34]]);
        if number < 6 {
            let x = x * 0.294 + 0.147;
            rods(it, 0.008, STEEL, &[[x, 1.05, 0.16, x, 1.05, 0.1]]);
            if number != 3 {
                upright(
                    it,
                    at(x, 0.5, 0.09),
                    &[(0.0, 0.1), (0.35, 0.09), (0.5, 0.06), (0.54, 0.03)],
                    8,
                    gay(number),
                );
            }
            boxes(
                it,
                shade(gay(number + 2), 0.8),
                &[[x, 1.23, 0.0, 0.2, 0.14, 0.26]],
            );
            if number != 1 {
                orbs(
                    it,
                    shade(gay(number + 1), 0.7),
                    &[
                        [x - 0.05, 0.36, -0.05, 0.08, 0.08, 0.2],
                        [x + 0.05, 0.36, -0.05, 0.08, 0.08, 0.2],
                    ],
                );
            }
        }
    }
}

/// A long table with round seats.
pub(crate) fn lunch_table(it: &mut Solid, color: Color) {
    boxes(it, color, &[[0.0, 0.7, 0.0, 2.4, 0.05, 0.75]]);
    boxes(it, BLUE, &[[0.0, 0.7, 0.0, 2.42, 0.03, 0.77]]);
    for x in [-0.8_f32, 0.8] {
        boxes(it, IRON, &[[x, 0.05, 0.0, 0.06, 0.05, 1.5]]);
        rods(
            it,
            0.025,
            IRON,
            &[[x, 0.08, -0.3, x, 0.7, 0.1], [x, 0.08, 0.3, x, 0.7, -0.1]],
        );
    }
    for (x, z, number) in each(4, 2) {
        let x = x * 0.6;
        cans(
            it,
            gay(number / 4 * 2 + 1),
            &[[x, 0.42, z * 1.3, 0.15, 0.035]],
        );
        rods(
            it,
            0.022,
            IRON,
            &[
                [x, 0.42, z * 1.3, x, 0.25, z * 1.1],
                [x, 0.25, z * 1.1, x * 0.99, 0.25, 0.0],
            ],
        );
    }
    boxes(it, RED, &[[-0.6, 0.75, -0.15, 0.34, 0.02, 0.24]]);
    boxes(it, CRUST, &[[-0.65, 0.77, -0.15, 0.11, 0.05, 0.1]]);
    boxes(it, WHITE, &[[-0.52, 0.77, -0.1, 0.07, 0.1, 0.07]]);
    orbs(it, shade(RED, 1.3), &[[-0.5, 0.79, -0.2, 0.07, 0.07, 0.07]]);
    settle(it);
}

/// A box to jump over in a school gym.
pub(crate) fn vaulting_box(it: &mut Solid, color: Color) {
    for step in 0..5_u8 {
        let (foot, half) = (0.2 * f32::from(step) + 0.02, 0.34 - 0.03 * f32::from(step));
        boxes(
            it,
            shade(color, 1.0 + f32::from(step % 2) * 0.12),
            &[[
                0.0,
                foot,
                0.0,
                1.5 - f32::from(step) * 0.05,
                0.19,
                half * 2.0,
            ]],
        );
        boxes(
            it,
            DARK,
            &[
                [-0.3, foot + 0.1, half, 0.12, 0.04, 0.01],
                [-0.3, foot + 0.1, -half, 0.12, 0.04, 0.01],
                [0.3, foot + 0.1, half, 0.12, 0.04, 0.01],
                [0.3, foot + 0.1, -half, 0.12, 0.04, 0.01],
            ],
        );
    }
    it.bevelled(
        at(0.0, 1.07, 0.0),
        at(1.36, 0.12, 0.44),
        0.05,
        [0.3, 0.12, 0.05, 1.0],
    );
    settle(it);
}

/// The planets turning round the sun.
pub(crate) fn planet_model(it: &mut Solid, color: Color) {
    cans(it, IRON, &[[0.0, 0.0, 0.0, 0.22, 0.04]]);
    cans(it, color, &[[0.0, 0.04, 0.0, 0.02, 0.62]]);
    orbs(
        it,
        shade(YELLOW, 1.2),
        &[[0.0, 0.74, 0.0, 0.24, 0.24, 0.24]],
    );
    for (number, (far, angle, size, tone)) in [
        (0.2_f32, 0.4_f32, 0.04_f32, STEEL),
        (0.28, 2.2, 0.06, ORANGE),
        (0.37, 4.1, 0.065, shade(BLUE, 2.0)),
        (0.46, 5.4, 0.05, RED),
        (0.58, 1.3, 0.13, CRUST),
        (0.7, 3.2, 0.11, CREAM),
    ]
    .into_iter()
    .enumerate()
    {
        let y = 0.3 + number as f32 * 0.05;
        let (x, z) = (angle.sin() * far, angle.cos() * far);
        rods(
            it,
            0.006,
            color,
            &[[0.0, y, 0.0, x, y, z], [x, y, z, x, 0.74, z]],
        );
        orbs(it, tone, &[[x, 0.74, z, size, size, size]]);
    }
    ring(
        it,
        at(3.2_f32.sin() * 0.7, 0.74, 3.2_f32.cos() * 0.7),
        at(0.2, 1.0, 0.1).normalize_or(Vec3::Y),
        0.09,
        0.009,
        CREAM,
    );
    settle(it);
}

/// An oven for clay pots.
pub(crate) fn pottery_kiln(it: &mut Solid, color: Color) {
    for (sin, cos, _) in turns(4) {
        rods(
            it,
            0.02,
            IRON,
            &[[sin * 0.3, 0.0, cos * 0.3, sin * 0.3, 0.2, cos * 0.3]],
        );
    }
    upright(
        it,
        at(0.0, 0.2, 0.0),
        &[(0.0, 0.38), (0.7, 0.38)],
        12,
        color,
    );
    for level in 0..4_u8 {
        upright(
            it,
            at(0.0, 0.2 + f32::from(level) * 0.225, 0.0),
            &[(0.0, 0.384), (0.02, 0.384)],
            12,
            IRON,
        );
    }
    upright(
        it,
        at(0.0, 0.9, 0.0),
        &[(0.0, 0.36), (0.01, 0.36), (0.01, 0.28), (-0.1, 0.27)],
        12,
        CONCRETE,
    );
    boxes(it, IRON, &[[0.0, 0.32, -0.4, 0.2, 0.4, 0.08]]);
    labels(it, shade(GREEN, 2.0), &[[0.0, 0.65, -0.442, 0.12, 0.05]]);
    cans(it, RED, &[[0.0, 0.5, -0.45, 0.03, 0.03]]);
    turned(it, at(0.0, 0.92, 0.38), (Vec3::X, -1.2), |it| {
        it.turned(
            (at(0.0, 0.0, -0.38), Vec3::Y),
            &[(0.0, 0.36), (0.02, 0.38), (0.1, 0.38)],
            12,
            color,
        );
    });
    upright(
        it,
        at(-0.1, 0.84, -0.05),
        &[(0.0, 0.05), (0.06, 0.09), (0.14, 0.05), (0.17, 0.06)],
        12,
        CLAY,
    );
    upright(
        it,
        at(0.12, 0.84, 0.05),
        &[(0.0, 0.05), (0.1, 0.06), (0.12, 0.05)],
        12,
        shade(BLUE, 1.5),
    );
}

/// Coloured beads on wires for counting.
pub(crate) fn counting_frame(it: &mut Solid, color: Color) {
    boxes(
        it,
        color,
        &[
            [0.4, 0.0, 0.0, 0.05, 1.1, 0.05],
            [-0.4, 0.0, 0.0, 0.05, 1.1, 0.05],
            [0.4, 0.0, 0.0, 0.05, 0.04, 0.4],
            [-0.4, 0.0, 0.0, 0.05, 0.04, 0.4],
        ],
    );
    boxes(
        it,
        color,
        &[
            [0.0, 1.05, 0.0, 0.85, 0.05, 0.05],
            [0.0, 0.25, 0.0, 0.8, 0.04, 0.05],
        ],
    );
    for row in 0..8_u8 {
        let y = 0.36 + f32::from(row) * 0.088;
        rods(it, 0.005, STEEL, &[[-0.38, y, 0.0, 0.38, y, 0.0]]);
        for bead in 0..10_u8 {
            let gap = if bead < (row * 3 + 2) % 10 {
                -0.06
            } else {
                0.06
            };
            it.turned(
                (at(-0.25 + f32::from(bead) * 0.05 + gap, y, 0.0), Vec3::X),
                &[(0.0, 0.014), (0.022, 0.036), (0.044, 0.014)],
                4,
                gay(row),
            );
        }
    }
}

/// A mat with roads for toy cars.
pub(crate) fn story_mat(it: &mut Solid, color: Color) {
    boxes(it, color, &[[0.0, 0.0, 0.0, 2.0, 0.015, 1.4]]);
    boxes(it, shade(GREEN, 1.3), &[[0.0, 0.015, 0.0, 1.9, 0.003, 1.3]]);
    boxes(
        it,
        shade(DARK, 3.0),
        &[
            [0.0, 0.018, -0.3, 1.9, 0.003, 0.18],
            [0.0, 0.018, 0.35, 1.9, 0.003, 0.18],
            [-0.45, 0.019, 0.02, 0.18, 0.003, 0.8],
            [0.5, 0.019, 0.02, 0.18, 0.003, 0.8],
        ],
    );
    for (x, z, number) in each(7, 1) {
        boxes(
            it,
            WHITE,
            &[[x * 0.27, 0.0215, -0.3 + z, 0.12, 0.002, 0.015]],
        );
        boxes(
            it,
            if number % 2 == 0 { WHITE } else { YELLOW },
            &[[x * 0.27, 0.0215, 0.35, 0.12, 0.002, 0.015]],
        );
    }
    orbs(it, shade(BLUE, 2.0), &[[0.0, 0.02, 0.02, 0.5, 0.008, 0.3]]);
    for (x, z, tone) in [
        (-0.75_f32, 0.0_f32, RED),
        (0.78, 0.03, YELLOW),
        (-0.75, 0.56, ORANGE),
        (0.2, 0.56, RED),
        (0.75, -0.53, WHITE),
        (-0.2, -0.53, shade(BLUE, 1.6)),
    ] {
        boxes(it, tone, &[[x, 0.018, z, 0.24, 0.003, 0.16]]);
        boxes(it, CRUST, &[[x + 0.03, 0.021, z - 0.04, 0.05, 0.002, 0.07]]);
    }
    for (x, z, tone) in [
        (-0.3_f32, -0.32_f32, RED),
        (0.48, 0.1, shade(BLUE, 1.5)),
        (0.1, 0.37, YELLOW),
    ] {
        boxes(it, tone, &[[x, 0.03, z, 0.1, 0.03, 0.05]]);
        boxes(it, shade(PANE, 0.5), &[[x, 0.06, z, 0.05, 0.025, 0.045]]);
        boxes(
            it,
            DARK,
            &[
                [x - 0.03, 0.02, z + 0.024, 0.024, 0.024, 0.01],
                [x - 0.03, 0.02, -(z + 0.024), 0.024, 0.024, 0.01],
                [x + 0.03, 0.02, z + 0.024, 0.024, 0.024, 0.01],
                [x + 0.03, 0.02, -(z + 0.024), 0.024, 0.024, 0.01],
            ],
        );
    }
}
