//! Machines that stand beside a house or on it.

use super::bits::{
    CONCRETE, DARK, GREEN, RED, cube, drum, each, knob, label, label_side, orb, pull, ring, rod,
    settle, slab, turned, turns, two_sided, upright,
};
use super::parts::{PANEL_BLUE, words};
use super::{IRON, STEEL, WHITE, at};
use crate::solid::{Color, Solid, shade};
use ow_math::Vec3;
use std::f32::consts::{FRAC_PI_2, PI, TAU};

/// An outdoor unit for cooling.
pub(crate) fn cooling_unit(it: &mut Solid, color: Color) {
    slab(it, at(0.0, 0.04, 0.0), at(0.95, 0.08, 0.95), CONCRETE);
    it.bevelled(at(0.0, 0.48, 0.0), at(0.8, 0.78, 0.8), 0.04, color);
    for side in [0.0, FRAC_PI_2, PI, -FRAC_PI_2] {
        turned(it, at(0.0, 0.48, 0.0), (Vec3::Y, side), |it| {
            label(it, (0.0, -0.02), -0.4, (0.64, 0.62), DARK);
            for (_, y, _) in each(1, 11) {
                it.block(
                    at(0.0, y * 0.056 - 0.02, -0.404),
                    at(0.66, 0.022, 0.014),
                    color,
                );
            }
        });
    }
    drum(it, at(0.0, 0.865, 0.0), (0.33, 0.015), DARK);
    for radius in [0.1, 0.18, 0.26, 0.33] {
        ring(it, at(0.0, 0.895, 0.0), Vec3::Y, radius, 0.006, color);
    }
    for (sin, cos, _) in turns(4) {
        rod(
            it,
            at(0.0, 0.895, 0.0),
            at(sin * 0.34, 0.895, cos * 0.34),
            0.007,
            color,
        );
    }
    it.pipe(
        &[
            at(0.36, 0.2, 0.41),
            at(0.36, 0.2, 0.5),
            at(0.36, 0.3, 0.52),
            at(0.36, 0.9, 0.52),
        ],
        0.022,
        6,
        DARK,
    );
}

/// A cooler for a window.
pub(crate) fn window_cooler(it: &mut Solid, color: Color) {
    it.bevelled(at(0.0, 0.2, 0.1), at(0.6, 0.4, 0.5), 0.015, color);
    it.bevelled(
        at(0.0, 0.2, -0.16),
        at(0.66, 0.44, 0.04),
        0.012,
        shade(color, 1.1),
    );
    for (_, y, _) in each(1, 7) {
        it.block(
            at(0.07, 0.17 + y * 0.035, -0.184),
            at(0.46, 0.014, 0.01),
            DARK,
        );
    }
    label(it, (-0.25, 0.22), -0.181, (0.1, 0.3), DARK);
    for y in [0.14, 0.25] {
        knob(it, (-0.25, y), -0.183, 0.03, STEEL);
    }
    label(it, (-0.25, 0.33), -0.184, (0.07, 0.03), GREEN);
    for x in [-0.302, 0.302] {
        for (_, y, _) in each(1, 5) {
            label_side(it, x, (0.2 + y * 0.05, 0.18), (0.24, 0.02), DARK);
        }
    }
    settle(it);
}

/// A large propane tank.
pub(crate) fn propane_tank(it: &mut Solid, color: Color) {
    it.turned(
        (at(-1.1, 0.75, 0.0), Vec3::X),
        &[
            (0.0, 0.05),
            (0.06, 0.28),
            (0.18, 0.43),
            (0.36, 0.5),
            (1.84, 0.5),
            (2.02, 0.43),
            (2.14, 0.28),
            (2.2, 0.05),
        ],
        20,
        color,
    );
    for x in [-0.65, 0.65] {
        slab(it, at(x, 0.15, 0.0), at(0.16, 0.3, 0.8), CONCRETE);
        slab(it, at(x, 0.32, 0.0), at(0.12, 0.1, 0.62), STEEL);
    }
    upright(
        it,
        at(0.0, 1.22, 0.0),
        &[(0.0, 0.17), (0.16, 0.17), (0.22, 0.1)],
        14,
        shade(color, 0.85),
    );
    words(it, at(0.0, 0.8, -0.5), 0.14, "PROPANE", RED);
    it.pipe(
        &[at(0.2, 1.24, 0.0), at(0.35, 1.3, 0.0), at(0.55, 1.28, 0.0)],
        0.015,
        6,
        [0.5, 0.2, 0.08, 1.0],
    );
}

