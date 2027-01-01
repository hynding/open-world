//! Small buildings and seats of parks.

use super::bits::{
    BLUE, CONCRETE, CREAM, CRUST, DARK, GREEN, ORANGE, PANE, RED, YELLOW, each, settle, stone,
    turned, two_sided, upright,
};
use super::fits::{boxes, cans, labels, orbs, rods};
use super::parts::{BRICK, words};
use super::{IRON, STEEL, WHITE, WOOD, at};
use crate::solid::{Color, Solid, shade};
use ow_math::Vec3;

/// A roof on posts over a picnic table.
pub(crate) fn picnic_shelter(it: &mut Solid, color: Color) {
    boxes(it, CONCRETE, &[[0.0, 0.0, 0.0, 4.4, 0.08, 3.6]]);
    boxes(
        it,
        WOOD,
        &[
            [1.9, 0.08, 1.45, 0.16, 2.25, 0.16],
            [-1.9, 0.08, 1.45, 0.16, 2.25, 0.16],
            [1.9, 0.08, -1.45, 0.16, 2.25, 0.16],
            [-1.9, 0.08, -1.45, 0.16, 2.25, 0.16],
        ],
    );
    boxes(
        it,
        WOOD,
        &[
            [0.0, 2.3, 1.45, 4.2, 0.16, 0.12],
            [0.0, 2.3, -1.45, 4.2, 0.16, 0.12],
        ],
    );
    boxes(
        it,
        WOOD,
        &[
            [1.9, 2.3, 0.0, 0.12, 0.14, 3.1],
            [-1.9, 2.3, 0.0, 0.12, 0.14, 3.1],
        ],
    );
    for side in [-1.0_f32, 1.0] {
        let (eave, ridge) = (at(0.0, 2.38, side * 2.0), at(0.0, 3.4, 0.0));
        it.face_from(
            at(0.0, 1.0, 0.0),
            &[
                eave + at(-2.5, 0.0, 0.0),
                eave + at(2.5, 0.0, 0.0),
                ridge + at(2.5, 0.0, 0.0),
            ],
            color,
        );
        it.face_from(
            at(0.0, 1.0, 0.0),
            &[
                eave + at(-2.5, 0.0, 0.0),
                ridge + at(2.5, 0.0, 0.0),
                ridge + at(-2.5, 0.0, 0.0),
            ],
            color,
        );
        it.face_from(
            at(0.0, 9.0, 0.0),
            &[
                eave + at(-2.5, -0.06, 0.0),
                eave + at(2.5, -0.06, 0.0),
                ridge + at(2.5, -0.06, 0.0),
            ],
            WOOD,
        );
        it.face_from(
            at(0.0, 9.0, 0.0),
            &[
                eave + at(-2.5, -0.06, 0.0),
                ridge + at(2.5, -0.06, 0.0),
                ridge + at(-2.5, -0.06, 0.0),
            ],
            WOOD,
        );
        it.bar(
            eave + at(-2.5, -0.03, 0.0),
            eave + at(2.5, -0.03, 0.0),
            0.05,
            6,
            WOOD,
        );
        for x in [-2.5_f32, -1.25, 0.0, 1.25, 2.5] {
            it.bar(
                eave + at(x, -0.06, 0.0),
                ridge + at(x, -0.06, 0.0),
                0.045,
                5,
                WOOD,
            );
        }
        boxes(
            it,
            shade(WOOD, 1.3),
            &[[0.0, 0.5, side * 0.78, 2.2, 0.06, 0.3]],
        );
    }
    rods(
        it,
        0.06,
        shade(color, 1.2),
        &[[-2.55, 3.42, 0.0, 2.55, 3.42, 0.0]],
    );
    boxes(it, shade(WOOD, 1.3), &[[0.0, 0.8, 0.0, 2.2, 0.07, 0.8]]);
    for x in [-0.8_f32, 0.8] {
        boxes(it, IRON, &[[x, 0.46, 0.0, 0.08, 0.05, 1.7]]);
        rods(
            it,
            0.035,
            IRON,
            &[[x, 0.08, -0.6, x, 0.8, -0.1], [x, 0.08, 0.6, x, 0.8, 0.1]],
        );
    }
}

