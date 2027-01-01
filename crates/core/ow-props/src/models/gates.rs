//! Signs, barriers, booths and masts.

use super::bits::{
    BLUE, BRASS, CONCRETE, CREAM, DARK, ORANGE, PANE, RED, YELLOW, corners, cube, drum, each, knob,
    label, orb, ring, rod, settle, slab, turned, turns, two_sided, upright,
};
use super::{IRON, STEEL, WHITE, WOOD, at};
use crate::glow::GLOW;
use crate::solid::{Color, Solid, round, shade};
use ow_math::Vec3;
use std::f32::consts::FRAC_PI_2;

/// A tall advertising screen.
pub(crate) fn advert_totem(it: &mut Solid, color: Color) {
    slab(it, at(0.0, 0.05, 0.0), at(1.1, 0.1, 0.4), CONCRETE);
    it.bevelled(at(0.0, 1.35, 0.0), at(1.0, 2.5, 0.2), 0.03, color);
    for z in [-0.1025, 0.1025] {
        it.block(at(0.0, 1.5, z), at(0.86, 1.9, 0.004), GLOW);
        let out = z * 1.04;
        it.block(
            at(0.0, 1.05, out),
            at(0.84, 0.8, 0.004),
            [0.1, 0.35, 0.55, 1.0],
        );
        it.turned(
            (at(0.15, 1.75, out - 0.003), Vec3::Z),
            &[(0.0, 0.22), (0.006, 0.22)],
            18,
            ORANGE,
        );
        for (y, wide) in [(1.3, 0.55), (1.18, 0.4)] {
            it.block(at(-0.05, y, out * 1.03), at(wide, 0.06, 0.004), WHITE);
        }
    }
    label(it, (0.0, 0.34), -0.103, (0.3, 0.06), STEEL);
    settle(it);
}

/// An old gas lamp.
pub(crate) fn gas_lamp(it: &mut Solid, color: Color) {
    upright(
        it,
        Vec3::ZERO,
        &[
            (0.0, 0.2),
            (0.12, 0.2),
            (0.16, 0.15),
            (0.5, 0.12),
            (0.55, 0.14),
            (0.62, 0.07),
            (2.5, 0.045),
            (2.55, 0.08),
            (2.62, 0.05),
        ],
        12,
        color,
    );
    rod(it, at(-0.3, 2.45, 0.0), at(0.3, 2.45, 0.0), 0.016, color);
    for x in [-0.3, 0.3] {
        orb(it, at(x, 2.45, 0.0), cube(0.05), 7, color);
    }
    for (sin, cos, _) in turns(6) {
        it.bar(
            at(sin * 0.1, 2.62, cos * 0.1),
            at(sin * 0.19, 3.02, cos * 0.19),
            0.011,
            5,
            color,
        );
    }
    upright(
        it,
        at(0.0, 2.63, 0.0),
        &[(0.0, 0.088), (0.38, 0.172)],
        6,
        GLOW,
    );
    upright(
        it,
        at(0.0, 3.0, 0.0),
        &[
            (0.0, 0.23),
            (0.03, 0.23),
            (0.15, 0.1),
            (0.2, 0.1),
            (0.24, 0.05),
            (0.32, 0.02),
        ],
        12,
        color,
    );
    settle(it);
}

/// A barrier for a car park.
pub(crate) fn barrier_arm(it: &mut Solid, color: Color) {
    slab(it, at(-1.55, 0.04, 0.0), at(0.5, 0.08, 0.5), CONCRETE);
    it.bevelled(at(-1.55, 0.56, 0.0), at(0.34, 1.0, 0.36), 0.03, color);
    drum(it, at(-1.55, 1.05, 0.0), (0.06, 0.1), ORANGE);
    slab(it, at(0.1, 0.9, -0.22), at(3.5, 0.1, 0.05), WHITE);
    for (x, _, _) in each(6, 1) {
        label(it, (0.2 + x * 0.52, 0.9), -0.247, (0.26, 0.101), RED);
    }
    slab(it, at(-1.78, 0.9, -0.22), at(0.26, 0.2, 0.08), IRON);
    slab(it, at(1.75, 0.44, -0.22), at(0.1, 0.88, 0.1), IRON);
    it.turned(
        (at(0.4, 0.9, -0.25), -Vec3::Z),
        &[(0.0, 0.2), (0.008, 0.2)],
        8,
        RED,
    );
    label(it, (0.4, 0.9), -0.262, (0.26, 0.06), WHITE);
    settle(it);
}

