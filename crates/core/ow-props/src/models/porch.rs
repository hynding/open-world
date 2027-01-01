//! What stands before a house.

use super::bits::{
    BLUE, DARK, EARTH, LEAF, RED, WALNUT, YELLOW, cube, cushion, each, label, leaf, orb, rod,
    ruffle, settle, slab, stone_as, turned, turns, upright, wheel,
};
use super::{IRON, STEEL, WHITE, WOOD, at};
use crate::solid::{Color, Solid, round, shade};
use ow_math::Vec3;
use std::f32::consts::FRAC_PI_2;

/// Three bins on wheels.
pub(crate) fn wheeled_bins(it: &mut Solid, color: Color) {
    for (x, tone) in [
        (-0.66, color),
        (0.0, [0.05, 0.2, 0.07, 1.0]),
        (0.66, [0.05, 0.055, 0.06, 1.0]),
    ] {
        let side = [(-0.24, 0.05), (0.22, 0.05), (0.3, 1.0), (-0.3, 1.0)];
        turned(it, at(x, 0.0, 0.0), (Vec3::Y, FRAC_PI_2), |it| {
            it.plate(Vec3::ZERO, &side, 0.52, (tone, tone))
        });
        turned(it, at(x, 1.03, -0.01), (Vec3::X, -0.06), |it| {
            it.bevelled(Vec3::ZERO, at(0.6, 0.07, 0.68), 0.025, shade(tone, 1.3))
        });
        for side in [-0.25, 0.25] {
            wheel(it, at(x + side, 0.11, 0.25), (0.11, 0.05), STEEL);
        }
        rod(
            it,
            at(x - 0.22, 0.98, 0.38),
            at(x + 0.22, 0.98, 0.38),
            0.016,
            tone,
        );
        label(it, (x, 0.72), -0.285, (0.2, 0.16), WHITE);
    }
    settle(it);
}

/// Three plastic flamingos.
pub(crate) fn flamingos(it: &mut Solid, color: Color) {
    for (x, z, turn, lift) in [
        (-0.45, 0.1, 0.4, 0.0),
        (0.1, -0.15, -0.2, 0.08),
        (0.5, 0.2, 0.9, -0.05),
    ] {
        turned(it, at(x, lift, z), (Vec3::Y, turn), |it| {
            for side in [-0.03, 0.03] {
                it.bar(at(side, -lift, 0.0), at(side, 0.5, 0.02), 0.006, 5, IRON);
            }
            orb(it, at(0.0, 0.58, 0.02), at(0.17, 0.22, 0.38), 12, color);
            it.turned(
                (at(0.0, 0.6, 0.17), at(0.0, -0.25, 1.0)),
                &[(0.0, 0.06), (0.16, 0.01)],
                8,
                shade(color, 0.8),
            );
            it.pipe(
                &[
                    at(0.0, 0.64, -0.14),
                    at(0.0, 0.78, -0.25),
                    at(0.0, 0.92, -0.2),
                    at(0.0, 1.02, -0.14),
                    at(0.0, 1.06, -0.21),
                    at(0.0, 1.0, -0.28),
                ],
                0.022,
                7,
                color,
            );
            it.turned(
                (at(0.0, 1.02, -0.26), at(0.0, -0.9, -0.5)),
                &[(0.0, 0.02), (0.05, 0.014), (0.09, 0.004)],
                7,
                DARK,
            );
        });
    }
    settle(it);
}

/// A swing seat on a frame.
pub(crate) fn porch_swing(it: &mut Solid, color: Color) {
    for side in [-1.0_f32, 1.0] {
        rod(
            it,
            at(side * 1.0, 0.0, -0.55),
            at(side * 0.85, 1.9, 0.0),
            0.04,
            color,
        );
        rod(
            it,
            at(side * 1.0, 0.0, 0.55),
            at(side * 0.85, 1.9, 0.0),
            0.04,
            color,
        );
        rod(
            it,
            at(side * 0.95, 0.6, -0.38),
            at(side * 0.95, 0.6, 0.38),
            0.025,
            color,
        );
        for z in [-0.22, 0.25] {
            it.bar(
                at(side * 0.68, 1.9, 0.0),
                at(side * 0.68, 0.72, z),
                0.008,
                5,
                STEEL,
            );
        }
        slab(it, at(side * 0.68, 0.7, 0.02), at(0.07, 0.03, 0.56), color);
        slab(it, at(side * 0.68, 0.58, -0.2), at(0.05, 0.24, 0.05), color);
    }
    rod(it, at(-0.95, 1.9, 0.0), at(0.95, 1.9, 0.0), 0.045, color);
    for (_, z, _) in each(1, 5) {
        slab(it, at(0.0, 0.47, z * 0.1), at(1.36, 0.025, 0.085), color);
    }
    for (_, y, _) in each(1, 5) {
        slab(
            it,
            at(0.0, 0.76 + y * 0.11, 0.27 + y * 0.025),
            at(1.36, 0.085, 0.02),
            color,
        );
    }
    for (x, tone) in [(-0.42, BLUE), (0.42, [0.7, 0.3, 0.1, 1.0])] {
        cushion(it, at(x, 0.66, 0.15), at(0.38, 0.36, 0.13), tone);
    }
    settle(it);
}

