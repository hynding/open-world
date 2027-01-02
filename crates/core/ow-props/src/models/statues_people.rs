//! People in bronze and stone.

use super::bits::{
    BRASS, CONCRETE, Cast, DARK, board_outline, cube, drum, fan, orb, plinth, rod, settle, slab,
    thick_leaf, turned, upright,
};
use super::{IRON, WHITE, at};
use crate::solid::{Color, Solid, shade};
use ow_math::Vec3;
use std::f32::consts::FRAC_PI_2;

/// A statue of a surfer.
pub(crate) fn surfer_statue(it: &mut Solid, color: Color) {
    plinth(it, (1.3, 0.7, 1.0), CONCRETE);
    turned(it, at(0.0, 1.05, 0.0), (Vec3::Z, 0.18), |it| {
        turned(it, Vec3::ZERO, (Vec3::Y, FRAC_PI_2), |it| {
            fan(
                it,
                Vec3::ZERO,
                &board_outline(2.3, 0.5),
                0.07,
                shade(color, 1.25),
            )
        });
        it.turned(
            (at(0.95, -0.02, 0.0), -Vec3::Y),
            &[(0.0, 0.07), (0.16, 0.015)],
            6,
            color,
        );
    });
    it.turned(
        (at(0.1, 0.68, 0.0), at(0.0, 1.0, 0.0)),
        &[(0.0, 0.5), (0.1, 0.42), (0.34, 0.12)],
        14,
        shade(color, 0.8),
    );
    Cast {
        spine: [
            at(0.02, 1.68, 0.06),
            at(-0.12, 2.22, -0.04),
            at(-0.17, 2.42, -0.08),
        ],
        arms: [
            [
                at(-0.3, 2.15, -0.04),
                at(-0.58, 2.1, -0.16),
                at(-0.85, 2.2, -0.2),
            ],
            [
                at(0.06, 2.15, 0.02),
                at(0.34, 2.05, 0.14),
                at(0.55, 2.28, 0.18),
            ],
        ],
        legs: [
            [
                at(-0.1, 1.66, 0.04),
                at(-0.36, 1.38, -0.12),
                at(-0.44, 1.06, 0.0),
            ],
            [
                at(0.12, 1.66, 0.06),
                at(0.42, 1.52, -0.06),
                at(0.5, 1.22, 0.04),
            ],
        ],
    }
    .stand(it, color);
    settle(it);
}

/// A statue of a fisherman.
pub(crate) fn fisherman_statue(it: &mut Solid, color: Color) {
    plinth(it, (1.0, 0.8, 1.0), CONCRETE);
    Cast {
        spine: [at(0.0, 1.72, 0.0), at(0.0, 2.27, 0.0), at(0.0, 2.48, -0.03)],
        arms: [
            [
                at(-0.2, 2.18, 0.0),
                at(-0.34, 1.92, -0.08),
                at(-0.18, 1.86, -0.32),
            ],
            [
                at(0.2, 2.18, 0.0),
                at(0.34, 1.9, 0.02),
                at(0.36, 1.66, -0.08),
            ],
        ],
        legs: [
            [
                at(-0.1, 1.7, 0.0),
                at(-0.14, 1.3, -0.1),
                at(-0.14, 0.9, -0.04),
            ],
            [at(0.1, 1.7, 0.0), at(0.13, 1.28, 0.02), at(0.15, 0.9, 0.1)],
        ],
    }
    .stand(it, color);
    it.turned(
        (at(0.0, 1.35, 0.0), Vec3::Y),
        &[(0.0, 0.28), (0.4, 0.21), (0.6, 0.22), (0.86, 0.16)],
        13,
        shade(color, 0.9),
    );
    upright(
        it,
        at(0.0, 2.53, 0.01),
        &[(0.0, 0.2), (0.03, 0.12), (0.12, 0.11), (0.16, 0.04)],
        13,
        shade(color, 0.8),
    );
    it.pipe(
        &[
            at(-0.1, 1.6, -0.25),
            at(-0.22, 2.05, -0.4),
            at(-0.34, 2.9, -0.62),
            at(-0.4, 3.3, -0.95),
        ],
        0.018,
        6,
        shade(color, 1.2),
    );
    rod(it, at(-0.4, 3.3, -0.95), at(0.1, 1.3, -0.62), 0.005, IRON);
    it.turned(
        (at(0.36, 1.62, -0.1), -Vec3::Y),
        &[
            (0.0, 0.015),
            (0.06, 0.05),
            (0.25, 0.07),
            (0.42, 0.015),
            (0.5, 0.05),
        ],
        9,
        shade(color, 1.25),
    );
    settle(it);
}

