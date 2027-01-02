//! Animals that people keep, and where they live.

use super::bits::{
    BASIN, BLUE, BRASS, CONCRETE, CREAM, CRUST, DARK, EARTH, GREEN, LEAF, ORANGE, RED, SAND,
    YELLOW, at_each, blades, corners, each, fan, gable, oval, settle, spoked, stone, turns,
    two_sided, upright,
};
use super::fits::{beads, boxes, cans, labels, orbs, rings, rods};
use super::parts::{BARK, PINK, SAGE};
use super::{IRON, WHITE, WOOD, at};
use crate::solid::{Color, Solid, shade};
use ow_math::Vec3;

/// A small pen with a shed and two goats.
pub(crate) fn pen_with_goats(it: &mut Solid, color: Color) {
    boxes(
        it,
        WOOD,
        &[
            [1.6, 0.0, 1.2, 0.09, 1.0, 0.09],
            [-1.6, 0.0, 1.2, 0.09, 1.0, 0.09],
            [1.6, 0.0, -1.2, 0.09, 1.0, 0.09],
            [-1.6, 0.0, -1.2, 0.09, 1.0, 0.09],
        ],
    );
    boxes(
        it,
        WOOD,
        &[
            [0.0, 0.3, 1.2, 3.2, 0.07, 0.04],
            [0.0, 0.3, -1.2, 3.2, 0.07, 0.04],
            [0.0, 0.75, 1.2, 3.2, 0.07, 0.04],
            [0.0, 0.75, -1.2, 3.2, 0.07, 0.04],
        ],
    );
    boxes(
        it,
        WOOD,
        &[
            [1.6, 0.3, 0.0, 0.04, 0.07, 2.4],
            [-1.6, 0.3, 0.0, 0.04, 0.07, 2.4],
            [1.6, 0.75, 0.0, 0.04, 0.07, 2.4],
            [-1.6, 0.75, 0.0, 0.04, 0.07, 2.4],
        ],
    );
    boxes(it, shade(RED, 0.6), &[[0.8, 0.0, 0.65, 1.2, 0.95, 0.8]]);
    two_sided(
        it,
        &[
            at(0.1, 1.15, 0.1),
            at(1.5, 1.15, 0.1),
            at(1.5, 0.9, 1.15),
            at(0.1, 0.9, 1.15),
        ],
        shade(IRON, 2.0),
    );
    boxes(it, DARK, &[[0.8, 0.0, 0.245, 0.6, 0.75, 0.01]]);
    for (x, z, tone) in [(-0.8_f32, -0.2_f32, color), (-0.1, -0.7, BARK)] {
        orbs(it, tone, &[[x, 0.56, z, 0.7, 0.36, 0.32]]);
        for (a, b) in corners(0.22, 0.09) {
            cans(it, shade(tone, 0.8), &[[x + a, 0.0, z + b, 0.03, 0.42]]);
        }
        it.pipe(
            &[at(x - 0.28, 0.62, z), at(x - 0.42, 0.84, z)],
            0.07,
            6,
            tone,
        );
        orbs(it, tone, &[[x - 0.5, 0.88, z, 0.28, 0.15, 0.15]]);
        rods(
            it,
            0.012,
            shade(CREAM, 0.7),
            &[
                [x - 0.42, 0.94, z - 0.04, x - 0.28, 1.08, z - 0.05],
                [x - 0.42, 0.94, z + 0.04, x - 0.28, 1.08, z + 0.05],
            ],
        );
        two_sided(
            it,
            &[
                at(x - 0.58, 0.82, z - 0.02),
                at(x - 0.55, 0.82, z + 0.02),
                at(x - 0.58, 0.7, z),
            ],
            WHITE,
        );
    }
    boxes(it, shade(WOOD, 0.7), &[[-0.9, 0.0, 0.8, 0.8, 0.25, 0.35]]);
    orbs(it, SAND, &[[-0.9, 0.28, 0.8, 0.74, 0.2, 0.3]]);
}

