//! Gates, bells and stands of the quarters of a city.

use super::bits::{
    BLUE, BRASS, CONCRETE, CREAM, CRUST, DARK, GREEN, LEAF, ORANGE, RED, YELLOW, at_each,
    cut_at_ground, each, gay, settle, turns, two_sided, upright,
};
use super::fits::{beads, boxes, cans, labels, orbs, plain, rods};
use super::parts::{PINK, awning_stall, words};
use super::{IRON, STEEL, WHITE, WOOD, at};
use crate::glow::LANTERN_GLASS;
use crate::solid::{Color, Solid, shade};

/// A painted gate with curved roofs and dragons.
pub(crate) fn gate_of_dragons(it: &mut Solid, color: Color) {
    for x in [-2.6_f32, -1.5, 1.5, 2.6] {
        boxes(it, CONCRETE, &[[x, 0.0, 0.0, 0.5, 0.6, 0.6]]);
        cans(it, color, &[[x, 0.6, 0.0, 0.18, 3.2]]);
    }
    boxes(
        it,
        BLUE,
        &[
            [0.0, 3.3, 0.0, 3.3, 0.5, 0.3],
            [-2.05, 2.7, 0.0, 1.4, 0.4, 0.28],
            [2.05, 2.7, 0.0, 1.4, 0.4, 0.28],
        ],
    );
    boxes(it, YELLOW, &[[0.0, 3.36, -0.16, 2.6, 0.34, 0.02]]);
    for (x, _, number) in each(9, 1) {
        boxes(
            it,
            if number % 2 == 0 { RED } else { GREEN },
            &[[x * 0.34, 3.8, 0.0, 0.2, 0.22, 0.5]],
        );
    }
    for (x, y, wide) in [
        (0.0_f32, 4.0_f32, 2.1_f32),
        (-2.1, 3.1, 1.1),
        (2.1, 3.1, 1.1),
    ] {
        for side in [-1.0_f32, 1.0] {
            two_sided(
                it,
                &[
                    at(x - wide, y + 0.25, side * 0.9),
                    at(x - wide * 0.8, y + 0.1, side * 0.85),
                    at(x + wide * 0.8, y + 0.1, side * 0.85),
                    at(x + wide, y + 0.25, side * 0.9),
                    at(x + wide * 0.85, y + 0.65, 0.0),
                    at(x - wide * 0.85, y + 0.65, 0.0),
                ],
                shade(GREEN, 0.8),
            );
            orbs(
                it,
                YELLOW,
                &[[x - wide * 0.9 * side, y + 0.35, 0.0, 0.2, 0.3, 0.16]],
            );
        }
        rods(
            it,
            0.07,
            YELLOW,
            &[[
                x - wide * 0.85,
                y + 0.66,
                0.0,
                x + wide * 0.85,
                y + 0.66,
                0.0,
            ]],
        );
    }
    for side in [-1.0_f32, 1.0] {
        it.pipe(
            &[
                at(side * 1.6, 4.72, 0.0),
                at(side * 1.25, 4.95, 0.0),
                at(side * 0.9, 4.78, 0.0),
                at(side * 0.5, 5.0, 0.0),
                at(side * 0.25, 4.95, 0.0),
            ],
            0.07,
            6,
            YELLOW,
        );
        orbs(it, RED, &[[side * 0.2, 5.0, 0.0, 0.22, 0.18, 0.16]]);
    }
    orbs(it, RED, &[[0.0, 4.95, 0.0, 0.22, 0.22, 0.22]]);
}

/// Red lanterns on lines from a pole.
pub(crate) fn pole_of_red_lanterns(it: &mut Solid, color: Color) {
    cans(it, CONCRETE, &[[0.0, 0.0, 0.0, 0.25, 0.12]]);
    cans(it, IRON, &[[0.0, 0.0, 0.0, 0.06, 3.9]]);
    rods(
        it,
        0.03,
        IRON,
        &[
            [0.0, 3.6, 0.0, 1.1, 3.6, 0.0],
            [-0.0, 3.6, 0.0, -1.1, 3.6, 0.0],
        ],
    );
    rods(
        it,
        0.03,
        IRON,
        &[
            [0.0, 3.3, 0.0, 0.0, 3.3, 1.1],
            [0.0, 3.3, -0.0, 0.0, 3.3, -1.1],
        ],
    );
    for (x, y, z) in [
        (1.05_f32, 3.6_f32, 0.0_f32),
        (-1.05, 3.6, 0.0),
        (0.0, 3.3, 1.05),
        (0.0, 3.3, -1.05),
        (0.55, 3.6, 0.0),
        (-0.55, 3.6, 0.0),
    ] {
        rods(it, 0.008, IRON, &[[x, y, z, x, y - 0.2, z]]);
        orbs(it, color, &[[x, y - 0.45, z, 0.44, 0.4, 0.44]]);
        cans(
            it,
            BRASS,
            &[[x, y - 0.28, z, 0.1, 0.05], [x, y - 0.68, z, 0.1, 0.05]],
        );
        rods(it, 0.02, YELLOW, &[[x, y - 0.68, z, x, y - 0.95, z]]);
    }
    orbs(it, LANTERN_GLASS, &[[0.0, 4.0, 0.0, 0.24, 0.24, 0.24]]);
}

