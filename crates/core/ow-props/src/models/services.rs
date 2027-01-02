//! Poles, pipes and boxes that bring power, water and news.

use super::bits::{
    COCOA, CONCRETE, DARK, RED, YELLOW, cube, drum, each, knob, label, orb, pull, ring, rod,
    settle, slab, turned, turns, upright,
};
use super::parts::drawn;
use super::{IRON, STEEL, WHITE, at};
use crate::solid::{Color, Solid, shade};
use ow_math::Vec3;

/// A power pole with a transformer.
pub(crate) fn power_pole(it: &mut Solid, color: Color) {
    upright(it, Vec3::ZERO, &[(0.0, 0.17), (8.4, 0.11)], 10, color);
    for (up, long) in [(7.9, 2.4), (7.1, 1.8)] {
        slab(it, at(0.0, up, -0.13), at(long, 0.12, 0.1), color);
        for side in [-1.0_f32, 1.0] {
            rod(
                it,
                at(0.0, up - 0.5, -0.13),
                at(side * long * 0.28, up - 0.05, -0.13),
                0.02,
                STEEL,
            );
            for share in [0.27, 0.46] {
                upright(
                    it,
                    at(side * long * share, up + 0.06, -0.13),
                    &[
                        (0.0, 0.03),
                        (0.05, 0.06),
                        (0.09, 0.035),
                        (0.13, 0.055),
                        (0.18, 0.02),
                    ],
                    8,
                    WHITE,
                );
            }
        }
    }
    drum(it, at(0.0, 5.5, -0.42), (0.26, 0.9), STEEL);
    upright(
        it,
        at(0.0, 6.4, -0.42),
        &[(0.0, 0.27), (0.05, 0.25), (0.1, 0.08)],
        14,
        STEEL,
    );
    for x in [-0.1, 0.1] {
        upright(
            it,
            at(x, 6.45, -0.42),
            &[(0.0, 0.03), (0.1, 0.045), (0.2, 0.02)],
            8,
            COCOA,
        );
        it.pipe(
            &[
                at(x, 6.64, -0.42),
                at(x * 2.0, 6.9, -0.3),
                at(x * 3.0, 7.05, -0.15),
            ],
            0.008,
            5,
            DARK,
        );
    }
    for up in [5.75, 6.15] {
        slab(it, at(0.0, up, -0.14), at(0.2, 0.06, 0.12), IRON);
    }
    for step in 0..9_u8 {
        let side = if step % 2 == 0 { -1.0 } else { 1.0 };
        let up = 2.4 + f32::from(step) * 0.34;
        rod(it, at(0.0, up, 0.0), at(side * 0.28, up, 0.0), 0.011, IRON);
    }
    it.block(at(0.0, 1.9, -0.165), at(0.14, 0.2, 0.01), YELLOW);
}

/// A transformer on the ground.
pub(crate) fn ground_transformer(it: &mut Solid, color: Color) {
    slab(it, at(0.0, 0.06, 0.0), at(1.4, 0.12, 1.3), CONCRETE);
    it.bevelled(at(0.0, 0.62, 0.0), at(1.15, 1.0, 1.05), 0.03, color);
    slab(
        it,
        at(0.0, 1.14, 0.0),
        at(1.2, 0.05, 1.1),
        shade(color, 1.2),
    );
    it.block(at(0.0, 0.6, -0.53), at(0.01, 0.9, 0.01), DARK);
    pull(it, (0.08, 0.55), (0.08, 0.72), -0.525, STEEL);
    label(it, (0.3, 0.85), -0.53, (0.22, 0.17), YELLOW);
    drawn(
        it,
        at(0.3, 0.85, -0.535),
        &[(0.02, 0.06), (-0.02, 0.0), (0.02, 0.0), (-0.02, -0.06)],
        0.016,
        DARK,
    );
    for (_, z, _) in each(1, 7) {
        for x in [-0.6, 0.6] {
            it.block(at(x, 0.6, z * 0.12), at(0.06, 0.7, 0.02), shade(color, 0.8));
        }
    }
}

