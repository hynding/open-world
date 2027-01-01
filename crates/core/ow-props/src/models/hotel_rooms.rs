//! What stands in hotels.

use super::bits::{
    BLUE, BRASS, CRUST, DARK, GREEN, LINEN, ORANGE, PANE, RED, dish, each, gay, settle, upright,
};
use super::fits::{boxes, cans, labels, orbs, packets, rings, rods, wheels};
use super::parts::{cloth_table, words};
use super::{STEEL, WHITE, WOOD, at};
use crate::solid::{Color, Solid, shade};
use ow_math::Vec3;

/// A cart with clean towels and sheets.
pub(crate) fn housekeeping_cart(it: &mut Solid, color: Color) {
    boxes(
        it,
        color,
        &[
            [0.0, 0.16, 0.0, 0.9, 0.05, 0.5],
            [0.0, 0.55, 0.0, 0.9, 0.03, 0.5],
            [0.0, 1.0, 0.0, 0.94, 0.05, 0.54],
        ],
    );
    boxes(
        it,
        color,
        &[
            [0.44, 0.16, 0.0, 0.03, 0.86, 0.5],
            [-0.44, 0.16, 0.0, 0.03, 0.86, 0.5],
        ],
    );
    boxes(it, shade(color, 0.8), &[[0.0, 0.2, 0.24, 0.88, 0.8, 0.02]]);
    wheels(
        it,
        (0.08, 0.05),
        STEEL,
        &[
            [0.38, 0.08, 0.2],
            [-0.38, 0.08, 0.2],
            [0.38, 0.08, -0.2],
            [-0.38, 0.08, -0.2],
        ],
    );
    for (x, level, number) in each(4, 2) {
        packets(
            it,
            (x * 0.21 - 0.05, x * 0.21 + 0.05),
            (0.24 + (level + 0.5) * 0.38, 0.0),
            (0.2, 0.32),
            (5, 3),
        );
        boxes(
            it,
            if number % 3 == 0 {
                shade(BLUE, 1.8)
            } else {
                WHITE
            },
            &[[
                x * 0.21,
                0.22 + (level + 0.5) * 0.38,
                -0.02,
                0.18,
                0.26,
                0.4,
            ]],
        );
    }
    for (x, z, number) in each(7, 2) {
        cans(
            it,
            shade(gay(number), 1.1),
            &[[x * 0.07 + 0.15, 1.05, z * 0.1 + 0.08, 0.022, 0.13]],
        );
    }
    packets(it, (-0.4, -0.05), (1.05, 0.05), (0.05, 0.2), (4, 9));
    rings(
        it,
        Vec3::Y,
        (0.2, 0.015),
        STEEL,
        &[[0.66, 0.92, 0.0], [-0.66, 0.92, 0.0]],
    );
    for x in [-0.66_f32, 0.66] {
        it.turned(
            (at(x, 0.25, 0.0), Vec3::Y),
            &[(0.0, 0.14), (0.3, 0.19), (0.67, 0.2)],
            12,
            if x < 0.0 { BLUE } else { LINEN },
        );
    }
    rods(it, 0.014, WOOD, &[[-0.4, 0.25, 0.3, -0.4, 1.5, 0.3]]);
    orbs(it, CRUST, &[[0.66, 0.95, 0.0, 0.3, 0.14, 0.3]]);
}

