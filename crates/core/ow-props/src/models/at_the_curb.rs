//! Old things put out at the curb.

use super::bits::{
    BLUE, BRASS, CREAM, CRUST, DARK, GREEN, LEAF, LINEN, PANE, RED, WALNUT, cushion, each, flask,
    settle, turned, turns, two_sided, upright,
};
use super::fits::{boxes, labels, orbs, packets, rings, rods};
use super::parts::{PINK, words};
use super::{STEEL, WHITE, at};
use crate::solid::{Color, Solid, shade};
use ow_math::Vec3;

/// An old sofa with a note.
pub(crate) fn curb_sofa(it: &mut Solid, color: Color) {
    boxes(it, shade(color, 0.8), &[[0.0, 0.06, 0.03, 1.9, 0.3, 0.85]]);
    boxes(
        it,
        color,
        &[
            [0.0, 0.3, 0.36, 1.9, 0.5, 0.22],
            [-0.86, 0.3, -0.02, 0.2, 0.3, 0.8],
            [0.86, 0.3, -0.02, 0.2, 0.3, 0.8],
        ],
    );
    turned(it, at(-0.38, 0.42, -0.06), (Vec3::Z, 0.06), |it| {
        cushion(it, Vec3::ZERO, at(0.74, 0.17, 0.66), shade(color, 1.25))
    });
    turned(it, at(0.4, 0.46, -0.1), (Vec3::Z, -0.16), |it| {
        cushion(it, Vec3::ZERO, at(0.74, 0.17, 0.66), shade(color, 1.15))
    });
    orbs(
        it,
        LINEN,
        &[
            [0.62, 0.36, -0.38, 0.2, 0.1, 0.12],
            [-0.5, 0.7, 0.28, 0.16, 0.1, 0.1],
        ],
    );
    boxes(
        it,
        WALNUT,
        &[
            [0.85, 0.0, 0.34, 0.07, 0.07, 0.07],
            [-0.85, 0.0, 0.34, 0.07, 0.07, 0.07],
            [0.85, 0.0, -0.34, 0.07, 0.07, 0.07],
            [-0.85, 0.0, -0.34, 0.07, 0.07, 0.07],
        ],
    );
    labels(it, WHITE, &[[0.0, 0.65, 0.245, 0.5, 0.24]]);
    words(it, at(0.0, 0.65, 0.24), 0.12, "FREE", RED);
}

/// A mattress against a wall.
pub(crate) fn old_mattress(it: &mut Solid, color: Color) {
    turned(it, at(0.0, 0.68, 0.06), (Vec3::X, -0.16), |it| {
        it.bevelled(Vec3::ZERO, at(1.9, 1.34, 0.2), 0.05, color);
        for (x, y, _) in each(8, 5) {
            orbs(
                it,
                shade(color, 0.72),
                &[[x * 0.22, y * 0.25, -0.1, 0.05, 0.05, 0.04]],
            );
        }
        orbs(
            it,
            shade(CRUST, 1.5),
            &[
                [-0.3, -0.2, -0.09, 0.5, 0.36, 0.06],
                [0.45, 0.2, -0.09, 0.3, 0.24, 0.06],
            ],
        );
        boxes(
            it,
            BLUE,
            &[
                [0.0, -0.61, -0.102, 1.8, 0.03, 0.006],
                [0.0, 0.58, -0.102, 1.8, 0.03, 0.006],
            ],
        );
    });
    settle(it);
}

/// An old heavy television.
pub(crate) fn old_television(it: &mut Solid, color: Color) {
    boxes(it, color, &[[0.0, 0.0, 0.0, 0.78, 0.62, 0.2]]);
    it.turned(
        (at(0.0, 0.31, 0.08), Vec3::Z),
        &[(0.0, 0.42), (0.3, 0.24), (0.34, 0.2)],
        4,
        shade(color, 1.4),
    );
    boxes(
        it,
        [0.12, 0.15, 0.14, 1.0],
        &[[-0.07, 0.09, -0.102, 0.56, 0.44, 0.01]],
    );
    labels(it, DARK, &[[0.31, 0.38, -0.103, 0.12, 0.26]]);
    it.bar(at(0.31, 0.45, -0.1), at(0.31, 0.45, -0.13), 0.03, 9, STEEL);
    it.bar(at(0.31, 0.34, -0.1), at(0.31, 0.34, -0.13), 0.03, 9, STEEL);
    rods(
        it,
        0.005,
        STEEL,
        &[
            [0.05, 0.6, 0.05, -0.25, 0.98, 0.1],
            [0.05, 0.6, 0.05, 0.36, 0.92, 0.1],
        ],
    );
    two_sided(
        it,
        &[
            at(-0.2, 0.4, -0.109),
            at(-0.05, 0.2, -0.109),
            at(0.1, 0.24, -0.109),
            at(0.0, 0.33, -0.109),
        ],
        PANE,
    );
    settle(it);
}

