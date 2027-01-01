//! What stands and lies on a beach.

use super::bits::{
    BLUE, BRASS, CONCRETE, CREAM, CRUST, DARK, GREEN, RED, YELLOW, board_outline, corners, cube,
    drum, each, knob, leaf, orb, ring, rod, settle, slab, stone, turned, turns, two_sided, upright,
};
use super::{IRON, STEEL, WHITE, WOOD, at};
use crate::solid::{Color, Solid, round, shade};
use ow_math::Vec3;
use std::f32::consts::{FRAC_PI_2, PI};

/// A lifeguard's high chair.
pub(crate) fn lifeguard_chair(it: &mut Solid, color: Color) {
    for side in [-1.0_f32, 1.0] {
        for (z, top) in [(-0.5, 1.9), (0.55, 2.6)] {
            rod(
                it,
                at(side * 0.55, 0.0, z),
                at(side * 0.38, top, z * 0.55),
                0.035,
                color,
            );
        }
        rod(
            it,
            at(side * 0.5, 0.5, -0.42),
            at(side * 0.5, 0.5, 0.47),
            0.02,
            color,
        );
        slab(it, at(side * 0.4, 2.1, 0.0), at(0.08, 0.04, 0.6), color);
        rod(
            it,
            at(side * 0.4, 1.8, -0.24),
            at(side * 0.4, 2.1, -0.24),
            0.02,
            color,
        );
    }
    for step in 0..5_u8 {
        let y = 0.3 + 0.32 * f32::from(step);
        let share = y / 1.9;
        rod(
            it,
            at(-0.55 + 0.17 * share, y, -0.5 + 0.22 * share),
            at(0.55 - 0.17 * share, y, -0.5 + 0.22 * share),
            0.022,
            WOOD,
        );
    }
    for (_, z, _) in each(1, 5) {
        slab(it, at(0.0, 1.78, z * 0.115), at(0.8, 0.03, 0.1), WOOD);
    }
    for y in [2.05, 2.2, 2.35, 2.5] {
        slab(it, at(0.0, y, 0.29), at(0.78, 0.1, 0.025), WOOD);
    }
    it.turned(
        (at(0.0, 2.28, 0.27), -Vec3::Z),
        &[(0.0, 0.07), (0.01, 0.07)],
        14,
        RED,
    );
    rod(it, at(0.3, 2.5, 0.3), at(0.3, 3.5, 0.3), 0.015, STEEL);
    rod(it, at(0.3, 3.5, 0.3), at(0.3, 3.56, 0.3), 0.03, STEEL);
    turned(it, at(0.3, 3.62, 0.3), (Vec3::X, 0.0), |it| {
        upright(
            it,
            Vec3::ZERO,
            &[(-0.3, 0.75), (-0.27, 0.77), (0.0, 0.05), (0.03, 0.02)],
            12,
            RED,
        );
    });
    settle(it);
}

/// A lifeguard's float.
pub(crate) fn rescue_can(it: &mut Solid, color: Color) {
    it.turned(
        (at(0.0, 0.09, 0.38), -Vec3::Z),
        &[
            (0.0, 0.03),
            (0.06, 0.08),
            (0.14, 0.09),
            (0.6, 0.09),
            (0.7, 0.07),
            (0.76, 0.02),
        ],
        14,
        color,
    );
    for x in [-0.1, 0.1] {
        it.pipe(
            &[
                at(x * 0.75, 0.09, 0.2),
                at(x * 1.3, 0.1, 0.12),
                at(x * 1.3, 0.1, -0.12),
                at(x * 0.75, 0.09, -0.2),
            ],
            0.012,
            6,
            WHITE,
        );
    }
    it.turned(
        (at(0.0, 0.09, 0.05), -Vec3::Z),
        &[(0.0, 0.092), (0.1, 0.092)],
        14,
        WHITE,
    );
    it.pipe(
        &[
            at(0.0, 0.09, 0.37),
            at(0.04, 0.02, 0.5),
            at(0.16, 0.012, 0.44),
            at(0.2, 0.012, 0.25),
        ],
        0.008,
        5,
        YELLOW,
    );
    settle(it);
}

