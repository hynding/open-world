//! What shops are fitted out with: coolers, cases, racks and machines. Each stands on the floor
//! at zero, with its back to a wall and its front away from the hand.

use super::{IRON, RUBBER, STEEL, WHITE, WOOD, at, lathe, lying, pantry, shelf};
use crate::solid::{Color, Solid, round, shade};
use ow_math::{Quat, Vec3};
use std::f32::consts::TAU;

const BRASS: Color = [0.62, 0.42, 0.12, 1.0];
const LAMP: Color = [0.95, 0.92, 0.82, 1.0];
const RED: Color = [0.55, 0.02, 0.02, 1.0];
const TONES: [Color; 6] = [
    [0.55, 0.03, 0.03, 1.0],
    [0.04, 0.16, 0.5, 1.0],
    [0.7, 0.5, 0.04, 1.0],
    [0.05, 0.32, 0.1, 1.0],
    [0.75, 0.3, 0.03, 1.0],
    [0.3, 0.06, 0.32, 1.0],
];

/// A cupboard with cold drinks behind its door.
pub(crate) fn drinks_cooler(it: &mut Solid, color: Color) {
    it.bevelled(at(0.0, 0.17, 0.0), at(0.8, 0.34, 0.6), 0.01, RUBBER);
    it.block(at(0.0, 1.0, 0.28), at(0.8, 1.5, 0.04), LAMP);
    for x in [-0.385, 0.385] {
        it.block(at(x, 1.0, 0.0), at(0.03, 1.5, 0.6), RUBBER);
        it.block(at(x * 0.93, 1.0, -0.24), at(0.012, 1.4, 0.02), LAMP);
    }
    it.bevelled(at(0.0, 1.85, 0.0), at(0.8, 0.24, 0.6), 0.01, color);
    it.block(at(0.0, 1.85, -0.301), at(0.6, 0.12, 0.004), WHITE);
    it.block(at(0.0, 1.85, -0.304), at(0.4, 0.05, 0.002), color);
    for row in 0..4_u8 {
        let y = 0.36 + 0.36 * f32::from(row);
        it.block(at(0.0, y, 0.0), at(0.74, 0.012, 0.5), STEEL);
        for bottle in 0..8_u8 {
            let x = -0.315 + 0.09 * f32::from(bottle);
            let tone = TONES[usize::from((bottle / 2 + row * 2) % 6)];
            let foot = (at(x, y + 0.006, -0.17), Vec3::Y);
            if row % 2 == 0 {
                it.turned(
                    foot,
                    &[(0.0, 0.034), (0.13, 0.036), (0.19, 0.014), (0.22, 0.015)],
                    7,
                    tone,
                );
            } else {
                it.turned(foot, &[(0.0, 0.033), (0.115, 0.033)], 7, tone);
                it.turned(
                    (at(x, y + 0.121, -0.17), Vec3::Y),
                    &[(0.0, 0.033), (0.115, 0.033)],
                    7,
                    tone,
                );
            }
        }
        it.block(
            at(0.0, y + 0.1, 0.06),
            at(0.7, 0.18, 0.3),
            shade(TONES[usize::from(row)], 0.35),
        );
    }
    for x in [-0.37, 0.37] {
        it.block(at(x, 1.03, -0.3), at(0.035, 1.4, 0.03), IRON);
    }
    for y in [0.35, 1.71] {
        it.block(at(0.0, y, -0.3), at(0.76, 0.035, 0.03), IRON);
    }
    it.bar(
        at(-0.36, 0.85, -0.34),
        at(-0.36, 1.25, -0.34),
        0.011,
        7,
        STEEL,
    );
}

/// A chest with ice cream under sliding panes.
pub(crate) fn freezer_chest(it: &mut Solid, color: Color) {
    it.bevelled(at(0.0, 0.46, 0.0), at(1.4, 0.8, 0.64), 0.02, WHITE);
    it.block(at(0.0, 0.05, 0.0), at(1.34, 0.1, 0.58), RUBBER);
    it.bevelled(at(0.0, 0.52, -0.322), at(1.2, 0.4, 0.008), 0.003, color);
    for (x, tone) in [
        (-0.36, [0.85, 0.5, 0.55, 1.0]),
        (-0.28, WHITE),
        (-0.2, [0.12, 0.05, 0.02, 1.0]),
    ] {
        it.ball(at(x, 0.62, -0.328), at(0.11, 0.11, 0.012), 12, &|_| tone);
    }
    it.placed(
        at(-0.28, 0.46, -0.328),
        Quat::from_axis_angle(Vec3::Z, 0.0),
        |it| {
            it.face(
                &[
                    at(0.1, 0.12, -0.003),
                    at(-0.1, 0.12, -0.003),
                    at(0.0, -0.12, -0.003),
                ],
                [0.6, 0.36, 0.12, 1.0],
            );
            it.face(
                &[
                    at(0.0, -0.12, -0.002),
                    at(-0.1, 0.12, -0.002),
                    at(0.1, 0.12, -0.002),
                ],
                [0.6, 0.36, 0.12, 1.0],
            );
        },
    );
    it.block(at(0.18, 0.56, -0.328), at(0.5, 0.09, 0.004), WHITE);
    it.bevelled(at(0.0, 0.88, 0.0), at(1.42, 0.05, 0.66), 0.012, STEEL);
    for (number, x) in [-0.34, 0.34].into_iter().enumerate() {
        it.block(
            at(x, 0.9065, 0.0),
            at(0.64, 0.006, 0.56),
            [0.52, 0.66, 0.72, 1.0],
        );
        for tub in 0..6_u8 {
            let (column, row) = (f32::from(tub % 3) - 1.0, f32::from(tub / 3) - 0.5);
            it.block(
                at(x + column * 0.2, 0.9105, row * 0.26),
                at(0.17, 0.003, 0.22),
                TONES[(usize::from(tub) + number * 3) % 6],
            );
        }
        it.bevelled(at(x * 0.25, 0.925, 0.0), at(0.03, 0.03, 0.2), 0.008, RUBBER);
    }
}

