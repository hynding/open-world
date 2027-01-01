//! Boats, and what is about them in a harbour.

use super::bits::{
    BLUE, BRASS, COCOA, CONCRETE, CREAM, DARK, GREEN, RED, WALNUT, YELLOW, corners, cube, drum,
    each, fan, hull, label, label_side, orb, ring, rod, settle, slab, stone, turned, turns,
    upright,
};
use super::{IRON, RUBBER, STEEL, WHITE, WOOD, at};
use crate::glow::GLOW;
use crate::solid::{Color, Solid, round, shade};
use ow_math::Vec3;
use std::f32::consts::FRAC_PI_2;

/// A rowing boat.
pub(crate) fn rowing_boat(it: &mut Solid, color: Color) {
    hull(it, (1.3, 0.48, 3.4), (color, WOOD));
    for z in [-0.75, 0.05, 0.85] {
        slab(it, at(0.0, 0.34, z), at(1.06, 0.03, 0.24), WOOD);
    }
    for side in [-1.0_f32, 1.0] {
        rod(
            it,
            at(side * 0.64, 0.5, 0.3),
            at(side * 0.64, 0.6, 0.3),
            0.012,
            IRON,
        );
        rod(
            it,
            at(side * 0.3, 0.37, 1.2),
            at(side * 0.38, 0.4, -0.6),
            0.02,
            CREAM,
        );
        slab(it, at(side * 0.395, 0.4, -0.85), at(0.14, 0.02, 0.5), CREAM);
    }
    settle(it);
}

/// A rubber dinghy.
pub(crate) fn inflatable_dinghy(it: &mut Solid, color: Color) {
    it.pipe(
        &[
            at(-0.6, 0.24, 1.35),
            at(-0.6, 0.24, 0.0),
            at(-0.56, 0.27, -0.8),
            at(-0.3, 0.33, -1.28),
            at(0.0, 0.36, -1.42),
            at(0.3, 0.33, -1.28),
            at(0.56, 0.27, -0.8),
            at(0.6, 0.24, 0.0),
            at(0.6, 0.24, 1.35),
        ],
        0.21,
        12,
        color,
    );
    slab(it, at(0.0, 0.14, 0.1), at(0.9, 0.06, 2.3), IRON);
    slab(it, at(0.0, 0.3, 1.18), at(0.86, 0.4, 0.05), WOOD);
    slab(it, at(0.0, 0.36, 0.35), at(0.95, 0.05, 0.26), WHITE);
    for side in [-1.0_f32, 1.0] {
        it.pipe(
            &[
                at(side * 0.72, 0.42, 0.9),
                at(side * 0.76, 0.36, 0.3),
                at(side * 0.74, 0.4, -0.4),
            ],
            0.012,
            5,
            WHITE,
        );
        label_side(it, side * 0.812, (0.24, 0.1), (0.7, 0.06), RED);
    }
    slab(it, at(0.0, 0.55, 1.28), at(0.24, 0.3, 0.3), DARK);
    rod(it, at(0.0, 0.42, 1.3), at(0.0, 0.06, 1.36), 0.05, IRON);
    settle(it);
}

