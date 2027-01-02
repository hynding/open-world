//! More of what stands in halls.

use super::bits::{
    BLUE, BRASS, CREAM, DARK, GREEN, LEAF, ORANGE, PANE, RED, YELLOW, at_each, each, gay, leaf,
    orb, turns, two_sided, upright,
};
use super::fits::{beads, boxes, cans, orbs, pegs, plain, rings, rods};
use super::parts::{PINK, VIOLET, crown, strewn, words};
use super::{STEEL, WHITE, WOOD, at};
use crate::solid::{Color, Solid, shade};
use ow_math::Vec3;

/// A model of a spine on a stand.
pub(crate) fn model_of_a_spine(it: &mut Solid, color: Color) {
    cans(it, DARK, &[[0.0, 0.0, 0.0, 0.18, 0.03]]);
    rods(it, 0.012, STEEL, &[[0.0, 0.03, 0.06, 0.0, 1.5, 0.06]]);
    for number in 0..20_u8 {
        let t = f32::from(number) / 19.0;
        let (y, z) = (0.62 + t * 0.78, (t * 9.0).sin() * 0.03);
        let wide = 0.1 - t * 0.045;
        boxes(it, color, &[[0.0, y, z, wide, 0.024, wide * 0.8]]);
        boxes(
            it,
            shade(color, 0.85),
            &[[0.0, y + 0.005, z + wide * 0.6, 0.014, 0.014, wide]],
        );
        rods(
            it,
            0.006,
            shade(color, 0.85),
            &[
                [
                    wide * 0.4,
                    y + 0.01,
                    z + wide * 0.3,
                    wide * 1.1,
                    y + 0.005,
                    z + wide * 0.6,
                ],
                [
                    -(wide * 0.4),
                    y + 0.01,
                    z + wide * 0.3,
                    -(wide * 1.1),
                    y + 0.005,
                    z + wide * 0.6,
                ],
            ],
        );
    }
    for side in [-1.0_f32, 1.0] {
        orbs(it, color, &[[side * 0.11, 0.56, 0.0, 0.16, 0.17, 0.1]]);
    }
    orbs(it, color, &[[0.0, 1.5, 0.0, 0.15, 0.18, 0.19]]);
    orbs(
        it,
        DARK,
        &[
            [0.032, 1.5, -0.085, 0.035, 0.035, 0.02],
            [-0.032, 1.5, -0.085, 0.035, 0.035, 0.02],
        ],
    );
    boxes(it, color, &[[0.0, 1.39, -0.06, 0.07, 0.03, 0.05]]);
}

/// A stand with gel for clean hands.
pub(crate) fn hand_gel_stand(it: &mut Solid, color: Color) {
    cans(it, STEEL, &[[0.0, 0.0, 0.0, 0.18, 0.025]]);
    cans(it, STEEL, &[[0.0, 0.025, 0.0, 0.02, 1.0]]);
    boxes(it, color, &[[0.0, 0.95, -0.03, 0.14, 0.3, 0.12]]);
    plain(it, BLUE, &[[0.0, 1.08, -0.092, 0.1, 0.12, 0.004]]);
    plain(
        it,
        WHITE,
        &[
            [0.0, 1.11, -0.096, 0.02, 0.06, 0.003],
            [0.0, 1.13, -0.096, 0.06, 0.02, 0.003],
        ],
    );
    boxes(it, DARK, &[[0.0, 0.92, -0.06, 0.05, 0.04, 0.05]]);
    boxes(it, color, &[[0.0, 0.72, -0.07, 0.18, 0.015, 0.14]]);
    boxes(it, color, &[[0.0, 1.3, 0.02, 0.26, 0.34, 0.015]]);
    words(it, at(0.0, 1.47, 0.01), 0.07, "CLEAN", BLUE);
}

