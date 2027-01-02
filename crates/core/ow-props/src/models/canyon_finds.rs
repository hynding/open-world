//! What one comes across in a canyon.

use super::bits::{
    BASIN, CONCRETE, CREAM, CRUST, DARK, EARTH, LEAF, SPRAY, cut_at_ground, fan, leaf, oval,
    settle, stone, turns, two_sided, upright,
};
use super::fits::{beads, boxes, cans, labels, orbs, rings, rods};
use super::parts::{BARK, SAGE, WARNING, crown, drawn, oblong, plate, strewn, words};
use super::{WOOD, at};
use crate::solid::{Color, Solid, shade};
use ow_math::Vec3;

/// A flat rock with holes worn by grinding acorns.
pub(crate) fn stone_with_grinding_holes(it: &mut Solid, color: Color) {
    it.turned(
        (at(0.0, 0.0, 0.0), Vec3::Y),
        &[(0.0, 1.25), (0.3, 1.3), (0.5, 1.1), (0.56, 0.9)],
        11,
        color,
    );
    stone(
        it,
        at(1.0, 0.2, 0.6),
        at(0.9, 0.5, 0.8),
        4,
        shade(color, 0.9),
    );
    stone(
        it,
        at(-1.1, 0.18, -0.4),
        at(0.7, 0.45, 0.9),
        9,
        shade(color, 0.95),
    );
    for (x, z, r) in [
        (-0.4_f32, -0.2_f32, 0.13_f32),
        (0.1, 0.3, 0.16),
        (0.45, -0.25, 0.12),
        (-0.1, -0.55, 0.1),
        (-0.55, 0.35, 0.11),
    ] {
        rings(
            it,
            Vec3::Y,
            (r + 0.01, 0.018),
            shade(color, 0.7),
            &[[x, 0.56, z]],
        );
        cans(it, shade(DARK, 3.0), &[[x, 0.55, z, r, 0.014]]);
    }
    it.bar(
        at(0.1, 0.62, 0.3),
        at(0.4, 0.68, 0.45),
        0.05,
        9,
        shade(color, 1.2),
    );
    cut_at_ground(it);
    settle(it);
}

/// A trickle of water that falls over rocks.
pub(crate) fn water_over_rocks(it: &mut Solid, color: Color) {
    for (number, x, y, z, s) in [
        (1_u8, -1.0_f32, 0.9_f32, 0.6_f32, 1.9_f32),
        (2, 0.95, 0.8, 0.65, 1.8),
        (3, 0.0, 1.0, 1.0, 1.9),
        (4, -1.3, 0.35, -0.4, 0.9),
        (5, 1.35, 0.3, -0.3, 0.9),
        (6, 0.1, 1.9, 1.0, 1.3),
    ] {
        stone(
            it,
            at(x, y, z),
            at(s, s * 1.05, s * 0.9),
            number,
            shade(color, 0.8 + f32::from(number % 3) * 0.2),
        );
    }
    fan(it, at(0.0, 0.08, -0.7), &oval(1.15, 0.85), 0.1, BASIN);
    for (number, x) in [(0_u8, -0.16_f32), (1, 0.0), (2, 0.17)] {
        let drop = f32::from(number % 2) * 0.1;
        it.pipe(
            &[
                at(x, 2.35, 0.45),
                at(x, 2.1, 0.08),
                at(x + 0.02, 1.2, -0.04 - drop),
                at(x + 0.03, 0.12, -0.12 - drop),
            ],
            0.05,
            6,
            SPRAY,
        );
    }
    beads(
        it,
        SPRAY,
        &[
            [-0.2, 0.16, -0.25, 0.3, 0.1, 0.2],
            [0.15, 0.16, -0.3, 0.35, 0.12, 0.25],
            [0.0, 0.14, -0.5, 0.3, 0.06, 0.3],
        ],
    );
    for number in 0..9_u8 {
        let (sin, cos) = (f32::from(number) * 0.7 - 1.2).sin_cos();
        stone(
            it,
            at(sin * 1.3, 0.12, -0.7 - cos * 0.95),
            at(0.4, 0.3, 0.36),
            number,
            color,
        );
    }
    for x in [-0.8_f32, 0.75] {
        for (sin, cos, _) in turns(7) {
            leaf(
                it,
                at(x, 1.3, 0.0),
                at(x + sin * 0.45, 1.45, cos * 0.4 - 0.2),
                0.12,
                LEAF,
            );
        }
    }
    cut_at_ground(it);
    settle(it);
}

