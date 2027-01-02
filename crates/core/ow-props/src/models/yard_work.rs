//! What people garden with.

use super::bits::{
    BASIN, CONCRETE, CRUST, DARK, EARTH, GREEN, LEAF, ORANGE, RED, YELLOW, at_each, each, fan, rod,
    settle, stone, turned, two_sided, upright,
};
use super::fits::{beads, boxes, cans, labels, orbs, rings, rods, wheels};
use super::parts::{BARK, crown, oblong, strewn};
use super::{IRON, STEEL, WHITE, WOOD, at};
use crate::solid::{Color, Solid, shade};
use ow_math::Vec3;
use std::f32::consts::{PI, TAU};

/// A barrow full of soil with a spade in it.
pub(crate) fn barrow_of_soil(it: &mut Solid, color: Color) {
    it.face(
        &[
            at(-0.34, 0.66, -0.55),
            at(0.34, 0.66, -0.55),
            at(0.2, 0.3, -0.3),
            at(-0.2, 0.3, -0.3),
        ],
        color,
    );
    two_sided(
        it,
        &[
            at(-0.34, 0.66, -0.55),
            at(0.34, 0.66, -0.55),
            at(0.2, 0.3, -0.3),
            at(-0.2, 0.3, -0.3),
        ],
        color,
    );
    two_sided(
        it,
        &[
            at(-0.36, 0.62, 0.4),
            at(0.36, 0.62, 0.4),
            at(0.2, 0.3, 0.2),
            at(-0.2, 0.3, 0.2),
        ],
        shade(color, 0.9),
    );
    two_sided(
        it,
        &[
            at(-0.34, 0.66, -0.55),
            at(-0.36, 0.62, 0.4),
            at(-0.2, 0.3, 0.2),
            at(-0.2, 0.3, -0.3),
        ],
        shade(color, 0.8),
    );
    two_sided(
        it,
        &[
            at(0.34, 0.66, -0.55),
            at(0.36, 0.62, 0.4),
            at(0.2, 0.3, 0.2),
            at(0.2, 0.3, -0.3),
        ],
        shade(color, 0.8),
    );
    boxes(
        it,
        shade(color, 0.6),
        &[[0.0, 0.29, -0.05, 0.42, 0.02, 0.5]],
    );
    orbs(
        it,
        shade(EARTH, 1.4),
        &[[0.0, 0.62, -0.08, 0.62, 0.38, 0.84]],
    );
    rods(
        it,
        0.022,
        WOOD,
        &[
            [0.16, 0.3, -0.75, 0.28, 0.58, 1.05],
            [-0.16, 0.3, -0.75, -0.28, 0.58, 1.05],
        ],
    );
    rods(
        it,
        0.02,
        IRON,
        &[
            [0.22, 0.42, 0.25, 0.24, 0.0, 0.4],
            [-0.22, 0.42, 0.25, -0.24, 0.0, 0.4],
        ],
    );
    wheels(it, (0.2, 0.08), STEEL, &[[0.0, 0.2, -0.72]]);
    rods(it, 0.016, WOOD, &[[0.1, 0.7, -0.1, 0.28, 1.45, 0.3]]);
    two_sided(
        it,
        &[
            at(0.02, 0.5, -0.16),
            at(0.18, 0.5, -0.18),
            at(0.18, 0.76, -0.08),
            at(0.02, 0.76, -0.06),
        ],
        STEEL,
    );
    settle(it);
}

