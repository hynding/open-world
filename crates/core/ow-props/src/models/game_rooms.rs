//! What one plays with at home.

use super::bits::{
    BLUE, CLAY, COCOA, CONCRETE, CREAM, DARK, GREEN, LEAF, RED, YELLOW, corners, each, gay, ring,
    settle, stone, turned, turns, two_sided, upright,
};
use super::fits::{boxes, cans, labels, orbs, rods};
use super::parts::star;
use super::{IRON, STEEL, WHITE, WOOD, at};
use crate::glow::GLOW;
use crate::solid::{Color, Solid, shade};
use ow_math::Vec3;

/// A game with a steel ball and flippers.
pub(crate) fn pinball_machine(it: &mut Solid, color: Color) {
    boxes(
        it,
        IRON,
        &[
            [0.25, 0.0, 0.5, 0.05, 0.7, 0.05],
            [-0.25, 0.0, 0.5, 0.05, 0.7, 0.05],
            [0.25, 0.0, -0.5, 0.05, 0.7, 0.05],
            [-0.25, 0.0, -0.5, 0.05, 0.7, 0.05],
        ],
    );
    turned(it, at(0.0, 0.86, 0.0), (Vec3::X, -0.1), |it| {
        it.bevelled(Vec3::ZERO, at(0.66, 0.3, 1.3), 0.02, color);
        boxes(it, shade(BLUE, 0.8), &[[0.0, 0.15, 0.0, 0.58, 0.006, 1.22]]);
        for (x, z, number) in [
            (-0.1_f32, 0.3_f32, 0_u8),
            (0.12, 0.34, 1),
            (0.02, 0.14, 2),
            (-0.18, 0.05, 3),
        ] {
            cans(it, gay(number), &[[x, 0.155, z, 0.05, 0.04]]);
            cans(it, GLOW, &[[x, 0.195, z, 0.04, 0.008]]);
        }
        for (x, z, number) in each(5, 3) {
            cans(
                it,
                if number % 2 == 0 { GLOW } else { gay(number) },
                &[[x * 0.1, 0.155, z * 0.1 - 0.2, 0.012, 0.004]],
            );
        }
        rods(
            it,
            0.012,
            WHITE,
            &[
                [0.14, 0.17, -0.42, 0.03, 0.17, -0.47],
                [-0.14, 0.17, -0.42, -0.03, 0.17, -0.47],
            ],
        );
        rods(
            it,
            0.008,
            STEEL,
            &[
                [0.26, 0.17, -0.25, 0.16, 0.17, -0.42],
                [-0.26, 0.17, -0.25, -0.16, 0.17, -0.42],
            ],
        );
        orbs(
            it,
            shade(STEEL, 1.5),
            &[[0.05, 0.175, -0.1, 0.03, 0.03, 0.03]],
        );
        boxes(
            it,
            IRON,
            &[
                [0.0, 0.15, 0.63, 0.66, 0.03, 0.04],
                [0.0, 0.15, -0.63, 0.66, 0.03, 0.04],
            ],
        );
        boxes(
            it,
            IRON,
            &[
                [0.31, 0.15, 0.0, 0.04, 0.03, 1.3],
                [-0.31, 0.15, 0.0, 0.04, 0.03, 1.3],
            ],
        );
    });
    boxes(it, color, &[[0.0, 1.05, 0.58, 0.7, 0.75, 0.2]]);
    labels(it, shade(YELLOW, 0.9), &[[0.0, 1.48, 0.478, 0.62, 0.5]]);
    star(it, at(0.0, 1.5, 0.47), 0.2, RED);
    labels(it, DARK, &[[0.0, 1.17, 0.478, 0.5, 0.08]]);
    labels(
        it,
        shade(RED, 2.0),
        &[
            [-0.12, 1.17, 0.475, 0.16, 0.05],
            [0.12, 1.17, 0.475, 0.16, 0.05],
        ],
    );
    cans(it, STEEL, &[[0.2, 0.78, -0.68, 0.02, 0.04]]);
}

