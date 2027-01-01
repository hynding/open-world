//! What stands along trails and at camps.

use super::bits::{
    BLUE, CONCRETE, CREAM, DARK, GREEN, ORANGE, RED, SAND, YELLOW, cube, each, label, label_side,
    pull, ring, rod, settle, slab, stone, turned, two_sided,
};
use super::parts::{BARK, arrow, drawn, walker, words};
use super::{IRON, STEEL, WHITE, WOOD, at};
use crate::solid::{Color, Solid, shade};
use ow_math::Vec3;
use std::f32::consts::PI;

/// A board with a map of the trails.
pub(crate) fn trail_map_board(it: &mut Solid, color: Color) {
    for x in [-0.95, 0.95] {
        slab(it, at(x, 1.15, 0.0), at(0.15, 2.3, 0.15), color);
    }
    slab(it, at(0.0, 1.35, 0.0), at(1.8, 1.25, 0.06), color);
    label(
        it,
        (-0.32, 1.38),
        -0.034,
        (1.0, 1.0),
        [0.5, 0.55, 0.38, 1.0],
    );
    for (path, tone) in [
        (
            &[
                (-0.4, -0.4),
                (-0.2, -0.1),
                (-0.3, 0.15),
                (0.0, 0.3),
                (0.3, 0.4),
            ][..],
            RED,
        ),
        (&[(0.4, -0.35), (0.15, -0.15), (-0.2, -0.1)][..], YELLOW),
        (
            &[(-0.45, 0.3), (-0.1, 0.05), (0.2, 0.05), (0.45, -0.1)][..],
            BLUE,
        ),
    ] {
        drawn(it, at(-0.32, 1.38, -0.038), path, 0.028, tone);
    }
    it.turned(
        (at(-0.05, 1.05, -0.036), -Vec3::Z),
        &[(0.0, 0.035), (0.006, 0.035)],
        10,
        RED,
    );
    label(it, (0.55, 1.6), -0.034, (0.56, 0.5), CREAM);
    for (_, y, _) in each(1, 6) {
        label(it, (0.55, 1.6 + y * 0.065), -0.037, (0.46, 0.016), DARK);
    }
    label(it, (0.55, 1.07), -0.034, (0.56, 0.4), GREEN);
    words(it, at(0.55, 1.07, -0.037), 0.1, "TRAILS", CREAM);
    for side in [-1.0_f32, 1.0] {
        turned(
            it,
            at(0.0, 2.42, side * 0.32),
            (Vec3::X, side * 0.5),
            |it| slab(it, Vec3::ZERO, at(2.5, 0.05, 0.78), shade(color, 1.4)),
        );
    }
}

/// A bin that animals cannot open.
pub(crate) fn bear_proof_bin(it: &mut Solid, color: Color) {
    slab(it, at(0.0, 0.04, 0.0), at(0.95, 0.08, 0.95), CONCRETE);
    it.bevelled(at(0.0, 0.62, 0.0), at(0.8, 1.1, 0.78), 0.02, color);
    turned(it, at(0.0, 1.2, 0.0), (Vec3::X, -0.25), |it| {
        it.bevelled(Vec3::ZERO, at(0.84, 0.08, 0.84), 0.02, shade(color, 1.3))
    });
    slab(
        it,
        at(0.0, 0.98, -0.4),
        at(0.6, 0.22, 0.03),
        shade(color, 1.5),
    );
    pull(it, (-0.12, 0.92), (0.12, 0.92), -0.415, STEEL);
    label(it, (0.0, 0.6), -0.392, (0.5, 0.3), YELLOW);
    words(it, at(0.0, 0.66, -0.395), 0.08, "TRASH", DARK);
    words(it, at(0.0, 0.54, -0.395), 0.06, "CLOSE LID", DARK);
    for y in [0.3, 0.9] {
        slab(it, at(-0.4, y, -0.38), at(0.05, 0.1, 0.05), STEEL);
    }
}

