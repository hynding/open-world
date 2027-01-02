//! Games and rings on the sand.

use super::bits::{
    BLUE, CREAM, DARK, GREEN, RED, YELLOW, corners, cube, cushion, each, fan, label, orb, oval,
    ring, rod, settle, slab, stone_as, turned, turns, two_sided, upright,
};
use super::{IRON, WHITE, WOOD, at};
use crate::solid::{Color, Solid, shade};
use ow_math::Vec3;
use std::f32::consts::{FRAC_PI_2, PI};

/// A great castle of sand.
pub(crate) fn sand_castle_large(it: &mut Solid, color: Color) {
    stone_as(
        it,
        at(0.0, 0.05, 0.0),
        at(1.9, 0.3, 1.9),
        (3, 14, 0.06),
        color,
    );
    for (x, z) in corners(0.5, 0.5) {
        upright(
            it,
            at(x, 0.15, z),
            &[
                (0.0, 0.17),
                (0.42, 0.14),
                (0.42, 0.165),
                (0.5, 0.165),
                (0.5, 0.13),
                (0.72, 0.01),
            ],
            11,
            color,
        );
    }
    for side in [-1.0_f32, 1.0] {
        slab(it, at(0.0, 0.3, side * 0.5), at(0.9, 0.3, 0.12), color);
        slab(it, at(side * 0.5, 0.3, 0.0), at(0.12, 0.3, 0.9), color);
        for (x, _, _) in each(4, 1) {
            it.block(at(x * 0.17, 0.47, side * 0.5), at(0.08, 0.07, 0.12), color);
            it.block(at(side * 0.5, 0.47, x * 0.17), at(0.12, 0.07, 0.08), color);
        }
    }
    upright(
        it,
        at(0.0, 0.15, 0.05),
        &[
            (0.0, 0.32),
            (0.5, 0.26),
            (0.5, 0.29),
            (0.58, 0.29),
            (0.58, 0.18),
            (0.95, 0.15),
            (0.95, 0.175),
            (1.02, 0.175),
            (1.02, 0.14),
            (1.35, 0.01),
        ],
        14,
        color,
    );
    label(it, (0.0, 0.25), -0.563, (0.18, 0.2), shade(color, 0.45));
    for (x, y, z) in [
        (0.0, 0.5, -0.253),
        (-0.5, 0.42, -0.655),
        (0.5, 0.42, -0.655),
    ] {
        label(it, (x, y), z, (0.05, 0.09), shade(color, 0.45));
    }
    rod(it, at(0.0, 1.45, 0.05), at(0.0, 1.68, 0.05), 0.007, WOOD);
    two_sided(
        it,
        &[
            at(0.0, 1.67, 0.05),
            at(0.0, 1.55, 0.05),
            at(0.17, 1.61, 0.05),
        ],
        RED,
    );
    upright(
        it,
        at(0.85, 0.1, -0.5),
        &[(0.0, 0.08), (0.17, 0.1)],
        12,
        BLUE,
    );
    settle(it);
}

/// Two dolphins of sand.
pub(crate) fn sand_dolphins(it: &mut Solid, color: Color) {
    orb(
        it,
        at(0.0, 0.0, 0.0),
        at(1.9, 0.2, 1.7),
        16,
        shade(color, 0.92),
    );
    for side in [-1.0_f32, 1.0] {
        turned(
            it,
            at(side * 0.38, 0.14, side * 0.1),
            (Vec3::Y, side * 0.35),
            |it| {
                for (z, wide, x) in [
                    (-0.45, 0.24, 0.04),
                    (-0.2, 0.34, 0.0),
                    (0.08, 0.32, 0.0),
                    (0.34, 0.22, 0.05),
                    (0.56, 0.12, 0.12),
                ] {
                    orb(it, at(side * x, 0.0, z), at(wide, 0.28, 0.5), 11, color);
                }
                orb(
                    it,
                    at(side * 0.07, -0.02, -0.72),
                    at(0.1, 0.1, 0.24),
                    8,
                    color,
                );
                it.turned(
                    (at(0.0, 0.08, -0.05), at(0.0, 0.8, 0.5)),
                    &[(0.0, 0.09), (0.2, 0.01)],
                    7,
                    color,
                );
                for out in [-1.0_f32, 1.0] {
                    orb(
                        it,
                        at(side * 0.17 + out * 0.09, 0.0, 0.76),
                        at(0.2, 0.08, 0.14),
                        7,
                        color,
                    );
                    orb(
                        it,
                        at(out * 0.17, -0.04, -0.28),
                        at(0.24, 0.07, 0.12),
                        7,
                        shade(color, 0.9),
                    );
                    orb(
                        it,
                        at(side * 0.04 + out * 0.1, 0.05, -0.55),
                        cube(0.03),
                        6,
                        DARK,
                    );
                }
            },
        );
    }
    for (sin, cos, number) in turns(9) {
        orb(
            it,
            at(sin * 0.9, 0.06, cos * 0.8),
            at(0.09, 0.05, 0.09),
            6,
            if number % 2 == 0 {
                WHITE
            } else {
                [0.7, 0.4, 0.3, 1.0]
            },
        );
    }
    settle(it);
}

