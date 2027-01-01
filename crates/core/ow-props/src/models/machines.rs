//! Machines for building.

use super::bits::{
    BLUE, DARK, EARTH, GREEN, ORANGE, RED, YELLOW, corners, cube, drum, each, orb, ring, rod,
    settle, slab, stone_as, turned, turns, two_sided, upright, wheel,
};
use super::{IRON, RUBBER, STEEL, WHITE, at};
use crate::solid::{Color, Solid, round};
use ow_math::Vec3;
use std::f32::consts::FRAC_PI_2;

/// A small digger.
pub(crate) fn mini_digger(it: &mut Solid, color: Color) {
    for x in [-0.55, 0.55] {
        let track: Vec<(f32, f32)> = round(Vec3::ZERO, Vec3::Z, (0.75, 0.22), 14)
            .into_iter()
            .map(|p| (p.x.signum() * p.x.abs().powf(0.6) * 0.84, p.y + 0.22))
            .collect();
        turned(it, at(x, 0.0, 0.0), (Vec3::Y, FRAC_PI_2), |it| {
            it.plate(Vec3::ZERO, &track, 0.28, (IRON, RUBBER))
        });
        for z in [-0.5, 0.0, 0.5] {
            it.turned(
                (at(x - 0.15, 0.2, z), Vec3::X),
                &[(0.0, 0.1), (0.3, 0.1)],
                10,
                STEEL,
            );
        }
    }
    slab(it, at(0.0, 0.3, 0.0), at(0.9, 0.18, 0.6), IRON);
    drum(it, at(0.0, 0.38, 0.0), (0.36, 0.1), IRON);
    it.bevelled(at(0.0, 0.66, 0.3), at(1.15, 0.42, 1.0), 0.08, color);
    it.bevelled(at(0.0, 0.95, 0.55), at(1.1, 0.34, 0.5), 0.08, color);
    slab(it, at(-0.12, 0.92, 0.1), at(0.5, 0.14, 0.45), DARK);
    slab(it, at(-0.12, 1.2, 0.32), at(0.48, 0.5, 0.12), DARK);
    for (x, z) in [(-0.5, -0.1), (0.3, -0.1), (-0.5, 0.7), (0.3, 0.7)] {
        rod(it, at(x, 0.85, z), at(x, 2.1, z), 0.028, IRON);
    }
    slab(it, at(-0.1, 2.13, 0.3), at(0.95, 0.07, 1.0), color);
    for x in [-0.32, 0.1] {
        rod(it, at(x, 0.9, -0.12), at(x, 1.22, -0.18), 0.015, IRON);
        orb(it, at(x, 1.24, -0.18), cube(0.05), 7, RED);
    }
    for (from, to, thick) in [
        (at(0.42, 0.7, -0.2), at(0.42, 1.95, -1.05), 0.17),
        (at(0.42, 1.95, -1.05), at(0.42, 1.0, -1.85), 0.13),
    ] {
        let along = to - from;
        let tilt = (-along.z).atan2(along.y);
        turned(it, (from + to) * 0.5, (Vec3::X, -tilt), |it| {
            slab(it, Vec3::ZERO, at(0.13, along.length() + 0.1, thick), color)
        });
    }
    rod(
        it,
        at(0.42, 0.75, -0.55),
        at(0.42, 1.45, -0.85),
        0.035,
        STEEL,
    );
    rod(
        it,
        at(0.42, 1.85, -0.75),
        at(0.42, 1.75, -1.35),
        0.03,
        STEEL,
    );
    turned(it, at(0.42, 0.78, -1.78), (Vec3::Y, FRAC_PI_2), |it| {
        it.plate(
            Vec3::ZERO,
            &[
                (-0.1, 0.25),
                (-0.28, 0.0),
                (-0.2, -0.22),
                (0.05, -0.28),
                (0.16, -0.12),
            ],
            0.42,
            (IRON, IRON),
        );
    });
    slab(it, at(0.0, 0.25, 1.0), at(1.4, 0.34, 0.07), color);
    for x in [-0.4, 0.4] {
        slab(it, at(x, 0.27, 0.8), at(0.08, 0.1, 0.45), color);
    }
    settle(it);
}

