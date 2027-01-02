//! Rides and stalls of a travelling fair.

use super::bits::{
    BLUE, BRASS, CREAM, DARK, GREEN, ORANGE, PANE, RED, YELLOW, each, gay, settle, turned, turns,
    two_sided, upright,
};
use super::fits::{beads, boxes, cans, labels, orbs, rods};
use super::parts::{BARK, PINK, VIOLET, star, words};
use super::{IRON, RUBBER, STEEL, WHITE, WOOD, at};
use crate::glow::GLOW;
use crate::solid::{Color, Solid, shade};
use ow_math::Vec3;
use std::f32::consts::{FRAC_PI_2, TAU};

/// A tower with a bell to ring with a mallet.
pub(crate) fn ring_the_bell_tower(it: &mut Solid, color: Color) {
    boxes(it, color, &[[0.0, 0.0, 0.0, 1.3, 0.3, 0.9]]);
    boxes(it, color, &[[0.0, 0.3, 0.2, 0.8, 4.2, 0.16]]);
    labels(it, CREAM, &[[0.0, 2.5, 0.115, 0.5, 3.6]]);
    for level in 0..7_u8 {
        let y = 0.9 + f32::from(level) * 0.52;
        labels(it, gay(level), &[[0.0, y, 0.112, 0.5, 0.2]]);
    }
    boxes(it, IRON, &[[0.0, 0.4, 0.1, 0.05, 3.9, 0.02]]);
    boxes(it, BRASS, &[[0.0, 1.9, 0.08, 0.14, 0.16, 0.05]]);
    upright(
        it,
        at(0.0, 4.55, 0.1),
        &[(0.0, 0.28), (0.06, 0.26), (0.2, 0.18), (0.28, 0.05)],
        14,
        BRASS,
    );
    star(it, at(0.0, 5.05, 0.18), 0.3, YELLOW);
    for side in [-1.0_f32, 1.0] {
        for level in 0..10_u8 {
            beads(
                it,
                GLOW,
                &[[
                    side * 0.33,
                    0.6 + f32::from(level) * 0.42,
                    0.11,
                    0.08,
                    0.08,
                    0.08,
                ]],
            );
        }
    }
    cans(it, RUBBER, &[[0.0, 0.3, -0.25, 0.17, 0.1]]);
    rods(it, 0.025, WOOD, &[[0.75, 0.05, -0.5, 0.75, 0.9, -0.1]]);
    it.bar(at(0.58, 0.1, -0.5), at(0.92, 0.1, -0.5), 0.1, 10, WOOD);
}

/// Great cups that spin on a round floor.
pub(crate) fn cups_that_spin(it: &mut Solid, color: Color) {
    upright(
        it,
        at(0.0, 0.0, 0.0),
        &[(0.0, 2.4), (0.25, 2.4), (0.3, 2.3)],
        28,
        WHITE,
    );
    for (sin, cos, number) in turns(5) {
        let tone = [color, BLUE, YELLOW, GREEN, VIOLET][usize::from(number)];
        let (x, z) = (sin * 1.5, cos * 1.5);
        upright(it, at(x, 0.3, z), &[(0.0, 0.62), (0.05, 0.62)], 12, WHITE);
        upright(
            it,
            at(x, 0.35, z),
            &[
                (0.0, 0.3),
                (0.15, 0.5),
                (0.75, 0.64),
                (0.75, 0.56),
                (0.25, 0.4),
            ],
            12,
            tone,
        );
        it.pipe(
            &[
                at(x + sin * 0.6, 0.95, z + cos * 0.6),
                at(x + sin * 0.85, 0.85, z + cos * 0.85),
                at(x + sin * 0.55, 0.55, z + cos * 0.55),
            ],
            0.035,
            6,
            tone,
        );
        cans(it, STEEL, &[[x, 0.5, z, 0.03, 0.35]]);
        cans(it, RED, &[[x, 0.85, z, 0.17, 0.03]]);
    }
    upright(
        it,
        at(0.0, 0.3, 0.0),
        &[
            (0.0, 0.4),
            (0.25, 0.5),
            (0.6, 0.45),
            (0.7, 0.3),
            (0.75, 0.05),
        ],
        14,
        BLUE,
    );
    it.pipe(
        &[at(0.4, 0.6, 0.0), at(0.65, 0.75, 0.0), at(0.8, 1.0, 0.0)],
        0.06,
        6,
        BLUE,
    );
}

