//! What people leave standing in the street.

use super::bits::{
    BLUE, CREAM, CRUST, DARK, LEAF, ORANGE, RED, YELLOW, at_each, corners, each, gay, settle,
    turned, turns, two_sided, upright,
};
use super::fits::{boxes, cans, labels, orbs, rings, rods};
use super::parts::words;
use super::{IRON, RUBBER, STEEL, WHITE, WOOD, at};
use crate::solid::{Color, Solid, shade};
use ow_math::Vec3;

/// A table of old things for sale at a home.
pub(crate) fn yard_sale_table(it: &mut Solid, color: Color) {
    boxes(it, color, &[[0.0, 0.7, 0.0, 1.8, 0.04, 0.75]]);
    rods(
        it,
        0.016,
        IRON,
        &[
            [0.75, 0.0, 0.3, 0.7, 0.7, 0.3],
            [-0.75, 0.0, 0.3, -0.7, 0.7, 0.3],
            [0.75, 0.0, -0.3, 0.7, 0.7, -0.3],
            [-0.75, 0.0, -0.3, -0.7, 0.7, -0.3],
        ],
    );
    upright(
        it,
        at(-0.7, 0.74, 0.0),
        &[(0.0, 0.05), (0.12, 0.08), (0.22, 0.04), (0.26, 0.05)],
        12,
        BLUE,
    );
    boxes(it, DARK, &[[-0.35, 0.74, 0.05, 0.34, 0.2, 0.22]]);
    labels(it, STEEL, &[[-0.35, 0.85, -0.065, 0.18, 0.13]]);
    for a in 0..7_u8 {
        boxes(
            it,
            shade(gay(a), 0.8),
            &[[0.0 + f32::from(a) * 0.035, 0.74, 0.08, 0.03, 0.18, 0.14]],
        );
    }
    orbs(it, CRUST, &[[0.42, 0.84, 0.0, 0.2, 0.22, 0.18]]);
    orbs(it, CRUST, &[[0.42, 1.0, 0.0, 0.16, 0.15, 0.15]]);
    upright(
        it,
        at(0.7, 0.74, 0.1),
        &[(0.0, 0.07), (0.03, 0.02), (0.2, 0.02)],
        12,
        YELLOW,
    );
    upright(
        it,
        at(0.7, 0.92, 0.1),
        &[(0.0, 0.13), (0.14, 0.07)],
        12,
        CREAM,
    );
    for (x, _, number) in each(4, 1) {
        cans(
            it,
            gay(number + 1),
            &[[-0.1 + x * 0.11, 0.74, -0.25, 0.035, 0.08]],
        );
    }
    boxes(it, CRUST, &[[-0.9, 0.0, -0.5, 0.4, 0.28, 0.3]]);
    for a in 0..3_u8 {
        boxes(
            it,
            gay(a + 2),
            &[[-1.0 + f32::from(a) * 0.1, 0.2, -0.5, 0.08, 0.18, 0.2]],
        );
    }
}

/// A hand written sign for a yard sale.
pub(crate) fn yard_sale_sign(it: &mut Solid, color: Color) {
    boxes(it, WOOD, &[[0.0, 0.0, 0.0, 0.04, 1.0, 0.03]]);
    boxes(it, color, &[[0.0, 0.6, -0.03, 0.7, 0.5, 0.015]]);
    words(it, at(0.0, 0.95, -0.039), 0.105, "YARD SALE", RED);
    words(it, at(0.0, 0.8, -0.039), 0.09, "SATURDAY", DARK);
    boxes(it, DARK, &[[-0.05, 0.68, -0.039, 0.3, 0.03, 0.003]]);
    two_sided(
        it,
        &[
            at(0.1, 0.62, -0.04),
            at(0.1, 0.77, -0.04),
            at(0.22, 0.695, -0.04),
        ],
        DARK,
    );
}

