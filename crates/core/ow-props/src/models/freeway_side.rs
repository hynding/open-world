//! What stands beside large roads.

use super::bits::{BLUE, DARK, ORANGE, YELLOW, each, settle, turned, two_sided};
use super::fits::{boxes, cans, labels, rods, wheels};
use super::parts::{WARNING, arrow, words};
use super::{IRON, STEEL, WHITE, WOOD, at};
use crate::glow::GLOW;
use crate::solid::{Color, Solid, shade};
use ow_math::Vec3;
use std::f32::consts::PI;

/// A yellow phone by the freeway.
pub(crate) fn freeway_call_box(it: &mut Solid, color: Color) {
    rods(it, 0.05, STEEL, &[[0.0, 0.0, 0.05, 0.0, 2.9, 0.05]]);
    boxes(it, color, &[[0.0, 1.15, 0.0, 0.34, 0.5, 0.24]]);
    boxes(it, shade(color, 0.8), &[[0.0, 1.65, 0.0, 0.38, 0.05, 0.28]]);
    boxes(it, DARK, &[[0.0, 1.24, -0.125, 0.2, 0.3, 0.01]]);
    boxes(it, BLUE, &[[0.0, 2.3, 0.02, 0.5, 0.5, 0.03]]);
    words(it, at(0.0, 2.55, -0.002), 0.13, "CALL", WHITE);
    boxes(it, DARK, &[[0.0, 2.92, 0.05, 0.5, 0.03, 0.36]]);
    settle(it);
}

/// Barrels that soften a crash.
pub(crate) fn crash_barrels(it: &mut Solid, color: Color) {
    for (x, z) in [
        (-0.5, 0.0),
        (0.5, 0.0),
        (-0.5, 1.05),
        (0.5, 1.05),
        (0.0, -1.0),
        (0.0, -2.0),
    ] {
        cans(it, color, &[[x, 0.0, z, 0.45, 0.95]]);
        cans(it, DARK, &[[x, 0.95, z, 0.43, 0.06]]);
        boxes(
            it,
            shade(color, 0.7),
            &[
                [x - 0.02, 0.3, z - 0.452, 0.3, 0.06, 0.01],
                [x - 0.02, 0.62, z - 0.452, 0.3, 0.06, 0.01],
            ],
        );
    }
    two_sided(
        it,
        &[
            at(-0.3, 0.2, -2.46),
            at(-0.3, 0.8, -2.46),
            at(0.3, 0.8, -2.46),
            at(0.3, 0.2, -2.46),
        ],
        DARK,
    );
    two_sided(
        it,
        &[
            at(-0.3, 0.2, -2.465),
            at(-0.3, 0.4, -2.465),
            at(0.1, 0.8, -2.465),
            at(0.3, 0.8, -2.465),
        ],
        WARNING,
    );
    settle(it);
}

/// A board with messages for drivers.
pub(crate) fn message_board(it: &mut Solid, color: Color) {
    boxes(it, ORANGE, &[[0.0, 0.4, 0.1, 1.5, 0.3, 1.0]]);
    wheels(
        it,
        (0.28, 0.18),
        STEEL,
        &[[0.85, 0.28, 0.15], [-0.85, 0.28, 0.15]],
    );
    rods(
        it,
        0.04,
        ORANGE,
        &[
            [0.0, 0.5, -0.4, 0.0, 0.5, -1.4],
            [0.0, 0.0, -1.3, 0.0, 0.55, -1.3],
        ],
    );
    boxes(
        it,
        ORANGE,
        &[
            [0.0, 0.7, 0.1, 0.16, 1.1, 0.16],
            [-0.5, 0.7, 0.1, 0.5, 0.35, 0.5],
        ],
    );
    boxes(it, color, &[[0.0, 1.75, 0.1, 2.5, 1.3, 0.16]]);
    boxes(
        it,
        ORANGE,
        &[
            [0.0, 1.69, 0.1, 2.6, 0.06, 0.2],
            [0.0, 3.05, 0.1, 2.6, 0.06, 0.2],
        ],
    );
    words(it, at(0.0, 2.68, 0.016), 0.34, "SLOW", GLOW);
    words(it, at(0.0, 2.15, 0.016), 0.34, "AHEAD", GLOW);
    turned(it, at(0.0, 3.25, 0.15), (Vec3::X, 0.3), |it| {
        it.block(Vec3::ZERO, at(1.6, 0.03, 0.6), BLUE)
    });
    rods(it, 0.03, IRON, &[[0.0, 3.1, 0.1, 0.0, 3.25, 0.15]]);
    settle(it);
}

