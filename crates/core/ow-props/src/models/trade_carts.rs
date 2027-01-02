//! Carts and stands that sell other things, and what people work with in a street.

use super::bits::{
    BLUE, BRASS, CLAY, COCOA, CREAM, CRUST, DARK, GREEN, LEAF, ORANGE, RED, YELLOW, awning, blades,
    cube, cushion, drum, each, gay, label, orb, posts, ring, rod, settle, slab, spoked, turned,
    turns, two_sided, upright, wheel,
};
use super::{IRON, RUBBER, STEEL, WHITE, WOOD, at};
use crate::solid::{Color, Solid, shade};
use ow_math::Vec3;
use std::f32::consts::FRAC_PI_2;

/// A cart of souvenirs.
pub(crate) fn souvenir_cart(it: &mut Solid, color: Color) {
    it.bevelled(at(0.0, 0.62, 0.0), at(1.5, 0.55, 0.75), 0.03, color);
    for z in [-0.42, 0.42] {
        spoked(it, at(0.4, 0.34, z), Vec3::Z, 0.34, BRASS);
        rod(
            it,
            at(-0.6, 0.0, z * 0.7),
            at(-0.6, 0.36, z * 0.7),
            0.025,
            IRON,
        );
    }
    for (step, y) in [(0.0_f32, 0.93_f32), (1.0, 1.1), (2.0, 1.27)] {
        slab(
            it,
            at(0.0, y, -0.25 + 0.25 * step),
            at(1.5, 0.04, 0.24),
            WOOD,
        );
        for (x, _, number) in each(7, 1) {
            let middle = at(x * 0.2, y + 0.02, -0.25 + 0.25 * step);
            let tone = gay(number + step as u8);
            match (number + step as u8 * 2) % 4 {
                0 => orb(it, middle + Vec3::Y * 0.06, cube(0.12), 8, tone),
                1 => upright(it, middle, &[(0.0, 0.04), (0.1, 0.045)], 9, tone),
                2 => slab(it, middle + Vec3::Y * 0.07, at(0.12, 0.14, 0.03), tone),
                _ => upright(
                    it,
                    middle,
                    &[
                        (0.0, 0.05),
                        (0.03, 0.02),
                        (0.14, 0.015),
                        (0.18, 0.03),
                        (0.2, 0.01),
                    ],
                    7,
                    tone,
                ),
            }
        }
    }
    for side in [-1.0_f32, 1.0] {
        for z in [-0.34, 0.34] {
            rod(
                it,
                at(side * 0.74, 0.9, z),
                at(side * 0.74, 2.05, z),
                0.02,
                WOOD,
            );
        }
    }
    awning(it, at(0.0, 2.35, 0.0), (1.8, 1.2, 0.28), (color, CREAM));
    for (x, _, number) in each(6, 1) {
        rod(
            it,
            at(x * 0.24, 2.05, -0.42),
            at(x * 0.24, 1.85, -0.42),
            0.004,
            IRON,
        );
        slab(
            it,
            at(x * 0.24, 1.8, -0.42),
            at(0.07, 0.1, 0.01),
            gay(number + 1),
        );
    }
    settle(it);
}

/// A cart of hats and sunglasses.
pub(crate) fn hat_cart(it: &mut Solid, color: Color) {
    it.bevelled(at(0.0, 0.5, 0.0), at(1.3, 0.55, 0.65), 0.03, color);
    for x in [-0.45, 0.45] {
        for z in [-0.34, 0.34] {
            turned(it, at(x, 0.15, z), (Vec3::Y, FRAC_PI_2), |it| {
                wheel(it, Vec3::ZERO, (0.15, 0.06), STEEL)
            });
        }
    }
    slab(it, at(0.0, 1.35, 0.25), at(1.3, 1.2, 0.05), WHITE);
    for (x, y, number) in each(4, 3) {
        let middle = at(x * 0.3, 1.45 + y * 0.34, 0.2);
        let tone = [CREAM, color, CRUST, RED, WOOD][usize::from(number % 5)];
        it.turned(
            (middle, at(0.0, 0.25, -1.0)),
            &[(0.0, 0.15), (0.015, 0.15), (0.02, 0.085), (0.1, 0.06)],
            10,
            tone,
        );
    }
    turned(it, at(0.0, 0.83, -0.1), (Vec3::X, 0.35), |it| {
        slab(it, Vec3::ZERO, at(1.25, 0.03, 0.45), DARK);
        for (x, z, number) in each(5, 2) {
            for side in [-1.0_f32, 1.0] {
                it.block(
                    at(x * 0.24 + side * 0.04, 0.04, z * 0.19),
                    at(0.06, 0.045, 0.012),
                    gay(number),
                );
            }
            slab(
                it,
                at(x * 0.24, 0.05, z * 0.19),
                at(0.16, 0.01, 0.01),
                WHITE,
            );
        }
    });
    slab(it, at(0.0, 2.05, 0.1), at(1.4, 0.05, 0.6), color);
    settle(it);
}

