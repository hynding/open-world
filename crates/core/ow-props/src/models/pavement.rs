//! More of what stands on pavements: other makes of benches and bins, boxes, signs and what cafes
//! put out. Each stands on the ground at zero, its front away from the hand.

use super::{IRON, RUBBER, STEEL, WHITE, WOOD, at, lathe, lying};
use crate::solid::{Color, Solid, round, shade};
use ow_math::{Quat, Vec3};
use std::f32::consts::TAU;

const STONE: Color = [0.42, 0.4, 0.36, 1.0];
const LEAF: Color = [0.06, 0.2, 0.05, 1.0];
const EARTH: Color = [0.06, 0.035, 0.02, 1.0];
const BRASS: Color = [0.62, 0.42, 0.12, 1.0];
const RED: Color = [0.55, 0.02, 0.02, 1.0];

/// A bench bent from bands of steel.
pub(crate) fn steel_bench(it: &mut Solid, color: Color) {
    for x in [-0.8, 0.8] {
        it.pipe(
            &[
                at(x, 0.0, -0.2),
                at(x, 0.42, -0.23),
                at(x, 0.66, -0.2),
                at(x, 0.66, 0.12),
                at(x, 0.42, 0.12),
            ],
            0.02,
            7,
            color,
        );
        it.pipe(
            &[at(x, 0.0, 0.2), at(x, 0.42, 0.12), at(x, 0.84, 0.24)],
            0.02,
            7,
            color,
        );
    }
    let across: Vec<(f32, f32)> = vec![
        (0.42, -0.24),
        (0.44, -0.12),
        (0.43, 0.0),
        (0.43, 0.1),
        (0.52, 0.16),
        (0.68, 0.205),
        (0.84, 0.25),
    ];
    for band in 0..17_u8 {
        let x = -0.72 + 0.09 * f32::from(band);
        for pair in across.windows(2) {
            let (from, to) = (at(x, pair[0].0, pair[0].1), at(x, pair[1].0, pair[1].1));
            it.turned(
                (from, to - from),
                &[(0.0, 0.02), ((to - from).length(), 0.02)],
                4,
                color,
            );
        }
    }
    for (y, z) in [(0.42, -0.24), (0.84, 0.25)] {
        it.bar(at(-0.82, y, z), at(0.82, y, z), 0.022, 7, color);
    }
}

/// A bench of stone with a seat of wood and no back.
pub(crate) fn stone_bench(it: &mut Solid, color: Color) {
    for x in [-0.58, 0.58] {
        it.bevelled(at(x, 0.2, 0.0), at(0.3, 0.4, 0.46), 0.025, STONE);
    }
    it.block(at(0.0, 0.36, 0.0), at(1.1, 0.06, 0.3), IRON);
    for slat in 0..6_u8 {
        let z = -0.225 + 0.09 * f32::from(slat);
        it.bevelled(
            at(0.0, 0.43, z),
            at(1.7, 0.05, 0.075),
            0.008,
            shade(color, 0.9 + 0.08 * f32::from(slat % 3)),
        );
    }
}

/// A round bin with a dome and a flap.
pub(crate) fn dome_bin(it: &mut Solid, color: Color) {
    lathe(
        it,
        &[
            (0.0, 0.25),
            (0.05, 0.26),
            (0.68, 0.26),
            (0.7, 0.27),
            (0.73, 0.27),
            (0.75, 0.25),
            (0.86, 0.21),
            (0.93, 0.12),
            (0.95, 0.03),
        ],
        20,
        color,
    );
    for low in [0.1, 0.6] {
        lathe(
            it,
            &[(low, 0.264), (low + 0.03, 0.264)],
            20,
            shade(color, 1.8),
        );
    }
    it.placed(
        at(0.0, 0.81, -0.222),
        Quat::from_axis_angle(Vec3::X, -0.4),
        |it| {
            it.bevelled(Vec3::ZERO, at(0.26, 0.11, 0.03), 0.01, RUBBER);
            it.bevelled(at(0.0, -0.01, -0.016), at(0.22, 0.08, 0.008), 0.003, STEEL);
        },
    );
    it.ball(at(0.0, 0.4, -0.26), at(0.16, 0.16, 0.014), 12, &|_| WHITE);
    it.ball(at(0.0, 0.4, -0.266), at(0.09, 0.09, 0.008), 10, &|_| color);
}

