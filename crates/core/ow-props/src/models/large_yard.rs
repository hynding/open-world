//! Large things for a yard.

use super::bits::{
    BASIN, BLUE, BRASS, CLAY, CONCRETE, DARK, GREEN, LEAF, ORANGE, RED, YELLOW, blades, bowl,
    corners, cube, each, fan, gable, knob, label, orb, posts, pot, pull, rod, settle, slab,
    stone_as, turned, turns, two_sided, upright,
};
use super::parts::{BARK, PINK, crown, dotted, masonry, polygon, strewn};
use super::{IRON, RUBBER, STEEL, WHITE, WOOD, at};
use crate::solid::{Color, Solid, shade};
use ow_math::Vec3;
use std::f32::consts::TAU;

/// A gazebo with six posts.
pub(crate) fn garden_gazebo(it: &mut Solid, color: Color) {
    upright(
        it,
        Vec3::ZERO,
        &[(0.0, 1.75), (0.16, 1.75), (0.18, 1.72)],
        6,
        shade(color, 0.75),
    );
    let post = |sin: f32, cos: f32, up: f32| at(sin * 1.55, up, cos * 1.55);
    for (sin, cos, number) in turns(6) {
        let (next_sin, next_cos) = ((f32::from(number) + 1.0) / 6.0 * TAU).sin_cos();
        let (next_sin, next_cos) = (next_sin, -next_cos);
        slab(it, post(sin, cos, 1.3), at(0.11, 2.3, 0.11), color);
        rod(
            it,
            post(sin, cos, 2.38),
            post(next_sin, next_cos, 2.38),
            0.05,
            color,
        );
        if number != 5 {
            for up in [0.35, 0.95] {
                rod(
                    it,
                    post(sin, cos, up),
                    post(next_sin, next_cos, up),
                    0.026,
                    color,
                );
            }
            for step in 1..7_u8 {
                let share = f32::from(step) / 7.0;
                let (x, z) = (
                    sin + (next_sin - sin) * share,
                    cos + (next_cos - cos) * share,
                );
                it.bar(post(x, z, 0.35), post(x, z, 0.95), 0.014, 5, color);
            }
        }
        for share in [0.25, 0.75] {
            let (x, z) = (
                sin + (next_sin - sin) * share,
                cos + (next_cos - cos) * share,
            );
            let (from_sin, from_cos) = if share < 0.5 {
                (sin, cos)
            } else {
                (next_sin, next_cos)
            };
            it.bar(
                post(from_sin, from_cos, 2.05),
                post(x, z, 2.36),
                0.018,
                5,
                color,
            );
        }
    }
    upright(
        it,
        at(0.0, 2.4, 0.0),
        &[
            (0.0, 1.95),
            (0.05, 1.95),
            (0.9, 0.35),
            (0.9, 0.28),
            (1.15, 0.28),
            (1.15, 0.45),
            (1.5, 0.04),
        ],
        6,
        [0.14, 0.15, 0.17, 1.0],
    );
    rod(it, at(0.0, 3.85, 0.0), at(0.0, 4.15, 0.0), 0.015, BRASS);
    orb(it, at(0.0, 4.05, 0.0), cube(0.1), 8, BRASS);
}

/// A tree house with a ladder.
pub(crate) fn tree_house(it: &mut Solid, color: Color) {
    upright(
        it,
        Vec3::ZERO,
        &[(0.0, 0.42), (0.4, 0.3), (2.0, 0.26), (3.6, 0.2)],
        10,
        BARK,
    );
    for (sin, cos, number) in turns(5) {
        let tip = at(sin * 1.5, 4.5 + 0.3 * f32::from(number % 2), cos * 1.5);
        it.pipe(
            &[at(0.0, 3.2, 0.0), at(sin * 0.7, 3.95, cos * 0.7), tip],
            0.11,
            6,
            BARK,
        );
        crown(it, tip, at(1.7, 1.1, 1.7), 1, LEAF);
    }
    crown(it, at(0.0, 5.0, 0.0), at(2.2, 1.3, 2.2), 2, LEAF);
    for (x, _, number) in each(9, 1) {
        slab(
            it,
            at(x * 0.24, 1.9, -0.25),
            at(0.22, 0.06, 2.2),
            shade(color, 0.9 + 0.08 * f32::from(number % 3)),
        );
    }
    for (x, z) in corners(0.95, 0.7) {
        rod(
            it,
            at(x, 1.88, z - 0.2),
            at(x * 0.2, 0.9, z * 0.2),
            0.04,
            color,
        );
    }
    for (x, _, number) in each(7, 1) {
        for z in [-0.9_f32, 0.6] {
            if z > 0.0 || !(2..5).contains(&number) {
                slab(
                    it,
                    at(x * 0.25, 2.5, z),
                    at(0.23, 1.2, 0.04),
                    shade(color, 0.95 + 0.1 * f32::from(number % 3)),
                );
            }
        }
        for side in [-0.88, 0.88] {
            if number != 3 {
                slab(
                    it,
                    at(side, 2.5, x * 0.21 - 0.15),
                    at(0.04, 1.2, 0.2),
                    shade(color, 1.0 + 0.1 * f32::from(number % 3)),
                );
            }
        }
    }
    gable(
        it,
        at(0.0, 3.1, -0.15),
        (2.3, 0.7, 1.9),
        [0.35, 0.09, 0.05, 1.0],
    );
    for x in [-0.2, 0.2] {
        rod(it, at(x, 0.0, -1.75), at(x, 1.95, -1.3), 0.026, WOOD);
    }
    for step in 0..7_u8 {
        let share = (f32::from(step) + 0.7) / 7.5;
        rod(
            it,
            at(-0.22, share * 1.95, -1.75 + share * 0.45),
            at(0.22, share * 1.95, -1.75 + share * 0.45),
            0.02,
            WOOD,
        );
    }
    settle(it);
}

