//! Carts that sell food and drink.

use super::bits::{
    BLUE, BRASS, COCOA, CREAM, CRUST, DARK, GREEN, LEAF, ORANGE, PANE, RED, WALNUT, YELLOW, awning,
    bowl, corners, cube, each, label, orb, parasol, rod, settle, slab, spoked, stone_as,
    thick_leaf, turned, turns, upright, wheel,
};
use super::{IRON, STEEL, WHITE, WOOD, at};
use crate::solid::{Color, Solid, shade};
use ow_math::Vec3;
use std::f32::consts::FRAC_PI_2;

/// An ice cream cart.
pub(crate) fn ice_cream_cart(it: &mut Solid, color: Color) {
    it.bevelled(at(0.0, 0.62, 0.0), at(1.3, 0.62, 0.75), 0.05, color);
    slab(it, at(0.0, 0.95, 0.0), at(1.38, 0.05, 0.82), WHITE);
    for x in [-0.3, 0.3] {
        slab(it, at(x, 0.985, 0.0), at(0.5, 0.03, 0.55), STEEL);
        rod(
            it,
            at(x - 0.08, 1.03, -0.15),
            at(x + 0.08, 1.03, -0.15),
            0.014,
            IRON,
        );
    }
    for z in [-0.42, 0.42] {
        spoked(it, at(0.32, 0.34, z), Vec3::Z, 0.34, WHITE);
    }
    rod(it, at(-0.5, 0.0, 0.0), at(-0.5, 0.35, 0.0), 0.03, IRON);
    it.pipe(
        &[
            at(-0.65, 0.8, -0.28),
            at(-0.95, 0.92, -0.25),
            at(-0.95, 0.92, 0.25),
            at(-0.65, 0.8, 0.28),
        ],
        0.018,
        7,
        STEEL,
    );
    rod(it, at(0.0, 0.97, 0.3), at(0.0, 2.25, 0.3), 0.022, WHITE);
    parasol(it, at(0.0, 2.35, 0.3), (1.05, 0.35), (color, WHITE));
    for (x, tone) in [(-0.25, CREAM), (0.0, [0.7, 0.3, 0.35, 1.0]), (0.25, COCOA)] {
        it.turned(
            (at(x, 0.44, -0.385), Vec3::Y),
            &[(0.0, 0.005), (0.2, 0.055)],
            9,
            CRUST,
        );
        orb(it, at(x, 0.68, -0.385), cube(0.13), 9, tone);
    }
    settle(it);
}

/// A cart of fruit.
pub(crate) fn fruit_cart(it: &mut Solid, color: Color) {
    for x in [-0.5, 0.55] {
        for z in [-0.48, 0.48] {
            spoked(it, at(x, 0.3, z), Vec3::Z, 0.3, WOOD);
        }
    }
    slab(it, at(0.0, 0.62, 0.0), at(1.8, 0.1, 0.9), color);
    turned(it, at(0.0, 0.84, 0.0), (Vec3::X, 0.22), |it| {
        slab(it, Vec3::ZERO, at(1.8, 0.05, 1.05), WOOD);
        slab(it, at(0.0, 0.08, -0.52), at(1.8, 0.16, 0.04), color);
        for (x, z, number) in each(4, 2) {
            let (x, z) = (x * 0.44, z * 0.5);
            slab(it, at(x + 0.215, 0.07, z), at(0.02, 0.12, 0.48), color);
            let tone = [
                RED,
                ORANGE,
                YELLOW,
                GREEN,
                [0.5, 0.55, 0.1, 1.0],
                RED,
                [0.25, 0.05, 0.2, 1.0],
                YELLOW,
            ][usize::from(number)];
            for (a, b, _) in each(3, 2) {
                orb(
                    it,
                    at(x + a * 0.13, 0.1 + 0.02 * a.abs(), z + b * 0.2),
                    at(0.14, 0.14, 0.18),
                    5,
                    tone,
                );
            }
        }
    });
    for side in [-1.0_f32, 1.0] {
        for z in [-0.42, 0.42] {
            rod(
                it,
                at(side * 0.86, 0.6, z),
                at(side * 0.86, 2.0, z),
                0.022,
                WOOD,
            );
        }
    }
    awning(it, at(0.0, 2.3, 0.0), (2.0, 1.3, 0.3), (color, CREAM));
    settle(it);
}

