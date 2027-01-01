//! What stands where guests, clients and patients wait.

use super::bits::{
    BLUE, BRASS, CONCRETE, DARK, GREEN, LEAF, PANE, RED, each, settle, turned, turns, two_sided,
    upright,
};
use super::fits::{boxes, cans, labels, rings};
use super::parts::{PANEL_BLUE, crown, words};
use super::{IRON, STEEL, WHITE, at};
use crate::solid::{Color, Solid, shade};
use ow_math::Vec3;

/// A curved desk with a bell and a lamp.
pub(crate) fn concierge_desk(it: &mut Solid, color: Color) {
    for number in 0..7_u8 {
        let angle = (f32::from(number) - 3.0) * 0.24;
        turned(it, at(0.0, 0.0, 1.9), (Vec3::Y, angle), |it| {
            boxes(it, color, &[[0.0, 0.0, -1.9, 0.47, 1.0, 0.3]]);
            boxes(it, shade(color, 0.7), &[[0.0, 0.1, -2.06, 0.38, 0.8, 0.02]]);
            boxes(
                it,
                shade(CONCRETE, 0.4),
                &[[0.0, 1.0, -1.92, 0.5, 0.05, 0.45]],
            );
        });
    }
    upright(
        it,
        at(-0.3, 1.05, 0.05),
        &[(0.0, 0.07), (0.02, 0.07), (0.05, 0.05), (0.08, 0.01)],
        12,
        BRASS,
    );
    upright(
        it,
        at(0.5, 1.05, 0.1),
        &[(0.0, 0.07), (0.02, 0.02), (0.3, 0.015)],
        10,
        BRASS,
    );
    upright(
        it,
        at(0.5, 1.3, 0.1),
        &[(0.0, 0.13), (0.12, 0.06)],
        12,
        GREEN,
    );
    boxes(it, WHITE, &[[0.05, 1.05, 0.05, 0.3, 0.02, 0.22]]);
    boxes(it, DARK, &[[0.9, 1.05, 0.3, 0.03, 0.3, 0.4]]);
}

/// A small fountain with plants for a lobby.
pub(crate) fn hotel_fountain(it: &mut Solid, color: Color) {
    upright(
        it,
        at(0.0, 0.0, 0.0),
        &[
            (0.0, 0.95),
            (0.35, 0.95),
            (0.38, 1.0),
            (0.44, 1.0),
            (0.44, 0.84),
            (0.3, 0.82),
        ],
        20,
        color,
    );
    cans(it, shade(PANE, 0.9), &[[0.0, 0.34, 0.0, 0.84, 0.03]]);
    upright(
        it,
        at(0.0, 0.3, 0.0),
        &[
            (0.0, 0.18),
            (0.5, 0.1),
            (0.55, 0.12),
            (0.6, 0.45),
            (0.66, 0.47),
            (0.66, 0.42),
            (0.6, 0.1),
        ],
        14,
        color,
    );
    cans(it, shade(PANE, 0.9), &[[0.0, 0.93, 0.0, 0.42, 0.01]]);
    upright(
        it,
        at(0.0, 0.9, 0.0),
        &[
            (0.0, 0.08),
            (0.35, 0.05),
            (0.4, 0.18),
            (0.44, 0.18),
            (0.44, 0.05),
        ],
        10,
        color,
    );
    for (sin, cos, _) in turns(10) {
        two_sided(
            it,
            &[
                at(sin * 0.17 - cos * 0.02, 1.33, cos * 0.17 + sin * 0.02),
                at(sin * 0.17 + cos * 0.02, 1.33, cos * 0.17 - sin * 0.02),
                at(sin * 0.3, 0.95, cos * 0.3),
            ],
            shade(PANE, 1.3),
        );
        two_sided(
            it,
            &[
                at(sin * 0.46 - cos * 0.03, 0.95, cos * 0.46 + sin * 0.03),
                at(sin * 0.46 + cos * 0.03, 0.95, cos * 0.46 - sin * 0.03),
                at(sin * 0.62, 0.37, cos * 0.62),
            ],
            shade(PANE, 1.3),
        );
    }
    for (sin, cos, _) in turns(4) {
        crown(
            it,
            at(sin * 0.92 + cos * 0.3, 0.55, cos * 0.92 - sin * 0.3),
            at(0.35, 0.3, 0.35),
            7,
            shade(LEAF, 1.4),
        );
    }
}

/// A stand that gives a number for waiting.
pub(crate) fn queue_number_stand(it: &mut Solid, color: Color) {
    cans(it, IRON, &[[0.0, 0.0, 0.0, 0.2, 0.03]]);
    cans(it, STEEL, &[[0.0, 0.03, 0.0, 0.025, 1.0]]);
    it.turned(
        (at(0.0, 1.16, 0.05), -Vec3::Z),
        &[(0.0, 0.16), (0.1, 0.16)],
        18,
        color,
    );
    boxes(it, WHITE, &[[0.0, 1.0, -0.055, 0.08, 0.07, 0.005]]);
    two_sided(
        it,
        &[
            at(-0.03, 1.0, -0.06),
            at(0.03, 1.0, -0.06),
            at(0.03, 0.92, -0.1),
            at(-0.03, 0.92, -0.1),
        ],
        WHITE,
    );
    words(it, at(0.0, 1.2, -0.055), 0.07, "TICKET", WHITE);
}

