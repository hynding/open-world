//! What only some shops have.

use super::bits::{
    BLUE, BRASS, CREAM, CRUST, DARK, GREEN, ORANGE, PANE, RED, YELLOW, each, gay, settle, turns,
    two_sided, upright,
};
use super::fits::{boxes, cans, labels, orbs, packets, rods};
use super::parts::PINK;
use super::{IRON, STEEL, WHITE, WOOD, at};
use crate::solid::{Color, Solid, shade};
use ow_math::Vec3;

/// A counter with shelves of medicine.
pub(crate) fn pharmacy_counter(it: &mut Solid, color: Color) {
    boxes(it, color, &[[0.0, 0.0, -0.3, 2.0, 0.95, 0.5]]);
    boxes(
        it,
        shade(GREEN, 1.3),
        &[[0.0, 0.2, -0.555, 1.9, 0.1, 0.012]],
    );
    boxes(it, WOOD, &[[0.0, 0.95, -0.3, 2.06, 0.04, 0.58]]);
    boxes(it, color, &[[0.0, 0.0, 0.55, 2.0, 2.1, 0.04]]);
    for level in 0..5_u8 {
        let y = 0.4 + f32::from(level) * 0.36;
        boxes(it, color, &[[0.0, y, 0.42, 2.0, 0.025, 0.24]]);
        packets(
            it,
            (-0.96, 0.96),
            (y + 0.025, 0.38),
            (0.2, 0.14),
            (11, 7 + level),
        );
    }
    boxes(
        it,
        shade(GREEN, 1.5),
        &[
            [0.0, 2.12, 0.5, 0.12, 0.36, 0.05],
            [0.0, 2.24, 0.5, 0.36, 0.12, 0.05],
        ],
    );
    boxes(it, DARK, &[[0.55, 0.99, -0.25, 0.3, 0.26, 0.05]]);
    labels(it, shade(BLUE, 2.0), &[[0.55, 1.13, -0.277, 0.26, 0.2]]);
    boxes(it, WHITE, &[[-0.5, 0.99, -0.3, 0.16, 0.22, 0.09]]);
    labels(it, GREEN, &[[-0.5, 1.1, -0.347, 0.1, 0.1]]);
    upright(
        it,
        at(-0.2, 0.99, -0.3),
        &[(0.0, 0.03), (0.09, 0.03)],
        10,
        ORANGE,
    );
    upright(
        it,
        at(-0.2, 1.08, -0.3),
        &[(0.0, 0.034), (0.025, 0.034)],
        10,
        WHITE,
    );
    settle(it);
}