/// A coffee cart.
pub(crate) fn coffee_cart(it: &mut Solid, color: Color) {
    it.bevelled(at(0.0, 0.68, 0.0), at(1.5, 0.8, 0.75), 0.03, color);
    slab(it, at(0.0, 1.1, 0.0), at(1.62, 0.05, 0.85), WOOD);
    for x in [-0.45, 0.45] {
        for z in [-0.4, 0.4] {
            turned(it, at(x, 0.2, z), (Vec3::Y, FRAC_PI_2), |it| {
                wheel(it, Vec3::ZERO, (0.2, 0.06), BRASS)
            });
        }
    }
    slab(it, at(0.25, 1.36, 0.08), at(0.62, 0.42, 0.42), STEEL);
    slab(it, at(0.25, 1.28, -0.16), at(0.5, 0.05, 0.14), IRON);
    for x in [0.12, 0.38] {
        rod(it, at(x, 1.38, -0.12), at(x, 1.35, -0.28), 0.018, COCOA);
        upright(
            it,
            at(x, 1.305, -0.16),
            &[(0.0, 0.025), (0.06, 0.034)],
            9,
            WHITE,
        );
    }
    it.turned(
        (at(-0.25, 1.12, 0.1), Vec3::Y),
        &[
            (0.0, 0.09),
            (0.2, 0.08),
            (0.22, 0.05),
            (0.42, 0.1),
            (0.44, 0.1),
        ],
        11,
        IRON,
    );
    for (x, high) in [(-0.62, 3_u8), (-0.52, 4)] {
        for level in 0..high {
            upright(
                it,
                at(x, 1.12 + 0.05 * f32::from(level), -0.15),
                &[(0.0, 0.032), (0.085, 0.042)],
                9,
                CREAM,
            );
        }
    }
    for (x, z) in corners(0.72, 0.34) {
        rod(it, at(x, 1.1, z), at(x, 2.15, z), 0.02, IRON);
    }
    awning(it, at(0.0, 2.45, 0.0), (1.8, 1.2, 0.28), (color, CREAM));
    label(it, (0.0, 0.7), -0.378, (0.9, 0.42), CREAM);
    it.turned(
        (at(0.0, 0.58, -0.39), Vec3::Y),
        &[(0.0, 0.09), (0.16, 0.13)],
        12,
        COCOA,
    );
    settle(it);
}

/// A pretzel cart.
pub(crate) fn pretzel_cart(it: &mut Solid, color: Color) {
    it.bevelled(at(0.0, 0.6, 0.0), at(1.2, 0.6, 0.65), 0.03, color);
    for z in [-0.37, 0.37] {
        spoked(it, at(0.3, 0.32, z), Vec3::Z, 0.32, RED);
    }
    rod(it, at(-0.45, 0.0, 0.0), at(-0.45, 0.35, 0.0), 0.03, IRON);
    slab(it, at(0.0, 0.92, 0.0), at(1.28, 0.04, 0.72), STEEL);
    for (x, z) in corners(0.52, 0.26) {
        rod(it, at(x, 0.92, z), at(x, 1.75, z), 0.016, BRASS);
    }
    slab(it, at(0.0, 1.78, 0.0), at(1.2, 0.07, 0.7), RED);
    for y in [1.2, 1.5] {
        rod(
            it,
            at(-0.52, y + 0.08, 0.0),
            at(0.52, y + 0.08, 0.0),
            0.01,
            BRASS,
        );
        for (x, _, _) in each(4, 1) {
            let middle = at(x * 0.25, y, 0.0);
            it.pipe(
                &[
                    middle + at(-0.05, -0.06, -0.02),
                    middle + at(0.06, 0.02, -0.02),
                    middle + at(0.08, 0.07, 0.0),
                    middle + at(0.03, 0.08, 0.0),
                    middle,
                    middle + at(-0.03, 0.08, 0.0),
                    middle + at(-0.08, 0.07, 0.0),
                    middle + at(-0.06, 0.02, 0.02),
                    middle + at(0.05, -0.06, 0.02),
                ],
                0.016,
                6,
                CRUST,
            );
        }
    }
    label(it, (0.0, 0.62), -0.328, (0.8, 0.28), WHITE);
    label(it, (0.0, 0.62), -0.332, (0.6, 0.1), RED);
    settle(it);
}

