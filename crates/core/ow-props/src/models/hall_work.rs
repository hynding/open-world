//! What stands where people work.

use super::bits::{
    BLUE, BRASS, CLAY, CONCRETE, CRUST, DARK, GREEN, ORANGE, PANE, RED, YELLOW, bowl, each, gay,
    screen, two_sided, upright,
};
use super::fits::{beads, boxes, cans, drawers, orbs, packets, pegs, plain, rods, wheels};
use super::parts::{PINK, strewn, words};
use super::{STEEL, WHITE, at};
use crate::glow::{GLOW, SCREEN};
use crate::solid::{Color, Solid, shade};
use ow_math::Vec3;

/// A board full of coloured notes.
pub(crate) fn board_of_coloured_notes(it: &mut Solid, color: Color) {
    boxes(
        it,
        STEEL,
        &[
            [0.7, 0.0, 0.0, 0.05, 0.06, 0.5],
            [-0.7, 0.0, 0.0, 0.05, 0.06, 0.5],
            [0.7, 0.06, 0.0, 0.04, 1.7, 0.04],
            [-0.7, 0.06, 0.0, 0.04, 1.7, 0.04],
        ],
    );
    boxes(it, STEEL, &[[0.0, 0.7, -0.01, 1.4, 1.06, 0.03]]);
    boxes(it, color, &[[0.0, 0.73, -0.03, 1.34, 1.0, 0.015]]);
    for (x, _, _) in each(2, 1) {
        plain(
            it,
            shade(DARK, 6.0),
            &[[x * 0.45, 0.76, -0.039, 0.008, 0.9, 0.002]],
        );
    }
    for (x, y, number) in each(9, 5) {
        let (a, b) = strewn(number);
        if number * 3 % 5 < 3 {
            plain(
                it,
                shade(
                    [YELLOW, PINK, GREEN, ORANGE, BLUE][usize::from(number % 5)],
                    1.3,
                ),
                &[[
                    x * 0.14 + a * 0.03,
                    1.1 + y * 0.18 + b * 0.04,
                    -0.041,
                    0.09,
                    0.09,
                    0.004,
                ]],
            );
        }
    }
    words(it, at(0.45, 1.68, -0.04), 0.06, "TO DO", DARK);
    words(it, at(-0.45, 1.68, -0.04), 0.06, "DONE", DARK);
}

/// A cupboard with coffee and cups.
pub(crate) fn corner_with_coffee(it: &mut Solid, color: Color) {
    boxes(it, color, &[[0.0, 0.0, 0.0, 1.2, 0.86, 0.5]]);
    drawers(
        it,
        [-0.57, 0.08, -0.25],
        (1.14, 0.74),
        (2, 1),
        shade(color, 1.3),
    );
    boxes(
        it,
        shade(CONCRETE, 1.3),
        &[[0.0, 0.86, 0.0, 1.24, 0.04, 0.54]],
    );
    boxes(it, DARK, &[[-0.35, 0.9, 0.04, 0.3, 0.42, 0.32]]);
    plain(it, STEEL, &[[-0.35, 1.1, -0.13, 0.2, 0.06, 0.01]]);
    boxes(
        it,
        shade(DARK, 4.0),
        &[[-0.35, 0.92, -0.15, 0.22, 0.02, 0.1]],
    );
    pegs(it, WHITE, &[[-0.35, 0.94, -0.14, 0.035, 0.08]]);
    for (x, y, number) in each(4, 2) {
        pegs(
            it,
            gay(number),
            &[[0.08 + x * 0.1, 0.9, y * 0.12, 0.035, 0.09]],
        );
    }
    upright(
        it,
        at(0.45, 0.9, 0.0),
        &[(0.0, 0.07), (0.08, 0.12), (0.09, 0.12), (0.05, 0.08)],
        11,
        CLAY,
    );
    orbs(it, RED, &[[0.42, 0.99, 0.0, 0.08, 0.08, 0.08]]);
    orbs(it, GREEN, &[[0.49, 0.99, 0.03, 0.08, 0.08, 0.08]]);
    boxes(it, shade(color, 1.3), &[[0.0, 1.35, 0.18, 1.1, 0.03, 0.2]]);
    for (x, _, number) in each(7, 1) {
        pegs(it, gay(number + 1), &[[x * 0.15, 1.38, 0.18, 0.035, 0.08]]);
    }
    boxes(
        it,
        color,
        &[
            [0.5, 1.25, 0.2, 0.03, 0.1, 0.14],
            [-0.5, 1.25, 0.2, 0.03, 0.1, 0.14],
        ],
    );
}