/// A slide for a swimming pool.
pub(crate) fn pool_slide(it: &mut Solid, color: Color) {
    let path = [
        at(0.25, 2.0, 1.2),
        at(0.25, 1.9, 0.8),
        at(0.0, 1.5, 0.3),
        at(-0.2, 1.05, -0.3),
        at(-0.1, 0.7, -0.85),
        at(0.1, 0.5, -1.3),
        at(0.15, 0.48, -1.55),
    ];
    for pair in path.windows(2) {
        let &[a, b] = pair else { continue };
        let aside = at((b - a).z, 0.0, -(b - a).x).normalize_or(Vec3::X);
        let edges = |from: Vec3| {
            [
                from + aside * 0.34 + Vec3::Y * 0.22,
                from + aside * 0.24,
                from - aside * 0.24,
                from - aside * 0.34 + Vec3::Y * 0.22,
            ]
        };
        let (one, other) = (edges(a), edges(b));
        for step in 0..3 {
            two_sided(it, &[one[step], one[step + 1], other[step + 1]], color);
            two_sided(it, &[one[step], other[step + 1], other[step]], color);
        }
    }
    for (x, z, high) in [
        (-0.1, 1.15, 1.95),
        (0.6, 1.15, 1.95),
        (-0.1, 1.6, 1.95),
        (0.6, 1.6, 1.95),
        (-0.45, -0.3, 1.05),
        (0.05, -0.3, 1.05),
        (0.35, -1.25, 0.5),
        (-0.1, -1.25, 0.5),
    ] {
        rod(it, at(x, 0.0, z), at(x, high, z), 0.022, WHITE);
    }
    for step in 0..6_u8 {
        slab(
            it,
            at(0.25, 0.3 + 0.32 * f32::from(step), 1.62),
            at(0.66, 0.03, 0.12),
            WHITE,
        );
    }
    slab(it, at(0.25, 1.96, 1.38), at(0.72, 0.04, 0.5), WHITE);
    for x in [-0.1, 0.6] {
        it.pipe(
            &[
                at(x, 1.95, 1.6),
                at(x, 2.55, 1.58),
                at(x, 2.6, 1.4),
                at(x, 2.35, 1.1),
            ],
            0.02,
            7,
            WHITE,
        );
    }
    settle(it);
}

/// A diving board.
pub(crate) fn diving_board(it: &mut Solid, color: Color) {
    for x in [-0.27, 0.27] {
        it.pipe(
            &[
                at(x, 0.0, 1.1),
                at(x, 0.42, 1.0),
                at(x, 0.5, 0.85),
                at(x, 0.5, 0.0),
                at(x, 0.42, -0.1),
                at(x, 0.0, -0.15),
            ],
            0.028,
            7,
            STEEL,
        );
        it.pipe(
            &[
                at(x * 1.1, 0.0, 1.35),
                at(x * 1.1, 1.15, 1.25),
                at(x * 1.1, 1.22, 1.1),
                at(x * 1.1, 1.22, 0.1),
                at(x * 1.1, 1.12, 0.0),
                at(x * 1.1, 0.0, -0.1),
            ],
            0.02,
            7,
            STEEL,
        );
    }
    turned(it, at(0.0, 0.58, -0.3), (Vec3::X, 0.02), |it| {
        it.bevelled(Vec3::ZERO, at(0.46, 0.05, 3.1), 0.015, color);
        it.block(at(0.0, 0.027, -0.3), at(0.4, 0.006, 2.4), BLUE);
    });
    it.turned(
        (at(-0.25, 0.53, 0.1), Vec3::X),
        &[(0.0, 0.05), (0.5, 0.05)],
        10,
        RUBBER,
    );
    slab(it, at(0.0, 0.25, 1.25), at(0.6, 0.04, 0.2), STEEL);
    settle(it);
}