/// A cart that presses oranges.
pub(crate) fn juice_cart(it: &mut Solid, color: Color) {
    slab(it, at(0.0, 0.55, 0.0), at(1.5, 0.85, 0.7), WOOD);
    for (x, _, _) in each(7, 1) {
        label(it, (x * 0.21, 0.55), -0.352, (0.02, 0.8), WALNUT);
    }
    for x in [-0.5, 0.5] {
        for z in [-0.38, 0.38] {
            turned(it, at(x, 0.17, z), (Vec3::Y, FRAC_PI_2), |it| {
                wheel(it, Vec3::ZERO, (0.17, 0.06), IRON)
            });
        }
    }
    slab(it, at(0.0, 1.0, 0.0), at(1.6, 0.06, 0.8), CREAM);
    for (x, y, z) in [
        (-0.65, 1.1, -0.2),
        (-0.5, 1.1, -0.2),
        (-0.35, 1.1, -0.2),
        (-0.65, 1.1, -0.05),
        (-0.5, 1.1, -0.05),
        (-0.35, 1.1, -0.05),
        (-0.57, 1.22, -0.12),
        (-0.43, 1.22, -0.12),
        (-0.5, 1.33, -0.12),
    ] {
        orb(it, at(x, y, z), cube(0.15), 9, color);
    }
    slab(it, at(0.15, 1.2, 0.05), at(0.24, 0.35, 0.24), STEEL);
    rod(it, at(0.15, 1.35, 0.05), at(0.15, 1.72, 0.05), 0.02, STEEL);
    rod(it, at(0.15, 1.7, 0.05), at(0.45, 1.88, -0.1), 0.018, RED);
    it.turned(
        (at(0.15, 1.4, 0.05), Vec3::Y),
        &[(0.0, 0.11), (0.08, 0.02)],
        11,
        STEEL,
    );
    for x in [0.42, 0.55, 0.68] {
        upright(
            it,
            at(x, 1.03, -0.18),
            &[(0.0, 0.035), (0.14, 0.045)],
            10,
            color,
        );
        rod(
            it,
            at(x, 1.1, -0.18),
            at(x + 0.03, 1.26, -0.18),
            0.005,
            WHITE,
        );
    }
    for side in [-1.0_f32, 1.0] {
        rod(
            it,
            at(side * 0.74, 1.0, 0.32),
            at(side * 0.74, 2.2, 0.32),
            0.022,
            WOOD,
        );
    }
    slab(it, at(0.0, 2.05, 0.3), at(1.5, 0.35, 0.04), color);
    label(it, (0.0, 2.05), 0.277, (1.2, 0.16), WHITE);
    settle(it);
}

/// A cart of roasted corn.
pub(crate) fn corn_cart(it: &mut Solid, color: Color) {
    slab(it, at(0.0, 0.72, 0.0), at(1.3, 0.3, 0.7), RED);
    for z in [-0.4, 0.4] {
        spoked(it, at(0.25, 0.36, z), Vec3::Z, 0.36, WOOD);
    }
    for z in [-0.28, 0.28] {
        rod(it, at(-0.55, 0.0, z), at(-0.55, 0.6, z), 0.025, IRON);
    }
    slab(it, at(0.0, 0.88, 0.0), at(1.36, 0.04, 0.76), STEEL);
    slab(it, at(0.18, 0.92, 0.0), at(0.85, 0.06, 0.6), DARK);
    for (x, _, number) in each(6, 1) {
        let x = 0.18 + x * 0.13;
        it.turned(
            (at(x, 0.985, 0.18), -Vec3::Z),
            &[(0.0, 0.02), (0.05, 0.035), (0.3, 0.032), (0.38, 0.01)],
            8,
            if number % 3 == 1 {
                shade(color, 0.65)
            } else {
                color
            },
        );
        thick_leaf(it, at(x, 0.985, 0.16), at(x + 0.03, 1.01, 0.36), 0.05, LEAF);
    }
    upright(
        it,
        at(-0.45, 0.9, 0.0),
        &[
            (0.0, 0.17),
            (0.3, 0.17),
            (0.32, 0.18),
            (0.34, 0.03),
            (0.38, 0.03),
        ],
        14,
        STEEL,
    );
    rod(it, at(-0.1, 0.9, 0.3), at(-0.1, 2.2, 0.3), 0.022, WOOD);
    parasol(it, at(-0.1, 2.3, 0.3), (1.0, 0.35), (color, GREEN));
    settle(it);
}

/// A cotton candy cart.
pub(crate) fn cotton_candy_cart(it: &mut Solid, color: Color) {
    it.bevelled(at(0.0, 0.62, 0.0), at(1.0, 0.56, 0.65), 0.04, color);
    for z in [-0.37, 0.37] {
        spoked(it, at(0.22, 0.34, z), Vec3::Z, 0.34, WHITE);
    }
    rod(it, at(-0.38, 0.0, 0.0), at(-0.38, 0.38, 0.0), 0.03, IRON);
    upright(
        it,
        at(0.0, 0.9, 0.0),
        &[(0.0, 0.3), (0.2, 0.36), (0.2, 0.33), (0.06, 0.28)],
        18,
        STEEL,
    );
    upright(
        it,
        at(0.0, 0.94, 0.0),
        &[(0.0, 0.07), (0.1, 0.05)],
        10,
        WHITE,
    );
    for (sin, cos, number) in turns(5) {
        let foot = at(sin * 0.38, 1.05, cos * 0.24);
        let tip = foot + at(sin * 0.12, 0.35, cos * 0.1);
        rod(it, foot, tip, 0.008, WHITE);
        let tone = if number % 2 == 0 {
            [0.85, 0.5, 0.65, 1.0]
        } else {
            [0.45, 0.65, 0.8, 1.0]
        };
        stone_as(
            it,
            tip + Vec3::Y * 0.1,
            at(0.26, 0.34, 0.26),
            (number, 9, 0.16),
            tone,
        );
    }
    for side in [-1.0_f32, 1.0] {
        rod(
            it,
            at(side * 0.45, 0.9, 0.28),
            at(side * 0.45, 1.95, 0.28),
            0.018,
            WHITE,
        );
    }
    awning(it, at(0.0, 2.15, 0.15), (1.2, 0.95, 0.22), (color, WHITE));
    settle(it);
}

