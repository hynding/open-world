//! For museums, clinics and sport.

use super::bits::{
    BLUE, BRASS, CONCRETE, CREAM, CRUST, DARK, GREEN, ORANGE, RED, WALNUT, YELLOW, cube, cushion,
    drum, each, knob, label, orb, ring, rod, settle, slab, stone_as, turned, turns, upright,
};
use super::{IRON, RUBBER, STEEL, WHITE, WOOD, at};
use crate::glow::GLOW;
use crate::solid::{Color, Solid, shade};
use ow_math::Vec3;
use std::f32::consts::FRAC_PI_2;

/// The skull of a dinosaur.
pub(crate) fn dinosaur_skull(it: &mut Solid, color: Color) {
    slab(it, at(0.0, 0.2, 0.0), at(0.7, 0.4, 1.1), WALNUT);
    label(it, (0.0, 0.25), -0.552, (0.3, 0.12), BRASS);
    rod(it, at(0.0, 0.4, 0.1), at(0.0, 0.85, 0.1), 0.02, IRON);
    it.turned(
        (at(0.0, 1.0, 0.42), at(0.0, -0.05, -1.0)),
        &[
            (0.0, 0.16),
            (0.12, 0.23),
            (0.35, 0.2),
            (0.6, 0.15),
            (0.82, 0.11),
            (0.9, 0.05),
        ],
        12,
        color,
    );
    turned(it, at(0.0, 0.74, 0.4), (Vec3::X, -0.22), |it| {
        for side in [-1.0_f32, 1.0] {
            it.bar(
                at(side * 0.15, 0.0, 0.0),
                at(side * 0.07, 0.0, -0.85),
                0.04,
                8,
                color,
            );
            for tooth in 0..7_u8 {
                let share = f32::from(tooth) / 7.0;
                it.turned(
                    (
                        at(side * (0.12 - 0.05 * share), 0.03, -0.3 - 0.52 * share),
                        Vec3::Y,
                    ),
                    &[(0.0, 0.016), (0.1, 0.002)],
                    6,
                    CREAM,
                );
            }
        }
        orb(it, at(0.0, 0.0, -0.84), at(0.17, 0.08, 0.1), 8, color);
    });
    for side in [-1.0_f32, 1.0] {
        orb(
            it,
            at(side * 0.17, 1.08, 0.18),
            at(0.1, 0.14, 0.15),
            9,
            DARK,
        );
        orb(
            it,
            at(side * 0.14, 1.0, -0.12),
            at(0.08, 0.1, 0.16),
            8,
            DARK,
        );
        orb(
            it,
            at(side * 0.07, 1.04, -0.42),
            at(0.05, 0.06, 0.08),
            7,
            DARK,
        );
        orb(
            it,
            at(side * 0.12, 1.2, 0.16),
            at(0.08, 0.06, 0.16),
            8,
            color,
        );
        for tooth in 0..9_u8 {
            let share = f32::from(tooth) / 9.0;
            it.turned(
                (
                    at(
                        side * (0.16 - 0.1 * share),
                        0.87 - 0.005 * share,
                        -0.02 - 0.42 * share,
                    ),
                    -Vec3::Y,
                ),
                &[(0.0, 0.02), (0.13 - 0.05 * share, 0.002)],
                6,
                CREAM,
            );
        }
    }
    settle(it);
}

