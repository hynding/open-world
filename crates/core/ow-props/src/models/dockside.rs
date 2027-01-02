//! What stands and lies on a dock.

use super::bits::{
    BASIN, BLUE, BRASS, COCOA, CONCRETE, CREAM, DARK, GREEN, ORANGE, RED, SPRAY, YELLOW, cube,
    cushion, drum, each, label, orb, patch, posts, ring, rod, settle, slab, spoked, turned, turns,
    two_sided, upright,
};
use super::{IRON, STEEL, WHITE, WOOD, at};
use crate::solid::{Color, Solid, round, shade};
use ow_math::Vec3;
use std::f32::consts::TAU;

/// A ladder for swimmers on a dock.
pub(crate) fn dock_ladder(it: &mut Solid, color: Color) {
    for side in [-1.0_f32, 1.0] {
        it.pipe(
            &[
                at(side * 0.22, 0.0, 0.3),
                at(side * 0.22, 0.75, 0.28),
                at(side * 0.22, 0.92, 0.12),
                at(side * 0.22, 0.92, -0.08),
                at(side * 0.22, 0.75, -0.22),
                at(side * 0.22, -0.9, -0.25),
            ],
            0.022,
            8,
            color,
        );
        drum(it, at(side * 0.22, -0.01, 0.3), (0.06, 0.02), IRON);
    }
    for (_, y, _) in each(1, 4) {
        slab(
            it,
            at(0.0, -0.42 + y * 0.27, -0.24),
            at(0.44, 0.03, 0.09),
            color,
        );
    }
    settle(it);
}

/// Steps to climb aboard.
pub(crate) fn dock_steps(it: &mut Solid, color: Color) {
    for (step, high) in [(0.0_f32, 0.22_f32), (1.0, 0.44), (2.0, 0.66)] {
        slab(
            it,
            at(0.0, high * 0.5, -0.28 + step * 0.28),
            at(0.62, high, 0.28),
            color,
        );
        patch(
            it,
            (0.0, -0.28 + step * 0.28),
            high + 0.002,
            (0.52, 0.2),
            IRON,
        );
    }
    rod(it, at(0.33, 0.1, -0.2), at(0.33, 1.1, -0.2), 0.018, STEEL);
    rod(it, at(0.33, 0.1, 0.3), at(0.33, 1.5, 0.3), 0.018, STEEL);
    rod(it, at(0.33, 1.1, -0.22), at(0.33, 1.52, 0.32), 0.02, STEEL);
    settle(it);
}

/// A cart to take things to a boat.
pub(crate) fn dock_cart(it: &mut Solid, color: Color) {
    for side in [-1.0_f32, 1.0] {
        slab(it, at(side * 0.33, 0.55, 0.0), at(0.03, 0.42, 1.05), color);
        spoked(it, at(side * 0.42, 0.29, -0.05), Vec3::X, 0.29, STEEL);
        it.pipe(
            &[
                at(side * 0.3, 0.45, 0.5),
                at(side * 0.3, 0.85, 0.95),
                at(0.0, 0.88, 0.98),
            ],
            0.016,
            7,
            STEEL,
        );
        rod(
            it,
            at(side * 0.28, 0.35, 0.42),
            at(side * 0.28, 0.0, 0.5),
            0.018,
            STEEL,
        );
    }
    slab(it, at(0.0, 0.35, 0.0), at(0.66, 0.03, 1.05), color);
    for z in [-0.52, 0.52] {
        slab(it, at(0.0, 0.55, z), at(0.66, 0.42, 0.03), color);
    }
    rod(
        it,
        at(-0.44, 0.29, -0.05),
        at(0.44, 0.29, -0.05),
        0.018,
        IRON,
    );
    cushion(it, at(-0.08, 0.56, -0.25), at(0.42, 0.38, 0.38), YELLOW);
    slab(it, at(0.05, 0.52, 0.25), at(0.44, 0.3, 0.34), WHITE);
    slab(it, at(0.05, 0.69, 0.25), at(0.46, 0.05, 0.36), BLUE);
    settle(it);
}

