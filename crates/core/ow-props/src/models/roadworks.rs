//! What is put up where a road is mended.

use super::bits::{
    DARK, ORANGE, RED, SAND, corners, drum, each, orb, rod, settle, slab, turned, turns, two_sided,
    upright, wheel,
};
use super::{IRON, RUBBER, STEEL, WHITE, at};
use crate::glow::GLOW;
use crate::solid::{Color, Solid, shade};
use ow_math::Vec3;

/// A metal rail for crowds.
pub(crate) fn crowd_rail(it: &mut Solid, color: Color) {
    it.pipe(
        &[
            at(-1.05, 0.2, 0.0),
            at(-1.05, 1.0, 0.0),
            at(-0.97, 1.08, 0.0),
            at(0.97, 1.08, 0.0),
            at(1.05, 1.0, 0.0),
            at(1.05, 0.2, 0.0),
        ],
        0.02,
        8,
        color,
    );
    rod(it, at(-1.05, 0.22, 0.0), at(1.05, 0.22, 0.0), 0.018, color);
    for (x, _, _) in each(15, 1) {
        rod(
            it,
            at(x * 0.13, 0.22, 0.0),
            at(x * 0.13, 1.08, 0.0),
            0.008,
            color,
        );
    }
    for x in [-0.8, 0.8] {
        slab(it, at(x, 0.02, 0.0), at(0.05, 0.02, 0.6), color);
        rod(it, at(x, 0.03, -0.27), at(x, 0.22, 0.0), 0.012, color);
        rod(it, at(x, 0.03, 0.27), at(x, 0.22, 0.0), 0.012, color);
    }
    settle(it);
}

/// A plastic barrier filled with water.
pub(crate) fn water_barrier(it: &mut Solid, color: Color) {
    it.bevelled(at(0.0, 0.13, 0.0), at(1.5, 0.26, 0.5), 0.05, color);
    it.bevelled(at(0.0, 0.5, 0.0), at(1.5, 0.66, 0.24), 0.05, color);
    it.bevelled(at(0.0, 0.84, 0.0), at(1.44, 0.1, 0.18), 0.03, color);
    for x in [-0.4, 0.4] {
        slab(it, at(x, 0.08, 0.0), at(0.24, 0.1, 0.51), DARK);
        slab(it, at(x, 0.58, 0.0), at(0.34, 0.2, 0.25), WHITE);
    }
    drum(it, at(0.0, 0.88, 0.0), (0.05, 0.03), DARK);
    for y in [0.35, 0.65] {
        drum(it, at(0.78, y, 0.0), (0.05, 0.1), color);
    }
    settle(it);
}

/// Steel plates over a trench.
pub(crate) fn road_plates(it: &mut Solid, color: Color) {
    for (x, turn) in [(-0.62, 0.03), (0.62, -0.02)] {
        turned(it, at(x, 0.025, 0.0), (Vec3::Y, turn), |it| {
            it.bevelled(Vec3::ZERO, at(1.2, 0.05, 1.8), 0.012, color);
            for (a, b) in corners(0.48, 0.78) {
                drum(it, at(a, 0.024, b), (0.045, 0.008), DARK);
            }
            for (a, b, _) in each(4, 6) {
                it.block(at(a * 0.24, 0.026, b * 0.26), at(0.1, 0.006, 0.02), STEEL);
            }
        });
    }
    settle(it);
}

/// A guard round an open manhole.
pub(crate) fn hole_guard(it: &mut Solid, color: Color) {
    for (x, z) in corners(0.5, 0.5) {
        rod(it, at(x, 0.0, z), at(x, 1.05, z), 0.022, color);
    }
    for y in [0.15, 0.6, 1.0] {
        for side in [-0.5_f32, 0.5] {
            rod(it, at(-0.5, y, side), at(0.5, y, side), 0.015, color);
            rod(it, at(side, y, -0.5), at(side, y, 0.5), 0.015, color);
        }
    }
    for side in [-0.5_f32, 0.5] {
        slab(it, at(0.0, 0.8, side), at(0.7, 0.24, 0.02), WHITE);
        slab(it, at(0.0, 0.8, side), at(0.5, 0.08, 0.026), RED);
    }
    drum(it, Vec3::ZERO, (0.36, 0.015), DARK);
    turned(it, at(0.85, 0.06, 0.1), (Vec3::Z, 0.1), |it| {
        drum(it, at(0.0, -0.02, 0.0), (0.34, 0.04), IRON)
    });
    settle(it);
}

/// A striped drum for the road.
pub(crate) fn traffic_drum(it: &mut Solid, color: Color) {
    drum(it, Vec3::ZERO, (0.36, 0.06), RUBBER);
    for (step, tone) in [color, WHITE, color, WHITE, color].into_iter().enumerate() {
        let low = 0.06 + 0.18 * step as f32;
        let radius = 0.29 - 0.012 * step as f32;
        upright(
            it,
            at(0.0, low, 0.0),
            &[(0.0, radius), (0.18, radius - 0.008)],
            16,
            tone,
        );
    }
    it.pipe(
        &[
            at(-0.12, 0.94, 0.0),
            at(-0.1, 1.04, 0.0),
            at(0.1, 1.04, 0.0),
            at(0.12, 0.94, 0.0),
        ],
        0.018,
        7,
        color,
    );
    settle(it);
}

