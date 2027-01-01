//! More furniture of homes.

use super::bits::{
    BLUE, BRASS, CLAY, CREAM, CRUST, DARK, GREEN, LEAF, LINEN, RED, SAND, YELLOW, at_each, blades,
    each, gay, settle, turned, turns, upright,
};
use super::fits::{boxes, cans, orbs, rods};
use super::parts::strewn;
use super::{WHITE, WOOD, at};
use crate::glow::LAMPSHADE;
use crate::solid::{Color, Solid, shade};
use ow_math::Vec3;

/// A round sofa.
pub(crate) fn curved_sofa(it: &mut Solid, color: Color) {
    for number in 0..6_u8 {
        turned(
            it,
            at(0.0, 0.0, -1.3),
            (Vec3::Y, (f32::from(number) - 2.5) * 0.3),
            |it| {
                it.bevelled(at(0.0, 0.27, 1.5), at(0.54, 0.3, 0.8), 0.08, color);
                it.bevelled(
                    at(0.0, 0.58, 1.84),
                    at(0.56, 0.42, 0.24),
                    0.1,
                    shade(color, 1.05),
                );
                boxes(it, WOOD, &[[0.0, 0.0, 1.5, 0.1, 0.12, 0.6]]);
            },
        );
    }
    orbs(it, CREAM, &[[-0.55, 0.55, 0.3, 0.4, 0.36, 0.22]]);
    orbs(it, GREEN, &[[0.6, 0.55, 0.28, 0.38, 0.34, 0.22]]);
}

/// A green armchair with brass feet.
pub(crate) fn velvet_armchair(it: &mut Solid, color: Color) {
    cans(
        it,
        BRASS,
        &[
            [0.28, 0.0, 0.26, 0.018, 0.2],
            [-0.28, 0.0, 0.26, 0.018, 0.2],
            [0.28, 0.0, -0.26, 0.018, 0.2],
            [-0.28, 0.0, -0.26, 0.018, 0.2],
        ],
    );
    it.bevelled(at(0.0, 0.32, -0.02), at(0.7, 0.24, 0.66), 0.08, color);
    for turn in [-1.5_f32, -1.0, -0.5, 0.0, 0.5, 1.0, 1.5] {
        turned(it, at(0.0, 0.0, 0.02), (Vec3::Y, turn), |it| {
            it.bevelled(
                at(0.0, 0.58 + (1.5 - turn.abs()) * 0.08, 0.36),
                at(0.24, 0.5 + (1.5 - turn.abs()) * 0.16, 0.12),
                0.05,
                shade(color, 1.1),
            )
        });
    }
}

/// A seat with cushions and books under it.
pub(crate) fn window_seat(it: &mut Solid, color: Color) {
    boxes(
        it,
        color,
        &[
            [0.0, 0.42, 0.0, 1.6, 0.04, 0.5],
            [0.0, 0.0, 0.22, 1.6, 0.42, 0.04],
            [0.0, 0.0, 0.0, 1.6, 0.05, 0.48],
        ],
    );
    boxes(
        it,
        color,
        &[
            [0.78, 0.0, 0.0, 0.04, 0.42, 0.5],
            [-0.78, 0.0, 0.0, 0.04, 0.42, 0.5],
        ],
    );
    boxes(it, color, &[[0.0, 0.05, 0.0, 0.04, 0.37, 0.46]]);
    it.bevelled(at(0.0, 0.51, 0.0), at(1.56, 0.1, 0.48), 0.04, BLUE);
    for (x, tone) in [(-0.6_f32, YELLOW), (0.55, CREAM), (0.3, RED)] {
        it.bevelled(at(x, 0.72, 0.1), at(0.34, 0.34, 0.14), 0.06, tone);
    }
    for number in 0..13_u8 {
        let (a, _) = strewn(number);
        boxes(
            it,
            shade(gay(number), 0.8),
            &[[
                -0.72 + f32::from(number) * 0.05,
                0.05,
                -0.05,
                0.04,
                0.22 + a * 0.1,
                0.2,
            ]],
        );
    }
    boxes(it, SAND, &[[0.4, 0.05, -0.03, 0.6, 0.26, 0.36]]);
}