/// A bench with somebody reading, in bronze.
pub(crate) fn reading_statue(it: &mut Solid, color: Color) {
    for x in [-0.75, 0.75] {
        slab(it, at(x, 0.2, 0.0), at(0.12, 0.4, 0.45), CONCRETE);
    }
    slab(it, at(0.0, 0.44, 0.0), at(1.9, 0.08, 0.5), CONCRETE);
    let x = 0.45;
    Cast {
        spine: [at(x, 0.58, 0.08), at(x, 1.1, 0.14), at(x - 0.02, 1.3, 0.06)],
        arms: [
            [
                at(x - 0.2, 1.02, 0.13),
                at(x - 0.27, 0.78, 0.0),
                at(x - 0.1, 0.8, -0.24),
            ],
            [
                at(x + 0.2, 1.02, 0.13),
                at(x + 0.27, 0.78, 0.0),
                at(x + 0.1, 0.8, -0.24),
            ],
        ],
        legs: [
            [
                at(x - 0.1, 0.58, 0.04),
                at(x - 0.13, 0.56, -0.38),
                at(x - 0.13, 0.1, -0.4),
            ],
            [
                at(x + 0.1, 0.58, 0.04),
                at(x + 0.13, 0.6, -0.38),
                at(x + 0.02, 0.18, -0.5),
            ],
        ],
    }
    .stand(it, color);
    for side in [-1.0_f32, 1.0] {
        turned(
            it,
            at(x + side * 0.08, 0.84, -0.27),
            (at(0.3, 0.0, side * -0.9), 0.5),
            |it| slab(it, Vec3::ZERO, at(0.16, 0.02, 0.22), WHITE),
        );
    }
    slab(
        it,
        at(-0.2, 0.52, 0.0),
        at(0.2, 0.08, 0.26),
        shade(color, 1.2),
    );
    slab(
        it,
        at(-0.19, 0.59, 0.01),
        at(0.18, 0.05, 0.24),
        shade(color, 0.8),
    );
    settle(it);
}

/// A statue of a dancer.
pub(crate) fn dancer_statue(it: &mut Solid, color: Color) {
    plinth(it, (0.75, 0.9, 0.75), CONCRETE);
    Cast {
        spine: [
            at(0.0, 1.9, 0.0),
            at(0.02, 2.44, -0.06),
            at(0.05, 2.65, -0.02),
        ],
        arms: [
            [
                at(-0.16, 2.35, -0.05),
                at(-0.38, 2.6, -0.1),
                at(-0.16, 2.95, -0.12),
            ],
            [
                at(0.18, 2.35, -0.05),
                at(0.45, 2.38, -0.12),
                at(0.72, 2.5, -0.1),
            ],
        ],
        legs: [
            [
                at(-0.06, 1.88, 0.0),
                at(-0.05, 1.45, 0.0),
                at(-0.03, 1.02, 0.03),
            ],
            [
                at(0.08, 1.88, 0.02),
                at(0.28, 1.72, 0.4),
                at(0.14, 1.95, 0.75),
            ],
        ],
    }
    .stand(it, color);
    it.turned(
        (at(0.0, 1.78, 0.0), at(0.05, 1.0, -0.04)),
        &[(0.0, 0.5), (0.02, 0.49), (0.14, 0.24), (0.24, 0.15)],
        20,
        shade(color, 1.3),
    );
    orb(it, at(0.06, 2.78, 0.05), cube(0.1), 8, shade(color, 0.8));
    settle(it);
}