/// A noodle stand with a cloth over its counter.
pub(crate) fn shop_front_with_curtains(it: &mut Solid, color: Color) {
    boxes(it, shade(WOOD, 0.7), &[[0.0, 0.0, -0.2, 2.2, 0.95, 0.5]]);
    boxes(it, WOOD, &[[0.0, 0.95, -0.3, 2.4, 0.06, 0.75]]);
    boxes(
        it,
        shade(WOOD, 0.6),
        &[
            [1.1, 0.0, 0.6, 0.09, 2.2, 0.09],
            [-1.1, 0.0, 0.6, 0.09, 2.2, 0.09],
            [1.1, 0.0, -0.6, 0.09, 2.2, 0.09],
            [-1.1, 0.0, -0.6, 0.09, 2.2, 0.09],
        ],
    );
    two_sided(
        it,
        &[
            at(-1.4, 2.1, -1.0),
            at(1.4, 2.1, -1.0),
            at(1.4, 2.5, 0.0),
            at(-1.4, 2.5, 0.0),
        ],
        shade(IRON, 1.6),
    );
    two_sided(
        it,
        &[
            at(-1.4, 2.1, 0.9),
            at(1.4, 2.1, 0.9),
            at(1.4, 2.5, 0.0),
            at(-1.4, 2.5, 0.0),
        ],
        shade(IRON, 1.6),
    );
    for (x, _, _) in each(5, 1) {
        boxes(it, color, &[[x * 0.44, 1.62, -0.72, 0.41, 0.5, 0.015]]);
    }
    for (x, letter) in [(0.44_f32, "R"), (0.0, "A"), (-0.44, "M")] {
        words(it, at(x, 1.85, -0.732), 0.22, letter, WHITE);
    }
    rods(it, 0.015, WOOD, &[[-1.15, 2.13, -0.72, 1.15, 2.13, -0.72]]);
    for (x, _, _) in each(4, 1) {
        cans(it, RED, &[[x * 0.55, 0.5, -0.95, 0.16, 0.06]]);
        cans(it, IRON, &[[x * 0.55, 0.0, -0.95, 0.03, 0.5]]);
        upright(
            it,
            at(x * 0.55, 1.01, -0.4),
            &[(0.0, 0.06), (0.09, 0.12), (0.09, 0.1)],
            10,
            WHITE,
        );
    }
    upright(
        it,
        at(0.5, 1.01, 0.05),
        &[(0.0, 0.2), (0.3, 0.22), (0.3, 0.18)],
        14,
        STEEL,
    );
    orbs(it, RED, &[[1.25, 1.75, -0.9, 0.3, 0.38, 0.3]]);
    orbs(it, RED, &[[-1.25, 1.75, -0.9, 0.3, 0.38, 0.3]]);
}

/// An old mission bell on a bent iron post.
pub(crate) fn bell_on_a_bent_post(it: &mut Solid, color: Color) {
    cans(it, CONCRETE, &[[0.0, 0.0, 0.0, 0.3, 0.12]]);
    it.pipe(
        &[
            at(0.0, 0.1, 0.0),
            at(0.0, 3.0, 0.0),
            at(0.08, 3.35, 0.0),
            at(0.32, 3.5, 0.0),
            at(0.55, 3.38, 0.0),
            at(0.6, 3.15, 0.0),
        ],
        0.05,
        6,
        color,
    );
    upright(
        it,
        at(0.6, 2.72, 0.0),
        &[
            (0.0, 0.26),
            (0.06, 0.22),
            (0.22, 0.15),
            (0.34, 0.13),
            (0.4, 0.05),
        ],
        14,
        shade(BRASS, 0.55),
    );
    rods(it, 0.02, IRON, &[[0.6, 3.1, 0.0, 0.6, 3.2, 0.0]]);
    orbs(it, IRON, &[[0.6, 2.7, 0.0, 0.08, 0.1, 0.08]]);
    boxes(it, color, &[[0.1, 2.2, -0.06, 0.8, 0.24, 0.03]]);
    words(it, at(0.1, 2.32, -0.08), 0.11, "OLD ROAD", CREAM);
    settle(it);
}

