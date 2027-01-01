//! Posts, signs and screens along a street.

use super::bits::{
    BLUE, BRASS, CLAY, COCOA, CONCRETE, CREAM, DARK, GREEN, LEAF, ORANGE, PANE, RED, YELLOW, bowl,
    cube, drum, each, gay, label, orb, parasol, ring, rod, settle, slab, turned, turns, upright,
};
use super::{IRON, STEEL, WHITE, at};
use crate::solid::{Color, Solid, shade};
use ow_math::Vec3;

/// A post with hanging flowers.
pub(crate) fn hanging_baskets(it: &mut Solid, color: Color) {
    upright(
        it,
        Vec3::ZERO,
        &[
            (0.0, 0.16),
            (0.1, 0.15),
            (0.16, 0.08),
            (0.5, 0.06),
            (3.0, 0.045),
            (3.04, 0.07),
            (3.13, 0.07),
            (3.2, 0.01),
        ],
        12,
        color,
    );
    for side in [-1.0_f32, 1.0] {
        it.pipe(
            &[
                at(side * 0.02, 2.65, 0.0),
                at(side * 0.2, 2.9, 0.0),
                at(side * 0.42, 2.92, 0.0),
                at(side * 0.55, 2.78, 0.0),
            ],
            0.018,
            7,
            color,
        );
        for (sin, cos, _) in turns(3) {
            rod(
                it,
                at(side * 0.55, 2.78, 0.0),
                at(side * 0.55 + sin * 0.2, 2.35, cos * 0.2),
                0.004,
                IRON,
            );
        }
        upright(
            it,
            at(side * 0.55, 2.14, 0.0),
            &[(0.0, 0.05), (0.08, 0.16), (0.2, 0.22)],
            12,
            COCOA,
        );
        orb(it, at(side * 0.55, 2.37, 0.0), at(0.5, 0.24, 0.5), 9, LEAF);
        for (sin, cos, number) in turns(9) {
            let low = if number % 2 == 0 { 2.44 } else { 2.24 };
            orb(
                it,
                at(side * 0.55 + sin * 0.22, low, cos * 0.22),
                cube(0.13),
                6,
                if number % 3 == 0 {
                    WHITE
                } else {
                    [0.6, 0.06, 0.25, 1.0]
                },
            );
        }
    }
    settle(it);
}

/// A post with banners.
pub(crate) fn banner_post(it: &mut Solid, color: Color) {
    upright(
        it,
        Vec3::ZERO,
        &[
            (0.0, 0.16),
            (0.12, 0.15),
            (0.16, 0.07),
            (4.2, 0.05),
            (4.26, 0.08),
            (4.36, 0.02),
        ],
        12,
        IRON,
    );
    for side in [-1.0_f32, 1.0] {
        for y in [2.6, 4.0] {
            rod(it, at(0.0, y, 0.0), at(side * 0.72, y, 0.0), 0.015, IRON);
        }
        let tone = if side < 0.0 {
            color
        } else {
            [0.75, 0.3, 0.08, 1.0]
        };
        it.block(at(side * 0.39, 3.3, 0.0), at(0.58, 1.4, 0.014), tone);
        for (y, high) in [(2.9, 0.1), (3.05, 0.06)] {
            it.block(at(side * 0.39, y, 0.0), at(0.582, high, 0.018), WHITE);
        }
        it.turned(
            (at(side * 0.39, 3.55, 0.016), -Vec3::Z),
            &[(0.0, 0.17), (0.032, 0.17)],
            16,
            YELLOW,
        );
    }
    settle(it);
}

/// Posts with chains between them.
pub(crate) fn chained_posts(it: &mut Solid, color: Color) {
    for x in [-1.3, 0.0, 1.3] {
        upright(
            it,
            at(x, 0.0, 0.0),
            &[
                (0.0, 0.11),
                (0.08, 0.1),
                (0.12, 0.06),
                (0.72, 0.05),
                (0.76, 0.07),
                (0.8, 0.07),
                (0.82, 0.04),
            ],
            12,
            color,
        );
        orb(it, at(x, 0.88, 0.0), cube(0.15), 10, color);
    }
    for from in [-1.3_f32, 0.0] {
        for step in 0..14_u8 {
            let share = (f32::from(step) + 0.5) / 14.0;
            let sag = 4.0 * share * (1.0 - share);
            orb(
                it,
                at(from + 0.06 + 1.18 * share, 0.72 - 0.26 * sag, 0.0),
                if step % 2 == 0 {
                    at(0.1, 0.05, 0.018)
                } else {
                    at(0.1, 0.018, 0.05)
                },
                5,
                STEEL,
            );
        }
    }
    settle(it);
}