/// A small toilet building at a trail.
pub(crate) fn trail_toilet(it: &mut Solid, color: Color) {
    slab(it, at(0.0, 0.06, 0.0), at(2.1, 0.12, 2.5), CONCRETE);
    it.bevelled(at(0.0, 1.3, 0.15), at(1.8, 2.4, 1.9), 0.02, color);
    for side in [-1.0_f32, 1.0] {
        turned(
            it,
            at(side * 0.54, 2.72, 0.05),
            (Vec3::Z, -side * 0.42),
            |it| slab(it, Vec3::ZERO, at(1.3, 0.08, 2.4), [0.07, 0.14, 0.09, 1.0]),
        );
        it.plate(
            at(0.0, 2.48, side * 0.9 + 0.15),
            &[(-0.9, 0.0), (0.9, 0.0), (0.0, 0.42)],
            0.1,
            (color, color),
        );
    }
    slab(
        it,
        at(0.0, 1.15, -0.81),
        at(0.95, 2.05, 0.05),
        [0.12, 0.2, 0.14, 1.0],
    );
    pull(it, (0.35, 1.05), (0.35, 1.2), -0.835, STEEL);
    label(it, (0.0, 1.6), -0.84, (0.22, 0.22), BLUE);
    walker(it, at(0.0, 1.6, -0.845), 0.18, WHITE);
    rod(it, at(0.6, 1.6, 1.15), at(0.6, 3.6, 1.15), 0.13, DARK);
    for x in [-0.905, 0.905] {
        label_side(it, x, (2.1, 0.15), (0.7, 0.25), DARK);
    }
}

/// An iron grill on a post.
pub(crate) fn camp_grill(it: &mut Solid, color: Color) {
    rod(it, Vec3::ZERO, at(0.0, 0.75, 0.0), 0.045, color);
    slab(it, at(0.0, 0.77, 0.0), at(0.52, 0.03, 0.42), color);
    for x in [-0.255, 0.255] {
        slab(it, at(x, 0.89, 0.0), at(0.02, 0.24, 0.42), color);
    }
    slab(it, at(0.0, 0.89, 0.205), at(0.52, 0.24, 0.02), color);
    for (_, z, _) in each(1, 10) {
        rod(
            it,
            at(-0.25, 0.97, z * 0.04),
            at(0.25, 0.97, z * 0.04),
            0.007,
            STEEL,
        );
    }
    for (x, z, seed) in [
        (-0.1, 0.02, 1),
        (0.05, -0.06, 2),
        (0.12, 0.08, 3),
        (-0.02, 0.1, 4),
        (-0.14, -0.1, 5),
    ] {
        stone(it, at(x, 0.81, z), cube(0.1), seed, [0.09, 0.08, 0.08, 1.0]);
    }
    for x in [-0.2, 0.2] {
        rod(it, at(x, 0.97, -0.19), at(x, 0.97, -0.33), 0.012, WOOD);
    }
}

/// A rail for tying horses.
pub(crate) fn hitching_rail(it: &mut Solid, color: Color) {
    for x in [-1.1, 1.1] {
        rod(it, at(x, 0.0, 0.0), at(x, 1.15, 0.0), 0.085, color);
    }
    rod(
        it,
        at(-1.45, 1.03, -0.05),
        at(1.45, 1.03, -0.05),
        0.065,
        shade(color, 1.2),
    );
    for x in [-0.5, 0.45] {
        ring(it, at(x, 0.93, -0.05), Vec3::X, 0.05, 0.009, IRON);
        it.pipe(
            &[
                at(x, 0.9, -0.06),
                at(x + 0.05, 0.6, -0.1),
                at(x + 0.02, 0.35, -0.06),
            ],
            0.012,
            5,
            SAND,
        );
    }
}

/// A board that shows the danger of fire.
pub(crate) fn fire_danger_board(it: &mut Solid, color: Color) {
    for x in [-0.7, 0.7] {
        slab(it, at(x, 0.9, 0.05), at(0.12, 1.8, 0.12), color);
    }
    slab(it, at(0.0, 1.35, 0.0), at(1.9, 1.3, 0.06), color);
    words(it, at(0.0, 1.84, -0.033), 0.14, "FIRE DANGER", CREAM);
    let tones = [GREEN, BLUE, YELLOW, ORANGE, RED];
    for (number, tone) in tones.into_iter().enumerate() {
        for part in 0..4_u8 {
            let turn = |part: f32| {
                let (sin, cos) = (PI - (number as f32 + part / 4.0) / 5.0 * PI).sin_cos();
                (at(-cos, sin, 0.0), at(0.0, 0.88, -0.034))
            };
            let ((a, heart), (b, _)) = (turn(f32::from(part)), turn(f32::from(part) + 1.0));
            it.face_from(
                at(0.0, 1.0, 1.0),
                &[
                    heart + a * 0.35,
                    heart + a * 0.78,
                    heart + b * 0.78,
                    heart + b * 0.35,
                ],
                tone,
            );
        }
    }
    arrow(
        it,
        at(0.0, 0.88, -0.045),
        &[(0.0, 0.0), (-0.28, 0.5)],
        0.05,
        WHITE,
    );
    words(it, at(0.0, 0.79, -0.033), 0.09, "TODAY", CREAM);
}

