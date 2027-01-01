//! Walls and racks of goods in shops.

use super::bits::{
    BLUE, BRASS, COCOA, CREAM, CRUST, DARK, GREEN, PANE, RED, YELLOW, each, gay, turned, upright,
};
use super::fits::{boxes, cans, labels, orbs, rods};
use super::parts::words;
use super::{IRON, STEEL, WHITE, WOOD, at};
use crate::glow::SCREEN;
use crate::solid::{Color, Solid, shade};
use ow_math::Vec3;

/// A wall of sports shoes.
pub(crate) fn trainers_wall(it: &mut Solid, color: Color) {
    boxes(it, color, &[[0.0, 0.0, 0.16, 1.8, 2.2, 0.05]]);
    boxes(it, DARK, &[[0.0, 0.0, 0.0, 1.8, 0.15, 0.34]]);
    for (x, y, number) in each(6, 5) {
        let (x, y) = (x * 0.285, 1.2 + y * 0.38);
        let tone = gay(number * 2 + number / 6);
        it.block(at(x, y, 0.03), at(0.24, 0.015, 0.2), PANE);
        it.block(at(x, y + 0.025, 0.0), at(0.25, 0.03, 0.09), WHITE);
        it.bevelled(
            at(x - 0.03, y + 0.065, 0.0),
            at(0.18, 0.06, 0.08),
            0.025,
            tone,
        );
        it.block(
            at(x + 0.06, y + 0.09, 0.0),
            at(0.1, 0.11, 0.08),
            shade(tone, 0.8),
        );
    }
}

/// Shelves of handbags with lights.
pub(crate) fn handbag_shelves(it: &mut Solid, color: Color) {
    boxes(it, color, &[[0.0, 0.0, 0.15, 1.6, 2.1, 0.04]]);
    boxes(
        it,
        color,
        &[
            [0.79, 0.0, 0.0, 0.04, 2.1, 0.34],
            [-0.79, 0.0, 0.0, 0.04, 2.1, 0.34],
        ],
    );
    boxes(
        it,
        color,
        &[
            [0.0, 2.1, 0.0, 1.62, 0.04, 0.36],
            [0.0, 0.0, 0.0, 1.6, 0.2, 0.32],
        ],
    );
    for level in 0..4_u8 {
        let y = 0.2 + f32::from(level) * 0.47;
        if level > 0 {
            boxes(it, shade(color, 1.3), &[[0.0, y, 0.0, 1.56, 0.03, 0.3]]);
        }
        for spot in 0..3_u8 {
            let (x, tone) = ((f32::from(spot) - 1.0) * 0.5, gay(spot * 2 + level * 3));
            let wide = 0.24 + f32::from((spot + level) % 3) * 0.05;
            boxes(it, shade(tone, 0.8), &[[x, y + 0.03, 0.0, wide, 0.2, 0.11]]);
            boxes(it, tone, &[[x, y + 0.13, -0.058, wide * 0.96, 0.1, 0.01]]);
            boxes(it, BRASS, &[[x, y + 0.13, -0.068, 0.03, 0.03, 0.008]]);
            rods(
                it,
                0.009,
                shade(tone, 0.6),
                &[
                    [x - wide * 0.3, y + 0.22, 0.0, x - wide * 0.2, y + 0.34, 0.0],
                    [x - wide * 0.2, y + 0.34, 0.0, x + wide * 0.2, y + 0.34, 0.0],
                    [x + wide * 0.2, y + 0.34, 0.0, x + wide * 0.3, y + 0.22, 0.0],
                ],
            );
        }
    }
}

/// A table of telephones to try.
pub(crate) fn phone_display(it: &mut Solid, color: Color) {
    boxes(
        it,
        WOOD,
        &[
            [0.8, 0.0, 0.0, 0.08, 0.85, 0.7],
            [-0.8, 0.0, 0.0, 0.08, 0.85, 0.7],
        ],
    );
    boxes(it, WOOD, &[[0.0, 0.85, 0.0, 1.9, 0.07, 0.9]]);
    for (x, z, number) in each(5, 2) {
        let (x, z) = (x * 0.36, z * 0.44);
        boxes(it, color, &[[x, 0.92, z, 0.07, 0.05, 0.06]]);
        turned(it, at(x, 1.03, z), (Vec3::X, 0.5), |it| {
            it.bevelled(Vec3::ZERO, at(0.085, 0.17, 0.012), 0.005, DARK);
            labels(
                it,
                shade(gay(number + 1), 1.6),
                &[[0.0, 0.0, -0.007, 0.072, 0.15]],
            );
            for (a, b, _) in each(3, 4) {
                labels(
                    it,
                    WHITE,
                    &[[a * 0.022, b * 0.026 - 0.01, -0.0075, 0.012, 0.012]],
                );
            }
        });
        rods(it, 0.003, WHITE, &[[x, 0.94, z + 0.02, x, 0.93, z + 0.1]]);
        boxes(it, WHITE, &[[x + 0.1, 0.92, z, 0.06, 0.05, 0.01]]);
    }
}