/// A bench with baskets for shoes.
pub(crate) fn bench_with_baskets(it: &mut Solid, color: Color) {
    boxes(
        it,
        color,
        &[
            [0.5, 0.0, 0.15, 0.05, 0.45, 0.05],
            [-0.5, 0.0, 0.15, 0.05, 0.45, 0.05],
            [0.5, 0.0, -0.15, 0.05, 0.45, 0.05],
            [-0.5, 0.0, -0.15, 0.05, 0.45, 0.05],
        ],
    );
    boxes(
        it,
        color,
        &[
            [0.0, 0.45, 0.0, 1.1, 0.05, 0.38],
            [0.0, 0.1, 0.0, 1.05, 0.03, 0.34],
        ],
    );
    for (x, _, _) in each(3, 1) {
        boxes(
            it,
            shade(SAND, 0.9),
            &[[x * 0.33, 0.13, 0.0, 0.3, 0.2, 0.3]],
        );
        boxes(
            it,
            shade(SAND, 0.6),
            &[[x * 0.33, 0.3, -0.153, 0.1, 0.03, 0.006]],
        );
    }
    it.bevelled(at(0.0, 0.52, 0.0), at(1.06, 0.06, 0.36), 0.025, LINEN);
}

/// A lamp on three wooden legs.
pub(crate) fn tripod_lamp(it: &mut Solid, color: Color) {
    for (sin, cos, _) in turns(3) {
        rods(
            it,
            0.018,
            color,
            &[[sin * 0.3, 0.0, cos * 0.3, sin * 0.03, 1.15, cos * 0.03]],
        );
    }
    cans(it, BRASS, &[[0.0, 1.12, 0.0, 0.05, 0.1]]);
    upright(
        it,
        at(0.0, 1.22, 0.0),
        &[(0.0, 0.24), (0.32, 0.19)],
        18,
        LAMPSHADE,
    );
    settle(it);
}

/// A tall lamp of paper.
pub(crate) fn paper_globe_lamp(it: &mut Solid, color: Color) {
    boxes(
        it,
        color,
        &[
            [0.15, 0.0, 0.15, 0.025, 1.3, 0.025],
            [-0.15, 0.0, 0.15, 0.025, 1.3, 0.025],
            [0.15, 0.0, -0.15, 0.025, 1.3, 0.025],
            [-0.15, 0.0, -0.15, 0.025, 1.3, 0.025],
        ],
    );
    boxes(
        it,
        color,
        &[
            [0.0, 0.0, 0.15, 0.32, 0.03, 0.025],
            [0.0, 0.0, -0.15, 0.32, 0.03, 0.025],
        ],
    );
    boxes(
        it,
        color,
        &[
            [0.15, 0.0, 0.0, 0.025, 0.03, 0.32],
            [-0.15, 0.0, 0.0, 0.025, 0.03, 0.32],
        ],
    );
    for level in 0..3_u8 {
        boxes(
            it,
            color,
            &[
                [0.0, 0.43 + f32::from(level) * 0.42, 0.15, 0.32, 0.02, 0.02],
                [0.0, 0.43 + f32::from(level) * 0.42, -0.15, 0.32, 0.02, 0.02],
            ],
        );
        boxes(
            it,
            color,
            &[
                [0.15, 0.43 + f32::from(level) * 0.42, 0.0, 0.02, 0.02, 0.32],
                [-0.15, 0.43 + f32::from(level) * 0.42, 0.0, 0.02, 0.02, 0.32],
            ],
        );
    }
    boxes(it, LAMPSHADE, &[[0.0, 0.05, 0.0, 0.27, 1.22, 0.27]]);
}

/// A coat stand with coats on it.
pub(crate) fn branch_coat_stand(it: &mut Solid, color: Color) {
    for (sin, cos, _) in turns(4) {
        rods(
            it,
            0.02,
            color,
            &[[sin * 0.25, 0.0, cos * 0.25, 0.0, 0.18, 0.0]],
        );
    }
    cans(it, color, &[[0.0, 0.1, 0.0, 0.025, 1.7]]);
    for (sin, cos, _) in turns(6) {
        rods(
            it,
            0.014,
            color,
            &[[0.0, 1.5, 0.0, sin * 0.17, 1.68, cos * 0.17]],
        );
        orbs(
            it,
            color,
            &[[sin * 0.17, 1.68, cos * 0.17, 0.04, 0.04, 0.04]],
        );
    }
    for (x, tone, long) in [(0.13_f32, BLUE, 0.9_f32), (-0.14, shade(RED, 0.7), 0.75)] {
        it.bevelled(
            at(x, 1.55 - long * 0.5, -0.04),
            at(0.24, long, 0.34),
            0.08,
            tone,
        );
        orbs(it, tone, &[[x, 1.52, -0.04, 0.2, 0.2, 0.24]]);
    }
    it.pipe(
        &[
            at(0.0, 1.62, -0.17),
            at(0.06, 1.2, -0.2),
            at(0.05, 0.9, -0.2),
        ],
        0.016,
        6,
        YELLOW,
    );
    orbs(it, SAND, &[[0.0, 1.82, 0.0, 0.3, 0.1, 0.32]]);
    settle(it);
}

