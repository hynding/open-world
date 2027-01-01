//! What stands in the yards that bring power and water to a part of a town.

use super::bits::{
    COCOA, CONCRETE, DARK, GREEN, RED, YELLOW, cube, each, knob, label, pull, ring, rod, slab,
    upright,
};
use super::parts::drawn;
use super::{IRON, STEEL, WHITE, at};
use crate::solid::{Color, Solid, shade};
use ow_math::Vec3;

/// The flash on a plate that warns of power.
fn warns(it: &mut Solid, (x, y): (f32, f32), z: f32) {
    label(it, (x, y), z, (0.26, 0.22), YELLOW);
    drawn(
        it,
        at(x, y, z - 0.005),
        &[(0.02, 0.07), (-0.025, 0.0), (0.025, 0.0), (-0.02, -0.07)],
        0.018,
        DARK,
    );
}

/// A pillar of porcelain rings with a clamp on top.
fn insulator(it: &mut Solid, foot: Vec3, high_m: f32) {
    let rings = 3_u8;
    let mut profile = vec![(0.0, 0.05)];
    for step in 0..rings {
        let up = high_m * (f32::from(step) + 0.5) / f32::from(rings);
        let half = high_m * 0.2 / f32::from(rings);
        profile.extend([(up - half, 0.05), (up, 0.1), (up + half, 0.05)]);
    }
    profile.push((high_m, 0.04));
    upright(it, foot, &profile, 8, WHITE);
    it.block(foot + at(0.0, high_m + 0.03, 0.0), cube(0.1), COCOA);
}

/// A large transformer with its coolers, as they stand in a substation.
pub(crate) fn substation_transformer(it: &mut Solid, color: Color) {
    slab(it, at(0.0, 0.1, 0.0), at(2.6, 0.2, 2.0), CONCRETE);
    for z in [-0.5, 0.5] {
        it.block(at(0.0, 0.26, z), at(2.0, 0.12, 0.14), IRON);
    }
    it.bevelled(at(0.0, 1.15, 0.0), at(1.7, 1.66, 1.1), 0.05, color);
    slab(
        it,
        at(0.0, 2.01, 0.0),
        at(1.82, 0.08, 1.2),
        shade(color, 1.15),
    );
    // The fins that cool it, along both long sides.
    for side in [-1.0_f32, 1.0] {
        for (x, _, _) in each(7, 1) {
            it.block(
                at(x * 0.2, 1.1, side * 0.74),
                at(0.05, 1.3, 0.34),
                shade(color, 0.85),
            );
        }
        for up in [0.52, 1.68] {
            rod(
                it,
                at(-0.72, up, side * 0.74),
                at(0.72, up, side * 0.74),
                0.05,
                shade(color, 0.8),
            );
        }
    }
    for x in [-0.55, 0.0, 0.55] {
        insulator(it, at(x, 2.05, -0.3), 0.7);
    }
    // The tank the oil goes up into when it is warm.
    it.turned(
        (at(-0.6, 2.45, 0.36), Vec3::X),
        &[(0.0, 0.0), (0.02, 0.2), (1.18, 0.2), (1.2, 0.0)],
        14,
        shade(color, 1.05),
    );
    for x in [-0.4, 0.4] {
        rod(it, at(x, 2.05, 0.36), at(x, 2.3, 0.36), 0.04, IRON);
    }
    it.bevelled(at(1.02, 1.0, 0.0), at(0.3, 0.9, 0.6), 0.02, STEEL);
    warns(it, (0.0, 1.3), -0.92);
}

/// A steel frame that the lines come down to.
pub(crate) fn substation_gantry(it: &mut Solid, color: Color) {
    for x in [-2.0_f32, 2.0] {
        slab(it, at(x, 0.1, 0.0), at(0.7, 0.2, 0.7), CONCRETE);
        for (out_x, out_z) in [(-0.16, -0.16), (0.16, -0.16), (0.16, 0.16), (-0.16, 0.16)] {
            rod(
                it,
                at(x + out_x, 0.2, out_z),
                at(x + out_x, 5.6, out_z),
                0.035,
                color,
            );
        }
        for step in 0..6_u8 {
            let low = 0.3 + f32::from(step) * 0.86;
            let side = if step % 2 == 0 { 0.16 } else { -0.16 };
            for z in [-0.16, 0.16] {
                it.bar(
                    at(x - side, low, z),
                    at(x + side, low + 0.86, z),
                    0.016,
                    4,
                    color,
                );
            }
            for across in [-0.16, 0.16] {
                it.bar(
                    at(x + across, low, -side),
                    at(x + across, low + 0.86, side),
                    0.016,
                    4,
                    color,
                );
            }
        }
    }
    for (up, z) in [(5.3, -0.16), (5.3, 0.16), (5.6, -0.16), (5.6, 0.16)] {
        rod(it, at(-2.2, up, z), at(2.2, up, z), 0.035, color);
    }
    for step in 0..8_u8 {
        let from = -2.1 + f32::from(step) * 0.525;
        let (low, high) = if step % 2 == 0 {
            (5.3, 5.6)
        } else {
            (5.6, 5.3)
        };
        for z in [-0.16, 0.16] {
            it.bar(at(from, low, z), at(from + 0.525, high, z), 0.014, 4, color);
        }
    }
    for x in [-1.2, 0.0, 1.2] {
        insulator(it, at(x, 5.62, 0.0), 0.5);
        // The line down to the switch under it.
        it.pipe(
            &[
                at(x, 6.14, 0.0),
                at(x, 5.9, -0.32),
                at(x, 4.0, -0.36),
                at(x, 2.66, -0.12),
            ],
            0.012,
            5,
            DARK,
        );
        it.block(at(x, 0.95, 0.0), at(0.16, 1.9, 0.16), STEEL);
        insulator(it, at(x, 1.9, 0.0), 0.7);
    }
    slab(it, at(0.0, 1.86, 0.0), at(3.0, 0.1, 0.22), STEEL);
}