/// A small house with toilets in a park.
pub(crate) fn park_toilets(it: &mut Solid, color: Color) {
    boxes(it, CONCRETE, &[[0.0, 0.0, 0.0, 4.4, 0.1, 3.2]]);
    boxes(it, color, &[[0.0, 0.1, 0.2, 4.0, 2.5, 2.4]]);
    boxes(it, BRICK, &[[0.0, 0.1, 0.2, 4.04, 0.8, 2.44]]);
    for (x, tone) in [(-1.2_f32, BLUE), (1.2, RED)] {
        boxes(it, tone, &[[x, 0.1, -1.01, 0.9, 2.1, 0.05]]);
        boxes(it, STEEL, &[[x + 0.32, 1.05, -1.05, 0.04, 0.16, 0.03]]);
        labels(it, WHITE, &[[x, 1.65, -1.042, 0.34, 0.34]]);
        cans(
            it,
            if x < 0.0 { BLUE } else { RED },
            &[[x, 1.73, -1.04, 0.04, 0.01]],
        );
        boxes(
            it,
            if x < 0.0 { BLUE } else { RED },
            &[[x, 1.53, -1.05, 0.11, 0.17, 0.01]],
        );
        orbs(
            it,
            if x < 0.0 { BLUE } else { RED },
            &[[x, 1.75, -1.05, 0.08, 0.08, 0.03]],
        );
    }
    boxes(it, STEEL, &[[0.0, 0.75, -1.15, 0.5, 0.1, 0.3]]);
    cans(it, STEEL, &[[0.0, 0.85, -1.1, 0.02, 0.08]]);
    boxes(it, CONCRETE, &[[0.0, 0.1, -1.15, 0.3, 0.65, 0.25]]);
    for x in [-1.2_f32, 0.0, 1.2] {
        boxes(it, shade(PANE, 0.5), &[[x, 2.3, -1.01, 0.8, 0.18, 0.04]]);
    }
    boxes(
        it,
        WOOD,
        &[
            [0.0, 2.6, 1.35, 4.7, 0.14, 0.1],
            [0.0, 2.6, -1.35, 4.7, 0.14, 0.1],
        ],
    );
    boxes(it, shade(IRON, 1.5), &[[0.0, 2.7, 0.1, 4.8, 0.1, 3.4]]);
    boxes(it, shade(IRON, 1.2), &[[0.0, 2.8, 0.1, 4.0, 0.12, 2.6]]);
}

/// A wooden hut where a ranger sits.
pub(crate) fn ranger_booth(it: &mut Solid, color: Color) {
    boxes(it, CONCRETE, &[[0.0, 0.0, 0.0, 2.3, 0.1, 2.3]]);
    for level in 0..5_u8 {
        let y = 0.1 + f32::from(level) * 0.2;
        boxes(
            it,
            shade(color, 0.85 + f32::from(level % 2) * 0.25),
            &[
                [0.0, y, 0.95, 2.0, 0.2, 0.09],
                [0.0, y, -0.95, 2.0, 0.2, 0.09],
            ],
        );
        boxes(
            it,
            shade(color, 0.85 + f32::from(level % 2) * 0.25),
            &[
                [0.95, y, 0.0, 0.09, 0.2, 1.85],
                [-0.95, y, 0.0, 0.09, 0.2, 1.85],
            ],
        );
    }
    boxes(
        it,
        color,
        &[
            [0.95, 0.1, 0.95, 0.14, 2.3, 0.14],
            [-0.95, 0.1, 0.95, 0.14, 2.3, 0.14],
            [0.95, 0.1, -0.95, 0.14, 2.3, 0.14],
            [-0.95, 0.1, -0.95, 0.14, 2.3, 0.14],
        ],
    );
    boxes(
        it,
        PANE,
        &[
            [0.0, 1.15, -0.95, 1.75, 0.85, 0.03],
            [0.0, 1.15, 0.95, 1.75, 0.85, 0.03],
        ],
    );
    boxes(
        it,
        PANE,
        &[
            [0.95, 1.15, 0.0, 0.03, 0.85, 1.75],
            [-0.95, 1.15, 0.0, 0.03, 0.85, 1.75],
        ],
    );
    boxes(it, shade(color, 1.3), &[[0.0, 1.1, -1.1, 1.5, 0.05, 0.4]]);
    boxes(
        it,
        color,
        &[
            [0.0, 2.0, 0.95, 2.0, 0.4, 0.1],
            [0.0, 2.0, -0.95, 2.0, 0.4, 0.1],
        ],
    );
    boxes(
        it,
        color,
        &[
            [0.95, 2.0, 0.0, 0.1, 0.4, 2.0],
            [-0.95, 2.0, 0.0, 0.1, 0.4, 2.0],
        ],
    );
    upright(
        it,
        at(0.0, 2.4, 0.0),
        &[(0.0, 1.85), (0.08, 1.85), (0.9, 0.1)],
        4,
        shade(GREEN, 0.6),
    );
    boxes(
        it,
        shade(GREEN, 0.7),
        &[[0.0, 2.05, -1.03, 1.3, 0.28, 0.04]],
    );
    words(it, at(0.0, 2.19, -1.055), 0.15, "RANGER", CREAM);
    boxes(it, DARK, &[[-0.4, 1.15, -0.6, 0.3, 0.25, 0.04]]);
    boxes(it, WHITE, &[[0.45, 1.15, -1.12, 0.2, 0.02, 0.15]]);
}