/// A cold counter of meat.
pub(crate) fn butchers_counter(it: &mut Solid, color: Color) {
    boxes(it, color, &[[0.0, 0.0, 0.0, 1.9, 0.8, 0.8]]);
    boxes(it, shade(RED, 0.8), &[[0.0, 0.5, -0.405, 1.9, 0.2, 0.012]]);
    boxes(it, WHITE, &[[0.0, 0.8, 0.0, 1.84, 0.04, 0.76]]);
    boxes(it, color, &[[0.0, 0.84, 0.3, 1.9, 0.4, 0.2]]);
    boxes(it, color, &[[0.0, 1.24, 0.15, 1.94, 0.04, 0.5]]);
    two_sided(
        it,
        &[
            at(-0.95, 0.84, -0.39),
            at(0.95, 0.84, -0.39),
            at(0.95, 1.25, -0.12),
            at(-0.95, 1.25, -0.12),
        ],
        PANE,
    );
    for (x, z, number) in each(7, 2) {
        let (x, z) = (x * 0.255, z * 0.24 - 0.1);
        boxes(it, STEEL, &[[x, 0.84, z, 0.23, 0.015, 0.21]]);
        if number % 4 == 0 {
            for spot in 0..4_u8 {
                it.bar(
                    at(x - 0.09, 0.88, z - 0.07 + f32::from(spot) * 0.045),
                    at(x + 0.09, 0.88, z - 0.07 + f32::from(spot) * 0.045),
                    0.02,
                    7,
                    shade(CRUST, 0.9),
                );
            }
        } else if number % 4 == 1 {
            orbs(it, RED, &[[x, 0.9, z, 0.18, 0.09, 0.14]]);
            orbs(it, WHITE, &[[x + 0.05, 0.91, z, 0.06, 0.09, 0.1]]);
        } else if number % 4 == 2 {
            orbs(
                it,
                CREAM,
                &[
                    [x, 0.91, z, 0.16, 0.11, 0.13],
                    [x - 0.07, 0.9, z - 0.05, 0.05, 0.05, 0.09],
                ],
            );
        } else {
            boxes(
                it,
                shade(RED, 1.3),
                &[
                    [x - 0.05, 0.855, z, 0.07, 0.03, 0.16],
                    [x + 0.05, 0.855, z, 0.07, 0.03, 0.16],
                ],
            );
            boxes(
                it,
                WHITE,
                &[
                    [x - 0.018, 0.855, z, 0.01, 0.032, 0.16],
                    [x + 0.082, 0.855, z, 0.01, 0.032, 0.16],
                ],
            );
        }
    }
    boxes(it, STEEL, &[[0.6, 1.28, 0.15, 0.3, 0.1, 0.26]]);
    boxes(
        it,
        IRON,
        &[
            [0.9, 1.28, 0.33, 0.03, 0.7, 0.03],
            [-0.9, 1.28, 0.33, 0.03, 0.7, 0.03],
        ],
    );
    rods(it, 0.016, IRON, &[[-0.9, 1.98, 0.33, 0.9, 1.98, 0.33]]);
    for (x, _, number) in each(6, 1) {
        let x = x * 0.27;
        rods(it, 0.004, STEEL, &[[x, 1.98, 0.33, x, 1.86, 0.33]]);
        if number % 2 == 0 {
            upright(
                it,
                at(x, 1.5, 0.33),
                &[(0.0, 0.03), (0.06, 0.07), (0.24, 0.06), (0.36, 0.015)],
                9,
                shade(RED, 0.7),
            );
        } else {
            upright(
                it,
                at(x, 1.45, 0.33),
                &[(0.0, 0.012), (0.03, 0.035), (0.36, 0.035), (0.4, 0.012)],
                8,
                shade(CRUST, 0.6),
            );
        }
    }
}

/// A machine for cutting keys and a wall of blanks.
pub(crate) fn key_cutter(it: &mut Solid, color: Color) {
    boxes(it, WOOD, &[[0.0, 0.0, 0.0, 1.0, 0.85, 0.5]]);
    boxes(it, IRON, &[[0.0, 0.85, 0.0, 1.04, 0.04, 0.54]]);
    boxes(it, shade(WHITE, 0.8), &[[0.0, 0.89, 0.22, 1.0, 0.95, 0.03]]);
    for (x, y, number) in each(12, 6) {
        let (x, y) = (x * 0.078, 1.42 + y * 0.14);
        it.block(
            at(x, y, 0.2),
            at(0.034, 0.034, 0.008),
            if number % 3 == 0 {
                STEEL
            } else if number % 7 == 1 {
                RED
            } else {
                BRASS
            },
        );
        it.block(
            at(x, y - 0.045, 0.2),
            at(0.009, 0.06, 0.006),
            if number % 3 == 0 { STEEL } else { BRASS },
        );
    }
    boxes(it, color, &[[-0.1, 0.89, -0.05, 0.44, 0.12, 0.26]]);
    boxes(
        it,
        shade(color, 1.5),
        &[
            [-0.22, 1.01, -0.03, 0.14, 0.14, 0.18],
            [0.04, 1.01, -0.05, 0.12, 0.09, 0.14],
        ],
    );
    it.turned(
        (at(-0.13, 1.07, -0.05), Vec3::X),
        &[(0.0, 0.05), (0.02, 0.05)],
        14,
        STEEL,
    );
    boxes(it, BRASS, &[[0.0, 1.06, -0.13, 0.1, 0.008, 0.03]]);
    cans(it, RED, &[[0.1, 1.01, -0.14, 0.02, 0.03]]);
    rods(
        it,
        0.012,
        IRON,
        &[
            [0.36, 0.89, 0.05, 0.36, 1.2, 0.05],
            [0.36, 1.2, 0.05, 0.28, 1.25, -0.1],
        ],
    );
    upright(
        it,
        at(0.28, 1.19, -0.1),
        &[(0.0, 0.07), (0.08, 0.03)],
        10,
        YELLOW,
    );
}

