//! What guards the hills against fire, and their water.

use super::bits::{
    BASIN, BLUE, CONCRETE, DARK, EARTH, PANE, RED, YELLOW, each, settle, stone, turned, turns,
    two_sided, upright,
};
use super::fits::{boxes, cans, labels, rings, rods, wheels};
use super::parts::{BARK, PANEL_BLUE, SAGE, arrow, strewn, words};
use super::{IRON, RUBBER, STEEL, WHITE, WOOD, at};
use crate::solid::{Color, Solid, shade};
use ow_math::Vec3;
use std::f32::consts::TAU;

/// A large green tank of water on a hill.
pub(crate) fn tank_on_a_hill(it: &mut Solid, color: Color) {
    cans(it, CONCRETE, &[[0.0, 0.0, 0.0, 3.1, 0.15]]);
    upright(
        it,
        at(0.0, 0.15, 0.0),
        &[
            (0.0, 2.9),
            (3.4, 2.9),
            (3.5, 2.96),
            (3.6, 2.96),
            (4.1, 0.5),
            (4.15, 0.1),
        ],
        28,
        color,
    );
    for level in 0..3_u8 {
        rings(
            it,
            Vec3::Y,
            (2.91, 0.025),
            shade(color, 0.8),
            &[[0.0, 1.0 + f32::from(level) * 0.9, 0.0]],
        );
    }
    rods(
        it,
        0.025,
        STEEL,
        &[
            [0.25, 0.2, -3.02, 0.25, 4.3, -3.02],
            [-0.25, 0.2, -3.02, -0.25, 4.3, -3.02],
        ],
    );
    for rung in 0..13_u8 {
        rods(
            it,
            0.014,
            STEEL,
            &[[
                -0.25,
                0.4 + f32::from(rung) * 0.28,
                -3.02,
                0.25,
                0.4 + f32::from(rung) * 0.28,
                -3.02,
            ]],
        );
    }
    boxes(it, DARK, &[[1.2, 0.5, -2.75, 0.6, 0.8, 0.2]]);
    it.pipe(
        &[
            at(-1.6, 0.5, -2.3),
            at(-1.9, 0.5, -2.9),
            at(-1.9, 0.1, -3.1),
        ],
        0.12,
        6,
        BLUE,
    );
}

/// A high hut to watch for fires from.
pub(crate) fn fire_lookout(it: &mut Solid, color: Color) {
    rods(
        it,
        0.09,
        shade(color, 0.8),
        &[
            [1.4, 0.0, 1.4, 1.05, 5.0, 1.05],
            [-1.4, 0.0, 1.4, -1.05, 5.0, 1.05],
            [1.4, 0.0, -1.4, 1.05, 5.0, -1.05],
            [-1.4, 0.0, -1.4, -1.05, 5.0, -1.05],
        ],
    );
    for level in 0..3_u8 {
        let (y, a) = (f32::from(level) * 1.6, 1.38 - f32::from(level) * 0.12);
        let b = a - 0.1;
        rods(
            it,
            0.04,
            shade(color, 0.7),
            &[
                [-a, y, a, b, y + 1.55, b],
                [-a, y, -a, b, y + 1.55, -b],
                [a, y, a, -b, y + 1.55, b],
                [a, y, -a, -b, y + 1.55, -b],
            ],
        );
        rods(
            it,
            0.04,
            shade(color, 0.7),
            &[
                [a, y, -a, b, y + 1.55, b],
                [-a, y, -a, -b, y + 1.55, b],
                [a, y, a, b, y + 1.55, -b],
                [-a, y, a, -b, y + 1.55, -b],
            ],
        );
    }
    boxes(it, color, &[[0.0, 5.0, 0.0, 3.6, 0.14, 3.6]]);
    boxes(it, shade(color, 1.3), &[[0.0, 5.14, 0.0, 2.5, 0.85, 2.5]]);
    boxes(it, shade(PANE, 0.7), &[[0.0, 5.99, 0.0, 2.42, 0.95, 2.42]]);
    boxes(
        it,
        color,
        &[
            [1.2, 5.99, 1.2, 0.1, 0.95, 0.1],
            [-1.2, 5.99, 1.2, 0.1, 0.95, 0.1],
            [1.2, 5.99, -1.2, 0.1, 0.95, 0.1],
            [-1.2, 5.99, -1.2, 0.1, 0.95, 0.1],
        ],
    );
    boxes(
        it,
        color,
        &[
            [0.0, 5.99, 1.22, 0.08, 0.95, 0.06],
            [0.0, 5.99, -1.22, 0.08, 0.95, 0.06],
        ],
    );
    upright(
        it,
        at(0.0, 6.94, 0.0),
        &[(0.0, 2.3), (0.1, 2.3), (0.8, 0.1)],
        4,
        shade(color, 0.55),
    );
    rods(
        it,
        0.025,
        color,
        &[
            [1.75, 5.14, 1.75, 1.75, 6.1, 1.75],
            [-1.75, 5.14, 1.75, -1.75, 6.1, 1.75],
            [1.75, 5.14, -1.75, 1.75, 6.1, -1.75],
            [-1.75, 5.14, -1.75, -1.75, 6.1, -1.75],
        ],
    );
    rods(
        it,
        0.025,
        color,
        &[
            [-1.75, 6.1, 1.75, 1.75, 6.1, 1.75],
            [-1.75, 6.1, -1.75, 1.75, 6.1, -1.75],
            [-1.75, 5.65, 1.75, 1.75, 5.65, 1.75],
            [-1.75, 5.65, -1.75, 1.75, 5.65, -1.75],
        ],
    );
    rods(
        it,
        0.025,
        color,
        &[
            [1.75, 6.1, -1.75, 1.75, 6.1, 1.75],
            [-1.75, 6.1, -1.75, -1.75, 6.1, 1.75],
            [1.75, 5.65, -1.75, 1.75, 5.65, 1.75],
            [-1.75, 5.65, -1.75, -1.75, 5.65, 1.75],
        ],
    );
    for step in 0..18_u8 {
        boxes(
            it,
            shade(color, 0.9),
            &[[
                1.6,
                f32::from(step) * 0.28,
                2.2 - f32::from(step) * 0.14,
                0.7,
                0.05,
                0.2,
            ]],
        );
    }
    rods(it, 0.03, STEEL, &[[0.6, 7.5, 0.0, 0.6, 9.0, 0.0]]);
    settle(it);
}

