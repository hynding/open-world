//! Small goods for shelves.

use super::bits::{
    BLUE, BRASS, CREAM, DARK, GREEN, PANE, RED, YELLOW, each, gay, settle, turns, two_sided,
    upright,
};
use super::fits::{beads, boxes, cans, hoops, orbs, pegs, plain, rings, rods};
use super::parts::{PINK, words};
use super::{STEEL, WHITE, at};
use crate::glow::SCREEN;
use crate::solid::{Color, Solid, shade};
use ow_math::Vec3;

/// Soap for dishes with sponges.
pub(crate) fn soap_and_sponges(it: &mut Solid, color: Color) {
    it.turned(
        (at(-0.06, 0.0, 0.0), Vec3::Y),
        &[(0.0, 0.035), (0.13, 0.035), (0.17, 0.014), (0.19, 0.014)],
        10,
        color,
    );
    pegs(it, WHITE, &[[-0.06, 0.19, 0.0, 0.012, 0.03]]);
    plain(it, WHITE, &[[-0.06, 0.05, -0.034, 0.045, 0.05, 0.003]]);
    for level in 0..3_u8 {
        boxes(
            it,
            YELLOW,
            &[[0.06, f32::from(level) * 0.05, 0.0, 0.11, 0.032, 0.07]],
        );
        boxes(
            it,
            GREEN,
            &[[
                0.06,
                0.032 + f32::from(level) * 0.05,
                0.0,
                0.11,
                0.014,
                0.07,
            ]],
        );
    }
}

/// A pack of nappies.
pub(crate) fn pack_of_nappies(it: &mut Solid, color: Color) {
    it.bevelled(at(0.0, 0.14, 0.0), at(0.3, 0.27, 0.18), 0.03, color);
    plain(it, WHITE, &[[0.0, 0.05, -0.092, 0.2, 0.12, 0.003]]);
    orbs(
        it,
        shade(PINK, 1.3),
        &[[0.0, 0.19, -0.085, 0.08, 0.09, 0.03]],
    );
    orbs(it, shade(PINK, 1.3), &[[0.0, 0.1, -0.085, 0.1, 0.08, 0.03]]);
    rods(it, 0.012, WHITE, &[[-0.05, 0.28, 0.0, 0.05, 0.28, 0.0]]);
    settle(it);
}

/// Rolls of tape in several colours.
pub(crate) fn rolls_of_tape(it: &mut Solid, color: Color) {
    for (x, number) in [(-0.1_f32, 0_u8), (0.0, 1), (0.1, 2)] {
        for level in 0..3_u8 {
            let y = f32::from(level) * 0.045;
            it.turned(
                (at(x, y, 0.0), Vec3::Y),
                &[
                    (0.0, 0.025),
                    (0.0, 0.045),
                    (0.042, 0.045),
                    (0.042, 0.025),
                    (0.0, 0.025),
                ],
                13,
                if (number + level) % 2 == 0 {
                    color
                } else {
                    gay(number + level)
                },
            );
        }
    }
}

/// Padlocks and their keys.
pub(crate) fn padlocks_on_a_card(it: &mut Solid, color: Color) {
    boxes(it, BLUE, &[[0.0, 0.0, 0.03, 0.22, 0.24, 0.006]]);
    for (x, y, _) in each(2, 2) {
        let (x, y) = (x * 0.1, 0.05 + 0.055 + y * 0.11);
        boxes(it, color, &[[x, y - 0.035, 0.01, 0.05, 0.04, 0.022]]);
        it.pipe(
            &[
                at(x - 0.016, y, 0.01),
                at(x - 0.016, y + 0.025, 0.01),
                at(x, y + 0.035, 0.01),
                at(x + 0.016, y + 0.025, 0.01),
                at(x + 0.016, y, 0.01),
            ],
            0.005,
            6,
            STEEL,
        );
        plain(it, DARK, &[[x, y - 0.02, -0.002, 0.006, 0.012, 0.003]]);
    }
    two_sided(
        it,
        &[
            at(-0.1, 0.0, 0.027),
            at(0.1, 0.0, 0.027),
            at(0.1, 0.012, 0.0),
            at(-0.1, 0.012, 0.0),
        ],
        shade(color, 0.8),
    );
    settle(it);
}

