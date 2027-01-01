//! Machines and furniture of clinics.

use super::bits::{
    BLUE, BRASS, DARK, GREEN, LINEN, PANE, RED, YELLOW, each, settle, turned, turns, two_sided,
    upright,
};
use super::fits::{boxes, cans, labels, orbs, rings, rods, wheels};
use super::{IRON, STEEL, WHITE, at};
use crate::glow::GLOW;
use crate::solid::{Color, Solid, shade};
use ow_math::Vec3;

/// A large scanner one is slid into.
pub(crate) fn body_scanner(it: &mut Solid, color: Color) {
    it.turned(
        (at(0.0, 1.15, 0.9), -Vec3::Z),
        &[
            (0.0, 0.36),
            (0.0, 0.98),
            (0.12, 1.08),
            (1.48, 1.08),
            (1.6, 0.98),
            (1.6, 0.42),
            (1.45, 0.36),
            (0.0, 0.36),
        ],
        24,
        color,
    );
    rings(
        it,
        Vec3::Z,
        (0.46, 0.03),
        shade(BLUE, 1.4),
        &[[0.0, 1.15, -0.71]],
    );
    boxes(it, shade(color, 0.9), &[[0.0, 0.0, 0.1, 1.5, 0.4, 1.3]]);
    boxes(it, shade(color, 0.85), &[[0.0, 0.0, -1.6, 0.5, 0.72, 1.5]]);
    boxes(it, color, &[[0.0, 0.72, -1.2, 0.56, 0.07, 2.9]]);
    boxes(it, LINEN, &[[0.0, 0.79, -1.4, 0.5, 0.05, 2.0]]);
    boxes(it, shade(BLUE, 1.3), &[[0.0, 0.84, -2.2, 0.4, 0.08, 0.3]]);
    boxes(it, DARK, &[[0.78, 1.1, -0.7, 0.16, 0.26, 0.04]]);
    labels(it, shade(GREEN, 1.8), &[[0.78, 1.25, -0.725, 0.1, 0.06]]);
    labels(it, RED, &[[0.78, 1.15, -0.725, 0.06, 0.04]]);
    settle(it);
}

/// A curved arm that looks through a body.
pub(crate) fn x_ray_arm(it: &mut Solid, color: Color) {
    boxes(it, color, &[[0.0, 0.1, 0.55, 0.55, 0.9, 0.5]]);
    boxes(it, DARK, &[[0.0, 1.0, 0.5, 0.5, 0.1, 0.4]]);
    wheels(
        it,
        (0.07, 0.05),
        STEEL,
        &[
            [0.3, 0.07, 0.5],
            [-0.3, 0.07, 0.5],
            [0.3, 0.07, -0.5],
            [-0.3, 0.07, -0.5],
        ],
    );
    boxes(
        it,
        IRON,
        &[
            [0.0, 0.07, 0.2, 0.1, 0.08, 1.0],
            [0.0, 0.07, -0.2, 0.8, 0.06, 0.08],
        ],
    );
    wheels(
        it,
        (0.05, 0.04),
        STEEL,
        &[[0.38, 0.05, -0.2], [-0.38, 0.05, -0.2]],
    );
    boxes(it, STEEL, &[[0.0, 0.75, 0.3, 0.14, 0.16, 0.6]]);
    for step in 0..11_u8 {
        let (from, to) = (0.35 + f32::from(step) * 0.25, 0.6 + f32::from(step) * 0.25);
        let place = |angle: f32| at(0.0, 1.15 - angle.cos() * 0.72, -0.5 + angle.sin() * 0.72);
        it.bar(place(from), place(to), 0.055, 8, color);
    }
    cans(it, color, &[[0.0, 0.28, -0.5, 0.15, 0.28]]);
    cans(it, STEEL, &[[0.0, 0.56, -0.5, 0.12, 0.03]]);
    cans(it, color, &[[0.0, 1.62, -0.5, 0.2, 0.26]]);
    boxes(
        it,
        DARK,
        &[
            [-0.2, 1.1, 0.32, 0.36, 0.26, 0.04],
            [0.2, 1.1, 0.32, 0.36, 0.26, 0.04],
        ],
    );
    labels(
        it,
        shade(WHITE, 0.6),
        &[[-0.2, 1.24, 0.298, 0.3, 0.2], [0.2, 1.24, 0.298, 0.3, 0.2]],
    );
    settle(it);
}