/// A low run with a hut and a tortoise.
pub(crate) fn run_for_a_tortoise(it: &mut Solid, color: Color) {
    boxes(
        it,
        color,
        &[
            [0.0, 0.0, 0.7, 1.9, 0.3, 0.06],
            [0.0, 0.0, -0.7, 1.9, 0.3, 0.06],
        ],
    );
    boxes(
        it,
        color,
        &[
            [0.95, 0.0, 0.0, 0.06, 0.3, 1.4],
            [-0.95, 0.0, 0.0, 0.06, 0.3, 1.4],
        ],
    );
    boxes(it, SAND, &[[0.0, 0.0, 0.0, 1.85, 0.05, 1.35]]);
    boxes(it, shade(color, 0.9), &[[0.6, 0.05, 0.4, 0.6, 0.4, 0.5]]);
    two_sided(
        it,
        &[
            at(0.25, 0.55, 0.1),
            at(0.95, 0.55, 0.1),
            at(0.95, 0.42, 0.7),
            at(0.25, 0.42, 0.7),
        ],
        shade(color, 0.6),
    );
    boxes(it, DARK, &[[0.6, 0.05, 0.145, 0.3, 0.24, 0.01]]);
    orbs(
        it,
        shade(BRASS, 0.5),
        &[[-0.2, 0.17, -0.1, 0.44, 0.28, 0.36]],
    );
    for (way, piece) in at_each(14) {
        if way.y > 0.1 {
            beads(
                it,
                if piece % 2 == 0 { SAGE } else { EARTH },
                &[[
                    -0.2 + way.x * 0.21,
                    0.17 + way.y * 0.13,
                    -0.1 + way.z * 0.17,
                    0.1,
                    0.03,
                    0.1,
                ]],
            );
        }
    }
    orbs(it, SAGE, &[[-0.47, 0.15, -0.14, 0.14, 0.11, 0.11]]);
    for (x, z) in corners(0.15, 0.13) {
        orbs(
            it,
            shade(SAGE, 0.8),
            &[[-0.2 + x, 0.08, -0.1 + z, 0.11, 0.1, 0.1]],
        );
    }
    cans(it, BASIN, &[[-0.6, 0.05, 0.4, 0.17, 0.025]]);
    orbs(it, shade(GREEN, 1.5), &[[0.25, 0.1, -0.4, 0.25, 0.1, 0.2]]);
}

/// A tall cage in a garden full of small birds.
pub(crate) fn house_of_birds(it: &mut Solid, color: Color) {
    cans(it, CONCRETE, &[[0.0, 0.0, 0.0, 0.95, 0.12]]);
    for (sin, cos, _) in turns(16) {
        rods(
            it,
            0.012,
            color,
            &[
                [sin * 0.85, 0.12, cos * 0.85, sin * 0.85, 1.8, cos * 0.85],
                [sin * 0.85, 1.8, cos * 0.85, sin * 0.5, 2.25, cos * 0.5],
                [sin * 0.5, 2.25, cos * 0.5, 0.0, 2.45, 0.0],
            ],
        );
    }
    for y in [0.13_f32, 0.9, 1.8] {
        rings(it, Vec3::Y, (0.85, 0.018), color, &[[0.0, y, 0.0]]);
    }
    upright(
        it,
        at(0.0, 2.42, 0.0),
        &[(0.0, 0.07), (0.06, 0.09), (0.12, 0.03), (0.3, 0.01)],
        10,
        color,
    );
    it.pipe(
        &[at(0.0, 0.12, 0.0), at(0.05, 0.9, 0.0), at(-0.1, 1.5, 0.1)],
        0.03,
        6,
        shade(BARK, 1.5),
    );
    rods(
        it,
        0.02,
        shade(BARK, 1.5),
        &[
            [0.05, 0.8, 0.0, 0.55, 1.2, 0.1],
            [0.0, 1.1, 0.05, -0.5, 1.4, -0.1],
            [-0.05, 1.4, 0.1, 0.3, 1.75, -0.2],
        ],
    );
    for (x, y, z, number) in [
        (0.45_f32, 1.22_f32, 0.08_f32, 0_u8),
        (0.3, 1.12, 0.05, 1),
        (-0.4, 1.44, -0.08, 2),
        (-0.2, 1.3, 0.0, 3),
        (0.25, 1.78, -0.17, 4),
    ] {
        let tone = [YELLOW, GREEN, BLUE, ORANGE, WHITE][usize::from(number)];
        orbs(it, tone, &[[x, y, z, 0.09, 0.1, 0.16]]);
        orbs(
            it,
            shade(tone, 1.2),
            &[[x, y + 0.07, z - 0.07, 0.07, 0.07, 0.07]],
        );
        two_sided(
            it,
            &[
                at(x - 0.02, y, z + 0.06),
                at(x + 0.02, y, z + 0.06),
                at(x, y - 0.06, z + 0.2),
            ],
            shade(tone, 0.7),
        );
    }
}

