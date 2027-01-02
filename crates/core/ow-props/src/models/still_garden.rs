//! Still corners of a garden, with water, moss and stone.

use super::bits::{
    BRASS, CONCRETE, CREAM, DARK, LEAF, RED, YELLOW, at_each, cut_at_ground, each, leaf, orb,
    settle, stone, turned, turns, upright,
};
use super::fits::{beads, boxes, cans, labels, orbs, plain, rings, rods};
use super::parts::{BARK, crown};
use super::{IRON, WHITE, WOOD, at};
use crate::solid::{Color, Solid, shade};
use ow_math::Vec3;

/// A tall red gate of two posts and two beams.
pub(crate) fn red_wooden_gate(it: &mut Solid, color: Color) {
    cans(
        it,
        shade(CONCRETE, 0.6),
        &[[1.3, 0.0, 0.0, 0.24, 0.2], [-1.3, 0.0, 0.0, 0.24, 0.2]],
    );
    cans(
        it,
        color,
        &[[1.3, 0.2, 0.0, 0.14, 2.7], [-1.3, 0.2, 0.0, 0.14, 2.7]],
    );
    boxes(it, color, &[[0.0, 2.3, 0.0, 3.1, 0.18, 0.14]]);
    boxes(it, color, &[[0.0, 2.85, 0.0, 3.6, 0.2, 0.26]]);
    it.pipe(
        &[
            at(-2.0, 3.24, 0.0),
            at(-1.0, 3.12, 0.0),
            at(1.0, 3.12, 0.0),
            at(2.0, 3.24, 0.0),
        ],
        0.12,
        5,
        IRON,
    );
    boxes(it, IRON, &[[0.0, 2.48, -0.02, 0.34, 0.38, 0.1]]);
    labels(it, YELLOW, &[[0.0, 2.67, -0.075, 0.2, 0.24]]);
}

/// A red bridge bent like a bow.
pub(crate) fn bridge_like_a_bow(it: &mut Solid, color: Color) {
    for number in 0..18_u8 {
        let t = f32::from(number) / 17.0;
        let a = (t - 0.5) * 1.5;
        let (sin, cos) = a.sin_cos();
        turned(
            it,
            at(0.0, cos * 2.2 - 1.55, sin * 2.2),
            (Vec3::X, a),
            |it| {
                boxes(
                    it,
                    shade(color, 0.85 + f32::from(number % 2) * 0.12),
                    &[[0.0, 0.0, 0.0, 1.3, 0.06, 0.19]],
                );
            },
        );
    }
    for side in [-0.62_f32, 0.62] {
        for number in 0..9_u8 {
            let (a, b) = (
                (f32::from(number) / 9.0 - 0.5) * 1.5,
                (f32::from(number + 1) / 9.0 - 0.5) * 1.5,
            );
            let ((s, k), (t, l)) = (a.sin_cos(), b.sin_cos());
            rods(
                it,
                0.05,
                shade(color, 0.8),
                &[[
                    side,
                    k * 2.12 - 1.55,
                    s * 2.12,
                    side,
                    l * 2.12 - 1.55,
                    t * 2.12,
                ]],
            );
            rods(
                it,
                0.04,
                color,
                &[[
                    side,
                    k * 2.85 - 1.55,
                    s * 2.5,
                    side,
                    l * 2.85 - 1.55,
                    t * 2.5,
                ]],
            );
            if number % 2 == 0 {
                boxes(
                    it,
                    color,
                    &[[side, k * 2.2 - 1.55, s * 2.2, 0.08, 0.72, 0.08]],
                );
                orbs(
                    it,
                    BRASS,
                    &[[side, k * 2.2 - 0.78, s * 2.2, 0.1, 0.12, 0.1]],
                );
            }
        }
    }
    settle(it);
}