/// A desk before a wall of screens.
pub(crate) fn wall_of_screens_to_watch(it: &mut Solid, color: Color) {
    boxes(it, color, &[[0.0, 0.7, -0.05, 1.5, 0.05, 0.6]]);
    boxes(
        it,
        color,
        &[
            [0.7, 0.0, -0.05, 0.06, 0.7, 0.56],
            [-0.7, 0.0, -0.05, 0.06, 0.7, 0.56],
        ],
    );
    boxes(it, shade(color, 2.0), &[[0.0, 0.75, 0.26, 1.5, 1.05, 0.05]]);
    for (x, y, number) in each(3, 2) {
        screen(
            it,
            at(x * 0.47, 1.3 + y * 0.42, 0.22),
            (0.43, 0.36),
            if number % 2 == 0 {
                SCREEN
            } else {
                shade(SCREEN, 1.02)
            },
        );
        plain(
            it,
            shade(DARK, 5.0),
            &[[x * 0.47, 1.18 + y * 0.42, 0.206, 0.4, 0.08, 0.002]],
        );
    }
    boxes(it, DARK, &[[0.0, 0.75, -0.1, 0.44, 0.02, 0.15]]);
    boxes(it, shade(DARK, 3.0), &[[0.5, 0.75, -0.1, 0.2, 0.05, 0.2]]);
    rods(it, 0.02, DARK, &[[0.42, 0.83, -0.1, 0.58, 0.83, -0.1]]);
    pegs(it, RED, &[[-0.5, 0.75, -0.1, 0.035, 0.1]]);
}

/// A counter where parcels are weighed.
pub(crate) fn scales_and_parcels(it: &mut Solid, color: Color) {
    boxes(
        it,
        color,
        &[
            [0.0, 0.0, 0.0, 1.3, 0.86, 0.56],
            [0.0, 0.86, 0.0, 1.36, 0.04, 0.62],
        ],
    );
    boxes(it, STEEL, &[[-0.3, 0.9, 0.0, 0.4, 0.06, 0.4]]);
    boxes(
        it,
        shade(STEEL, 1.2),
        &[[-0.3, 0.96, 0.0, 0.44, 0.015, 0.44]],
    );
    boxes(it, DARK, &[[-0.3, 0.96, 0.24, 0.2, 0.26, 0.03]]);
    plain(
        it,
        shade(GREEN, 1.6),
        &[[-0.3, 1.1, 0.222, 0.15, 0.06, 0.003]],
    );
    boxes(
        it,
        shade(CRUST, 1.4),
        &[[-0.3, 0.975, -0.02, 0.3, 0.2, 0.24]],
    );
    plain(it, WHITE, &[[-0.3, 1.03, -0.142, 0.12, 0.08, 0.004]]);
    it.turned(
        (at(0.16, 0.99, 0.0), Vec3::X),
        &[(0.0, 0.09), (0.34, 0.09)],
        12,
        shade(CRUST, 1.5),
    );
    packets(it, (0.1, 0.6), (0.9, 0.18), (0.24, 0.2), (7, 2));
    plain(it, BLUE, &[[0.0, 0.4, -0.283, 1.0, 0.24, 0.004]]);
    words(it, at(0.0, 0.52, -0.288), 0.13, "PARCELS", WHITE);
}