/// A small open stable with a pony.
pub(crate) fn stall_for_a_pony(it: &mut Solid, color: Color) {
    boxes(it, color, &[[0.0, 0.0, 0.9, 2.2, 1.9, 0.07]]);
    boxes(
        it,
        color,
        &[
            [1.1, 0.0, 0.0, 0.07, 1.9, 1.8],
            [-1.1, 0.0, 0.0, 0.07, 1.9, 1.8],
        ],
    );
    two_sided(
        it,
        &[
            at(-1.3, 2.2, -1.2),
            at(1.3, 2.2, -1.2),
            at(1.3, 1.9, 1.1),
            at(-1.3, 1.9, 1.1),
        ],
        shade(IRON, 2.0),
    );
    boxes(
        it,
        color,
        &[
            [1.05, 0.0, -0.9, 0.1, 2.05, 0.1],
            [-1.05, 0.0, -0.9, 0.1, 2.05, 0.1],
        ],
    );
    boxes(it, SAND, &[[0.0, 0.0, 0.0, 2.1, 0.06, 1.8]]);
    orbs(it, CREAM, &[[-0.1, 0.8, 0.05, 1.0, 0.5, 0.42]]);
    for (a, b) in corners(0.32, 0.12) {
        cans(
            it,
            shade(CREAM, 0.8),
            &[[-0.1 + a, 0.05, 0.05 + b, 0.05, 0.6]],
        );
    }
    it.pipe(&[at(-0.45, 0.9, 0.05), at(-0.7, 1.2, 0.0)], 0.11, 6, CREAM);
    orbs(it, CREAM, &[[-0.85, 1.18, 0.0, 0.42, 0.2, 0.2]]);
    two_sided(
        it,
        &[
            at(-0.5, 1.08, 0.06),
            at(-0.75, 1.38, 0.0),
            at(-0.62, 1.4, 0.0),
            at(-0.38, 1.06, 0.06),
        ],
        BARK,
    );
    two_sided(
        it,
        &[
            at(0.38, 0.95, 0.05),
            at(0.55, 0.75, 0.05),
            at(0.5, 0.3, 0.05),
            at(0.4, 0.5, 0.05),
        ],
        BARK,
    );
    boxes(it, shade(WOOD, 0.7), &[[0.85, 0.5, 0.3, 0.35, 0.25, 0.9]]);
    orbs(it, shade(SAND, 1.1), &[[0.85, 0.78, 0.3, 0.34, 0.2, 0.8]]);
    settle(it);
}