/// A canoe with its paddles.
pub(crate) fn canoe(it: &mut Solid, color: Color) {
    let spots = [
        (-2.2_f32, 0.03_f32, 0.52_f32),
        (-1.6, 0.26, 0.38),
        (-0.8, 0.41, 0.32),
        (0.0, 0.44, 0.31),
        (0.8, 0.41, 0.32),
        (1.6, 0.26, 0.38),
        (2.2, 0.03, 0.52),
    ];
    for pair in spots.windows(2) {
        let [(z, wide, top), (to_z, to_wide, to_top)] = *pair else {
            continue;
        };
        for side in [-1.0_f32, 1.0] {
            let rim = [at(side * wide, top, z), at(side * to_wide, to_top, to_z)];
            let belly = [
                at(side * wide * 0.85, 0.12, z),
                at(side * to_wide * 0.85, 0.12, to_z),
            ];
            let keel = [at(0.0, 0.0, z * 0.94), at(0.0, 0.0, to_z * 0.94)];
            for (low, high) in [(belly, rim), (keel, belly)] {
                let face = [low[0], low[1], high[1], high[0]];
                let back = [high[0], high[1], low[1], low[0]];
                let (out, inner) = if side > 0.0 {
                    (back, face)
                } else {
                    (face, back)
                };
                it.face(&out, color);
                it.face(&inner, WOOD);
            }
            rod(it, rim[0], rim[1], 0.016, WALNUT);
        }
    }
    for z in [-1.3, 0.0, 1.3] {
        slab(
            it,
            at(0.0, 0.29, z),
            at(0.66 - 0.06 * z * z, 0.025, 0.16),
            WOOD,
        );
    }
    for (x, turn) in [(-0.1, 0.05), (0.12, -0.08)] {
        turned(it, at(x, 0.33, 0.0), (Vec3::Y, turn), |it| {
            rod(it, at(0.0, 0.0, 0.7), at(0.0, 0.0, -0.4), 0.014, CREAM);
            slab(it, at(0.0, 0.0, -0.6), at(0.15, 0.014, 0.44), CREAM);
        });
    }
    settle(it);
}

/// A small boat with two hulls.
pub(crate) fn small_catamaran(it: &mut Solid, color: Color) {
    for side in [-1.0_f32, 1.0] {
        turned(it, at(side * 0.95, 0.0, 0.0), (Vec3::Y, 0.0), |it| {
            hull(it, (0.34, 0.42, 3.8), (color, WHITE));
            slab(it, at(0.0, 0.41, 0.2), at(0.24, 0.03, 2.6), WHITE);
        });
        rod(
            it,
            at(side * 0.95, 0.42, -0.5),
            at(0.0, 4.3, -0.42),
            0.006,
            STEEL,
        );
    }
    for z in [-0.5, 0.95] {
        rod(it, at(-0.95, 0.46, z), at(0.95, 0.46, z), 0.04, STEEL);
    }
    it.block(at(0.0, 0.48, 0.22), at(1.66, 0.012, 1.4), DARK);
    rod(it, at(0.0, 0.48, -0.5), at(0.0, 5.0, -0.4), 0.035, STEEL);
    rod(it, at(0.0, 0.95, -0.45), at(0.0, 0.95, 1.5), 0.03, STEEL);
    for strip in 0..6_u8 {
        let y = 1.0 + 0.62 * f32::from(strip);
        let (long, next) = (1.9 - 0.3 * f32::from(strip), 1.6 - 0.3 * f32::from(strip));
        let tone = if strip % 2 == 0 { color } else { WHITE };
        let corners = [
            at(0.0, y, -0.4),
            at(0.12, y, -0.4 + long),
            at(0.12, y + 0.62, -0.4 + next),
            at(0.0, y + 0.62, -0.4),
        ];
        it.face(&corners, tone);
        let back: Vec<Vec3> = corners.iter().rev().copied().collect();
        it.face(&back, tone);
    }
    for x in [-0.95, 0.95] {
        slab(it, at(x, 0.3, 1.98), at(0.03, 0.7, 0.2), DARK);
    }
    settle(it);
}

/// A pair of oars.
pub(crate) fn boat_oars(it: &mut Solid, color: Color) {
    for (x, y, turn) in [(-0.12, 0.03, 0.05), (0.12, 0.075, -0.05)] {
        turned(it, at(x, y, 0.0), (Vec3::Y, turn), |it| {
            rod(it, at(0.0, 0.0, 1.1), at(0.0, 0.0, -0.6), 0.022, color);
            rod(it, at(0.0, 0.0, 1.2), at(0.0, 0.0, 1.02), 0.026, DARK);
            it.turned(
                (at(0.0, 0.0, 0.42), -Vec3::Z),
                &[(0.0, 0.03), (0.2, 0.03)],
                9,
                COCOA,
            );
            fan(
                it,
                at(0.0, 0.0, -0.92),
                &[
                    (-0.03, 0.34),
                    (-0.08, 0.1),
                    (-0.085, -0.25),
                    (0.085, -0.25),
                    (0.08, 0.1),
                    (0.03, 0.34),
                ],
                0.018,
                WHITE,
            );
        });
    }
    settle(it);
}