/// A long table with breakfast for all.
pub(crate) fn breakfast_buffet(it: &mut Solid, color: Color) {
    cloth_table(it, (2.4, 0.85, 0.8), color);
    boxes(it, LINEN, &[[0.0, 0.87, 0.2, 2.4, 0.22, 0.34]]);
    for x in [-0.85_f32, -0.3] {
        boxes(it, STEEL, &[[x, 1.09, 0.2, 0.46, 0.1, 0.3]]);
        it.turned(
            (at(x - 0.22, 1.19, 0.2), Vec3::X),
            &[(0.0, 0.13), (0.44, 0.13)],
            14,
            shade(STEEL, 1.3),
        );
        boxes(it, BRASS, &[[x, 1.3, 0.06, 0.14, 0.02, 0.02]]);
    }
    for x in [0.22_f32, 0.5] {
        upright(
            it,
            at(x, 1.09, 0.2),
            &[(0.0, 0.09), (0.32, 0.1), (0.34, 0.05)],
            12,
            PANE,
        );
        cans(
            it,
            if x > 0.3 { ORANGE } else { shade(RED, 1.2) },
            &[[x, 1.1, 0.2, 0.085, 0.22]],
        );
        cans(it, STEEL, &[[x, 1.43, 0.2, 0.05, 0.03]]);
    }
    upright(
        it,
        at(0.88, 1.09, 0.2),
        &[(0.0, 0.12), (0.3, 0.12), (0.38, 0.05), (0.41, 0.02)],
        14,
        STEEL,
    );
    cans(it, DARK, &[[0.88, 1.13, 0.07, 0.015, 0.05]]);
    for (x, z, number) in each(6, 2) {
        orbs(
            it,
            shade(CRUST, 1.2 + f32::from(number % 3) * 0.2),
            &[[x * 0.1 - 0.8, 0.9, z * 0.11 - 0.18, 0.1, 0.07, 0.07]],
        );
    }
    boxes(it, WOOD, &[[-0.8, 0.86, -0.18, 0.66, 0.015, 0.28]]);
    for (x, z, number) in each(5, 2) {
        orbs(
            it,
            gay(number),
            &[[x * 0.1 - 0.05, 0.91, z * 0.1 - 0.18, 0.085, 0.085, 0.085]],
        );
    }
    boxes(it, STEEL, &[[-0.05, 0.86, -0.18, 0.56, 0.015, 0.24]]);
    for (x, z, _) in each(3, 2) {
        upright(
            it,
            at(x * 0.14 + 0.65, 0.87, z * 0.14 - 0.18),
            &[(0.0, 0.03), (0.06, 0.055)],
            10,
            WHITE,
        );
    }
    settle(it);
}

/// A rack of leaflets for visitors.
pub(crate) fn brochure_rack(it: &mut Solid, color: Color) {
    boxes(it, color, &[[0.0, 0.0, 0.05, 0.9, 0.1, 0.36]]);
    boxes(
        it,
        color,
        &[
            [0.44, 0.1, 0.06, 0.03, 1.5, 0.28],
            [-0.44, 0.1, 0.06, 0.03, 1.5, 0.28],
        ],
    );
    boxes(it, shade(color, 0.9), &[[0.0, 0.1, 0.19, 0.88, 1.5, 0.02]]);
    for (x, y, number) in each(5, 5) {
        let foot = 0.2 + (y + 2.0) * 0.27;
        let z = -0.08 + (y + 2.0) * 0.05;
        boxes(
            it,
            gay(number * 3 + number / 5),
            &[[x * 0.17, foot, z, 0.145, 0.25, 0.025]],
        );
        labels(it, WHITE, &[[x * 0.17, foot + 0.2, z - 0.015, 0.11, 0.035]]);
        if x < -1.5 {
            boxes(
                it,
                color,
                &[[0.0, foot - 0.03, z - 0.03, 0.87, 0.09, 0.015]],
            );
        }
    }
    boxes(it, BLUE, &[[0.0, 1.6, 0.1, 0.6, 0.2, 0.03]]);
    words(it, at(0.0, 1.7, 0.084), 0.12, "INFO", WHITE);
}