/// A sign that a house is for sale.
pub(crate) fn house_for_sale_sign(it: &mut Solid, color: Color) {
    slab(it, at(-0.35, 0.85, 0.0), at(0.09, 1.7, 0.09), WHITE);
    slab(it, at(0.05, 1.55, 0.0), at(0.98, 0.08, 0.06), WHITE);
    for x in [-0.12, 0.38] {
        it.hoop(
            &round(at(x, 1.47, 0.0), Vec3::Z, (0.02, 0.05), 8),
            0.005,
            4,
            IRON,
        );
    }
    slab(it, at(0.13, 1.14, 0.0), at(0.66, 0.56, 0.03), color);
    it.block(at(0.13, 1.14, -0.017), at(0.6, 0.5, 0.004), WHITE);
    it.plate(
        at(0.13, 1.16, -0.021),
        &[
            (-0.15, 0.0),
            (0.15, 0.0),
            (0.15, 0.1),
            (0.0, 0.2),
            (-0.15, 0.1),
        ],
        0.004,
        (color, color),
    );
    it.block(at(0.13, 1.19, -0.025), at(0.06, 0.09, 0.004), WHITE);
    for (y, wide) in [(1.07, 0.44), (1.0, 0.3), (0.95, 0.36)] {
        it.block(at(0.13, y, -0.021), at(wide, 0.03, 0.004), DARK);
    }
    settle(it);
}

/// A stone urn with flowers.
pub(crate) fn garden_urn(it: &mut Solid, color: Color) {
    slab(it, at(0.0, 0.16, 0.0), at(0.42, 0.32, 0.42), color);
    upright(
        it,
        at(0.0, 0.32, 0.0),
        &[
            (0.0, 0.16),
            (0.04, 0.15),
            (0.1, 0.07),
            (0.16, 0.08),
            (0.24, 0.2),
            (0.42, 0.23),
            (0.5, 0.28),
            (0.54, 0.28),
            (0.53, 0.22),
        ],
        18,
        color,
    );
    for (sin, cos, number) in turns(9) {
        let out = 0.13 + 0.06 * f32::from(number % 2);
        ruffle(
            it,
            at(sin * out, 0.98 - out * 0.3, cos * out),
            0.07,
            [[0.7, 0.05, 0.2, 1.0], WHITE, [0.75, 0.3, 0.5, 1.0]][usize::from(number % 3)],
        );
        leaf(
            it,
            at(sin * 0.2, 0.86, cos * 0.2),
            at(sin * 0.38, 0.62, cos * 0.38),
            0.1,
            LEAF,
        );
    }
    orb(it, at(0.0, 0.92, 0.0), at(0.42, 0.2, 0.42), 10, LEAF);
    settle(it);
}

/// A lion of stone.
pub(crate) fn stone_lion(it: &mut Solid, color: Color) {
    slab(
        it,
        at(0.0, 0.14, 0.0),
        at(0.5, 0.28, 0.9),
        shade(color, 0.85),
    );
    orb(it, at(0.0, 0.5, 0.2), at(0.36, 0.46, 0.5), 13, color);
    it.turned(
        (at(0.0, 0.42, 0.14), at(0.0, 1.0, -0.55)),
        &[(0.0, 0.2), (0.2, 0.19), (0.45, 0.15)],
        13,
        color,
    );
    orb(
        it,
        at(0.0, 0.88, -0.14),
        at(0.46, 0.48, 0.32),
        13,
        shade(color, 0.8),
    );
    orb(it, at(0.0, 0.9, -0.24), at(0.27, 0.3, 0.26), 12, color);
    orb(it, at(0.0, 0.84, -0.36), at(0.16, 0.14, 0.14), 10, color);
    orb(
        it,
        at(0.0, 0.89, -0.42),
        at(0.06, 0.035, 0.03),
        7,
        shade(color, 0.5),
    );
    for side in [-1.0_f32, 1.0] {
        orb(it, at(side * 0.065, 0.95, -0.35), cube(0.03), 6, DARK);
        orb(
            it,
            at(side * 0.13, 1.06, -0.18),
            at(0.09, 0.09, 0.05),
            8,
            color,
        );
        it.bar(
            at(side * 0.11, 0.68, -0.16),
            at(side * 0.12, 0.33, -0.26),
            0.062,
            9,
            color,
        );
        orb(
            it,
            at(side * 0.12, 0.32, -0.32),
            at(0.14, 0.1, 0.2),
            9,
            color,
        );
        orb(it, at(side * 0.2, 0.4, 0.2), at(0.16, 0.26, 0.36), 9, color);
        orb(
            it,
            at(side * 0.21, 0.32, 0.02),
            at(0.13, 0.09, 0.22),
            8,
            color,
        );
    }
    it.pipe(
        &[
            at(0.1, 0.34, 0.4),
            at(0.24, 0.31, 0.34),
            at(0.27, 0.31, 0.15),
        ],
        0.025,
        7,
        color,
    );
    settle(it);
}