/// Goggles and a cap for swimming.
pub(crate) fn goggles_and_cap(it: &mut Solid, color: Color) {
    it.ball(at(0.0, 0.07, 0.03), at(0.18, 0.2, 0.2), 12, &|_| color);
    orbs(
        it,
        DARK,
        &[
            [0.035, 0.07, -0.07, 0.05, 0.04, 0.03],
            [-0.035, 0.07, -0.07, 0.05, 0.04, 0.03],
        ],
    );
    rings(
        it,
        Vec3::Z,
        (0.024, 0.005),
        RED,
        &[[0.035, 0.07, -0.08], [-0.035, 0.07, -0.08]],
    );
    rings(it, Vec3::Y, (0.1, 0.005), RED, &[[0.0, 0.075, 0.03]]);
    settle(it);
}

/// Steel flasks for water.
pub(crate) fn water_flasks(it: &mut Solid, color: Color) {
    for (x, _, number) in each(3, 1) {
        let tone = [color, STEEL, RED][usize::from(number)];
        let high = 0.2 + f32::from(number % 2) * 0.05;
        it.turned(
            (at(x * 0.09, 0.0, 0.0), Vec3::Y),
            &[
                (0.0, 0.034),
                (0.01, 0.037),
                (high * 0.8, 0.037),
                (high * 0.92, 0.022),
                (high, 0.022),
            ],
            11,
            tone,
        );
        cans(it, DARK, &[[x * 0.09, high, 0.0, 0.025, 0.03]]);
        rings(
            it,
            Vec3::X,
            (0.018, 0.004),
            DARK,
            &[[x * 0.09, high + 0.04, 0.0]],
        );
    }
}

/// Balls of wool.
pub(crate) fn balls_of_wool(it: &mut Solid, color: Color) {
    for (x, y, z, number) in [
        (-0.1_f32, 0.05_f32, 0.0_f32, 0_u8),
        (0.0, 0.05, 0.02, 1),
        (0.1, 0.05, 0.0, 2),
        (-0.05, 0.13, 0.01, 3),
        (0.05, 0.13, 0.01, 4),
    ] {
        let tone = if number % 2 == 0 {
            color
        } else {
            gay(number + 1)
        };
        it.ball(at(x, y, z), at(0.1, 0.1, 0.1), 9, &|_| tone);
        hoops(it, Vec3::X, (0.051, 0.004), shade(tone, 0.8), &[[x, y, z]]);
        hoops(it, Vec3::Z, (0.051, 0.004), shade(tone, 0.75), &[[x, y, z]]);
        boxes(it, WHITE, &[[x, y - 0.02, z - 0.052, 0.05, 0.03, 0.006]]);
    }
    settle(it);
}

/// A box of thread, buttons and scissors.
pub(crate) fn box_for_sewing(it: &mut Solid, color: Color) {
    boxes(it, color, &[[0.0, 0.0, 0.0, 0.26, 0.08, 0.18]]);
    two_sided(
        it,
        &[
            at(-0.13, 0.08, 0.09),
            at(0.13, 0.08, 0.09),
            at(0.13, 0.23, 0.15),
            at(-0.13, 0.23, 0.15),
        ],
        shade(color, 0.9),
    );
    for (x, _, number) in each(5, 1) {
        pegs(it, gay(number), &[[x * 0.045, 0.08, 0.045, 0.016, 0.045]]);
        pegs(it, WHITE, &[[x * 0.045, 0.125, 0.045, 0.018, 0.005]]);
    }
    for (x, _, number) in each(6, 1) {
        pegs(
            it,
            gay(number + 2),
            &[[x * 0.03 - 0.02, 0.082, -0.02, 0.01, 0.004]],
        );
    }
    hoops(
        it,
        Vec3::Y,
        (0.018, 0.004),
        RED,
        &[[0.07, 0.09, -0.06], [0.04, 0.09, -0.06]],
    );
    two_sided(
        it,
        &[
            at(0.05, 0.09, -0.045),
            at(0.06, 0.09, -0.045),
            at(0.0, 0.09, 0.02),
        ],
        STEEL,
    );
}

/// Folded towels in a stack.
pub(crate) fn stack_of_towels(it: &mut Solid, color: Color) {
    for level in 0..5_u8 {
        it.bevelled(
            at(0.0, 0.03 + f32::from(level) * 0.06, 0.0),
            at(0.3, 0.06, 0.24),
            0.022,
            if level % 2 == 0 {
                color
            } else {
                shade(color, 1.35)
            },
        );
        plain(
            it,
            WHITE,
            &[[
                0.0,
                0.016 + f32::from(level) * 0.06,
                -0.121,
                0.26,
                0.008,
                0.003,
            ]],
        );
    }
}

