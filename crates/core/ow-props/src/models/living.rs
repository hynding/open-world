//! More of what stands in homes: other makes of the usual furniture, and what goes beside it.
//! Each stands on the floor at zero, with its back to a wall and its front away from the hand.

use super::{IRON, RUBBER, STEEL, WHITE, WOOD, at, lathe, lying};
use crate::solid::{Color, Solid, round, shade};
use ow_math::{Quat, Vec3};
use std::f32::consts::TAU;

const WALNUT: Color = [0.18, 0.09, 0.04, 1.0];
const LINEN: Color = [0.8, 0.77, 0.7, 1.0];
const BRASS: Color = [0.62, 0.42, 0.12, 1.0];
const LEAF: Color = [0.06, 0.2, 0.05, 1.0];
const EARTH: Color = [0.06, 0.035, 0.02, 1.0];
const GLOW: Color = [0.95, 0.8, 0.52, 1.0];

/// Four legs that spread a little toward the floor.
fn legs(it: &mut Solid, (x, z): (f32, f32), high: f32, radius: f32, color: Color) {
    for (sx, sz) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
        it.turned(
            (at(sx * x, 0.0, sz * z), at(-sx * 0.05, high, -sz * 0.05)),
            &[(0.0, radius * 0.65), (high, radius)],
            8,
            color,
        );
    }
}

/// A cushion with soft edges, turned about the way up.
fn cushion(it: &mut Solid, middle: Vec3, size: Vec3, lean: f32, color: Color) {
    it.placed(middle, Quat::from_axis_angle(Vec3::X, lean), |it| {
        it.bevelled(
            Vec3::ZERO,
            size,
            size.x.min(size.y).min(size.z) * 0.32,
            color,
        );
    });
}

/// A bed whose frame is cloth and whose head is buttoned.
pub(crate) fn soft_bed(it: &mut Solid, color: Color) {
    it.bevelled(at(0.0, 0.55, 0.94), at(1.5, 0.9, 0.1), 0.03, color);
    for button in 0..10_u8 {
        let (column, row) = (f32::from(button % 5) - 2.0, f32::from(button / 5));
        it.ball(
            at(column * 0.28, 0.66 + row * 0.18, 0.888),
            at(0.035, 0.035, 0.02),
            6,
            &|_| shade(color, 0.6),
        );
    }
    it.bevelled(at(0.0, 0.2, -0.03), at(1.5, 0.22, 1.9), 0.03, color);
    legs(it, (0.66, 0.84), 0.1, 0.025, WALNUT);
    it.bevelled(at(0.0, 0.4, -0.03), at(1.43, 0.2, 1.86), 0.05, LINEN);
    it.bevelled(at(0.0, 0.44, -0.32), at(1.5, 0.17, 1.3), 0.05, WHITE);
    it.bevelled(
        at(0.0, 0.485, -0.68),
        at(1.51, 0.1, 0.5),
        0.03,
        shade(color, 0.6),
    );
    for x in [-0.36, 0.36] {
        cushion(it, at(x, 0.58, 0.66), at(0.62, 0.15, 0.38), 0.35, WHITE);
        cushion(
            it,
            at(x * 0.86, 0.62, 0.46),
            at(0.42, 0.12, 0.34),
            0.7,
            color,
        );
    }
}

/// A bed with bars of brass at both ends and a quilt of patches.
pub(crate) fn brass_bed(it: &mut Solid, color: Color) {
    for (z, high) in [(0.96, 1.0), (-0.97, 0.7)] {
        for x in [-0.72, 0.72] {
            it.bar(at(x, 0.0, z), at(x, high - 0.05, z), 0.02, 8, BRASS);
            it.ball(at(x, high - 0.03, z), Vec3::ONE * 0.06, 8, &|_| BRASS);
        }
        it.pipe(
            &[at(-0.72, high - 0.12, z), at(0.72, high - 0.12, z)],
            0.014,
            6,
            BRASS,
        );
        it.bar(at(-0.72, 0.38, z), at(0.72, 0.38, z), 0.014, 6, BRASS);
        for bar in 1..8_u8 {
            let x = -0.72 + 0.18 * f32::from(bar);
            it.bar(at(x, 0.38, z), at(x, high - 0.12, z), 0.008, 5, BRASS);
        }
    }
    it.bevelled(at(0.0, 0.27, 0.0), at(1.42, 0.08, 1.9), 0.01, IRON);
    it.bevelled(at(0.0, 0.39, 0.0), at(1.4, 0.18, 1.88), 0.05, LINEN);
    it.bevelled(
        at(0.0, 0.4, -0.24),
        at(1.46, 0.2, 1.42),
        0.04,
        shade(color, 0.75),
    );
    for patch in 0..42_u8 {
        let (column, row) = (patch % 6, patch / 6);
        let tone = [color, LINEN, shade(color, 1.6), shade(color, 0.45)]
            [usize::from((column * 3 + row * 5 + column * row) % 4)];
        it.block(
            at(
                -0.55 + 0.22 * f32::from(column),
                0.501,
                -0.8 + 0.19 * f32::from(row),
            ),
            at(0.2, 0.006, 0.17),
            tone,
        );
    }
    for x in [-0.35, 0.35] {
        cushion(it, at(x, 0.54, 0.68), at(0.6, 0.15, 0.36), 0.25, WHITE);
    }
}

pub(crate) fn bunk_bed(it: &mut Solid, color: Color) {
    for (x, z) in [(-0.48, -0.98), (0.48, -0.98), (-0.48, 0.98), (0.48, 0.98)] {
        it.bevelled(at(x, 0.85, z), at(0.06, 1.7, 0.06), 0.008, WOOD);
    }
    for y in [0.32, 1.22] {
        for x in [-0.48, 0.48] {
            it.bevelled(at(x, y, 0.0), at(0.03, 0.14, 1.92), 0.006, WOOD);
        }
        for z in [-0.98, 0.98] {
            it.bevelled(at(0.0, y, z), at(0.9, 0.14, 0.03), 0.006, WOOD);
            it.bevelled(at(0.0, y + 0.26, z), at(0.9, 0.08, 0.03), 0.006, WOOD);
        }
        it.bevelled(at(0.0, y + 0.07, 0.0), at(0.9, 0.14, 1.9), 0.04, LINEN);
        it.bevelled(
            at(0.0, y + 0.1, -0.24),
            at(0.93, 0.13, 1.4),
            0.04,
            if y < 1.0 { color } else { shade(color, 0.5) },
        );
        cushion(it, at(0.0, y + 0.2, 0.72), at(0.58, 0.11, 0.34), 0.0, WHITE);
    }
    it.bevelled(at(0.48, 1.45, 0.25), at(0.03, 0.08, 1.4), 0.006, WOOD);
    // The way up at its foot.
    for x in [-0.44, -0.06] {
        it.bevelled(at(x, 0.8, -1.03), at(0.035, 1.55, 0.035), 0.006, WOOD);
    }
    for rung in 0..5_u8 {
        it.bar(
            at(-0.44, 0.3 + 0.27 * f32::from(rung), -1.03),
            at(-0.06, 0.3 + 0.27 * f32::from(rung), -1.03),
            0.014,
            6,
            WOOD,
        );
    }
}

