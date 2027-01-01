//! Small trees of gardens.

use super::bits::{
    CONCRETE, CREAM, DARK, EARTH, LEAF, YELLOW, at_each, cube, leaf, orb, rod, settle, turns,
    two_sided, upright,
};
use super::parts::{BARK, boughs, crown, dotted, leafy};
use super::{RUBBER, WHITE, WOOD, at};
use crate::solid::{Color, Solid, shade};
use ow_math::Vec3;

/// A lemon tree.
pub(crate) fn lemon_tree(it: &mut Solid, color: Color) {
    boughs(it, (0.8, 1.6, 0.5), 4, 0.065, BARK);
    let (middle, size) = (at(0.0, 1.85, 0.0), at(1.9, 1.6, 1.9));
    crown(it, middle, size, 10, LEAF);
    leafy(it, middle, size, 30, (0.2, shade(LEAF, 1.4)));
    for (way, _) in at_each(24) {
        let place = middle + way.mul_elements(size * 0.46) - Vec3::Y * 0.05;
        orb(it, place, at(0.085, 0.12, 0.085), 7, color);
    }
}

/// A fig tree.
pub(crate) fn fig_tree(it: &mut Solid, color: Color) {
    for (sin, cos, number) in turns(5) {
        let high = 1.5 + 0.2 * f32::from(number % 3);
        let tip = at(sin * 0.75, high, cos * 0.75);
        it.pipe(
            &[
                at(sin * 0.05, 0.0, cos * 0.05),
                at(sin * 0.35, 0.6, cos * 0.35),
                tip,
            ],
            0.045,
            7,
            CONCRETE,
        );
        for step in 0..8_u8 {
            let (s, c) = (f32::from(step) * 2.4 + f32::from(number)).sin_cos();
            let from = at(sin * 0.5, high * 0.68, cos * 0.5)
                + at(sin * 0.25, high * 0.32, cos * 0.25) * (f32::from(step) / 7.0);
            for turn in [-0.5_f32, 0.0, 0.5] {
                let (s, c) = (
                    s * turn.cos() + c * turn.sin(),
                    c * turn.cos() - s * turn.sin(),
                );
                leaf(
                    it,
                    from,
                    from + at(s * 0.34, 0.06 - turn.abs() * 0.1, c * 0.34),
                    0.16,
                    LEAF,
                );
            }
            if step % 2 == 0 {
                orb(
                    it,
                    from + at(c * 0.07, -0.05, -s * 0.07),
                    at(0.07, 0.09, 0.07),
                    6,
                    color,
                );
            }
        }
    }
    settle(it);
}

/// A banana plant.
pub(crate) fn banana_plant(it: &mut Solid, color: Color) {
    for (x, z, high) in [(0.0, 0.0, 1.7), (0.4, 0.25, 1.1), (-0.32, 0.3, 0.8)] {
        let foot = at(x, 0.0, z);
        upright(
            it,
            foot,
            &[(0.0, 0.13), (high, 0.07), (high + 0.1, 0.02)],
            9,
            [0.3, 0.33, 0.1, 1.0],
        );
        for (sin, cos, number) in turns(7) {
            let long = high * (0.7 + 0.1 * f32::from(number % 3));
            let from = foot + at(0.0, high, 0.0);
            let bend = from + at(sin * long * 0.5, high * 0.42, cos * long * 0.5);
            let tip = from + at(sin * long, high * 0.1, cos * long);
            let aside = at(cos, 0.0, -sin) * 0.2;
            two_sided(it, &[from, bend - aside, bend, bend + aside], color);
            two_sided(
                it,
                &[bend - aside, tip - aside * 0.3, tip, bend],
                shade(color, 1.15),
            );
            two_sided(
                it,
                &[bend, tip, tip + aside * 0.3, bend + aside],
                shade(color, 0.9),
            );
        }
    }
    it.pipe(
        &[
            at(0.0, 1.75, 0.0),
            at(0.0, 1.95, -0.2),
            at(0.0, 1.7, -0.38),
            at(0.0, 1.25, -0.4),
        ],
        0.025,
        6,
        LEAF,
    );
    for row in 0..4_u8 {
        for (sin, cos, _) in turns(8) {
            let from = at(sin * 0.03, 1.42 + f32::from(row) * 0.1, -0.4 + cos * 0.03);
            it.pipe(
                &[
                    from,
                    from + at(sin * 0.07, 0.02, cos * 0.07),
                    from + at(sin * 0.09, 0.1, cos * 0.09),
                ],
                0.016,
                5,
                YELLOW,
            );
        }
    }
    it.turned(
        (at(0.0, 1.27, -0.4), -Vec3::Y),
        &[(0.0, 0.03), (0.05, 0.05), (0.16, 0.01)],
        8,
        [0.2, 0.03, 0.08, 1.0],
    );
}

