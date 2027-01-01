//! To sit and lie on at a beach.

use super::bits::{
    BLUE, CREAM, CRUST, DARK, ORANGE, RED, YELLOW, corners, cube, cushion, drum, each, fan,
    label_side, orb, oval, parasol, patch, rod, settle, slab, turned, turns, two_sided, upright,
};
use super::{STEEL, WHITE, WOOD, at};
use crate::solid::{Color, Solid, round, shade};
use ow_math::Vec3;

/// Two loungers under a parasol.
pub(crate) fn lounger_pair(it: &mut Solid, color: Color) {
    for side in [-1.0_f32, 1.0] {
        let x = side * 0.72;
        for z in [-0.75, 0.55] {
            for out in [-0.27, 0.27] {
                rod(it, at(x + out, 0.0, z), at(x + out, 0.3, z), 0.022, WOOD);
            }
        }
        slab(it, at(x, 0.31, -0.15), at(0.64, 0.06, 1.5), WOOD);
        cushion(it, at(x, 0.38, -0.2), at(0.58, 0.09, 1.35), WHITE);
        turned(it, at(x, 0.56, 0.76), (Vec3::X, -0.75), |it| {
            slab(it, at(0.0, -0.05, 0.0), at(0.64, 0.05, 0.68), WOOD);
            cushion(it, Vec3::ZERO, at(0.58, 0.09, 0.66), WHITE);
            cushion(it, at(0.0, 0.08, 0.2), at(0.42, 0.08, 0.2), color);
        });
    }
    fan(
        it,
        at(-0.72, 0.43, -0.3),
        &[(-0.27, -0.4), (0.27, -0.4), (0.27, 0.4), (-0.27, 0.4)],
        0.016,
        color,
    );
    slab(it, at(0.0, 0.32, 0.25), at(0.42, 0.04, 0.42), WOOD);
    rod(it, at(0.0, 0.0, 0.25), at(0.0, 2.45, 0.25), 0.03, WOOD);
    upright(
        it,
        at(0.12, 0.34, 0.14),
        &[(0.0, 0.03), (0.13, 0.036)],
        10,
        ORANGE,
    );
    parasol(it, at(0.0, 2.5, 0.25), (1.35, 0.45), (color, WHITE));
    settle(it);
}

/// A cabana with curtains.
pub(crate) fn beach_cabana(it: &mut Solid, color: Color) {
    for (x, z) in corners(1.0, 0.9) {
        slab(it, at(x, 1.1, z), at(0.09, 2.2, 0.09), WOOD);
        for step in 0..3_u8 {
            let y = 0.3 + 0.75 * f32::from(step);
            let wide = [0.13, 0.09, 0.16][usize::from(step)];
            it.turned(
                (at(x * 0.95, y - 0.25, z * 0.93), Vec3::Y),
                &[
                    (0.0, wide),
                    (0.38, 0.08),
                    (
                        [0.75, 0.75, 0.6][usize::from(step)],
                        [0.09, 0.16, 0.14][usize::from(step)],
                    ),
                ],
                9,
                color,
            );
        }
    }
    two_sided(
        it,
        &[
            at(-1.0, 2.15, 0.9),
            at(1.0, 2.15, 0.9),
            at(1.0, 0.1, 0.9),
            at(-1.0, 0.1, 0.9),
        ],
        shade(color, 0.9),
    );
    for (x, z) in [(0.0_f32, 1.0_f32), (0.0, -1.0), (1.0, 0.0), (-1.0, 0.0)] {
        let (a, b) = (
            at(x * 1.1 + z * 1.1, 2.2, z * 1.0 - x * 1.0),
            at(x * 1.1 - z * 1.1, 2.2, z * 1.0 + x * 1.0),
        );
        two_sided(it, &[at(0.0, 2.75, 0.0), a, b], color);
        two_sided(it, &[a, a - Vec3::Y * 0.2, b - Vec3::Y * 0.2, b], BLUE);
    }
    slab(it, at(0.0, 0.18, 0.1), at(1.85, 0.24, 1.5), WOOD);
    cushion(it, at(0.0, 0.38, 0.1), at(1.8, 0.18, 1.45), WHITE);
    for (x, _, number) in each(3, 1) {
        turned(it, at(x * 0.55, 0.6, 0.66), (Vec3::X, -0.3), |it| {
            cushion(
                it,
                Vec3::ZERO,
                at(0.46, 0.34, 0.14),
                if number == 1 { BLUE } else { YELLOW },
            )
        });
    }
    settle(it);
}