/// A table for operations.
pub(crate) fn operating_table(it: &mut Solid, color: Color) {
    boxes(it, STEEL, &[[0.0, 0.0, 0.1, 0.5, 0.1, 1.0]]);
    boxes(it, shade(STEEL, 0.8), &[[0.0, 0.1, 0.1, 0.3, 0.6, 0.4]]);
    boxes(it, IRON, &[[0.0, 0.7, 0.0, 0.52, 0.07, 1.9]]);
    boxes(
        it,
        color,
        &[
            [0.0, 0.77, -0.72, 0.4, 0.09, 0.34],
            [0.0, 0.77, -0.1, 0.52, 0.09, 0.84],
            [0.0, 0.77, 0.64, 0.5, 0.09, 0.6],
        ],
    );
    boxes(
        it,
        STEEL,
        &[
            [0.5, 0.74, -0.35, 0.5, 0.03, 0.12],
            [-0.5, 0.74, -0.35, 0.5, 0.03, 0.12],
        ],
    );
    boxes(
        it,
        color,
        &[
            [0.52, 0.77, -0.35, 0.5, 0.05, 0.14],
            [-0.52, 0.77, -0.35, 0.5, 0.05, 0.14],
        ],
    );
    rods(
        it,
        0.014,
        STEEL,
        &[
            [0.29, 0.74, -0.5, 0.29, 0.74, 0.9],
            [-0.29, 0.74, -0.5, -0.29, 0.74, 0.9],
        ],
    );
    rods(
        it,
        0.016,
        STEEL,
        &[
            [0.3, 0.74, -0.9, 0.3, 1.45, -0.9],
            [-0.3, 1.45, -0.9, 0.3, 1.45, -0.9],
            [-0.3, 0.74, -0.9, -0.3, 1.45, -0.9],
        ],
    );
    two_sided(
        it,
        &[
            at(-0.3, 1.45, -0.89),
            at(0.3, 1.45, -0.89),
            at(0.34, 0.95, -0.8),
            at(-0.34, 0.95, -0.8),
        ],
        shade(BLUE, 1.4),
    );
    settle(it);
}

/// A round lamp over an operation.
pub(crate) fn operating_lamp(it: &mut Solid, color: Color) {
    cans(it, color, &[[0.0, 0.0, 0.5, 0.3, 0.08]]);
    cans(it, STEEL, &[[0.0, 0.08, 0.5, 0.035, 2.1]]);
    rods(
        it,
        0.03,
        color,
        &[
            [0.0, 2.15, 0.5, 0.0, 2.28, -0.15],
            [0.0, 2.28, -0.15, 0.0, 2.0, -0.35],
        ],
    );
    turned(it, at(0.0, 1.95, -0.4), (Vec3::X, 0.25), |it| {
        it.turned(
            (at(0.0, 0.09, 0.0), -Vec3::Y),
            &[(0.0, 0.14), (0.05, 0.36), (0.1, 0.38), (0.12, 0.35)],
            20,
            color,
        );
        for (sin, cos, _) in turns(7) {
            cans(it, GLOW, &[[sin * 0.24, -0.04, cos * 0.24, 0.075, 0.02]]);
        }
        cans(it, GLOW, &[[0.0, -0.04, 0.0, 0.08, 0.02]]);
        cans(it, STEEL, &[[0.0, -0.2, 0.0, 0.02, 0.16]]);
    });
    settle(it);
}