pub(crate) fn cot(it: &mut Solid, color: Color) {
    for (x, z) in [(-0.34, -0.62), (0.34, -0.62), (-0.34, 0.62), (0.34, 0.62)] {
        it.bevelled(at(x, 0.45, z), at(0.045, 0.9, 0.045), 0.008, WHITE);
    }
    for (along_x, count) in [(true, 6_u8), (false, 11)] {
        for side in [-1.0_f32, 1.0] {
            let place = |share: f32, y: f32| {
                if along_x {
                    at(share * 0.33, y, side * 0.62)
                } else {
                    at(side * 0.34, y, share * 0.61)
                }
            };
            for y in [0.3, 0.88] {
                it.bar(place(-1.0, y), place(1.0, y), 0.018, 6, WHITE);
            }
            for bar in 1..count {
                let share = f32::from(bar) / f32::from(count) * 2.0 - 1.0;
                it.bar(place(share, 0.3), place(share, 0.88), 0.008, 5, WHITE);
            }
        }
    }
    it.bevelled(at(0.0, 0.36, 0.0), at(0.63, 0.12, 1.2), 0.03, LINEN);
    it.bevelled(at(0.0, 0.41, -0.18), at(0.64, 0.05, 0.8), 0.02, color);
    it.ball(at(0.12, 0.49, 0.36), at(0.12, 0.14, 0.1), 9, &|_| {
        [0.5, 0.3, 0.14, 1.0]
    });
    it.ball(at(0.12, 0.59, 0.36), at(0.1, 0.09, 0.09), 9, &|_| {
        [0.5, 0.3, 0.14, 1.0]
    });
}

/// A sofa of leather with rolled arms and a buttoned back.
pub(crate) fn leather_sofa(it: &mut Solid, color: Color) {
    legs(it, (0.82, 0.33), 0.09, 0.03, WALNUT);
    it.bevelled(
        at(0.0, 0.2, 0.01),
        at(1.84, 0.24, 0.8),
        0.03,
        shade(color, 0.85),
    );
    it.bevelled(at(0.0, 0.52, 0.32), at(1.7, 0.42, 0.16), 0.04, color);
    it.bar(
        at(-0.94, 0.725, 0.33),
        at(0.94, 0.725, 0.33),
        0.09,
        14,
        color,
    );
    for x in [-0.84, 0.84] {
        it.bevelled(at(x, 0.36, -0.03), at(0.13, 0.4, 0.74), 0.02, color);
        lying(
            it,
            at(x, 0.59, 0.36),
            &[(0.0, 0.092), (0.775, 0.092)],
            14,
            color,
        );
        lying(
            it,
            at(x, 0.59, -0.415),
            &[(0.0, 0.07), (0.008, 0.06)],
            12,
            shade(color, 0.6),
        );
    }
    for x in [-0.38, 0.38] {
        cushion(it, at(x, 0.39, -0.09), at(0.75, 0.16, 0.62), 0.0, color);
    }
    for button in 0..12_u8 {
        let (column, row) = (f32::from(button % 6) - 2.5, f32::from(button / 6));
        it.ball(
            at(column * 0.26 + 0.06 * row, 0.52 + row * 0.12, 0.236),
            at(0.03, 0.03, 0.016),
            6,
            &|_| shade(color, 0.45),
        );
    }
}

/// A light sofa on thin legs with cushions of two colours.
pub(crate) fn slim_sofa(it: &mut Solid, color: Color) {
    legs(it, (0.84, 0.32), 0.2, 0.022, WOOD);
    it.bevelled(at(0.0, 0.24, 0.0), at(1.88, 0.08, 0.82), 0.012, WOOD);
    for x in [-0.45, 0.45] {
        cushion(it, at(x, 0.36, -0.05), at(0.86, 0.17, 0.7), 0.0, color);
        cushion(it, at(x, 0.62, 0.27), at(0.86, 0.4, 0.17), 0.16, color);
    }
    for x in [-0.92, 0.92] {
        it.pipe(
            &[
                at(x, 0.26, -0.36),
                at(x, 0.54, -0.36),
                at(x, 0.56, 0.3),
                at(x, 0.26, 0.34),
            ],
            0.016,
            6,
            WOOD,
        );
    }
    for (x, turn, tone) in [
        (-0.68, 0.3, shade(color, 0.4)),
        (0.66, -0.25, [0.75, 0.5, 0.12, 1.0]),
    ] {
        it.placed(
            at(x, 0.6, 0.13),
            Quat::from_axis_angle(Vec3::Z, turn),
            |it| {
                cushion(it, Vec3::ZERO, at(0.36, 0.36, 0.12), 0.3, tone);
            },
        );
    }
}

/// A chair with wings by the head and a stool for the feet's height of legs.
pub(crate) fn wing_chair(it: &mut Solid, color: Color) {
    legs(it, (0.3, 0.28), 0.2, 0.024, WALNUT);
    it.bevelled(
        at(0.0, 0.28, 0.0),
        at(0.72, 0.18, 0.7),
        0.03,
        shade(color, 0.85),
    );
    cushion(it, at(0.0, 0.41, -0.05), at(0.52, 0.13, 0.58), 0.0, color);
    it.placed(
        at(0.0, 0.75, 0.29),
        Quat::from_axis_angle(Vec3::X, 0.12),
        |it| {
            it.bevelled(Vec3::ZERO, at(0.66, 0.8, 0.13), 0.045, color);
            for x in [-0.3, 0.3] {
                it.bevelled(at(x, 0.12, -0.12), at(0.09, 0.5, 0.2), 0.035, color);
            }
        },
    );
    for x in [-0.32, 0.32] {
        it.bevelled(at(x, 0.48, -0.04), at(0.12, 0.26, 0.6), 0.045, color);
    }
    cushion(
        it,
        at(0.06, 0.58, 0.13),
        at(0.34, 0.28, 0.11),
        0.3,
        shade(color, 0.4),
    );
}