/// A row of washing machines with slots for coins.
pub(crate) fn washer_wall(it: &mut Solid, color: Color) {
    for (x, level, number) in each(4, 2) {
        let (x, y) = (x * 0.68, 0.1 + (level + 0.5) * 0.95);
        boxes(it, color, &[[x, y, 0.0, 0.66, 0.93, 0.7]]);
        it.turned(
            (at(x, y + 0.42, -0.35), -Vec3::Z),
            &[(0.0, 0.25), (0.05, 0.24)],
            18,
            STEEL,
        );
        it.turned(
            (at(x, y + 0.42, -0.401), -Vec3::Z),
            &[(0.0, 0.19), (0.004, 0.19)],
            16,
            if number % 3 == 1 {
                shade(BLUE, 2.0)
            } else {
                DARK
            },
        );
        if number % 3 == 0 {
            orbs(
                it,
                gay(number),
                &[
                    [x - 0.04, y + 0.36, -0.405, 0.2, 0.12, 0.04],
                    [x + 0.07, y + 0.4, -0.405, 0.12, 0.12, 0.04],
                ],
            );
        }
        boxes(
            it,
            shade(BLUE, 1.3),
            &[[x, y + 0.76, -0.352, 0.6, 0.12, 0.01]],
        );
        boxes(it, STEEL, &[[x + 0.2, y + 0.77, -0.362, 0.1, 0.1, 0.02]]);
        cans(it, WHITE, &[[x - 0.18, y + 0.8, -0.36, 0.03, 0.03]]);
        labels(it, shade(GREEN, 2.0), &[[x, y + 0.82, -0.359, 0.12, 0.05]]);
    }
    boxes(it, IRON, &[[0.0, 0.0, 0.0, 2.7, 0.1, 0.66]]);
}

/// Clean clothes in bags on a long rail.
pub(crate) fn cleaned_clothes_rail(it: &mut Solid, color: Color) {
    boxes(
        it,
        color,
        &[
            [1.1, 0.0, 0.0, 0.06, 2.0, 0.06],
            [-1.1, 0.0, 0.0, 0.06, 2.0, 0.06],
        ],
    );
    boxes(
        it,
        color,
        &[
            [1.1, 0.0, 0.0, 0.08, 0.05, 0.7],
            [-1.1, 0.0, 0.0, 0.08, 0.05, 0.7],
        ],
    );
    rods(
        it,
        0.022,
        color,
        &[
            [-1.1, 1.95, 0.18, 1.1, 1.95, 0.18],
            [-1.1, 1.95, -0.18, 1.1, 1.95, -0.18],
        ],
    );
    rods(
        it,
        0.022,
        color,
        &[
            [1.1, 1.95, -0.18, 1.1, 1.95, 0.18],
            [-1.1, 1.95, -0.18, -1.1, 1.95, 0.18],
        ],
    );
    for (x, z, number) in each(9, 2) {
        let (x, z) = (x * 0.235, z * 0.36);
        let low = if number % 3 == 0 { 0.5 } else { 0.95 };
        upright(
            it,
            at(x, low, z),
            &[(0.0, 0.15), (1.72 - low, 0.14), (1.78 - low, 0.04)],
            6,
            shade(gay(number * 2 + 1), 0.8),
        );
        if number % 2 == 0 {
            boxes(
                it,
                PANE,
                &[[x, low - 0.08, z - 0.15, 0.18, 1.8 - low, 0.006]],
            );
        }
        labels(it, WHITE, &[[x, 1.55, z - 0.16, 0.06, 0.09]]);
        rods(it, 0.005, STEEL, &[[x, 1.77, z, x, 1.96, z]]);
    }
}

