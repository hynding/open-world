//! What stands in bars.

use super::bits::{
    BLUE, BRASS, COCOA, CREAM, CRUST, DARK, PANE, RED, WALNUT, YELLOW, each, gay, knob, turned,
    upright,
};
use super::fits::{boxes, cans, labels, orbs, rings, rods};
use super::parts::{strewn, words};
use super::{IRON, STEEL, WHITE, at};
use crate::glow::{GLOW, LANTERN_GLASS, PARTY_LIGHTS, SCREEN};
use crate::solid::{Color, Solid, shade};
use ow_math::Vec3;

/// A bar with a rail and three stools.
pub(crate) fn bar_with_stools(it: &mut Solid, color: Color) {
    boxes(it, color, &[[0.0, 0.0, 0.25, 2.2, 1.02, 0.4]]);
    for (x, _, _) in each(4, 1) {
        boxes(
            it,
            shade(color, 1.35),
            &[[x * 0.54, 0.14, 0.04, 0.44, 0.74, 0.03]],
        );
    }
    boxes(it, shade(color, 1.5), &[[0.0, 1.02, 0.2, 2.34, 0.06, 0.62]]);
    rods(it, 0.022, BRASS, &[[-1.1, 0.2, -0.05, 1.1, 0.2, -0.05]]);
    for (x, _, _) in each(3, 1) {
        let x = x * 0.72;
        rods(it, 0.012, BRASS, &[[x, 0.2, -0.05, x, 0.2, 0.05]]);
        cans(it, IRON, &[[x, 0.0, -0.42, 0.18, 0.02]]);
        cans(it, STEEL, &[[x, 0.02, -0.42, 0.025, 0.7]]);
        rings(it, Vec3::Y, (0.15, 0.01), STEEL, &[[x, 0.3, -0.42]]);
        upright(
            it,
            at(x, 0.7, -0.42),
            &[(0.0, 0.15), (0.02, 0.18), (0.07, 0.18), (0.09, 0.14)],
            14,
            RED,
        );
    }
    for (x, _, number) in each(4, 1) {
        upright(
            it,
            at(x * 0.5 + 0.1, 1.08, 0.05),
            &[(0.0, 0.03), (0.12, 0.036), (0.12, 0.03)],
            9,
            if number % 2 == 0 { YELLOW } else { PANE },
        );
    }
    boxes(it, BLUE, &[[-0.3, 1.08, 0.25, 0.4, 0.01, 0.2]]);
}

/// A high round table with two stools.
pub(crate) fn high_bar_table(it: &mut Solid, color: Color) {
    upright(
        it,
        at(0.0, 0.0, 0.0),
        &[(0.0, 0.28), (0.02, 0.28), (0.05, 0.04)],
        16,
        IRON,
    );
    cans(it, IRON, &[[0.0, 0.05, 0.0, 0.035, 0.98]]);
    upright(
        it,
        at(0.0, 1.03, 0.0),
        &[(0.0, 0.33), (0.04, 0.34)],
        20,
        color,
    );
    for x in [-0.62_f32, 0.62] {
        for (px, pz) in [
            (-0.14_f32, -0.14_f32),
            (0.14, -0.14),
            (-0.14, 0.14),
            (0.14, 0.14),
        ] {
            rods(
                it,
                0.013,
                IRON,
                &[[x + px, 0.0, pz, x + px * 0.7, 0.72, pz * 0.7]],
            );
        }
        rings(it, Vec3::Y, (0.15, 0.009), IRON, &[[x, 0.25, 0.0]]);
        upright(
            it,
            at(x, 0.72, 0.0),
            &[(0.0, 0.15), (0.04, 0.16)],
            14,
            shade(color, 1.2),
        );
    }
    upright(
        it,
        at(-0.1, 1.07, 0.05),
        &[(0.0, 0.03), (0.12, 0.036), (0.12, 0.03)],
        10,
        PANE,
    );
    upright(
        it,
        at(0.12, 1.07, -0.06),
        &[(0.0, 0.031), (0.1, 0.035)],
        9,
        YELLOW,
    );
    cans(it, DARK, &[[0.0, 1.07, -0.15, 0.05, 0.02]]);
}