/// An old fridge without its door.
pub(crate) fn old_fridge(it: &mut Solid, color: Color) {
    boxes(
        it,
        color,
        &[
            [-0.33, 0.0, 0.0, 0.05, 1.6, 0.62],
            [0.33, 0.0, 0.0, 0.05, 1.6, 0.62],
            [0.0, 0.0, 0.29, 0.7, 1.6, 0.05],
            [0.0, 1.55, 0.0, 0.7, 0.05, 0.62],
            [0.0, 0.0, 0.0, 0.7, 0.14, 0.62],
            [0.0, 1.1, 0.0, 0.62, 0.04, 0.58],
        ],
    );
    boxes(
        it,
        shade(color, 0.75),
        &[[0.0, 0.15, 0.255, 0.6, 1.38, 0.02]],
    );
    rods(
        it,
        0.006,
        STEEL,
        &[
            [-0.3, 0.5, -0.2, 0.3, 0.5, -0.2],
            [-0.3, 0.5, 0.0, 0.3, 0.5, 0.0],
            [-0.3, 0.5, 0.2, 0.3, 0.5, 0.2],
            [-0.3, 0.8, -0.2, 0.3, 0.8, -0.2],
            [-0.3, 0.8, 0.1, 0.3, 0.8, 0.1],
        ],
    );
    turned(it, at(0.55, 0.52, -0.05), (Vec3::Z, 0.16), |it| {
        boxes(it, shade(color, 1.1), &[[0.0, -0.52, 0.0, 0.06, 1.04, 0.6]]);
        boxes(it, STEEL, &[[0.045, 0.1, -0.2, 0.03, 0.3, 0.03]]);
    });
    orbs(
        it,
        CRUST,
        &[
            [-0.1, 0.03, -0.34, 0.3, 0.05, 0.08],
            [0.36, 1.3, 0.0, 0.02, 0.3, 0.2],
        ],
    );
    settle(it);
}

/// A box of things to take.
pub(crate) fn free_stuff_box(it: &mut Solid, color: Color) {
    boxes(
        it,
        color,
        &[
            [0.0, 0.0, 0.0, 0.6, 0.02, 0.44],
            [0.0, 0.0, -0.21, 0.6, 0.34, 0.015],
            [0.0, 0.0, 0.21, 0.6, 0.34, 0.015],
            [-0.295, 0.0, 0.0, 0.015, 0.34, 0.44],
            [0.295, 0.0, 0.0, 0.015, 0.34, 0.44],
        ],
    );
    two_sided(
        it,
        &[
            at(-0.3, 0.33, -0.22),
            at(0.3, 0.33, -0.22),
            at(0.3, 0.31, -0.42),
            at(-0.3, 0.31, -0.42),
        ],
        shade(color, 1.1),
    );
    two_sided(
        it,
        &[
            at(-0.3, 0.34, 0.215),
            at(0.3, 0.34, 0.215),
            at(0.3, 0.5, 0.33),
            at(-0.3, 0.5, 0.33),
        ],
        shade(color, 1.1),
    );
    packets(it, (-0.27, 0.02), (0.05, 0.06), (0.3, 0.2), (6, 2));
    orbs(it, BLUE, &[[0.14, 0.34, 0.0, 0.24, 0.2, 0.22]]);
    rods(it, 0.02, BRASS, &[[0.1, 0.1, -0.1, 0.2, 0.55, -0.05]]);
    upright(
        it,
        at(0.2, 0.54, -0.05),
        &[(0.0, 0.1), (0.14, 0.06)],
        12,
        LINEN,
    );
    flask(it, at(-0.12, 0.05, -0.1), (0.05, 0.4), (GREEN, WHITE));
    labels(it, WHITE, &[[0.0, 0.13, -0.222, 0.4, 0.17]]);
    words(it, at(0.0, 0.13, -0.228), 0.1, "FREE", RED);
    settle(it);
}

/// A chair with a broken leg.
pub(crate) fn broken_chair(it: &mut Solid, color: Color) {
    turned(it, at(0.0, 0.0, 0.0), (Vec3::Z, 0.2), |it| {
        boxes(
            it,
            color,
            &[
                [0.0, 0.42, 0.0, 0.44, 0.04, 0.44],
                [0.0, 0.8, 0.2, 0.44, 0.1, 0.03],
                [0.0, 0.62, 0.2, 0.44, 0.06, 0.03],
            ],
        );
        boxes(
            it,
            color,
            &[
                [-0.19, 0.0, -0.19, 0.04, 0.44, 0.04],
                [-0.19, 0.0, 0.2, 0.04, 0.95, 0.04],
                [0.19, 0.0, 0.2, 0.04, 0.95, 0.04],
                [0.19, 0.2, -0.19, 0.04, 0.24, 0.04],
            ],
        );
    });
    turned(it, at(0.42, 0.02, -0.25), (Vec3::Y, 0.7), |it| {
        it.block(Vec3::ZERO, at(0.26, 0.04, 0.04), color)
    });
    settle(it);
}