/// A poster of a lost cat on a board.
pub(crate) fn lost_cat_poster(it: &mut Solid, color: Color) {
    boxes(it, WOOD, &[[0.0, 0.0, 0.03, 0.05, 1.35, 0.03]]);
    boxes(it, WOOD, &[[0.0, 0.75, 0.01, 0.5, 0.6, 0.02]]);
    boxes(it, color, &[[0.0, 0.78, -0.004, 0.42, 0.54, 0.003]]);
    words(it, at(0.0, 1.25, -0.007), 0.075, "LOST CAT", RED);
    boxes(
        it,
        shade(BLUE, 2.5),
        &[[0.0, 0.92, -0.006, 0.28, 0.24, 0.003]],
    );
    boxes(it, ORANGE, &[[0.0, 0.94, -0.0085, 0.13, 0.13, 0.004]]);
    boxes(
        it,
        ORANGE,
        &[
            [0.045, 1.1, -0.009, 0.03, 0.035, 0.004],
            [-0.045, 1.1, -0.009, 0.03, 0.035, 0.004],
        ],
    );
    boxes(
        it,
        DARK,
        &[
            [0.025, 1.01, -0.012, 0.016, 0.018, 0.003],
            [-0.025, 1.01, -0.012, 0.016, 0.018, 0.003],
        ],
    );
    boxes(it, DARK, &[[0.0, 0.87, -0.006, 0.3, 0.012, 0.003]]);
    for (x, _, _) in each(7, 1) {
        boxes(
            it,
            shade(color, 0.9),
            &[[x * 0.055, 0.72, -0.004, 0.045, 0.08, 0.003]],
        );
    }
}

/// Hire scooters that have fallen over.
pub(crate) fn fallen_scooters(it: &mut Solid, color: Color) {
    for (x, z, turn) in [(0.0_f32, 0.0_f32, 0.2_f32), (0.25, 0.5, -0.3)] {
        turned(it, at(x, 0.1, z), (Vec3::Y, turn), |it| {
            boxes(it, DARK, &[[0.0, -0.06, 0.0, 0.7, 0.05, 0.15]]);
            boxes(it, color, &[[0.0, -0.02, 0.0, 0.5, 0.02, 0.12]]);
            for a in [-0.42_f32, 0.44] {
                it.turned(
                    (at(a, -0.09, 0.0), Vec3::Y),
                    &[(0.0, 0.1), (0.05, 0.1)],
                    14,
                    RUBBER,
                );
                it.turned(
                    (at(a, -0.092, 0.0), Vec3::Y),
                    &[(0.0, 0.05), (0.055, 0.05)],
                    10,
                    STEEL,
                );
            }
            rods(it, 0.022, color, &[[0.42, -0.04, 0.0, 0.58, 0.0, 0.95]]);
            rods(it, 0.014, DARK, &[[0.34, 0.0, 0.98, 0.82, 0.0, 0.93]]);
            boxes(it, DARK, &[[0.58, 0.01, 0.94, 0.07, 0.04, 0.06]]);
        });
    }
    settle(it);
}

