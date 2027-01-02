//! What stands in the corners of homes.

use super::bits::{
    BLUE, CLAY, CREAM, CRUST, DARK, GREEN, LEAF, RED, WALNUT, YELLOW, at_each, each, gay, settle,
    turned, upright,
};
use super::fits::{boxes, cans, drawers, orbs, rods};
use super::parts::PINK;
use super::{IRON, STEEL, WHITE, WOOD, at};
use crate::glow::PARTY_LIGHTS;
use crate::solid::{Color, Solid, shade};
use ow_math::Vec3;

/// A cat's cushion by the window with toys.
pub(crate) fn cat_on_a_cushion(it: &mut Solid, color: Color) {
    it.turned(
        (Vec3::ZERO, Vec3::Y),
        &[
            (0.0, 0.24),
            (0.06, 0.32),
            (0.13, 0.3),
            (0.13, 0.2),
            (0.07, 0.17),
        ],
        18,
        color,
    );
    orbs(it, RED, &[[0.35, 0.04, -0.25, 0.08, 0.08, 0.08]]);
    orbs(it, GREEN, &[[-0.3, 0.03, -0.3, 0.06, 0.05, 0.12]]);
    rods(it, 0.004, WHITE, &[[-0.3, 0.03, -0.24, -0.24, 0.02, -0.12]]);
    upright(
        it,
        at(0.42, 0.0, 0.1),
        &[(0.0, 0.07), (0.05, 0.08), (0.05, 0.07), (0.02, 0.06)],
        12,
        WHITE,
    );
}

/// A robot vacuum at its charger.
pub(crate) fn robot_vacuum_dock(it: &mut Solid, color: Color) {
    boxes(it, color, &[[0.0, 0.0, 0.14, 0.3, 0.14, 0.1]]);
    cans(it, shade(color, 1.6), &[[0.0, 0.01, -0.1, 0.18, 0.08]]);
    cans(it, color, &[[0.0, 0.09, -0.1, 0.17, 0.006]]);
    cans(it, STEEL, &[[0.0, 0.096, -0.05, 0.05, 0.02]]);
    boxes(
        it,
        shade(GREEN, 2.0),
        &[[0.0, 0.097, -0.19, 0.03, 0.003, 0.01]],
    );
}

/// A rolled mat, blocks and weights.
pub(crate) fn yoga_corner(it: &mut Solid, color: Color) {
    it.turned(
        (at(-0.3, 0.08, 0.1), Vec3::X),
        &[(0.0, 0.08), (0.62, 0.08)],
        14,
        color,
    );
    boxes(
        it,
        shade(BLUE, 1.6),
        &[
            [0.15, 0.0, -0.12, 0.23, 0.1, 0.15],
            [0.15, 0.1, -0.11, 0.23, 0.1, 0.15],
        ],
    );
    for z in [-0.1_f32, -0.25] {
        it.turned(
            (at(-0.3, 0.05, z), Vec3::X),
            &[
                (0.0, 0.05),
                (0.06, 0.05),
                (0.06, 0.018),
                (0.16, 0.018),
                (0.16, 0.05),
                (0.22, 0.05),
            ],
            8,
            PINK,
        );
    }
    orbs(
        it,
        shade(color, 1.5),
        &[[0.55, 0.32, 0.15, 0.64, 0.64, 0.64]],
    );
}