pub(crate) fn rocking_chair(it: &mut Solid, color: Color) {
    for x in [-0.24, 0.24] {
        let rocker: Vec<Vec3> = (0..9_u8)
            .map(|step| {
                let share = f32::from(step) / 4.0 - 1.0;
                at(x, 0.018 + 0.1 * share * share, 0.42 * share)
            })
            .collect();
        it.pipe(&rocker, 0.018, 6, color);
        it.bar(
            at(x, 0.05, -0.2),
            at(x * 0.96, 0.66, -0.22),
            0.016,
            7,
            color,
        );
        it.bar(at(x, 0.05, 0.2), at(x * 0.92, 1.1, 0.34), 0.016, 7, color);
        it.bevelled(at(x * 0.98, 0.67, 0.0), at(0.07, 0.025, 0.5), 0.008, color);
    }
    it.bevelled(at(0.0, 0.42, 0.0), at(0.5, 0.035, 0.46), 0.012, color);
    cushion(it, at(0.0, 0.46, -0.01), at(0.42, 0.06, 0.4), 0.0, LINEN);
    for slat in 0..6_u8 {
        let x = -0.17 + 0.068 * f32::from(slat);
        it.bar(at(x, 0.43, 0.2), at(x, 1.03, 0.33), 0.008, 5, color);
    }
    it.bevelled(at(0.0, 1.06, 0.335), at(0.5, 0.13, 0.026), 0.01, color);
}

/// A stool by a counter, round and high.
pub(crate) fn bar_stool(it: &mut Solid, color: Color) {
    lathe(
        it,
        &[(0.0, 0.2), (0.015, 0.19), (0.03, 0.03), (0.66, 0.026)],
        16,
        STEEL,
    );
    it.hoop(
        &round(at(0.0, 0.26, 0.0), Vec3::Y, (0.16, 0.16), 16),
        0.01,
        6,
        STEEL,
    );
    it.bar(at(-0.16, 0.26, 0.0), at(0.16, 0.26, 0.0), 0.008, 5, STEEL);
    lathe(
        it,
        &[(0.66, 0.16), (0.68, 0.19), (0.72, 0.19), (0.74, 0.15)],
        18,
        color,
    );
}

/// A bookcase whose shelves are open to both sides, with pots and boxes among its books.
pub(crate) fn open_shelves(it: &mut Solid, color: Color) {
    for x in [-0.48, 0.48] {
        for z in [-0.13, 0.13] {
            it.block(at(x, 0.9, z), at(0.025, 1.8, 0.025), IRON);
        }
    }
    for shelf in 0..5_u8 {
        it.bevelled(
            at(0.0, 0.09 + 0.42 * f32::from(shelf), 0.0),
            at(1.0, 0.028, 0.3),
            0.004,
            color,
        );
    }
    let tones = [
        [0.25, 0.035, 0.03, 1.0],
        [0.03, 0.09, 0.2, 1.0],
        [0.05, 0.16, 0.09, 1.0],
        [0.55, 0.34, 0.06, 1.0],
        [0.6, 0.56, 0.48, 1.0],
    ];
    let books = |it: &mut Solid, from: f32, y: f32, count: u8| {
        for book in 0..count {
            let high = 0.2 + 0.02 * f32::from(book * 3 % 5);
            it.block(
                at(from + 0.037 * f32::from(book), y + high * 0.5, -0.02),
                at(0.033, high, 0.16),
                tones[usize::from(book * 2 % 5)],
            );
        }
    };
    books(it, -0.4, 0.104, 7);
    books(it, 0.05, 0.524, 9);
    books(it, -0.42, 0.944, 8);
    for (x, y) in [(0.24, 0.104), (-0.26, 1.364)] {
        it.bevelled(
            at(x, y + 0.1, 0.0),
            at(0.34, 0.2, 0.24),
            0.01,
            [0.5, 0.36, 0.2, 1.0],
        );
        it.block(at(x, y + 0.13, -0.1215), at(0.08, 0.03, 0.004), RUBBER);
    }
    it.turned(
        (at(-0.25, 0.524, 0.0), Vec3::Y),
        &[
            (0.0, 0.05),
            (0.08, 0.085),
            (0.16, 0.05),
            (0.2, 0.03),
            (0.22, 0.04),
        ],
        12,
        WHITE,
    );
    let pot = at(0.24, 0.944, 0.0);
    it.turned(
        (pot, Vec3::Y),
        &[(0.0, 0.05), (0.1, 0.07)],
        12,
        [0.5, 0.2, 0.1, 1.0],
    );
    for leaf in 0..9_u8 {
        let turn = TAU * f32::from(leaf) / 9.0;
        let way = at(
            turn.sin() * 0.11,
            0.1 + 0.05 * f32::from(leaf % 3),
            turn.cos() * 0.11,
        );
        it.turned(
            (pot + Vec3::Y * 0.1, way),
            &[(0.0, 0.004), (0.09, 0.022), (0.17, 0.002)],
            4,
            LEAF,
        );
    }
    it.ball(at(0.22, 1.46, 0.0), Vec3::ONE * 0.19, 12, &|_| BRASS);
}

/// A low cupboard with a screen on it.
pub(crate) fn television_stand(it: &mut Solid, color: Color) {
    legs(it, (0.68, 0.15), 0.14, 0.02, WALNUT);
    it.bevelled(at(0.0, 0.3, 0.0), at(1.5, 0.34, 0.4), 0.01, color);
    for x in [-0.49, 0.49] {
        it.bevelled(
            at(x, 0.3, -0.203),
            at(0.48, 0.3, 0.014),
            0.004,
            shade(color, 1.25),
        );
        it.block(at(x * 0.6, 0.3, -0.213), at(0.012, 0.09, 0.008), BRASS);
    }
    it.block(
        at(0.0, 0.3, -0.199),
        at(0.46, 0.28, 0.006),
        shade(color, 0.25),
    );
    it.block(at(0.0, 0.3, -0.203), at(0.46, 0.012, 0.006), color);
    it.block(at(0.0, 0.35, -0.204), at(0.3, 0.05, 0.004), RUBBER);
    it.ball(at(0.12, 0.35, -0.206), Vec3::ONE * 0.008, 5, &|_| {
        [0.1, 0.8, 0.3, 1.0]
    });
    it.placed(at(0.0, 0.465, 0.05), Quat::IDENTITY, |it| {
        super::shelf::television(it, RUBBER)
    });
    it.placed(at(0.65, 0.47, -0.02), Quat::IDENTITY, |it| {
        it.turned(
            (Vec3::ZERO, Vec3::Y),
            &[(0.0, 0.04), (0.1, 0.05), (0.16, 0.024), (0.18, 0.03)],
            10,
            shade(color, 0.5),
        );
    });
}