/// A low table of toys for those who wait.
pub(crate) fn toys_for_those_who_wait(it: &mut Solid, color: Color) {
    boxes(it, color, &[[0.0, 0.4, 0.0, 0.8, 0.05, 0.6]]);
    boxes(
        it,
        shade(color, 0.8),
        &[
            [0.34, 0.0, 0.24, 0.06, 0.4, 0.06],
            [-0.34, 0.0, 0.24, 0.06, 0.4, 0.06],
            [0.34, 0.0, -0.24, 0.06, 0.4, 0.06],
            [-0.34, 0.0, -0.24, 0.06, 0.4, 0.06],
        ],
    );
    it.pipe(
        &[
            at(-0.3, 0.45, 0.1),
            at(-0.3, 0.75, 0.1),
            at(-0.1, 0.85, 0.0),
            at(0.05, 0.6, 0.1),
            at(0.2, 0.8, 0.05),
            at(0.25, 0.45, 0.0),
        ],
        0.012,
        6,
        BLUE,
    );
    it.pipe(
        &[
            at(-0.2, 0.45, -0.05),
            at(-0.18, 0.66, -0.07),
            at(-0.05, 0.76, -0.07),
            at(0.06, 0.68, -0.08),
            at(0.12, 0.45, -0.1),
        ],
        0.012,
        6,
        YELLOW,
    );
    for (number, (x, y, z)) in [
        (-0.3_f32, 0.6_f32, 0.1_f32),
        (-0.2, 0.8, 0.05),
        (0.12, 0.7, 0.08),
        (-0.18, 0.58, -0.07),
        (-0.05, 0.74, -0.08),
        (0.1, 0.55, -0.09),
    ]
    .into_iter()
    .enumerate()
    {
        orb(
            it,
            at(x, y, z),
            at(0.05, 0.05, 0.05),
            7,
            gay((number % 5) as u8),
        );
    }
    for (x, _, number) in each(3, 1) {
        boxes(it, gay(number), &[[0.28, 0.45, x * 0.12, 0.07, 0.07, 0.07]]);
    }
    boxes(it, gay(1), &[[0.28, 0.52, 0.0, 0.07, 0.07, 0.07]]);
    boxes(it, GREEN, &[[-0.15, 0.45, -0.22, 0.2, 0.015, 0.14]]);
    cans(it, YELLOW, &[[0.55, 0.0, -0.1, 0.13, 0.26]]);
    cans(it, BLUE, &[[-0.56, 0.0, 0.1, 0.13, 0.26]]);
}

/// A volcano for the science fair.
pub(crate) fn small_volcano(it: &mut Solid, color: Color) {
    boxes(it, shade(WOOD, 1.5), &[[0.0, 0.66, 0.0, 1.1, 0.04, 0.6]]);
    boxes(
        it,
        shade(WOOD, 1.3),
        &[
            [0.48, 0.0, 0.24, 0.06, 0.66, 0.06],
            [-0.48, 0.0, 0.24, 0.06, 0.66, 0.06],
            [0.48, 0.0, -0.24, 0.06, 0.66, 0.06],
            [-0.48, 0.0, -0.24, 0.06, 0.66, 0.06],
        ],
    );
    boxes(it, WHITE, &[[0.0, 0.7, 0.22, 1.0, 0.6, 0.02]]);
    words(it, at(0.0, 1.19, 0.205), 0.1, "VOLCANO", RED);
    it.turned(
        (at(0.0, 0.7, -0.03), Vec3::Y),
        &[
            (0.0, 0.23),
            (0.1, 0.16),
            (0.2, 0.09),
            (0.28, 0.055),
            (0.28, 0.035),
            (0.24, 0.02),
        ],
        11,
        color,
    );
    for (sin, cos, number) in turns(5) {
        rods(
            it,
            0.016,
            shade(RED, 1.4),
            &[[
                sin * 0.05,
                0.98,
                -0.03 + cos * 0.05,
                sin * (0.13 + f32::from(number % 2) * 0.05),
                0.84 - f32::from(number % 2) * 0.05,
                -0.03 + cos * (0.13 + f32::from(number % 2) * 0.05),
            ]],
        );
    }
    orbs(it, ORANGE, &[[0.0, 0.99, -0.03, 0.09, 0.06, 0.09]]);
    pegs(it, PANE, &[[0.38, 0.7, -0.1, 0.03, 0.14]]);
    pegs(it, GREEN, &[[0.38, 0.7, -0.1, 0.032, 0.05]]);
    pegs(it, PANE, &[[0.3, 0.7, -0.16, 0.025, 0.1]]);
    boxes(it, GREEN, &[[-0.38, 0.7, -0.05, 0.2, 0.01, 0.3]]);
}

