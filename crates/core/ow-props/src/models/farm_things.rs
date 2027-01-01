//! What stands on a farm.

use super::bits::{
    CREAM, DARK, PANE, RED, YELLOW, corners, cushion, each, gable, label, posts, ring, rod, settle,
    slab, turned, turns, two_sided, upright, wheel,
};
use super::parts::frame;
use super::{IRON, RUBBER, STEEL, WHITE, WOOD, at};
use crate::solid::{Color, Solid, shade};
use ow_math::Vec3;
use std::f32::consts::FRAC_PI_2;

/// A windmill that pumps water.
pub(crate) fn farm_windmill(it: &mut Solid, color: Color) {
    let corner = |x: f32, z: f32, up: f32| at(x * (1.1 - 0.155 * up), up, z * (1.1 - 0.155 * up));
    for (x, z) in corners(1.0, 1.0) {
        rod(it, corner(x, z, 0.0), corner(x, z, 6.2), 0.035, color);
    }
    for up in [0.4, 1.9, 3.3, 4.6, 5.7] {
        for (from, to) in [
            ((-1.0, -1.0), (1.0, -1.0)),
            ((1.0, -1.0), (1.0, 1.0)),
            ((1.0, 1.0), (-1.0, 1.0)),
            ((-1.0, 1.0), (-1.0, -1.0)),
        ] {
            rod(
                it,
                corner(from.0, from.1, up),
                corner(to.0, to.1, up),
                0.018,
                color,
            );
            if up < 5.0 {
                it.bar(
                    corner(from.0, from.1, up),
                    corner(to.0, to.1, up + 1.25),
                    0.012,
                    4,
                    color,
                );
            }
        }
    }
    rod(it, at(0.0, 0.0, 0.0), at(0.0, 6.5, 0.0), 0.02, STEEL);
    it.bevelled(at(0.0, 6.5, -0.05), at(0.24, 0.3, 0.6), 0.04, color);
    for (sin, cos, _) in turns(16) {
        turned(
            it,
            at(sin * 0.85, 6.5 + cos * 0.85, -0.45),
            (Vec3::Z, -sin.atan2(cos)),
            |it| {
                turned(it, Vec3::ZERO, (Vec3::Y, 0.5), |it| {
                    it.plate(
                        Vec3::ZERO,
                        &[(-0.09, -0.5), (0.09, -0.5), (0.17, 0.5), (-0.17, 0.5)],
                        0.012,
                        (shade(color, 1.2), color),
                    )
                });
            },
        );
    }
    ring(it, at(0.0, 6.5, -0.43), Vec3::Z, 0.5, 0.014, color);
    ring(it, at(0.0, 6.5, -0.43), Vec3::Z, 1.1, 0.014, color);
    rod(it, at(0.0, 6.5, 0.2), at(0.0, 6.5, 1.3), 0.02, color);
    turned(it, at(0.0, 6.5, 1.55), (Vec3::Y, FRAC_PI_2), |it| {
        it.plate(
            Vec3::ZERO,
            &[(-0.5, -0.38), (0.4, -0.16), (0.4, 0.16), (-0.5, 0.38)],
            0.015,
            (RED, RED),
        )
    });
    settle(it);
}