pub(crate) fn coffee_table(it: &mut Solid, color: Color) {
    legs(it, (0.46, 0.22), 0.38, 0.022, color);
    it.bevelled(at(0.0, 0.4, 0.0), at(1.1, 0.04, 0.6), 0.014, color);
    it.bevelled(
        at(0.0, 0.17, 0.0),
        at(0.94, 0.02, 0.46),
        0.005,
        shade(color, 0.8),
    );
    it.placed(
        at(-0.26, 0.42, 0.03),
        Quat::from_axis_angle(Vec3::Y, 0.35),
        |it| super::shelf::magazines(it, [0.5, 0.1, 0.12, 1.0]),
    );
    it.turned(
        (at(0.22, 0.42, 0.0), Vec3::Y),
        &[
            (0.0, 0.05),
            (0.01, 0.06),
            (0.07, 0.13),
            (0.072, 0.12),
            (0.02, 0.05),
        ],
        16,
        WHITE,
    );
    for (x, z, tone) in [
        (0.19, 0.03, [0.55, 0.05, 0.04, 1.0]),
        (0.26, -0.01, [0.7, 0.3, 0.03, 1.0]),
        (0.2, -0.045, [0.25, 0.4, 0.08, 1.0]),
    ] {
        it.ball(at(x, 0.475, z), Vec3::ONE * 0.075, 8, &|_| tone);
    }
    it.block(
        at(0.2, 0.2, 0.0),
        at(0.3, 0.05, 0.24),
        [0.5, 0.36, 0.2, 1.0],
    );
}

pub(crate) fn chest_of_drawers(it: &mut Solid, color: Color) {
    legs(it, (0.42, 0.18), 0.12, 0.022, shade(color, 0.6));
    it.bevelled(at(0.0, 0.5, 0.01), at(1.0, 0.78, 0.44), 0.008, color);
    it.bevelled(
        at(0.0, 0.905, 0.0),
        at(1.05, 0.03, 0.48),
        0.008,
        shade(color, 0.8),
    );
    for (row, y) in [0.23, 0.42, 0.6, 0.78].into_iter().enumerate() {
        let halves: &[(f32, f32)] = if row == 3 {
            &[(-0.24, 0.46), (0.24, 0.46)]
        } else {
            &[(0.0, 0.94)]
        };
        for (x, wide) in halves {
            it.bevelled(
                at(*x, y, -0.214),
                at(*wide, 0.165, 0.016),
                0.005,
                shade(color, 1.18),
            );
            let knobs: &[f32] = if row == 3 { &[0.0] } else { &[-0.28, 0.28] };
            for knob in knobs {
                lying(
                    it,
                    at(x + knob, y, -0.22),
                    &[(0.0, 0.008), (0.012, 0.008), (0.018, 0.018), (0.028, 0.014)],
                    8,
                    BRASS,
                );
            }
        }
    }
    it.placed(
        at(-0.32, 0.92, 0.05),
        Quat::from_axis_angle(Vec3::Y, 0.3),
        |it| super::shelf::photo_frame(it, BRASS),
    );
    it.turned(
        (at(0.3, 0.92, 0.05), Vec3::Y),
        &[
            (0.0, 0.05),
            (0.02, 0.055),
            (0.12, 0.08),
            (0.2, 0.035),
            (0.24, 0.045),
        ],
        12,
        WHITE,
    );
}

pub(crate) fn bedside_table(it: &mut Solid, color: Color) {
    legs(it, (0.17, 0.14), 0.24, 0.018, shade(color, 0.6));
    it.bevelled(at(0.0, 0.39, 0.0), at(0.45, 0.32, 0.4), 0.008, color);
    it.bevelled(
        at(0.0, 0.47, -0.2),
        at(0.41, 0.13, 0.016),
        0.004,
        shade(color, 1.18),
    );
    lying(
        it,
        at(0.0, 0.47, -0.206),
        &[(0.0, 0.008), (0.018, 0.016), (0.026, 0.012)],
        8,
        BRASS,
    );
    it.block(
        at(0.0, 0.31, -0.198),
        at(0.39, 0.15, 0.006),
        shade(color, 0.3),
    );
    it.placed(at(-0.07, 0.55, 0.05), Quat::IDENTITY, |it| {
        super::shelf::table_lamp(it, [0.3, 0.42, 0.44, 1.0])
    });
    it.placed(
        at(0.14, 0.55, -0.08),
        Quat::from_axis_angle(Vec3::Y, 0.2),
        |it| {
            it.block(
                at(0.0, 0.012, 0.0),
                at(0.12, 0.024, 0.17),
                [0.3, 0.05, 0.05, 1.0],
            );
            it.block(
                at(0.0, 0.034, 0.0),
                at(0.11, 0.02, 0.16),
                [0.05, 0.12, 0.26, 1.0],
            );
        },
    );
}

/// A desk to write at with its chair and a lamp.
pub(crate) fn writing_desk(it: &mut Solid, color: Color) {
    it.bevelled(at(0.0, 0.74, 0.12), at(1.2, 0.03, 0.56), 0.008, color);
    for x in [-0.56, 0.56] {
        for z in [-0.12, 0.36] {
            it.bar(at(x, 0.0, z), at(x * 0.98, 0.73, z), 0.018, 7, IRON);
        }
    }
    it.bevelled(
        at(0.36, 0.64, 0.12),
        at(0.4, 0.16, 0.5),
        0.006,
        shade(color, 0.85),
    );
    it.block(at(0.36, 0.64, -0.134), at(0.12, 0.012, 0.012), BRASS);
    it.placed(
        at(-0.02, 0.755, 0.1),
        Quat::from_axis_angle(Vec3::Y, 0.06),
        |it| super::shelf::laptop(it, STEEL),
    );
    let foot = at(-0.45, 0.755, 0.26);
    it.turned((foot, Vec3::Y), &[(0.0, 0.07), (0.016, 0.066)], 12, RUBBER);
    it.pipe(
        &[foot, foot + at(0.0, 0.26, 0.05), foot + at(0.06, 0.4, -0.1)],
        0.008,
        6,
        RUBBER,
    );
    it.turned(
        (foot + at(0.05, 0.42, -0.08), at(0.3, -1.0, -0.5)),
        &[(0.0, 0.025), (0.09, 0.07), (0.085, 0.06)],
        12,
        RUBBER,
    );
    it.placed(
        at(0.42, 0.755, 0.2),
        Quat::from_axis_angle(Vec3::Y, 0.2),
        |it| {
            it.bar(Vec3::ZERO, at(0.0, 0.1, 0.0), 0.036, 10, shade(color, 0.5));
            for pen in 0..4_u8 {
                let (sin, cos) = (f32::from(pen) * 1.7).sin_cos();
                it.bar(
                    at(0.0, 0.05, 0.0),
                    at(sin * 0.035, 0.16, cos * 0.035),
                    0.0035,
                    5,
                    [
                        [0.6, 0.05, 0.05, 1.0],
                        [0.05, 0.1, 0.5, 1.0],
                        [0.8, 0.5, 0.05, 1.0],
                        RUBBER,
                    ][usize::from(pen)],
                );
            }
        },
    );
    // The chair, its back to the room.
    for (x, z) in [(-0.18, -0.4), (0.18, -0.4), (-0.18, -0.08), (0.18, -0.08)] {
        it.bar(at(x, 0.0, z), at(x * 0.95, 0.44, z), 0.014, 6, WOOD);
    }
    it.bevelled(at(0.0, 0.455, -0.23), at(0.42, 0.035, 0.4), 0.012, WOOD);
    for x in [-0.18, 0.18] {
        it.bar(at(x, 0.45, -0.4), at(x, 0.86, -0.43), 0.013, 6, WOOD);
    }
    for y in [0.62, 0.8] {
        it.bevelled(at(0.0, y, -0.42), at(0.4, 0.09, 0.018), 0.006, WOOD);
    }
}

