//! Signs by the road as large as what they sell is small.

use super::bits::{
    BLUE, CONCRETE, CREAM, CRUST, Cast, DARK, GREEN, PANE, RED, YELLOW, at_each, board_outline,
    cut_at_ground, each, fan, settle, turns, upright,
};
use super::fits::{beads, boxes, cans, orbs, rings, rods};
use super::parts::{star, strewn, words};
use super::{IRON, STEEL, WHITE, at};
use crate::glow::GLOW;
use crate::solid::{Color, Solid, round, shade};
use ow_math::Vec3;
use std::f32::consts::TAU;

/// A doughnut as large as a car on a pole.
pub(crate) fn giant_doughnut(it: &mut Solid, color: Color) {
    cans(
        it,
        IRON,
        &[[0.6, 0.0, 0.0, 0.12, 2.3], [-0.6, 0.0, 0.0, 0.12, 2.3]],
    );
    boxes(it, IRON, &[[0.0, 2.2, 0.0, 1.6, 0.15, 0.4]]);
    it.hoop(
        &round(at(0.0, 3.7, 0.0), Vec3::Z, (1.15, 1.15), 22),
        0.5,
        12,
        CRUST,
    );
    it.hoop(
        &round(at(0.0, 3.7, -0.1), Vec3::Z, (1.15, 1.15), 22),
        0.47,
        12,
        color,
    );
    for number in 0..30_u8 {
        let (a, b) = strewn(number);
        let (sin, cos) = (a * TAU).sin_cos();
        let r = 0.9 + b * 0.5;
        let tone = [WHITE, YELLOW, BLUE, GREEN, CREAM][usize::from(number % 5)];
        rods(
            it,
            0.035,
            tone,
            &[[
                sin * r,
                3.7 + cos * r,
                -0.56 + (r - 1.15).abs() * 0.35,
                sin * r + cos * 0.16,
                3.7 + cos * r - sin * 0.16,
                -0.56 + (r - 1.15).abs() * 0.35,
            ]],
        );
    }
}

/// A hot dog as long as a car on two legs.
pub(crate) fn giant_hot_dog(it: &mut Solid, color: Color) {
    cans(
        it,
        IRON,
        &[[1.1, 0.0, 0.0, 0.13, 2.1], [-1.1, 0.0, 0.0, 0.13, 2.1]],
    );
    it.pipe(
        &[
            at(-2.1, 2.7, -0.1),
            at(-1.4, 2.5, -0.1),
            at(0.0, 2.45, -0.1),
            at(1.4, 2.5, -0.1),
            at(2.1, 2.7, -0.1),
        ],
        0.32,
        12,
        CRUST,
    );
    it.pipe(
        &[
            at(-2.1, 2.8, 0.45),
            at(-1.4, 2.6, 0.45),
            at(0.0, 2.55, 0.45),
            at(1.4, 2.6, 0.45),
            at(2.1, 2.8, 0.45),
        ],
        0.34,
        12,
        CRUST,
    );
    it.pipe(
        &[
            at(-2.4, 3.15, 0.18),
            at(-1.5, 2.9, 0.18),
            at(0.0, 2.82, 0.18),
            at(1.5, 2.9, 0.18),
            at(2.4, 3.15, 0.18),
        ],
        0.3,
        12,
        color,
    );
    for number in 0..16_u8 {
        let (a, b) = (
            f32::from(number) * 0.25 - 2.0,
            f32::from(number + 1) * 0.25 - 2.0,
        );
        let side = if number % 2 == 0 { 0.11 } else { -0.11 };
        rods(
            it,
            0.055,
            YELLOW,
            &[[
                a,
                3.15 + a * a * 0.03,
                0.18 + side,
                b,
                3.15 + b * b * 0.03,
                0.18 - side,
            ]],
        );
    }
    orbs(
        it,
        CRUST,
        &[
            [2.0, 2.75, -0.1, 0.5, 0.6, 0.6],
            [-2.0, 2.75, -0.1, 0.5, 0.6, 0.6],
        ],
    );
    orbs(
        it,
        CRUST,
        &[
            [2.0, 2.85, 0.45, 0.5, 0.64, 0.64],
            [-2.0, 2.85, 0.45, 0.5, 0.64, 0.64],
        ],
    );
}

