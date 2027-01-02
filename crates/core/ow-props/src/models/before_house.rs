//! What is before a house.

use super::bits::{
    BLUE, CREAM, CRUST, DARK, EARTH, GREEN, LEAF, ORANGE, RED, SAND, YELLOW, at_each, blades,
    cut_at_ground, each, fan, gay, settle, stone, stone_as, turned, turns, two_sided, upright,
};
use super::fits::{beads, boxes, cans, labels, orbs, plain, rings, rods};
use super::parts::{BARK, PINK, SAGE, VIOLET, crown, plate, star, words};
use super::{IRON, STEEL, WHITE, at};
use crate::solid::{Color, Solid, shade};
use ow_math::Vec3;

/// A bed of gravel with cactus of three kinds.
pub(crate) fn bed_of_cactus_and_gravel(it: &mut Solid, color: Color) {
    fan(
        it,
        at(0.0, 0.03, 0.0),
        &[
            (-1.2, -0.3),
            (-0.6, -0.8),
            (0.5, -0.75),
            (1.2, -0.2),
            (1.0, 0.5),
            (0.1, 0.8),
            (-0.9, 0.55),
        ],
        0.06,
        shade(SAND, 1.1),
    );
    for (x, z, high) in [
        (-0.55_f32, 0.25_f32, 1.4_f32),
        (-0.35, 0.35, 1.0),
        (-0.72, 0.4, 0.75),
    ] {
        it.turned(
            (at(x, 0.05, z), Vec3::Y),
            &[
                (0.0, 0.09),
                (high * 0.5, 0.11),
                (high - 0.08, 0.09),
                (high, 0.02),
            ],
            8,
            color,
        );
    }
    for (x, z, s) in [
        (0.3_f32, -0.25_f32, 0.42_f32),
        (0.65, -0.05, 0.3),
        (0.05, -0.45, 0.26),
    ] {
        orbs(it, shade(color, 1.4), &[[x, s * 0.45, z, s, s * 0.95, s]]);
        for (way, _) in at_each(12) {
            if way.y > 0.0 {
                beads(
                    it,
                    YELLOW,
                    &[[
                        x + way.x * s * 0.5,
                        s * 0.45 + way.y * s * 0.48,
                        z + way.z * s * 0.5,
                        0.035,
                        0.035,
                        0.035,
                    ]],
                );
            }
        }
    }
    blades(
        it,
        at(0.55, 0.05, 0.45),
        18,
        (0.4, 0.5),
        0.05,
        shade(SAGE, 1.3),
    );
    for (number, x, z) in [
        (1_u8, -0.9_f32, -0.15_f32),
        (2, 0.95, 0.2),
        (3, -0.2, -0.05),
    ] {
        stone(
            it,
            at(x, 0.12, z),
            at(0.4, 0.3, 0.36),
            number,
            shade(CRUST, 0.9),
        );
    }
    settle(it);
}

/// A boulder with soft grasses round it.
pub(crate) fn boulder_and_grasses(it: &mut Solid, color: Color) {
    stone_as(
        it,
        at(0.0, 0.42, 0.1),
        at(1.3, 1.0, 0.95),
        (5, 10, 0.16),
        color,
    );
    for (number, x, z) in [
        (0_u8, -0.75_f32, -0.15_f32),
        (1, -0.35, -0.5),
        (2, 0.35, -0.5),
        (3, 0.8, -0.05),
        (4, 0.6, 0.55),
    ] {
        blades(
            it,
            at(x, 0.0, z),
            16,
            (0.38, 0.55 + f32::from(number % 2) * 0.12),
            0.025,
            if number % 2 == 0 {
                shade(SAGE, 1.2)
            } else {
                shade(CRUST, 1.1)
            },
        );
        for (sin, cos, _) in turns(4) {
            rods(
                it,
                0.004,
                shade(CREAM, 0.8),
                &[[x, 0.0, z, x + sin * 0.2, 0.8, z + cos * 0.2]],
            );
            beads(
                it,
                CREAM,
                &[[x + sin * 0.21, 0.84, z + cos * 0.21, 0.04, 0.14, 0.04]],
            );
        }
    }
    cut_at_ground(it);
    settle(it);
}

/// A sign on the grass that says to vote.
pub(crate) fn sign_that_says_vote(it: &mut Solid, color: Color) {
    rods(
        it,
        0.008,
        STEEL,
        &[
            [0.2, 0.0, 0.0, 0.2, 0.9, 0.0],
            [-0.2, 0.0, 0.0, -0.2, 0.9, 0.0],
        ],
    );
    boxes(it, color, &[[0.0, 0.42, 0.0, 0.62, 0.46, 0.014]]);
    labels(it, WHITE, &[[0.0, 0.65, -0.009, 0.58, 0.3]]);
    words(it, at(0.0, 0.67, -0.013), 0.17, "VOTE", RED);
    labels(it, RED, &[[0.0, 0.47, -0.009, 0.58, 0.03]]);
    for (x, _, _) in each(5, 1) {
        star(it, at(x * 0.11, 0.845, -0.01), 0.022, WHITE);
    }
}

