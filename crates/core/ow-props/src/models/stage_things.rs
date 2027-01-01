//! What those who play in the street and on a stage have.

use super::bits::{
    BASIN, BLUE, BRASS, CREAM, DARK, GREEN, ORANGE, RED, SAND, YELLOW, corners, each, gay, settle,
    turned, two_sided, upright,
};
use super::fits::{boxes, cans, labels, orbs, rings, rods};
use super::parts::{frame, star};
use super::{IRON, STEEL, WHITE, WOOD, at};
use crate::glow::PARTY_LIGHTS;
use crate::solid::{Color, Solid, shade};
use ow_math::Vec3;

/// A frame of lights for a stage.
pub(crate) fn stage_truss(it: &mut Solid, color: Color) {
    let tower = |it: &mut Solid, x: f32| {
        for (dx, dz) in corners(0.13, 0.13) {
            it.bar(at(x + dx, 0.03, dz), at(x + dx, 3.4, dz), 0.022, 6, color);
        }
        for step in 0..6_u8 {
            let y = 0.1 + f32::from(step) * 0.55;
            rods(
                it,
                0.01,
                color,
                &[
                    [x - 0.13, y, -0.13, x + 0.13, y + 0.55, -0.13],
                    [x - 0.13, y, 0.13, x + 0.13, y + 0.55, 0.13],
                    [x - 0.13, y, -0.13, x - 0.13, y + 0.55, 0.13],
                    [x + 0.13, y, 0.13, x + 0.13, y + 0.55, -0.13],
                ],
            );
        }
        it.block(at(x, 0.015, 0.0), at(0.7, 0.03, 0.7), IRON);
    };
    tower(it, -2.2);
    tower(it, 2.2);
    for (y, z) in [(3.27, -0.13), (3.27, 0.13), (3.53, -0.13), (3.53, 0.13)] {
        rods(it, 0.022, color, &[[-2.35, y, z, 2.35, y, z]]);
    }
    for step in 0..8_u8 {
        let x = -2.3 + f32::from(step) * 0.575;
        rods(
            it,
            0.01,
            color,
            &[
                [x, 3.27, -0.13, x + 0.575, 3.53, -0.13],
                [x, 3.27, 0.13, x + 0.575, 3.53, 0.13],
            ],
        );
    }
    for (x, _, number) in each(6, 1) {
        let lamp = PARTY_LIGHTS[usize::from(number % 4)];
        it.turned(
            (at(x * 0.64, 3.16, 0.0), at(0.0, -1.0, -0.5)),
            &[(0.0, 0.07), (0.1, 0.12), (0.3, 0.12)],
            10,
            DARK,
        );
        it.turned(
            (at(x * 0.64, 2.89, -0.135), at(0.0, -1.0, -0.5)),
            &[(0.0, 0.1), (0.012, 0.1)],
            10,
            lamp,
        );
    }
    settle(it);
}

/// A lectern with many microphones.
pub(crate) fn press_microphones(it: &mut Solid, color: Color) {
    boxes(
        it,
        color,
        &[
            [0.0, 0.0, 0.0, 0.55, 1.05, 0.42],
            [0.0, 0.0, 0.0, 0.7, 0.06, 0.55],
        ],
    );
    turned(it, at(0.0, 1.1, 0.0), (Vec3::X, 0.22), |it| {
        it.bevelled(Vec3::ZERO, at(0.68, 0.05, 0.5), 0.01, shade(color, 1.3))
    });
    labels(it, BLUE, &[[0.0, 0.68, -0.213, 0.36, 0.36]]);
    it.turned(
        (at(0.0, 0.68, -0.215), -Vec3::Z),
        &[(0.0, 0.13), (0.004, 0.13)],
        16,
        WHITE,
    );
    for (x, _, number) in each(7, 1) {
        let lean = x * 0.06;
        rods(
            it,
            0.007,
            IRON,
            &[[x * 0.05, 1.1, -0.15, x * 0.05 + lean, 1.35, -0.02]],
        );
        it.turned(
            (at(x * 0.05 + lean, 1.34, -0.03), at(x * 0.1, 0.4, 0.6)),
            &[(0.0, 0.016), (0.04, 0.028), (0.09, 0.028), (0.11, 0.015)],
            8,
            if number % 2 == 0 { DARK } else { gay(number) },
        );
        boxes(
            it,
            gay(number + 1),
            &[[x * 0.05 + lean * 0.9, 1.29, -0.05, 0.045, 0.04, 0.03]],
        );
    }
    settle(it);
}