/// A small dumper.
pub(crate) fn site_dumper(it: &mut Solid, color: Color) {
    for (x, z) in corners(0.62, 0.7) {
        wheel(it, at(x, 0.38, z), (0.38, 0.26), YELLOW);
    }
    slab(it, at(0.0, 0.48, 0.1), at(0.7, 0.24, 2.1), IRON);
    it.bevelled(at(0.0, 0.85, 0.85), at(1.0, 0.55, 0.85), 0.07, color);
    slab(it, at(0.0, 1.08, 0.35), at(0.5, 0.12, 0.4), DARK);
    slab(it, at(0.0, 1.3, 0.55), at(0.48, 0.4, 0.1), DARK);
    rod(it, at(0.0, 0.7, -0.02), at(0.0, 1.25, 0.08), 0.025, IRON);
    ring(
        it,
        at(0.0, 1.27, 0.09),
        at(0.0, 1.0, 0.5),
        0.16,
        0.014,
        RUBBER,
    );
    it.pipe(
        &[
            at(-0.45, 1.0, 1.0),
            at(-0.45, 2.0, 1.0),
            at(-0.38, 2.1, 1.0),
            at(0.38, 2.1, 1.0),
            at(0.45, 2.0, 1.0),
            at(0.45, 1.0, 1.0),
        ],
        0.035,
        8,
        IRON,
    );
    let side = [(-0.1, 0.0), (-0.75, 0.2), (-1.05, 0.68), (0.18, 0.72)];
    for x in [-0.58, 0.58] {
        turned(it, at(x, 0.62, -0.3), (Vec3::Y, -FRAC_PI_2), |it| {
            it.plate(Vec3::ZERO, &side, 0.04, (color, color))
        });
    }
    for (a, b) in [(side[0], side[1]), (side[1], side[2]), (side[3], side[0])] {
        two_sided(
            it,
            &[
                at(-0.58, 0.62 + a.1, -0.3 + a.0),
                at(0.58, 0.62 + a.1, -0.3 + a.0),
                at(0.58, 0.62 + b.1, -0.3 + b.0),
                at(-0.58, 0.62 + b.1, -0.3 + b.0),
            ],
            color,
        );
    }
    stone_as(
        it,
        at(0.0, 1.22, -0.72),
        at(1.1, 0.45, 1.0),
        (3, 12, 0.14),
        EARTH,
    );
    settle(it);
}

/// A forklift.
pub(crate) fn forklift(it: &mut Solid, color: Color) {
    for (x, z, r) in [
        (-0.48, -0.55, 0.3),
        (0.48, -0.55, 0.3),
        (-0.45, 0.65, 0.24),
        (0.45, 0.65, 0.24),
    ] {
        wheel(it, at(x, r, z), (r, 0.2), STEEL);
    }
    it.bevelled(at(0.0, 0.55, 0.15), at(0.85, 0.5, 1.5), 0.05, color);
    it.bevelled(at(0.0, 0.7, 0.88), at(1.0, 0.75, 0.42), 0.1, IRON);
    slab(it, at(0.0, 0.88, 0.3), at(0.5, 0.16, 0.5), DARK);
    slab(it, at(0.0, 1.15, 0.55), at(0.48, 0.5, 0.12), DARK);
    for (x, z) in corners(0.44, 0.48) {
        rod(
            it,
            at(x, 0.8, z),
            at(x * 0.95, 2.05, z * 0.8 + 0.08),
            0.028,
            IRON,
        );
    }
    for (_, z, _) in each(1, 6) {
        slab(
            it,
            at(0.0, 2.06, 0.08 + z * 0.15),
            at(0.9, 0.04, 0.05),
            IRON,
        );
    }
    for x in [-0.43, 0.43] {
        slab(it, at(x, 2.06, 0.08), at(0.06, 0.05, 0.86), IRON);
    }
    rod(it, at(0.0, 0.8, -0.35), at(0.0, 1.15, -0.18), 0.025, IRON);
    ring(
        it,
        at(0.0, 1.17, -0.17),
        at(0.0, 1.0, 0.5),
        0.15,
        0.013,
        RUBBER,
    );
    for x in [-0.28, 0.28] {
        slab(it, at(x, 1.15, -0.9), at(0.09, 2.1, 0.12), IRON);
        slab(it, at(x * 0.95, 0.1, -1.5), at(0.11, 0.045, 1.05), STEEL);
        slab(it, at(x * 0.95, 0.35, -0.99), at(0.11, 0.5, 0.045), STEEL);
    }
    for y in [0.3, 0.55, 1.4, 2.15] {
        slab(it, at(0.0, y, -0.92), at(0.75, 0.07, 0.08), IRON);
    }
    drum(it, at(0.0, 2.08, 0.3), (0.05, 0.1), ORANGE);
    settle(it);
}