/// Two bins side by side, one of them for bottles and paper.
pub(crate) fn twin_bin(it: &mut Solid, color: Color) {
    for (x, tone) in [(-0.26, color), (0.26, [0.03, 0.12, 0.42, 1.0])] {
        it.bevelled(at(x, 0.49, 0.0), at(0.5, 0.98, 0.48), 0.02, IRON);
        it.bevelled(at(x, 0.42, -0.243), at(0.42, 0.6, 0.012), 0.005, tone);
        it.bevelled(at(x, 1.03, 0.0), at(0.52, 0.12, 0.5), 0.03, tone);
        it.block(at(x, 0.84, -0.243), at(0.34, 0.14, 0.006), RUBBER);
        it.block(at(x, 0.42, -0.2505), at(0.2, 0.2, 0.003), WHITE);
    }
    // Three arrows that follow each other round, and a bag.
    for arrow in 0..3_u8 {
        it.placed(
            at(0.26, 0.42, -0.2525),
            Quat::from_axis_angle(Vec3::Z, TAU * f32::from(arrow) / 3.0),
            |it| {
                it.block(
                    at(0.0, 0.05, 0.0),
                    at(0.07, 0.022, 0.002),
                    [0.03, 0.12, 0.42, 1.0],
                );
            },
        );
    }
    it.ball(at(-0.26, 0.42, -0.2525), at(0.1, 0.13, 0.004), 8, &|_| {
        RUBBER
    });
}

/// Boxes that sell newspapers, side by side on a stand.
pub(crate) fn news_boxes(it: &mut Solid, color: Color) {
    it.bar(at(-0.6, 0.06, 0.0), at(0.6, 0.06, 0.0), 0.03, 6, IRON);
    for (number, (x, tone)) in [
        (-0.42, color),
        (0.0, [0.04, 0.14, 0.44, 1.0]),
        (0.42, [0.7, 0.45, 0.03, 1.0]),
    ]
    .into_iter()
    .enumerate()
    {
        it.bevelled(at(x, 0.03, 0.0), at(0.34, 0.06, 0.36), 0.01, IRON);
        it.bar(at(x, 0.05, 0.02), at(x, 0.5, 0.02), 0.045, 8, tone);
        it.bevelled(at(x, 0.72, 0.0), at(0.4, 0.5, 0.4), 0.016, tone);
        it.placed(
            at(x, 1.03, 0.02),
            Quat::from_axis_angle(Vec3::X, 0.12),
            |it| {
                it.bevelled(Vec3::ZERO, at(0.4, 0.16, 0.34), 0.014, tone);
                it.block(at(0.0, 0.01, -0.172), at(0.2, 0.05, 0.004), WHITE);
            },
        );
        it.block(at(x, 0.74, -0.201), at(0.32, 0.36, 0.006), RUBBER);
        it.block(
            at(x, 0.74, -0.205),
            at(0.27, 0.31, 0.003),
            [0.7, 0.68, 0.6, 1.0],
        );
        it.block(at(x, 0.86, -0.2075), at(0.23, 0.035, 0.002), RUBBER);
        it.block(
            at(x + 0.05, 0.75, -0.2075),
            at(0.12, 0.13, 0.002),
            [STEEL, shade(tone, 0.6), IRON][number],
        );
        for line in 0..5_u8 {
            it.block(
                at(x - 0.075, 0.8 - 0.026 * f32::from(line), -0.2075),
                at(0.08, 0.009, 0.002),
                IRON,
            );
        }
        it.bar(
            at(x - 0.1, 0.945, -0.215),
            at(x + 0.1, 0.945, -0.215),
            0.009,
            6,
            STEEL,
        );
    }
}

