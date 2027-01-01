//! Small things that are sold.

use super::bits::{
    BLUE, BRASS, CREAM, DARK, GREEN, PANE, RED, SAND, YELLOW, corners, each, gay, turned, upright,
};
use super::fits::{boxes, cans, orbs, rods};
use super::parts::{PINK, strewn};
use super::{STEEL, WHITE, WOOD, at};
use crate::solid::{Color, Solid, shade};
use ow_math::Vec3;

/// A box of crayons.
pub(crate) fn box_of_crayons(it: &mut Solid, color: Color) {
    boxes(it, color, &[[0.0, 0.0, 0.01, 0.1, 0.07, 0.03]]);
    for a in 0..8_u8 {
        upright(
            it,
            at(-0.042 + f32::from(a) * 0.012, 0.05, 0.01),
            &[(0.0, 0.0055), (0.035, 0.0055), (0.045, 0.001)],
            6,
            gay(a),
        );
    }
    boxes(it, WHITE, &[[0.0, 0.02, -0.006, 0.07, 0.025, 0.002]]);
}

/// Sunscreen and a balm for lips.
pub(crate) fn sunscreen_and_balm(it: &mut Solid, color: Color) {
    boxes(it, color, &[[-0.03, 0.03, 0.0, 0.065, 0.13, 0.032]]);
    boxes(it, BLUE, &[[-0.03, 0.0, 0.0, 0.05, 0.03, 0.032]]);
    orbs(it, YELLOW, &[[-0.03, 0.11, -0.014, 0.04, 0.04, 0.01]]);
    boxes(it, WHITE, &[[-0.03, 0.05, -0.017, 0.045, 0.025, 0.002]]);
    cans(it, WHITE, &[[0.04, 0.0, 0.0, 0.011, 0.065]]);
    cans(it, RED, &[[0.04, 0.045, 0.0, 0.0115, 0.025]]);
}

/// A set of small paints and brushes.
pub(crate) fn paint_by_numbers_set(it: &mut Solid, color: Color) {
    boxes(it, WHITE, &[[0.0, 0.0, 0.0, 0.22, 0.015, 0.12]]);
    for (x, z, number) in each(6, 2) {
        cans(
            it,
            shade(gay(number), 1.1),
            &[[x * 0.033, 0.015, -0.02 + z * 0.035, 0.013, 0.006]],
        );
    }
    boxes(it, color, &[[0.0, 0.0, 0.068, 0.22, 0.11, 0.006]]);
    rods(it, 0.004, WOOD, &[[-0.09, 0.019, 0.04, 0.05, 0.019, 0.045]]);
}

/// A pack of batteries.
pub(crate) fn pack_of_batteries(it: &mut Solid, color: Color) {
    boxes(it, BLUE, &[[0.0, 0.0, 0.01, 0.1, 0.14, 0.004]]);
    for a in 0..4_u8 {
        let x = -0.033 + f32::from(a) * 0.022;
        cans(it, color, &[[x, 0.02, 0.0, 0.009, 0.035]]);
        cans(it, BRASS, &[[x, 0.055, 0.0, 0.009, 0.018]]);
        cans(it, STEEL, &[[x, 0.073, 0.0, 0.003, 0.003]]);
    }
    boxes(it, YELLOW, &[[0.0, 0.1, 0.006, 0.08, 0.025, 0.003]]);
}

/// Cases for phones in a row.
pub(crate) fn phone_cases_row(it: &mut Solid, _color: Color) {
    for a in 0..4_u8 {
        let x = -0.15 + f32::from(a) * 0.1;
        boxes(
            it,
            shade(gay(a), 1.2),
            &[[x, 0.0, f32::from(a % 2) * 0.01, 0.075, 0.15, 0.012]],
        );
        boxes(
            it,
            DARK,
            &[[
                x - 0.018,
                0.11,
                f32::from(a % 2) * 0.01 - 0.007,
                0.025,
                0.028,
                0.002,
            ]],
        );
    }
    boxes(it, WHITE, &[[0.0, 0.0, 0.03, 0.4, 0.05, 0.04]]);
}