/// A taco stand.
pub(crate) fn taco_stand(it: &mut Solid, color: Color) {
    slab(it, at(0.0, 0.5, 0.0), at(1.9, 0.9, 0.75), color);
    slab(it, at(0.0, 0.98, -0.05), at(2.0, 0.05, 0.9), STEEL);
    slab(it, at(0.45, 1.04, 0.05), at(0.75, 0.07, 0.5), DARK);
    for (x, z, number) in each(3, 2) {
        let middle = at(0.45 + x * 0.22, 1.09, 0.05 + z * 0.2);
        it.turned(
            (middle, Vec3::Y),
            &[(0.0, 0.085), (0.012, 0.08)],
            12,
            if number % 2 == 0 { CREAM } else { CRUST },
        );
    }
    for (x, _, number) in each(4, 1) {
        let x = -0.5 + x * 0.22;
        slab(it, at(x, 1.03, 0.05), at(0.2, 0.08, 0.3), WHITE);
        slab(
            it,
            at(x, 1.075, 0.05),
            at(0.16, 0.03, 0.26),
            [RED, GREEN, YELLOW, WHITE][usize::from(number)],
        );
    }
    for (x, z) in corners(0.92, 0.34) {
        rod(it, at(x, 0.95, z), at(x, 2.2, z), 0.025, STEEL);
    }
    awning(it, at(0.0, 2.55, -0.05), (2.3, 1.5, 0.35), (color, ORANGE));
    label(it, (0.0, 0.5), -0.378, (1.5, 0.45), CREAM);
    for (x, _, _) in each(3, 1) {
        it.turned(
            (at(x * 0.42, 0.46, -0.37), -Vec3::Z),
            &[(0.0, 0.14), (0.02, 0.14)],
            14,
            YELLOW,
        );
        slab(it, at(x * 0.42, 0.38, -0.385), at(0.3, 0.13, 0.03), CREAM);
        slab(it, at(x * 0.42, 0.52, -0.395), at(0.2, 0.05, 0.02), GREEN);
    }
    settle(it);
}

/// A lemonade stand.
pub(crate) fn lemonade_stand(it: &mut Solid, color: Color) {
    for (x, _, number) in each(6, 1) {
        slab(
            it,
            at(x * 0.21, 0.45, -0.25),
            at(0.2, 0.9, 0.04),
            if number % 2 == 0 { color } else { WHITE },
        );
    }
    for side in [-1.0_f32, 1.0] {
        slab(it, at(side * 0.61, 0.45, 0.0), at(0.04, 0.9, 0.5), color);
        slab(it, at(side * 0.61, 1.45, 0.0), at(0.06, 1.1, 0.06), WOOD);
    }
    slab(it, at(0.0, 0.93, 0.0), at(1.4, 0.05, 0.62), WOOD);
    slab(it, at(0.0, 1.95, -0.02), at(1.4, 0.36, 0.05), color);
    label(it, (0.0, 1.95), -0.048, (1.1, 0.18), WHITE);
    upright(
        it,
        at(-0.35, 0.955, 0.05),
        &[(0.0, 0.09), (0.05, 0.11), (0.22, 0.08), (0.28, 0.1)],
        13,
        [0.85, 0.72, 0.25, 1.0],
    );
    it.pipe(
        &[
            at(-0.26, 1.17, 0.05),
            at(-0.17, 1.14, 0.05),
            at(-0.17, 1.04, 0.05),
            at(-0.25, 1.0, 0.05),
        ],
        0.01,
        6,
        PANE,
    );
    for x in [0.0, 0.13] {
        upright(
            it,
            at(x, 0.955, -0.05),
            &[(0.0, 0.03), (0.12, 0.04)],
            9,
            [0.85, 0.72, 0.25, 1.0],
        );
    }
    bowl(it, at(0.42, 0.955, 0.0), (0.16, 0.1), BLUE);
    for (sin, cos, _) in turns(5) {
        orb(
            it,
            at(0.42 + sin * 0.08, 1.06, cos * 0.08),
            at(0.1, 0.08, 0.08),
            8,
            YELLOW,
        );
    }
    settle(it);
}