/// A box of things that somebody lost.
pub(crate) fn lost_and_found_box(it: &mut Solid, color: Color) {
    boxes(it, color, &[[0.0, 0.0, 0.0, 0.8, 0.42, 0.5]]);
    plain(it, CREAM, &[[0.0, 0.1, -0.252, 0.6, 0.22, 0.004]]);
    words(it, at(0.0, 0.21, -0.257), 0.13, "LOST", RED);
    for number in 0..8_u8 {
        let (a, b) = strewn(number);
        it.bevelled(
            at(a * 0.5 - 0.25, 0.44 + b * 0.05, b * 0.3 - 0.15),
            at(0.24, 0.12, 0.18),
            0.04,
            gay(number),
        );
    }
    rods(it, 0.012, DARK, &[[0.3, 0.2, 0.1, 0.36, 0.85, 0.12]]);
    it.turned(
        (at(0.31, 0.3, 0.1), at(0.05, 0.6, 0.02)),
        &[(0.0, 0.04), (0.35, 0.03)],
        8,
        BLUE,
    );
    orbs(it, YELLOW, &[[-0.2, 0.56, 0.0, 0.24, 0.1, 0.2]]);
    two_sided(
        it,
        &[
            at(0.05, 0.45, -0.26),
            at(0.2, 0.45, -0.26),
            at(0.18, 0.24, -0.262),
            at(0.07, 0.24, -0.262),
        ],
        RED,
    );
}

/// Drums, bells and a xylophone.
pub(crate) fn corner_for_music(it: &mut Solid, color: Color) {
    boxes(it, shade(WOOD, 1.4), &[[0.0, 0.5, 0.0, 1.1, 0.04, 0.44]]);
    boxes(
        it,
        shade(WOOD, 1.2),
        &[
            [0.48, 0.0, 0.16, 0.05, 0.5, 0.05],
            [-0.48, 0.0, 0.16, 0.05, 0.5, 0.05],
            [0.48, 0.0, -0.16, 0.05, 0.5, 0.05],
            [-0.48, 0.0, -0.16, 0.05, 0.5, 0.05],
        ],
    );
    for (x, _, number) in each(8, 1) {
        plain(
            it,
            [RED, ORANGE, YELLOW, GREEN, BLUE, VIOLET, PINK, RED][usize::from(number)],
            &[[
                x * 0.075 - 0.2,
                0.57,
                0.0,
                0.06,
                0.012,
                0.34 - f32::from(number) * 0.022,
            ]],
        );
    }
    boxes(
        it,
        color,
        &[
            [-0.2, 0.54, 0.1, 0.62, 0.03, 0.03],
            [-0.2, 0.54, -0.1, 0.62, 0.03, 0.03],
        ],
    );
    rods(
        it,
        0.006,
        WOOD,
        &[
            [-0.3, 0.6, -0.1, -0.1, 0.6, 0.05],
            [-0.2, 0.6, -0.12, 0.0, 0.6, 0.0],
        ],
    );
    cans(it, RED, &[[0.38, 0.54, 0.0, 0.11, 0.14]]);
    cans(it, CREAM, &[[0.38, 0.68, 0.0, 0.105, 0.01]]);
    it.turned(
        (at(0.8, 0.0, 0.0), Vec3::Y),
        &[(0.0, 0.14), (0.55, 0.19)],
        14,
        color,
    );
    cans(it, CREAM, &[[0.8, 0.55, 0.0, 0.18, 0.015]]);
    rods(
        it,
        0.01,
        BRASS,
        &[
            [-0.5, 0.54, 0.15, -0.5, 0.95, 0.15],
            [-0.5, 0.95, 0.15, -0.14, 0.95, 0.15],
            [-0.14, 0.54, 0.15, -0.14, 0.95, 0.15],
        ],
    );
    it.turned(
        (at(-0.32, 0.78, 0.15), Vec3::Y),
        &[(0.0, 0.07), (0.05, 0.05), (0.12, 0.03)],
        10,
        BRASS,
    );
}