/// A guitar on a stand with a small amplifier.
pub(crate) fn guitar_on_stand(it: &mut Solid, color: Color) {
    rods(
        it,
        0.01,
        IRON,
        &[
            [0.14, 0.0, -0.1, 0.0, 0.4, 0.12],
            [-0.14, 0.0, -0.1, -0.0, 0.4, 0.12],
        ],
    );
    rods(it, 0.01, IRON, &[[0.0, 0.0, 0.3, 0.0, 0.6, 0.12]]);
    turned(it, at(0.0, 0.15, 0.0), (Vec3::X, 0.2), |it| {
        it.plate(
            at(0.0, 0.2, 0.0),
            &[
                (-0.17, -0.12),
                (-0.1, -0.2),
                (0.1, -0.2),
                (0.17, -0.12),
                (0.16, 0.0),
                (0.11, 0.07),
                (0.13, 0.17),
                (0.07, 0.23),
                (-0.07, 0.23),
                (-0.13, 0.17),
                (-0.11, 0.07),
                (-0.16, 0.0),
            ],
            0.05,
            (color, shade(color, 0.6)),
        );
        boxes(
            it,
            WALNUT,
            &[
                [0.0, 0.4, -0.03, 0.05, 0.5, 0.02],
                [0.0, 0.9, -0.03, 0.07, 0.14, 0.02],
            ],
        );
        boxes(it, DARK, &[[0.0, 0.1, -0.03, 0.1, 0.025, 0.012]]);
    });
    boxes(it, DARK, &[[0.45, 0.0, 0.05, 0.36, 0.4, 0.22]]);
    boxes(it, IRON, &[[0.45, 0.04, -0.065, 0.32, 0.26, 0.01]]);
    for a in 0..4_u8 {
        it.turned(
            (at(0.34 + f32::from(a) * 0.07, 0.35, -0.06), -Vec3::Z),
            &[(0.0, 0.014), (0.015, 0.014)],
            8,
            CREAM,
        );
    }
    settle(it);
}

/// A printer on a low cabinet with paper.
pub(crate) fn home_office_printer_stand(it: &mut Solid, color: Color) {
    boxes(it, WOOD, &[[0.0, 0.0, 0.0, 0.7, 0.55, 0.45]]);
    drawers(
        it,
        [-0.33, 0.03, -0.23],
        (0.66, 0.5),
        (1, 2),
        shade(WOOD, 1.2),
    );
    it.bevelled(at(0.0, 0.67, 0.0), at(0.5, 0.22, 0.38), 0.03, color);
    boxes(it, DARK, &[[0.0, 0.62, -0.19, 0.36, 0.05, 0.03]]);
    boxes(it, WHITE, &[[0.0, 0.63, -0.27, 0.22, 0.004, 0.16]]);
    turned(it, at(0.0, 0.77, 0.14), (Vec3::X, 0.3), |it| {
        it.block(at(0.0, 0.12, 0.0), at(0.24, 0.24, 0.01), WHITE)
    });
    boxes(
        it,
        shade(BLUE, 2.0),
        &[[0.15, 0.775, -0.1, 0.1, 0.006, 0.05]],
    );
}

/// A low shelf full of toys.
pub(crate) fn toy_shelf(it: &mut Solid, color: Color) {
    boxes(
        it,
        color,
        &[
            [0.6, 0.0, 0.0, 0.03, 0.8, 0.34],
            [-0.6, 0.0, 0.0, 0.03, 0.8, 0.34],
        ],
    );
    for level in 0..3_u8 {
        boxes(
            it,
            color,
            &[[0.0, 0.03 + f32::from(level) * 0.37, 0.0, 1.2, 0.03, 0.34]],
        );
    }
    boxes(
        it,
        color,
        &[
            [0.0, 0.0, 0.16, 1.2, 0.8, 0.02],
            [0.0, 0.03, 0.0, 0.03, 0.77, 0.34],
        ],
    );
    boxes(it, RED, &[[-0.32, 0.06, -0.02, 0.4, 0.26, 0.28]]);
    boxes(it, BLUE, &[[0.3, 0.06, -0.02, 0.4, 0.26, 0.28]]);
    for number in 0..4_u8 {
        let x = -0.45 + f32::from(number) * 0.12;
        boxes(it, gay(number), &[[x, 0.43, -0.05, 0.1, 0.1, 0.1]]);
        if number < 3 {
            boxes(
                it,
                gay(number + 2),
                &[[x + 0.06, 0.53, -0.05, 0.1, 0.1, 0.1]],
            );
        }
    }
    orbs(it, CRUST, &[[0.2, 0.52, 0.0, 0.16, 0.18, 0.14]]);
    orbs(it, CRUST, &[[0.2, 0.66, 0.0, 0.14, 0.13, 0.13]]);
    boxes(it, YELLOW, &[[0.45, 0.47, 0.0, 0.2, 0.08, 0.1]]);
    cans(
        it,
        DARK,
        &[
            [0.01, 0.43, 0.0, 0.01, 0.01],
            [-0.01, 0.43, 0.0, 0.01, 0.01],
        ],
    );
    it.ball(at(0.42, 0.9, 0.0), at(0.2, 0.2, 0.2), 12, &|way| {
        if way.x > 0.0 { RED } else { WHITE }
    });
    upright(
        it,
        at(-0.3, 0.8, 0.0),
        &[(0.0, 0.1), (0.05, 0.03), (0.25, 0.03)],
        10,
        YELLOW,
    );
    for a in 0..4_u8 {
        upright(
            it,
            at(-0.3, 0.85 + f32::from(a) * 0.045, 0.0),
            &[
                (0.0, 0.05),
                (0.01, 0.08 - f32::from(a) * 0.012),
                (0.035, 0.08 - f32::from(a) * 0.012),
                (0.045, 0.05),
            ],
            12,
            gay(a),
        );
    }
}