/// A lift on crossed arms.
pub(crate) fn scissor_lift(it: &mut Solid, color: Color) {
    for (x, z) in corners(0.38, 0.62) {
        wheel(it, at(x, 0.18, z), (0.18, 0.12), WHITE);
    }
    it.bevelled(at(0.0, 0.34, 0.0), at(0.74, 0.3, 1.8), 0.04, color);
    for level in 0..3_u8 {
        let low = 0.52 + 0.42 * f32::from(level);
        for x in [-0.3, 0.3] {
            for side in [-1.0_f32, 1.0] {
                rod(
                    it,
                    at(x + 0.03 * side, low, -0.75 * side),
                    at(x + 0.03 * side, low + 0.42, 0.75 * side),
                    0.03,
                    ORANGE,
                );
            }
        }
        for z in [-0.75, 0.0, 0.75] {
            rod(
                it,
                at(-0.33, low + if z == 0.0 { 0.21 } else { 0.0 }, z),
                at(0.33, low + if z == 0.0 { 0.21 } else { 0.0 }, z),
                0.025,
                IRON,
            );
        }
    }
    slab(it, at(0.0, 1.83, 0.0), at(0.78, 0.1, 1.85), color);
    for (x, z) in [
        (-0.36, -0.9),
        (0.36, -0.9),
        (-0.36, 0.0),
        (0.36, 0.0),
        (-0.36, 0.9),
        (0.36, 0.9),
    ] {
        rod(it, at(x, 1.85, z), at(x, 2.9, z), 0.02, STEEL);
    }
    for y in [2.38, 2.9] {
        it.hoop(
            &[
                at(-0.36, y, -0.9),
                at(-0.36, y, 0.9),
                at(0.36, y, 0.9),
                at(0.36, y, -0.9),
            ],
            0.02,
            6,
            STEEL,
        );
    }
    slab(it, at(0.22, 2.75, -0.95), at(0.24, 0.28, 0.12), YELLOW);
    settle(it);
}

/// A road roller.
pub(crate) fn road_roller(it: &mut Solid, color: Color) {
    for z in [-0.85, 0.85] {
        it.turned(
            (at(-0.6, 0.42, z), Vec3::X),
            &[(0.0, 0.4), (0.02, 0.42), (1.18, 0.42), (1.2, 0.4)],
            22,
            STEEL,
        );
        for x in [-0.64, 0.64] {
            slab(it, at(x, 0.55, z * 0.9), at(0.06, 0.28, 0.55), color);
        }
    }
    it.bevelled(at(0.0, 0.85, 0.75), at(1.25, 0.5, 1.15), 0.08, color);
    it.bevelled(at(0.0, 0.8, -0.65), at(1.25, 0.4, 0.95), 0.08, color);
    slab(it, at(0.0, 0.62, 0.0), at(0.9, 0.3, 0.6), IRON);
    slab(it, at(0.0, 1.05, 0.2), at(0.5, 0.14, 0.42), DARK);
    slab(it, at(0.0, 1.32, 0.42), at(0.48, 0.45, 0.1), DARK);
    rod(it, at(0.0, 0.9, -0.3), at(0.0, 1.35, -0.18), 0.025, IRON);
    ring(
        it,
        at(0.0, 1.37, -0.17),
        at(0.0, 1.0, 0.45),
        0.17,
        0.014,
        RUBBER,
    );
    for (x, z) in [(-0.55, 0.55), (0.55, 0.55), (-0.55, -0.35), (0.55, -0.35)] {
        rod(it, at(x, 0.95, z), at(x, 2.25, z), 0.03, IRON);
    }
    slab(it, at(0.0, 2.28, 0.1), at(1.3, 0.07, 1.25), color);
    drum(it, at(0.0, 2.31, 0.1), (0.06, 0.12), ORANGE);
    settle(it);
}