/// A piece of wall painted with birds and suns.
pub(crate) fn wall_of_painted_birds(it: &mut Solid, color: Color) {
    boxes(it, CONCRETE, &[[0.0, 0.0, 0.0, 3.6, 2.4, 0.2]]);
    labels(it, color, &[[0.0, 1.25, -0.103, 3.5, 2.2]]);
    orbs(it, YELLOW, &[[1.1, 1.7, -0.09, 0.8, 0.8, 0.12]]);
    for (sin, cos, _) in turns(10) {
        two_sided(
            it,
            &[
                at(
                    1.1 + sin * 0.45 - cos * 0.07,
                    1.7 + cos * 0.45 + sin * 0.07,
                    -0.112,
                ),
                at(
                    1.1 + sin * 0.45 + cos * 0.07,
                    1.7 + cos * 0.45 - sin * 0.07,
                    -0.112,
                ),
                at(1.1 + sin * 0.68, 1.7 + cos * 0.68, -0.112),
            ],
            ORANGE,
        );
    }
    for (x, y, s, tone) in [
        (-0.9_f32, 1.5_f32, 1.0_f32, RED),
        (0.1, 1.0, 0.7, PINK),
        (-0.2, 1.95, 0.5, WHITE),
    ] {
        two_sided(
            it,
            &[
                at(x - s * 0.5, y, -0.115),
                at(x, y + s * 0.18, -0.115),
                at(x + s * 0.45, y + s * 0.05, -0.115),
                at(x, y - s * 0.12, -0.115),
            ],
            tone,
        );
        two_sided(
            it,
            &[
                at(x - s * 0.05, y + s * 0.1, -0.12),
                at(x + s * 0.3, y + s * 0.6, -0.12),
                at(x + s * 0.25, y + s * 0.05, -0.12),
            ],
            shade(tone, 0.7),
        );
        two_sided(
            it,
            &[
                at(x - s * 0.5, y + s * 0.04, -0.12),
                at(x - s * 0.5, y - s * 0.04, -0.12),
                at(x - s * 0.68, y, -0.12),
            ],
            YELLOW,
        );
    }
    for (x, _, number) in each(9, 1) {
        orbs(
            it,
            if number % 2 == 0 { GREEN } else { LEAF },
            &[[
                x * 0.38,
                0.36,
                -0.08,
                0.5,
                0.5 + f32::from(number % 3) * 0.15,
                0.12,
            ]],
        );
    }
    cut_at_ground(it);
    settle(it);
}

/// A stall hung with paper stars and animals.
pub(crate) fn stall_of_paper_stars(it: &mut Solid, color: Color) {
    awning_stall(it, color);
    for (x, y, tone) in [
        (-0.7_f32, 1.55_f32, YELLOW),
        (0.0, 1.45, BLUE),
        (0.7, 1.55, GREEN),
    ] {
        orbs(it, tone, &[[x, y, -0.75, 0.26, 0.26, 0.26]]);
        for (way, _) in at_each(7) {
            it.turned(
                (at(x, y, -0.75) + way * 0.1, way),
                &[(0.0, 0.07), (0.2, 0.005)],
                6,
                WHITE,
            );
        }
    }
    settle(it);
}

/// A stone lion that guards a door, on a drum.
pub(crate) fn lion_on_a_drum(it: &mut Solid, color: Color) {
    boxes(it, shade(color, 0.85), &[[0.0, 0.0, 0.0, 0.8, 0.35, 1.0]]);
    upright(
        it,
        at(0.0, 0.35, 0.0),
        &[(0.0, 0.38), (0.1, 0.34), (0.2, 0.38)],
        14,
        shade(color, 0.9),
    );
    orbs(
        it,
        color,
        &[
            [0.0, 0.95, 0.12, 0.46, 0.7, 0.6],
            [0.0, 1.35, -0.12, 0.5, 0.5, 0.48],
        ],
    );
    for (way, _) in at_each(20) {
        if way.z > -0.35 {
            beads(
                it,
                shade(color, 1.1),
                &[[
                    way.x * 0.25,
                    1.37 + way.y * 0.26,
                    -0.08 + way.z * 0.25,
                    0.13,
                    0.13,
                    0.13,
                ]],
            );
        }
    }
    cans(
        it,
        color,
        &[
            [0.14, 0.55, -0.28, 0.07, 0.42],
            [-0.14, 0.55, -0.28, 0.07, 0.42],
        ],
    );
    orbs(
        it,
        color,
        &[
            [0.14, 0.6, -0.34, 0.17, 0.12, 0.2],
            [-0.14, 0.6, -0.34, 0.17, 0.12, 0.2],
            [0.22, 0.68, 0.22, 0.2, 0.3, 0.4],
            [-0.22, 0.68, 0.22, 0.2, 0.3, 0.4],
        ],
    );
    boxes(
        it,
        shade(color, 0.5),
        &[[0.0, 1.2, -0.37, 0.22, 0.05, 0.02]],
    );
    orbs(it, color, &[[0.0, 1.31, -0.37, 0.17, 0.12, 0.1]]);
    orbs(
        it,
        DARK,
        &[
            [0.1, 1.43, -0.33, 0.06, 0.06, 0.05],
            [-0.1, 1.43, -0.33, 0.06, 0.06, 0.05],
        ],
    );
    orbs(it, shade(color, 1.1), &[[-0.14, 0.6, -0.5, 0.2, 0.2, 0.2]]);
    it.pipe(
        &[at(0.0, 0.7, 0.4), at(0.0, 1.1, 0.5), at(0.1, 1.3, 0.42)],
        0.05,
        6,
        color,
    );
    settle(it);
}