/// A wall shelf with trailing plants.
pub(crate) fn shelf_of_plants_hanging(it: &mut Solid, color: Color) {
    boxes(it, color, &[[0.0, 0.5, 0.0, 0.9, 0.03, 0.2]]);
    boxes(
        it,
        IRON,
        &[
            [0.35, 0.35, 0.08, 0.02, 0.15, 0.02],
            [-0.35, 0.35, 0.08, 0.02, 0.15, 0.02],
        ],
    );
    for (x, _, number) in each(3, 1) {
        let x = x * 0.3;
        upright(
            it,
            at(x, 0.53, 0.0),
            &[(0.0, 0.05), (0.11, 0.075), (0.11, 0.065)],
            10,
            if number == 1 { WHITE } else { CLAY },
        );
        for (way, piece) in at_each(6) {
            orbs(
                it,
                shade(LEAF, 1.5),
                &[[
                    x + way.x * 0.09,
                    0.67 + way.y * 0.05,
                    way.z * 0.07,
                    0.1,
                    0.05,
                    0.08,
                ]],
            );
            if piece % 2 == number % 2 {
                it.pipe(
                    &[
                        at(x + way.x * 0.06, 0.62, -0.07),
                        at(x + way.x * 0.1, 0.55, -0.11),
                        at(x + way.x * 0.12, 0.1 + f32::from(piece) * 0.06, -0.1),
                    ],
                    0.006,
                    6,
                    shade(LEAF, 1.3),
                );
                for a in 0..2_u8 {
                    orbs(
                        it,
                        shade(LEAF, 1.6),
                        &[[
                            x + way.x * 0.12,
                            0.5 - f32::from(a) * 0.14,
                            -0.115,
                            0.05,
                            0.04,
                            0.02,
                        ]],
                    );
                }
            }
        }
    }
    settle(it);
}

/// Straw hats on a wall.
pub(crate) fn gallery_of_hats(it: &mut Solid, color: Color) {
    for (x, y, size, tone) in [
        (-0.35_f32, 0.35_f32, 0.2_f32, color),
        (0.05, 0.5, 0.23, CREAM),
        (0.42, 0.3, 0.19, WALNUT),
        (0.0, 0.12, 0.17, color),
    ] {
        it.turned(
            (at(x, y, 0.0), at(0.0, 0.1, -1.0)),
            &[
                (0.0, size),
                (0.01, size),
                (0.015, size * 0.5),
                (0.08, size * 0.46),
                (0.1, size * 0.3),
            ],
            18,
            tone,
        );
        it.turned(
            (at(x, y, -0.014), at(0.0, 0.1, -1.0)),
            &[(0.0, size * 0.53), (0.025, size * 0.51)],
            18,
            if size > 0.2 { BLUE } else { DARK },
        );
    }
    settle(it);
}

/// A wave of light on the wall.
pub(crate) fn neon_wave(it: &mut Solid, color: Color) {
    boxes(it, shade(color, 0.3), &[[0.0, 0.0, 0.02, 0.9, 0.5, 0.02]]);
    for (shift, tone) in [
        (0.0_f32, PARTY_LIGHTS[0]),
        (0.1, PARTY_LIGHTS[1]),
        (0.2, PARTY_LIGHTS[2]),
    ] {
        for a in 0..14_u8 {
            let (from, to) = (f32::from(a) / 14.0, f32::from(a + 1) / 14.0);
            rods(
                it,
                0.009,
                tone,
                &[[
                    from * 0.8 - 0.4,
                    0.15 + shift + (from * 12.0).sin() * 0.05,
                    -0.005,
                    to * 0.8 - 0.4,
                    0.15 + shift + (to * 12.0).sin() * 0.05,
                    -0.005,
                ]],
            );
        }
    }
}