/// A run of wire with shelves for cats.
pub(crate) fn cats_in_a_run(it: &mut Solid, color: Color) {
    cans(
        it,
        WOOD,
        &[
            [0.8, 0.0, 0.5, 0.035, 1.85],
            [-0.8, 0.0, 0.5, 0.035, 1.85],
            [0.8, 0.0, -0.5, 0.035, 1.85],
            [-0.8, 0.0, -0.5, 0.035, 1.85],
        ],
    );
    boxes(
        it,
        WOOD,
        &[
            [0.0, 1.8, 0.5, 1.66, 0.06, 0.06],
            [0.0, 1.8, -0.5, 1.66, 0.06, 0.06],
        ],
    );
    boxes(
        it,
        WOOD,
        &[
            [0.8, 1.8, 0.0, 0.06, 0.06, 1.06],
            [-0.8, 1.8, 0.0, 0.06, 0.06, 1.06],
        ],
    );
    for line in 0..11_u8 {
        let x = f32::from(line) * 0.16 - 0.8;
        rods(
            it,
            0.005,
            color,
            &[[x, 0.0, -0.5, x, 1.8, -0.5], [x, 1.83, -0.5, x, 1.83, 0.5]],
        );
        rods(
            it,
            0.005,
            color,
            &[
                [
                    -0.8,
                    f32::from(line) * 0.18,
                    -0.5,
                    0.8,
                    f32::from(line) * 0.18,
                    -0.5,
                ],
                [
                    -0.8,
                    f32::from(line) * 0.18,
                    -0.5,
                    -0.8,
                    f32::from(line) * 0.18,
                    0.5,
                ],
                [
                    0.8,
                    f32::from(line) * 0.18,
                    -0.5,
                    0.8,
                    f32::from(line) * 0.18,
                    0.5,
                ],
            ],
        );
    }
    boxes(
        it,
        shade(WOOD, 0.9),
        &[
            [-0.5, 0.6, 0.25, 0.55, 0.04, 0.45],
            [0.4, 1.1, 0.25, 0.6, 0.04, 0.45],
            [-0.3, 1.45, 0.3, 0.4, 0.04, 0.35],
        ],
    );
    cans(it, SAND, &[[0.1, 0.0, 0.2, 0.06, 1.5]]);
    for (x, y, tone) in [(-0.5_f32, 0.64_f32, ORANGE), (0.45, 1.14, DARK)] {
        orbs(it, tone, &[[x, y + 0.1, 0.25, 0.34, 0.2, 0.2]]);
        orbs(it, tone, &[[x - 0.17, y + 0.2, 0.2, 0.13, 0.13, 0.13]]);
        two_sided(
            it,
            &[
                at(x - 0.22, y + 0.24, 0.2),
                at(x - 0.18, y + 0.24, 0.2),
                at(x - 0.21, y + 0.32, 0.2),
            ],
            tone,
        );
        it.pipe(
            &[
                at(x + 0.15, y + 0.06, 0.25),
                at(x + 0.28, y + 0.03, 0.15),
                at(x + 0.25, y + 0.03, 0.0),
            ],
            0.018,
            6,
            tone,
        );
    }
    settle(it);
}

/// A pond with a duck house on a raft.
pub(crate) fn hut_on_a_duck_pond(it: &mut Solid, color: Color) {
    fan(it, at(0.0, 0.04, 0.0), &oval(1.5, 1.2), 0.08, color);
    for (sin, cos, number) in turns(16) {
        stone(
            it,
            at(sin * 1.55, 0.08, cos * 1.25),
            at(0.5, 0.22, 0.4),
            number,
            shade(CONCRETE, 0.7 + f32::from(number % 3) * 0.15),
        );
    }
    boxes(it, WOOD, &[[0.4, 0.08, 0.3, 0.8, 0.07, 0.75]]);
    boxes(it, shade(WOOD, 1.2), &[[0.4, 0.15, 0.35, 0.5, 0.36, 0.45]]);
    gable(it, at(0.4, 0.5, 0.33), (0.66, 0.24, 0.6), shade(RED, 0.7));
    boxes(it, DARK, &[[0.4, 0.15, 0.12, 0.2, 0.22, 0.01]]);
    for (x, z, tone) in [
        (-0.6_f32, -0.3_f32, WHITE),
        (-0.2, -0.6, BARK),
        (0.5, -0.5, WHITE),
    ] {
        orbs(it, tone, &[[x, 0.14, z, 0.2, 0.15, 0.32]]);
        it.pipe(
            &[at(x, 0.18, z - 0.12), at(x, 0.3, z - 0.16)],
            0.03,
            6,
            tone,
        );
        orbs(
            it,
            if tone == BARK { GREEN } else { tone },
            &[[x, 0.33, z - 0.17, 0.09, 0.09, 0.11]],
        );
        two_sided(
            it,
            &[
                at(x - 0.02, 0.33, z - 0.22),
                at(x + 0.02, 0.33, z - 0.22),
                at(x, 0.32, z - 0.29),
            ],
            ORANGE,
        );
    }
    blades(it, at(-1.0, 0.05, 0.6), 14, (0.2, 0.9), 0.03, LEAF);
    settle(it);
}

