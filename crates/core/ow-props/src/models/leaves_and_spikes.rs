//! Plants with large leaves or sharp ones.

use super::at;
use super::bits::{
    CREAM, LEAF, at_each, blades, each, leaf, orb, rod, settle, thick_leaf, turns, two_sided,
    upright,
};
use super::parts::{BARK, boughs};
use crate::solid::{Color, Solid, shade};
use ow_math::Vec3;

/// A clump of bamboo.
pub(crate) fn bamboo_clump(it: &mut Solid, color: Color) {
    for number in 0..11_u8 {
        let share = (f32::from(number) + 0.5) / 11.0;
        let (sin, cos) = (f32::from(number) * 2.4).sin_cos();
        let (out, high) = (0.5 * share.sqrt(), 3.2 - 0.25 * f32::from(number % 5));
        let (foot, tip) = (
            at(sin * out, 0.0, cos * out),
            at(sin * out * 1.9, high, cos * out * 1.9),
        );
        it.bar(foot, tip, 0.026, 6, color);
        for step in 1..8_u8 {
            let here = foot + (tip - foot) * (f32::from(step) / 8.0);
            it.bar(
                here - Vec3::Y * 0.008,
                here + Vec3::Y * 0.008,
                0.032,
                6,
                shade(color, 0.7),
            );
            if step > 2 {
                for side in 0..3_u8 {
                    let (s, c) =
                        (f32::from(side) * 2.1 + f32::from(step) * 1.3 + f32::from(number))
                            .sin_cos();
                    leaf(it, here, here + at(s * 0.32, -0.06, c * 0.32), 0.055, LEAF);
                }
            }
        }
    }
    settle(it);
}

/// Tufts of blue grass.
pub(crate) fn blue_fescue(it: &mut Solid, color: Color) {
    for (x, z, number) in each(3, 2) {
        let foot = at(x * 0.42 + 0.1 * z, 0.0, z * 0.45);
        blades(
            it,
            foot,
            46,
            (0.22, 0.34),
            0.014,
            shade(color, 0.9 + 0.1 * f32::from(number % 3)),
        );
        for (sin, cos, _) in turns(4) {
            rod(
                it,
                foot,
                foot + at(sin * 0.1, 0.46, cos * 0.1),
                0.004,
                CREAM,
            );
        }
    }
}

/// A plant with huge leaves.
pub(crate) fn elephant_ears(it: &mut Solid, color: Color) {
    orb(it, at(0.0, 0.02, 0.0), at(0.3, 0.16, 0.3), 9, BARK);
    for (sin, cos, number) in turns(9) {
        let (out, high) = (
            0.3 + 0.14 * f32::from(number % 3),
            1.25 - 0.22 * f32::from(number % 3),
        );
        let top = at(sin * out, high, cos * out);
        it.pipe(
            &[
                at(sin * 0.04, 0.0, cos * 0.04),
                at(sin * out * 0.5, high * 0.6, cos * out * 0.5),
                top,
            ],
            0.018,
            6,
            [0.2, 0.34, 0.1, 1.0],
        );
        let (ahead, aside) = (at(sin, -0.75, cos) * 0.5, at(cos, 0.0, -sin) * 0.27);
        let back = at(sin, -0.4, cos) * -0.18;
        let tone = shade(color, 0.85 + 0.12 * f32::from(number % 3));
        two_sided(
            it,
            &[top, back + top + aside * 0.7, top + aside + ahead * 0.2],
            tone,
        );
        two_sided(it, &[top, top + aside + ahead * 0.2, top + ahead], tone);
        two_sided(
            it,
            &[top, top + ahead, top - aside + ahead * 0.2],
            shade(tone, 1.15),
        );
        two_sided(
            it,
            &[top, top - aside + ahead * 0.2, top + back - aside * 0.7],
            shade(tone, 1.15),
        );
    }
    settle(it);
}

