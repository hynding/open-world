//! What stands at a stable.

use super::bits::{
    BASIN, BLUE, BRASS, CONCRETE, DARK, GREEN, LEAF, RED, YELLOW, bowl, corners, cushion, drum,
    each, orb, ring, rod, settle, slab, stone_as, turned, two_sided, upright, wheel,
};
use super::parts::{bars, dotted, frame_flat, strewn, words};
use super::{IRON, STEEL, WHITE, WOOD, at};
use crate::solid::{Color, Solid, round, shade};
use ow_math::Vec3;

/// A trough of water for horses.
pub(crate) fn water_trough(it: &mut Solid, color: Color) {
    it.bevelled(at(0.0, 0.28, 0.0), at(1.8, 0.56, 0.66), 0.08, color);
    it.block(at(0.0, 0.562, 0.0), at(1.64, 0.01, 0.52), BASIN);
    frame_flat(it, 0.57, (1.8, 0.66), 0.05, shade(color, 1.2));
    for up in [0.15, 0.4] {
        for z in [-0.335, 0.335] {
            slab(it, at(0.0, up, z), at(1.66, 0.03, 0.02), color);
        }
    }
    it.pipe(
        &[
            at(0.95, 0.0, 0.2),
            at(0.95, 0.85, 0.2),
            at(0.9, 0.95, 0.15),
            at(0.7, 0.95, 0.1),
            at(0.65, 0.8, 0.08),
        ],
        0.025,
        8,
        STEEL,
    );
}

/// A rack full of hay.
pub(crate) fn hay_rack(it: &mut Solid, color: Color) {
    for (x, z) in corners(0.8, 0.35) {
        rod(it, at(x, 0.0, z), at(x, 1.35, z), 0.03, color);
    }
    for z in [-1.0_f32, 1.0] {
        rod(
            it,
            at(-0.8, 1.3, z * 0.35),
            at(0.8, 1.3, z * 0.35),
            0.025,
            color,
        );
        rod(
            it,
            at(-0.8, 0.55, z * 0.08),
            at(0.8, 0.55, z * 0.08),
            0.025,
            color,
        );
        for (x, _, _) in each(11, 1) {
            rod(
                it,
                at(x * 0.15, 0.55, z * 0.08),
                at(x * 0.15, 1.3, z * 0.35),
                0.01,
                color,
            );
        }
    }
    for x in [-0.8, 0.8] {
        rod(it, at(x, 0.55, -0.35), at(x, 0.55, 0.35), 0.025, color);
    }
    let hay = [0.58, 0.45, 0.16, 1.0];
    stone_as(
        it,
        at(0.0, 1.15, 0.0),
        at(1.6, 0.7, 0.55),
        (3, 11, 0.16),
        hay,
    );
    stone_as(
        it,
        at(0.0, 0.82, 0.0),
        at(1.5, 0.5, 0.26),
        (5, 9, 0.16),
        shade(hay, 0.8),
    );
    for number in 0..30_u8 {
        let (a, b) = strewn(number);
        let from = at(a * 1.4 - 0.7, 1.35 - (a - 0.5).abs() * 0.3, b * 0.4 - 0.2);
        it.bar(
            from,
            from + at((b - 0.5) * 0.4, 0.14, (a - 0.5) * 0.4),
            0.007,
            3,
            shade(hay, 1.3),
        );
    }
}

/// A saddle on a stand.
pub(crate) fn saddle_stand(it: &mut Solid, color: Color) {
    for (x, z) in corners(0.3, 0.3) {
        slab(it, at(x * 0.8, 0.42, z), at(0.06, 0.84, 0.06), WOOD);
    }
    for z in [-0.3, 0.3] {
        slab(it, at(0.0, 0.2, z), at(0.5, 0.06, 0.04), WOOD);
    }
    it.turned(
        (at(0.0, 0.8, -0.4), Vec3::Z),
        &[(0.0, 0.16), (0.8, 0.16)],
        12,
        WOOD,
    );
    let blanket = RED;
    for side in [-1.0_f32, 1.0] {
        two_sided(
            it,
            &[
                at(0.0, 0.99, -0.36),
                at(0.0, 0.99, 0.36),
                at(side * 0.22, 0.86, 0.36),
                at(side * 0.22, 0.86, -0.36),
            ],
            blanket,
        );
        two_sided(
            it,
            &[
                at(side * 0.22, 0.86, -0.36),
                at(side * 0.22, 0.86, 0.36),
                at(side * 0.27, 0.5, 0.34),
                at(side * 0.27, 0.5, -0.34),
            ],
            blanket,
        );
        it.plate(
            at(side * 0.285, 0.52, 0.0),
            &[(-0.01, 0.0), (0.01, 0.0), (0.01, 0.4), (-0.01, 0.4)],
            0.36,
            (color, color),
        );
        rod(
            it,
            at(side * 0.3, 0.72, -0.04),
            at(side * 0.31, 0.32, -0.04),
            0.012,
            color,
        );
        it.hoop(
            &round(at(side * 0.31, 0.25, -0.04), Vec3::Z, (0.06, 0.08), 10),
            0.013,
            5,
            STEEL,
        );
    }
    cushion(it, at(0.0, 1.03, 0.04), at(0.36, 0.11, 0.48), color);
    cushion(it, at(0.0, 1.12, 0.29), at(0.38, 0.16, 0.1), color);
    rod(it, at(0.0, 1.05, -0.26), at(0.0, 1.22, -0.3), 0.03, color);
    orb(
        it,
        at(0.0, 1.23, -0.3),
        at(0.1, 0.05, 0.1),
        9,
        shade(color, 1.4),
    );
    settle(it);
}