/// An angel of stone.
pub(crate) fn angel_statue(it: &mut Solid, color: Color) {
    plinth(it, (0.8, 1.1, 0.8), color);
    it.turned(
        (at(0.0, 1.08, 0.0), Vec3::Y),
        &[
            (0.0, 0.36),
            (0.3, 0.29),
            (0.8, 0.19),
            (1.0, 0.17),
            (1.35, 0.2),
            (1.5, 0.08),
        ],
        15,
        color,
    );
    Cast {
        spine: [at(0.0, 2.0, 0.0), at(0.0, 2.58, 0.0), at(0.0, 2.78, -0.05)],
        arms: [
            [
                at(-0.18, 2.48, 0.0),
                at(-0.25, 2.22, -0.14),
                at(-0.03, 2.36, -0.28),
            ],
            [
                at(0.18, 2.48, 0.0),
                at(0.25, 2.22, -0.14),
                at(0.03, 2.36, -0.28),
            ],
        ],
        legs: [
            [
                at(-0.08, 1.9, 0.0),
                at(-0.08, 1.5, -0.04),
                at(-0.1, 1.16, -0.2),
            ],
            [at(0.08, 1.9, 0.0), at(0.08, 1.5, 0.0), at(0.1, 1.16, -0.16)],
        ],
    }
    .stand(it, color);
    for side in [-1.0_f32, 1.0] {
        for feather in 0..6_u8 {
            let share = f32::from(feather) / 5.0;
            thick_leaf(
                it,
                at(side * 0.08, 2.4, 0.18),
                at(side * (0.85 - 0.5 * share), 3.05 - 1.5 * share, 0.38),
                0.26,
                shade(color, 0.95 - 0.04 * f32::from(feather % 2)),
            );
        }
    }
    settle(it);
}

/// A statue of a sea captain.
pub(crate) fn explorer_statue(it: &mut Solid, color: Color) {
    plinth(it, (1.0, 1.3, 1.0), [0.45, 0.25, 0.2, 1.0]);
    Cast {
        spine: [at(0.0, 2.2, 0.0), at(0.0, 2.78, 0.0), at(0.0, 2.99, -0.02)],
        arms: [
            [
                at(-0.21, 2.68, 0.0),
                at(-0.42, 2.6, -0.2),
                at(-0.5, 2.72, -0.5),
            ],
            [
                at(0.21, 2.68, 0.0),
                at(0.38, 2.45, 0.05),
                at(0.2, 2.25, -0.06),
            ],
        ],
        legs: [
            [
                at(-0.1, 2.18, 0.0),
                at(-0.16, 1.8, -0.1),
                at(-0.15, 1.38, -0.08),
            ],
            [
                at(0.1, 2.18, 0.0),
                at(0.14, 1.78, 0.04),
                at(0.16, 1.38, 0.12),
            ],
        ],
    }
    .stand(it, color);
    it.turned(
        (at(0.0, 1.85, 0.03), Vec3::Y),
        &[(0.0, 0.3), (0.42, 0.19), (0.7, 0.23), (0.85, 0.17)],
        13,
        shade(color, 0.85),
    );
    drum(it, at(0.0, 3.08, 0.0), (0.16, 0.08), shade(color, 0.7));
    turned(it, at(0.0, 3.09, -0.15), (Vec3::X, -0.2), |it| {
        slab(it, Vec3::ZERO, at(0.2, 0.02, 0.12), IRON)
    });
    it.turned(
        (at(-0.5, 2.72, -0.42), at(-0.1, 0.08, -1.0)),
        &[(0.0, 0.03), (0.2, 0.03), (0.2, 0.04), (0.42, 0.045)],
        9,
        BRASS,
    );
    settle(it);
}