/// A glass bed for a very small baby.
pub(crate) fn incubator(it: &mut Solid, color: Color) {
    boxes(
        it,
        color,
        &[
            [0.0, 0.12, 0.05, 0.5, 0.6, 0.4],
            [0.0, 0.72, 0.0, 1.0, 0.16, 0.6],
        ],
    );
    boxes(it, IRON, &[[0.0, 0.07, 0.0, 0.8, 0.05, 0.5]]);
    wheels(
        it,
        (0.06, 0.05),
        STEEL,
        &[
            [0.36, 0.06, 0.2],
            [-0.36, 0.06, 0.2],
            [0.36, 0.06, -0.2],
            [-0.36, 0.06, -0.2],
        ],
    );
    boxes(it, LINEN, &[[0.0, 0.88, 0.0, 0.8, 0.05, 0.44]]);
    orbs(
        it,
        [0.45, 0.22, 0.14, 1.0],
        &[[-0.22, 0.98, 0.0, 0.1, 0.1, 0.1]],
    );
    orbs(it, shade(BLUE, 1.8), &[[0.0, 0.97, 0.0, 0.34, 0.1, 0.16]]);
    boxes(
        it,
        color,
        &[
            [0.47, 0.88, 0.27, 0.03, 0.42, 0.03],
            [-0.47, 0.88, 0.27, 0.03, 0.42, 0.03],
            [0.47, 0.88, -0.27, 0.03, 0.42, 0.03],
            [-0.47, 0.88, -0.27, 0.03, 0.42, 0.03],
        ],
    );
    boxes(it, color, &[[0.0, 1.3, 0.0, 0.98, 0.04, 0.58]]);
    boxes(it, PANE, &[[0.0, 0.88, 0.28, 0.92, 0.42, 0.01]]);
    rings(
        it,
        Vec3::Z,
        (0.085, 0.014),
        WHITE,
        &[[-0.22, 1.08, -0.28], [0.22, 1.08, -0.28]],
    );
    boxes(it, DARK, &[[0.3, 1.34, 0.1, 0.26, 0.18, 0.1]]);
    labels(it, shade(GREEN, 2.0), &[[0.3, 1.43, 0.045, 0.2, 0.1]]);
    rods(
        it,
        0.014,
        STEEL,
        &[
            [-0.4, 1.34, 0.2, -0.4, 1.75, 0.2],
            [-0.48, 1.74, 0.2, -0.32, 1.74, 0.2],
        ],
    );
    boxes(it, PANE, &[[-0.34, 1.52, 0.2, 0.1, 0.18, 0.03]]);
    settle(it);
}

/// A curtain round a hospital bed.
pub(crate) fn bed_curtain(it: &mut Solid, color: Color) {
    boxes(
        it,
        STEEL,
        &[
            [1.1, 0.0, 0.6, 0.04, 2.1, 0.04],
            [-1.1, 0.0, 0.6, 0.04, 2.1, 0.04],
            [1.1, 0.0, -0.6, 0.04, 2.1, 0.04],
            [-1.1, 0.0, -0.6, 0.04, 2.1, 0.04],
        ],
    );
    rods(
        it,
        0.018,
        STEEL,
        &[
            [-1.1, 2.1, 0.6, 1.1, 2.1, 0.6],
            [-1.1, 2.1, -0.6, 1.1, 2.1, -0.6],
        ],
    );
    rods(
        it,
        0.018,
        STEEL,
        &[
            [1.1, 2.1, -0.6, 1.1, 2.1, 0.6],
            [-1.1, 2.1, -0.6, -1.1, 2.1, 0.6],
        ],
    );
    for step in 0..22_u8 {
        let x = -1.05 + f32::from(step) * 0.075;
        let (near, far) = (
            if step % 2 == 0 { -0.56 } else { -0.64 },
            if step % 2 == 0 { -0.64 } else { -0.56 },
        );
        two_sided(
            it,
            &[
                at(x, 0.3, near),
                at(x + 0.075, 0.3, far),
                at(x + 0.075, 1.75, far),
                at(x, 1.75, near),
            ],
            shade(color, 0.85 + 0.3 * f32::from(step % 2)),
        );
        two_sided(
            it,
            &[
                at(x, 1.75, near),
                at(x + 0.075, 1.75, far),
                at(x + 0.075, 2.08, far),
                at(x, 2.08, near),
            ],
            LINEN,
        );
    }
    for step in 0..15_u8 {
        let z = -0.55 + f32::from(step) * 0.075;
        let (near, far) = (
            if step % 2 == 0 { 1.06 } else { 1.14 },
            if step % 2 == 0 { 1.14 } else { 1.06 },
        );
        two_sided(
            it,
            &[
                at(near, 0.3, z),
                at(far, 0.3, z + 0.075),
                at(far, 1.75, z + 0.075),
                at(near, 1.75, z),
            ],
            shade(color, 0.85 + 0.3 * f32::from(step % 2)),
        );
        two_sided(
            it,
            &[
                at(near, 1.75, z),
                at(far, 1.75, z + 0.075),
                at(far, 2.08, z + 0.075),
                at(near, 2.08, z),
            ],
            LINEN,
        );
    }
    settle(it);
}

