//! Dishes from kitchens of the world.

use super::bits::{
    CREAM, DARK, GREEN, LEAF, ORANGE, RED, WALNUT, YELLOW, blades, bowl, cube, dish, drum, each,
    fan, leaf, orb, ring, rod, settle, slab, stone_as, turned, turns, upright,
};
use super::{STEEL, WHITE, WOOD, at};
use crate::solid::{Color, Solid, shade};
use ow_math::Vec3;
use std::f32::consts::{PI, TAU};

/// A burrito in foil.
pub(crate) fn burrito(it: &mut Solid, color: Color) {
    it.turned(
        (at(-0.09, 0.035, 0.0), Vec3::X),
        &[(0.0, 0.025), (0.01, 0.034), (0.1, 0.035), (0.1, 0.033)],
        14,
        color,
    );
    it.turned(
        (at(-0.0, 0.035, 0.0), Vec3::X),
        &[(0.0, 0.037), (0.07, 0.038), (0.095, 0.02), (0.1, 0.008)],
        12,
        STEEL,
    );
    it.turned(
        (at(-0.092, 0.035, 0.0), -Vec3::X),
        &[(0.0, 0.026), (0.002, 0.024)],
        12,
        [0.3, 0.12, 0.05, 1.0],
    );
    for number in 0..14_u8 {
        let (sin, cos) = (f32::from(number) * 2.4).sin_cos();
        let out = 0.0058 * f32::from(number).sqrt();
        orb(
            it,
            at(-0.095, 0.035 + cos * out, sin * out),
            cube(0.011),
            5,
            [RED, GREEN, CREAM, YELLOW][usize::from(number % 4)],
        );
    }
    settle(it);
}

/// A kebab in bread.
pub(crate) fn kebab(it: &mut Solid, color: Color) {
    let half: Vec<(f32, f32)> = (0..11_u8)
        .map(|step| {
            let (sin, cos) = (PI + f32::from(step) * PI / 10.0).sin_cos();
            (cos * 0.085, sin * 0.085)
        })
        .collect();
    for z in [-0.018, 0.018] {
        it.plate(at(0.0, 0.085, z), &half, 0.014, (color, shade(color, 0.85)));
    }
    for (x, _, number) in each(9, 1) {
        orb(
            it,
            at(x * 0.017, 0.085 + 0.004 * f32::from(number % 3), 0.0),
            at(0.026, 0.032, 0.026),
            7,
            [[0.28, 0.1, 0.04, 1.0], GREEN, RED, WHITE][usize::from(number % 4)],
        );
    }
    it.plate(
        at(0.0, 0.045, 0.0),
        &[
            (-0.075, 0.02),
            (0.075, 0.02),
            (0.035, -0.045),
            (-0.035, -0.045),
        ],
        0.054,
        (WHITE, WHITE),
    );
    settle(it);
}

/// Dumplings in a steamer.
pub(crate) fn dim_sum(it: &mut Solid, color: Color) {
    for lift in [0.0, 0.06] {
        upright(
            it,
            at(0.0, lift, 0.0),
            &[(0.0, 0.105), (0.055, 0.105), (0.055, 0.096), (0.02, 0.096)],
            22,
            color,
        );
        for y in [0.012, 0.045] {
            ring(
                it,
                at(0.0, lift + y, 0.0),
                Vec3::Y,
                0.106,
                0.003,
                shade(color, 0.6),
            );
        }
    }
    for number in 0..7_u8 {
        let (sin, cos) = (f32::from(number) * TAU / 6.0).sin_cos();
        let out = if number == 6 { 0.0 } else { 0.06 };
        let foot = at(sin * out, 0.085, cos * out);
        orb(
            it,
            foot + Vec3::Y * 0.012,
            at(0.052, 0.04, 0.052),
            10,
            CREAM,
        );
        for (s, c, _) in turns(6) {
            it.bar(
                foot + at(s * 0.014, 0.027, c * 0.014),
                foot + at(0.0, 0.037, 0.0),
                0.004,
                5,
                CREAM,
            );
        }
    }
    settle(it);
}

