//! Stalls and tables of a farmers market.

use super::bits::{
    BRASS, CREAM, DARK, LEAF, ORANGE, RED, YELLOW, corners, cube, dish, each, label, leaf, orb,
    posts, ring, rod, screen, settle, slab, stone_as, turned, turns, two_sided, upright,
};
use super::parts::{PINK, VIOLET, awning_stall, cloth_table, crate_box, crate_of, drawn, words};
use super::{STEEL, WHITE, WOOD, at};
use crate::solid::{Color, Solid, shade};
use ow_math::Vec3;

/// A market stall with fruit.
pub(crate) fn fruit_stand(it: &mut Solid, color: Color) {
    awning_stall(it, color);
    for (x, _, number) in each(5, 1) {
        crate_of(
            it,
            at(x * 0.46, 0.74, -0.18),
            0.4,
            number,
            [
                RED,
                ORANGE,
                YELLOW,
                [0.3, 0.5, 0.05, 1.0],
                [0.25, 0.02, 0.12, 1.0],
            ][usize::from(number)],
        );
    }
}

/// A market stall with vegetables.
pub(crate) fn vegetable_stand(it: &mut Solid, color: Color) {
    awning_stall(it, color);
    for (x, _, number) in each(5, 1) {
        let middle = at(x * 0.46, 0.74, -0.18);
        if number % 2 == 1 {
            crate_of(
                it,
                middle,
                0.4,
                number,
                [[0.5, 0.03, 0.02, 1.0], [0.06, 0.25, 0.04, 1.0]][usize::from(number / 2)],
            );
            continue;
        }
        crate_box(it, middle, 0.4);
        for (a, b, step) in each(3, 2) {
            let place = middle + at(a * 0.12, 0.17, b * 0.16);
            if number == 2 {
                it.turned(
                    (place + at(0.0, 0.02, 0.1), -Vec3::Z),
                    &[(0.0, 0.03), (0.15, 0.022), (0.24, 0.004)],
                    7,
                    ORANGE,
                );
                leaf(
                    it,
                    place + at(0.0, 0.02, 0.1),
                    place + at(0.0, 0.08, 0.2),
                    0.05,
                    LEAF,
                );
            } else {
                stone_as(
                    it,
                    place,
                    cube(0.14),
                    (step, 5, 0.25),
                    if number == 0 {
                        [0.12, 0.4, 0.06, 1.0]
                    } else {
                        [0.25, 0.03, 0.15, 1.0]
                    },
                );
            }
        }
    }
}

/// A market stall with flowers.
pub(crate) fn cut_flower_stall(it: &mut Solid, color: Color) {
    for (row, up, back) in [(0_u8, 0.25, -0.35), (1, 0.55, 0.0), (2, 0.85, 0.35)] {
        slab(it, at(0.0, up - 0.02, back), at(2.0, 0.04, 0.36), WOOD);
        for x in [-0.95, 0.95] {
            slab(it, at(x, up * 0.5, back), at(0.06, up, 0.3), WOOD);
        }
        for (x, _, number) in each(5, 1) {
            let foot = at(x * 0.4, up, back);
            upright(
                it,
                foot,
                &[(0.0, 0.08), (0.22, 0.11)],
                9,
                [STEEL, [0.2, 0.24, 0.27, 1.0]][usize::from(number % 2)],
            );
            let tone =
                [PINK, YELLOW, RED, WHITE, VIOLET, ORANGE][usize::from((number + row * 2) % 6)];
            orb(it, foot + at(0.0, 0.3, 0.0), at(0.24, 0.2, 0.24), 6, LEAF);
            for (sin, cos, petal) in turns(7) {
                let out = if petal == 0 { 0.0 } else { 0.1 };
                orb(
                    it,
                    foot + at(sin * out, 0.42 - out * 0.5, cos * out),
                    cube(0.085),
                    5,
                    tone,
                );
            }
        }
    }
    for x in [-1.0, 1.0] {
        rod(it, at(x, 0.0, 0.5), at(x, 2.1, 0.5), 0.02, STEEL);
    }
    label(it, (0.0, 1.95), 0.49, (1.9, 0.3), color);
    it.block(at(0.0, 1.95, 0.5), at(2.0, 0.34, 0.016), color);
    words(it, at(0.0, 1.95, 0.487), 0.19, "FLOWERS", CREAM);
}

