//! Clothes and shoes as shops show them. Each stands on what is under it at zero, its front away
//! from the hand.

use super::{IRON, RUBBER, STEEL, WHITE, WOOD, at, lathe};
use crate::solid::{Color, Solid, round, shade};
use ow_math::{Quat, Vec3};

const SKIN: Color = [0.62, 0.58, 0.52, 1.0];

/// One shoe with its toe away from the hand.
fn shoe(it: &mut Solid, x: f32, shaft: f32, (upper, sole): (Color, Color)) {
    it.bevelled(at(x, 0.012, 0.0), at(0.088, 0.024, 0.28), 0.009, sole);
    it.ball(at(x, 0.045, -0.07), at(0.084, 0.07, 0.14), 10, &|_| upper);
    it.bevelled(at(x, 0.055, 0.05), at(0.076, 0.075, 0.165), 0.022, upper);
    it.turned(
        (at(x, 0.06, 0.075), Vec3::Y),
        &[
            (0.0, 0.04),
            (shaft, 0.043),
            (shaft, 0.035),
            (shaft - 0.02, 0.033),
        ],
        12,
        upper,
    );
    for lace in 0..3_u8 {
        let step = f32::from(lace);
        it.block(
            at(x, 0.082 + 0.006 * step, -0.045 + 0.022 * step),
            at(0.045, 0.004, 0.007),
            WHITE,
        );
    }
}

pub(crate) fn trainers(it: &mut Solid, color: Color) {
    for x in [-0.055, 0.055] {
        shoe(it, x, 0.05, (color, WHITE));
        it.block(at(x, 0.05, 0.03), at(0.088, 0.02, 0.05), WHITE);
    }
}

pub(crate) fn boots(it: &mut Solid, color: Color) {
    for x in [-0.055, 0.055] {
        shoe(it, x, 0.2, (color, RUBBER));
        it.bevelled(at(x, 0.02, 0.105), at(0.084, 0.04, 0.07), 0.006, RUBBER);
    }
}

pub(crate) fn sandals(it: &mut Solid, color: Color) {
    for x in [-0.055, 0.055] {
        let sole: Vec<(f32, f32)> = [
            (-0.036, -0.12),
            (-0.026, 0.0),
            (-0.042, 0.09),
            (-0.02, 0.135),
            (0.02, 0.135),
            (0.042, 0.09),
            (0.026, 0.0),
            (0.036, -0.12),
            (0.0, -0.135),
        ]
        .to_vec();
        it.placed(
            at(x, 0.011, 0.0),
            Quat::from_axis_angle(Vec3::X, -std::f32::consts::FRAC_PI_2),
            |it| {
                it.plate(Vec3::ZERO, &sole, 0.022, (color, shade(color, 0.5)));
            },
        );
        for side in [-1.0_f32, 1.0] {
            it.pipe(
                &[
                    at(x, 0.022, -0.085),
                    at(x + side * 0.02, 0.045, -0.05),
                    at(x + side * 0.034, 0.02, 0.015),
                ],
                0.0055,
                5,
                shade(color, 0.4),
            );
        }
    }
}

/// Jeans folded over a bar with their pockets out.
pub(crate) fn trousers(it: &mut Solid, color: Color) {
    it.bevelled(
        at(0.0, 0.96, 0.0),
        at(0.38, 0.08, 0.1),
        0.02,
        shade(color, 0.8),
    );
    it.bevelled(at(0.0, 0.84, 0.0), at(0.37, 0.2, 0.11), 0.03, color);
    for x in [-1.0_f32, 1.0] {
        it.placed(
            at(x * 0.095, 0.4, 0.0),
            Quat::from_axis_angle(Vec3::Z, x * 0.02),
            |it| {
                it.bevelled(Vec3::ZERO, at(0.165, 0.8, 0.09), 0.03, color);
                it.bevelled(
                    at(0.0, -0.38, 0.0),
                    at(0.17, 0.03, 0.095),
                    0.012,
                    shade(color, 1.4),
                );
                it.block(
                    at(x * 0.081, 0.0, 0.0),
                    at(0.004, 0.78, 0.012),
                    shade(color, 1.6),
                );
            },
        );
        it.placed(
            at(x * 0.11, 0.86, -0.054),
            Quat::from_axis_angle(Vec3::Z, -x * 0.35),
            |it| {
                it.block(Vec3::ZERO, at(0.09, 0.006, 0.006), shade(color, 1.8));
            },
        );
    }
    it.bar(
        at(0.0, 0.96, -0.052),
        at(0.0, 0.96, -0.056),
        0.009,
        8,
        STEEL,
    );
}