/// A rope coiled flat.
pub(crate) fn rope_mat(it: &mut Solid, color: Color) {
    let path: Vec<Vec3> = (0..78_u8)
        .map(|step| {
            let share = f32::from(step) / 77.0;
            let (sin, cos) = (share * TAU * 5.0).sin_cos();
            let out = 0.05 + share * 0.36;
            at(sin * out, 0.02, cos * out)
        })
        .collect();
    it.pipe(&path, 0.021, 6, color);
    it.pipe(
        &[
            at(0.0, 0.02, 0.41),
            at(0.2, 0.02, 0.45),
            at(0.42, 0.02, 0.38),
            at(0.6, 0.02, 0.44),
        ],
        0.021,
        6,
        color,
    );
    settle(it);
}

/// A rack of boat fenders.
pub(crate) fn boat_fenders(it: &mut Solid, color: Color) {
    for x in [-0.62, 0.62] {
        rod(it, at(x, 0.0, 0.0), at(x, 0.95, 0.0), 0.022, STEEL);
        rod(it, at(x, 0.02, -0.22), at(x, 0.02, 0.22), 0.022, STEEL);
    }
    rod(it, at(-0.62, 0.95, 0.0), at(0.62, 0.95, 0.0), 0.022, STEEL);
    for (x, _, number) in each(4, 1) {
        let x = x * 0.29;
        let tone = if number % 2 == 0 { color } else { WHITE };
        rod(it, at(x, 0.8, 0.0), at(x, 0.95, 0.0), 0.008, CREAM);
        upright(
            it,
            at(x, 0.1, 0.0),
            &[
                (0.0, 0.04),
                (0.05, 0.1),
                (0.1, 0.12),
                (0.58, 0.12),
                (0.64, 0.1),
                (0.7, 0.03),
            ],
            14,
            tone,
        );
    }
    settle(it);
}

/// A table to clean fish on.
pub(crate) fn fish_cleaning_table(it: &mut Solid, color: Color) {
    posts(it, (0.72, 0.28), 0.86, 0.06, WOOD);
    slab(it, at(0.0, 0.88, 0.0), at(1.6, 0.05, 0.72), color);
    slab(it, at(0.0, 1.0, 0.34), at(1.6, 0.22, 0.03), color);
    slab(it, at(-0.15, 0.92, -0.05), at(0.8, 0.03, 0.4), WHITE);
    slab(it, at(0.52, 0.912, 0.0), at(0.4, 0.012, 0.45), DARK);
    it.pipe(
        &[
            at(0.52, 0.9, 0.3),
            at(0.52, 1.3, 0.3),
            at(0.52, 1.36, 0.18),
            at(0.52, 1.26, 0.06),
        ],
        0.016,
        7,
        STEEL,
    );
    for (x, turn) in [(-0.3, 0.2), (0.0, -0.15)] {
        turned(it, at(x, 0.965, -0.05), (Vec3::Y, turn), |it| {
            orb(
                it,
                Vec3::ZERO,
                at(0.11, 0.06, 0.36),
                10,
                [0.42, 0.48, 0.52, 1.0],
            );
            it.plate(
                at(0.0, 0.0, 0.21),
                &[(0.0, 0.0), (0.06, 0.03), (-0.06, 0.03)],
                0.01,
                (STEEL, STEEL),
            );
            two_sided(
                it,
                &[
                    at(0.0, 0.0, 0.15),
                    at(-0.07, 0.0, 0.26),
                    at(0.07, 0.0, 0.26),
                ],
                [0.3, 0.36, 0.4, 1.0],
            );
        });
    }
    slab(it, at(-0.62, 0.925, -0.1), at(0.03, 0.02, 0.16), COCOA);
    slab(it, at(-0.62, 0.925, -0.25), at(0.025, 0.006, 0.18), STEEL);
    slab(it, at(0.0, 0.3, 0.0), at(1.4, 0.03, 0.5), WOOD);
    upright(
        it,
        at(0.45, 0.32, 0.0),
        &[(0.0, 0.13), (0.3, 0.16)],
        12,
        BLUE,
    );
    settle(it);
}