/// A life ring on its post.
pub(crate) fn life_ring(it: &mut Solid, color: Color) {
    slab(it, at(0.0, 0.85, 0.06), at(0.1, 1.7, 0.08), WHITE);
    slab(it, at(0.0, 1.35, 0.01), at(0.6, 0.6, 0.03), BLUE);
    it.hoop(
        &round(at(0.0, 1.35, -0.06), Vec3::Z, (0.27, 0.27), 24),
        0.055,
        9,
        color,
    );
    for (sin, cos, _) in turns(4) {
        let (x, y) = ((sin + cos) * 0.191, (sin - cos) * 0.191);
        orb(it, at(x, 1.35 + y, -0.06), cube(0.125), 9, WHITE);
    }
    it.hoop(
        &round(at(0.0, 1.35, -0.08), Vec3::Z, (0.335, 0.335), 12),
        0.008,
        4,
        CREAM,
    );
    slab(it, at(0.0, 1.78, 0.02), at(0.66, 0.04, 0.2), BLUE);
    settle(it);
}

/// A striped beach hut.
pub(crate) fn beach_hut(it: &mut Solid, color: Color) {
    it.block(at(0.0, 0.1, 0.0), at(2.0, 0.08, 2.0), WOOD);
    for (x, z) in corners(0.85, 0.85) {
        slab(it, at(x, 0.05, z), at(0.1, 0.1, 0.1), WOOD);
    }
    for (x, _, number) in each(10, 1) {
        let tone = if number % 2 == 0 { color } else { WHITE };
        it.block(at(x * 0.19, 1.14, 0.93), at(0.19, 2.0, 0.04), tone);
        if !(3..7).contains(&number) {
            it.block(at(x * 0.19, 1.14, -0.93), at(0.19, 2.0, 0.04), tone);
        }
        for side in [-0.93, 0.93] {
            it.block(at(side, 1.14, x * 0.19), at(0.04, 2.0, 0.19), tone);
        }
    }
    it.block(
        at(0.0, 1.07, -0.94),
        at(0.74, 1.86, 0.03),
        shade(color, 0.5),
    );
    it.block(at(0.0, 2.07, -0.93), at(0.76, 0.14, 0.04), WHITE);
    knob(it, (0.28, 1.05), -0.955, 0.025, BRASS);
    for z in [-0.93, 0.93] {
        it.plate(
            at(0.0, 2.14, z),
            &[(-0.95, 0.0), (0.95, 0.0), (0.0, 0.62)],
            0.04,
            (WHITE, WHITE),
        );
    }
    it.turned(
        (at(0.0, 2.35, -0.95), -Vec3::Z),
        &[(0.0, 0.11), (0.02, 0.11)],
        16,
        color,
    );
    for side in [-1.0_f32, 1.0] {
        turned(
            it,
            at(side * 0.52, 2.46, 0.0),
            (Vec3::Z, -side * 0.578),
            |it| {
                it.block(Vec3::ZERO, at(1.28, 0.05, 2.2), shade(color, 0.7));
            },
        );
    }
    settle(it);
}

/// A shower for sandy feet.
pub(crate) fn beach_shower(it: &mut Solid, color: Color) {
    drum(it, Vec3::ZERO, (0.6, 0.06), CONCRETE);
    drum(it, at(0.0, 0.05, 0.0), (0.07, 2.2), color);
    for side in [-1.0_f32, 1.0] {
        it.pipe(
            &[
                at(0.0, 2.15, 0.0),
                at(side * 0.14, 2.3, 0.0),
                at(side * 0.32, 2.28, 0.0),
                at(side * 0.4, 2.14, 0.0),
            ],
            0.022,
            7,
            STEEL,
        );
        upright(
            it,
            at(side * 0.4, 2.06, 0.0),
            &[(0.0, 0.07), (0.02, 0.07), (0.09, 0.025)],
            12,
            STEEL,
        );
        it.turned(
            (at(side * 0.06, 1.15, 0.0), Vec3::X * side),
            &[(0.0, 0.03), (0.04, 0.03)],
            10,
            STEEL,
        );
    }
    it.pipe(
        &[
            at(0.0, 0.55, -0.05),
            at(0.0, 0.57, -0.14),
            at(0.0, 0.5, -0.19),
        ],
        0.018,
        7,
        STEEL,
    );
    it.turned(
        (at(0.0, 0.7, -0.06), -Vec3::Z),
        &[(0.0, 0.03), (0.04, 0.03)],
        10,
        STEEL,
    );
    drum(it, at(0.0, 0.055, 0.0), (0.07, 0.01), IRON);
}