/// An ice cream taller than a door.
pub(crate) fn giant_ice_cream(it: &mut Solid, color: Color) {
    upright(
        it,
        at(0.0, 0.0, 0.0),
        &[(0.0, 0.5), (0.12, 0.5), (0.2, 0.2)],
        14,
        IRON,
    );
    upright(
        it,
        at(0.0, 0.15, 0.0),
        &[
            (0.0, 0.12),
            (1.9, 0.68),
            (1.95, 0.78),
            (2.1, 0.78),
            (2.1, 0.5),
        ],
        14,
        shade(CRUST, 1.2),
    );
    for (sin, cos, _) in turns(10) {
        rods(
            it,
            0.018,
            shade(CRUST, 0.7),
            &[
                [
                    sin * 0.14,
                    0.2,
                    cos * 0.14,
                    sin * 0.5 + cos * 0.46,
                    2.0,
                    cos * 0.5 - sin * 0.46,
                ],
                [
                    sin * 0.14,
                    0.2,
                    cos * 0.14,
                    sin * 0.5 - cos * 0.46,
                    2.0,
                    cos * 0.5 + sin * 0.46,
                ],
            ],
        );
    }
    for (level, r) in [(0_u8, 0.78_f32), (1, 0.62), (2, 0.42)] {
        upright(
            it,
            at(0.0, 2.2 + f32::from(level) * 0.38, 0.0),
            &[(0.0, r * 0.8), (0.1, r), (0.28, r * 0.96), (0.42, r * 0.6)],
            16,
            shade(color, 1.0 - f32::from(level) * 0.04),
        );
    }
    upright(
        it,
        at(0.05, 3.3, 0.0),
        &[(0.0, 0.24), (0.25, 0.12), (0.45, 0.01)],
        12,
        color,
    );
    orbs(it, RED, &[[0.28, 3.3, -0.2, 0.26, 0.26, 0.26]]);
    rods(it, 0.01, GREEN, &[[0.28, 3.42, -0.2, 0.4, 3.7, -0.2]]);
}

/// A sign of a bowling alley with a great pin.
pub(crate) fn arrow_and_bowling_pin(it: &mut Solid, color: Color) {
    cans(
        it,
        IRON,
        &[[0.7, 0.0, 0.0, 0.1, 5.0], [-0.7, 0.0, 0.0, 0.1, 5.0]],
    );
    it.bevelled(at(0.0, 3.3, 0.0), at(2.9, 1.2, 0.36), 0.08, color);
    words(it, at(0.0, 3.3, -0.19), 0.75, "BOWL", GLOW);
    upright(
        it,
        at(-0.95, 3.85, 0.0),
        &[
            (0.0, 0.18),
            (0.2, 0.3),
            (0.55, 0.34),
            (0.95, 0.2),
            (1.2, 0.13),
            (1.45, 0.17),
            (1.65, 0.17),
            (1.78, 0.05),
        ],
        16,
        WHITE,
    );
    for y in [1.1_f32, 1.22] {
        rings(it, Vec3::Y, (0.145, 0.03), RED, &[[-0.95, 3.85 + y, 0.0]]);
    }
    it.bevelled(at(0.0, 2.4, 0.0), at(2.0, 0.5, 0.3), 0.04, WHITE);
    words(it, at(0.0, 2.4, -0.155), 0.22, "OPEN LATE", DARK);
    for (x, _, _) in each(14, 1) {
        beads(
            it,
            GLOW,
            &[
                [x * 0.2, 3.96, -0.19, 0.09, 0.09, 0.09],
                [x * 0.2, 2.66, -0.19, 0.09, 0.09, 0.09],
            ],
        );
    }
}