/// An outboard motor on its stand.
pub(crate) fn outboard_motor(it: &mut Solid, color: Color) {
    it.bevelled(at(0.0, 1.05, 0.03), at(0.3, 0.34, 0.46), 0.07, color);
    it.bevelled(at(0.0, 1.06, 0.03), at(0.306, 0.05, 0.466), 0.02, WHITE);
    slab(it, at(0.0, 0.66, 0.06), at(0.12, 0.5, 0.2), DARK);
    slab(it, at(0.0, 0.36, 0.1), at(0.22, 0.02, 0.34), DARK);
    it.turned(
        (at(0.0, 0.24, 0.26), -Vec3::Z),
        &[(0.0, 0.03), (0.06, 0.06), (0.3, 0.05), (0.38, 0.01)],
        12,
        DARK,
    );
    for (sin, cos, _) in turns(3) {
        turned(
            it,
            at(sin * 0.09, 0.24 + cos * 0.09, 0.24),
            (at(sin, cos, 0.0), 0.5),
            |it| orb(it, Vec3::ZERO, at(0.11, 0.11, 0.02), 8, STEEL),
        );
    }
    it.pipe(
        &[
            at(0.0, 0.95, -0.18),
            at(0.0, 0.98, -0.3),
            at(0.0, 0.99, -0.52),
        ],
        0.022,
        8,
        DARK,
    );
    slab(it, at(0.0, 0.76, -0.1), at(0.26, 0.2, 0.06), STEEL);
    slab(it, at(0.0, 0.74, -0.16), at(0.5, 0.16, 0.05), WOOD);
    for side in [-1.0_f32, 1.0] {
        rod(
            it,
            at(side * 0.2, 0.7, -0.17),
            at(side * 0.3, 0.0, 0.34),
            0.018,
            IRON,
        );
        rod(
            it,
            at(side * 0.2, 0.74, -0.17),
            at(side * 0.3, 0.0, -0.44),
            0.018,
            IRON,
        );
        rod(
            it,
            at(side * 0.28, 0.12, -0.36),
            at(side * 0.28, 0.12, 0.25),
            0.012,
            IRON,
        );
    }
    settle(it);
}

/// A water scooter.
pub(crate) fn water_scooter(it: &mut Solid, color: Color) {
    hull(it, (1.1, 0.42, 2.9), (WHITE, color));
    it.bevelled(at(0.0, 0.52, 0.45), at(0.46, 0.36, 1.5), 0.09, color);
    it.bevelled(at(0.0, 0.74, 0.55), at(0.36, 0.14, 1.15), 0.05, DARK);
    turned(it, at(0.0, 0.56, -0.72), (Vec3::X, 0.3), |it| {
        it.bevelled(Vec3::ZERO, at(0.66, 0.3, 1.0), 0.1, color)
    });
    it.bevelled(at(0.0, 0.86, -0.42), at(0.3, 0.2, 0.3), 0.06, DARK);
    rod(it, at(-0.38, 1.0, -0.3), at(0.38, 1.0, -0.3), 0.02, DARK);
    for side in [-1.0_f32, 1.0] {
        rod(
            it,
            at(side * 0.24, 1.0, -0.3),
            at(side * 0.4, 1.0, -0.3),
            0.027,
            RUBBER,
        );
        slab(it, at(side * 0.38, 0.84, -0.62), at(0.13, 0.09, 0.05), DARK);
        slab(it, at(side * 0.4, 0.45, 0.6), at(0.2, 0.03, 1.2), DARK);
    }
    settle(it);
}