/// A bowl of rice and fish.
pub(crate) fn poke_bowl(it: &mut Solid, color: Color) {
    bowl(it, Vec3::ZERO, (0.1, 0.07), color);
    drum(it, at(0.0, 0.045, 0.0), (0.088, 0.014), WHITE);
    for (wedge, tone) in (0_u8..).zip([
        [0.8, 0.25, 0.12, 1.0],
        GREEN,
        ORANGE,
        [0.5, 0.05, 0.25, 1.0],
        [0.3, 0.5, 0.1, 1.0],
    ]) {
        for step in 0..6_u8 {
            let (sin, cos) =
                (TAU * (f32::from(wedge) + 0.2 + 0.3 * f32::from(step % 3)) / 5.0).sin_cos();
            let out = if step < 3 { 0.068 } else { 0.04 };
            slab(
                it,
                at(sin * out, 0.064 + 0.003 * f32::from(step % 2), cos * out),
                at(0.02, 0.015, 0.02),
                tone,
            );
        }
    }
    it.turned(
        (at(0.0, 0.06, 0.0), Vec3::Y),
        &[(0.0, 0.021), (0.012, 0.016)],
        10,
        WHITE,
    );
    orb(it, at(0.0, 0.072, 0.0), at(0.02, 0.012, 0.02), 8, YELLOW);
    for side in [-0.006, 0.006] {
        rod(
            it,
            at(0.03 + side, 0.075, -0.07),
            at(0.11 + side * 2.0, 0.085, 0.12),
            0.003,
            WALNUT,
        );
    }
    settle(it);
}

/// Falafel with a dip.
pub(crate) fn falafel(it: &mut Solid, color: Color) {
    dish(it, Vec3::ZERO, 0.13, [0.1, 0.25, 0.4, 1.0]);
    bowl(it, at(0.0, 0.012, 0.0), (0.045, 0.032), WHITE);
    drum(it, at(0.0, 0.032, 0.0), (0.038, 0.008), CREAM);
    for (sin, cos, number) in turns(9) {
        stone_as(
            it,
            at(sin * 0.082, 0.035, cos * 0.082),
            cube(0.042),
            (number, 10, 0.1),
            color,
        );
    }
    for (sin, cos, _) in turns(3) {
        leaf(
            it,
            at(sin * 0.05, 0.045, cos * 0.05),
            at(sin * 0.1, 0.058, cos * 0.1),
            0.035,
            LEAF,
        );
    }
    settle(it);
}

/// Curry with rice.
pub(crate) fn curry(it: &mut Solid, color: Color) {
    dish(it, Vec3::ZERO, 0.15, WHITE);
    orb(it, at(-0.05, 0.02, 0.01), at(0.12, 0.07, 0.14), 12, WHITE);
    stone_as(
        it,
        at(0.045, 0.018, 0.0),
        at(0.14, 0.026, 0.19),
        (3, 14, 0.1),
        color,
    );
    for number in 0..9_u8 {
        let (sin, cos) = (f32::from(number) * 2.4).sin_cos();
        let out = 0.019 * f32::from(number).sqrt();
        slab(
            it,
            at(0.045 + sin * out, 0.031, cos * out * 1.3),
            at(0.022, 0.016, 0.02),
            shade(color, 0.6 + 0.1 * f32::from(number % 3)),
        );
    }
    leaf(
        it,
        at(-0.05, 0.053, 0.0),
        at(-0.02, 0.068, -0.02),
        0.03,
        LEAF,
    );
    leaf(
        it,
        at(-0.05, 0.053, 0.0),
        at(-0.07, 0.068, -0.03),
        0.03,
        LEAF,
    );
    settle(it);
}

