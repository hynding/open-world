//! What stands by a railway.

use super::bits::{
    CONCRETE, DARK, GREEN, LEAF, PANE, RED, YELLOW, each, oval, settle, turned, two_sided, upright,
};
use super::fits::{boxes, cans, labels, orbs, plain, rods, wheels};
use super::parts::{crown, words};
use super::{IRON, STEEL, WHITE, WOOD, at};
use crate::glow::{AMBER, SIGNAL_RED};
use crate::solid::{Color, Solid, shade};
use ow_math::Vec3;

/// A buffer where the track ends.
pub(crate) fn end_of_the_line(it: &mut Solid, color: Color) {
    boxes(
        it,
        STEEL,
        &[
            [0.72, 0.12, 0.0, 0.07, 0.14, 3.0],
            [-0.72, 0.12, 0.0, 0.07, 0.14, 3.0],
        ],
    );
    for number in 0..5_u8 {
        boxes(
            it,
            shade(WOOD, 0.5),
            &[[0.0, 0.0, f32::from(number) * 0.6 - 1.2, 2.3, 0.13, 0.24]],
        );
    }
    rods(
        it,
        0.07,
        color,
        &[
            [0.72, 0.2, 0.9, 0.72, 1.2, 0.1],
            [-0.72, 0.2, 0.9, -0.72, 1.2, 0.1],
            [0.72, 0.2, -0.1, 0.72, 1.2, 0.0],
            [-0.72, 0.2, -0.1, -0.72, 1.2, 0.0],
        ],
    );
    it.bevelled(at(0.0, 1.15, -0.08), at(2.2, 0.34, 0.26), 0.03, color);
    boxes(
        it,
        WHITE,
        &[
            [0.5, 0.99, -0.215, 0.3, 0.33, 0.01],
            [-0.5, 0.99, -0.215, 0.3, 0.33, 0.01],
        ],
    );
    boxes(it, WHITE, &[[0.0, 0.99, -0.215, 0.3, 0.33, 0.01]]);
    for x in [-0.72_f32, 0.72] {
        it.turned(
            (at(x, 1.15, -0.2), -Vec3::Z),
            &[(0.0, 0.07), (0.22, 0.07), (0.22, 0.17), (0.26, 0.17)],
            12,
            IRON,
        );
    }
    upright(
        it,
        at(0.0, 0.0, 1.0),
        &[(0.0, 1.0), (0.3, 0.7), (0.45, 0.1)],
        11,
        shade(CONCRETE, 0.7),
    );
}

/// A signal with a red and a green lamp over a track.
pub(crate) fn signal_of_a_railway(it: &mut Solid, color: Color) {
    cans(it, CONCRETE, &[[0.0, 0.0, 0.0, 0.3, 0.2]]);
    cans(it, STEEL, &[[0.0, 0.2, 0.0, 0.07, 4.6]]);
    it.plate(at(0.0, 4.3, -0.16), &oval(0.34, 0.72), 0.06, (color, color));
    for (y, tone) in [(4.7_f32, RED), (4.3, AMBER), (3.9, GREEN)] {
        it.turned(
            (at(0.0, y, -0.2), -Vec3::Z),
            &[(0.0, 0.11), (0.006, 0.11)],
            14,
            if y > 4.5 {
                SIGNAL_RED
            } else {
                shade(tone, 0.35)
            },
        );
        two_sided(
            it,
            &[
                at(-0.14, y + 0.02, -0.2),
                at(-0.09, y + 0.13, -0.2),
                at(-0.09, y + 0.13, -0.42),
                at(-0.14, y + 0.02, -0.42),
            ],
            color,
        );
        two_sided(
            it,
            &[
                at(0.14, y + 0.02, -0.2),
                at(0.09, y + 0.13, -0.2),
                at(0.09, y + 0.13, -0.42),
                at(0.14, y + 0.02, -0.42),
            ],
            color,
        );
        two_sided(
            it,
            &[
                at(-0.09, y + 0.13, -0.2),
                at(0.09, y + 0.13, -0.2),
                at(0.09, y + 0.13, -0.42),
                at(-0.09, y + 0.13, -0.42),
            ],
            color,
        );
    }
    boxes(it, IRON, &[[0.0, 3.4, 0.35, 0.8, 0.05, 0.6]]);
    rods(
        it,
        0.015,
        STEEL,
        &[
            [0.2, 0.2, 0.2, 0.2, 4.4, 0.2],
            [-0.2, 0.2, 0.2, -0.2, 4.4, 0.2],
        ],
    );
    for rung in 0..13_u8 {
        rods(
            it,
            0.01,
            STEEL,
            &[[
                -0.2,
                0.4 + f32::from(rung) * 0.3,
                0.2,
                0.2,
                0.4 + f32::from(rung) * 0.3,
                0.2,
            ]],
        );
    }
    boxes(it, STEEL, &[[0.5, 0.1, 0.0, 0.45, 0.9, 0.4]]);
    labels(it, WHITE, &[[0.0, 2.4, -0.075, 0.24, 0.3]]);
    words(it, at(0.0, 2.4, -0.08), 0.14, "42", DARK);
}