/// A barrel with a round top to stand at.
pub(crate) fn barrel_table(it: &mut Solid, color: Color) {
    upright(
        it,
        at(0.0, 0.0, 0.0),
        &[
            (0.0, 0.25),
            (0.2, 0.31),
            (0.48, 0.33),
            (0.76, 0.31),
            (0.96, 0.25),
        ],
        16,
        color,
    );
    for y in [0.1_f32, 0.3, 0.64, 0.84] {
        let wide = 0.285 + 0.05 * (1.0 - (y - 0.48).abs() * 2.2);
        upright(it, at(0.0, y, 0.0), &[(0.0, wide), (0.05, wide)], 16, IRON);
    }
    upright(
        it,
        at(0.0, 0.96, 0.0),
        &[(0.0, 0.4), (0.045, 0.41)],
        20,
        shade(color, 0.6),
    );
    for (x, z, number) in [
        (-0.15_f32, 0.1_f32, 0_u8),
        (0.12, 0.14, 1),
        (0.05, -0.18, 0),
    ] {
        upright(
            it,
            at(x, 1.005, z),
            &[(0.0, 0.03), (0.11, 0.037)],
            9,
            if number == 0 { YELLOW } else { COCOA },
        );
    }
    cans(it, CREAM, &[[-0.15, 1.11, 0.1, 0.036, 0.018]]);
    boxes(it, RED, &[[-0.15, 1.005, -0.15, 0.14, 0.004, 0.1]]);
}

/// A curved seat round a small table.
pub(crate) fn round_booth(it: &mut Solid, color: Color) {
    for step in 0..11_u8 {
        let turn = (f32::from(step) - 5.0) * 0.38;
        turned(
            it,
            at(turn.sin() * 0.92, 0.0, turn.cos() * 0.92 - 0.25),
            (Vec3::Y, turn),
            |it| {
                it.block(at(0.0, 0.16, 0.0), at(0.38, 0.32, 0.5), DARK);
                it.bevelled(at(0.0, 0.39, -0.02), at(0.37, 0.16, 0.54), 0.03, color);
                it.bevelled(
                    at(0.0, 0.78, 0.24),
                    at(0.42, 0.78, 0.13),
                    0.03,
                    shade(color, 0.85),
                );
                knob(it, (0.0, 0.85), 0.17, 0.014, BRASS);
            },
        );
    }
    cans(it, IRON, &[[0.0, 0.0, -0.3, 0.22, 0.03]]);
    cans(it, IRON, &[[0.0, 0.03, -0.3, 0.04, 0.68]]);
    upright(
        it,
        at(0.0, 0.71, -0.3),
        &[(0.0, 0.42), (0.045, 0.43)],
        20,
        WALNUT,
    );
    orbs(it, LANTERN_GLASS, &[[0.0, 0.82, -0.3, 0.08, 0.12, 0.08]]);
    upright(
        it,
        at(0.2, 0.755, -0.35),
        &[(0.0, 0.03), (0.006, 0.006), (0.07, 0.006), (0.13, 0.04)],
        9,
        PANE,
    );
}