/// A clump of birds of paradise.
pub(crate) fn paradise_clump(it: &mut Solid, color: Color) {
    for (sin, cos, number) in turns(14) {
        let (out, high) = (
            0.22 + 0.13 * f32::from(number % 4),
            1.2 - 0.12 * f32::from(number % 4),
        );
        let top = at(sin * out, high, cos * out);
        rod(it, at(sin * 0.08, 0.0, cos * 0.08), top, 0.012, LEAF);
        leaf(
            it,
            top - Vec3::Y * 0.1,
            top + at(sin * 0.15, 0.48, cos * 0.15),
            0.17,
            LEAF,
        );
    }
    for (sin, cos, number) in turns(6) {
        let top = at(sin * 0.4, 1.35 + 0.08 * f32::from(number % 3), cos * 0.4);
        rod(it, at(sin * 0.1, 0.0, cos * 0.1), top, 0.013, LEAF);
        let along = at(sin, 0.12, cos);
        it.turned(
            (top, along),
            &[(0.0, 0.03), (0.08, 0.035), (0.34, 0.004)],
            7,
            [0.25, 0.12, 0.1, 1.0],
        );
        for (step, tone) in [
            (0.05, color),
            (0.1, color),
            (0.15, color),
            (0.12, [0.06, 0.08, 0.5, 1.0]),
        ] {
            let from = top + along * step;
            leaf(
                it,
                from,
                from + at(sin * 0.08, 0.27, cos * 0.08) + at(cos, 0.0, -sin) * (step - 0.1),
                0.05,
                tone,
            );
        }
    }
    settle(it);
}

/// A yucca in flower.
pub(crate) fn spanish_yucca(it: &mut Solid, color: Color) {
    upright(
        it,
        Vec3::ZERO,
        &[(0.0, 0.14), (0.5, 0.1), (0.6, 0.06)],
        9,
        BARK,
    );
    for (way, number) in at_each(64) {
        let from = at(0.0, 0.55, 0.0) + way * 0.06;
        let long = 0.6 + 0.05 * f32::from(number % 4);
        leaf(
            it,
            from,
            from + at(way.x, way.y * 0.9 + 0.1, way.z) * long,
            0.055,
            shade(color, 0.85 + 0.1 * f32::from(number % 3)),
        );
    }
    rod(it, at(0.0, 0.6, 0.0), at(0.0, 2.0, 0.0), 0.022, LEAF);
    for number in 0..40_u8 {
        let share = f32::from(number) / 40.0;
        let (sin, cos) = (f32::from(number) * 2.4).sin_cos();
        let out = 0.2 * (1.05 - share);
        orb(
            it,
            at(sin * out, 1.2 + 0.85 * share, cos * out),
            at(0.08, 0.1, 0.08),
            5,
            CREAM,
        );
    }
}

/// A large aloe in flower.
pub(crate) fn aloe_plant(it: &mut Solid, color: Color) {
    for (ring, (count, high, out)) in [(9_u8, 0.3, 0.52), (7, 0.46, 0.38), (5, 0.58, 0.2)]
        .into_iter()
        .enumerate()
    {
        for (sin, cos, _) in turns(count) {
            let (sin, cos) = (sin + cos * 0.3 * ring as f32, cos - sin * 0.3 * ring as f32);
            let long = sin.hypot(cos);
            thick_leaf(
                it,
                at(0.0, 0.03, 0.0),
                at(sin / long * out, high, cos / long * out),
                0.13,
                color,
            );
        }
    }
    for (x, high) in [(-0.06, 0.95), (0.08, 1.15)] {
        rod(
            it,
            at(x * 0.5, 0.2, 0.0),
            at(x, high, 0.0),
            0.014,
            [0.25, 0.14, 0.08, 1.0],
        );
        for number in 0..20_u8 {
            let (sin, cos) = (f32::from(number) * 2.4).sin_cos();
            let from = at(x, high - 0.3 + 0.015 * f32::from(number), 0.0);
            it.bar(
                from,
                from + at(sin * 0.05, -0.04, cos * 0.05),
                0.012,
                5,
                [0.8, 0.16, 0.03, 1.0],
            );
        }
    }
    settle(it);
}