/// A plate that beats the ground.
pub(crate) fn plate_compactor(it: &mut Solid, color: Color) {
    slab(it, at(0.0, 0.05, 0.0), at(0.48, 0.05, 0.5), IRON);
    for z in [-0.26, 0.26] {
        turned(it, at(0.0, 0.09, z * 1.06), (Vec3::X, z * 2.6), |it| {
            slab(it, Vec3::ZERO, at(0.48, 0.03, 0.14), IRON)
        });
    }
    slab(it, at(0.0, 0.16, 0.0), at(0.34, 0.14, 0.34), color);
    slab(it, at(0.0, 0.34, -0.02), at(0.3, 0.2, 0.3), DARK);
    it.turned(
        (at(-0.18, 0.36, -0.02), Vec3::X),
        &[(0.0, 0.1), (0.05, 0.1)],
        12,
        STEEL,
    );
    drum(it, at(0.05, 0.44, -0.02), (0.08, 0.08), RED);
    it.pipe(
        &[
            at(-0.17, 0.2, 0.14),
            at(-0.17, 0.6, 0.45),
            at(-0.17, 0.98, 0.72),
            at(-0.1, 1.03, 0.76),
            at(0.1, 1.03, 0.76),
            at(0.17, 0.98, 0.72),
            at(0.17, 0.6, 0.45),
            at(0.17, 0.2, 0.14),
        ],
        0.016,
        8,
        color,
    );
    it.bar(
        at(-0.09, 1.03, 0.76),
        at(0.09, 1.03, 0.76),
        0.022,
        8,
        RUBBER,
    );
    settle(it);
}

/// A jackhammer.
pub(crate) fn jackhammer(it: &mut Solid, color: Color) {
    it.turned(
        (at(0.0, 0.0, 0.0), Vec3::Y),
        &[(0.0, 0.006), (0.08, 0.02), (0.42, 0.02)],
        9,
        STEEL,
    );
    upright(
        it,
        at(0.0, 0.38, 0.0),
        &[
            (0.0, 0.04),
            (0.05, 0.06),
            (0.16, 0.06),
            (0.18, 0.075),
            (0.5, 0.075),
            (0.58, 0.05),
        ],
        14,
        color,
    );
    for y in [0.6, 0.66, 0.72] {
        ring(it, at(0.0, y, 0.0), Vec3::Y, 0.077, 0.007, IRON);
    }
    for side in [-1.0_f32, 1.0] {
        it.pipe(
            &[
                at(side * 0.03, 0.9, 0.0),
                at(side * 0.1, 1.0, 0.0),
                at(side * 0.24, 1.02, 0.0),
            ],
            0.019,
            8,
            IRON,
        );
        it.bar(
            at(side * 0.12, 1.014, 0.0),
            at(side * 0.25, 1.022, 0.0),
            0.025,
            8,
            RUBBER,
        );
    }
    it.pipe(
        &[
            at(0.0, 0.88, 0.05),
            at(0.02, 0.85, 0.16),
            at(0.08, 0.5, 0.24),
            at(0.05, 0.1, 0.28),
            at(-0.1, 0.02, 0.3),
        ],
        0.014,
        7,
        YELLOW,
    );
    settle(it);
}