/// Boards to throw bean bags at.
pub(crate) fn bean_bag_boards(it: &mut Solid, color: Color) {
    for side in [-1.0_f32, 1.0] {
        turned(
            it,
            at(0.0, 0.0, side * 1.6),
            (Vec3::Y, if side > 0.0 { 0.0 } else { PI }),
            |it| {
                turned(it, at(0.0, 0.2, 0.0), (Vec3::X, -0.2), |it| {
                    slab(it, Vec3::ZERO, at(0.6, 0.05, 1.2), color);
                    fan(it, at(0.0, 0.028, 0.35), &oval(0.085, 0.085), 0.006, DARK);
                    for x in [-0.2, 0.2] {
                        turned(it, at(x, 0.028, -0.1), (Vec3::Y, x), |it| {
                            slab(it, Vec3::ZERO, at(0.05, 0.006, 0.85), WHITE)
                        });
                    }
                });
                for x in [-0.25, 0.25] {
                    slab(it, at(x, 0.15, 0.5), at(0.05, 0.3, 0.05), WOOD);
                }
            },
        );
    }
    for (x, z, tone) in [
        (0.1, 1.5, RED),
        (-0.15, 1.3, YELLOW),
        (0.4, 0.9, RED),
        (-0.1, -1.4, YELLOW),
    ] {
        cushion(
            it,
            at(
                x,
                if z > 1.0 {
                    0.25 - (1.6 - z) * 0.12
                } else if z < 0.0 {
                    0.24
                } else {
                    0.03
                },
                z,
            ),
            at(0.15, 0.06, 0.15),
            tone,
        );
    }
    settle(it);
}

/// A small round net to bounce a ball on.
pub(crate) fn bounce_net(it: &mut Solid, color: Color) {
    ring(it, at(0.0, 0.2, 0.0), Vec3::Y, 0.45, 0.022, color);
    for (sin, cos, _) in turns(5) {
        rod(
            it,
            at(sin * 0.45, 0.2, cos * 0.45),
            at(sin * 0.55, 0.0, cos * 0.55),
            0.018,
            IRON,
        );
        orb(it, at(sin * 0.45, 0.2, cos * 0.45), cube(0.06), 7, IRON);
    }
    for step in 0..7_u8 {
        let off = -0.36 + 0.12 * f32::from(step);
        let reach = (0.44_f32 * 0.44 - off * off).sqrt();
        rod(it, at(off, 0.19, -reach), at(off, 0.19, reach), 0.005, DARK);
        rod(it, at(-reach, 0.19, off), at(reach, 0.19, off), 0.005, DARK);
    }
    orb(it, at(0.12, 0.29, 0.08), cube(0.18), 12, YELLOW);
    settle(it);
}

/// Paddles and a ball.
pub(crate) fn paddle_ball_set(it: &mut Solid, color: Color) {
    for (x, turn, tone) in [(-0.16, 0.3, color), (0.16, -0.5, BLUE)] {
        turned(it, at(x, 0.01, 0.0), (Vec3::Y, turn), |it| {
            fan(it, Vec3::ZERO, &oval(0.1, 0.12), 0.014, tone);
            it.bar(at(0.0, 0.0, 0.1), at(0.0, 0.0, 0.25), 0.014, 8, WOOD);
            fan(it, at(0.0, 0.0085, 0.0), &oval(0.055, 0.07), 0.003, WHITE);
        });
    }
    orb(it, at(0.02, 0.033, -0.16), cube(0.066), 12, YELLOW);
    settle(it);
}

