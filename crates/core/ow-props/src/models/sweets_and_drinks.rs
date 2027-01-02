//! Breakfast, sweets and drinks.

use super::bits::{
    COCOA, CREAM, CRUST, GREEN, LEAF, ORANGE, PANE, RED, YELLOW, cube, dish, drum, each, gay, knob,
    label, orb, petal_flat, ring, settle, slab, stone_as, turned, turns, upright,
};
use super::{WHITE, WOOD, at};
use crate::glow::CANDLE_FLAME;
use crate::solid::{Color, Solid, round, shade};
use ow_math::Vec3;

/// Waffles with fruit.
pub(crate) fn waffles(it: &mut Solid, color: Color) {
    dish(it, Vec3::ZERO, 0.14, WHITE);
    for (lift, turn) in [(0.026_f32, 0.0_f32), (0.05, 0.5)] {
        turned(it, at(0.0, lift, 0.0), (Vec3::Y, turn), |it| {
            it.bevelled(Vec3::ZERO, at(0.16, 0.014, 0.16), 0.004, shade(color, 0.8));
            for (x, _, _) in each(6, 1) {
                it.block(at(x * 0.03, 0.009, 0.0), at(0.008, 0.008, 0.158), color);
                it.block(at(0.0, 0.009, x * 0.03), at(0.158, 0.008, 0.008), color);
            }
        });
    }
    orb(it, at(0.0, 0.075, 0.0), at(0.06, 0.045, 0.06), 10, WHITE);
    for (sin, cos, number) in turns(6) {
        orb(
            it,
            at(sin * 0.05, 0.072, cos * 0.05),
            cube(0.022),
            7,
            if number % 2 == 0 {
                RED
            } else {
                [0.05, 0.06, 0.25, 1.0]
            },
        );
    }
    settle(it);
}

/// A bagel with cream cheese.
pub(crate) fn bagel(it: &mut Solid, color: Color) {
    dish(it, Vec3::ZERO, 0.1, WHITE);
    it.hoop(
        &round(at(0.0, 0.026, 0.0), Vec3::Y, (0.036, 0.036), 18),
        0.02,
        9,
        color,
    );
    it.hoop(
        &round(at(0.0, 0.041, 0.0), Vec3::Y, (0.037, 0.037), 18),
        0.0165,
        8,
        WHITE,
    );
    it.hoop(
        &round(at(0.004, 0.052, 0.0), Vec3::Y, (0.036, 0.036), 18),
        0.02,
        9,
        shade(color, 1.1),
    );
    for number in 0..22_u8 {
        let (sin, cos) = (f32::from(number) * 2.4).sin_cos();
        let out = 0.03 + 0.003 * f32::from(number % 5);
        orb(
            it,
            at(0.004 + sin * out, 0.0715, cos * out),
            at(0.005, 0.003, 0.004),
            4,
            CREAM,
        );
    }
    settle(it);
}

/// A birthday cake with candles.
pub(crate) fn birthday_cake(it: &mut Solid, color: Color) {
    dish(it, Vec3::ZERO, 0.19, WHITE);
    drum(it, at(0.0, 0.015, 0.0), (0.15, 0.09), color);
    drum(it, at(0.0, 0.105, 0.0), (0.1, 0.07), WHITE);
    for (sin, cos, number) in turns(18) {
        orb(it, at(sin * 0.15, 0.022, cos * 0.15), cube(0.026), 6, WHITE);
        orb(it, at(sin * 0.1, 0.108, cos * 0.1), cube(0.02), 6, color);
        if number % 2 == 0 {
            orb(
                it,
                at(sin * 0.135, 0.107, cos * 0.135),
                cube(0.014),
                5,
                gay(number / 2),
            );
        }
    }
    for (sin, cos, number) in turns(7) {
        let foot = at(sin * 0.07, 0.174, cos * 0.07);
        it.bar(foot, foot + Vec3::Y * 0.05, 0.004, 6, gay(number));
        it.turned(
            (foot + Vec3::Y * 0.052, Vec3::Y),
            &[(0.0, 0.002), (0.005, 0.0045), (0.018, 0.0005)],
            6,
            CANDLE_FLAME,
        );
    }
    settle(it);
}