/// A suit of armor.
pub(crate) fn suit_of_armor(it: &mut Solid, color: Color) {
    slab(it, at(0.0, 0.05, 0.0), at(0.7, 0.1, 0.55), WALNUT);
    for side in [-1.0_f32, 1.0] {
        orb(
            it,
            at(side * 0.11, 0.14, -0.06),
            at(0.11, 0.1, 0.28),
            9,
            color,
        );
        upright(
            it,
            at(side * 0.11, 0.15, 0.0),
            &[(0.0, 0.05), (0.25, 0.065), (0.4, 0.055)],
            11,
            color,
        );
        orb(
            it,
            at(side * 0.11, 0.56, -0.02),
            at(0.15, 0.14, 0.15),
            9,
            shade(color, 1.2),
        );
        upright(
            it,
            at(side * 0.105, 0.58, 0.0),
            &[(0.0, 0.065), (0.3, 0.09)],
            11,
            color,
        );
        orb(
            it,
            at(side * 0.25, 1.4, 0.0),
            at(0.2, 0.18, 0.2),
            11,
            shade(color, 1.2),
        );
        it.turned(
            (at(side * 0.27, 1.38, 0.0), at(side * 0.06, -0.3, -0.02)),
            &[(0.0, 0.055), (0.28, 0.05)],
            10,
            color,
        );
        orb(
            it,
            at(side * 0.33, 1.09, -0.02),
            cube(0.12),
            9,
            shade(color, 1.2),
        );
        it.turned(
            (at(side * 0.33, 1.08, -0.02), at(0.02 * side, -0.22, -0.16)),
            &[(0.0, 0.045), (0.24, 0.06)],
            10,
            color,
        );
        orb(
            it,
            at(side * 0.35, 0.88, -0.18),
            at(0.09, 0.11, 0.1),
            8,
            IRON,
        );
    }
    upright(
        it,
        at(0.0, 0.86, 0.0),
        &[
            (0.0, 0.21),
            (0.1, 0.17),
            (0.16, 0.16),
            (0.4, 0.21),
            (0.55, 0.18),
            (0.6, 0.08),
        ],
        16,
        color,
    );
    for y in [0.9, 0.97] {
        ring(it, at(0.0, y, 0.0), Vec3::Y, 0.2, 0.008, BRASS);
    }
    upright(
        it,
        at(0.0, 1.45, 0.0),
        &[
            (0.0, 0.08),
            (0.05, 0.11),
            (0.18, 0.12),
            (0.28, 0.09),
            (0.33, 0.02),
        ],
        14,
        color,
    );
    it.turned(
        (at(0.0, 1.6, -0.06), -Vec3::Z),
        &[(0.0, 0.09), (0.08, 0.03)],
        10,
        shade(color, 1.15),
    );
    label(it, (0.0, 1.65), -0.12, (0.15, 0.015), DARK);
    it.pipe(
        &[
            at(0.0, 1.78, 0.0),
            at(0.0, 1.92, 0.06),
            at(0.0, 1.9, 0.18),
            at(0.0, 1.74, 0.24),
        ],
        0.028,
        7,
        RED,
    );
    rod(it, at(0.38, 0.1, -0.22), at(0.38, 2.0, -0.22), 0.014, WOOD);
    it.plate(
        at(0.38, 2.08, -0.22),
        &[
            (-0.05, -0.1),
            (0.05, -0.1),
            (0.06, 0.0),
            (0.0, 0.17),
            (-0.06, 0.0),
        ],
        0.016,
        (STEEL, STEEL),
    );
    settle(it);
}

/// The coffin of a pharaoh.
pub(crate) fn sarcophagus(it: &mut Solid, color: Color) {
    slab(it, at(0.0, 0.05, 0.05), at(0.85, 0.1, 0.6), CONCRETE);
    let body = [
        (-0.16, -0.95),
        (0.16, -0.95),
        (0.2, -0.75),
        (0.3, 0.2),
        (0.33, 0.45),
        (0.2, 0.62),
        (0.19, 0.85),
        (0.1, 0.97),
        (-0.1, 0.97),
        (-0.19, 0.85),
        (-0.2, 0.62),
        (-0.33, 0.45),
        (-0.3, 0.2),
        (-0.2, -0.75),
    ];
    it.plate(at(0.0, 1.05, 0.08), &body, 0.3, (color, shade(color, 0.7)));
    let small: Vec<(f32, f32)> = body.iter().map(|(x, y)| (x * 0.88, y * 0.95)).collect();
    it.plate(at(0.0, 1.05, -0.09), &small, 0.06, (color, color));
    orb(
        it,
        at(0.0, 1.84, -0.12),
        at(0.22, 0.3, 0.16),
        12,
        [0.55, 0.33, 0.12, 1.0],
    );
    for side in [-1.0_f32, 1.0] {
        for stripe in 0..5_u8 {
            slab(
                it,
                at(side * 0.145, 1.62 + 0.07 * f32::from(stripe), -0.12),
                at(0.055, 0.035, 0.05),
                BLUE,
            );
        }
        orb(
            it,
            at(side * 0.045, 1.87, -0.195),
            at(0.045, 0.022, 0.015),
            7,
            DARK,
        );
        it.bar(
            at(side * 0.24, 1.34, -0.13),
            at(-side * 0.06, 1.42, -0.16),
            0.035,
            8,
            color,
        );
        it.bar(
            at(-side * 0.06, 1.42, -0.16),
            at(-side * 0.14, 1.6, -0.16),
            0.014,
            6,
            if side > 0.0 { BLUE } else { RED },
        );
    }
    rod(it, at(0.0, 1.72, -0.18), at(0.0, 1.55, -0.2), 0.02, BLUE);
    for row in 0..6_u8 {
        label(
            it,
            (0.0, 1.15 - 0.15 * f32::from(row)),
            -0.1225,
            (0.4 - 0.03 * f32::from(row), 0.045),
            if row % 2 == 0 { BLUE } else { RED },
        );
    }
    settle(it);
}