/// A machine that gives ice.
pub(crate) fn maker_of_ice(it: &mut Solid, color: Color) {
    boxes(it, color, &[[0.0, 0.06, 0.0, 0.7, 1.5, 0.6]]);
    boxes(
        it,
        DARK,
        &[
            [0.3, 0.0, 0.24, 0.05, 0.06, 0.05],
            [-0.3, 0.0, 0.24, 0.05, 0.06, 0.05],
            [0.3, 0.0, -0.24, 0.05, 0.06, 0.05],
            [-0.3, 0.0, -0.24, 0.05, 0.06, 0.05],
        ],
    );
    boxes(it, DARK, &[[0.0, 0.8, -0.28, 0.44, 0.36, 0.06]]);
    boxes(it, STEEL, &[[0.0, 0.74, -0.34, 0.44, 0.04, 0.14]]);
    boxes(it, STEEL, &[[0.0, 1.02, -0.32, 0.1, 0.1, 0.06]]);
    for number in 0..5_u8 {
        let (a, b) = strewn(number);
        plain(
            it,
            shade(PANE, 1.2),
            &[[a * 0.12 - 0.06, 0.78 + b * 0.03, -0.33, 0.03, 0.03, 0.03]],
        );
    }
    plain(it, BLUE, &[[0.0, 1.24, -0.303, 0.6, 0.24, 0.006]]);
    words(it, at(0.0, 1.36, -0.308), 0.14, "ICE", WHITE);
    plain(
        it,
        shade(DARK, 4.0),
        &[[0.0, 0.12, -0.303, 0.5, 0.3, 0.004]],
    );
    for level in 0..4_u8 {
        plain(
            it,
            shade(color, 0.8),
            &[[
                0.0,
                0.16 + f32::from(level) * 0.06,
                -0.307,
                0.46,
                0.02,
                0.004,
            ]],
        );
    }
}

/// A hairdresser's trolley of colours.
pub(crate) fn trolley_of_colours(it: &mut Solid, color: Color) {
    wheels(
        it,
        (0.03, 0.02),
        DARK,
        &[
            [0.16, 0.03, 0.14],
            [-0.16, 0.03, 0.14],
            [0.16, 0.03, -0.14],
            [-0.16, 0.03, -0.14],
        ],
    );
    boxes(
        it,
        STEEL,
        &[
            [0.17, 0.04, 0.15, 0.02, 0.8, 0.02],
            [-0.17, 0.04, 0.15, 0.02, 0.8, 0.02],
            [0.17, 0.04, -0.15, 0.02, 0.8, 0.02],
            [-0.17, 0.04, -0.15, 0.02, 0.8, 0.02],
        ],
    );
    for level in 0..4_u8 {
        let y = 0.12 + f32::from(level) * 0.19;
        boxes(it, color, &[[0.0, y, 0.0, 0.34, 0.12, 0.3]]);
        plain(it, STEEL, &[[0.0, y + 0.06, -0.153, 0.1, 0.012, 0.008]]);
    }
    boxes(it, color, &[[0.0, 0.84, 0.0, 0.4, 0.03, 0.36]]);
    for (x, z, number) in each(4, 2) {
        pegs(
            it,
            gay(number),
            &[[x * 0.07 - 0.03, 0.87, z * 0.08 + 0.05, 0.018, 0.1]],
        );
    }
    bowl(it, at(0.1, 0.87, -0.08), (0.06, 0.04), PINK);
    rods(it, 0.006, DARK, &[[0.1, 0.9, -0.08, 0.18, 0.98, -0.1]]);
    two_sided(
        it,
        &[
            at(-0.15, 0.875, -0.14),
            at(-0.05, 0.875, -0.1),
            at(-0.05, 0.875, -0.08),
            at(-0.15, 0.875, -0.12),
        ],
        STEEL,
    );
}