/// A drum on a frame that turns compost.
pub(crate) fn barrel_that_turns_compost(it: &mut Solid, color: Color) {
    for side in [-1.0_f32, 1.0] {
        rods(
            it,
            0.025,
            STEEL,
            &[
                [side * 0.5, 0.0, 0.36, side * 0.5, 0.85, 0.0],
                [side * 0.5, 0.0, -0.36, side * 0.5, 0.85, -0.0],
            ],
        );
    }
    rods(
        it,
        0.02,
        STEEL,
        &[
            [-0.5, 0.2, 0.28, 0.5, 0.2, 0.28],
            [-0.55, 0.85, 0.0, 0.55, 0.85, 0.0],
        ],
    );
    it.turned(
        (at(-0.44, 0.85, 0.0), Vec3::X),
        &[(0.0, 0.2), (0.06, 0.38), (0.82, 0.38), (0.88, 0.2)],
        8,
        color,
    );
    boxes(it, shade(color, 2.0), &[[0.0, 0.84, -0.37, 0.5, 0.4, 0.03]]);
    boxes(it, STEEL, &[[0.1, 1.0, -0.4, 0.1, 0.05, 0.03]]);
    labels(
        it,
        shade(color, 3.0),
        &[[0.0, 0.9, -0.39, 0.02, 0.3], [-0.0, 0.9, -0.39, 0.02, 0.3]],
    );
    for (x, _, _) in each(5, 1) {
        cans(it, DARK, &[[x * 0.16, 1.2, 0.0, 0.025, 0.03]]);
    }
    upright(
        it,
        at(0.0, 0.0, -0.1),
        &[(0.0, 0.3), (0.12, 0.18), (0.18, 0.02)],
        9,
        shade(EARTH, 1.3),
    );
    settle(it);
}

/// Clay pots stacked and tipped over.
pub(crate) fn heap_of_clay_pots(it: &mut Solid, color: Color) {
    for (x, z, count) in [
        (-0.35_f32, 0.05_f32, 5_u8),
        (-0.02, 0.15, 7),
        (0.3, 0.05, 3),
    ] {
        for number in 0..count {
            let y = f32::from(number) * 0.07;
            upright(
                it,
                at(x, y, z),
                &[
                    (0.0, 0.1),
                    (0.17, 0.14),
                    (0.17, 0.155),
                    (0.22, 0.155),
                    (0.22, 0.13),
                ],
                12,
                shade(color, 0.85 + f32::from(number % 3) * 0.14),
            );
        }
    }
    it.turned(
        (at(0.1, 0.13, -0.25), at(1.0, 0.0, -0.3)),
        &[(0.0, 0.08), (0.2, 0.125), (0.24, 0.13), (0.24, 0.1)],
        12,
        color,
    );
    it.turned(
        (at(0.34, 0.13, -0.33), at(1.0, 0.0, -0.3)),
        &[(0.0, 0.1), (0.004, 0.1)],
        12,
        DARK,
    );
    for (x, z) in [(-0.3_f32, -0.3_f32), (-0.18, -0.34)] {
        cans(it, color, &[[x, 0.0, z, 0.11, 0.025]]);
    }
    two_sided(
        it,
        &[
            at(-0.1, 0.01, -0.42),
            at(0.02, 0.01, -0.45),
            at(0.04, 0.05, -0.35),
            at(-0.06, 0.05, -0.33),
        ],
        shade(color, 0.8),
    );
    settle(it);
}

/// A small mower that mows by itself, in its dock.
pub(crate) fn mower_that_mows_alone(it: &mut Solid, color: Color) {
    fan(
        it,
        at(0.0, 0.02, 0.25),
        &oblong(0.62, 0.9),
        0.04,
        shade(color, 1.8),
    );
    boxes(it, shade(color, 2.0), &[[0.0, 0.04, 0.62, 0.4, 0.34, 0.1]]);
    labels(it, GREEN, &[[0.0, 0.3, 0.566, 0.1, 0.04]]);
    it.bevelled(at(0.0, 0.19, 0.0), at(0.52, 0.16, 0.72), 0.06, color);
    it.bevelled(at(0.0, 0.28, 0.05), at(0.4, 0.08, 0.5), 0.035, ORANGE);
    wheels(
        it,
        (0.13, 0.07),
        shade(ORANGE, 0.8),
        &[[0.27, 0.15, 0.2], [-0.27, 0.15, 0.2]],
    );
    wheels(
        it,
        (0.06, 0.05),
        STEEL,
        &[[0.16, 0.08, -0.28], [-0.16, 0.08, -0.28]],
    );
    cans(it, RED, &[[0.0, 0.32, 0.05, 0.045, 0.03]]);
    boxes(it, IRON, &[[0.0, 0.32, -0.1, 0.18, 0.012, 0.08]]);
    settle(it);
}