/// Gravel raked in lines round three stones.
pub(crate) fn garden_of_raked_gravel(it: &mut Solid, color: Color) {
    boxes(
        it,
        shade(WOOD, 0.5),
        &[
            [0.0, 0.0, 1.15, 3.2, 0.12, 0.1],
            [0.0, 0.0, -1.15, 3.2, 0.12, 0.1],
        ],
    );
    boxes(
        it,
        shade(WOOD, 0.5),
        &[
            [1.6, 0.0, 0.0, 0.1, 0.12, 2.4],
            [-1.6, 0.0, 0.0, 0.1, 0.12, 2.4],
        ],
    );
    boxes(it, color, &[[0.0, 0.0, 0.0, 3.1, 0.06, 2.2]]);
    for line in 0..13_u8 {
        let z = f32::from(line) * 0.16 - 0.96;
        plain(it, shade(color, 0.72), &[[0.0, 0.06, z, 3.05, 0.012, 0.05]]);
    }
    for (number, x, z, s) in [
        (1_u8, -0.8_f32, 0.2_f32, 0.7_f32),
        (4, 0.6, -0.3, 0.5),
        (6, 0.95, 0.4, 0.36),
    ] {
        for ring in 0..2_u8 {
            rings(
                it,
                Vec3::Y,
                (s * 0.55 + f32::from(ring) * 0.14, 0.016),
                shade(color, 1.15),
                &[[x, 0.068, z]],
            );
        }
        cans(it, color, &[[x, 0.06, z, s * 0.55, 0.016]]);
        stone(
            it,
            at(x, s * 0.45, z),
            at(s, s * 1.1, s * 0.75),
            number,
            shade(CONCRETE, 0.5),
        );
        orbs(
            it,
            shade(LEAF, 1.3),
            &[[x + s * 0.2, 0.1, z - s * 0.25, s * 0.6, 0.09, s * 0.4]],
        );
    }
    cut_at_ground(it);
    settle(it);
}

/// A small stone tower with five roofs.
pub(crate) fn tower_of_stone_roofs(it: &mut Solid, color: Color) {
    boxes(it, shade(color, 0.85), &[[0.0, 0.0, 0.0, 0.7, 0.2, 0.7]]);
    boxes(it, color, &[[0.0, 0.2, 0.0, 0.46, 0.32, 0.46]]);
    for level in 0..5_u8 {
        let (y, wide) = (
            0.52 + f32::from(level) * 0.3,
            0.46 - f32::from(level) * 0.05,
        );
        upright(
            it,
            at(0.0, y, 0.0),
            &[(0.0, wide * 0.95), (0.05, wide * 1.02), (0.13, wide * 0.5)],
            4,
            shade(color, 0.9),
        );
        boxes(
            it,
            color,
            &[[0.0, y + 0.12, 0.0, wide * 0.62, 0.19, wide * 0.62]],
        );
    }
    upright(
        it,
        at(0.0, 2.0, 0.0),
        &[
            (0.0, 0.1),
            (0.04, 0.1),
            (0.06, 0.03),
            (0.2, 0.05),
            (0.24, 0.02),
            (0.4, 0.01),
        ],
        10,
        color,
    );
    labels(it, DARK, &[[0.0, 0.36, -0.235, 0.18, 0.2]]);
    crown(it, at(0.45, 0.1, -0.25), at(0.35, 0.25, 0.3), 3, LEAF);
    settle(it);
}

/// A large calm face cut in stone.
pub(crate) fn calm_stone_face(it: &mut Solid, color: Color) {
    stone(
        it,
        at(0.0, 0.1, 0.05),
        at(1.0, 0.35, 0.8),
        3,
        shade(color, 0.7),
    );
    orbs(it, color, &[[0.0, 0.78, 0.05, 0.72, 1.0, 0.62]]);
    orbs(
        it,
        shade(color, 0.9),
        &[
            [0.0, 1.18, 0.12, 0.74, 0.5, 0.6],
            [0.0, 1.5, 0.12, 0.26, 0.22, 0.24],
        ],
    );
    for (way, _) in at_each(18) {
        if way.y > 0.0 {
            beads(
                it,
                shade(color, 0.75),
                &[[
                    way.x * 0.37,
                    1.2 + way.y * 0.26,
                    0.12 + way.z * 0.3,
                    0.11,
                    0.1,
                    0.11,
                ]],
            );
        }
    }
    orbs(
        it,
        shade(color, 1.1),
        &[
            [0.0, 0.72, -0.27, 0.1, 0.28, 0.14],
            [0.0, 0.5, -0.24, 0.22, 0.07, 0.09],
        ],
    );
    boxes(
        it,
        shade(color, 0.55),
        &[
            [0.15, 0.84, -0.235, 0.16, 0.02, 0.04],
            [-0.15, 0.84, -0.235, 0.16, 0.02, 0.04],
        ],
    );
    boxes(
        it,
        shade(color, 1.1),
        &[
            [0.15, 0.92, -0.24, 0.18, 0.025, 0.05],
            [-0.15, 0.92, -0.24, 0.18, 0.025, 0.05],
        ],
    );
    orbs(
        it,
        color,
        &[
            [0.37, 0.74, 0.05, 0.08, 0.34, 0.14],
            [-0.37, 0.74, 0.05, 0.08, 0.34, 0.14],
        ],
    );
    orbs(
        it,
        shade(LEAF, 1.2),
        &[
            [-0.35, 0.3, -0.15, 0.4, 0.25, 0.3],
            [0.3, 1.3, 0.2, 0.25, 0.15, 0.3],
        ],
    );
    cut_at_ground(it);
    settle(it);
}