/// A rolled old carpet.
pub(crate) fn rolled_carpet(it: &mut Solid, color: Color) {
    it.turned(
        (at(-1.1, 0.17, 0.0), Vec3::X),
        &[(0.0, 0.17), (2.2, 0.17)],
        18,
        color,
    );
    it.turned(
        (at(-1.103, 0.17, 0.0), Vec3::X),
        &[(0.0, 0.14), (2.206, 0.14)],
        16,
        LINEN,
    );
    it.turned(
        (at(-1.106, 0.17, 0.0), Vec3::X),
        &[(0.0, 0.1), (2.212, 0.1)],
        16,
        shade(color, 0.7),
    );
    it.turned(
        (at(-1.109, 0.17, 0.0), Vec3::X),
        &[(0.0, 0.06), (2.218, 0.06)],
        14,
        LINEN,
    );
    it.turned(
        (at(-1.112, 0.17, 0.0), Vec3::X),
        &[(0.0, 0.03), (2.224, 0.03)],
        10,
        DARK,
    );
    rings(
        it,
        Vec3::X,
        (0.172, 0.01),
        CREAM,
        &[[-0.6, 0.17, 0.0], [0.6, 0.17, 0.0]],
    );
    boxes(it, color, &[[0.0, 0.0, -0.18, 2.2, 0.02, 0.22]]);
    settle(it);
}

/// Boxes for moving house.
pub(crate) fn moving_boxes(it: &mut Solid, color: Color) {
    for (x, y, z, w, h, d, turn) in [
        (-0.4, 0.0, 0.0, 0.6, 0.45, 0.5, 0.05_f32),
        (0.3, 0.0, 0.05, 0.62, 0.5, 0.5, -0.08),
        (-0.35, 0.45, 0.0, 0.5, 0.36, 0.42, -0.15),
        (0.28, 0.5, 0.02, 0.48, 0.34, 0.4, 0.2),
        (-0.3, 0.81, 0.0, 0.4, 0.28, 0.34, 0.1),
    ] {
        turned(it, at(x, y, z), (Vec3::Y, turn), |it| {
            boxes(it, shade(color, 1.02), &[[0.0, 0.0, 0.0, w, h, d]]);
            boxes(
                it,
                CREAM,
                &[
                    [0.0, h - 0.002, 0.0, 0.05, 0.004, d],
                    [0.0, h - 0.12, -d * 0.5, 0.05, 0.12, 0.004],
                ],
            );
            labels(
                it,
                DARK,
                &[
                    [w * 0.25, h * 0.4, -d * 0.5 - 0.002, 0.1, 0.012],
                    [w * 0.25, h * 0.3, -d * 0.5 - 0.002, 0.1, 0.012],
                ],
            );
            labels(
                it,
                RED,
                &[[-w * 0.25, h * 0.45, -d * 0.5 - 0.002, 0.1, 0.07]],
            );
        });
    }
    settle(it);
}

/// An old toilet left outside.
pub(crate) fn old_toilet(it: &mut Solid, color: Color) {
    upright(
        it,
        at(0.0, 0.0, -0.1),
        &[
            (0.0, 0.13),
            (0.05, 0.12),
            (0.2, 0.1),
            (0.32, 0.17),
            (0.4, 0.2),
            (0.42, 0.2),
            (0.42, 0.15),
            (0.3, 0.1),
        ],
        14,
        color,
    );
    boxes(it, color, &[[0.0, 0.36, 0.2, 0.44, 0.36, 0.18]]);
    boxes(it, shade(color, 0.9), &[[0.0, 0.72, 0.2, 0.47, 0.03, 0.21]]);
    orbs(
        it,
        LEAF,
        &[
            [0.0, 0.52, -0.1, 0.34, 0.3, 0.34],
            [0.06, 0.68, -0.12, 0.2, 0.2, 0.2],
        ],
    );
    for (sin, cos, number) in turns(7) {
        orbs(
            it,
            PINK,
            &[[
                sin * 0.14,
                0.62 + 0.01 * f32::from(number),
                cos * 0.14 - 0.1,
                0.07,
                0.06,
                0.07,
            ]],
        );
    }
    settle(it);
}
