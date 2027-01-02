//! What lies in the bed of a pickup.

use super::bits::{
    BLUE, BRASS, CREAM, DARK, GREEN, LEAF, ORANGE, RED, SAND, WALNUT, YELLOW, cut_at_ground, each,
    orb, settle, stone, turned, turns, two_sided, upright,
};
use super::fits::{beads, boxes, cans, hoops, plain, rings, rods, wheels};
use super::parts::{CARTON, TEAL, crown, words};
use super::{IRON, RUBBER, STEEL, WHITE, WOOD, at};
use crate::solid::{Color, Solid, shade};
use ow_math::Vec3;
use std::f32::consts::FRAC_PI_2;

/// A gardener's mower, rakes and sacks.
pub(crate) fn mower_and_garden_tools(it: &mut Solid, color: Color) {
    boxes(it, color, &[[-0.3, 0.12, -0.35, 0.5, 0.16, 0.6]]);
    upright(
        it,
        at(-0.3, 0.28, -0.35),
        &[(0.0, 0.15), (0.12, 0.15), (0.15, 0.1)],
        12,
        DARK,
    );
    wheels(
        it,
        (0.1, 0.05),
        STEEL,
        &[
            [-0.57, 0.1, -0.58],
            [-0.03, 0.1, -0.58],
            [-0.57, 0.1, -0.12],
            [-0.03, 0.1, -0.12],
        ],
    );
    rods(
        it,
        0.014,
        DARK,
        &[
            [-0.52, 0.25, -0.08, -0.52, 0.85, 0.4],
            [-0.08, 0.25, -0.08, -0.08, 0.85, 0.4],
            [-0.52, 0.85, 0.4, -0.08, 0.85, 0.4],
        ],
    );
    for (x, y, number) in each(4, 1) {
        rods(
            it,
            0.015,
            WOOD,
            &[[0.5 - x * 0.07, 0.1 + y, -0.85, 0.62 - x * 0.1, 0.5, 0.86]],
        );
        if number % 2 == 0 {
            plain(it, STEEL, &[[0.62 - x * 0.1, 0.47, 0.87, 0.3, 0.05, 0.03]]);
        } else {
            plain(it, IRON, &[[0.62 - x * 0.1, 0.41, 0.87, 0.2, 0.2, 0.02]]);
        }
    }
    it.bevelled(at(0.32, 0.16, -0.35), at(0.55, 0.3, 0.75), 0.1, GREEN);
    it.bevelled(
        at(0.1, 0.18, 0.55),
        at(0.7, 0.34, 0.5),
        0.12,
        shade(GREEN, 0.7),
    );
    crown(it, at(0.1, 0.4, 0.55), at(0.55, 0.25, 0.45), 5, LEAF);
    crown(it, at(0.32, 0.36, -0.35), at(0.4, 0.2, 0.5), 5, LEAF);
    boxes(it, YELLOW, &[[-0.45, 0.0, 0.62, 0.26, 0.3, 0.18]]);
    boxes(it, ORANGE, &[[-0.48, 0.0, 0.3, 0.2, 0.18, 0.4]]);
}

/// Bales of hay in a pickup.
pub(crate) fn hay_in_a_bed(it: &mut Solid, color: Color) {
    for (x, z, number) in each(2, 4) {
        for level in 0..2_u8 {
            if level == 1 && number > 5 {
                continue;
            }
            let y = 0.19 + f32::from(level) * 0.37;
            let tint = shade(color, 0.85 + f32::from((number * 3 + level) % 5) * 0.07);
            it.bevelled(
                at(x * 0.66 + f32::from(level) * 0.02, y, z * 0.45),
                at(0.62, 0.35, 0.42),
                0.05,
                tint,
            );
            plain(
                it,
                shade(color, 0.45),
                &[
                    [
                        x * 0.66 - 0.14 + f32::from(level) * 0.02,
                        y - 0.18,
                        z * 0.45,
                        0.016,
                        0.361,
                        0.426,
                    ],
                    [
                        x * 0.66 + 0.16 + f32::from(level) * 0.02,
                        y - 0.18,
                        z * 0.45,
                        0.016,
                        0.361,
                        0.426,
                    ],
                ],
            );
        }
    }
    for (x, z, number) in each(7, 4) {
        let y = 0.72 + f32::from(number % 3) * 0.01;
        rods(
            it,
            0.005,
            shade(color, 1.3),
            &[[
                x * 0.17,
                y - 0.01,
                z * 0.24 - 0.3,
                x * 0.17 + 0.1,
                y + 0.05,
                z * 0.24 - 0.25,
            ]],
        );
    }
    settle(it);
}