/// A booth for a guard.
pub(crate) fn guard_booth(it: &mut Solid, color: Color) {
    slab(it, at(0.0, 0.05, 0.0), at(1.5, 0.1, 1.5), CONCRETE);
    for (x, z) in corners(0.62, 0.62) {
        slab(it, at(x, 1.2, z), at(0.1, 2.2, 0.1), color);
    }
    for side in 0..4_u8 {
        turned(
            it,
            Vec3::ZERO,
            (Vec3::Y, f32::from(side) * FRAC_PI_2),
            |it| {
                if side == 1 {
                    slab(
                        it,
                        at(0.1, 1.12, -0.62),
                        at(0.75, 2.0, 0.04),
                        shade(color, 0.8),
                    );
                    label(it, (0.1, 1.5), -0.642, (0.5, 0.7), PANE);
                    knob(it, (-0.2, 1.05), -0.642, 0.03, BRASS);
                } else {
                    slab(it, at(0.0, 0.6, -0.62), at(1.2, 1.0, 0.05), color);
                    it.block(at(0.0, 1.6, -0.61), at(1.16, 1.0, 0.012), PANE);
                    slab(it, at(0.0, 1.11, -0.63), at(1.24, 0.06, 0.08), color);
                    slab(it, at(0.0, 1.6, -0.625), at(0.04, 1.0, 0.03), color);
                }
                slab(it, at(0.0, 2.2, -0.62), at(1.3, 0.16, 0.06), color);
            },
        );
    }
    upright(
        it,
        at(0.0, 2.27, 0.0),
        &[(0.0, 1.12), (0.05, 1.12), (0.4, 0.12), (0.5, 0.02)],
        16,
        [0.1, 0.2, 0.3, 1.0],
    );
    label(it, (0.0, 2.2), -0.654, (0.7, 0.08), BLUE);
    settle(it);
}

/// A mast with cameras.
pub(crate) fn camera_mast(it: &mut Solid, color: Color) {
    slab(it, at(0.0, 0.05, 0.0), at(0.4, 0.1, 0.4), CONCRETE);
    upright(
        it,
        at(0.0, 0.1, 0.0),
        &[(0.0, 0.07), (4.2, 0.045)],
        12,
        color,
    );
    slab(it, at(0.0, 1.4, -0.11), at(0.26, 0.42, 0.14), WHITE);
    for side in [-1.0_f32, 1.0] {
        rod(
            it,
            at(0.0, 4.1, 0.0),
            at(side * 0.42, 4.15, 0.0),
            0.02,
            color,
        );
        turned(
            it,
            at(side * 0.42, 4.05, -0.05),
            (Vec3::Y, -side * 0.5),
            |it| {
                turned(it, Vec3::ZERO, (Vec3::X, -0.3), |it| {
                    it.bevelled(Vec3::ZERO, at(0.12, 0.12, 0.34), 0.02, WHITE);
                    slab(it, at(0.0, 0.075, -0.03), at(0.15, 0.015, 0.42), WHITE);
                    it.turned(
                        (at(0.0, 0.0, -0.17), -Vec3::Z),
                        &[(0.0, 0.045), (0.01, 0.04)],
                        12,
                        DARK,
                    );
                })
            },
        );
    }
    upright(
        it,
        at(0.0, 4.28, 0.0),
        &[(0.0, 0.08), (0.05, 0.1)],
        12,
        WHITE,
    );
    orb(it, at(0.0, 3.9, -0.1), cube(0.17), 12, DARK);
    settle(it);
}

/// A sign that forbids parking.
pub(crate) fn no_parking_sign(it: &mut Solid, color: Color) {
    rod(it, Vec3::ZERO, at(0.0, 2.3, 0.0), 0.025, STEEL);
    slab(it, at(0.0, 2.0, -0.03), at(0.4, 0.56, 0.012), WHITE);
    ring(it, at(0.0, 2.08, -0.04), Vec3::Z, 0.14, 0.014, color);
    it.plate(
        at(0.0, 2.08, -0.0385),
        &[(0.045, -0.08), (0.045, 0.08), (0.02, 0.08), (0.02, -0.08)],
        0.006,
        (DARK, DARK),
    );
    it.hoop(
        &round(at(0.0, 2.115, -0.0385), Vec3::Z, (0.038, 0.032), 12),
        0.011,
        5,
        DARK,
    );
    it.bar(
        at(-0.1, 2.18, -0.046),
        at(0.1, 1.98, -0.046),
        0.013,
        6,
        color,
    );
    for (y, wide) in [(1.86, 0.3), (1.81, 0.2), (1.77, 0.26)] {
        label(it, (0.0, y), -0.0385, (wide, 0.022), color);
    }
    settle(it);
}

