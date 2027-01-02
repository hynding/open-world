//! Goods on their way into shops.

use super::bits::{
    BLUE, CREAM, CRUST, DARK, GREEN, LEAF, ORANGE, PANE, RED, YELLOW, at_each, each, turned,
    two_sided, upright,
};
use super::fits::{boxes, labels, orbs, rings, rods, wheels};
use super::parts::{PINK, VIOLET, strewn};
use super::{STEEL, WHITE, WOOD, at};
use crate::solid::{Color, Solid, shade};
use ow_math::Vec3;

/// A pallet stacked with boxes.
pub(crate) fn pallet_of_boxes(it: &mut Solid, color: Color) {
    for (x, _, _) in each(3, 1) {
        boxes(it, WOOD, &[[x * 0.48, 0.0, 0.0, 0.1, 0.1, 1.0]]);
    }
    for (_, z, _) in each(1, 6) {
        boxes(it, WOOD, &[[0.0, 0.1, z * 0.18, 1.1, 0.025, 0.12]]);
    }
    for level in 0..4_u8 {
        for (x, z, number) in each(3, 2) {
            if level == 3 && number % 3 == 1 {
                continue;
            }
            let (a, b) = strewn(number + level * 6);
            let middle = at(
                x * 0.37 + a * 0.01,
                0.285 + f32::from(level) * 0.315,
                z * 0.49 + b * 0.01,
            );
            it.block(middle, at(0.355, 0.31, 0.475), shade(color, 0.8 + 0.35 * a));
            if number < 3 {
                it.block(
                    middle - Vec3::Z * 0.239,
                    at(0.06, 0.31, 0.003),
                    shade(CREAM, 0.7),
                );
                it.block(middle + at(0.1, -0.05, -0.24), at(0.09, 0.07, 0.003), WHITE);
            }
        }
    }
}

/// A pallet of drinks in crates.
pub(crate) fn pallet_of_drinks(it: &mut Solid, color: Color) {
    for (x, _, _) in each(3, 1) {
        boxes(it, WOOD, &[[x * 0.48, 0.0, 0.0, 0.1, 0.1, 1.0]]);
    }
    for (_, z, _) in each(1, 6) {
        boxes(it, WOOD, &[[0.0, 0.1, z * 0.18, 1.1, 0.025, 0.12]]);
    }
    for level in 0..3_u8 {
        let y = 0.125 + f32::from(level) * 0.28;
        for (x, z, number) in each(3, 2) {
            let tone = if (number + level) % 3 == 0 {
                BLUE
            } else {
                color
            };
            boxes(it, tone, &[[x * 0.37, y, z * 0.48, 0.36, 0.24, 0.46]]);
            if z < 0.0 {
                for (a, _, _) in each(4, 1) {
                    labels(
                        it,
                        WHITE,
                        &[[x * 0.37 + a * 0.08, y + 0.14, z * 0.48 - 0.232, 0.05, 0.05]],
                    );
                }
            }
        }
    }
    for (x, z, number) in each(6, 4) {
        if number % 9 != 4 {
            boxes(
                it,
                if number % 2 == 0 {
                    WHITE
                } else {
                    shade(RED, 1.3)
                },
                &[[x * 0.18, 0.92, z * 0.24, 0.035, 0.05, 0.035]],
            );
        }
    }
}

/// A jack that lifts pallets.
pub(crate) fn pallet_jack(it: &mut Solid, color: Color) {
    boxes(
        it,
        color,
        &[
            [0.2, 0.09, -0.25, 0.16, 0.05, 1.15],
            [-0.2, 0.09, -0.25, 0.16, 0.05, 1.15],
        ],
    );
    boxes(it, color, &[[0.0, 0.08, 0.4, 0.56, 0.16, 0.2]]);
    boxes(it, DARK, &[[0.0, 0.1, 0.52, 0.2, 0.25, 0.16]]);
    wheels(
        it,
        (0.09, 0.06),
        STEEL,
        &[[-0.06, 0.09, 0.56], [0.06, 0.09, 0.56]],
    );
    wheels(
        it,
        (0.04, 0.07),
        STEEL,
        &[[0.2, 0.05, -0.72], [-0.2, 0.05, -0.72]],
    );
    rods(it, 0.02, color, &[[0.0, 0.3, 0.55, 0.0, 1.2, 0.78]]);
    rings(it, Vec3::Z, (0.1, 0.014), DARK, &[[0.0, 1.26, 0.8]]);
    boxes(it, color, &[[0.0, 1.15, 0.78, 0.05, 0.1, 0.04]]);
}