/// Lumber and boards in a pickup.
pub(crate) fn lumber_in_a_bed(it: &mut Solid, color: Color) {
    boxes(
        it,
        shade(WOOD, 0.6),
        &[
            [0.0, 0.0, 0.6, 1.2, 0.07, 0.09],
            [0.0, 0.0, -0.6, 1.2, 0.07, 0.09],
        ],
    );
    for (x, y, number) in each(6, 4) {
        boxes(
            it,
            shade(color, 0.8 + f32::from(number * 7 % 5) * 0.08),
            &[[
                -0.2 + x * 0.125,
                0.155 + y * 0.055 + 0.0,
                0.18,
                0.115,
                0.045,
                2.35,
            ]],
        );
    }
    boxes(
        it,
        SAND,
        &[
            [0.44, 0.07, 0.0, 0.35, 0.06, 1.9],
            [0.44, 0.14, 0.02, 0.35, 0.03, 1.9],
            [0.44, 0.18, -0.03, 0.35, 0.03, 1.9],
        ],
    );
    boxes(
        it,
        shade(WHITE, 0.9),
        &[[0.44, 0.21, 0.0, 0.35, 0.03, 1.85]],
    );
    boxes(
        it,
        ORANGE,
        &[
            [0.0, 0.3, 0.5, 1.22, 0.008, 0.04],
            [0.0, 0.3, -0.5, 1.22, 0.008, 0.04],
        ],
    );
    two_sided(
        it,
        &[
            at(-0.3, 0.3, 1.36),
            at(-0.1, 0.3, 1.36),
            at(-0.12, 0.02, 1.39),
            at(-0.28, 0.04, 1.38),
        ],
        RED,
    );
}

/// A sofa, boxes and a lamp on the move.
pub(crate) fn moving_house_in_a_bed(it: &mut Solid, color: Color) {
    it.bevelled(at(0.0, 0.24, 0.55), at(1.3, 0.28, 0.62), 0.07, color);
    it.bevelled(
        at(0.0, 0.5, 0.84),
        at(1.3, 0.56, 0.2),
        0.08,
        shade(color, 0.85),
    );
    boxes(
        it,
        shade(color, 0.75),
        &[
            [0.58, 0.1, 0.55, 0.16, 0.46, 0.66],
            [-0.58, 0.1, 0.55, 0.16, 0.46, 0.66],
        ],
    );
    for (x, y, z, size) in [
        (-0.38_f32, 0.0_f32, -0.15_f32, 0.44_f32),
        (-0.38, 0.0, -0.64, 0.46),
        (0.1, 0.0, -0.62, 0.42),
        (-0.34, 0.46, -0.6, 0.38),
        (0.08, 0.0, -0.14, 0.4),
    ] {
        boxes(it, CARTON, &[[x, y, z, size, size, size]]);
        plain(it, CREAM, &[[x, y + size, z, 0.06, 0.004, size]]);
    }
    boxes(it, WALNUT, &[[0.48, 0.0, -0.4, 0.3, 0.75, 0.8]]);
    for row in 0..3_u8 {
        boxes(
            it,
            shade(WALNUT, 1.5),
            &[[0.48, 0.05 + f32::from(row) * 0.24, -0.805, 0.26, 0.2, 0.02]],
        );
    }
    rods(it, 0.014, BRASS, &[[0.05, 0.4, -0.16, 0.05, 1.2, -0.16]]);
    upright(
        it,
        at(0.05, 1.1, -0.16),
        &[(0.0, 0.19), (0.26, 0.12)],
        12,
        CREAM,
    );
    it.bevelled(at(0.0, 0.5, 0.52), at(0.5, 0.24, 0.4), 0.08, BLUE);
    upright(
        it,
        at(-0.34, 0.84, -0.6),
        &[(0.0, 0.07), (0.16, 0.1)],
        8,
        TEAL,
    );
    crown(it, at(-0.34, 1.15, -0.6), at(0.32, 0.36, 0.32), 4, LEAF);
}