/// A sign that is proud of a graduate.
pub(crate) fn sign_for_a_graduate(it: &mut Solid, color: Color) {
    rods(
        it,
        0.008,
        STEEL,
        &[
            [0.22, 0.0, 0.0, 0.22, 0.95, 0.0],
            [-0.22, 0.0, 0.0, -0.22, 0.95, 0.0],
        ],
    );
    boxes(it, color, &[[0.0, 0.4, 0.0, 0.7, 0.56, 0.014]]);
    labels(it, WHITE, &[[0.0, 0.68, -0.009, 0.62, 0.48]]);
    words(it, at(0.0, 0.84, -0.013), 0.08, "WELL DONE", BLUE);
    words(it, at(0.0, 0.52, -0.013), 0.085, "GRADUATE", DARK);
    two_sided(
        it,
        &[
            at(-0.16, 0.7, -0.014),
            at(0.0, 0.76, -0.014),
            at(0.16, 0.7, -0.014),
            at(0.0, 0.64, -0.014),
        ],
        DARK,
    );
    boxes(it, DARK, &[[0.0, 0.62, -0.012, 0.14, 0.06, 0.006]]);
    rods(
        it,
        0.004,
        YELLOW,
        &[
            [0.0, 0.7, -0.018, 0.12, 0.68, -0.018],
            [0.12, 0.68, -0.018, 0.12, 0.6, -0.018],
        ],
    );
    for (x, tone) in [(-0.3_f32, RED), (0.0, color), (0.3, BLUE)] {
        rods(it, 0.002, WHITE, &[[x, 0.9, 0.02, x * 1.3, 1.4, 0.02]]);
        orbs(it, tone, &[[x * 1.3, 1.55, 0.02, 0.22, 0.28, 0.22]]);
    }
}

/// A small sign that says the house has an alarm.
pub(crate) fn sign_of_an_alarm_firm(it: &mut Solid, color: Color) {
    rods(it, 0.012, STEEL, &[[0.0, 0.0, 0.012, 0.0, 0.7, 0.012]]);
    plate(
        it,
        at(0.0, 0.62, 0.0),
        &[
            (0.0, 0.16),
            (0.14, 0.11),
            (0.13, -0.06),
            (0.0, -0.17),
            (-0.13, -0.06),
            (-0.14, 0.11),
        ],
        (color, WHITE),
    );
    words(it, at(0.0, 0.65, -0.008), 0.05, "ALARM", WHITE);
    words(it, at(0.0, 0.57, -0.008), 0.04, "24 H", WHITE);
    crown(it, at(0.18, 0.1, 0.1), at(0.3, 0.22, 0.3), 3, LEAF);
    settle(it);
}

/// Roses inside a low white fence.
pub(crate) fn roses_in_a_little_fence(it: &mut Solid, color: Color) {
    for (sin, cos, _) in turns(14) {
        turned(
            it,
            at(sin * 0.62, 0.0, cos * 0.62),
            (Vec3::Y, sin.atan2(cos)),
            |it| {
                plain(it, WHITE, &[[0.0, 0.0, 0.0, 0.09, 0.34, 0.02]]);
            },
        );
    }
    for y in [0.1_f32, 0.25] {
        rings(it, Vec3::Y, (0.61, 0.012), WHITE, &[[0.0, y, 0.0]]);
    }
    cans(it, EARTH, &[[0.0, 0.0, 0.0, 0.58, 0.05]]);
    for (number, x, z) in [
        (0_u8, 0.0_f32, 0.25_f32),
        (1, -0.25, -0.15),
        (2, 0.25, -0.15),
    ] {
        rods(it, 0.02, BARK, &[[x, 0.05, z, x, 0.5, z]]);
        crown(it, at(x, 0.5, z), at(0.45, 0.45, 0.45), 3, LEAF);
        for (way, piece) in at_each(8) {
            if way.y > -0.4 {
                beads(
                    it,
                    if (piece + number) % 4 == 0 {
                        PINK
                    } else {
                        color
                    },
                    &[[
                        x + way.x * 0.24,
                        0.54 + way.y * 0.24,
                        z + way.z * 0.24,
                        0.11,
                        0.09,
                        0.11,
                    ]],
                );
            }
        }
    }
}