/// A long table to slide pucks on.
pub(crate) fn shuffleboard_table(it: &mut Solid, color: Color) {
    boxes(
        it,
        color,
        &[
            [0.8, 0.0, 0.0, 0.1, 0.7, 0.45],
            [-0.8, 0.0, 0.0, 0.1, 0.7, 0.45],
        ],
    );
    boxes(it, color, &[[0.0, 0.68, 0.0, 2.8, 0.1, 0.56]]);
    boxes(it, shade(color, 0.5), &[[0.0, 0.78, 0.0, 2.8, 0.02, 0.56]]);
    boxes(
        it,
        [0.62, 0.42, 0.2, 1.0],
        &[[0.0, 0.78, 0.0, 2.66, 0.08, 0.42]],
    );
    boxes(
        it,
        color,
        &[
            [0.0, 0.78, 0.27, 2.8, 0.14, 0.03],
            [0.0, 0.78, -0.27, 2.8, 0.14, 0.03],
        ],
    );
    boxes(
        it,
        color,
        &[
            [1.39, 0.78, 0.0, 0.03, 0.14, 0.56],
            [-1.39, 0.78, 0.0, 0.03, 0.14, 0.56],
        ],
    );
    for x in [-1.2_f32, -1.05, -0.9, 0.9, 1.05, 1.2] {
        boxes(it, DARK, &[[x, 0.861, 0.0, 0.01, 0.002, 0.42]]);
    }
    for (x, z, number) in [
        (-0.95_f32, 0.08_f32, 0_u8),
        (-1.12, -0.1, 1),
        (-0.5, 0.02, 1),
        (0.3, -0.05, 0),
        (1.15, 0.1, 1),
        (1.15, -0.02, 0),
    ] {
        cans(it, STEEL, &[[x, 0.86, z, 0.03, 0.018]]);
        cans(
            it,
            if number == 0 { RED } else { shade(BLUE, 1.5) },
            &[[x, 0.878, z, 0.022, 0.012]],
        );
    }
}

/// A table for cards with chips on it.
pub(crate) fn poker_table(it: &mut Solid, color: Color) {
    cans(it, WOOD, &[[0.0, 0.0, 0.0, 0.36, 0.05]]);
    upright(
        it,
        at(0.0, 0.05, 0.0),
        &[(0.0, 0.1), (0.5, 0.08), (0.66, 0.3)],
        12,
        WOOD,
    );
    upright(it, at(0.0, 0.7, 0.0), &[(0.0, 0.72), (0.05, 0.74)], 8, WOOD);
    upright(
        it,
        at(0.0, 0.75, 0.0),
        &[(0.0, 0.74), (0.04, 0.74), (0.05, 0.7)],
        8,
        COCOA,
    );
    upright(
        it,
        at(0.0, 0.79, 0.0),
        &[(0.0, 0.62), (0.015, 0.62)],
        8,
        color,
    );
    for (sin, cos, number) in turns(6) {
        boxes(
            it,
            WHITE,
            &[
                [sin * 0.5, 0.806, cos * 0.5, 0.06, 0.003, 0.085],
                [sin * 0.5 + 0.03, 0.809, cos * 0.5, 0.06, 0.003, 0.085],
            ],
        );
        for spot in 0..3_u8 {
            cans(
                it,
                gay(spot + number),
                &[[
                    sin * 0.4 + f32::from(spot) * 0.05 - 0.05,
                    0.805,
                    cos * 0.4,
                    0.02,
                    0.015 + f32::from((spot + number) % 4) * 0.012,
                ]],
            );
        }
    }
    for (x, _, number) in each(5, 1) {
        boxes(it, WHITE, &[[x * 0.075, 0.805, 0.0, 0.065, 0.003, 0.09]]);
        boxes(
            it,
            if number % 2 == 0 { RED } else { DARK },
            &[[x * 0.075, 0.8082, 0.0, 0.02, 0.001, 0.02]],
        );
    }
    for (x, z, number) in each(4, 2) {
        cans(
            it,
            gay(number),
            &[[x * 0.05, 0.805, z * 0.06 + 0.13, 0.02, 0.015]],
        );
    }
}