/// Plants on a stand of three steps.
pub(crate) fn three_tier_plant_stand(it: &mut Solid, color: Color) {
    rods(
        it,
        0.012,
        color,
        &[
            [0.3, 0.0, 0.16, 0.3, 0.9, 0.16],
            [-0.3, 0.0, 0.16, -0.3, 0.9, 0.16],
            [0.3, 0.0, -0.16, 0.3, 0.9, -0.16],
            [-0.3, 0.0, -0.16, -0.3, 0.9, -0.16],
        ],
    );
    for (x, y, number) in [
        (-0.3_f32, 0.25_f32, 0_u8),
        (0.3, 0.25, 1),
        (-0.02, 0.6, 2),
        (0.3, 0.9, 3),
        (-0.3, 0.9, 4),
    ] {
        cans(it, WOOD, &[[x, y, 0.0, 0.17, 0.02]]);
        upright(
            it,
            at(x, y + 0.02, 0.0),
            &[(0.0, 0.08), (0.15, 0.11), (0.15, 0.095), (0.13, 0.09)],
            12,
            [CLAY, WHITE, BLUE, YELLOW, CLAY][usize::from(number)],
        );
        if number % 2 == 0 {
            blades(
                it,
                at(x, y + 0.15, 0.0),
                9,
                (0.2, 0.3),
                0.04,
                shade(GREEN, 1.3),
            );
        } else {
            for (way, _) in at_each(7) {
                orbs(
                    it,
                    shade(LEAF, 1.6),
                    &[[
                        x + way.x * 0.13,
                        y + 0.22 + way.y * 0.08,
                        way.z * 0.13,
                        0.13,
                        0.05,
                        0.13,
                    ]],
                );
            }
        }
    }
}

/// A narrow shelf with odds and ends.
pub(crate) fn tall_thin_shelf(it: &mut Solid, color: Color) {
    boxes(
        it,
        color,
        &[
            [0.2, 0.0, 0.0, 0.03, 1.9, 0.28],
            [-0.2, 0.0, 0.0, 0.03, 1.9, 0.28],
        ],
    );
    for level in 0..6_u8 {
        boxes(
            it,
            color,
            &[[0.0, 0.05 + f32::from(level) * 0.36, 0.0, 0.4, 0.025, 0.28]],
        );
    }
    boxes(it, color, &[[0.0, 0.0, 0.13, 0.4, 1.9, 0.015]]);
    for number in 0..6_u8 {
        boxes(
            it,
            shade(gay(number), 0.8),
            &[[
                -0.15 + f32::from(number) * 0.035,
                0.435,
                0.0,
                0.03,
                0.2 + f32::from(number % 3) * 0.03,
                0.18,
            ]],
        );
    }
    upright(
        it,
        at(0.08, 0.435, 0.0),
        &[(0.0, 0.04), (0.08, 0.07), (0.16, 0.03), (0.2, 0.04)],
        12,
        BLUE,
    );
    orbs(it, SAND, &[[-0.02, 0.88, 0.0, 0.2, 0.14, 0.2]]);
    upright(
        it,
        at(0.0, 1.155, 0.0),
        &[(0.0, 0.05), (0.1, 0.07)],
        10,
        CLAY,
    );
    blades(
        it,
        at(0.0, 1.25, 0.0),
        7,
        (0.12, 0.14),
        0.03,
        shade(GREEN, 1.3),
    );
    boxes(it, CRUST, &[[0.0, 0.075, 0.0, 0.32, 0.22, 0.24]]);
    boxes(it, DARK, &[[-0.08, 1.515, 0.0, 0.12, 0.16, 0.02]]);
    orbs(it, BRASS, &[[0.09, 1.57, 0.0, 0.1, 0.1, 0.1]]);
}