/// A round table with four chairs.
pub(crate) fn round_table(it: &mut Solid, color: Color) {
    lathe(
        it,
        &[
            (0.0, 0.26),
            (0.03, 0.22),
            (0.05, 0.05),
            (0.3, 0.07),
            (0.68, 0.045),
            (0.72, 0.16),
            (0.725, 0.4),
            (0.755, 0.4),
        ],
        22,
        color,
    );
    it.turned(
        (at(0.0, 0.755, 0.0), Vec3::Y),
        &[(0.0, 0.05), (0.06, 0.07), (0.13, 0.05), (0.15, 0.06)],
        12,
        WHITE,
    );
    for flower in 0..5_u8 {
        let turn = TAU * f32::from(flower) / 5.0;
        it.ball(
            at(
                turn.sin() * 0.045,
                0.94 + 0.015 * f32::from(flower % 2),
                turn.cos() * 0.045,
            ),
            Vec3::ONE * 0.06,
            7,
            &|_| [0.75, 0.25, 0.3, 1.0],
        );
        it.bar(
            at(0.0, 0.88, 0.0),
            at(turn.sin() * 0.045, 0.94, turn.cos() * 0.045),
            0.003,
            4,
            LEAF,
        );
    }
    for (x, turn) in [(-0.45, -TAU * 0.25), (0.45, TAU * 0.25)] {
        it.placed(
            at(x, 0.0, 0.0),
            Quat::from_axis_angle(Vec3::Y, turn),
            |it| {
                legs(it, (0.18, 0.16), 0.44, 0.015, color);
                it.bevelled(
                    at(0.0, 0.45, 0.0),
                    at(0.4, 0.035, 0.38),
                    0.014,
                    shade(color, 1.1),
                );
                it.pipe(
                    &[
                        at(-0.17, 0.46, 0.16),
                        at(-0.16, 0.8, 0.22),
                        at(0.0, 0.88, 0.235),
                        at(0.16, 0.8, 0.22),
                        at(0.17, 0.46, 0.16),
                    ],
                    0.013,
                    6,
                    color,
                );
                for x in [-0.08, 0.0, 0.08] {
                    it.bar(at(x, 0.46, 0.17), at(x, 0.86, 0.23), 0.007, 5, color);
                }
            },
        );
    }
}

pub(crate) fn refrigerator(it: &mut Solid, color: Color) {
    it.bevelled(at(0.0, 0.9, 0.02), at(0.75, 1.78, 0.62), 0.014, color);
    for (y, high) in [(1.27, 1.0), (0.41, 0.66)] {
        it.bevelled(
            at(0.0, y, -0.32),
            at(0.74, high, 0.06),
            0.014,
            shade(color, 1.1),
        );
    }
    it.bar(
        at(-0.31, 0.88, -0.38),
        at(-0.31, 1.4, -0.38),
        0.011,
        7,
        STEEL,
    );
    it.bar(
        at(-0.31, 0.42, -0.38),
        at(-0.31, 0.7, -0.38),
        0.011,
        7,
        STEEL,
    );
    for (y, z) in [(0.88, -0.35), (1.4, -0.35), (0.42, -0.35), (0.7, -0.35)] {
        it.bar(at(-0.31, y, z), at(-0.31, y, z - 0.03), 0.009, 6, STEEL);
    }
    // Notes and a drawing held by magnets.
    for (x, y, wide, high, tone) in [
        (0.12, 1.42, 0.16, 0.21, WHITE),
        (-0.08, 1.52, 0.09, 0.09, [0.85, 0.75, 0.2, 1.0]),
        (0.25, 1.2, 0.1, 0.13, [0.6, 0.75, 0.85, 1.0]),
    ] {
        it.block(at(x, y, -0.351), at(wide, high, 0.002), tone);
        lying(
            it,
            at(x, y + high * 0.4, -0.352),
            &[(0.0, 0.012), (0.006, 0.01)],
            8,
            [0.6, 0.05, 0.05, 1.0],
        );
    }
    it.ball(at(0.12, 1.42, -0.3525), at(0.09, 0.07, 0.002), 8, &|_| {
        [0.2, 0.5, 0.2, 1.0]
    });
    it.block(at(0.0, 0.03, -0.3), at(0.7, 0.05, 0.04), RUBBER);
}

