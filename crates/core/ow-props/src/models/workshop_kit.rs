//! What a garage and a workshop have.

use super::bits::{
    BLUE, BRASS, DARK, RED, YELLOW, chain_link, corners, cube, drum, each, knob, label, orb, ring,
    rod, settle, slab, turned, turns, upright, wheel,
};
use super::{IRON, RUBBER, STEEL, WHITE, WOOD, at};
use crate::solid::{Color, Solid, round, shade};
use ow_math::Vec3;
use std::f32::consts::FRAC_PI_2;

/// A stack of tyres.
pub(crate) fn tyre_stack(it: &mut Solid, color: Color) {
    for row in 0..5_u8 {
        let (sin, cos) = (f32::from(row) * 2.2).sin_cos();
        it.hoop(
            &round(
                at(sin * 0.03, 0.11 + 0.205 * f32::from(row), cos * 0.03),
                Vec3::Y,
                (0.24, 0.24),
                20,
            ),
            0.103,
            10,
            shade(color, 1.0 + 0.4 * f32::from(row % 2)),
        );
    }
    turned(it, at(0.36, 0.31, -0.3), (Vec3::Z, 0.28), |it| {
        it.hoop(
            &round(Vec3::ZERO, Vec3::X, (0.22, 0.22), 20),
            0.095,
            9,
            color,
        );
        ring(it, at(0.06, 0.0, 0.0), Vec3::X, 0.21, 0.006, WHITE);
    });
    settle(it);
}

/// A hoist for engines.
pub(crate) fn engine_hoist(it: &mut Solid, color: Color) {
    for x in [-0.42, 0.42] {
        slab(it, at(x, 0.12, -0.35), at(0.07, 0.07, 1.5), color);
        for z in [-1.05, 0.35] {
            wheel(it, at(x, 0.05, z), (0.05, 0.04), STEEL);
        }
    }
    slab(it, at(0.0, 0.12, 0.38), at(0.92, 0.07, 0.08), color);
    slab(it, at(0.0, 0.85, 0.36), at(0.09, 1.5, 0.09), color);
    turned(it, at(0.0, 1.75, -0.25), (Vec3::X, 0.16), |it| {
        slab(it, Vec3::ZERO, at(0.08, 0.08, 1.5), color)
    });
    rod(it, at(0.0, 0.7, 0.28), at(0.0, 1.66, -0.1), 0.035, IRON);
    for number in 0..5_u8 {
        chain_link(
            it,
            at(0.0, 1.82 - 0.07 * f32::from(number), -0.93),
            if number % 2 == 0 { Vec3::X } else { Vec3::Z },
            STEEL,
        );
    }
    it.bevelled(at(0.0, 1.2, -0.93), at(0.42, 0.42, 0.5), 0.05, IRON);
    for z in [-1.1, -0.98, -0.86, -0.74] {
        it.bar(at(-0.2, 1.3, z), at(-0.32, 1.1, z), 0.025, 7, BRASS);
    }
    drum(it, at(0.0, 1.4, -0.93), (0.13, 0.06), STEEL);
    settle(it);
}

/// A jack on wheels.
pub(crate) fn trolley_jack(it: &mut Solid, color: Color) {
    for x in [-0.13, 0.13] {
        slab(it, at(x, 0.1, 0.0), at(0.03, 0.1, 0.62), color);
        wheel(it, at(x * 1.15, 0.045, -0.26), (0.045, 0.04), STEEL);
        wheel(it, at(x * 1.1, 0.035, 0.27), (0.035, 0.03), STEEL);
    }
    slab(it, at(0.0, 0.12, 0.12), at(0.24, 0.12, 0.24), IRON);
    turned(it, at(0.0, 0.2, -0.1), (Vec3::X, 0.35), |it| {
        slab(it, Vec3::ZERO, at(0.11, 0.05, 0.42), color)
    });
    drum(it, at(0.0, 0.26, -0.27), (0.055, 0.04), RUBBER);
    rod(it, at(0.0, 0.16, 0.24), at(0.0, 0.9, 0.72), 0.014, STEEL);
    it.bar(at(0.0, 0.76, 0.628), at(0.0, 0.92, 0.733), 0.021, 8, RUBBER);
    settle(it);
}