/// The end of a guard rail.
pub(crate) fn guard_rail_end(it: &mut Solid, color: Color) {
    for x in [-1.6_f32, -0.5, 0.6] {
        boxes(it, shade(WOOD, 0.7), &[[x, 0.0, 0.1, 0.15, 0.75, 0.15]]);
    }
    let fold = |x: f32, out: f32| {
        [
            at(x, 0.48, out),
            at(x, 0.55, out - 0.07),
            at(x, 0.63, out),
            at(x, 0.71, out - 0.07),
            at(x, 0.78, out),
        ]
    };
    let (one, other) = (fold(-2.0, 0.0), fold(1.5, 0.0));
    for step in 0..4 {
        two_sided(
            it,
            &[one[step], one[step + 1], other[step + 1], other[step]],
            if step % 2 == 0 {
                color
            } else {
                shade(color, 0.85)
            },
        );
    }
    boxes(it, YELLOW, &[[1.55, 0.42, -0.03, 0.05, 0.5, 0.5]]);
    for step in 0..3_u8 {
        let up = 0.44 + f32::from(step) * 0.15;
        two_sided(
            it,
            &[
                at(1.58, up, -0.27),
                at(1.58, up + 0.08, -0.27),
                at(1.58, up + 0.14, 0.2),
                at(1.58, up + 0.06, 0.2),
            ],
            DARK,
        );
    }
    settle(it);
}

/// Posts with reflectors.
pub(crate) fn reflector_posts(it: &mut Solid, color: Color) {
    for x in [-1.5_f32, -0.5, 0.5, 1.5] {
        boxes(it, color, &[[x, 0.0, 0.0, 0.09, 1.05, 0.04]]);
        boxes(it, IRON, &[[x, 0.0, 0.0, 0.16, 0.03, 0.16]]);
        labels(it, ORANGE, &[[x, 0.92, -0.023, 0.07, 0.14]]);
        labels(it, DARK, &[[x, 0.76, -0.023, 0.09, 0.08]]);
    }
}

/// A post with a mile number.
pub(crate) fn mile_post(it: &mut Solid, color: Color) {
    boxes(it, STEEL, &[[0.0, 0.0, 0.03, 0.06, 1.8, 0.03]]);
    boxes(it, color, &[[0.0, 1.05, 0.0, 0.2, 0.8, 0.012]]);
    words(it, at(0.0, 1.68, -0.008), 0.17, "4", WHITE);
    words(it, at(0.0, 1.46, -0.008), 0.17, "2", WHITE);
    words(it, at(0.0, 1.2, -0.008), 0.08, "MI", WHITE);
}

/// Strips of a burst tyre.
pub(crate) fn shredded_tyre(it: &mut Solid, color: Color) {
    for (number, (x, z, long, turn)) in [
        (-0.5, 0.1, 0.9, 0.3_f32),
        (0.35, -0.2, 0.7, -0.8),
        (0.1, 0.45, 0.4, 1.6),
        (0.75, 0.3, 0.3, 0.5),
        (-0.2, -0.4, 0.25, 2.0),
    ]
    .into_iter()
    .enumerate()
    {
        turned(it, at(x, 0.0, z), (Vec3::Y, turn), |it| {
            let path: Vec<Vec3> = (0..6_u8)
                .map(|step| {
                    let share = f32::from(step) / 5.0;
                    at((share - 0.5) * long, 0.015 + 0.12 * (share * PI).sin(), 0.0)
                })
                .collect();
            for pair in path.windows(2) {
                let [a, b] = pair else { continue };
                let aside = at(0.0, 0.0, 0.09);
                two_sided(
                    it,
                    &[*a - aside, *b - aside, *b + aside, *a + aside],
                    shade(color, 1.0 + 0.3 * number as f32),
                );
                it.bar(*a, *b, 0.012, 5, STEEL);
            }
        });
    }
    settle(it);
}

/// A freeway exit sign.
pub(crate) fn exit_gore_sign(it: &mut Solid, color: Color) {
    boxes(
        it,
        STEEL,
        &[
            [0.5, 0.0, 0.05, 0.1, 2.4, 0.08],
            [-0.5, 0.0, 0.05, 0.1, 2.4, 0.08],
        ],
    );
    boxes(it, WHITE, &[[0.0, 1.1, 0.0, 1.64, 1.3, 0.02]]);
    boxes(it, color, &[[0.0, 1.14, -0.008, 1.56, 1.22, 0.02]]);
    words(it, at(0.0, 2.03, -0.022), 0.36, "EXIT", WHITE);
    arrow(
        it,
        at(0.0, 1.5, -0.022),
        &[(-0.2, -0.16), (0.14, 0.12)],
        0.11,
        WHITE,
    );
    settle(it);
}

/// A storm drain at the curb.
pub(crate) fn drain_grille_and_curb(it: &mut Solid, color: Color) {
    boxes(it, color, &[[0.0, 0.0, 0.25, 1.9, 0.2, 0.5]]);
    boxes(it, DARK, &[[0.0, 0.03, -0.003, 1.1, 0.12, 0.01]]);
    boxes(it, shade(color, 0.9), &[[0.0, 0.0, -0.25, 1.3, 0.02, 0.5]]);
    for (x, _, _) in each(12, 1) {
        boxes(it, IRON, &[[x * 0.085, 0.02, -0.25, 0.035, 0.015, 0.42]]);
    }
    boxes(it, IRON, &[[0.0, 0.2, 0.28, 0.6, 0.012, 0.36]]);
    it.turned(
        (at(0.7, 0.2, 0.25), Vec3::Y),
        &[(0.0, 0.09), (0.006, 0.09)],
        14,
        BLUE,
    );
    settle(it);
}
