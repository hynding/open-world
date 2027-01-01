//! Gates, walls and fences by the piece.

use super::bits::{
    BRASS, CONCRETE, SAND, cube, each, orb, ring, rod, settle, slab, stone_as, turned, turns,
    upright,
};
use super::parts::masonry;
use super::{IRON, STEEL, at};
use crate::glow::LANTERN_GLASS;
use crate::solid::{Color, Solid, round, shade};
use ow_math::Vec3;
use std::f32::consts::PI;

/// A double gate of iron.
pub(crate) fn iron_gate(it: &mut Solid, color: Color) {
    for x in [-1.75, 1.75] {
        masonry(it, at(x, 0.0, 0.0), (0.5, 2.1, 0.5), (2, 8), SAND);
        slab(it, at(x, 2.15, 0.0), at(0.64, 0.1, 0.64), CONCRETE);
        orb(it, at(x, 2.36, 0.0), cube(0.32), 12, CONCRETE);
    }
    for (x, _, number) in each(18, 1) {
        let x = x * 0.165;
        let high = 1.5 + 0.5 * (1.0 - (x / 1.5) * (x / 1.5));
        rod(it, at(x, 0.1, 0.0), at(x, high, 0.0), 0.012, color);
        it.turned(
            (at(x, high, 0.0), Vec3::Y),
            &[(0.0, 0.018), (0.03, 0.03), (0.12, 0.003)],
            6,
            if number % 2 == 0 { BRASS } else { color },
        );
    }
    for up in [0.15, 0.8, 1.35] {
        rod(it, at(-1.48, up, 0.0), at(1.48, up, 0.0), 0.02, color);
    }
    for (x, _, _) in each(6, 1) {
        it.hoop(
            &round(at(x * 0.5, 1.08, 0.0), Vec3::Z, (0.15, 0.22), 10),
            0.009,
            4,
            color,
        );
    }
    for x in [-0.03, 0.03] {
        rod(it, at(x, 0.05, 0.0), at(x, 1.95, 0.0), 0.022, color);
    }
    orb(it, at(0.06, 1.0, -0.04), cube(0.06), 8, BRASS);
}

/// A white garden gate under an arch.
pub(crate) fn picket_gate(it: &mut Solid, color: Color) {
    for x in [-0.58, 0.58] {
        slab(it, at(x, 1.05, 0.0), at(0.1, 2.1, 0.1), color);
    }
    let arch: Vec<Vec3> = (0..9_u8)
        .map(|step| {
            let (sin, cos) = (f32::from(step) / 8.0 * PI).sin_cos();
            at(-cos * 0.58, 2.08 + sin * 0.4, 0.0)
        })
        .collect();
    for z in [-0.04, 0.04] {
        let path: Vec<Vec3> = arch.iter().map(|place| *place + Vec3::Z * z).collect();
        it.pipe(&path, 0.03, 6, color);
    }
    for (x, _, number) in each(7, 1) {
        let high = 0.95 + 0.06 * (f32::from(number) - 3.0).abs();
        it.plate(
            at(x * 0.145, 0.08, -0.03),
            &[
                (-0.045, 0.0),
                (0.045, 0.0),
                (0.045, high),
                (0.0, high + 0.08),
                (-0.045, high),
            ],
            0.02,
            (color, color),
        );
    }
    for up in [0.28, 0.82] {
        slab(it, at(0.0, up, 0.0), at(1.02, 0.08, 0.03), color);
    }
    turned(it, at(0.0, 0.55, 0.0), (Vec3::Z, 0.5), |it| {
        slab(it, Vec3::ZERO, at(1.08, 0.07, 0.025), color)
    });
    slab(it, at(-0.45, 0.85, -0.05), at(0.12, 0.04, 0.02), IRON);
}

/// A piece of white picket fence.
pub(crate) fn picket_fence(it: &mut Solid, color: Color) {
    for x in [-0.98, 0.0, 0.98] {
        slab(it, at(x, 0.5, 0.03), at(0.09, 1.0, 0.09), color);
        upright(
            it,
            at(x, 1.0, 0.03),
            &[(0.0, 0.07), (0.02, 0.07), (0.08, 0.01)],
            4,
            color,
        );
    }
    for up in [0.28, 0.72] {
        slab(it, at(0.0, up, 0.02), at(2.0, 0.07, 0.03), color);
    }
    for (x, _, _) in each(14, 1) {
        it.plate(
            at(x * 0.142, 0.06, -0.01),
            &[
                (-0.036, 0.0),
                (0.036, 0.0),
                (0.036, 0.82),
                (0.0, 0.9),
                (-0.036, 0.82),
            ],
            0.02,
            (color, color),
        );
    }
}

/// A piece of iron railing.
pub(crate) fn iron_railing(it: &mut Solid, color: Color) {
    for x in [-1.0, 1.0] {
        slab(it, at(x, 0.55, 0.0), at(0.06, 1.1, 0.06), color);
        orb(it, at(x, 1.15, 0.0), cube(0.1), 9, color);
    }
    for up in [0.12, 0.9] {
        rod(it, at(-1.0, up, 0.0), at(1.0, up, 0.0), 0.016, color);
    }
    for (x, _, number) in each(13, 1) {
        let x = x * 0.143;
        let high = if number % 2 == 0 { 1.04 } else { 0.96 };
        rod(it, at(x, 0.03, 0.0), at(x, high, 0.0), 0.01, color);
        it.turned(
            (at(x, high, 0.0), Vec3::Y),
            &[(0.0, 0.014), (0.02, 0.024), (0.09, 0.003)],
            6,
            color,
        );
    }
}