/// A cart of old books.
pub(crate) fn book_cart(it: &mut Solid, color: Color) {
    for z in [-0.4, 0.4] {
        spoked(it, at(0.45, 0.34, z), Vec3::Z, 0.34, IRON);
        rod(
            it,
            at(-0.6, 0.0, z * 0.7),
            at(-0.6, 0.5, z * 0.7),
            0.025,
            color,
        );
    }
    slab(it, at(0.0, 0.55, 0.0), at(1.6, 0.1, 0.72), color);
    for (y, z) in [(0.62, -0.17), (0.62, 0.17), (1.02, 0.17)] {
        slab(it, at(0.0, y, z), at(1.56, 0.04, 0.33), color);
        for book in 0..17_u8 {
            let x = -0.7 + 0.0875 * f32::from(book);
            let high = 0.2 + 0.03 * f32::from((book * 7) % 4);
            it.block(
                at(x, y + 0.02 + high * 0.5, z),
                at(0.07, high, 0.18),
                shade(gay(book * 3 + (z * 10.0) as u8), 0.8),
            );
        }
    }
    for side in [-1.0_f32, 1.0] {
        slab(it, at(side * 0.79, 0.95, 0.17), at(0.04, 0.8, 0.36), color);
    }
    slab(it, at(0.0, 1.36, 0.17), at(1.62, 0.04, 0.4), color);
    slab(it, at(0.0, 1.5, 0.17), at(0.9, 0.24, 0.03), DARK);
    label(it, (0.0, 1.5), 0.153, (0.7, 0.1), CREAM);
    settle(it);
}

/// The stand of a portrait painter.
pub(crate) fn painters_stand(it: &mut Solid, color: Color) {
    for (x, z) in [(-0.35, -0.1), (0.35, -0.1), (0.0, 0.45)] {
        rod(it, at(x, 0.0, z), at(x * 0.2, 1.75, 0.05), 0.02, color);
    }
    slab(it, at(0.0, 0.75, -0.06), at(0.75, 0.05, 0.1), color);
    slab(it, at(0.0, 1.16, -0.05), at(0.65, 0.78, 0.03), WHITE);
    orb(it, at(0.0, 1.25, -0.068), at(0.26, 0.34, 0.02), 12, CRUST);
    orb(it, at(0.0, 1.35, -0.072), at(0.3, 0.22, 0.02), 10, COCOA);
    slab(it, at(0.0, 0.94, -0.069), at(0.4, 0.2, 0.01), BLUE);
    drum(it, at(0.85, 0.42, -0.25), (0.18, 0.05), color);
    for (sin, cos, _) in turns(3) {
        rod(
            it,
            at(0.85 + sin * 0.18, 0.0, -0.25 + cos * 0.18),
            at(0.85 + sin * 0.08, 0.43, -0.25 + cos * 0.08),
            0.016,
            color,
        );
    }
    slab(it, at(-0.85, 0.85, 0.15), at(0.5, 1.5, 0.03), WOOD);
    for (x, y, number) in each(2, 3) {
        slab(
            it,
            at(-0.85 + x * 0.24, 0.95 + y * 0.42, 0.13),
            at(0.2, 0.3, 0.02),
            WHITE,
        );
        orb(
            it,
            at(-0.85 + x * 0.24, 0.98 + y * 0.42, 0.118),
            at(0.1, 0.14, 0.012),
            8,
            gay(number + 1),
        );
    }
    for x in [-1.05, -0.65] {
        rod(it, at(x, 0.0, 0.35), at(x, 1.0, 0.15), 0.015, WOOD);
    }
    settle(it);
}