/// A cabinet for whatever runs under a street.
pub(crate) fn utility_box(it: &mut Solid, color: Color) {
    it.bevelled(at(0.0, 0.05, 0.0), at(1.04, 0.1, 0.5), 0.012, STONE);
    it.bevelled(at(0.0, 0.67, 0.0), at(0.96, 1.16, 0.42), 0.012, color);
    it.bevelled(
        at(0.0, 1.265, 0.0),
        at(1.02, 0.05, 0.48),
        0.012,
        shade(color, 0.85),
    );
    for x in [-0.235, 0.235] {
        it.bevelled(
            at(x, 0.67, -0.212),
            at(0.45, 1.06, 0.012),
            0.004,
            shade(color, 1.12),
        );
        for slot in 0..5_u8 {
            it.block(
                at(x, 0.28 + 0.035 * f32::from(slot), -0.2195),
                at(0.26, 0.014, 0.004),
                shade(color, 0.3),
            );
        }
        for y in [0.3, 1.05] {
            it.bar(
                at(x * 1.92, y - 0.03, -0.216),
                at(x * 1.92, y + 0.03, -0.216),
                0.01,
                6,
                STEEL,
            );
        }
    }
    it.bevelled(at(0.045, 0.72, -0.226), at(0.026, 0.13, 0.02), 0.005, STEEL);
    lying(
        it,
        at(-0.24, 0.95, -0.216),
        &[(0.0, 0.075), (0.004, 0.075)],
        3,
        [0.8, 0.55, 0.03, 1.0],
    );
    it.block(at(-0.24, 0.94, -0.2215), at(0.012, 0.05, 0.002), RUBBER);
    for (x, y, tone) in [(0.26, 0.9, RED), (0.32, 0.84, WHITE)] {
        it.block(at(x, y, -0.2195), at(0.08, 0.06, 0.003), tone);
    }
}

/// A clock on a pillar with a face on both sides.
pub(crate) fn street_clock(it: &mut Solid, color: Color) {
    lathe(
        it,
        &[
            (0.0, 0.24),
            (0.12, 0.23),
            (0.16, 0.16),
            (0.5, 0.13),
            (0.55, 0.15),
            (0.6, 0.08),
            (2.5, 0.06),
            (2.55, 0.1),
            (2.62, 0.09),
            (2.7, 0.05),
        ],
        14,
        color,
    );
    let middle = at(0.0, 3.08, 0.0);
    lying(
        it,
        middle + Vec3::Z * 0.13,
        &[(0.0, 0.36), (0.02, 0.4), (0.24, 0.4), (0.26, 0.36)],
        28,
        color,
    );
    lying(
        it,
        middle + Vec3::Z * 0.136,
        &[(0.0, 0.345), (0.272, 0.345)],
        28,
        [0.85, 0.82, 0.7, 1.0],
    );
    for side in [-1.0_f32, 1.0] {
        let turn = if side < 0.0 { 0.0 } else { TAU * 0.5 };
        it.placed(middle, Quat::from_axis_angle(Vec3::Y, turn), |it| {
            for hour in 0..12_u8 {
                it.placed(
                    at(0.0, 0.0, -0.1375),
                    Quat::from_axis_angle(Vec3::Z, TAU * f32::from(hour) / 12.0),
                    |it| {
                        it.block(at(0.0, 0.3, 0.0), at(0.016, 0.055, 0.003), RUBBER);
                    },
                );
            }
            for (turn, long, wide) in [(0.4, 0.29, 0.016), (-1.2, 0.19, 0.026)] {
                it.placed(
                    at(0.0, 0.0, -0.141),
                    Quat::from_axis_angle(Vec3::Z, turn),
                    |it| {
                        it.block(at(0.0, long * 0.42, 0.0), at(wide, long, 0.004), RUBBER);
                    },
                );
            }
        });
    }
    it.turned(
        (at(0.0, 3.47, 0.0), Vec3::Y),
        &[(0.0, 0.1), (0.04, 0.05), (0.08, 0.06), (0.16, 0.004)],
        10,
        BRASS,
    );
}

