//! Animals in bronze and stone.

use super::bits::{
    BRASS, CONCRETE, CREAM, DARK, YELLOW, corners, cube, each, limb, orb, plinth, rod, settle,
    slab, stone_as, thick_leaf, turned, upright,
};
use super::{WHITE, at};
use crate::solid::{Color, Solid, shade};
use ow_math::Vec3;

/// Leaping dolphins in bronze.
pub(crate) fn dolphin_statue(it: &mut Solid, color: Color) {
    upright(
        it,
        Vec3::ZERO,
        &[(0.0, 0.85), (0.35, 0.85), (0.4, 0.78)],
        20,
        CONCRETE,
    );
    it.turned(
        (at(0.0, 0.38, 0.0), Vec3::Y),
        &[(0.0, 0.7), (0.12, 0.5), (0.5, 0.2), (0.9, 0.1)],
        12,
        shade(color, 1.4),
    );
    for (side, lift) in [(-1.0_f32, 0.0_f32), (1.0, 0.45)] {
        let x = side * 0.25;
        let spots = [
            (0.55_f32, 0.85_f32, 0.05_f32),
            (0.42, 1.12, 0.1),
            (0.2, 1.36, 0.17),
            (-0.08, 1.48, 0.2),
            (-0.36, 1.45, 0.17),
            (-0.56, 1.33, 0.11),
        ];
        for pair in spots.windows(2) {
            let [(z, y, wide), (to_z, to_y, to_wide)] = *pair else {
                continue;
            };
            let (a, b) = (at(x, y + lift, z * side), at(x, to_y + lift, to_z * side));
            it.turned(
                (a, b - a),
                &[(0.0, wide), ((b - a).length(), to_wide)],
                12,
                color,
            );
            orb(it, b, cube(to_wide * 2.0), 11, color);
        }
        it.turned(
            (at(x, 1.33 + lift, side * -0.56), at(0.0, -0.35, -side)),
            &[(0.0, 0.07), (0.2, 0.03)],
            9,
            color,
        );
        it.turned(
            (at(x, 1.6 + lift, side * -0.05), at(0.0, 0.9, side * 0.6)),
            &[(0.0, 0.1), (0.24, 0.01)],
            8,
            color,
        );
        for out in [-1.0_f32, 1.0] {
            thick_leaf(
                it,
                at(x, 0.88 + lift, side * 0.52),
                at(x + out * 0.3, 0.68 + lift, side * 0.72),
                0.16,
                color,
            );
            thick_leaf(
                it,
                at(x + out * 0.14, 1.34 + lift, side * -0.3),
                at(x + out * 0.34, 1.06 + lift, side * -0.16),
                0.13,
                shade(color, 0.85),
            );
        }
    }
    settle(it);
}

/// A sea lion in bronze.
pub(crate) fn sea_lion_statue(it: &mut Solid, color: Color) {
    stone_as(
        it,
        at(0.0, 0.25, 0.0),
        at(1.4, 0.65, 1.8),
        (6, 12, 0.14),
        CONCRETE,
    );
    for (y, z, wide) in [
        (0.68, 0.55, 0.3),
        (0.78, 0.3, 0.44),
        (0.92, 0.02, 0.5),
        (1.12, -0.2, 0.44),
        (1.34, -0.34, 0.34),
        (1.52, -0.42, 0.27),
    ] {
        orb(it, at(0.0, y, z), at(wide, wide, 0.46), 12, color);
    }
    orb(it, at(0.0, 1.66, -0.5), at(0.24, 0.23, 0.3), 12, color);
    it.turned(
        (at(0.0, 1.65, -0.58), at(0.0, 0.1, -1.0)),
        &[(0.0, 0.09), (0.13, 0.045)],
        9,
        color,
    );
    for side in [-1.0_f32, 1.0] {
        limb(
            it,
            [
                at(side * 0.2, 1.0, -0.12),
                at(side * 0.34, 0.72, -0.28),
                at(side * 0.46, 0.55, -0.42),
            ],
            (0.09, 0.07, 0.05),
            color,
        );
        thick_leaf(
            it,
            at(side * 0.06, 0.66, 0.62),
            at(side * 0.32, 0.6, 0.95),
            0.18,
            color,
        );
        orb(it, at(side * 0.1, 1.7, -0.58), cube(0.035), 6, DARK);
    }
    settle(it);
}

