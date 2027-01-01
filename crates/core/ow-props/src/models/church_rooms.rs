//! What stands in churches.

use super::bits::{
    BLUE, BRASS, COCOA, CRUST, DARK, GREEN, RED, YELLOW, each, settle, turned, turns, two_sided,
    upright,
};
use super::fits::{boxes, orbs, rods};
use super::parts::{VIOLET, star};
use super::{IRON, STEEL, WHITE, WOOD, at};
use crate::solid::{Color, Solid, shade};
use ow_math::Vec3;

/// A raised place to preach from.
pub(crate) fn pulpit(it: &mut Solid, color: Color) {
    upright(
        it,
        at(0.0, 0.0, 0.0),
        &[
            (0.0, 0.4),
            (0.06, 0.4),
            (0.1, 0.2),
            (0.5, 0.18),
            (0.7, 0.5),
            (0.76, 0.56),
        ],
        8,
        color,
    );
    for (sin, cos, number) in turns(8) {
        rods(
            it,
            0.035,
            shade(color, 1.2),
            &[[sin * 0.5, 0.76, cos * 0.5, sin * 0.5, 1.7, cos * 0.5]],
        );
        if number == 3 || number == 4 {
            continue;
        }
        let (near, far) = ((f32::from(number) + 1.0) * std::f32::consts::TAU / 8.0).sin_cos();
        two_sided(
            it,
            &[
                at(sin * 0.49, 0.76, cos * 0.49),
                at(near * 0.49, 0.76, -far * 0.49),
                at(near * 0.49, 1.68, -far * 0.49),
                at(sin * 0.49, 1.68, cos * 0.49),
            ],
            shade(color, 1.1),
        );
    }
    upright(
        it,
        at(0.0, 1.68, 0.0),
        &[(0.0, 0.55), (0.05, 0.57), (0.05, 0.42), (0.0, 0.42)],
        8,
        shade(color, 1.2),
    );
    boxes(it, color, &[[0.0, 1.76, -0.44, 0.5, 0.03, 0.34]]);
    boxes(it, RED, &[[0.0, 1.3, -0.62, 0.4, 0.48, 0.01]]);
    boxes(it, RED, &[[0.0, 1.79, -0.46, 0.42, 0.01, 0.34]]);
    boxes(it, WHITE, &[[0.0, 1.8, -0.44, 0.34, 0.04, 0.24]]);
    boxes(
        it,
        YELLOW,
        &[
            [0.0, 1.42, -0.63, 0.04, 0.24, 0.008],
            [0.0, 1.54, -0.63, 0.14, 0.04, 0.008],
        ],
    );
    for step in 0..4_u8 {
        boxes(
            it,
            color,
            &[[
                0.0,
                0.0,
                0.5 + (3.0 - f32::from(step)) * 0.22 - 0.0,
                0.6,
                0.18 * (f32::from(step) + 1.0),
                0.22,
            ]],
        );
    }
}

/// A wooden room with three curtains.
pub(crate) fn confessional(it: &mut Solid, color: Color) {
    boxes(
        it,
        color,
        &[
            [0.0, 0.0, 0.45, 2.2, 2.2, 0.05],
            [0.0, 0.0, 0.0, 2.2, 0.12, 0.9],
            [0.0, 2.15, 0.0, 2.3, 0.12, 1.0],
        ],
    );
    for x in [-1.08_f32, -0.4, 0.4, 1.08] {
        boxes(it, shade(color, 1.15), &[[x, 0.12, 0.0, 0.06, 2.05, 0.9]]);
    }
    for (x, wide) in [(-0.74_f32, 0.6_f32), (0.0, 0.72), (0.74, 0.6)] {
        for fold in 0..6_u8 {
            let part = wide / 6.0;
            let place = x - wide * 0.5 + (f32::from(fold) + 0.5) * part;
            it.bar(
                at(place, if x == 0.0 { 0.75 } else { 0.25 }, -0.36),
                at(place, 1.95, -0.36),
                part * 0.52,
                7,
                shade(VIOLET, 1.0 + 0.2 * f32::from(fold % 2)),
            );
        }
        boxes(it, shade(color, 1.2), &[[x, 1.95, -0.42, wide, 0.2, 0.05]]);
    }
    boxes(
        it,
        shade(color, 1.1),
        &[[0.0, 0.12, -0.42, 0.74, 0.62, 0.05]],
    );
    boxes(it, shade(color, 1.3), &[[0.0, 0.2, -0.45, 0.5, 0.44, 0.02]]);
    boxes(
        it,
        BRASS,
        &[
            [0.0, 2.34, -0.3, 0.06, 0.36, 0.05],
            [0.0, 2.52, -0.3, 0.22, 0.05, 0.05],
        ],
    );
    boxes(it, shade(color, 1.2), &[[0.0, 2.25, -0.3, 0.7, 0.09, 0.3]]);
    settle(it);
}

