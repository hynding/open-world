//! What stands where ships are unloaded.

use super::bits::{
    BLUE, BRASS, CONCRETE, DARK, GREEN, ORANGE, PANE, RED, SAND, corners, each, settle, turned,
    turns, two_sided, upright,
};
use super::fits::{boxes, cans, labels, orbs, plain, rings, rods, wheels};
use super::parts::{WARNING, words};
use super::{IRON, STEEL, WHITE, at};
use crate::glow::{GLOW, SIGNAL_RED};
use crate::solid::{Color, Solid, round, shade};
use ow_math::Vec3;
use std::f32::consts::PI;

/// Three sea containers, one on another.
pub(crate) fn tower_of_containers(it: &mut Solid, color: Color) {
    for level in 0..3_u8 {
        let y = f32::from(level) * 2.6;
        let tone = [color, shade(ORANGE, 0.7), GREEN][usize::from(level)];
        let x = f32::from(level % 2) * 0.06;
        boxes(it, tone, &[[x, y, 0.0, 2.4, 2.56, 6.05]]);
        for side in [-1.0_f32, 1.0] {
            for number in 0..14_u8 {
                plain(
                    it,
                    shade(tone, 0.8),
                    &[[
                        x + side * 1.2,
                        y + 0.15,
                        f32::from(number) * 0.42 - 2.73,
                        0.05,
                        2.25,
                        0.2,
                    ]],
                );
            }
            boxes(
                it,
                shade(tone, 1.2),
                &[[x + side * 1.19, y + 1.1, 1.6, 0.07, 0.45, 1.9]],
            );
        }
        for number in 0..4_u8 {
            rods(
                it,
                0.025,
                STEEL,
                &[[
                    x + f32::from(number) * 0.5 - 0.75,
                    y + 0.15,
                    -3.06,
                    x + f32::from(number) * 0.5 - 0.75,
                    y + 2.4,
                    -3.06,
                ]],
            );
        }
        boxes(
            it,
            shade(tone, 0.6),
            &[[x, y + 0.1, -3.03, 0.03, 2.35, 0.03]],
        );
        labels(it, WHITE, &[[x + 0.6, y + 2.1, -3.045, 0.6, 0.2]]);
    }
}

/// A sea container on a trailer without its truck.
pub(crate) fn container_on_wheels(it: &mut Solid, color: Color) {
    boxes(
        it,
        IRON,
        &[
            [0.4, 0.95, 0.0, 0.14, 0.22, 6.6],
            [-0.4, 0.95, 0.0, 0.14, 0.22, 6.6],
        ],
    );
    boxes(it, color, &[[0.0, 1.18, 0.2, 2.4, 2.56, 6.05]]);
    for side in [-1.0_f32, 1.0] {
        for number in 0..14_u8 {
            plain(
                it,
                shade(color, 0.8),
                &[[
                    side * 1.2,
                    1.33,
                    f32::from(number) * 0.42 - 2.53,
                    0.05,
                    2.25,
                    0.2,
                ]],
            );
        }
    }
    for z in [1.9_f32, 2.9] {
        wheels(it, (0.5, 0.5), STEEL, &[[0.9, 0.5, z], [-0.9, 0.5, z]]);
        rods(it, 0.07, IRON, &[[-0.9, 0.5, z, 0.9, 0.5, z]]);
    }
    boxes(
        it,
        IRON,
        &[
            [0.7, 0.0, -1.9, 0.12, 1.0, 0.12],
            [-0.7, 0.0, -1.9, 0.12, 1.0, 0.12],
        ],
    );
    boxes(
        it,
        IRON,
        &[
            [0.7, 0.0, -1.9, 0.3, 0.06, 0.3],
            [-0.7, 0.0, -1.9, 0.3, 0.06, 0.3],
        ],
    );
    boxes(it, IRON, &[[0.0, 1.5, 3.24, 0.03, 2.0, 0.03]]);
    boxes(
        it,
        RED,
        &[
            [0.9, 0.95, 3.32, 0.3, 0.14, 0.04],
            [-0.9, 0.95, 3.32, 0.3, 0.14, 0.04],
        ],
    );
    boxes(it, IRON, &[[0.0, 0.6, 3.3, 2.2, 0.1, 0.08]]);
}