/// A board folded open before a shop with what it has today.
pub(crate) fn pavement_sign(it: &mut Solid, color: Color) {
    for side in [-1.0_f32, 1.0] {
        it.placed(
            at(0.0, 0.48, side * 0.17),
            Quat::from_axis_angle(Vec3::X, -side * 0.3),
            |it| {
                it.bevelled(Vec3::ZERO, at(0.6, 1.0, 0.025), 0.006, color);
                it.block(
                    at(0.0, 0.03, side * 0.0135),
                    at(0.5, 0.82, 0.003),
                    [0.025, 0.03, 0.03, 1.0],
                );
                it.block(
                    at(0.0, 0.36, side * 0.0155),
                    at(0.36, 0.06, 0.002),
                    [0.8, 0.55, 0.08, 1.0],
                );
                for (line, wide) in [0.4, 0.3, 0.36].into_iter().enumerate() {
                    it.block(
                        at(0.0, 0.24 - 0.07 * line as f32, side * 0.0155),
                        at(wide, 0.024, 0.002),
                        WHITE,
                    );
                }
                // A cup with steam over it.
                it.block(at(0.0, -0.2, side * 0.0155), at(0.15, 0.1, 0.002), WHITE);
                it.hoop(
                    &round(at(0.095, -0.19, side * 0.0155), Vec3::Z, (0.03, 0.032), 10),
                    0.005,
                    4,
                    WHITE,
                );
                for x in [-0.03, 0.03] {
                    it.bar(
                        at(x, -0.13, side * 0.0155),
                        at(x + 0.015, -0.06, side * 0.0155),
                        0.005,
                        4,
                        WHITE,
                    );
                }
            },
        );
    }
}

/// A round tub of stone with a small tree and flowers.
pub(crate) fn round_planter(it: &mut Solid, color: Color) {
    lathe(
        it,
        &[
            (0.0, 0.32),
            (0.04, 0.35),
            (0.5, 0.45),
            (0.52, 0.48),
            (0.58, 0.48),
            (0.58, 0.41),
            (0.5, 0.4),
        ],
        20,
        STONE,
    );
    it.turned(
        (at(0.0, 0.46, 0.0), Vec3::Y),
        &[(0.0, 0.41), (0.07, 0.4)],
        18,
        EARTH,
    );
    it.turned(
        (at(0.0, 0.5, 0.0), Vec3::Y),
        &[(0.0, 0.035), (0.6, 0.026)],
        8,
        [0.12, 0.07, 0.035, 1.0],
    );
    it.ball(at(0.0, 1.35, 0.0), Vec3::ONE * 0.66, 18, &|way| {
        shade(
            LEAF,
            1.0 + 0.45 * (way.x * 17.0).sin() * (way.y * 19.0).sin() + 0.35 * way.y,
        )
    });
    for flower in 0..16_u8 {
        let (sin, cos) = (TAU * f32::from(flower) / 16.0).sin_cos();
        let out = if flower % 2 == 0 { 0.34 } else { 0.25 };
        let tone = if flower % 3 == 0 { WHITE } else { color };
        it.ball(
            at(sin * out, 0.6, cos * out),
            at(0.12, 0.1, 0.12),
            6,
            &|way| if way.y > 0.2 { tone } else { LEAF },
        );
    }
}