/// A lever that moves the rails of a switch.
pub(crate) fn lever_of_a_switch(it: &mut Solid, color: Color) {
    boxes(it, shade(WOOD, 0.5), &[[-0.15, 0.0, 0.0, 1.5, 0.13, 0.26]]);
    boxes(it, IRON, &[[0.0, 0.13, 0.0, 0.5, 0.1, 0.24]]);
    cans(it, IRON, &[[0.0, 0.23, 0.0, 0.07, 0.25]]);
    rods(it, 0.025, color, &[[0.0, 0.4, 0.0, 0.45, 1.0, 0.0]]);
    orbs(it, color, &[[0.46, 1.02, 0.0, 0.12, 0.12, 0.1]]);
    rods(it, 0.03, STEEL, &[[0.0, 0.2, 0.0, -1.15, 0.12, 0.0]]);
    cans(it, IRON, &[[0.0, 0.48, 0.0, 0.02, 1.0]]);
    two_sided(
        it,
        &[
            at(-0.02, 1.48, 0.0),
            at(-0.25, 1.38, 0.0),
            at(-0.25, 1.12, 0.0),
            at(-0.02, 1.22, 0.0),
        ],
        GREEN,
    );
    it.turned(
        (at(0.0, 1.5, -0.01), -Vec3::Z),
        &[(0.0, 0.14), (0.01, 0.14)],
        12,
        RED,
    );
    settle(it);
}

/// A small cart on rails that two people pump.
pub(crate) fn cart_with_a_pump_handle(it: &mut Solid, color: Color) {
    boxes(
        it,
        STEEL,
        &[
            [0.72, 0.12, 0.0, 0.07, 0.14, 3.0],
            [-0.72, 0.12, 0.0, 0.07, 0.14, 3.0],
        ],
    );
    for number in 0..5_u8 {
        boxes(
            it,
            shade(WOOD, 0.5),
            &[[0.0, 0.0, f32::from(number) * 0.6 - 1.2, 2.3, 0.13, 0.24]],
        );
    }
    wheels(
        it,
        (0.24, 0.1),
        STEEL,
        &[
            [0.7, 0.5, 0.55],
            [-0.7, 0.5, 0.55],
            [0.7, 0.5, -0.55],
            [-0.7, 0.5, -0.55],
        ],
    );
    boxes(it, color, &[[0.0, 0.68, 0.0, 1.5, 0.1, 1.9]]);
    rods(
        it,
        0.035,
        IRON,
        &[
            [0.3, 0.78, 0.3, 0.08, 1.5, 0.0],
            [-0.3, 0.78, 0.3, -0.08, 1.5, 0.0],
            [0.3, 0.78, -0.3, 0.08, 1.5, 0.0],
            [-0.3, 0.78, -0.3, -0.08, 1.5, 0.0],
        ],
    );
    turned(it, at(0.0, 1.55, 0.0), (Vec3::X, 0.18), |it| {
        boxes(it, color, &[[0.0, -0.04, 0.0, 0.1, 0.1, 1.7]]);
        rods(
            it,
            0.025,
            WOOD,
            &[
                [-0.45, 0.0, 0.85, 0.45, 0.0, 0.85],
                [-0.45, 0.0, -0.85, 0.45, 0.0, -0.85],
            ],
        );
    });
    boxes(it, WOOD, &[[0.5, 0.78, 0.6, 0.3, 0.22, 0.4]]);
    orbs(it, YELLOW, &[[-0.5, 0.9, -0.6, 0.22, 0.26, 0.2]]);
}