/// A ship's wheel on its stand.
pub(crate) fn ship_wheel(it: &mut Solid, color: Color) {
    slab(it, at(0.0, 0.05, 0.05), at(0.5, 0.1, 0.5), color);
    slab(it, at(0.0, 0.5, 0.08), at(0.22, 0.9, 0.2), color);
    it.turned(
        (at(0.0, 0.95, 0.12), -Vec3::Z),
        &[(0.0, 0.05), (0.2, 0.05), (0.24, 0.07), (0.28, 0.03)],
        12,
        BRASS,
    );
    ring(it, at(0.0, 0.95, -0.09), Vec3::Z, 0.33, 0.03, color);
    ring(it, at(0.0, 0.95, -0.125), Vec3::Z, 0.33, 0.008, BRASS);
    for (sin, cos, _) in turns(8) {
        rod(
            it,
            at(sin * 0.05, 0.95 + cos * 0.05, -0.09),
            at(sin * 0.36, 0.95 + cos * 0.36, -0.09),
            0.014,
            color,
        );
        it.turned(
            (at(sin * 0.36, 0.95 + cos * 0.36, -0.09), at(sin, cos, 0.0)),
            &[(0.0, 0.012), (0.04, 0.02), (0.1, 0.014), (0.11, 0.006)],
            7,
            color,
        );
    }
    settle(it);
}

/// An old diving helmet.
pub(crate) fn diving_helmet(it: &mut Solid, color: Color) {
    upright(
        it,
        Vec3::ZERO,
        &[
            (0.0, 0.22),
            (0.03, 0.22),
            (0.1, 0.16),
            (0.13, 0.13),
            (0.16, 0.13),
        ],
        20,
        color,
    );
    orb(it, at(0.0, 0.28, 0.0), at(0.32, 0.32, 0.33), 18, color);
    ring(it, at(0.0, 0.14, 0.0), Vec3::Y, 0.14, 0.014, BRASS);
    for (turn, size) in [(0.0, 0.07), (1.35, 0.052), (-1.35, 0.052)] {
        turned(it, at(0.0, 0.28, 0.0), (Vec3::Y, turn), |it| {
            it.turned(
                (at(0.0, 0.0, -0.14), -Vec3::Z),
                &[(0.0, size), (0.035, size)],
                16,
                BRASS,
            );
            it.turned(
                (at(0.0, 0.0, -0.174), -Vec3::Z),
                &[(0.0, size * 0.78), (0.004, size * 0.74)],
                16,
                DARK,
            );
            for step in [-0.5_f32, 0.5] {
                rod(
                    it,
                    at(step * size, -size, -0.184),
                    at(step * size, size, -0.184),
                    0.004,
                    BRASS,
                );
            }
        });
    }
    for (sin, cos, _) in turns(8) {
        orb(it, at(sin * 0.19, 0.055, cos * 0.19), cube(0.022), 6, BRASS);
    }
    it.pipe(
        &[
            at(0.06, 0.4, 0.08),
            at(0.09, 0.45, 0.14),
            at(0.1, 0.38, 0.2),
        ],
        0.02,
        7,
        BRASS,
    );
    settle(it);
}

/// A bollard with a rope.
pub(crate) fn ship_bollard(it: &mut Solid, color: Color) {
    slab(it, at(0.0, 0.02, 0.0), at(0.6, 0.04, 0.6), IRON);
    upright(
        it,
        at(0.0, 0.03, 0.0),
        &[
            (0.0, 0.2),
            (0.05, 0.15),
            (0.3, 0.13),
            (0.36, 0.2),
            (0.44, 0.21),
            (0.49, 0.14),
            (0.5, 0.05),
        ],
        18,
        color,
    );
    for turn in 0..3_u8 {
        let up = 0.13 + 0.05 * f32::from(turn);
        ring(it, at(0.0, up, 0.0), Vec3::Y, 0.17, 0.026, CREAM);
    }
    it.pipe(
        &[
            at(0.17, 0.13, 0.0),
            at(0.24, 0.07, -0.14),
            at(0.34, 0.03, -0.3),
            at(0.5, 0.027, -0.38),
        ],
        0.026,
        7,
        CREAM,
    );
    for (x, z) in corners(0.23, 0.23) {
        orb(it, at(x, 0.045, z), at(0.05, 0.03, 0.05), 6, STEEL);
    }
}