/// A case with cakes and bread under a slanted pane.
pub(crate) fn bakery_case(it: &mut Solid, color: Color) {
    it.bevelled(at(0.0, 0.27, 0.0), at(1.4, 0.54, 0.6), 0.01, color);
    it.block(at(0.0, 0.04, -0.01), at(1.36, 0.08, 0.56), RUBBER);
    it.block(
        at(0.0, 0.34, -0.301),
        at(1.3, 0.3, 0.004),
        shade(color, 1.4),
    );
    for x in [-0.69, 0.69] {
        it.face_from(
            at(0.0, 0.8, 0.0),
            &[
                at(x, 0.54, -0.3),
                at(x, 0.54, 0.3),
                at(x, 1.24, 0.3),
                at(x, 1.24, -0.05),
                at(x, 0.9, -0.3),
            ],
            [0.58, 0.68, 0.7, 1.0],
        );
    }
    it.block(
        at(0.0, 0.89, 0.29),
        at(1.38, 0.7, 0.02),
        [0.7, 0.62, 0.48, 1.0],
    );
    it.bevelled(at(0.0, 1.25, 0.12), at(1.42, 0.03, 0.38), 0.008, color);
    it.bar(
        at(-0.69, 1.225, -0.05),
        at(0.69, 1.225, -0.05),
        0.012,
        6,
        LAMP,
    );
    for (y, z, deep) in [(0.545, 0.0, 0.58), (0.86, 0.1, 0.38)] {
        it.block(at(0.0, y, z), at(1.36, 0.012, deep), WHITE);
    }
    type Bakes = fn(&mut Solid, Color);
    let low: [(f32, f32, Bakes, Color); 4] = [
        (-0.5, -0.1, pantry::pie, [0.55, 0.05, 0.08, 1.0]),
        (-0.12, -0.12, pantry::croissant, WHITE),
        (0.4, -0.14, pantry::doughnut, [0.7, 0.25, 0.35, 1.0]),
        (0.52, -0.14, pantry::doughnut, [0.1, 0.04, 0.02, 1.0]),
    ];
    for (x, z, bake, tone) in low {
        it.placed(at(x, 0.552, z), Quat::IDENTITY, |it| bake(it, tone));
    }
    for cake in 0..3_u8 {
        let tone = [[0.8, 0.4, 0.5, 1.0], WHITE, [0.15, 0.06, 0.03, 1.0]][usize::from(cake % 3)];
        it.placed(
            at(-0.4 + 0.4 * f32::from(cake), 0.867, 0.02),
            Quat::IDENTITY,
            |it| pantry::cupcake(it, tone),
        );
    }
}

/// A trolley to push through a shop.
pub(crate) fn shopping_cart(it: &mut Solid, color: Color) {
    // The basket narrows to its front and to its foot.
    let ring = |y: f32| {
        let grow = (y - 0.5) / 0.45;
        let (front, back) = (0.17 + 0.05 * grow, 0.23 + 0.04 * grow);
        let (near, far) = (0.36 + 0.02 * grow, -0.36 - 0.1 * grow);
        [
            at(-front, y, far),
            at(front, y, far),
            at(back, y, near),
            at(-back, y, near),
        ]
    };
    for level in 0..5_u8 {
        let y = 0.5 + 0.1125 * f32::from(level);
        let thick = if level == 4 { 0.009 } else { 0.004 };
        it.hoop(&ring(y), thick, 5, STEEL);
    }
    let (foot, rim) = (ring(0.5), ring(0.95));
    for side in 0..4 {
        let next = (side + 1) % 4;
        for wire in 0..7_u8 {
            let share = f32::from(wire) / 7.0;
            it.bar(
                foot[side].lerp(foot[next], share),
                rim[side].lerp(rim[next], share),
                0.003,
                3,
                STEEL,
            );
        }
    }
    for wire in 1..8_u8 {
        let share = f32::from(wire) / 8.0;
        it.bar(
            foot[0].lerp(foot[3], share),
            foot[1].lerp(foot[2], share),
            0.003,
            3,
            STEEL,
        );
    }
    for x in [-1.0_f32, 1.0] {
        it.pipe(
            &[
                at(x * 0.25, 1.02, 0.46),
                at(x * 0.24, 0.92, 0.38),
                at(x * 0.22, 0.4, 0.3),
                at(x * 0.24, 0.16, 0.36),
                at(x * 0.19, 0.16, -0.4),
            ],
            0.011,
            6,
            STEEL,
        );
        for z in [-0.4, 0.36] {
            let foot = at(x * if z < 0.0 { 0.19 } else { 0.24 }, 0.055, z);
            it.bar(
                foot - Vec3::X * 0.014,
                foot + Vec3::X * 0.014,
                0.055,
                10,
                RUBBER,
            );
            it.bar(foot, foot + Vec3::Y * 0.1, 0.008, 5, STEEL);
        }
    }
    it.bar(at(-0.27, 1.02, 0.46), at(0.27, 1.02, 0.46), 0.018, 8, color);
    it.block(at(0.0, 0.76, 0.375), at(0.36, 0.2, 0.01), color);
}