/// A tall sign of an old motel.
pub(crate) fn motel_sign(it: &mut Solid, color: Color) {
    boxes(it, CONCRETE, &[[0.0, 0.0, 0.0, 1.6, 0.5, 0.6]]);
    boxes(it, IRON, &[[-0.55, 0.5, 0.0, 0.2, 6.3, 0.2]]);
    boxes(it, IRON, &[[0.25, 0.5, 0.0, 0.14, 4.3, 0.2]]);
    it.plate(
        at(-0.55, 5.3, -0.08),
        &[
            (-0.55, -1.5),
            (0.55, -1.5),
            (0.55, 1.2),
            (0.0, 1.7),
            (-0.55, 1.2),
        ],
        0.3,
        (color, WHITE),
    );
    for (number, letter) in ["M", "O", "T", "E", "L"].into_iter().enumerate() {
        words(
            it,
            at(-0.55, 6.15 - number as f32 * 0.5, -0.24),
            0.4,
            letter,
            GLOW,
        );
    }
    it.bevelled(at(0.35, 3.3, 0.0), at(2.1, 0.7, 0.3), 0.04, RED);
    words(it, at(0.35, 3.3, -0.155), 0.3, "VACANCY", GLOW);
    it.bevelled(at(0.35, 2.55, 0.0), at(1.7, 0.5, 0.26), 0.04, WHITE);
    words(it, at(0.35, 2.55, -0.135), 0.24, "POOL TV", BLUE);
    star(it, at(0.75, 4.9, -0.1), 0.42, YELLOW);
    star(it, at(0.75, 4.9, -0.13), 0.24, RED);
    settle(it);
}

/// A diner's sign with a boomerang and a star.
pub(crate) fn space_age_diner_sign(it: &mut Solid, color: Color) {
    rods(
        it,
        0.09,
        STEEL,
        &[
            [0.5, 0.0, 0.0, 0.15, 5.6, 0.0],
            [-0.5, 0.0, 0.0, -0.15, 5.6, 0.0],
        ],
    );
    it.plate(
        at(0.0, 4.3, 0.0),
        &[
            (-1.9, 0.2),
            (-0.3, 0.75),
            (1.7, 0.95),
            (1.1, 0.1),
            (1.5, -0.75),
            (-0.2, -0.45),
        ],
        0.24,
        (color, WHITE),
    );
    words(it, at(0.0, 4.28, -0.13), 0.5, "DINER", WHITE);
    it.turned(
        (at(0.0, 2.9, 0.0), Vec3::Z),
        &[(-0.12, 0.62), (0.12, 0.62)],
        20,
        BLUE,
    );
    words(it, at(0.0, 2.9, -0.13), 0.34, "24 H", GLOW);
    for (way, _) in at_each(14) {
        rods(
            it,
            0.018,
            STEEL,
            &[[0.0, 6.0, 0.0, way.x * 0.6, 6.0 + way.y * 0.6, way.z * 0.6]],
        );
        beads(
            it,
            GLOW,
            &[[
                way.x * 0.6,
                6.0 + way.y * 0.6,
                way.z * 0.6,
                0.12,
                0.12,
                0.12,
            ]],
        );
    }
    orbs(it, YELLOW, &[[0.0, 6.0, 0.0, 0.26, 0.26, 0.26]]);
    for (x, _, _) in each(12, 1) {
        beads(
            it,
            GLOW,
            &[[x * 0.24, 3.62 - x.abs() * 0.02, -0.13, 0.07, 0.07, 0.07]],
        );
    }
    settle(it);
}

/// A cowboy boot as tall as a room.
pub(crate) fn giant_boot(it: &mut Solid, color: Color) {
    boxes(it, CONCRETE, &[[0.0, 0.0, 0.0, 1.5, 0.2, 2.8]]);
    it.bevelled(at(0.0, 0.33, -0.3), at(0.9, 0.26, 2.0), 0.08, DARK);
    boxes(it, DARK, &[[0.0, 0.2, 0.95, 0.8, 0.55, 0.6]]);
    orbs(it, color, &[[0.0, 0.75, -0.55, 0.9, 0.7, 1.75]]);
    orbs(it, color, &[[0.0, 0.85, 0.7, 0.88, 1.0, 1.1]]);
    upright(
        it,
        at(0.0, 0.9, 0.6),
        &[
            (0.0, 0.44),
            (0.7, 0.42),
            (1.5, 0.52),
            (2.1, 0.6),
            (2.1, 0.5),
        ],
        14,
        color,
    );
    cans(it, DARK, &[[0.0, 2.98, 0.6, 0.5, 0.02]]);
    boxes(
        it,
        shade(color, 1.5),
        &[
            [0.61, 2.5, 0.6, 0.03, 0.5, 0.2],
            [-0.61, 2.5, 0.6, 0.03, 0.5, 0.2],
        ],
    );
    for side in [-1.0_f32, 1.0] {
        for line in 0..3_u8 {
            let t = f32::from(line) * 0.16;
            it.pipe(
                &[
                    at(side * 0.1, 2.7 - t, 0.03 + t * 0.35),
                    at(side * 0.36, 2.2 - t, 0.15),
                    at(side * 0.1, 1.7 - t, 0.18),
                ],
                0.025,
                6,
                CREAM,
            );
        }
    }
    star(it, at(0.0, 2.3, 0.05), 0.2, YELLOW);
}