/// A hand truck stacked with crates.
pub(crate) fn loaded_hand_truck(it: &mut Solid, color: Color) {
    rods(
        it,
        0.016,
        color,
        &[
            [0.2, 0.12, 0.2, 0.2, 1.3, 0.38],
            [-0.2, 0.12, 0.2, -0.2, 1.3, 0.38],
        ],
    );
    rods(
        it,
        0.016,
        color,
        &[
            [-0.2, 1.3, 0.38, 0.2, 1.3, 0.38],
            [-0.2, 0.5, 0.26, 0.2, 0.5, 0.26],
            [-0.2, 0.9, 0.32, 0.2, 0.9, 0.32],
        ],
    );
    boxes(it, STEEL, &[[0.0, 0.02, 0.02, 0.44, 0.015, 0.28]]);
    wheels(
        it,
        (0.12, 0.06),
        STEEL,
        &[[0.25, 0.12, 0.28], [-0.25, 0.12, 0.28]],
    );
    for (level, tone) in [(0_u8, CRUST), (1, GREEN), (2, CRUST), (3, WHITE)] {
        let y = 0.04 + f32::from(level) * 0.27;
        boxes(
            it,
            tone,
            &[[0.0, y, -0.02 + f32::from(level) * 0.03, 0.4, 0.26, 0.32]],
        );
        labels(
            it,
            shade(tone, 0.7),
            &[[0.0, y + 0.13, -0.185 + f32::from(level) * 0.03, 0.14, 0.05]],
        );
    }
}

/// A heap of parcels of every size.
pub(crate) fn parcel_heap(it: &mut Solid, color: Color) {
    for (x, y, z, wide, high, turn) in [
        (-0.35_f32, 0.0_f32, 0.05_f32, 0.5_f32, 0.36_f32, 0.1_f32),
        (0.25, 0.0, 0.0, 0.6, 0.28, -0.15),
        (-0.3, 0.36, 0.08, 0.38, 0.24, 0.3),
        (0.2, 0.28, 0.02, 0.42, 0.3, 0.05),
        (0.62, 0.0, -0.05, 0.22, 0.5, 0.2),
        (-0.1, 0.0, -0.36, 0.3, 0.16, -0.3),
        (0.25, 0.58, 0.04, 0.26, 0.14, 0.5),
    ] {
        turned(it, at(x, y + high * 0.5, z), (Vec3::Y, turn), |it| {
            it.block(
                Vec3::ZERO,
                at(wide, high, wide * 0.7),
                shade(color, 0.75 + high),
            );
            it.block(
                at(0.0, 0.001, 0.0),
                at(0.05, high + 0.002, wide * 0.7 + 0.004),
                CREAM,
            );
            it.block(
                at(wide * 0.26, high * 0.15, -wide * 0.352),
                at(wide * 0.3, high * 0.3, 0.004),
                WHITE,
            );
        });
    }
    turned(it, at(0.72, 0.5, 0.05), (Vec3::Z, 0.2), |it| {
        it.turned(
            (at(0.0, -0.5, 0.0), Vec3::Y),
            &[(0.0, 0.05), (1.0, 0.05)],
            9,
            shade(CREAM, 0.8),
        )
    });
}

/// Buckets of cut flowers just brought.
pub(crate) fn crates_of_flowers(it: &mut Solid, color: Color) {
    for (x, z, number) in each(4, 2) {
        let (x, z) = (x * 0.34, z * 0.36);
        upright(
            it,
            at(x, 0.0, z),
            &[(0.0, 0.11), (0.28, 0.14), (0.28, 0.12), (0.2, 0.12)],
            12,
            if number % 2 == 0 { color } else { DARK },
        );
        for (way, piece) in at_each(9) {
            let to = at(x + way.x * 0.17, 0.5 + way.y.abs() * 0.12, z + way.z * 0.17);
            two_sided(
                it,
                &[
                    at(x - 0.01, 0.2, z),
                    at(x + 0.01, 0.2, z),
                    at(to.x, to.y, to.z),
                ],
                shade(LEAF, 1.5),
            );
            it.ball(to, at(0.09, 0.07, 0.09), 5, &|_| {
                [
                    PINK,
                    YELLOW,
                    WHITE,
                    VIOLET,
                    RED,
                    ORANGE,
                    CREAM,
                    shade(PINK, 0.6),
                ][usize::from((number + piece / 6) % 8)]
            });
        }
    }
}

