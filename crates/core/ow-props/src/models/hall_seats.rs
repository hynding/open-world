//! What people sit on in halls.

use super::bits::{BLUE, BRASS, CREAM, DARK, GREEN, RED, each, screen, two_sided, upright};
use super::fits::{boxes, cans, pegs, plain, rings, rods};
use super::{IRON, STEEL, WHITE, WOOD, at};
use crate::glow::{LAMPSHADE, SCREEN};
use crate::solid::{Color, Solid, shade};
use ow_math::Vec3;
use std::f32::consts::{PI, TAU};

/// Three seats joined on one beam.
pub(crate) fn row_of_joined_seats(it: &mut Solid, color: Color) {
    boxes(it, STEEL, &[[0.0, 0.3, 0.06, 1.7, 0.06, 0.08]]);
    boxes(
        it,
        STEEL,
        &[
            [0.7, 0.0, 0.06, 0.05, 0.3, 0.05],
            [-0.7, 0.0, 0.06, 0.05, 0.3, 0.05],
            [0.7, 0.0, 0.0, 0.05, 0.04, 0.56],
            [-0.7, 0.0, 0.0, 0.05, 0.04, 0.56],
        ],
    );
    for (x, _, _) in each(3, 1) {
        let x = x * 0.57;
        it.bevelled(at(x, 0.42, -0.02), at(0.5, 0.06, 0.46), 0.025, color);
        it.placed(
            at(x, 0.68, 0.24),
            ow_math::Quat::from_axis_angle(Vec3::X, 0.16),
            |it| {
                it.bevelled(Vec3::ZERO, at(0.5, 0.48, 0.05), 0.02, color);
            },
        );
    }
    for x in [-0.84_f32, -0.285, 0.285, 0.84] {
        boxes(
            it,
            STEEL,
            &[
                [x, 0.36, 0.0, 0.03, 0.28, 0.04],
                [x, 0.62, -0.02, 0.045, 0.025, 0.34],
            ],
        );
    }
}

/// A long buttoned bench of leather.
pub(crate) fn buttoned_bench(it: &mut Solid, color: Color) {
    it.bevelled(at(0.0, 0.38, 0.0), at(1.7, 0.16, 0.56), 0.05, color);
    for (x, z, _) in each(7, 2) {
        cans(
            it,
            shade(color, 0.5),
            &[[x * 0.23, 0.456, z * 0.22, 0.014, 0.008]],
        );
    }
    for (x, _, _) in each(8, 1) {
        plain(
            it,
            shade(color, 0.7),
            &[[x * 0.23, 0.457, 0.0, 0.008, 0.003, 0.5]],
        );
    }
    boxes(it, WOOD, &[[0.0, 0.24, 0.0, 1.66, 0.07, 0.52]]);
    boxes(
        it,
        BRASS,
        &[
            [0.76, 0.0, 0.2, 0.05, 0.25, 0.05],
            [-0.76, 0.0, 0.2, 0.05, 0.25, 0.05],
            [0.76, 0.0, -0.2, 0.05, 0.25, 0.05],
            [-0.76, 0.0, -0.2, 0.05, 0.25, 0.05],
        ],
    );
}

/// A chair shaped like an egg.
pub(crate) fn chair_like_an_egg(it: &mut Solid, color: Color) {
    it.turned(
        (Vec3::ZERO, Vec3::Y),
        &[(0.0, 0.32), (0.03, 0.3), (0.05, 0.06), (0.24, 0.05)],
        18,
        STEEL,
    );
    for row in 0..7_u8 {
        for column in 0..16_u8 {
            let p = |a: u8, b: u8| {
                let (up, round) = (f32::from(a) / 8.0 * PI, f32::from(b) / 16.0 * TAU);
                at(
                    up.sin() * round.sin() * 0.43,
                    0.76 - up.cos() * 0.53,
                    up.sin() * round.cos() * 0.4,
                )
            };
            let middle = (p(row, column) + p(row + 1, column + 1)) * 0.5;
            if middle.z < -0.1 && middle.y > 0.42 {
                continue;
            }
            let corners = [
                p(row, column),
                p(row, column + 1),
                p(row + 1, column + 1),
                p(row + 1, column),
            ];
            it.face_from(middle * 2.0 - at(0.0, 0.76, 0.0), &corners, RED);
            let out = corners.map(|one| at(0.0, 0.76, 0.0) + (one - at(0.0, 0.76, 0.0)) * 1.05);
            it.face_from(at(0.0, 0.76, 0.0), &out, color);
        }
    }
    it.bevelled(at(0.0, 0.41, -0.03), at(0.52, 0.1, 0.5), 0.045, RED);
}

