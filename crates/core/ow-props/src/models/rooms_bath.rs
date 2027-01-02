//! For a bath and a kitchen.

use super::bits::{
    BLUE, BRASS, DARK, GREEN, PANE, RED, YELLOW, bowl, corners, cube, cushion, drum, each, knob,
    label, orb, ring, rod, settle, slab, turned, turns, upright,
};
use super::{IRON, STEEL, WHITE, WOOD, at};
use crate::solid::{Color, Solid, round, shade};
use ow_math::Vec3;
use std::f32::consts::{FRAC_PI_2, TAU};

/// A bath tub on feet.
pub(crate) fn clawfoot_tub(it: &mut Solid, color: Color) {
    let rim = |y: f32, grown: f32| -> Vec<Vec3> {
        round(at(0.0, y, 0.0), Vec3::Y, (0.0, 0.0), 24)
            .into_iter()
            .enumerate()
            .map(|(step, middle)| {
                let (sin, cos) = (step as f32 / 24.0 * TAU).sin_cos();
                middle + at(sin * 0.38 * grown, 0.0, cos * 0.8 * grown)
            })
            .collect()
    };
    for ((low, a), (high, b), tone) in [
        ((0.14, 0.55), (0.24, 0.82), color),
        ((0.24, 0.82), (0.6, 1.0), color),
    ] {
        let (under, over) = (rim(low, a), rim(high, b));
        for step in 0..24 {
            let next = (step + 1) % 24;
            it.face_from(
                at(0.0, 0.5, 0.0),
                &[under[step], under[next], over[next], over[step]],
                tone,
            );
        }
    }
    let (floor, edge) = (rim(0.2, 0.6), rim(0.6, 0.95));
    for step in 0..24 {
        let next = (step + 1) % 24;
        let quad = [floor[step], floor[next], edge[next], edge[step]];
        let middle = (quad[0] + quad[2]) * 0.5;
        it.face_from(middle * 2.0 - at(0.0, 0.5, 0.0), &quad, WHITE);
        it.face_from(
            at(0.0, -1.0, 0.0),
            &[at(0.0, 0.2, 0.0), floor[step], floor[next]],
            WHITE,
        );
        it.face_from(
            at(0.0, 1.0, 0.0),
            &[
                at(0.0, 0.14, 0.0),
                rim(0.14, 0.55)[step],
                rim(0.14, 0.55)[next],
            ],
            color,
        );
    }
    it.hoop(&rim(0.6, 0.98), 0.025, 7, WHITE);
    for (x, z) in corners(0.22, 0.48) {
        it.pipe(
            &[
                at(x, 0.2, z),
                at(x * 1.25, 0.12, z * 1.05),
                at(x * 1.2, 0.02, z * 1.08),
            ],
            0.028,
            7,
            BRASS,
        );
        orb(
            it,
            at(x * 1.2, 0.025, z * 1.1),
            at(0.06, 0.05, 0.08),
            8,
            BRASS,
        );
    }
    for x in [-0.07, 0.07] {
        rod(it, at(x, 0.0, 0.88), at(x, 0.72, 0.88), 0.013, BRASS);
    }
    it.pipe(
        &[
            at(0.0, 0.72, 0.88),
            at(0.0, 0.82, 0.86),
            at(0.0, 0.84, 0.76),
            at(0.0, 0.76, 0.7),
        ],
        0.016,
        8,
        BRASS,
    );
    rod(
        it,
        at(-0.14, 0.72, 0.88),
        at(0.14, 0.72, 0.88),
        0.014,
        BRASS,
    );
    settle(it);
}

/// A toilet.
pub(crate) fn toilet(it: &mut Solid, color: Color) {
    upright(
        it,
        at(0.0, 0.0, -0.06),
        &[
            (0.0, 0.13),
            (0.06, 0.1),
            (0.2, 0.11),
            (0.36, 0.19),
            (0.4, 0.19),
        ],
        18,
        color,
    );
    it.bevelled(at(0.0, 0.2, 0.16), at(0.2, 0.4, 0.3), 0.03, color);
    turned(it, at(0.0, 0.42, -0.07), (Vec3::X, FRAC_PI_2), |it| {
        let lid: Vec<(f32, f32)> = round(Vec3::ZERO, Vec3::Z, (0.19, 0.24), 20)
            .into_iter()
            .map(|p| (p.x, p.y))
            .collect();
        it.plate(Vec3::ZERO, &lid, 0.025, (WHITE, WHITE));
        it.plate(
            at(0.0, 0.0, -0.022),
            &lid,
            0.016,
            (shade(color, 1.1), WHITE),
        );
    });
    it.bevelled(at(0.0, 0.6, 0.26), at(0.4, 0.4, 0.17), 0.025, color);
    it.bevelled(at(0.0, 0.815, 0.26), at(0.42, 0.035, 0.19), 0.01, color);
    drum(it, at(0.0, 0.83, 0.26), (0.025, 0.012), STEEL);
    settle(it);
}