pub(crate) fn washing_machine(it: &mut Solid, color: Color) {
    it.bevelled(at(0.0, 0.43, 0.0), at(0.6, 0.84, 0.58), 0.012, color);
    it.block(
        at(0.0, 0.785, -0.292),
        at(0.58, 0.1, 0.008),
        shade(color, 0.85),
    );
    let door = at(0.0, 0.42, -0.288);
    lying(
        it,
        door,
        &[(0.0, 0.2), (0.025, 0.19), (0.03, 0.16), (0.012, 0.145)],
        24,
        STEEL,
    );
    lying(
        it,
        door,
        &[(0.0, 0.148), (0.018, 0.13), (0.028, 0.06)],
        20,
        [0.06, 0.1, 0.14, 1.0],
    );
    it.ball(at(0.04, 0.37, -0.306), at(0.15, 0.08, 0.02), 8, &|_| {
        [0.5, 0.16, 0.2, 1.0]
    });
    lying(
        it,
        at(0.06, 0.785, -0.295),
        &[(0.0, 0.032), (0.022, 0.028)],
        14,
        STEEL,
    );
    it.block(at(-0.19, 0.785, -0.297), at(0.15, 0.06, 0.006), WHITE);
    it.block(
        at(0.19, 0.785, -0.297),
        at(0.11, 0.04, 0.004),
        [0.08, 0.3, 0.42, 1.0],
    );
    it.block(
        at(0.0, 0.06, -0.291),
        at(0.56, 0.08, 0.004),
        shade(color, 0.85),
    );
    // Powder and a basket with washing on top.
    it.bevelled(
        at(-0.2, 0.96, 0.1),
        at(0.14, 0.22, 0.09),
        0.005,
        [0.08, 0.2, 0.5, 1.0],
    );
    it.turned(
        (at(0.1, 0.85, 0.02), Vec3::Y),
        &[(0.0, 0.13), (0.17, 0.18), (0.18, 0.185)],
        14,
        [0.55, 0.4, 0.22, 1.0],
    );
    for (x, z, tone) in [
        (0.04, 0.0, WHITE),
        (0.15, 0.05, [0.2, 0.35, 0.5, 1.0]),
        (0.12, -0.05, [0.6, 0.3, 0.3, 1.0]),
    ] {
        it.ball(at(x, 1.02, z), at(0.18, 0.1, 0.16), 8, &|_| tone);
    }
}

pub(crate) fn floor_lamp(it: &mut Solid, color: Color) {
    lathe(
        it,
        &[(0.0, 0.15), (0.02, 0.14), (0.03, 0.02), (1.35, 0.012)],
        14,
        RUBBER,
    );
    it.turned(
        (at(0.0, 1.27, 0.0), Vec3::Y),
        &[(0.0, 0.2), (0.28, 0.14), (0.28, 0.135), (0.01, 0.19)],
        20,
        color,
    );
    it.ball(at(0.0, 1.36, 0.0), Vec3::ONE * 0.09, 8, &|_| GLOW);
    it.bar(at(0.09, 1.28, 0.0), at(0.09, 1.12, 0.0), 0.002, 4, BRASS);
    it.ball(at(0.09, 1.11, 0.0), Vec3::ONE * 0.018, 6, &|_| BRASS);
}

pub(crate) fn arc_lamp(it: &mut Solid, color: Color) {
    it.turned(
        (at(0.32, 0.0, 0.0), Vec3::Y),
        &[(0.0, 0.16), (0.05, 0.16), (0.055, 0.15)],
        18,
        WHITE,
    );
    let bow: Vec<Vec3> = (0..13_u8)
        .map(|step| {
            let (sin, cos) = (TAU * 0.36 * f32::from(step) / 12.0).sin_cos();
            at(-0.06 + 0.38 * cos, 0.05 + 1.72 * sin, 0.0)
        })
        .collect();
    it.pipe(&bow, 0.011, 7, STEEL);
    let end = bow.last().copied().unwrap_or(Vec3::ZERO);
    it.turned(
        (end, -Vec3::Y),
        &[
            (-0.01, 0.02),
            (0.02, 0.05),
            (0.1, 0.14),
            (0.13, 0.15),
            (0.13, 0.142),
            (0.1, 0.13),
        ],
        18,
        color,
    );
    it.ball(end - Vec3::Y * 0.1, Vec3::ONE * 0.08, 8, &|_| GLOW);
}

/// A rug with a border and a pattern, thin enough to walk over.
pub(crate) fn rug(it: &mut Solid, color: Color) {
    it.bevelled(
        at(0.0, 0.006, 0.0),
        at(2.0, 0.012, 1.4),
        0.004,
        shade(color, 0.5),
    );
    it.block(at(0.0, 0.0125, 0.0), at(1.84, 0.002, 1.24), LINEN);
    it.block(at(0.0, 0.0135, 0.0), at(1.76, 0.002, 1.16), color);
    for diamond in 0..5_u8 {
        let x = -0.68 + 0.34 * f32::from(diamond);
        it.placed(
            at(x, 0.0145, 0.0),
            Quat::from_axis_angle(Vec3::Y, TAU / 8.0),
            |it| {
                it.block(Vec3::ZERO, at(0.23, 0.002, 0.23), LINEN);
                it.block(
                    at(0.0, 0.001, 0.0),
                    at(0.15, 0.002, 0.15),
                    shade(color, 0.4),
                );
            },
        );
        for z in [-0.42, 0.42] {
            it.block(at(x, 0.0145, z), at(0.2, 0.002, 0.05), shade(color, 1.7));
        }
    }
    for end in [-1.0_f32, 1.0] {
        for thread in 0..24_u8 {
            it.block(
                at(end * 1.02, 0.003, -0.68 + 0.059 * f32::from(thread)),
                at(0.05, 0.005, 0.02),
                LINEN,
            );
        }
    }
}

pub(crate) fn round_rug(it: &mut Solid, color: Color) {
    for (ring, radius) in [0.9, 0.78, 0.66, 0.5, 0.36, 0.18].into_iter().enumerate() {
        let tone = [
            shade(color, 0.6),
            LINEN,
            color,
            shade(color, 1.6),
            LINEN,
            color,
        ][ring % 6];
        lathe(
            it,
            &[
                (0.0, radius),
                (0.009 + 0.0012 * ring as f32, radius - 0.004),
            ],
            28,
            tone,
        );
    }
}

