//! What stands in car parks.

use super::bits::{
    BLUE, CONCRETE, DARK, GREEN, LEAF, PANE, RED, SAND, YELLOW, blades, fan, oval, settle, stone,
    turns, two_sided, upright,
};
use super::fits::{boxes, cans, labels, orbs, rods};
use super::parts::{PINK, SAGE, crown, strewn, words};
use super::{IRON, RUBBER, STEEL, WHITE, at};
use crate::glow::GLOW;
use crate::solid::{Color, Solid, shade};
use ow_math::Vec3;

/// A place to leave shopping carts.
pub(crate) fn cart_return(it: &mut Solid, color: Color) {
    for x in [-0.95_f32, 0.95] {
        it.pipe(
            &[
                at(x, 0.0, -1.9),
                at(x, 0.95, -1.9),
                at(x, 0.95, 1.9),
                at(x, 0.0, 1.9),
            ],
            0.03,
            6,
            color,
        );
        rods(it, 0.02, color, &[[x, 0.5, -1.9, x, 0.5, 1.9]]);
        rods(it, 0.03, color, &[[x, 0.0, 0.0, x, 0.95, 0.0]]);
    }
    rods(
        it,
        0.03,
        color,
        &[
            [-0.95, 0.95, 1.9, 0.95, 0.95, 1.9],
            [-0.95, 0.5, 1.9, 0.95, 0.5, 1.9],
        ],
    );
    rods(
        it,
        0.03,
        color,
        &[
            [0.95, 0.9, 1.9, 0.95, 2.5, 1.9],
            [-0.95, 0.9, 1.9, -0.95, 2.5, 1.9],
        ],
    );
    boxes(it, color, &[[0.0, 2.05, 1.9, 1.9, 0.5, 0.05]]);
    words(it, at(0.0, 2.3, 1.872), 0.26, "CARTS", WHITE);
    for step in 0..2_u8 {
        let z = 1.35 - f32::from(step) * 0.34;
        for side in [-0.4_f32, 0.4] {
            two_sided(
                it,
                &[
                    at(side - 0.22, 0.55, z + 0.3),
                    at(side + 0.22, 0.55, z + 0.3),
                    at(side + 0.28, 1.0, z + 0.36),
                    at(side - 0.28, 1.0, z + 0.36),
                ],
                STEEL,
            );
            two_sided(
                it,
                &[
                    at(side - 0.22, 0.5, z - 0.4),
                    at(side + 0.22, 0.5, z - 0.4),
                    at(side + 0.22, 0.55, z + 0.3),
                    at(side - 0.22, 0.55, z + 0.3),
                ],
                shade(STEEL, 0.8),
            );
            rods(
                it,
                0.012,
                STEEL,
                &[
                    [side - 0.25, 0.95, z + 0.35, side - 0.24, 0.88, z - 0.42],
                    [side + 0.25, 0.95, z + 0.35, side + 0.24, 0.88, z - 0.42],
                    [side - 0.24, 0.88, z - 0.42, side + 0.24, 0.88, z - 0.42],
                    [side - 0.24, 0.88, z - 0.42, side - 0.22, 0.5, z - 0.4],
                    [side + 0.24, 0.88, z - 0.42, side + 0.22, 0.5, z - 0.4],
                    [side - 0.2, 0.1, z - 0.38, side - 0.2, 0.5, z + 0.2],
                    [side + 0.2, 0.1, z - 0.38, side + 0.2, 0.5, z + 0.2],
                ],
            );
            rods(
                it,
                0.018,
                RED,
                &[[side - 0.27, 1.02, z + 0.4, side + 0.27, 1.02, z + 0.4]],
            );
            cans(
                it,
                RUBBER,
                &[
                    [side - 0.2, 0.0, z - 0.38, 0.05, 0.1],
                    [side + 0.2, 0.0, z - 0.38, 0.05, 0.1],
                ],
            );
        }
    }
}

