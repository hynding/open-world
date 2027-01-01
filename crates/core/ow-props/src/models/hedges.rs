//! Hedges, climbers and what is cut out of them.

use super::bits::{
    CLAY, CONCRETE, LEAF, bowl, cube, each, leaf, orb, pot, ring, rod, settle, slab, stone_as,
    turned, turns,
};
use super::parts::{BARK, BRICK, frame, leafy_block, masonry, strewn};
use super::{IRON, WHITE, at};
use crate::solid::{Color, Solid, shade};
use ow_math::Vec3;
use std::f32::consts::{FRAC_PI_2, TAU};

/// A clipped hedge.
pub(crate) fn clipped_hedge(it: &mut Solid, color: Color) {
    leafy_block(it, at(0.0, 0.5, 0.0), at(2.0, 1.0, 0.55), color);
    settle(it);
}

/// A hedge in flower.
pub(crate) fn flowering_hedge(it: &mut Solid, color: Color) {
    leafy_block(it, at(0.0, 0.6, 0.0), at(2.0, 1.2, 0.6), LEAF);
    for (x, y, number) in each(12, 6) {
        if number % 3 == 0 {
            for z in [-0.31_f32, 0.31] {
                let sway = (f32::from(number) * 2.3).sin() * 0.05;
                orb(
                    it,
                    at(x * 0.16 + sway, 0.62 + y * 0.18 - sway, z),
                    cube(0.09),
                    5,
                    shade(color, 0.9 + 0.1 * f32::from(number % 4)),
                );
            }
        }
    }
    settle(it);
}

/// A wall grown over with ivy.
pub(crate) fn ivy_wall(it: &mut Solid, color: Color) {
    masonry(it, Vec3::ZERO, (2.0, 1.7, 0.25), (6, 9), BRICK);
    slab(it, at(0.0, 1.74, 0.0), at(2.1, 0.08, 0.34), CONCRETE);
    for number in 0..150_u8 {
        let (a, b) = strewn(number);
        let high = b * (0.9 + 0.8 * (a * 5.0).sin().abs());
        let from = at(a * 1.9 - 0.95, high.min(1.6) + 0.05, -0.14);
        let (sin, _) = (f32::from(number) * 2.4).sin_cos();
        leaf(
            it,
            from,
            from + at(sin * 0.1, -0.12, -0.05),
            0.12,
            shade(color, 0.8 + 0.15 * f32::from(number % 4)),
        );
    }
    settle(it);
}

/// Roses on a lattice.
pub(crate) fn climbing_roses(it: &mut Solid, color: Color) {
    frame(it, at(0.0, 1.0, 0.03), (1.4, 2.0), (0.06, 0.05), WHITE);
    for step in 0..7_u8 {
        let x = (f32::from(step) - 3.0) * 0.18;
        it.block(at(x, 1.0, 0.02), at(0.03, 1.9, 0.02), WHITE);
        it.block(
            at(0.0, 0.22 + f32::from(step) * 0.26, 0.04),
            at(1.3, 0.03, 0.02),
            WHITE,
        );
    }
    for (x, sway) in [(-0.4, 0.2), (0.0, -0.25), (0.4, 0.15)] {
        it.pipe(
            &[
                at(x, 0.0, -0.03),
                at(x + sway, 0.6, -0.03),
                at(x - sway, 1.2, -0.03),
                at(x + sway, 1.95, -0.03),
            ],
            0.014,
            5,
            BARK,
        );
    }
    for number in 0..70_u8 {
        let (a, b) = strewn(number);
        let from = at(a * 1.3 - 0.65, 0.25 + b * 1.75, -0.03);
        let (sin, cos) = (f32::from(number) * 2.4).sin_cos();
        leaf(
            it,
            from,
            from + at(sin * 0.12, cos * 0.08, -0.06),
            0.09,
            LEAF,
        );
        if number % 3 == 0 {
            orb(it, from + at(0.0, 0.0, -0.06), cube(0.1), 7, color);
            orb(
                it,
                from + at(0.0, 0.0, -0.09),
                cube(0.06),
                5,
                shade(color, 1.3),
            );
        }
    }
    settle(it);
}

/// An arch cut out of a hedge.
pub(crate) fn hedge_arch(it: &mut Solid, color: Color) {
    for x in [-0.95, 0.95] {
        leafy_block(it, at(x, 1.0, 0.0), at(0.6, 2.0, 0.7), color);
    }
    leafy_block(it, at(0.0, 2.3, 0.0), at(2.4, 0.58, 0.7), color);
    for (x, _, _) in each(3, 1) {
        orb(it, at(x * 1.0, 2.75, 0.0), cube(0.5), 4, color);
    }
    settle(it);
}