/// An armchair with its own lamp.
pub(crate) fn chair_with_a_reading_lamp(it: &mut Solid, color: Color) {
    it.bevelled(at(0.0, 0.33, -0.02), at(0.62, 0.24, 0.64), 0.06, color);
    it.bevelled(at(0.0, 0.72, 0.29), at(0.66, 0.76, 0.16), 0.06, color);
    for side in [-1.0_f32, 1.0] {
        it.bevelled(
            at(side * 0.37, 0.42, 0.0),
            at(0.14, 0.42, 0.7),
            0.05,
            shade(color, 0.85),
        );
    }
    boxes(
        it,
        WOOD,
        &[
            [0.32, 0.0, 0.26, 0.06, 0.22, 0.06],
            [-0.32, 0.0, 0.26, 0.06, 0.22, 0.06],
            [0.32, 0.0, -0.26, 0.06, 0.22, 0.06],
            [-0.32, 0.0, -0.26, 0.06, 0.22, 0.06],
        ],
    );
    boxes(it, CREAM, &[[0.1, 0.47, 0.14, 0.3, 0.26, 0.1]]);
    cans(it, IRON, &[[0.62, 0.0, 0.1, 0.14, 0.025]]);
    rods(
        it,
        0.012,
        BRASS,
        &[
            [0.62, 0.02, 0.1, 0.62, 1.45, 0.1],
            [0.62, 1.45, 0.1, 0.42, 1.52, -0.02],
        ],
    );
    upright(
        it,
        at(0.4, 1.36, -0.03),
        &[(0.0, 0.13), (0.14, 0.06)],
        12,
        LAMPSHADE,
    );
}

/// Two high-backed seats with a table.
pub(crate) fn high_backed_pair(it: &mut Solid, color: Color) {
    for side in [-1.0_f32, 1.0] {
        it.bevelled(at(side * 0.66, 0.36, 0.0), at(0.56, 0.16, 0.8), 0.05, color);
        it.bevelled(
            at(side * 0.93, 0.74, 0.0),
            at(0.1, 1.3, 0.86),
            0.03,
            shade(color, 0.8),
        );
        boxes(it, DARK, &[[side * 0.68, 0.0, 0.0, 0.46, 0.28, 0.7]]);
        boxes(
            it,
            shade(DARK, 4.0),
            &[[side * 0.66, 0.28, 0.0, 0.56, 0.02, 0.8]],
        );
    }
    boxes(it, shade(color, 0.8), &[[0.0, 0.1, 0.42, 1.9, 1.29, 0.05]]);
    boxes(it, shade(WOOD, 1.5), &[[0.0, 0.7, 0.06, 0.5, 0.04, 0.66]]);
    cans(it, STEEL, &[[0.0, 0.0, 0.06, 0.03, 0.7]]);
    cans(it, STEEL, &[[0.0, 0.0, 0.06, 0.18, 0.02]]);
    boxes(it, SCREEN, &[[0.0, 1.0, 0.39, 0.6, 0.34, 0.01]]);
}

/// Three beanbags round a low table.
pub(crate) fn beanbags_in_a_ring(it: &mut Solid, color: Color) {
    for (x, z, tone) in [
        (-0.5_f32, 0.1_f32, color),
        (0.5, 0.1, BLUE),
        (0.0, 0.42, GREEN),
    ] {
        it.turned(
            (at(x, 0.0, z), Vec3::Y),
            &[
                (0.0, 0.3),
                (0.12, 0.36),
                (0.3, 0.3),
                (0.38, 0.14),
                (0.4, 0.0),
            ],
            12,
            tone,
        );
        it.ball(
            at(x * 1.1, 0.42, z + 0.14),
            at(0.5, 0.42, 0.28),
            10,
            &|_| shade(tone, 0.9),
        );
    }
    upright(
        it,
        at(0.0, 0.0, -0.28),
        &[(0.0, 0.05), (0.24, 0.05), (0.24, 0.24), (0.27, 0.24)],
        16,
        shade(WOOD, 1.6),
    );
    boxes(it, RED, &[[-0.05, 0.27, -0.28, 0.16, 0.02, 0.12]]);
}