/// A row of shopping carts.
pub(crate) fn row_of_carts(it: &mut Solid, color: Color) {
    for step in 0..3_u8 {
        let z = 0.75 - f32::from(step) * 0.27;
        two_sided(
            it,
            &[
                at(-0.22, 0.55, z + 0.3),
                at(0.22, 0.55, z + 0.3),
                at(0.28, 1.0, z + 0.36),
                at(-0.28, 1.0, z + 0.36),
            ],
            STEEL,
        );
        two_sided(
            it,
            &[
                at(-0.22, 0.5, z - 0.4),
                at(0.22, 0.5, z - 0.4),
                at(0.22, 0.55, z + 0.3),
                at(-0.22, 0.55, z + 0.3),
            ],
            shade(STEEL, 0.8),
        );
        for y in [0.62_f32, 0.72, 0.82] {
            rods(
                it,
                0.005,
                STEEL,
                &[
                    [-0.23, y, z + 0.3, -0.225, y, z - 0.4],
                    [0.23, y, z + 0.3, 0.225, y, z - 0.4],
                ],
            );
        }
        rods(
            it,
            0.012,
            STEEL,
            &[
                [-0.25, 0.95, z + 0.35, -0.24, 0.88, z - 0.42],
                [0.25, 0.95, z + 0.35, 0.24, 0.88, z - 0.42],
                [-0.24, 0.88, z - 0.42, 0.24, 0.88, z - 0.42],
                [-0.24, 0.88, z - 0.42, -0.22, 0.5, z - 0.4],
                [0.24, 0.88, z - 0.42, 0.22, 0.5, z - 0.4],
                [-0.2, 0.1, z - 0.38, -0.2, 0.5, z + 0.2],
                [0.2, 0.1, z - 0.38, 0.2, 0.5, z + 0.2],
                [-0.2, 0.1, z - 0.38, -0.22, 0.12, z + 0.35],
                [0.2, 0.1, z - 0.38, 0.22, 0.12, z + 0.35],
            ],
        );
        rods(
            it,
            0.02,
            color,
            &[[-0.27, 1.02, z + 0.4, 0.27, 1.02, z + 0.4]],
        );
        cans(
            it,
            RUBBER,
            &[
                [0.2, 0.0, z - 0.38, 0.05, 0.1],
                [-0.2, 0.0, z - 0.38, 0.05, 0.1],
                [0.22, 0.0, z + 0.34, 0.05, 0.1],
                [-0.22, 0.0, z + 0.34, 0.05, 0.1],
            ],
        );
    }
    settle(it);
}

/// A booth where one pays to park.
pub(crate) fn lot_pay_booth(it: &mut Solid, color: Color) {
    boxes(it, CONCRETE, &[[0.0, 0.0, 0.0, 1.9, 0.14, 1.6]]);
    boxes(it, color, &[[0.0, 0.14, 0.0, 1.5, 0.9, 1.2]]);
    boxes(
        it,
        shade(color, 0.9),
        &[
            [0.71, 1.0, 0.56, 0.08, 1.1, 0.08],
            [-0.71, 1.0, 0.56, 0.08, 1.1, 0.08],
            [0.71, 1.0, -0.56, 0.08, 1.1, 0.08],
            [-0.71, 1.0, -0.56, 0.08, 1.1, 0.08],
        ],
    );
    boxes(
        it,
        PANE,
        &[
            [0.0, 1.04, -0.57, 1.34, 0.95, 0.03],
            [0.0, 1.04, 0.57, 1.34, 0.95, 0.03],
            [-0.72, 1.04, 0.0, 0.03, 0.95, 1.04],
            [0.72, 1.04, 0.0, 0.03, 0.95, 1.04],
        ],
    );
    boxes(it, BLUE, &[[0.0, 2.1, 0.0, 1.9, 0.2, 1.6]]);
    boxes(it, WHITE, &[[0.0, 2.3, 0.0, 1.7, 0.05, 1.4]]);
    words(it, at(0.0, 2.2, -0.806), 0.12, "PARKING", WHITE);
    boxes(it, STEEL, &[[0.0, 0.98, -0.68, 0.7, 0.05, 0.22]]);
    labels(it, YELLOW, &[[0.0, 0.62, -0.604, 0.8, 0.3]]);
    words(it, at(0.0, 0.62, -0.61), 0.2, "20", DARK);
    boxes(it, IRON, &[[0.0, 1.03, 0.0, 0.5, 0.35, 0.3]]);
    cans(
        it,
        YELLOW,
        &[
            [1.05, 0.0, 0.78, 0.06, 0.9],
            [-1.05, 0.0, 0.78, 0.06, 0.9],
            [1.05, 0.0, -0.78, 0.06, 0.9],
            [-1.05, 0.0, -0.78, 0.06, 0.9],
        ],
    );
}

