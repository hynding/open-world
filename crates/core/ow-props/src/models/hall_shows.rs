//! What museums and galleries show.

use super::bits::{
    BLUE, BRASS, CLAY, COCOA, CREAM, DARK, GREEN, LEAF, LINEN, ORANGE, PANE, RED, SAND, YELLOW,
    each, gay, settle, spoked, stone, turns, two_sided, upright,
};
use super::fits::{beads, boxes, cans, hoops, orbs, pegs, plain, rings, rods, wheels};
use super::parts::{PINK, SAGE, strewn};
use super::{IRON, STEEL, WHITE, WOOD, at};
use crate::glow::GLOW;
use crate::solid::{Color, Solid, shade};
use ow_math::Vec3;

/// An old bicycle with one great wheel.
pub(crate) fn bicycle_with_a_great_wheel(it: &mut Solid, color: Color) {
    boxes(it, WOOD, &[[0.0, 0.0, 0.0, 1.9, 0.12, 0.7]]);
    spoked(it, at(-0.25, 0.82, 0.0), Vec3::Z, 0.68, color);
    spoked(it, at(0.62, 0.36, 0.0), Vec3::Z, 0.22, color);
    rods(
        it,
        0.012,
        color,
        &[
            [-0.25, 0.82, 0.05, -0.22, 1.58, 0.03],
            [-0.25, 0.82, -0.05, -0.22, 1.58, -0.03],
        ],
    );
    it.pipe(
        &[
            at(-0.22, 1.58, 0.0),
            at(0.12, 1.45, 0.0),
            at(0.42, 1.05, 0.0),
            at(0.62, 0.4, 0.0),
        ],
        0.02,
        6,
        color,
    );
    boxes(
        it,
        shade(COCOA, 2.0),
        &[[-0.02, 1.6, 0.0, 0.24, 0.05, 0.12]],
    );
    rods(
        it,
        0.012,
        BRASS,
        &[
            [-0.26, 1.64, -0.26, -0.26, 1.64, 0.26],
            [-0.22, 1.56, 0.0, -0.26, 1.64, 0.0],
        ],
    );
    boxes(
        it,
        color,
        &[
            [-0.25, 0.7, -0.09, 0.1, 0.02, 0.05],
            [-0.25, 0.92, 0.09, 0.1, 0.02, 0.05],
        ],
    );
    rods(
        it,
        0.015,
        STEEL,
        &[
            [-0.25, 0.12, 0.2, -0.25, 0.8, 0.05],
            [0.62, 0.12, 0.15, 0.62, 0.36, 0.04],
        ],
    );
}

/// A machine as large as a cupboard.
pub(crate) fn first_computers(it: &mut Solid, color: Color) {
    for (x, _, number) in each(3, 1) {
        let x = x * 0.66;
        boxes(it, color, &[[x, 0.0, 0.0, 0.64, 1.8, 0.6]]);
        plain(it, DARK, &[[x, 0.9, -0.303, 0.54, 0.78, 0.006]]);
        if number == 1 {
            for (a, b, lamp) in each(8, 6) {
                plain(
                    it,
                    [RED, YELLOW, GREEN, IRON][usize::from((lamp * 5 + lamp / 8) % 4)],
                    &[[x + a * 0.06, 1.28 + b * 0.1, -0.308, 0.022, 0.022, 0.005]],
                );
            }
        } else {
            for y in [1.48_f32, 1.1] {
                it.turned(
                    (at(x, y, -0.305), -Vec3::Z),
                    &[(0.0, 0.15), (0.02, 0.15)],
                    14,
                    STEEL,
                );
                it.turned(
                    (at(x, y, -0.326), -Vec3::Z),
                    &[(0.0, 0.1), (0.004, 0.1)],
                    12,
                    COCOA,
                );
            }
        }
        plain(it, shade(color, 0.7), &[[x, 0.1, -0.303, 0.54, 0.7, 0.006]]);
    }
    boxes(
        it,
        shade(color, 0.8),
        &[[0.0, 0.78, -0.48, 0.9, 0.04, 0.36]],
    );
    boxes(
        it,
        shade(color, 0.8),
        &[
            [0.4, 0.0, -0.5, 0.05, 0.78, 0.28],
            [-0.4, 0.0, -0.5, 0.05, 0.78, 0.28],
        ],
    );
    for (x, z, _) in each(10, 3) {
        plain(
            it,
            WHITE,
            &[[x * 0.045, 0.82, -0.54 + z * 0.045, 0.035, 0.02, 0.035]],
        );
    }
}

