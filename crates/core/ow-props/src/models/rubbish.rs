//! What is thrown away.

use super::bits::{
    BLUE, COCOA, DARK, GREEN, LEAF, LINEN, RED, YELLOW, each, gay, orb, settle, stone_as, turned,
    two_sided,
};
use super::fits::{boxes, labels, orbs, rods, wheels};
use super::parts::{BARK, SAGE, strewn};
use super::{IRON, STEEL, WHITE, WOOD, at};
use crate::solid::{Color, Solid, shade};
use ow_math::Vec3;
use std::f32::consts::{FRAC_PI_2, TAU};

/// A heap of bin bags.
pub(crate) fn trash_bag_heap(it: &mut Solid, color: Color) {
    for (number, (x, y, z, size)) in [
        (-0.45, 0.24, 0.05, 0.56),
        (0.1, 0.27, 0.12, 0.62),
        (0.55, 0.22, 0.0, 0.5),
        (-0.12, 0.2, -0.38, 0.48),
        (-0.15, 0.62, 0.1, 0.46),
        (0.42, 0.2, -0.36, 0.42),
    ]
    .into_iter()
    .enumerate()
    {
        let tone = if number == 3 {
            [0.75, 0.76, 0.76, 1.0]
        } else {
            shade(color, 1.0 + 0.3 * number as f32)
        };
        stone_as(
            it,
            at(x, y, z),
            at(size, size * 0.92, size),
            (number as u8, 12, 0.13),
            tone,
        );
        let top = at(x + 0.03, y + size * 0.4, z);
        it.turned(
            (top, at(0.1, 1.0, 0.05)),
            &[(0.0, 0.07), (0.05, 0.025), (0.13, 0.075)],
            8,
            tone,
        );
    }
    settle(it);
}

/// A burst bin bag.
pub(crate) fn burst_trash_bag(it: &mut Solid, color: Color) {
    stone_as(
        it,
        at(0.12, 0.2, 0.1),
        at(0.62, 0.42, 0.52),
        (4, 12, 0.18),
        color,
    );
    it.turned(
        (at(0.34, 0.32, 0.14), at(0.9, 0.5, 0.1)),
        &[(0.0, 0.08), (0.06, 0.03), (0.14, 0.08)],
        8,
        color,
    );
    two_sided(
        it,
        &[
            at(-0.16, 0.28, -0.02),
            at(-0.2, 0.02, -0.2),
            at(-0.05, 0.01, -0.26),
            at(-0.02, 0.2, -0.14),
        ],
        DARK,
    );
    for number in 0..11_u8 {
        let (x, z) = strewn(number);
        turned(
            it,
            at(-0.5 + x * 0.42, 0.03, -0.42 + z * 0.55),
            (Vec3::Y, x * 6.0),
            |it| {
                if number % 3 == 0 {
                    it.turned(
                        (at(-0.05, 0.0, 0.0), Vec3::X),
                        &[(0.0, 0.033), (0.12, 0.033)],
                        9,
                        gay(number),
                    );
                } else {
                    it.block(Vec3::ZERO, at(0.11, 0.05, 0.08), shade(gay(number), 0.9));
                }
            },
        );
    }
    orbs(it, YELLOW, &[[-0.3, 0.03, -0.36, 0.16, 0.035, 0.05]]);
    settle(it);
}

/// A heap of flat cardboard boxes.
pub(crate) fn cardboard_heap(it: &mut Solid, color: Color) {
    for number in 0..7_u8 {
        let (x, z) = strewn(number);
        let middle = at(
            x * 0.16 - 0.08,
            0.02 + 0.035 * f32::from(number),
            z * 0.14 - 0.07,
        );
        turned(it, middle, (Vec3::Y, (x - 0.5) * 0.7), |it| {
            it.block(
                Vec3::ZERO,
                at(1.1 - 0.06 * f32::from(number), 0.022, 0.78),
                shade(color, 0.85 + 0.3 * z),
            );
            it.block(
                at(0.0, 0.012, 0.0),
                at(0.06, 0.004, 0.78),
                shade(color, 1.35),
            );
        });
    }
    turned(it, at(0.05, 0.47, 0.42), (Vec3::X, 0.3), |it| {
        it.block(Vec3::ZERO, at(0.95, 0.86, 0.02), shade(color, 1.1));
        labels(it, shade(color, 0.7), &[[0.0, 0.2, -0.013, 0.3, 0.12]]);
    });
    settle(it);
}

