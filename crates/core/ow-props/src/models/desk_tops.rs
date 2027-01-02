//! What lies on desks and counters.

use super::bits::{
    BRASS, CREAM, CRUST, DARK, GREEN, LEAF, PANE, RED, YELLOW, bowl, each, gay, leaf, settle,
    turned, turns, two_sided, upright,
};
use super::fits::{boxes, cans, hoops, pegs, plain, rods};
use super::parts::{SAGE, strewn};
use super::{STEEL, WHITE, WOOD, at};
use crate::solid::{Color, Solid, shade};
use ow_math::Vec3;
use std::f32::consts::TAU;

/// Papers in a tray of three levels.
pub(crate) fn files_in_a_tray(it: &mut Solid, color: Color) {
    for level in 0..3_u8 {
        let y = f32::from(level) * 0.075;
        boxes(it, color, &[[0.0, y, 0.0, 0.25, 0.008, 0.32]]);
        boxes(
            it,
            color,
            &[
                [0.122, y, 0.0, 0.006, 0.035, 0.32],
                [-0.122, y, 0.0, 0.006, 0.035, 0.32],
            ],
        );
        boxes(
            it,
            WHITE,
            &[[
                0.003,
                y + 0.008,
                -0.004,
                0.21,
                0.01 + f32::from(level % 2) * 0.014,
                0.297,
            ]],
        );
    }
    rods(
        it,
        0.004,
        color,
        &[
            [0.12, 0.0, 0.15, 0.12, 0.16, 0.15],
            [-0.12, 0.0, 0.15, -0.12, 0.16, 0.15],
            [0.12, 0.0, -0.15, 0.12, 0.16, -0.15],
            [-0.12, 0.0, -0.15, -0.12, 0.16, -0.15],
        ],
    );
}

/// A calendar that stands on a desk.
pub(crate) fn calendar_on_a_desk(it: &mut Solid, color: Color) {
    two_sided(
        it,
        &[
            at(-0.1, 0.0, -0.04),
            at(0.1, 0.0, -0.04),
            at(0.1, 0.15, 0.0),
            at(-0.1, 0.15, 0.0),
        ],
        WHITE,
    );
    two_sided(
        it,
        &[
            at(-0.1, 0.11, -0.0115),
            at(0.1, 0.11, -0.0115),
            at(0.1, 0.15, -0.001),
            at(-0.1, 0.15, -0.001),
        ],
        color,
    );
    two_sided(
        it,
        &[
            at(-0.1, 0.0, 0.04),
            at(0.1, 0.0, 0.04),
            at(0.1, 0.15, 0.0),
            at(-0.1, 0.15, 0.0),
        ],
        shade(color, 0.8),
    );
    for (x, y, number) in each(6, 4) {
        let y = 0.055 + y * 0.022;
        plain(
            it,
            if number == 9 { RED } else { shade(DARK, 6.0) },
            &[[x * 0.028, y, -0.042 + y * 0.266, 0.012, 0.01, 0.002]],
        );
    }
    for (x, _, _) in each(7, 1) {
        hoops(
            it,
            Vec3::X,
            (0.007, 0.0015),
            STEEL,
            &[[x * 0.028, 0.152, 0.0]],
        );
    }
}

/// A machine for sums with a strip of paper.
pub(crate) fn adding_machine(it: &mut Solid, color: Color) {
    it.bevelled(at(0.0, 0.03, 0.0), at(0.2, 0.06, 0.25), 0.012, color);
    boxes(it, DARK, &[[0.0, 0.06, 0.06, 0.17, 0.03, 0.05]]);
    plain(
        it,
        shade(GREEN, 1.6),
        &[[0.0, 0.068, 0.034, 0.13, 0.014, 0.002]],
    );
    for (x, z, number) in each(5, 4) {
        boxes(
            it,
            if number % 5 == 4 { RED } else { WHITE },
            &[[x * 0.034, 0.06, -0.045 + z * 0.032, 0.026, 0.01, 0.024]],
        );
    }
    rods(it, 0.022, WHITE, &[[-0.05, 0.1, 0.1, 0.05, 0.1, 0.1]]);
    two_sided(
        it,
        &[
            at(-0.03, 0.1, 0.08),
            at(0.03, 0.1, 0.08),
            at(0.032, 0.17, 0.02),
            at(-0.028, 0.17, 0.02),
        ],
        WHITE,
    );
}

