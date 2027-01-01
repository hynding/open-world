//! Small things of the shore and what is built of sand.

use super::bits::{
    CONCRETE, CREAM, ORANGE, PANE, SAND, YELLOW, blades, limb, orb, petal_flat, ring, settle,
    stone_as, thick_leaf, turned, turns, upright,
};
use super::{WHITE, at};
use crate::solid::{Color, Solid, shade};
use ow_math::Vec3;

/// A sand dollar.
pub(crate) fn sand_dollar(it: &mut Solid, color: Color) {
    upright(
        it,
        Vec3::ZERO,
        &[(0.0, 0.032), (0.004, 0.04), (0.009, 0.03), (0.012, 0.004)],
        22,
        color,
    );
    for (sin, cos, _) in turns(5) {
        turned(
            it,
            at(sin * 0.016, 0.0115, cos * 0.016),
            (Vec3::Y, 0.0),
            |it| {
                let side = at(cos * 0.004, 0.0, -sin * 0.004);
                let out = at(sin * 0.012, -0.0005, cos * 0.012);
                it.face(&[out * -1.0, side, out, side * -1.0], shade(color, 0.6));
                it.face(&[out * -1.0, side * -1.0, out, side], shade(color, 0.6));
            },
        );
    }
}

/// A sea urchin.
pub(crate) fn sea_urchin(it: &mut Solid, color: Color) {
    orb(it, at(0.0, 0.03, 0.0), at(0.08, 0.055, 0.08), 12, color);
    for number in 0..60_u8 {
        let up = 1.0 - 1.25 * (f32::from(number) + 0.5) / 60.0;
        let out = (1.0 - up * up).sqrt();
        let (sin, cos) = (f32::from(number) * 2.4).sin_cos();
        let way = at(sin * out, up, cos * out);
        it.turned(
            (
                at(0.0, 0.03, 0.0) + way.mul_elements(at(0.036, 0.024, 0.036)),
                way,
            ),
            &[(0.0, 0.0022), (0.045, 0.0004)],
            4,
            shade(color, 1.2),
        );
    }
    settle(it);
}

/// The shell of a crab.
pub(crate) fn crab_shell(it: &mut Solid, color: Color) {
    orb(it, at(0.0, 0.025, 0.0), at(0.15, 0.05, 0.1), 14, color);
    for side in [-1.0_f32, 1.0] {
        it.turned(
            (at(side * 0.066, 0.025, -0.01), at(side, 0.0, -0.15)),
            &[(0.0, 0.01), (0.03, 0.001)],
            6,
            color,
        );
        for (x, z) in [(0.02, -0.049), (0.035, -0.044), (0.05, -0.035)] {
            it.turned(
                (at(side * x, 0.026, z), at(side * 0.3, 0.1, -1.0)),
                &[(0.0, 0.006), (0.014, 0.001)],
                5,
                CREAM,
            );
        }
        orb(
            it,
            at(side * 0.03, 0.045, 0.012),
            at(0.02, 0.01, 0.03),
            7,
            shade(color, 1.3),
        );
        limb(
            it,
            [
                at(side * 0.07, 0.014, -0.06),
                at(side * 0.1, 0.016, -0.1),
                at(side * 0.07, 0.014, -0.125),
            ],
            (0.008, 0.01, 0.004),
            shade(color, 1.15),
        );
    }
    settle(it);
}

/// A jellyfish on the sand.
pub(crate) fn stranded_jellyfish(it: &mut Solid, color: Color) {
    upright(
        it,
        Vec3::ZERO,
        &[
            (0.0, 0.15),
            (0.015, 0.155),
            (0.045, 0.12),
            (0.065, 0.06),
            (0.07, 0.01),
        ],
        20,
        color,
    );
    for (sin, cos, _) in turns(4) {
        ring(
            it,
            at(sin * 0.045, 0.064, cos * 0.045),
            Vec3::Y,
            0.026,
            0.005,
            [0.75, 0.4, 0.6, 1.0],
        );
    }
    for (sin, cos, number) in turns(12) {
        let long = 0.24 + 0.04 * f32::from(number % 4);
        it.pipe(
            &[
                at(sin * 0.14, 0.008, cos * 0.14),
                at(
                    sin * long * 0.8 + cos * 0.02,
                    0.006,
                    cos * long * 0.8 - sin * 0.02,
                ),
                at(sin * long, 0.005, cos * long),
            ],
            0.005,
            4,
            shade(color, 1.2),
        );
    }
    settle(it);
}

/// A branch of coral.
pub(crate) fn coral_branch(it: &mut Solid, color: Color) {
    stone_as(
        it,
        at(0.0, 0.02, 0.0),
        at(0.14, 0.06, 0.11),
        (2, 8, 0.2),
        CONCRETE,
    );
    for (sin, cos, number) in turns(7) {
        let high = 0.15 + 0.02 * f32::from(number % 3);
        let bend = at(sin * 0.045, high * 0.5, cos * 0.03);
        let tip = at(sin * 0.1, high, cos * 0.06);
        limb(
            it,
            [at(sin * 0.015, 0.03, cos * 0.015), bend, tip],
            (0.014, 0.011, 0.008),
            color,
        );
        for side in [-1.0_f32, 1.0] {
            it.turned(
                (
                    bend,
                    at(sin + side * cos * 0.9, 1.0, cos - side * sin * 0.9),
                ),
                &[(0.0, 0.009), (0.05, 0.007), (0.056, 0.003)],
                7,
                shade(color, 1.1),
            );
        }
    }
    settle(it);
}