/// A Joshua tree.
pub(crate) fn joshua_tree(it: &mut Solid, color: Color) {
    let arms: [(Vec3, Vec3, Vec3); 5] = [
        (at(0.0, 1.5, 0.0), at(-0.5, 2.0, 0.1), at(-0.75, 2.6, 0.1)),
        (at(0.0, 1.5, 0.0), at(0.45, 2.1, -0.1), at(0.6, 2.85, -0.15)),
        (at(0.0, 1.9, 0.0), at(0.05, 2.4, 0.3), at(0.0, 2.95, 0.45)),
        (
            at(-0.5, 2.0, 0.1),
            at(-0.8, 2.1, -0.15),
            at(-1.1, 2.4, -0.25),
        ),
        (at(0.45, 2.1, -0.1), at(0.85, 2.2, 0.1), at(1.1, 2.55, 0.15)),
    ];
    upright(
        it,
        Vec3::ZERO,
        &[(0.0, 0.26), (0.3, 0.19), (1.95, 0.14)],
        9,
        BARK,
    );
    for (from, bend, tip) in arms {
        it.pipe(&[from, bend, tip], 0.1, 7, [0.24, 0.19, 0.11, 1.0]);
        for (way, number) in at_each(38) {
            let out = way * (0.34 + 0.04 * f32::from(number % 3));
            leaf(
                it,
                tip,
                tip + out,
                0.05,
                shade(color, 0.85 + 0.1 * f32::from(number % 4)),
            );
        }
    }
    orb(it, at(0.6, 3.16, -0.15), at(0.16, 0.3, 0.16), 8, CREAM);
}

/// A small maple with red leaves.
pub(crate) fn red_maple(it: &mut Solid, color: Color) {
    boughs(it, (0.6, 1.5, 0.6), 5, 0.06, BARK);
    for (sin, cos, number) in turns(5) {
        let high = 1.45 + 0.22 * f32::from(number % 3);
        crown(
            it,
            at(sin * 0.62, high, cos * 0.62),
            at(0.95, 0.42, 0.95),
            5,
            color,
        );
    }
    crown(
        it,
        at(0.0, 2.0, 0.0),
        at(1.1, 0.6, 1.1),
        6,
        shade(color, 1.25),
    );
    leafy(
        it,
        at(0.0, 1.7, 0.0),
        at(2.0, 1.0, 2.0),
        40,
        (0.14, shade(color, 1.5)),
    );
}

/// A birch with a white trunk.
pub(crate) fn white_birch(it: &mut Solid, color: Color) {
    for (x, z, high, lean) in [(0.0, 0.0, 4.2, 0.12), (0.28, 0.12, 3.5, 0.5)] {
        let tip = at(x + lean, high, z);
        it.turned(
            (at(x, 0.0, z), tip - at(x, 0.0, z)),
            &[(0.0, 0.085), (high * 0.6, 0.055), (high, 0.015)],
            9,
            WHITE,
        );
        for step in 0..9_u8 {
            let up = 0.3 + f32::from(step) * 0.27;
            let here = at(x + lean * up / high, up, z - 0.073 + up * 0.007);
            it.block(here, at(0.07, 0.03, 0.03), DARK);
        }
        for step in 0..7_u8 {
            let share = 0.45 + f32::from(step) * 0.085;
            let (sin, cos) = (f32::from(step) * 2.4 + x * 9.0).sin_cos();
            let from = at(x + lean * share, high * share, z);
            let out = 0.75 * (1.25 - share);
            rod(it, from, from + at(sin * out, 0.25, cos * out), 0.012, BARK);
            crown(
                it,
                from + at(sin * out, 0.2, cos * out),
                at(0.75, 0.6, 0.75),
                1,
                color,
            );
        }
        crown(it, tip, at(0.6, 0.8, 0.6), 2, color);
    }
    settle(it);
}