/// A wedding dress on a stand.
pub(crate) fn wedding_dress(it: &mut Solid, color: Color) {
    cans(it, WOOD, &[[0.0, 0.0, 0.0, 0.55, 0.08]]);
    upright(
        it,
        at(0.0, 0.08, 0.0),
        &[
            (0.0, 0.62),
            (0.1, 0.6),
            (0.5, 0.36),
            (0.85, 0.17),
            (0.95, 0.13),
        ],
        20,
        color,
    );
    upright(
        it,
        at(0.0, 1.02, 0.0),
        &[(0.0, 0.13), (0.14, 0.15), (0.28, 0.17), (0.36, 0.15)],
        16,
        shade(color, 1.05),
    );
    for fold in 0..10_u8 {
        let angle = f32::from(fold) * 0.628;
        rods(
            it,
            0.03,
            shade(color, 0.93),
            &[[
                angle.sin() * 0.58,
                0.12,
                angle.cos() * 0.58,
                angle.sin() * 0.17,
                0.95,
                angle.cos() * 0.17,
            ]],
        );
    }
    upright(
        it,
        at(0.0, 1.0, 0.0),
        &[(0.0, 0.14), (0.04, 0.14)],
        16,
        shade(PINK, 1.6),
    );
    upright(
        it,
        at(0.0, 1.38, 0.0),
        &[(0.0, 0.12), (0.05, 0.05), (0.1, 0.03), (0.14, 0.035)],
        12,
        WOOD,
    );
    two_sided(
        it,
        &[
            at(-0.16, 1.42, 0.1),
            at(0.16, 1.42, 0.1),
            at(0.5, 0.3, 0.75),
            at(-0.5, 0.3, 0.75),
        ],
        color,
    );
    two_sided(
        it,
        &[
            at(-0.5, 0.3, 0.75),
            at(0.5, 0.3, 0.75),
            at(0.55, 0.09, 1.15),
            at(-0.55, 0.09, 1.15),
        ],
        shade(color, 0.95),
    );
    for (sin, cos, number) in turns(5) {
        orbs(
            it,
            if number % 2 == 0 {
                shade(PINK, 1.5)
            } else {
                WHITE
            },
            &[[sin * 0.07, 1.05, cos * 0.05 - 0.2, 0.08, 0.08, 0.08]],
        );
    }
    settle(it);
}

/// A small room to try clothes on.
pub(crate) fn try_on_room(it: &mut Solid, color: Color) {
    boxes(
        it,
        WOOD,
        &[
            [0.55, 0.0, 0.05, 0.05, 2.1, 1.1],
            [-0.55, 0.0, 0.05, 0.05, 2.1, 1.1],
        ],
    );
    boxes(
        it,
        WOOD,
        &[
            [0.0, 0.0, 0.58, 1.1, 2.1, 0.04],
            [0.0, 2.08, 0.05, 1.15, 0.05, 1.15],
        ],
    );
    labels(it, PANE, &[[0.0, 1.15, 0.555, 0.5, 1.5]]);
    boxes(it, WOOD, &[[-0.33, 0.42, 0.35, 0.36, 0.05, 0.4]]);
    rods(it, 0.018, BRASS, &[[-0.53, 1.95, -0.45, 0.53, 1.95, -0.45]]);
    for fold in 0..8_u8 {
        let x = -0.5 + f32::from(fold) * 0.075;
        it.bar(
            at(x, 0.12, -0.45),
            at(x, 1.95, -0.45),
            0.042,
            7,
            shade(color, 0.85 + 0.25 * f32::from(fold % 2)),
        );
    }
    rods(it, 0.01, STEEL, &[[0.5, 1.6, 0.2, 0.42, 1.6, 0.2]]);
    upright(
        it,
        at(0.4, 1.0, 0.2),
        &[(0.0, 0.12), (0.4, 0.1), (0.55, 0.07), (0.6, 0.02)],
        8,
        BLUE,
    );
    boxes(it, RED, &[[-0.33, 0.47, 0.35, 0.24, 0.08, 0.26]]);
}