/// A tool chest, cones and barriers.
pub(crate) fn tool_chest_and_cones(it: &mut Solid, color: Color) {
    it.bevelled(at(0.0, 0.25, -0.66), at(1.4, 0.48, 0.5), 0.03, color);
    boxes(
        it,
        shade(color, 0.7),
        &[[0.0, 0.42, -0.66, 1.41, 0.02, 0.51]],
    );
    boxes(
        it,
        DARK,
        &[
            [0.4, 0.3, -0.915, 0.12, 0.05, 0.02],
            [-0.4, 0.3, -0.915, 0.12, 0.05, 0.02],
        ],
    );
    for (x, z, number) in each(3, 1) {
        let x = x * 0.34 - 0.2;
        boxes(it, DARK, &[[x, 0.0, -0.15 + z, 0.3, 0.03, 0.3]]);
        for level in 0..3_u8 {
            upright(
                it,
                at(x, 0.03 + f32::from(level + number % 2) * 0.06, -0.15),
                &[(0.0, 0.12), (0.46, 0.03)],
                10,
                ORANGE,
            );
        }
        upright(
            it,
            at(x, 0.3 + f32::from(number % 2) * 0.06, -0.15),
            &[(0.0, 0.09), (0.1, 0.073)],
            10,
            WHITE,
        );
    }
    for side in 0..3_u8 {
        let z = 0.3 + f32::from(side) * 0.08;
        boxes(
            it,
            WHITE,
            &[
                [0.0, 0.06, z, 1.2, 0.2, 0.025],
                [0.0, 0.34, z, 1.2, 0.2, 0.025],
            ],
        );
        boxes(
            it,
            ORANGE,
            &[
                [0.45, 0.06, z, 0.14, 0.2, 0.03],
                [-0.45, 0.06, z, 0.14, 0.2, 0.03],
                [0.15, 0.34, z, 0.14, 0.2, 0.03],
                [-0.15, 0.34, z, 0.14, 0.2, 0.03],
            ],
        );
        boxes(
            it,
            IRON,
            &[
                [0.52, 0.0, z, 0.04, 0.8, 0.035],
                [-0.52, 0.0, z, 0.04, 0.8, 0.035],
            ],
        );
    }
    boxes(it, YELLOW, &[[-0.35, 0.0, 0.74, 0.5, 0.36, 0.36]]);
    upright(
        it,
        at(0.3, 0.0, 0.75),
        &[(0.0, 0.17), (0.3, 0.17), (0.34, 0.1)],
        10,
        YELLOW,
    );
}