/// A bush cut in three balls.
pub(crate) fn topiary(it: &mut Solid, color: Color) {
    slab(it, at(0.0, 0.2, 0.0), at(0.46, 0.4, 0.46), WHITE);
    for side in 0..4_u8 {
        turned(
            it,
            Vec3::ZERO,
            (Vec3::Y, f32::from(side) * FRAC_PI_2),
            |it| {
                slab(
                    it,
                    at(0.0, 0.2, -0.235),
                    at(0.34, 0.28, 0.015),
                    shade(WHITE, 0.85),
                )
            },
        );
    }
    it.block(at(0.0, 0.4, 0.0), at(0.4, 0.015, 0.4), EARTH);
    it.bar(at(0.0, 0.4, 0.0), at(0.0, 1.7, 0.0), 0.03, 8, WALNUT);
    for (y, size) in [(0.72, 0.56), (1.25, 0.44), (1.66, 0.32)] {
        stone_as(it, at(0.0, y, 0.0), cube(size), (3, 14, 0.06), color);
    }
    settle(it);
}

/// A scarecrow.
pub(crate) fn scarecrow(it: &mut Solid, color: Color) {
    rod(it, Vec3::ZERO, at(0.0, 1.65, 0.0), 0.03, WOOD);
    rod(it, at(-0.75, 1.3, 0.0), at(0.75, 1.3, 0.0), 0.022, WOOD);
    it.turned(
        (at(0.0, 0.85, 0.0), Vec3::Y),
        &[(0.0, 0.2), (0.25, 0.17), (0.5, 0.19), (0.56, 0.08)],
        12,
        color,
    );
    for side in [-1.0_f32, 1.0] {
        it.turned(
            (at(side * 0.12, 1.3, 0.0), Vec3::X * side),
            &[(0.0, 0.1), (0.5, 0.08)],
            9,
            color,
        );
        it.turned(
            (at(side * 0.09, 0.9, 0.0), at(side * 0.12, -1.0, 0.0)),
            &[(0.0, 0.1), (0.6, 0.085)],
            9,
            BLUE,
        );
        for (dy, dz) in [(0.05, 0.0), (-0.03, 0.05), (-0.04, -0.05), (0.02, 0.05)] {
            it.bar(
                at(side * 0.58, 1.3, 0.0),
                at(side * 0.74, 1.3 + dy, dz),
                0.008,
                4,
                YELLOW,
            );
            it.bar(
                at(side * 0.15, 0.34, 0.0),
                at(side * 0.17 + dz, 0.18, dy),
                0.008,
                4,
                YELLOW,
            );
        }
    }
    orb(
        it,
        at(0.0, 1.58, 0.0),
        at(0.25, 0.29, 0.25),
        12,
        [0.62, 0.48, 0.28, 1.0],
    );
    for x in [-0.05, 0.05] {
        orb(it, at(x, 1.61, -0.115), cube(0.03), 6, DARK);
    }
    it.pipe(
        &[
            at(-0.06, 1.52, -0.115),
            at(0.0, 1.5, -0.125),
            at(0.06, 1.52, -0.115),
        ],
        0.006,
        4,
        RED,
    );
    it.turned(
        (at(0.0, 1.57, -0.12), -Vec3::Z),
        &[(0.0, 0.018), (0.07, 0.003)],
        7,
        [0.8, 0.25, 0.02, 1.0],
    );
    upright(
        it,
        at(0.0, 1.68, 0.0),
        &[
            (0.0, 0.27),
            (0.02, 0.26),
            (0.03, 0.13),
            (0.15, 0.1),
            (0.17, 0.05),
        ],
        14,
        [0.4, 0.27, 0.1, 1.0],
    );
    settle(it);
}

/// A door mat.
pub(crate) fn door_mat(it: &mut Solid, color: Color) {
    it.bevelled(at(0.0, 0.01, 0.0), at(0.75, 0.02, 0.45), 0.004, color);
    for z in [-0.19, 0.19] {
        it.block(at(0.0, 0.021, z), at(0.7, 0.003, 0.02), DARK);
    }
    for x in [-0.34, 0.34] {
        it.block(at(x, 0.021, 0.0), at(0.02, 0.003, 0.4), DARK);
    }
    for x in [-0.15, 0.0, 0.15] {
        it.hoop(
            &round(at(x, 0.021, 0.0), Vec3::Y, (0.055, 0.07), 12),
            0.006,
            4,
            DARK,
        );
    }
}