/// A small tent against the sun.
pub(crate) fn beach_tent(it: &mut Solid, color: Color) {
    for ring in 0..5_u8 {
        let turn = 0.15 + 0.32 * f32::from(ring);
        let (sin, cos) = turn.sin_cos();
        let (next_sin, next_cos) = (turn + 0.32).sin_cos();
        let tone = if ring % 2 == 0 { color } else { WHITE };
        for step in 0..10_u8 {
            let on = |step: u8, sin: f32, cos: f32| {
                let (up, aside) = (f32::from(step) * 0.1 * PI).sin_cos();
                at(-aside * 1.05, up * sin * 1.15, 0.55 - up * cos * 1.0)
            };
            let [a, b, c, d] = [
                on(step, sin, cos),
                on(step + 1, sin, cos),
                on(step + 1, next_sin, next_cos),
                on(step, next_sin, next_cos),
            ];
            two_sided(it, &[a, b, c], tone);
            two_sided(it, &[a, c, d], tone);
        }
    }
    it.block(at(0.0, 0.005, 0.1), at(2.1, 0.01, 1.3), shade(color, 0.7));
    it.block(at(0.0, 0.1, 0.1), at(0.9, 0.16, 0.3), YELLOW);
    settle(it);
}

/// A cloth against the wind.
pub(crate) fn windbreak(it: &mut Solid, color: Color) {
    for (x, _, number) in each(5, 1) {
        let z = if number % 2 == 0 { 0.16 } else { -0.16 };
        rod(it, at(x * 0.75, 0.0, z), at(x * 0.75, 1.25, z), 0.018, WOOD);
    }
    for (x, _, number) in each(4, 1) {
        let side = if number % 2 == 0 { 1.0 } else { -1.0 };
        turned(it, at(x * 0.75, 0.0, 0.0), (Vec3::Y, side * 0.404), |it| {
            for (strip, _, tone) in each(4, 1) {
                it.block(
                    at(strip * 0.203, 0.66, 0.0),
                    at(0.203, 1.0, 0.012),
                    if tone % 2 == 0 { color } else { WHITE },
                );
            }
        });
    }
    settle(it);
}

/// A spade, a rake and molds.
pub(crate) fn sand_toys(it: &mut Solid, color: Color) {
    turned(it, at(-0.12, 0.02, 0.0), (Vec3::Y, 0.3), |it| {
        rod(it, at(0.0, 0.0, 0.18), at(0.0, 0.0, -0.06), 0.011, color);
        it.pipe(
            &[
                at(-0.035, 0.0, 0.2),
                at(0.0, 0.0, 0.18),
                at(0.035, 0.0, 0.2),
            ],
            0.01,
            6,
            color,
        );
        slab(it, at(0.0, -0.006, -0.12), at(0.09, 0.012, 0.13), color);
    });
    turned(it, at(0.05, 0.03, 0.02), (Vec3::Y, -0.25), |it| {
        rod(it, at(0.0, 0.0, 0.2), at(0.0, 0.0, -0.1), 0.011, BLUE);
        slab(it, at(0.0, 0.0, -0.11), at(0.12, 0.018, 0.02), BLUE);
        for (x, _, _) in each(5, 1) {
            rod(
                it,
                at(x * 0.026, 0.0, -0.11),
                at(x * 0.026, -0.03, -0.12),
                0.005,
                BLUE,
            );
        }
    });
    let star: Vec<(f32, f32)> = turns(10)
        .map(|(sin, cos, n)| {
            let r = if n % 2 == 0 { 0.06 } else { 0.028 };
            (sin * r, cos * r)
        })
        .collect();
    turned(it, at(0.2, 0.02, -0.08), (Vec3::X, FRAC_PI_2), |it| {
        it.plate(Vec3::ZERO, &star, 0.04, (YELLOW, YELLOW))
    });
    upright(
        it,
        at(0.19, 0.0, 0.1),
        &[(0.0, 0.055), (0.05, 0.045), (0.055, 0.03)],
        8,
        GREEN,
    );
    settle(it);
}

