//! What a town of films is known by.

use super::bits::{
    BLUE, BRASS, CONCRETE, CRUST, DARK, PANE, RED, YELLOW, each, limb, settle, turned, turns,
    two_sided, upright,
};
use super::fits::{beads, boxes, cans, labels, orbs, rings, rods};
use super::parts::{VIOLET, star, words};
use super::{WHITE, at};
use crate::glow::GLOW;
use crate::solid::{Color, Solid, shade};
use ow_math::Vec3;
use std::f32::consts::FRAC_PI_2;

/// A pink star set in dark stone in the pavement.
pub(crate) fn star_in_the_pavement(it: &mut Solid, color: Color) {
    boxes(it, shade(DARK, 5.0), &[[0.0, 0.0, 0.0, 1.0, 0.03, 1.0]]);
    turned(it, at(0.0, 0.034, 0.0), (Vec3::X, FRAC_PI_2), |it| {
        star(it, Vec3::ZERO, 0.44, BRASS);
        star(it, at(0.0, 0.0, -0.004), 0.41, color);
    });
    cans(it, BRASS, &[[0.0, 0.036, 0.02, 0.09, 0.006]]);
    cans(it, DARK, &[[0.0, 0.04, 0.02, 0.07, 0.005]]);
    boxes(
        it,
        BRASS,
        &[
            [0.48, 0.03, 0.48, 0.02, 0.004, 0.02],
            [-0.48, 0.03, 0.48, 0.02, 0.004, 0.02],
            [0.48, 0.03, -0.48, 0.02, 0.004, 0.02],
            [-0.48, 0.03, -0.48, 0.02, 0.004, 0.02],
        ],
    );
}

/// A slab with the hands and shoes of a star.
pub(crate) fn hands_in_cement(it: &mut Solid, color: Color) {
    boxes(it, color, &[[0.0, 0.0, 0.0, 1.1, 0.05, 1.1]]);
    for side in [-1.0_f32, 1.0] {
        boxes(
            it,
            shade(color, 0.55),
            &[[side * 0.2, 0.05, -0.1, 0.15, 0.004, 0.16]],
        );
        for finger in 0..4_u8 {
            boxes(
                it,
                shade(color, 0.55),
                &[[
                    side * 0.2 + f32::from(finger) * 0.04 - 0.06,
                    0.05,
                    -0.24,
                    0.026,
                    0.004,
                    0.12,
                ]],
            );
        }
        boxes(
            it,
            shade(color, 0.55),
            &[[side * 0.1, 0.05, -0.12, 0.08, 0.004, 0.03]],
        );
        orbs(
            it,
            shade(color, 0.5),
            &[[side * 0.12, 0.05, 0.28, 0.12, 0.012, 0.3]],
        );
    }
    it.pipe(
        &[
            at(-0.4, 0.055, -0.42),
            at(-0.3, 0.055, -0.36),
            at(-0.2, 0.055, -0.43),
            at(-0.05, 0.055, -0.36),
            at(0.1, 0.055, -0.42),
            at(0.25, 0.055, -0.38),
            at(0.4, 0.055, -0.44),
        ],
        0.008,
        6,
        shade(color, 0.45),
    );
    boxes(
        it,
        shade(BRASS, 0.6),
        &[
            [0.0, 0.05, 0.54, 1.1, 0.01, 0.02],
            [0.0, 0.05, -0.54, 1.1, 0.01, 0.02],
        ],
    );
    boxes(
        it,
        shade(BRASS, 0.6),
        &[
            [0.54, 0.05, 0.0, 0.02, 0.01, 1.06],
            [-0.54, 0.05, 0.0, 0.02, 0.01, 1.06],
        ],
    );
}

/// A great reel of film in bronze.
pub(crate) fn reel_of_film_in_bronze(it: &mut Solid, color: Color) {
    boxes(it, shade(CONCRETE, 0.7), &[[0.0, 0.0, 0.0, 1.7, 0.35, 0.9]]);
    for z in [-0.2_f32, 0.2] {
        rings(it, Vec3::Z, (1.0, 0.07), color, &[[0.0, 1.4, z]]);
        rings(it, Vec3::Z, (0.32, 0.07), color, &[[0.0, 1.4, z]]);
        for (sin, cos, _) in turns(5) {
            it.bar(
                at(sin * 0.32, 1.4 + cos * 0.32, z),
                at(sin * 0.95, 1.4 + cos * 0.95, z),
                0.07,
                8,
                color,
            );
        }
    }
    it.turned(
        (at(0.0, 1.4, -0.18), Vec3::Z),
        &[(0.0, 0.78), (0.36, 0.78)],
        24,
        DARK,
    );
    it.pipe(
        &[
            at(0.1, 0.42, 0.0),
            at(0.9, 0.4, 0.0),
            at(1.3, 0.08, 0.0),
            at(1.9, 0.04, 0.0),
        ],
        0.03,
        5,
        DARK,
    );
    settle(it);
}

