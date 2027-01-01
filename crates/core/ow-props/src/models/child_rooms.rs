//! What stands in the rooms of children.

use super::bits::{
    BLUE, COCOA, CREAM, CRUST, DARK, GREEN, LINEN, RED, YELLOW, at_each, each, gay, settle,
    two_sided, upright,
};
use super::fits::{beads, boxes, cans, orbs, pegs, plain, rods, shelving, wheels};
use super::parts::{PINK, strewn};
use super::{STEEL, WHITE, WOOD, at};
use crate::glow::{GLOW, LAMPSHADE};
use crate::solid::{Color, Solid, shade};
use ow_math::Vec3;

/// A child's bed shaped like a car.
pub(crate) fn bed_like_a_car(it: &mut Solid, color: Color) {
    it.bevelled(at(0.0, 0.32, 0.0), at(1.0, 0.34, 1.9), 0.08, color);
    boxes(it, WHITE, &[[0.0, 0.46, 0.06, 0.84, 0.12, 1.66]]);
    it.bevelled(at(0.0, 0.58, -0.25), at(0.86, 0.08, 1.05), 0.03, BLUE);
    it.bevelled(at(0.0, 0.62, 0.68), at(0.6, 0.12, 0.34), 0.05, LINEN);
    it.bevelled(at(0.0, 0.62, 0.94), at(1.0, 0.5, 0.1), 0.04, color);
    wheels(
        it,
        (0.2, 0.1),
        STEEL,
        &[
            [0.48, 0.2, 0.58],
            [-0.48, 0.2, 0.58],
            [0.48, 0.2, -0.58],
            [-0.48, 0.2, -0.58],
        ],
    );
    orbs(
        it,
        GLOW,
        &[
            [0.32, 0.34, -0.95, 0.16, 0.12, 0.05],
            [-0.32, 0.34, -0.95, 0.16, 0.12, 0.05],
        ],
    );
    boxes(it, DARK, &[[0.0, 0.26, -0.95, 0.36, 0.08, 0.03]]);
    boxes(
        it,
        WHITE,
        &[
            [0.502, 0.3, 0.0, 0.01, 0.06, 1.6],
            [-0.502, 0.3, 0.0, 0.01, 0.06, 1.6],
        ],
    );
    settle(it);
}

/// A den of blankets over two chairs.
pub(crate) fn house_of_blankets(it: &mut Solid, color: Color) {
    for x in [-0.62_f32, 0.62] {
        boxes(it, WOOD, &[[x, 0.42, 0.0, 0.4, 0.04, 0.4]]);
        boxes(
            it,
            WOOD,
            &[
                [x - 0.17, 0.0, 0.17, 0.04, 0.42, 0.04],
                [x - 0.17, 0.0, -0.17, 0.04, 0.42, 0.04],
                [x + 0.17, 0.0, 0.17, 0.04, 0.42, 0.04],
                [x + 0.17, 0.0, -0.17, 0.04, 0.42, 0.04],
            ],
        );
        boxes(
            it,
            WOOD,
            &[[x + x.signum() * 0.18, 0.46, 0.0, 0.04, 0.46, 0.4]],
        );
    }
    two_sided(
        it,
        &[
            at(-0.82, 0.93, -0.25),
            at(0.0, 0.78, -0.3),
            at(0.0, 0.78, 0.3),
            at(-0.82, 0.93, 0.25),
        ],
        color,
    );
    two_sided(
        it,
        &[
            at(0.82, 0.93, -0.25),
            at(0.0, 0.78, -0.3),
            at(0.0, 0.78, 0.3),
            at(0.82, 0.93, 0.25),
        ],
        shade(color, 0.9),
    );
    two_sided(
        it,
        &[
            at(-0.82, 0.93, 0.25),
            at(0.0, 0.78, 0.3),
            at(0.0, 0.0, 0.5),
            at(-0.86, 0.0, 0.4),
        ],
        shade(color, 0.85),
    );
    two_sided(
        it,
        &[
            at(0.82, 0.93, 0.25),
            at(0.0, 0.78, 0.3),
            at(0.0, 0.0, 0.5),
            at(0.86, 0.0, 0.4),
        ],
        shade(color, 0.85),
    );
    two_sided(
        it,
        &[
            at(-0.82, 0.93, -0.25),
            at(-0.3, 0.84, -0.28),
            at(-0.4, 0.0, -0.5),
            at(-0.88, 0.0, -0.38),
        ],
        BLUE,
    );
    two_sided(
        it,
        &[
            at(0.82, 0.93, -0.25),
            at(0.3, 0.84, -0.28),
            at(0.4, 0.0, -0.5),
            at(0.88, 0.0, -0.38),
        ],
        BLUE,
    );
    it.bevelled(at(0.0, 0.05, 0.05), at(0.6, 0.1, 0.5), 0.04, CREAM);
    orbs(it, GLOW, &[[0.1, 0.16, 0.1, 0.08, 0.1, 0.08]]);
}

