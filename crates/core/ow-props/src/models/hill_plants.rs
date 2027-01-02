//! Wild plants of dry hills.

use super::bits::{
    CREAM, CRUST, EARTH, LEAF, SPRAY, at_each, blades, cut_at_ground, leaf, settle, turns, upright,
};
use super::fits::{beads, boxes, cans, orbs, rods};
use super::parts::{BARK, SAGE, VIOLET, boughs, crown, dotted, leafy, strewn};
use super::{IRON, WOOD, at};
use crate::solid::{Color, Solid, shade};
use ow_math::Vec3;
use std::f32::consts::TAU;

/// Tall yellow mustard in flower.
pub(crate) fn wild_mustard(it: &mut Solid, color: Color) {
    for number in 0..14_u8 {
        let (a, b) = strewn(number);
        let (x, z, high) = ((a - 0.5) * 1.1, (b - 0.5) * 1.1, 0.9 + a * 0.6);
        rods(
            it,
            0.008,
            shade(LEAF, 1.8),
            &[[x, 0.0, z, x * 1.3, high, z * 1.3]],
        );
        for (sin, cos, twig) in turns(4) {
            let y = high - f32::from(twig) * 0.1;
            rods(
                it,
                0.005,
                shade(LEAF, 1.8),
                &[[
                    x * 1.25,
                    y - 0.2,
                    z * 1.25,
                    x * 1.3 + sin * 0.12,
                    y,
                    z * 1.3 + cos * 0.12,
                ]],
            );
            beads(
                it,
                if twig % 2 == 0 {
                    color
                } else {
                    shade(color, 1.15)
                },
                &[[
                    x * 1.3 + sin * 0.12,
                    y + 0.02,
                    z * 1.3 + cos * 0.12,
                    0.09,
                    0.07,
                    0.09,
                ]],
            );
        }
    }
    blades(it, Vec3::ZERO, 22, (0.6, 0.4), 0.05, LEAF);
    settle(it);
}

/// Blue lupins in a patch.
pub(crate) fn blue_lupins(it: &mut Solid, color: Color) {
    for number in 0..15_u8 {
        let (a, b) = strewn(number);
        let (x, z, high) = ((a - 0.5) * 1.2, (b - 0.5) * 1.1, 0.35 + b * 0.25);
        rods(it, 0.007, shade(LEAF, 1.4), &[[x, 0.0, z, x, high, z]]);
        upright(
            it,
            at(x, high - 0.08, z),
            &[(0.0, 0.03), (0.05, 0.06), (0.2, 0.045), (0.3, 0.012)],
            7,
            if number % 4 == 0 { VIOLET } else { color },
        );
        for (sin, cos, _) in turns(4) {
            leaf(
                it,
                at(x, high * 0.35, z),
                at(x + sin * 0.16, high * 0.5, z + cos * 0.16),
                0.05,
                SAGE,
            );
        }
    }
    settle(it);
}

/// A bush of orange monkey flowers.
pub(crate) fn sticky_monkey_flowers(it: &mut Solid, color: Color) {
    crown(
        it,
        at(0.0, 0.42, 0.0),
        at(1.0, 0.75, 0.95),
        7,
        shade(LEAF, 1.1),
    );
    leafy(
        it,
        at(0.0, 0.44, 0.0),
        at(1.05, 0.8, 1.0),
        60,
        (0.1, shade(LEAF, 1.5)),
    );
    dotted(
        it,
        at(0.0, 0.46, 0.0),
        at(1.1, 0.84, 1.05),
        44,
        (0.07, color),
    );
    cut_at_ground(it);
    settle(it);
}

/// A toyon bush heavy with red berries.
pub(crate) fn toyon_with_berries(it: &mut Solid, color: Color) {
    boughs(it, (0.3, 1.2, 0.5), 5, 0.06, BARK);
    crown(it, at(0.0, 1.35, 0.0), at(1.7, 1.4, 1.6), 9, LEAF);
    leafy(
        it,
        at(0.0, 1.36, 0.0),
        at(1.75, 1.45, 1.65),
        70,
        (0.14, shade(LEAF, 1.5)),
    );
    for (way, piece) in at_each(16) {
        if way.y > -0.3 {
            for bead in 0..4_u8 {
                let (a, b) = strewn(piece * 4 + bead);
                beads(
                    it,
                    color,
                    &[[
                        way.x * 0.86 + (a - 0.5) * 0.16,
                        1.36 + way.y * 0.72 + (b - 0.5) * 0.1,
                        way.z * 0.8 + (b - 0.5) * 0.16,
                        0.07,
                        0.07,
                        0.07,
                    ]],
                );
            }
        }
    }
}

/// Buckwheat with round heads of dry flowers.
pub(crate) fn wild_buckwheat(it: &mut Solid, color: Color) {
    for (way, piece) in at_each(26) {
        if way.y > 0.05 {
            rods(
                it,
                0.007,
                shade(CRUST, 0.8),
                &[[0.0, 0.1, 0.0, way.x * 0.6, 0.2 + way.y * 0.55, way.z * 0.6]],
            );
            orbs(
                it,
                if piece % 3 == 0 { CRUST } else { color },
                &[[
                    way.x * 0.6,
                    0.22 + way.y * 0.55,
                    way.z * 0.6,
                    0.16,
                    0.08,
                    0.16,
                ]],
            );
        }
    }
    crown(it, at(0.0, 0.2, 0.0), at(0.9, 0.38, 0.9), 6, SAGE);
    cut_at_ground(it);
    settle(it);
}