/// A sign for a way round.
pub(crate) fn detour_sign(it: &mut Solid, color: Color) {
    for side in [-1.0_f32, 1.0] {
        rod(
            it,
            at(side * 0.42, 0.0, -0.3),
            at(side * 0.4, 1.3, 0.0),
            0.02,
            STEEL,
        );
        rod(
            it,
            at(side * 0.42, 0.0, 0.35),
            at(side * 0.4, 1.1, 0.02),
            0.02,
            STEEL,
        );
    }
    it.bevelled(at(0.0, 1.05, -0.05), at(1.15, 0.5, 0.03), 0.01, color);
    slab(it, at(-0.1, 1.05, -0.067), at(0.6, 0.1, 0.01), DARK);
    it.plate(
        at(0.33, 1.05, -0.067),
        &[(-0.15, -0.17), (0.16, 0.0), (-0.15, 0.17)],
        0.012,
        (DARK, DARK),
    );
    for x in [-0.42, 0.42] {
        slab(it, at(x, 0.06, 0.02), at(0.3, 0.1, 0.18), SAND);
    }
    settle(it);
}

/// A sign for works ahead.
pub(crate) fn roadworks_sign(it: &mut Solid, color: Color) {
    for (x, z) in corners(0.42, 0.42) {
        rod(it, at(x, 0.0, z), at(0.0, 0.5, 0.0), 0.018, IRON);
    }
    rod(it, at(0.0, 0.45, 0.02), at(0.0, 2.0, 0.02), 0.022, IRON);
    it.plate(
        at(0.0, 1.45, 0.0),
        &[(0.0, -0.65), (0.65, 0.0), (0.0, 0.65), (-0.65, 0.0)],
        0.03,
        (color, STEEL),
    );
    orb(it, at(0.08, 1.72, -0.022), at(0.13, 0.13, 0.014), 10, DARK);
    for (from, to, thick) in [
        ((0.05, 1.63), (-0.08, 1.4), 0.05),
        ((-0.08, 1.4), (0.06, 1.15), 0.035),
        ((-0.08, 1.4), (-0.2, 1.15), 0.035),
        ((0.03, 1.58), (0.18, 1.42), 0.025),
        ((0.28, 1.56), (0.05, 1.28), 0.014),
    ] {
        it.bar(
            at(from.0, from.1, -0.02),
            at(to.0, to.1, -0.02),
            thick * 0.5,
            6,
            DARK,
        );
    }
    orb(it, at(0.25, 1.17, -0.022), at(0.22, 0.14, 0.014), 8, DARK);
    for (sin, cos, number) in turns(2) {
        two_sided(
            it,
            &[
                at(0.0, 2.0, 0.02),
                at(0.0, 2.25, 0.02),
                at(cos * 0.25 + sin, 2.12 + 0.05 * f32::from(number), -0.1),
            ],
            ORANGE,
        );
    }
    settle(it);
}

/// A traffic light on wheels.
pub(crate) fn road_light_trailer(it: &mut Solid, color: Color) {
    it.bevelled(at(0.0, 0.42, 0.1), at(0.8, 0.45, 0.9), 0.03, color);
    for side in [-1.0_f32, 1.0] {
        turned(it, at(side * 0.5, 0.25, 0.15), (Vec3::Y, 0.0), |it| {
            wheel(it, Vec3::ZERO, (0.25, 0.14), WHITE)
        });
    }
    rod(it, at(0.0, 0.3, -0.3), at(0.0, 0.3, -1.0), 0.035, IRON);
    rod(it, at(0.0, 0.0, -0.9), at(0.0, 0.45, -0.9), 0.025, IRON);
    drum(it, at(0.0, 0.6, 0.1), (0.06, 1.9), color);
    it.bevelled(at(0.0, 2.5, 0.05), at(0.34, 0.95, 0.24), 0.03, DARK);
    for (y, tone) in [
        (2.78, RED),
        (2.5, [0.25, 0.15, 0.02, 1.0]),
        (2.22, [0.02, 0.12, 0.04, 1.0]),
    ] {
        it.turned(
            (at(0.0, y, -0.06), -Vec3::Z),
            &[(0.0, 0.11), (0.03, 0.1)],
            14,
            if tone == RED { GLOW } else { tone },
        );
        slab(it, at(0.0, y + 0.125, -0.12), at(0.24, 0.02, 0.12), DARK);
    }
    slab(
        it,
        at(0.0, 0.68, 0.35),
        at(0.7, 0.03, 0.4),
        [0.02, 0.04, 0.12, 1.0],
    );
    settle(it);
}

/// A pile of traffic cones.
pub(crate) fn cone_pile(it: &mut Solid, color: Color) {
    slab(it, at(0.0, 0.02, 0.0), at(0.38, 0.04, 0.38), DARK);
    for level in 0..5_u8 {
        let low = 0.04 + 0.09 * f32::from(level);
        upright(
            it,
            at(0.0, low, 0.0),
            &[(0.0, 0.15), (0.09, 0.128)],
            14,
            if level % 2 == 0 {
                color
            } else {
                shade(color, 0.8)
            },
        );
    }
    upright(
        it,
        at(0.0, 0.49, 0.0),
        &[(0.0, 0.14), (0.2, 0.09), (0.32, 0.06), (0.48, 0.025)],
        14,
        color,
    );
    upright(
        it,
        at(0.0, 0.66, 0.0),
        &[(0.0, 0.102), (0.13, 0.066)],
        14,
        WHITE,
    );
    turned(it, at(0.52, 0.16, -0.1), (Vec3::Z, 1.15), |it| {
        slab(it, at(0.0, -0.1, 0.0), at(0.36, 0.03, 0.36), DARK);
        upright(
            it,
            at(0.0, -0.09, 0.0),
            &[(0.0, 0.14), (0.6, 0.025)],
            12,
            color,
        );
    });
    settle(it);
}