/// A stable with a child in a crib.
pub(crate) fn nativity_scene(it: &mut Solid, color: Color) {
    for x in [-0.75_f32, 0.75] {
        boxes(
            it,
            color,
            &[
                [x, 0.0, 0.3, 0.07, 1.1, 0.07],
                [x, 0.0, -0.3, 0.07, 1.1, 0.07],
            ],
        );
    }
    boxes(it, shade(color, 0.8), &[[0.0, 0.0, 0.33, 1.5, 1.1, 0.03]]);
    two_sided(
        it,
        &[
            at(-0.9, 1.0, -0.4),
            at(0.0, 1.5, -0.4),
            at(0.0, 1.5, 0.4),
            at(-0.9, 1.0, 0.4),
        ],
        shade(CRUST, 1.3),
    );
    two_sided(
        it,
        &[
            at(0.0, 1.5, -0.4),
            at(0.9, 1.0, -0.4),
            at(0.9, 1.0, 0.4),
            at(0.0, 1.5, 0.4),
        ],
        shade(CRUST, 1.2),
    );
    two_sided(
        it,
        &[
            at(-0.75, 1.1, 0.33),
            at(0.75, 1.1, 0.33),
            at(0.0, 1.5, 0.33),
        ],
        shade(color, 0.8),
    );
    star(it, at(0.0, 1.55, -0.42), 0.16, YELLOW);
    boxes(it, shade(YELLOW, 0.7), &[[0.0, 0.0, 0.0, 1.5, 0.03, 0.65]]);
    boxes(
        it,
        color,
        &[
            [0.12, 0.03, -0.12, 0.03, 0.22, 0.2],
            [-0.12, 0.03, -0.12, 0.03, 0.22, 0.2],
        ],
    );
    boxes(it, YELLOW, &[[0.0, 0.2, -0.12, 0.3, 0.07, 0.2]]);
    orbs(it, WHITE, &[[0.0, 0.3, -0.12, 0.2, 0.09, 0.1]]);
    orbs(
        it,
        [0.5, 0.28, 0.18, 1.0],
        &[[-0.11, 0.32, -0.12, 0.07, 0.07, 0.07]],
    );
    for (x, z, robe, cloak) in [
        (-0.34_f32, -0.05_f32, shade(BLUE, 1.5), WHITE),
        (0.34, -0.02, CRUST, shade(COCOA, 2.0)),
        (-0.62, -0.3, RED, YELLOW),
        (0.62, -0.3, VIOLET, YELLOW),
    ] {
        upright(
            it,
            at(x, 0.03, z),
            &[(0.0, 0.13), (0.3, 0.1), (0.46, 0.08), (0.5, 0.04)],
            10,
            robe,
        );
        orbs(
            it,
            [0.45, 0.25, 0.16, 1.0],
            &[[x, 0.59, z, 0.11, 0.13, 0.11]],
        );
        upright(
            it,
            at(x, 0.6, z + 0.015),
            &[(0.0, 0.075), (0.06, 0.06), (0.09, 0.01)],
            10,
            cloak,
        );
    }
    for (x, tone) in [(-0.15_f32, shade(CRUST, 0.6)), (0.15, shade(STEEL, 0.7))] {
        orbs(it, tone, &[[x, 0.28, 0.16, 0.2, 0.2, 0.32]]);
        orbs(it, tone, &[[x, 0.42, -0.02, 0.11, 0.12, 0.16]]);
        boxes(
            it,
            tone,
            &[
                [0.04 + x, 0.0, 0.1, 0.03, 0.22, 0.03],
                [-(0.04 + x), 0.0, 0.1, 0.03, 0.22, 0.03],
            ],
        );
    }
    settle(it);
}

/// Steps for a choir to stand on.
pub(crate) fn choir_steps(it: &mut Solid, color: Color) {
    for step in 0..3_u8 {
        let (y, z) = (
            0.2 * (f32::from(step) + 1.0),
            -0.45 + f32::from(step) * 0.45,
        );
        boxes(it, color, &[[0.0, y - 0.04, z, 2.4, 0.04, 0.45]]);
        boxes(it, shade(RED, 0.7), &[[0.0, y, z, 2.36, 0.008, 0.4]]);
        boxes(
            it,
            shade(color, 0.7),
            &[[0.0, y - 0.2, z - 0.21, 2.36, 0.16, 0.02]],
        );
        boxes(
            it,
            IRON,
            &[
                [1.1, 0.0, z + 0.15, 0.04, y - 0.04, 0.04],
                [-1.1, 0.0, z + 0.15, 0.04, y - 0.04, 0.04],
                [0.4, 0.0, z + 0.15, 0.04, y - 0.04, 0.04],
                [-0.4, 0.0, z + 0.15, 0.04, y - 0.04, 0.04],
            ],
        );
    }
    rods(
        it,
        0.018,
        STEEL,
        &[
            [1.15, 0.6, 0.66, 1.15, 1.55, 0.66],
            [-1.15, 0.6, 0.66, -1.15, 1.55, 0.66],
            [0.4, 0.6, 0.66, 0.4, 1.55, 0.66],
            [-0.4, 0.6, 0.66, -0.4, 1.55, 0.66],
        ],
    );
    rods(it, 0.018, STEEL, &[[-1.15, 1.55, 0.66, 1.15, 1.55, 0.66]]);
    rods(it, 0.012, STEEL, &[[-1.15, 1.1, 0.66, 1.15, 1.1, 0.66]]);
}

