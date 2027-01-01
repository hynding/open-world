//! Bushes that flower and grow wild.

use super::at;
use super::bits::{LEAF, YELLOW, at_each, blades, cube, leaf, orb, rod, settle, turns};
use super::parts::{BARK, PINK, SAGE, boughs, crown, dotted, leafy, petal_out};
use crate::solid::{Color, Solid, shade};
use ow_math::Vec3;

/// A hibiscus bush.
pub(crate) fn hibiscus_bush(it: &mut Solid, color: Color) {
    let (middle, size) = (at(0.0, 0.75, 0.0), at(1.25, 1.3, 1.2));
    crown(it, middle, size, 9, LEAF);
    for (way, number) in at_each(13) {
        let heart = middle + way.mul_elements(size * 0.47);
        let aside = way.cross(Vec3::Y).normalize_or(Vec3::X);
        let up = aside.cross(way);
        for (sin, cos, _) in turns(5) {
            petal_out(
                it,
                heart,
                (aside * sin + up * cos) * 0.1 + way * 0.03,
                way,
                0.1,
                shade(color, 0.9 + 0.1 * f32::from(number % 3)),
            );
        }
        rod(it, heart, heart + way * 0.09, 0.008, YELLOW);
    }
    settle(it);
}

/// An oleander bush.
pub(crate) fn oleander_bush(it: &mut Solid, color: Color) {
    for (sin, cos, number) in turns(9) {
        let out = 0.25 + 0.1 * f32::from(number % 3);
        let tip = at(
            sin * out * 1.8,
            1.5 + 0.2 * f32::from(number % 4),
            cos * out * 1.8,
        );
        it.pipe(
            &[
                at(sin * 0.08, 0.0, cos * 0.08),
                at(sin * out, 0.8, cos * out),
                tip,
            ],
            0.016,
            5,
            BARK,
        );
        for step in 2..9_u8 {
            let share = f32::from(step) / 8.0;
            let from = at(
                sin * out * 1.8 * share,
                tip.y * share,
                cos * out * 1.8 * share,
            );
            let (s, c) = (f32::from(step) * 2.1 + f32::from(number)).sin_cos();
            for side in [-1.0_f32, 1.0] {
                leaf(
                    it,
                    from,
                    from + at(s * side * 0.28, 0.16, c * side * 0.28),
                    0.09,
                    LEAF,
                );
            }
        }
        for (s, c, _) in turns(4) {
            orb(it, tip + at(s * 0.06, 0.02, c * 0.06), cube(0.09), 5, color);
        }
        orb(
            it,
            tip + at(0.0, 0.07, 0.0),
            cube(0.09),
            5,
            shade(color, 1.2),
        );
    }
    settle(it);
}

/// An azalea in full flower.
pub(crate) fn azalea_bush(it: &mut Solid, color: Color) {
    let (middle, size) = (at(0.0, 0.42, 0.0), at(1.1, 0.78, 1.05));
    crown(it, middle, size, 8, shade(LEAF, 0.9));
    dotted(it, middle, size * 0.94, 60, (0.13, color));
    settle(it);
}

/// A lantana bush.
pub(crate) fn lantana_bush(it: &mut Solid, color: Color) {
    let (middle, size) = (at(0.0, 0.34, 0.0), at(1.3, 0.62, 1.2));
    crown(it, middle, size, 9, LEAF);
    leafy(it, middle, size, 30, (0.14, LEAF));
    for (way, number) in at_each(22) {
        let place = middle + way.mul_elements(size * 0.48);
        orb(it, place, at(0.11, 0.06, 0.11), 7, color);
        orb(
            it,
            place + Vec3::Y * 0.02,
            at(0.06, 0.05, 0.06),
            5,
            if number % 2 == 0 { YELLOW } else { PINK },
        );
    }
    settle(it);
}

/// A camellia bush.
pub(crate) fn camellia_bush(it: &mut Solid, color: Color) {
    boughs(it, (0.35, 0.9, 0.3), 4, 0.05, BARK);
    let (middle, size) = (at(0.0, 1.15, 0.0), at(1.2, 1.5, 1.2));
    crown(it, middle, size, 9, shade(LEAF, 0.75));
    for (way, _) in at_each(16) {
        let place = middle + way.mul_elements(size * 0.455);
        orb(it, place, cube(0.13), 7, color);
        orb(it, place + way * 0.035, cube(0.085), 6, shade(color, 1.15));
        orb(it, place + way * 0.065, cube(0.035), 5, YELLOW);
    }
}