/// A tall model of a rocket.
pub(crate) fn model_rocket(it: &mut Solid, color: Color) {
    drum(it, Vec3::ZERO, (0.5, 0.12), DARK);
    for (sin, cos, _) in turns(4) {
        it.turned(
            (at(sin * 0.1, 0.34, cos * 0.1), -Vec3::Y),
            &[(0.0, 0.03), (0.13, 0.065)],
            10,
            STEEL,
        );
    }
    rod(it, at(0.0, 0.1, 0.0), at(0.0, 0.5, 0.0), 0.03, IRON);
    upright(
        it,
        at(0.0, 0.32, 0.0),
        &[
            (0.0, 0.19),
            (1.0, 0.19),
            (1.12, 0.14),
            (1.7, 0.14),
            (1.78, 0.1),
            (2.0, 0.09),
            (2.16, 0.02),
            (2.3, 0.012),
        ],
        18,
        color,
    );
    for y in [0.9, 1.26, 1.9] {
        let r = if y < 1.3 { 0.192 } else { 0.142 };
        drum(it, at(0.0, y, 0.0), (r, 0.07), DARK);
    }
    for (sin, cos, _) in turns(4) {
        let turn = (-sin).atan2(-cos);
        turned(it, Vec3::ZERO, (Vec3::Y, turn), |it| {
            it.block(at(0.0, 0.75, -0.191), at(0.05, 0.4, 0.006), RED);
            turned(it, Vec3::ZERO, (Vec3::Y, FRAC_PI_2 * 0.5), |it| {
                turned(it, at(0.0, 0.0, -0.18), (Vec3::Y, FRAC_PI_2), |it| {
                    it.plate(
                        at(0.0, 0.42, 0.0),
                        &[(0.0, -0.1), (0.17, -0.1), (0.12, 0.05), (0.0, 0.18)],
                        0.015,
                        (color, color),
                    )
                })
            });
        });
    }
    settle(it);
}