/// A gingerbread house.
pub(crate) fn gingerbread_house(it: &mut Solid, color: Color) {
    slab(it, at(0.0, 0.008, 0.0), at(0.3, 0.016, 0.28), WHITE);
    it.block(at(0.0, 0.07, 0.0), at(0.17, 0.11, 0.18), color);
    for z in [-0.09, 0.09] {
        it.plate(
            at(0.0, 0.124, z * 0.98),
            &[(-0.085, 0.0), (0.085, 0.0), (0.0, 0.075)],
            0.006,
            (color, color),
        );
    }
    for side in [-1.0_f32, 1.0] {
        turned(
            it,
            at(side * 0.055, 0.155, 0.0),
            (Vec3::Z, -side * 0.72),
            |it| {
                slab(it, Vec3::ZERO, at(0.145, 0.012, 0.22), shade(color, 1.2));
                for (x, z, number) in each(3, 4) {
                    orb(
                        it,
                        at(x * 0.042, 0.009, z * 0.05),
                        at(0.022, 0.012, 0.022),
                        6,
                        gay(number),
                    );
                }
            },
        );
        for z in [-0.1, -0.06, -0.02, 0.02, 0.06, 0.1] {
            orb(
                it,
                at(side * 0.112, 0.108, z),
                at(0.018, 0.022, 0.03),
                6,
                WHITE,
            );
        }
        label(it, (side * 0.053, 0.085), -0.0915, (0.032, 0.034), YELLOW);
    }
    label(it, (0.0, 0.05), -0.0915, (0.04, 0.07), COCOA);
    knob(it, (0.012, 0.05), -0.093, 0.004, WHITE);
    for (_, z, number) in each(1, 9) {
        orb(
            it,
            at(0.0, 0.208, z * 0.025),
            at(0.03, 0.015, 0.02),
            6,
            if number % 2 == 0 { RED } else { WHITE },
        );
    }
    for x in [-0.115, 0.115] {
        it.turned(
            (at(x, 0.016, -0.1), Vec3::Y),
            &[(0.0, 0.026), (0.08, 0.002)],
            8,
            GREEN,
        );
    }
    settle(it);
}

/// An ice-cream sundae.
pub(crate) fn sundae(it: &mut Solid, color: Color) {
    upright(
        it,
        Vec3::ZERO,
        &[
            (0.0, 0.04),
            (0.008, 0.038),
            (0.016, 0.01),
            (0.04, 0.01),
            (0.06, 0.03),
            (0.15, 0.05),
            (0.15, 0.046),
            (0.13, 0.042),
        ],
        16,
        PANE,
    );
    for (x, z, tone) in [
        (-0.02, -0.015, color),
        (0.022, -0.01, CREAM),
        (0.0, 0.022, COCOA),
    ] {
        orb(it, at(x, 0.155, z), cube(0.055), 11, tone);
    }
    orb(it, at(0.0, 0.19, 0.0), at(0.05, 0.04, 0.05), 9, WHITE);
    orb(it, at(0.0, 0.217, 0.0), cube(0.02), 8, RED);
    it.bar(at(0.0, 0.224, 0.0), at(0.008, 0.25, 0.0), 0.0015, 4, LEAF);
    it.turned(
        (at(0.03, 0.15, 0.02), at(0.25, 1.0, 0.2)),
        &[(0.0, 0.007), (0.11, 0.007)],
        8,
        CRUST,
    );
    for (sin, cos, number) in turns(8) {
        orb(
            it,
            at(sin * 0.022, 0.197, cos * 0.022),
            cube(0.006),
            4,
            gay(number),
        );
    }
    settle(it);
}

/// A smoothie with a straw.
pub(crate) fn smoothie(it: &mut Solid, color: Color) {
    upright(
        it,
        Vec3::ZERO,
        &[(0.0, 0.03), (0.004, 0.032), (0.14, 0.041)],
        16,
        color,
    );
    upright(
        it,
        at(0.0, 0.14, 0.0),
        &[(0.0, 0.042), (0.02, 0.043), (0.02, 0.04), (0.004, 0.039)],
        16,
        PANE,
    );
    drum(it, at(0.0, 0.138, 0.0), (0.039, 0.01), shade(color, 1.4));
    it.pipe(
        &[
            at(0.01, 0.1, 0.0),
            at(0.02, 0.19, 0.01),
            at(0.035, 0.215, 0.012),
        ],
        0.004,
        7,
        GREEN,
    );
    it.turned(
        (at(-0.043, 0.155, 0.0), Vec3::Z),
        &[(-0.003, 0.025), (0.003, 0.025)],
        12,
        ORANGE,
    );
    for (x, z) in [(-0.01, -0.01), (0.005, -0.02), (-0.018, 0.012)] {
        orb(it, at(x, 0.152, z), cube(0.016), 7, [0.06, 0.05, 0.25, 1.0]);
    }
    settle(it);
}