/// An old farm tractor.
pub(crate) fn farm_tractor(it: &mut Solid, color: Color) {
    it.bevelled(at(0.0, 0.98, -0.75), at(0.5, 0.52, 1.5), 0.08, color);
    slab(it, at(0.0, 0.98, -1.51), at(0.42, 0.46, 0.03), DARK);
    for (_, y, _) in each(1, 7) {
        it.block(
            at(0.0, 0.98 + y * 0.062, -1.528),
            at(0.4, 0.02, 0.012),
            STEEL,
        );
    }
    it.bevelled(at(0.0, 0.66, -0.3), at(0.34, 0.36, 2.0), 0.04, IRON);
    slab(it, at(0.0, 0.72, 0.6), at(1.0, 0.1, 0.9), IRON);
    for x in [-0.72, 0.72] {
        wheel(it, at(x, 0.68, 0.65), (0.68, 0.34), YELLOW);
        for (sin, cos, _) in turns(12) {
            turned(
                it,
                at(x, 0.68 + cos * 0.68, 0.65 + sin * 0.68),
                (Vec3::X, (sin).atan2(cos)),
                |it| slab(it, Vec3::ZERO, at(0.34, 0.06, 0.06), RUBBER),
            );
        }
        it.pipe(
            &[
                at(x, 1.15, -0.05),
                at(x, 1.42, 0.3),
                at(x, 1.46, 0.75),
                at(x, 1.3, 1.15),
            ],
            0.06,
            6,
            color,
        );
        slab(it, at(x, 1.42, 0.55), at(0.3, 0.04, 0.6), color);
        it.turned(
            (at(x * 0.32, 1.1, -1.5), -Vec3::Z),
            &[(0.0, 0.07), (0.09, 0.09)],
            12,
            CREAM,
        );
    }
    for x in [-0.5, 0.5] {
        wheel(it, at(x, 0.38, -1.2), (0.38, 0.17), YELLOW);
    }
    rod(it, at(-0.5, 0.38, -1.2), at(0.5, 0.38, -1.2), 0.04, IRON);
    rod(it, at(0.15, 1.2, -0.9), at(0.15, 1.95, -0.9), 0.035, IRON);
    rod(it, at(0.0, 1.1, -0.02), at(0.0, 1.42, 0.25), 0.02, IRON);
    turned(it, at(0.0, 1.44, 0.27), (Vec3::X, 0.65), |it| {
        ring(it, Vec3::ZERO, Vec3::Y, 0.2, 0.016, DARK)
    });
    cushion(it, at(0.0, 1.1, 0.75), at(0.44, 0.08, 0.38), DARK);
    cushion(it, at(0.0, 1.28, 0.93), at(0.42, 0.32, 0.08), DARK);
    slab(it, at(0.0, 0.9, 0.75), at(0.1, 0.32, 0.1), IRON);
    settle(it);
}

/// A wagon loaded with bales.
pub(crate) fn hay_wagon(it: &mut Solid, color: Color) {
    slab(it, at(0.0, 0.72, 0.0), at(1.7, 0.08, 3.2), color);
    for z in [-1.0, 1.0] {
        for x in [-0.78, 0.78] {
            wheel(it, at(x, 0.36, z), (0.36, 0.16), RED);
        }
        rod(it, at(-0.78, 0.36, z), at(0.78, 0.36, z), 0.04, IRON);
        slab(it, at(0.0, 0.53, z), at(0.9, 0.32, 0.14), IRON);
    }
    rod(it, at(0.0, 0.5, -1.0), at(0.0, 0.35, -2.5), 0.035, IRON);
    let hay = [0.58, 0.45, 0.16, 1.0];
    for row in 0..3_u8 {
        for along in 0..(3 - row / 2) {
            for side in [-1.0_f32, 1.0] {
                let z = f32::from(along) * 1.02 - 1.0 + 0.2 * f32::from(row);
                let y = 0.97 + 0.42 * f32::from(row);
                it.bevelled(
                    at(side * 0.4, y, z),
                    at(0.76, 0.41, 0.98),
                    0.04,
                    shade(hay, 0.85 + 0.1 * f32::from((along + row) % 3)),
                );
                for x in [-0.17, 0.17] {
                    it.block(
                        at(side * 0.4 + x, y, z),
                        at(0.016, 0.415, 0.985),
                        shade(hay, 0.5),
                    );
                }
            }
        }
    }
    for x in [-0.7, 0.0, 0.7] {
        slab(it, at(x, 1.3, 1.58), at(0.07, 1.2, 0.06), color);
    }
    for up in [1.1, 1.5, 1.85] {
        slab(it, at(0.0, up, 1.55), at(1.6, 0.09, 0.03), color);
    }
    settle(it);
}

/// Three old milk churns.
pub(crate) fn milk_churns(it: &mut Solid, color: Color) {
    for (x, z, tone) in [
        (-0.24, 0.05, color),
        (0.22, 0.1, shade(color, 0.85)),
        (0.0, -0.28, shade(color, 1.1)),
    ] {
        upright(
            it,
            at(x, 0.0, z),
            &[
                (0.0, 0.17),
                (0.03, 0.18),
                (0.42, 0.18),
                (0.5, 0.15),
                (0.56, 0.1),
                (0.62, 0.1),
                (0.64, 0.12),
                (0.67, 0.12),
                (0.69, 0.05),
            ],
            18,
            tone,
        );
        for turn in [-1.0_f32, 1.0] {
            it.pipe(
                &[
                    at(x + turn * 0.16, 0.47, z),
                    at(x + turn * 0.22, 0.5, z),
                    at(x + turn * 0.2, 0.56, z),
                    at(x + turn * 0.11, 0.56, z),
                ],
                0.01,
                5,
                tone,
            );
        }
    }
}