/// Three round cushions of moss and ferns.
pub(crate) fn balls_of_moss(it: &mut Solid, color: Color) {
    for (number, x, z, s) in [
        (0_u8, -0.35_f32, 0.0_f32, 0.55_f32),
        (1, 0.25, 0.15, 0.42),
        (2, 0.1, -0.35, 0.3),
    ] {
        orb(
            it,
            at(x, s * 0.4, z),
            at(s, s * 0.85, s),
            12,
            shade(color, 0.9 + f32::from(number) * 0.25),
        );
    }
    for (sin, cos, number) in turns(9) {
        it.pipe(
            &[
                at(0.45, 0.02, -0.1),
                at(0.45 + sin * 0.15, 0.32, -0.1 + cos * 0.15),
                at(0.45 + sin * 0.33, 0.26, -0.1 + cos * 0.33),
            ],
            0.006,
            6,
            LEAF,
        );
        for t in 1..5_u8 {
            let t = f32::from(t) * 0.08;
            leaf(
                it,
                at(
                    0.45 + sin * t,
                    0.3 - f32::from(number % 2) * 0.02,
                    -0.1 + cos * t,
                ),
                at(
                    0.45 + sin * t + cos * 0.07,
                    0.27,
                    -0.1 + cos * t - sin * 0.07,
                ),
                0.04,
                shade(LEAF, 1.5),
            );
            leaf(
                it,
                at(0.45 + sin * t, 0.3, -0.1 + cos * t),
                at(
                    0.45 + sin * t - cos * 0.07,
                    0.27,
                    -0.1 + cos * t + sin * 0.07,
                ),
                0.04,
                shade(LEAF, 1.3),
            );
        }
    }
    settle(it);
}

/// A small open house for tea.
pub(crate) fn tea_house(it: &mut Solid, color: Color) {
    boxes(it, shade(CONCRETE, 0.7), &[[0.0, 0.0, 0.0, 3.0, 0.12, 2.6]]);
    boxes(it, shade(color, 1.3), &[[0.0, 0.12, 0.0, 2.7, 0.3, 2.3]]);
    boxes(
        it,
        shade(color, 0.7),
        &[
            [1.2, 0.42, 1.0, 0.12, 1.75, 0.12],
            [-1.2, 0.42, 1.0, 0.12, 1.75, 0.12],
            [1.2, 0.42, -1.0, 0.12, 1.75, 0.12],
            [-1.2, 0.42, -1.0, 0.12, 1.75, 0.12],
        ],
    );
    upright(
        it,
        at(0.0, 2.15, 0.0),
        &[(0.0, 2.3), (0.08, 2.32), (0.5, 1.1), (0.9, 0.1)],
        4,
        IRON,
    );
    boxes(it, CREAM, &[[0.0, 0.42, 1.0, 2.3, 1.7, 0.04]]);
    for (x, _, _) in each(7, 1) {
        boxes(
            it,
            shade(color, 0.6),
            &[[x * 0.36, 0.42, 0.97, 0.03, 1.7, 0.03]],
        );
    }
    for y in [0.95_f32, 1.5] {
        boxes(it, shade(color, 0.6), &[[0.0, y, 0.97, 2.3, 0.03, 0.03]]);
    }
    boxes(
        it,
        CREAM,
        &[
            [1.2, 0.42, 0.4, 0.04, 1.7, 1.1],
            [-1.2, 0.42, 0.4, 0.04, 1.7, 1.1],
        ],
    );
    boxes(it, shade(color, 0.6), &[[0.0, 0.42, 0.0, 0.9, 0.28, 0.6]]);
    upright(
        it,
        at(-0.1, 0.7, 0.0),
        &[(0.0, 0.06), (0.05, 0.1), (0.1, 0.06), (0.13, 0.03)],
        10,
        IRON,
    );
    cans(
        it,
        WHITE,
        &[[0.2, 0.7, 0.1, 0.04, 0.05], [0.22, 0.7, -0.12, 0.04, 0.05]],
    );
    it.bevelled(at(-0.75, 0.46, 0.0), at(0.45, 0.08, 0.45), 0.03, RED);
    it.bevelled(at(0.75, 0.46, 0.0), at(0.45, 0.08, 0.45), 0.03, RED);
    stone(it, at(0.0, 0.1, -1.55), at(0.8, 0.22, 0.45), 2, CONCRETE);
    settle(it);
}

