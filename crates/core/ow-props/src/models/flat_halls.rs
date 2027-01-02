//! What stands in the halls of buildings of flats.

use super::bits::{
    BLUE, BRASS, CLAY, CREAM, DARK, EARTH, GREEN, LEAF, PANE, RED, SAND, YELLOW, bowl, each, gay,
    leaf, turns, two_sided, upright,
};
use super::fits::{beads, boxes, cans, pegs, plain, rings, rods, wheels};
use super::parts::{BARK, PINK, strewn, words};
use super::{STEEL, WHITE, WOOD, at};
use crate::solid::{Color, Solid, shade};
use ow_math::Vec3;

/// Letter boxes for a whole building.
pub(crate) fn wall_of_letter_boxes(it: &mut Solid, color: Color) {
    boxes(it, shade(color, 0.7), &[[0.0, 0.7, 0.04, 0.86, 1.02, 0.2]]);
    for (x, y, number) in each(4, 5) {
        let (x, y) = (x * 0.205, 1.21 + y * 0.195);
        boxes(it, color, &[[x, y - 0.09, -0.066, 0.19, 0.18, 0.014]]);
        plain(it, DARK, &[[x, y + 0.04, -0.075, 0.12, 0.016, 0.004]]);
        cans(it, STEEL, &[[x + 0.06, y - 0.06, -0.075, 0.01, 0.012]]);
        if number % 4 == 1 {
            plain(it, WHITE, &[[x, y + 0.02, -0.085, 0.1, 0.05, 0.05]]);
        }
    }
    boxes(it, shade(DARK, 2.0), &[[0.0, 0.0, 0.04, 0.8, 0.7, 0.16]]);
}

/// A board with notes from neighbours.
pub(crate) fn hall_board_with_notes(it: &mut Solid, color: Color) {
    boxes(it, color, &[[0.0, 0.9, 0.02, 0.8, 0.6, 0.03]]);
    boxes(it, SAND, &[[0.0, 0.94, 0.0, 0.74, 0.52, 0.01]]);
    for (x, y, number) in each(4, 3) {
        let (a, b) = strewn(number);
        plain(
            it,
            [WHITE, YELLOW, PINK, CREAM][usize::from((number * 3 + number / 4) % 4)],
            &[[
                x * 0.18 + a * 0.03,
                1.14 + y * 0.16 + b * 0.02,
                -0.008,
                0.11,
                0.12,
                0.004,
            ]],
        );
        plain(
            it,
            DARK,
            &[
                [
                    x * 0.18 + a * 0.03,
                    1.19 + y * 0.16 + b * 0.02,
                    -0.011,
                    0.07,
                    0.008,
                    0.002,
                ],
                [
                    x * 0.18 + a * 0.03,
                    1.16 + y * 0.16 + b * 0.02,
                    -0.011,
                    0.07,
                    0.008,
                    0.002,
                ],
            ],
        );
        cans(
            it,
            RED,
            &[[
                x * 0.18 + a * 0.03,
                1.245 + y * 0.16 + b * 0.02,
                -0.014,
                0.008,
                0.008,
            ]],
        );
    }
    boxes(it, shade(DARK, 3.0), &[[0.0, 0.0, 0.03, 0.5, 0.36, 0.22]]);
    boxes(it, color, &[[0.0, 0.36, 0.03, 0.56, 0.03, 0.26]]);
    for level in 0..5_u8 {
        let (a, _) = strewn(level);
        boxes(
            it,
            CREAM,
            &[[
                a * 0.1 - 0.05,
                0.39 + f32::from(level) * 0.012,
                0.02,
                0.24,
                0.01,
                0.17,
            ]],
        );
    }
}

/// Parcels that wait for their owners.
pub(crate) fn parcels_by_the_wall(it: &mut Solid, color: Color) {
    boxes(
        it,
        color,
        &[
            [-0.12, 0.0, 0.0, 0.5, 0.28, 0.32],
            [-0.16, 0.28, 0.02, 0.4, 0.2, 0.26],
            [-0.14, 0.48, 0.02, 0.28, 0.14, 0.2],
            [0.28, 0.0, 0.0, 0.24, 0.42, 0.28],
        ],
    );
    plain(
        it,
        CREAM,
        &[
            [-0.12, 0.1, -0.163, 0.16, 0.1, 0.004],
            [-0.16, 0.34, -0.113, 0.12, 0.08, 0.004],
            [0.28, 0.2, -0.143, 0.12, 0.12, 0.004],
        ],
    );
    plain(
        it,
        SAND,
        &[
            [-0.12, 0.281, 0.0, 0.06, 0.003, 0.324],
            [-0.16, 0.481, 0.02, 0.05, 0.003, 0.264],
            [0.28, 0.421, 0.0, 0.05, 0.003, 0.284],
        ],
    );
    boxes(it, WHITE, &[[0.29, 0.42, 0.02, 0.2, 0.03, 0.26]]);
    two_sided(
        it,
        &[
            at(0.2, 0.45, -0.05),
            at(0.38, 0.45, -0.05),
            at(0.38, 0.46, 0.1),
            at(0.2, 0.46, 0.1),
        ],
        BLUE,
    );
}