/// A small desk to kneel at.
pub(crate) fn prayer_desk(it: &mut Solid, color: Color) {
    boxes(
        it,
        color,
        &[
            [0.0, 0.0, 0.25, 0.6, 0.75, 0.04],
            [0.0, 0.05, -0.05, 0.6, 0.04, 0.5],
        ],
    );
    boxes(
        it,
        color,
        &[
            [0.29, 0.0, -0.02, 0.03, 0.2, 0.58],
            [-0.29, 0.0, -0.02, 0.03, 0.2, 0.58],
            [0.29, 0.2, 0.2, 0.03, 0.6, 0.16],
            [-0.29, 0.2, 0.2, 0.03, 0.6, 0.16],
        ],
    );
    boxes(it, RED, &[[0.0, 0.19, -0.15, 0.54, 0.07, 0.26]]);
    boxes(it, color, &[[0.0, 0.15, -0.05, 0.58, 0.04, 0.5]]);
    turned(it, at(0.0, 0.82, 0.14), (Vec3::X, -0.35), |it| {
        it.bevelled(Vec3::ZERO, at(0.66, 0.04, 0.32), 0.01, color);
        boxes(it, RED, &[[0.0, 0.02, -0.02, 0.6, 0.03, 0.2]]);
        boxes(it, DARK, &[[0.0, 0.05, 0.0, 0.14, 0.03, 0.18]]);
    });
}

/// A window of coloured glass on a stand.
pub(crate) fn coloured_window(it: &mut Solid, color: Color) {
    boxes(it, WOOD, &[[0.0, 0.0, 0.0, 1.1, 0.1, 0.4]]);
    boxes(
        it,
        IRON,
        &[
            [0.5, 0.1, 0.0, 0.05, 1.45, 0.05],
            [-0.5, 0.1, 0.0, 0.05, 1.45, 0.05],
        ],
    );
    boxes(
        it,
        IRON,
        &[
            [0.0, 0.1, 0.0, 1.0, 0.05, 0.05],
            [0.0, 0.7, 0.0, 1.0, 0.02, 0.04],
            [0.0, 1.25, 0.0, 1.0, 0.02, 0.04],
        ],
    );
    for step in 0..8_u8 {
        let (from, to) = (
            std::f32::consts::PI * f32::from(step) / 8.0,
            std::f32::consts::PI * f32::from(step + 1) / 8.0,
        );
        it.bar(
            at(from.cos() * 0.5, 1.55 + from.sin() * 0.5, 0.0),
            at(to.cos() * 0.5, 1.55 + to.sin() * 0.5, 0.0),
            0.027,
            7,
            IRON,
        );
        two_sided(
            it,
            &[
                at(0.0, 1.55, 0.0),
                at(from.cos() * 0.47, 1.55 + from.sin() * 0.47, 0.0),
                at(to.cos() * 0.47, 1.55 + to.sin() * 0.47, 0.0),
            ],
            if step % 2 == 0 {
                color
            } else {
                shade(RED, 1.3)
            },
        );
    }
    for (x, y, number) in each(5, 7) {
        let (x, y) = (x * 0.19, 0.85 + y * 0.2);
        let tones = [
            color,
            shade(GREEN, 2.0),
            YELLOW,
            shade(RED, 1.4),
            shade(VIOLET, 1.6),
        ];
        let (one, two) = (
            tones[usize::from((number * 3 + number / 5) % 5)],
            tones[usize::from((number * 2 + 1) % 5)],
        );
        two_sided(
            it,
            &[
                at(x - 0.095, y - 0.1, 0.0),
                at(x + 0.095, y - 0.1, 0.0),
                at(x - 0.095, y + 0.1, 0.0),
            ],
            one,
        );
        two_sided(
            it,
            &[
                at(x + 0.095, y - 0.1, 0.0),
                at(x + 0.095, y + 0.1, 0.0),
                at(x - 0.095, y + 0.1, 0.0),
            ],
            two,
        );
    }
    orbs(it, WHITE, &[[0.0, 1.0, 0.0, 0.3, 0.42, 0.06]]);
    orbs(it, YELLOW, &[[0.0, 1.32, 0.0, 0.24, 0.24, 0.05]]);
    orbs(
        it,
        [0.5, 0.28, 0.18, 1.0],
        &[[0.0, 1.3, 0.0, 0.14, 0.17, 0.07]],
    );
}