/// A shower cabin.
pub(crate) fn shower_cabin(it: &mut Solid, color: Color) {
    slab(it, at(0.0, 0.06, 0.0), at(0.95, 0.12, 0.95), color);
    drum(it, at(0.0, 0.119, 0.0), (0.05, 0.006), STEEL);
    for x in [-0.455, 0.455] {
        for z in [-0.455, 0.455] {
            slab(it, at(x, 1.07, z), at(0.04, 1.9, 0.04), STEEL);
        }
    }
    it.block(
        at(0.0, 1.07, 0.455),
        at(0.87, 1.9, 0.012),
        [0.35, 0.52, 0.56, 1.0],
    );
    for (x, y, _) in each(5, 9) {
        label(
            it,
            (x * 0.17, 1.07 + y * 0.205),
            0.447,
            (0.16, 0.19),
            shade([0.35, 0.52, 0.56, 1.0], 1.15),
        );
    }
    for y in [0.14, 2.02] {
        for x in [-0.455, 0.455] {
            slab(it, at(x, y, 0.0), at(0.03, 0.03, 0.9), STEEL);
        }
        slab(it, at(0.0, y, -0.455), at(0.9, 0.03, 0.03), STEEL);
    }
    it.block(at(-0.455, 1.07, 0.0), at(0.006, 1.86, 0.86), PANE);
    slab(it, at(0.0, 1.07, -0.455), at(0.025, 1.86, 0.025), STEEL);
    rod(
        it,
        at(0.03, 0.95, -0.49),
        at(0.03, 1.25, -0.49),
        0.01,
        STEEL,
    );
    it.pipe(
        &[
            at(0.2, 1.1, 0.42),
            at(0.2, 1.9, 0.42),
            at(0.2, 1.96, 0.35),
            at(0.2, 1.94, 0.24),
        ],
        0.011,
        7,
        STEEL,
    );
    it.turned(
        (at(0.2, 1.94, 0.22), at(0.0, -1.0, -0.2)),
        &[(0.0, 0.03), (0.02, 0.09), (0.035, 0.09)],
        14,
        STEEL,
    );
    it.turned(
        (at(0.2, 1.1, 0.44), -Vec3::Z),
        &[(0.0, 0.04), (0.03, 0.035)],
        10,
        STEEL,
    );
    settle(it);
}

/// A wash basin with a cupboard and a mirror.
pub(crate) fn vanity_unit(it: &mut Solid, color: Color) {
    it.bevelled(at(0.0, 0.45, 0.0), at(0.9, 0.7, 0.45), 0.012, color);
    slab(it, at(0.0, 0.05, 0.03), at(0.82, 0.1, 0.38), DARK);
    for x in [-0.22, 0.22] {
        slab(
            it,
            at(x, 0.45, -0.23),
            at(0.41, 0.62, 0.02),
            shade(color, 1.2),
        );
        knob(it, (x * 0.25, 0.55), -0.24, 0.014, BRASS);
    }
    slab(it, at(0.0, 0.82, 0.0), at(0.96, 0.045, 0.5), WHITE);
    upright(
        it,
        at(0.0, 0.83, -0.03),
        &[
            (0.0, 0.1),
            (0.09, 0.19),
            (0.1, 0.19),
            (0.1, 0.17),
            (0.03, 0.1),
        ],
        20,
        WHITE,
    );
    it.pipe(
        &[
            at(0.0, 0.84, 0.19),
            at(0.0, 1.06, 0.19),
            at(0.0, 1.09, 0.14),
            at(0.0, 1.06, 0.08),
        ],
        0.013,
        8,
        STEEL,
    );
    slab(it, at(0.0, 1.55, 0.22), at(0.84, 0.8, 0.03), color);
    label(it, (0.0, 1.55), 0.203, (0.74, 0.7), PANE);
    drum(it, at(0.36, 0.842, 0.1), (0.03, 0.12), GREEN);
    cushion(it, at(-0.35, 0.865, 0.03), at(0.16, 0.05, 0.24), BLUE);
    settle(it);
}