/// A screen that shows a heart beat.
pub(crate) fn heart_monitor(it: &mut Solid, color: Color) {
    for (sin, cos, _) in turns(5) {
        rods(
            it,
            0.018,
            IRON,
            &[[0.0, 0.1, 0.0, sin * 0.3, 0.06, cos * 0.3]],
        );
        cans(it, DARK, &[[sin * 0.3, 0.0, cos * 0.3, 0.03, 0.05]]);
    }
    cans(it, STEEL, &[[0.0, 0.1, 0.0, 0.022, 1.1]]);
    boxes(
        it,
        STEEL,
        &[
            [0.0, 0.7, -0.05, 0.34, 0.02, 0.24],
            [0.0, 0.72, -0.16, 0.34, 0.05, 0.01],
        ],
    );
    boxes(it, color, &[[0.0, 1.18, 0.0, 0.42, 0.34, 0.14]]);
    boxes(it, DARK, &[[0.0, 1.22, -0.072, 0.36, 0.26, 0.01]]);
    for (x, high) in [(-0.13_f32, 0.0_f32), (-0.03, 0.0), (0.07, 0.0)] {
        rods(
            it,
            0.005,
            shade(GREEN, 2.5),
            &[
                [x, 1.4, -0.08, x + 0.03, 1.4, -0.08],
                [x + 0.03, 1.4, -0.08, x + 0.045, 1.46 + high, -0.08],
                [x + 0.045, 1.46 + high, -0.08, x + 0.06, 1.37, -0.08],
                [x + 0.06, 1.37, -0.08, x + 0.1, 1.4, -0.08],
            ],
        );
    }
    labels(it, YELLOW, &[[-0.07, 1.32, -0.079, 0.2, 0.01]]);
    labels(it, shade(BLUE, 3.0), &[[-0.05, 1.27, -0.079, 0.24, 0.01]]);
    labels(it, RED, &[[0.12, 1.32, -0.079, 0.05, 0.05]]);
    it.pipe(
        &[
            at(0.2, 1.25, 0.0),
            at(0.34, 1.1, -0.05),
            at(0.33, 0.85, -0.1),
            at(0.15, 0.78, -0.1),
        ],
        0.008,
        6,
        DARK,
    );
    settle(it);
}

