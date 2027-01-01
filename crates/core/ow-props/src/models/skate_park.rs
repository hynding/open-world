//! Ramps and rails for skating.

use super::bits::{BLUE, YELLOW, label, rod, slab, two_sided};
use super::parts::PINK;
use super::{IRON, STEEL, at};
use crate::solid::{Color, Solid, shade};
use ow_math::Vec3;
use std::f32::consts::PI;

/// A curved ramp for skating.
pub(crate) fn quarter_pipe(it: &mut Solid, color: Color) {
    let curve = |share: f32| {
        let (sin, cos) = (share * 1.2).sin_cos();
        at(0.0, 1.7 * (1.0 - cos) + 0.012, -1.5 + 1.7 * sin)
    };
    let lip = curve(1.0);
    for step in 0..10_u8 {
        let (a, b) = (
            curve(f32::from(step) / 10.0),
            curve((f32::from(step) + 1.0) / 10.0),
        );
        let wide = Vec3::X * 1.5;
        it.face_from(
            at(0.0, 0.0, 1.0),
            &[a - wide, a + wide, b + wide, b - wide],
            shade(color, 1.3),
        );
        for x in [-1.5, 1.5] {
            two_sided(
                it,
                &[
                    at(x, 0.0, a.z),
                    at(x, 0.0, b.z),
                    at(x, b.y, b.z),
                    at(x, a.y, a.z),
                ],
                color,
            );
        }
    }
    slab(
        it,
        at(0.0, lip.y - 0.04, lip.z + 0.45),
        at(3.0, 0.08, 0.9),
        shade(color, 1.3),
    );
    slab(
        it,
        at(0.0, lip.y * 0.5, lip.z + 0.87),
        at(3.0, lip.y, 0.05),
        color,
    );
    for x in [-1.48, 1.48] {
        slab(
            it,
            at(x, lip.y * 0.5, lip.z + 0.44),
            at(0.04, lip.y, 0.9),
            color,
        );
        rod(
            it,
            at(x, 0.0, lip.z + 0.86),
            at(x, lip.y + 1.0, lip.z + 0.86),
            0.025,
            IRON,
        );
        rod(
            it,
            at(x, lip.y + 1.0, lip.z + 0.1),
            at(x, lip.y + 1.0, lip.z + 0.86),
            0.02,
            IRON,
        );
        rod(
            it,
            at(x, lip.y, lip.z + 0.1),
            at(x, lip.y + 1.0, lip.z + 0.1),
            0.02,
            IRON,
        );
    }
    for up in [0.5, 1.0] {
        rod(
            it,
            at(-1.48, lip.y + up, lip.z + 0.86),
            at(1.48, lip.y + up, lip.z + 0.86),
            0.02,
            IRON,
        );
    }
    rod(it, lip - Vec3::X * 1.5, lip + Vec3::X * 1.5, 0.03, STEEL);
}

/// A low rail for tricks.
pub(crate) fn grind_rail(it: &mut Solid, color: Color) {
    for x in [-1.1, 1.1] {
        slab(it, at(x, 0.01, 0.0), at(0.3, 0.02, 0.4), IRON);
        slab(it, at(x, 0.2, 0.0), at(0.05, 0.4, 0.05), color);
    }
    slab(it, at(0.0, 0.42, 0.0), at(3.0, 0.06, 0.06), color);
}

/// A box with ramps for skating.
pub(crate) fn skate_box(it: &mut Solid, color: Color) {
    let side = [(-2.1, 0.0), (2.1, 0.0), (0.9, 0.55), (-0.9, 0.55)];
    it.plate(at(0.0, 0.0, 0.25), &side, 1.3, (color, shade(color, 1.35)));
    it.bevelled(
        at(0.0, 0.46, -0.6),
        at(2.3, 0.92, 0.5),
        0.01,
        shade(color, 0.9),
    );
    for z in [-0.84, -0.36] {
        slab(it, at(0.0, 0.92, z), at(2.3, 0.04, 0.04), STEEL);
    }
    it.block(
        at(0.0, 0.922, -0.6),
        at(2.28, 0.012, 0.44),
        shade(color, 1.5),
    );
    for (x, y, tone) in [(-0.7, 0.5, PINK), (0.1, 0.42, BLUE), (0.8, 0.55, YELLOW)] {
        label(it, (x, y), -0.853, (0.36, 0.1), tone);
        label(
            it,
            (x + 0.07, y - 0.1),
            -0.854,
            (0.24, 0.08),
            shade(tone, 0.6),
        );
    }
}

/// A small ramp for jumping.
pub(crate) fn kicker_ramp(it: &mut Solid, color: Color) {
    let curve = [
        (0.0, 0.02),
        (0.35, 0.05),
        (0.7, 0.14),
        (1.0, 0.28),
        (1.25, 0.46),
    ];
    for pair in curve.windows(2) {
        let &[a, b] = pair else { continue };
        let place = |(z, y): (f32, f32), x: f32| at(x, y, z - 0.62);
        it.face_from(
            at(0.0, 0.0, 0.6),
            &[place(a, -0.6), place(a, 0.6), place(b, 0.6), place(b, -0.6)],
            shade(color, 1.3),
        );
        for x in [-0.6, 0.6] {
            two_sided(
                it,
                &[
                    at(x, 0.0, a.0 - 0.62),
                    at(x, 0.0, b.0 - 0.62),
                    place(b, x),
                    place(a, x),
                ],
                color,
            );
        }
    }
    slab(it, at(0.0, 0.22, 0.62), at(1.2, 0.44, 0.03), color);
    slab(it, at(0.0, 0.445, 0.615), at(1.2, 0.03, 0.05), STEEL);
    for x in [-0.3, 0.3] {
        slab(it, at(x, 0.2, 0.1), at(0.04, 0.04, 1.0), color);
        slab(it, at(x, 0.1, 0.1), at(0.04, 0.2, 0.04), color);
    }
}

/// Mounds of earth for bicycles.
pub(crate) fn bike_pump_track(it: &mut Solid, color: Color) {
    for step in 0..24_u8 {
        let place = |step: f32| {
            (
                step * 0.25 - 3.0,
                0.03 + 0.24 * (1.0 - (step * PI / 4.0).cos()),
            )
        };
        let (a, b) = (place(f32::from(step)), place(f32::from(step) + 1.0));
        it.face_from(
            at((a.0 + b.0) * 0.5, -1.0, 0.0),
            &[
                at(a.0, a.1, -0.5),
                at(b.0, b.1, -0.5),
                at(b.0, b.1, 0.5),
                at(a.0, a.1, 0.5),
            ],
            shade(color, 1.25),
        );
        for side in [-1.0_f32, 1.0] {
            it.face_from(
                at((a.0 + b.0) * 0.5, -0.5, 0.0),
                &[
                    at(a.0, a.1, side * 0.5),
                    at(b.0, b.1, side * 0.5),
                    at(b.0, 0.0, side * (0.55 + b.1)),
                    at(a.0, 0.0, side * (0.55 + a.1)),
                ],
                color,
            );
        }
    }
    it.block(at(0.0, 0.015, 0.0), at(5.9, 0.03, 0.9), color);
}