/// A life ring on a post.
pub(crate) fn life_ring_post(it: &mut Solid, color: Color) {
    slab(it, at(0.0, 0.85, 0.05), at(0.1, 1.7, 0.08), WHITE);
    slab(it, at(0.0, 1.25, 0.0), at(0.72, 0.84, 0.04), WHITE);
    slab(it, at(0.0, 1.75, -0.02), at(0.8, 0.05, 0.28), color);
    it.hoop(
        &round(at(0.0, 1.25, -0.08), Vec3::Z, (0.25, 0.25), 24),
        0.06,
        9,
        color,
    );
    for (sin, cos, _) in turns(4) {
        let (x, y) = ((sin + cos) * 0.177, (cos - sin) * 0.177);
        orb(it, at(x, 1.25 + y, -0.08), at(0.14, 0.14, 0.13), 8, WHITE);
    }
    it.hoop(
        &round(at(0.0, 1.25, -0.03), Vec3::Z, (0.33, 0.33), 20),
        0.008,
        5,
        CREAM,
    );
    label(it, (0.0, 0.72), 0.008, (0.3, 0.16), YELLOW);
    settle(it);
}

/// A water tap with a hose.
pub(crate) fn water_hose_post(it: &mut Solid, color: Color) {
    slab(it, at(0.0, 0.5, 0.0), at(0.16, 1.0, 0.16), color);
    slab(it, at(0.0, 1.02, 0.0), at(0.2, 0.05, 0.2), WHITE);
    for level in 0..5_u8 {
        it.hoop(
            &round(
                at(0.0, 0.62, -0.1 - 0.028 * f32::from(level)),
                Vec3::Z,
                (0.19, 0.19),
                18,
            ),
            0.015,
            6,
            GREEN,
        );
    }
    rod(it, at(0.0, 0.8, -0.05), at(0.0, 0.8, -0.26), 0.02, STEEL);
    it.pipe(
        &[
            at(0.19, 0.62, -0.2),
            at(0.2, 0.25, -0.2),
            at(0.3, 0.05, -0.25),
            at(0.5, 0.02, -0.2),
        ],
        0.015,
        6,
        GREEN,
    );
    rod(it, at(0.0, 0.9, -0.08), at(0.0, 0.9, -0.2), 0.018, BRASS);
    rod(it, at(0.0, 0.9, -0.18), at(0.0, 0.82, -0.2), 0.016, BRASS);
    ring(it, at(0.0, 0.96, -0.12), Vec3::Y, 0.04, 0.007, RED);
    settle(it);
}

/// A fuel pump for boats.
pub(crate) fn fuel_dock_pump(it: &mut Solid, color: Color) {
    slab(it, at(0.0, 0.05, 0.0), at(0.85, 0.1, 0.6), CONCRETE);
    slab(it, at(0.0, 0.75, 0.0), at(0.62, 1.3, 0.42), WHITE);
    slab(it, at(0.0, 1.5, 0.0), at(0.68, 0.24, 0.46), color);
    label(it, (0.0, 1.16), -0.212, (0.46, 0.24), DARK);
    for y in [1.12, 1.2] {
        label(it, (0.0, y), -0.215, (0.3, 0.05), YELLOW);
    }
    label(it, (0.0, 0.6), -0.212, (0.46, 0.5), color);
    for side in [-1.0_f32, 1.0] {
        slab(it, at(side * 0.34, 1.0, -0.04), at(0.08, 0.28, 0.12), IRON);
        rod(
            it,
            at(side * 0.4, 0.95, -0.02),
            at(side * 0.4, 1.12, -0.16),
            0.018,
            STEEL,
        );
        it.pipe(
            &[
                at(side * 0.4, 0.95, -0.02),
                at(side * 0.46, 0.5, 0.0),
                at(side * 0.48, 0.34, 0.03),
                at(side * 0.48, 0.28, 0.09),
                at(side * 0.47, 0.34, 0.15),
                at(side * 0.44, 0.5, 0.17),
                at(side * 0.33, 0.9, 0.17),
            ],
            0.016,
            6,
            IRON,
        );
    }
    settle(it);
}

