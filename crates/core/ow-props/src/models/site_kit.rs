//! What stands about a building site.

use super::bits::{
    BLUE, CONCRETE, CRUST, DARK, ORANGE, PANE, RED, YELLOW, corners, drum, each, label, ring, rod,
    settle, slab, stone, turned, two_sided, upright, wheel,
};
use super::{IRON, RUBBER, STEEL, WHITE, WOOD, at};
use crate::glow::GLOW;
use crate::solid::{Color, Solid, shade};
use ow_math::Vec3;

/// A scaffold tower.
pub(crate) fn scaffold(it: &mut Solid, color: Color) {
    for (x, z) in corners(1.0, 0.5) {
        rod(it, at(x, 0.0, z), at(x, 3.6, z), 0.025, color);
        drum(it, at(x, 0.0, z), (0.08, 0.02), IRON);
    }
    for y in [0.25, 1.75, 2.55, 3.05, 3.5] {
        for z in [-0.5, 0.5] {
            rod(it, at(-1.0, y, z), at(1.0, y, z), 0.02, color);
        }
        for x in [-1.0, 1.0] {
            rod(it, at(x, y, -0.5), at(x, y, 0.5), 0.02, color);
        }
    }
    for z in [-0.5, 0.5] {
        rod(it, at(-1.0, 0.25, z), at(1.0, 1.75, z), 0.016, YELLOW);
        rod(it, at(1.0, 1.75, z), at(-1.0, 3.05, z), 0.016, YELLOW);
    }
    for z in [-0.36, -0.12, 0.12, 0.36] {
        for y in [1.79, 2.59] {
            if y > 2.0 && z > 0.0 {
                continue;
            }
            slab(it, at(0.0, y, z), at(2.1, 0.04, 0.23), WOOD);
        }
    }
    for step in 0..9_u8 {
        rod(
            it,
            at(1.0, 0.3 + 0.28 * f32::from(step), -0.2),
            at(1.0, 0.3 + 0.28 * f32::from(step), 0.2),
            0.014,
            color,
        );
    }
    settle(it);
}

/// A shipping container.
pub(crate) fn shipping_container(it: &mut Solid, color: Color) {
    slab(
        it,
        at(0.0, 1.25, 0.0),
        at(2.3, 2.42, 5.9),
        shade(color, 0.9),
    );
    for (z, _, _) in each(21, 1) {
        for x in [-1.16, 1.16] {
            it.block(at(x, 1.25, z * 0.275), at(0.05, 2.25, 0.13), color);
        }
    }
    for (x, z) in corners(1.15, 2.97) {
        slab(it, at(x, 1.25, z), at(0.14, 2.5, 0.12), color);
        for y in [0.07, 2.45] {
            slab(it, at(x, y, z), at(0.17, 0.14, 0.17), IRON);
        }
    }
    for y in [0.08, 2.44] {
        for x in [-1.16, 1.16] {
            slab(it, at(x, y, 0.0), at(0.1, 0.14, 5.9), color);
        }
        slab(it, at(0.0, y, -2.98), at(2.3, 0.14, 0.1), color);
    }
    for x in [-0.54, 0.54] {
        slab(it, at(x, 1.25, -2.97), at(1.04, 2.2, 0.05), color);
        for dx in [-0.25, 0.2] {
            rod(
                it,
                at(x + dx, 0.15, -3.02),
                at(x + dx, 2.38, -3.02),
                0.022,
                STEEL,
            );
            slab(it, at(x + dx, 1.1, -3.05), at(0.3, 0.04, 0.03), STEEL);
        }
    }
    for (y, wide) in [(2.0, 0.5), (1.85, 0.36), (1.72, 0.42)] {
        label(it, (-0.55, y), -2.998, (wide, 0.06), WHITE);
    }
    settle(it);
}