/// Three soft seats for films at home.
pub(crate) fn cinema_seats(it: &mut Solid, color: Color) {
    for (x, _, number) in each(3, 1) {
        let x = x * 0.78;
        boxes(it, DARK, &[[x, 0.0, 0.05, 0.56, 0.1, 0.7]]);
        it.bevelled(at(x, 0.3, 0.0), at(0.56, 0.38, 0.72), 0.06, color);
        turned(it, at(x, 0.4, 0.36), (Vec3::X, 0.22), |it| {
            it.bevelled(at(0.0, 0.34, 0.02), at(0.56, 0.72, 0.18), 0.06, color);
        });
        if number == 1 {
            it.bevelled(at(x, 0.38, -0.56), at(0.52, 0.12, 0.42), 0.05, color);
        }
    }
    for (x, _, number) in each(4, 1) {
        let x = x * 0.78;
        it.bevelled(
            at(x, 0.36, 0.05),
            at(0.2, 0.6, 0.85),
            0.05,
            shade(color, 0.8),
        );
        cans(it, DARK, &[[x, 0.66, -0.25, 0.045, 0.012]]);
        if number % 2 == 1 {
            upright(
                it,
                at(x, 0.66, -0.25),
                &[(0.0, 0.03), (0.13, 0.04)],
                9,
                WHITE,
            );
            upright(
                it,
                at(x, 0.66, 0.0),
                &[(0.0, 0.05), (0.12, 0.07)],
                9,
                YELLOW,
            );
        }
    }
}

/// A race track for small electric cars.
pub(crate) fn slot_car_track(it: &mut Solid, color: Color) {
    boxes(it, shade(GREEN, 0.9), &[[0.0, 0.0, 0.0, 1.8, 0.02, 1.1]]);
    for side in [-1.0_f32, 1.0] {
        for step in 0..14_u8 {
            let angle = |s: u8| f32::from(s) / 14.0 * std::f32::consts::PI;
            let place = |s: u8, far: f32| {
                at(
                    side * (0.42 + angle(s).sin() * far),
                    0.032,
                    angle(s).cos() * far,
                )
            };
            it.face_from(
                at(side * 0.42, -3.0, 0.0),
                &[
                    place(step, 0.22),
                    place(step + 1, 0.22),
                    place(step + 1, 0.46),
                ],
                color,
            );
            it.face_from(
                at(side * 0.42, -3.0, 0.0),
                &[place(step, 0.22), place(step + 1, 0.46), place(step, 0.46)],
                color,
            );
            it.bar(
                place(step, 0.46),
                place(step + 1, 0.46),
                0.008,
                5,
                if step % 2 == 0 { RED } else { WHITE },
            );
        }
    }
    boxes(
        it,
        color,
        &[
            [0.0, 0.02, 0.34, 0.86, 0.012, 0.24],
            [0.0, 0.02, -0.34, 0.86, 0.012, 0.24],
        ],
    );
    boxes(
        it,
        WHITE,
        &[
            [0.0, 0.032, 0.3, 0.84, 0.002, 0.008],
            [0.0, 0.032, -0.3, 0.84, 0.002, 0.008],
            [0.0, 0.032, 0.38, 0.84, 0.002, 0.008],
            [0.0, 0.032, -0.38, 0.84, 0.002, 0.008],
        ],
    );
    boxes(it, WHITE, &[[0.1, 0.0325, -0.34, 0.04, 0.002, 0.24]]);
    for (x, z, tone) in [(-0.1_f32, -0.3_f32, RED), (0.15, -0.38, shade(BLUE, 1.8))] {
        boxes(it, tone, &[[x, 0.04, z, 0.13, 0.022, 0.055]]);
        boxes(it, DARK, &[[x + 0.01, 0.06, z, 0.05, 0.018, 0.045]]);
        for (a, b) in corners(0.04, 0.03) {
            orbs(it, DARK, &[[x + a, 0.043, z + b, 0.026, 0.026, 0.014]]);
        }
    }
    boxes(
        it,
        IRON,
        &[
            [0.1, 0.02, -0.34, 0.02, 0.2, 0.02],
            [-0.1, 0.02, -0.34, 0.02, 0.2, 0.02],
        ],
    );
    boxes(it, YELLOW, &[[0.1, 0.2, -0.34, 0.02, 0.06, 0.34]]);
    boxes(it, IRON, &[[0.0, 0.02, 0.0, 0.3, 0.05, 0.2]]);
    cans(
        it,
        RED,
        &[
            [0.08, 0.07, 0.0, 0.02, 0.04],
            [-0.08, 0.07, 0.0, 0.02, 0.04],
        ],
    );
}