/// A kitchen island with stools.
pub(crate) fn kitchen_island(it: &mut Solid, color: Color) {
    it.bevelled(at(0.0, 0.47, 0.08), at(1.7, 0.84, 0.68), 0.01, color);
    slab(it, at(0.0, 0.92, -0.06), at(1.9, 0.05, 1.05), WHITE);
    for (x, _, _) in each(3, 1) {
        slab(
            it,
            at(x * 0.55, 0.38, 0.43),
            at(0.52, 0.56, 0.02),
            shade(color, 1.25),
        );
        slab(
            it,
            at(x * 0.55, 0.77, 0.43),
            at(0.52, 0.16, 0.02),
            shade(color, 1.25),
        );
        slab(it, at(x * 0.55, 0.77, 0.45), at(0.14, 0.015, 0.02), BRASS);
        let (sx, sz) = (x * 0.58, -0.62);
        drum(it, at(sx, 0.66, sz), (0.18, 0.045), WOOD);
        for (lx, lz) in corners(0.12, 0.12) {
            rod(
                it,
                at(sx + lx * 1.35, 0.0, sz + lz * 1.35),
                at(sx + lx * 0.8, 0.66, sz + lz * 0.8),
                0.014,
                IRON,
            );
        }
        ring(it, at(sx, 0.25, sz), Vec3::Y, 0.2, 0.008, IRON);
    }
    bowl(it, at(0.35, 0.945, 0.1), (0.15, 0.08), WOOD);
    for (sin, cos, number) in turns(5) {
        orb(
            it,
            at(0.35 + sin * 0.07, 1.02, 0.1 + cos * 0.07),
            cube(0.08),
            8,
            [RED, YELLOW, GREEN][usize::from(number % 3)],
        );
    }
    it.block(at(-0.4, 0.95, 0.12), at(0.4, 0.02, 0.28), WOOD);
    settle(it);
}

/// A hood over a cooker.
pub(crate) fn range_hood(it: &mut Solid, color: Color) {
    for (low, high) in [
        ((0.45, 0.3, 0.0), (0.45, 0.3, 0.08)),
        ((0.45, 0.3, 0.08), (0.14, 0.14, 0.34)),
        ((0.14, 0.14, 0.34), (0.14, 0.14, 0.95)),
    ] {
        let at_rim =
            |(x, z, y): (f32, f32, f32)| [at(-x, y, -z), at(x, y, -z), at(x, y, z), at(-x, y, z)];
        let (a, b) = (at_rim(low), at_rim(high));
        for step in 0..4 {
            let next = (step + 1) % 4;
            it.face_from(
                at(0.0, 0.2, 0.0),
                &[a[step], a[next], b[next], b[step]],
                color,
            );
        }
    }
    it.block(at(0.0, 0.01, 0.0), at(0.88, 0.02, 0.58), IRON);
    it.block(at(0.0, 0.945, 0.0), at(0.28, 0.01, 0.28), color);
    for x in [-0.2, 0.2] {
        it.block(at(x, -0.003, 0.0), at(0.36, 0.01, 0.4), WHITE);
    }
    for (x, _, number) in each(4, 1) {
        knob(
            it,
            (x * 0.06, 0.04),
            -0.3,
            0.014,
            if number == 0 { RED } else { DARK },
        );
    }
    settle(it);
}

/// A fridge for wine.
pub(crate) fn wine_fridge(it: &mut Solid, color: Color) {
    it.bevelled(at(0.0, 0.6, 0.02), at(0.6, 1.2, 0.56), 0.015, color);
    label(
        it,
        (0.0, 0.62),
        -0.262,
        (0.5, 1.04),
        [0.12, 0.09, 0.06, 1.0],
    );
    for (x, y, number) in each(5, 6) {
        it.turned(
            (at(x * 0.092, 0.62 + y * 0.165, -0.262), -Vec3::Z),
            &[(0.0, 0.036), (0.012, 0.036)],
            9,
            if number % 4 == 0 {
                [0.35, 0.03, 0.06, 1.0]
            } else {
                [0.05, 0.12, 0.05, 1.0]
            },
        );
        if x < -1.5 {
            it.block(
                at(0.0, 0.62 + y * 0.165 - 0.05, -0.27),
                at(0.49, 0.015, 0.015),
                WOOD,
            );
        }
    }
    for x in [-0.27, 0.27] {
        slab(it, at(x, 0.62, -0.275), at(0.05, 1.14, 0.03), STEEL);
    }
    for y in [0.06, 1.17] {
        slab(it, at(0.0, y, -0.275), at(0.59, 0.05, 0.03), STEEL);
    }
    rod(it, at(0.24, 0.4, -0.31), at(0.24, 0.85, -0.31), 0.01, STEEL);
    settle(it);
}

/// A chest freezer for a garage.
pub(crate) fn chest_freezer(it: &mut Solid, color: Color) {
    it.bevelled(at(0.0, 0.42, 0.0), at(1.2, 0.78, 0.62), 0.03, color);
    it.bevelled(
        at(0.0, 0.85, 0.0),
        at(1.22, 0.09, 0.65),
        0.03,
        shade(color, 1.1),
    );
    slab(it, at(0.0, 0.02, 0.0), at(1.1, 0.05, 0.54), DARK);
    slab(it, at(0.0, 0.84, -0.335), at(0.3, 0.035, 0.03), STEEL);
    for (x, tone) in [(0.36, GREEN), (0.42, RED)] {
        knob(it, (x, 0.13), -0.31, 0.012, tone);
    }
    for (x, _, _) in each(9, 1) {
        label(it, (-0.3 + x * 0.035, 0.13), -0.311, (0.015, 0.1), DARK);
    }
    settle(it);
}