pub(crate) fn shopping_baskets(it: &mut Solid, color: Color) {
    for basket in 0..6_u8 {
        let y = 0.05 + 0.065 * f32::from(basket);
        let last = basket == 5;
        let tone = shade(color, if basket % 2 == 0 { 1.0 } else { 0.82 });
        let high = if last { 0.2 } else { 0.06 };
        for x in [-0.215, 0.215] {
            it.block(at(x, y + high * 0.5, 0.0), at(0.012, high, 0.28), tone);
        }
        for z in [-0.14, 0.14] {
            it.block(at(0.0, y + high * 0.5, z), at(0.43, high, 0.012), tone);
        }
        if last {
            it.block(
                at(0.0, y + 0.01, 0.0),
                at(0.42, 0.012, 0.27),
                shade(color, 0.5),
            );
        }
        it.hoop(
            &[
                at(-0.225, y + high, -0.15),
                at(0.225, y + high, -0.15),
                at(0.225, y + high, 0.15),
                at(-0.225, y + high, 0.15),
            ],
            0.01,
            5,
            tone,
        );
        if last {
            for z in [-1.0_f32, 1.0] {
                it.pipe(
                    &[
                        at(-0.12, y + high, z * 0.15),
                        at(-0.11, y + high + 0.02, z * 0.05),
                        at(0.11, y + high + 0.02, z * 0.05),
                        at(0.12, y + high, z * 0.15),
                    ],
                    0.007,
                    5,
                    STEEL,
                );
            }
        }
    }
    it.block(at(0.0, 0.025, 0.0), at(0.4, 0.05, 0.26), IRON);
}

/// A rack that turns, with postcards all round.
pub(crate) fn postcard_rack(it: &mut Solid, color: Color) {
    lathe(
        it,
        &[(0.0, 0.2), (0.02, 0.19), (0.04, 0.02), (1.7, 0.014)],
        14,
        IRON,
    );
    it.turned(
        (at(0.0, 1.62, 0.0), Vec3::Y),
        &[(0.0, 0.16), (0.09, 0.16)],
        12,
        color,
    );
    for side in 0..6_u8 {
        let turn = TAU * f32::from(side) / 6.0;
        it.placed(Vec3::ZERO, Quat::from_axis_angle(Vec3::Y, turn), |it| {
            for row in 0..5_u8 {
                let y = 0.5 + 0.22 * f32::from(row);
                let tone = shade(TONES[usize::from((side + row * 5) % 6)], 1.3);
                it.placed(
                    at(0.0, y, -0.18),
                    Quat::from_axis_angle(Vec3::X, 0.12),
                    |it| {
                        it.block(Vec3::ZERO, at(0.15, 0.11, 0.008), WHITE);
                        it.block(at(0.0, 0.012, -0.0045), at(0.135, 0.07, 0.002), tone);
                        it.block(
                            at(0.0, -0.008, -0.0055),
                            at(0.135, 0.03, 0.002),
                            shade(tone, 0.35),
                        );
                    },
                );
                it.block(at(0.0, y - 0.06, -0.19), at(0.16, 0.012, 0.03), STEEL);
            }
        });
    }
}