/// A small table and two chairs to draw at.
pub(crate) fn small_desk_with_crayons(it: &mut Solid, color: Color) {
    boxes(it, color, &[[0.0, 0.46, 0.0, 0.8, 0.04, 0.54]]);
    boxes(
        it,
        shade(color, 0.85),
        &[
            [0.34, 0.0, 0.21, 0.05, 0.46, 0.05],
            [-0.34, 0.0, 0.21, 0.05, 0.46, 0.05],
            [0.34, 0.0, -0.21, 0.05, 0.46, 0.05],
            [-0.34, 0.0, -0.21, 0.05, 0.46, 0.05],
        ],
    );
    for (x, tone) in [(-0.6_f32, RED), (0.6, BLUE)] {
        boxes(it, tone, &[[x, 0.26, 0.0, 0.28, 0.03, 0.28]]);
        boxes(
            it,
            tone,
            &[
                [x - 0.11, 0.0, 0.11, 0.03, 0.26, 0.03],
                [x - 0.11, 0.0, -0.11, 0.03, 0.26, 0.03],
                [x + 0.11, 0.0, 0.11, 0.03, 0.26, 0.03],
                [x + 0.11, 0.0, -0.11, 0.03, 0.26, 0.03],
            ],
        );
        boxes(
            it,
            tone,
            &[[x + x.signum() * 0.13, 0.29, 0.0, 0.03, 0.26, 0.28]],
        );
    }
    plain(it, WHITE, &[[-0.12, 0.501, -0.05, 0.3, 0.003, 0.22]]);
    plain(it, YELLOW, &[[-0.06, 0.504, -0.08, 0.06, 0.002, 0.06]]);
    plain(it, GREEN, &[[-0.14, 0.504, 0.0, 0.2, 0.002, 0.04]]);
    plain(it, RED, &[[-0.18, 0.504, -0.06, 0.07, 0.002, 0.07]]);
    pegs(it, BLUE, &[[0.22, 0.5, 0.1, 0.045, 0.1]]);
    for number in 0..6_u8 {
        let (a, b) = strewn(number);
        rods(
            it,
            0.006,
            gay(number),
            &[[
                0.22,
                0.52,
                0.1,
                0.22 + a * 0.08 - 0.04,
                0.66,
                0.1 + b * 0.08 - 0.04,
            ]],
        );
    }
    for number in 0..4_u8 {
        let (a, _) = strewn(number);
        rods(
            it,
            0.007,
            gay(number),
            &[[
                0.1 + f32::from(number) * 0.05,
                0.507,
                -0.15,
                0.13 + f32::from(number) * 0.05,
                0.507,
                -0.07 - a * 0.05,
            ]],
        );
    }
}