/// The suit of an astronaut.
pub(crate) fn space_suit(it: &mut Solid, color: Color) {
    drum(it, Vec3::ZERO, (0.42, 0.1), DARK);
    for side in [-1.0_f32, 1.0] {
        it.bevelled(
            at(side * 0.13, 0.17, -0.04),
            at(0.17, 0.14, 0.32),
            0.04,
            CONCRETE,
        );
        upright(
            it,
            at(side * 0.13, 0.2, 0.0),
            &[
                (0.0, 0.1),
                (0.3, 0.1),
                (0.34, 0.085),
                (0.38, 0.11),
                (0.7, 0.13),
            ],
            12,
            color,
        );
        it.turned(
            (at(side * 0.24, 1.5, 0.0), at(side * 0.2, -0.45, -0.05)),
            &[
                (0.0, 0.1),
                (0.3, 0.09),
                (0.33, 0.075),
                (0.36, 0.085),
                (0.56, 0.075),
            ],
            12,
            color,
        );
        orb(
            it,
            at(side * 0.49, 0.95, -0.06),
            at(0.13, 0.17, 0.13),
            9,
            CONCRETE,
        );
        ring(it, at(side * 0.13, 0.75, 0.0), Vec3::Y, 0.125, 0.012, RED);
    }
    upright(
        it,
        at(0.0, 0.85, 0.0),
        &[
            (0.0, 0.2),
            (0.2, 0.22),
            (0.5, 0.25),
            (0.68, 0.18),
            (0.72, 0.14),
        ],
        16,
        color,
    );
    it.bevelled(at(0.0, 1.3, 0.27), at(0.48, 0.72, 0.24), 0.05, color);
    it.bevelled(at(0.0, 1.28, -0.25), at(0.26, 0.2, 0.1), 0.02, CONCRETE);
    for (x, tone) in [(-0.07, RED), (0.0, BLUE), (0.07, YELLOW)] {
        knob(it, (x, 1.3), -0.3, 0.018, tone);
    }
    it.pipe(
        &[
            at(-0.1, 1.2, -0.27),
            at(-0.24, 1.1, -0.26),
            at(-0.3, 1.2, -0.1),
            at(-0.24, 1.25, 0.16),
        ],
        0.018,
        7,
        BLUE,
    );
    ring(it, at(0.0, 1.57, 0.0), Vec3::Y, 0.15, 0.018, STEEL);
    orb(it, at(0.0, 1.74, 0.0), cube(0.38), 16, color);
    orb(
        it,
        at(0.0, 1.75, -0.05),
        at(0.32, 0.27, 0.32),
        14,
        [0.62, 0.4, 0.08, 1.0],
    );
    settle(it);
}

/// A meteorite on a stand.
pub(crate) fn meteorite(it: &mut Solid, color: Color) {
    slab(it, at(0.0, 0.4, 0.0), at(0.5, 0.8, 0.5), WHITE);
    slab(it, at(0.0, 0.82, 0.0), at(0.56, 0.04, 0.56), DARK);
    label(it, (0.0, 0.62), -0.252, (0.26, 0.14), BRASS);
    stone_as(
        it,
        at(0.0, 1.07, 0.0),
        at(0.5, 0.42, 0.42),
        (9, 14, 0.2),
        color,
    );
    for (sin, cos, number) in turns(9) {
        orb(
            it,
            at(sin * 0.19, 1.0 + 0.04 * f32::from(number % 4), cos * 0.16),
            cube(0.05),
            6,
            CRUST,
        );
    }
    settle(it);
}

/// Butterflies behind glass.
pub(crate) fn butterfly_case(it: &mut Solid, color: Color) {
    slab(it, at(0.0, 0.3, 0.0), at(0.8, 0.6, 0.045), color);
    label(it, (0.0, 0.3), -0.0235, (0.72, 0.52), CREAM);
    for (x, y, number) in each(4, 3) {
        let (middle, tone) = (
            at(x * 0.17, 0.3 + y * 0.165, -0.03),
            [
                [0.05, 0.25, 0.6, 1.0],
                ORANGE,
                YELLOW,
                [0.3, 0.05, 0.3, 1.0],
                GREEN,
            ][usize::from((number * 3) % 5)],
        );
        for side in [-1.0_f32, 1.0] {
            it.face_from(
                middle + Vec3::Z,
                &[
                    middle,
                    middle + at(side * 0.065, 0.05, -0.006),
                    middle + at(side * 0.06, 0.0, -0.006),
                ],
                tone,
            );
            it.face_from(
                middle + Vec3::Z,
                &[
                    middle,
                    middle + at(side * 0.055, -0.005, -0.006),
                    middle + at(side * 0.035, -0.055, -0.006),
                ],
                shade(tone, 0.7),
            );
        }
        it.bar(
            middle + at(0.0, 0.028, -0.004),
            middle - at(0.0, 0.032, 0.004),
            0.005,
            5,
            DARK,
        );
    }
    for x in [-0.4, 0.4] {
        slab(it, at(x * 0.97, 0.3, -0.025), at(0.03, 0.58, 0.02), color);
    }
    settle(it);
}