/// A paddleboard and its paddle.
pub(crate) fn paddleboard(it: &mut Solid, color: Color) {
    let outline = board_outline(3.1, 0.8);
    turned(it, at(0.0, 0.07, 0.0), (Vec3::X, FRAC_PI_2), |it| {
        it.plate(Vec3::ZERO, &outline, 0.11, (color, WHITE));
        let deck: Vec<(f32, f32)> = outline
            .iter()
            .map(|(x, y)| (x * 0.75, y * 0.5 + 0.25))
            .collect();
        it.plate(
            at(0.0, 0.0, -0.06),
            &deck,
            0.008,
            (shade(color, 0.35), DARK),
        );
    });
    for z in [-0.9, -0.6] {
        it.pipe(
            &[
                at(-0.2, 0.128, z),
                at(0.0, 0.14, z + 0.15),
                at(0.2, 0.128, z + 0.3),
            ],
            0.006,
            5,
            DARK,
        );
    }
    turned(it, at(0.18, 0.16, 0.2), (Vec3::Y, 0.06), |it| {
        rod(it, at(0.0, 0.0, 1.0), at(0.0, 0.0, -0.6), 0.016, DARK);
        rod(it, at(-0.05, 0.0, 1.0), at(0.05, 0.0, 1.0), 0.016, YELLOW);
        slab(it, at(0.0, 0.0, -0.8), at(0.2, 0.02, 0.44), YELLOW);
    });
    settle(it);
}

/// Driftwood.
pub(crate) fn driftwood(it: &mut Solid, color: Color) {
    it.pipe(
        &[
            at(-0.95, 0.12, 0.1),
            at(-0.5, 0.14, -0.02),
            at(0.0, 0.12, 0.05),
            at(0.5, 0.16, -0.05),
            at(0.98, 0.24, 0.02),
        ],
        0.11,
        9,
        color,
    );
    it.pipe(
        &[
            at(-0.2, 0.15, 0.03),
            at(-0.05, 0.32, 0.14),
            at(0.05, 0.5, 0.3),
        ],
        0.045,
        7,
        shade(color, 1.15),
    );
    it.pipe(
        &[
            at(0.35, 0.15, 0.0),
            at(0.5, 0.24, -0.25),
            at(0.72, 0.3, -0.42),
        ],
        0.05,
        7,
        shade(color, 0.85),
    );
    it.pipe(
        &[
            at(-0.75, 0.05, 0.3),
            at(-0.2, 0.05, 0.38),
            at(0.3, 0.06, 0.32),
        ],
        0.045,
        7,
        shade(color, 0.9),
    );
    for (x, y, z) in [(-0.3, 0.22, 0.02), (0.2, 0.22, 0.0), (-0.7, 0.22, 0.03)] {
        orb(it, at(x, y, z), at(0.07, 0.03, 0.05), 7, shade(color, 0.55));
    }
    settle(it);
}

/// A heap of kelp.
pub(crate) fn kelp_heap(it: &mut Solid, color: Color) {
    for (sin, cos, number) in turns(13) {
        let out = 0.35 + 0.045 * f32::from(number * 7 % 5);
        let tone = shade(color, 0.7 + 0.15 * f32::from(number % 4));
        it.pipe(
            &[
                at(sin * 0.04, 0.1, cos * 0.04),
                at(sin * out * 0.6, 0.14, cos * out * 0.6),
                at(sin * out - cos * 0.1, 0.03, cos * out + sin * 0.1),
            ],
            0.018,
            5,
            tone,
        );
        leaf(
            it,
            at(sin * out * 0.5, 0.12, cos * out * 0.5),
            at(sin * (out + 0.22), 0.01, cos * (out + 0.22)),
            0.13,
            tone,
        );
        orb(
            it,
            at(sin * out * 0.8, 0.07, cos * out * 0.8),
            at(0.045, 0.045, 0.045),
            6,
            shade(color, 1.7),
        );
    }
    stone(
        it,
        at(0.0, 0.07, 0.0),
        at(0.6, 0.16, 0.5),
        3,
        shade(color, 0.8),
    );
    settle(it);
}