/// Boxes of fish on ice.
pub(crate) fn fish_on_ice(it: &mut Solid, color: Color) {
    for (x, y, z) in [
        (-0.33_f32, 0.0_f32, 0.0_f32),
        (0.33, 0.0, 0.0),
        (-0.3, 0.2, 0.02),
    ] {
        boxes(
            it,
            color,
            &[
                [x, y, z, 0.6, 0.02, 0.4],
                [x, y, z - 0.19, 0.6, 0.18, 0.02],
                [x, y, z + 0.19, 0.6, 0.18, 0.02],
                [x - 0.29, y, z, 0.02, 0.18, 0.4],
                [x + 0.29, y, z, 0.02, 0.18, 0.4],
            ],
        );
        boxes(it, shade(PANE, 1.4), &[[x, y + 0.02, z, 0.56, 0.1, 0.36]]);
    }
    for (x, y, _) in [(0.33_f32, 0.14_f32, 0_u8), (-0.3, 0.34, 1)] {
        for (_, z, number) in each(1, 4) {
            let tone = if number % 2 == 0 {
                shade(STEEL, 1.3)
            } else {
                shade(PINK, 1.1)
            };
            orbs(it, tone, &[[x, y + 0.01, z * 0.085, 0.36, 0.05, 0.075]]);
            two_sided(
                it,
                &[
                    at(x + 0.16, y + 0.01, z * 0.085),
                    at(x + 0.24, y + 0.03, z * 0.085 - 0.035),
                    at(x + 0.24, y + 0.03, z * 0.085 + 0.035),
                ],
                shade(tone, 0.7),
            );
            orbs(
                it,
                DARK,
                &[[x - 0.14, y + 0.025, z * 0.085, 0.012, 0.012, 0.02]],
            );
        }
    }
}

/// Crates of vegetables just brought.
pub(crate) fn stack_of_vegetable_crates(it: &mut Solid, color: Color) {
    for (x, y, tone, seed) in [
        (-0.32_f32, 0.0_f32, shade(GREEN, 1.3), 0_u8),
        (0.32, 0.0, ORANGE, 1),
        (-0.3, 0.28, shade(RED, 1.1), 2),
        (0.33, 0.28, shade(GREEN, 0.8), 3),
        (0.0, 0.56, YELLOW, 4),
    ] {
        boxes(
            it,
            shade(color, 0.85 + f32::from(seed) * 0.07),
            &[
                [x, y, 0.19, 0.58, 0.07, 0.015],
                [x, y, -0.19, 0.58, 0.07, 0.015],
                [x, y + 0.1, 0.19, 0.58, 0.07, 0.015],
                [x, y + 0.1, -0.19, 0.58, 0.07, 0.015],
                [x, y + 0.2, 0.19, 0.58, 0.05, 0.015],
                [x, y + 0.2, -0.19, 0.58, 0.05, 0.015],
            ],
        );
        boxes(
            it,
            color,
            &[
                [x - 0.28, y, 0.0, 0.02, 0.26, 0.38],
                [x + 0.28, y, 0.0, 0.02, 0.26, 0.38],
                [x, y, 0.0, 0.56, 0.015, 0.36],
            ],
        );
        for (a, b, piece) in each(3, 2) {
            orbs(
                it,
                shade(tone, 0.8 + f32::from(piece % 4) * 0.12),
                &[[
                    x + a * 0.17,
                    y + 0.2 + f32::from(piece % 2) * 0.02,
                    b * 0.16,
                    0.19,
                    0.14,
                    0.18,
                ]],
            );
        }
    }
}

/// A tall rack of trays of bread.
pub(crate) fn rack_of_warm_bread(it: &mut Solid, color: Color) {
    boxes(
        it,
        color,
        &[
            [0.28, 0.08, 0.3, 0.03, 1.6, 0.03],
            [-0.28, 0.08, 0.3, 0.03, 1.6, 0.03],
            [0.28, 0.08, -0.3, 0.03, 1.6, 0.03],
            [-0.28, 0.08, -0.3, 0.03, 1.6, 0.03],
        ],
    );
    wheels(
        it,
        (0.05, 0.03),
        STEEL,
        &[
            [0.28, 0.05, 0.3],
            [-0.28, 0.05, 0.3],
            [0.28, 0.05, -0.3],
            [-0.28, 0.05, -0.3],
        ],
    );
    boxes(it, color, &[[0.0, 1.66, 0.0, 0.6, 0.03, 0.64]]);
    for level in 0..7_u8 {
        let y = 0.16 + f32::from(level) * 0.21;
        boxes(it, color, &[[0.0, y, 0.0, 0.54, 0.015, 0.6]]);
        for (x, z, number) in each(2, 3) {
            if level != 5 {
                orbs(
                    it,
                    shade(CRUST, 0.9 + f32::from((number + level) % 3) * 0.25),
                    &[[x * 0.25, y + 0.05, z * 0.19, 0.22, 0.09, 0.14]],
                );
            }
        }
    }
}