/// Bars of gold piled on a pallet.
pub(crate) fn stack_of_gold(it: &mut Solid, color: Color) {
    boxes(it, DARK, &[[0.0, 0.0, 0.0, 1.0, 0.12, 0.8]]);
    for level in 0..5_u8 {
        for (x, z, number) in each(4, 3) {
            if level == 4 && number % 2 == 1 {
                continue;
            }
            let y = 0.12 + f32::from(level) * 0.075;
            let (x, z) = if level % 2 == 0 {
                (x * 0.22, z * 0.25)
            } else {
                (x * 0.22, z * 0.25)
            };
            it.bevelled(
                at(x, y + 0.035, z),
                at(0.2, 0.072, 0.235),
                0.015,
                shade(color, 0.85 + 0.1 * f32::from((number + level) % 4)),
            );
        }
    }
}

/// A machine that reads what makes us.
pub(crate) fn gene_sequencer(it: &mut Solid, color: Color) {
    it.bevelled(
        at(0.0, 0.5, 0.0),
        at(0.8, 1.0, 0.7),
        0.04,
        shade(color, 0.8),
    );
    it.bevelled(at(0.0, 1.3, 0.05), at(0.8, 0.6, 0.6), 0.06, color);
    boxes(it, DARK, &[[-0.1, 1.15, -0.26, 0.45, 0.32, 0.02]]);
    labels(it, shade(BLUE, 3.0), &[[-0.1, 1.3, -0.275, 0.4, 0.24]]);
    for level in 0..3_u8 {
        labels(
            it,
            shade(GREEN, 2.0),
            &[[
                -0.18 + f32::from(level) * 0.09,
                1.22 + f32::from(level) * 0.03,
                -0.28,
                0.05,
                0.05,
            ]],
        );
    }
    boxes(it, PANEL_BLUE, &[[0.0, 0.3, -0.355, 0.7, 0.5, 0.01]]);
    boxes(it, STEEL, &[[0.3, 1.2, -0.26, 0.05, 0.2, 0.03]]);
    cans(it, STEEL, &[[-0.25, 1.6, 0.1, 0.05, 0.16]]);
}

/// A chair with a machine that cleans blood.
pub(crate) fn dialysis_chair(it: &mut Solid, color: Color) {
    it.bevelled(at(-0.3, 0.45, 0.0), at(0.7, 0.2, 0.7), 0.06, color);
    turned(it, at(-0.3, 0.5, 0.32), (Vec3::X, 0.45), |it| {
        it.bevelled(at(0.0, 0.4, 0.05), at(0.68, 0.85, 0.16), 0.06, color)
    });
    it.bevelled(at(-0.3, 0.4, -0.6), at(0.64, 0.12, 0.6), 0.04, color);
    for x in [-0.7_f32, 0.1] {
        it.bevelled(
            at(x, 0.62, 0.0),
            at(0.14, 0.12, 0.65),
            0.04,
            shade(color, 1.2),
        );
    }
    boxes(it, IRON, &[[-0.3, 0.05, 0.0, 0.6, 0.3, 0.6]]);
    it.bevelled(at(0.65, 0.7, 0.2), at(0.45, 1.2, 0.45), 0.04, WHITE);
    boxes(it, DARK, &[[0.65, 1.3, 0.1, 0.42, 0.32, 0.06]]);
    labels(it, shade(BLUE, 2.0), &[[0.65, 1.46, 0.065, 0.36, 0.25]]);
    for (x, _, number) in each(3, 1) {
        it.turned(
            (at(0.65 + x * 0.13, 0.95, -0.03), -Vec3::Z),
            &[(0.0, 0.055), (0.04, 0.055)],
            12,
            [RED, BLUE, RED][usize::from(number)],
        );
    }
    it.pipe(
        &[at(0.6, 0.9, -0.05), at(0.3, 0.6, -0.2), at(0.1, 0.7, -0.1)],
        0.012,
        6,
        RED,
    );
    it.pipe(
        &[
            at(0.72, 0.9, -0.05),
            at(0.4, 0.5, -0.25),
            at(0.1, 0.7, 0.05),
        ],
        0.012,
        6,
        RED,
    );
    settle(it);
}

/// A quiet booth where hearing is tried.
pub(crate) fn hearing_booth(it: &mut Solid, color: Color) {
    boxes(
        it,
        color,
        &[
            [0.0, 0.0, 0.0, 1.5, 0.12, 1.4],
            [0.0, 2.05, 0.0, 1.5, 0.12, 1.4],
            [0.0, 0.12, 0.65, 1.5, 1.95, 0.1],
        ],
    );
    boxes(
        it,
        color,
        &[
            [0.7, 0.12, 0.0, 0.1, 1.95, 1.4],
            [-0.7, 0.12, 0.0, 0.1, 1.95, 1.4],
        ],
    );
    boxes(
        it,
        shade(color, 0.8),
        &[[0.35, 0.12, -0.66, 0.6, 1.95, 0.08]],
    );
    boxes(it, PANE, &[[-0.3, 0.9, -0.66, 0.7, 1.0, 0.03]]);
    boxes(it, color, &[[-0.3, 0.12, -0.66, 0.7, 0.8, 0.08]]);
    boxes(it, STEEL, &[[0.12, 1.0, -0.72, 0.03, 0.25, 0.04]]);
    cans(it, IRON, &[[0.0, 0.12, 0.15, 0.18, 0.03]]);
    cans(it, IRON, &[[0.0, 0.15, 0.15, 0.03, 0.35]]);
    cans(it, BLUE, &[[0.0, 0.5, 0.15, 0.2, 0.07]]);
    rings(it, Vec3::Z, (0.1, 0.015), DARK, &[[-0.5, 1.5, 0.55]]);
}