/// A pressed bale of cardboard.
pub(crate) fn cardboard_bale(it: &mut Solid, color: Color) {
    for (_, y, number) in each(1, 14) {
        let (x, z) = strewn(number);
        it.block(
            at((x - 0.5) * 0.05, 0.62 + y * 0.082, (z - 0.5) * 0.05),
            at(1.42, 0.075, 1.02),
            shade(color, 0.75 + 0.4 * x),
        );
    }
    for x in [-0.45_f32, -0.15, 0.15, 0.45] {
        boxes(
            it,
            IRON,
            &[
                [x, 0.1, -0.545, 0.02, 1.14, 0.008],
                [x, 0.1, 0.545, 0.02, 1.14, 0.008],
                [x, 1.215, 0.0, 0.02, 0.01, 1.1],
            ],
        );
    }
    boxes(
        it,
        WOOD,
        &[
            [0.0, 0.0, -0.4, 1.4, 0.1, 0.12],
            [0.0, 0.0, 0.0, 1.4, 0.1, 0.12],
            [0.0, 0.0, 0.4, 1.4, 0.1, 0.12],
        ],
    );
}

/// A wheeled bin that fell over.
pub(crate) fn tipped_bin(it: &mut Solid, color: Color) {
    turned(it, at(0.0, 0.3, 0.0), (Vec3::X, -FRAC_PI_2), |it| {
        it.turned(
            (at(0.0, -0.5, 0.0), Vec3::Y),
            &[(0.0, 0.33), (1.0, 0.4), (1.0, 0.43), (1.04, 0.43)],
            4,
            color,
        );
        it.bar(at(-0.3, -0.42, 0.26), at(0.3, -0.42, 0.26), 0.03, 7, IRON);
    });
    wheels(
        it,
        (0.1, 0.06),
        STEEL,
        &[[-0.3, 0.1, 0.42], [0.3, 0.1, 0.42]],
    );
    turned(it, at(0.0, 0.08, -0.78), (Vec3::X, 0.16), |it| {
        it.bevelled(Vec3::ZERO, at(0.64, 0.04, 0.56), 0.012, shade(color, 0.8))
    });
    orbs(
        it,
        DARK,
        &[
            [-0.1, 0.12, -0.66, 0.34, 0.26, 0.3],
            [0.16, 0.1, -0.9, 0.28, 0.2, 0.26],
        ],
    );
    boxes(it, WHITE, &[[0.3, 0.0, -0.95, 0.12, 0.1, 0.09]]);
    boxes(it, RED, &[[-0.34, 0.0, -0.86, 0.1, 0.07, 0.15]]);
    settle(it);
}

/// Cups and paper on the ground.
pub(crate) fn scattered_litter(it: &mut Solid, color: Color) {
    for number in 0..16_u8 {
        let (x, z) = strewn(number.wrapping_mul(3));
        turned(
            it,
            at(x * 1.5 - 0.75, 0.0, z - 0.5),
            (Vec3::Y, z * 6.0),
            |it| match number % 4 {
                0 => it.turned(
                    (at(-0.05, 0.036, 0.0), Vec3::X),
                    &[(0.0, 0.026), (0.11, 0.036)],
                    9,
                    if number % 8 == 0 { color } else { WHITE },
                ),
                1 => it.block(at(0.0, 0.006, 0.0), at(0.2, 0.006, 0.14), LINEN),
                2 => orb(it, at(0.0, 0.035, 0.0), at(0.09, 0.07, 0.08), 6, WHITE),
                _ => it.block(
                    at(0.0, 0.02, 0.0),
                    at(0.13, 0.035, 0.09),
                    shade(gay(number), 0.9),
                ),
            },
        );
    }
    settle(it);
}