/// A pelican in bronze.
pub(crate) fn pelican_statue(it: &mut Solid, color: Color) {
    plinth(it, (0.6, 0.7, 0.6), CONCRETE);
    for side in [-1.0_f32, 1.0] {
        rod(
            it,
            at(side * 0.1, 0.7, 0.02),
            at(side * 0.09, 1.0, 0.06),
            0.028,
            color,
        );
        orb(
            it,
            at(side * 0.1, 0.72, -0.04),
            at(0.14, 0.05, 0.2),
            7,
            color,
        );
        for step in 0..3_u8 {
            let down = f32::from(step);
            orb(
                it,
                at(side * 0.22, 1.28 - 0.08 * down, 0.16 + 0.12 * down),
                at(0.14, 0.34, 0.66 - 0.08 * down),
                9,
                shade(color, 0.85 + 0.12 * down),
            );
        }
    }
    orb(it, at(0.0, 1.22, 0.1), at(0.44, 0.52, 0.8), 13, color);
    it.pipe(
        &[
            at(0.0, 1.3, -0.2),
            at(0.0, 1.48, -0.38),
            at(0.0, 1.72, -0.34),
            at(0.0, 1.9, -0.24),
            at(0.0, 2.0, -0.26),
        ],
        0.07,
        9,
        color,
    );
    orb(it, at(0.0, 2.02, -0.28), at(0.17, 0.17, 0.25), 10, color);
    it.turned(
        (at(0.0, 2.0, -0.36), at(0.0, -0.9, -0.42)),
        &[(0.0, 0.05), (0.2, 0.085), (0.6, 0.012)],
        9,
        shade(color, 1.35),
    );
    settle(it);
}

/// A bear in bronze.
pub(crate) fn bear_statue(it: &mut Solid, color: Color) {
    plinth(it, (1.1, 0.5, 2.0), CONCRETE);
    for (x, z) in corners(0.27, 0.55) {
        it.turned(
            (at(x, 0.5, z), Vec3::Y),
            &[(0.0, 0.13), (0.1, 0.12), (0.45, 0.15), (0.75, 0.2)],
            10,
            color,
        );
        orb(it, at(x, 0.55, z - 0.07), at(0.26, 0.15, 0.38), 8, color);
    }
    orb(it, at(0.0, 1.32, 0.4), at(0.82, 0.86, 0.95), 14, color);
    orb(it, at(0.0, 1.38, -0.15), at(0.78, 0.84, 1.1), 14, color);
    orb(it, at(0.0, 1.62, -0.3), at(0.56, 0.5, 0.6), 11, color);
    orb(it, at(0.0, 1.42, -0.78), at(0.48, 0.5, 0.62), 12, color);
    orb(it, at(0.0, 1.42, -1.04), at(0.42, 0.4, 0.42), 12, color);
    it.turned(
        (at(0.0, 1.35, -1.14), at(0.0, -0.18, -1.0)),
        &[(0.0, 0.14), (0.16, 0.1), (0.24, 0.07)],
        10,
        shade(color, 1.2),
    );
    for side in [-1.0_f32, 1.0] {
        orb(
            it,
            at(side * 0.16, 1.63, -0.97),
            at(0.13, 0.14, 0.07),
            8,
            color,
        );
        orb(it, at(side * 0.1, 1.47, -1.22), cube(0.035), 6, DARK);
    }
    settle(it);
}

/// An eagle on a column.
pub(crate) fn eagle_statue(it: &mut Solid, color: Color) {
    for (y, size) in [(0.1, 1.1), (0.28, 0.85)] {
        slab(it, at(0.0, y, 0.0), at(size, 0.2, size), CONCRETE);
    }
    upright(
        it,
        at(0.0, 0.38, 0.0),
        &[
            (0.0, 0.3),
            (0.1, 0.24),
            (1.7, 0.21),
            (1.8, 0.32),
            (1.92, 0.32),
        ],
        16,
        CONCRETE,
    );
    orb(it, at(0.0, 2.36, 0.0), cube(0.34), 12, color);
    it.turned(
        (at(0.0, 2.5, 0.16), at(0.0, 1.0, -0.38)),
        &[(0.0, 0.1), (0.15, 0.17), (0.38, 0.15), (0.52, 0.09)],
        11,
        color,
    );
    orb(
        it,
        at(0.0, 3.04, -0.08),
        at(0.16, 0.17, 0.2),
        10,
        shade(color, 1.3),
    );
    it.turned(
        (at(0.0, 3.03, -0.16), at(0.0, -0.45, -1.0)),
        &[(0.0, 0.04), (0.1, 0.008)],
        7,
        BRASS,
    );
    thick_leaf(it, at(0.0, 2.56, 0.18), at(0.0, 2.3, 0.56), 0.3, color);
    for side in [-1.0_f32, 1.0] {
        rod(
            it,
            at(side * 0.07, 2.58, 0.08),
            at(side * 0.08, 2.48, 0.0),
            0.04,
            color,
        );
        it.pipe(
            &[
                at(side * 0.1, 2.84, 0.05),
                at(side * 0.4, 3.08, 0.1),
                at(side * 0.72, 3.22, 0.12),
            ],
            0.05,
            8,
            color,
        );
        for feather in 0..8_u8 {
            let share = f32::from(feather) / 7.0;
            thick_leaf(
                it,
                at(side * (0.12 + 0.56 * share), 2.86 + 0.34 * share, 0.1),
                at(
                    side * (0.22 + 0.9 * share),
                    2.42 + 0.5 * share * share,
                    0.22,
                ),
                0.14,
                shade(color, 0.85 + 0.15 * f32::from(feather % 2)),
            );
        }
    }
    settle(it);
}