/// A stand of shirts.
pub(crate) fn shirt_stand(it: &mut Solid, color: Color) {
    for side in [-1.0_f32, 1.0] {
        for z in [-0.55, 0.55] {
            rod(
                it,
                at(side * 1.0, 0.0, z),
                at(side * 1.0, 2.2, z),
                0.025,
                STEEL,
            );
        }
    }
    awning(it, at(0.0, 2.6, 0.0), (2.3, 1.5, 0.4), (BLUE, WHITE));
    slab(it, at(0.0, 0.8, 0.0), at(1.9, 0.05, 0.9), WOOD);
    posts(it, (0.85, 0.38), 0.78, 0.05, WOOD);
    for (x, z, number) in each(5, 2) {
        for level in 0..2_u8 {
            cushion(
                it,
                at(x * 0.36, 0.86 + 0.07 * f32::from(level), z * 0.4),
                at(0.3, 0.07, 0.34),
                if (number + level) % 3 == 0 {
                    color
                } else {
                    gay(number + level)
                },
            );
        }
    }
    rod(
        it,
        at(-1.0, 2.05, -0.55),
        at(1.0, 2.05, -0.55),
        0.015,
        STEEL,
    );
    for (x, _, number) in each(3, 1) {
        let (x, tone) = (x * 0.62, [color, RED, color][usize::from(number)]);
        it.plate(
            at(x, 1.72, -0.55),
            &[
                (-0.18, -0.3),
                (0.18, -0.3),
                (0.18, 0.12),
                (0.3, 0.03),
                (0.34, 0.14),
                (0.14, 0.28),
                (-0.14, 0.28),
                (-0.34, 0.14),
                (-0.3, 0.03),
                (-0.18, 0.12),
            ],
            0.02,
            (tone, tone),
        );
        orb(
            it,
            at(x, 1.72, -0.563),
            at(0.2, 0.2, 0.01),
            10,
            gay(number + 1),
        );
    }
    settle(it);
}

/// A stall of potted plants.
pub(crate) fn plant_stall(it: &mut Solid, color: Color) {
    for (step, y) in [(0.0_f32, 0.3_f32), (1.0, 0.6), (2.0, 0.9)] {
        slab(
            it,
            at(0.0, y, -0.3 + step * 0.32),
            at(1.8, 0.05, 0.32),
            color,
        );
        for side in [-1.0_f32, 1.0] {
            slab(
                it,
                at(side * 0.85, y * 0.5, -0.3 + step * 0.32),
                at(0.06, y, 0.28),
                color,
            );
        }
        for (x, _, number) in each(5, 1) {
            let foot = at(x * 0.35, y + 0.025, -0.3 + step * 0.32);
            let kind = (number + step as u8 * 2) % 3;
            upright(
                it,
                foot,
                &[(0.0, 0.07), (0.13, 0.095)],
                9,
                if kind == 0 { WHITE } else { CLAY },
            );
            let top = foot + Vec3::Y * 0.12;
            match kind {
                0 => blades(it, top, 11, (0.18, 0.3), 0.04, LEAF),
                1 => {
                    orb(it, top + Vec3::Y * 0.08, at(0.22, 0.17, 0.22), 7, LEAF);
                    for (sin, cos, _) in turns(5) {
                        orb(
                            it,
                            top + at(sin * 0.08, 0.15, cos * 0.08),
                            cube(0.06),
                            5,
                            gay(number),
                        );
                    }
                }
                _ => orb(it, top + Vec3::Y * 0.11, at(0.13, 0.26, 0.13), 8, GREEN),
            }
        }
    }
    settle(it);
}