/// Spring rolls.
pub(crate) fn spring_rolls(it: &mut Solid, color: Color) {
    slab(it, at(0.0, 0.008, 0.0), at(0.26, 0.016, 0.16), DARK);
    for (x, _, _) in each(4, 1) {
        it.turned(
            (at(-0.045 + x * 0.034, 0.031, 0.055), -Vec3::Z),
            &[(0.0, 0.011), (0.006, 0.015), (0.104, 0.015), (0.11, 0.011)],
            10,
            color,
        );
    }
    for x in [-0.08, -0.045, -0.01] {
        it.turned(
            (at(x, 0.057, 0.05), -Vec3::Z),
            &[(0.0, 0.011), (0.006, 0.015), (0.094, 0.015), (0.1, 0.011)],
            10,
            shade(color, 1.1),
        );
    }
    bowl(it, at(0.085, 0.016, -0.03), (0.032, 0.028), WHITE);
    drum(
        it,
        at(0.085, 0.034, -0.03),
        (0.027, 0.006),
        [0.6, 0.1, 0.02, 1.0],
    );
    blades(it, at(0.08, 0.016, 0.045), 9, (0.035, 0.035), 0.014, LEAF);
    settle(it);
}

/// A bowl of ramen.
pub(crate) fn ramen(it: &mut Solid, color: Color) {
    bowl(it, Vec3::ZERO, (0.11, 0.08), color);
    drum(
        it,
        at(0.0, 0.05, 0.0),
        (0.096, 0.014),
        [0.4, 0.18, 0.05, 1.0],
    );
    for strand in 0..5_u8 {
        ring(
            it,
            at(
                -0.02 + 0.008 * f32::from(strand % 3),
                0.066,
                0.01 * f32::from(strand % 2),
            ),
            Vec3::Y,
            0.02 + 0.011 * f32::from(strand),
            0.0035,
            [0.85, 0.66, 0.3, 1.0],
        );
    }
    for (x, yolk) in [(0.045, 0.02), (0.06, -0.02)] {
        orb(it, at(x, 0.068, yolk), at(0.034, 0.02, 0.026), 9, WHITE);
        orb(it, at(x, 0.075, yolk), at(0.018, 0.01, 0.015), 8, ORANGE);
    }
    for (x, z) in [(-0.04, -0.055), (-0.01, -0.065)] {
        it.turned(
            (at(x, 0.066, z), at(0.1, 1.0, 0.0)),
            &[(0.0, 0.023), (0.007, 0.023)],
            12,
            [0.55, 0.28, 0.2, 1.0],
        );
    }
    turned(it, at(-0.07, 0.085, 0.04), (Vec3::Y, 0.9), |it| {
        it.block(Vec3::ZERO, at(0.05, 0.06, 0.003), [0.02, 0.07, 0.04, 1.0])
    });
    for number in 0..9_u8 {
        let (sin, cos) = (f32::from(number) * 2.4).sin_cos();
        orb(
            it,
            at(sin * 0.03, 0.072, cos * 0.03),
            at(0.009, 0.005, 0.009),
            5,
            GREEN,
        );
    }
    settle(it);
}

/// Filled pasties on a board.
pub(crate) fn empanadas(it: &mut Solid, color: Color) {
    slab(it, at(0.0, 0.008, 0.0), at(0.28, 0.016, 0.2), WOOD);
    let half: Vec<(f32, f32)> = (0..13_u8)
        .map(|step| {
            let (sin, cos) = (f32::from(step) * PI / 12.0).sin_cos();
            (cos * 0.056, sin * 0.05)
        })
        .collect();
    for (x, z, turn) in [
        (-0.07, -0.05, 0.2),
        (0.06, -0.045, -0.2),
        (-0.06, 0.04, 0.5),
        (0.07, 0.045, 0.1),
    ] {
        turned(it, at(x, 0.021, z), (Vec3::Y, turn), |it| {
            fan(it, Vec3::ZERO, &half, 0.01, color);
            orb(
                it,
                at(0.0, 0.008, 0.02),
                at(0.085, 0.036, 0.05),
                11,
                shade(color, 1.1),
            );
            for (edge_x, edge_z) in half.iter().step_by(2) {
                orb(it, at(*edge_x, 0.003, *edge_z), cube(0.012), 5, color);
            }
        });
    }
    settle(it);
}