/// A small silo for grain.
pub(crate) fn grain_silo(it: &mut Solid, color: Color) {
    for (sin, cos, _) in turns(6) {
        rod(
            it,
            at(sin * 0.85, 0.0, cos * 0.85),
            at(sin * 0.95, 2.0, cos * 0.95),
            0.05,
            IRON,
        );
    }
    upright(
        it,
        at(0.0, 0.75, 0.0),
        &[(0.0, 0.12), (1.1, 0.98)],
        20,
        shade(color, 0.85),
    );
    upright(
        it,
        at(0.0, 1.85, 0.0),
        &[
            (0.0, 1.0),
            (2.2, 1.0),
            (2.22, 1.04),
            (2.85, 0.25),
            (2.92, 0.25),
            (2.95, 0.1),
        ],
        20,
        color,
    );
    for step in 0..7_u8 {
        ring(
            it,
            at(0.0, 2.0 + 0.3 * f32::from(step), 0.0),
            Vec3::Y,
            1.005,
            0.012,
            shade(color, 0.75),
        );
    }
    for x in [-0.17, 0.17] {
        rod(it, at(x, 0.3, -1.1), at(x, 4.1, -1.1), 0.014, STEEL);
    }
    for step in 0..13_u8 {
        rod(
            it,
            at(-0.17, 0.4 + 0.29 * f32::from(step), -1.1),
            at(0.17, 0.4 + 0.29 * f32::from(step), -1.1),
            0.01,
            STEEL,
        );
    }
    settle(it);
}

/// An old plow.
pub(crate) fn old_plow(it: &mut Solid, color: Color) {
    it.pipe(
        &[
            at(0.0, 0.55, -1.0),
            at(0.0, 0.5, -0.3),
            at(0.0, 0.42, 0.15),
            at(0.0, 0.1, 0.1),
        ],
        0.04,
        7,
        color,
    );
    for side in [-1.0_f32, 1.0] {
        it.pipe(
            &[
                at(0.0, 0.4, 0.1),
                at(side * 0.12, 0.6, 0.6),
                at(side * 0.25, 0.88, 1.15),
            ],
            0.025,
            7,
            WOOD,
        );
    }
    rod(it, at(-0.2, 0.68, 0.75), at(0.2, 0.68, 0.75), 0.016, color);
    two_sided(
        it,
        &[
            at(0.0, 0.02, -0.25),
            at(0.02, 0.35, 0.05),
            at(0.18, 0.4, 0.35),
        ],
        STEEL,
    );
    two_sided(
        it,
        &[
            at(0.0, 0.02, -0.25),
            at(0.18, 0.4, 0.35),
            at(0.28, 0.1, 0.4),
        ],
        STEEL,
    );
    two_sided(
        it,
        &[at(0.0, 0.02, -0.25), at(0.28, 0.1, 0.4), at(0.06, 0.0, 0.3)],
        STEEL,
    );
    it.turned(
        (at(-0.03, 0.2, -0.8), Vec3::X),
        &[(0.0, 0.18), (0.05, 0.18)],
        16,
        color,
    );
    rod(it, at(0.0, 0.2, -0.8), at(0.0, 0.55, -0.8), 0.018, color);
    settle(it);
}

/// A wide gate for a field.
pub(crate) fn field_gate(it: &mut Solid, color: Color) {
    for x in [-1.75, 1.75] {
        rod(it, at(x, 0.0, 0.0), at(x, 1.45, 0.0), 0.1, WOOD);
    }
    for up in [0.25, 0.45, 0.65, 0.9, 1.2] {
        rod(it, at(-1.58, up, 0.0), at(1.58, up, 0.0), 0.022, color);
    }
    for x in [-1.58, 0.0, 1.58] {
        rod(it, at(x, 0.25, 0.0), at(x, 1.2, 0.0), 0.026, color);
    }
    rod(it, at(-1.58, 0.25, 0.0), at(0.0, 1.2, 0.0), 0.016, color);
    rod(it, at(0.0, 0.25, 0.0), at(1.58, 1.2, 0.0), 0.016, color);
    it.pipe(
        &[
            at(1.58, 1.0, 0.0),
            at(1.68, 0.92, -0.08),
            at(1.78, 1.0, -0.1),
        ],
        0.01,
        5,
        STEEL,
    );
}