/// A sign that says to look out for snakes.
pub(crate) fn snake_warning_sign(it: &mut Solid, color: Color) {
    boxes(it, shade(WOOD, 0.7), &[[0.0, 0.0, 0.065, 0.1, 1.5, 0.1]]);
    plate(it, at(0.0, 1.3, 0.0), &oblong(0.56, 0.62), (color, DARK));
    drawn(
        it,
        at(0.0, 1.37, -0.007),
        &[
            (-0.18, -0.06),
            (-0.1, 0.06),
            (0.0, -0.06),
            (0.09, 0.06),
            (0.17, 0.0),
            (0.2, 0.09),
        ],
        0.035,
        DARK,
    );
    words(it, at(0.0, 1.1, -0.007), 0.07, "SNAKES", DARK);
}

/// A sign that says what to do about big cats.
pub(crate) fn big_cat_sign(it: &mut Solid, color: Color) {
    boxes(
        it,
        shade(WOOD, 0.6),
        &[
            [0.42, 0.0, 0.06, 0.1, 1.9, 0.1],
            [-0.42, 0.0, 0.06, 0.1, 1.9, 0.1],
        ],
    );
    boxes(it, shade(WOOD, 0.6), &[[0.0, 1.85, 0.04, 1.15, 0.08, 0.3]]);
    boxes(it, color, &[[0.0, 0.95, 0.0, 0.84, 0.8, 0.04]]);
    labels(it, WARNING, &[[0.0, 1.65, -0.022, 0.8, 0.16]]);
    words(it, at(0.0, 1.65, -0.026), 0.1, "CAUTION", DARK);
    drawn(
        it,
        at(-0.02, 1.38, -0.024),
        &[
            (-0.3, 0.06),
            (-0.2, -0.02),
            (-0.14, 0.04),
            (0.14, 0.05),
            (0.22, 0.1),
        ],
        0.075,
        CRUST,
    );
    for x in [-0.14_f32, -0.07, 0.11, 0.18] {
        labels(it, CRUST, &[[x, 1.33, -0.026, 0.035, 0.13]]);
    }
    orbs(it, CRUST, &[[-0.24, 1.48, -0.02, 0.1, 0.09, 0.02]]);
    for level in 0..4_u8 {
        labels(
            it,
            shade(DARK, 8.0),
            &[[0.0, 1.2 - f32::from(level) * 0.055, -0.022, 0.66, 0.018]],
        );
    }
}

/// A hole in a bank where coyotes live.
pub(crate) fn coyote_den(it: &mut Solid, color: Color) {
    upright(
        it,
        at(0.0, 0.0, 0.2),
        &[
            (0.0, 1.25),
            (0.4, 1.1),
            (0.8, 0.7),
            (1.0, 0.2),
            (1.02, 0.02),
        ],
        13,
        color,
    );
    it.turned(
        (at(0.0, 0.34, -0.86), at(0.0, -0.15, -1.0)),
        &[(0.0, 0.34), (0.14, 0.32)],
        12,
        DARK,
    );
    stone(
        it,
        at(0.0, 0.05, -1.3),
        at(1.2, 0.2, 0.6),
        3,
        shade(color, 1.3),
    );
    for (sin, cos, number) in turns(9) {
        rods(
            it,
            0.015,
            shade(BARK, 1.6),
            &[[
                sin * 0.3,
                0.72 + cos * 0.05,
                -0.75,
                sin * 0.5,
                0.55 + f32::from(number % 3) * 0.15,
                -1.15,
            ]],
        );
    }
    rods(it, 0.025, CREAM, &[[-0.5, 0.1, -1.3, -0.25, 0.12, -1.45]]);
    orbs(
        it,
        CREAM,
        &[
            [-0.5, 0.1, -1.3, 0.09, 0.07, 0.08],
            [-0.25, 0.12, -1.45, 0.08, 0.06, 0.08],
        ],
    );
    crown(it, at(0.8, 0.75, 0.5), at(0.8, 0.6, 0.7), 5, SAGE);
    cut_at_ground(it);
    settle(it);
}