/// A heavy truck with an arm for containers.
pub(crate) fn truck_that_lifts_containers(it: &mut Solid, color: Color) {
    it.bevelled(at(0.0, 1.35, 0.8), at(2.2, 0.9, 5.2), 0.1, color);
    wheels(
        it,
        (0.75, 0.7),
        WHITE,
        &[[1.25, 0.75, -1.2], [-1.25, 0.75, -1.2]],
    );
    wheels(
        it,
        (0.6, 0.5),
        WHITE,
        &[[1.15, 0.6, 2.6], [-1.15, 0.6, 2.6]],
    );
    boxes(it, shade(color, 0.8), &[[0.0, 1.8, 2.9, 2.3, 0.7, 1.1]]);
    boxes(it, DARK, &[[0.0, 1.8, 0.7, 0.95, 1.3, 1.1]]);
    boxes(it, PANE, &[[0.0, 2.1, 0.12, 0.85, 0.85, 0.03]]);
    boxes(it, color, &[[0.0, 3.1, 0.7, 1.05, 0.1, 1.2]]);
    turned(it, at(0.0, 3.0, 2.2), (Vec3::X, 0.36), |it| {
        for x in [-0.72_f32, 0.72] {
            boxes(it, color, &[[x, -0.2, -1.9, 0.2, 0.4, 4.6]]);
            boxes(it, STEEL, &[[x, -0.14, -4.6, 0.14, 0.28, 1.0]]);
        }
    });
    boxes(it, color, &[[0.0, 4.6, -2.3, 1.7, 0.3, 0.3]]);
    rods(it, 0.12, IRON, &[[0.0, 4.6, -2.3, 0.0, 3.9, -2.4]]);
    boxes(it, WARNING, &[[0.0, 3.7, -2.4, 5.4, 0.26, 0.5]]);
    boxes(
        it,
        WARNING,
        &[
            [2.7, 3.5, -2.4, 0.2, 0.45, 2.2],
            [-2.7, 3.5, -2.4, 0.2, 0.45, 2.2],
        ],
    );
    rods(
        it,
        0.08,
        STEEL,
        &[
            [0.72, 1.8, -0.6, 0.72, 3.6, -0.4],
            [-0.72, 1.8, -0.6, -0.72, 3.6, -0.4],
        ],
    );
    orbs(it, ORANGE, &[[0.0, 3.32, 0.7, 0.2, 0.22, 0.2]]);
    settle(it);
}

/// A tall funnel that fills trucks with grain.
pub(crate) fn hopper_for_grain(it: &mut Solid, color: Color) {
    cans(
        it,
        shade(color, 0.8),
        &[
            [1.3, 0.0, 1.3, 0.1, 4.2],
            [-1.3, 0.0, 1.3, 0.1, 4.2],
            [1.3, 0.0, -1.3, 0.1, 4.2],
            [-1.3, 0.0, -1.3, 0.1, 4.2],
        ],
    );
    for side in [-1.0_f32, 1.0] {
        two_sided(
            it,
            &[
                at(side * 1.5, 5.2, -1.5),
                at(side * 1.5, 5.2, 1.5),
                at(side * 0.35, 2.9, 0.35),
                at(side * 0.35, 2.9, -0.35),
            ],
            color,
        );
        two_sided(
            it,
            &[
                at(-1.5, 5.2, side * 1.5),
                at(1.5, 5.2, side * 1.5),
                at(0.35, 2.9, side * 0.35),
                at(-0.35, 2.9, side * 0.35),
            ],
            shade(color, 0.85),
        );
        boxes(
            it,
            shade(color, 1.2),
            &[
                [side * 1.5, 5.1, 0.0, 0.1, 0.2, 3.1],
                [0.0, 5.1, side * 1.5, 3.1, 0.2, 0.1],
            ],
        );
    }
    boxes(it, shade(color, 0.8), &[[0.0, 2.5, 0.0, 0.74, 0.45, 0.74]]);
    upright(
        it,
        at(0.0, 4.9, 0.0),
        &[(0.0, 1.3), (0.5, 0.6), (0.65, 0.05)],
        12,
        shade(SAND, 1.1),
    );
    rods(
        it,
        0.05,
        shade(color, 0.8),
        &[
            [-1.3, 2.0, 1.3, 1.3, 4.0, 1.3],
            [-1.3, 2.0, -1.3, 1.3, 4.0, -1.3],
            [1.3, 2.0, 1.3, -1.3, 4.0, 1.3],
            [1.3, 2.0, -1.3, -1.3, 4.0, -1.3],
        ],
    );
    upright(
        it,
        at(0.2, 0.0, 0.1),
        &[(0.0, 0.6), (0.2, 0.3), (0.3, 0.03)],
        11,
        SAND,
    );
    rods(
        it,
        0.025,
        WARNING,
        &[
            [0.25, 0.0, 1.55, 0.25, 5.2, 1.55],
            [-0.25, 0.0, 1.55, -0.25, 5.2, 1.55],
        ],
    );
    for rung in 0..14_u8 {
        rods(
            it,
            0.014,
            WARNING,
            &[[
                -0.25,
                0.3 + f32::from(rung) * 0.35,
                1.55,
                0.25,
                0.3 + f32::from(rung) * 0.35,
                1.55,
            ]],
        );
    }
}