/// A small carousel with horses on bars.
pub(crate) fn small_carousel(it: &mut Solid, color: Color) {
    upright(
        it,
        at(0.0, 0.0, 0.0),
        &[(0.0, 2.3), (0.25, 2.3), (0.3, 2.2)],
        20,
        color,
    );
    upright(it, at(0.0, 0.3, 0.0), &[(0.0, 0.5), (2.4, 0.5)], 12, CREAM);
    upright(
        it,
        at(0.0, 2.7, 0.0),
        &[(0.0, 2.4), (0.35, 2.4), (1.2, 0.15), (1.3, 0.05)],
        20,
        color,
    );
    for (sin, cos, number) in turns(16) {
        beads(
            it,
            if number % 2 == 0 { GLOW } else { YELLOW },
            &[[sin * 2.4, 2.88, cos * 2.4, 0.12, 0.12, 0.12]],
        );
    }
    for (sin, cos, number) in turns(6) {
        let (x, z) = (sin * 1.6, cos * 1.6);
        let y = 0.95 + f32::from(number % 2) * 0.25;
        let tone = [WHITE, BARK, CREAM][usize::from(number % 3)];
        rods(it, 0.025, BRASS, &[[x, 0.3, z, x, 2.75, z]]);
        turned(
            it,
            at(x, y, z),
            (Vec3::Y, sin.atan2(cos) + FRAC_PI_2),
            |it| {
                orbs(it, tone, &[[0.0, 0.2, 0.0, 0.32, 0.36, 0.8]]);
                it.pipe(
                    &[
                        at(0.0, 0.3, -0.3),
                        at(0.0, 0.55, -0.45),
                        at(0.0, 0.68, -0.5),
                    ],
                    0.09,
                    6,
                    tone,
                );
                orbs(it, tone, &[[0.0, 0.66, -0.6, 0.16, 0.18, 0.34]]);
                rods(
                    it,
                    0.035,
                    tone,
                    &[
                        [0.1, 0.1, -0.25, 0.1, -0.1, -0.5],
                        [-0.1, 0.1, -0.25, -0.1, -0.1, -0.5],
                        [0.1, 0.1, 0.25, 0.1, -0.15, 0.42],
                        [-0.1, 0.1, 0.25, -0.1, -0.15, 0.42],
                    ],
                );
                boxes(it, gay(number), &[[0.0, 0.36, 0.02, 0.34, 0.05, 0.28]]);
                it.pipe(
                    &[at(0.0, 0.25, 0.38), at(0.0, 0.2, 0.52), at(0.0, 0.0, 0.55)],
                    0.03,
                    6,
                    DARK,
                );
            },
        );
    }
    rods(it, 0.02, STEEL, &[[0.0, 3.9, 0.0, 0.0, 4.5, 0.0]]);
    two_sided(
        it,
        &[at(0.0, 4.5, 0.0), at(0.5, 4.35, 0.0), at(0.0, 4.2, 0.0)],
        YELLOW,
    );
}

