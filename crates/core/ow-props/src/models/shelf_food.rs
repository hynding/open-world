//! Food for shelves.

use super::bits::{
    COCOA, CREAM, CRUST, DARK, GREEN, LEAF, PANE, RED, YELLOW, each, leaf, settle, turns, two_sided,
};
use super::fits::{beads, boxes, cans, hoops, orbs, pegs, plain, rings, rods};
use super::parts::{SAGE, strewn, words};
use super::{STEEL, WHITE, at};
use crate::solid::{Color, Solid, shade};
use ow_math::Vec3;

/// Gherkins in a jar.
pub(crate) fn gherkins_in_a_jar(it: &mut Solid, color: Color) {
    cans(it, PANE, &[[0.0, 0.0, 0.0, 0.05, 0.15]]);
    cans(it, color, &[[0.0, 0.02, 0.0, 0.051, 0.07]]);
    cans(it, YELLOW, &[[0.0, 0.15, 0.0, 0.052, 0.018]]);
    for (sin, cos, _) in turns(5) {
        orbs(
            it,
            shade(GREEN, 1.3),
            &[[sin * 0.04, 0.1, cos * 0.04, 0.03, 0.09, 0.03]],
        );
    }
}

/// Small jars of baby food.
pub(crate) fn baby_food_jars(it: &mut Solid, color: Color) {
    for (x, y, number) in each(3, 2) {
        let (x, y) = (x * 0.075, 0.04 + y * 0.08);
        cans(it, PANE, &[[x, y, 0.0, 0.033, 0.062]]);
        pegs(
            it,
            if number % 2 == 0 { color } else { GREEN },
            &[[x, y + 0.006, 0.0, 0.034, 0.046]],
        );
        pegs(it, WHITE, &[[x, y + 0.062, 0.0, 0.034, 0.012]]);
    }
}

/// A bag of frozen peas.
pub(crate) fn bag_of_frozen_peas(it: &mut Solid, color: Color) {
    it.bevelled(at(0.0, 0.12, 0.0), at(0.2, 0.2, 0.08), 0.03, color);
    boxes(
        it,
        color,
        &[
            [0.0, 0.21, 0.0, 0.19, 0.03, 0.012],
            [0.0, 0.0, 0.0, 0.19, 0.025, 0.05],
        ],
    );
    plain(it, WHITE, &[[0.0, 0.13, -0.041, 0.13, 0.05, 0.003]]);
    words(it, at(0.0, 0.155, -0.044), 0.035, "PEAS", GREEN);
    for (x, y, _) in each(4, 2) {
        beads(
            it,
            shade(GREEN, 1.6),
            &[[x * 0.032, 0.08 + y * 0.03, -0.037, 0.028, 0.028, 0.02]],
        );
    }
}

/// A round tin of biscuits with its lid off.
pub(crate) fn tin_of_biscuits(it: &mut Solid, color: Color) {
    it.turned(
        (Vec3::ZERO, Vec3::Y),
        &[
            (0.0, 0.11),
            (0.07, 0.11),
            (0.07, 0.105),
            (0.055, 0.105),
            (0.055, 0.0),
        ],
        16,
        color,
    );
    for (sin, cos, _) in turns(6) {
        cans(
            it,
            shade(CRUST, 1.3),
            &[[sin * 0.065, 0.055, cos * 0.065, 0.03, 0.014]],
        );
    }
    cans(it, shade(CRUST, 1.3), &[[0.0, 0.055, 0.0, 0.03, 0.014]]);
    it.turned(
        (at(0.0, 0.115, 0.1), at(0.0, 0.25, -1.0)),
        &[(0.0, 0.113), (0.02, 0.113)],
        16,
        color,
    );
    plain(it, YELLOW, &[[0.0, 0.03, -0.11, 0.09, 0.025, 0.006]]);
}

/// A jar of peanut butter.
pub(crate) fn peanut_butter(it: &mut Solid, color: Color) {
    cans(it, color, &[[0.0, 0.0, 0.0, 0.045, 0.11]]);
    cans(it, RED, &[[0.0, 0.11, 0.0, 0.046, 0.025]]);
    plain(it, WHITE, &[[0.0, 0.03, -0.0445, 0.05, 0.05, 0.004]]);
    pegs(it, RED, &[[0.0, 0.045, 0.0, 0.0462, 0.012]]);
}