/// A rack against a wall with papers and magazines face out.
pub(crate) fn magazine_rack(it: &mut Solid, color: Color) {
    for x in [-0.52, 0.52] {
        it.bevelled(at(x, 0.75, 0.0), at(0.03, 1.5, 0.36), 0.006, color);
    }
    it.block(
        at(0.0, 0.75, 0.165),
        at(1.02, 1.48, 0.02),
        shade(color, 0.6),
    );
    for row in 0..4_u8 {
        let (y, z) = (0.16 + 0.34 * f32::from(row), -0.1 + 0.07 * f32::from(row));
        it.bevelled(at(0.0, y, z), at(1.02, 0.02, 0.1), 0.004, color);
        it.block(at(0.0, y + 0.03, z - 0.045), at(1.02, 0.045, 0.008), color);
        for paper in 0..5_u8 {
            let x = -0.4 + 0.2 * f32::from(paper);
            let tone = if (paper + row).is_multiple_of(4) {
                WHITE
            } else {
                shade(TONES[usize::from((paper * 2 + row) % 6)], 1.2)
            };
            it.placed(
                at(x, y + 0.15, z + 0.01),
                Quat::from_axis_angle(Vec3::X, 0.22),
                |it| {
                    it.block(Vec3::ZERO, at(0.17, 0.27, 0.014), tone);
                    it.block(
                        at(0.0, 0.1, -0.008),
                        at(0.15, 0.04, 0.002),
                        if tone == WHITE { RUBBER } else { WHITE },
                    );
                    it.block(
                        at(0.0, -0.03, -0.008),
                        at(0.11, 0.13, 0.002),
                        shade(tone, 0.4),
                    );
                },
            );
        }
    }
}

/// A machine for coffee as cafes have, with cups warming on it.
pub(crate) fn espresso_machine(it: &mut Solid, color: Color) {
    for x in [-0.32, 0.32] {
        for z in [-0.18, 0.18] {
            it.bar(at(x, 0.0, z), at(x, 0.05, z), 0.018, 7, STEEL);
        }
    }
    it.bevelled(at(0.0, 0.09, 0.0), at(0.76, 0.08, 0.5), 0.012, STEEL);
    it.bevelled(
        at(0.0, 0.27, 0.13),
        at(0.74, 0.3, 0.22),
        0.014,
        shade(STEEL, 1.2),
    );
    it.bevelled(at(0.0, 0.43, 0.0), at(0.78, 0.13, 0.48), 0.03, color);
    it.block(at(0.0, 0.44, -0.242), at(0.3, 0.05, 0.004), WHITE);
    for x in [-0.17, 0.17] {
        it.bar(at(x, 0.38, -0.11), at(x, 0.31, -0.11), 0.045, 14, STEEL);
        it.bar(at(x, 0.32, -0.13), at(x, 0.3, -0.3), 0.016, 7, RUBBER);
        it.bar(at(x, 0.31, -0.11), at(x, 0.27, -0.11), 0.008, 5, STEEL);
        it.placed(
            at(x, 0.132, -0.11),
            Quat::from_axis_angle(Vec3::Y, 0.6),
            |it| {
                lathe(it, &[(0.0, 0.022), (0.05, 0.034), (0.05, 0.029)], 10, WHITE);
            },
        );
    }
    for x in [-0.35, 0.35] {
        it.pipe(
            &[
                at(x, 0.38, -0.2),
                at(x * 1.02, 0.34, -0.26),
                at(x * 0.98, 0.17, -0.25),
            ],
            0.006,
            6,
            STEEL,
        );
        it.bar(at(x, 0.43, -0.23), at(x, 0.43, -0.265), 0.022, 9, RUBBER);
    }
    for cup in 0..12_u8 {
        let (column, row) = (f32::from(cup % 6) - 2.5, f32::from(cup / 6) - 0.5);
        it.turned(
            (at(column * 0.11, 0.495, 0.03 + row * 0.13), Vec3::Y),
            &[(0.0, 0.034), (0.05, 0.022)],
            9,
            WHITE,
        );
    }
}

/// A slanted board on the wall with what there is to eat.
pub(crate) fn menu_board(it: &mut Solid, color: Color) {
    it.bevelled(at(0.0, 1.95, 0.0), at(1.7, 0.7, 0.04), 0.008, WOOD);
    it.block(
        at(0.0, 1.95, -0.021),
        at(1.62, 0.62, 0.003),
        [0.025, 0.03, 0.03, 1.0],
    );
    it.block(at(0.0, 2.19, -0.0235), at(0.6, 0.06, 0.002), color);
    for (column, x) in [-0.54, 0.0, 0.54].into_iter().enumerate() {
        it.block(
            at(x, 2.09, -0.0235),
            at(0.34, 0.03, 0.002),
            [0.75, 0.55, 0.1, 1.0],
        );
        for row in 0..5_u8 {
            let wide = 0.2 + 0.03 * f32::from((row * 3 + column as u8) % 4);
            let y = 2.02 - 0.062 * f32::from(row);
            // Whoever reads it from before it begins at the hand's right.
            it.block(
                at(x + 0.21 - wide * 0.5, y, -0.0235),
                at(wide, 0.02, 0.002),
                WHITE,
            );
            it.block(at(x - 0.18, y, -0.0235), at(0.05, 0.02, 0.002), WHITE);
        }
    }
}