/// A swing boat with seats at both ends.
pub(crate) fn boat_that_swings_high(it: &mut Solid, color: Color) {
    boxes(
        it,
        IRON,
        &[
            [0.0, 0.0, 1.2, 4.4, 0.15, 0.3],
            [0.0, 0.0, -1.2, 4.4, 0.15, 0.3],
        ],
    );
    for side in [-1.0_f32, 1.0] {
        rods(
            it,
            0.09,
            YELLOW,
            &[
                [1.9, 0.1, side * 1.2, 0.05, 4.0, side * 1.05],
                [-1.9, 0.1, side * 1.2, -0.05, 4.0, side * 1.05],
            ],
        );
    }
    rods(it, 0.12, YELLOW, &[[0.0, 4.0, -1.2, 0.0, 4.0, 1.2]]);
    turned(it, at(0.0, 4.0, 0.0), (Vec3::Z, 0.28), |it| {
        rods(
            it,
            0.05,
            STEEL,
            &[
                [0.0, 0.0, 0.7, 1.0, -2.5, 0.55],
                [-0.0, 0.0, 0.7, -1.0, -2.5, 0.55],
                [0.0, 0.0, -0.7, 1.0, -2.5, -0.55],
                [-0.0, 0.0, -0.7, -1.0, -2.5, -0.55],
            ],
        );
        for side in [-1.0_f32, 1.0] {
            it.plate(
                at(0.0, -2.9, side * 0.62),
                &[
                    (-2.1, 0.75),
                    (-1.3, -0.25),
                    (1.3, -0.25),
                    (2.1, 0.75),
                    (1.2, 0.35),
                    (-1.2, 0.35),
                ],
                0.07,
                (color, shade(color, 0.8)),
            );
        }
        boxes(it, shade(color, 0.7), &[[0.0, -3.13, 0.0, 2.6, 0.06, 1.2]]);
        for (x, _, _) in each(5, 1) {
            boxes(it, RED, &[[x * 0.55, -2.9, 0.0, 0.3, 0.08, 1.15]]);
            boxes(
                it,
                RED,
                &[[x * 0.55 + x.signum() * 0.14, -2.85, 0.0, 0.05, 0.35, 1.15]],
            );
        }
        orbs(
            it,
            YELLOW,
            &[
                [2.1, -2.1, 0.0, 0.35, 0.35, 0.35],
                [-2.1, -2.1, 0.0, 0.35, 0.35, 0.35],
            ],
        );
    });
}

/// A crooked mirror in a bright frame.
pub(crate) fn mirror_that_bends_you(it: &mut Solid, color: Color) {
    it.plate(
        at(0.0, 1.3, 0.05),
        &[
            (-0.7, -1.2),
            (0.7, -1.2),
            (0.85, -0.4),
            (0.6, 0.1),
            (0.85, 0.7),
            (0.5, 1.2),
            (-0.5, 1.2),
            (-0.85, 0.7),
            (-0.6, 0.1),
            (-0.85, -0.4),
        ],
        0.1,
        (color, RED),
    );
    it.plate(
        at(0.0, 1.3, -0.02),
        &[
            (-0.55, -1.05),
            (0.55, -1.05),
            (0.68, -0.4),
            (0.45, 0.1),
            (0.68, 0.7),
            (0.4, 1.05),
            (-0.4, 1.05),
            (-0.68, 0.7),
            (-0.45, 0.1),
            (-0.68, -0.4),
        ],
        0.06,
        (PANE, PANE),
    );
    two_sided(
        it,
        &[
            at(-0.3, 0.6, -0.056),
            at(-0.15, 0.6, -0.056),
            at(0.2, 1.5, -0.056),
            at(0.05, 1.5, -0.056),
        ],
        WHITE,
    );
    boxes(
        it,
        color,
        &[
            [0.6, 0.0, 0.1, 0.12, 0.12, 1.0],
            [-0.6, 0.0, 0.1, 0.12, 0.12, 1.0],
        ],
    );
    rods(
        it,
        0.03,
        WOOD,
        &[
            [0.6, 0.1, 0.5, 0.55, 1.6, 0.12],
            [-0.6, 0.1, 0.5, -0.55, 1.6, 0.12],
        ],
    );
    words(it, at(0.0, 2.43, -0.006), 0.17, "HA HA", DARK);
    settle(it);
}