/// Steps for getting on a horse.
pub(crate) fn mounting_block(it: &mut Solid, color: Color) {
    for step in 0..3_u8 {
        let share = f32::from(step);
        slab(
            it,
            at(0.0, 0.2 + 0.2 * share, 0.28 - 0.28 * share),
            at(0.6, 0.04, 0.3),
            color,
        );
        for x in [-0.27, 0.27] {
            slab(
                it,
                at(x, 0.09 + 0.1 * share, 0.28 - 0.28 * share),
                at(0.04, 0.18 + 0.2 * share, 0.27),
                shade(color, 0.8),
            );
        }
    }
}

/// A fence for horses to jump.
pub(crate) fn show_jump(it: &mut Solid, color: Color) {
    for x in [-1.75, 1.75] {
        for side in [-0.28, 0.28] {
            slab(it, at(x + side, 0.75, 0.0), at(0.07, 1.5, 0.07), WHITE);
            slab(it, at(x + side, 0.03, 0.0), at(0.07, 0.06, 0.6), WHITE);
        }
        for up in [0.3, 0.6, 0.9, 1.2] {
            slab(it, at(x, up, 0.0), at(0.5, 0.07, 0.04), WHITE);
        }
    }
    for (row, up) in [0.35, 0.68, 1.0].into_iter().enumerate() {
        for step in 0..5_u8 {
            it.turned(
                (at(-1.5 + 0.6 * f32::from(step), up, -0.05), Vec3::X),
                &[(0.0, 0.05), (0.6, 0.05)],
                9,
                if (row + usize::from(step)) % 2 == 0 {
                    color
                } else {
                    WHITE
                },
            );
        }
    }
    for x in [-1.1, 1.1] {
        slab(it, at(x, 0.1, -0.35), at(0.6, 0.18, 0.18), GREEN);
        stone_as(
            it,
            at(x, 0.24, -0.35),
            at(0.6, 0.22, 0.24),
            (2, 8, 0.2),
            LEAF,
        );
        dotted(
            it,
            at(x, 0.25, -0.35),
            at(0.58, 0.24, 0.24),
            10,
            (0.06, YELLOW),
        );
    }
    settle(it);
}

/// A large round bale of hay.
pub(crate) fn round_hay_bale(it: &mut Solid, color: Color) {
    it.turned(
        (at(-0.6, 0.72, 0.0), Vec3::X),
        &[
            (0.0, 0.66),
            (0.05, 0.72),
            (0.4, 0.73),
            (0.8, 0.73),
            (1.15, 0.72),
            (1.2, 0.66),
        ],
        22,
        color,
    );
    for (x, turn) in [(-0.6, -1.0_f32), (0.6, 1.0)] {
        for (number, radius) in [0.58, 0.44, 0.3, 0.16].into_iter().enumerate() {
            it.turned(
                (at(x, 0.72, 0.0), Vec3::X * turn),
                &[(0.0, radius), (0.006 * (number as f32 + 1.0), radius)],
                18,
                shade(color, if number % 2 == 0 { 0.75 } else { 1.15 }),
            );
        }
    }
    for x in [-0.35, -0.12, 0.12, 0.35] {
        ring(
            it,
            at(x, 0.72, 0.0),
            Vec3::X,
            0.732,
            0.006,
            shade(color, 0.6),
        );
    }
    for number in 0..24_u8 {
        let (a, b) = strewn(number);
        let (sin, cos) = (a * 4.4 - 2.2).sin_cos();
        let from = at(b * 1.1 - 0.55, 0.72 + cos * 0.72, sin * 0.72);
        it.bar(
            from,
            from + at(0.1, cos * 0.06 + 0.02, sin * 0.06),
            0.006,
            3,
            shade(color, 1.3),
        );
    }
    settle(it);
}

