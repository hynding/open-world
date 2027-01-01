//! What stands by the street and the door of a house.

use super::bits::{
    BLUE, BRASS, CONCRETE, CREAM, DARK, LEAF, RED, YELLOW, corners, cube, each, knob, label, orb,
    posts, rod, settle, slab, stone, stone_as, turned, turns, two_sided, upright,
};
use super::parts::{PINK, VIOLET, dotted, frame_flat, masonry, words};
use super::{IRON, STEEL, WHITE, WOOD, at};
use crate::glow::LANTERN_GLASS;
use crate::solid::{Color, Solid, shade};
use ow_math::Vec3;
use std::f32::consts::PI;

/// A mailbox on a post.
pub(crate) fn curb_mailbox(it: &mut Solid, color: Color) {
    slab(it, at(0.0, 0.52, 0.0), at(0.1, 1.04, 0.1), WOOD);
    slab(it, at(0.0, 0.98, -0.02), at(0.14, 0.05, 0.5), WOOD);
    turned(it, at(0.0, 0.72, 0.13), (Vec3::X, 0.78), |it| {
        slab(it, Vec3::ZERO, at(0.07, 0.4, 0.06), WOOD)
    });
    let arch: Vec<(f32, f32)> = [
        (-0.09, 0.0),
        (0.09, 0.0),
        (0.09, 0.12),
        (0.07, 0.17),
        (0.035, 0.2),
        (-0.035, 0.2),
        (-0.07, 0.17),
        (-0.09, 0.12),
    ]
    .into();
    it.plate(at(0.0, 1.0, 0.0), &arch, 0.48, (color, color));
    let door: Vec<(f32, f32)> = arch.iter().map(|(x, y)| (x * 1.06, y * 1.03)).collect();
    it.plate(
        at(0.0, 1.0, -0.245),
        &door,
        0.02,
        (shade(color, 1.4), color),
    );
    knob(it, (0.0, 1.15), -0.255, 0.014, STEEL);
    slab(it, at(-0.105, 1.1, 0.05), at(0.008, 0.16, 0.03), RED);
    slab(it, at(-0.105, 1.17, 0.02), at(0.008, 0.05, 0.1), RED);
    words(it, at(0.0, 1.07, -0.257), 0.045, "842", WHITE);
}

/// A mailbox in a brick pillar.
pub(crate) fn brick_mailbox(it: &mut Solid, color: Color) {
    masonry(it, Vec3::ZERO, (0.62, 1.2, 0.62), (3, 12), color);
    slab(it, at(0.0, 1.24, 0.0), at(0.76, 0.08, 0.76), CONCRETE);
    upright(
        it,
        at(0.0, 1.28, 0.0),
        &[(0.0, 0.3), (0.12, 0.05)],
        4,
        CONCRETE,
    );
    slab(it, at(0.0, 0.92, -0.31), at(0.3, 0.26, 0.04), IRON);
    label(it, (0.0, 0.95), -0.332, (0.22, 0.03), BRASS);
    words(it, at(0.0, 0.6, -0.314), 0.13, "1207", BRASS);
}

/// A stone with the number of the house.
pub(crate) fn number_stone(it: &mut Solid, color: Color) {
    stone(it, at(0.0, 0.3, 0.0), at(0.95, 0.7, 0.36), 4, color);
    it.bevelled(at(0.0, 0.36, -0.15), at(0.56, 0.26, 0.06), 0.015, DARK);
    words(it, at(0.0, 0.36, -0.182), 0.16, "315", CREAM);
    for (x, seed) in [(-0.5, 1_u8), (0.52, 6)] {
        stone(
            it,
            at(x, 0.08, -0.12),
            at(0.26, 0.2, 0.22),
            seed,
            shade(color, 0.9),
        );
    }
    settle(it);
}

/// A lantern on a post by the path.
pub(crate) fn porch_lantern_post(it: &mut Solid, color: Color) {
    upright(
        it,
        Vec3::ZERO,
        &[
            (0.0, 0.13),
            (0.05, 0.12),
            (0.12, 0.05),
            (0.7, 0.04),
            (0.74, 0.055),
            (0.78, 0.035),
            (1.7, 0.03),
            (1.76, 0.05),
        ],
        12,
        color,
    );
    rod(it, at(-0.22, 1.5, 0.0), at(0.22, 1.5, 0.0), 0.011, color);
    upright(
        it,
        at(0.0, 1.76, 0.0),
        &[(0.0, 0.08), (0.03, 0.09)],
        6,
        color,
    );
    upright(
        it,
        at(0.0, 1.79, 0.0),
        &[(0.0, 0.075), (0.25, 0.115)],
        6,
        LANTERN_GLASS,
    );
    for (sin, cos, _) in turns(6) {
        rod(
            it,
            at(sin * 0.08, 1.79, cos * 0.08),
            at(sin * 0.12, 2.04, cos * 0.12),
            0.008,
            color,
        );
    }
    upright(
        it,
        at(0.0, 2.04, 0.0),
        &[
            (0.0, 0.145),
            (0.02, 0.145),
            (0.13, 0.05),
            (0.16, 0.03),
            (0.2, 0.012),
        ],
        6,
        color,
    );
}