/// A wall of television sets that are on.
pub(crate) fn television_wall(it: &mut Solid, color: Color) {
    boxes(it, shade(IRON, 0.5), &[[0.0, 0.0, 0.1, 2.5, 2.3, 0.06]]);
    boxes(it, IRON, &[[0.0, 0.0, -0.02, 2.5, 0.35, 0.28]]);
    for (x, y, number) in each(3, 3) {
        let (x, y) = (x * 0.82, 1.35 + y * 0.62);
        boxes(it, color, &[[x, y - 0.27, 0.04, 0.78, 0.5, 0.05]]);
        labels(it, SCREEN, &[[x, y + 0.07, 0.012, 0.74, 0.3]]);
        labels(
            it,
            [0.12, 0.4, 0.16, 1.0],
            &[[x, y - 0.13, 0.0115, 0.74, 0.14]],
        );
        orbs(
            it,
            shade(YELLOW, 1.1),
            &[[
                x - 0.2 + f32::from(number) * 0.05,
                y + 0.12,
                0.012,
                0.09,
                0.09,
                0.04,
            ]],
        );
        orbs(
            it,
            shade(GREEN, 1.3),
            &[[x + 0.1, y - 0.07, 0.012, 0.3, 0.1, 0.04]],
        );
    }
    for (x, _, number) in each(5, 1) {
        boxes(
            it,
            DARK,
            &[[
                x * 0.48,
                0.35,
                -0.05,
                0.32,
                0.05 + f32::from(number % 2) * 0.03,
                0.2,
            ]],
        );
    }
}

/// Bins of nuts and grains sold by weight.
pub(crate) fn loose_goods_bins(it: &mut Solid, color: Color) {
    boxes(it, color, &[[0.0, 0.0, 0.05, 1.6, 0.6, 0.42]]);
    boxes(
        it,
        color,
        &[
            [0.0, 0.6, 0.2, 1.6, 1.2, 0.05],
            [0.0, 1.8, 0.08, 1.64, 0.05, 0.34],
        ],
    );
    for (x, y, number) in each(7, 2) {
        let (x, y) = (x * 0.22, 1.2 + y * 0.58);
        let tone = [
            CRUST,
            CREAM,
            COCOA,
            GREEN,
            shade(YELLOW, 0.9),
            shade(RED, 0.8),
            shade(CRUST, 1.5),
        ][usize::from(number % 7)];
        let full = 0.18 + f32::from(number * 3 % 5) * 0.04;
        boxes(it, tone, &[[x, y - 0.2, 0.06, 0.17, full, 0.2]]);
        boxes(
            it,
            PANE,
            &[[x, y - 0.2 + full, 0.06, 0.175, 0.4 - full, 0.21]],
        );
        upright(
            it,
            at(x, y - 0.3, 0.06),
            &[(0.0, 0.03), (0.1, 0.11)],
            4,
            shade(tone, 0.9),
        );
        boxes(it, DARK, &[[x, y + 0.2, 0.06, 0.19, 0.02, 0.23]]);
        boxes(it, DARK, &[[x, y - 0.27, -0.04, 0.06, 0.03, 0.06]]);
        labels(it, WHITE, &[[x, y - 0.1, -0.055, 0.09, 0.05]]);
    }
    for (x, _, number) in each(6, 1) {
        boxes(
            it,
            shade(gay(number), 0.8),
            &[[x * 0.25, 0.1, -0.165, 0.22, 0.4, 0.02]],
        );
    }
    boxes(it, STEEL, &[[0.5, 0.6, -0.05, 0.22, 0.05, 0.2]]);
}

/// Rolls of wallpaper and samples.
pub(crate) fn wallpaper_rolls(it: &mut Solid, color: Color) {
    boxes(
        it,
        color,
        &[
            [0.7, 0.0, 0.0, 0.05, 2.0, 0.36],
            [-0.7, 0.0, 0.0, 0.05, 2.0, 0.36],
        ],
    );
    boxes(
        it,
        color,
        &[
            [0.0, 0.0, 0.16, 1.4, 2.0, 0.03],
            [0.0, 0.0, 0.0, 1.4, 0.1, 0.34],
            [0.0, 2.0, 0.0, 1.45, 0.04, 0.36],
        ],
    );
    for level in 0..3_u8 {
        let y = 0.5 + f32::from(level) * 0.36;
        boxes(it, color, &[[0.0, y - 0.06, 0.0, 1.36, 0.025, 0.34]]);
        for spot in 0..9_u8 {
            let x = (f32::from(spot) - 4.0) * 0.148;
            it.turned(
                (at(x, y + 0.03, -0.17), Vec3::Z),
                &[(0.0, 0.025), (0.0, 0.062), (0.32, 0.062)],
                9,
                shade(gay(spot + level * 2), 0.8 + 0.3 * f32::from(spot % 3)),
            );
        }
    }
    for (x, _, number) in each(4, 1) {
        let x = x * 0.335;
        labels(
            it,
            shade(gay(number + 1), 1.3),
            &[[x, 1.72, 0.143, 0.31, 0.46]],
        );
        for (a, b, _) in each(3, 4) {
            labels(
                it,
                WHITE,
                &[[x + a * 0.09, 1.72 + b * 0.1, 0.14, 0.035, 0.035]],
            );
        }
    }
}