/// Steps over a fence.
pub(crate) fn wooden_stile(it: &mut Solid, color: Color) {
    for x in [-1.1, -0.45, 0.45, 1.1] {
        slab(it, at(x, 0.6, 0.0), at(0.11, 1.2, 0.11), color);
    }
    for up in [0.35, 0.7, 1.05] {
        for side in [-0.78, 0.78] {
            slab(it, at(side, up, -0.06), at(0.75, 0.11, 0.04), color);
        }
    }
    slab(it, at(0.0, 0.85, 0.0), at(0.9, 0.1, 0.05), color);
    for (up, long) in [(0.3, 1.5), (0.58, 0.9)] {
        slab(
            it,
            at(0.0, up, 0.0),
            at(0.34, 0.05, long),
            shade(color, 1.2),
        );
        for z in [-long * 0.42, long * 0.42] {
            slab(it, at(0.0, up * 0.5, z), at(0.2, up, 0.08), color);
        }
    }
}

/// A pitched tent with packs beside it.
pub(crate) fn packed_tent_site(it: &mut Solid, color: Color) {
    let ridge = |z: f32| at(0.0, 1.25, z);
    for side in [-1.0_f32, 1.0] {
        two_sided(
            it,
            &[
                ridge(-1.0),
                ridge(1.0),
                at(side * 1.0, 0.03, 1.15),
                at(side * 1.0, 0.03, -1.15),
            ],
            if side < 0.0 { color } else { shade(color, 1.3) },
        );
        two_sided(
            it,
            &[ridge(1.0), at(side * 1.0, 0.03, 1.15), at(0.0, 0.03, 1.4)],
            shade(color, 0.8),
        );
        two_sided(
            it,
            &[
                ridge(-1.0),
                at(side * 1.0, 0.03, -1.15),
                at(side * 0.35, 0.03, -1.35),
            ],
            ORANGE,
        );
        for z in [-1.15_f32, 1.15] {
            rod(
                it,
                at(side * 1.0, 0.03, z),
                at(side * 1.35, 0.0, z * 1.15),
                0.006,
                WHITE,
            );
        }
    }
    it.block(at(0.0, 0.015, 0.0), at(1.95, 0.03, 2.25), DARK);
    for z in [-1.02, 1.02] {
        rod(it, at(0.0, 0.0, z), at(0.0, 1.3, z), 0.014, STEEL);
    }
    for (x, tone, turn) in [(-1.25, RED, 0.3), (-1.55, BLUE, -0.2)] {
        turned(it, at(x, 0.0, -0.6), (Vec3::Y, turn), |it| {
            it.bevelled(at(0.0, 0.3, 0.0), at(0.3, 0.58, 0.24), 0.08, tone);
            it.bevelled(
                at(0.0, 0.2, -0.14),
                at(0.22, 0.26, 0.1),
                0.04,
                shade(tone, 0.7),
            );
            it.turned(
                (at(-0.2, 0.64, 0.0), Vec3::X),
                &[(0.0, 0.07), (0.4, 0.07)],
                10,
                SAND,
            );
        });
    }
    settle(it);
}

/// A log cut to sit on.
pub(crate) fn fallen_log_seat(it: &mut Solid, color: Color) {
    it.turned(
        (at(-1.1, 0.27, 0.0), Vec3::X),
        &[
            (0.0, 0.25),
            (0.02, 0.27),
            (1.1, 0.25),
            (2.18, 0.28),
            (2.2, 0.26),
        ],
        14,
        BARK,
    );
    for (x, turn) in [(-1.103, -1.0_f32), (1.103, 1.0)] {
        for (number, radius) in [0.23, 0.16, 0.09].into_iter().enumerate() {
            it.turned(
                (at(x, 0.27, 0.0), Vec3::X * turn),
                &[(0.0, radius), (0.003 * (number as f32 + 1.0), radius)],
                14,
                if number % 2 == 0 {
                    color
                } else {
                    shade(color, 1.6)
                },
            );
        }
    }
    it.bevelled(
        at(0.0, 0.47, 0.0),
        at(1.7, 0.1, 0.36),
        0.02,
        shade(color, 1.7),
    );
    settle(it);
}