/// A white bench with slats.
pub(crate) fn porch_bench(it: &mut Solid, color: Color) {
    posts(it, (0.68, 0.24), 0.42, 0.055, color);
    for (_, z, _) in each(1, 5) {
        slab(it, at(0.0, 0.435, z * 0.105), at(1.42, 0.022, 0.09), color);
    }
    for x in [-0.68, 0.68] {
        slab(it, at(x, 0.7, 0.25), at(0.055, 0.56, 0.055), color);
        slab(it, at(x, 0.64, 0.0), at(0.07, 0.03, 0.56), color);
        slab(it, at(x, 0.53, -0.24), at(0.05, 0.2, 0.05), color);
    }
    for (x, _, number) in each(13, 1) {
        let high = 0.44 + 0.05 * (f32::from(number) / 12.0 * PI).sin();
        slab(
            it,
            at(x * 0.1, 0.45 + high * 0.5, 0.255),
            at(0.045, high, 0.02),
            color,
        );
    }
    slab(it, at(0.0, 0.94, 0.255), at(1.4, 0.07, 0.035), color);
}

/// A box for parcels by the door.
pub(crate) fn parcel_drop_box(it: &mut Solid, color: Color) {
    it.bevelled(at(0.0, 0.48, 0.0), at(0.5, 0.9, 0.42), 0.02, color);
    turned(it, at(0.0, 0.97, 0.0), (Vec3::X, -0.15), |it| {
        slab(it, Vec3::ZERO, at(0.55, 0.05, 0.5), shade(color, 1.5))
    });
    it.block(at(0.0, 0.72, -0.212), at(0.44, 0.01, 0.006), DARK);
    it.block(
        at(0.0, 0.4, -0.212),
        at(0.4, 0.55, 0.004),
        shade(color, 1.4),
    );
    words(it, at(0.0, 0.83, -0.213), 0.06, "PARCELS", WHITE);
    knob(it, (-0.15, 0.45), -0.212, 0.02, STEEL);
    posts(it, (0.2, 0.16), 0.05, 0.04, DARK);
}

/// Flowers in crates by a door.
pub(crate) fn milk_crate_planter(it: &mut Solid, color: Color) {
    for (x, y, turn, tone) in [
        (-0.22, 0.0, 0.1, color),
        (0.2, 0.0, -0.06, BLUE),
        (-0.02, 0.28, 0.2, YELLOW),
    ] {
        turned(it, at(x, y, 0.0), (Vec3::Y, turn), |it| {
            it.block(at(0.0, 0.13, 0.0), at(0.33, 0.24, 0.33), shade(tone, 0.45));
            for high in [0.03, 0.25] {
                frame_flat(it, high, (0.37, 0.37), 0.025, tone);
            }
            for (x, z) in corners(0.17, 0.17) {
                slab(it, at(x, 0.14, z), at(0.03, 0.27, 0.03), tone);
            }
        });
    }
    for (x, y, tone) in [
        (-0.3, 0.26, PINK),
        (0.25, 0.26, WHITE),
        (-0.02, 0.54, VIOLET),
    ] {
        stone_as(
            it,
            at(x, y + 0.07, 0.0),
            at(0.28, 0.22, 0.28),
            (2, 7, 0.2),
            LEAF,
        );
        dotted(
            it,
            at(x, y + 0.09, 0.0),
            at(0.28, 0.22, 0.28),
            9,
            (0.06, tone),
        );
    }
    settle(it);
}

/// A tall board that says welcome.
pub(crate) fn welcome_plank(it: &mut Solid, color: Color) {
    turned(it, Vec3::ZERO, (Vec3::X, 0.12), |it| {
        it.bevelled(at(0.0, 0.75, 0.0), at(0.26, 1.5, 0.03), 0.006, color);
        for (number, letter) in ["W", "E", "L", "C", "O", "M", "E"].into_iter().enumerate() {
            words(
                it,
                at(0.0, 1.34 - number as f32 * 0.19, -0.017),
                0.15,
                letter,
                CREAM,
            );
        }
    });
    rod(it, at(0.0, 1.0, 0.13), at(0.0, 0.0, 0.34), 0.014, color);
    settle(it);
}

/// A flag on a slanted pole.
pub(crate) fn wall_flag(it: &mut Solid, color: Color) {
    slab(it, at(0.0, 0.1, 0.0), at(0.08, 0.2, 0.03), BRASS);
    let tip = at(0.0, 1.35, -1.25);
    rod(it, at(0.0, 0.1, 0.0), tip, 0.014, WHITE);
    orb(it, tip, cube(0.055), 8, BRASS);
    let along = (tip - at(0.0, 0.1, 0.0)) * 0.1;
    for step in 0..6_u8 {
        let (a, b) = (
            at(0.0, 0.1, 0.0) + along * (3.4 + f32::from(step)),
            at(0.0, 0.1, 0.0) + along * (4.4 + f32::from(step)),
        );
        let sway = |number: u8| {
            at(
                if number.is_multiple_of(2) {
                    0.05
                } else {
                    -0.05
                },
                -0.78,
                0.06,
            )
        };
        let tone = [color, WHITE, color][usize::from(step / 2)];
        two_sided(it, &[a, b, b + sway(step + 1)], tone);
        two_sided(it, &[a, b + sway(step + 1), a + sway(step)], tone);
    }
    settle(it);
}