/// Small animals of wood.
pub(crate) fn wooden_toy_animals(it: &mut Solid, color: Color) {
    for (x, size, tone, neck) in [
        (-0.13_f32, 1.0_f32, STEEL, 0.0_f32),
        (0.02, 0.9, YELLOW, 0.09),
        (0.15, 0.8, color, 0.02),
    ] {
        it.bevelled(
            at(x, 0.075 * size, 0.0),
            at(0.1 * size, 0.055 * size, 0.045),
            0.012,
            tone,
        );
        for (a, b) in corners(0.035, 0.013) {
            boxes(
                it,
                shade(tone, 0.85),
                &[[x + a * size, 0.0, b, 0.017, 0.05 * size, 0.014]],
            );
        }
        boxes(
            it,
            tone,
            &[[
                x - 0.045 * size,
                0.08 * size,
                0.0,
                0.025,
                0.04 + neck,
                0.026,
            ]],
        );
        boxes(
            it,
            tone,
            &[[x - 0.06 * size, 0.1 * size + neck, 0.0, 0.055, 0.03, 0.03]],
        );
    }
    rods(it, 0.009, STEEL, &[[-0.215, 0.11, 0.0, -0.225, 0.04, 0.0]]);
}

/// A stack of postcards from the coast.
pub(crate) fn stack_of_postcards(it: &mut Solid, color: Color) {
    for a in 0..6_u8 {
        let (b, _) = strewn(a);
        turned(
            it,
            at(0.0, f32::from(a) * 0.003, 0.0),
            (Vec3::Y, (b - 0.5) * 0.3),
            |it| {
                boxes(it, WHITE, &[[0.0, 0.0, 0.0, 0.15, 0.0025, 0.105]]);
            },
        );
    }
    boxes(it, color, &[[0.0, 0.018, 0.0, 0.14, 0.001, 0.095]]);
    boxes(it, SAND, &[[0.0, 0.019, -0.035, 0.14, 0.001, 0.024]]);
    orbs(it, YELLOW, &[[0.04, 0.019, 0.025, 0.022, 0.002, 0.022]]);
    boxes(it, RED, &[[-0.03, 0.019, -0.02, 0.03, 0.001, 0.012]]);
}

/// Candles in glasses with lids.
pub(crate) fn scented_candles(it: &mut Solid, color: Color) {
    for (x, z, tone) in [
        (-0.1_f32, 0.0_f32, color),
        (0.0, 0.03, shade(GREEN, 1.5)),
        (0.1, 0.0, shade(PINK, 1.3)),
    ] {
        cans(it, tone, &[[x, 0.0, z, 0.038, 0.07]]);
        upright(
            it,
            at(x, 0.07, z),
            &[(0.0, 0.038), (0.025, 0.038), (0.025, 0.034), (0.003, 0.034)],
            12,
            PANE,
        );
        boxes(it, CREAM, &[[x, 0.02, z - 0.036, 0.035, 0.03, 0.006]]);
        cans(it, WOOD, &[[x, 0.095, z, 0.037, 0.01]]);
    }
}

/// A mask and snorkel in a box.
pub(crate) fn snorkel_set_in_a_box(it: &mut Solid, color: Color) {
    boxes(
        it,
        BLUE,
        &[
            [0.0, 0.0, 0.03, 0.26, 0.3, 0.02],
            [0.0, 0.0, 0.0, 0.26, 0.03, 0.08],
        ],
    );
    it.bevelled(at(0.0, 0.17, 0.005), at(0.17, 0.09, 0.045), 0.015, color);
    boxes(it, PANE, &[[0.0, 0.14, -0.02, 0.14, 0.06, 0.004]]);
    it.pipe(
        &[
            at(0.1, 0.05, -0.01),
            at(0.115, 0.1, -0.01),
            at(0.115, 0.28, -0.01),
            at(0.1, 0.3, -0.01),
        ],
        0.011,
        6,
        color,
    );
    boxes(it, YELLOW, &[[-0.06, 0.05, 0.018, 0.1, 0.04, 0.004]]);
}
