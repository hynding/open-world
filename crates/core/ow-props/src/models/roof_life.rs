//! What people have on flat roofs.

use super::bits::{
    BLUE, CONCRETE, CRUST, DARK, EARTH, GREEN, LINEN, ORANGE, PANE, SAND, blades, corners, each,
    gay, turned, two_sided, upright,
};
use super::fits::{boxes, cans, orbs, rods};
use super::parts::VIOLET;
use super::{IRON, STEEL, WHITE, WOOD, at};
use crate::glow::CANDLE_FLAME;
use crate::solid::{Color, Solid, shade};
use ow_math::Vec3;
use std::f32::consts::FRAC_PI_2;

/// Beds of vegetables for a roof.
pub(crate) fn roof_garden_beds(it: &mut Solid, color: Color) {
    for x in [-0.85_f32, 0.85] {
        boxes(it, color, &[[x, 0.0, 0.0, 1.4, 0.42, 0.8]]);
        boxes(it, shade(color, 1.3), &[[x, 0.4, 0.0, 1.5, 0.04, 0.9]]);
        boxes(it, EARTH, &[[x, 0.43, 0.0, 1.34, 0.02, 0.74]]);
        for (a, b, number) in each(5, 3) {
            let foot = at(x + a * 0.26, 0.44, b * 0.24);
            if x < 0.0 {
                it.ball(foot + at(0.0, 0.07, 0.0), at(0.2, 0.17, 0.2), 7, &|way| {
                    shade(GREEN, 1.0 + way.y)
                });
            } else {
                blades(
                    it,
                    foot,
                    5,
                    (0.12, 0.35 + f32::from(number % 3) * 0.1),
                    0.05,
                    shade(GREEN, 1.3),
                );
            }
        }
    }
}

/// Low seats and a table for a roof.
pub(crate) fn roof_lounge(it: &mut Solid, color: Color) {
    for (x, z, turn) in [(0.0_f32, 0.75_f32, 0.0_f32), (-1.15, -0.25, -FRAC_PI_2)] {
        turned(it, at(x, 0.0, z), (Vec3::Y, turn), |it| {
            it.block(at(0.0, 0.14, 0.0), at(1.7, 0.1, 0.8), color);
            for (a, b) in corners(0.78, 0.33) {
                it.block(at(a, 0.05, b), at(0.1, 0.1, 0.1), shade(color, 0.7));
            }
            for side in [-0.41_f32, 0.41] {
                it.bevelled(at(side, 0.28, -0.05), at(0.8, 0.18, 0.7), 0.05, LINEN);
                it.bevelled(at(side, 0.52, 0.3), at(0.78, 0.4, 0.18), 0.05, LINEN);
            }
            it.bevelled(at(0.5, 0.48, 0.1), at(0.36, 0.3, 0.14), 0.05, ORANGE);
        });
    }
    boxes(it, color, &[[0.1, 0.0, -0.35, 0.9, 0.3, 0.6]]);
    boxes(it, shade(color, 1.3), &[[0.1, 0.3, -0.35, 1.0, 0.04, 0.7]]);
    upright(
        it,
        at(0.1, 0.34, -0.35),
        &[(0.0, 0.07), (0.16, 0.07)],
        12,
        PANE,
    );
    cans(it, CANDLE_FLAME, &[[0.1, 0.36, -0.35, 0.02, 0.08]]);
}

/// A cloth stretched over a roof for shade.
pub(crate) fn roof_sun_sail(it: &mut Solid, color: Color) {
    for (x, z, high) in [
        (-1.6_f32, -1.3_f32, 2.5_f32),
        (1.6, -1.3, 2.1),
        (-1.6, 1.3, 2.1),
        (1.6, 1.3, 2.5),
    ] {
        cans(it, CONCRETE, &[[x, 0.0, z, 0.22, 0.18]]);
        cans(it, IRON, &[[x, 0.18, z, 0.035, high - 0.18]]);
    }
    let sail = |u: f32, v: f32| {
        let (x, z) = (u * 2.0 - 1.0, v * 2.0 - 1.0);
        at(
            x * 1.55 * (1.0 - 0.12 * (1.0 - z * z)),
            2.28 + 0.2 * x * z,
            z * 1.25 * (1.0 - 0.12 * (1.0 - x * x)),
        )
    };
    for a in 0..6_u8 {
        for b in 0..6_u8 {
            let (u, v, step) = (f32::from(a) / 6.0, f32::from(b) / 6.0, 1.0 / 6.0);
            two_sided(
                it,
                &[sail(u, v), sail(u + step, v), sail(u + step, v + step)],
                color,
            );
            two_sided(
                it,
                &[sail(u, v), sail(u + step, v + step), sail(u, v + step)],
                color,
            );
        }
    }
}