/// A small robot that brings things.
pub(crate) fn delivery_robot(it: &mut Solid, color: Color) {
    it.bevelled(at(0.0, 0.38, 0.0), at(0.48, 0.34, 0.66), 0.05, color);
    it.bevelled(
        at(0.0, 0.57, 0.02),
        at(0.44, 0.07, 0.6),
        0.03,
        [0.1, 0.45, 0.45, 1.0],
    );
    for side in [-1.0_f32, 1.0] {
        for z in [-0.24, 0.0, 0.24] {
            turned(it, at(side * 0.27, 0.12, z), (Vec3::Y, 0.0), |it| {
                wheel(it, Vec3::ZERO, (0.12, 0.08), WHITE)
            });
        }
        it.turned(
            (at(side * 0.1, 0.42, -0.325), -Vec3::Z),
            &[(0.0, 0.045), (0.02, 0.04)],
            12,
            DARK,
        );
    }
    label(it, (0.0, 0.32), -0.332, (0.34, 0.06), YELLOW);
    rod(it, at(0.18, 0.58, 0.28), at(0.18, 1.3, 0.28), 0.007, IRON);
    two_sided(
        it,
        &[
            at(0.18, 1.3, 0.28),
            at(0.18, 1.12, 0.28),
            at(0.18, 1.21, 0.48),
        ],
        ORANGE,
    );
    settle(it);
}

/// A bike that carries things.
pub(crate) fn cargo_bike(it: &mut Solid, color: Color) {
    for (z, radius) in [(1.0, 0.33), (-1.05, 0.26)] {
        ring(
            it,
            at(0.0, radius, z),
            Vec3::X,
            radius - 0.02,
            0.022,
            RUBBER,
        );
        for (sin, cos, _) in turns(8) {
            it.bar(
                at(0.0, radius, z),
                at(
                    0.0,
                    radius + cos * (radius - 0.03),
                    z + sin * (radius - 0.03),
                ),
                0.004,
                4,
                STEEL,
            );
        }
    }
    it.pipe(
        &[
            at(0.0, 0.33, 1.0),
            at(0.0, 0.35, 0.55),
            at(0.0, 0.3, 0.2),
            at(0.0, 0.28, -0.7),
        ],
        0.022,
        7,
        color,
    );
    for (from, to) in [
        (at(0.0, 0.35, 0.55), at(0.0, 0.85, 0.72)),
        (at(0.0, 0.33, 1.0), at(0.0, 0.72, 0.68)),
        (at(0.0, 0.72, 0.68), at(0.0, 0.62, 0.18)),
        (at(0.0, 0.3, 0.2), at(0.0, 1.0, 0.25)),
    ] {
        rod(it, from, to, 0.02, color);
    }
    for side in [-1.0_f32, 1.0] {
        rod(
            it,
            at(side * 0.05, 0.26, -1.05),
            at(side * 0.05, 0.62, -0.92),
            0.014,
            color,
        );
        it.pipe(
            &[
                at(0.0, 0.98, 0.25),
                at(side * 0.2, 1.05, 0.25),
                at(side * 0.28, 1.04, 0.42),
            ],
            0.014,
            6,
            IRON,
        );
        slab(it, at(side * 0.31, 0.56, -0.35), at(0.03, 0.5, 0.95), WOOD);
    }
    slab(it, at(0.0, 0.33, -0.35), at(0.62, 0.03, 0.95), WOOD);
    for z in [-0.82, 0.12] {
        slab(it, at(0.0, 0.56, z), at(0.62, 0.5, 0.03), WOOD);
    }
    cushion(it, at(0.0, 0.9, 0.73), at(0.16, 0.06, 0.26), DARK);
    for (x, z, tone) in [
        (-0.14, -0.5, CRUST),
        (0.12, -0.15, WHITE),
        (0.1, -0.55, color),
    ] {
        slab(it, at(x, 0.62, z), at(0.26, 0.5, 0.28), tone);
    }
    rod(it, at(-0.14, 0.35, 0.5), at(0.14, 0.35, 0.6), 0.014, IRON);
    settle(it);
}