/// Buckets to drum on in the street.
pub(crate) fn bucket_drums(it: &mut Solid, color: Color) {
    for (x, z, size, tone) in [
        (-0.35, 0.0, 0.17, color),
        (0.05, -0.2, 0.17, color),
        (0.42, 0.0, 0.17, ORANGE),
        (-0.05, 0.25, 0.13, BLUE),
    ] {
        upright(
            it,
            at(x, 0.0, z),
            &[
                (0.0, size),
                (0.33, size * 0.84),
                (0.36, size * 0.84),
                (0.36, size * 0.9),
                (0.345, size * 0.9),
            ],
            14,
            tone,
        );
        rings(
            it,
            Vec3::Y,
            (size * 0.98, 0.008),
            shade(tone, 0.8),
            &[[x, 0.04, z]],
        );
    }
    cans(it, STEEL, &[[0.7, 0.0, -0.3, 0.16, 0.18]]);
    boxes(it, RED, &[[0.0, 0.0, 0.7, 0.33, 0.35, 0.33]]);
    rods(
        it,
        0.01,
        WOOD,
        &[
            [-0.2, 0.37, -0.1, 0.15, 0.39, 0.1],
            [0.1, 0.37, -0.3, 0.4, 0.39, -0.05],
        ],
    );
    boxes(it, IRON, &[[-0.7, 0.0, -0.3, 0.3, 0.06, 0.22]]);
    cans(
        it,
        BRASS,
        &[
            [-0.72, 0.06, -0.3, 0.02, 0.012],
            [-0.64, 0.06, -0.26, 0.02, 0.012],
            [-0.68, 0.06, -0.34, 0.02, 0.012],
        ],
    );
    boxes(it, GREEN, &[[-0.6, 0.06, -0.34, 0.1, 0.006, 0.05]]);
    settle(it);
}

/// A drum with cymbals and a horn.
pub(crate) fn one_man_band(it: &mut Solid, color: Color) {
    it.turned(
        (at(0.0, 0.5, 0.16), -Vec3::Z),
        &[(0.0, 0.36), (0.32, 0.36)],
        22,
        color,
    );
    it.turned(
        (at(0.0, 0.5, 0.165), -Vec3::Z),
        &[(0.0, 0.33), (0.33, 0.33)],
        22,
        CREAM,
    );
    rings(
        it,
        Vec3::Z,
        (0.365, 0.02),
        BRASS,
        &[[0.0, 0.5, -0.15], [0.0, 0.5, 0.15]],
    );
    star(it, at(0.0, 0.5, -0.18), 0.2, color);
    boxes(
        it,
        WOOD,
        &[
            [0.25, 0.0, 0.0, 0.06, 0.25, 0.4],
            [-0.25, 0.0, 0.0, 0.06, 0.25, 0.4],
        ],
    );
    rods(
        it,
        0.012,
        STEEL,
        &[
            [0.0, 0.85, 0.0, 0.0, 1.3, 0.0],
            [0.1, 0.84, 0.05, 0.3, 1.1, 0.05],
        ],
    );
    it.turned(
        (at(0.0, 1.25, 0.0), Vec3::Y),
        &[(0.0, 0.19), (0.02, 0.05), (0.03, 0.05)],
        16,
        BRASS,
    );
    it.turned(
        (at(0.0, 1.31, 0.0), Vec3::Y),
        &[(0.0, 0.05), (0.01, 0.05), (0.03, 0.19)],
        16,
        BRASS,
    );
    it.turned(
        (at(0.3, 1.1, 0.15), at(0.1, 0.1, -1.0)),
        &[(0.0, 0.02), (0.22, 0.03), (0.34, 0.1)],
        14,
        BRASS,
    );
    orbs(it, DARK, &[[0.3, 1.09, 0.19, 0.1, 0.1, 0.12]]);
    boxes(it, STEEL, &[[-0.25, 0.85, 0.0, 0.24, 0.02, 0.1]]);
    settle(it);
}