/// A tall lamp of a car park.
pub(crate) fn lot_lamp(it: &mut Solid, color: Color) {
    cans(it, CONCRETE, &[[0.0, 0.0, 0.0, 0.3, 0.75]]);
    upright(
        it,
        at(0.0, 0.45, 0.0),
        &[(0.0, 0.303), (0.12, 0.303)],
        16,
        YELLOW,
    );
    it.turned(
        (at(0.0, 0.75, 0.0), Vec3::Y),
        &[(0.0, 0.1), (6.6, 0.055)],
        10,
        color,
    );
    boxes(
        it,
        color,
        &[
            [0.0, 0.75, 0.0, 0.32, 0.04, 0.32],
            [0.0, 7.3, 0.0, 2.0, 0.07, 0.09],
            [0.0, 7.3, 0.0, 0.09, 0.07, 2.0],
        ],
    );
    for (sin, cos, _) in turns(4) {
        let out = at(sin, 0.0, cos);
        it.bevelled(
            out * 1.05 + Vec3::Y * 7.3,
            at(0.34 + 0.22 * sin.abs(), 0.12, 0.34 + 0.22 * cos.abs()),
            0.02,
            color,
        );
        it.block(
            out * 1.05 + Vec3::Y * 7.236,
            at(0.26 + 0.2 * sin.abs(), 0.01, 0.26 + 0.2 * cos.abs()),
            GLOW,
        );
    }
    settle(it);
}

/// A large sign of a car park.
pub(crate) fn lot_entrance_sign(it: &mut Solid, color: Color) {
    boxes(it, CONCRETE, &[[0.0, 0.0, 0.0, 1.1, 0.3, 0.5]]);
    boxes(
        it,
        IRON,
        &[
            [0.35, 0.3, 0.0, 0.12, 3.6, 0.12],
            [-0.35, 0.3, 0.0, 0.12, 3.6, 0.12],
        ],
    );
    boxes(it, color, &[[0.0, 2.0, 0.0, 1.2, 1.9, 0.22]]);
    labels(it, WHITE, &[[0.0, 3.25, -0.112, 0.8, 0.8]]);
    words(it, at(0.0, 3.25, -0.118), 0.62, "P", color);
    boxes(it, shade(color, 0.7), &[[0.0, 1.25, 0.0, 1.2, 0.6, 0.2]]);
    words(it, at(0.0, 1.55, -0.104), 0.2, "OPEN", shade(GREEN, 2.0));
    words(it, at(0.0, 2.5, -0.114), 0.13, "24 HOURS", WHITE);
    labels(
        it,
        WHITE,
        &[
            [0.28, 2.2, -0.112, 0.4, 0.03],
            [-0.28, 2.2, -0.112, 0.4, 0.03],
        ],
    );
}

/// A rail for parking motorbikes.
pub(crate) fn motorbike_stand(it: &mut Solid, color: Color) {
    rods(it, 0.04, color, &[[-1.4, 0.55, 0.0, 1.4, 0.55, 0.0]]);
    rods(
        it,
        0.04,
        color,
        &[
            [1.4, 0.0, 0.0, 1.4, 0.55, 0.0],
            [-1.4, 0.0, 0.0, -1.4, 0.55, 0.0],
            [0.47, 0.0, 0.0, 0.47, 0.55, 0.0],
            [-0.47, 0.0, 0.0, -0.47, 0.55, 0.0],
        ],
    );
    boxes(it, CONCRETE, &[[0.0, 0.0, 0.0, 3.0, 0.03, 0.5]]);
    for x in [-0.95_f32, 0.0, 0.95] {
        boxes(
            it,
            shade(color, 0.8),
            &[
                [x - 0.1, 0.02, -0.05, 0.03, 0.28, 0.7],
                [x + 0.1, 0.02, -0.05, 0.03, 0.28, 0.7],
            ],
        );
    }
    boxes(
        it,
        YELLOW,
        &[
            [1.4, 0.2, 0.0, 0.1, 0.12, 0.1],
            [-1.4, 0.2, 0.0, 0.1, 0.12, 0.1],
        ],
    );
    boxes(it, BLUE, &[[-1.25, 0.55, 0.0, 0.3, 0.55, 0.03]]);
    it.turned(
        (at(-1.33, 0.78, -0.018), -Vec3::Z),
        &[(0.0, 0.05), (0.004, 0.05)],
        12,
        WHITE,
    );
    it.turned(
        (at(-1.17, 0.78, -0.018), -Vec3::Z),
        &[(0.0, 0.05), (0.004, 0.05)],
        12,
        WHITE,
    );
    it.turned(
        (at(-1.25, 0.86, -0.018), -Vec3::Z),
        &[(0.0, 0.04), (0.004, 0.04)],
        12,
        WHITE,
    );
}