/// A parasol of straw.
pub(crate) fn straw_parasol(it: &mut Solid, color: Color) {
    upright(it, Vec3::ZERO, &[(0.0, 0.06), (2.5, 0.045)], 10, WOOD);
    for (y, low, high, tone) in [
        (1.95, 1.35, 0.95, 0.85),
        (2.15, 1.05, 0.55, 1.0),
        (2.38, 0.65, 0.04, 1.12),
    ] {
        it.turned(
            (at(0.0, y, 0.0), Vec3::Y),
            &[(0.0, low), (0.02, low), (0.38, high)],
            20,
            shade(color, tone),
        );
    }
    for (sin, cos, number) in turns(24) {
        let long = 0.16 + 0.05 * f32::from(number % 3);
        two_sided(
            it,
            &[
                at(sin * 1.33 - cos * 0.1, 1.98, cos * 1.33 + sin * 0.1),
                at(sin * 1.33 + cos * 0.1, 1.98, cos * 1.33 - sin * 0.1),
                at(sin * 1.4, 1.98 - long, cos * 1.4),
            ],
            shade(color, 0.7 + 0.1 * f32::from(number % 4)),
        );
    }
    orb(
        it,
        at(0.0, 2.76, 0.0),
        at(0.16, 0.14, 0.16),
        8,
        shade(color, 0.7),
    );
    drum(it, at(0.0, 0.55, 0.0), (0.32, 0.04), WOOD);
    settle(it);
}

/// A wicker beach chair with a hood.
pub(crate) fn hooded_beach_chair(it: &mut Solid, color: Color) {
    for side in [-1.0_f32, 1.0] {
        slab(it, at(side * 0.6, 0.45, 0.05), at(0.08, 0.9, 0.85), WHITE);
        label_side(it, side * 0.642, (0.45, 0.05), (0.6, 0.5), color);
    }
    slab(it, at(0.0, 0.25, 0.05), at(1.15, 0.42, 0.75), WHITE);
    cushion(it, at(0.0, 0.5, 0.0), at(1.08, 0.13, 0.66), color);
    turned(it, at(0.0, 0.88, 0.4), (Vec3::X, -0.14), |it| {
        slab(it, at(0.0, 0.1, 0.06), at(1.18, 1.0, 0.06), WHITE);
        for (x, _, number) in each(6, 1) {
            cushion(
                it,
                at(x * 0.18, 0.08, 0.0),
                at(0.175, 0.9, 0.09),
                if number % 2 == 0 { color } else { CREAM },
            );
        }
    });
    it.pipe(
        &[
            at(0.0, 1.38, 0.5),
            at(0.0, 1.62, 0.3),
            at(0.0, 1.68, 0.0),
            at(0.0, 1.6, -0.3),
            at(0.0, 1.42, -0.52),
        ],
        0.03,
        6,
        WHITE,
    );
    let roof = [
        (1.38_f32, 0.5_f32),
        (1.62, 0.3),
        (1.68, 0.0),
        (1.6, -0.3),
        (1.42, -0.52),
    ];
    for (number, pair) in roof.windows(2).enumerate() {
        let [(y, z), (to_y, to_z)] = *pair else {
            continue;
        };
        let tone = if number % 2 == 0 { color } else { CREAM };
        two_sided(
            it,
            &[
                at(-0.63, y, z),
                at(0.63, y, z),
                at(0.63, to_y, to_z),
                at(-0.63, to_y, to_z),
            ],
            tone,
        );
        for side in [-0.63, 0.63] {
            two_sided(
                it,
                &[at(side, 0.9, 0.1), at(side, y, z), at(side, to_y, to_z)],
                WHITE,
            );
        }
    }
    slab(it, at(0.0, 0.16, -0.45), at(1.0, 0.1, 0.3), WOOD);
    settle(it);
}