/// A model railway with hills and houses.
pub(crate) fn model_railway(it: &mut Solid, color: Color) {
    boxes(
        it,
        WOOD,
        &[
            [0.8, 0.0, 0.4, 0.06, 0.7, 0.06],
            [-0.8, 0.0, 0.4, 0.06, 0.7, 0.06],
            [0.8, 0.0, -0.4, 0.06, 0.7, 0.06],
            [-0.8, 0.0, -0.4, 0.06, 0.7, 0.06],
        ],
    );
    boxes(it, WOOD, &[[0.0, 0.7, 0.0, 1.9, 0.1, 1.1]]);
    boxes(it, color, &[[0.0, 0.8, 0.0, 1.84, 0.01, 1.04]]);
    for step in 0..26_u8 {
        let place = |s: u8, far: f32| {
            let a = f32::from(s) / 26.0 * std::f32::consts::TAU;
            at(a.cos() * (0.75 + far), 0.822, a.sin() * (0.4 + far))
        };
        it.bar(place(step, 0.02), place(step + 1, 0.02), 0.005, 4, STEEL);
        it.bar(place(step, -0.02), place(step + 1, -0.02), 0.005, 4, STEEL);
        it.bar(place(step, 0.035), place(step, -0.035), 0.006, 4, WOOD);
    }
    stone(
        it,
        at(-0.2, 0.85, 0.1),
        at(0.7, 0.34, 0.36),
        3,
        shade(GREEN, 1.3),
    );
    stone(
        it,
        at(-0.1, 0.93, 0.14),
        at(0.3, 0.3, 0.2),
        5,
        shade(CONCRETE, 0.7),
    );
    for (x, _, number) in each(4, 1) {
        let x = x * 0.13;
        boxes(
            it,
            if number == 0 { DARK } else { gay(number) },
            &[[x, 0.835, -0.4, 0.115, 0.055, 0.05]],
        );
        if number == 0 {
            cans(it, DARK, &[[x - 0.03, 0.89, -0.4, 0.012, 0.03]]);
            boxes(it, RED, &[[x + 0.03, 0.89, -0.4, 0.04, 0.03, 0.05]]);
        }
    }
    for (x, z, number) in [
        (0.35_f32, 0.05_f32, 0_u8),
        (0.5, 0.12, 1),
        (0.3, -0.16, 2),
        (0.5, -0.08, 3),
    ] {
        boxes(
            it,
            if number % 2 == 0 { CREAM } else { CLAY },
            &[[x, 0.81, z, 0.09, 0.07, 0.08]],
        );
        two_sided(
            it,
            &[
                at(x - 0.05, 0.88, z - 0.05),
                at(x + 0.05, 0.88, z - 0.05),
                at(x + 0.05, 0.92, z),
                at(x - 0.05, 0.92, z),
            ],
            shade(RED, 0.7),
        );
        two_sided(
            it,
            &[
                at(x - 0.05, 0.88, z + 0.05),
                at(x + 0.05, 0.88, z + 0.05),
                at(x + 0.05, 0.92, z),
                at(x - 0.05, 0.92, z),
            ],
            shade(RED, 0.6),
        );
    }
    for (x, z) in [
        (0.15_f32, 0.15_f32),
        (0.1, -0.15),
        (-0.45, -0.1),
        (-0.5, 0.12),
        (0.62, 0.0),
        (0.2, 0.0),
    ] {
        upright(
            it,
            at(x, 0.81, z),
            &[(0.0, 0.035), (0.13, 0.0)],
            7,
            shade(LEAF, 1.4),
        );
    }
}

/// A puzzle half finished on a table.
pub(crate) fn jigsaw_table(it: &mut Solid, color: Color) {
    boxes(
        it,
        color,
        &[
            [0.5, 0.0, 0.35, 0.05, 0.7, 0.05],
            [-0.5, 0.0, 0.35, 0.05, 0.7, 0.05],
            [0.5, 0.0, -0.35, 0.05, 0.7, 0.05],
            [-0.5, 0.0, -0.35, 0.05, 0.7, 0.05],
        ],
    );
    boxes(it, color, &[[0.0, 0.7, 0.0, 1.2, 0.04, 0.85]]);
    for (x, z, number) in each(10, 7) {
        if number % 11 == 5 || (x > 2.0 && z > 0.5) {
            continue;
        }
        let tone = if z < -0.5 {
            shade(GREEN, 1.3 + f32::from(number % 3) * 0.3)
        } else if x.abs() < 1.6 && z < 1.5 {
            shade(CLAY, 1.2)
        } else {
            shade(BLUE, 2.4 + f32::from(number % 3) * 0.3)
        };
        it.block(
            at(x * 0.062 - 0.1, 0.743, z * 0.062 + 0.02),
            at(0.058, 0.006, 0.058),
            tone,
        );
    }
    for spot in 0..14_u8 {
        boxes(
            it,
            shade(gay(spot), 1.1),
            &[[
                0.36 + f32::from(spot * 5 % 7) * 0.03,
                0.74,
                f32::from(spot * 3 % 14) * 0.05 - 0.33,
                0.04,
                0.006,
                0.035,
            ]],
        );
    }
    boxes(it, RED, &[[-0.49, 0.74, 0.15, 0.16, 0.06, 0.3]]);
}