/// A bronze cat from long ago.
pub(crate) fn cat_of_bronze(it: &mut Solid, color: Color) {
    boxes(it, WHITE, &[[0.0, 0.0, 0.0, 0.5, 0.9, 0.5]]);
    boxes(it, DARK, &[[0.0, 0.9, 0.0, 0.3, 0.04, 0.36]]);
    upright(
        it,
        at(0.0, 0.94, 0.04),
        &[(0.0, 0.1), (0.1, 0.12), (0.24, 0.085), (0.36, 0.06)],
        11,
        color,
    );
    it.ball(at(0.0, 1.36, -0.02), at(0.15, 0.14, 0.16), 11, &|_| color);
    it.ball(at(0.0, 1.335, -0.1), at(0.07, 0.06, 0.07), 9, &|_| color);
    rods(
        it,
        0.024,
        color,
        &[
            [0.04, 0.96, -0.1, 0.035, 1.2, -0.04],
            [-0.04, 0.96, -0.1, -0.035, 1.2, -0.04],
        ],
    );
    upright(
        it,
        at(0.045, 1.4, -0.01),
        &[(0.0, 0.028), (0.09, 0.003)],
        5,
        color,
    );
    upright(
        it,
        at(-0.045, 1.4, -0.01),
        &[(0.0, 0.028), (0.09, 0.003)],
        5,
        color,
    );
    rings(it, Vec3::Y, (0.068, 0.008), BRASS, &[[0.0, 1.27, 0.0]]);
    rings(
        it,
        Vec3::X,
        (0.016, 0.004),
        BRASS,
        &[[0.06, 1.44, -0.01], [-0.06, 1.44, -0.01]],
    );
    it.pipe(
        &[
            at(0.0, 0.96, 0.14),
            at(0.12, 0.955, 0.1),
            at(0.14, 0.955, -0.06),
        ],
        0.016,
        6,
        color,
    );
    boxes(it, PANE, &[[0.0, 0.9, 0.2, 0.46, 0.7, 0.008]]);
}

/// Carved masks on a wall.
pub(crate) fn wall_of_masks(it: &mut Solid, color: Color) {
    boxes(it, LINEN, &[[0.0, 0.5, 0.08, 1.7, 1.3, 0.05]]);
    boxes(
        it,
        WOOD,
        &[
            [0.7, 0.0, 0.08, 0.06, 0.5, 0.2],
            [-0.7, 0.0, 0.08, 0.06, 0.5, 0.2],
        ],
    );
    for (x, y, number) in each(4, 2) {
        let (x, y) = (x * 0.4, 1.15 + y * 0.6);
        let tone = [color, CLAY, CREAM, DARK, YELLOW, color, CLAY, GREEN][usize::from(number)];
        it.ball(
            at(x, y, 0.03),
            at(
                0.24 + f32::from(number % 3) * 0.03,
                0.36 + f32::from(number % 2) * 0.06,
                0.16,
            ),
            10,
            &|_| tone,
        );
        plain(
            it,
            DARK,
            &[
                [x - 0.055, y + 0.04, -0.045, 0.06, 0.025, 0.01],
                [x + 0.055, y + 0.04, -0.045, 0.06, 0.025, 0.01],
                [
                    x,
                    y - 0.1,
                    -0.035,
                    0.09,
                    0.035 + f32::from(number % 3) * 0.01,
                    0.01,
                ],
            ],
        );
        boxes(
            it,
            shade(tone, 1.3),
            &[[x, y - 0.05, -0.065, 0.03, 0.1, 0.04]],
        );
        for a in [-0.07_f32, 0.0, 0.07] {
            two_sided(
                it,
                &[
                    at(x + a - 0.02, y + 0.16, 0.01),
                    at(x + a + 0.02, y + 0.16, 0.01),
                    at(x + a * 1.6, y + 0.28, 0.01),
                ],
                gay(number + 1),
            );
        }
    }
}

/// A picture of small stones from long ago.
pub(crate) fn floor_of_small_stones(it: &mut Solid, color: Color) {
    boxes(it, shade(DARK, 3.0), &[[0.0, 0.2, 0.06, 1.5, 1.5, 0.06]]);
    boxes(it, CREAM, &[[0.0, 0.24, 0.02, 1.42, 1.42, 0.02]]);
    for (x, y, number) in each(13, 13) {
        let far = x.hypot(y);
        let tone = if x.abs() > 5.5 || y.abs() > 5.5 {
            BLUE
        } else if (far - 4.2).abs() < 0.7 {
            color
        } else if far < 3.2 && (x - y).abs() < 1.5 {
            YELLOW
        } else if far < 1.5 {
            RED
        } else if number % 3 == 0 {
            SAND
        } else {
            continue;
        };
        plain(
            it,
            tone,
            &[[
                x * 0.105,
                0.95 + y * 0.105 - 0.047,
                0.006,
                0.095,
                0.095,
                0.01,
            ]],
        );
    }
    boxes(it, shade(DARK, 3.0), &[[0.0, 0.0, 0.06, 1.2, 0.2, 0.3]]);
}