/// A hearth of brick with a fire laid and a shelf over it.
pub(crate) fn fireplace(it: &mut Solid, color: Color) {
    for x in [-0.52, 0.52] {
        it.bevelled(at(x, 0.5, 0.03), at(0.32, 1.0, 0.3), 0.01, color);
        it.bevelled(at(x, 0.06, 0.015), at(0.36, 0.12, 0.35), 0.01, color);
    }
    it.bevelled(at(0.0, 0.9, 0.03), at(0.8, 0.28, 0.3), 0.01, color);
    it.bevelled(
        at(0.0, 1.08, 0.0),
        at(1.5, 0.07, 0.38),
        0.014,
        shade(color, 1.1),
    );
    it.block(
        at(0.0, 0.4, 0.16),
        at(0.74, 0.8, 0.04),
        [0.02, 0.016, 0.014, 1.0],
    );
    it.block(
        at(0.0, 0.015, -0.02),
        at(0.74, 0.03, 0.38),
        [0.12, 0.05, 0.035, 1.0],
    );
    for bar in 0..6_u8 {
        it.bar(
            at(-0.2 + 0.08 * f32::from(bar), 0.1, -0.06),
            at(-0.2 + 0.08 * f32::from(bar), 0.1, 0.12),
            0.008,
            5,
            IRON,
        );
    }
    for (x, y, turn) in [(0.0, 0.14, 0.0), (0.03, 0.2, 0.5), (-0.03, 0.25, -0.4)] {
        it.placed(at(x, y, 0.03), Quat::from_axis_angle(Vec3::Y, turn), |it| {
            it.bar(at(-0.18, 0.0, 0.0), at(0.18, 0.0, 0.0), 0.038, 8, WALNUT);
        });
    }
    for (x, high, tone) in [
        (-0.08, 0.2, [1.0, 0.42, 0.05, 1.0]),
        (0.07, 0.24, [1.0, 0.55, 0.1, 1.0]),
        (0.0, 0.3, [1.0, 0.75, 0.25, 1.0]),
    ] {
        it.turned(
            (at(x, 0.2, 0.0), Vec3::Y),
            &[(0.0, 0.02), (high * 0.3, 0.045), (high, 0.002)],
            7,
            tone,
        );
    }
    it.placed(at(0.0, 1.115, 0.04), Quat::IDENTITY, |it| {
        it.turned(
            (at(-0.5, 0.0, 0.0), Vec3::Y),
            &[
                (0.0, 0.04),
                (0.02, 0.012),
                (0.12, 0.012),
                (0.13, 0.03),
                (0.14, 0.014),
                (0.3, 0.012),
            ],
            8,
            BRASS,
        );
        it.turned(
            (at(0.5, 0.0, 0.0), Vec3::Y),
            &[
                (0.0, 0.04),
                (0.02, 0.012),
                (0.12, 0.012),
                (0.13, 0.03),
                (0.14, 0.014),
                (0.3, 0.012),
            ],
            8,
            BRASS,
        );
        it.bevelled(at(0.0, 0.1, 0.0), at(0.24, 0.2, 0.1), 0.02, WALNUT);
        lying(
            it,
            at(0.0, 0.11, -0.048),
            &[(0.0, 0.07), (0.006, 0.066)],
            16,
            WHITE,
        );
        it.block(at(0.0, 0.13, -0.056), at(0.005, 0.045, 0.002), RUBBER);
        it.block(at(0.015, 0.11, -0.056), at(0.034, 0.005, 0.002), RUBBER);
    });
}

/// A picture that hangs at the height of eyes, of the sort `which` of three.
pub(crate) fn picture(it: &mut Solid, color: Color, which: u8) {
    let (wide, high) = [(0.9, 0.6), (0.5, 0.66), (0.7, 0.7)][usize::from(which % 3)];
    let middle = at(0.0, 1.55, 0.0);
    it.bevelled(
        middle,
        at(wide, high, 0.03),
        0.008,
        if which == 2 { WHITE } else { WALNUT },
    );
    it.block(
        middle - Vec3::Z * 0.0155,
        at(wide - 0.07, high - 0.07, 0.003),
        WHITE,
    );
    let (w, h) = (wide - 0.17, high - 0.17);
    let layer = |number: u8| middle - Vec3::Z * (0.0177 + 0.0013 * f32::from(number));
    match which {
        0 => {
            // A pier, the sea and the sun going down behind.
            it.block(layer(0), at(w, h, 0.002), shade(color, 1.6));
            it.block(
                layer(1) - Vec3::Y * h * 0.27,
                at(w, h * 0.46, 0.002),
                shade(color, 0.5),
            );
            it.ball(
                layer(1) + at(0.16, 0.02, 0.0),
                at(0.11, 0.11, 0.003),
                14,
                &|_| [0.95, 0.5, 0.12, 1.0],
            );
            it.block(
                layer(3) - at(w * 0.2, h * 0.1, 0.0),
                at(w * 0.6, 0.014, 0.002),
                RUBBER,
            );
            for post in 0..7_u8 {
                it.block(
                    layer(3) + at(-w * 0.47 + 0.07 * f32::from(post), -h * 0.2, 0.0),
                    at(0.008, h * 0.2, 0.002),
                    RUBBER,
                );
            }
        }
        1 => {
            // Somebody's head and shoulders.
            it.block(layer(0), at(w, h, 0.002), color);
            it.ball(
                layer(1) - Vec3::Y * h * 0.42,
                at(w * 0.85, h * 0.5, 0.004),
                14,
                &|way| {
                    if way.y > -0.1 {
                        shade(color, 0.35)
                    } else {
                        color
                    }
                },
            );
            it.block(
                layer(2) - Vec3::Y * h * 0.12,
                at(0.06, 0.1, 0.002),
                [0.4, 0.22, 0.13, 1.0],
            );
            it.ball(
                layer(3) + Vec3::Y * h * 0.1,
                at(0.14, 0.18, 0.003),
                14,
                &|_| [0.5, 0.3, 0.18, 1.0],
            );
            it.ball(
                layer(5) + at(0.0, h * 0.24, 0.0),
                at(0.16, 0.09, 0.004),
                12,
                &|_| [0.05, 0.025, 0.015, 1.0],
            );
        }
        _ => {
            // Shapes laid over one another.
            it.block(layer(0), at(w, h, 0.002), LINEN);
            it.ball(
                layer(1) + at(-0.09, 0.08, 0.0),
                at(0.28, 0.28, 0.003),
                18,
                &|_| color,
            );
            it.block(
                layer(3) + at(0.09, -0.06, 0.0),
                at(0.24, 0.26, 0.002),
                [0.8, 0.52, 0.1, 1.0],
            );
            it.ball(
                layer(5) + at(0.1, 0.1, 0.0),
                at(0.13, 0.13, 0.003),
                14,
                &|_| RUBBER,
            );
            it.placed(
                layer(6) + at(-0.05, -0.1, 0.0),
                Quat::from_axis_angle(Vec3::Z, 0.6),
                |it| {
                    it.block(Vec3::ZERO, at(0.34, 0.012, 0.002), RUBBER);
                },
            );
        }
    }
}

/// A mirror round as a porthole that hangs at the height of eyes.
pub(crate) fn round_mirror(it: &mut Solid, color: Color) {
    let middle = at(0.0, 1.55, 0.015);
    lying(
        it,
        middle,
        &[(0.0, 0.33), (0.024, 0.33), (0.03, 0.31), (0.02, 0.3)],
        30,
        color,
    );
    lying(
        it,
        middle,
        &[(0.0, 0.302), (0.022, 0.302)],
        30,
        [0.45, 0.52, 0.55, 1.0],
    );
}