/// A bench for potting plants.
pub(crate) fn potting_bench(it: &mut Solid, color: Color) {
    posts(it, (0.6, 0.25), 0.9, 0.07, color);
    for (_, z, _) in each(1, 5) {
        slab(
            it,
            at(0.0, 0.92, z * 0.125),
            at(1.4, 0.035, 0.115),
            shade(color, 1.1),
        );
        slab(it, at(0.0, 0.28, z * 0.11), at(1.2, 0.03, 0.1), color);
    }
    for x in [-0.6, 0.6] {
        slab(it, at(x, 1.25, 0.27), at(0.06, 0.66, 0.05), color);
    }
    for up in [1.1, 1.25, 1.4] {
        slab(it, at(0.0, up, 0.29), at(1.3, 0.11, 0.02), color);
    }
    slab(it, at(0.0, 1.56, 0.22), at(1.34, 0.03, 0.2), color);
    for (x, tone) in [(-0.42, PINK), (-0.1, YELLOW)] {
        pot(it, at(x, 0.94, 0.08), (0.1, 0.17), CLAY);
        stone_as(it, at(x, 1.16, 0.08), cube(0.18), (3, 8, 0.25), LEAF);
        dotted(it, at(x, 1.17, 0.08), cube(0.18), 9, (0.045, tone));
    }
    for step in 0..3_u8 {
        upright(
            it,
            at(0.3, 0.94 + 0.05 * f32::from(step), 0.02),
            &[(0.0, 0.065), (0.14, 0.095), (0.15, 0.1), (0.15, 0.08)],
            12,
            CLAY,
        );
    }
    it.bevelled(
        at(-0.25, 0.42, 0.0),
        at(0.5, 0.26, 0.34),
        0.06,
        [0.3, 0.22, 0.1, 1.0],
    );
    bowl(it, at(0.35, 0.3, 0.0), (0.18, 0.14), STEEL);
}

/// A pond with koi.
pub(crate) fn koi_pond(it: &mut Solid, color: Color) {
    upright(it, Vec3::ZERO, &[(0.0, 0.95), (0.06, 0.95)], 22, BASIN);
    for (sin, cos, number) in turns(17) {
        let wide = 0.3 + 0.07 * f32::from(number * 5 % 4);
        stone_as(
            it,
            at(sin * 1.02, 0.1, cos * 0.98),
            at(wide, 0.24 + 0.05 * f32::from(number % 3), 0.32),
            (number, 7, 0.2),
            shade(color, 0.85 + 0.08 * f32::from(number % 4)),
        );
    }
    for (x, z, turn, tone) in [
        (-0.35, 0.1, 0.5, ORANGE),
        (0.2, -0.3, 2.2, WHITE),
        (0.3, 0.35, -0.8, [0.85, 0.35, 0.1, 1.0]),
    ] {
        turned(it, at(x, 0.065, z), (Vec3::Y, turn), |it| {
            orb(it, Vec3::ZERO, at(0.09, 0.04, 0.32), 8, tone);
            two_sided(
                it,
                &[
                    at(0.0, 0.01, 0.13),
                    at(-0.06, 0.01, 0.24),
                    at(0.06, 0.01, 0.24),
                ],
                tone,
            );
            orb(it, at(0.0, 0.012, -0.03), at(0.06, 0.03, 0.1), 6, RED);
        });
    }
    for (x, z, wide) in [(-0.5, -0.4, 0.17), (-0.3, -0.58, 0.13), (0.55, 0.0, 0.16)] {
        upright(it, at(x, 0.06, z), &[(0.0, wide), (0.012, wide)], 11, LEAF);
    }
    for (sin, cos, _) in turns(8) {
        orb(
            it,
            at(-0.5 + sin * 0.05, 0.1, -0.4 + cos * 0.05),
            cube(0.07),
            5,
            PINK,
        );
    }
    blades(it, at(0.75, 0.1, -0.7), 14, (0.25, 0.75), 0.03, LEAF);
    settle(it);
}