/// A bust on a stand, as dressmakers have.
fn bust(it: &mut Solid) {
    it.bar(at(0.0, 0.02, 0.0), at(0.0, 0.8, 0.0), 0.016, 8, IRON);
    for leg in 0..3_u8 {
        let (sin, cos) = (f32::from(leg) * std::f32::consts::TAU / 3.0).sin_cos();
        it.bar(
            at(0.0, 0.1, 0.0),
            at(sin * 0.2, 0.01, cos * 0.2),
            0.011,
            6,
            WOOD,
        );
    }
    it.turned(
        (at(0.0, 1.42, 0.0), Vec3::Y),
        &[(0.0, 0.055), (0.07, 0.05), (0.075, 0.03), (0.1, 0.012)],
        10,
        SKIN,
    );
}

/// Adds rings of a dress or a coat about an upright axis, wider than deep.
fn draped(it: &mut Solid, rings: &[(f32, f32, f32)], folds: f32, color: Color) {
    const SIDES: u8 = 20;
    let place = |(up, wide, deep): (f32, f32, f32), side: u8| {
        let turn = f32::from(side) / f32::from(SIDES) * std::f32::consts::TAU;
        let fold = 1.0 + (1.4 - up).max(0.0) * 0.09 * folds * (turn * 7.0).sin();
        at(turn.sin() * wide * fold, up, turn.cos() * deep * fold)
    };
    for pair in rings.windows(2) {
        let [low, high] = pair else { continue };
        for side in 0..SIDES {
            let tone = shade(color, if side % 3 == 0 { 0.86 } else { 1.0 });
            let corners = [
                place(*low, side),
                place(*low, side + 1),
                place(*high, side + 1),
                place(*high, side),
            ];
            it.face(&corners[..3], tone);
            it.face(&[corners[0], corners[2], corners[3]], tone);
        }
    }
    if let (Some(first), Some(last)) = (rings.first(), rings.last()) {
        for side in 0..SIDES {
            it.face(
                &[
                    at(0.0, first.0, 0.0),
                    place(*first, side + 1),
                    place(*first, side),
                ],
                shade(color, 0.5),
            );
            it.face(
                &[
                    at(0.0, last.0, 0.0),
                    place(*last, side),
                    place(*last, side + 1),
                ],
                color,
            );
        }
    }
}

pub(crate) fn dress(it: &mut Solid, color: Color) {
    bust(it);
    draped(
        it,
        &[
            (0.5, 0.3, 0.24),
            (0.8, 0.22, 0.17),
            (1.04, 0.135, 0.1),
            (1.1, 0.13, 0.1),
            (1.28, 0.175, 0.125),
            (1.38, 0.17, 0.09),
            (1.45, 0.07, 0.06),
        ],
        1.0,
        color,
    );
    draped(
        it,
        &[(1.045, 0.145, 0.11), (1.08, 0.145, 0.11)],
        0.0,
        shade(color, 0.4),
    );
}

pub(crate) fn coat(it: &mut Solid, color: Color) {
    bust(it);
    draped(
        it,
        &[
            (0.6, 0.23, 0.17),
            (1.0, 0.19, 0.14),
            (1.28, 0.21, 0.14),
            (1.4, 0.2, 0.1),
            (1.46, 0.075, 0.07),
        ],
        0.2,
        color,
    );
    for side in [-1.0_f32, 1.0] {
        it.turned(
            (at(side * 0.2, 1.37, 0.0), at(side * 0.13, -1.0, 0.0)),
            &[(-0.01, 0.045), (0.05, 0.062), (0.56, 0.05), (0.58, 0.052)],
            10,
            shade(color, 0.92),
        );
        it.placed(
            at(side * 0.055, 1.33, -0.118),
            Quat::from_axis_angle(Vec3::Z, side * 0.32),
            |it| {
                it.bevelled(Vec3::ZERO, at(0.055, 0.22, 0.02), 0.006, shade(color, 0.7));
            },
        );
        it.bevelled(
            at(side * 0.12, 0.86, -0.15),
            at(0.11, 0.03, 0.03),
            0.006,
            shade(color, 0.7),
        );
    }
    for button in 0..3_u8 {
        let y = 1.13 - 0.13 * f32::from(button);
        it.bar(at(0.02, y, -0.13), at(0.02, y, -0.156), 0.013, 8, WHITE);
    }
}