/// A heap of leaves with a rake in it.
pub(crate) fn rake_in_the_leaves(it: &mut Solid, color: Color) {
    upright(
        it,
        at(0.0, 0.0, 0.0),
        &[(0.0, 0.75), (0.18, 0.6), (0.38, 0.3), (0.46, 0.03)],
        11,
        shade(color, 0.7),
    );
    for number in 0..90_u8 {
        let (a, b) = strewn(number);
        let (sin, cos) = (a * TAU).sin_cos();
        let far = b.sqrt() * 0.95;
        let y = (0.5 - far * 0.52).max(0.015);
        let tone = [color, CRUST, RED, YELLOW][usize::from(number % 4)];
        two_sided(
            it,
            &[
                at(sin * far - 0.05, y, cos * far),
                at(sin * far, y + 0.03, cos * far + 0.07),
                at(sin * far + 0.06, y + 0.01, cos * far),
                at(sin * far + 0.01, y + 0.02, cos * far - 0.07),
            ],
            tone,
        );
    }
    rods(it, 0.014, WOOD, &[[0.2, 0.35, 0.0, 0.75, 1.35, 0.5]]);
    rods(it, 0.01, GREEN, &[[0.03, 0.18, 0.1, 0.33, 0.22, -0.22]]);
    for tooth in 0..9_u8 {
        let t = f32::from(tooth) / 8.0;
        rods(
            it,
            0.005,
            GREEN,
            &[[0.2, 0.35, 0.0, 0.0 + t * 0.32, 0.1, 0.12 - t * 0.34]],
        );
    }
    settle(it);
}

/// A garden hose left in rings on the grass.
pub(crate) fn hose_in_a_heap(it: &mut Solid, color: Color) {
    for number in 0..6_u8 {
        let n = f32::from(number);
        rings(
            it,
            Vec3::Y,
            (0.3 + (n % 3.0) * 0.035, 0.016),
            shade(color, 0.85 + n * 0.06),
            &[[
                (n % 2.0) * 0.02,
                0.018 + (n * 0.5).floor() * 0.03,
                (n % 3.0) * 0.015,
            ]],
        );
    }
    it.pipe(
        &[
            at(0.33, 0.02, 0.0),
            at(0.5, 0.02, -0.3),
            at(0.3, 0.02, -0.62),
            at(-0.1, 0.02, -0.7),
            at(-0.42, 0.05, -0.66),
        ],
        0.016,
        6,
        color,
    );
    it.turned(
        (at(-0.42, 0.05, -0.66), at(-1.0, 0.1, 0.1)),
        &[(0.0, 0.02), (0.06, 0.03), (0.12, 0.02), (0.16, 0.035)],
        9,
        YELLOW,
    );
    cans(it, BASIN, &[[-0.66, 0.0, -0.62, 0.18, 0.008]]);
    settle(it);
}

/// Berry bushes under a net on hoops.
pub(crate) fn berries_under_a_net(it: &mut Solid, color: Color) {
    for z in [-0.9_f32, 0.0, 0.9] {
        let mut last = at(-0.65, 0.0, z);
        for piece in 1..9_u8 {
            let a = PI * f32::from(piece) / 8.0;
            let next = at(-a.cos() * 0.65, a.sin() * 1.15, z);
            rod(it, last, next, 0.012, WHITE);
            last = next;
        }
    }
    for piece in 1..8_u8 {
        let a = PI * f32::from(piece) / 8.0;
        rods(
            it,
            0.005,
            shade(WHITE, 0.8),
            &[[
                -a.cos() * 0.65,
                a.sin() * 1.15,
                -0.9,
                -a.cos() * 0.65,
                a.sin() * 1.15,
                0.9,
            ]],
        );
    }
    for (_, z, number) in each(1, 3) {
        let z = z * 0.58;
        crown(it, at(0.0, 0.42, z), at(0.7, 0.7, 0.5), 5, shade(LEAF, 1.1));
        for (way, piece) in at_each(13) {
            beads(
                it,
                if (piece + number) % 4 == 0 {
                    WHITE
                } else {
                    color
                },
                &[[
                    way.x * 0.34,
                    0.45 + way.y * 0.32,
                    z + way.z * 0.26,
                    0.05,
                    0.05,
                    0.05,
                ]],
            );
        }
    }
    boxes(
        it,
        WOOD,
        &[
            [0.68, 0.0, 0.0, 0.05, 0.14, 2.0],
            [-0.68, 0.0, 0.0, 0.05, 0.14, 2.0],
        ],
    );
}