/// Trays one on another where worms make soil.
pub(crate) fn box_of_worms(it: &mut Solid, color: Color) {
    boxes(
        it,
        shade(color, 0.7),
        &[
            [0.2, 0.0, 0.2, 0.05, 0.2, 0.05],
            [-0.2, 0.0, 0.2, 0.05, 0.2, 0.05],
            [0.2, 0.0, -0.2, 0.05, 0.2, 0.05],
            [-0.2, 0.0, -0.2, 0.05, 0.2, 0.05],
        ],
    );
    for level in 0..4_u8 {
        let y = 0.2 + f32::from(level) * 0.16;
        it.bevelled(
            at(0.0, y + 0.075, 0.0),
            at(0.52 + f32::from(level % 2) * 0.02, 0.15, 0.52),
            0.02,
            shade(color, 1.0 + f32::from(level % 2) * 0.35),
        );
        for (x, _, _) in each(5, 1) {
            labels(it, DARK, &[[x * 0.08, y + 0.09, -0.262, 0.03, 0.015]]);
        }
    }
    it.bevelled(at(0.0, 0.86, 0.0), at(0.57, 0.05, 0.57), 0.02, color);
    it.turned(
        (at(0.0, 0.26, -0.26), -Vec3::Z),
        &[(0.0, 0.025), (0.06, 0.025)],
        8,
        YELLOW,
    );
    it.turned(
        (at(0.38, 0.0, -0.3), Vec3::Y),
        &[(0.0, 0.08), (0.16, 0.1), (0.17, 0.08)],
        10,
        RED,
    );
    it.pipe(
        &[
            at(0.36, 0.17, -0.32),
            at(0.4, 0.19, -0.28),
            at(0.44, 0.17, -0.25),
        ],
        0.008,
        6,
        PINK,
    );
    settle(it);
}

/// A small cart that a large dog pulls.
pub(crate) fn hitched_dog_cart(it: &mut Solid, color: Color) {
    boxes(it, color, &[[0.0, 0.35, 0.5, 0.6, 0.06, 0.9]]);
    boxes(
        it,
        color,
        &[
            [0.3, 0.41, 0.5, 0.03, 0.22, 0.9],
            [-0.3, 0.41, 0.5, 0.03, 0.22, 0.9],
        ],
    );
    boxes(it, color, &[[0.0, 0.41, 0.94, 0.6, 0.22, 0.03]]);
    for side in [-0.36_f32, 0.36] {
        spoked(it, at(side, 0.26, 0.55), Vec3::X, 0.26, BRASS);
    }
    rods(
        it,
        0.016,
        WOOD,
        &[
            [0.22, 0.38, 0.05, 0.2, 0.42, -1.0],
            [-0.22, 0.38, 0.05, -0.2, 0.42, -1.0],
        ],
    );
    orbs(it, CRUST, &[[0.0, 0.46, -0.55, 0.26, 0.3, 0.66]]);
    for (a, b) in corners(0.08, 0.22) {
        cans(it, shade(CRUST, 0.8), &[[a, 0.0, b - 0.55, 0.035, 0.36]]);
    }
    it.pipe(
        &[at(0.0, 0.52, -0.82), at(0.0, 0.68, -0.92)],
        0.07,
        6,
        CRUST,
    );
    orbs(
        it,
        CRUST,
        &[
            [0.0, 0.74, -0.96, 0.17, 0.17, 0.2],
            [0.0, 0.7, -1.08, 0.09, 0.08, 0.14],
        ],
    );
    for side in [-1.0_f32, 1.0] {
        two_sided(
            it,
            &[
                at(side * 0.07, 0.8, -0.94),
                at(side * 0.13, 0.74, -0.94),
                at(side * 0.1, 0.64, -0.96),
            ],
            DARK,
        );
    }
    orbs(it, DARK, &[[0.0, 0.72, -1.15, 0.04, 0.03, 0.03]]);
    it.pipe(
        &[
            at(0.0, 0.5, -0.22),
            at(0.0, 0.62, -0.1),
            at(0.0, 0.74, -0.12),
        ],
        0.025,
        6,
        CRUST,
    );
    boxes(it, RED, &[[0.0, 0.36, -0.62, 0.28, 0.22, 0.05]]);
    orbs(it, GREEN, &[[-0.1, 0.5, 0.5, 0.2, 0.2, 0.2]]);
    orbs(it, ORANGE, &[[0.12, 0.5, 0.6, 0.22, 0.2, 0.22]]);
    orbs(it, YELLOW, &[[0.0, 0.5, 0.28, 0.16, 0.16, 0.16]]);
    settle(it);
}