/// A row of steel cabinets with switches.
pub(crate) fn switch_cabinets(it: &mut Solid, color: Color) {
    slab(it, at(0.0, 0.08, 0.0), at(2.5, 0.16, 0.9), CONCRETE);
    for (number, x) in [-0.76_f32, 0.0, 0.76].into_iter().enumerate() {
        it.bevelled(at(x, 1.02, 0.0), at(0.74, 1.72, 0.7), 0.02, color);
        it.block(
            at(x, 1.02, -0.353),
            at(0.66, 1.6, 0.006),
            shade(color, 0.92),
        );
        pull(it, (x + 0.26, 0.9), (x + 0.26, 1.12), -0.36, STEEL);
        for (_, y, _) in each(1, 5) {
            it.block(at(x, 0.42 + y * 0.05, -0.358), at(0.4, 0.016, 0.006), DARK);
        }
        let lamp = if number == 1 { RED } else { GREEN };
        knob(it, (x - 0.12, 1.62), -0.358, 0.03, lamp);
        knob(it, (x + 0.02, 1.62), -0.358, 0.03, IRON);
    }
    slab(
        it,
        at(0.0, 1.92, 0.0),
        at(2.42, 0.08, 0.84),
        shade(color, 1.15),
    );
    warns(it, (0.0, 1.32), -0.362);
}

/// A small brick house with pumps in it, and the pipes that leave it.
pub(crate) fn pump_house(it: &mut Solid, color: Color) {
    slab(it, at(0.0, 0.08, 0.1), at(3.2, 0.16, 2.7), CONCRETE);
    it.block(at(0.0, 1.31, 0.3), at(2.8, 2.3, 2.1), color);
    // Courses of darker brick, and the roof over it all.
    for up in [0.5, 2.2] {
        it.block(at(0.0, up, 0.3), at(2.83, 0.09, 2.13), shade(color, 0.7));
    }
    slab(it, at(0.0, 2.54, 0.3), at(3.1, 0.16, 2.4), STEEL);
    slab(it, at(0.0, 2.66, 0.3), at(2.7, 0.1, 2.0), shade(STEEL, 0.8));
    // The door, and louvres to let the warm air out.
    it.block(at(-0.6, 1.17, -0.765), at(0.96, 2.02, 0.03), IRON);
    it.block(at(-0.6, 1.15, -0.785), at(0.84, 1.9, 0.03), GREEN);
    pull(it, (-0.28, 1.02), (-0.28, 1.22), -0.8, STEEL);
    for (_, y, _) in each(1, 7) {
        it.block(
            at(0.65, 1.75 + y * 0.07, -0.765),
            at(0.8, 0.035, 0.05),
            IRON,
        );
    }
    // A pipe with a wheel to shut it.
    it.pipe(
        &[
            at(0.3, 0.5, -0.75),
            at(0.3, 0.5, -1.02),
            at(0.4, 0.5, -1.1),
            at(1.0, 0.5, -1.1),
            at(1.12, 0.42, -1.1),
            at(1.12, 0.1, -1.1),
        ],
        0.08,
        10,
        shade([0.05, 0.19, 0.5, 1.0], 1.0),
    );
    rod(it, at(0.7, 0.5, -1.1), at(0.7, 0.86, -1.1), 0.02, STEEL);
    ring(it, at(0.7, 0.86, -1.1), Vec3::Y, 0.14, 0.016, RED);
    rod(it, at(0.57, 0.86, -1.1), at(0.83, 0.86, -1.1), 0.01, RED);
    label(it, (0.65, 1.2), -0.755, (0.5, 0.2), WHITE);
}