/// A tall carved chair with a red seat.
pub(crate) fn bishops_chair(it: &mut Solid, color: Color) {
    boxes(
        it,
        color,
        &[
            [0.3, 0.0, 0.26, 0.07, 0.44, 0.07],
            [-0.3, 0.0, 0.26, 0.07, 0.44, 0.07],
            [0.3, 0.0, -0.26, 0.07, 0.44, 0.07],
            [-0.3, 0.0, -0.26, 0.07, 0.44, 0.07],
        ],
    );
    boxes(it, color, &[[0.0, 0.36, 0.0, 0.7, 0.07, 0.62]]);
    it.bevelled(at(0.0, 0.47, -0.02), at(0.58, 0.08, 0.52), 0.03, RED);
    boxes(it, color, &[[0.0, 0.5, 0.28, 0.7, 1.0, 0.07]]);
    boxes(it, RED, &[[0.0, 0.62, 0.235, 0.48, 0.7, 0.02]]);
    two_sided(
        it,
        &[
            at(-0.35, 1.5, 0.28),
            at(0.35, 1.5, 0.28),
            at(0.08, 1.9, 0.28),
            at(-0.08, 1.9, 0.28),
        ],
        color,
    );
    boxes(
        it,
        color,
        &[
            [0.32, 1.5, 0.28, 0.07, 0.22, 0.07],
            [-0.32, 1.5, 0.28, 0.07, 0.22, 0.07],
        ],
    );
    boxes(
        it,
        color,
        &[
            [0.33, 0.68, -0.02, 0.07, 0.05, 0.56],
            [-0.33, 0.68, -0.02, 0.07, 0.05, 0.56],
            [0.33, 0.44, -0.26, 0.06, 0.26, 0.06],
            [-0.33, 0.44, -0.26, 0.06, 0.26, 0.06],
        ],
    );
    rings(it, Vec3::Z, (0.1, 0.012), BRASS, &[[0.0, 1.66, 0.26]]);
    boxes(
        it,
        BRASS,
        &[
            [0.0, 1.58, 0.25, 0.02, 0.16, 0.01],
            [0.0, 1.67, 0.25, 0.1, 0.02, 0.01],
        ],
    );
}

/// A bench with towels and bottles.
pub(crate) fn gym_bench_with_towels(it: &mut Solid, color: Color) {
    it.bevelled(at(0.0, 0.42, 0.0), at(1.5, 0.08, 0.36), 0.03, color);
    boxes(
        it,
        STEEL,
        &[
            [0.6, 0.0, 0.0, 0.05, 0.38, 0.05],
            [-0.6, 0.0, 0.0, 0.05, 0.38, 0.05],
            [0.6, 0.0, 0.0, 0.05, 0.04, 0.42],
            [-0.6, 0.0, 0.0, 0.05, 0.04, 0.42],
        ],
    );
    it.bevelled(at(0.58, 0.49, 0.0), at(0.24, 0.07, 0.3), 0.025, WHITE);
    it.bevelled(
        at(0.58, 0.55, 0.0),
        at(0.22, 0.06, 0.28),
        0.025,
        [0.3, 0.55, 0.7, 1.0],
    );
    pegs(it, BLUE, &[[-0.66, 0.46, 0.08, 0.035, 0.2]]);
    pegs(it, RED, &[[-0.64, 0.46, -0.07, 0.035, 0.19]]);
    boxes(it, shade(DARK, 2.0), &[[-0.35, 0.0, 0.0, 0.46, 0.26, 0.24]]);
    rods(
        it,
        0.01,
        DARK,
        &[
            [-0.35, 0.26, -0.06, -0.35, 0.34, 0.0],
            [0.35, 0.26, -0.06, 0.35, 0.34, 0.0],
        ],
    );
}

/// A seat for two who face each other.
pub(crate) fn love_seat_in_velvet(it: &mut Solid, color: Color) {
    for (x, front) in [(-0.38_f32, -1.0_f32), (0.38, 1.0)] {
        it.bevelled(at(x, 0.37, 0.0), at(0.68, 0.16, 0.64), 0.05, color);
        it.bevelled(
            at(x, 0.66, front * -0.3),
            at(0.7, 0.5, 0.1),
            0.04,
            shade(color, 0.8),
        );
        boxes(it, shade(BRASS, 0.8), &[[x, 0.26, 0.0, 0.7, 0.03, 0.64]]);
    }
    it.bevelled(
        at(0.0, 0.62, 0.0),
        at(0.09, 0.36, 0.66),
        0.03,
        shade(color, 0.8),
    );
    boxes(
        it,
        WOOD,
        &[
            [0.66, 0.0, 0.26, 0.05, 0.26, 0.05],
            [-0.66, 0.0, 0.26, 0.05, 0.26, 0.05],
            [0.66, 0.0, -0.26, 0.05, 0.26, 0.05],
            [-0.66, 0.0, -0.26, 0.05, 0.26, 0.05],
        ],
    );
}