/// A machine with a ball of glass full of gum.
pub(crate) fn gumball_machine(it: &mut Solid, color: Color) {
    lathe(
        it,
        &[
            (0.0, 0.17),
            (0.03, 0.16),
            (0.05, 0.04),
            (0.6, 0.035),
            (0.64, 0.1),
        ],
        14,
        IRON,
    );
    lathe(
        it,
        &[(0.64, 0.12), (0.68, 0.14), (0.86, 0.1), (0.88, 0.11)],
        14,
        color,
    );
    it.ball(at(0.0, 1.0, 0.0), at(0.32, 0.3, 0.32), 14, &|_| {
        [0.5, 0.6, 0.62, 1.0]
    });
    for ball in 0..44_u8 {
        let share = f32::from(ball) / 43.0;
        let up = -0.85 + 1.35 * share;
        let (sin, cos) = (f32::from(ball) * 2.4).sin_cos();
        let out = (1.0 - up * up).sqrt();
        it.ball(
            at(sin * out * 0.148, 1.0 + up * 0.138, cos * out * 0.148),
            Vec3::ONE * 0.044,
            6,
            &|_| TONES[usize::from(ball % 6)],
        );
    }
    lathe(
        it,
        &[(1.13, 0.09), (1.15, 0.1), (1.19, 0.05), (1.21, 0.015)],
        14,
        color,
    );
    lying(
        it,
        at(0.0, 0.79, -0.11),
        &[(0.0, 0.035), (0.03, 0.03)],
        12,
        STEEL,
    );
    it.bevelled(at(0.0, 0.79, -0.148), at(0.06, 0.016, 0.02), 0.004, STEEL);
    it.bevelled(at(0.0, 0.7, -0.14), at(0.06, 0.05, 0.03), 0.006, STEEL);
}

/// A cabinet to play at for a coin.
pub(crate) fn arcade_machine(it: &mut Solid, color: Color) {
    // Its sides are cut to the shape of the cabinet.
    let outline = [
        (-0.38, 0.0),
        (0.36, 0.0),
        (0.36, 1.75),
        (-0.3, 1.8),
        (-0.3, 1.55),
        (-0.1, 1.45),
        (-0.02, 1.08),
        (-0.36, 0.95),
        (-0.3, 0.8),
    ];
    for x in [-0.33, 0.33] {
        for pair in [&outline[..], &outline[..]].iter().take(1) {
            it.placed(
                at(x, 0.0, 0.0),
                Quat::from_axis_angle(Vec3::Y, -TAU * 0.25),
                |it| {
                    it.plate(Vec3::ZERO, pair, 0.03, (color, shade(color, 0.4)));
                },
            );
        }
    }
    it.block(at(0.0, 0.42, 0.02), at(0.63, 0.84, 0.62), RUBBER);
    it.block(at(0.0, 1.3, 0.2), at(0.63, 0.98, 0.3), RUBBER);
    it.placed(
        at(0.0, 0.98, -0.18),
        Quat::from_axis_angle(Vec3::X, -0.36),
        |it| {
            it.bevelled(Vec3::ZERO, at(0.63, 0.04, 0.36), 0.006, IRON);
            it.bar(at(-0.16, 0.02, 0.0), at(-0.16, 0.1, 0.0), 0.007, 6, STEEL);
            it.ball(at(-0.16, 0.11, 0.0), Vec3::ONE * 0.04, 9, &|_| RED);
            for (button, tone) in TONES.into_iter().enumerate() {
                let (column, row) = ((button % 3) as f32, (button / 3) as f32);
                it.turned(
                    (at(0.02 + 0.07 * column, 0.018, -0.03 + 0.07 * row), Vec3::Y),
                    &[(0.0, 0.022), (0.014, 0.018)],
                    9,
                    tone,
                );
            }
        },
    );
    it.placed(
        at(0.0, 1.28, 0.02),
        Quat::from_axis_angle(Vec3::X, 0.21),
        |it| {
            it.block(Vec3::ZERO, at(0.6, 0.42, 0.02), RUBBER);
            it.block(
                at(0.0, 0.0, -0.011),
                at(0.52, 0.36, 0.002),
                [0.01, 0.03, 0.12, 1.0],
            );
            // Rows of what comes down from above and whoever shoots at it.
            for foe in 0..15_u8 {
                let (column, row) = (f32::from(foe % 5) - 2.0, f32::from(foe / 5));
                it.block(
                    at(column * 0.085, 0.13 - row * 0.065, -0.013),
                    at(0.046, 0.032, 0.002),
                    shade(TONES[usize::from(foe / 5 + 1)], 1.8),
                );
            }
            it.block(
                at(0.05, -0.15, -0.013),
                at(0.06, 0.02, 0.002),
                [0.2, 1.0, 0.4, 1.0],
            );
            it.block(at(0.05, -0.05, -0.013), at(0.006, 0.04, 0.002), WHITE);
        },
    );
    it.block(at(0.0, 1.67, -0.27), at(0.62, 0.2, 0.02), LAMP);
    it.block(
        at(0.0, 1.67, -0.281),
        at(0.52, 0.12, 0.003),
        shade(color, 1.5),
    );
    it.block(at(0.0, 1.78, 0.02), at(0.63, 0.02, 0.6), RUBBER);
    it.bevelled(at(0.0, 0.5, -0.295), at(0.26, 0.3, 0.012), 0.004, IRON);
    for x in [-0.055, 0.055] {
        it.block(at(x, 0.54, -0.303), at(0.05, 0.07, 0.006), RED);
    }
}