/// The chair of a dentist.
pub(crate) fn dentist_chair(it: &mut Solid, color: Color) {
    it.bevelled(at(0.0, 0.06, 0.1), at(0.5, 0.12, 0.75), 0.03, WHITE);
    it.bevelled(at(0.0, 0.28, 0.12), at(0.28, 0.35, 0.34), 0.04, WHITE);
    cushion(it, at(0.0, 0.52, 0.0), at(0.54, 0.13, 0.6), color);
    turned(it, at(0.0, 0.42, -0.58), (Vec3::X, -0.3), |it| {
        cushion(it, Vec3::ZERO, at(0.46, 0.11, 0.65), color)
    });
    turned(it, at(0.0, 0.8, 0.6), (Vec3::X, 0.85), |it| {
        cushion(it, Vec3::ZERO, at(0.5, 0.8, 0.12), color);
        cushion(it, at(0.0, 0.5, -0.02), at(0.26, 0.17, 0.1), color);
    });
    for x in [-0.3, 0.3] {
        cushion(it, at(x, 0.72, 0.15), at(0.08, 0.05, 0.42), DARK);
        rod(it, at(x, 0.5, 0.2), at(x, 0.72, 0.2), 0.02, STEEL);
    }
    rod(it, at(-0.5, 0.0, 0.45), at(-0.5, 1.95, 0.45), 0.03, WHITE);
    it.pipe(
        &[
            at(-0.5, 1.9, 0.45),
            at(-0.3, 2.02, 0.35),
            at(0.0, 1.95, 0.25),
        ],
        0.018,
        7,
        WHITE,
    );
    it.turned(
        (at(0.0, 1.97, 0.25), at(0.0, -1.0, 0.25)),
        &[(0.0, 0.05), (0.03, 0.13), (0.06, 0.13)],
        14,
        WHITE,
    );
    it.turned(
        (at(0.0, 1.91, 0.265), at(0.0, -1.0, 0.25)),
        &[(0.0, 0.09), (0.005, 0.09)],
        12,
        GLOW,
    );
    rod(it, at(-0.5, 1.05, 0.45), at(-0.42, 1.05, -0.1), 0.02, WHITE);
    slab(it, at(-0.4, 1.06, -0.18), at(0.4, 0.03, 0.28), STEEL);
    for (x, _, number) in each(4, 1) {
        rod(
            it,
            at(-0.4 + x * 0.08, 1.085, -0.26),
            at(-0.4 + x * 0.08, 1.085, -0.1),
            0.008,
            if number == 1 { color } else { WHITE },
        );
    }
    settle(it);
}

/// A wall to climb.
pub(crate) fn climbing_wall(it: &mut Solid, color: Color) {
    for (x, lean) in [(-0.9, 0.0_f32), (0.0, 0.1), (0.9, 0.0)] {
        turned(it, at(x, 1.35, 0.0), (Vec3::X, -lean), |it| {
            slab(
                it,
                Vec3::ZERO,
                at(0.9, 2.7, 0.07),
                shade(color, 1.0 - lean * 1.4),
            )
        });
    }
    for (x, y, number) in each(9, 8) {
        let off = f32::from((number % 5) * 2 % 5) * 0.03 - 0.06;
        if (number % 7) * 5 % 7 < 5 {
            let size = 0.1 + 0.02 * f32::from(number % 3);
            let lean = if x.abs() < 1.6 {
                (1.35 + y * 0.32 - 1.35) * 0.1
            } else {
                0.0
            };
            orb(
                it,
                at(x * 0.29 + off, 1.37 + y * 0.32, -0.045 - lean),
                at(size, size * 0.7, 0.1),
                6,
                [RED, YELLOW, GREEN, BLUE, ORANGE][usize::from((number / 2) % 5)],
            );
        }
    }
    for x in [-1.2, 0.0, 1.2] {
        rod(it, at(x, 0.0, 0.75), at(x, 2.4, 0.06), 0.035, WOOD);
    }
    it.bevelled(at(0.0, 0.09, -0.7), at(2.7, 0.18, 1.2), 0.04, BLUE);
    settle(it);
}