/// Crates of empty bottles.
pub(crate) fn empty_bottles(it: &mut Solid, color: Color) {
    for (x, y, tone) in [
        (-0.22, 0.0, BLUE),
        (0.22, 0.0, RED),
        (-0.2, 0.3, [0.5, 0.33, 0.04, 1.0]),
    ] {
        boxes(
            it,
            tone,
            &[
                [x, y, 0.0, 0.4, 0.02, 0.3],
                [x, y, -0.145, 0.4, 0.2, 0.015],
                [x, y, 0.145, 0.4, 0.2, 0.015],
                [x - 0.195, y, 0.0, 0.015, 0.2, 0.3],
                [x + 0.195, y, 0.0, 0.015, 0.2, 0.3],
            ],
        );
        for (column, row, number) in each(4, 3) {
            if number % 7 != 3 {
                it.turned(
                    (at(x + column * 0.092, y + 0.02, row * 0.09), Vec3::Y),
                    &[(0.0, 0.034), (0.16, 0.034), (0.2, 0.014), (0.26, 0.014)],
                    7,
                    if number % 2 == 0 { color } else { COCOA },
                );
            }
        }
    }
    settle(it);
}

/// Paper bags of garden waste.
pub(crate) fn yard_waste_bags(it: &mut Solid, color: Color) {
    for (x, z, turn) in [
        (-0.45, 0.0, 0.1_f32),
        (0.0, 0.06, -0.2),
        (0.47, -0.03, 0.15),
    ] {
        turned(it, at(x, 0.0, z), (Vec3::Y, turn), |it| {
            it.bevelled(at(0.0, 0.38, 0.0), at(0.4, 0.76, 0.3), 0.03, color);
            labels(it, GREEN, &[[0.0, 0.45, -0.153, 0.22, 0.2]]);
            labels(
                it,
                shade(color, 0.8),
                &[
                    [-0.1, 0.2, -0.153, 0.01, 0.3],
                    [0.1, 0.2, -0.153, 0.01, 0.3],
                ],
            );
            stone_as(
                it,
                at(0.0, 0.78, 0.0),
                at(0.36, 0.22, 0.26),
                (3, 10, 0.25),
                LEAF,
            );
            for number in 0..5_u8 {
                let (x, z) = strewn(number);
                rods(
                    it,
                    0.008,
                    BARK,
                    &[[
                        x * 0.3 - 0.15,
                        0.76,
                        z * 0.2 - 0.1,
                        x * 0.5 - 0.25,
                        1.02,
                        z * 0.3 - 0.15,
                    ]],
                );
            }
        });
    }
    settle(it);
}

/// A heap of swept leaves.
pub(crate) fn swept_leaves(it: &mut Solid, color: Color) {
    it.turned(
        (Vec3::ZERO, Vec3::Y),
        &[(0.0, 0.62), (0.12, 0.48), (0.24, 0.26), (0.31, 0.06)],
        14,
        shade(color, 0.6),
    );
    for number in 0..110_u8 {
        let (turn, out) = strewn(number);
        let (sin, cos) = (turn * TAU).sin_cos();
        let far = out.sqrt() * 0.72;
        let up = (0.33 - far * 0.5).max(0.008);
        let tone =
            [color, [0.5, 0.25, 0.04, 1.0], [0.25, 0.09, 0.03, 1.0], SAGE][usize::from(number % 4)];
        let from = at(sin * far, up, cos * far);
        two_sided(
            it,
            &[
                from,
                from + at(0.04, 0.03, 0.02),
                from + at(0.02, 0.012, 0.085),
                from + at(-0.03, 0.02, 0.04),
            ],
            tone,
        );
    }
    settle(it);
}