/// A wheel for spinning wool.
pub(crate) fn wheel_for_spinning(it: &mut Solid, color: Color) {
    boxes(it, color, &[[0.0, 0.42, 0.0, 0.9, 0.06, 0.2]]);
    rods(
        it,
        0.022,
        color,
        &[
            [-0.38, 0.44, -0.06, -0.46, 0.0, -0.18],
            [-0.38, 0.44, 0.06, -0.46, 0.0, 0.18],
            [0.38, 0.44, 0.0, 0.46, 0.0, 0.0],
        ],
    );
    spoked(it, at(-0.22, 0.86, 0.0), Vec3::Z, 0.34, color);
    boxes(
        it,
        color,
        &[
            [-0.22, 0.46, 0.09, 0.05, 0.44, 0.03],
            [-0.22, 0.46, -0.09, 0.05, 0.44, 0.03],
        ],
    );
    rods(it, 0.016, color, &[[0.36, 0.46, 0.0, 0.36, 1.25, 0.0]]);
    orbs(it, LINEN, &[[0.36, 1.25, 0.0, 0.16, 0.28, 0.16]]);
    boxes(
        it,
        color,
        &[
            [0.2, 0.46, 0.06, 0.04, 0.3, 0.03],
            [0.2, 0.46, -0.06, 0.04, 0.3, 0.03],
        ],
    );
    it.turned(
        (at(0.2, 0.72, -0.06), Vec3::Z),
        &[(0.0, 0.03), (0.02, 0.055), (0.1, 0.055), (0.12, 0.03)],
        9,
        LINEN,
    );
    rods(
        it,
        0.003,
        LINEN,
        &[
            [0.2, 0.77, 0.0, -0.2, 1.19, 0.0],
            [0.2, 0.67, 0.0, -0.2, 0.53, 0.0],
        ],
    );
    cans(it, shade(WOOD, 1.4), &[[0.72, 0.0, 0.0, 0.15, 0.05]]);
    cans(it, shade(WOOD, 1.2), &[[0.72, 0.05, 0.0, 0.04, 0.33]]);
    cans(it, shade(WOOD, 1.4), &[[0.72, 0.38, 0.0, 0.16, 0.05]]);
    settle(it);
}

/// An old record player with a great horn.
pub(crate) fn player_with_a_great_horn(it: &mut Solid, color: Color) {
    boxes(
        it,
        WOOD,
        &[
            [0.0, 0.0, 0.0, 0.5, 0.7, 0.5],
            [0.0, 0.7, 0.0, 0.54, 0.03, 0.54],
        ],
    );
    boxes(it, shade(WOOD, 0.8), &[[0.0, 0.73, 0.0, 0.42, 0.16, 0.4]]);
    cans(it, DARK, &[[0.0, 0.89, -0.02, 0.16, 0.02]]);
    cans(it, RED, &[[0.0, 0.91, -0.02, 0.05, 0.003]]);
    it.pipe(
        &[
            at(0.16, 0.9, 0.12),
            at(0.18, 1.05, 0.16),
            at(0.12, 1.14, 0.14),
            at(0.04, 1.16, 0.06),
        ],
        0.02,
        6,
        color,
    );
    it.turned(
        (at(0.05, 1.17, 0.08), at(-0.25, 0.55, -0.75)),
        &[
            (0.0, 0.025),
            (0.14, 0.05),
            (0.28, 0.12),
            (0.38, 0.24),
            (0.38, 0.23),
            (0.27, 0.11),
            (0.1, 0.03),
        ],
        14,
        color,
    );
    rods(
        it,
        0.008,
        STEEL,
        &[
            [0.21, 0.8, 0.0, 0.3, 0.8, 0.0],
            [0.3, 0.8, 0.0, 0.3, 0.74, 0.0],
        ],
    );
    plain(it, CREAM, &[[0.0, 0.3, -0.253, 0.24, 0.12, 0.004]]);
}

