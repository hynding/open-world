//! What lies in stacks where something is built.

use super::bits::{
    DARK, GREEN, ORANGE, WALNUT, cushion, each, label, rod, settle, slab, stone_as, turned, upright,
};
use super::{IRON, STEEL, WOOD, at};
use crate::solid::{Color, Solid, shade};
use ow_math::Vec3;

/// Long pipes, stacked.
pub(crate) fn pipe_stack(it: &mut Solid, color: Color) {
    for x in [-1.0, 1.0] {
        slab(it, at(x, 0.05, 0.0), at(0.1, 0.1, 1.5), WOOD);
        for z in [-0.72, 0.72] {
            slab(it, at(x, 0.45, z), at(0.07, 0.9, 0.06), WOOD);
        }
    }
    for row in 0..4_u8 {
        for (z, _, _) in each(5 - row, 1) {
            let foot = at(-1.5, 0.22 + 0.205 * f32::from(row), z * 0.245);
            it.turned((foot, Vec3::X), &[(0.0, 0.12), (3.0, 0.12)], 12, color);
            for x in [-1.504, 1.5] {
                it.turned(
                    (at(x, foot.y, foot.z), Vec3::X),
                    &[(0.0, 0.1), (0.004, 0.1)],
                    12,
                    DARK,
                );
            }
        }
    }
    settle(it);
}

/// A stack of timber.
pub(crate) fn timber_stack(it: &mut Solid, color: Color) {
    for x in [-1.0, 0.0, 1.0] {
        slab(it, at(x, 0.05, 0.0), at(0.1, 0.1, 1.1), WALNUT);
    }
    for row in 0..5_u8 {
        for (z, _, number) in each(5, 1) {
            let off = 0.04 * f32::from((row * 3 + number * 2) % 4) - 0.06;
            slab(
                it,
                at(off, 0.15 + 0.125 * f32::from(row), z * 0.215),
                at(2.8, 0.1, 0.2),
                shade(color, 0.88 + 0.07 * f32::from((row + number * 2) % 4)),
            );
        }
        if row < 4 {
            for x in [-0.9, 0.9] {
                slab(
                    it,
                    at(x, 0.2125 + 0.125 * f32::from(row), 0.0),
                    at(0.05, 0.024, 1.1),
                    WALNUT,
                );
            }
        }
    }
    settle(it);
}

/// Steel beams on blocks.
pub(crate) fn steel_beams(it: &mut Solid, color: Color) {
    for x in [-1.2, 1.2] {
        slab(it, at(x, 0.08, 0.0), at(0.16, 0.16, 1.3), WOOD);
    }
    for (z, y) in [
        (-0.45, 0.16),
        (0.0, 0.16),
        (0.45, 0.16),
        (-0.22, 0.47),
        (0.23, 0.47),
    ] {
        for lift in [0.012, 0.288] {
            it.block(at(0.05 * z, y + lift, z), at(3.6, 0.024, 0.3), color);
        }
        it.block(
            at(0.05 * z, y + 0.15, z),
            at(3.6, 0.26, 0.02),
            shade(color, 0.85),
        );
    }
    settle(it);
}

/// A bundle of steel rods.
pub(crate) fn rebar_bundle(it: &mut Solid, color: Color) {
    for x in [-0.9, 0.9] {
        slab(it, at(x, 0.05, 0.0), at(0.1, 0.1, 0.7), WOOD);
    }
    for row in 0..4_u8 {
        for (z, _, number) in each(9 - row, 1) {
            let off = 0.05 * f32::from((row * 5 + number * 3) % 7) - 0.15;
            it.bar(
                at(-1.5 + off, 0.118 + 0.034 * f32::from(row), z * 0.04),
                at(1.5 + off, 0.118 + 0.034 * f32::from(row), z * 0.04),
                0.017,
                5,
                shade(color, 0.85 + 0.1 * f32::from((number + row) % 3)),
            );
        }
    }
    for x in [-0.7, 0.7] {
        it.pipe(
            &[
                at(x, 0.105, -0.185),
                at(x, 0.19, -0.17),
                at(x, 0.25, -0.11),
                at(x, 0.25, 0.11),
                at(x, 0.19, 0.17),
                at(x, 0.105, 0.185),
            ],
            0.006,
            5,
            STEEL,
        );
    }
    settle(it);
}