/// A house for racing pigeons.
pub(crate) fn pigeon_loft(it: &mut Solid, color: Color) {
    boxes(
        it,
        WOOD,
        &[
            [1.0, 0.0, 0.55, 0.1, 0.4, 0.1],
            [-1.0, 0.0, 0.55, 0.1, 0.4, 0.1],
            [1.0, 0.0, -0.55, 0.1, 0.4, 0.1],
            [-1.0, 0.0, -0.55, 0.1, 0.4, 0.1],
        ],
    );
    boxes(it, color, &[[0.0, 0.4, 0.0, 2.2, 1.5, 1.3]]);
    turned(it, at(0.0, 2.02, 0.0), (Vec3::X, -0.15), |it| {
        it.block(Vec3::ZERO, at(2.5, 0.06, 1.7), IRON)
    });
    boxes(it, DARK, &[[-0.45, 0.75, -0.66, 1.0, 0.9, 0.02]]);
    for (x, _, _) in each(9, 1) {
        rods(
            it,
            0.01,
            WOOD,
            &[[x * 0.12 - 0.45, 0.75, -0.68, x * 0.12 - 0.45, 1.65, -0.68]],
        );
    }
    boxes(it, WOOD, &[[-0.45, 0.68, -0.8, 1.1, 0.04, 0.35]]);
    boxes(it, WHITE, &[[0.65, 0.5, -0.66, 0.6, 1.25, 0.03]]);
    for (x, z) in [(-0.7_f32, -0.85_f32), (-0.3, -0.8)] {
        orbs(it, STEEL, &[[x, 0.79, z, 0.1, 0.11, 0.2]]);
        orbs(
            it,
            shade(STEEL, 1.2),
            &[[x, 0.87, z - 0.08, 0.06, 0.07, 0.07]],
        );
        orbs(it, VIOLET, &[[x, 0.84, z - 0.06, 0.07, 0.05, 0.06]]);
    }
}

/// A wooden deck with mats.
pub(crate) fn roof_yoga_deck(it: &mut Solid, color: Color) {
    for (x, _, number) in each(16, 1) {
        boxes(
            it,
            shade(color, 0.85 + f32::from(number * 5 % 4) * 0.08),
            &[[x * 0.19, 0.0, 0.0, 0.18, 0.1, 2.4]],
        );
    }
    for (x, tone) in [
        (-0.95_f32, VIOLET),
        (0.0, shade(BLUE, 1.5)),
        (0.95, shade(GREEN, 1.5)),
    ] {
        boxes(it, tone, &[[x, 0.1, -0.05, 0.62, 0.015, 1.75]]);
    }
    it.turned(
        (at(0.67, 0.18, 0.95), Vec3::X),
        &[(0.0, 0.07), (0.6, 0.07)],
        12,
        ORANGE,
    );
    cans(it, CONCRETE, &[[-1.3, 0.1, 0.95, 0.17, 0.35]]);
    blades(it, at(-1.3, 0.45, 0.95), 16, (0.3, 0.7), 0.05, GREEN);
}