/// A tank of live bait.
pub(crate) fn bait_tank(it: &mut Solid, color: Color) {
    upright(
        it,
        Vec3::ZERO,
        &[
            (0.0, 0.5),
            (0.05, 0.52),
            (0.72, 0.56),
            (0.78, 0.6),
            (0.78, 0.53),
            (0.6, 0.5),
        ],
        20,
        color,
    );
    drum(it, at(0.0, 0.6, 0.0), (0.51, 0.07), BASIN);
    for (sin, cos, number) in turns(7) {
        let out = 0.18 + 0.05 * f32::from(number % 3);
        turned(
            it,
            at(sin * out, 0.675, cos * out),
            (Vec3::Y, f32::from(number)),
            |it| orb(it, Vec3::ZERO, at(0.035, 0.02, 0.13), 6, STEEL),
        );
    }
    it.pipe(
        &[
            at(0.62, 0.0, 0.0),
            at(0.62, 0.9, 0.0),
            at(0.52, 1.0, 0.0),
            at(0.34, 0.92, 0.0),
        ],
        0.03,
        8,
        WHITE,
    );
    it.turned(
        (at(0.34, 0.92, 0.0), at(-0.25, -1.0, 0.0)),
        &[(0.0, 0.02), (0.22, 0.05)],
        7,
        SPRAY,
    );
    rod(it, at(-0.5, 0.55, -0.2), at(-0.15, 1.25, -0.4), 0.014, WOOD);
    ring(
        it,
        at(-0.55, 0.47, -0.17),
        at(0.5, 1.0, -0.3),
        0.1,
        0.01,
        IRON,
    );
    settle(it);
}

/// A scale to weigh a catch.
pub(crate) fn fish_scale(it: &mut Solid, color: Color) {
    for side in [-1.0_f32, 1.0] {
        rod(
            it,
            at(side * 0.7, 0.0, 0.0),
            at(side * 0.62, 2.3, 0.0),
            0.045,
            WOOD,
        );
        rod(
            it,
            at(side * 0.7, 0.03, -0.45),
            at(side * 0.7, 0.03, 0.45),
            0.04,
            WOOD,
        );
        rod(
            it,
            at(side * 0.7, 0.05, -0.42),
            at(side * 0.66, 0.9, 0.0),
            0.025,
            WOOD,
        );
    }
    rod(it, at(-0.75, 2.3, 0.0), at(0.75, 2.3, 0.0), 0.05, WOOD);
    rod(it, at(0.0, 2.25, 0.0), at(0.0, 2.05, 0.0), 0.012, IRON);
    it.turned(
        (at(0.0, 1.88, 0.04), -Vec3::Z),
        &[(0.0, 0.17), (0.08, 0.17)],
        20,
        color,
    );
    it.turned(
        (at(0.0, 1.88, -0.041), -Vec3::Z),
        &[(0.0, 0.14), (0.003, 0.14)],
        20,
        WHITE,
    );
    turned(it, at(0.0, 1.88, -0.05), (Vec3::Z, 0.7), |it| {
        slab(it, at(0.0, 0.05, 0.0), at(0.012, 0.12, 0.004), RED)
    });
    rod(it, at(0.0, 1.72, 0.0), at(0.0, 1.55, 0.0), 0.01, IRON);
    it.turned(
        (at(0.0, 1.56, 0.0), -Vec3::Y),
        &[
            (0.0, 0.02),
            (0.1, 0.12),
            (0.4, 0.17),
            (0.75, 0.1),
            (0.95, 0.035),
        ],
        14,
        [0.16, 0.26, 0.36, 1.0],
    );
    it.plate(
        at(0.0, 0.5, 0.0),
        &[(0.0, 0.12), (0.24, -0.14), (0.0, -0.06), (-0.24, -0.14)],
        0.02,
        ([0.1, 0.18, 0.26, 1.0], DARK),
    );
    it.plate(
        at(0.17, 1.14, 0.0),
        &[(0.0, 0.1), (0.0, -0.1), (0.16, -0.12)],
        0.02,
        (YELLOW, YELLOW),
    );
    settle(it);
}