/// A bike taxi.
pub(crate) fn pedicab(it: &mut Solid, color: Color) {
    ring(it, at(0.0, 0.33, -1.15), Vec3::X, 0.31, 0.022, RUBBER);
    for side in [-1.0_f32, 1.0] {
        ring(
            it,
            at(side * 0.52, 0.33, 0.65),
            Vec3::X,
            0.31,
            0.024,
            RUBBER,
        );
        for (sin, cos, _) in turns(8) {
            it.bar(
                at(side * 0.52, 0.33, 0.65),
                at(side * 0.52, 0.33 + cos * 0.3, 0.65 + sin * 0.3),
                0.005,
                4,
                STEEL,
            );
        }
        slab(it, at(side * 0.52, 0.72, 0.65), at(0.14, 0.03, 0.66), color);
        rod(
            it,
            at(side * 0.45, 0.5, 0.95),
            at(side * 0.45, 1.75, 1.0),
            0.018,
            IRON,
        );
        rod(
            it,
            at(side * 0.45, 0.6, 0.3),
            at(side * 0.45, 1.7, 0.12),
            0.018,
            IRON,
        );
        slab(it, at(side * 0.45, 0.85, 0.6), at(0.05, 0.05, 0.6), IRON);
        it.pipe(
            &[
                at(0.0, 0.98, -0.95),
                at(side * 0.22, 1.04, -0.92),
                at(side * 0.28, 1.02, -0.72),
            ],
            0.014,
            6,
            IRON,
        );
    }
    for (sin, cos, _) in turns(8) {
        it.bar(
            at(0.0, 0.33, -1.15),
            at(0.0, 0.33 + cos * 0.3, -1.15 + sin * 0.3),
            0.005,
            4,
            STEEL,
        );
    }
    rod(it, at(0.0, 0.33, -1.15), at(0.0, 1.0, -0.95), 0.02, color);
    rod(it, at(0.0, 0.7, -1.02), at(0.0, 0.3, -0.5), 0.022, color);
    rod(it, at(0.0, 0.3, -0.5), at(0.0, 0.85, -0.3), 0.02, color);
    rod(it, at(0.0, 0.3, -0.5), at(0.0, 0.42, 0.3), 0.025, color);
    cushion(it, at(0.0, 0.89, -0.28), at(0.18, 0.07, 0.26), DARK);
    slab(it, at(0.0, 0.42, 0.45), at(0.9, 0.05, 0.9), color);
    cushion(it, at(0.0, 0.62, 0.66), at(0.84, 0.16, 0.48), CREAM);
    turned(it, at(0.0, 0.95, 0.92), (Vec3::X, -0.15), |it| {
        cushion(it, Vec3::ZERO, at(0.84, 0.55, 0.12), CREAM)
    });
    for pair in [(1.75_f32, 1.0_f32), (1.88, 0.7), (1.85, 0.35), (1.7, 0.08)].windows(2) {
        let [(y, z), (to_y, to_z)] = *pair else {
            continue;
        };
        two_sided(
            it,
            &[
                at(-0.5, y, z),
                at(0.5, y, z),
                at(0.5, to_y, to_z),
                at(-0.5, to_y, to_z),
            ],
            color,
        );
    }
    settle(it);
}

/// A street sweeper's cart.
pub(crate) fn sweepers_cart(it: &mut Solid, color: Color) {
    for x in [-0.24, 0.24] {
        upright(
            it,
            at(x, 0.18, 0.0),
            &[
                (0.0, 0.19),
                (0.75, 0.22),
                (0.78, 0.24),
                (0.82, 0.24),
                (0.82, 0.2),
                (0.6, 0.19),
            ],
            14,
            if x < 0.0 { color } else { YELLOW },
        );
    }
    slab(it, at(0.0, 0.15, 0.0), at(1.0, 0.05, 0.5), IRON);
    for side in [-1.0_f32, 1.0] {
        turned(it, at(side * 0.3, 0.14, 0.28), (Vec3::Y, FRAC_PI_2), |it| {
            wheel(it, Vec3::ZERO, (0.14, 0.05), WHITE)
        });
        turned(
            it,
            at(side * 0.3, 0.14, -0.28),
            (Vec3::Y, FRAC_PI_2),
            |it| wheel(it, Vec3::ZERO, (0.14, 0.05), WHITE),
        );
    }
    it.pipe(
        &[
            at(0.48, 0.2, -0.2),
            at(0.62, 1.0, -0.2),
            at(0.62, 1.0, 0.2),
            at(0.48, 0.2, 0.2),
        ],
        0.016,
        7,
        IRON,
    );
    rod(it, at(-0.52, 0.2, 0.1), at(-0.56, 1.5, 0.12), 0.014, WOOD);
    it.turned(
        (at(-0.56, 1.45, 0.12), at(0.0, 1.0, 0.0)),
        &[(0.0, 0.03), (0.1, 0.07), (0.38, 0.13)],
        9,
        CRUST,
    );
    rod(
        it,
        at(-0.52, 0.2, -0.1),
        at(-0.55, 1.35, -0.12),
        0.014,
        WOOD,
    );
    slab(it, at(-0.56, 1.45, -0.12), at(0.02, 0.28, 0.24), STEEL);
    settle(it);
}