/// A low beach chair.
pub(crate) fn low_beach_chair(it: &mut Solid, color: Color) {
    for side in [-1.0_f32, 1.0] {
        rod(
            it,
            at(side * 0.28, 0.02, -0.3),
            at(side * 0.28, 0.02, 0.32),
            0.014,
            STEEL,
        );
        rod(
            it,
            at(side * 0.28, 0.02, -0.28),
            at(side * 0.28, 0.42, -0.22),
            0.014,
            STEEL,
        );
        rod(
            it,
            at(side * 0.28, 0.02, 0.3),
            at(side * 0.28, 0.42, 0.24),
            0.014,
            STEEL,
        );
        slab(it, at(side * 0.28, 0.44, 0.0), at(0.06, 0.03, 0.56), WOOD);
        rod(
            it,
            at(side * 0.25, 0.2, 0.18),
            at(side * 0.25, 0.85, 0.52),
            0.014,
            STEEL,
        );
        rod(
            it,
            at(side * 0.25, 0.26, -0.26),
            at(side * 0.25, 0.18, 0.2),
            0.014,
            STEEL,
        );
    }
    for step in 0..5_u8 {
        let share = (f32::from(step) + 0.5) / 5.0;
        let tone = if step % 2 == 0 { color } else { WHITE };
        turned(
            it,
            at(0.0, 0.26 - 0.08 * share, -0.26 + 0.46 * share),
            (Vec3::X, 0.17),
            |it| slab(it, Vec3::ZERO, at(0.5, 0.012, 0.096), tone),
        );
        turned(
            it,
            at(0.0, 0.22 + 0.63 * share, 0.19 + 0.33 * share),
            (Vec3::X, 0.48),
            |it| slab(it, Vec3::ZERO, at(0.5, 0.142, 0.012), tone),
        );
    }
    cushion(it, at(0.0, 0.79, 0.46), at(0.34, 0.12, 0.07), WHITE);
    settle(it);
}

/// A towel with a bag and a book.
pub(crate) fn towel_and_bag(it: &mut Solid, color: Color) {
    for (_, z, number) in each(1, 8) {
        fan(
            it,
            at(0.0, 0.012, z * 0.225),
            &[
                (-0.42, -0.1125),
                (0.42, -0.1125),
                (0.42, 0.1125),
                (-0.42, 0.1125),
            ],
            0.02,
            if number % 2 == 0 { color } else { WHITE },
        );
    }
    it.bar(
        at(-0.3, 0.075, 0.72),
        at(0.3, 0.075, 0.72),
        0.065,
        11,
        YELLOW,
    );
    it.turned(
        (at(0.68, 0.0, 0.5), Vec3::Y),
        &[
            (0.0, 0.14),
            (0.05, 0.17),
            (0.32, 0.2),
            (0.32, 0.18),
            (0.2, 0.16),
        ],
        14,
        CRUST,
    );
    for z in [-0.1, 0.1] {
        it.pipe(
            &[
                at(0.55, 0.3, 0.5 + z),
                at(0.6, 0.48, 0.5 + z),
                at(0.76, 0.48, 0.5 + z),
                at(0.81, 0.3, 0.5 + z),
            ],
            0.012,
            6,
            WOOD,
        );
    }
    upright(
        it,
        at(0.66, 0.2, 0.46),
        &[(0.0, 0.03), (0.15, 0.03), (0.17, 0.014), (0.2, 0.014)],
        9,
        ORANGE,
    );
    turned(it, at(0.12, 0.04, -0.3), (Vec3::Y, 0.4), |it| {
        slab(it, Vec3::ZERO, at(0.16, 0.03, 0.22), RED);
        patch(it, (0.0, -0.04), 0.0165, (0.1, 0.05), WHITE);
    });
    for side in [-1.0_f32, 1.0] {
        turned(
            it,
            at(0.62 + side * 0.06, 0.018, -0.35),
            (Vec3::Y, side * 0.2),
            |it| {
                fan(it, Vec3::ZERO, &oval(0.045, 0.13), 0.022, ORANGE);
                it.pipe(
                    &[
                        at(-0.035, 0.01, 0.0),
                        at(0.0, 0.045, -0.05),
                        at(0.035, 0.01, 0.0),
                    ],
                    0.006,
                    5,
                    WHITE,
                );
            },
        );
    }
    settle(it);
}