/// A bleached skull with antlers on a stone.
pub(crate) fn bleached_skull(it: &mut Solid, color: Color) {
    stone(
        it,
        at(0.0, 0.18, 0.1),
        at(0.9, 0.42, 0.7),
        5,
        shade(CONCRETE, 0.8),
    );
    it.turned(
        (at(0.0, 0.5, 0.1), at(0.0, -0.35, -1.0)),
        &[
            (0.0, 0.06),
            (0.08, 0.1),
            (0.2, 0.085),
            (0.38, 0.045),
            (0.42, 0.02),
        ],
        9,
        color,
    );
    orbs(
        it,
        DARK,
        &[
            [0.07, 0.5, -0.03, 0.05, 0.06, 0.07],
            [-0.07, 0.5, -0.03, 0.05, 0.06, 0.07],
        ],
    );
    for side in [-1.0_f32, 1.0] {
        it.pipe(
            &[
                at(side * 0.05, 0.56, 0.1),
                at(side * 0.25, 0.75, 0.2),
                at(side * 0.34, 1.0, 0.12),
                at(side * 0.26, 1.2, -0.02),
            ],
            0.017,
            6,
            shade(color, 0.8),
        );
        rods(
            it,
            0.012,
            shade(color, 0.8),
            &[
                [side * 0.25, 0.75, 0.2, side * 0.2, 0.95, 0.1],
                [side * 0.33, 0.95, 0.14, side * 0.45, 1.15, 0.15],
                [side * 0.3, 1.1, 0.05, side * 0.18, 1.18, 0.08],
            ],
        );
    }
    cut_at_ground(it);
    settle(it);
}

/// A black tree that a fire left.
pub(crate) fn burnt_tree(it: &mut Solid, color: Color) {
    upright(
        it,
        at(0.0, 0.0, 0.0),
        &[
            (0.0, 0.3),
            (0.25, 0.2),
            (1.6, 0.16),
            (3.2, 0.09),
            (3.9, 0.02),
        ],
        8,
        color,
    );
    for (number, y) in [(0_u8, 1.3_f32), (1, 1.8), (2, 2.2), (3, 2.6), (4, 2.9)] {
        let (sin, cos) = (f32::from(number) * 2.4).sin_cos();
        let far = 1.3 - y * 0.25;
        rods(
            it,
            0.045,
            color,
            &[[0.0, y, 0.0, sin * far, y + 0.45, cos * far]],
        );
        rods(
            it,
            0.025,
            color,
            &[[
                sin * far * 0.6,
                y + 0.27,
                cos * far * 0.6,
                sin * far * 0.5 + cos * 0.35,
                y + 0.75,
                cos * far * 0.5 - sin * 0.35,
            ]],
        );
        rods(
            it,
            0.02,
            color,
            &[[
                sin * far,
                y + 0.45,
                cos * far,
                sin * far * 1.3,
                y + 0.6,
                cos * far * 1.3,
            ]],
        );
    }
    two_sided(
        it,
        &[
            at(-0.1, 0.4, -0.2),
            at(0.08, 0.4, -0.21),
            at(0.05, 1.3, -0.18),
            at(-0.06, 1.2, -0.18),
        ],
        shade(color, 3.0),
    );
    cans(it, shade(CONCRETE, 0.5), &[[0.0, 0.0, 0.0, 0.9, 0.025]]);
    for (sin, cos, _) in turns(7) {
        two_sided(
            it,
            &[
                at(sin * 0.5 - 0.03, 0.02, cos * 0.5),
                at(sin * 0.5 + 0.03, 0.02, cos * 0.5),
                at(sin * 0.56, 0.32, cos * 0.56),
            ],
            shade(LEAF, 2.0),
        );
    }
    settle(it);
}