/// A trough with flowers in two colours and grass between them.
pub(crate) fn flower_trough(it: &mut Solid, color: Color) {
    it.bevelled(at(0.0, 0.27, 0.0), at(1.8, 0.54, 0.7), 0.03, STONE);
    it.bevelled(
        at(0.0, 0.52, 0.0),
        at(1.8, 0.07, 0.7),
        0.02,
        shade(STONE, 1.15),
    );
    it.block(at(0.0, 0.555, 0.0), at(1.62, 0.02, 0.52), EARTH);
    for plant in 0..27_u8 {
        let (column, row) = (f32::from(plant % 9) - 4.0, f32::from(plant / 9) - 1.0);
        let wander = (f32::from(plant) * 2.7).sin();
        let foot = at(
            column * 0.185 + wander * 0.03,
            0.56,
            row * 0.17 + wander * 0.02,
        );
        let high = 0.2 + 0.1 * (f32::from(plant) * 1.3).cos().abs();
        it.ball(
            foot + Vec3::Y * high * 0.35,
            at(0.19, high * 0.8, 0.17),
            7,
            &|way| shade(LEAF, 1.0 + 0.5 * way.y),
        );
        let tone = [color, WHITE, shade(color, 1.7)][usize::from(plant % 3)];
        for head in 0..2_u8 {
            let (sin, cos) = (f32::from(plant + head * 3) * 1.9).sin_cos();
            it.ball(
                foot + at(sin * 0.05, high * 0.8 + 0.04 * f32::from(head), cos * 0.05),
                at(0.075, 0.05, 0.075),
                6,
                &|way| if way.y > 0.8 { BRASS } else { tone },
            );
        }
    }
    for blade in 0..18_u8 {
        let share = f32::from(blade) / 17.0;
        let (sin, cos) = (f32::from(blade) * 2.1).sin_cos();
        it.turned(
            (
                at(-0.75 + 1.5 * share, 0.56, sin * 0.2),
                at(cos * 0.1, 0.4, sin * 0.1),
            ),
            &[(0.0, 0.01), (0.25, 0.007), (0.41, 0.001)],
            3,
            shade(LEAF, 1.6),
        );
    }
}

/// A table of a cafe with a parasol folded out over it. Its chairs come by themselves.
pub(crate) fn parasol_table(it: &mut Solid, color: Color) {
    lathe(
        it,
        &[
            (0.0, 0.24),
            (0.05, 0.23),
            (0.07, 0.04),
            (0.7, 0.03),
            (0.71, 0.36),
            (0.735, 0.36),
        ],
        20,
        IRON,
    );
    it.bar(at(0.0, 0.7, 0.0), at(0.0, 2.5, 0.0), 0.02, 8, WOOD);
    const SIDES: u8 = 8;
    let rim = |side: u8, out: f32, up: f32| {
        let (sin, cos) = (TAU * f32::from(side) / f32::from(SIDES)).sin_cos();
        at(sin * out, up, cos * out)
    };
    for side in 0..SIDES {
        let tone = if side % 2 == 0 { color } else { WHITE };
        let (a, b) = (rim(side, 1.2, 2.14), rim(side + 1, 1.2, 2.14));
        let top = at(0.0, 2.5, 0.0);
        it.face(&[a, b, top], tone);
        it.face(&[b, a, top - Vec3::Y * 0.02], shade(tone, 0.6));
        let drop = Vec3::Y * 0.14;
        it.face(&[a - drop, b - drop, b, a], tone);
        it.face(&[b - drop, a - drop, a, b], shade(tone, 0.6));
        it.bar(at(0.0, 2.1, 0.0), rim(side, 0.7, 2.27), 0.007, 4, WOOD);
    }
    it.ball(at(0.0, 2.52, 0.0), Vec3::ONE * 0.05, 7, &|_| WOOD);
    for (x, z) in [(-0.17, 0.1), (0.17, -0.1)] {
        it.turned(
            (at(x, 0.735, z), Vec3::Y),
            &[(0.0, 0.06), (0.008, 0.07)],
            12,
            WHITE,
        );
        it.turned(
            (at(x, 0.742, z), Vec3::Y),
            &[(0.0, 0.025), (0.055, 0.036), (0.055, 0.031)],
            10,
            WHITE,
        );
    }
}