/// A post that fills water bottles.
pub(crate) fn water_refill_post(it: &mut Solid, color: Color) {
    it.bevelled(at(0.0, 0.65, 0.0), at(0.38, 1.3, 0.28), 0.04, color);
    slab(it, at(0.0, 0.95, -0.13), at(0.26, 0.38, 0.05), DARK);
    rod(it, at(0.0, 1.13, -0.15), at(0.0, 1.06, -0.15), 0.014, STEEL);
    slab(it, at(0.0, 0.77, -0.16), at(0.26, 0.03, 0.1), STEEL);
    label(it, (0.0, 0.42), -0.143, (0.2, 0.3), WHITE);
    it.turned(
        (at(0.0, 0.3, -0.146), Vec3::Y),
        &[(0.0, 0.05), (0.13, 0.05), (0.17, 0.02), (0.2, 0.02)],
        8,
        BLUE,
    );
    bowl(it, at(0.33, 0.68, 0.0), (0.17, 0.12), STEEL);
    rod(it, at(0.15, 0.7, 0.0), at(0.33, 0.7, 0.0), 0.03, STEEL);
    it.pipe(
        &[
            at(0.44, 0.78, 0.05),
            at(0.44, 0.88, 0.05),
            at(0.38, 0.9, 0.02),
        ],
        0.011,
        6,
        STEEL,
    );
    settle(it);
}

/// Three bins for sorting.
pub(crate) fn sorting_bins(it: &mut Solid, color: Color) {
    for (x, _, number) in each(3, 1) {
        let tone = [BLUE, GREEN, [0.3, 0.3, 0.3, 1.0]][usize::from(number)];
        it.bevelled(at(x * 0.5, 0.5, 0.0), at(0.47, 1.0, 0.5), 0.03, color);
        it.bevelled(at(x * 0.5, 1.04, 0.0), at(0.49, 0.1, 0.53), 0.03, tone);
        label(it, (x * 0.5, 0.45), -0.253, (0.26, 0.26), tone);
        match number {
            0 => slab(it, at(x * 0.5, 0.84, -0.25), at(0.32, 0.05, 0.015), DARK),
            1 => it.turned(
                (at(x * 0.5, 0.84, -0.235), -Vec3::Z),
                &[(0.0, 0.08), (0.022, 0.08)],
                14,
                DARK,
            ),
            _ => slab(it, at(x * 0.5, 0.84, -0.25), at(0.32, 0.15, 0.015), DARK),
        }
    }
    settle(it);
}

/// A post for cigarette ends.
pub(crate) fn ash_post(it: &mut Solid, color: Color) {
    drum(it, Vec3::ZERO, (0.17, 0.04), IRON);
    drum(it, at(0.0, 0.04, 0.0), (0.055, 0.95), color);
    upright(
        it,
        at(0.0, 0.98, 0.0),
        &[(0.0, 0.055), (0.03, 0.1), (0.2, 0.1), (0.24, 0.03)],
        14,
        color,
    );
    for (sin, cos, _) in turns(6) {
        orb(it, at(sin * 0.1, 1.1, cos * 0.1), cube(0.03), 6, DARK);
    }
    label(it, (0.0, 0.7), -0.058, (0.06, 0.12), RED);
    settle(it);
}

/// An arch that sprays cool mist.
pub(crate) fn mist_arch(it: &mut Solid, color: Color) {
    let path: [Vec3; 9] = std::array::from_fn(|step| {
        let (sin, cos) = (step as f32 * std::f32::consts::PI / 8.0).sin_cos();
        at(-cos * 1.1, 1.5 + sin * 1.0, 0.0)
    });
    it.pipe(&path, 0.05, 10, color);
    for side in [-1.0_f32, 1.0] {
        rod(
            it,
            at(side * 1.1, 0.0, 0.0),
            at(side * 1.1, 1.55, 0.0),
            0.05,
            color,
        );
        it.bevelled(at(side * 1.1, 0.03, 0.0), at(0.4, 0.06, 0.6), 0.015, IRON);
        drum(it, at(side * 1.1, 0.95, 0.0), (0.075, 0.1), RED);
    }
    for step in 1..8_u8 {
        let (sin, cos) = (f32::from(step) * std::f32::consts::PI / 8.0).sin_cos();
        rod(
            it,
            at(-cos * 1.06, 1.5 + sin * 0.96, 0.0),
            at(-cos * 0.98, 1.5 + sin * 0.88, 0.0),
            0.014,
            BRASS,
        );
        orb(
            it,
            at(-cos * 0.9, 1.5 + sin * 0.8, 0.0),
            at(0.09, 0.09, 0.09),
            6,
            PANE,
        );
    }
    settle(it);
}