/// A round stone table with drum stools.
pub(crate) fn seat_by_a_stone_table(it: &mut Solid, color: Color) {
    upright(
        it,
        at(0.0, 0.0, 0.0),
        &[
            (0.0, 0.3),
            (0.08, 0.22),
            (0.62, 0.18),
            (0.66, 0.55),
            (0.75, 0.58),
            (0.76, 0.5),
        ],
        20,
        color,
    );
    for (sin, cos, _) in turns(4) {
        upright(
            it,
            at(sin * 0.9, 0.0, cos * 0.9),
            &[
                (0.0, 0.16),
                (0.08, 0.2),
                (0.24, 0.22),
                (0.4, 0.18),
                (0.43, 0.16),
            ],
            12,
            shade(color, 0.9),
        );
    }
    cans(it, shade(color, 0.7), &[[0.0, 0.755, 0.0, 0.4, 0.006]]);
    for (x, z, number) in each(6, 6) {
        if (number / 6 + number % 6) % 2 == 0 {
            boxes(
                it,
                DARK,
                &[[x * 0.09, 0.758, z * 0.09, 0.088, 0.005, 0.088]],
            );
        }
    }
}

/// A young willow with boughs to the ground.
pub(crate) fn curtain_of_willow(it: &mut Solid, color: Color) {
    upright(
        it,
        at(0.0, 0.0, 0.0),
        &[(0.0, 0.2), (0.3, 0.13), (1.7, 0.1), (2.6, 0.06)],
        9,
        shade(BARK, 1.3),
    );
    for (sin, cos, number) in turns(15) {
        let (high, far) = (
            2.9 + f32::from(number % 3) * 0.22,
            0.75 + f32::from(number % 4) * 0.16,
        );
        rods(
            it,
            0.025,
            shade(BARK, 1.3),
            &[[0.0, 2.3, 0.0, sin * far * 0.7, high, cos * far * 0.7]],
        );
        it.pipe(
            &[
                at(sin * far * 0.7, high, cos * far * 0.7),
                at(sin * far * 1.2, high - 0.5, cos * far * 1.2),
                at(sin * far * 1.35, 1.3, cos * far * 1.35),
                at(
                    sin * far * 1.35,
                    0.35 + f32::from(number % 4) * 0.2,
                    cos * far * 1.35,
                ),
            ],
            0.012,
            6,
            color,
        );
        for level in 0..9_u8 {
            let y = high - 0.1 - f32::from(level) * 0.27;
            let r = far * (1.35 - 0.5 / (1.0 + f32::from(level) * 1.3));
            leaf(
                it,
                at(sin * r, y, cos * r),
                at(
                    sin * (r + 0.07) + cos * 0.1,
                    y - 0.28,
                    cos * (r + 0.07) - sin * 0.1,
                ),
                0.09,
                shade(color, 0.9 + f32::from(level % 3) * 0.2),
            );
            leaf(
                it,
                at(sin * r, y, cos * r),
                at(
                    sin * (r + 0.05) - cos * 0.12,
                    y - 0.24,
                    cos * (r + 0.05) + sin * 0.12,
                ),
                0.09,
                shade(color, 1.25),
            );
        }
    }
}