/// A statue of a guitar player.
pub(crate) fn musician_statue(it: &mut Solid, color: Color) {
    drum(it, Vec3::ZERO, (0.75, 0.16), CONCRETE);
    slab(
        it,
        at(0.0, 0.42, 0.18),
        at(0.5, 0.52, 0.42),
        shade(CONCRETE, 0.8),
    );
    Cast {
        spine: [at(0.0, 0.8, 0.15), at(0.0, 1.36, 0.1), at(0.03, 1.57, 0.03)],
        arms: [
            [
                at(-0.2, 1.27, 0.1),
                at(-0.4, 1.02, 0.0),
                at(-0.1, 0.98, -0.24),
            ],
            [
                at(0.2, 1.27, 0.1),
                at(0.45, 1.08, -0.02),
                at(0.56, 1.24, -0.22),
            ],
        ],
        legs: [
            [
                at(-0.1, 0.78, 0.1),
                at(-0.18, 0.76, -0.34),
                at(-0.17, 0.26, -0.34),
            ],
            [
                at(0.1, 0.78, 0.1),
                at(0.16, 0.82, -0.32),
                at(0.2, 0.26, -0.44),
            ],
        ],
    }
    .stand(it, color);
    turned(it, at(-0.06, 0.98, -0.2), (Vec3::Z, 0.35), |it| {
        it.turned(
            (at(-0.1, 0.0, 0.05), -Vec3::Z),
            &[(0.0, 0.2), (0.1, 0.2)],
            15,
            shade(color, 1.35),
        );
        it.turned(
            (at(0.12, 0.0, 0.045), -Vec3::Z),
            &[(0.0, 0.15), (0.09, 0.15)],
            14,
            shade(color, 1.35),
        );
        it.turned(
            (at(0.06, 0.0, -0.053), -Vec3::Z),
            &[(0.0, 0.055), (0.004, 0.055)],
            12,
            DARK,
        );
        slab(
            it,
            at(0.48, 0.0, -0.03),
            at(0.62, 0.05, 0.03),
            shade(color, 0.7),
        );
        slab(it, at(0.82, 0.0, -0.03), at(0.13, 0.08, 0.03), color);
    });
    upright(
        it,
        at(0.03, 1.63, 0.05),
        &[(0.0, 0.22), (0.02, 0.21), (0.03, 0.12), (0.12, 0.1)],
        13,
        shade(color, 0.7),
    );
    settle(it);
}

/// A statue of a runner.
pub(crate) fn runner_statue(it: &mut Solid, color: Color) {
    plinth(it, (1.5, 0.5, 0.8), [0.1, 0.1, 0.11, 1.0]);
    turned(it, at(0.0, 0.48, 0.0), (Vec3::Y, FRAC_PI_2), |it| {
        Cast {
            spine: [at(0.0, 0.98, 0.0), at(0.0, 1.5, -0.2), at(0.0, 1.69, -0.28)],
            arms: [
                [
                    at(-0.2, 1.41, -0.18),
                    at(-0.28, 1.18, -0.42),
                    at(-0.2, 1.38, -0.62),
                ],
                [
                    at(0.2, 1.41, -0.18),
                    at(0.3, 1.3, 0.12),
                    at(0.26, 1.06, 0.24),
                ],
            ],
            legs: [
                [
                    at(-0.1, 0.96, 0.0),
                    at(-0.1, 0.62, 0.28),
                    at(-0.1, 0.52, 0.72),
                ],
                [
                    at(0.1, 0.96, 0.0),
                    at(0.1, 0.8, -0.42),
                    at(0.1, 0.42, -0.28),
                ],
            ],
        }
        .stand(it, color);
        it.bar(at(0.1, 0.02, -0.1), at(0.1, 0.38, -0.27), 0.03, 7, color);
    });
    settle(it);
}