/// A spare bed folded up on wheels.
pub(crate) fn folding_bed(it: &mut Solid, color: Color) {
    wheels(
        it,
        (0.06, 0.04),
        STEEL,
        &[
            [0.4, 0.06, 0.2],
            [-0.4, 0.06, 0.2],
            [0.4, 0.06, -0.2],
            [-0.4, 0.06, -0.2],
        ],
    );
    rods(
        it,
        0.016,
        STEEL,
        &[
            [0.44, 0.1, 0.2, 0.44, 1.02, 0.13],
            [-0.44, 0.1, 0.2, -0.44, 1.02, 0.13],
            [0.44, 0.1, -0.2, 0.44, 1.02, -0.13],
            [-0.44, 0.1, -0.2, -0.44, 1.02, -0.13],
        ],
    );
    rods(
        it,
        0.016,
        STEEL,
        &[
            [-0.44, 0.12, 0.2, 0.44, 0.12, 0.2],
            [-0.44, 0.12, -0.2, 0.44, 0.12, -0.2],
        ],
    );
    for z in [-0.1_f32, 0.1] {
        it.bevelled(at(0.0, 0.66, z), at(0.84, 1.06, 0.14), 0.05, color);
    }
    it.bar(at(-0.42, 1.14, 0.0), at(0.42, 1.14, 0.0), 0.11, 12, color);
    boxes(
        it,
        RED,
        &[
            [-0.2, 0.3, 0.0, 0.05, 0.88, 0.36],
            [0.2, 0.3, 0.0, 0.05, 0.88, 0.36],
        ],
    );
    boxes(
        it,
        RED,
        &[
            [-0.2, 1.24, 0.0, 0.05, 0.02, 0.1],
            [0.2, 1.24, 0.0, 0.05, 0.02, 0.1],
        ],
    );
    boxes(it, LINEN, &[[0.0, 1.26, 0.0, 0.5, 0.1, 0.3]]);
}

/// A folding rack for a suitcase.
pub(crate) fn luggage_rack(it: &mut Solid, color: Color) {
    rods(
        it,
        0.018,
        color,
        &[
            [0.3, 0.0, -0.2, 0.3, 0.5, 0.2],
            [-0.3, 0.0, -0.2, -0.3, 0.5, 0.2],
            [0.3, 0.0, 0.2, 0.3, 0.5, -0.2],
            [-0.3, 0.0, 0.2, -0.3, 0.5, -0.2],
        ],
    );
    rods(
        it,
        0.018,
        color,
        &[
            [-0.33, 0.5, 0.2, 0.33, 0.5, 0.2],
            [-0.33, 0.5, -0.2, 0.33, 0.5, -0.2],
        ],
    );
    rods(
        it,
        0.014,
        color,
        &[
            [-0.3, 0.12, 0.1, 0.3, 0.12, 0.1],
            [-0.3, 0.12, -0.1, 0.3, 0.12, -0.1],
        ],
    );
    for x in [-0.22_f32, 0.0, 0.22] {
        boxes(it, shade(RED, 0.7), &[[x, 0.5, 0.0, 0.06, 0.008, 0.42]]);
    }
    boxes(it, shade(BLUE, 0.6), &[[0.0, 0.51, 0.0, 0.58, 0.24, 0.4]]);
    boxes(
        it,
        BRASS,
        &[
            [-0.18, 0.62, -0.2, 0.04, 0.05, 0.01],
            [0.18, 0.62, -0.2, 0.04, 0.05, 0.01],
        ],
    );
    it.pipe(
        &[
            at(-0.08, 0.64, -0.2),
            at(-0.07, 0.68, -0.235),
            at(0.07, 0.68, -0.235),
            at(0.08, 0.64, -0.2),
        ],
        0.012,
        6,
        DARK,
    );
    boxes(
        it,
        CRUST,
        &[
            [0.18, 0.51, 0.0, 0.03, 0.243, 0.405],
            [-0.18, 0.51, 0.0, 0.03, 0.243, 0.405],
        ],
    );
    settle(it);
}