/// A machine that shows babies on a screen.
pub(crate) fn ultrasound_machine(it: &mut Solid, color: Color) {
    boxes(it, color, &[[0.0, 0.1, 0.1, 0.44, 0.6, 0.5]]);
    wheels(
        it,
        (0.07, 0.05),
        STEEL,
        &[
            [0.2, 0.07, 0.25],
            [-0.2, 0.07, 0.25],
            [0.2, 0.07, -0.25],
            [-0.2, 0.07, -0.25],
        ],
    );
    turned(it, at(0.0, 0.86, -0.12), (Vec3::X, -0.2), |it| {
        it.bevelled(Vec3::ZERO, at(0.5, 0.1, 0.46), 0.03, color);
        for (x, z, number) in each(8, 3) {
            boxes(
                it,
                if number % 5 == 0 {
                    RED
                } else {
                    shade(WHITE, 0.6)
                },
                &[[x * 0.05, 0.05, z * 0.07 + 0.08, 0.035, 0.015, 0.045]],
            );
        }
        orbs(
            it,
            shade(BLUE, 1.5),
            &[[0.0, 0.055, -0.14, 0.08, 0.05, 0.08]],
        );
    });
    rods(it, 0.03, STEEL, &[[0.0, 0.8, 0.2, 0.0, 1.15, 0.2]]);
    boxes(it, DARK, &[[0.0, 1.12, 0.12, 0.46, 0.36, 0.05]]);
    labels(it, [0.02, 0.03, 0.05, 1.0], &[[0.0, 1.3, 0.09, 0.42, 0.31]]);
    two_sided(
        it,
        &[
            at(0.0, 1.43, 0.086),
            at(0.14, 1.2, 0.086),
            at(0.0, 1.16, 0.086),
            at(-0.14, 1.2, 0.086),
        ],
        shade(WHITE, 0.45),
    );
    orbs(
        it,
        shade(WHITE, 0.8),
        &[
            [0.01, 1.25, 0.086, 0.1, 0.06, 0.01],
            [-0.04, 1.29, 0.086, 0.05, 0.05, 0.01],
        ],
    );
    for x in [-0.28_f32, 0.28] {
        boxes(it, shade(color, 0.8), &[[x, 0.74, 0.05, 0.07, 0.05, 0.2]]);
        boxes(it, WHITE, &[[x, 0.79, 0.05, 0.04, 0.13, 0.06]]);
        it.pipe(
            &[
                at(x, 0.9, 0.05),
                at(x * 1.3, 0.7, 0.1),
                at(x * 1.2, 0.4, 0.15),
                at(x * 0.7, 0.3, 0.2),
            ],
            0.009,
            6,
            DARK,
        );
    }
    settle(it);
}

/// Oxygen bottles on a cart.
pub(crate) fn oxygen_bottles(it: &mut Solid, color: Color) {
    wheels(
        it,
        (0.12, 0.05),
        STEEL,
        &[[0.26, 0.12, 0.14], [-0.26, 0.12, 0.14]],
    );
    boxes(
        it,
        IRON,
        &[
            [0.0, 0.05, 0.0, 0.5, 0.04, 0.3],
            [0.0, 0.7, 0.13, 0.5, 0.05, 0.03],
        ],
    );
    rods(
        it,
        0.016,
        IRON,
        &[
            [0.22, 0.05, 0.15, 0.22, 1.2, 0.2],
            [-0.22, 0.05, 0.15, -0.22, 1.2, 0.2],
        ],
    );
    rods(it, 0.016, IRON, &[[-0.22, 1.2, 0.2, 0.22, 1.2, 0.2]]);
    for x in [-0.12_f32, 0.12] {
        upright(
            it,
            at(x, 0.09, 0.0),
            &[
                (0.0, 0.1),
                (0.02, 0.11),
                (0.85, 0.11),
                (0.97, 0.05),
                (1.0, 0.03),
            ],
            16,
            color,
        );
        upright(
            it,
            at(x, 0.8, 0.0),
            &[(0.0, 0.112), (0.08, 0.112)],
            16,
            WHITE,
        );
        cans(it, BRASS, &[[x, 1.09, 0.0, 0.02, 0.08]]);
        it.turned(
            (at(x, 1.14, -0.02), -Vec3::Z),
            &[(0.0, 0.035), (0.03, 0.035)],
            12,
            WHITE,
        );
        cans(it, STEEL, &[[x, 1.17, 0.0, 0.035, 0.015]]);
    }
    it.pipe(
        &[
            at(0.12, 1.1, -0.05),
            at(0.25, 0.95, -0.12),
            at(0.2, 0.6, -0.15),
            at(0.0, 0.55, -0.14),
        ],
        0.01,
        6,
        shade(GREEN, 2.0),
    );
    two_sided(
        it,
        &[
            at(-0.05, 0.58, -0.14),
            at(0.05, 0.58, -0.14),
            at(0.03, 0.48, -0.16),
            at(-0.03, 0.48, -0.16),
        ],
        PANE,
    );
    settle(it);
}