/// A pressure washer.
pub(crate) fn pressure_washer(it: &mut Solid, color: Color) {
    for x in [-0.17, 0.17] {
        wheel(it, at(x, 0.12, 0.1), (0.12, 0.06), YELLOW);
    }
    it.bevelled(at(0.0, 0.32, 0.03), at(0.28, 0.5, 0.26), 0.06, color);
    it.bevelled(at(0.0, 0.16, -0.06), at(0.3, 0.22, 0.22), 0.04, DARK);
    it.pipe(
        &[
            at(-0.1, 0.5, 0.12),
            at(-0.1, 0.86, 0.16),
            at(-0.05, 0.9, 0.165),
            at(0.05, 0.9, 0.165),
            at(0.1, 0.86, 0.16),
            at(0.1, 0.5, 0.12),
        ],
        0.014,
        8,
        IRON,
    );
    it.pipe(
        &[
            at(0.0, 0.14, -0.16),
            at(0.12, 0.05, -0.34),
            at(0.34, 0.02, -0.28),
            at(0.4, 0.02, 0.0),
            at(0.3, 0.1, 0.12),
            at(0.22, 0.4, 0.06),
        ],
        0.011,
        7,
        DARK,
    );
    rod(it, at(0.2, 0.42, 0.05), at(0.2, 0.95, 0.05), 0.011, STEEL);
    slab(it, at(0.2, 0.38, 0.03), at(0.035, 0.16, 0.06), YELLOW);
    knob(it, (0.0, 0.46), -0.1, 0.03, RED);
    settle(it);
}

/// A leaf blower.
pub(crate) fn leaf_blower(it: &mut Solid, color: Color) {
    it.turned(
        (at(-0.06, 0.14, 0.22), Vec3::X),
        &[(0.0, 0.1), (0.02, 0.13), (0.1, 0.13), (0.12, 0.1)],
        16,
        color,
    );
    it.bevelled(at(0.0, 0.18, 0.32), at(0.13, 0.17, 0.16), 0.03, DARK);
    it.turned(
        (at(0.0, 0.1, 0.16), at(0.0, -0.12, -1.0)),
        &[
            (0.0, 0.055),
            (0.35, 0.05),
            (0.36, 0.042),
            (0.8, 0.036),
            (0.8, 0.03),
        ],
        14,
        IRON,
    );
    it.pipe(
        &[
            at(0.0, 0.25, 0.14),
            at(0.0, 0.33, 0.17),
            at(0.0, 0.34, 0.28),
            at(0.0, 0.27, 0.35),
        ],
        0.016,
        8,
        DARK,
    );
    settle(it);
}

/// A chainsaw.
pub(crate) fn chainsaw(it: &mut Solid, color: Color) {
    it.bevelled(at(0.0, 0.12, 0.12), at(0.17, 0.18, 0.28), 0.03, color);
    it.bevelled(at(0.0, 0.2, 0.14), at(0.13, 0.06, 0.2), 0.02, DARK);
    turned(it, at(0.06, 0.09, 0.0), (Vec3::Y, FRAC_PI_2), |it| {
        it.plate(
            Vec3::ZERO,
            &[
                (0.0, 0.035),
                (0.38, 0.035),
                (0.42, 0.0),
                (0.38, -0.035),
                (0.0, -0.035),
            ],
            0.008,
            (STEEL, DARK),
        );
        for (x, _, _) in each(12, 1) {
            for y in [-0.038, 0.038] {
                it.block(at(0.19 + x * 0.034, y, 0.0), at(0.016, 0.01, 0.012), DARK);
            }
        }
    });
    it.pipe(
        &[
            at(-0.095, 0.08, 0.03),
            at(-0.1, 0.24, 0.02),
            at(-0.06, 0.28, 0.02),
            at(0.06, 0.28, 0.02),
            at(0.1, 0.24, 0.02),
            at(0.095, 0.1, 0.03),
        ],
        0.012,
        8,
        DARK,
    );
    it.pipe(
        &[
            at(0.0, 0.2, 0.22),
            at(0.0, 0.22, 0.34),
            at(0.0, 0.16, 0.42),
            at(0.0, 0.06, 0.38),
            at(0.0, 0.05, 0.25),
        ],
        0.015,
        8,
        DARK,
    );
    slab(it, at(0.0, 0.27, -0.06), at(0.15, 0.09, 0.012), DARK);
    settle(it);
}