/// A screen and microphones to sing with.
pub(crate) fn karaoke_corner(it: &mut Solid, color: Color) {
    boxes(it, color, &[[0.0, 0.0, 0.1, 1.5, 0.16, 0.9]]);
    boxes(it, IRON, &[[0.0, 0.16, 0.45, 0.1, 1.7, 0.08]]);
    boxes(it, DARK, &[[0.0, 1.1, 0.38, 1.1, 0.66, 0.06]]);
    labels(it, SCREEN, &[[0.0, 1.43, 0.345, 1.04, 0.6]]);
    words(it, at(0.0, 1.5, 0.338), 0.13, "SING", WHITE);
    labels(it, YELLOW, &[[-0.2, 1.27, 0.34, 0.4, 0.05]]);
    labels(it, WHITE, &[[0.18, 1.27, 0.34, 0.34, 0.05]]);
    boxes(
        it,
        DARK,
        &[
            [0.62, 0.16, 0.35, 0.28, 0.8, 0.28],
            [-0.62, 0.16, 0.35, 0.28, 0.8, 0.28],
        ],
    );
    for side in [-1.0_f32, 1.0] {
        it.turned(
            (at(side * 0.62, 0.42, 0.2), -Vec3::Z),
            &[(0.0, 0.1), (0.02, 0.07)],
            14,
            STEEL,
        );
        it.turned(
            (at(side * 0.62, 0.72, 0.2), -Vec3::Z),
            &[(0.0, 0.07), (0.02, 0.05)],
            12,
            STEEL,
        );
    }
    for x in [-0.25_f32, 0.25] {
        cans(it, IRON, &[[x, 0.16, -0.15, 0.13, 0.02]]);
        rods(
            it,
            0.01,
            STEEL,
            &[
                [x, 0.18, -0.15, x, 1.4, -0.15],
                [x, 1.4, -0.15, x, 1.46, -0.28],
            ],
        );
        orbs(it, DARK, &[[x, 1.48, -0.32, 0.06, 0.06, 0.07]]);
    }
    for (x, _, number) in each(4, 1) {
        cans(
            it,
            PARTY_LIGHTS[usize::from(number % 4)],
            &[[x * 0.32, 0.02, -0.34, 0.03, 0.05]],
        );
    }
}

/// A mirror ball on a stand, with lamps.
pub(crate) fn mirror_ball(it: &mut Solid, _color: Color) {
    cans(it, IRON, &[[0.0, 0.0, 0.0, 0.3, 0.03]]);
    cans(it, IRON, &[[0.0, 0.03, 0.0, 0.025, 2.2]]);
    rods(
        it,
        0.02,
        IRON,
        &[
            [0.0, 2.2, 0.0, 0.0, 2.28, -0.4],
            [-0.4, 2.25, -0.15, 0.4, 2.25, -0.15],
        ],
    );
    rods(it, 0.006, STEEL, &[[0.0, 2.27, -0.38, 0.0, 2.06, -0.38]]);
    it.ball(at(0.0, 1.88, -0.38), at(0.38, 0.38, 0.38), 16, &|way| {
        shade(
            [0.7, 0.72, 0.76, 1.0],
            0.5 + 0.9 * (way.x * 37.0 + way.y * 53.0 + way.z * 29.0).sin().abs(),
        )
    });
    for (x, number) in [(-0.38_f32, 0_usize), (0.38, 2)] {
        turned(it, at(x, 2.12, -0.15), (Vec3::X, 0.9), |it| {
            cans(it, DARK, &[[0.0, -0.08, 0.0, 0.07, 0.16]]);
            cans(it, PARTY_LIGHTS[number], &[[0.0, -0.09, 0.0, 0.06, 0.012]]);
        });
    }
}