/// A dragon tree.
pub(crate) fn dragon_tree(it: &mut Solid, color: Color) {
    boughs(it, (0.95, 1.7, 0.6), 6, 0.13, [0.3, 0.25, 0.19, 1.0]);
    for (sin, cos, number) in turns(6) {
        let heart = at(sin * 0.6, 1.7 - 0.17 * f32::from(1 - number % 2), cos * 0.6);
        for (way, step) in at_each(34) {
            if way.y > -0.45 {
                leaf(
                    it,
                    heart,
                    heart + way * 0.42,
                    0.05,
                    shade(color, 0.85 + 0.1 * f32::from(step % 4)),
                );
            }
        }
    }
}

/// A sago palm.
pub(crate) fn sago_palm(it: &mut Solid, color: Color) {
    upright(
        it,
        Vec3::ZERO,
        &[(0.0, 0.17), (0.12, 0.21), (0.4, 0.16), (0.46, 0.05)],
        10,
        BARK,
    );
    for (sin, cos, number) in turns(16) {
        let long = 0.72 + 0.1 * f32::from(number % 3);
        let lift = 0.45 - 0.12 * f32::from(number % 3);
        let place = |share: f32| {
            at(
                sin * long * share,
                0.42 + lift * share * 1.6 - 0.55 * share * share,
                cos * long * share,
            )
        };
        for step in 0..7_u8 {
            let share = f32::from(step) / 7.0 + 0.1;
            let here = place(share);
            let wide = 0.17 * (1.15 - share);
            for side in [-1.0_f32, 1.0] {
                let tip = here
                    + at(
                        cos * side * wide + sin * 0.06,
                        0.05,
                        -sin * side * wide + cos * 0.06,
                    );
                two_sided(
                    it,
                    &[here, place(share + 0.05), tip],
                    shade(color, 0.9 + 0.1 * f32::from(step % 3)),
                );
            }
        }
        it.pipe(&[place(0.0), place(0.5), place(1.0)], 0.008, 4, BARK);
    }
    orb(
        it,
        at(0.0, 0.5, 0.0),
        at(0.2, 0.22, 0.2),
        9,
        [0.45, 0.28, 0.08, 1.0],
    );
}

/// An agave with a tall flower.
pub(crate) fn century_bloom(it: &mut Solid, color: Color) {
    for (ring, (count, high, out)) in [(10_u8, 0.35, 0.95), (8, 0.7, 0.75), (6, 0.95, 0.4)]
        .into_iter()
        .enumerate()
    {
        for (sin, cos, _) in turns(count) {
            let turn = 0.3 * ring as f32;
            let (s, c) = (
                sin * turn.cos() + cos * turn.sin(),
                cos * turn.cos() - sin * turn.sin(),
            );
            thick_leaf(
                it,
                at(0.0, 0.05, 0.0),
                at(s * out, high, c * out),
                0.22,
                [0.2, 0.33, 0.27, 1.0],
            );
        }
    }
    upright(
        it,
        Vec3::ZERO,
        &[(0.0, 0.08), (3.9, 0.035)],
        8,
        [0.3, 0.33, 0.14, 1.0],
    );
    for step in 0..9_u8 {
        let (sin, cos) = (f32::from(step) * 2.4).sin_cos();
        let (up, out) = (2.3 + 0.19 * f32::from(step), 0.62 - 0.05 * f32::from(step));
        let tip = at(sin * out, up + 0.2, cos * out);
        it.pipe(
            &[
                at(0.0, up, 0.0),
                at(sin * out * 0.7, up + 0.04, cos * out * 0.7),
                tip,
            ],
            0.016,
            5,
            [0.3, 0.33, 0.14, 1.0],
        );
        for (x, z, number) in each(2, 2) {
            orb(
                it,
                tip + at(x * 0.11, 0.05 + 0.02 * f32::from(number % 2), z * 0.11),
                at(0.12, 0.1, 0.12),
                6,
                color,
            );
        }
    }
}