/// A folded pram and a small scooter.
pub(crate) fn pram_by_the_wall(it: &mut Solid, color: Color) {
    wheels(
        it,
        (0.1, 0.04),
        shade(DARK, 2.0),
        &[
            [0.2, 0.1, -0.1],
            [-0.2, 0.1, -0.1],
            [0.2, 0.1, 0.12],
            [-0.2, 0.1, 0.12],
        ],
    );
    rods(
        it,
        0.014,
        STEEL,
        &[
            [0.2, 0.12, -0.1, 0.18, 0.85, 0.12],
            [-0.2, 0.12, -0.1, -0.18, 0.85, 0.12],
            [0.2, 0.12, 0.12, 0.18, 0.6, -0.12],
            [-0.2, 0.12, 0.12, -0.18, 0.6, -0.12],
        ],
    );
    rods(it, 0.016, DARK, &[[-0.18, 0.85, 0.12, 0.18, 0.85, 0.12]]);
    it.bevelled(at(0.0, 0.5, 0.0), at(0.34, 0.5, 0.2), 0.08, color);
    it.bevelled(
        at(0.0, 0.72, -0.04),
        at(0.34, 0.18, 0.24),
        0.08,
        shade(color, 1.3),
    );
    rods(
        it,
        0.012,
        RED,
        &[
            [0.42, 0.07, -0.12, 0.42, 0.07, 0.14],
            [0.42, 0.07, -0.12, 0.42, 0.72, -0.06],
        ],
    );
    rings(it, Vec3::X, (0.05, 0.016), DARK, &[[0.42, 0.066, -0.13]]);
    rings(it, Vec3::X, (0.05, 0.016), DARK, &[[0.42, 0.066, 0.14]]);
    boxes(it, RED, &[[0.42, 0.07, 0.03, 0.09, 0.02, 0.24]]);
    rods(it, 0.012, DARK, &[[0.34, 0.72, -0.06, 0.5, 0.72, -0.06]]);
}

/// A narrow table under a mirror.
pub(crate) fn hall_table_and_mirror(it: &mut Solid, color: Color) {
    boxes(it, color, &[[0.0, 0.76, 0.02, 0.84, 0.04, 0.26]]);
    boxes(
        it,
        color,
        &[
            [0.38, 0.0, 0.1, 0.035, 0.76, 0.035],
            [-0.38, 0.0, 0.1, 0.035, 0.76, 0.035],
            [0.38, 0.0, -0.1, 0.035, 0.76, 0.035],
            [-0.38, 0.0, -0.1, 0.035, 0.76, 0.035],
        ],
    );
    boxes(it, color, &[[0.0, 0.66, 0.02, 0.78, 0.1, 0.22]]);
    boxes(it, color, &[[0.0, 1.05, 0.12, 0.6, 0.76, 0.03]]);
    boxes(it, shade(PANE, 1.2), &[[0.0, 1.1, 0.1, 0.5, 0.66, 0.02]]);
    bowl(it, at(-0.22, 0.8, 0.0), (0.1, 0.07), CLAY);
    pegs(
        it,
        BRASS,
        &[
            [-0.24, 0.84, 0.0, 0.02, 0.01],
            [-0.2, 0.84, 0.02, 0.02, 0.01],
        ],
    );
    upright(
        it,
        at(0.26, 0.8, 0.02),
        &[(0.0, 0.04), (0.08, 0.07), (0.18, 0.025), (0.2, 0.03)],
        10,
        WHITE,
    );
    for (sin, cos, number) in turns(5) {
        rods(
            it,
            0.004,
            LEAF,
            &[[0.26, 0.98, 0.02, 0.26 + sin * 0.07, 1.18, 0.02 + cos * 0.05]],
        );
        beads(
            it,
            gay(number),
            &[[0.26 + sin * 0.07, 1.2, 0.02 + cos * 0.05, 0.06, 0.06, 0.06]],
        );
    }
    boxes(it, CREAM, &[[0.02, 0.8, -0.02, 0.2, 0.008, 0.12]]);
}

/// Umbrellas in a tall pot.
pub(crate) fn umbrellas_in_a_pot(it: &mut Solid, color: Color) {
    it.turned(
        (Vec3::ZERO, Vec3::Y),
        &[
            (0.0, 0.12),
            (0.05, 0.14),
            (0.5, 0.15),
            (0.5, 0.13),
            (0.1, 0.12),
        ],
        14,
        color,
    );
    rings(it, Vec3::Y, (0.15, 0.012), BRASS, &[[0.0, 0.5, 0.0]]);
    for (sin, cos, number) in turns(4) {
        let tone = [RED, DARK, GREEN, YELLOW][usize::from(number)];
        it.turned(
            (
                at(sin * 0.05, 0.1, cos * 0.05),
                at(sin * 0.08, 1.0, cos * 0.08),
            ),
            &[(0.0, 0.01), (0.1, 0.02), (0.6, 0.035), (0.64, 0.012)],
            8,
            tone,
        );
        rods(
            it,
            0.008,
            WOOD,
            &[
                [sin * 0.1, 0.72, cos * 0.1, sin * 0.12, 0.9, cos * 0.12],
                [sin * 0.12, 0.9, cos * 0.12, sin * 0.16, 0.92, cos * 0.12],
            ],
        );
    }
}