/// A siren that warns a whole canyon.
pub(crate) fn siren_on_a_pole(it: &mut Solid, color: Color) {
    cans(it, shade(WOOD, 0.5), &[[0.0, 0.0, 0.0, 0.14, 6.2]]);
    for (sin, cos, _) in turns(6) {
        it.turned(
            (at(sin * 0.12, 6.45, cos * 0.12), at(sin, 0.0, cos)),
            &[(0.0, 0.08), (0.25, 0.1), (0.5, 0.26), (0.52, 0.26)],
            12,
            color,
        );
    }
    cans(it, color, &[[0.0, 6.15, 0.0, 0.2, 0.6]]);
    upright(
        it,
        at(0.0, 6.75, 0.0),
        &[(0.0, 0.22), (0.16, 0.04)],
        14,
        color,
    );
    boxes(it, STEEL, &[[0.0, 1.2, -0.2, 0.45, 0.7, 0.22]]);
    rods(it, 0.02, STEEL, &[[0.12, 1.9, -0.12, 0.12, 6.1, -0.08]]);
    boxes(it, PANEL_BLUE, &[[0.0, 4.6, -0.4, 0.8, 0.03, 0.5]]);
    settle(it);
}

/// A sign that shows the way out in a fire.
pub(crate) fn way_out_in_a_fire_sign(it: &mut Solid, color: Color) {
    rods(
        it,
        0.03,
        STEEL,
        &[
            [0.35, 0.0, 0.04, 0.35, 2.5, 0.04],
            [-0.35, 0.0, 0.04, -0.35, 2.5, 0.04],
        ],
    );
    boxes(it, WHITE, &[[0.0, 1.7, 0.0, 0.96, 0.8, 0.03]]);
    labels(it, color, &[[0.0, 2.1, -0.018, 0.9, 0.74]]);
    words(it, at(0.0, 2.32, -0.022), 0.15, "FIRE", WHITE);
    words(it, at(0.0, 2.12, -0.022), 0.13, "WAY OUT", WHITE);
    arrow(
        it,
        at(0.0, 1.88, -0.022),
        &[(-0.25, 0.0), (0.2, 0.0)],
        0.07,
        WHITE,
    );
}

/// A red box with spades and beaters.
pub(crate) fn box_of_fire_tools(it: &mut Solid, color: Color) {
    boxes(
        it,
        IRON,
        &[
            [0.6, 0.0, 0.0, 0.08, 0.4, 0.4],
            [-0.6, 0.0, 0.0, 0.08, 0.4, 0.4],
        ],
    );
    it.bevelled(at(0.0, 0.7, 0.0), at(1.5, 0.6, 0.55), 0.03, color);
    turned(it, at(0.0, 1.0, 0.26), (Vec3::X, 1.15), |it| {
        it.bevelled(at(0.0, 0.03, -0.28), at(1.54, 0.05, 0.58), 0.02, color);
    });
    words(it, at(0.0, 0.72, -0.28), 0.22, "FIRE", WHITE);
    for (x, _, number) in each(4, 1) {
        let x = x * 0.3;
        rods(it, 0.018, WOOD, &[[x, 0.9, 0.05, x + 0.03, 1.75, -0.08]]);
        if number % 2 == 0 {
            two_sided(
                it,
                &[
                    at(x - 0.08, 1.72, -0.08),
                    at(x + 0.13, 1.72, -0.08),
                    at(x + 0.11, 2.0, -0.12),
                    at(x + 0.02, 2.06, -0.13),
                    at(x - 0.06, 2.0, -0.12),
                ],
                STEEL,
            );
        } else {
            boxes(it, RUBBER, &[[x + 0.03, 1.72, -0.09, 0.24, 0.3, 0.03]]);
        }
    }
}