/// A table with jars of honey.
pub(crate) fn honey_stand(it: &mut Solid, color: Color) {
    cloth_table(it, (1.5, 0.76, 0.7), color);
    for row in 0..3_u8 {
        for step in 0..(6 - row * 2) {
            let x = (f32::from(step) - f32::from(5 - row * 2) * 0.5) * 0.11 - 0.35;
            let foot = at(x, 0.77 + 0.125 * f32::from(row), 0.1);
            upright(
                it,
                foot,
                &[(0.0, 0.045), (0.085, 0.045), (0.095, 0.035)],
                9,
                [0.7, 0.32, 0.02, 1.0],
            );
            upright(
                it,
                foot + Vec3::Y * 0.095,
                &[(0.0, 0.042), (0.025, 0.042)],
                9,
                if (step + row) % 2 == 0 { WHITE } else { BRASS },
            );
        }
    }
    for (up, radius) in [
        (0.0, 0.13),
        (0.07, 0.16),
        (0.14, 0.17),
        (0.21, 0.15),
        (0.28, 0.1),
    ] {
        it.turned(
            (at(0.35, 0.77 + up, 0.05), Vec3::Y),
            &[(0.0, radius * 0.85), (0.035, radius), (0.07, radius * 0.85)],
            14,
            [0.65, 0.42, 0.1, 1.0],
        );
    }
    it.turned(
        (at(0.35, 0.86, -0.1), -Vec3::Z),
        &[(0.0, 0.04), (0.02, 0.04)],
        10,
        DARK,
    );
    words(it, at(0.0, 0.45, -0.358), 0.2, "HONEY", DARK);
}

/// A table with bread and pastry.
pub(crate) fn bread_stand(it: &mut Solid, color: Color) {
    cloth_table(it, (1.7, 0.76, 0.75), CREAM);
    let crust = [0.45, 0.22, 0.07, 1.0];
    for (x, number) in [(-0.6, 0_u8), (0.0, 1), (0.58, 2)] {
        upright(
            it,
            at(x, 0.77, 0.0),
            &[
                (0.0, 0.2),
                (0.12, 0.26),
                (0.13, 0.28),
                (0.13, 0.24),
                (0.04, 0.2),
            ],
            14,
            color,
        );
        for (a, b, step) in each(3, 2) {
            let place = at(x + a * 0.13, 0.91, b * 0.15);
            match number {
                0 => {
                    orb(it, place, at(0.17, 0.11, 0.17), 9, crust);
                    it.block(place + at(0.0, 0.053, 0.0), at(0.1, 0.008, 0.012), CREAM);
                }
                1 => it.turned(
                    (place + at(0.0, 0.05, 0.22 - b * 0.15), at(0.0, 0.5, -1.0)),
                    &[(0.0, 0.01), (0.05, 0.035), (0.5, 0.035), (0.56, 0.01)],
                    8,
                    shade(crust, 1.0 + 0.1 * f32::from(step % 3)),
                ),
                _ => ring(it, place, Vec3::Y, 0.05, 0.026, shade(crust, 1.2)),
            }
        }
    }
    words(it, at(0.0, 0.45, -0.383), 0.2, "BREAD", crust);
}

/// A pile of pumpkins.
pub(crate) fn pumpkin_pile(it: &mut Solid, color: Color) {
    slab(
        it,
        at(0.0, 0.1, 0.0),
        at(1.5, 0.2, 1.2),
        [0.5, 0.39, 0.15, 1.0],
    );
    for (x, y, z, size) in [
        (-0.5, 0.34, -0.3, 0.4),
        (0.0, 0.33, -0.35, 0.36),
        (0.5, 0.36, -0.3, 0.42),
        (-0.4, 0.35, 0.25, 0.38),
        (0.15, 0.37, 0.2, 0.44),
        (0.6, 0.31, 0.25, 0.3),
        (-0.22, 0.62, -0.05, 0.34),
        (0.3, 0.64, -0.05, 0.32),
        (-0.75, 0.13, -0.75, 0.3),
        (0.7, 0.15, -0.78, 0.34),
    ] {
        for (sin, cos, _) in turns(7) {
            orb(
                it,
                at(x + sin * size * 0.22, y, z + cos * size * 0.22),
                at(size * 0.6, size * 0.8, size * 0.6),
                6,
                color,
            );
        }
        rod(
            it,
            at(x, y + size * 0.3, z),
            at(x + 0.02, y + size * 0.55, z),
            0.018,
            LEAF,
        );
    }
    settle(it);
}