/// A gate to a dock.
pub(crate) fn gangway_gate(it: &mut Solid, color: Color) {
    for side in [-1.0_f32, 1.0] {
        slab(it, at(side * 0.95, 1.15, 0.0), at(0.1, 2.3, 0.1), color);
        for (x, _, _) in each(3, 1) {
            rod(
                it,
                at(side * 0.74 + x * 0.1, 0.12, 0.0),
                at(side * 0.74 + x * 0.1, 2.0, 0.0),
                0.011,
                color,
            );
        }
    }
    slab(it, at(0.0, 2.3, 0.0), at(2.0, 0.1, 0.12), color);
    slab(it, at(0.0, 2.55, 0.0), at(1.5, 0.36, 0.04), BLUE);
    label(it, (0.0, 2.55), -0.023, (1.2, 0.14), WHITE);
    for x in [-0.56, 0.56] {
        rod(it, at(x, 0.1, 0.0), at(x, 2.0, 0.0), 0.022, color);
    }
    for y in [0.1, 1.05, 2.0] {
        rod(it, at(-0.9, y, 0.0), at(0.9, y, 0.0), 0.02, color);
    }
    for (x, _, _) in each(9, 1) {
        rod(
            it,
            at(x * 0.12, 0.1, 0.0),
            at(x * 0.12, 2.0, 0.0),
            0.011,
            color,
        );
    }
    slab(it, at(0.47, 1.1, 0.0), at(0.16, 0.24, 0.1), IRON);
    label(it, (0.47, 1.14), -0.053, (0.09, 0.1), STEEL);
    settle(it);
}

/// A pile with a pelican.
pub(crate) fn mooring_pile(it: &mut Solid, color: Color) {
    upright(
        it,
        Vec3::ZERO,
        &[(0.0, 0.19), (0.4, 0.18), (1.85, 0.165), (1.9, 0.14)],
        14,
        color,
    );
    for y in [0.9, 0.96, 1.02] {
        ring(it, at(0.0, y, 0.0), Vec3::Y, 0.185, 0.022, CREAM);
    }
    drum(it, at(0.0, 0.0, 0.0), (0.2, 0.35), shade(color, 0.5));
    let tone = [0.3, 0.26, 0.22, 1.0];
    orb(it, at(0.0, 2.16, 0.05), at(0.3, 0.34, 0.52), 12, tone);
    for side in [-1.0_f32, 1.0] {
        orb(
            it,
            at(side * 0.13, 2.17, 0.12),
            at(0.1, 0.28, 0.52),
            9,
            shade(tone, 0.7),
        );
        rod(
            it,
            at(side * 0.06, 1.9, 0.0),
            at(side * 0.06, 2.03, 0.02),
            0.014,
            DARK,
        );
        orb(it, at(side * 0.045, 2.63, -0.17), cube(0.022), 6, DARK);
    }
    it.pipe(
        &[
            at(0.0, 2.24, -0.15),
            at(0.0, 2.38, -0.26),
            at(0.0, 2.52, -0.2),
            at(0.0, 2.62, -0.13),
        ],
        0.05,
        9,
        WHITE,
    );
    orb(it, at(0.0, 2.63, -0.15), at(0.11, 0.11, 0.16), 9, YELLOW);
    it.turned(
        (at(0.0, 2.6, -0.2), at(0.0, -0.75, -0.65)),
        &[(0.0, 0.035), (0.12, 0.05), (0.38, 0.008)],
        8,
        ORANGE,
    );
    settle(it);
}