/// A post that points to sights.
pub(crate) fn finger_post(it: &mut Solid, color: Color) {
    upright(
        it,
        Vec3::ZERO,
        &[
            (0.0, 0.13),
            (0.1, 0.13),
            (0.15, 0.07),
            (0.4, 0.06),
            (2.8, 0.045),
            (2.85, 0.08),
            (2.9, 0.06),
        ],
        12,
        color,
    );
    orb(it, at(0.0, 2.96, 0.0), cube(0.14), 10, BRASS);
    for (y, turn) in [(2.65, 0.0_f32), (2.5, 1.3), (2.35, 3.0), (2.2, 4.4)] {
        turned(it, at(0.0, y, 0.0), (Vec3::Y, turn), |it| {
            it.plate(
                at(0.0, 0.0, 0.0),
                &[
                    (0.05, -0.055),
                    (0.72, -0.055),
                    (0.8, 0.0),
                    (0.72, 0.055),
                    (0.05, 0.055),
                ],
                0.025,
                (color, color),
            );
            for z in [-0.0145, 0.0145] {
                it.block(at(0.36, 0.0, z), at(0.5, 0.035, 0.004), CREAM);
            }
        });
    }
    settle(it);
}

/// Lockers for bicycles.
pub(crate) fn bike_locker(it: &mut Solid, color: Color) {
    for x in [-0.95, 0.0, 0.95] {
        it.bevelled(at(x, 0.65, 0.0), at(0.92, 1.22, 1.95), 0.05, color);
        slab(
            it,
            at(x, 0.63, -0.98),
            at(0.8, 1.05, 0.03),
            shade(color, 1.3),
        );
        for (_, y, _) in each(1, 5) {
            label(it, (x, 0.95 + y * 0.05), -0.997, (0.45, 0.018), DARK);
        }
        slab(it, at(x + 0.3, 0.62, -1.01), at(0.03, 0.16, 0.04), STEEL);
        label(it, (x - 0.25, 0.45), -0.997, (0.16, 0.16), YELLOW);
    }
    slab(it, at(0.0, 0.03, 0.0), at(2.85, 0.06, 1.9), IRON);
    settle(it);
}

/// A hut for lifeguards with a ramp.
pub(crate) fn lifeguard_hut(it: &mut Solid, color: Color) {
    for (x, z) in corners(1.1, 0.95) {
        slab(it, at(x, 0.5, z), at(0.14, 1.0, 0.14), WOOD);
        rod(it, at(x, 0.1, z), at(-x * 0.9, 0.95, z), 0.03, WOOD);
    }
    slab(it, at(0.0, 1.05, 0.0), at(2.9, 0.1, 2.9), WOOD);
    it.bevelled(at(0.0, 2.1, 0.25), at(1.9, 2.0, 1.7), 0.02, color);
    slab(it, at(0.0, 3.15, 0.05), at(2.4, 0.1, 2.4), WHITE);
    slab(it, at(-0.15, 2.4, -0.61), at(1.3, 0.75, 0.05), WHITE);
    label(it, (-0.15, 2.4), -0.638, (1.18, 0.63), PANE);
    slab(it, at(0.72, 1.98, -0.61), at(0.02, 1.7, 0.03), WHITE);
    for x in [-0.965, 0.965] {
        it.block(at(x, 2.3, 0.25), at(0.03, 0.7, 1.0), WHITE);
        it.block(at(x * 1.02, 2.3, 0.25), at(0.01, 0.6, 0.9), PANE);
    }
    for (a, b) in [
        ((-1.4, -1.4), (1.4, -1.4)),
        ((-1.4, -1.4), (-1.4, 1.4)),
        ((1.4, -1.4), (1.4, 0.3)),
    ] {
        for y in [1.55, 2.0] {
            rod(it, at(a.0, y, a.1), at(b.0, y, b.1), 0.025, WHITE);
        }
    }
    for (x, z) in [
        (-1.4, -1.4),
        (0.0, -1.4),
        (1.4, -1.4),
        (-1.4, 0.0),
        (1.4, 0.3),
        (-1.4, 1.4),
    ] {
        slab(it, at(x, 1.55, z), at(0.06, 0.95, 0.06), WHITE);
    }
    turned(it, at(1.95, 0.52, 0.95), (Vec3::Z, -0.72), |it| {
        slab(it, Vec3::ZERO, at(1.55, 0.06, 0.8), WOOD)
    });
    rod(it, at(-0.8, 3.15, 0.9), at(-0.8, 4.2, 0.9), 0.02, STEEL);
    two_sided(
        it,
        &[
            at(-0.8, 4.15, 0.9),
            at(-0.8, 3.8, 0.9),
            at(-0.3, 3.85, 0.95),
            at(-0.3, 4.1, 0.95),
        ],
        YELLOW,
    );
    label(it, (0.0, 1.5), -0.603, (0.9, 0.16), RED);
    settle(it);
}