/// Every colour of paint on small cards.
pub(crate) fn colour_cards(it: &mut Solid, color: Color) {
    boxes(it, color, &[[0.0, 0.0, 0.1, 1.7, 2.0, 0.06]]);
    boxes(it, shade(color, 0.9), &[[0.0, 0.0, -0.02, 1.7, 0.5, 0.3]]);
    for (x, y, _) in each(12, 9) {
        let (a, b) = ((x + 5.5) / 11.0, (y + 4.0) / 8.0);
        let wave = |from: f32| 0.5 + 0.5 * ((a + from) * std::f32::consts::TAU).cos();
        let tone = [
            0.08 + wave(0.0) * 0.7 * (0.3 + b),
            0.08 + wave(0.67) * 0.7 * (0.3 + b),
            0.08 + wave(0.33) * 0.7 * (0.3 + b),
            1.0,
        ];
        labels(
            it,
            tone,
            &[[x * 0.135, 1.22 + y * 0.15, 0.066, 0.115, 0.125]],
        );
    }
    for (x, _, number) in each(5, 1) {
        cans(it, STEEL, &[[x * 0.3, 0.5, -0.03, 0.085, 0.2]]);
        cans(
            it,
            shade(gay(number), 1.1),
            &[[x * 0.3, 0.55, -0.03, 0.087, 0.1]],
        );
    }
}

/// A wall hung with guitars.
pub(crate) fn guitar_wall(it: &mut Solid, color: Color) {
    boxes(it, color, &[[0.0, 0.0, 0.12, 2.0, 2.2, 0.05]]);
    boxes(it, shade(color, 0.7), &[[0.0, 0.0, 0.0, 2.0, 0.3, 0.3]]);
    for (x, _, number) in each(5, 1) {
        let x = x * 0.38;
        let tone = [CRUST, RED, shade(YELLOW, 0.8), BLUE, DARK][usize::from(number % 5)];
        it.turned(
            (at(x, 0.95, 0.06), -Vec3::Z),
            &[(0.0, 0.16), (0.07, 0.16)],
            14,
            tone,
        );
        it.turned(
            (at(x, 1.15, 0.06), -Vec3::Z),
            &[(0.0, 0.12), (0.07, 0.12)],
            14,
            tone,
        );
        it.turned(
            (at(x, 1.08, -0.01), -Vec3::Z),
            &[(0.0, 0.045), (0.003, 0.045)],
            12,
            if number % 2 == 0 { DARK } else { WHITE },
        );
        boxes(it, WOOD, &[[x, 1.22, -0.01, 0.045, 0.5, 0.02]]);
        boxes(it, DARK, &[[x, 1.72, -0.01, 0.07, 0.14, 0.02]]);
        boxes(it, DARK, &[[x, 0.86, -0.015, 0.1, 0.02, 0.015]]);
        rods(
            it,
            0.003,
            STEEL,
            &[
                [x - 0.012, 0.87, -0.025, x - 0.012, 1.75, -0.025],
                [x + 0.012, 0.87, -0.025, x + 0.012, 1.75, -0.025],
            ],
        );
        boxes(it, STEEL, &[[x, 1.74, 0.06, 0.03, 0.03, 0.1]]);
    }
    for (x, _, number) in each(4, 1) {
        boxes(
            it,
            if number % 2 == 0 {
                DARK
            } else {
                shade(CRUST, 0.6)
            },
            &[
                [x * 0.45, 0.3, 0.0, 0.36, 0.3, 0.24],
                [x * 0.45, 0.34, -0.125, 0.3, 0.22, 0.012],
            ],
        );
    }
}

/// Cards for birthdays and weddings.
pub(crate) fn greeting_cards(it: &mut Solid, color: Color) {
    boxes(it, color, &[[0.0, 0.0, 0.12, 1.2, 1.75, 0.05]]);
    boxes(it, shade(color, 0.8), &[[0.0, 0.0, 0.0, 1.2, 0.2, 0.34]]);
    for (x, y, number) in each(7, 7) {
        let (x, foot) = (x * 0.165, 0.28 + (y + 3.0) * 0.205);
        let z = -0.1 + (y + 3.0) * 0.03;
        if x < -0.4 {
            boxes(
                it,
                shade(color, 0.9),
                &[[0.0, foot - 0.025, z + 0.015, 1.18, 0.05, 0.07]],
            );
        }
        boxes(
            it,
            if number % 3 == 0 { WHITE } else { CREAM },
            &[[x, foot + 0.02, z, 0.125, 0.16, 0.01]],
        );
        labels(
            it,
            gay(number + number / 7),
            &[[x, foot + 0.11, z - 0.006, 0.07, 0.07]],
        );
    }
    boxes(it, RED, &[[0.0, 1.75, 0.1, 1.2, 0.2, 0.06]]);
    words(it, at(0.0, 1.85, 0.066), 0.11, "CARDS", WHITE);
}