/// A bent tree with a swing on a rope.
pub(crate) fn rope_swing_tree(it: &mut Solid, color: Color) {
    it.pipe(
        &[
            at(0.9, 0.0, 0.2),
            at(0.8, 1.2, 0.15),
            at(0.5, 2.4, 0.05),
            at(0.1, 3.0, 0.0),
        ],
        0.2,
        6,
        color,
    );
    it.pipe(
        &[at(0.1, 3.0, 0.0), at(-0.7, 3.35, -0.1), at(-1.7, 3.4, -0.2)],
        0.14,
        6,
        color,
    );
    it.pipe(
        &[at(0.5, 2.4, 0.05), at(1.0, 3.2, 0.3), at(1.5, 3.7, 0.4)],
        0.1,
        6,
        color,
    );
    crown(it, at(0.2, 3.9, 0.1), at(2.2, 1.1, 1.8), 7, LEAF);
    crown(
        it,
        at(-1.5, 3.75, -0.2),
        at(1.4, 0.8, 1.3),
        6,
        shade(LEAF, 1.2),
    );
    crown(
        it,
        at(1.5, 4.0, 0.4),
        at(1.3, 0.9, 1.3),
        5,
        shade(LEAF, 0.9),
    );
    rods(
        it,
        0.018,
        shade(CREAM, 0.7),
        &[[-1.3, 3.35, -0.15, -1.3, 0.75, -0.35]],
    );
    rings(
        it,
        Vec3::Z,
        (0.1, 0.03),
        shade(CREAM, 0.6),
        &[[-1.3, 3.35, -0.15]],
    );
    boxes(it, WOOD, &[[-1.3, 0.68, -0.35, 0.55, 0.05, 0.2]]);
    orbs(
        it,
        shade(CREAM, 0.7),
        &[[-1.3, 0.78, -0.35, 0.1, 0.12, 0.1]],
    );
    settle(it);
}

/// A fallen oak that one can walk over a stream on.
pub(crate) fn fallen_oak_over_a_stream(it: &mut Solid, color: Color) {
    fan(
        it,
        at(0.2, 0.03, 0.0),
        &[
            (-0.5, -1.4),
            (0.35, -1.4),
            (0.5, -0.3),
            (0.3, 0.5),
            (0.55, 1.4),
            (-0.3, 1.4),
            (-0.55, 0.4),
            (-0.35, -0.5),
        ],
        0.05,
        BASIN,
    );
    it.pipe(
        &[
            at(-2.0, 0.55, 0.1),
            at(-0.6, 0.62, 0.0),
            at(1.0, 0.6, 0.0),
            at(2.0, 0.75, -0.15),
        ],
        0.24,
        6,
        color,
    );
    for (sin, cos, number) in turns(8) {
        rods(
            it,
            0.05,
            shade(color, 0.8),
            &[[
                -2.0,
                0.55,
                0.1,
                -2.25 - f32::from(number % 3) * 0.1,
                0.6 + cos * 0.55,
                0.1 + sin * 0.6,
            ]],
        );
    }
    orbs(it, EARTH, &[[-2.05, 0.5, 0.1, 0.3, 0.9, 0.9]]);
    for (x, z) in [(1.2_f32, 0.9_f32), (1.6, -0.9), (2.0, 0.6)] {
        rods(it, 0.07, color, &[[x - 0.3, 0.6, 0.0, x + 0.3, 1.2, z]]);
        crown(
            it,
            at(x + 0.4, 1.35, z),
            at(0.9, 0.6, 0.8),
            4,
            shade(LEAF, 0.8),
        );
    }
    for number in 0..12_u8 {
        let (a, b) = strewn(number);
        let side = if number % 2 == 0 { 0.75 } else { -0.55 };
        stone(
            it,
            at(side + b * 0.2, 0.1, a * 2.8 - 1.4),
            at(0.4, 0.28, 0.4),
            number,
            shade(CONCRETE, 0.5 + b * 0.5),
        );
    }
    beads(
        it,
        shade(LEAF, 1.6),
        &[
            [0.3, 0.84, 0.0, 0.5, 0.07, 0.2],
            [-0.3, 0.84, 0.0, 0.5, 0.07, 0.2],
        ],
    );
    cut_at_ground(it);
    settle(it);
}