/// A machine with three reels and a lever.
pub(crate) fn one_armed_bandit(it: &mut Solid, color: Color) {
    boxes(it, DARK, &[[0.0, 0.0, 0.05, 0.62, 0.6, 0.55]]);
    boxes(it, color, &[[0.0, 0.6, 0.05, 0.62, 0.7, 0.5]]);
    it.turned(
        (at(-0.31, 1.3, 0.05), Vec3::X),
        &[(0.0, 0.25), (0.62, 0.25)],
        18,
        color,
    );
    boxes(
        it,
        BRASS,
        &[
            [0.0, 0.58, -0.24, 0.66, 0.05, 0.08],
            [0.0, 0.95, -0.22, 0.5, 0.26, 0.03],
        ],
    );
    for (x, _, number) in each(3, 1) {
        labels(it, WHITE, &[[x * 0.15, 1.08, -0.238, 0.13, 0.2]]);
        labels(it, gay(number), &[[x * 0.15, 1.08, -0.242, 0.07, 0.07]]);
    }
    labels(it, GLOW, &[[0.0, 1.33, -0.21, 0.44, 0.13]]);
    words(it, at(0.0, 1.34, -0.216), 0.07, "LUCKY", RED);
    cans(it, STEEL, &[[0.35, 0.8, 0.05, 0.02, 0.5]]);
    orbs(it, RED, &[[0.35, 1.34, 0.05, 0.08, 0.08, 0.08]]);
    boxes(it, STEEL, &[[0.0, 0.5, -0.26, 0.4, 0.08, 0.1]]);
    for (x, _, number) in each(4, 1) {
        cans(
            it,
            shade(gay(number), 1.3),
            &[[x * 0.11, 0.9, -0.2, 0.025, 0.03]],
        );
    }
    upright(
        it,
        at(0.0, 0.0, -0.62),
        &[
            (0.0, 0.16),
            (0.02, 0.16),
            (0.03, 0.03),
            (0.58, 0.03),
            (0.6, 0.17),
            (0.67, 0.17),
        ],
        12,
        WALNUT,
    );
}

/// A low stage with a stool and a lamp.
pub(crate) fn small_stage_corner(it: &mut Solid, color: Color) {
    boxes(it, color, &[[0.0, 0.0, 0.0, 2.4, 0.28, 1.6]]);
    for (x, _, _) in each(8, 1) {
        boxes(
            it,
            shade(color, 1.5),
            &[[x * 0.3, 0.28, 0.0, 0.28, 0.02, 1.58]],
        );
    }
    boxes(it, shade(RED, 0.5), &[[0.0, 0.3, 0.74, 2.4, 2.0, 0.05]]);
    for (x, _, _) in each(12, 1) {
        cans(it, shade(RED, 0.7), &[[x * 0.2, 0.3, 0.7, 0.07, 2.0]]);
    }
    cans(it, IRON, &[[-0.3, 0.3, 0.1, 0.17, 0.02]]);
    cans(it, IRON, &[[-0.3, 0.3, 0.1, 0.02, 0.7]]);
    upright(
        it,
        at(-0.3, 1.0, 0.1),
        &[(0.0, 0.16), (0.05, 0.17)],
        14,
        WALNUT,
    );
    cans(it, IRON, &[[0.3, 0.3, -0.2, 0.14, 0.02]]);
    rods(
        it,
        0.01,
        STEEL,
        &[
            [0.3, 0.3, -0.2, 0.3, 1.65, -0.2],
            [0.3, 1.65, -0.2, 0.24, 1.7, -0.28],
        ],
    );
    orbs(it, DARK, &[[0.23, 1.71, -0.31, 0.06, 0.06, 0.08]]);
    boxes(it, DARK, &[[0.85, 0.3, 0.1, 0.4, 0.5, 0.32]]);
    it.turned(
        (at(0.85, 0.55, -0.062), -Vec3::Z),
        &[(0.0, 0.15), (0.015, 0.1)],
        14,
        STEEL,
    );
}

/// A wall of pictures of happy guests.
pub(crate) fn photo_strip_wall(it: &mut Solid, color: Color) {
    boxes(it, color, &[[0.0, 0.7, 0.0, 1.6, 1.2, 0.04]]);
    for (x, y, number) in each(7, 4) {
        let (a, b) = strewn(number);
        let (x, y) = (x * 0.215 + a * 0.02, 1.3 + y * 0.28 + b * 0.02);
        turned(it, at(x, y, -0.024), (Vec3::Z, (a - 0.5) * 0.3), |it| {
            it.block(Vec3::ZERO, at(0.16, 0.2, 0.005), WHITE);
            it.block(
                at(0.0, 0.015, -0.003),
                at(0.13, 0.14, 0.004),
                shade(gay(number), 0.9),
            );
            it.block(at(0.02, -0.01, -0.005), at(0.05, 0.08, 0.004), CRUST);
        });
    }
}