/// A green stand with papers in many tongues.
pub(crate) fn newsstand_of_the_world(it: &mut Solid, color: Color) {
    boxes(it, color, &[[0.0, 0.0, 0.5, 3.0, 2.4, 0.1]]);
    boxes(
        it,
        color,
        &[
            [1.45, 0.0, 0.1, 0.1, 2.4, 0.8],
            [-1.45, 0.0, 0.1, 0.1, 2.4, 0.8],
        ],
    );
    two_sided(
        it,
        &[
            at(-1.6, 2.4, -0.9),
            at(1.6, 2.4, -0.9),
            at(1.6, 2.65, 0.6),
            at(-1.6, 2.65, 0.6),
        ],
        shade(color, 0.8),
    );
    boxes(
        it,
        shade(color, 1.3),
        &[[0.0, 2.25, -0.88, 3.1, 0.22, 0.05]],
    );
    words(it, at(0.0, 2.36, -0.91), 0.15, "NEWS", CREAM);
    for level in 0..3_u8 {
        let (y, z) = (
            0.35 + f32::from(level) * 0.42,
            -0.35 + f32::from(level) * 0.28,
        );
        boxes(it, WOOD, &[[0.0, y - 0.04, z, 2.8, 0.04, 0.3]]);
        for (x, _, number) in each(9, 1) {
            plain(
                it,
                if (number + level) % 3 == 0 {
                    WHITE
                } else {
                    gay(number + level)
                },
                &[[x * 0.3, y, z, 0.26, 0.32, 0.03]],
            );
            plain(
                it,
                if number % 2 == 0 { DARK } else { RED },
                &[[x * 0.3, y + 0.22, z - 0.017, 0.22, 0.05, 0.004]],
            );
        }
    }
    boxes(it, WOOD, &[[0.0, 0.0, -0.6, 2.8, 0.3, 0.25]]);
    for (x, _, _) in each(6, 1) {
        boxes(
            it,
            shade(WHITE, 0.9),
            &[[x * 0.44, 0.3, -0.6, 0.34, 0.12, 0.24]],
        );
    }
}

/// A round picture of a sun in small stones.
pub(crate) fn paving_with_a_sun(it: &mut Solid, color: Color) {
    upright(
        it,
        at(0.0, 0.0, 0.0),
        &[(0.0, 1.5), (0.04, 1.46)],
        26,
        CONCRETE,
    );
    cans(it, BLUE, &[[0.0, 0.04, 0.0, 1.35, 0.006]]);
    for (sin, cos, number) in turns(16) {
        two_sided(
            it,
            &[
                at(sin * 0.5 - cos * 0.13, 0.05, cos * 0.5 + sin * 0.13),
                at(sin * 0.5 + cos * 0.13, 0.05, cos * 0.5 - sin * 0.13),
                at(
                    sin * (1.0 + f32::from(number % 2) * 0.25),
                    0.052,
                    cos * (1.0 + f32::from(number % 2) * 0.25),
                ),
            ],
            if number % 2 == 0 { color } else { ORANGE },
        );
    }
    cans(it, color, &[[0.0, 0.046, 0.0, 0.55, 0.008]]);
    cans(it, CRUST, &[[0.0, 0.054, 0.0, 0.42, 0.005]]);
    orbs(
        it,
        DARK,
        &[
            [0.15, 0.06, 0.1, 0.09, 0.01, 0.06],
            [-0.15, 0.06, 0.1, 0.09, 0.01, 0.06],
        ],
    );
    it.pipe(
        &[
            at(-0.18, 0.062, -0.1),
            at(-0.08, 0.062, -0.18),
            at(0.08, 0.062, -0.18),
            at(0.18, 0.062, -0.1),
        ],
        0.018,
        6,
        DARK,
    );
    for (sin, cos, number) in turns(24) {
        boxes(
            it,
            if number % 2 == 0 { WHITE } else { CREAM },
            &[[sin * 1.4, 0.04, cos * 1.4, 0.1, 0.008, 0.1]],
        );
    }
}