/// A great bunch of flowers on a pillar.
pub(crate) fn flowers_on_a_pillar(it: &mut Solid, color: Color) {
    boxes(
        it,
        color,
        &[
            [0.0, 0.0, 0.0, 0.36, 0.08, 0.36],
            [0.0, 0.84, 0.0, 0.36, 0.06, 0.36],
        ],
    );
    cans(it, color, &[[0.0, 0.08, 0.0, 0.12, 0.76]]);
    upright(
        it,
        at(0.0, 0.9, 0.0),
        &[(0.0, 0.07), (0.06, 0.12), (0.18, 0.09), (0.24, 0.13)],
        12,
        BRASS,
    );
    crown(
        it,
        at(0.0, 1.3, 0.0),
        at(0.5, 0.4, 0.4),
        5,
        shade(LEAF, 1.3),
    );
    for (way, number) in at_each(16) {
        let spot = at(0.0, 1.32, 0.0) + way.mul_elements(at(0.3, 0.27, 0.24));
        beads(
            it,
            if number % 3 == 0 { PINK } else { WHITE },
            &[[spot.x, spot.y, spot.z, 0.1, 0.09, 0.1]],
        );
    }
    for (sin, cos, _) in turns(5) {
        leaf(
            it,
            at(sin * 0.1, 1.3, cos * 0.1),
            at(sin * 0.36, 1.6, cos * 0.26),
            0.09,
            GREEN,
        );
    }
}

/// Two banners on brass poles.
pub(crate) fn banners_by_the_altar(it: &mut Solid, color: Color) {
    for (x, tone) in [(-0.36_f32, color), (0.36, [0.7, 0.66, 0.55, 1.0])] {
        cans(it, BRASS, &[[x, 0.0, 0.0, 0.16, 0.03]]);
        rods(
            it,
            0.014,
            BRASS,
            &[
                [x, 0.03, 0.0, x, 2.05, 0.0],
                [x - 0.26, 1.95, 0.0, x + 0.26, 1.95, 0.0],
            ],
        );
        two_sided(
            it,
            &[
                at(x - 0.23, 1.93, -0.02),
                at(x + 0.23, 1.93, -0.02),
                at(x + 0.23, 0.9, -0.02),
                at(x, 0.74, -0.02),
                at(x - 0.23, 0.9, -0.02),
            ],
            tone,
        );
        rings(it, Vec3::Z, (0.09, 0.012), BRASS, &[[x, 1.5, -0.035]]);
        plain(it, BRASS, &[[x, 1.3, -0.035, 0.025, 0.4, 0.004]]);
        orbs(it, BRASS, &[[x, 2.08, 0.0, 0.05, 0.07, 0.05]]);
    }
}

/// A box with a slot for coins.
pub(crate) fn box_for_offerings(it: &mut Solid, color: Color) {
    boxes(
        it,
        color,
        &[
            [0.0, 0.0, 0.0, 0.34, 0.06, 0.34],
            [0.0, 0.06, 0.0, 0.1, 0.74, 0.1],
            [0.0, 0.8, 0.0, 0.34, 0.26, 0.28],
        ],
    );
    two_sided(
        it,
        &[
            at(-0.18, 1.06, -0.15),
            at(0.18, 1.06, -0.15),
            at(0.18, 1.14, 0.15),
            at(-0.18, 1.14, 0.15),
        ],
        shade(color, 1.2),
    );
    plain(it, DARK, &[[0.0, 1.095, 0.0, 0.12, 0.006, 0.014]]);
    boxes(it, BRASS, &[[0.0, 0.88, -0.146, 0.06, 0.08, 0.01]]);
    cans(it, BRASS, &[[0.0, 0.84, -0.15, 0.02, 0.03]]);
    plain(it, CREAM, &[[0.0, 0.97, -0.143, 0.2, 0.06, 0.004]]);
}