/// Crystals in a dark case.
pub(crate) fn stones_that_glow(it: &mut Solid, color: Color) {
    boxes(
        it,
        shade(DARK, 3.0),
        &[
            [0.0, 0.0, 0.0, 1.1, 0.8, 0.6],
            [0.0, 1.5, 0.0, 1.1, 0.08, 0.6],
            [0.0, 0.8, 0.28, 1.1, 0.7, 0.03],
        ],
    );
    boxes(
        it,
        BRASS,
        &[
            [0.535, 0.8, 0.285, 0.025, 0.7, 0.025],
            [-0.535, 0.8, 0.285, 0.025, 0.7, 0.025],
            [0.535, 0.8, -0.285, 0.025, 0.7, 0.025],
            [-0.535, 0.8, -0.285, 0.025, 0.7, 0.025],
        ],
    );
    for (x, tone) in [
        (-0.34_f32, color),
        (0.02, [0.05, 0.5, 0.45, 1.0]),
        (0.36, ORANGE),
    ] {
        stone(
            it,
            at(x, 0.86, 0.0),
            at(0.28, 0.14, 0.24),
            5,
            shade(DARK, 6.0),
        );
        for (sin, cos, number) in turns(7) {
            let out = if number % 2 == 0 { 0.5 } else { 0.25 };
            it.turned(
                (
                    at(x + sin * 0.04, 0.88, cos * 0.04),
                    at(sin * out, 1.0, cos * out),
                ),
                &[
                    (0.0, 0.026),
                    (0.12 + f32::from(number % 3) * 0.05, 0.026),
                    (0.17 + f32::from(number % 3) * 0.05, 0.0),
                ],
                6,
                shade(tone, 0.9 + f32::from(number % 3) * 0.2),
            );
        }
    }
    plain(it, GLOW, &[[0.0, 1.495, 0.0, 0.9, 0.005, 0.06]]);
}

/// The eggs of a dinosaur in their nest.
pub(crate) fn nest_of_great_eggs(it: &mut Solid, color: Color) {
    boxes(it, shade(DARK, 3.0), &[[0.0, 0.0, 0.0, 1.3, 0.4, 1.0]]);
    it.ball(at(0.0, 0.4, 0.0), at(1.16, 0.22, 0.86), 14, &|way| {
        shade(SAND, 0.75 + way.x.abs() * 0.3)
    });
    for (sin, cos, number) in turns(6) {
        it.placed(
            at(sin * 0.3, 0.55, cos * 0.22),
            ow_math::Quat::from_axis_angle(at(cos, 0.0, -sin), 0.6),
            |it| {
                it.ball(Vec3::ZERO, at(0.2, 0.32, 0.2), 10, &|way| {
                    shade(color, 0.9 + (way.y * 9.0 + f32::from(number)).sin() * 0.12)
                });
            },
        );
    }
    it.ball(at(0.0, 0.56, 0.0), at(0.22, 0.22, 0.2), 10, &|_| color);
    two_sided(
        it,
        &[
            at(-0.08, 0.64, -0.06),
            at(0.0, 0.72, -0.02),
            at(0.08, 0.65, -0.06),
            at(0.03, 0.6, -0.09),
        ],
        CREAM,
    );
    plain(it, CREAM, &[[0.0, 0.14, -0.503, 0.6, 0.16, 0.004]]);
}

/// Keys and letters for every room of a hotel.
pub(crate) fn wall_of_keys_and_letters(it: &mut Solid, color: Color) {
    boxes(
        it,
        color,
        &[
            [0.0, 0.5, 0.1, 1.3, 1.3, 0.03],
            [0.0, 0.5, 0.0, 1.34, 0.04, 0.24],
            [0.0, 1.78, 0.0, 1.34, 0.05, 0.24],
        ],
    );
    boxes(
        it,
        color,
        &[
            [0.65, 0.5, 0.0, 0.03, 1.3, 0.22],
            [-0.65, 0.5, 0.0, 0.03, 1.3, 0.22],
        ],
    );
    for (x, y, number) in each(6, 4) {
        let (x, y) = (x * 0.213, 1.16 + y * 0.31);
        plain(
            it,
            shade(color, 0.9),
            &[
                [x - 0.1065, y - 0.155, 0.0, 0.014, 0.31, 0.2],
                [x, y - 0.155, 0.0, 0.2, 0.014, 0.2],
            ],
        );
        rods(it, 0.003, BRASS, &[[x, y + 0.1, -0.02, x, y + 0.06, -0.04]]);
        if number % 3 != 1 {
            plain(it, BRASS, &[[x, y + 0.03, -0.04, 0.03, 0.03, 0.004]]);
            plain(it, BRASS, &[[x, y - 0.03, -0.04, 0.008, 0.06, 0.004]]);
            plain(it, RED, &[[x + 0.02, y - 0.05, -0.04, 0.03, 0.06, 0.008]]);
        }
        if number % 4 == 2 {
            boxes(it, WHITE, &[[x, y - 0.14, 0.0, 0.012, 0.12, 0.16]]);
        }
    }
    boxes(it, shade(color, 0.8), &[[0.0, 0.0, 0.0, 1.2, 0.5, 0.2]]);
}