/// A hand truck with boxes.
pub(crate) fn hand_truck(it: &mut Solid, color: Color) {
    for side in [-1.0_f32, 1.0] {
        it.pipe(
            &[
                at(side * 0.2, 0.06, 0.1),
                at(side * 0.2, 0.9, 0.18),
                at(side * 0.2, 1.2, 0.22),
                at(side * 0.14, 1.3, 0.34),
            ],
            0.018,
            7,
            color,
        );
        turned(it, at(side * 0.26, 0.13, 0.22), (Vec3::Y, 0.0), |it| {
            wheel(it, Vec3::ZERO, (0.13, 0.06), WHITE)
        });
    }
    for y in [0.3, 0.65, 1.0] {
        rod(
            it,
            at(-0.2, y, 0.12 + 0.08 * y),
            at(0.2, y, 0.12 + 0.08 * y),
            0.014,
            color,
        );
    }
    slab(it, at(0.0, 0.03, -0.08), at(0.42, 0.02, 0.34), STEEL);
    for (y, high, turn) in [(0.21, 0.34, 0.0), (0.54, 0.3, 0.06), (0.81, 0.22, -0.08)] {
        turned(it, at(0.0, y, -0.09), (Vec3::Y, turn), |it| {
            slab(
                it,
                Vec3::ZERO,
                at(0.44, high, 0.33),
                [0.45, 0.29, 0.15, 1.0],
            );
            slab(it, Vec3::ZERO, at(0.06, high + 0.006, 0.336), CREAM);
        });
    }
    settle(it);
}

/// A mobility scooter.
pub(crate) fn mobility_scooter(it: &mut Solid, color: Color) {
    it.bevelled(at(0.0, 0.3, 0.3), at(0.55, 0.28, 0.6), 0.06, color);
    slab(it, at(0.0, 0.2, -0.2), at(0.46, 0.07, 0.65), IRON);
    for (x, z, radius) in [
        (-0.3, 0.38, 0.17),
        (0.3, 0.38, 0.17),
        (-0.22, -0.52, 0.14),
        (0.22, -0.52, 0.14),
    ] {
        turned(it, at(x, radius, z), (Vec3::Y, 0.0), |it| {
            wheel(it, Vec3::ZERO, (radius, 0.1), STEEL)
        });
    }
    it.bevelled(at(0.0, 0.38, -0.55), at(0.5, 0.18, 0.3), 0.05, color);
    rod(it, at(0.0, 0.4, -0.52), at(0.0, 0.95, -0.35), 0.035, IRON);
    it.pipe(
        &[
            at(-0.28, 0.98, -0.18),
            at(-0.22, 1.0, -0.32),
            at(0.22, 1.0, -0.32),
            at(0.28, 0.98, -0.18),
        ],
        0.017,
        7,
        DARK,
    );
    slab(it, at(0.0, 0.84, -0.56), at(0.34, 0.22, 0.24), WOOD);
    it.turned(
        (at(0.0, 0.66, -0.49), at(0.0, 0.1, -1.0)),
        &[(0.0, 0.05), (0.05, 0.05)],
        10,
        WHITE,
    );
    rod(it, at(0.0, 0.42, 0.28), at(0.0, 0.58, 0.28), 0.04, IRON);
    cushion(it, at(0.0, 0.62, 0.26), at(0.5, 0.1, 0.46), DARK);
    turned(it, at(0.0, 0.9, 0.46), (Vec3::X, -0.14), |it| {
        cushion(it, Vec3::ZERO, at(0.48, 0.52, 0.09), DARK)
    });
    for side in [-1.0_f32, 1.0] {
        slab(it, at(side * 0.28, 0.82, 0.24), at(0.06, 0.05, 0.3), IRON);
    }
    settle(it);
}