/// A blanket with food laid on the grass.
pub(crate) fn picnic_blanket(it: &mut Solid, color: Color) {
    boxes(it, WHITE, &[[0.0, 0.0, 0.0, 1.8, 0.012, 1.5]]);
    for (x, z, number) in each(6, 5) {
        if number % 2 == 0 {
            boxes(it, color, &[[x * 0.3, 0.012, z * 0.3, 0.3, 0.003, 0.3]]);
        }
    }
    boxes(it, CRUST, &[[0.5, 0.015, 0.35, 0.5, 0.22, 0.32]]);
    turned(it, at(0.5, 0.235, 0.5), (Vec3::X, 1.0), |it| {
        boxes(
            it,
            shade(CRUST, 1.2),
            &[
                [-0.12, 0.0, -0.15, 0.24, 0.02, 0.3],
                [0.13, 0.0, -0.15, 0.24, 0.02, 0.3],
            ],
        );
    });
    it.pipe(
        &[
            at(0.28, 0.2, 0.35),
            at(0.35, 0.42, 0.35),
            at(0.65, 0.42, 0.35),
            at(0.72, 0.2, 0.35),
        ],
        0.014,
        6,
        shade(CRUST, 1.2),
    );
    for (x, z, tone) in [
        (-0.45_f32, -0.2_f32, CRUST),
        (0.0, -0.35, shade(GREEN, 1.7)),
        (-0.35, 0.3, RED),
    ] {
        upright(
            it,
            at(x, 0.015, z),
            &[(0.0, 0.08), (0.015, 0.12)],
            14,
            WHITE,
        );
        orbs(it, tone, &[[x, 0.05, z, 0.14, 0.07, 0.1]]);
    }
    upright(
        it,
        at(0.05, 0.015, 0.15),
        &[(0.0, 0.04), (0.18, 0.04), (0.24, 0.014), (0.32, 0.014)],
        10,
        shade(GREEN, 0.5),
    );
    for x in [-0.1_f32, 0.25] {
        upright(
            it,
            at(x, 0.015, -0.02),
            &[(0.0, 0.035), (0.1, 0.04)],
            9,
            PANE,
        );
    }
    for (x, number) in [(-0.05_f32, 0_u8), (0.03, 1), (-0.01, 2)] {
        orbs(
            it,
            if number == 1 {
                shade(GREEN, 2.0)
            } else {
                shade(RED, 1.4)
            },
            &[[
                x + 0.35,
                0.05,
                -0.3 + f32::from(number) * 0.07,
                0.075,
                0.075,
                0.075,
            ]],
        );
    }
    boxes(it, CREAM, &[[-0.7, 0.015, 0.5, 0.36, 0.1, 0.3]]);
}

/// A grill built of stones.
pub(crate) fn stone_grill(it: &mut Solid, color: Color) {
    for (x, z, number) in each(5, 3) {
        if number % 15 > 4 && number % 15 < 10 && x.abs() < 1.5 {
            continue;
        }
        for level in 0..3_u8 {
            if z < 0.0 && x.abs() < 1.5 {
                continue;
            }
            stone(
                it,
                at(
                    x * 0.25 + f32::from(level % 2) * 0.05,
                    0.11 + f32::from(level) * 0.2,
                    z * 0.3,
                ),
                at(0.31, 0.24, 0.34),
                number * 3 + level,
                shade(color, 0.75 + f32::from((number + level) % 4) * 0.15),
            );
        }
    }
    stone(it, at(0.0, 0.1, 0.0), at(1.1, 0.24, 0.9), 9, color);
    boxes(it, DARK, &[[0.0, 0.22, -0.05, 0.7, 0.03, 0.6]]);
    for (x, z, number) in each(6, 4) {
        it.block(
            at(x * 0.1, 0.28, z * 0.12 - 0.05),
            at(0.08, 0.05 + f32::from(number % 3) * 0.02, 0.09),
            if number % 5 < 2 {
                shade(ORANGE, 1.2)
            } else {
                shade(DARK, 3.0)
            },
        );
    }
    for spot in 0..13_u8 {
        rods(
            it,
            0.007,
            IRON,
            &[[
                f32::from(spot) * 0.055 - 0.33,
                0.62,
                -0.35,
                f32::from(spot) * 0.055 - 0.33,
                0.62,
                0.28,
            ]],
        );
    }
    rods(
        it,
        0.012,
        IRON,
        &[
            [-0.45, 0.62, -0.35, 0.45, 0.62, -0.35],
            [-0.45, 0.62, 0.28, 0.45, 0.62, 0.28],
        ],
    );
    settle(it);
}