/// A stapler, tape and paper clips.
pub(crate) fn stapler_and_clips(it: &mut Solid, color: Color) {
    boxes(it, DARK, &[[-0.1, 0.0, 0.0, 0.035, 0.012, 0.16]]);
    turned(it, at(-0.1, 0.035, 0.0), (Vec3::X, 0.12), |it| {
        it.bevelled(Vec3::ZERO, at(0.034, 0.028, 0.15), 0.01, color);
    });
    boxes(it, color, &[[0.02, 0.0, 0.0, 0.06, 0.03, 0.13]]);
    hoops(it, Vec3::X, (0.03, 0.009), PANE, &[[0.02, 0.045, 0.02]]);
    boxes(it, STEEL, &[[0.02, 0.03, -0.062, 0.03, 0.012, 0.004]]);
    pegs(it, shade(color, 0.8), &[[0.12, 0.0, 0.02, 0.032, 0.04]]);
    for number in 0..6_u8 {
        let (a, b) = strewn(number);
        plain(
            it,
            STEEL,
            &[[
                0.12 + a * 0.04 - 0.02,
                0.04,
                0.02 + b * 0.04 - 0.02,
                0.006,
                0.004,
                0.02,
            ]],
        );
    }
    boxes(it, YELLOW, &[[0.1, 0.0, -0.06, 0.07, 0.012, 0.07]]);
}

/// A small fan that turns on a desk.
pub(crate) fn small_fan_on_a_desk(it: &mut Solid, color: Color) {
    cans(it, color, &[[0.0, 0.0, 0.0, 0.08, 0.02]]);
    cans(it, color, &[[0.0, 0.02, 0.0, 0.013, 0.1]]);
    it.turned(
        (at(0.0, 0.2, 0.05), -Vec3::Z),
        &[(0.0, 0.02), (0.02, 0.035), (0.06, 0.03)],
        9,
        color,
    );
    hoops(
        it,
        Vec3::Z,
        (0.1, 0.004),
        STEEL,
        &[[0.0, 0.2, -0.05], [0.0, 0.2, 0.0]],
    );
    hoops(it, Vec3::Z, (0.05, 0.003), STEEL, &[[0.0, 0.2, -0.055]]);
    for (sin, cos, _) in turns(8) {
        rods(
            it,
            0.002,
            STEEL,
            &[
                [0.0, 0.2, -0.06, sin * 0.1, 0.2 + cos * 0.1, -0.05],
                [
                    sin * 0.1,
                    0.2 + cos * 0.1,
                    -0.05,
                    sin * 0.1,
                    0.2 + cos * 0.1,
                    0.0,
                ],
            ],
        );
    }
    for (sin, cos, _) in turns(3) {
        two_sided(
            it,
            &[
                at(0.0, 0.2, -0.02),
                at(
                    sin * 0.08 - cos * 0.03,
                    0.2 + cos * 0.08 + sin * 0.03,
                    -0.03,
                ),
                at(
                    sin * 0.08 + cos * 0.03,
                    0.2 + cos * 0.08 - sin * 0.03,
                    -0.015,
                ),
            ],
            shade(color, 1.5),
        );
    }
}

