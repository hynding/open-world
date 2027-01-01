//! What dogs run and jump over.

use super::bits::{BLUE, CONCRETE, DARK, RED, SAND, YELLOW, each, ring, settle, turned, upright};
use super::fits::{boxes, cans, labels, rods};
use super::{IRON, STEEL, WHITE, WOOD, at};
use crate::solid::{Color, Solid, shade};
use ow_math::Vec3;

/// A bar for dogs to jump over.
pub(crate) fn dog_hurdle(it: &mut Solid, color: Color) {
    boxes(
        it,
        color,
        &[
            [0.7, 0.0, 0.0, 0.05, 1.0, 0.05],
            [-0.7, 0.0, 0.0, 0.05, 1.0, 0.05],
        ],
    );
    boxes(
        it,
        color,
        &[
            [0.7, 0.0, 0.0, 0.05, 0.05, 0.5],
            [-0.7, 0.0, 0.0, 0.05, 0.05, 0.5],
        ],
    );
    boxes(
        it,
        shade(BLUE, 1.5),
        &[
            [0.95, 0.1, 0.0, 0.45, 0.05, 0.03],
            [-0.95, 0.1, 0.0, 0.45, 0.05, 0.03],
            [0.95, 0.75, 0.0, 0.45, 0.05, 0.03],
            [-0.95, 0.75, 0.0, 0.45, 0.05, 0.03],
        ],
    );
    boxes(
        it,
        WHITE,
        &[
            [0.78, 0.15, 0.0, 0.04, 0.6, 0.025],
            [-0.78, 0.15, 0.0, 0.04, 0.6, 0.025],
            [0.95, 0.15, 0.0, 0.04, 0.6, 0.025],
            [-0.95, 0.15, 0.0, 0.04, 0.6, 0.025],
            [1.12, 0.15, 0.0, 0.04, 0.6, 0.025],
            [-1.12, 0.15, 0.0, 0.04, 0.6, 0.025],
        ],
    );
    rods(
        it,
        0.018,
        RED,
        &[
            [0.0, 0.45, 0.0, 0.22, 0.45, 0.0],
            [-0.0, 0.45, 0.0, -0.22, 0.45, 0.0],
            [0.44, 0.45, 0.0, 0.68, 0.45, 0.0],
            [-0.44, 0.45, 0.0, -0.68, 0.45, 0.0],
        ],
    );
    rods(
        it,
        0.018,
        WHITE,
        &[
            [0.22, 0.45, 0.0, 0.44, 0.45, 0.0],
            [-0.22, 0.45, 0.0, -0.44, 0.45, 0.0],
        ],
    );
    rods(it, 0.018, YELLOW, &[[-0.68, 0.22, 0.0, 0.68, 0.22, 0.0]]);
}

/// A long tunnel for dogs to run through.
pub(crate) fn dog_tunnel(it: &mut Solid, color: Color) {
    for step in 0..15_u8 {
        let place = |s: u8| {
            let t = f32::from(s) / 15.0;
            at(0.45 * (t * 3.2).sin() - 0.2, 0.32, -1.6 + t * 3.2)
        };
        let (from, to) = (place(step), place(step + 1));
        let tone = if step % 5 == 0 {
            YELLOW
        } else {
            shade(color, 0.9 + 0.2 * f32::from(step % 2))
        };
        it.turned(
            (from, to - from),
            &[
                (0.0, 0.26),
                (0.0, 0.3),
                (0.11, 0.315),
                ((to - from).length(), 0.3),
                ((to - from).length(), 0.26),
                (0.0, 0.26),
            ],
            12,
            tone,
        );
    }
    boxes(
        it,
        SAND,
        &[
            [0.34, 0.0, -0.9, 0.12, 0.12, 0.25],
            [-0.34, 0.0, -0.9, 0.12, 0.12, 0.25],
        ],
    );
    it.turned(
        (at(-0.2, 0.32, -1.602), at(-0.095, 0.0, -0.21)),
        &[(0.0, 0.255), (0.006, 0.255)],
        12,
        DARK,
    );
    it.turned(
        (
            at(0.45 * (3.2_f32).sin() - 0.2, 0.32, 1.602),
            at(-0.095, 0.0, 0.21),
        ),
        &[(0.0, 0.255), (0.006, 0.255)],
        12,
        DARK,
    );
    settle(it);
}