/// An open tank that helicopters fill up from.
pub(crate) fn tank_for_helicopters(it: &mut Solid, color: Color) {
    upright(
        it,
        at(0.0, 0.0, 0.0),
        &[(0.0, 2.5), (1.0, 2.4), (1.1, 2.5), (1.18, 2.5), (1.18, 2.3)],
        24,
        color,
    );
    cans(it, BASIN, &[[0.0, 0.0, 0.0, 2.3, 1.02]]);
    for (sin, cos, _) in turns(12) {
        rods(
            it,
            0.035,
            STEEL,
            &[[sin * 2.62, 0.0, cos * 2.62, sin * 2.52, 1.15, cos * 2.52]],
        );
    }
    rings(it, Vec3::Y, (2.52, 0.03), STEEL, &[[0.0, 0.65, 0.0]]);
    it.pipe(
        &[
            at(2.3, 1.3, 0.0),
            at(2.75, 1.3, 0.0),
            at(2.9, 0.2, 0.0),
            at(3.6, 0.1, 0.3),
            at(4.2, 0.08, 0.0),
        ],
        0.07,
        6,
        RED,
    );
    cans(it, YELLOW, &[[4.2, 0.0, 0.0, 0.14, 0.7]]);
    settle(it);
}

/// Dry bushes cut and heaped up.
pub(crate) fn heap_of_cut_brush(it: &mut Solid, color: Color) {
    upright(
        it,
        at(0.0, 0.0, 0.0),
        &[(0.0, 0.95), (0.3, 0.8), (0.55, 0.45), (0.68, 0.05)],
        10,
        shade(EARTH, 1.6),
    );
    for number in 0..46_u8 {
        let (a, b) = strewn(number);
        let (sin, cos) = (a * TAU).sin_cos();
        let far = 0.35 + b * 0.55;
        rods(
            it,
            0.016,
            shade(color, 0.8 + b * 0.6),
            &[[
                sin * (far + 0.35),
                0.08 + b * 0.25,
                cos * (far + 0.3),
                sin * (far - 0.9) * 0.6,
                0.95 - b * 0.25,
                cos * (far - 0.9) * 0.6,
            ]],
        );
    }
    for number in 0..14_u8 {
        let (a, b) = strewn(number + 60);
        stone(
            it,
            at(
                (a - 0.5) * 1.7,
                0.3 + (0.5 - (a - 0.5).abs()) * 0.8,
                (b - 0.5) * 1.1,
            ),
            at(0.42, 0.3, 0.4),
            number,
            shade(SAGE, 0.8),
        );
    }
    settle(it);
}

/// A machine that turns branches into chips.
pub(crate) fn wood_chipper(it: &mut Solid, color: Color) {
    boxes(it, color, &[[0.0, 0.6, 0.0, 0.9, 0.8, 1.1]]);
    it.bevelled(
        at(0.0, 0.95, 0.75),
        at(0.85, 0.7, 0.6),
        0.05,
        shade(color, 0.8),
    );
    two_sided(
        it,
        &[
            at(-0.45, 0.75, -0.55),
            at(0.45, 0.75, -0.55),
            at(0.75, 0.6, -1.35),
            at(-0.75, 0.6, -1.35),
        ],
        color,
    );
    two_sided(
        it,
        &[
            at(-0.45, 0.75, -0.55),
            at(-0.45, 1.35, -0.55),
            at(-0.75, 1.5, -1.35),
            at(-0.75, 0.6, -1.35),
        ],
        shade(color, 0.85),
    );
    two_sided(
        it,
        &[
            at(0.45, 0.75, -0.55),
            at(0.45, 1.35, -0.55),
            at(0.75, 1.5, -1.35),
            at(0.75, 0.6, -1.35),
        ],
        shade(color, 0.85),
    );
    labels(it, DARK, &[[0.0, 1.05, -0.56, 0.8, 0.55]]);
    it.pipe(
        &[
            at(0.0, 1.4, 0.2),
            at(0.0, 2.1, 0.2),
            at(0.0, 2.4, 0.5),
            at(0.0, 2.35, 0.95),
        ],
        0.15,
        6,
        color,
    );
    wheels(
        it,
        (0.32, 0.2),
        STEEL,
        &[[0.62, 0.32, 0.2], [-0.62, 0.32, 0.2]],
    );
    boxes(it, IRON, &[[0.0, 0.45, 0.2, 1.1, 0.15, 1.6]]);
    rods(it, 0.05, IRON, &[[0.0, 0.5, 1.0, 0.0, 0.4, 1.9]]);
    cans(it, IRON, &[[-0.3, 1.3, 0.8, 0.04, 0.35]]);
    for number in 0..9_u8 {
        let (a, b) = strewn(number);
        rods(
            it,
            0.02,
            shade(BARK, 1.5),
            &[[
                (a - 0.5) * 0.6,
                0.95 + b * 0.2,
                -0.6,
                (a - 0.5) * 1.1,
                1.0 + b * 0.5,
                -2.0,
            ]],
        );
    }
    stone(it, at(0.0, 0.1, 1.3), at(1.0, 0.4, 0.5), 3, WOOD);
    settle(it);
}
