//! What shops put out before their doors.

use super::bits::{
    CLAY, CREAM, CRUST, DARK, GREEN, LEAF, PANE, RED, YELLOW, at_each, blades, each, gay, settle,
    turned, two_sided, upright,
};
use super::fits::{boxes, cans, orbs, rods, wheels};
use super::parts::{PINK, crown, strewn, words};
use super::{IRON, STEEL, WHITE, WOOD, at};
use crate::solid::{Color, Solid, shade};
use ow_math::Vec3;

/// A bowl of water for passing dogs.
pub(crate) fn dog_water_bowl(it: &mut Solid, color: Color) {
    boxes(it, WOOD, &[[0.0, 0.0, 0.3, 0.7, 0.55, 0.04]]);
    words(it, at(0.0, 0.42, 0.278), 0.11, "FOR DOGS", WHITE);
    boxes(it, WHITE, &[[-0.05, 0.2, 0.278, 0.2, 0.04, 0.004]]);
    for (x, tone) in [(-0.18_f32, color), (0.18, STEEL)] {
        upright(
            it,
            at(x, 0.0, 0.0),
            &[
                (0.0, 0.15),
                (0.02, 0.15),
                (0.09, 0.12),
                (0.09, 0.1),
                (0.03, 0.09),
            ],
            16,
            tone,
        );
        cans(it, shade(PANE, 0.8), &[[x, 0.065, 0.0, 0.1, 0.005]]);
    }
}

/// A board with today's offers.
pub(crate) fn sale_chalkboard(it: &mut Solid, color: Color) {
    for side in [-1.0_f32, 1.0] {
        turned(
            it,
            at(0.0, 0.0, side * 0.22),
            (Vec3::X, side * -0.2),
            |it| {
                boxes(it, DARK, &[[0.0, 0.15, 0.0, 0.6, 0.85, 0.02]]);
                boxes(
                    it,
                    color,
                    &[
                        [0.3, 0.0, 0.0, 0.04, 1.05, 0.035],
                        [-0.3, 0.0, 0.0, 0.04, 1.05, 0.035],
                    ],
                );
                boxes(
                    it,
                    color,
                    &[
                        [0.0, 1.0, 0.0, 0.64, 0.05, 0.035],
                        [0.0, 0.13, 0.0, 0.64, 0.04, 0.035],
                    ],
                );
                if side < 0.0 {
                    words(it, at(0.0, 0.84, -0.013), 0.13, "TODAY", YELLOW);
                    words(it, at(0.0, 0.64, -0.013), 0.1, "2 FOR 1", WHITE);
                    words(it, at(0.0, 0.46, -0.013), 0.1, "SANDALS", PINK);
                    boxes(it, WHITE, &[[0.0, 0.3, -0.012, 0.4, 0.02, 0.004]]);
                }
            },
        );
    }
}

/// A rail of cheap clothes on the pavement.
pub(crate) fn sale_rail(it: &mut Solid, color: Color) {
    rods(
        it,
        0.018,
        color,
        &[
            [0.8, 0.06, -0.25, 0.8, 0.06, 0.25],
            [-0.8, 0.06, -0.25, -0.8, 0.06, 0.25],
        ],
    );
    rods(
        it,
        0.018,
        color,
        &[
            [0.8, 0.06, 0.0, 0.8, 1.55, 0.0],
            [-0.8, 0.06, 0.0, -0.8, 1.55, 0.0],
        ],
    );
    rods(it, 0.018, color, &[[-0.8, 1.55, 0.0, 0.8, 1.55, 0.0]]);
    wheels(
        it,
        (0.05, 0.03),
        STEEL,
        &[
            [0.8, 0.05, 0.25],
            [-0.8, 0.05, 0.25],
            [0.8, 0.05, -0.25],
            [-0.8, 0.05, -0.25],
        ],
    );
    for (x, _, number) in each(15, 1) {
        let (x, long) = (x * 0.1, 0.65 + f32::from(number * 5 % 4) * 0.1);
        rods(it, 0.005, STEEL, &[[x, 1.56, 0.0, x, 1.48, 0.0]]);
        two_sided(
            it,
            &[
                at(x - 0.02, 1.47, 0.0),
                at(x + 0.02, 1.43, -0.22),
                at(x + 0.02, 1.47 - long, -0.2),
                at(x - 0.01, 1.47 - long, 0.2),
                at(x - 0.02, 1.43, 0.22),
            ],
            shade(gay(number), 1.1),
        );
    }
    boxes(it, RED, &[[0.4, 1.62, 0.0, 0.4, 0.2, 0.02]]);
    words(it, at(0.4, 1.72, -0.012), 0.12, "SALE", WHITE);
}