/// A cleat with a line.
pub(crate) fn dock_cleat(it: &mut Solid, color: Color) {
    for z in [-0.07, 0.07] {
        slab(it, at(0.0, 0.035, z), at(0.06, 0.07, 0.05), color);
    }
    it.pipe(
        &[
            at(0.0, 0.1, 0.2),
            at(0.0, 0.088, 0.1),
            at(0.0, 0.085, 0.0),
            at(0.0, 0.088, -0.1),
            at(0.0, 0.1, -0.2),
        ],
        0.018,
        8,
        color,
    );
    slab(it, at(0.0, 0.006, 0.0), at(0.11, 0.012, 0.28), color);
    it.hoop(
        &[
            at(0.06, 0.05, 0.11),
            at(-0.06, 0.05, 0.11),
            at(-0.06, 0.05, -0.11),
            at(0.06, 0.05, -0.11),
        ],
        0.011,
        6,
        CREAM,
    );
    for turn in 0..3_u8 {
        ring(
            it,
            at(0.22, 0.012 + 0.014 * f32::from(turn), 0.0),
            Vec3::Y,
            0.11 - 0.015 * f32::from(turn),
            0.011,
            CREAM,
        );
    }
    it.pipe(
        &[
            at(0.06, 0.05, 0.08),
            at(0.1, 0.02, 0.1),
            at(0.17, 0.012, 0.09),
        ],
        0.011,
        6,
        CREAM,
    );
    settle(it);
}

/// A buoy with a light.
pub(crate) fn harbor_buoy(it: &mut Solid, color: Color) {
    upright(
        it,
        Vec3::ZERO,
        &[
            (0.0, 0.3),
            (0.1, 0.75),
            (0.5, 0.8),
            (0.6, 0.72),
            (0.64, 0.3),
        ],
        22,
        color,
    );
    upright(
        it,
        at(0.0, 0.22, 0.0),
        &[(0.0, 0.81), (0.12, 0.81)],
        22,
        WHITE,
    );
    for (x, z) in corners(0.42, 0.42) {
        rod(it, at(x, 0.6, z), at(x * 0.4, 2.1, z * 0.4), 0.03, color);
    }
    for (y, out) in [(1.1, 0.34), (1.6, 0.25)] {
        for side in 0..4_u8 {
            turned(
                it,
                Vec3::ZERO,
                (Vec3::Y, f32::from(side) * FRAC_PI_2),
                |it| rod(it, at(-out, y, -out), at(out, y, -out), 0.02, color),
            );
        }
    }
    drum(it, at(0.0, 2.08, 0.0), (0.24, 0.05), IRON);
    drum(it, at(0.0, 2.13, 0.0), (0.09, 0.2), GLOW);
    drum(it, at(0.0, 2.33, 0.0), (0.12, 0.04), IRON);
    for side in 0..4_u8 {
        turned(
            it,
            Vec3::ZERO,
            (Vec3::Y, f32::from(side) * FRAC_PI_2),
            |it| it.block(at(0.0, 1.35, -0.3), at(0.34, 0.34, 0.015), WHITE),
        );
    }
    for x in [-0.72, 0.72] {
        ring(it, at(x, 0.66, 0.0), Vec3::X, 0.09, 0.02, IRON);
    }
    settle(it);
}

/// A pot for crabs.
pub(crate) fn crab_pot(it: &mut Solid, color: Color) {
    for y in [0.02, 0.34] {
        it.hoop(
            &[
                at(-0.4, y, -0.3),
                at(0.4, y, -0.3),
                at(0.4, y, 0.3),
                at(-0.4, y, 0.3),
            ],
            0.018,
            6,
            color,
        );
    }
    for (x, z) in corners(0.4, 0.3) {
        rod(it, at(x, 0.02, z), at(x, 0.34, z), 0.016, color);
    }
    for (n, _, _) in each(7, 1) {
        for y in [0.02, 0.34] {
            it.bar(at(n * 0.11, y, -0.3), at(n * 0.11, y, 0.3), 0.005, 4, STEEL);
        }
        for z in [-0.3, 0.3] {
            it.bar(
                at(n * 0.11, 0.02, z),
                at(n * 0.11, 0.34, z),
                0.005,
                4,
                STEEL,
            );
        }
        for x in [-0.4, 0.4] {
            it.bar(
                at(x, 0.02, n * 0.085),
                at(x, 0.34, n * 0.085),
                0.005,
                4,
                STEEL,
            );
        }
    }
    for y in [0.13, 0.24] {
        it.hoop(
            &[
                at(-0.4, y, -0.3),
                at(0.4, y, -0.3),
                at(0.4, y, 0.3),
                at(-0.4, y, 0.3),
            ],
            0.005,
            4,
            STEEL,
        );
    }
    orb(it, at(0.3, 0.44, 0.1), at(0.16, 0.22, 0.16), 11, YELLOW);
    it.pipe(
        &[
            at(0.3, 0.35, 0.1),
            at(0.1, 0.37, -0.1),
            at(-0.15, 0.37, 0.05),
            at(-0.3, 0.37, -0.1),
        ],
        0.01,
        5,
        CREAM,
    );
    settle(it);
}