/// A grey green bush of the dry hills.
pub(crate) fn coyote_brush(it: &mut Solid, color: Color) {
    crown(it, at(0.0, 0.62, 0.0), at(1.7, 1.15, 1.5), 10, color);
    leafy(
        it,
        at(0.0, 0.62, 0.0),
        at(1.75, 1.2, 1.55),
        80,
        (0.1, shade(color, 1.35)),
    );
    dotted(
        it,
        at(0.0, 0.66, 0.0),
        at(1.78, 1.2, 1.6),
        30,
        (0.05, CREAM),
    );
    for (sin, cos, _) in turns(5) {
        rods(
            it,
            0.02,
            BARK,
            &[[0.0, 0.0, 0.0, sin * 0.5, 0.5, cos * 0.45]],
        );
    }
    cut_at_ground(it);
    settle(it);
}

/// Tall golden grass of summer.
pub(crate) fn tall_dry_grass(it: &mut Solid, color: Color) {
    for number in 0..9_u8 {
        let (a, b) = strewn(number);
        blades(
            it,
            at((a - 0.5) * 1.2, 0.0, (b - 0.5) * 1.2),
            11,
            (0.28, 0.6 + a * 0.35),
            0.03,
            shade(color, 0.8 + b * 0.4),
        );
    }
    for number in 0..20_u8 {
        let (a, b) = strewn(number + 30);
        let (x, z) = ((a - 0.5) * 1.4, (b - 0.5) * 1.4);
        rods(
            it,
            0.004,
            color,
            &[[x, 0.0, z, x * 1.1, 0.85 + a * 0.2, z * 1.1]],
        );
        beads(
            it,
            shade(color, 1.2),
            &[[x * 1.12, 0.9 + a * 0.2, z * 1.12, 0.04, 0.16, 0.04]],
        );
    }
    settle(it);
}

/// A vine with spiny fruit that climbs a dead bush.
pub(crate) fn wild_cucumber_vine(it: &mut Solid, color: Color) {
    for number in 0..14_u8 {
        let (a, b) = strewn(number);
        rods(
            it,
            0.014,
            shade(BARK, 1.6),
            &[[
                0.0,
                0.0,
                0.0,
                (a - 0.5) * 1.5,
                0.7 + b * 0.5,
                (b - 0.5) * 1.4,
            ]],
        );
    }
    for number in 0..34_u8 {
        let (a, b) = strewn(number + 9);
        let (sin, cos) = (a * TAU).sin_cos();
        let far = 0.3 + b * 0.5;
        let y = 0.2 + (1.0 - b) * 0.75;
        leaf(
            it,
            at(sin * far, y, cos * far),
            at(sin * (far + 0.18), y + 0.02, cos * (far + 0.18)),
            0.2,
            if number % 3 == 0 {
                shade(color, 1.3)
            } else {
                color
            },
        );
    }
    for (sin, cos, number) in turns(5) {
        let y = 0.3 + f32::from(number) * 0.09;
        orbs(
            it,
            shade(SAGE, 1.7),
            &[[sin * 0.62, y, cos * 0.6, 0.13, 0.16, 0.13]],
        );
        for (way, _) in at_each(6) {
            rods(
                it,
                0.004,
                shade(SAGE, 1.7),
                &[[
                    sin * 0.62,
                    y,
                    cos * 0.6,
                    sin * 0.62 + way.x * 0.11,
                    y + way.y * 0.12,
                    cos * 0.6 + way.z * 0.11,
                ]],
            );
        }
    }
    cut_at_ground(it);
    settle(it);
}

/// A young oak in a guard tube.
pub(crate) fn oak_seedling_in_a_tube(it: &mut Solid, color: Color) {
    cans(it, shade(SPRAY, 0.75), &[[0.0, 0.0, 0.0, 0.09, 0.8]]);
    boxes(it, WOOD, &[[0.13, 0.0, 0.0, 0.04, 1.2, 0.04]]);
    rods(
        it,
        0.008,
        IRON,
        &[
            [0.13, 0.6, 0.0, -0.09, 0.6, 0.0],
            [0.13, 0.3, 0.0, -0.09, 0.3, 0.0],
        ],
    );
    rods(it, 0.012, BARK, &[[0.0, 0.8, 0.0, 0.02, 1.15, 0.0]]);
    for (sin, cos, number) in turns(9) {
        leaf(
            it,
            at(0.01, 0.85 + f32::from(number) * 0.035, 0.0),
            at(sin * 0.2, 0.95 + f32::from(number) * 0.035, cos * 0.2),
            0.09,
            color,
        );
    }
    cans(it, shade(EARTH, 1.7), &[[0.0, 0.0, 0.0, 0.4, 0.04]]);
    settle(it);
}