/// A wire bin full of bargains.
pub(crate) fn bargain_bin(it: &mut Solid, color: Color) {
    boxes(
        it,
        STEEL,
        &[
            [0.5, 0.0, 0.35, 0.03, 0.85, 0.03],
            [-0.5, 0.0, 0.35, 0.03, 0.85, 0.03],
            [0.5, 0.0, -0.35, 0.03, 0.85, 0.03],
            [-0.5, 0.0, -0.35, 0.03, 0.85, 0.03],
        ],
    );
    for level in 0..5_u8 {
        rods(
            it,
            0.006,
            STEEL,
            &[
                [
                    -0.5,
                    0.45 + f32::from(level) * 0.1,
                    0.35,
                    0.5,
                    0.45 + f32::from(level) * 0.1,
                    0.35,
                ],
                [
                    -0.5,
                    0.45 + f32::from(level) * 0.1,
                    -0.35,
                    0.5,
                    0.45 + f32::from(level) * 0.1,
                    -0.35,
                ],
            ],
        );
        rods(
            it,
            0.006,
            STEEL,
            &[
                [
                    0.5,
                    0.45 + f32::from(level) * 0.1,
                    -0.35,
                    0.5,
                    0.45 + f32::from(level) * 0.1,
                    0.35,
                ],
                [
                    -0.5,
                    0.45 + f32::from(level) * 0.1,
                    -0.35,
                    -0.5,
                    0.45 + f32::from(level) * 0.1,
                    0.35,
                ],
            ],
        );
    }
    boxes(it, STEEL, &[[0.0, 0.44, 0.0, 1.0, 0.02, 0.7]]);
    for (x, z, number) in each(5, 4) {
        let (a, b) = strewn(number);
        turned(
            it,
            at(x * 0.19, 0.72 + a * 0.12, z * 0.16),
            (Vec3::Y, b * 3.0),
            |it| {
                it.bevelled(
                    Vec3::ZERO,
                    at(0.22, 0.14 + b * 0.08, 0.16),
                    0.03,
                    gay(number),
                )
            },
        );
    }
    rods(it, 0.015, STEEL, &[[0.0, 0.85, 0.35, 0.0, 1.5, 0.35]]);
    boxes(it, color, &[[0.0, 1.25, 0.35, 0.6, 0.4, 0.02]]);
    words(it, at(0.0, 1.45, 0.335), 0.12, "5 EACH", WHITE);
}

/// Steps full of small plants for sale.
pub(crate) fn plants_for_sale(it: &mut Solid, color: Color) {
    for step in 0..3_u8 {
        let (y, z) = (0.18 + f32::from(step) * 0.28, f32::from(step) * 0.27 - 0.27);
        boxes(it, color, &[[0.0, y, z, 1.5, 0.03, 0.27]]);
        boxes(
            it,
            shade(color, 0.8),
            &[
                [0.72, 0.0, z, 0.04, y, 0.25],
                [-0.72, 0.0, z, 0.04, y, 0.25],
            ],
        );
        for (x, _, number) in each(6, 1) {
            let x = x * 0.235;
            let kind = (number + step * 2) % 4;
            upright(
                it,
                at(x, y + 0.03, z),
                &[(0.0, 0.06), (0.13, 0.08)],
                8,
                shade(CLAY, 0.9 + f32::from(number % 3) * 0.15),
            );
            let top = at(x, y + 0.16, z);
            if kind == 0 {
                it.ball(top + at(0.0, 0.06, 0.0), at(0.2, 0.18, 0.2), 6, &|way| {
                    shade(GREEN, 1.1 + way.y * 0.4)
                });
            } else if kind == 1 {
                blades(it, top, 6, (0.1, 0.26), 0.03, shade(GREEN, 1.4));
            } else {
                it.ball(top + at(0.0, 0.04, 0.0), at(0.18, 0.12, 0.18), 6, &|_| {
                    shade(LEAF, 1.2)
                });
                for (way, piece) in at_each(3) {
                    orbs(
                        it,
                        shade(gay(piece * 3 + number), 1.3),
                        &[[
                            x + way.x * 0.07,
                            y + 0.25,
                            z + way.z * 0.07,
                            0.08,
                            0.06,
                            0.08,
                        ]],
                    );
                }
            }
        }
    }
}

/// Bouquets in buckets on a stand.
pub(crate) fn buckets_of_bouquets(it: &mut Solid, color: Color) {
    for (row, z) in [(0_u8, -0.2_f32), (1, 0.2)] {
        let y = f32::from(row) * 0.3 + 0.05;
        boxes(it, WOOD, &[[0.0, y - 0.05, z, 1.3, 0.05, 0.4]]);
        if row == 1 {
            boxes(
                it,
                WOOD,
                &[
                    [0.6, 0.0, z, 0.05, 0.3, 0.36],
                    [-0.6, 0.0, z, 0.05, 0.3, 0.36],
                ],
            );
        }
        for (x, _, number) in each(4, 1) {
            let x = x * 0.32;
            upright(
                it,
                at(x, y, z),
                &[(0.0, 0.09), (0.26, 0.13), (0.26, 0.11)],
                10,
                color,
            );
            two_sided(
                it,
                &[
                    at(x, y + 0.15, z),
                    at(x - 0.17, y + 0.48, z - 0.05),
                    at(x + 0.17, y + 0.48, z - 0.05),
                ],
                shade(CREAM, 0.8 + f32::from(number % 3) * 0.15),
            );
            for (way, piece) in at_each(5) {
                orbs(
                    it,
                    shade(gay(number + piece / 4 + row), 1.3),
                    &[[
                        x + way.x * 0.12,
                        y + 0.5 + way.y * 0.06,
                        z + way.z * 0.1,
                        0.12,
                        0.1,
                        0.12,
                    ]],
                );
            }
        }
    }
}