/// A goal for beach soccer.
pub(crate) fn beach_goal(it: &mut Solid, color: Color) {
    for side in [-1.0_f32, 1.0] {
        rod(
            it,
            at(side * 1.45, 0.0, -0.45),
            at(side * 1.45, 1.8, -0.45),
            0.05,
            color,
        );
        rod(
            it,
            at(side * 1.45, 0.04, -0.45),
            at(side * 1.45, 0.04, 0.65),
            0.035,
            color,
        );
        rod(
            it,
            at(side * 1.45, 1.78, -0.45),
            at(side * 1.45, 0.05, 0.63),
            0.025,
            color,
        );
    }
    rod(it, at(-1.49, 1.8, -0.45), at(1.49, 1.8, -0.45), 0.05, color);
    rod(
        it,
        at(-1.45, 0.04, 0.65),
        at(1.45, 0.04, 0.65),
        0.035,
        color,
    );
    for (x, _, _) in each(17, 1) {
        rod(
            it,
            at(x * 0.17, 1.78, -0.42),
            at(x * 0.17, 0.06, 0.62),
            0.006,
            CREAM,
        );
    }
    for row in 1..11_u8 {
        let share = f32::from(row) / 11.0;
        rod(
            it,
            at(-1.45, 1.78 - 1.72 * share, -0.42 + 1.04 * share),
            at(1.45, 1.78 - 1.72 * share, -0.42 + 1.04 * share),
            0.006,
            CREAM,
        );
        for side in [-1.45, 1.45] {
            rod(
                it,
                at(side, 1.78 - 1.72 * share, -0.42),
                at(side, 1.78 - 1.72 * share, -0.42 + 1.04 * share),
                0.006,
                CREAM,
            );
        }
    }
    settle(it);
}

/// Pegs to throw rings at.
pub(crate) fn ring_toss(it: &mut Solid, color: Color) {
    for turn in [0.0_f32, FRAC_PI_2] {
        turned(it, at(0.0, 0.03, 0.0), (Vec3::Y, turn), |it| {
            slab(
                it,
                Vec3::ZERO,
                at(0.7, if turn > 0.0 { 0.062 } else { 0.06 }, 0.08),
                WOOD,
            )
        });
    }
    for (x, z, high) in [
        (0.0, 0.0, 0.32),
        (0.3, 0.0, 0.2),
        (-0.3, 0.0, 0.2),
        (0.0, 0.3, 0.2),
        (0.0, -0.3, 0.2),
    ] {
        upright(
            it,
            at(x, 0.05, z),
            &[(0.0, 0.02), (high, 0.02), (high + 0.015, 0.01)],
            9,
            color,
        );
    }
    for (x, y, z, tone) in [
        (0.0, 0.08, 0.0, BLUE),
        (0.3, 0.08, 0.0, YELLOW),
        (0.45, 0.015, -0.4, RED),
        (-0.1, 0.08, -0.3, GREEN),
    ] {
        ring(it, at(x, y, z), Vec3::Y, 0.085, 0.013, tone);
    }
    settle(it);
}

/// A sled to slide down dunes.
pub(crate) fn sand_sled(it: &mut Solid, color: Color) {
    fan(
        it,
        at(0.0, 0.05, 0.05),
        &[(-0.26, -0.5), (0.26, -0.5), (0.26, 0.55), (-0.26, 0.55)],
        0.03,
        color,
    );
    turned(it, at(0.0, 0.12, -0.56), (Vec3::X, 0.75), |it| {
        slab(it, Vec3::ZERO, at(0.52, 0.03, 0.24), color)
    });
    for side in [-1.0_f32, 1.0] {
        slab(
            it,
            at(side * 0.265, 0.09, 0.05),
            at(0.035, 0.09, 1.05),
            color,
        );
        rod(
            it,
            at(side * 0.15, 0.02, -0.4),
            at(side * 0.15, 0.02, 0.55),
            0.02,
            WHITE,
        );
        rod(
            it,
            at(side * 0.29, 0.14, -0.05),
            at(side * 0.29, 0.14, 0.15),
            0.014,
            YELLOW,
        );
    }
    it.pipe(
        &[
            at(-0.15, 0.2, -0.64),
            at(-0.12, 0.1, -0.85),
            at(0.0, 0.03, -0.98),
            at(0.12, 0.1, -0.85),
            at(0.15, 0.2, -0.64),
        ],
        0.01,
        6,
        CREAM,
    );
    settle(it);
}