/// A cabin for the builders.
pub(crate) fn site_cabin(it: &mut Solid, color: Color) {
    for (x, z) in corners(2.1, 0.95) {
        slab(it, at(x, 0.1, z), at(0.3, 0.2, 0.3), CONCRETE);
    }
    slab(it, at(0.0, 1.45, 0.0), at(4.8, 2.5, 2.3), color);
    slab(it, at(0.0, 2.72, 0.0), at(4.95, 0.1, 2.45), WHITE);
    slab(it, at(0.0, 0.24, 0.0), at(4.86, 0.1, 2.36), IRON);
    slab(it, at(1.55, 1.3, -1.16), at(0.9, 2.05, 0.05), WHITE);
    label(it, (1.55, 1.8), -1.188, (0.5, 0.6), PANE);
    slab(it, at(1.2, 1.25, -1.2), at(0.05, 0.14, 0.05), IRON);
    slab(it, at(-0.9, 1.6, -1.16), at(1.9, 0.95, 0.05), WHITE);
    for x in [-1.36, -0.44] {
        label(it, (x, 1.6), -1.188, (0.82, 0.8), PANE);
    }
    for (_, y, _) in each(1, 5) {
        it.block(at(-0.9, 1.6 + y * 0.16, -1.2), at(1.8, 0.02, 0.02), IRON);
    }
    for (x, _, _) in each(9, 1) {
        it.block(
            at(x * 0.5, 1.45, 1.155),
            at(0.06, 2.3, 0.02),
            shade(color, 1.3),
        );
    }
    for step in 0..2_u8 {
        slab(
            it,
            at(
                1.55,
                0.09 + 0.1 * f32::from(step),
                -1.62 + 0.24 * f32::from(step),
            ),
            at(1.0, 0.18 + 0.2 * f32::from(step) * 0.5, 0.26),
            STEEL,
        );
    }
    settle(it);
}

/// An open container for rubble.
pub(crate) fn waste_skip(it: &mut Solid, color: Color) {
    let side = [(-0.95, 0.1), (0.95, 0.1), (1.6, 1.15), (-1.6, 1.15)];
    for z in [-0.78, 0.78] {
        it.plate(at(0.0, 0.0, z), &side, 0.05, (color, color));
        slab(it, at(0.0, 1.15, z), at(3.3, 0.08, 0.1), shade(color, 0.8));
        for x in [-0.6, 0.0, 0.6] {
            slab(
                it,
                at(x, 0.62, z * 1.05),
                at(0.07, 1.0, 0.05),
                shade(color, 0.85),
            );
        }
        for x in [-1.25, 1.25] {
            it.turned(
                (at(x, 0.85, z * 1.08), Vec3::Z * z),
                &[(0.0, 0.05), (0.1, 0.05)],
                9,
                IRON,
            );
        }
    }
    it.block(at(0.0, 0.12, 0.0), at(1.9, 0.05, 1.55), color);
    for side in [-1.0_f32, 1.0] {
        two_sided(
            it,
            &[
                at(side * 0.95, 0.1, -0.78),
                at(side * 0.95, 0.1, 0.78),
                at(side * 1.6, 1.15, 0.78),
                at(side * 1.6, 1.15, -0.78),
            ],
            color,
        );
        slab(it, at(side * 0.7, 0.05, 0.0), at(0.14, 0.1, 1.5), IRON);
    }
    it.block(at(0.0, 0.66, 0.0), at(2.4, 0.3, 1.5), shade(CONCRETE, 0.6));
    for number in 0..16_u8 {
        let (a, b) = (f32::from(number) * 2.1, f32::from(number) * 1.3);
        let size = 0.28 + 0.06 * f32::from(number % 4);
        stone(
            it,
            at(
                a.sin() * 1.0,
                0.86 + 0.05 * f32::from(number % 3),
                b.cos() * 0.5,
            ),
            at(size, size * 0.7, size),
            number,
            if number % 3 == 0 { CRUST } else { CONCRETE },
        );
    }
    turned(it, at(0.3, 1.1, 0.1), (Vec3::Z, 0.5), |it| {
        slab(it, Vec3::ZERO, at(1.7, 0.05, 0.16), WOOD)
    });
    settle(it);
}