/// Two ramps leaning together for dogs.
pub(crate) fn dog_a_frame(it: &mut Solid, color: Color) {
    for side in [-1.0_f32, 1.0] {
        turned(
            it,
            at(0.0, 0.78, side * 0.72),
            (Vec3::X, side * 0.82),
            |it| {
                it.bevelled(
                    Vec3::ZERO,
                    at(0.92, 0.05, 2.1),
                    0.01,
                    if side < 0.0 { shade(BLUE, 1.5) } else { color },
                );
                for (_, z, _) in each(1, 6) {
                    boxes(it, WHITE, &[[0.0, 0.025, z * 0.3, 0.9, 0.012, 0.03]]);
                }
            },
        );
        boxes(
            it,
            WOOD,
            &[
                [0.4, 0.0, side * 0.5, 0.05, 0.9, 0.05],
                [-0.4, 0.0, side * 0.5, 0.05, 0.9, 0.05],
            ],
        );
    }
    settle(it);
}

/// A row of poles for dogs to weave through.
pub(crate) fn dog_weave_poles(it: &mut Solid, color: Color) {
    boxes(it, STEEL, &[[0.0, 0.0, 0.0, 0.06, 0.02, 3.4]]);
    for spot in 0..6_u8 {
        let z = (f32::from(spot) - 2.5) * 0.62;
        boxes(it, STEEL, &[[0.0, 0.0, z, 0.4, 0.02, 0.05]]);
        cans(it, color, &[[0.0, 0.02, z, 0.018, 1.0]]);
        cans(
            it,
            if spot % 2 == 0 { RED } else { shade(BLUE, 1.5) },
            &[[0.0, 0.35, z, 0.02, 0.15], [0.0, 0.7, z, 0.02, 0.15]],
        );
    }
}

/// A tyre in a frame for dogs to leap through.
pub(crate) fn dog_tyre_jump(it: &mut Solid, color: Color) {
    boxes(
        it,
        color,
        &[
            [0.7, 0.0, 0.0, 0.07, 1.5, 0.07],
            [-0.7, 0.0, 0.0, 0.07, 1.5, 0.07],
        ],
    );
    boxes(
        it,
        color,
        &[
            [0.7, 0.0, 0.0, 0.07, 0.07, 0.7],
            [-0.7, 0.0, 0.0, 0.07, 0.07, 0.7],
        ],
    );
    boxes(it, color, &[[0.0, 1.5, 0.0, 1.54, 0.07, 0.07]]);
    ring(it, at(0.0, 0.8, 0.0), Vec3::Z, 0.33, 0.07, YELLOW);
    rods(
        it,
        0.008,
        IRON,
        &[
            [0.0, 1.2, 0.0, 0.0, 1.5, 0.0],
            [-0.38, 0.8, 0.0, -0.68, 0.8, 0.0],
            [0.38, 0.8, 0.0, 0.68, 0.8, 0.0],
            [0.0, 0.4, 0.0, -0.66, 0.05, 0.0],
            [0.0, 0.4, 0.0, 0.66, 0.05, 0.0],
        ],
    );
}