/// Old sleepers stacked crosswise.
pub(crate) fn sleepers_in_a_stack(it: &mut Solid, color: Color) {
    for level in 0..5_u8 {
        for (x, _, number) in each(6, 1) {
            let y = f32::from(level) * 0.19;
            let tone = shade(color, 0.8 + f32::from((number * 3 + level) % 5) * 0.14);
            if level % 2 == 0 {
                plain(it, tone, &[[x * 0.38, y, 0.0, 0.25, 0.17, 2.3]]);
            } else {
                plain(it, tone, &[[0.0, y, x * 0.38, 2.3, 0.17, 0.25]]);
            }
        }
    }
    for (x, z, _) in each(2, 4) {
        plain(it, IRON, &[[x * 1.5, 0.93, z * 0.5, 0.2, 0.02, 0.14]]);
        crown(it, at(x * 2.3, 0.1, z * 0.55), at(0.2, 0.25, 0.2), 1, LEAF);
    }
}

/// Rusty rails stacked on beams.
pub(crate) fn rails_in_a_stack(it: &mut Solid, color: Color) {
    boxes(
        it,
        shade(WOOD, 0.6),
        &[
            [0.0, 0.0, 1.5, 1.7, 0.16, 0.2],
            [0.0, 0.0, -1.5, 1.7, 0.16, 0.2],
        ],
    );
    boxes(it, shade(WOOD, 0.6), &[[0.0, 0.0, 0.0, 1.7, 0.16, 0.2]]);
    for level in 0..3_u8 {
        for number in 0..(6 - level) {
            let (x, y) = (
                (f32::from(number) - f32::from(5 - level) * 0.5) * 0.24,
                0.16 + f32::from(level) * 0.17,
            );
            let tone = shade(color, 0.8 + f32::from((number + level) % 3) * 0.2);
            plain(
                it,
                tone,
                &[
                    [x, y, 0.0, 0.15, 0.025, 4.6],
                    [x, y + 0.025, 0.0, 0.025, 0.1, 4.6],
                    [x, y + 0.12, 0.0, 0.075, 0.04, 4.6],
                ],
            );
        }
    }
    boxes(
        it,
        IRON,
        &[
            [0.8, 0.0, 1.5, 0.05, 0.5, 0.05],
            [-0.8, 0.0, 1.5, 0.05, 0.5, 0.05],
        ],
    );
}

/// Spare wheels of wagons on a piece of track.
pub(crate) fn wheels_of_a_wagon(it: &mut Solid, color: Color) {
    boxes(
        it,
        STEEL,
        &[
            [0.72, 0.12, 0.0, 0.07, 0.14, 3.4],
            [-0.72, 0.12, 0.0, 0.07, 0.14, 3.4],
        ],
    );
    for number in 0..6_u8 {
        boxes(
            it,
            shade(WOOD, 0.5),
            &[[0.0, 0.0, f32::from(number) * 0.6 - 1.5, 2.3, 0.13, 0.24]],
        );
    }
    for z in [-1.1_f32, 0.0, 1.1] {
        rods(it, 0.08, color, &[[-1.0, 0.72, z, 1.0, 0.72, z]]);
        for side in [-1.0_f32, 1.0] {
            it.turned(
                (at(side * 0.66, 0.72, z), at(side, 0.0, 0.0)),
                &[
                    (-0.05, 0.5),
                    (-0.02, 0.5),
                    (-0.01, 0.46),
                    (0.12, 0.45),
                    (0.13, 0.36),
                    (0.06, 0.33),
                    (0.07, 0.14),
                    (0.18, 0.13),
                ],
                20,
                color,
            );
        }
    }
}