/// A picture in chalk on the ground.
pub(crate) fn chalk_drawing(it: &mut Solid, color: Color) {
    boxes(it, CREAM, &[[0.0, 0.0, 0.0, 2.2, 0.006, 1.6]]);
    boxes(it, color, &[[0.0, 0.006, 0.32, 2.1, 0.003, 0.86]]);
    boxes(
        it,
        shade(BASIN, 1.6),
        &[[0.0, 0.006, -0.4, 2.1, 0.003, 0.56]],
    );
    boxes(
        it,
        shade(SAND, 1.4),
        &[[0.0, 0.009, -0.66, 2.1, 0.002, 0.16]],
    );
    it.turned(
        (at(0.5, 0.009, 0.4), Vec3::Y),
        &[(0.0, 0.22), (0.003, 0.22)],
        20,
        YELLOW,
    );
    two_sided(
        it,
        &[
            at(-0.9, 0.012, -0.1),
            at(-0.3, 0.012, -0.1),
            at(-0.6, 0.012, 0.5),
        ],
        ORANGE,
    );
    two_sided(
        it,
        &[
            at(-0.55, 0.013, -0.1),
            at(0.1, 0.013, -0.1),
            at(-0.2, 0.013, 0.36),
        ],
        RED,
    );
    two_sided(
        it,
        &[
            at(0.3, 0.014, -0.3),
            at(0.9, 0.014, -0.3),
            at(0.7, 0.014, -0.42),
            at(0.45, 0.014, -0.42),
        ],
        WHITE,
    );
    two_sided(
        it,
        &[
            at(0.58, 0.014, -0.28),
            at(0.62, 0.014, 0.1),
            at(0.86, 0.014, -0.26),
        ],
        WHITE,
    );
    for (x, _, number) in each(6, 1) {
        it.bar(
            at(0.95 + x * 0.02, 0.018, -0.9 + x * 0.05),
            at(1.03 + x * 0.02, 0.018, -0.9 + x * 0.05),
            0.012,
            6,
            gay(number),
        );
    }
    boxes(it, IRON, &[[-0.9, 0.0, -0.95, 0.3, 0.1, 0.2]]);
    settle(it);
}

/// A backdrop for photographs.
pub(crate) fn photo_light_and_backdrop(it: &mut Solid, color: Color) {
    rods(
        it,
        0.018,
        IRON,
        &[
            [1.05, 0.0, 0.5, 1.05, 2.3, 0.5],
            [-1.05, 0.0, 0.5, -1.05, 2.3, 0.5],
            [1.05, 0.3, 0.5, 1.3, 0.0, 0.3],
            [-1.05, 0.3, 0.5, -1.3, 0.0, 0.3],
            [1.05, 0.3, 0.5, 1.05, 0.0, 0.8],
            [-1.05, 0.3, 0.5, -1.05, 0.0, 0.8],
        ],
    );
    rods(it, 0.03, WOOD, &[[-1.1, 2.3, 0.5, 1.1, 2.3, 0.5]]);
    let path = [
        (2.28, 0.47),
        (1.0, 0.46),
        (0.4, 0.4),
        (0.12, 0.2),
        (0.012, -0.1),
        (0.01, -0.9),
    ];
    for (number, pair) in path.windows(2).enumerate() {
        let [(y, z), (to_y, to_z)] = *pair else {
            continue;
        };
        two_sided(
            it,
            &[
                at(-0.95, y, z),
                at(-0.95, to_y, to_z),
                at(0.95, to_y, to_z),
                at(0.95, y, z),
            ],
            shade(color, 0.9 + 0.05 * number as f32),
        );
    }
    cans(it, WOOD, &[[0.3, 0.0, -0.2, 0.17, 0.45]]);
    settle(it);
}