/// An air compressor.
pub(crate) fn air_compressor(it: &mut Solid, color: Color) {
    it.turned(
        (at(-0.5, 0.36, 0.0), Vec3::X),
        &[
            (0.0, 0.1),
            (0.05, 0.19),
            (0.12, 0.22),
            (0.88, 0.22),
            (0.95, 0.19),
            (1.0, 0.1),
        ],
        18,
        color,
    );
    for x in [-0.3, 0.3] {
        slab(it, at(x, 0.1, 0.0), at(0.05, 0.2, 0.3), IRON);
    }
    wheel(it, at(0.3, 0.12, 0.2), (0.12, 0.05), STEEL);
    wheel(it, at(0.3, 0.12, -0.2), (0.12, 0.05), STEEL);
    slab(it, at(0.0, 0.59, 0.0), at(0.7, 0.03, 0.28), IRON);
    it.turned(
        (at(0.02, 0.72, 0.0), Vec3::X),
        &[(0.0, 0.1), (0.02, 0.12), (0.28, 0.12), (0.3, 0.1)],
        14,
        BLUE,
    );
    for (_, y, _) in each(1, 5) {
        it.block(at(-0.2, 0.74 + y * 0.045, 0.0), at(0.2, 0.02, 0.2), STEEL);
    }
    it.block(at(-0.2, 0.74, 0.0), at(0.15, 0.24, 0.15), IRON);
    ring(it, at(-0.05, 0.74, 0.0), Vec3::X, 0.14, 0.012, IRON);
    for x in [-0.42, -0.34] {
        it.turned(
            (at(x, 0.63, -0.1), -Vec3::Z),
            &[(0.0, 0.035), (0.03, 0.035)],
            10,
            WHITE,
        );
    }
    it.pipe(
        &[
            at(0.48, 0.45, -0.05),
            at(0.62, 0.62, -0.1),
            at(0.62, 0.62, 0.1),
            at(0.48, 0.45, 0.05),
        ],
        0.014,
        7,
        IRON,
    );
    settle(it);
}

/// A drill on a stand.
pub(crate) fn column_drill(it: &mut Solid, color: Color) {
    slab(it, at(0.0, 0.03, 0.0), at(0.32, 0.06, 0.5), IRON);
    rod(it, at(0.0, 0.05, 0.14), at(0.0, 1.6, 0.14), 0.045, STEEL);
    slab(it, at(0.0, 0.88, -0.02), at(0.34, 0.05, 0.34), IRON);
    slab(it, at(0.0, 0.84, 0.13), at(0.14, 0.14, 0.14), IRON);
    it.bevelled(at(0.0, 1.5, 0.02), at(0.26, 0.28, 0.56), 0.04, color);
    drum(it, at(0.0, 1.24, 0.26), (0.1, 0.26), DARK);
    upright(
        it,
        at(0.0, 1.14, -0.13),
        &[
            (0.0, 0.02),
            (0.04, 0.035),
            (0.14, 0.035),
            (0.14, 0.05),
            (0.24, 0.05),
        ],
        12,
        STEEL,
    );
    it.bar(at(0.0, 0.98, -0.13), at(0.0, 1.15, -0.13), 0.008, 6, STEEL);
    for (sin, cos, _) in turns(3) {
        rod(
            it,
            at(0.14, 1.42, -0.05),
            at(0.2, 1.42 + cos * 0.2, -0.05 + sin * 0.2),
            0.008,
            STEEL,
        );
        orb(
            it,
            at(0.2, 1.42 + cos * 0.2, -0.05 + sin * 0.2),
            cube(0.045),
            8,
            RED,
        );
    }
    for (x, tone) in [(-0.05, GREEN), (0.05, RED)] {
        it.turned(
            (at(x, 1.5, -0.26), -Vec3::Z),
            &[(0.0, 0.022), (0.015, 0.02)],
            9,
            tone,
        );
    }
    settle(it);
}