/// A bicycle locked to a post.
pub(crate) fn bike_locked_to_post(it: &mut Solid, color: Color) {
    cans(it, STEEL, &[[0.0, 0.0, 0.09, 0.03, 1.0]]);
    upright(
        it,
        at(0.0, 1.0, 0.09),
        &[(0.0, 0.04), (0.05, 0.01)],
        10,
        STEEL,
    );
    for x in [-0.5_f32, 0.52] {
        rings(it, Vec3::Z, (0.32, 0.018), RUBBER, &[[x, 0.34, 0.0]]);
        for (sin, cos, _) in turns(6) {
            rods(
                it,
                0.003,
                STEEL,
                &[[x, 0.34, 0.0, x + sin * 0.31, 0.34 + cos * 0.31, 0.0]],
            );
        }
    }
    rods(
        it,
        0.018,
        color,
        &[
            [-0.5, 0.34, 0.0, -0.33, 0.82, 0.0],
            [-0.33, 0.82, 0.0, -0.3, 0.95, 0.0],
            [-0.3, 0.75, 0.0, 0.18, 0.78, 0.0],
            [0.18, 0.78, 0.0, 0.05, 0.3, 0.0],
            [0.05, 0.3, 0.0, -0.3, 0.72, 0.0],
            [0.05, 0.3, 0.0, 0.52, 0.34, 0.0],
            [0.52, 0.34, 0.0, 0.18, 0.78, 0.0],
            [0.18, 0.78, 0.0, 0.2, 0.88, 0.0],
        ],
    );
    boxes(it, DARK, &[[0.22, 0.88, 0.0, 0.26, 0.05, 0.14]]);
    rods(it, 0.013, DARK, &[[-0.34, 0.97, -0.22, -0.34, 0.97, 0.22]]);
    rods(
        it,
        0.01,
        DARK,
        &[
            [0.05, 0.3, 0.08, 0.1, 0.15, 0.1],
            [0.05, 0.3, -0.08, 0.1, 0.15, -0.1],
        ],
    );
    rings(it, Vec3::Z, (0.05, 0.012), STEEL, &[[0.05, 0.3, 0.03]]);
    rings(it, Vec3::Y, (0.12, 0.012), YELLOW, &[[0.06, 0.68, 0.05]]);
}

/// A white bicycle that remembers a rider.
pub(crate) fn white_ghost_bike(it: &mut Solid, color: Color) {
    for x in [-0.5_f32, 0.52] {
        rings(it, Vec3::Z, (0.32, 0.018), color, &[[x, 0.34, 0.0]]);
        for (sin, cos, _) in turns(6) {
            rods(
                it,
                0.003,
                color,
                &[[x, 0.34, 0.0, x + sin * 0.31, 0.34 + cos * 0.31, 0.0]],
            );
        }
    }
    rods(
        it,
        0.018,
        color,
        &[
            [-0.5, 0.34, 0.0, -0.33, 0.95, 0.0],
            [-0.3, 0.75, 0.0, 0.18, 0.78, 0.0],
            [0.18, 0.78, 0.0, 0.05, 0.3, 0.0],
            [0.05, 0.3, 0.0, -0.3, 0.72, 0.0],
            [0.05, 0.3, 0.0, 0.52, 0.34, 0.0],
            [0.52, 0.34, 0.0, 0.18, 0.78, 0.0],
            [0.18, 0.78, 0.0, 0.2, 0.88, 0.0],
        ],
    );
    boxes(it, color, &[[0.22, 0.88, 0.0, 0.26, 0.05, 0.14]]);
    rods(it, 0.013, color, &[[-0.34, 0.97, -0.22, -0.34, 0.97, 0.22]]);
    for (way, piece) in at_each(12) {
        orbs(
            it,
            shade(gay(piece), 1.2),
            &[[
                way.x * 0.16,
                0.74 + way.y * 0.08,
                -0.04 + way.z * 0.06,
                0.09,
                0.08,
                0.08,
            ]],
        );
    }
    for (x, _, number) in each(4, 1) {
        cans(
            it,
            if number % 2 == 0 { CREAM } else { RED },
            &[[
                x * 0.14,
                0.0,
                -0.3,
                0.035,
                0.1 + f32::from(number % 3) * 0.03,
            ]],
        );
    }
    boxes(it, WHITE, &[[-0.35, 0.0, -0.25, 0.2, 0.2, 0.02]]);
}