/// A vise.
pub(crate) fn bench_vise(it: &mut Solid, color: Color) {
    drum(it, Vec3::ZERO, (0.1, 0.025), IRON);
    it.bevelled(at(0.0, 0.085, 0.03), at(0.11, 0.13, 0.17), 0.025, color);
    slab(it, at(0.0, 0.17, 0.0), at(0.16, 0.07, 0.05), color);
    slab(it, at(0.0, 0.17, -0.09), at(0.16, 0.07, 0.05), color);
    slab(it, at(0.0, 0.19, -0.029), at(0.15, 0.03, 0.008), STEEL);
    slab(it, at(0.0, 0.19, -0.061), at(0.15, 0.03, 0.008), STEEL);
    slab(it, at(0.0, 0.1, -0.07), at(0.06, 0.06, 0.2), color);
    it.turned(
        (at(0.0, 0.1, -0.16), -Vec3::Z),
        &[(0.0, 0.013), (0.06, 0.013), (0.06, 0.02), (0.09, 0.02)],
        10,
        STEEL,
    );
    rod(
        it,
        at(-0.1, 0.1, -0.235),
        at(0.1, 0.1, -0.235),
        0.006,
        STEEL,
    );
    for x in [-0.1, 0.1] {
        orb(it, at(x, 0.1, -0.235), cube(0.02), 7, STEEL);
    }
    settle(it);
}

/// A table saw.
pub(crate) fn table_saw(it: &mut Solid, color: Color) {
    for (x, z) in corners(0.3, 0.27) {
        rod(it, at(x * 1.25, 0.0, z * 1.25), at(x, 0.58, z), 0.018, IRON);
    }
    it.bevelled(at(0.0, 0.7, 0.0), at(0.66, 0.26, 0.6), 0.03, color);
    slab(it, at(0.0, 0.86, 0.0), at(0.86, 0.045, 0.72), STEEL);
    it.turned(
        (at(-0.003, 0.84, 0.02), Vec3::X),
        &[(0.0, 0.14), (0.006, 0.14)],
        24,
        WHITE,
    );
    it.pipe(
        &[
            at(0.0, 0.89, 0.24),
            at(0.0, 1.0, 0.18),
            at(0.0, 1.02, 0.02),
            at(0.0, 0.98, -0.1),
        ],
        0.02,
        7,
        YELLOW,
    );
    slab(it, at(0.22, 0.91, 0.0), at(0.04, 0.06, 0.74), IRON);
    it.turned(
        (at(0.0, 0.7, -0.3), -Vec3::Z),
        &[(0.0, 0.07), (0.02, 0.075)],
        14,
        IRON,
    );
    it.bar(at(0.05, 0.7, -0.32), at(0.05, 0.7, -0.37), 0.01, 7, IRON);
    label(it, (-0.22, 0.74), -0.302, (0.09, 0.06), RED);
    slab(it, at(-0.16, 0.895, -0.1), at(0.2, 0.025, 0.5), WOOD);
    settle(it);
}

/// A water heater.
pub(crate) fn water_heater(it: &mut Solid, color: Color) {
    for (sin, cos, _) in turns(3) {
        rod(
            it,
            at(sin * 0.2, 0.0, cos * 0.2),
            at(sin * 0.2, 0.08, cos * 0.2),
            0.02,
            IRON,
        );
    }
    upright(
        it,
        at(0.0, 0.07, 0.0),
        &[
            (0.0, 0.26),
            (0.02, 0.28),
            (1.35, 0.28),
            (1.42, 0.22),
            (1.44, 0.1),
        ],
        20,
        color,
    );
    for y in [0.3, 1.2] {
        ring(it, at(0.0, y, 0.0), Vec3::Y, 0.281, 0.008, STEEL);
    }
    for (x, tone) in [(-0.13, BLUE), (0.13, RED)] {
        rod(it, at(x, 1.46, 0.0), at(x, 1.62, 0.0), 0.016, BRASS);
        drum(it, at(x, 1.6, 0.0), (0.026, 0.05), tone);
        it.pipe(
            &[
                at(x, 1.64, 0.0),
                at(x, 1.78, 0.0),
                at(x, 1.83, 0.05),
                at(x, 1.83, 0.28),
            ],
            0.014,
            7,
            BRASS,
        );
    }
    slab(it, at(0.0, 0.3, -0.28), at(0.16, 0.2, 0.06), DARK);
    it.turned(
        (at(0.0, 0.32, -0.31), -Vec3::Z),
        &[(0.0, 0.035), (0.015, 0.03)],
        10,
        RED,
    );
    label(it, (0.0, 0.95), -0.284, (0.18, 0.26), YELLOW);
    settle(it);
}