/// A spinning bike.
pub(crate) fn spin_bike(it: &mut Solid, color: Color) {
    for z in [-0.5, 0.45] {
        slab(it, at(0.0, 0.04, z), at(0.5, 0.06, 0.07), color);
    }
    it.turned(
        (at(-0.02, 0.36, -0.32), Vec3::X),
        &[(0.0, 0.23), (0.01, 0.24), (0.03, 0.24), (0.04, 0.23)],
        26,
        STEEL,
    );
    it.turned(
        (at(-0.026, 0.36, -0.32), Vec3::X),
        &[(0.0, 0.14), (0.052, 0.14)],
        18,
        color,
    );
    for (a, b) in [
        ((0.05, -0.5), (0.85, -0.3)),
        ((0.05, -0.5), (0.36, 0.02)),
        ((0.36, 0.02), (0.05, 0.45)),
        ((0.36, 0.02), (0.9, 0.24)),
        ((0.75, -0.32), (0.36, 0.02)),
    ] {
        rod(it, at(0.05, a.0, a.1), at(0.05, b.0, b.1), 0.03, RED);
    }
    rod(it, at(0.05, 0.85, 0.22), at(0.05, 1.02, 0.28), 0.018, STEEL);
    it.bevelled(at(0.05, 1.05, 0.28), at(0.16, 0.06, 0.26), 0.025, color);
    rod(it, at(0.05, 0.8, -0.31), at(0.05, 1.1, -0.35), 0.018, STEEL);
    it.pipe(
        &[
            at(-0.17, 1.15, -0.52),
            at(-0.17, 1.12, -0.38),
            at(-0.1, 1.11, -0.34),
            at(0.2, 1.11, -0.34),
            at(0.27, 1.12, -0.38),
            at(0.27, 1.15, -0.52),
        ],
        0.015,
        7,
        RUBBER,
    );
    for side in [-1.0_f32, 1.0] {
        rod(
            it,
            at(0.05 + side * 0.06, 0.36, 0.02),
            at(0.05 + side * 0.08, 0.36 + side * 0.15, 0.02),
            0.012,
            STEEL,
        );
        slab(
            it,
            at(0.05 + side * 0.13, 0.36 + side * 0.15, 0.02),
            at(0.1, 0.025, 0.08),
            RUBBER,
        );
    }
    settle(it);
}

/// A machine to climb stairs on.
pub(crate) fn stair_climber(it: &mut Solid, color: Color) {
    for x in [-0.38, 0.38] {
        turned(it, at(x, 0.0, 0.0), (Vec3::Y, -FRAC_PI_2), |it| {
            it.plate(
                Vec3::ZERO,
                &[
                    (0.7, 0.0),
                    (0.7, 0.35),
                    (-0.25, 1.0),
                    (-0.65, 1.05),
                    (-0.65, 0.0),
                ],
                0.08,
                (color, color),
            )
        });
        it.pipe(
            &[
                at(x, 0.42, 0.62),
                at(x, 0.95, 0.6),
                at(x, 1.55, -0.28),
                at(x, 1.6, -0.5),
            ],
            0.02,
            7,
            STEEL,
        );
    }
    for step in 0..5_u8 {
        let share = f32::from(step);
        slab(
            it,
            at(0.0, 0.2 + 0.19 * share, 0.5 - 0.24 * share),
            at(0.66, 0.035, 0.26),
            STEEL,
        );
        it.block(
            at(0.0, 0.11 + 0.19 * share, 0.385 - 0.24 * share),
            at(0.66, 0.17, 0.02),
            DARK,
        );
    }
    slab(it, at(0.0, 1.35, -0.56), at(0.3, 0.75, 0.1), color);
    it.bevelled(at(0.0, 1.78, -0.52), at(0.55, 0.36, 0.07), 0.02, color);
    it.block(
        at(0.0, 1.8, -0.482),
        at(0.42, 0.24, 0.006),
        [0.1, 0.35, 0.5, 1.0],
    );
    settle(it);
}