/// A mirror with bulbs round it and a shelf.
pub(crate) fn mirror_with_bulbs(it: &mut Solid, color: Color) {
    boxes(it, color, &[[0.0, 0.72, 0.08, 1.0, 1.1, 0.06]]);
    boxes(
        it,
        shade(PANE, 1.2),
        &[[0.0, 0.84, 0.045, 0.76, 0.86, 0.01]],
    );
    for (x, y, _) in each(2, 5) {
        beads(
            it,
            GLOW,
            &[[x * 0.9, 1.27 + y * 0.21, 0.04, 0.065, 0.065, 0.065]],
        );
    }
    for (x, _, _) in each(4, 1) {
        beads(it, GLOW, &[[x * 0.22, 1.76, 0.04, 0.065, 0.065, 0.065]]);
    }
    boxes(
        it,
        shade(color, 0.9),
        &[[0.0, 0.66, -0.08, 1.0, 0.04, 0.32]],
    );
    boxes(
        it,
        shade(color, 0.9),
        &[
            [0.44, 0.0, 0.02, 0.05, 0.66, 0.1],
            [-0.44, 0.0, 0.02, 0.05, 0.66, 0.1],
        ],
    );
    for (x, _, number) in each(5, 1) {
        pegs(
            it,
            gay(number),
            &[[
                x * 0.13,
                0.7,
                -0.05,
                0.025,
                0.08 + f32::from(number % 3) * 0.03,
            ]],
        );
    }
    boxes(it, DARK, &[[0.36, 0.7, -0.1, 0.05, 0.03, 0.18]]);
}

/// Wooden bars on a wall to climb.
pub(crate) fn bars_to_climb(it: &mut Solid, color: Color) {
    boxes(
        it,
        color,
        &[
            [0.5, 0.0, 0.04, 0.06, 2.4, 0.1],
            [-0.5, 0.0, 0.04, 0.06, 2.4, 0.1],
            [0.0, 0.0, 0.04, 0.05, 2.4, 0.08],
            [-0.0, 0.0, 0.04, 0.05, 2.4, 0.08],
        ],
    );
    for level in 0..14_u8 {
        rods(
            it,
            0.018,
            shade(color, 1.3),
            &[
                [
                    0.02,
                    0.18 + f32::from(level) * 0.16,
                    -0.02,
                    0.5,
                    0.18 + f32::from(level) * 0.16,
                    -0.02,
                ],
                [
                    -0.02,
                    0.18 + f32::from(level) * 0.16,
                    -0.02,
                    -0.5,
                    0.18 + f32::from(level) * 0.16,
                    -0.02,
                ],
            ],
        );
    }
    boxes(it, BLUE, &[[0.0, 0.0, -0.3, 1.06, 0.05, 0.5]]);
}

/// Breathing masks and hoses on hooks.
pub(crate) fn masks_and_hoses_on_a_wall(it: &mut Solid, color: Color) {
    boxes(it, color, &[[0.0, 0.1, 0.1, 1.3, 1.6, 0.04]]);
    for (x, _, _) in each(3, 1) {
        let x = x * 0.42;
        boxes(it, BRASS, &[[x, 1.5, 0.04, 0.03, 0.03, 0.1]]);
        orbs(it, DARK, &[[x, 1.36, 0.0, 0.2, 0.24, 0.16]]);
        orbs(it, PANE, &[[x, 1.39, -0.05, 0.15, 0.13, 0.08]]);
        cans(it, DARK, &[[x, 1.22, -0.07, 0.035, 0.06]]);
        it.pipe(
            &[
                at(x, 1.22, -0.06),
                at(x + 0.1, 1.05, -0.04),
                at(x + 0.04, 0.9, 0.02),
            ],
            0.016,
            6,
            DARK,
        );
        it.turned(
            (at(x, 0.35, 0.0), Vec3::Y),
            &[
                (0.0, 0.05),
                (0.02, 0.075),
                (0.42, 0.075),
                (0.48, 0.03),
                (0.54, 0.03),
            ],
            10,
            YELLOW,
        );
        boxes(
            it,
            DARK,
            &[
                [x, 0.5, 0.05, 0.2, 0.04, 0.1],
                [x, 0.7, 0.05, 0.2, 0.04, 0.1],
            ],
        );
    }
    boxes(it, shade(DARK, 3.0), &[[0.0, 0.0, 0.04, 1.3, 0.1, 0.26]]);
}