/// A small fridge with drinks in a hotel room.
pub(crate) fn minibar(it: &mut Solid, color: Color) {
    boxes(
        it,
        color,
        &[
            [0.29, 0.0, 0.0, 0.03, 0.85, 0.52],
            [-0.29, 0.0, 0.0, 0.03, 0.85, 0.52],
        ],
    );
    boxes(
        it,
        color,
        &[
            [0.0, 0.85, 0.0, 0.64, 0.03, 0.56],
            [0.0, 0.0, 0.0, 0.58, 0.08, 0.5],
            [0.0, 0.08, 0.24, 0.56, 0.77, 0.02],
        ],
    );
    boxes(it, WHITE, &[[0.0, 0.1, 0.22, 0.54, 0.74, 0.02]]);
    boxes(
        it,
        WHITE,
        &[
            [0.26, 0.1, 0.0, 0.02, 0.74, 0.46],
            [-0.26, 0.1, 0.0, 0.02, 0.74, 0.46],
        ],
    );
    for (x, level, number) in each(6, 3) {
        let y = 0.14 + (level + 1.0) * 0.24;
        if x < -2.0 {
            boxes(it, PANE, &[[0.0, y - 0.02, 0.0, 0.5, 0.012, 0.42]]);
        }
        if number % 4 == 2 {
            cans(it, gay(number), &[[x * 0.08, y, -0.08, 0.03, 0.11]]);
        } else {
            upright(
                it,
                at(x * 0.08, y, -0.08),
                &[(0.0, 0.026), (0.1, 0.026), (0.14, 0.011), (0.18, 0.011)],
                8,
                shade(gay(number + 1), 0.6),
            );
        }
    }
    boxes(it, WHITE, &[[-0.3, 0.1, -0.5, 0.03, 0.74, 0.5]]);
    cans(it, STEEL, &[[-0.1, 0.88, 0.05, 0.13, 0.01]]);
    upright(
        it,
        at(-0.14, 0.89, 0.05),
        &[(0.0, 0.03), (0.1, 0.035)],
        10,
        PANE,
    );
    upright(
        it,
        at(-0.05, 0.89, 0.07),
        &[(0.0, 0.03), (0.1, 0.035)],
        10,
        PANE,
    );
    upright(
        it,
        at(0.16, 0.88, 0.05),
        &[(0.0, 0.07), (0.12, 0.08), (0.14, 0.05)],
        12,
        shade(CRUST, 0.7),
    );
}

/// A meal brought to a hotel room.
pub(crate) fn room_service_table(it: &mut Solid, color: Color) {
    cloth_table(it, (0.9, 0.74, 0.7), color);
    it.turned(
        (at(-0.15, 0.77, 0.0), Vec3::Y),
        &[
            (0.0, 0.17),
            (0.03, 0.17),
            (0.12, 0.13),
            (0.16, 0.04),
            (0.165, 0.015),
            (0.2, 0.025),
        ],
        18,
        shade(STEEL, 1.4),
    );
    dish(it, at(-0.15, 0.755, 0.0), 0.2, WHITE);
    upright(
        it,
        at(0.22, 0.76, -0.15),
        &[
            (0.0, 0.035),
            (0.005, 0.035),
            (0.008, 0.006),
            (0.09, 0.006),
            (0.11, 0.035),
            (0.19, 0.04),
        ],
        12,
        PANE,
    );
    upright(
        it,
        at(0.3, 0.76, 0.12),
        &[(0.0, 0.04), (0.2, 0.04), (0.25, 0.014), (0.32, 0.014)],
        12,
        shade(GREEN, 0.5),
    );
    upright(
        it,
        at(0.05, 0.76, 0.25),
        &[(0.0, 0.03), (0.1, 0.035), (0.14, 0.02)],
        10,
        WHITE,
    );
    rods(it, 0.004, GREEN, &[[0.05, 0.88, 0.25, 0.06, 1.05, 0.25]]);
    orbs(it, shade(RED, 1.2), &[[0.06, 1.07, 0.25, 0.06, 0.06, 0.06]]);
    boxes(
        it,
        STEEL,
        &[
            [0.24, 0.76, 0.0, 0.015, 0.006, 0.2],
            [-0.24, 0.76, 0.0, 0.015, 0.006, 0.2],
        ],
    );
    boxes(it, LINEN, &[[-0.38, 0.76, -0.05, 0.08, 0.03, 0.2]]);
    settle(it);
}