/// A board with an arrow of lights.
pub(crate) fn arrow_board(it: &mut Solid, color: Color) {
    for x in [-0.62, 0.62] {
        wheel(it, at(x, 0.28, 0.0), (0.28, 0.16), STEEL);
        rod(
            it,
            at(x * 0.9, 0.3, 0.55),
            at(x * 0.9, 0.0, 0.55),
            0.03,
            STEEL,
        );
    }
    slab(it, at(0.0, 0.38, 0.1), at(1.15, 0.12, 1.1), ORANGE);
    rod(it, at(0.0, 0.38, 0.0), at(0.0, 0.34, 1.5), 0.035, ORANGE);
    slab(it, at(0.0, 0.65, 0.15), at(0.8, 0.42, 0.5), ORANGE);
    for x in [-0.4, 0.4] {
        rod(it, at(x, 0.4, -0.1), at(x, 2.3, -0.1), 0.035, IRON);
    }
    slab(it, at(0.0, 1.85, -0.16), at(2.0, 1.0, 0.08), color);
    for (x, y) in [
        (-0.8, 0.0),
        (-0.55, 0.0),
        (-0.3, 0.0),
        (-0.05, 0.0),
        (0.2, 0.0),
        (0.45, 0.0),
        (0.8, 0.0),
        (0.62, 0.17),
        (0.44, 0.34),
        (0.62, -0.17),
        (0.44, -0.34),
    ] {
        it.turned(
            (at(x, 1.85 + y, -0.2), -Vec3::Z),
            &[(0.0, 0.06), (0.03, 0.06)],
            10,
            GLOW,
        );
    }
    settle(it);
}

/// Three orange posts for a road.
pub(crate) fn delineators(it: &mut Solid, color: Color) {
    for (x, z) in [(-0.42, 0.06), (0.0, -0.08), (0.44, 0.05)] {
        upright(
            it,
            at(x, 0.0, z),
            &[(0.0, 0.2), (0.04, 0.2), (0.07, 0.1)],
            8,
            RUBBER,
        );
        upright(
            it,
            at(x, 0.06, z),
            &[(0.0, 0.055), (0.95, 0.05), (1.0, 0.04), (1.0, 0.03)],
            12,
            color,
        );
        for y in [0.6, 0.82] {
            drum(it, at(x, y, z), (0.0555, 0.11), WHITE);
        }
        ring(it, at(x, 1.09, z), Vec3::X, 0.04, 0.012, color);
    }
    settle(it);
}

/// A sign with the rules of a site.
pub(crate) fn site_sign(it: &mut Solid, color: Color) {
    for x in [-0.5, 0.5] {
        slab(it, at(x, 1.0, 0.03), at(0.07, 2.0, 0.07), WOOD);
    }
    slab(it, at(0.0, 1.4, -0.02), at(1.25, 1.1, 0.025), WHITE);
    label(it, (0.0, 1.82), -0.034, (1.2, 0.22), color);
    label(it, (0.0, 1.82), -0.038, (0.8, 0.08), DARK);
    for (row, tone) in [(0_u8, BLUE), (1, RED), (2, BLUE)] {
        let y = 1.56 - 0.24 * f32::from(row);
        it.turned(
            (at(0.43, y, -0.034), -Vec3::Z),
            &[(0.0, 0.09), (0.004, 0.09)],
            14,
            tone,
        );
        label(it, (0.43, y), -0.04, (0.07, 0.07), WHITE);
        label(it, (-0.1, y + 0.03), -0.034, (0.72, 0.035), DARK);
        label(it, (-0.02, y - 0.04), -0.034, (0.56, 0.03), DARK);
    }
    settle(it);
}

/// A panel of site fence.
pub(crate) fn site_fence(it: &mut Solid, color: Color) {
    for x in [-1.1, 1.1] {
        slab(it, at(x, 0.08, 0.0), at(0.24, 0.16, 0.62), ORANGE);
        rod(it, at(x, 0.1, 0.0), at(x, 2.0, 0.0), 0.021, color);
    }
    for y in [0.25, 1.1, 1.98] {
        rod(it, at(-1.1, y, 0.0), at(1.1, y, 0.0), 0.017, color);
    }
    for (x, _, _) in each(17, 1) {
        it.bar(
            at(x * 0.13, 0.25, 0.0),
            at(x * 0.13, 1.98, 0.0),
            0.004,
            4,
            color,
        );
    }
    for (_, y, _) in each(1, 7) {
        it.bar(
            at(-1.1, 1.1 + y * 0.24, 0.0),
            at(1.1, 1.1 + y * 0.24, 0.0),
            0.004,
            4,
            color,
        );
    }
    slab(it, at(0.0, 1.35, -0.02), at(0.6, 0.42, 0.01), YELLOW);
    it.plate(
        at(0.0, 1.34, -0.027),
        &[(-0.13, -0.1), (0.13, -0.1), (0.0, 0.12)],
        0.006,
        (DARK, DARK),
    );
    settle(it);
}