/// A cabinet with telephone lines.
pub(crate) fn telephone_cabinet(it: &mut Solid, color: Color) {
    slab(it, at(0.0, 0.08, 0.0), at(1.1, 0.16, 0.5), CONCRETE);
    it.bevelled(at(0.0, 0.78, 0.0), at(1.0, 1.24, 0.42), 0.02, color);
    slab(
        it,
        at(0.0, 1.42, 0.0),
        at(1.06, 0.05, 0.48),
        shade(color, 0.85),
    );
    it.block(at(0.0, 0.78, -0.212), at(0.012, 1.16, 0.006), DARK);
    for x in [-0.25, 0.25] {
        for (_, y, _) in each(1, 6) {
            it.block(at(x, 1.1 + y * 0.04, -0.213), at(0.3, 0.015, 0.006), DARK);
        }
    }
    knob(it, (0.07, 0.8), -0.21, 0.025, STEEL);
    label(it, (-0.25, 0.6), -0.213, (0.2, 0.14), WHITE);
}

/// A gas meter.
pub(crate) fn gas_meter(it: &mut Solid, color: Color) {
    it.pipe(
        &[
            at(-0.22, 0.0, 0.0),
            at(-0.22, 0.72, 0.0),
            at(-0.2, 0.8, 0.0),
            at(-0.1, 0.8, 0.0),
            at(-0.08, 0.72, 0.0),
            at(-0.08, 0.6, 0.0),
        ],
        0.02,
        8,
        color,
    );
    it.pipe(
        &[
            at(0.1, 0.6, 0.0),
            at(0.1, 0.78, 0.0),
            at(0.13, 0.84, 0.0),
            at(0.13, 0.84, 0.18),
        ],
        0.02,
        8,
        color,
    );
    it.bevelled(at(0.01, 0.45, 0.0), at(0.3, 0.3, 0.2), 0.05, color);
    it.turned(
        (at(0.01, 0.47, -0.09), -Vec3::Z),
        &[(0.0, 0.09), (0.03, 0.08)],
        16,
        IRON,
    );
    label(it, (0.01, 0.48), -0.122, (0.1, 0.04), WHITE);
    it.turned(
        (at(-0.22, 0.6, 0.05), -Vec3::Z),
        &[(0.0, 0.05), (0.04, 0.08), (0.06, 0.08), (0.1, 0.04)],
        14,
        STEEL,
    );
    slab(it, at(-0.22, 0.25, -0.03), at(0.03, 0.09, 0.04), YELLOW);
    settle(it);
}

/// Water pipes with valves.
pub(crate) fn water_valves(it: &mut Solid, color: Color) {
    it.pipe(
        &[
            at(-0.6, 0.0, 0.0),
            at(-0.6, 0.45, 0.0),
            at(-0.55, 0.55, 0.0),
            at(-0.45, 0.6, 0.0),
            at(0.45, 0.6, 0.0),
            at(0.55, 0.55, 0.0),
            at(0.6, 0.45, 0.0),
            at(0.6, 0.0, 0.0),
        ],
        0.06,
        10,
        color,
    );
    for x in [-0.34, 0.34] {
        it.turned(
            (at(x - 0.05, 0.6, 0.0), Vec3::X),
            &[(0.0, 0.1), (0.1, 0.1)],
            12,
            color,
        );
        rod(it, at(x, 0.6, 0.0), at(x, 0.86, 0.0), 0.02, STEEL);
        ring(it, at(x, 0.86, 0.0), Vec3::Y, 0.11, 0.014, RED);
        rod(
            it,
            at(x - 0.1, 0.86, 0.0),
            at(x + 0.1, 0.86, 0.0),
            0.01,
            RED,
        );
        rod(it, at(x, 0.86, -0.1), at(x, 0.86, 0.1), 0.01, RED);
    }
    upright(
        it,
        at(0.0, 0.42, 0.0),
        &[(0.0, 0.07), (0.04, 0.12), (0.3, 0.12), (0.34, 0.07)],
        14,
        color,
    );
    for x in [-0.6, 0.6] {
        drum(it, at(x, 0.0, 0.0), (0.11, 0.03), color);
    }
}