/// A mirror on a post at a corner.
pub(crate) fn corner_mirror(it: &mut Solid, color: Color) {
    drum(it, Vec3::ZERO, (0.12, 0.03), IRON);
    rod(it, at(0.0, 0.0, 0.0), at(0.0, 2.6, 0.0), 0.035, STEEL);
    let face = at(0.0, -0.12, -0.99);
    it.turned(
        (at(0.0, 2.35, -0.04), face),
        &[
            (0.0, 0.1),
            (0.05, 0.36),
            (0.1, 0.4),
            (0.13, 0.39),
            (0.13, 0.35),
        ],
        20,
        color,
    );
    it.turned(
        (at(0.0, 2.35, -0.04) + face * 0.1, face),
        &[(0.0, 0.35), (0.02, 0.35), (0.05, 0.24), (0.065, 0.1)],
        20,
        PANE,
    );
    settle(it);
}

/// A sign that shows how fast you go.
pub(crate) fn speed_display(it: &mut Solid, color: Color) {
    drum(it, Vec3::ZERO, (0.12, 0.03), IRON);
    rod(it, at(0.0, 0.0, 0.05), at(0.0, 3.2, 0.05), 0.04, STEEL);
    it.bevelled(at(0.0, 2.35, 0.0), at(0.75, 1.0, 0.07), 0.02, color);
    label(it, (0.0, 2.68), -0.038, (0.6, 0.06), DARK);
    label(it, (0.0, 2.58), -0.038, (0.45, 0.06), DARK);
    slab(it, at(0.0, 2.18, -0.035), at(0.62, 0.48, 0.03), DARK);
    for x in [-0.14, 0.14] {
        for (dx, dy, wide, high) in [
            (0.0, 0.16, 0.13, 0.03),
            (0.0, 0.0, 0.13, 0.03),
            (0.0, -0.16, 0.13, 0.03),
            (if x < 0.0 { 0.075 } else { -0.075 }, 0.08, 0.03, 0.12),
            (-0.075, -0.08, 0.03, 0.12),
        ] {
            slab(
                it,
                at(x + dx, 2.18 + dy, -0.053),
                at(wide, high, 0.01),
                ORANGE,
            );
        }
    }
    slab(it, at(0.0, 3.1, 0.05), at(0.5, 0.02, 0.35), DARK);
    settle(it);
}

/// A button for crossing the street.
pub(crate) fn crossing_button(it: &mut Solid, color: Color) {
    drum(it, Vec3::ZERO, (0.1, 0.04), IRON);
    drum(it, at(0.0, 0.03, 0.0), (0.05, 1.3), STEEL);
    orb(it, at(0.0, 1.34, 0.0), at(0.11, 0.08, 0.11), 10, STEEL);
    it.bevelled(at(0.0, 1.05, -0.07), at(0.14, 0.34, 0.07), 0.015, color);
    label(it, (0.0, 1.14), -0.107, (0.1, 0.11), WHITE);
    orb(it, at(0.0, 1.16, -0.11), at(0.03, 0.06, 0.01), 6, DARK);
    it.turned(
        (at(0.0, 0.98, -0.1), -Vec3::Z),
        &[(0.0, 0.045), (0.03, 0.04)],
        14,
        STEEL,
    );
    settle(it);
}

/// A stand for parking cars for guests.
pub(crate) fn valet_stand(it: &mut Solid, color: Color) {
    it.bevelled(at(0.0, 0.5, 0.0), at(0.62, 1.0, 0.45), 0.02, color);
    slab(it, at(0.0, 0.04, 0.0), at(0.68, 0.08, 0.5), BRASS);
    turned(it, at(0.0, 1.05, 0.0), (Vec3::X, 0.2), |it| {
        slab(it, Vec3::ZERO, at(0.7, 0.05, 0.5), color)
    });
    label(it, (0.0, 0.6), -0.228, (0.44, 0.5), CREAM);
    for (x, y, number) in each(4, 3) {
        rod(
            it,
            at(x * 0.1, 0.6 + y * 0.15, -0.23),
            at(x * 0.1, 0.6 + y * 0.15, -0.25),
            0.006,
            BRASS,
        );
        if number % 3 != 1 {
            slab(
                it,
                at(x * 0.1, 0.56 + y * 0.15, -0.248),
                at(0.035, 0.07, 0.01),
                DARK,
            );
        }
    }
    rod(it, at(0.0, 1.05, 0.2), at(0.0, 2.2, 0.2), 0.022, BRASS);
    parasol(
        it,
        at(0.0, 2.3, 0.2),
        (1.0, 0.35),
        ([0.4, 0.03, 0.05, 1.0], [0.4, 0.03, 0.05, 1.0]),
    );
    settle(it);
}