/// A generator for power cuts.
pub(crate) fn standby_generator(it: &mut Solid, color: Color) {
    slab(it, at(0.0, 0.05, 0.0), at(1.4, 0.1, 0.85), CONCRETE);
    it.bevelled(at(0.0, 0.45, 0.0), at(1.22, 0.7, 0.66), 0.03, color);
    it.bevelled(
        at(0.0, 0.83, 0.0),
        at(1.28, 0.1, 0.72),
        0.03,
        shade(color, 0.8),
    );
    for (x, _, _) in each(9, 1) {
        it.block(
            at(-0.3 + x * 0.05, 0.45, -0.334),
            at(0.025, 0.4, 0.008),
            DARK,
        );
    }
    words(it, at(0.28, 0.62, -0.333), 0.07, "STANDBY", DARK);
    pull(it, (0.3, 0.38), (0.42, 0.38), -0.33, IRON);
    orb(
        it,
        at(0.52, 0.5, -0.335),
        cube(0.035),
        7,
        [0.05, 0.9, 0.2, 1.0],
    );
    for (_, y, _) in each(1, 5) {
        label_side(it, -0.612, (0.45 + y * 0.08, 0.0), (0.42, 0.035), DARK);
    }
}

/// A pump and a filter for a pool.
pub(crate) fn pool_pump(it: &mut Solid, color: Color) {
    slab(it, at(0.0, 0.03, 0.0), at(1.5, 0.06, 0.8), CONCRETE);
    upright(
        it,
        at(0.42, 0.06, 0.0),
        &[
            (0.0, 0.22),
            (0.08, 0.27),
            (0.45, 0.28),
            (0.5, 0.31),
            (0.56, 0.31),
            (0.62, 0.28),
            (0.78, 0.2),
            (0.86, 0.06),
        ],
        18,
        [0.45, 0.42, 0.33, 1.0],
    );
    it.turned(
        (at(0.42, 0.9, 0.0), Vec3::Y),
        &[(0.0, 0.05), (0.05, 0.05)],
        10,
        color,
    );
    it.turned(
        (at(0.37, 0.97, 0.0), -Vec3::Z),
        &[(-0.02, 0.05), (0.02, 0.05)],
        12,
        WHITE,
    );
    it.turned(
        (at(-0.55, 0.24, 0.0), Vec3::X),
        &[
            (0.0, 0.09),
            (0.03, 0.12),
            (0.36, 0.12),
            (0.4, 0.15),
            (0.5, 0.15),
        ],
        14,
        color,
    );
    upright(
        it,
        at(0.02, 0.1, 0.0),
        &[(0.0, 0.11), (0.28, 0.13), (0.34, 0.14), (0.38, 0.11)],
        14,
        color,
    );
    slab(it, at(-0.35, 0.1, 0.0), at(0.4, 0.06, 0.22), color);
    it.pipe(
        &[
            at(-0.1, 0.38, 0.0),
            at(-0.1, 0.62, 0.0),
            at(-0.06, 0.68, 0.0),
            at(0.12, 0.68, 0.0),
            at(0.2, 0.66, 0.0),
        ],
        0.03,
        8,
        WHITE,
    );
    it.pipe(
        &[
            at(0.02, 0.3, -0.1),
            at(0.02, 0.3, -0.28),
            at(0.02, 0.24, -0.33),
            at(0.02, 0.06, -0.33),
        ],
        0.03,
        8,
        WHITE,
    );
}

/// A solar water heater.
pub(crate) fn roof_water_heater(it: &mut Solid, color: Color) {
    it.turned(
        (at(-0.9, 1.25, 0.55), Vec3::X),
        &[(0.0, 0.18), (0.05, 0.24), (1.75, 0.24), (1.8, 0.18)],
        16,
        color,
    );
    turned(it, at(0.0, 0.62, -0.1), (Vec3::X, -0.75), |it| {
        for (x, _, _) in each(14, 1) {
            it.turned(
                (at(x * 0.115, 0.0, -0.78), Vec3::Z),
                &[(0.0, 0.01), (0.04, 0.04), (1.55, 0.04)],
                8,
                PANEL_BLUE,
            );
        }
        slab(it, at(0.0, -0.02, -0.78), at(1.7, 0.08, 0.06), color);
        for x in [-0.85, 0.85] {
            slab(it, at(x, -0.06, 0.0), at(0.05, 0.05, 1.6), STEEL);
        }
    });
    for x in [-0.85, 0.85] {
        rod(it, at(x, 0.0, 0.6), at(x, 1.1, 0.55), 0.022, STEEL);
        rod(it, at(x, 0.02, -0.7), at(x, 0.02, 0.6), 0.02, STEEL);
    }
    settle(it);
}