/// A mast for mobile phones.
pub(crate) fn phone_mast(it: &mut Solid, color: Color) {
    slab(it, at(0.0, 0.1, 0.0), at(1.6, 0.2, 1.6), CONCRETE);
    let side = |high: f32| 0.5 - high * 0.032;
    for level in 0..9_u8 {
        let (low, high) = (f32::from(level) * 1.1, f32::from(level + 1) * 1.1);
        let (a, b) = (side(low), side(high));
        for (sin, cos, _) in turns(3) {
            let (next_sin, next_cos) = (sin * -0.5 - cos * 0.866, cos * -0.5 + sin * 0.866);
            let (from, to) = (
                at(sin * a, low + 0.2, cos * a),
                at(sin * b, high + 0.2, cos * b),
            );
            rod(it, from, to, 0.03, color);
            let beside = at(next_sin * b, high + 0.2, next_cos * b);
            it.bar(to, beside, 0.014, 5, color);
            it.bar(from, beside, 0.012, 5, color);
        }
    }
    for (sin, cos, _) in turns(3) {
        let out = at(sin, 0.0, cos);
        rod(
            it,
            out * 0.15 + at(0.0, 9.6, 0.0),
            out * 0.9 + at(0.0, 9.6, 0.0),
            0.025,
            color,
        );
        for aside in [-0.35_f32, 0.0, 0.35] {
            let place = out * 0.9 + at(cos, 0.0, -sin) * aside + at(0.0, 9.6, 0.0);
            it.bevelled(place, at(0.16, 1.5, 0.16), 0.03, WHITE);
        }
        rod(
            it,
            out * 0.9 + at(cos, 0.0, -sin) * -0.5 + at(0.0, 9.6, 0.0),
            out * 0.9 + at(cos, 0.0, -sin) * 0.5 + at(0.0, 9.6, 0.0),
            0.025,
            color,
        );
    }
    rod(it, at(0.0, 10.0, 0.0), at(0.0, 11.2, 0.0), 0.02, color);
    orb(it, at(0.0, 11.25, 0.0), cube(0.12), 8, RED);
}

/// A large dish antenna.
pub(crate) fn large_dish_antenna(it: &mut Solid, color: Color) {
    drum(it, Vec3::ZERO, (0.7, 0.2), CONCRETE);
    upright(
        it,
        at(0.0, 0.2, 0.0),
        &[(0.0, 0.3), (1.2, 0.2), (1.3, 0.26), (1.5, 0.26)],
        14,
        color,
    );
    turned(it, at(0.0, 2.0, 0.0), (Vec3::X, 0.75), |it| {
        let rims = [
            (0.0, 0.25),
            (0.1, 0.5),
            (0.3, 1.0),
            (0.58, 1.5),
            (0.6, 1.5),
            (0.34, 1.0),
            (0.14, 0.5),
            (0.06, 0.2),
        ];
        it.turned((at(0.0, 0.0, 0.1), -Vec3::Z), &rims, 24, color);
        for (sin, cos, _) in turns(3) {
            rod(
                it,
                at(sin * 1.3, cos * 1.3, -0.4),
                at(0.0, 0.0, -1.5),
                0.02,
                STEEL,
            );
        }
        it.turned(
            (at(0.0, 0.0, -1.42), -Vec3::Z),
            &[(0.0, 0.1), (0.2, 0.07)],
            12,
            RED,
        );
        slab(it, at(0.0, 0.0, 0.15), at(0.4, 0.4, 0.3), STEEL);
    });
    rod(it, at(0.0, 1.0, 0.2), at(0.0, 1.5, 0.75), 0.04, STEEL);
}

/// A post that marks a buried pipe.
pub(crate) fn pipeline_marker(it: &mut Solid, color: Color) {
    drum(it, Vec3::ZERO, (0.045, 1.25), WHITE);
    upright(
        it,
        at(0.0, 0.85, 0.0),
        &[(0.0, 0.05), (0.38, 0.05), (0.42, 0.03)],
        14,
        color,
    );
    label(it, (0.0, 1.03), -0.052, (0.06, 0.26), DARK);
    drum(it, Vec3::ZERO, (0.09, 0.02), CONCRETE);
}