/// A table with a top hat and cards.
pub(crate) fn magicians_table(it: &mut Solid, color: Color) {
    boxes(it, color, &[[0.0, 0.78, 0.0, 0.8, 0.04, 0.5]]);
    boxes(
        it,
        shade(color, 0.9),
        &[
            [0.0, 0.52, -0.24, 0.78, 0.26, 0.012],
            [-0.39, 0.52, 0.0, 0.012, 0.26, 0.48],
            [0.39, 0.52, 0.0, 0.012, 0.26, 0.48],
        ],
    );
    boxes(it, YELLOW, &[[0.0, 0.5, -0.246, 0.8, 0.03, 0.012]]);
    star(it, at(0.0, 0.66, -0.255), 0.09, YELLOW);
    rods(
        it,
        0.016,
        IRON,
        &[
            [0.34, 0.78, -0.18, -0.34, 0.0, -0.18],
            [-0.34, 0.78, -0.18, 0.34, 0.0, -0.18],
            [0.34, 0.78, 0.18, -0.34, 0.0, 0.18],
            [-0.34, 0.78, 0.18, 0.34, 0.0, 0.18],
        ],
    );
    upright(
        it,
        at(-0.12, 0.82, 0.03),
        &[
            (0.0, 0.17),
            (0.012, 0.17),
            (0.013, 0.1),
            (0.2, 0.11),
            (0.2, 0.1),
            (0.1, 0.095),
        ],
        18,
        DARK,
    );
    rings(it, Vec3::Y, (0.104, 0.01), RED, &[[-0.12, 0.85, 0.03]]);
    orbs(
        it,
        WHITE,
        &[
            [-0.12, 1.03, 0.03, 0.1, 0.1, 0.1],
            [-0.15, 1.14, 0.03, 0.03, 0.16, 0.03],
            [-0.09, 1.14, 0.03, 0.03, 0.16, 0.03],
        ],
    );
    for number in 0..5_u8 {
        turned(
            it,
            at(
                0.2 + 0.03 * f32::from(number),
                0.825 + 0.002 * f32::from(number),
                -0.1,
            ),
            (Vec3::Y, 0.5 - 0.25 * f32::from(number)),
            |it| {
                it.block(
                    Vec3::ZERO,
                    at(0.065, 0.002, 0.1),
                    if number % 2 == 0 { WHITE } else { RED },
                )
            },
        );
    }
    rods(it, 0.008, DARK, &[[0.1, 0.83, 0.15, 0.36, 0.83, 0.1]]);
    settle(it);
}

/// A screen for films outdoors.
pub(crate) fn outdoor_film_screen(it: &mut Solid, color: Color) {
    it.bevelled(at(0.0, 2.3, 0.0), at(4.4, 2.7, 0.04), 0.01, color);
    frame(it, at(0.0, 2.3, 0.0), (4.7, 3.0), (0.22, 0.25), DARK);
    boxes(
        it,
        DARK,
        &[
            [1.9, 0.2, 0.1, 0.3, 0.7, 0.4],
            [-1.9, 0.2, 0.1, 0.3, 0.7, 0.4],
        ],
    );
    rods(
        it,
        0.03,
        DARK,
        &[
            [1.9, 0.8, 0.1, 1.9, 0.05, 1.1],
            [-1.9, 0.8, 0.1, -1.9, 0.05, 1.1],
            [2.1, 2.5, 0.1, 2.3, 0.05, 1.3],
            [-2.1, 2.5, 0.1, -2.3, 0.05, 1.3],
        ],
    );
    boxes(
        it,
        DARK,
        &[
            [1.9, 0.0, 0.4, 0.5, 0.2, 1.5],
            [-1.9, 0.0, 0.4, 0.5, 0.2, 1.5],
        ],
    );
    boxes(
        it,
        IRON,
        &[
            [2.6, 0.0, -0.3, 0.4, 0.9, 0.4],
            [-2.6, 0.0, -0.3, 0.4, 0.9, 0.4],
        ],
    );
    settle(it);
}

/// A row of folding chairs.
pub(crate) fn row_of_folding_chairs(it: &mut Solid, color: Color) {
    for (x, _, _) in each(5, 1) {
        let x = x * 0.52;
        boxes(
            it,
            color,
            &[
                [x, 0.44, -0.02, 0.42, 0.025, 0.4],
                [x, 0.68, 0.2, 0.42, 0.2, 0.02],
            ],
        );
        for side in [-0.2_f32, 0.2] {
            rods(
                it,
                0.012,
                STEEL,
                &[
                    [x + side, 0.0, -0.22, x + side, 0.88, 0.22],
                    [x + side, 0.0, 0.22, x + side, 0.44, -0.2],
                ],
            );
        }
    }
    settle(it);
}