/// A seat with a wheel for racing games.
pub(crate) fn racing_seat(it: &mut Solid, color: Color) {
    boxes(
        it,
        shade(STEEL, 0.5),
        &[
            [0.24, 0.0, 0.0, 0.05, 0.06, 1.5],
            [-0.24, 0.0, 0.0, 0.05, 0.06, 1.5],
        ],
    );
    boxes(
        it,
        shade(STEEL, 0.5),
        &[
            [0.0, 0.0, 0.7, 0.5, 0.06, 0.05],
            [0.0, 0.0, -0.7, 0.5, 0.06, 0.05],
            [0.0, 0.06, -0.55, 0.44, 0.03, 0.3],
        ],
    );
    it.bevelled(at(0.0, 0.32, 0.35), at(0.48, 0.14, 0.5), 0.05, color);
    boxes(
        it,
        color,
        &[
            [0.24, 0.3, 0.35, 0.07, 0.18, 0.5],
            [-0.24, 0.3, 0.35, 0.07, 0.18, 0.5],
        ],
    );
    turned(it, at(0.0, 0.36, 0.6), (Vec3::X, 0.3), |it| {
        it.bevelled(at(0.0, 0.4, 0.0), at(0.5, 0.8, 0.13), 0.05, color);
        boxes(
            it,
            RED,
            &[
                [0.22, 0.1, -0.06, 0.07, 0.6, 0.07],
                [-0.22, 0.1, -0.06, 0.07, 0.6, 0.07],
            ],
        );
        it.bevelled(at(0.0, 0.68, -0.07), at(0.24, 0.14, 0.05), 0.02, RED);
    });
    boxes(
        it,
        shade(STEEL, 0.5),
        &[
            [0.24, 0.06, -0.28, 0.05, 0.6, 0.05],
            [-0.24, 0.06, -0.28, 0.05, 0.6, 0.05],
        ],
    );
    boxes(
        it,
        shade(STEEL, 0.5),
        &[[0.0, 0.64, -0.28, 0.55, 0.04, 0.2]],
    );
    it.turned(
        (at(0.0, 0.74, -0.26), at(0.0, 0.3, 1.0)),
        &[(0.0, 0.07), (0.1, 0.05)],
        12,
        DARK,
    );
    ring(
        it,
        at(0.0, 0.77, -0.15),
        at(0.0, 0.3, 1.0),
        0.14,
        0.016,
        RED,
    );
    rods(
        it,
        0.012,
        STEEL,
        &[
            [-0.13, 0.77, -0.15, 0.13, 0.77, -0.15],
            [0.0, 0.77, -0.15, 0.0, 0.64, -0.11],
        ],
    );
    for x in [-0.12_f32, 0.0, 0.12] {
        turned(it, at(x, 0.14, -0.55), (Vec3::X, -0.5), |it| {
            boxes(it, STEEL, &[[0.0, 0.0, 0.0, 0.07, 0.14, 0.015]]);
        });
    }
    boxes(it, DARK, &[[0.0, 0.68, -0.62, 1.0, 0.5, 0.04]]);
    boxes(
        it,
        shade(STEEL, 0.5),
        &[
            [0.1, 0.0, -0.68, 0.05, 0.9, 0.05],
            [-0.1, 0.0, -0.68, 0.05, 0.9, 0.05],
        ],
    );
    labels(it, [0.1, 0.3, 0.6, 1.0], &[[0.0, 1.0, -0.598, 0.01, 0.01]]);
    settle(it);
}