/// Flat bread in a bag.
pub(crate) fn stack_of_tortillas(it: &mut Solid, color: Color) {
    for level in 0..6_u8 {
        let (a, b) = strewn(level);
        it.turned(
            (at(a * 0.008, f32::from(level) * 0.008, b * 0.008), Vec3::Y),
            &[(0.0, 0.1), (0.007, 0.1)],
            14,
            if level % 2 == 0 {
                color
            } else {
                shade(color, 0.85)
            },
        );
    }
    plain(it, RED, &[[0.0, 0.049, 0.0, 0.1, 0.002, 0.06]]);
    two_sided(
        it,
        &[
            at(-0.03, 0.03, 0.1),
            at(0.03, 0.03, 0.1),
            at(0.05, 0.07, 0.14),
            at(-0.05, 0.07, 0.14),
        ],
        PANE,
    );
}

/// Cups of noodles to pour water on.
pub(crate) fn cups_of_noodles(it: &mut Solid, color: Color) {
    for (x, y, number) in each(2, 2) {
        let (x, y) = (x * 0.11, 0.06 + y * 0.115);
        it.turned(
            (at(x, y - 0.0, 0.0), Vec3::Y),
            &[(0.0, 0.034), (0.1, 0.046), (0.105, 0.049), (0.11, 0.049)],
            11,
            WHITE,
        );
        it.turned(
            (at(x, y + 0.025, 0.0), Vec3::Y),
            &[(0.0, 0.038), (0.05, 0.0435)],
            11,
            if number % 3 == 0 { color } else { YELLOW },
        );
        pegs(it, CREAM, &[[x, y + 0.11, 0.0, 0.047, 0.002]]);
    }
    settle(it);
}

/// An open box of chocolates.
pub(crate) fn box_of_chocolates(it: &mut Solid, color: Color) {
    boxes(it, color, &[[0.0, 0.0, 0.0, 0.26, 0.03, 0.18]]);
    two_sided(
        it,
        &[
            at(-0.13, 0.03, 0.09),
            at(0.13, 0.03, 0.09),
            at(0.13, 0.2, 0.13),
            at(-0.13, 0.2, 0.13),
        ],
        color,
    );
    plain(it, CREAM, &[[0.0, 0.027, 0.0, 0.24, 0.005, 0.16]]);
    for (x, z, number) in each(5, 3) {
        if number % 3 == 0 {
            boxes(
                it,
                shade(COCOA, 2.0),
                &[[x * 0.047, 0.032, z * 0.05, 0.032, 0.018, 0.032]],
            );
        } else {
            beads(
                it,
                if number % 2 == 0 { COCOA } else { CREAM },
                &[[x * 0.047, 0.04, z * 0.05, 0.036, 0.026, 0.036]],
            );
        }
    }
    rings(it, Vec3::Z, (0.03, 0.006), YELLOW, &[[0.0, 0.12, 0.1]]);
}

/// Mushrooms in a small box.
pub(crate) fn mushrooms_in_a_box(it: &mut Solid, color: Color) {
    it.turned(
        (at(0.0, 0.0, 0.0), Vec3::Y),
        &[(0.0, 0.1), (0.06, 0.125), (0.06, 0.115), (0.02, 0.1)],
        4,
        color,
    );
    for (x, z, number) in each(3, 3) {
        let y = 0.055 + f32::from(number % 2) * 0.012;
        beads(
            it,
            shade(CREAM, 1.1),
            &[[x * 0.045, y, z * 0.045, 0.05, 0.035, 0.05]],
        );
        pegs(it, CREAM, &[[x * 0.045, y - 0.03, z * 0.045, 0.01, 0.03]]);
    }
}

/// Half a melon in film.
pub(crate) fn half_a_melon(it: &mut Solid, color: Color) {
    it.placed(
        at(0.0, 0.09, 0.02),
        ow_math::Quat::from_axis_angle(Vec3::X, -0.5),
        |it| {
            it.turned(
                (at(0.0, 0.0, 0.09), -Vec3::Z),
                &[(0.0, 0.01), (0.02, 0.055), (0.06, 0.085), (0.1, 0.09)],
                14,
                SAGE,
            );
            it.turned(
                (at(0.0, 0.0, -0.01), -Vec3::Z),
                &[(0.0, 0.09), (0.002, 0.084)],
                14,
                CREAM,
            );
            it.turned(
                (at(0.0, 0.0, -0.012), -Vec3::Z),
                &[(0.0, 0.082), (0.003, 0.08)],
                14,
                color,
            );
            it.turned(
                (at(0.0, 0.0, -0.015), -Vec3::Z),
                &[(0.0, 0.035), (0.004, 0.03)],
                10,
                CRUST,
            );
        },
    );
    settle(it);
}