/// A box that plays records, its front all light.
pub(crate) fn jukebox(it: &mut Solid, color: Color) {
    it.bevelled(at(0.0, 0.5, 0.05), at(0.84, 1.0, 0.5), 0.03, color);
    let arch = |radius: f32| -> Vec<(f32, f32)> {
        (0..=12_u8)
            .map(|step| {
                let (sin, cos) = (TAU * 0.5 * f32::from(step) / 12.0).sin_cos();
                (cos * radius, sin * radius)
            })
            .collect()
    };
    it.plate(
        at(0.0, 0.99, 0.05),
        &arch(0.42),
        0.5,
        (color, shade(color, 0.7)),
    );
    it.plate(
        at(0.0, 0.99, -0.21),
        &arch(0.31),
        0.03,
        ([0.95, 0.7, 0.3, 1.0], BRASS),
    );
    let bow = |radius: f32, foot: f32| -> Vec<Vec3> {
        std::iter::once(at(radius, foot, -0.215))
            .chain(
                arch(radius)
                    .into_iter()
                    .map(|(x, y)| at(x, 0.99 + y, -0.215)),
            )
            .chain(std::iter::once(at(-radius, foot, -0.215)))
            .collect()
    };
    it.pipe(&bow(0.38, 0.1), 0.034, 8, [1.0, 0.36, 0.08, 1.0]);
    it.pipe(&bow(0.325, 0.1), 0.014, 6, [0.3, 0.85, 0.5, 1.0]);
    it.block(at(0.0, 0.92, -0.215), at(0.58, 0.1, 0.03), STEEL);
    for key in 0..12_u8 {
        it.block(
            at(-0.24 + 0.0436 * f32::from(key), 0.92, -0.232),
            at(0.03, 0.05, 0.01),
            if key % 3 == 0 { RED } else { WHITE },
        );
    }
    it.block(
        at(0.0, 0.48, -0.205),
        at(0.54, 0.68, 0.02),
        [0.5, 0.33, 0.1, 1.0],
    );
    for bar in 0..7_u8 {
        it.block(
            at(-0.225 + 0.075 * f32::from(bar), 0.48, -0.218),
            at(0.014, 0.68, 0.014),
            BRASS,
        );
    }
    it.turned(
        (at(0.0, 1.1, -0.215), at(0.0, 0.35, -1.0)),
        &[(0.0, 0.12), (0.006, 0.12)],
        20,
        RUBBER,
    );
    it.turned(
        (at(0.0, 1.1, -0.218), at(0.0, 0.35, -1.0)),
        &[(0.0, 0.04), (0.007, 0.04)],
        12,
        RED,
    );
}

/// Boards to ride waves with, upright in a rack.
pub(crate) fn board_rack(it: &mut Solid, color: Color) {
    it.bevelled(at(0.0, 0.05, 0.0), at(1.6, 0.1, 0.4), 0.01, WOOD);
    it.bevelled(at(0.0, 1.2, 0.17), at(1.6, 0.07, 0.05), 0.008, WOOD);
    for x in [-0.77, 0.77] {
        it.bevelled(at(x, 0.62, 0.17), at(0.05, 1.2, 0.05), 0.008, WOOD);
    }
    let tones = [color, WHITE, [0.7, 0.5, 0.08, 1.0], shade(color, 0.4)];
    for (number, tone) in tones.into_iter().enumerate() {
        let x = -0.57 + 0.38 * number as f32;
        let tall = [1.98, 1.75, 2.1, 1.85][number];
        let half = [
            (0.06, 0.0),
            (0.16, 0.12),
            (0.235, 0.4),
            (0.24, 0.6),
            (0.18, 0.84),
            (0.08, 0.96),
            (0.0, 1.0),
        ];
        let outline: Vec<(f32, f32)> = half
            .iter()
            .map(|(wide, up)| (*wide * 0.72, up * tall))
            .chain(
                half.iter()
                    .rev()
                    .skip(1)
                    .map(|(wide, up)| (-wide * 0.72, up * tall)),
            )
            .collect();
        it.placed(
            at(x, 0.1, -0.02),
            Quat::from_axis_angle(Vec3::X, 0.06),
            |it| {
                it.plate(Vec3::ZERO, &outline, 0.055, (tone, shade(tone, 0.7)));
                it.block(
                    at(0.0, tall * 0.48, -0.0285),
                    at(0.008, tall * 0.92, 0.002),
                    WOOD,
                );
                let band = if number % 2 == 0 { WHITE } else { RED };
                it.block(at(0.0, tall * 0.66, -0.029), at(0.28, 0.07, 0.002), band);
                it.block(
                    at(0.0, tall * 0.6, -0.029),
                    at(0.31, 0.03, 0.002),
                    shade(band, 0.4),
                );
            },
        );
    }
}