/// A stand where guests are greeted.
pub(crate) fn hosts_stand(it: &mut Solid, color: Color) {
    it.bevelled(at(0.0, 0.03, 0.0), at(0.55, 0.06, 0.45), 0.015, color);
    slab(it, at(0.0, 0.55, 0.05), at(0.4, 1.0, 0.25), color);
    turned(it, at(0.0, 1.1, 0.0), (Vec3::X, -0.35), |it| {
        slab(it, Vec3::ZERO, at(0.62, 0.05, 0.46), color);
        slab(it, at(-0.12, 0.035, 0.0), at(0.24, 0.02, 0.32), CREAM);
        slab(it, at(0.15, 0.035, 0.02), at(0.2, 0.03, 0.28), RED);
    });
    rod(
        it,
        at(0.27, 1.15, -0.12),
        at(0.27, 1.45, -0.05),
        0.008,
        BRASS,
    );
    it.turned(
        (at(0.27, 1.38, -0.05), Vec3::Y),
        &[(0.0, 0.08), (0.1, 0.03)],
        10,
        BRASS,
    );
    label(it, (0.0, 0.7), -0.078, (0.26, 0.26), CREAM);
    settle(it);
}

/// A case with the menu outside.
pub(crate) fn menu_case(it: &mut Solid, color: Color) {
    drum(it, Vec3::ZERO, (0.2, 0.04), color);
    rod(it, at(0.0, 0.0, 0.0), at(0.0, 1.2, 0.0), 0.025, color);
    turned(it, at(0.0, 1.32, 0.0), (Vec3::X, -0.25), |it| {
        it.bevelled(Vec3::ZERO, at(0.52, 0.62, 0.06), 0.015, color);
        for x in [-0.115, 0.115] {
            slab(it, at(x, 0.0, -0.03), at(0.21, 0.52, 0.012), CREAM);
            for line in 0..5_u8 {
                slab(
                    it,
                    at(x, 0.18 - 0.09 * f32::from(line), -0.037),
                    at(if line == 0 { 0.1 } else { 0.16 }, 0.018, 0.004),
                    COCOA,
                );
            }
        }
    });
    settle(it);
}

/// A rail with flowers round a patio.
pub(crate) fn patio_rail(it: &mut Solid, color: Color) {
    for x in [-0.95, 0.95] {
        drum(it, at(x, 0.0, 0.0), (0.14, 0.03), color);
        rod(it, at(x, 0.0, 0.0), at(x, 1.0, 0.0), 0.022, color);
        orb(it, at(x, 1.02, 0.0), cube(0.07), 8, BRASS);
    }
    for y in [0.15, 0.85] {
        rod(it, at(-0.95, y, 0.0), at(0.95, y, 0.0), 0.014, color);
    }
    for (x, _, _) in each(12, 1) {
        rod(
            it,
            at(x * 0.145, 0.15, 0.0),
            at(x * 0.145, 0.85, 0.0),
            0.008,
            color,
        );
    }
    slab(it, at(0.0, 0.8, -0.12), at(1.5, 0.18, 0.2), CLAY);
    for (x, _, number) in each(8, 1) {
        orb(it, at(x * 0.18, 0.94, -0.12), at(0.22, 0.2, 0.24), 7, LEAF);
        orb(it, at(x * 0.18, 1.03, -0.15), cube(0.09), 6, gay(number));
        orb(
            it,
            at(x * 0.18 + 0.06, 0.95, -0.22),
            cube(0.08),
            6,
            gay(number + 1),
        );
    }
    settle(it);
}

/// A sign where cabs wait.
pub(crate) fn cab_rank_sign(it: &mut Solid, color: Color) {
    drum(it, Vec3::ZERO, (0.14, 0.04), IRON);
    rod(it, at(0.0, 0.0, 0.03), at(0.0, 2.75, 0.03), 0.035, IRON);
    it.bevelled(at(0.0, 2.35, 0.0), at(0.62, 0.7, 0.06), 0.02, color);
    for (x, y, number) in each(6, 2) {
        if number % 2 == u8::from(number >= 6) {
            slab(
                it,
                at(x * 0.1, 2.12 + y * 0.07, -0.032),
                at(0.098, 0.068, 0.01),
                DARK,
            );
        }
    }
    slab(it, at(0.0, 2.4, -0.033), at(0.42, 0.11, 0.012), DARK);
    slab(it, at(0.0, 2.49, -0.033), at(0.24, 0.1, 0.012), DARK);
    for x in [-0.12, 0.12] {
        orb(it, at(x, 2.34, -0.036), at(0.1, 0.1, 0.012), 10, DARK);
    }
    slab(it, at(0.0, 2.58, -0.033), at(0.1, 0.05, 0.012), WHITE);
    settle(it);
}