/// A shelf on a wall at the height of eyes with a few things on it.
pub(crate) fn wall_shelf(it: &mut Solid, color: Color) {
    it.bevelled(at(0.0, 1.4, 0.0), at(0.9, 0.035, 0.22), 0.006, color);
    for x in [-0.34, 0.34] {
        it.pipe(
            &[at(x, 1.38, -0.08), at(x, 1.36, 0.09), at(x, 1.25, 0.1)],
            0.008,
            6,
            IRON,
        );
    }
    it.placed(at(-0.18, 1.4175, 0.02), Quat::IDENTITY, |it| {
        super::shelf::book_row(it, color)
    });
    it.placed(at(0.32, 1.4175, 0.0), Quat::IDENTITY, |it| {
        super::shelf::cactus(it, [0.5, 0.2, 0.1, 1.0])
    });
}

/// A fern in a hanging basket's sort of pot on a stand.
pub(crate) fn fern(it: &mut Solid, color: Color) {
    legs(it, (0.14, 0.14), 0.4, 0.013, WOOD);
    it.turned(
        (at(0.0, 0.3, 0.0), Vec3::Y),
        &[
            (0.0, 0.1),
            (0.03, 0.13),
            (0.24, 0.17),
            (0.25, 0.17),
            (0.25, 0.15),
            (0.22, 0.15),
        ],
        16,
        color,
    );
    it.turned(
        (at(0.0, 0.5, 0.0), Vec3::Y),
        &[(0.0, 0.15), (0.02, 0.15)],
        14,
        EARTH,
    );
    for frond in 0..18_u8 {
        let turn = TAU * f32::from(frond) * 0.382;
        let (sin, cos) = turn.sin_cos();
        let high = 0.12 + 0.28 * f32::from(frond % 6) / 5.0;
        let out = 0.42 - high * 0.55;
        let places = [
            at(sin * 0.03, 0.52, cos * 0.03),
            at(sin * out * 0.45, 0.54 + high, cos * out * 0.45),
            at(sin * out * 0.85, 0.52 + high * 0.8, cos * out * 0.85),
            at(sin * out, 0.5 + high * 0.35, cos * out),
        ];
        let tone = shade(LEAF, 0.9 + 0.3 * f32::from(frond % 3));
        for (pair, (thin, thick)) in
            places
                .windows(2)
                .zip([(0.006, 0.04), (0.04, 0.03), (0.03, 0.002)])
        {
            let along = pair[1] - pair[0];
            it.turned(
                (pair[0], along),
                &[(0.0, thin), (along.length(), thick)],
                4,
                tone,
            );
        }
    }
}

/// A plant with broad leaves in a round pot, as tall as a table.
pub(crate) fn broad_plant(it: &mut Solid, color: Color) {
    lathe(
        it,
        &[
            (0.0, 0.12),
            (0.02, 0.15),
            (0.16, 0.18),
            (0.28, 0.15),
            (0.3, 0.16),
            (0.3, 0.14),
            (0.27, 0.14),
        ],
        16,
        color,
    );
    it.turned(
        (at(0.0, 0.25, 0.0), Vec3::Y),
        &[(0.0, 0.14), (0.02, 0.14)],
        14,
        EARTH,
    );
    for stem in 0..9_u8 {
        let (sin, cos) = (TAU * f32::from(stem) * 0.382).sin_cos();
        let high = 0.55 + 0.055 * f32::from(stem);
        let out = 0.33 - 0.024 * f32::from(stem);
        let tip = at(sin * out, high, cos * out);
        it.pipe(
            &[
                at(0.0, 0.26, 0.0),
                at(sin * out * 0.35, high * 0.75, cos * out * 0.35),
                tip,
            ],
            0.007,
            5,
            shade(LEAF, 1.5),
        );
        it.placed(tip, Quat::from_axis_angle(Vec3::Y, sin.atan2(cos)), |it| {
            it.placed(
                at(0.0, 0.0, 0.05),
                Quat::from_axis_angle(Vec3::X, 0.65),
                |it| {
                    it.ball(Vec3::ZERO, at(0.2, 0.018, 0.27), 8, &|way| {
                        shade(
                            LEAF,
                            if way.x.abs() < 0.12 {
                                2.4
                            } else {
                                1.0 + 0.4 * way.y
                            },
                        )
                    });
                },
            );
        });
    }
}

pub(crate) fn waste_basket(it: &mut Solid, color: Color) {
    lathe(
        it,
        &[
            (0.0, 0.1),
            (0.01, 0.11),
            (0.29, 0.14),
            (0.3, 0.145),
            (0.3, 0.135),
            (0.24, 0.128),
        ],
        16,
        color,
    );
    for (x, z, tone) in [
        (0.03, 0.02, WHITE),
        (-0.05, 0.03, LINEN),
        (0.0, -0.05, WHITE),
    ] {
        it.ball(at(x, 0.27, z), Vec3::ONE * 0.09, 6, &|way| {
            shade(tone, 0.85 + 0.15 * (way.x * 9.0).sin())
        });
    }
}

pub(crate) fn laundry_basket(it: &mut Solid, color: Color) {
    for ring in 0..7_u8 {
        let y = 0.03 + 0.07 * f32::from(ring);
        let wide = 0.19 + 0.006 * f32::from(ring);
        it.hoop(
            &round(at(0.0, y, 0.0), Vec3::Y, (wide * 0.8, wide), 18),
            0.036,
            5,
            shade(color, 0.85 + 0.15 * f32::from(ring % 2)),
        );
    }
    it.bar(
        at(0.0, 0.0, 0.0),
        at(0.0, 0.42, 0.0),
        0.15,
        14,
        shade(color, 0.4),
    );
    for (x, z, tone) in [
        (-0.06, 0.05, WHITE),
        (0.07, 0.0, [0.12, 0.2, 0.36, 1.0]),
        (-0.02, -0.07, [0.55, 0.16, 0.16, 1.0]),
    ] {
        it.ball(at(x, 0.47, z), at(0.2, 0.14, 0.18), 9, &|_| tone);
    }
}

/// A bed for a dog with a bone in it.
pub(crate) fn dog_bed(it: &mut Solid, color: Color) {
    it.hoop(
        &round(at(0.0, 0.09, 0.0), Vec3::Y, (0.26, 0.34), 20),
        0.085,
        8,
        color,
    );
    it.ball(at(0.0, 0.06, 0.0), at(0.6, 0.1, 0.44), 14, &|_| LINEN);
    it.placed(
        at(0.08, 0.125, 0.02),
        Quat::from_axis_angle(Vec3::Y, 0.5),
        |it| {
            it.bar(at(-0.06, 0.0, 0.0), at(0.06, 0.0, 0.0), 0.012, 7, WHITE);
            for (x, z) in [
                (-0.065, -0.013),
                (-0.065, 0.013),
                (0.065, -0.013),
                (0.065, 0.013),
            ] {
                it.ball(at(x, 0.0, z), Vec3::ONE * 0.034, 7, &|_| WHITE);
            }
        },
    );
}