/// Two chairs under drying hoods.
pub(crate) fn chairs_under_hoods(it: &mut Solid, color: Color) {
    for x in [-0.42_f32, 0.42] {
        it.bevelled(at(x, 0.42, 0.0), at(0.52, 0.14, 0.52), 0.05, color);
        it.bevelled(at(x, 0.76, 0.26), at(0.52, 0.62, 0.12), 0.05, color);
        cans(it, STEEL, &[[x, 0.0, 0.0, 0.22, 0.03]]);
        cans(it, STEEL, &[[x, 0.03, 0.0, 0.04, 0.34]]);
        it.bevelled(at(x - 0.29, 0.6, 0.0), at(0.06, 0.05, 0.44), 0.02, DARK);
        it.bevelled(at(x + 0.29, 0.6, 0.0), at(0.06, 0.05, 0.44), 0.02, DARK);
        rods(
            it,
            0.02,
            STEEL,
            &[[x, 0.9, 0.36, x, 1.72, 0.36], [x, 1.72, 0.36, x, 1.66, 0.1]],
        );
        upright(
            it,
            at(x, 1.34, 0.04),
            &[(0.0, 0.2), (0.12, 0.21), (0.24, 0.16), (0.32, 0.06)],
            14,
            CREAM,
        );
        plain(it, DARK, &[[x, 1.5, -0.155, 0.12, 0.05, 0.01]]);
    }
}

/// Two deep chairs for a crew at rest.
pub(crate) fn crew_recliners(it: &mut Solid, color: Color) {
    for x in [-0.46_f32, 0.46] {
        it.bevelled(at(x, 0.26, -0.02), at(0.56, 0.4, 0.66), 0.08, color);
        it.placed(
            at(x, 0.72, 0.34),
            ow_math::Quat::from_axis_angle(Vec3::X, 0.25),
            |it| {
                it.bevelled(Vec3::ZERO, at(0.56, 0.72, 0.18), 0.07, color);
                it.bevelled(
                    at(0.0, 0.26, -0.08),
                    at(0.46, 0.2, 0.1),
                    0.04,
                    shade(color, 1.3),
                );
            },
        );
        for side in [-1.0_f32, 1.0] {
            it.bevelled(
                at(x + side * 0.34, 0.33, 0.0),
                at(0.14, 0.56, 0.76),
                0.05,
                shade(color, 0.8),
            );
        }
        it.bevelled(
            at(x, 0.3, -0.48),
            at(0.5, 0.1, 0.3),
            0.04,
            shade(color, 1.1),
        );
    }
    pegs(it, DARK, &[[0.12, 0.61, -0.15, 0.035, 0.1]]);
    boxes(
        it,
        DARK,
        &[
            [0.3, 0.0, 0.2, 0.06, 0.07, 0.06],
            [-0.3, 0.0, 0.2, 0.06, 0.07, 0.06],
            [0.3, 0.0, -0.2, 0.06, 0.07, 0.06],
            [-0.3, 0.0, -0.2, 0.06, 0.07, 0.06],
            [0.6, 0.0, 0.2, 0.06, 0.07, 0.06],
            [-0.6, 0.0, 0.2, 0.06, 0.07, 0.06],
            [0.6, 0.0, -0.2, 0.06, 0.07, 0.06],
            [-0.6, 0.0, -0.2, 0.06, 0.07, 0.06],
        ],
    );
}

/// Two stools at a tall desk.
pub(crate) fn stools_at_a_tall_desk(it: &mut Solid, color: Color) {
    boxes(it, color, &[[0.0, 1.0, 0.14, 1.5, 0.05, 0.5]]);
    boxes(
        it,
        shade(color, 0.8),
        &[
            [0.68, 0.0, 0.14, 0.06, 1.0, 0.46],
            [-0.68, 0.0, 0.14, 0.06, 1.0, 0.46],
        ],
    );
    boxes(it, shade(color, 0.8), &[[0.0, 0.4, 0.34, 1.3, 0.5, 0.03]]);
    for x in [-0.36_f32, 0.36] {
        cans(it, DARK, &[[x, 0.66, -0.3, 0.17, 0.06]]);
        cans(it, STEEL, &[[x, 0.03, -0.3, 0.025, 0.63]]);
        cans(it, STEEL, &[[x, 0.0, -0.3, 0.18, 0.03]]);
        rings(it, Vec3::Y, (0.12, 0.01), STEEL, &[[x, 0.28, -0.3]]);
    }
    screen(it, at(-0.36, 1.26, 0.2), (0.44, 0.28), SCREEN);
    boxes(it, DARK, &[[-0.36, 1.05, 0.2, 0.05, 0.1, 0.05]]);
    boxes(it, WHITE, &[[0.3, 1.05, 0.08, 0.22, 0.02, 0.3]]);
    pegs(it, RED, &[[0.56, 1.05, 0.1, 0.035, 0.09]]);
}