/// A pillar that shows the way.
pub(crate) fn way_pillar(it: &mut Solid, color: Color) {
    slab(it, at(0.0, 0.05, 0.0), at(0.7, 0.1, 0.35), CONCRETE);
    it.bevelled(at(0.0, 1.2, 0.0), at(0.58, 2.3, 0.16), 0.02, color);
    slab(it, at(0.0, 2.2, -0.075), at(0.581, 0.3, 0.03), ORANGE);
    slab(it, at(0.0, 1.08, -0.08), at(0.48, 0.62, 0.012), CREAM);
    for (x, y, wide, high, tone) in [
        (0.0, 1.2, 0.48, 0.025, WHITE),
        (-0.08, 1.08, 0.025, 0.62, WHITE),
        (0.1, 1.02, 0.025, 0.5, WHITE),
        (0.02, 0.92, 0.4, 0.025, WHITE),
        (-0.17, 1.3, 0.1, 0.1, GREEN),
        (-0.17, 0.85, 0.11, 0.12, BLUE),
    ] {
        slab(
            it,
            at(x, y, -0.088),
            at(wide, high, 0.006),
            shade(tone, 0.8),
        );
    }
    orb(it, at(0.1, 1.12, -0.092), at(0.05, 0.05, 0.01), 8, RED);
    for (row, y) in [(0_u8, 1.95_f32), (1, 1.8), (2, 1.65), (3, 1.5)] {
        slab(
            it,
            at(0.05, y, -0.083),
            at(0.26 - 0.03 * f32::from(row % 2), 0.035, 0.008),
            WHITE,
        );
        it.plate(
            at(-0.19, y, -0.084),
            &[(-0.045, 0.0), (0.02, -0.045), (0.02, 0.045)],
            0.008,
            (WHITE, WHITE),
        );
    }
    settle(it);
}

/// A tall sign at a stop.
pub(crate) fn tram_totem(it: &mut Solid, color: Color) {
    slab(it, at(0.0, 0.05, 0.0), at(0.5, 0.1, 0.4), CONCRETE);
    for side in [-1.0_f32, 1.0] {
        rod(
            it,
            at(side * 0.16, 0.05, 0.0),
            at(side * 0.16, 3.0, 0.0),
            0.03,
            STEEL,
        );
    }
    it.bevelled(at(0.0, 2.75, 0.0), at(0.56, 0.5, 0.14), 0.03, color);
    it.turned(
        (at(0.0, 2.75, -0.065), -Vec3::Z),
        &[(0.0, 0.17), (0.015, 0.17)],
        18,
        WHITE,
    );
    slab(it, at(0.0, 2.76, -0.085), at(0.18, 0.13, 0.012), color);
    for x in [-0.05, 0.05] {
        orb(it, at(x, 2.68, -0.088), at(0.04, 0.04, 0.012), 6, color);
    }
    slab(it, at(0.0, 2.28, 0.0), at(0.5, 0.24, 0.1), DARK);
    for y in [2.33, 2.23] {
        slab(it, at(-0.05, y, -0.052), at(0.3, 0.035, 0.008), ORANGE);
    }
    slab(it, at(0.0, 1.35, 0.0), at(0.36, 0.7, 0.05), CREAM);
    for line in 0..6_u8 {
        slab(
            it,
            at(0.0, 1.6 - 0.1 * f32::from(line), -0.027),
            at(0.28, 0.02, 0.005),
            BLUE,
        );
    }
    settle(it);
}

/// A guard round the trunk of a tree.
pub(crate) fn trunk_guard(it: &mut Solid, color: Color) {
    for (sin, cos, _) in turns(14) {
        it.pipe(
            &[
                at(sin * 0.28, 0.0, cos * 0.28),
                at(sin * 0.25, 0.9, cos * 0.25),
                at(sin * 0.27, 1.35, cos * 0.27),
                at(sin * 0.36, 1.55, cos * 0.36),
            ],
            0.009,
            5,
            color,
        );
    }
    for (y, radius) in [(0.12, 0.28), (0.9, 0.25), (1.35, 0.27)] {
        ring(it, at(0.0, y, 0.0), Vec3::Y, radius, 0.012, color);
    }
    settle(it);
}