/// A tall plant in a square pot.
pub(crate) fn tall_plant_for_a_hall(it: &mut Solid, color: Color) {
    boxes(it, color, &[[0.0, 0.0, 0.0, 0.3, 0.36, 0.3]]);
    boxes(it, EARTH, &[[0.0, 0.35, 0.0, 0.26, 0.015, 0.26]]);
    it.pipe(
        &[at(0.0, 0.35, 0.0), at(0.02, 0.7, 0.01), at(-0.02, 1.1, 0.0)],
        0.018,
        6,
        BARK,
    );
    it.pipe(
        &[
            at(0.04, 0.35, 0.03),
            at(0.08, 0.6, 0.04),
            at(0.06, 0.9, 0.05),
        ],
        0.014,
        6,
        BARK,
    );
    for number in 0..16_u8 {
        let a = f32::from(number) * 2.4;
        let (sin, cos) = a.sin_cos();
        let y = 0.72 + f32::from(number) * 0.045;
        leaf(
            it,
            at(0.0, y, 0.0),
            at(sin * 0.24, y + 0.16, cos * 0.16),
            0.11,
            shade(GREEN, 0.8 + f32::from(number % 3) * 0.25),
        );
    }
}

/// A mop, a bucket and a sign for wet floors.
pub(crate) fn bucket_and_floor_sign(it: &mut Solid, color: Color) {
    two_sided(
        it,
        &[
            at(-0.38, 0.0, -0.14),
            at(-0.1, 0.0, -0.14),
            at(-0.14, 0.62, 0.0),
            at(-0.34, 0.62, 0.0),
        ],
        color,
    );
    two_sided(
        it,
        &[
            at(-0.38, 0.0, 0.14),
            at(-0.1, 0.0, 0.14),
            at(-0.14, 0.62, 0.0),
            at(-0.34, 0.62, 0.0),
        ],
        shade(color, 0.85),
    );
    words(it, at(-0.24, 0.36, -0.068), 0.07, "WET", RED);
    boxes(it, BLUE, &[[0.22, 0.06, 0.0, 0.36, 0.3, 0.26]]);
    wheels(
        it,
        (0.03, 0.02),
        DARK,
        &[
            [0.1, 0.03, 0.1],
            [-0.1, 0.03, 0.1],
            [0.1, 0.03, -0.1],
            [-0.1, 0.03, -0.1],
        ],
    );
    wheels(
        it,
        (0.03, 0.02),
        DARK,
        &[[0.36, 0.03, 0.1], [0.36, 0.03, -0.1]],
    );
    boxes(it, shade(DARK, 3.0), &[[0.22, 0.36, 0.06, 0.3, 0.16, 0.1]]);
    rods(it, 0.012, STEEL, &[[0.2, 0.2, -0.03, 0.12, 1.3, 0.1]]);
    for (sin, cos, _) in turns(6) {
        rods(
            it,
            0.014,
            CREAM,
            &[[0.2, 0.34, -0.03, 0.2 + sin * 0.06, 0.2, -0.03 + cos * 0.06]],
        );
    }
}

/// A fire hose and a bell in a red case.
pub(crate) fn fire_hose_in_a_case(it: &mut Solid, color: Color) {
    boxes(it, color, &[[0.0, 0.75, 0.04, 0.62, 0.72, 0.2]]);
    boxes(
        it,
        shade(color, 0.75),
        &[[0.0, 0.79, -0.062, 0.54, 0.64, 0.01]],
    );
    rings(it, Vec3::Z, (0.2, 0.03), CREAM, &[[0.0, 1.1, -0.09]]);
    rings(it, Vec3::Z, (0.12, 0.028), CREAM, &[[0.0, 1.1, -0.09]]);
    it.turned(
        (at(0.0, 1.1, -0.07), -Vec3::Z),
        &[(0.0, 0.07), (0.05, 0.07)],
        12,
        STEEL,
    );
    boxes(it, BRASS, &[[0.2, 0.84, -0.09, 0.05, 0.18, 0.05]]);
    cans(it, color, &[[0.0, 0.2, 0.0, 0.07, 0.38]]);
    cans(it, DARK, &[[0.0, 0.58, 0.0, 0.025, 0.05]]);
    boxes(it, shade(color, 0.8), &[[0.0, 0.0, 0.03, 0.2, 0.2, 0.16]]);
    it.turned(
        (at(0.0, 1.6, 0.04), -Vec3::Z),
        &[(0.0, 0.07), (0.03, 0.075), (0.05, 0.03)],
        12,
        color,
    );
}