/// The front of a stall for a horse.
pub(crate) fn stall_front(it: &mut Solid, color: Color) {
    for x in [-1.5, 0.0, 1.5] {
        slab(it, at(x, 1.15, 0.0), at(0.1, 2.3, 0.1), IRON);
    }
    for (x, wide) in [(-0.75, 1.4), (0.75, 1.4)] {
        for row in 0..7_u8 {
            slab(
                it,
                at(x, 0.16 + 0.18 * f32::from(row), 0.0),
                at(wide, 0.17, 0.05),
                shade(color, 0.9 + 0.1 * f32::from(row * 2 % 3)),
            );
        }
        for up in [1.38, 2.22] {
            slab(it, at(x, up, 0.0), at(wide, 0.06, 0.06), IRON);
        }
    }
    bars(it, at(-0.75, 1.8, 0.0), (1.36, 0.8), 11, 0.01, IRON);
    for x in [0.15, 0.3, 1.2, 1.35] {
        rod(it, at(x, 1.4, 0.0), at(x, 2.2, 0.0), 0.01, IRON);
    }
    turned(it, at(0.75, 0.68, -0.035), (Vec3::Z, 0.72), |it| {
        slab(it, Vec3::ZERO, at(1.72, 0.1, 0.02), IRON)
    });
    it.bevelled(at(-0.75, 1.15, -0.05), at(0.44, 0.14, 0.02), 0.005, BRASS);
    words(it, at(-0.75, 1.15, -0.062), 0.08, "DUSTY", DARK);
    slab(it, at(0.12, 1.1, -0.05), at(0.16, 0.05, 0.04), STEEL);
    bowl(it, at(-1.25, 0.95, -0.16), (0.13, 0.2), BLUE);
}

/// A post with a hose for washing horses.
pub(crate) fn horse_wash_post(it: &mut Solid, color: Color) {
    it.bevelled(at(0.0, 0.03, 0.0), at(2.2, 0.06, 1.9), 0.02, CONCRETE);
    drum(it, at(0.0, 0.055, 0.0), (0.12, 0.01), DARK);
    for x in [-0.95, 0.95] {
        rod(it, at(x, 0.0, 0.75), at(x, 1.3, 0.75), 0.045, color);
        ring(it, at(x * 0.93, 1.15, 0.72), Vec3::Z, 0.05, 0.009, STEEL);
    }
    rod(
        it,
        at(-0.95, 1.25, 0.75),
        at(0.95, 1.25, 0.75),
        0.035,
        color,
    );
    it.pipe(
        &[
            at(0.3, 0.0, 0.85),
            at(0.3, 2.3, 0.85),
            at(0.3, 2.4, 0.7),
            at(0.3, 2.4, -0.2),
        ],
        0.022,
        7,
        STEEL,
    );
    it.pipe(
        &[
            at(0.3, 2.4, -0.2),
            at(0.3, 1.8, -0.22),
            at(0.25, 1.2, -0.1),
            at(0.1, 0.7, 0.1),
            at(0.05, 0.9, 0.3),
        ],
        0.014,
        6,
        GREEN,
    );
    upright(
        it,
        at(-0.6, 0.06, 0.5),
        &[(0.0, 0.12), (0.24, 0.15), (0.25, 0.16), (0.25, 0.13)],
        14,
        BLUE,
    );
}

/// A cart with a fork for the stable.
pub(crate) fn manure_cart(it: &mut Solid, color: Color) {
    it.plate(
        at(0.0, 0.35, 0.0),
        &[(-0.34, 0.0), (0.34, 0.0), (0.44, 0.42), (-0.44, 0.42)],
        0.95,
        (color, color),
    );
    it.block(
        at(0.0, 0.772, 0.0),
        at(0.84, 0.01, 0.9),
        [0.3, 0.22, 0.1, 1.0],
    );
    stone_as(
        it,
        at(0.0, 0.78, 0.0),
        at(0.8, 0.3, 0.85),
        (2, 9, 0.2),
        [0.4, 0.3, 0.13, 1.0],
    );
    for x in [-0.46, 0.46] {
        wheel(it, at(x, 0.27, -0.1), (0.27, 0.07), STEEL);
    }
    rod(it, at(-0.46, 0.27, -0.1), at(0.46, 0.27, -0.1), 0.02, IRON);
    for x in [-0.36, 0.36] {
        rod(it, at(x, 0.0, 0.42), at(x, 0.4, 0.42), 0.02, IRON);
        rod(it, at(x, 0.72, 0.42), at(x, 0.95, 0.85), 0.018, IRON);
    }
    rod(it, at(-0.36, 0.95, 0.85), at(0.36, 0.95, 0.85), 0.02, IRON);
    rod(it, at(0.1, 0.85, -0.1), at(0.3, 1.75, 0.25), 0.014, WOOD);
    settle(it);
}