/// A gilded figure on a black stone.
pub(crate) fn golden_winner(it: &mut Solid, color: Color) {
    upright(
        it,
        at(0.0, 0.0, 0.0),
        &[
            (0.0, 0.5),
            (0.5, 0.5),
            (0.55, 0.42),
            (0.7, 0.42),
            (0.7, 0.3),
        ],
        20,
        shade(DARK, 2.0),
    );
    it.turned(
        (at(0.0, 0.7, 0.0), Vec3::Y),
        &[
            (0.0, 0.2),
            (0.1, 0.2),
            (0.15, 0.12),
            (1.0, 0.16),
            (1.3, 0.2),
            (1.9, 0.26),
            (2.0, 0.2),
            (2.05, 0.08),
            (2.15, 0.07),
        ],
        14,
        color,
    );
    orbs(it, color, &[[0.0, 3.0, 0.0, 0.24, 0.3, 0.26]]);
    for side in [-1.0_f32, 1.0] {
        limb(
            it,
            [
                at(side * 0.24, 2.6, 0.0),
                at(side * 0.5, 2.95, 0.0),
                at(side * 0.2, 3.45, 0.0),
            ],
            (0.07, 0.055, 0.04),
            color,
        );
    }
    star(it, at(0.0, 3.62, 0.0), 0.3, color);
    star(it, at(0.0, 3.62, -0.03), 0.2, BRASS);
    labels(it, shade(BRASS, 1.3), &[[0.0, 0.3, -0.49, 0.3, 0.14]]);
}

/// A small round box where film tickets are sold.
pub(crate) fn box_for_tickets(it: &mut Solid, color: Color) {
    upright(
        it,
        at(0.0, 0.0, 0.0),
        &[
            (0.0, 0.85),
            (0.1, 0.85),
            (0.1, 0.78),
            (1.0, 0.78),
            (1.05, 0.85),
            (1.1, 0.85),
        ],
        8,
        color,
    );
    upright(it, at(0.0, 1.1, 0.0), &[(0.0, 0.72), (1.0, 0.72)], 8, PANE);
    for (sin, cos, _) in turns(8) {
        rods(
            it,
            0.035,
            BRASS,
            &[[sin * 0.74, 1.1, cos * 0.74, sin * 0.74, 2.1, cos * 0.74]],
        );
    }
    upright(
        it,
        at(0.0, 2.1, 0.0),
        &[(0.0, 1.0), (0.3, 1.0), (0.4, 0.8), (0.7, 0.1)],
        8,
        color,
    );
    for (sin, cos, _) in turns(16) {
        beads(it, GLOW, &[[sin * 1.0, 2.25, cos * 1.0, 0.1, 0.1, 0.1]]);
    }
    words(it, at(0.0, 2.44, -0.91), 0.15, "TICKETS", GLOW);
    boxes(it, BRASS, &[[0.0, 1.1, -0.75, 0.4, 0.03, 0.2]]);
    boxes(it, DARK, &[[0.0, 1.1, 0.0, 0.2, 0.55, 0.2]]);
    orbs(it, CRUST, &[[0.0, 1.8, 0.0, 0.2, 0.25, 0.22]]);
}

/// Three lit frames with bills of films.
pub(crate) fn bills_of_coming_films(it: &mut Solid, color: Color) {
    boxes(
        it,
        color,
        &[
            [1.55, 0.0, 0.0, 0.1, 2.3, 0.16],
            [-1.55, 0.0, 0.0, 0.1, 2.3, 0.16],
        ],
    );
    boxes(it, color, &[[0.0, 0.5, 0.02, 3.0, 1.75, 0.1]]);
    for (x, _, number) in each(3, 1) {
        let tone = [RED, BLUE, VIOLET][usize::from(number)];
        let x = x * 0.98;
        boxes(it, BRASS, &[[x, 0.58, -0.04, 0.88, 1.55, 0.04]]);
        labels(it, tone, &[[x, 1.35, -0.065, 0.78, 1.44]]);
        labels(it, GLOW, &[[x, 2.18, -0.067, 0.8, 0.05]]);
    }
    orbs(it, YELLOW, &[[0.98, 1.5, -0.05, 0.45, 0.45, 0.1]]);
    two_sided(
        it,
        &[
            at(0.7, 0.75, -0.072),
            at(1.3, 0.75, -0.072),
            at(1.05, 1.25, -0.072),
        ],
        DARK,
    );
    orbs(it, WHITE, &[[0.0, 1.55, -0.05, 0.3, 0.34, 0.1]]);
    boxes(it, WHITE, &[[0.0, 0.8, -0.07, 0.4, 0.55, 0.01]]);
    star(it, at(-0.98, 1.5, -0.072), 0.28, YELLOW);
    words(it, at(-0.98, 0.95, -0.07), 0.11, "THE END", WHITE);
    words(it, at(0.0, 1.95, -0.07), 0.18, "LOVE", WHITE);
    words(it, at(0.98, 1.95, -0.07), 0.18, "MARS", WHITE);
}