/// Shelves on both sides of a rack that stands free, filled with packets and tins.
pub(crate) fn shop_shelves(it: &mut Solid, color: Color) {
    it.bevelled(at(0.0, 0.06, 0.0), at(1.3, 0.12, 0.7), 0.008, IRON);
    it.block(at(0.0, 0.8, 0.0), at(1.3, 1.36, 0.03), shade(color, 1.2));
    for x in [-0.64, 0.64] {
        it.block(at(x, 0.8, 0.0), at(0.03, 1.38, 0.06), IRON);
    }
    it.bevelled(at(0.0, 1.52, 0.0), at(1.3, 0.12, 0.05), 0.006, color);
    for side in [-1.0_f32, 1.0] {
        for row in 0..4_u8 {
            let y = 0.13 + 0.34 * f32::from(row);
            let deep = 0.32 - 0.03 * f32::from(row);
            it.block(at(0.0, y, side * deep * 0.5), at(1.26, 0.018, deep), WHITE);
            it.block(
                at(0.0, y, side * (deep + 0.003)),
                at(1.26, 0.03, 0.006),
                color,
            );
            for pack in 0..9_u8 {
                let x = -0.55 + 0.1375 * f32::from(pack);
                let kind = pack / 3 + row * 2 + u8::from(side > 0.0);
                let tone = TONES[usize::from(kind % 6)];
                let z = side * (deep - 0.07);
                if kind % 3 == 0 {
                    it.turned(
                        (at(x, y + 0.009, z), Vec3::Y),
                        &[(0.0, 0.042), (0.12, 0.042)],
                        7,
                        tone,
                    );
                    it.turned(
                        (at(x, y + 0.129, z), Vec3::Y),
                        &[(0.0, 0.04), (0.09, 0.042)],
                        7,
                        shade(tone, 1.3),
                    );
                } else {
                    let high = if kind % 3 == 1 { 0.24 } else { 0.18 };
                    it.block(
                        at(x, y + 0.009 + high * 0.5, z),
                        at(0.115, high, 0.08),
                        tone,
                    );
                    it.block(
                        at(x, y + 0.009 + high * 0.66, z + side * 0.041),
                        at(0.08, 0.05, 0.002),
                        WHITE,
                    );
                }
            }
        }
    }
}

/// A low table with books in piles, for whoever only looks.
pub(crate) fn book_table(it: &mut Solid, color: Color) {
    for (x, z) in [(-0.52, -0.3), (0.52, -0.3), (-0.52, 0.3), (0.52, 0.3)] {
        it.bevelled(at(x, 0.35, z), at(0.06, 0.7, 0.06), 0.008, WOOD);
    }
    it.bevelled(at(0.0, 0.72, 0.0), at(1.2, 0.045, 0.76), 0.01, WOOD);
    for pile in 0..8_u8 {
        let (column, row) = (f32::from(pile % 4) - 1.5, f32::from(pile / 4) - 0.5);
        let tone = if pile == 2 {
            color
        } else {
            TONES[usize::from(pile * 5 % 6)]
        };
        let count = 2 + pile * 3 % 4;
        for book in 0..count {
            let y = 0.7425 + 0.026 * (f32::from(book) + 0.5);
            it.placed(
                at(column * 0.27, y, row * 0.36),
                Quat::from_axis_angle(Vec3::Y, 0.06 * (f32::from(book + pile) * 2.0).sin()),
                |it| {
                    it.block(at(0.003, 0.0, 0.0), at(0.15, 0.02, 0.215), WHITE);
                    it.block(at(0.0, 0.0115, 0.0), at(0.16, 0.003, 0.225), tone);
                    it.block(at(0.0, -0.0115, 0.0), at(0.16, 0.003, 0.225), tone);
                    it.block(at(-0.079, 0.0, 0.0), at(0.003, 0.026, 0.225), tone);
                    if book + 1 == count {
                        it.block(at(0.0, 0.0135, 0.05), at(0.12, 0.001, 0.03), WHITE);
                        it.block(
                            at(0.0, 0.0135, -0.04),
                            at(0.1, 0.001, 0.08),
                            shade(tone, 0.4),
                        );
                    }
                },
            );
        }
    }
    it.placed(at(0.0, 0.7425, 0.0), Quat::IDENTITY, |it| {
        shelf::book(it, color)
    });
}