/// A battery for a house with solar panels.
pub(crate) fn home_battery(it: &mut Solid, color: Color) {
    it.bevelled(at(0.0, 0.62, 0.0), at(0.76, 1.15, 0.16), 0.05, color);
    it.bevelled(
        at(0.0, 0.62, -0.085),
        at(0.7, 1.09, 0.02),
        0.008,
        shade(color, 1.15),
    );
    label(it, (0.3, 0.62), -0.097, (0.012, 1.0), [0.1, 0.8, 0.3, 1.0]);
    slab(it, at(0.0, 0.03, 0.0), at(0.6, 0.06, 0.13), IRON);
    it.bevelled(
        at(0.58, 1.05, 0.02),
        at(0.24, 0.36, 0.12),
        0.015,
        shade(color, 0.85),
    );
    rod(it, at(0.38, 1.05, 0.02), at(0.48, 1.05, 0.02), 0.018, STEEL);
    rod(it, at(0.58, 1.2, 0.02), at(0.58, 1.5, 0.02), 0.018, STEEL);
    settle(it);
}

/// A satellite dish for television.
pub(crate) fn satellite_dish(it: &mut Solid, color: Color) {
    slab(it, at(0.0, 0.02, 0.0), at(0.3, 0.04, 0.3), STEEL);
    it.pipe(
        &[
            at(0.0, 0.0, 0.0),
            at(0.0, 0.38, 0.0),
            at(0.0, 0.48, -0.03),
            at(0.0, 0.54, -0.1),
        ],
        0.024,
        8,
        STEEL,
    );
    turned(it, at(0.0, 0.62, -0.1), (Vec3::X, 0.5), |it| {
        it.turned(
            (at(0.0, 0.0, 0.03), -Vec3::Z),
            &[
                (0.0, 0.05),
                (0.02, 0.15),
                (0.06, 0.27),
                (0.12, 0.37),
                (0.13, 0.37),
                (0.075, 0.27),
                (0.035, 0.15),
                (0.02, 0.04),
            ],
            22,
            color,
        );
        rod(
            it,
            at(0.0, -0.33, -0.06),
            at(0.0, -0.16, -0.48),
            0.012,
            STEEL,
        );
        it.turned(
            (at(0.0, -0.16, -0.5), at(0.0, 0.35, 1.0)),
            &[(0.0, 0.03), (0.12, 0.022)],
            9,
            WHITE,
        );
        slab(it, at(0.0, -0.03, 0.06), at(0.12, 0.16, 0.06), STEEL);
    });
}

/// A vent that turns in the wind.
pub(crate) fn roof_vent(it: &mut Solid, color: Color) {
    slab(
        it,
        at(0.0, 0.02, 0.0),
        at(0.52, 0.04, 0.52),
        shade(color, 0.8),
    );
    upright(
        it,
        Vec3::ZERO,
        &[(0.04, 0.16), (0.22, 0.15)],
        16,
        shade(color, 0.85),
    );
    for (sin, cos, number) in turns(18) {
        let (next, side) = ((f32::from(number) + 1.2) / 18.0 * TAU).sin_cos();
        let place = |s: f32, c: f32, out: f32, up: f32| at(s * out, up, -c * out);
        let (a, b) = (place(sin, -cos, 0.15, 0.22), place(sin, -cos, 0.24, 0.36));
        let (c, d) = (
            place(next, side, 0.215, 0.36),
            place(next, side, 0.13, 0.22),
        );
        let (e, f) = (place(sin, -cos, 0.13, 0.5), place(next, side, 0.11, 0.5));
        two_sided(it, &[a, b, c], color);
        two_sided(it, &[a, c, d], color);
        two_sided(it, &[b, e, f], shade(color, 1.15));
        two_sided(it, &[b, f, c], shade(color, 1.15));
    }
    upright(
        it,
        at(0.0, 0.49, 0.0),
        &[(0.0, 0.14), (0.02, 0.14), (0.05, 0.05)],
        16,
        color,
    );
    drum(it, at(0.0, 0.2, 0.0), (0.12, 0.3), DARK);
}