/// A small hut that sells tickets for the fair.
pub(crate) fn hut_with_striped_roof(it: &mut Solid, color: Color) {
    boxes(it, color, &[[0.0, 0.0, 0.0, 1.5, 1.0, 1.3]]);
    boxes(
        it,
        WHITE,
        &[
            [0.7, 1.0, 0.6, 0.1, 1.15, 0.1],
            [-0.7, 1.0, 0.6, 0.1, 1.15, 0.1],
            [0.7, 1.0, -0.6, 0.1, 1.15, 0.1],
            [-0.7, 1.0, -0.6, 0.1, 1.15, 0.1],
        ],
    );
    boxes(it, color, &[[0.0, 1.0, 0.6, 1.5, 1.15, 0.08]]);
    boxes(it, WHITE, &[[0.0, 1.0, -0.72, 1.6, 0.05, 0.3]]);
    for (sin, cos, number) in turns(12) {
        let a = f32::from(number + 1) * TAU / 12.0;
        two_sided(
            it,
            &[
                at(sin * 1.15, 2.15, cos * 1.05),
                at(a.sin() * 1.15, 2.15, -a.cos() * 1.05),
                at(0.0, 3.1, 0.0),
            ],
            if number % 2 == 0 { color } else { WHITE },
        );
        beads(
            it,
            GLOW,
            &[[sin * 1.14, 2.13, cos * 1.04, 0.09, 0.09, 0.09]],
        );
    }
    words(it, at(0.0, 0.6, -0.66), 0.2, "TICKETS", WHITE);
    labels(it, YELLOW, &[[0.45, 0.25, -0.66, 0.3, 0.2]]);
    labels(it, YELLOW, &[[-0.45, 0.25, -0.66, 0.3, 0.2]]);
    two_sided(
        it,
        &[at(0.0, 3.6, 0.0), at(0.4, 3.45, 0.0), at(0.0, 3.3, 0.0)],
        YELLOW,
    );
    rods(it, 0.015, STEEL, &[[0.0, 3.0, 0.0, 0.0, 3.6, 0.0]]);
}

/// A round trough of yellow ducks to hook.
pub(crate) fn ducks_to_hook(it: &mut Solid, color: Color) {
    upright(
        it,
        at(0.0, 0.0, 0.0),
        &[(0.0, 1.2), (0.75, 1.3), (0.75, 1.15), (0.62, 1.1)],
        20,
        color,
    );
    upright(
        it,
        at(0.0, 0.5, 0.0),
        &[(0.0, 1.0), (0.13, 1.14)],
        20,
        shade(BLUE, 1.2),
    );
    upright(
        it,
        at(0.0, 0.5, 0.0),
        &[(0.0, 0.4), (0.7, 0.4), (0.75, 0.1)],
        12,
        WHITE,
    );
    for (sin, cos, _) in turns(11) {
        let (x, z) = (sin * 0.78, cos * 0.78);
        orbs(it, YELLOW, &[[x, 0.68, z, 0.17, 0.13, 0.22]]);
        orbs(
            it,
            YELLOW,
            &[[x + cos * 0.07, 0.8, z - sin * 0.07, 0.11, 0.11, 0.11]],
        );
        beads(
            it,
            ORANGE,
            &[[x + cos * 0.14, 0.79, z - sin * 0.14, 0.06, 0.03, 0.06]],
        );
    }
    for (sin, cos, _) in turns(4) {
        let a = (sin + cos) * 0.72;
        let b = (cos - sin) * 0.72;
        rods(
            it,
            0.012,
            WOOD,
            &[[a * 1.25, 0.78, b * 1.25, a * 0.5, 1.45, b * 0.5]],
        );
    }
    for (x, tone) in [(-0.2_f32, PINK), (0.15, BARK)] {
        orbs(
            it,
            tone,
            &[
                [x, 1.36, 0.0, 0.26, 0.28, 0.22],
                [x, 1.56, -0.02, 0.18, 0.17, 0.17],
            ],
        );
    }
    cans(it, WOOD, &[[0.0, 1.2, 0.0, 0.03, 1.3]]);
    upright(
        it,
        at(0.0, 2.4, 0.0),
        &[(0.0, 1.3), (0.05, 1.3), (0.6, 0.05)],
        14,
        RED,
    );
}