/// Planks in bundles with straps.
pub(crate) fn bundles_of_planks(it: &mut Solid, color: Color) {
    for level in 0..2_u8 {
        for (x, _, number) in each(2, 1) {
            let (x, y) = (x * 1.25, f32::from(level) * 0.82);
            boxes(
                it,
                shade(color, 0.6),
                &[[x, y, 1.2, 1.1, 0.1, 0.12], [x, y, -1.2, 1.1, 0.1, 0.12]],
            );
            for (a, b, piece) in each(5, 5) {
                plain(
                    it,
                    shade(
                        color,
                        0.82 + f32::from((piece * 3 + number + level) % 5) * 0.08,
                    ),
                    &[[x + a * 0.22, y + 0.4 + b * 0.135, 0.0, 0.21, 0.125, 3.6]],
                );
            }
            for z in [-1.1_f32, 1.1] {
                boxes(it, BLUE, &[[x, y + 0.08, z, 1.12, 0.71, 0.05]]);
            }
        }
    }
}

/// The steel frame that cranes lift containers with.
pub(crate) fn spreader_in_its_stand(it: &mut Solid, color: Color) {
    boxes(
        it,
        IRON,
        &[
            [1.1, 0.0, 2.6, 0.2, 0.8, 0.2],
            [-1.1, 0.0, 2.6, 0.2, 0.8, 0.2],
            [1.1, 0.0, -2.6, 0.2, 0.8, 0.2],
            [-1.1, 0.0, -2.6, 0.2, 0.8, 0.2],
        ],
    );
    boxes(
        it,
        color,
        &[
            [0.5, 0.85, 0.0, 0.25, 0.35, 5.6],
            [-0.5, 0.85, 0.0, 0.25, 0.35, 5.6],
        ],
    );
    boxes(
        it,
        color,
        &[
            [0.0, 0.8, 2.75, 2.5, 0.3, 0.3],
            [0.0, 0.8, -2.75, 2.5, 0.3, 0.3],
        ],
    );
    boxes(
        it,
        shade(color, 0.8),
        &[
            [1.18, 0.55, 2.85, 0.14, 0.35, 0.2],
            [-1.18, 0.55, 2.85, 0.14, 0.35, 0.2],
            [1.18, 0.55, -2.85, 0.14, 0.35, 0.2],
            [-1.18, 0.55, -2.85, 0.14, 0.35, 0.2],
        ],
    );
    boxes(it, color, &[[0.0, 1.2, 0.0, 1.3, 0.3, 1.6]]);
    boxes(it, IRON, &[[0.0, 1.5, 0.0, 0.9, 0.25, 0.9]]);
    for (x, z) in corners(0.35, 0.3) {
        rings(it, Vec3::X, (0.2, 0.05), STEEL, &[[x, 1.95, z]]);
    }
    for (x, z, _) in each(2, 4) {
        boxes(it, DARK, &[[x * 1.0, 0.95, z * 1.3, 0.27, 0.12, 0.4]]);
    }
}