/// A bubble tea.
pub(crate) fn bubble_tea(it: &mut Solid, color: Color) {
    upright(it, Vec3::ZERO, &[(0.0, 0.03), (0.13, 0.043)], 16, color);
    upright(
        it,
        at(0.0, 0.13, 0.0),
        &[(0.0, 0.044), (0.016, 0.0455), (0.02, 0.043)],
        16,
        WHITE,
    );
    for row in 0..3_u8 {
        for (sin, cos, number) in turns(12) {
            let r = 0.0305 + 0.0012 * f32::from(row);
            let turn = 0.26 * f32::from(row % 2);
            if (number + row) % 5 != 4 {
                orb(
                    it,
                    at(
                        (sin * turn.cos() + cos * turn.sin()) * r,
                        0.01 + 0.0125 * f32::from(row),
                        (cos * turn.cos() - sin * turn.sin()) * r,
                    ),
                    cube(0.011),
                    6,
                    COCOA,
                );
            }
        }
    }
    it.bar(
        at(-0.005, 0.1, 0.0),
        at(0.014, 0.215, 0.0),
        0.0065,
        9,
        [0.1, 0.4, 0.45, 1.0],
    );
    label(it, (0.0, 0.085), -0.0395, (0.03, 0.03), WHITE);
    settle(it);
}

/// A drink in a coconut.
pub(crate) fn coconut_drink(it: &mut Solid, color: Color) {
    stone_as(
        it,
        at(0.0, 0.065, 0.0),
        at(0.145, 0.13, 0.145),
        (2, 14, 0.05),
        color,
    );
    it.turned(
        (at(0.0, 0.112, 0.0), Vec3::Y),
        &[(0.0, 0.055), (0.014, 0.045), (0.014, 0.036), (0.004, 0.034)],
        16,
        WHITE,
    );
    drum(
        it,
        at(0.0, 0.112, 0.0),
        (0.035, 0.008),
        [0.6, 0.66, 0.62, 1.0],
    );
    it.pipe(
        &[
            at(0.01, 0.1, 0.0),
            at(0.02, 0.19, 0.0),
            at(0.045, 0.215, 0.0),
        ],
        0.004,
        7,
        RED,
    );
    it.bar(
        at(-0.02, 0.115, 0.01),
        at(-0.05, 0.215, 0.02),
        0.0015,
        4,
        WOOD,
    );
    it.turned(
        (at(-0.041, 0.187, 0.017), at(-0.3, 1.0, 0.1)),
        &[(0.0, 0.042), (0.002, 0.042), (0.022, 0.003)],
        12,
        [0.75, 0.25, 0.4, 1.0],
    );
    for (sin, cos, _) in turns(5) {
        petal_flat(
            it,
            at(0.045, 0.13, -0.03),
            at(0.045 + sin * 0.025, 0.136, -0.03 + cos * 0.025),
            0.018,
            YELLOW,
        );
    }
    settle(it);
}

/// A basket of pastries.
pub(crate) fn pastry_basket(it: &mut Solid, color: Color) {
    upright(
        it,
        Vec3::ZERO,
        &[
            (0.0, 0.11),
            (0.06, 0.15),
            (0.066, 0.152),
            (0.066, 0.142),
            (0.015, 0.105),
        ],
        20,
        color,
    );
    for y in [0.015, 0.032, 0.049] {
        ring(
            it,
            at(0.0, y, 0.0),
            Vec3::Y,
            0.113 + y * 0.66,
            0.004,
            shade(color, 0.65),
        );
    }
    for (x, z, turn) in [
        (-0.05, -0.04, 0.3_f32),
        (0.055, -0.035, 1.6),
        (0.0, 0.055, 2.7),
        (0.005, 0.0, 0.9),
    ] {
        let lift = if z == 0.0 { 0.1 } else { 0.065 };
        turned(it, at(x, lift, z), (Vec3::Y, turn), |it| {
            for (bump, _, number) in each(5, 1) {
                let size = 0.046 - 0.008 * bump.abs();
                orb(
                    it,
                    at(bump * 0.022, 0.0, bump * bump * 0.006),
                    at(0.032, size, size),
                    8,
                    shade(CRUST, 0.95 + 0.12 * f32::from(number % 2)),
                );
            }
        });
    }
    it.pipe(
        &[
            at(-0.148, 0.06, 0.0),
            at(-0.12, 0.17, 0.0),
            at(0.0, 0.23, 0.0),
            at(0.12, 0.17, 0.0),
            at(0.148, 0.06, 0.0),
        ],
        0.007,
        7,
        color,
    );
    settle(it);
}