/// An anchor.
pub(crate) fn ship_anchor(it: &mut Solid, color: Color) {
    turned(it, at(0.0, 0.0, 0.0), (Vec3::X, 0.0), |it| {
        slab(it, at(0.0, 0.75, 0.0), at(0.1, 1.2, 0.08), color);
        it.pipe(
            &[
                at(-0.55, 0.5, 0.0),
                at(-0.42, 0.2, 0.0),
                at(-0.2, 0.08, 0.0),
                at(0.0, 0.05, 0.0),
                at(0.2, 0.08, 0.0),
                at(0.42, 0.2, 0.0),
                at(0.55, 0.5, 0.0),
            ],
            0.05,
            9,
            color,
        );
        for side in [-1.0_f32, 1.0] {
            it.plate(
                at(side * 0.54, 0.5, 0.0),
                &[(-0.13, -0.08), (0.13, -0.08), (0.0, 0.17)],
                0.05,
                (color, color),
            );
        }
        rod(it, at(-0.36, 1.2, 0.0), at(0.36, 1.2, 0.0), 0.03, color);
        for x in [-0.37, 0.37] {
            orb(it, at(x, 1.2, 0.0), cube(0.1), 8, color);
        }
        ring(it, at(0.0, 1.43, 0.0), Vec3::Z, 0.09, 0.02, color);
    });
    slab(it, at(0.0, 0.03, 0.0), at(0.5, 0.06, 0.36), CONCRETE);
    for link in 0..5_u8 {
        let y = 1.33 - 0.13 * f32::from(link);
        let axis = if link % 2 == 0 { Vec3::X } else { Vec3::Z };
        it.hoop(
            &round(
                at(0.1 + 0.02 * f32::from(link), y, -0.07),
                axis,
                (0.05, 0.08),
                10,
            ),
            0.013,
            5,
            IRON,
        );
    }
    settle(it);
}

/// A locker for a boat's things.
pub(crate) fn dock_box(it: &mut Solid, color: Color) {
    it.bevelled(at(0.0, 0.3, 0.0), at(1.2, 0.6, 0.6), 0.03, color);
    turned(it, at(0.0, 0.66, 0.02), (Vec3::X, -0.1), |it| {
        it.bevelled(Vec3::ZERO, at(1.28, 0.1, 0.68), 0.035, color)
    });
    for x in [-0.35, 0.35] {
        slab(it, at(x, 0.55, -0.31), at(0.06, 0.12, 0.03), STEEL);
    }
    label(it, (0.0, 0.28), -0.3015, (0.5, 0.16), BLUE);
    for x in [-0.2, 0.0, 0.2] {
        label(it, (x, 0.28), -0.304, (0.1, 0.02), WHITE);
    }
    it.hoop(
        &round(at(0.42, 0.28, -0.33), Vec3::Z, (0.1, 0.13), 14),
        0.014,
        6,
        GREEN,
    );
    it.hoop(
        &round(at(0.42, 0.28, -0.355), Vec3::Z, (0.09, 0.12), 14),
        0.014,
        6,
        GREEN,
    );
    settle(it);
}