/// A small tent with cushions to read in.
pub(crate) fn tent_for_reading(it: &mut Solid, color: Color) {
    for (sin, cos, _) in turns(4) {
        let (a, b) = (sin * 0.7 + cos * 0.7, cos * 0.7 - sin * 0.7);
        rods(
            it,
            0.02,
            shade(WOOD, 1.5),
            &[[a * 0.9, 0.0, b * 0.9, -a * 0.08, 1.95, -b * 0.08]],
        );
    }
    two_sided(
        it,
        &[
            at(-0.62, 0.0, 0.62),
            at(0.62, 0.0, 0.62),
            at(0.0, 1.75, 0.0),
        ],
        color,
    );
    two_sided(
        it,
        &[
            at(-0.62, 0.0, 0.62),
            at(-0.62, 0.0, -0.62),
            at(0.0, 1.75, 0.0),
        ],
        shade(color, 0.9),
    );
    two_sided(
        it,
        &[
            at(0.62, 0.0, 0.62),
            at(0.62, 0.0, -0.62),
            at(0.0, 1.75, 0.0),
        ],
        shade(color, 0.9),
    );
    two_sided(
        it,
        &[
            at(-0.62, 0.0, -0.62),
            at(-0.34, 0.0, -0.64),
            at(0.0, 1.75, 0.0),
        ],
        color,
    );
    two_sided(
        it,
        &[
            at(0.62, 0.0, -0.62),
            at(0.34, 0.0, -0.64),
            at(0.0, 1.75, 0.0),
        ],
        color,
    );
    it.bevelled(at(0.0, 0.07, 0.0), at(0.9, 0.14, 0.9), 0.05, BLUE);
    it.bevelled(at(0.15, 0.22, 0.2), at(0.34, 0.16, 0.34), 0.06, RED);
    boxes(it, WHITE, &[[-0.2, 0.141, -0.15, 0.26, 0.03, 0.18]]);
    settle(it);
}

/// Newspapers that hang from sticks.
pub(crate) fn newspapers_on_sticks(it: &mut Solid, color: Color) {
    boxes(
        it,
        color,
        &[
            [0.46, 0.0, 0.0, 0.05, 1.3, 0.05],
            [-0.46, 0.0, 0.0, 0.05, 1.3, 0.05],
            [0.46, 0.0, 0.0, 0.05, 0.05, 0.5],
            [-0.46, 0.0, 0.0, 0.05, 0.05, 0.5],
        ],
    );
    boxes(
        it,
        color,
        &[
            [0.46, 1.25, 0.0, 0.05, 0.05, 0.4],
            [-0.46, 1.25, 0.0, 0.05, 0.05, 0.4],
        ],
    );
    for (_, z, number) in each(1, 5) {
        let z = z * 0.08;
        rods(
            it,
            0.011,
            shade(WOOD, 1.5),
            &[[-0.48, 1.31, z, 0.48, 1.31, z]],
        );
        two_sided(
            it,
            &[
                at(-0.4, 1.3, z - 0.012),
                at(0.36, 1.3, z - 0.012),
                at(0.36, 0.76, z - 0.02),
                at(-0.4, 0.76, z - 0.02),
            ],
            shade(WHITE, 0.9),
        );
        two_sided(
            it,
            &[
                at(-0.4, 1.3, z + 0.012),
                at(0.36, 1.3, z + 0.012),
                at(0.36, 0.8, z + 0.018),
                at(-0.4, 0.8, z + 0.018),
            ],
            shade(WHITE, 0.8),
        );
        if number == 0 {
            plain(
                it,
                shade(DARK, 3.0),
                &[
                    [-0.02, 1.17, z - 0.022, 0.66, 0.07, 0.002],
                    [0.17, 0.86, z - 0.024, 0.28, 0.24, 0.002],
                ],
            );
            for level in 0..6_u8 {
                plain(
                    it,
                    shade(DARK, 6.0),
                    &[[
                        -0.2,
                        0.86 + f32::from(level) * 0.045,
                        z - 0.023,
                        0.3,
                        0.014,
                        0.002,
                    ]],
                );
            }
        }
    }
    boxes(it, color, &[[0.0, 0.2, 0.0, 0.9, 0.03, 0.36]]);
    boxes(it, CREAM, &[[0.0, 0.23, 0.0, 0.6, 0.08, 0.3]]);
}