/// A raised plank for dogs to walk along.
pub(crate) fn dog_walk_plank(it: &mut Solid, color: Color) {
    boxes(it, color, &[[0.0, 0.9, 0.0, 0.32, 0.05, 1.6]]);
    turned(it, at(0.0, 0.47, -1.5), (Vec3::X, -0.58), |it| {
        it.bevelled(Vec3::ZERO, at(0.32, 0.05, 1.66), 0.01, YELLOW);
        for (_, z, _) in each(1, 5) {
            boxes(it, WHITE, &[[0.0, 0.025, z * 0.28, 0.3, 0.012, 0.03]]);
        }
    });
    turned(it, at(0.0, 0.47, 1.5), (Vec3::X, 0.58), |it| {
        it.bevelled(Vec3::ZERO, at(0.32, 0.05, 1.66), 0.01, YELLOW);
        for (_, z, _) in each(1, 5) {
            boxes(it, WHITE, &[[0.0, 0.025, z * 0.28, 0.3, 0.012, 0.03]]);
        }
    });
    rods(
        it,
        0.025,
        IRON,
        &[
            [0.3, 0.0, 0.7, 0.1, 0.9, 0.7],
            [-0.3, 0.0, 0.7, -0.1, 0.9, 0.7],
            [0.3, 0.0, -0.7, 0.1, 0.9, -0.7],
            [-0.3, 0.0, -0.7, -0.1, 0.9, -0.7],
        ],
    );
    rods(
        it,
        0.02,
        IRON,
        &[
            [-0.24, 0.3, 0.7, 0.24, 0.3, 0.7],
            [-0.24, 0.3, -0.7, 0.24, 0.3, -0.7],
        ],
    );
    settle(it);
}

/// A plank that tips under a dog.
pub(crate) fn dog_seesaw(it: &mut Solid, color: Color) {
    rods(
        it,
        0.025,
        IRON,
        &[
            [0.25, 0.0, 0.3, 0.2, 0.5, 0.0],
            [-0.25, 0.0, 0.3, -0.2, 0.5, 0.0],
            [0.25, 0.0, -0.3, 0.2, 0.5, -0.0],
            [-0.25, 0.0, -0.3, -0.2, 0.5, -0.0],
        ],
    );
    rods(it, 0.03, STEEL, &[[-0.25, 0.5, 0.0, 0.25, 0.5, 0.0]]);
    turned(it, at(0.0, 0.53, 0.0), (Vec3::X, 0.28), |it| {
        it.bevelled(Vec3::ZERO, at(0.32, 0.045, 3.5), 0.01, shade(BLUE, 1.5));
        boxes(
            it,
            color,
            &[
                [0.0, 0.022, 1.3, 0.315, 0.006, 0.8],
                [0.0, 0.022, -1.3, 0.315, 0.006, 0.8],
            ],
        );
    });
    settle(it);
}

/// A tap with a bowl at the height of a dog.
pub(crate) fn dog_drinking_post(it: &mut Solid, color: Color) {
    cans(it, CONCRETE, &[[0.0, 0.0, 0.0, 0.5, 0.05]]);
    boxes(it, color, &[[0.0, 0.05, 0.1, 0.18, 0.95, 0.18]]);
    boxes(it, STEEL, &[[0.0, 1.0, 0.05, 0.34, 0.05, 0.34]]);
    upright(
        it,
        at(0.0, 1.02, -0.02),
        &[(0.0, 0.1), (0.05, 0.17), (0.06, 0.15), (0.035, 0.08)],
        14,
        STEEL,
    );
    it.pipe(
        &[
            at(0.0, 1.05, 0.14),
            at(0.0, 1.16, 0.12),
            at(0.0, 1.16, 0.04),
        ],
        0.012,
        6,
        STEEL,
    );
    upright(
        it,
        at(0.0, 0.05, -0.24),
        &[(0.0, 0.12), (0.1, 0.19), (0.12, 0.17), (0.05, 0.12)],
        16,
        STEEL,
    );
    cans(it, shade(BLUE, 3.5), &[[0.0, 0.11, -0.24, 0.145, 0.02]]);
    rods(it, 0.012, STEEL, &[[0.0, 0.3, 0.0, 0.0, 0.3, -0.14]]);
    cans(it, RED, &[[0.0, 0.42, 0.0, 0.025, 0.02]]);
    labels(it, WHITE, &[[0.0, 0.72, 0.008, 0.12, 0.12]]);
}