/// A house for hens with a ramp.
pub(crate) fn raised_hen_house(it: &mut Solid, color: Color) {
    posts(it, (0.5, 0.38), 0.5, 0.07, WOOD);
    it.bevelled(at(0.0, 0.85, 0.0), at(1.2, 0.72, 0.95), 0.01, color);
    gable(
        it,
        at(0.0, 1.2, 0.0),
        (1.5, 0.42, 1.2),
        [0.16, 0.14, 0.13, 1.0],
    );
    slab(it, at(0.0, 0.76, -0.48), at(0.3, 0.44, 0.02), DARK);
    frame(it, at(0.0, 0.76, -0.49), (0.38, 0.52), (0.04, 0.03), WHITE);
    for x in [-0.42, 0.42] {
        frame(it, at(x, 0.9, -0.485), (0.26, 0.26), (0.03, 0.02), WHITE);
        label(it, (x, 0.9), -0.48, (0.22, 0.22), PANE);
    }
    turned(it, at(0.0, 0.28, -0.88), (Vec3::X, -0.6), |it| {
        slab(it, Vec3::ZERO, at(0.28, 0.03, 0.98), WOOD);
        for (_, z, _) in each(1, 6) {
            slab(it, at(0.0, 0.025, z * 0.15), at(0.26, 0.02, 0.03), WOOD);
        }
    });
    it.bevelled(
        at(0.72, 0.72, 0.0),
        at(0.3, 0.34, 0.8),
        0.02,
        shade(color, 1.2),
    );
    settle(it);
}

/// Farm tools leaning on a rack.
pub(crate) fn farm_tool_rack(it: &mut Solid, color: Color) {
    for x in [-0.8, 0.8] {
        slab(it, at(x, 0.6, 0.1), at(0.09, 1.2, 0.09), color);
        slab(it, at(x, 0.04, 0.0), at(0.09, 0.08, 0.6), color);
    }
    for up in [0.3, 1.1] {
        slab(it, at(0.0, up, 0.05), at(1.7, 0.1, 0.05), color);
    }
    for (number, x) in [-0.6_f32, -0.2, 0.2, 0.6].into_iter().enumerate() {
        rod(it, at(x, 0.05, -0.14), at(x, 1.5, 0.03), 0.015, WOOD);
        let head = at(x, 1.5, 0.03);
        match number {
            0 => {
                it.plate(
                    head + at(0.0, 0.0, 0.0),
                    &[
                        (-0.11, 0.0),
                        (0.11, 0.0),
                        (0.1, 0.22),
                        (0.0, 0.3),
                        (-0.1, 0.22),
                    ],
                    0.01,
                    (STEEL, STEEL),
                );
            }
            1 => {
                rod(
                    it,
                    head - Vec3::X * 0.11,
                    head + Vec3::X * 0.11,
                    0.01,
                    STEEL,
                );
                for (x, _, _) in each(4, 1) {
                    rod(
                        it,
                        head + Vec3::X * (x * 0.073),
                        head + at(x * 0.073, 0.3, -0.02),
                        0.006,
                        STEEL,
                    );
                }
            }
            2 => {
                rod(it, head - Vec3::X * 0.2, head + Vec3::X * 0.2, 0.012, STEEL);
                for (x, _, _) in each(10, 1) {
                    rod(
                        it,
                        head + Vec3::X * (x * 0.042),
                        head + at(x * 0.042, 0.0, -0.08),
                        0.005,
                        STEEL,
                    );
                }
            }
            _ => it.plate(
                head + at(0.0, 0.0, -0.06),
                &[(-0.08, -0.05), (0.08, -0.05), (0.05, 0.06), (-0.05, 0.06)],
                0.1,
                (STEEL, STEEL),
            ),
        }
    }
}