/// A stag in bronze.
pub(crate) fn deer_statue(it: &mut Solid, color: Color) {
    plinth(it, (0.8, 0.45, 1.6), CONCRETE);
    for (x, z, bend) in [
        (-0.13, 0.42, 0.08),
        (0.13, 0.42, 0.08),
        (-0.12, -0.42, -0.04),
        (0.12, -0.42, -0.04),
    ] {
        limb(
            it,
            [at(x, 1.2, z), at(x, 0.84, z + bend), at(x, 0.48, z)],
            (0.1, 0.045, 0.032),
            color,
        );
    }
    orb(it, at(0.0, 1.32, 0.3), at(0.42, 0.48, 0.66), 13, color);
    orb(it, at(0.0, 1.35, -0.1), at(0.4, 0.46, 0.8), 13, color);
    orb(it, at(0.0, 1.4, -0.38), at(0.4, 0.5, 0.48), 12, color);
    it.turned(
        (at(0.0, 1.48, -0.44), at(0.0, 1.0, -0.42)),
        &[(0.0, 0.18), (0.3, 0.11), (0.56, 0.085)],
        11,
        color,
    );
    it.turned(
        (at(0.0, 2.05, -0.64), at(0.0, -0.35, -1.0)),
        &[(0.0, 0.085), (0.1, 0.095), (0.26, 0.055), (0.32, 0.04)],
        10,
        color,
    );
    for side in [-1.0_f32, 1.0] {
        thick_leaf(
            it,
            at(side * 0.06, 2.1, -0.6),
            at(side * 0.26, 2.16, -0.55),
            0.09,
            color,
        );
        let tone = shade(color, 1.4);
        it.pipe(
            &[
                at(side * 0.05, 2.12, -0.64),
                at(side * 0.2, 2.35, -0.56),
                at(side * 0.34, 2.55, -0.58),
                at(side * 0.3, 2.8, -0.68),
            ],
            0.02,
            6,
            tone,
        );
        for (from, to) in [
            (at(0.09, 2.2, -0.62), at(0.12, 2.4, -0.85)),
            (at(0.2, 2.35, -0.56), at(0.42, 2.44, -0.68)),
            (at(0.34, 2.55, -0.58), at(0.5, 2.74, -0.55)),
        ] {
            rod(
                it,
                at(side * from.x, from.y, from.z),
                at(side * to.x, to.y, to.z),
                0.016,
                tone,
            );
        }
    }
    it.turned(
        (at(0.0, 1.48, 0.6), at(0.0, -0.5, 0.6)),
        &[(0.0, 0.05), (0.16, 0.015)],
        7,
        color,
    );
    settle(it);
}

/// An elephant of stone.
pub(crate) fn elephant_statue(it: &mut Solid, color: Color) {
    slab(it, at(0.0, 0.1, 0.0), at(1.3, 0.2, 2.0), shade(color, 0.8));
    for (x, z) in corners(0.28, 0.48) {
        it.turned(
            (at(x, 0.2, z), Vec3::Y),
            &[(0.0, 0.19), (0.08, 0.18), (0.7, 0.19), (0.9, 0.22)],
            11,
            color,
        );
    }
    orb(it, at(0.0, 1.35, 0.15), at(1.0, 1.05, 1.5), 15, color);
    orb(it, at(0.0, 1.68, -0.68), at(0.66, 0.74, 0.62), 13, color);
    it.pipe(
        &[
            at(0.0, 1.62, -0.9),
            at(0.0, 1.35, -1.08),
            at(0.0, 0.95, -1.14),
            at(0.0, 0.66, -1.2),
            at(0.0, 0.56, -1.36),
            at(0.0, 0.68, -1.48),
        ],
        0.1,
        10,
        color,
    );
    for side in [-1.0_f32, 1.0] {
        turned(
            it,
            at(side * 0.46, 1.66, -0.55),
            (Vec3::Y, side * -0.55),
            |it| orb(it, Vec3::ZERO, at(0.5, 0.78, 0.09), 11, shade(color, 0.9)),
        );
        it.pipe(
            &[
                at(side * 0.17, 1.45, -0.9),
                at(side * 0.22, 1.25, -1.1),
                at(side * 0.2, 1.24, -1.32),
            ],
            0.038,
            8,
            WHITE,
        );
        orb(it, at(side * 0.24, 1.76, -0.92), cube(0.05), 7, DARK);
    }
    rod(it, at(0.0, 1.5, 0.86), at(0.0, 0.95, 0.95), 0.025, color);
    settle(it);
}