/// A chair of a cafe with a woven seat.
pub(crate) fn cafe_chair(it: &mut Solid, color: Color) {
    for x in [-1.0_f32, 1.0] {
        it.pipe(
            &[at(x * 0.2, 0.0, -0.21), at(x * 0.17, 0.44, -0.16)],
            0.012,
            6,
            WOOD,
        );
        it.pipe(
            &[
                at(x * 0.21, 0.0, 0.24),
                at(x * 0.17, 0.44, 0.16),
                at(x * 0.16, 0.74, 0.21),
                at(x * 0.09, 0.87, 0.235),
                at(0.0, 0.89, 0.24),
            ],
            0.012,
            6,
            WOOD,
        );
    }
    it.turned(
        (at(0.0, 0.44, 0.0), Vec3::Y),
        &[(0.0, 0.2), (0.012, 0.215), (0.03, 0.2)],
        18,
        color,
    );
    for band in 0..6_u8 {
        it.block(
            at(-0.15 + 0.06 * f32::from(band), 0.4705, 0.0),
            at(0.022, 0.003, 0.3),
            WHITE,
        );
    }
    it.bevelled(at(0.0, 0.7, 0.21), at(0.29, 0.2, 0.014), 0.005, color);
    for band in 0..4_u8 {
        it.block(
            at(0.0, 0.63 + 0.045 * f32::from(band), 0.202),
            at(0.28, 0.014, 0.003),
            WHITE,
        );
    }
    it.hoop(
        &round(at(0.0, 0.2, 0.0), Vec3::Y, (0.19, 0.17), 14),
        0.007,
        5,
        WOOD,
    );
}

/// A barrier with stripes that shuts off a hole in a road, its lamp on top.
pub(crate) fn road_barrier(it: &mut Solid, color: Color) {
    for x in [-0.85, 0.85] {
        for z in [-1.0_f32, 1.0] {
            it.bar(at(x, 0.0, z * 0.28), at(x, 1.0, 0.0), 0.022, 6, WHITE);
        }
        it.bar(at(x, 0.24, -0.21), at(x, 0.24, 0.21), 0.014, 5, WHITE);
    }
    for (y, z) in [(0.88, -0.05), (0.55, -0.14)] {
        it.bevelled(at(0.0, y, z), at(2.0, 0.2, 0.025), 0.005, WHITE);
        for stripe in 0..7_u8 {
            let x = -0.86 + 0.285 * f32::from(stripe);
            let slant = [
                at(x - 0.1, y - 0.098, z - 0.0135),
                at(x - 0.0, y + 0.098, z - 0.0135),
                at(x + 0.13, y + 0.098, z - 0.0135),
                at(x + 0.03, y - 0.098, z - 0.0135),
            ];
            it.face_from(at(x, y, z), &slant, color);
        }
    }
    it.bevelled(at(0.0, 1.02, -0.05), at(0.1, 0.07, 0.06), 0.01, IRON);
    lying(
        it,
        at(0.0, 1.14, -0.02),
        &[(0.0, 0.07), (0.02, 0.085), (0.04, 0.085), (0.06, 0.07)],
        14,
        [1.0, 0.5, 0.05, 1.0],
    );
}