/// A cherry tree in blossom.
pub(crate) fn blossom_tree(it: &mut Solid, color: Color) {
    boughs(it, (0.9, 1.9, 0.8), 6, 0.085, BARK);
    for (sin, cos, number) in turns(6) {
        crown(
            it,
            at(sin * 0.85, 1.95 + 0.15 * f32::from(number % 2), cos * 0.85),
            at(1.05, 0.8, 1.05),
            4,
            color,
        );
    }
    crown(
        it,
        at(0.0, 2.5, 0.0),
        at(1.5, 0.95, 1.5),
        5,
        shade(color, 1.1),
    );
    dotted(
        it,
        at(0.0, 2.2, 0.0),
        at(2.25, 1.35, 2.25),
        14,
        (0.1, WHITE),
    );
    for number in 0..20_u8 {
        let (sin, cos) = (f32::from(number) * 2.4).sin_cos();
        let out = 1.1 * (f32::from(number) / 20.0).sqrt();
        it.block(
            at(sin * out, 0.006, cos * out),
            at(0.05, 0.006, 0.04),
            color,
        );
    }
}

/// A young tree tied to stakes.
pub(crate) fn staked_sapling(it: &mut Solid, color: Color) {
    upright(
        it,
        Vec3::ZERO,
        &[(0.0, 0.55), (0.05, 0.5), (0.07, 0.1)],
        16,
        EARTH,
    );
    upright(it, Vec3::ZERO, &[(0.0, 0.035), (2.1, 0.018)], 8, BARK);
    for x in [-0.32, 0.32] {
        rod(it, at(x, 0.0, 0.0), at(x, 1.5, 0.0), 0.028, WOOD);
        rod(it, at(x, 1.3, 0.0), at(0.0, 1.33, 0.0), 0.01, RUBBER);
    }
    for step in 0..5_u8 {
        let (sin, cos) = (f32::from(step) * 2.4).sin_cos();
        let up = 1.45 + 0.15 * f32::from(step);
        crown(it, at(sin * 0.25, up, cos * 0.25), cube(0.48), 4, color);
    }
    crown(it, at(0.0, 2.25, 0.0), at(0.5, 0.6, 0.5), 5, color);
}

/// A tree fern.
pub(crate) fn tree_fern(it: &mut Solid, color: Color) {
    upright(
        it,
        Vec3::ZERO,
        &[(0.0, 0.2), (0.2, 0.13), (1.25, 0.11), (1.4, 0.05)],
        10,
        [0.07, 0.04, 0.025, 1.0],
    );
    for (sin, cos, number) in turns(12) {
        let long = 1.15 + 0.12 * f32::from(number % 3);
        let place = |share: f32| {
            at(
                sin * long * share,
                1.4 + 0.75 * share - 1.05 * share * share,
                cos * long * share,
            )
        };
        for step in 0..8_u8 {
            let share = f32::from(step) / 8.0;
            let (a, b) = (place(share), place(share + 0.125));
            it.bar(a, b, 0.01, 4, BARK);
            let wide = 0.3 * (1.15 - share) * (share * 6.0 + 0.3).min(1.0);
            for side in [-1.0_f32, 1.0] {
                let out = b + at(cos, -0.15 * side.abs(), -sin) * (side * wide) - Vec3::Y * 0.05;
                two_sided(
                    it,
                    &[a, b, out],
                    shade(color, 0.85 + 0.1 * f32::from(step % 3)),
                );
            }
        }
    }
}