/// A planted island of a car park.
pub(crate) fn parking_island(it: &mut Solid, color: Color) {
    let edge = oval(0.72, 1.6);
    fan(it, at(0.0, 0.08, 0.0), &edge, 0.16, color);
    let soil = oval(0.58, 1.42);
    fan(it, at(0.0, 0.1, 0.0), &soil, 0.16, [0.22, 0.12, 0.06, 1.0]);
    blades(it, at(0.0, 0.17, -0.9), 26, (0.42, 0.6), 0.03, SAGE);
    blades(it, at(0.0, 0.17, 0.95), 26, (0.42, 0.55), 0.03, SAGE);
    crown(it, at(0.0, 0.48, 0.0), at(0.9, 0.66, 0.8), 14, LEAF);
    stone(it, at(-0.35, 0.2, -0.45), at(0.3, 0.22, 0.26), 2, SAND);
    stone(it, at(0.35, 0.2, 0.5), at(0.26, 0.2, 0.3), 3, SAND);
    for number in 0..8_u8 {
        let (x, z) = strewn(number);
        orbs(
            it,
            PINK,
            &[[x * 0.7 - 0.35, 0.5 + z * 0.28, z * 0.6 - 0.3, 0.1, 0.1, 0.1]],
        );
    }
}

/// A post that gives parking tickets.
pub(crate) fn ticket_barrier_post(it: &mut Solid, color: Color) {
    boxes(it, CONCRETE, &[[0.0, 0.0, 0.05, 0.7, 0.14, 1.0]]);
    boxes(it, color, &[[0.0, 0.14, 0.1, 0.36, 1.15, 0.34]]);
    boxes(
        it,
        shade(color, 0.8),
        &[[0.0, 1.29, 0.08, 0.42, 0.06, 0.42]],
    );
    labels(it, DARK, &[[0.0, 1.1, -0.072, 0.24, 0.14]]);
    labels(it, shade(GREEN, 2.0), &[[0.0, 0.92, -0.072, 0.12, 0.05]]);
    labels(it, WHITE, &[[0.0, 0.8, -0.072, 0.16, 0.03]]);
    boxes(it, WHITE, &[[0.02, 0.79, -0.11, 0.07, 0.006, 0.08]]);
    labels(it, IRON, &[[0.0, 0.5, -0.072, 0.2, 0.3]]);
    cans(
        it,
        YELLOW,
        &[
            [0.28, 0.14, -0.35, 0.05, 0.8],
            [-0.28, 0.14, -0.35, 0.05, 0.8],
        ],
    );
}

/// A yellow rail that stops cars.
pub(crate) fn bumper_rail(it: &mut Solid, color: Color) {
    rods(
        it,
        0.055,
        color,
        &[
            [0.9, 0.0, 0.0, 0.9, 0.72, 0.0],
            [-0.9, 0.0, 0.0, -0.9, 0.72, 0.0],
        ],
    );
    rods(
        it,
        0.055,
        color,
        &[
            [-0.9, 0.72, 0.0, 0.9, 0.72, 0.0],
            [-0.9, 0.38, 0.0, 0.9, 0.38, 0.0],
        ],
    );
    orbs(
        it,
        color,
        &[
            [0.9, 0.72, 0.0, 0.13, 0.13, 0.13],
            [-0.9, 0.72, 0.0, 0.13, 0.13, 0.13],
        ],
    );
    for x in [-0.6_f32, -0.2, 0.2, 0.6] {
        it.bar(
            at(x - 0.05, 0.72, 0.0),
            at(x + 0.05, 0.72, 0.0),
            0.058,
            10,
            DARK,
        );
        it.bar(
            at(x - 0.05, 0.38, 0.0),
            at(x + 0.05, 0.38, 0.0),
            0.058,
            10,
            DARK,
        );
    }
    boxes(
        it,
        STEEL,
        &[
            [0.9, 0.0, 0.0, 0.26, 0.02, 0.26],
            [-0.9, 0.0, 0.0, 0.26, 0.02, 0.26],
        ],
    );
}