/// A dirt bike tied down in a pickup.
pub(crate) fn dirt_bike_in_a_bed(it: &mut Solid, color: Color) {
    hoops(
        it,
        Vec3::X,
        (0.31, 0.045),
        RUBBER,
        &[[0.0, 0.34, -0.66], [0.0, 0.34, 0.66]],
    );
    for z in [-0.66_f32, 0.66] {
        upright(it, at(0.0, 0.34, z), &[(0.0, 0.01), (0.01, 0.01)], 8, STEEL);
        for (sin, cos, _) in turns(10) {
            rods(
                it,
                0.004,
                STEEL,
                &[[0.0, 0.34, z, 0.0, 0.34 + cos * 0.28, z + sin * 0.28]],
            );
        }
    }
    rods(
        it,
        0.022,
        STEEL,
        &[
            [0.08, 0.34, -0.66, 0.08, 1.0, -0.4],
            [-0.08, 0.34, -0.66, -0.08, 1.0, -0.4],
        ],
    );
    rods(
        it,
        0.02,
        IRON,
        &[
            [0.06, 0.36, 0.66, 0.05, 0.5, 0.1],
            [-0.06, 0.36, 0.66, -0.05, 0.5, 0.1],
        ],
    );
    boxes(it, IRON, &[[0.0, 0.36, 0.02, 0.24, 0.3, 0.34]]);
    cans(
        it,
        STEEL,
        &[[0.1, 0.4, 0.0, 0.06, 0.16], [-0.1, 0.4, 0.0, 0.06, 0.16]],
    );
    orb(it, at(0.0, 0.84, -0.14), at(0.26, 0.26, 0.5), 10, color);
    boxes(it, DARK, &[[0.0, 0.86, 0.32, 0.18, 0.07, 0.72]]);
    two_sided(
        it,
        &[
            at(-0.07, 0.9, 0.6),
            at(0.07, 0.9, 0.6),
            at(0.05, 1.0, 1.02),
            at(-0.05, 1.0, 1.02),
        ],
        color,
    );
    two_sided(
        it,
        &[
            at(-0.08, 0.74, -0.42),
            at(0.08, 0.74, -0.42),
            at(0.05, 0.72, -1.05),
            at(-0.05, 0.72, -1.05),
        ],
        color,
    );
    boxes(
        it,
        color,
        &[
            [0.1, 0.62, 0.42, 0.02, 0.2, 0.36],
            [-0.1, 0.62, 0.42, 0.02, 0.2, 0.36],
        ],
    );
    boxes(it, WHITE, &[[0.0, 0.86, -0.53, 0.2, 0.22, 0.03]]);
    words(it, at(0.0, 0.97, -0.548), 0.13, "7", DARK);
    rods(it, 0.014, DARK, &[[-0.38, 1.08, -0.38, 0.38, 1.08, -0.38]]);
    rods(
        it,
        0.022,
        STEEL,
        &[
            [0.14, 0.36, 0.1, 0.15, 0.55, 0.7],
            [-0.14, 0.36, 0.1, -0.15, 0.55, 0.7],
        ],
    );
    rods(
        it,
        0.009,
        YELLOW,
        &[
            [0.3, 1.08, -0.38, 0.62, 0.02, -0.85],
            [-0.3, 1.08, -0.38, -0.62, 0.02, -0.85],
            [0.1, 0.6, 0.5, 0.62, 0.02, 0.85],
            [-0.1, 0.6, 0.5, -0.62, 0.02, 0.85],
        ],
    );
}

/// A heap of soil with a shovel.
pub(crate) fn soil_in_a_bed(it: &mut Solid, color: Color) {
    stone(it, at(0.0, 0.1, 0.0), at(1.5, 0.9, 1.95), 5, color);
    stone(
        it,
        at(-0.25, 0.2, -0.3),
        at(0.8, 0.6, 0.9),
        9,
        shade(color, 1.25),
    );
    stone(
        it,
        at(0.25, 0.15, 0.4),
        at(0.8, 0.6, 0.9),
        14,
        shade(color, 0.85),
    );
    cut_at_ground(it);
    rods(it, 0.018, WOOD, &[[0.1, 0.4, -0.1, 0.42, 1.05, 0.35]]);
    two_sided(
        it,
        &[
            at(-0.02, 0.34, -0.06),
            at(0.14, 0.32, -0.18),
            at(0.2, 0.52, -0.06),
            at(0.06, 0.54, 0.06),
        ],
        STEEL,
    );
}