/// A painted bench between two pots.
pub(crate) fn shop_bench_and_pots(it: &mut Solid, color: Color) {
    for (_, z, _) in each(1, 3) {
        boxes(it, color, &[[0.0, 0.43, z * 0.13, 1.3, 0.03, 0.11]]);
    }
    for (y, _, _) in each(2, 1) {
        boxes(it, color, &[[0.0, 0.7 + y * 0.16, 0.22, 1.3, 0.1, 0.03]]);
    }
    boxes(
        it,
        shade(color, 0.8),
        &[
            [0.58, 0.0, -0.15, 0.05, 0.43, 0.05],
            [-0.58, 0.0, -0.15, 0.05, 0.43, 0.05],
        ],
    );
    boxes(
        it,
        shade(color, 0.8),
        &[
            [0.58, 0.0, 0.22, 0.05, 0.9, 0.05],
            [-0.58, 0.0, 0.22, 0.05, 0.9, 0.05],
        ],
    );
    for x in [-0.95_f32, 0.95] {
        upright(
            it,
            at(x, 0.0, 0.0),
            &[
                (0.0, 0.15),
                (0.32, 0.22),
                (0.36, 0.23),
                (0.36, 0.2),
                (0.32, 0.19),
            ],
            14,
            CLAY,
        );
        crown(it, at(x, 0.6, 0.0), at(0.5, 0.5, 0.5), 8, shade(LEAF, 1.3));
        for (way, piece) in at_each(7) {
            orbs(
                it,
                if piece % 2 == 0 { PINK } else { WHITE },
                &[[
                    x + way.x * 0.24,
                    0.62 + way.y * 0.2,
                    way.z * 0.24,
                    0.09,
                    0.08,
                    0.09,
                ]],
            );
        }
    }
}

/// A tall flag that says a shop is open.
pub(crate) fn feather_flag(it: &mut Solid, color: Color) {
    cans(it, IRON, &[[0.0, 0.0, 0.0, 0.25, 0.06]]);
    it.pipe(
        &[
            at(0.0, 0.06, 0.0),
            at(0.0, 2.4, 0.0),
            at(0.1, 2.85, 0.0),
            at(0.35, 3.05, 0.0),
            at(0.6, 3.0, 0.0),
        ],
        0.018,
        6,
        WHITE,
    );
    two_sided(
        it,
        &[
            at(0.0, 0.8, 0.0),
            at(0.62, 1.0, 0.0),
            at(0.68, 2.6, 0.0),
            at(0.6, 3.0, 0.0),
            at(0.35, 3.05, 0.0),
            at(0.1, 2.85, 0.0),
            at(0.0, 2.4, 0.0),
        ],
        color,
    );
    for (number, letter) in (0..4_u8).zip(["O", "P", "E", "N"]) {
        words(
            it,
            at(0.32, 2.5 - f32::from(number) * 0.4, -0.012),
            0.3,
            letter,
            WHITE,
        );
    }
    settle(it);
}

/// A basket of bread by a baker's door.
pub(crate) fn basket_of_loaves(it: &mut Solid, color: Color) {
    upright(
        it,
        at(0.0, 0.35, 0.0),
        &[
            (0.0, 0.26),
            (0.35, 0.36),
            (0.38, 0.37),
            (0.38, 0.34),
            (0.1, 0.27),
        ],
        16,
        color,
    );
    boxes(
        it,
        WOOD,
        &[
            [0.22, 0.0, 0.22, 0.05, 0.36, 0.05],
            [-0.22, 0.0, 0.22, 0.05, 0.36, 0.05],
            [0.22, 0.0, -0.22, 0.05, 0.36, 0.05],
            [-0.22, 0.0, -0.22, 0.05, 0.36, 0.05],
        ],
    );
    for number in 0..9_u8 {
        let (a, b) = strewn(number);
        turned(
            it,
            at(a * 0.3 - 0.15, 0.92, b * 0.3 - 0.15),
            (at(0.3, 0.1, a - 0.5), 0.35),
            |it| {
                it.turned(
                    (at(0.0, -0.35, 0.0), Vec3::Y),
                    &[(0.0, 0.01), (0.06, 0.045), (0.6, 0.045), (0.66, 0.01)],
                    7,
                    shade(CRUST, 1.0 + a * 0.5),
                )
            },
        );
    }
}