/// A container for rubble and rubbish.
pub(crate) fn dumpster(it: &mut Solid, color: Color) {
    it.bevelled(at(0.0, 0.66, 0.0), at(1.8, 0.96, 1.1), 0.02, color);
    for x in [-0.6, -0.2, 0.2, 0.6] {
        for z in [-0.56, 0.56] {
            it.bevelled(
                at(x, 0.62, z),
                at(0.07, 0.84, 0.05),
                0.008,
                shade(color, 0.8),
            );
        }
    }
    for x in [-0.46, 0.46] {
        it.placed(
            at(x, 1.21, 0.0),
            Quat::from_axis_angle(Vec3::X, 0.1),
            |it| {
                it.bevelled(Vec3::ZERO, at(0.88, 0.05, 1.14), 0.014, RUBBER);
                it.bevelled(
                    at(0.0, 0.03, 0.0),
                    at(0.7, 0.03, 0.9),
                    0.012,
                    shade(RUBBER, 1.7),
                );
            },
        );
    }
    for x in [-0.94, 0.94] {
        it.bevelled(
            at(x, 0.85, 0.0),
            at(0.1, 0.12, 0.9),
            0.012,
            shade(color, 0.7),
        );
    }
    for (x, z) in [(-0.72, -0.4), (0.72, -0.4), (-0.72, 0.4), (0.72, 0.4)] {
        it.bar(
            at(x - 0.03, 0.09, z),
            at(x + 0.03, 0.09, z),
            0.09,
            10,
            RUBBER,
        );
        it.block(at(x, 0.16, z), at(0.1, 0.06, 0.12), STEEL);
    }
    it.block(at(0.0, 0.85, -0.553), at(0.34, 0.14, 0.004), WHITE);
}

/// A small house for books that anybody may take, on a post.
pub(crate) fn book_house(it: &mut Solid, color: Color) {
    it.bevelled(at(0.0, 0.5, 0.0), at(0.1, 1.0, 0.1), 0.01, WOOD);
    it.bevelled(at(0.0, 1.0, 0.0), at(0.56, 0.03, 0.42), 0.006, WHITE);
    it.block(at(0.0, 1.25, 0.18), at(0.5, 0.48, 0.02), color);
    for x in [-0.24, 0.24] {
        it.block(at(x, 1.25, 0.0), at(0.02, 0.48, 0.37), color);
    }
    it.block(at(0.0, 1.24, 0.0), at(0.47, 0.014, 0.35), WOOD);
    let tones = [
        RED,
        [0.04, 0.12, 0.36, 1.0],
        [0.6, 0.42, 0.06, 1.0],
        [0.05, 0.24, 0.1, 1.0],
        WHITE,
    ];
    for book in 0..22_u8 {
        let (column, row) = (f32::from(book % 11), f32::from(book / 11));
        let high = 0.15 + 0.018 * f32::from(book * 7 % 4);
        it.block(
            at(
                -0.19 + 0.037 * column,
                1.016 + 0.232 * row + high * 0.5,
                0.02,
            ),
            at(0.031, high, 0.14),
            tones[usize::from(book * 3 % 5)],
        );
    }
    for x in [-0.235, 0.235] {
        it.block(at(x, 1.25, -0.185), at(0.03, 0.47, 0.016), WHITE);
    }
    for y in [1.025, 1.475] {
        it.block(at(0.0, y, -0.185), at(0.47, 0.03, 0.016), WHITE);
    }
    it.ball(at(-0.2, 1.25, -0.2), Vec3::ONE * 0.024, 6, &|_| BRASS);
    // A gable at its front and back and two boards for a roof.
    for z in [-0.18, 0.18] {
        it.placed(at(0.0, 1.49, z), Quat::IDENTITY, |it| {
            it.plate(
                Vec3::ZERO,
                &[(-0.25, 0.0), (0.25, 0.0), (0.0, 0.17)],
                0.02,
                (color, color),
            );
        });
    }
    for side in [-1.0_f32, 1.0] {
        it.placed(
            at(side * 0.148, 1.585, 0.0),
            Quat::from_axis_angle(Vec3::Z, -side * 0.6),
            |it| {
                it.bevelled(Vec3::ZERO, at(0.37, 0.025, 0.46), 0.006, shade(color, 0.4));
            },
        );
    }
}