/// A tall desk with forms and pens on chains.
pub(crate) fn desk_for_forms(it: &mut Solid, color: Color) {
    boxes(
        it,
        color,
        &[
            [0.0, 0.0, 0.0, 0.5, 0.06, 0.4],
            [0.0, 0.06, 0.0, 0.2, 0.94, 0.16],
        ],
    );
    two_sided(
        it,
        &[
            at(-0.55, 1.0, -0.25),
            at(0.55, 1.0, -0.25),
            at(0.55, 1.1, 0.2),
            at(-0.55, 1.1, 0.2),
        ],
        shade(color, 1.2),
    );
    boxes(it, color, &[[0.0, 0.96, -0.02, 1.1, 0.04, 0.42]]);
    boxes(it, color, &[[0.0, 1.08, 0.2, 1.1, 0.26, 0.03]]);
    for (x, _, number) in each(4, 1) {
        boxes(
            it,
            shade(color, 1.3),
            &[[x * 0.25, 1.12, 0.16, 0.22, 0.02, 0.06]],
        );
        boxes(
            it,
            [WHITE, YELLOW, PINK, WHITE][usize::from(number)],
            &[[x * 0.25, 1.14, 0.165, 0.18, 0.14, 0.03]],
        );
    }
    for x in [-0.34_f32, 0.34] {
        cans(it, BRASS, &[[x, 1.03, -0.1, 0.03, 0.03]]);
        rods(it, 0.006, DARK, &[[x, 1.04, -0.1, x + 0.07, 1.19, -0.06]]);
        it.pipe(
            &[
                at(x + 0.07, 1.19, -0.06),
                at(x + 0.12, 1.1, -0.1),
                at(x + 0.1, 1.06, -0.12),
                at(x + 0.03, 1.04, -0.1),
            ],
            0.003,
            6,
            BRASS,
        );
    }
    two_sided(
        it,
        &[
            at(-0.12, 1.03, -0.17),
            at(0.1, 1.03, -0.17),
            at(0.1, 1.08, 0.05),
            at(-0.12, 1.08, 0.05),
        ],
        WHITE,
    );
}

/// A map of the town with lamps that show a fire.
pub(crate) fn map_with_small_lamps(it: &mut Solid, color: Color) {
    boxes(it, color, &[[0.0, 0.6, 0.03, 1.5, 1.1, 0.05]]);
    boxes(it, CREAM, &[[0.0, 0.65, 0.0, 1.4, 1.0, 0.02]]);
    for (x, _, number) in each(7, 1) {
        plain(
            it,
            STEEL,
            &[[
                x * 0.19 + 0.02,
                0.67,
                -0.012,
                0.012 + f32::from(number % 3) * 0.008,
                0.96,
                0.002,
            ]],
        );
    }
    for (_, y, number) in each(1, 5) {
        plain(
            it,
            STEEL,
            &[[
                0.0,
                1.14 + y * 0.19,
                -0.013,
                1.36,
                0.012 + f32::from(number % 2) * 0.01,
                0.002,
            ]],
        );
    }
    plain(it, BLUE, &[[0.56, 0.66, -0.011, 0.26, 0.98, 0.002]]);
    plain(
        it,
        GREEN,
        &[
            [-0.3, 0.95, -0.014, 0.16, 0.15, 0.002],
            [0.14, 1.33, -0.014, 0.14, 0.12, 0.002],
        ],
    );
    for number in 0..9_u8 {
        let (a, b) = strewn(number);
        orbs(
            it,
            if number == 3 {
                [1.0, 0.08, 0.04, 1.0]
            } else {
                shade(GREEN, 0.6)
            },
            &[[a * 1.0 - 0.66, 0.74 + b * 0.8, -0.02, 0.03, 0.03, 0.02]],
        );
    }
    boxes(it, shade(DARK, 3.0), &[[0.0, 0.5, -0.06, 1.5, 0.1, 0.24]]);
    boxes(
        it,
        WOOD,
        &[
            [0.6, 0.0, 0.0, 0.08, 0.52, 0.2],
            [-0.6, 0.0, 0.0, 0.08, 0.52, 0.2],
        ],
    );
    boxes(it, RED, &[[0.5, 0.6, -0.08, 0.2, 0.1, 0.12]]);
}