/// Tools hung on a board with holes.
pub(crate) fn tool_board(it: &mut Solid, color: Color) {
    it.bevelled(
        at(0.0, 1.35, 0.0),
        at(1.3, 1.0, 0.03),
        0.005,
        [0.5, 0.38, 0.24, 1.0],
    );
    type Tool = fn(&mut Solid, Color);
    let hung: [(f32, f32, Tool); 6] = [
        (-0.5, 1.44, super::yard::hammer),
        (-0.36, 1.44, super::yard::hammer),
        (0.12, 1.3, super::yard::hand_saw),
        (0.32, 1.3, super::yard::hand_saw),
        (-0.4, 0.98, super::yard::screwdrivers),
        (-0.12, 0.98, super::yard::screwdrivers),
    ];
    for (x, y, tool) in hung {
        it.placed(at(x, y, -0.055), Quat::IDENTITY, |it| tool(it, color));
    }
    for (number, x) in [-0.17, -0.08].into_iter().enumerate() {
        let long = 0.3 - 0.05 * number as f32;
        it.bevelled(at(x, 1.6, -0.024), at(0.024, long, 0.01), 0.003, STEEL);
        for end in [-0.5, 0.5] {
            lying(
                it,
                at(x, 1.6 + end * long, -0.018),
                &[(0.0, 0.025), (0.012, 0.025)],
                8,
                STEEL,
            );
        }
    }
    it.hoop(
        &round(at(0.46, 1.1, -0.04), Vec3::Z, (0.1, 0.1), 16),
        0.022,
        6,
        color,
    );
    it.hoop(
        &round(at(0.46, 1.1, -0.04), Vec3::Z, (0.075, 0.075), 14),
        0.02,
        6,
        shade(color, 0.7),
    );
    it.turned(
        (at(0.5, 1.62, -0.04), -Vec3::Z),
        &[(-0.02, 0.06), (0.02, 0.06), (0.024, 0.045)],
        14,
        BRASS,
    );
}

/// Reels of wire and rope on a stand.
pub(crate) fn cable_reels(it: &mut Solid, color: Color) {
    for x in [-0.5, 0.5] {
        it.bar(at(x, 0.0, -0.17), at(x, 1.25, 0.1), 0.018, 6, IRON);
        it.bar(at(x, 0.0, 0.17), at(x, 1.25, 0.1), 0.018, 6, IRON);
    }
    for (row, (y, z)) in [(0.3, 0.0), (0.72, 0.03), (1.1, 0.06)]
        .into_iter()
        .enumerate()
    {
        it.bar(at(-0.52, y, z), at(0.52, y, z), 0.012, 6, STEEL);
        for reel in 0..3_u8 {
            let x = -0.31 + 0.31 * f32::from(reel);
            let radius = 0.16 - 0.02 * row as f32;
            let tone = if (usize::from(reel) + row).is_multiple_of(3) {
                color
            } else {
                TONES[(usize::from(reel) + row * 2) % 6]
            };
            it.bar(at(x - 0.1, y, z), at(x + 0.1, y, z), radius * 0.8, 10, tone);
            for step in 0..4_u8 {
                it.hoop(
                    &round(
                        at(x - 0.075 + 0.05 * f32::from(step), y, z),
                        Vec3::X,
                        (radius * 0.79, radius * 0.79),
                        7,
                    ),
                    0.013,
                    3,
                    shade(tone, 0.75),
                );
            }
            for end in [-0.11, 0.11] {
                it.bar(
                    at(x + end - 0.008, y, z),
                    at(x + end + 0.008, y, z),
                    radius,
                    12,
                    WOOD,
                );
            }
        }
    }
}

/// Cut flowers in buckets on steps.
pub(crate) fn flower_stand(it: &mut Solid, color: Color) {
    for (y, z) in [(0.12, -0.2), (0.32, 0.1)] {
        it.bevelled(at(0.0, y * 0.5, z), at(1.1, y, 0.3), 0.008, WOOD);
    }
    let heads = [
        color,
        WHITE,
        [0.75, 0.5, 0.04, 1.0],
        [0.4, 0.1, 0.45, 1.0],
        [0.7, 0.16, 0.05, 1.0],
        [0.75, 0.35, 0.45, 1.0],
    ];
    for (pail, head) in heads.into_iter().enumerate() {
        let (column, row) = ((pail % 3) as f32 - 1.0, pail / 3);
        let foot = at(
            column * 0.35 + 0.02 * row as f32,
            [0.12, 0.32][row],
            [-0.2, 0.1][row],
        );
        it.turned(
            (foot, Vec3::Y),
            &[(0.0, 0.085), (0.22, 0.12), (0.23, 0.125), (0.23, 0.11)],
            12,
            shade(STEEL, 1.2),
        );
        for flower in 0..7_u8 {
            let (sin, cos) = (f32::from(flower) * 2.4).sin_cos();
            let out = 0.048 * f32::from(flower).sqrt();
            let top = foot + at(sin * out, 0.44 - out * 0.5, cos * out);
            it.bar(
                foot + at(sin * out * 0.4, 0.2, cos * out * 0.4),
                top,
                0.004,
                3,
                [0.07, 0.24, 0.05, 1.0],
            );
            it.ball(top, at(0.075, 0.055, 0.075), 6, &|way| {
                if way.y > 0.8 { BRASS } else { head }
            });
        }
        for leaf in 0..4_u8 {
            let (sin, cos) = (f32::from(leaf) * 1.6 + 0.5).sin_cos();
            it.turned(
                (foot + Vec3::Y * 0.2, at(sin * 0.1, 0.2, cos * 0.1)),
                &[(0.0, 0.004), (0.12, 0.022), (0.2, 0.002)],
                4,
                [0.06, 0.2, 0.05, 1.0],
            );
        }
    }
}