/// A rosemary bush.
pub(crate) fn rosemary_bush(it: &mut Solid, color: Color) {
    for number in 0..46_u8 {
        let share = (f32::from(number) + 0.5) / 46.0;
        let (sin, cos) = (f32::from(number) * 2.4).sin_cos();
        let out = 0.42 * share.sqrt();
        let tip = at(sin * out, 0.75 - 0.35 * share, cos * out);
        let from = at(sin * out * 0.25, 0.0, cos * out * 0.25);
        it.turned(
            (from, tip - from),
            &[
                (0.0, 0.008),
                (0.12, 0.022),
                ((tip - from).length() * 0.9, 0.022),
                ((tip - from).length(), 0.005),
            ],
            5,
            shade(SAGE, 0.8 + 0.1 * f32::from(number % 4)),
        );
        if number % 2 == 0 {
            orb(it, tip - at(0.0, 0.05, 0.0), cube(0.045), 5, color);
        }
    }
    settle(it);
}

/// A manzanita with red branches.
pub(crate) fn manzanita_bush(it: &mut Solid, color: Color) {
    for (sin, cos, number) in turns(5) {
        let out = 0.6 + 0.1 * f32::from(number % 2);
        let high = 1.15 + 0.18 * f32::from(number % 3);
        it.pipe(
            &[
                at(sin * 0.05, 0.0, cos * 0.05),
                at(sin * 0.3 + cos * 0.12, 0.35, cos * 0.3 - sin * 0.12),
                at(sin * 0.4, 0.75, cos * 0.4),
                at(sin * out, high, cos * out),
            ],
            0.035,
            7,
            color,
        );
        it.pipe(
            &[
                at(sin * 0.33, 0.5, cos * 0.33),
                at(sin * 0.6 - cos * 0.1, 0.75, cos * 0.6 + sin * 0.1),
                at(sin * 0.85, 1.0, cos * 0.85),
            ],
            0.02,
            6,
            color,
        );
        for (place, wide) in [
            (at(sin * out, high + 0.05, cos * out), 0.62),
            (at(sin * 0.85, 1.05, cos * 0.85), 0.46),
        ] {
            crown(it, place, at(wide, wide * 0.55, wide), 3, SAGE);
        }
    }
    settle(it);
}

/// A sagebrush of the hills.
pub(crate) fn sage_brush(it: &mut Solid, color: Color) {
    for (sin, cos, _) in turns(6) {
        it.pipe(
            &[
                at(0.0, 0.0, 0.0),
                at(sin * 0.15, 0.2, cos * 0.15),
                at(sin * 0.34, 0.45, cos * 0.34),
            ],
            0.02,
            5,
            BARK,
        );
    }
    blades(it, at(0.0, 0.15, 0.0), 70, (0.62, 0.72), 0.045, color);
    for number in 0..14_u8 {
        let (sin, cos) = (f32::from(number) * 2.4).sin_cos();
        let out = 0.4 * (f32::from(number) / 14.0).sqrt();
        let foot = at(sin * out, 0.6, cos * out);
        rod(
            it,
            foot,
            foot + at(sin * 0.06, 0.28, cos * 0.06),
            0.012,
            shade(color, 1.3),
        );
    }
    settle(it);
}

/// A butterfly bush.
pub(crate) fn butterfly_bush(it: &mut Solid, color: Color) {
    for (sin, cos, number) in turns(11) {
        let out = 0.3 + 0.12 * f32::from(number % 3);
        let bend = at(
            sin * out * 1.3,
            1.25 + 0.12 * f32::from(number % 4),
            cos * out * 1.3,
        );
        let tip = bend + at(sin * 0.3, 0.12, cos * 0.3);
        it.pipe(
            &[
                at(sin * 0.06, 0.0, cos * 0.06),
                at(sin * out * 0.8, 0.7, cos * out * 0.8),
                bend,
            ],
            0.012,
            5,
            BARK,
        );
        it.turned(
            (bend, tip - bend),
            &[(0.0, 0.03), (0.06, 0.055), (0.2, 0.04), (0.33, 0.008)],
            7,
            shade(color, 0.9 + 0.12 * f32::from(number % 3)),
        );
        for step in 1..8_u8 {
            let share = f32::from(step) / 8.0;
            let from = at(
                sin * out * 1.3 * share,
                bend.y * share,
                cos * out * 1.3 * share,
            );
            let (s, c) = (f32::from(step) * 1.9 + f32::from(number)).sin_cos();
            for side in [-1.0_f32, 1.0] {
                leaf(
                    it,
                    from,
                    from + at(s * side * 0.24, 0.02, c * side * 0.24),
                    0.07,
                    SAGE,
                );
            }
        }
    }
    settle(it);
}