/// A piece of wall of loose stones.
pub(crate) fn dry_stone_wall(it: &mut Solid, color: Color) {
    it.block(at(0.0, 0.4, 0.0), at(1.86, 0.76, 0.2), shade(color, 0.4));
    for row in 0..5_u8 {
        for (x, _, number) in each(7, 1) {
            let seed = number + row * 7;
            let shift = if row % 2 == 0 { 0.0 } else { 0.13 };
            stone_as(
                it,
                at(x * 0.28 + shift - 0.065, 0.09 + f32::from(row) * 0.165, 0.0),
                at(0.4, 0.27, 0.5),
                (seed, 6, 0.16),
                shade(color, 0.8 + 0.1 * f32::from(seed * 5 % 4)),
            );
        }
    }
    for (x, _, number) in each(6, 1) {
        turned(it, at(x * 0.33, 0.9, 0.0), (Vec3::Z, 0.06 * x), |it| {
            slab(
                it,
                Vec3::ZERO,
                at(0.32, 0.07, 0.48),
                shade(color, 1.0 + 0.1 * f32::from(number % 3)),
            )
        });
    }
    settle(it);
}

/// A brick pillar with a lamp.
pub(crate) fn gate_pillar(it: &mut Solid, color: Color) {
    slab(it, at(0.0, 0.08, 0.0), at(0.72, 0.16, 0.72), CONCRETE);
    masonry(it, at(0.0, 0.16, 0.0), (0.56, 1.5, 0.56), (2, 12), color);
    slab(it, at(0.0, 1.7, 0.0), at(0.7, 0.09, 0.7), CONCRETE);
    upright(
        it,
        at(0.0, 1.74, 0.0),
        &[(0.0, 0.11), (0.05, 0.1), (0.3, 0.13)],
        8,
        LANTERN_GLASS,
    );
    upright(
        it,
        at(0.0, 2.04, 0.0),
        &[(0.0, 0.18), (0.02, 0.18), (0.13, 0.04), (0.18, 0.02)],
        8,
        IRON,
    );
    for (sin, cos, _) in turns(8) {
        rod(
            it,
            at(sin * 0.11, 1.76, cos * 0.11),
            at(sin * 0.14, 2.05, cos * 0.14),
            0.008,
            IRON,
        );
    }
}

/// Steps of timber and gravel.
pub(crate) fn timber_steps(it: &mut Solid, color: Color) {
    for step in 0..4_u8 {
        let (up, back) = (f32::from(step) * 0.16, f32::from(step) * 0.36 - 0.54);
        slab(
            it,
            at(0.0, up + 0.09, back),
            at(1.3, 0.18, 0.14),
            shade(color, 0.9 + 0.08 * f32::from(step % 3)),
        );
        let deep = 0.36 * f32::from(4 - step) - 0.06;
        it.block(
            at(0.0, up + 0.07, back + 0.07 + deep * 0.5),
            at(1.16, 0.14, deep),
            [0.4, 0.36, 0.29, 1.0],
        );
        for x in [-0.5, 0.5] {
            rod(
                it,
                at(x, up + 0.02, back - 0.085),
                at(x, up + 0.22, back - 0.085),
                0.02,
                STEEL,
            );
        }
    }
    settle(it);
}

/// A tall gate of boards.
pub(crate) fn board_gate(it: &mut Solid, color: Color) {
    for x in [-0.66, 0.66] {
        slab(it, at(x, 1.0, 0.03), at(0.12, 2.0, 0.12), shade(color, 0.8));
        upright(
            it,
            at(x, 2.0, 0.03),
            &[(0.0, 0.1), (0.03, 0.1), (0.09, 0.02)],
            4,
            IRON,
        );
    }
    for (x, _, number) in each(9, 1) {
        slab(
            it,
            at(x * 0.131, 0.95, 0.0),
            at(0.126, 1.78, 0.025),
            shade(color, 0.92 + 0.08 * f32::from(number * 5 % 4)),
        );
    }
    for up in [0.3, 1.6] {
        slab(it, at(0.0, up, -0.025), at(1.16, 0.12, 0.025), color);
        slab(it, at(0.38, up, -0.045), at(0.42, 0.05, 0.01), IRON);
    }
    turned(it, at(0.0, 0.95, -0.025), (Vec3::Z, 0.8), |it| {
        slab(it, Vec3::ZERO, at(1.5, 0.11, 0.024), color)
    });
    ring(it, at(-0.45, 1.0, -0.06), Vec3::Z, 0.045, 0.008, IRON);
}

/// A piece of wire fence.
pub(crate) fn wire_fence_panel(it: &mut Solid, color: Color) {
    for x in [-1.2, 1.2] {
        rod(it, at(x, 0.0, 0.0), at(x, 1.85, 0.0), 0.03, color);
        orb(it, at(x, 1.87, 0.0), cube(0.07), 8, color);
    }
    for up in [0.06, 1.8] {
        rod(it, at(-1.2, up, 0.0), at(1.2, up, 0.0), 0.02, color);
    }
    for step in 0..28_u8 {
        for turn in [-1.0_f32, 1.0] {
            let from = -1.2 - 1.7 + f32::from(step) * 0.148;
            let (a, b) = (from.max(-1.2), (from + 1.7).min(1.2));
            if b > a {
                let place = |x: f32| at(x * turn, 0.08 + x - from, 0.0);
                it.bar(place(a), place(b), 0.004, 4, color);
            }
        }
    }
}