/// A kitchen for a garden.
pub(crate) fn outdoor_kitchen(it: &mut Solid, color: Color) {
    masonry(it, Vec3::ZERO, (2.4, 0.86, 0.7), (8, 5), color);
    slab(
        it,
        at(0.0, 0.89, -0.02),
        at(2.52, 0.07, 0.82),
        [0.12, 0.12, 0.13, 1.0],
    );
    it.bevelled(at(0.45, 1.0, 0.0), at(0.9, 0.18, 0.56), 0.02, STEEL);
    it.turned(
        (at(0.0, 1.08, 0.06), Vec3::X),
        &[(0.02, 0.2), (0.02, 0.26), (0.88, 0.26), (0.88, 0.2)],
        16,
        STEEL,
    );
    pull(it, (0.2, 1.17), (0.7, 1.17), -0.19, IRON);
    for (x, _, _) in each(4, 1) {
        knob(it, (0.45 + x * 0.17, 0.97), -0.285, 0.024, IRON);
    }
    for x in [0.25, 0.65] {
        slab(it, at(x, 0.5, -0.355), at(0.36, 0.5, 0.02), STEEL);
        pull(it, (x, 0.55), (x, 0.68), -0.365, IRON);
    }
    slab(it, at(-0.75, 0.44, -0.355), at(0.56, 0.72, 0.02), STEEL);
    label(it, (-0.75, 0.46), -0.368, (0.46, 0.56), DARK);
    it.block(at(-0.55, 0.928, -0.02), at(0.42, 0.01, 0.36), BASIN);
    it.pipe(
        &[
            at(-0.55, 0.92, 0.22),
            at(-0.55, 1.2, 0.22),
            at(-0.55, 1.26, 0.15),
            at(-0.55, 1.2, 0.06),
        ],
        0.013,
        7,
        STEEL,
    );
    slab(it, at(-1.0, 0.945, -0.05), at(0.3, 0.03, 0.4), WOOD);
    for (x, tone) in [(-1.05, RED), (-0.96, YELLOW), (-1.0, GREEN)] {
        orb(
            it,
            at(x, 0.99, -0.12 + (x + 1.0) * 1.5),
            cube(0.07),
            8,
            tone,
        );
    }
}

/// A shower in the open.
pub(crate) fn outdoor_shower(it: &mut Solid, color: Color) {
    for (_, z, _) in each(1, 5) {
        slab(it, at(0.0, 0.05, z * 0.19), at(1.1, 0.04, 0.17), color);
    }
    for (x, _, number) in each(8, 1) {
        slab(
            it,
            at(x * 0.14, 1.15, 0.5),
            at(0.13, 2.1, 0.03),
            shade(color, 0.9 + 0.08 * f32::from(number % 4)),
        );
    }
    for x in [-0.56, 0.56] {
        slab(it, at(x, 1.15, 0.47), at(0.07, 2.3, 0.07), color);
    }
    it.pipe(
        &[
            at(0.0, 0.6, 0.45),
            at(0.0, 2.15, 0.45),
            at(0.0, 2.25, 0.38),
            at(0.0, 2.25, 0.08),
            at(0.0, 2.18, 0.0),
        ],
        0.014,
        7,
        BRASS,
    );
    upright(
        it,
        at(0.0, 2.13, 0.0),
        &[(0.0, 0.12), (0.015, 0.12), (0.04, 0.03)],
        16,
        BRASS,
    );
    for x in [-0.09, 0.09] {
        rod(it, at(x, 1.15, 0.48), at(x, 1.15, 0.42), 0.012, BRASS);
        rod(
            it,
            at(x - 0.035, 1.15, 0.41),
            at(x + 0.035, 1.15, 0.41),
            0.01,
            BRASS,
        );
    }
    two_sided(
        it,
        &[
            at(0.3, 1.5, 0.46),
            at(0.5, 1.5, 0.46),
            at(0.5, 0.95, 0.45),
            at(0.3, 0.95, 0.45),
        ],
        BLUE,
    );
    settle(it);
}

/// Stepping stones in gravel.
pub(crate) fn stepping_stones(it: &mut Solid, color: Color) {
    it.bevelled(
        at(0.0, 0.015, 0.0),
        at(1.0, 0.03, 2.6),
        0.01,
        [0.5, 0.45, 0.37, 1.0],
    );
    for (_, z, number) in each(1, 4) {
        let sway = if number % 2 == 0 { -0.1 } else { 0.1 };
        let outline: Vec<(f32, f32)> = polygon(9, 0.29, 0.02)
            .iter()
            .enumerate()
            .map(|(step, (x, y))| {
                let grow = 1.0 + 0.16 * (step as f32 * 2.7 + f32::from(number)).sin();
                (x * grow * 1.1, y * grow * 0.9)
            })
            .collect();
        fan(
            it,
            at(sway, 0.045, z * 0.64),
            &outline,
            0.05,
            shade(color, 0.9 + 0.08 * f32::from(number % 3)),
        );
    }
    for number in 0..36_u8 {
        let (a, b) = strewn(number);
        stone_as(
            it,
            at(a * 0.94 - 0.47, 0.03, b * 2.5 - 1.25),
            cube(0.05),
            (number, 5, 0.3),
            shade(CONCRETE, 0.7 + 0.15 * f32::from(number % 4)),
        );
    }
    settle(it);
}