/// Stones that children painted, in a row.
pub(crate) fn painted_stones_in_a_row(it: &mut Solid, color: Color) {
    for (x, _, number) in each(7, 1) {
        let tone = [color, RED, YELLOW, GREEN, VIOLET, ORANGE, PINK][usize::from(number)];
        orbs(
            it,
            tone,
            &[[
                x * 0.2,
                0.06,
                f32::from(number % 2) * 0.05,
                0.18,
                0.13,
                0.15,
            ]],
        );
        if number % 3 == 0 {
            beads(
                it,
                WHITE,
                &[
                    [
                        x * 0.2 - 0.03,
                        0.09,
                        f32::from(number % 2) * 0.05 - 0.06,
                        0.035,
                        0.035,
                        0.03,
                    ],
                    [
                        x * 0.2 + 0.03,
                        0.09,
                        f32::from(number % 2) * 0.05 - 0.06,
                        0.035,
                        0.035,
                        0.03,
                    ],
                ],
            );
        } else {
            beads(
                it,
                WHITE,
                &[
                    [
                        x * 0.2,
                        0.125,
                        f32::from(number % 2) * 0.05,
                        0.05,
                        0.02,
                        0.05,
                    ],
                    [
                        x * 0.2 + 0.05,
                        0.11,
                        f32::from(number % 2) * 0.05,
                        0.03,
                        0.03,
                        0.03,
                    ],
                    [
                        x * 0.2 - 0.05,
                        0.11,
                        f32::from(number % 2) * 0.05,
                        0.03,
                        0.03,
                        0.03,
                    ],
                ],
            );
        }
    }
    settle(it);
}

/// A plaster goose in a coat and bonnet.
pub(crate) fn goose_in_a_bonnet(it: &mut Solid, color: Color) {
    orbs(it, color, &[[0.0, 0.2, 0.05, 0.28, 0.32, 0.42]]);
    it.pipe(
        &[
            at(0.0, 0.3, -0.08),
            at(0.0, 0.46, -0.14),
            at(0.0, 0.6, -0.13),
        ],
        0.05,
        6,
        color,
    );
    orbs(it, color, &[[0.0, 0.63, -0.15, 0.13, 0.13, 0.16]]);
    two_sided(
        it,
        &[
            at(-0.03, 0.63, -0.22),
            at(0.03, 0.63, -0.22),
            at(0.0, 0.6, -0.33),
        ],
        ORANGE,
    );
    two_sided(
        it,
        &[
            at(-0.03, 0.6, -0.21),
            at(0.03, 0.6, -0.21),
            at(0.0, 0.6, -0.33),
        ],
        shade(ORANGE, 0.8),
    );
    orbs(
        it,
        DARK,
        &[
            [0.055, 0.655, -0.19, 0.02, 0.025, 0.02],
            [-0.055, 0.655, -0.19, 0.02, 0.025, 0.02],
        ],
    );
    upright(
        it,
        at(0.0, 0.17, 0.04),
        &[(0.0, 0.23), (0.12, 0.2), (0.24, 0.1), (0.28, 0.07)],
        12,
        BLUE,
    );
    it.turned(
        (at(0.0, 0.66, -0.13), at(0.0, 0.5, 0.8)),
        &[(0.0, 0.14), (0.02, 0.09), (0.1, 0.07), (0.13, 0.02)],
        12,
        BLUE,
    );
    orbs(
        it,
        ORANGE,
        &[
            [0.07, 0.02, -0.05, 0.1, 0.04, 0.16],
            [-0.07, 0.02, -0.05, 0.1, 0.04, 0.16],
        ],
    );
    beads(it, YELLOW, &[[0.0, 0.42, -0.19, 0.05, 0.05, 0.03]]);
    cut_at_ground(it);
    settle(it);
}

/// Three round planters, one on another.
pub(crate) fn planter_in_three_rounds(it: &mut Solid, color: Color) {
    for level in 0..3_u8 {
        let (y, r) = (f32::from(level) * 0.28, 0.72 - f32::from(level) * 0.22);
        cans(
            it,
            shade(color, 0.9 + f32::from(level) * 0.1),
            &[[0.0, y, 0.0, r, 0.3]],
        );
        rings(
            it,
            Vec3::Y,
            (r, 0.016),
            IRON,
            &[[0.0, y + 0.06, 0.0], [0.0, y + 0.24, 0.0]],
        );
        cans(it, EARTH, &[[0.0, y + 0.3, 0.0, r - 0.05, 0.01]]);
        for (sin, cos, number) in turns(9 - level * 2) {
            let far = r - 0.11;
            stone_as(
                it,
                at(sin * far, y + 0.37, cos * far),
                at(0.3, 0.22, 0.3),
                (number, 4, 0.3),
                shade(LEAF, 1.2),
            );
            beads(
                it,
                gay(number + level),
                &[[sin * far, y + 0.48, cos * far, 0.1, 0.08, 0.1]],
            );
        }
    }
}