/// A mirror with a bar to dance at.
pub(crate) fn wall_of_mirrors_with_a_bar(it: &mut Solid, color: Color) {
    boxes(it, shade(PANE, 1.1), &[[0.0, 0.1, 0.1, 2.0, 2.0, 0.02]]);
    boxes(
        it,
        color,
        &[
            [0.0, 0.05, 0.1, 2.06, 0.05, 0.05],
            [0.0, 2.1, 0.1, 2.06, 0.05, 0.05],
        ],
    );
    boxes(
        it,
        color,
        &[
            [1.01, 0.05, 0.1, 0.04, 2.1, 0.05],
            [-1.01, 0.05, 0.1, 0.04, 2.1, 0.05],
            [0.34, 0.1, 0.088, 0.01, 2.0, 0.01],
            [-0.34, 0.1, 0.088, 0.01, 2.0, 0.01],
        ],
    );
    rods(
        it,
        0.022,
        color,
        &[
            [-0.95, 1.05, -0.1, 0.95, 1.05, -0.1],
            [-0.95, 0.75, -0.1, 0.95, 0.75, -0.1],
        ],
    );
    boxes(
        it,
        IRON,
        &[
            [0.7, 0.0, -0.05, 0.05, 1.1, 0.05],
            [-0.7, 0.0, -0.05, 0.05, 1.1, 0.05],
            [0.7, 0.0, -0.05, 0.06, 0.04, 0.3],
            [-0.7, 0.0, -0.05, 0.06, 0.04, 0.3],
        ],
    );
}

/// A table of bells to ring by hand.
pub(crate) fn bells_to_ring_by_hand(it: &mut Solid, color: Color) {
    boxes(it, shade(RED, 0.8), &[[0.0, 0.0, 0.0, 1.5, 0.84, 0.46]]);
    boxes(it, color, &[[0.0, 0.84, 0.0, 1.56, 0.04, 0.52]]);
    for (x, z, number) in each(8, 2) {
        let size = 0.05 - f32::from(number % 8) * 0.003;
        let (x, z) = (x * 0.18, z * 0.2);
        upright(
            it,
            at(x, 0.88, z),
            &[
                (0.0, size),
                (0.02, size * 0.8),
                (0.07, size * 0.6),
                (0.09, 0.01),
            ],
            10,
            BRASS,
        );
        boxes(it, DARK, &[[x, 0.97, z, 0.016, 0.07, 0.012]]);
    }
}

/// A heavy ball that swings in a ring of pins.
pub(crate) fn ball_on_a_long_wire(it: &mut Solid, color: Color) {
    cans(it, shade(DARK, 3.0), &[[0.0, 0.0, 0.0, 0.6, 0.1]]);
    rings(it, Vec3::Y, (0.56, 0.02), color, &[[0.0, 0.12, 0.0]]);
    for (sin, cos, _) in turns(24) {
        pegs(it, color, &[[sin * 0.45, 0.1, cos * 0.45, 0.012, 0.07]]);
    }
    rods(it, 0.005, STEEL, &[[0.0, 2.2, 0.0, 0.2, 0.4, 0.1]]);
    it.ball(at(0.21, 0.32, 0.105), at(0.22, 0.22, 0.22), 14, &|_| color);
    rods(
        it,
        0.02,
        shade(DARK, 4.0),
        &[
            [0.42, 0.1, 0.42, 0.05, 2.25, 0.05],
            [-0.42, 0.1, 0.42, -0.05, 2.25, 0.05],
            [0.42, 0.1, -0.42, 0.05, 2.25, -0.05],
            [-0.42, 0.1, -0.42, -0.05, 2.25, -0.05],
        ],
    );
    cans(it, shade(DARK, 4.0), &[[0.0, 2.2, 0.0, 0.09, 0.06]]);
}