/// Belts rolled up.
pub(crate) fn belts_in_rolls(it: &mut Solid, color: Color) {
    for (x, number) in [(-0.1_f32, 0_u8), (0.0, 1), (0.1, 2)] {
        let tone = if number == 1 { DARK } else { color };
        for (wide, _) in [(0.044_f32, 0), (0.032, 0), (0.02, 0)] {
            it.turned(
                (at(x, 0.0, 0.0), Vec3::Y),
                &[
                    (0.0, wide - 0.006),
                    (0.0, wide),
                    (0.04, wide),
                    (0.04, wide - 0.006),
                    (0.0, wide - 0.006),
                ],
                13,
                tone,
            );
        }
        boxes(it, BRASS, &[[x, 0.003, -0.046, 0.036, 0.034, 0.006]]);
    }
}

/// A backpack for school.
pub(crate) fn school_backpack(it: &mut Solid, color: Color) {
    it.bevelled(at(0.0, 0.17, 0.0), at(0.28, 0.34, 0.16), 0.06, color);
    it.bevelled(
        at(0.0, 0.11, -0.09),
        at(0.22, 0.18, 0.07),
        0.03,
        shade(color, 0.75),
    );
    plain(
        it,
        YELLOW,
        &[
            [0.0, 0.19, -0.127, 0.18, 0.008, 0.004],
            [0.0, 0.28, -0.083, 0.22, 0.008, 0.006],
        ],
    );
    rings(it, Vec3::Z, (0.035, 0.008), DARK, &[[0.0, 0.35, 0.03]]);
    it.pipe(
        &[
            at(0.08, 0.3, 0.08),
            at(0.1, 0.18, 0.12),
            at(0.08, 0.04, 0.08),
        ],
        0.014,
        6,
        DARK,
    );
    settle(it);
}

/// A box of bricks with a picture of a house.
pub(crate) fn kit_of_bricks(it: &mut Solid, color: Color) {
    boxes(it, color, &[[0.0, 0.0, 0.0, 0.32, 0.24, 0.07]]);
    plain(it, YELLOW, &[[0.0, 0.03, -0.037, 0.28, 0.15, 0.003]]);
    plain(it, WHITE, &[[0.03, 0.05, -0.04, 0.12, 0.07, 0.003]]);
    two_sided(
        it,
        &[
            at(-0.045, 0.12, -0.042),
            at(0.105, 0.12, -0.042),
            at(0.03, 0.165, -0.042),
        ],
        RED,
    );
    plain(it, BLUE, &[[0.03, 0.05, -0.043, 0.03, 0.045, 0.003]]);
    plain(it, GREEN, &[[0.0, 0.04, -0.041, 0.26, 0.012, 0.003]]);
    words(it, at(0.0, 0.212, -0.037), 0.034, "BRICKS", WHITE);
}

/// A jar of glass marbles.
pub(crate) fn jar_of_marbles(it: &mut Solid, color: Color) {
    cans(it, BRASS, &[[0.0, 0.15, 0.0, 0.045, 0.018]]);
    for (number, (y, r)) in [
        (0.02_f32, 0.03_f32),
        (0.05, 0.034),
        (0.08, 0.03),
        (0.11, 0.034),
    ]
    .into_iter()
    .enumerate()
    {
        for (sin, cos, more) in turns(6) {
            let turn = number as f32 * 0.5;
            let (s, c) = turn.sin_cos();
            beads(
                it,
                shade(gay(more + number.to_le_bytes()[0]), 1.2),
                &[[
                    (sin * c + cos * s) * r,
                    y,
                    (cos * c - sin * s) * r,
                    0.034,
                    0.034,
                    0.034,
                ]],
            );
        }
    }
    for (sin, cos, _) in turns(8) {
        plain(
            it,
            color,
            &[[sin * 0.05, 0.0, cos * 0.05, 0.008, 0.15, 0.008]],
        );
    }
    cans(it, color, &[[0.0, 0.0, 0.0, 0.05, 0.006]]);
}