/// A great tortoise in bronze.
pub(crate) fn tortoise_statue(it: &mut Solid, color: Color) {
    orb(it, at(0.0, 0.42, 0.0), at(1.0, 0.72, 1.3), 16, color);
    upright(
        it,
        at(0.0, 0.28, 0.0),
        &[(0.0, 0.5), (0.08, 0.52)],
        18,
        shade(color, 0.7),
    );
    for (x, z, size) in [
        (0.0, 0.0, 0.42),
        (0.0, -0.38, 0.32),
        (0.0, 0.38, 0.32),
        (-0.3, -0.18, 0.3),
        (0.3, -0.18, 0.3),
        (-0.3, 0.2, 0.3),
        (0.3, 0.2, 0.3),
    ] {
        let high = 0.42
            + 0.36
                * (1.0_f32 - (x / 0.5_f32).powi(2) - (z / 0.65_f32).powi(2))
                    .max(0.0)
                    .sqrt();
        orb(
            it,
            at(x, high - 0.05, z),
            at(size, 0.16, size),
            6,
            shade(color, 1.35),
        );
    }
    for (x, z) in corners(0.42, 0.45) {
        it.turned(
            (at(x, 0.0, z), at(-x * 0.3, 1.0, -z * 0.3)),
            &[(0.0, 0.14), (0.4, 0.13)],
            9,
            shade(color, 0.85),
        );
    }
    it.pipe(
        &[
            at(0.0, 0.35, -0.5),
            at(0.0, 0.42, -0.72),
            at(0.0, 0.58, -0.84),
        ],
        0.1,
        10,
        shade(color, 0.85),
    );
    orb(
        it,
        at(0.0, 0.62, -0.9),
        at(0.22, 0.21, 0.3),
        11,
        shade(color, 0.9),
    );
    for side in [-1.0_f32, 1.0] {
        orb(it, at(side * 0.09, 0.66, -0.98), cube(0.035), 6, DARK);
    }
    settle(it);
}

/// An owl carved from a trunk.
pub(crate) fn owl_post(it: &mut Solid, color: Color) {
    upright(
        it,
        Vec3::ZERO,
        &[
            (0.0, 0.36),
            (0.08, 0.3),
            (0.75, 0.27),
            (0.8, 0.31),
            (0.88, 0.3),
        ],
        13,
        shade(color, 0.6),
    );
    orb(it, at(0.0, 1.22, 0.0), at(0.5, 0.78, 0.46), 14, color);
    orb(it, at(0.0, 1.66, -0.02), at(0.46, 0.4, 0.42), 13, color);
    for side in [-1.0_f32, 1.0] {
        it.turned(
            (at(side * 0.1, 1.69, -0.17), at(side * 0.15, 0.0, -1.0)),
            &[(0.0, 0.1), (0.05, 0.095)],
            14,
            CREAM,
        );
        it.turned(
            (at(side * 0.108, 1.69, -0.215), at(side * 0.15, 0.0, -1.0)),
            &[(0.0, 0.05), (0.02, 0.04)],
            11,
            DARK,
        );
        it.turned(
            (at(side * 0.15, 1.8, 0.0), at(side * 0.35, 1.0, 0.0)),
            &[(0.0, 0.07), (0.16, 0.006)],
            7,
            color,
        );
        turned(
            it,
            at(side * 0.23, 1.2, 0.04),
            (Vec3::Z, side * 0.12),
            |it| orb(it, Vec3::ZERO, at(0.14, 0.64, 0.4), 10, shade(color, 0.7)),
        );
        for toe in [-0.05, 0.0, 0.05] {
            orb(
                it,
                at(side * 0.11 + toe, 0.9, -0.2),
                at(0.045, 0.05, 0.1),
                6,
                CREAM,
            );
        }
    }
    it.turned(
        (at(0.0, 1.62, -0.2), at(0.0, -0.8, -0.6)),
        &[(0.0, 0.035), (0.09, 0.004)],
        7,
        YELLOW,
    );
    for (x, y, number) in each(3, 4) {
        orb(
            it,
            at(
                x * 0.1,
                1.2 + y * 0.12,
                -0.225 + y.abs() * 0.012 + x.abs() * 0.025,
            ),
            at(0.085, 0.1, 0.04),
            6,
            if number % 2 == 0 {
                shade(color, 1.4)
            } else {
                shade(color, 1.2)
            },
        );
    }
    settle(it);
}