/// A small bar with a straw roof.
pub(crate) fn roof_bar_hut(it: &mut Solid, color: Color) {
    boxes(it, color, &[[0.0, 0.0, -0.5, 1.9, 1.0, 0.3]]);
    boxes(it, shade(color, 1.4), &[[0.0, 1.0, -0.55, 2.1, 0.05, 0.5]]);
    for (x, _, _) in each(10, 1) {
        cans(it, shade(SAND, 1.1), &[[x * 0.19, 0.05, -0.66, 0.035, 0.9]]);
    }
    boxes(
        it,
        shade(color, 0.7),
        &[
            [0.95, 0.0, 0.55, 0.09, 2.2, 0.09],
            [-0.95, 0.0, 0.55, 0.09, 2.2, 0.09],
            [0.95, 0.0, -0.55, 0.09, 2.2, 0.09],
            [-0.95, 0.0, -0.55, 0.09, 2.2, 0.09],
        ],
    );
    for level in 0..4_u8 {
        let wide = 1.55 - f32::from(level) * 0.36;
        upright(
            it,
            at(0.0, 2.05 + f32::from(level) * 0.22, 0.0),
            &[(0.0, wide), (0.3, wide - 0.42)],
            4,
            shade(SAND, 0.9 + f32::from(level % 2) * 0.3),
        );
    }
    for (x, _, _) in each(3, 1) {
        cans(it, IRON, &[[x * 0.6, 0.0, -1.05, 0.16, 0.02]]);
        cans(it, IRON, &[[x * 0.6, 0.02, -1.05, 0.025, 0.7]]);
        cans(it, CRUST, &[[x * 0.6, 0.7, -1.05, 0.17, 0.05]]);
    }
    for (x, _, number) in each(7, 1) {
        upright(
            it,
            at(x * 0.2, 1.05, -0.4),
            &[(0.0, 0.035), (0.17, 0.035), (0.21, 0.013), (0.28, 0.013)],
            8,
            gay(number),
        );
    }
}

/// Washing on lines over a roof.
pub(crate) fn roof_washing(it: &mut Solid, color: Color) {
    for x in [-1.5_f32, 1.5] {
        cans(it, CONCRETE, &[[x, 0.0, 0.0, 0.2, 0.15]]);
        cans(it, color, &[[x, 0.15, 0.0, 0.03, 1.85]]);
        boxes(it, color, &[[x, 1.95, 0.0, 0.04, 0.04, 1.0]]);
    }
    for z in [-0.45_f32, 0.0, 0.45] {
        rods(it, 0.004, WHITE, &[[-1.5, 1.98, z, 1.5, 1.98, z]]);
    }
    for (x, _, number) in each(5, 1) {
        let (x, wide, long) = (
            x * 0.55,
            0.36 + f32::from(number % 3) * 0.06,
            0.6 + f32::from(number % 2) * 0.35,
        );
        two_sided(
            it,
            &[
                at(x - wide * 0.5, 1.98, -0.45),
                at(x + wide * 0.5, 1.98, -0.45),
                at(x + wide * 0.5, 1.98 - long, -0.43),
                at(x - wide * 0.5, 1.98 - long, -0.43),
            ],
            shade(gay(number), 1.2),
        );
    }
    for (x, tone) in [(-0.7_f32, WHITE), (0.6, shade(BLUE, 2.5))] {
        two_sided(
            it,
            &[
                at(x - 0.55, 1.98, 0.45),
                at(x + 0.55, 1.98, 0.45),
                at(x + 0.55, 0.7, 0.47),
                at(x - 0.55, 0.7, 0.47),
            ],
            tone,
        );
    }
}

/// Three bee hives on a roof.
pub(crate) fn roof_beehives(it: &mut Solid, color: Color) {
    for (x, tone, count) in [
        (-0.75_f32, color, 3_u8),
        (0.0, color, 2),
        (0.75, shade(BLUE, 2.5), 3),
    ] {
        boxes(
            it,
            WOOD,
            &[
                [x, 0.0, 0.15, 0.5, 0.2, 0.08],
                [x, 0.0, -0.15, 0.5, 0.2, 0.08],
            ],
        );
        for level in 0..count {
            boxes(
                it,
                shade(tone, 1.0 - f32::from(level) * 0.06),
                &[[x, 0.2 + f32::from(level) * 0.26, 0.0, 0.48, 0.25, 0.42]],
            );
            boxes(
                it,
                DARK,
                &[[x, 0.33 + f32::from(level) * 0.26, -0.212, 0.12, 0.025, 0.01]],
            );
        }
        boxes(
            it,
            STEEL,
            &[[x, 0.2 + f32::from(count) * 0.26, 0.0, 0.54, 0.05, 0.48]],
        );
        boxes(it, DARK, &[[x, 0.21, -0.215, 0.34, 0.02, 0.01]]);
    }
}