/// A shelf with a row of dolls.
pub(crate) fn shelf_of_small_dolls(it: &mut Solid, color: Color) {
    shelving(it, (1.0, 0.9, 0.26), 3, color);
    for level in 0..2_u8 {
        for (x, _, number) in each(4, 1) {
            let (x, y) = (x * 0.22, 0.07 + f32::from(level) * 0.4);
            let tone = gay(number + level * 2);
            let skin = [CREAM, CRUST, [0.2, 0.1, 0.05, 1.0]][usize::from((number + level) % 3)];
            upright(
                it,
                at(x, y, -0.02),
                &[(0.0, 0.07), (0.14, 0.03), (0.15, 0.02)],
                9,
                tone,
            );
            beads(it, skin, &[[x, y + 0.19, -0.02, 0.075, 0.08, 0.07]]);
            beads(
                it,
                [COCOA, YELLOW, DARK][usize::from((number + level) % 3)],
                &[[x, y + 0.205, 0.0, 0.085, 0.08, 0.07]],
            );
            rods(
                it,
                0.01,
                tone,
                &[
                    [x - 0.02, y + 0.13, -0.02, x - 0.07, y + 0.07, -0.03],
                    [x + 0.02, y + 0.13, -0.02, x + 0.07, y + 0.07, -0.03],
                ],
            );
        }
    }
}

/// A giraffe on the wall to measure how tall one is.
pub(crate) fn ladder_of_growing(it: &mut Solid, color: Color) {
    boxes(it, color, &[[0.0, 0.0, 0.0, 0.16, 1.5, 0.02]]);
    for level in 0..14_u8 {
        let wide = if level % 5 == 4 { 0.05 } else { 0.03 };
        plain(
            it,
            DARK,
            &[[
                0.055,
                0.1 + f32::from(level) * 0.1,
                -0.012,
                wide,
                0.006,
                0.004,
            ]],
        );
    }
    for number in 0..8_u8 {
        let (a, b) = strewn(number);
        plain(
            it,
            CRUST,
            &[[
                a * 0.1 - 0.06,
                0.1 + f32::from(number) * 0.17 + b * 0.04,
                -0.012,
                0.04,
                0.05,
                0.004,
            ]],
        );
    }
    it.bevelled(at(0.03, 1.56, -0.02), at(0.22, 0.14, 0.06), 0.03, color);
    two_sided(
        it,
        &[
            at(-0.08, 1.6, 0.0),
            at(-0.14, 1.68, 0.0),
            at(-0.05, 1.66, 0.0),
        ],
        shade(color, 0.8),
    );
    rods(
        it,
        0.01,
        CRUST,
        &[
            [-0.03, 1.62, -0.01, -0.04, 1.72, -0.01],
            [0.02, 1.62, -0.01, 0.02, 1.73, -0.01],
        ],
    );
    beads(it, DARK, &[[0.05, 1.58, -0.05, 0.02, 0.03, 0.01]]);
}

/// A basket full of soft toys.
pub(crate) fn basket_of_soft_toys(it: &mut Solid, color: Color) {
    it.turned(
        (Vec3::ZERO, Vec3::Y),
        &[
            (0.0, 0.2),
            (0.02, 0.22),
            (0.32, 0.27),
            (0.34, 0.27),
            (0.34, 0.25),
            (0.2, 0.22),
        ],
        16,
        color,
    );
    for (x, y, z, tone) in [
        (-0.1_f32, 0.38_f32, 0.02_f32, CRUST),
        (0.1, 0.4, 0.06, PINK),
        (0.0, 0.34, -0.1, WHITE),
        (0.02, 0.5, 0.04, BLUE),
    ] {
        orbs(
            it,
            tone,
            &[
                [x, y, z, 0.18, 0.17, 0.16],
                [x, y + 0.11, z - 0.05, 0.12, 0.11, 0.11],
                [x - 0.045, y + 0.17, z - 0.04, 0.04, 0.05, 0.03],
                [x + 0.045, y + 0.17, z - 0.04, 0.04, 0.05, 0.03],
            ],
        );
        beads(
            it,
            DARK,
            &[
                [x - 0.02, y + 0.12, z - 0.1, 0.015, 0.015, 0.01],
                [x + 0.02, y + 0.12, z - 0.1, 0.015, 0.015, 0.01],
            ],
        );
    }
}