/// Rings of concrete for a drain.
pub(crate) fn concrete_rings(it: &mut Solid, color: Color) {
    for (x, z, rings) in [(-0.65, 0.0, 2_u8), (0.65, 0.1, 1)] {
        for ring_number in 0..rings {
            upright(
                it,
                at(x, 0.52 * f32::from(ring_number), z),
                &[
                    (0.0, 0.58),
                    (0.02, 0.6),
                    (0.48, 0.6),
                    (0.5, 0.58),
                    (0.5, 0.48),
                    (0.02, 0.48),
                ],
                20,
                shade(color, 1.0 - 0.1 * f32::from(ring_number)),
            );
        }
    }
    turned(it, at(0.1, 0.6, -0.85), (Vec3::Y, 0.5), |it| {
        it.turned(
            (at(-0.25, 0.0, 0.0), Vec3::X),
            &[(0.0, 0.6), (0.5, 0.6), (0.5, 0.48), (0.02, 0.48)],
            20,
            color,
        );
    });
    settle(it);
}

/// Bags of cement on a pallet.
pub(crate) fn cement_bags(it: &mut Solid, color: Color) {
    for z in [-0.4, 0.0, 0.4] {
        slab(it, at(0.0, 0.05, z), at(1.1, 0.08, 0.1), WOOD);
    }
    for (x, _, _) in each(6, 1) {
        slab(it, at(x * 0.19, 0.105, 0.0), at(0.14, 0.02, 0.95), WOOD);
    }
    for row in 0..5_u8 {
        for (x, z, number) in each(2, 3) {
            if row == 4 && number > 3 {
                continue;
            }
            let off = 0.02 * f32::from((row * 3 + number) % 3) - 0.02;
            cushion(
                it,
                at(x * 0.53 + off, 0.18 + 0.125 * f32::from(row), z * 0.31),
                at(0.52, 0.135, 0.3),
                shade(color, 0.95 + 0.05 * f32::from(number % 3)),
            );
            if z < -0.5 {
                label(
                    it,
                    (x * 0.53 + off, 0.18 + 0.125 * f32::from(row)),
                    z * 0.31 - 0.151,
                    (0.3, 0.05),
                    GREEN,
                );
            }
        }
    }
    settle(it);
}

/// Boards for walls, stacked.
pub(crate) fn plaster_boards(it: &mut Solid, color: Color) {
    for x in [-0.8, 0.0, 0.8] {
        slab(it, at(x, 0.05, 0.0), at(0.1, 0.1, 1.15), WOOD);
    }
    for row in 0..14_u8 {
        let off = 0.01 * f32::from((row * 7) % 5) - 0.02;
        it.block(
            at(off, 0.112 + 0.026 * f32::from(row), -off),
            at(2.3, 0.023, 1.2),
            if row % 2 == 0 {
                color
            } else {
                shade(color, 0.85)
            },
        );
    }
    slab(it, at(0.5, 0.5, 0.2), at(0.6, 0.05, 0.1), ORANGE);
    settle(it);
}

/// A pallet of roof tiles.
pub(crate) fn roof_tiles(it: &mut Solid, color: Color) {
    for z in [-0.35, 0.0, 0.35] {
        slab(it, at(0.0, 0.05, z), at(1.0, 0.09, 0.09), WOOD);
    }
    slab(it, at(0.0, 0.105, 0.0), at(1.0, 0.02, 0.85), WOOD);
    for row in 0..2_u8 {
        for z in [-0.21, 0.21] {
            for (x, _, number) in each(13, 1) {
                turned(
                    it,
                    at(x * 0.073, 0.32 + 0.385 * f32::from(row), z),
                    (Vec3::Z, 0.06),
                    |it| {
                        it.block(
                            Vec3::ZERO,
                            at(0.03, 0.37, 0.38),
                            shade(color, 0.85 + 0.1 * f32::from((number + row) % 4)),
                        );
                        it.block(at(0.024, 0.16, 0.0), at(0.02, 0.03, 0.38), color);
                    },
                );
            }
        }
    }
    settle(it);
}

/// A heap of sand with a shovel.
pub(crate) fn sand_heap(it: &mut Solid, color: Color) {
    upright(
        it,
        Vec3::ZERO,
        &[
            (0.0, 1.1),
            (0.12, 0.95),
            (0.4, 0.55),
            (0.62, 0.22),
            (0.7, 0.05),
        ],
        18,
        color,
    );
    stone_as(
        it,
        at(0.55, 0.05, 0.35),
        at(1.1, 0.42, 1.0),
        (2, 12, 0.1),
        shade(color, 0.95),
    );
    stone_as(
        it,
        at(-0.5, 0.03, -0.45),
        at(1.0, 0.4, 0.9),
        (6, 12, 0.1),
        shade(color, 0.9),
    );
    rod(it, at(-0.2, 0.55, -0.2), at(-0.35, 1.35, -0.5), 0.018, WOOD);
    rod(
        it,
        at(-0.43, 1.35, -0.48),
        at(-0.27, 1.35, -0.52),
        0.016,
        WOOD,
    );
    turned(it, at(-0.18, 0.46, -0.16), (Vec3::X, 0.33), |it| {
        slab(it, Vec3::ZERO, at(0.22, 0.3, 0.015), IRON)
    });
    settle(it);
}