/// A stroller.
pub(crate) fn stroller(it: &mut Solid, color: Color) {
    for side in [-1.0_f32, 1.0] {
        rod(
            it,
            at(side * 0.24, 0.12, -0.4),
            at(side * 0.24, 1.0, 0.42),
            0.014,
            STEEL,
        );
        rod(
            it,
            at(side * 0.24, 0.14, 0.32),
            at(side * 0.24, 0.55, -0.02),
            0.014,
            STEEL,
        );
        turned(it, at(side * 0.27, 0.14, 0.32), (Vec3::Y, 0.0), |it| {
            wheel(it, Vec3::ZERO, (0.14, 0.04), WHITE)
        });
        turned(it, at(side * 0.24, 0.1, -0.42), (Vec3::Y, 0.0), |it| {
            wheel(it, Vec3::ZERO, (0.1, 0.04), WHITE)
        });
        slab(it, at(side * 0.2, 0.52, -0.06), at(0.02, 0.2, 0.36), color);
    }
    rod(it, at(-0.24, 1.0, 0.42), at(0.24, 1.0, 0.42), 0.02, DARK);
    rod(it, at(-0.24, 0.14, 0.32), at(0.24, 0.14, 0.32), 0.01, STEEL);
    cushion(it, at(0.0, 0.44, -0.1), at(0.4, 0.08, 0.34), color);
    turned(it, at(0.0, 0.66, 0.12), (Vec3::X, -0.4), |it| {
        cushion(it, Vec3::ZERO, at(0.4, 0.5, 0.07), color)
    });
    let hood = |share: f32| {
        let (sin, cos) = (share * 1.7).sin_cos();
        at(0.0, 0.72 + 0.3 * cos, 0.18 - 0.38 * sin)
    };
    for step in 0..4_u8 {
        let (a, b) = (hood(f32::from(step) / 4.0), hood(f32::from(step + 1) / 4.0));
        let x = Vec3::X * 0.23;
        two_sided(
            it,
            &[a - x, a + x, b + x, b - x],
            if step % 2 == 0 {
                color
            } else {
                shade(color, 1.5)
            },
        );
        for side in [-1.0_f32, 1.0] {
            two_sided(
                it,
                &[at(side * 0.23, 0.72, 0.18), a + x * side, b + x * side],
                color,
            );
        }
    }
    slab(it, at(0.0, 0.2, 0.1), at(0.38, 0.1, 0.3), IRON);
    settle(it);
}

/// A shopping bag on wheels.
pub(crate) fn shopping_trolley_bag(it: &mut Solid, color: Color) {
    it.bevelled(at(0.0, 0.42, 0.0), at(0.36, 0.56, 0.26), 0.04, color);
    slab(
        it,
        at(0.0, 0.6, -0.135),
        at(0.3, 0.16, 0.012),
        shade(color, 0.7),
    );
    cushion(
        it,
        at(0.0, 0.72, -0.01),
        at(0.38, 0.06, 0.3),
        shade(color, 1.3),
    );
    for side in [-1.0_f32, 1.0] {
        rod(
            it,
            at(side * 0.14, 0.1, 0.15),
            at(side * 0.14, 0.98, 0.18),
            0.011,
            STEEL,
        );
        turned(it, at(side * 0.2, 0.09, 0.14), (Vec3::Y, 0.0), |it| {
            wheel(it, Vec3::ZERO, (0.09, 0.035), WHITE)
        });
        rod(
            it,
            at(side * 0.1, 0.0, -0.1),
            at(side * 0.1, 0.16, -0.1),
            0.01,
            STEEL,
        );
    }
    rod(it, at(-0.14, 0.98, 0.18), at(0.14, 0.98, 0.18), 0.016, DARK);
    it.bar(at(0.08, 0.72, 0.03), at(0.12, 1.0, 0.0), 0.025, 8, CRUST);
    settle(it);
}