/// Three shells.
pub(crate) fn sea_shells(it: &mut Solid, color: Color) {
    for (x, z, size, tone, turn) in [
        (-0.06, 0.02, 0.06, color, 0.2),
        (0.05, -0.035, 0.045, shade(color, 1.3), -0.5),
        (0.055, 0.055, 0.036, shade(color, 0.7), 1.1),
    ] {
        turned(it, at(x, 0.004, z), (Vec3::Y, turn), |it| {
            for step in 0..9_u8 {
                let angle = |step: u8| -1.15 + 2.3 * f32::from(step) / 9.0;
                let rim = |step: u8, lift: f32| {
                    let (sin, cos) = angle(step).sin_cos();
                    at(sin * size, lift, -cos * size)
                };
                let (a, b) = (rim(step, 0.0), rim(step + 1, 0.0));
                let (sin, cos) = (angle(step) + 0.128).sin_cos();
                let top = at(sin * size * 0.5, size * 0.42, -cos * size * 0.5);
                let root = at(0.0, 0.002, size * 0.25);
                let middle = at(0.0, -0.1, 0.0);
                let tone = shade(tone, if step % 2 == 0 { 1.0 } else { 0.8 });
                it.face_from(middle, &[a, b, top], tone);
                it.face_from(middle, &[a, top, root], tone);
                it.face_from(middle, &[b, top, root], tone);
                it.face(&[b, a, root], CREAM);
                it.face(&[a, b, root], CREAM);
            }
        });
    }
    settle(it);
}

/// A large twisted shell.
pub(crate) fn conch(it: &mut Solid, color: Color) {
    turned(it, at(0.0, 0.075, 0.0), (Vec3::X, FRAC_PI_2), |it| {
        it.turned(
            (at(0.0, -0.14, 0.0), Vec3::Y),
            &[
                (0.0, 0.012),
                (0.08, 0.035),
                (0.16, 0.07),
                (0.2, 0.072),
                (0.205, 0.052),
                (0.235, 0.048),
                (0.24, 0.033),
                (0.262, 0.03),
                (0.266, 0.016),
                (0.29, 0.004),
            ],
            14,
            color,
        );
        for (sin, cos, _) in turns(7) {
            it.turned(
                (at(sin * 0.06, 0.055, cos * 0.06), at(sin, 0.3, cos)),
                &[(0.0, 0.014), (0.03, 0.002)],
                6,
                CREAM,
            );
        }
    });
    orb(
        it,
        at(0.045, 0.06, -0.01),
        at(0.06, 0.1, 0.17),
        9,
        shade(color, 1.25),
    );
    settle(it);
}

/// A starfish.
pub(crate) fn sea_star(it: &mut Solid, color: Color) {
    for (sin, cos, _) in turns(5) {
        let tip = at(sin * 0.11, 0.008, cos * 0.11);
        it.turned(
            (at(0.0, 0.014, 0.0), tip),
            &[(0.0, 0.028), (0.05, 0.02), (0.1, 0.009), (0.115, 0.002)],
            7,
            color,
        );
        for dot in 1..4_u8 {
            let out = 0.026 * f32::from(dot);
            orb(
                it,
                at(sin * out, 0.041 - 0.007 * f32::from(dot), cos * out),
                cube(0.008),
                5,
                CREAM,
            );
        }
    }
    settle(it);
}

/// A message in a bottle.
pub(crate) fn bottle_message(it: &mut Solid, color: Color) {
    it.turned(
        (at(0.0, 0.04, 0.13), -Vec3::Z),
        &[
            (0.0, 0.03),
            (0.006, 0.038),
            (0.16, 0.038),
            (0.19, 0.016),
            (0.24, 0.014),
            (0.243, 0.017),
            (0.255, 0.017),
        ],
        14,
        color,
    );
    it.turned(
        (at(0.0, 0.04, -0.12), -Vec3::Z),
        &[(0.0, 0.012), (0.025, 0.014)],
        9,
        CRUST,
    );
    turned(it, at(0.055, 0.016, 0.02), (Vec3::Y, 0.25), |it| {
        it.turned(
            (at(0.0, 0.0, 0.08), -Vec3::Z),
            &[(0.0, 0.015), (0.16, 0.015)],
            9,
            CREAM,
        );
        it.turned(
            (at(0.0, 0.0, 0.008), -Vec3::Z),
            &[(0.0, 0.017), (0.012, 0.017)],
            9,
            RED,
        );
    });
    settle(it);
}