/// A bin for hot coals.
pub(crate) fn hot_coal_bin(it: &mut Solid, color: Color) {
    boxes(it, CONCRETE, &[[0.0, 0.0, 0.0, 0.9, 0.08, 0.9]]);
    upright(
        it,
        at(0.0, 0.08, 0.0),
        &[
            (0.0, 0.36),
            (0.03, 0.38),
            (0.7, 0.38),
            (0.72, 0.36),
            (0.72, 0.32),
            (0.6, 0.3),
        ],
        14,
        color,
    );
    for level in [0.25_f32, 0.6] {
        upright(
            it,
            at(0.0, level, 0.0),
            &[(0.0, 0.386), (0.03, 0.386)],
            14,
            IRON,
        );
    }
    words(it, at(0.0, 0.46, -0.392), 0.15, "HOT", WHITE);
    for (x, z, number) in each(4, 4) {
        if x * x + z * z < 4.0 {
            stone(
                it,
                at(x * 0.13, 0.7, z * 0.13),
                at(0.13, 0.1, 0.13),
                number,
                shade(DARK, 3.0),
            );
        }
    }
}

/// A steel box that keeps food from animals.
pub(crate) fn food_storage_locker(it: &mut Solid, color: Color) {
    boxes(
        it,
        CONCRETE,
        &[
            [0.45, 0.0, 0.0, 0.14, 0.2, 0.7],
            [-0.45, 0.0, 0.0, 0.14, 0.2, 0.7],
        ],
    );
    boxes(it, color, &[[0.0, 0.2, 0.0, 1.3, 0.8, 0.7]]);
    boxes(
        it,
        shade(color, 1.3),
        &[
            [-0.32, 0.26, -0.36, 0.6, 0.68, 0.03],
            [0.32, 0.26, -0.36, 0.6, 0.68, 0.03],
        ],
    );
    boxes(
        it,
        STEEL,
        &[
            [-0.07, 0.55, -0.385, 0.04, 0.16, 0.03],
            [0.07, 0.55, -0.385, 0.04, 0.16, 0.03],
        ],
    );
    labels(it, YELLOW, &[[-0.32, 0.78, -0.38, 0.44, 0.16]]);
    words(it, at(-0.32, 0.78, -0.384), 0.1, "FOOD", DARK);
    two_sided(
        it,
        &[
            at(-0.68, 1.0, -0.38),
            at(0.68, 1.0, -0.38),
            at(0.68, 1.08, 0.38),
            at(-0.68, 1.08, 0.38),
        ],
        shade(color, 0.8),
    );
    boxes(it, color, &[[0.0, 1.0, 0.1, 1.28, 0.05, 0.5]]);
}

/// A wooden screen with slots to watch birds from.
pub(crate) fn bird_blind(it: &mut Solid, color: Color) {
    boxes(
        it,
        WOOD,
        &[
            [1.45, 0.0, 0.0, 0.12, 2.2, 0.12],
            [-1.45, 0.0, 0.0, 0.12, 2.2, 0.12],
        ],
    );
    boxes(it, WOOD, &[[0.0, 0.0, 0.0, 0.1, 2.2, 0.1]]);
    for level in 0..12_u8 {
        let y = 0.1 + f32::from(level) * 0.17;
        if level == 6 || level == 8 {
            continue;
        }
        boxes(
            it,
            shade(color, 0.85 + f32::from(level % 3) * 0.12),
            &[[0.0, y, -0.07, 3.0, 0.155, 0.03]],
        );
    }
    boxes(it, color, &[[0.0, 0.5, 0.55, 2.4, 0.05, 0.32]]);
    boxes(
        it,
        WOOD,
        &[
            [0.9, 0.0, 0.55, 0.08, 0.5, 0.28],
            [-0.9, 0.0, 0.55, 0.08, 0.5, 0.28],
        ],
    );
    two_sided(
        it,
        &[
            at(-1.6, 2.35, -0.3),
            at(1.6, 2.35, -0.3),
            at(1.6, 2.15, 0.7),
            at(-1.6, 2.15, 0.7),
        ],
        shade(color, 0.7),
    );
    boxes(
        it,
        WOOD,
        &[
            [1.45, 0.0, 0.6, 0.1, 2.15, 0.1],
            [-1.45, 0.0, 0.6, 0.1, 2.15, 0.1],
        ],
    );
    labels(it, CREAM, &[[-0.7, 1.75, -0.09, 0.6, 0.2]]);
    boxes(it, color, &[[0.0, 1.07, 0.1, 2.9, 0.03, 0.2]]);
}