/// A railway wagon for goods, left on a siding.
pub(crate) fn wagon_for_goods(it: &mut Solid, color: Color) {
    boxes(
        it,
        STEEL,
        &[
            [0.72, 0.1, 0.0, 0.07, 0.14, 9.0],
            [-0.72, 0.1, 0.0, 0.07, 0.14, 9.0],
        ],
    );
    for number in 0..11_u8 {
        plain(
            it,
            shade(WOOD, 0.5),
            &[[0.0, 0.0, f32::from(number) * 0.86 - 4.3, 2.3, 0.11, 0.24]],
        );
    }
    boxes(it, shade(color, 0.5), &[[0.0, 0.95, 0.0, 2.5, 0.2, 8.2]]);
    boxes(it, color, &[[0.0, 1.15, 0.0, 2.7, 2.6, 8.2]]);
    boxes(it, shade(color, 0.6), &[[0.0, 3.75, 0.0, 2.8, 0.12, 8.3]]);
    for side in [-1.0_f32, 1.0] {
        boxes(
            it,
            shade(color, 0.85),
            &[[side * 1.38, 1.25, 0.0, 0.06, 2.35, 2.2]],
        );
        boxes(
            it,
            IRON,
            &[
                [side * 1.42, 3.62, 1.0, 0.05, 0.07, 4.4],
                [side * 1.42, 1.17, 1.0, 0.05, 0.07, 4.4],
            ],
        );
        for number in 0..8_u8 {
            let z = f32::from(number) * 0.75 - 2.6;
            if z.abs() > 1.2 {
                plain(
                    it,
                    shade(color, 0.8),
                    &[[side * 1.37, 1.15, z + (z.signum() * 0.6), 0.05, 2.6, 0.07]],
                );
            }
        }
        boxes(
            it,
            shade(WHITE, 0.9),
            &[
                [side * 1.415, 2.3, 0.0, 0.01, 0.12, 1.4],
                [side * 1.415, 2.0, 0.3, 0.01, 0.12, 0.8],
            ],
        );
        for z in [-3.3_f32, -2.3, 2.3, 3.3] {
            it.turned(
                (at(side * 0.66, 0.68, z), at(side, 0.0, 0.0)),
                &[(0.0, 0.46), (0.1, 0.44), (0.12, 0.2)],
                14,
                IRON,
            );
        }
        boxes(
            it,
            IRON,
            &[
                [side * 0.95, 0.6, -2.8, 0.14, 0.3, 1.7],
                [side * 0.95, 0.6, 2.8, 0.14, 0.3, 1.7],
            ],
        );
        boxes(
            it,
            IRON,
            &[
                [side * 0.1, 0.9, 4.3, 0.25, 0.2, 0.5],
                [side * 0.1, 0.9, -4.3, 0.25, 0.2, 0.5],
            ],
        );
    }
    cans(
        it,
        IRON,
        &[
            [0.9, 1.0, 4.13, 0.02, 2.5],
            [-0.9, 1.0, 4.13, 0.02, 2.5],
            [0.9, 1.0, -4.13, 0.02, 2.5],
            [-0.9, 1.0, -4.13, 0.02, 2.5],
        ],
    );
}

/// A small hut by the track with a stove pipe.
pub(crate) fn hut_of_a_signalman(it: &mut Solid, color: Color) {
    boxes(it, CONCRETE, &[[0.0, 0.0, 0.0, 2.0, 0.15, 2.0]]);
    boxes(it, color, &[[0.0, 0.15, 0.0, 1.8, 1.1, 1.8]]);
    boxes(it, color, &[[0.0, 2.05, 0.0, 1.8, 0.2, 1.8]]);
    boxes(
        it,
        color,
        &[
            [0.85, 1.25, 0.85, 0.1, 0.8, 0.1],
            [-0.85, 1.25, 0.85, 0.1, 0.8, 0.1],
            [0.85, 1.25, -0.85, 0.1, 0.8, 0.1],
            [-0.85, 1.25, -0.85, 0.1, 0.8, 0.1],
        ],
    );
    boxes(it, PANE, &[[0.0, 1.25, 0.0, 1.68, 0.8, 1.68]]);
    boxes(
        it,
        color,
        &[
            [0.28, 1.25, -0.86, 0.05, 0.8, 0.05],
            [-0.28, 1.25, -0.86, 0.05, 0.8, 0.05],
        ],
    );
    boxes(
        it,
        shade(GREEN, 0.7),
        &[[-0.4, 0.15, -0.92, 0.7, 1.95, 0.04]],
    );
    boxes(it, PANE, &[[-0.4, 1.35, -0.945, 0.45, 0.5, 0.01]]);
    upright(
        it,
        at(0.0, 2.25, 0.0),
        &[(0.0, 1.5), (0.08, 1.5), (0.5, 0.1)],
        4,
        shade(IRON, 2.0),
    );
    cans(it, IRON, &[[0.5, 2.3, 0.4, 0.06, 0.9]]);
    upright(it, at(0.5, 3.2, 0.4), &[(0.0, 0.12), (0.08, 0.03)], 8, IRON);
    boxes(it, WOOD, &[[0.55, 0.15, -1.15, 0.6, 0.06, 0.3]]);
    boxes(
        it,
        WOOD,
        &[
            [0.5, 0.0, -1.15, 0.01, 0.15, 0.2],
            [-0.5, 0.0, -1.15, 0.01, 0.15, 0.2],
        ],
    );
    orbs(it, RED, &[[0.55, 0.33, -1.15, 0.16, 0.22, 0.16]]);
    settle(it);
}