/// Shirts folded in a pile, the one on top with its collar and buttons.
pub(crate) fn folded_shirts(it: &mut Solid, color: Color) {
    let tones = [
        shade(color, 0.45),
        WHITE,
        shade(color, 1.6),
        [0.08, 0.1, 0.16, 1.0],
        color,
    ];
    for (number, tone) in tones.into_iter().enumerate() {
        let (y, off) = (
            0.016 + 0.032 * number as f32,
            0.004 * (number as f32 * 2.7).sin(),
        );
        it.bevelled(at(off, y, -off), at(0.27, 0.031, 0.32), 0.013, tone);
    }
    for side in [-1.0_f32, 1.0] {
        it.placed(
            at(side * 0.034, 0.166, -0.125),
            Quat::from_axis_angle(Vec3::Y, side * 0.5),
            |it| {
                it.bevelled(
                    Vec3::ZERO,
                    at(0.075, 0.016, 0.034),
                    0.004,
                    shade(color, 1.15),
                );
            },
        );
    }
    for button in 0..4_u8 {
        it.bar(
            at(0.0, 0.158, -0.08 + 0.055 * f32::from(button)),
            at(0.0, 0.163, -0.08 + 0.055 * f32::from(button)),
            0.006,
            6,
            WHITE,
        );
    }
}

/// A rail with clothes on hangers.
pub(crate) fn clothes_rail(it: &mut Solid, color: Color) {
    for x in [-0.68, 0.68] {
        it.bar(at(x, 0.03, 0.0), at(x, 1.5, 0.0), 0.016, 8, STEEL);
        it.bar(at(x, 0.03, -0.2), at(x, 0.03, 0.2), 0.016, 8, STEEL);
    }
    it.bar(at(-0.7, 1.5, 0.0), at(0.7, 1.5, 0.0), 0.014, 8, STEEL);
    let tones = [
        color,
        WHITE,
        shade(color, 0.5),
        [0.06, 0.08, 0.14, 1.0],
        shade(color, 1.5),
        [0.42, 0.33, 0.22, 1.0],
    ];
    for piece in 0..13_u8 {
        let x = -0.6 + 0.1 * f32::from(piece);
        let tone = tones[usize::from(piece * 5 % 6)];
        let long = 0.62 + 0.1 * f32::from(piece * 3 % 4);
        it.bar(at(x, 1.47, 0.0), at(x, 1.42, 0.0), 0.003, 4, STEEL);
        // Shoulders that fall off to both sides and what hangs from them.
        for side in [-1.0_f32, 1.0] {
            it.placed(
                at(x, 1.38, side * 0.09),
                Quat::from_axis_angle(Vec3::X, side * 0.3),
                |it| {
                    it.bevelled(Vec3::ZERO, at(0.045, 0.04, 0.2), 0.015, tone);
                },
            );
        }
        it.bevelled(
            at(x, 1.38 - long * 0.5, 0.0),
            at(0.05, long, 0.33),
            0.018,
            tone,
        );
    }
}