/// Ropes of ships as thick as arms, in coils.
pub(crate) fn ropes_as_thick_as_arms(it: &mut Solid, color: Color) {
    for (x, z, high, tone) in [
        (-0.55_f32, 0.1_f32, 4_u8, color),
        (0.5, 0.25, 3, shade(color, 0.8)),
        (0.1, -0.5, 2, BLUE),
    ] {
        for level in 0..high {
            it.hoop(
                &round(
                    at(x, 0.07 + f32::from(level) * 0.12, z),
                    Vec3::Y,
                    (0.42, 0.42),
                    14,
                ),
                0.07,
                5,
                shade(tone, 0.9 + f32::from(level % 2) * 0.15),
            );
            it.hoop(
                &round(
                    at(x, 0.07 + f32::from(level) * 0.12, z),
                    Vec3::Y,
                    (0.28, 0.28),
                    10,
                ),
                0.07,
                5,
                tone,
            );
        }
    }
    it.pipe(
        &[
            at(-0.95, 0.08, 0.0),
            at(-1.2, 0.06, -0.3),
            at(-1.0, 0.06, -0.7),
            at(-0.5, 0.06, -0.85),
        ],
        0.06,
        6,
        color,
    );
    settle(it);
}

/// A tall mast with a ring of lamps.
pub(crate) fn lamp_mast_of_a_port(it: &mut Solid, color: Color) {
    cans(it, CONCRETE, &[[0.0, 0.0, 0.0, 0.6, 0.5]]);
    upright(it, at(0.0, 0.5, 0.0), &[(0.0, 0.24), (9.0, 0.1)], 12, color);
    rings(it, Vec3::Y, (0.85, 0.05), color, &[[0.0, 9.3, 0.0]]);
    for (sin, cos, _) in turns(4) {
        rods(
            it,
            0.03,
            color,
            &[[0.0, 9.3, 0.0, sin * 0.85, 9.3, cos * 0.85]],
        );
    }
    for (sin, cos, _) in turns(8) {
        turned(
            it,
            at(sin * 0.95, 9.2, cos * 0.95),
            (Vec3::Y, sin.atan2(cos) + PI),
            |it| {
                it.block(at(0.0, 0.0, 0.0), at(0.4, 0.3, 0.16), IRON);
                it.block(at(0.0, 0.0, -0.085), at(0.34, 0.24, 0.02), GLOW);
            },
        );
    }
    cans(it, SIGNAL_RED, &[[0.0, 9.5, 0.0, 0.06, 0.16]]);
    boxes(it, IRON, &[[0.0, 0.6, -0.27, 0.3, 0.6, 0.08]]);
}

/// A hut of a container with a window and a stair.
pub(crate) fn mooring_hands_hut(it: &mut Solid, color: Color) {
    boxes(it, color, &[[0.0, 0.2, 0.0, 4.2, 2.4, 2.3]]);
    for number in 0..10_u8 {
        boxes(
            it,
            shade(color, 0.85),
            &[
                [f32::from(number) * 0.42 - 1.9, 0.3, 1.16, 0.2, 2.2, 0.05],
                [f32::from(number) * 0.42 - 1.9, 0.3, -1.16, 0.2, 2.2, 0.05],
            ],
        );
    }
    boxes(
        it,
        IRON,
        &[
            [1.9, 0.0, 0.95, 0.3, 0.2, 0.3],
            [-1.9, 0.0, 0.95, 0.3, 0.2, 0.3],
            [1.9, 0.0, -0.95, 0.3, 0.2, 0.3],
            [-1.9, 0.0, -0.95, 0.3, 0.2, 0.3],
        ],
    );
    boxes(it, WHITE, &[[0.9, 1.1, -1.2, 1.5, 1.0, 0.05]]);
    boxes(it, PANE, &[[0.9, 1.16, -1.225, 1.38, 0.88, 0.03]]);
    boxes(it, BLUE, &[[-1.1, 0.3, -1.2, 0.9, 2.0, 0.05]]);
    orbs(it, BRASS, &[[-0.8, 1.25, -1.25, 0.07, 0.07, 0.07]]);
    boxes(
        it,
        STEEL,
        &[
            [-1.1, 0.0, -1.55, 1.0, 0.1, 0.5],
            [-1.1, 0.1, -1.38, 1.0, 0.1, 0.3],
        ],
    );
    boxes(it, WHITE, &[[1.5, 2.6, 0.5, 0.8, 0.45, 0.6]]);
    labels(it, DARK, &[[1.5, 2.82, 0.195, 0.5, 0.3]]);
    cans(it, RED, &[[-1.9, 0.5, -1.3, 0.09, 0.6]]);
    words(it, at(0.9, 2.35, -1.21), 0.2, "PORT", BLUE);
    settle(it);
}