/// A tray of cinnamon rolls.
pub(crate) fn cinnamon_rolls(it: &mut Solid, color: Color) {
    boxes(it, STEEL, &[[0.0, 0.0, 0.0, 0.28, 0.02, 0.2]]);
    for (x, z, _) in each(3, 2) {
        let (x, z) = (x * 0.087, z * 0.09);
        cans(it, color, &[[x, 0.02, z, 0.04, 0.035]]);
        hoops(it, Vec3::Y, (0.024, 0.006), CREAM, &[[x, 0.058, z]]);
        beads(it, CREAM, &[[x, 0.057, z, 0.02, 0.012, 0.02]]);
    }
}

/// A bag of food for a dog.
pub(crate) fn bag_of_pet_food(it: &mut Solid, color: Color) {
    it.bevelled(at(0.0, 0.16, 0.0), at(0.24, 0.3, 0.11), 0.03, color);
    boxes(it, shade(color, 0.8), &[[0.0, 0.3, 0.0, 0.23, 0.05, 0.015]]);
    plain(it, WHITE, &[[0.0, 0.1, -0.057, 0.17, 0.13, 0.003]]);
    beads(
        it,
        CRUST,
        &[
            [0.0, 0.17, -0.055, 0.07, 0.07, 0.02],
            [0.045, 0.18, -0.055, 0.025, 0.06, 0.018],
            [-0.045, 0.18, -0.055, 0.025, 0.06, 0.018],
        ],
    );
    beads(
        it,
        DARK,
        &[
            [0.0, 0.16, -0.066, 0.02, 0.015, 0.01],
            [0.015, 0.185, -0.065, 0.01, 0.01, 0.006],
            [-0.015, 0.185, -0.065, 0.01, 0.01, 0.006],
        ],
    );
    settle(it);
}

/// A bunch of radishes with their leaves.
pub(crate) fn bunch_of_radishes(it: &mut Solid, color: Color) {
    for (x, z, number) in each(3, 2) {
        let (a, b) = strewn(number);
        let (x, z) = (x * 0.045 + a * 0.01, -0.06 + z * 0.04 + b * 0.01);
        orbs(
            it,
            color,
            &[[x, 0.03 + f32::from(number / 3) * 0.02, z, 0.05, 0.045, 0.05]],
        );
        rods(
            it,
            0.002,
            CREAM,
            &[[x, 0.03, z - 0.02, x + 0.005, 0.01, z - 0.06]],
        );
        rods(
            it,
            0.004,
            shade(LEAF, 2.0),
            &[[x, 0.03, z + 0.02, 0.0, 0.04, 0.06]],
        );
        leaf(
            it,
            at(0.0, 0.04, 0.05),
            at(x * 1.8, 0.07 + b * 0.05, 0.2),
            0.05,
            GREEN,
        );
    }
    cans(it, shade(RED, 1.3), &[[0.0, 0.03, 0.055, 0.016, 0.014]]);
    settle(it);
}

/// Tall tins of a drink with a lightning flash.
pub(crate) fn energy_drinks(it: &mut Solid, color: Color) {
    for (x, z, _) in each(3, 2) {
        let (x, z) = (x * 0.062, z * 0.062);
        cans(it, color, &[[x, 0.0, z, 0.028, 0.16]]);
        pegs(it, shade(STEEL, 1.3), &[[x, 0.16, z, 0.024, 0.006]]);
        two_sided(
            it,
            &[
                at(x + 0.012, 0.13, z - 0.0285),
                at(x - 0.004, 0.085, z - 0.0285),
                at(x + 0.002, 0.085, z - 0.0285),
            ],
            shade(GREEN, 2.5),
        );
        two_sided(
            it,
            &[
                at(x - 0.012, 0.035, z - 0.0285),
                at(x + 0.008, 0.09, z - 0.0285),
                at(x - 0.002, 0.09, z - 0.0285),
            ],
            shade(GREEN, 2.5),
        );
    }
}