/// A sail for shade on poles.
pub(crate) fn sun_shelter(it: &mut Solid, color: Color) {
    let tops = [
        at(-1.5, 2.1, -1.2),
        at(1.5, 1.7, -1.2),
        at(1.5, 2.1, 1.2),
        at(-1.5, 1.7, 1.2),
    ];
    for top in tops {
        rod(
            it,
            at(top.x * 1.06, 0.0, top.z * 1.06),
            top + Vec3::Y * 0.1,
            0.028,
            WOOD,
        );
        rod(it, top, at(top.x * 1.5, 0.02, top.z * 1.5), 0.005, CREAM);
        orb(
            it,
            at(top.x * 1.5, 0.06, top.z * 1.5),
            at(0.26, 0.14, 0.26),
            8,
            CREAM,
        );
    }
    let side = |from: Vec3, to: Vec3, share: f32| from + (to - from) * share;
    const PARTS: u8 = 4;
    let spot = |u: u8, v: u8| {
        let (u, v) = (
            f32::from(u) / f32::from(PARTS),
            f32::from(v) / f32::from(PARTS),
        );
        let sag = 0.1 * (u * (1.0 - u) + v * (1.0 - v));
        let pull = at(
            (0.5 - u) * v * (1.0 - v) * 0.8,
            -sag,
            (0.5 - v) * u * (1.0 - u) * 0.8,
        );
        side(side(tops[0], tops[1], u), side(tops[3], tops[2], u), v) + pull
    };
    for (_, _, number) in each(PARTS, PARTS) {
        let (u, v) = (number % PARTS, number / PARTS);
        let [a, b, c, d] = [
            spot(u, v),
            spot(u + 1, v),
            spot(u + 1, v + 1),
            spot(u, v + 1),
        ];
        two_sided(it, &[a, b, c], color);
        two_sided(it, &[a, c, d], color);
    }
    settle(it);
}

/// An air bed for the water.
pub(crate) fn air_bed(it: &mut Solid, color: Color) {
    for (x, _, number) in each(5, 1) {
        it.bar(
            at(x * 0.145, 0.09, -0.62),
            at(x * 0.145, 0.09, 0.95),
            0.085,
            10,
            if number % 2 == 0 { color } else { WHITE },
        );
    }
    for z in [-0.66, 0.98] {
        it.bar(at(-0.36, 0.09, z), at(0.36, 0.09, z), 0.08, 10, color);
    }
    it.bar(at(-0.34, 0.14, 0.82), at(0.34, 0.14, 0.82), 0.1, 10, color);
    upright(
        it,
        at(0.3, 0.16, 0.86),
        &[(0.0, 0.014), (0.05, 0.012)],
        7,
        WHITE,
    );
    settle(it);
}

/// A swim ring like a flamingo.
pub(crate) fn swim_ring(it: &mut Solid, color: Color) {
    it.hoop(
        &round(at(0.0, 0.17, 0.0), Vec3::Y, (0.42, 0.42), 24),
        0.16,
        12,
        color,
    );
    it.pipe(
        &[
            at(0.0, 0.2, -0.44),
            at(0.0, 0.5, -0.6),
            at(0.0, 0.78, -0.5),
            at(0.0, 0.95, -0.48),
            at(0.0, 1.03, -0.6),
        ],
        0.085,
        10,
        color,
    );
    orb(it, at(0.0, 1.0, -0.62), at(0.2, 0.2, 0.24), 10, color);
    it.turned(
        (at(0.0, 0.98, -0.72), at(0.0, -0.6, -0.8)),
        &[(0.0, 0.055), (0.1, 0.045), (0.11, 0.045)],
        8,
        WHITE,
    );
    it.turned(
        (at(0.0, 0.915, -0.807), at(0.0, -0.9, -0.5)),
        &[(0.0, 0.045), (0.1, 0.008)],
        8,
        DARK,
    );
    for side in [-1.0_f32, 1.0] {
        orb(it, at(side * 0.09, 1.03, -0.67), cube(0.035), 7, DARK);
        turned(it, at(side * 0.5, 0.3, 0.1), (Vec3::Z, side * -0.4), |it| {
            orb(it, Vec3::ZERO, at(0.14, 0.34, 0.5), 9, shade(color, 1.15))
        });
    }
    it.turned(
        (at(0.0, 0.25, 0.5), at(0.0, 0.7, 0.6)),
        &[(0.0, 0.12), (0.25, 0.02)],
        8,
        color,
    );
    settle(it);
}