pub(crate) fn shop_dummy(it: &mut Solid, color: Color) {
    // Somebody without a face, one leg a little before the other, in a shirt and trousers.
    lathe(it, &[(0.0, 0.17), (0.015, 0.17)], 18, STEEL);
    let legs = [0.05, 0.06, 0.1, 1.0];
    for (x, z) in [(-0.085, 0.02), (0.085, -0.05)] {
        it.turned(
            (at(x, 0.06, z), at(-x * 0.1, 1.0, -z * 0.8)),
            &[(0.0, 0.052), (0.42, 0.062), (0.8, 0.088)],
            10,
            legs,
        );
        it.ball(at(x, 0.045, z - 0.05), at(0.085, 0.07, 0.24), 8, &|_| WHITE);
    }
    it.ball(at(0.0, 0.9, 0.0), at(0.34, 0.24, 0.22), 12, &|_| legs);
    it.turned(
        (at(0.0, 0.88, 0.0), Vec3::Y),
        &[(0.0, 0.165), (0.2, 0.145), (0.42, 0.165)],
        14,
        color,
    );
    it.ball(at(0.0, 1.32, 0.0), at(0.4, 0.2, 0.22), 14, &|_| color);
    for side in [-1.0_f32, 1.0] {
        it.turned(
            (at(side * 0.18, 1.34, 0.0), at(side * 0.22, -1.0, 0.02)),
            &[(0.0, 0.05), (0.24, 0.06)],
            9,
            color,
        );
        it.turned(
            (at(side * 0.23, 1.11, 0.005), at(side * 0.12, -1.0, -0.22)),
            &[(0.0, 0.036), (0.24, 0.032), (0.42, 0.024)],
            8,
            SKIN,
        );
        it.ball(
            at(side * 0.283, 0.685, -0.095),
            at(0.05, 0.11, 0.07),
            7,
            &|_| SKIN,
        );
    }
    it.bar(at(0.0, 1.38, 0.0), at(0.0, 1.5, 0.0), 0.048, 10, SKIN);
    it.ball(at(0.0, 1.61, -0.01), at(0.155, 0.23, 0.19), 14, &|_| SKIN);
}

pub(crate) fn hat_stand(it: &mut Solid, color: Color) {
    lathe(
        it,
        &[
            (0.0, 0.18),
            (0.03, 0.17),
            (0.04, 0.03),
            (1.7, 0.022),
            (1.74, 0.03),
            (1.76, 0.01),
        ],
        12,
        WOOD,
    );
    for hook in 0..6_u8 {
        let (sin, cos) = (std::f32::consts::TAU * f32::from(hook) / 6.0).sin_cos();
        let high = if hook % 2 == 0 { 1.62 } else { 1.4 };
        it.pipe(
            &[
                at(sin * 0.02, high - 0.05, cos * 0.02),
                at(sin * 0.12, high - 0.04, cos * 0.12),
                at(sin * 0.16, high + 0.03, cos * 0.16),
            ],
            0.009,
            6,
            WOOD,
        );
    }
    // A hat on one and a coat on another.
    it.turned(
        (at(0.0, 1.62, 0.16), Vec3::Y),
        &[
            (0.0, 0.17),
            (0.01, 0.17),
            (0.012, 0.09),
            (0.09, 0.08),
            (0.11, 0.04),
        ],
        16,
        color,
    );
    it.placed(
        at(-0.155, 1.0, -0.09),
        Quat::from_axis_angle(Vec3::Y, 0.52),
        |it| {
            it.turned(
                (at(0.0, -0.42, 0.0), Vec3::Y),
                &[(0.0, 0.13), (0.5, 0.09), (0.8, 0.04), (0.84, 0.02)],
                9,
                shade(color, 0.5),
            );
        },
    );
}

/// Glasses against the sun, folded open on a small stand.
pub(crate) fn sunglasses(it: &mut Solid, color: Color) {
    for side in [-1.0_f32, 1.0] {
        let glass = at(side * 0.035, 0.03, -0.06);
        it.ball(glass, at(0.058, 0.044, 0.008), 12, &|_| {
            [0.02, 0.025, 0.035, 1.0]
        });
        it.hoop(&round(glass, Vec3::Z, (0.029, 0.022), 14), 0.0028, 5, color);
        it.pipe(
            &[
                at(side * 0.064, 0.036, -0.06),
                at(side * 0.07, 0.036, 0.03),
                at(side * 0.066, 0.01, 0.07),
            ],
            0.0028,
            5,
            color,
        );
    }
    it.bar(
        at(-0.01, 0.036, -0.062),
        at(0.01, 0.036, -0.062),
        0.0028,
        5,
        color,
    );
}