/// Ribs of a whale.
pub(crate) fn whale_bones(it: &mut Solid, color: Color) {
    for rib in 0..5_u8 {
        let z = -1.1 + 0.55 * f32::from(rib);
        let high = 1.5 - 0.14 * (f32::from(rib) - 1.5).powi(2);
        for side in [-1.0_f32, 1.0] {
            it.pipe(
                &[
                    at(side * 0.9, -0.03, z),
                    at(side * 1.02, high * 0.5, z + 0.04),
                    at(side * 0.72, high * 0.88, z + 0.1),
                    at(side * 0.25, high, z + 0.16),
                ],
                0.045,
                7,
                shade(color, 0.9 + 0.06 * f32::from(rib % 3)),
            );
        }
        stone(it, at(0.0, 0.1, z), at(0.34, 0.24, 0.36), rib, color);
    }
    settle(it);
}

/// Glass floats in a net.
pub(crate) fn glass_floats(it: &mut Solid, color: Color) {
    for (x, y, z, size, tone) in [
        (-0.13, 0.11, 0.0, 0.22, color),
        (0.11, 0.09, 0.06, 0.18, shade(color, 1.5)),
        (0.03, 0.07, -0.13, 0.14, BLUE),
    ] {
        orb(it, at(x, y, z), cube(size), 14, tone);
        for axis in [Vec3::X, Vec3::Z, Vec3::Y] {
            ring(it, at(x, y, z), axis, size * 0.505, 0.005, CREAM);
        }
        orb(it, at(x, y + size * 0.51, z), cube(0.025), 6, CREAM);
    }
    it.pipe(
        &[
            at(-0.13, 0.225, 0.0),
            at(0.0, 0.03, 0.17),
            at(0.18, 0.012, 0.2),
            at(0.3, 0.012, 0.1),
        ],
        0.008,
        5,
        CREAM,
    );
    settle(it);
}

/// A turtle made of sand.
pub(crate) fn sand_turtle(it: &mut Solid, color: Color) {
    orb(it, at(0.0, 0.1, 0.0), at(0.9, 0.56, 1.05), 16, color);
    for (x, z, n) in [
        (0.0, 0.0, 6_u8),
        (0.0, 0.3, 5),
        (0.0, -0.3, 5),
        (0.25, 0.12, 5),
        (-0.25, 0.12, 5),
        (0.24, -0.18, 5),
        (-0.24, -0.18, 5),
    ] {
        let lift = 0.1
            + 0.28
                * (1.0 - (x / 0.45_f32).powi(2) - (z / 0.525_f32).powi(2))
                    .max(0.0)
                    .sqrt();
        it.turned(
            (at(x, lift - 0.03, z), at(x * 1.5, 1.0, z * 1.2)),
            &[(0.0, 0.11), (0.045, 0.09)],
            u32::from(n),
            shade(color, 0.82),
        );
    }
    orb(it, at(0.0, 0.14, -0.66), at(0.24, 0.24, 0.34), 11, color);
    for x in [-0.07, 0.07] {
        orb(it, at(x, 0.21, -0.76), cube(0.04), 6, DARK);
    }
    for (x, z) in corners(0.48, 0.42) {
        turned(
            it,
            at(x, 0.04, z),
            (Vec3::Y, if x * z > 0.0 { 0.6 } else { -0.6 }),
            |it| orb(it, Vec3::ZERO, at(0.44, 0.14, 0.22), 9, color),
        );
    }
    for it_x in [-0.2, 0.15] {
        orb(it, at(it_x, 0.03, 0.62), at(0.1, 0.05, 0.08), 6, WHITE);
    }
    settle(it);
}