/// A frame full of living plants.
pub(crate) fn wall_of_living_plants(it: &mut Solid, color: Color) {
    boxes(
        it,
        color,
        &[
            [0.0, 0.1, 0.1, 1.5, 1.9, 0.08],
            [0.0, 0.0, 0.04, 1.5, 0.1, 0.24],
        ],
    );
    for (x, y, number) in each(5, 5) {
        let (a, b) = strewn(number);
        stone(
            it,
            at(x * 0.29 + a * 0.05, 1.06 + y * 0.36 + b * 0.05, 0.03),
            at(0.36, 0.4, 0.18),
            2,
            if number % 4 == 0 {
                SAGE
            } else if number % 3 == 0 {
                shade(LEAF, 2.4)
            } else {
                shade(GREEN, 0.7 + b * 0.6)
            },
        );
        if number % 4 == 1 {
            beads(
                it,
                PINK,
                &[[x * 0.29, 1.06 + y * 0.36, -0.07, 0.07, 0.07, 0.05]],
            );
        }
    }
}

/// Combs, brushes and scissors in order.
pub(crate) fn combs_and_scissors_on_a_wall(it: &mut Solid, color: Color) {
    boxes(it, color, &[[0.0, 0.7, 0.06, 1.0, 0.8, 0.03]]);
    boxes(it, color, &[[0.0, 0.66, -0.02, 1.04, 0.04, 0.2]]);
    for (x, _, number) in each(6, 1) {
        let x = x * 0.15;
        if number % 3 == 0 {
            hoops(
                it,
                Vec3::Z,
                (0.025, 0.006),
                DARK,
                &[[x - 0.025, 1.16, 0.03], [x + 0.025, 1.16, 0.03]],
            );
            two_sided(
                it,
                &[
                    at(x - 0.02, 1.18, 0.035),
                    at(x - 0.005, 1.18, 0.035),
                    at(x + 0.015, 1.34, 0.035),
                ],
                STEEL,
            );
            two_sided(
                it,
                &[
                    at(x + 0.02, 1.18, 0.035),
                    at(x + 0.005, 1.18, 0.035),
                    at(x - 0.015, 1.34, 0.035),
                ],
                STEEL,
            );
        } else if number % 3 == 1 {
            plain(it, DARK, &[[x, 1.1, 0.035, 0.05, 0.2, 0.01]]);
            for level in 0..8_u8 {
                plain(
                    it,
                    DARK,
                    &[[
                        x + 0.035,
                        1.11 + f32::from(level) * 0.022,
                        0.035,
                        0.03,
                        0.008,
                        0.006,
                    ]],
                );
            }
        } else {
            rods(it, 0.012, RED, &[[x, 1.1, 0.03, x, 1.2, 0.03]]);
            it.turned(
                (at(x, 1.2, 0.03), Vec3::Y),
                &[(0.0, 0.03), (0.12, 0.03)],
                9,
                DARK,
            );
        }
    }
    for (x, _, number) in each(7, 1) {
        pegs(
            it,
            gay(number),
            &[[
                x * 0.13,
                0.7,
                -0.03,
                0.026,
                0.12 + f32::from(number % 3) * 0.03,
            ]],
        );
    }
    boxes(it, shade(color, 0.8), &[[0.0, 0.0, 0.03, 0.9, 0.66, 0.16]]);
}

/// A trolley of towels and slippers.
pub(crate) fn tower_of_hotel_towels(it: &mut Solid, color: Color) {
    boxes(
        it,
        BRASS,
        &[
            [0.4, 0.08, 0.2, 0.025, 1.5, 0.025],
            [-0.4, 0.08, 0.2, 0.025, 1.5, 0.025],
            [0.4, 0.08, -0.2, 0.025, 1.5, 0.025],
            [-0.4, 0.08, -0.2, 0.025, 1.5, 0.025],
        ],
    );
    wheels(
        it,
        (0.05, 0.03),
        DARK,
        &[
            [0.4, 0.05, 0.2],
            [-0.4, 0.05, 0.2],
            [0.4, 0.05, -0.2],
            [-0.4, 0.05, -0.2],
        ],
    );
    for level in 0..3_u8 {
        let y = 0.14 + f32::from(level) * 0.48;
        boxes(it, color, &[[0.0, y, 0.0, 0.84, 0.025, 0.44]]);
        for (x, _, number) in each(3, 1) {
            for more in 0..4_u8 {
                it.bevelled(
                    at(x * 0.26, y + 0.065 + f32::from(more) * 0.072, 0.0),
                    at(0.24, 0.07, 0.36),
                    0.025,
                    if (number + level) % 3 == 2 {
                        [0.35, 0.55, 0.62, 1.0]
                    } else {
                        color
                    },
                );
            }
        }
    }
    rods(
        it,
        0.014,
        BRASS,
        &[
            [-0.4, 1.56, -0.2, 0.4, 1.56, -0.2],
            [-0.4, 1.56, 0.2, 0.4, 1.56, 0.2],
        ],
    );
}