/// A table with a scale and a till.
pub(crate) fn market_scale(it: &mut Solid, color: Color) {
    cloth_table(it, (1.1, 0.78, 0.65), [0.1, 0.25, 0.14, 1.0]);
    it.bevelled(at(-0.25, 0.85, 0.05), at(0.3, 0.12, 0.3), 0.03, color);
    rod(
        it,
        at(-0.25, 0.88, 0.05),
        at(-0.25, 1.05, 0.05),
        0.02,
        color,
    );
    it.turned(
        (at(-0.25, 1.1, -0.0), -Vec3::Z),
        &[(-0.05, 0.13), (0.05, 0.13)],
        18,
        color,
    );
    it.turned(
        (at(-0.25, 1.1, -0.052), -Vec3::Z),
        &[(0.0, 0.11), (0.004, 0.11)],
        18,
        WHITE,
    );
    drawn(
        it,
        at(-0.25, 1.1, -0.06),
        &[(0.0, 0.0), (0.05, 0.07)],
        0.014,
        RED,
    );
    dish(it, at(-0.25, 1.24, 0.05), 0.2, STEEL);
    it.bevelled(at(0.25, 0.86, 0.08), at(0.36, 0.13, 0.34), 0.02, DARK);
    turned(it, at(0.25, 1.0, 0.1), (Vec3::X, 0.5), |it| {
        it.bevelled(Vec3::ZERO, at(0.26, 0.2, 0.02), 0.005, DARK);
        screen(it, at(0.0, 0.0, -0.012), (0.23, 0.17), WHITE);
    });
}

/// A white tent for a market.
pub(crate) fn market_canopy(it: &mut Solid, color: Color) {
    for (x, z) in corners(1.45, 1.45) {
        slab(it, at(x, 1.1, z), at(0.06, 2.2, 0.06), STEEL);
        upright(
            it,
            at(x, 0.0, z),
            &[(0.0, 0.14), (0.12, 0.14), (0.13, 0.05)],
            10,
            DARK,
        );
    }
    let edge = [
        at(-1.52, 2.2, -1.52),
        at(1.52, 2.2, -1.52),
        at(1.52, 2.2, 1.52),
        at(-1.52, 2.2, 1.52),
    ];
    for side in 0..4_usize {
        let (a, b) = (edge[side], edge[(side + 1) % 4]);
        two_sided(
            it,
            &[a, b, at(0.0, 3.1, 0.0)],
            if side % 2 == 0 {
                color
            } else {
                shade(color, 0.9)
            },
        );
        two_sided(it, &[a, b, b - Vec3::Y * 0.25, a - Vec3::Y * 0.25], color);
        rod(it, a - Vec3::Y * 0.05, b - Vec3::Y * 0.05, 0.018, STEEL);
    }
}

/// A table with trays of eggs.
pub(crate) fn egg_stand(it: &mut Solid, color: Color) {
    posts(it, (0.5, 0.25), 0.75, 0.06, color);
    for (_, z, _) in each(1, 5) {
        slab(
            it,
            at(0.0, 0.765, z * 0.125),
            at(1.2, 0.03, 0.118),
            shade(color, 1.2),
        );
    }
    for (x, tone) in [(-0.33, [0.6, 0.35, 0.2, 1.0]), (0.03, WHITE)] {
        for layer in 0..3_u8 {
            it.bevelled(
                at(x, 0.8 + 0.05 * f32::from(layer), 0.0),
                at(0.31, 0.035, 0.31),
                0.008,
                [0.35, 0.33, 0.3, 1.0],
            );
        }
        for (a, b, _) in each(5, 5) {
            orb(
                it,
                at(x + a * 0.058, 0.935, b * 0.058),
                at(0.045, 0.06, 0.045),
                5,
                tone,
            );
        }
    }
    rod(it, at(0.4, 0.78, 0.1), at(0.4, 1.0, 0.1), 0.012, color);
    it.block(at(0.4, 1.08, 0.1), at(0.3, 0.2, 0.02), DARK);
    words(it, at(0.4, 1.08, 0.088), 0.11, "EGGS", WHITE);
}