/// A sign with a star for a car wash.
pub(crate) fn car_wash_star_sign(it: &mut Solid, color: Color) {
    boxes(it, IRON, &[[0.0, 0.0, 0.0, 0.3, 5.5, 0.3]]);
    it.bevelled(at(0.0, 4.2, 0.0), at(2.5, 1.5, 0.34), 0.06, color);
    words(it, at(0.0, 4.58, -0.175), 0.5, "CAR", WHITE);
    words(it, at(0.0, 3.9, -0.175), 0.5, "WASH", GLOW);
    star(it, at(0.0, 6.0, -0.12), 0.8, RED);
    star(it, at(0.0, 6.0, 0.12), 0.8, RED);
    star(it, at(0.0, 6.0, -0.15), 0.5, GLOW);
    boxes(it, IRON, &[[0.0, 5.4, 0.0, 0.16, 0.7, 0.2]]);
    for (x, y, s) in [
        (-1.35_f32, 5.05_f32, 0.3_f32),
        (-1.15, 5.35, 0.2),
        (1.3, 3.3, 0.34),
        (1.45, 3.65, 0.2),
        (1.1, 5.1, 0.26),
    ] {
        orbs(it, PANE, &[[x, y, -0.1, s, s, s]]);
    }
    it.bevelled(at(0.0, 2.95, 0.0), at(1.5, 0.5, 0.36), 0.04, WHITE);
    words(it, at(0.0, 2.95, -0.185), 0.2, "WAX TOO", RED);
}

/// A painted surfer as tall as a house.
pub(crate) fn giant_surfer(it: &mut Solid, color: Color) {
    boxes(it, CONCRETE, &[[0.0, 0.0, 0.0, 2.0, 0.3, 1.4]]);
    it.turned(
        (at(0.0, 0.46, 0.1), Vec3::X),
        &[(-1.0, 0.25), (-0.4, 0.5), (0.5, 0.55), (1.0, 0.25)],
        12,
        color,
    );
    fan(it, at(0.0, 1.0, 0.0), &board_outline(3.3, 0.8), 0.1, YELLOW);
    it.placed(
        at(0.0, 1.0, 0.0),
        ow_math::Quat::from_axis_angle(Vec3::Y, 0.3),
        |it| {
            Cast {
                spine: [
                    at(0.0, 2.0, 0.1),
                    at(0.05, 2.9, -0.1),
                    at(0.05, 3.25, -0.18),
                ],
                arms: [
                    [
                        at(-0.25, 2.8, -0.1),
                        at(-0.8, 2.75, -0.2),
                        at(-1.3, 2.95, -0.35),
                    ],
                    [at(0.3, 2.8, 0.0), at(0.75, 2.5, 0.2), at(1.2, 2.7, 0.35)],
                ],
                legs: [
                    [
                        at(-0.15, 1.95, 0.1),
                        at(-0.5, 1.2, -0.2),
                        at(-0.5, 0.15, 0.0),
                    ],
                    [
                        at(0.15, 1.95, 0.1),
                        at(0.6, 1.1, -0.15),
                        at(0.5, 0.15, 0.15),
                    ],
                ],
            }
            .stand(it, CRUST);
        },
    );
    boxes(it, RED, &[[0.0, 2.75, 0.1, 0.5, 0.55, 0.5]]);
    orbs(it, YELLOW, &[[0.1, 4.4, -0.12, 0.32, 0.22, 0.32]]);
    cut_at_ground(it);
    settle(it);
}