/// A bush cut in a spiral.
pub(crate) fn spiral_topiary(it: &mut Solid, color: Color) {
    pot(it, Vec3::ZERO, (0.3, 0.42), CLAY);
    rod(it, at(0.0, 0.35, 0.0), at(0.0, 2.0, 0.0), 0.025, BARK);
    let path: Vec<Vec3> = (0..44_u8)
        .map(|step| {
            let share = f32::from(step) / 43.0;
            let (sin, cos) = (share * TAU * 4.0).sin_cos();
            let out = 0.3 * (1.0 - share * 0.85);
            at(sin * out, 0.5 + share * 1.5, cos * out)
        })
        .collect();
    for (number, pair) in path.windows(2).enumerate() {
        let &[a, b] = pair else { continue };
        let thick = 0.13 * (1.0 - number as f32 / 60.0);
        stone_as(
            it,
            (a + b) * 0.5,
            cube(thick * 2.2),
            ((number % 200) as u8, 6, 0.15),
            color,
        );
    }
}

/// A bush cut in a cone.
pub(crate) fn cone_topiary(it: &mut Solid, color: Color) {
    let side = [(-0.28, 0.0), (0.28, 0.0), (0.33, 0.5), (-0.33, 0.5)];
    for turn in [0.0, FRAC_PI_2] {
        turned(it, Vec3::ZERO, (Vec3::Y, turn), |it| {
            it.plate(Vec3::ZERO, &side, 0.56, (CONCRETE, CONCRETE));
        });
    }
    for row in 0..9_u8 {
        let share = f32::from(row) / 9.0;
        let out = 0.36 * (1.0 - share) + 0.03;
        for (sin, cos, number) in turns(9 - row * 2 / 3) {
            stone_as(
                it,
                at(sin * out * 0.6, 0.62 + share * 1.35, cos * out * 0.6),
                cube(out * 0.9 + 0.1),
                (number + row, 6, 0.15),
                shade(color, 0.9 + 0.1 * f32::from((number + row) % 3)),
            );
        }
    }
}

/// A bush cut like a rabbit.
pub(crate) fn rabbit_topiary(it: &mut Solid, color: Color) {
    let lump = |it: &mut Solid, middle: Vec3, size: Vec3, seed: u8| {
        stone_as(
            it,
            middle,
            size,
            (seed, 14, 0.1),
            shade(color, 0.9 + 0.08 * f32::from(seed % 3)),
        )
    };
    lump(it, at(0.0, 0.5, 0.15), at(0.85, 1.05, 1.05), 1);
    lump(it, at(0.0, 0.85, -0.12), at(0.62, 0.8, 0.62), 2);
    lump(it, at(0.0, 1.3, -0.25), at(0.5, 0.48, 0.58), 3);
    for x in [-0.12, 0.12] {
        turned(it, at(x, 1.72, -0.14), (Vec3::Z, -x * 1.2), |it| {
            lump(it, Vec3::ZERO, at(0.15, 0.68, 0.13), 4)
        });
        lump(it, at(x * 1.7, 0.14, -0.45), at(0.24, 0.24, 0.5), 5);
        lump(it, at(x * 2.6, 0.38, 0.1), at(0.28, 0.62, 0.66), 6);
    }
    lump(it, at(0.0, 0.4, 0.72), cube(0.3), 7);
    settle(it);
}

/// A fern in a hanging basket.
pub(crate) fn hanging_fern(it: &mut Solid, color: Color) {
    bowl(it, Vec3::ZERO, (0.2, 0.17), BARK);
    for (sin, cos, _) in turns(3) {
        rod(
            it,
            at(sin * 0.19, 0.16, cos * 0.19),
            at(0.0, 0.75, 0.0),
            0.004,
            IRON,
        );
    }
    ring(it, at(0.0, 0.78, 0.0), Vec3::Z, 0.03, 0.005, IRON);
    for number in 0..42_u8 {
        let (sin, cos) = (f32::from(number) * 2.4).sin_cos();
        let long = 0.3 + 0.05 * f32::from(number % 4);
        let bend = at(sin * long * 0.6, 0.28, cos * long * 0.6);
        leaf(it, at(sin * 0.06, 0.15, cos * 0.06), bend, 0.09, color);
        leaf(
            it,
            bend,
            at(sin * long, 0.02 + 0.05 * f32::from(number % 3), cos * long),
            0.08,
            shade(color, 1.15),
        );
    }
    settle(it);
}