/// A small cross with flowers and candles.
pub(crate) fn roadside_memorial(it: &mut Solid, color: Color) {
    boxes(
        it,
        color,
        &[
            [0.0, 0.0, 0.0, 0.07, 0.8, 0.04],
            [0.0, 0.52, 0.0, 0.42, 0.07, 0.04],
        ],
    );
    for (way, piece) in at_each(18) {
        orbs(
            it,
            shade(gay(piece), 1.2),
            &[[
                way.x * 0.28,
                0.1 + way.y * 0.06,
                -0.1 + way.z * 0.16,
                0.11,
                0.09,
                0.1,
            ]],
        );
    }
    rings(it, Vec3::Z, (0.13, 0.035), LEAF, &[[0.0, 0.55, -0.03]]);
    for (x, _, number) in each(5, 1) {
        cans(
            it,
            [RED, CREAM, BLUE][usize::from(number % 3)],
            &[[x * 0.13, 0.0, -0.38, 0.035, 0.12]],
        );
    }
    orbs(it, CRUST, &[[0.32, 0.1, -0.15, 0.16, 0.2, 0.14]]);
    orbs(it, CRUST, &[[0.32, 0.24, -0.15, 0.14, 0.13, 0.12]]);
    settle(it);
}

/// A ladder with pots of paint left out.
pub(crate) fn ladder_and_paint_by_wall(it: &mut Solid, color: Color) {
    turned(it, at(0.0, 0.0, -0.3), (Vec3::X, 0.18), |it| {
        rods(
            it,
            0.022,
            color,
            &[
                [0.2, 0.0, 0.0, 0.2, 2.9, 0.0],
                [-0.2, 0.0, 0.0, -0.2, 2.9, 0.0],
            ],
        );
        for a in 0..9_u8 {
            rods(
                it,
                0.014,
                color,
                &[[
                    -0.2,
                    0.28 + f32::from(a) * 0.3,
                    0.0,
                    0.2,
                    0.28 + f32::from(a) * 0.3,
                    0.0,
                ]],
            );
        }
    });
    for (x, z, tone) in [(0.55_f32, 0.0_f32, CREAM), (0.75, 0.12, shade(BLUE, 2.0))] {
        cans(it, STEEL, &[[x, 0.0, z, 0.09, 0.19]]);
        cans(it, tone, &[[x, 0.19, z, 0.08, 0.004]]);
        two_sided(
            it,
            &[
                at(x - 0.05, 0.18, z - 0.092),
                at(x + 0.03, 0.18, z - 0.092),
                at(x, 0.06, z - 0.092),
            ],
            tone,
        );
    }
    boxes(it, shade(CREAM, 0.9), &[[0.6, 0.0, -0.15, 1.0, 0.006, 0.7]]);
    settle(it);
}

/// A lamp, boxes and a chair left at the kerb.
pub(crate) fn pile_of_move_out_stuff(it: &mut Solid, color: Color) {
    boxes(
        it,
        CRUST,
        &[
            [-0.5, 0.0, 0.1, 0.5, 0.38, 0.4],
            [-0.45, 0.38, 0.12, 0.42, 0.3, 0.36],
            [0.05, 0.0, 0.15, 0.4, 0.3, 0.36],
        ],
    );
    boxes(it, CREAM, &[[-0.5, 0.1, -0.102, 0.2, 0.1, 0.004]]);
    upright(
        it,
        at(0.45, 0.0, 0.2),
        &[(0.0, 0.14), (0.03, 0.14), (0.05, 0.02), (1.4, 0.012)],
        12,
        IRON,
    );
    turned(it, at(0.45, 1.4, 0.2), (Vec3::Z, 0.3), |it| {
        it.turned(
            (at(0.0, -0.05, 0.0), Vec3::Y),
            &[(0.0, 0.2), (0.25, 0.12)],
            14,
            CREAM,
        )
    });
    boxes(it, color, &[[0.1, 0.44, -0.35, 0.42, 0.04, 0.4]]);
    for (a, b) in corners(0.17, 0.16) {
        boxes(it, color, &[[0.1 + a, 0.0, -0.35 + b, 0.04, 0.44, 0.04]]);
    }
    for a in [-0.17_f32, 0.17] {
        boxes(it, color, &[[0.1 + a, 0.48, -0.17, 0.04, 0.45, 0.04]]);
    }
    boxes(it, color, &[[0.1, 0.75, -0.17, 0.36, 0.12, 0.03]]);
    it.bevelled(at(0.05, 0.38, 0.15), at(0.36, 0.16, 0.3), 0.05, BLUE);
}