/// A post with power for boats.
pub(crate) fn shore_power_post(it: &mut Solid, color: Color) {
    slab(it, at(0.0, 0.02, 0.0), at(0.36, 0.04, 0.36), CONCRETE);
    it.bevelled(at(0.0, 0.5, 0.0), at(0.26, 0.94, 0.24), 0.03, color);
    it.bevelled(at(0.0, 1.03, 0.0), at(0.29, 0.13, 0.27), 0.02, GLOW);
    it.bevelled(at(0.0, 1.12, 0.0), at(0.32, 0.06, 0.3), 0.02, BLUE);
    for (y, tone) in [(0.78, BLUE), (0.6, YELLOW)] {
        it.turned(
            (at(0.0, y, -0.11), at(0.0, -0.3, -1.0)),
            &[(0.0, 0.055), (0.05, 0.055), (0.06, 0.04)],
            12,
            tone,
        );
    }
    it.pipe(
        &[
            at(0.0, 0.58, -0.17),
            at(0.02, 0.5, -0.24),
            at(0.1, 0.25, -0.24),
            at(0.18, 0.03, -0.18),
            at(0.34, 0.02, -0.05),
        ],
        0.018,
        6,
        YELLOW,
    );
    it.pipe(
        &[
            at(-0.13, 0.35, 0.0),
            at(-0.19, 0.36, 0.0),
            at(-0.21, 0.31, 0.0),
        ],
        0.014,
        6,
        BRASS,
    );
    settle(it);
}

/// Crates of fish on ice.
pub(crate) fn fish_crates(it: &mut Solid, color: Color) {
    for (level, turn) in [(0_u8, 0.0), (1, 0.06), (2, -0.05)] {
        let y = 0.19 * f32::from(level);
        turned(it, at(0.0, y, 0.0), (Vec3::Y, turn), |it| {
            it.block(at(0.0, 0.015, 0.0), at(0.76, 0.03, 0.44), color);
            for z in [-0.22, 0.22] {
                slab(it, at(0.0, 0.1, z), at(0.8, 0.18, 0.03), color);
                it.block(at(0.0, 0.13, z * 1.08), at(0.2, 0.04, 0.006), DARK);
            }
            for x in [-0.385, 0.385] {
                slab(it, at(x, 0.1, 0.0), at(0.03, 0.18, 0.44), color);
            }
            it.block(at(0.0, 0.1, 0.0), at(0.74, 0.08, 0.41), WHITE);
        });
    }
    for (x, z, number) in each(6, 2) {
        let (x, z) = (x * 0.115, z * 0.19);
        let tone = if number % 3 == 0 {
            [0.45, 0.16, 0.12, 1.0]
        } else {
            [0.3, 0.36, 0.42, 1.0]
        };
        orb(it, at(x, 0.54, z), at(0.07, 0.06, 0.2), 8, tone);
        it.face(
            &[
                at(x - 0.04, 0.545, z + 0.14),
                at(x + 0.04, 0.545, z + 0.14),
                at(x, 0.55, z + 0.08),
            ],
            tone,
        );
        orb(it, at(x + 0.02, 0.56, z - 0.075), cube(0.014), 5, DARK);
    }
    settle(it);
}

/// A heap of fishing net.
pub(crate) fn net_heap(it: &mut Solid, color: Color) {
    stone(
        it,
        at(0.0, 0.17, 0.0),
        at(1.3, 0.4, 0.95),
        5,
        shade(color, 0.7),
    );
    stone(it, at(0.15, 0.33, 0.05), at(0.75, 0.36, 0.6), 2, color);
    for (sin, cos, number) in turns(9) {
        let out = 0.45 + 0.05 * f32::from(number % 3);
        orb(
            it,
            at(
                sin * out * 1.25,
                0.16 + 0.05 * f32::from(number % 4),
                cos * out * 0.95,
            ),
            at(0.13, 0.11, 0.13),
            8,
            [0.8, 0.3, 0.03, 1.0],
        );
    }
    for turn in 0..5_u8 {
        let spin = 0.6 * f32::from(turn);
        let (sin, cos) = spin.sin_cos();
        it.pipe(
            &[
                at(cos * 0.62, 0.05, sin * 0.45),
                at(cos * 0.4, 0.42, sin * 0.3),
                at(-cos * 0.1, 0.5, -sin * 0.1),
                at(-cos * 0.5, 0.35, -sin * 0.36),
                at(-cos * 0.68, 0.03, -sin * 0.5),
            ],
            0.014,
            5,
            CREAM,
        );
    }
    settle(it);
}