/// A rock with mussels and anemones.
pub(crate) fn tide_pool_rock(it: &mut Solid, color: Color) {
    stone_as(
        it,
        at(0.0, 0.25, 0.0),
        at(1.5, 0.62, 1.2),
        (7, 12, 0.18),
        color,
    );
    for number in 0..26_u8 {
        let (sin, cos) = (f32::from(number) * 2.4).sin_cos();
        let out = 0.08 * f32::from(number).sqrt();
        turned(
            it,
            at(-0.25 + sin * out, 0.5 - out * out * 0.6, 0.1 + cos * out),
            (at(0.3, 1.0, 0.2), f32::from(number)),
            |it| {
                orb(
                    it,
                    Vec3::ZERO,
                    at(0.045, 0.06, 0.1),
                    6,
                    [0.03, 0.04, 0.08, 1.0],
                )
            },
        );
    }
    for (x, y, z, tone) in [
        (0.35, 0.44, -0.2, [0.15, 0.45, 0.25, 1.0]),
        (0.48, 0.38, 0.1, [0.6, 0.25, 0.35, 1.0]),
        (0.15, 0.46, -0.38, [0.15, 0.45, 0.25, 1.0]),
    ] {
        upright(
            it,
            at(x, y, z),
            &[(0.0, 0.05), (0.06, 0.06)],
            9,
            shade(tone, 0.7),
        );
        for (sin, cos, _) in turns(10) {
            it.turned(
                (
                    at(x + sin * 0.04, y + 0.055, z + cos * 0.04),
                    at(sin, 0.9, cos),
                ),
                &[(0.0, 0.012), (0.06, 0.003)],
                5,
                tone,
            );
        }
    }
    turned(it, at(0.1, 0.5, 0.3), (Vec3::Y, 0.4), |it| {
        for (sin, cos, _) in turns(5) {
            it.turned(
                (at(0.0, 0.0, 0.0), at(sin, -0.15, cos)),
                &[(0.0, 0.035), (0.13, 0.008)],
                6,
                ORANGE,
            );
        }
    });
    settle(it);
}

/// Grass on a small dune.
pub(crate) fn dune_grass(it: &mut Solid, color: Color) {
    orb(it, Vec3::ZERO, at(1.4, 0.4, 1.1), 14, SAND);
    for (x, z, count) in [
        (0.0, 0.0, 26),
        (-0.32, 0.12, 18),
        (0.3, -0.1, 18),
        (0.08, 0.28, 14),
    ] {
        blades(it, at(x, 0.12, z), count, (0.34, 0.85), 0.03, color);
    }
    let (low, _) = it.bounds();
    it.positions
        .iter_mut()
        .for_each(|place| place[1] = place[1].max(0.0_f32.max(low.y)));
    settle(it);
}

/// Ice plant in flower.
pub(crate) fn ice_plant(it: &mut Solid, color: Color) {
    for number in 0..60_u8 {
        let (sin, cos) = (f32::from(number) * 2.4).sin_cos();
        let out = 0.075 * f32::from(number).sqrt();
        let foot = at(sin * out, 0.0, cos * out);
        for way in 0..2_u8 {
            let (s, c) = (f32::from(number) + f32::from(way) * 2.3).sin_cos();
            thick_leaf(
                it,
                foot,
                foot + at(s * 0.1, 0.1, c * 0.1),
                0.045,
                shade([0.14, 0.26, 0.09, 1.0], 0.8 + 0.1 * f32::from(number % 4)),
            );
        }
        if number % 7 == 0 {
            let top = foot + Vec3::Y * 0.12;
            for (s, c, _) in turns(8) {
                petal_flat(it, top, top + at(s * 0.055, 0.012, c * 0.055), 0.022, color);
            }
            orb(it, top + Vec3::Y * 0.006, at(0.03, 0.018, 0.03), 6, YELLOW);
        }
    }
    settle(it);
}

/// Pieces of sea glass.
pub(crate) fn sea_glass(it: &mut Solid, color: Color) {
    for (number, (x, z)) in [
        (0.0, 0.0),
        (0.05, 0.02),
        (-0.04, 0.035),
        (0.02, -0.05),
        (-0.055, -0.02),
        (0.07, -0.035),
    ]
    .into_iter()
    .enumerate()
    {
        let tone = [
            color,
            [0.12, 0.3, 0.6, 1.0],
            WHITE,
            [0.4, 0.2, 0.06, 1.0],
            color,
            PANE,
        ][number];
        turned(it, at(x, 0.007, z), (Vec3::Y, number as f32), |it| {
            stone_as(
                it,
                Vec3::ZERO,
                at(0.04, 0.016, 0.03),
                (number as u8, 8, 0.2),
                tone,
            )
        });
    }
    settle(it);
}