/// A tower with a slide that winds round it.
pub(crate) fn slide_round_a_tower(it: &mut Solid, color: Color) {
    for level in 0..6_u8 {
        upright(
            it,
            at(0.0, f32::from(level) * 0.7, 0.0),
            &[
                (0.0, 1.0 - f32::from(level) * 0.06),
                (0.7, 0.94 - f32::from(level) * 0.06),
            ],
            16,
            if level % 2 == 0 { color } else { WHITE },
        );
    }
    upright(
        it,
        at(0.0, 5.1, 0.0),
        &[(0.0, 0.95), (0.05, 0.95), (1.0, 0.05)],
        16,
        color,
    );
    for (sin, cos, _) in turns(6) {
        rods(
            it,
            0.04,
            WHITE,
            &[[sin * 0.6, 4.2, cos * 0.6, sin * 0.75, 5.15, cos * 0.75]],
        );
    }
    for step in 0..26_u8 {
        let t = |n: u8| {
            let a = f32::from(n) * 0.42;
            let y = 4.1 - f32::from(n) * 0.15;
            (a.sin(), a.cos(), y)
        };
        let (s1, c1, y1) = t(step);
        let (s2, c2, y2) = t(step + 1);
        let (near1, near2) = (1.0 - y1 * 0.085, 1.0 - y2 * 0.085);
        two_sided(
            it,
            &[
                at(s1 * near1, y1, c1 * near1),
                at(s1 * (near1 + 0.6), y1, c1 * (near1 + 0.6)),
                at(s2 * (near2 + 0.6), y2, c2 * (near2 + 0.6)),
                at(s2 * near2, y2, c2 * near2),
            ],
            YELLOW,
        );
        two_sided(
            it,
            &[
                at(s1 * (near1 + 0.6), y1 - 0.05, c1 * (near1 + 0.6)),
                at(s1 * (near1 + 0.6), y1 + 0.22, c1 * (near1 + 0.6)),
                at(s2 * (near2 + 0.6), y2 + 0.22, c2 * (near2 + 0.6)),
                at(s2 * (near2 + 0.6), y2 - 0.05, c2 * (near2 + 0.6)),
            ],
            BLUE,
        );
    }
    boxes(it, DARK, &[[0.0, 0.0, -0.96, 0.6, 1.5, 0.1]]);
    two_sided(
        it,
        &[at(0.0, 6.7, 0.0), at(0.5, 6.5, 0.0), at(0.0, 6.3, 0.0)],
        YELLOW,
    );
    rods(it, 0.02, STEEL, &[[0.0, 6.0, 0.0, 0.0, 6.7, 0.0]]);
    settle(it);
}

/// A round tent with stars and a glass ball.
pub(crate) fn tent_of_a_fortune_teller(it: &mut Solid, color: Color) {
    for (sin, cos, number) in turns(14) {
        if number != 0 {
            let a = (f32::from(number) + 1.0) * TAU / 14.0;
            two_sided(
                it,
                &[
                    at(sin * 1.3, 0.0, cos * 1.3),
                    at(a.sin() * 1.3, 0.0, -a.cos() * 1.3),
                    at(a.sin() * 1.25, 2.0, -a.cos() * 1.25),
                    at(sin * 1.25, 2.0, cos * 1.25),
                ],
                if number % 2 == 0 {
                    color
                } else {
                    shade(color, 1.5)
                },
            );
        }
    }
    upright(
        it,
        at(0.0, 1.95, 0.0),
        &[(0.0, 1.42), (0.12, 1.42), (0.5, 0.8), (1.3, 0.05)],
        14,
        color,
    );
    for (sin, cos, number) in turns(14) {
        beads(
            it,
            if number % 2 == 0 { GLOW } else { YELLOW },
            &[[sin * 1.42, 1.98, cos * 1.42, 0.09, 0.09, 0.09]],
        );
    }
    for (x, y) in [(-0.75_f32, 1.3_f32), (0.75, 1.3)] {
        star(it, at(x, y, -1.17), 0.16, YELLOW);
    }
    upright(
        it,
        at(-0.1, 0.0, -0.35),
        &[(0.0, 0.45), (0.7, 0.4), (0.72, 0.05)],
        12,
        RED,
    );
    upright(
        it,
        at(-0.1, 0.72, -0.35),
        &[(0.0, 0.12), (0.06, 0.06)],
        10,
        BRASS,
    );
    orbs(it, PANE, &[[-0.1, 0.9, -0.35, 0.26, 0.26, 0.26]]);
    words(it, at(0.0, 2.15, -1.43), 0.2, "FUTURE", YELLOW);
    orbs(it, YELLOW, &[[0.0, 3.3, 0.0, 0.16, 0.16, 0.16]]);
    settle(it);
}