/// Coffee in a paper cup and a bun.
pub(crate) fn coffee_to_go_and_a_bun(it: &mut Solid, color: Color) {
    it.turned(
        (at(-0.05, 0.0, 0.0), Vec3::Y),
        &[(0.0, 0.028), (0.11, 0.04)],
        12,
        WHITE,
    );
    it.turned(
        (at(-0.05, 0.035, 0.0), Vec3::Y),
        &[(0.0, 0.0345), (0.045, 0.0385)],
        12,
        color,
    );
    it.turned(
        (at(-0.05, 0.11, 0.0), Vec3::Y),
        &[(0.0, 0.043), (0.008, 0.043), (0.014, 0.034)],
        12,
        DARK,
    );
    two_sided(
        it,
        &[
            at(0.0, 0.002, -0.08),
            at(0.15, 0.002, -0.06),
            at(0.14, 0.002, 0.08),
            at(-0.005, 0.002, 0.06),
        ],
        shade(WHITE, 0.95),
    );
    it.ball(at(0.07, 0.028, 0.0), at(0.11, 0.055, 0.1), 9, &|way| {
        if way.y > 0.5 { CREAM } else { CRUST }
    });
}

/// A bowl of sweets for whoever comes.
pub(crate) fn bowl_of_sweets(it: &mut Solid, color: Color) {
    bowl(it, Vec3::ZERO, (0.1, 0.06), color);
    for (sin, cos, number) in turns(9) {
        let r = if number % 2 == 0 { 0.055 } else { 0.03 };
        plain(
            it,
            gay(number),
            &[[sin * r, 0.04, cos * r, 0.03, 0.016, 0.018]],
        );
        two_sided(
            it,
            &[
                at(sin * r - 0.015, 0.048, cos * r),
                at(sin * r - 0.03, 0.058, cos * r + 0.008),
                at(sin * r - 0.03, 0.058, cos * r - 0.008),
            ],
            WHITE,
        );
    }
    plain(
        it,
        shade(RED, 1.4),
        &[[0.0, 0.052, 0.0, 0.03, 0.018, 0.018]],
    );
}

/// A small plant in an old mug.
pub(crate) fn small_plant_in_a_mug(it: &mut Solid, color: Color) {
    it.turned(
        (Vec3::ZERO, Vec3::Y),
        &[
            (0.0, 0.038),
            (0.09, 0.042),
            (0.09, 0.037),
            (0.075, 0.036),
            (0.075, 0.0),
        ],
        13,
        color,
    );
    hoops(it, Vec3::Z, (0.024, 0.005), color, &[[0.052, 0.045, 0.0]]);
    for number in 0..9_u8 {
        let (sin, cos) = (f32::from(number) * 2.4).sin_cos();
        let out = 0.03 + f32::from(number) * 0.005;
        leaf(
            it,
            at(0.0, 0.075, 0.0),
            at(sin * out, 0.17 - f32::from(number) * 0.005, cos * out),
            0.03,
            shade(LEAF, 1.6),
        );
    }
}

/// A leaning tower of files.
pub(crate) fn tower_of_files(it: &mut Solid, color: Color) {
    for level in 0..9_u8 {
        let (a, b) = strewn(level);
        let y = f32::from(level) * 0.03;
        turned(
            it,
            at(a * 0.03 - 0.015 + f32::from(level) * 0.004, y, b * 0.02),
            (Vec3::Y, a * 0.3 - 0.15),
            |it| {
                boxes(
                    it,
                    if level % 3 == 1 { SAGE } else { color },
                    &[
                        [0.0, 0.0, 0.0, 0.24, 0.004, 0.32],
                        [0.0, 0.025, 0.0, 0.24, 0.003, 0.32],
                    ],
                );
                boxes(it, WHITE, &[[0.0, 0.004, 0.004, 0.22, 0.02, 0.3]]);
                plain(it, RED, &[[-0.1, 0.005, -0.161, 0.03, 0.016, 0.002]]);
            },
        );
    }
}