/// A sieve on legs over a heap of fine soil.
pub(crate) fn sieve_and_screened_soil(it: &mut Solid, color: Color) {
    upright(
        it,
        at(0.0, 0.0, 0.0),
        &[(0.0, 0.6), (0.2, 0.35), (0.36, 0.03)],
        12,
        shade(EARTH, 1.5),
    );
    turned(it, at(0.0, 0.62, 0.0), (Vec3::X, -0.55), |it| {
        boxes(
            it,
            color,
            &[
                [0.4, -0.05, 0.0, 0.05, 0.12, 1.3],
                [-0.4, -0.05, 0.0, 0.05, 0.12, 1.3],
            ],
        );
        boxes(
            it,
            color,
            &[
                [0.0, -0.05, 0.63, 0.84, 0.12, 0.05],
                [0.0, -0.05, -0.63, 0.84, 0.12, 0.05],
            ],
        );
        for line in 0..13_u8 {
            let v = f32::from(line) * 0.1 - 0.6;
            rods(it, 0.005, STEEL, &[[-0.38, 0.0, v, 0.38, 0.0, v]]);
        }
        for line in 0..8_u8 {
            let v = f32::from(line) * 0.1 - 0.35;
            rods(it, 0.005, STEEL, &[[v, 0.0, -0.6, v, 0.0, 0.6]]);
        }
        for (a, b, number) in each(3, 2) {
            stone(
                it,
                at(a * 0.2, 0.05, b * 0.2 - 0.35),
                at(0.1, 0.09, 0.1),
                number,
                shade(CONCRETE, 0.7),
            );
        }
    });
    rods(
        it,
        0.022,
        color,
        &[
            [0.4, 0.9, 0.45, 0.48, 0.0, 0.75],
            [-0.4, 0.9, 0.45, -0.48, 0.0, 0.75],
        ],
    );
    settle(it);
}

/// A block with an axe in it and split wood.
pub(crate) fn block_and_axe(it: &mut Solid, color: Color) {
    cans(it, shade(BARK, 1.2), &[[0.0, 0.0, 0.0, 0.3, 0.42]]);
    cans(it, color, &[[0.0, 0.42, 0.0, 0.28, 0.012]]);
    rings(
        it,
        Vec3::Y,
        (0.17, 0.008),
        shade(color, 0.7),
        &[[0.0, 0.434, 0.0]],
    );
    rods(it, 0.018, WOOD, &[[0.0, 0.5, 0.02, -0.35, 0.98, 0.28]]);
    turned(it, at(0.0, 0.5, 0.0), (Vec3::Z, 0.6), |it| {
        boxes(it, IRON, &[[0.0, -0.09, 0.0, 0.04, 0.2, 0.12]]);
        boxes(it, STEEL, &[[0.0, -0.09, -0.1, 0.02, 0.2, 0.1]]);
    });
    for number in 0..13_u8 {
        let (a, b) = strewn(number);
        let (sin, cos) = (a * 6.0).sin_cos();
        let (x, z) = (0.62 + (b - 0.5) * 0.5, (a - 0.5) * 0.9);
        let y = 0.07 + f32::from(number % 3) * 0.1;
        rods(
            it,
            0.06,
            if number % 2 == 0 {
                color
            } else {
                shade(BARK, 1.3)
            },
            &[[
                x - sin * 0.2,
                y,
                z - cos * 0.2,
                x + sin * 0.2,
                y,
                z + cos * 0.2,
            ]],
        );
    }
    settle(it);
}