/// Bicycles hung on a wall.
pub(crate) fn bicycle_wall(it: &mut Solid, color: Color) {
    boxes(it, color, &[[0.0, 0.0, 0.14, 2.0, 2.3, 0.05]]);
    for (level, tone) in [(0.45_f32, RED), (1.2, shade(BLUE, 1.5)), (1.95, YELLOW)] {
        for x in [-0.52_f32, 0.52] {
            it.hoop(
                &crate::solid::round(at(x, level, 0.0), Vec3::Z, (0.3, 0.3), 18),
                0.018,
                5,
                DARK,
            );
            for (sin, cos, _) in turns(4) {
                rods(
                    it,
                    0.003,
                    STEEL,
                    &[[
                        x - sin * 0.3,
                        level - cos * 0.3,
                        0.0,
                        x + sin * 0.3,
                        level + cos * 0.3,
                        0.0,
                    ]],
                );
            }
        }
        rods(
            it,
            0.018,
            tone,
            &[
                [-0.52, level, 0.0, -0.15, level - 0.02, 0.0],
                [-0.15, level - 0.02, 0.0, 0.35, level + 0.3, 0.0],
                [-0.2, level + 0.3, 0.0, 0.35, level + 0.33, 0.0],
                [-0.15, level - 0.02, 0.0, -0.24, level + 0.42, 0.0],
                [-0.52, level, 0.0, -0.2, level + 0.3, 0.0],
                [0.52, level, 0.0, 0.35, level + 0.4, 0.0],
            ],
        );
        boxes(it, DARK, &[[-0.26, level + 0.4, 0.0, 0.24, 0.04, 0.1]]);
        rods(
            it,
            0.016,
            DARK,
            &[[0.33, level + 0.42, -0.2, 0.33, level + 0.42, 0.1]],
        );
        it.turned(
            (at(-0.15, level - 0.02, -0.03), -Vec3::Z),
            &[(0.0, 0.08), (0.01, 0.08)],
            12,
            STEEL,
        );
        boxes(it, IRON, &[[0.0, level + 0.27, 0.06, 0.05, 0.05, 0.16]]);
    }
}

/// Two posts that beep at thieves.
pub(crate) fn door_alarm_posts(it: &mut Solid, color: Color) {
    for x in [-0.55_f32, 0.55] {
        boxes(it, IRON, &[[x, 0.0, 0.0, 0.1, 0.05, 0.5]]);
        rods(
            it,
            0.03,
            color,
            &[[x, 0.05, 0.2, x, 1.35, 0.2], [x, 0.05, -0.2, x, 1.35, -0.2]],
        );
        rods(
            it,
            0.03,
            color,
            &[[x, 1.35, -0.2, x, 1.5, 0.0], [x, 1.5, 0.0, x, 1.35, 0.2]],
        );
        boxes(it, PANE, &[[x, 0.1, 0.0, 0.012, 1.2, 0.36]]);
        boxes(
            it,
            color,
            &[
                [x, 0.7, 0.1, 0.02, 0.04, 0.2],
                [x, 0.7, -0.1, 0.02, 0.04, 0.2],
            ],
        );
        boxes(it, shade(color, 0.8), &[[x, 0.05, 0.0, 0.05, 0.16, 0.36]]);
        boxes(it, shade(RED, 1.3), &[[x, 1.46, 0.0, 0.05, 0.05, 0.08]]);
    }
}