/// A pair of two-way radios.
pub(crate) fn two_way_radios(it: &mut Solid, color: Color) {
    for x in [-0.05_f32, 0.05] {
        boxes(it, color, &[[x, 0.0, 0.0, 0.055, 0.12, 0.03]]);
        plain(it, YELLOW, &[[x, 0.0, -0.016, 0.057, 0.012, 0.002]]);
        plain(
            it,
            shade(GREEN, 1.6),
            &[[x, 0.085, -0.016, 0.035, 0.02, 0.002]],
        );
        for level in 0..3_u8 {
            plain(
                it,
                shade(DARK, 5.0),
                &[[
                    x,
                    0.03 + f32::from(level) * 0.012,
                    -0.016,
                    0.03,
                    0.005,
                    0.002,
                ]],
            );
        }
        rods(
            it,
            0.005,
            DARK,
            &[[x - 0.017, 0.12, 0.005, x - 0.017, 0.22, 0.005]],
        );
        pegs(
            it,
            shade(DARK, 3.0),
            &[[x + 0.012, 0.12, 0.005, 0.008, 0.012]],
        );
    }
}

/// A round speaker that answers.
pub(crate) fn talking_speaker(it: &mut Solid, color: Color) {
    it.turned(
        (Vec3::ZERO, Vec3::Y),
        &[(0.0, 0.05), (0.01, 0.055), (0.14, 0.055), (0.155, 0.045)],
        16,
        color,
    );
    rings(it, Vec3::Y, (0.046, 0.004), SCREEN, &[[0.0, 0.155, 0.0]]);
    for level in 0..6_u8 {
        hoops(
            it,
            Vec3::Y,
            (0.0555, 0.0015),
            shade(color, 0.5),
            &[[0.0, 0.025 + f32::from(level) * 0.02, 0.0]],
        );
    }
}

/// A rope, a ball and a rubber bone.
pub(crate) fn toys_for_a_dog(it: &mut Solid, color: Color) {
    rods(
        it,
        0.016,
        CREAM,
        &[
            [-0.11, 0.02, 0.03, 0.0, 0.025, 0.05],
            [-0.005, 0.025, 0.05, 0.09, 0.02, 0.02],
        ],
    );
    orbs(
        it,
        RED,
        &[
            [-0.11, 0.024, 0.03, 0.05, 0.045, 0.05],
            [0.09, 0.024, 0.02, 0.05, 0.045, 0.05],
        ],
    );
    orbs(
        it,
        shade(GREEN, 1.6),
        &[[-0.06, 0.035, -0.04, 0.07, 0.07, 0.07]],
    );
    rods(
        it,
        0.012,
        color,
        &[[0.01, 0.018, -0.05, 0.09, 0.018, -0.07]],
    );
    orbs(
        it,
        color,
        &[
            [0.0, 0.02, -0.06, 0.03, 0.035, 0.03],
            [0.005, 0.02, -0.035, 0.03, 0.035, 0.03],
            [0.095, 0.02, -0.085, 0.03, 0.035, 0.03],
            [0.1, 0.02, -0.055, 0.03, 0.035, 0.03],
        ],
    );
    settle(it);
}

/// A bottle that sprays leaves.
pub(crate) fn can_to_water_with(it: &mut Solid, color: Color) {
    cans(it, color, &[[0.0, 0.0, 0.0, 0.05, 0.14]]);
    upright(
        it,
        at(0.0, 0.14, 0.0),
        &[(0.0, 0.05), (0.03, 0.02), (0.04, 0.02)],
        11,
        color,
    );
    boxes(it, WHITE, &[[0.0, 0.18, -0.01, 0.03, 0.05, 0.07]]);
    boxes(it, WHITE, &[[0.0, 0.2, -0.06, 0.016, 0.016, 0.04]]);
    rods(it, 0.006, WHITE, &[[0.0, 0.19, -0.03, 0.0, 0.15, -0.045]]);
}

/// A new pillow in a bag.
pub(crate) fn pillow_in_a_bag(it: &mut Solid, color: Color) {
    it.ball(at(0.0, 0.16, 0.0), at(0.42, 0.34, 0.16), 12, &|_| color);
    plain(it, BLUE, &[[0.0, 0.06, -0.083, 0.16, 0.1, 0.003]]);
    words(it, at(0.0, 0.11, -0.086), 0.04, "SOFT", WHITE);
    rods(it, 0.006, PANE, &[[-0.06, 0.33, 0.0, 0.06, 0.33, 0.0]]);
    settle(it);
}