/// A tank of water with its pump.
pub(crate) fn water_tank_in_a_bed(it: &mut Solid, color: Color) {
    turned(it, at(0.0, 0.5, -0.2), (Vec3::X, FRAC_PI_2), |it| {
        upright(
            it,
            at(0.0, -0.65, 0.0),
            &[
                (0.0, 0.3),
                (0.06, 0.42),
                (0.12, 0.45),
                (1.18, 0.45),
                (1.24, 0.42),
                (1.3, 0.3),
            ],
            18,
            color,
        )
    });
    for z in [-0.6_f32, -0.2, 0.2] {
        rings(it, Vec3::Z, (0.455, 0.014), IRON, &[[0.0, 0.5, z]]);
    }
    boxes(
        it,
        IRON,
        &[
            [0.0, 0.0, 0.32, 1.0, 0.14, 0.1],
            [0.0, 0.0, -0.32, 1.0, 0.14, 0.1],
        ],
    );
    upright(
        it,
        at(0.0, 0.93, -0.2),
        &[(0.0, 0.16), (0.08, 0.16), (0.1, 0.12)],
        12,
        BLUE,
    );
    boxes(it, RED, &[[-0.3, 0.0, 0.72, 0.4, 0.3, 0.32]]);
    upright(it, at(-0.3, 0.3, 0.72), &[(0.0, 0.1), (0.1, 0.1)], 10, DARK);
    for level in 0..4_u8 {
        rings(
            it,
            Vec3::Y,
            (0.17, 0.028),
            shade(GREEN, 0.6),
            &[[0.32, 0.04 + f32::from(level) * 0.06, 0.72]],
        );
    }
    words(it, at(0.0, 0.5, -0.856), 0.16, "WATER", BLUE);
    plain(it, BLUE, &[[0.0, 0.14, 0.46, 0.5, 0.05, 0.012]]);
}

/// Crates of fruit from a farm.
pub(crate) fn fruit_in_a_bed(it: &mut Solid, color: Color) {
    for (x, z, number) in each(2, 3) {
        let (x, z) = (x * 0.64, z * 0.58);
        for level in 0..2_u8 {
            if level == 1 && number % 4 == 3 {
                continue;
            }
            let y = f32::from(level) * 0.27;
            plain(
                it,
                shade(color, 0.85 + f32::from((number + level) % 3) * 0.12),
                &[
                    [x + 0.29, y + 0.02, z, 0.02, 0.2, 0.52],
                    [-(x + 0.29), y + 0.02, z, 0.02, 0.2, 0.52],
                ],
            );
            plain(
                it,
                color,
                &[
                    [x + 0.0, y, z, 0.6, 0.02, 0.52],
                    [-(x + 0.0), y, z, 0.6, 0.02, 0.52],
                ],
            );
            plain(
                it,
                shade(color, 0.9),
                &[
                    [x, y + 0.02, z + 0.25, 0.6, 0.09, 0.02],
                    [x, y + 0.02, -(z + 0.25), 0.6, 0.09, 0.02],
                    [x, y + 0.14, z + 0.25, 0.6, 0.08, 0.02],
                    [x, y + 0.14, -(z + 0.25), 0.6, 0.08, 0.02],
                ],
            );
        }
        let top = if number % 4 == 3 { 0.18 } else { 0.45 };
        let tint = [ORANGE, RED, LEAF, YELLOW, RED, ORANGE][usize::from(number % 6)];
        boxes(
            it,
            shade(tint, 0.6),
            &[[x, top - 0.05, z, 0.56, 0.04, 0.46]],
        );
        for (a, b, piece) in each(3, 3) {
            beads(
                it,
                shade(tint, 0.85 + f32::from(piece % 3) * 0.12),
                &[[
                    x + a * 0.18,
                    top + f32::from(piece * 5 % 3) * 0.02,
                    z + b * 0.15,
                    0.18,
                    0.12,
                    0.15,
                ]],
            );
        }
    }
}