/// A lamp shaped like the moon.
pub(crate) fn lamp_like_a_moon(it: &mut Solid, color: Color) {
    cans(it, WOOD, &[[0.0, 0.0, 0.0, 0.1, 0.02]]);
    rods(
        it,
        0.008,
        WOOD,
        &[
            [0.07, 0.02, 0.05, 0.05, 0.09, 0.03],
            [-0.07, 0.02, 0.05, -0.05, 0.09, 0.03],
        ],
    );
    rods(it, 0.008, WOOD, &[[0.0, 0.02, -0.08, 0.0, 0.09, -0.06]]);
    it.ball(at(0.0, 0.2, 0.0), at(0.26, 0.26, 0.26), 14, &|_| LAMPSHADE);
    for number in 0..7_u8 {
        let (way, _) = at_each(9)
            .nth(usize::from(number) + 1)
            .unwrap_or((Vec3::Y, 0));
        let spot = at(0.0, 0.2, 0.0) + way * 0.122;
        beads(
            it,
            shade(color, 0.8),
            &[[spot.x, spot.y, spot.z, 0.05, 0.05, 0.05]],
        );
    }
}

/// Drawings hung on a string.
pub(crate) fn wall_of_drawings(it: &mut Solid, color: Color) {
    boxes(
        it,
        color,
        &[
            [0.7, 0.5, 0.0, 0.03, 0.1, 0.03],
            [-0.7, 0.5, 0.0, 0.03, 0.1, 0.03],
        ],
    );
    it.pipe(
        &[
            at(-0.7, 0.56, 0.0),
            at(-0.35, 0.5, 0.0),
            at(0.0, 0.48, 0.0),
            at(0.35, 0.5, 0.0),
            at(0.7, 0.56, 0.0),
        ],
        0.004,
        6,
        DARK,
    );
    for (x, _, number) in each(4, 1) {
        let x = x * 0.32;
        let y = 0.16 + x.abs() * 0.07;
        plain(it, WHITE, &[[x, y, -0.005, 0.22, 0.3, 0.003]]);
        plain(it, color, &[[x, y + 0.29, -0.008, 0.015, 0.03, 0.01]]);
        if number % 2 == 0 {
            plain(
                it,
                shade(BLUE, 2.0),
                &[[x, y + 0.17, -0.008, 0.18, 0.09, 0.002]],
            );
            plain(it, GREEN, &[[x, y + 0.04, -0.008, 0.18, 0.05, 0.002]]);
            plain(it, RED, &[[x + 0.02, y + 0.08, -0.009, 0.07, 0.07, 0.002]]);
            beads(
                it,
                YELLOW,
                &[[x - 0.05, y + 0.24, -0.008, 0.05, 0.05, 0.006]],
            );
        } else {
            beads(it, PINK, &[[x, y + 0.15, -0.008, 0.12, 0.13, 0.006]]);
            plain(it, GREEN, &[[x, y + 0.03, -0.008, 0.01, 0.07, 0.002]]);
            beads(it, YELLOW, &[[x, y + 0.15, -0.011, 0.045, 0.045, 0.006]]);
        }
    }
    settle(it);
}

/// A small wall to climb with a mat.
pub(crate) fn climbing_wall_for_a_room(it: &mut Solid, color: Color) {
    boxes(it, color, &[[0.0, 0.1, 0.1, 1.3, 1.9, 0.05]]);
    for (x, y, number) in each(6, 8) {
        let (a, b) = strewn(number);
        if (number % 5) * 3 % 4 != 1 {
            beads(
                it,
                gay(number),
                &[[
                    x * 0.2 + a * 0.05,
                    1.05 + y * 0.22 + b * 0.05,
                    0.06,
                    0.09,
                    0.07,
                    0.07,
                ]],
            );
        }
    }
    it.bevelled(at(0.0, 0.07, -0.25), at(1.3, 0.14, 0.7), 0.03, BLUE);
    rods(it, 0.015, CREAM, &[[0.5, 1.9, 0.02, 0.5, 0.3, -0.05]]);
}