/// A book of stamps and a magnifying glass.
pub(crate) fn magnifier_and_stamps(it: &mut Solid, color: Color) {
    boxes(
        it,
        WHITE,
        &[
            [0.1, 0.004, 0.0, 0.19, 0.012, 0.26],
            [-0.1, 0.004, 0.0, 0.19, 0.012, 0.26],
        ],
    );
    boxes(it, color, &[[0.0, 0.0, 0.0, 0.41, 0.005, 0.28]]);
    for (x, z, number) in each(6, 4) {
        let x = x * 0.06 + x.signum() * 0.012;
        if number % 5 != 2 {
            plain(
                it,
                gay(number),
                &[[x, 0.016, z * 0.055, 0.035, 0.002, 0.04]],
            );
        }
    }
    hoops(it, Vec3::Y, (0.045, 0.005), BRASS, &[[0.08, 0.03, -0.05]]);
    rods(
        it,
        0.007,
        WOOD,
        &[[0.115, 0.028, -0.085, 0.19, 0.024, -0.16]],
    );
    settle(it);
}

/// An old telephone with a dial.
pub(crate) fn telephone_with_a_cord(it: &mut Solid, color: Color) {
    it.placed(
        Vec3::ZERO,
        ow_math::Quat::from_axis_angle(Vec3::Y, TAU / 8.0),
        |it| {
            upright(
                it,
                at(0.0, 0.0, 0.0),
                &[(0.0, 0.13), (0.03, 0.13), (0.09, 0.07)],
                4,
                color,
            );
        },
    );
    it.turned(
        (at(0.0, 0.058, -0.074), at(0.0, 0.57, -0.82)),
        &[(0.0, 0.045), (0.01, 0.043)],
        14,
        CREAM,
    );
    for (sin, cos, _) in turns(8) {
        let middle = at(0.0, 0.064, -0.0825) + at(sin * 0.031, cos * 0.0254, cos * 0.0177);
        it.turned(
            (middle, at(0.0, 0.57, -0.82)),
            &[(0.0, 0.006), (0.003, 0.006)],
            6,
            DARK,
        );
    }
    boxes(
        it,
        shade(color, 0.8),
        &[
            [0.045, 0.088, 0.0, 0.018, 0.02, 0.04],
            [-0.045, 0.088, 0.0, 0.018, 0.02, 0.04],
        ],
    );
    rods(it, 0.013, color, &[[-0.09, 0.125, 0.0, 0.09, 0.125, 0.0]]);
    cans(
        it,
        color,
        &[
            [0.085, 0.1, 0.0, 0.027, 0.03],
            [-0.085, 0.1, 0.0, 0.027, 0.03],
        ],
    );
    it.pipe(
        &[
            at(-0.1, 0.1, 0.0),
            at(-0.15, 0.03, 0.02),
            at(-0.12, 0.01, 0.08),
            at(-0.06, 0.01, 0.09),
        ],
        0.004,
        6,
        DARK,
    );
}

/// A cash box, coins and a spike of receipts.
pub(crate) fn cash_box_and_receipts(it: &mut Solid, color: Color) {
    boxes(it, color, &[[-0.05, 0.0, 0.0, 0.22, 0.08, 0.16]]);
    boxes(
        it,
        shade(color, 1.2),
        &[[-0.05, 0.08, 0.0, 0.225, 0.02, 0.165]],
    );
    rods(it, 0.005, STEEL, &[[-0.09, 0.11, 0.0, -0.01, 0.11, 0.0]]);
    cans(it, STEEL, &[[-0.05, 0.05, -0.081, 0.008, 0.002]]);
    pegs(
        it,
        BRASS,
        &[
            [0.1, 0.0, -0.05, 0.011, 0.012],
            [0.13, 0.0, -0.02, 0.011, 0.012],
            [0.115, 0.0, 0.01, 0.011, 0.006],
        ],
    );
    pegs(it, DARK, &[[0.13, 0.0, 0.05, 0.03, 0.008]]);
    rods(it, 0.002, STEEL, &[[0.13, 0.0, 0.05, 0.13, 0.13, 0.05]]);
    for level in 0..4_u8 {
        turned(
            it,
            at(0.13, 0.03 + f32::from(level) * 0.018, 0.05),
            (Vec3::Y, f32::from(level) * 0.7),
            |it| {
                plain(it, WHITE, &[[0.0, 0.0, 0.0, 0.05, 0.002, 0.09]]);
            },
        );
    }
}
