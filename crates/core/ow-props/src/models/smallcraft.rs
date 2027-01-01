//! Small boats, and how they are kept ashore.

use super::bits::{
    BLUE, CREAM, DARK, GREEN, ORANGE, RED, YELLOW, cube, cushion, each, fan, gay, hull, label,
    label_side, orb, oval, ring, rod, settle, slab, turned, two_sided, wheel,
};
use super::{IRON, RUBBER, STEEL, WHITE, WOOD, at};
use crate::solid::{Color, Solid, round, shade};
use ow_math::Vec3;

/// A small sailing boat.
pub(crate) fn sailing_dinghy(it: &mut Solid, color: Color) {
    hull(it, (1.35, 0.5, 3.6), (color, CREAM));
    slab(it, at(0.0, 0.42, -0.9), at(0.85, 0.03, 1.0), CREAM);
    slab(it, at(0.0, 0.36, 0.55), at(1.1, 0.03, 0.26), WOOD);
    rod(it, at(0.0, 0.25, -0.55), at(0.0, 4.6, -0.55), 0.035, STEEL);
    rod(it, at(0.0, 0.95, -0.5), at(0.0, 0.9, 1.35), 0.028, STEEL);
    for step in 0..6_u8 {
        let (low, high) = (f32::from(step) / 6.0, f32::from(step + 1) / 6.0);
        let back = |up: f32| -0.5 + 1.75 * (1.0 - up).powf(0.8);
        let y = |up: f32| 1.02 + 3.45 * up;
        let belly = |up: f32| 0.14 * (1.0 - up);
        let tone = if step == 4 { BLUE } else { WHITE };
        let middle = |up: f32| at(belly(up), y(up), (back(up) - 0.5) * 0.5);
        two_sided(
            it,
            &[
                at(0.0, y(low), -0.5),
                middle(low),
                middle(high),
                at(0.0, y(high), -0.5),
            ],
            tone,
        );
        two_sided(
            it,
            &[
                middle(low),
                at(0.0, y(low), back(low)),
                at(0.0, y(high), back(high)),
                middle(high),
            ],
            tone,
        );
    }
    two_sided(
        it,
        &[
            at(0.0, 0.62, -1.7),
            at(0.08, 0.75, -0.72),
            at(0.0, 3.7, -0.62),
        ],
        WHITE,
    );
    for side in [-1.0_f32, 1.0] {
        rod(
            it,
            at(side * 0.6, 0.5, -0.4),
            at(0.0, 3.7, -0.55),
            0.006,
            STEEL,
        );
    }
    slab(it, at(0.0, 0.3, 1.86), at(0.03, 0.75, 0.24), WOOD);
    rod(it, at(0.0, 0.66, 1.85), at(0.0, 0.72, 1.0), 0.016, WOOD);
    settle(it);
}

/// A fishing boat with a small cabin.
pub(crate) fn fishing_skiff(it: &mut Solid, color: Color) {
    hull(it, (1.9, 0.8, 5.0), (color, WOOD));
    slab(it, at(0.0, 0.34, 0.5), at(1.45, 0.04, 2.9), WOOD);
    slab(it, at(0.0, 0.7, -1.35), at(1.3, 0.04, 1.1), CREAM);
    slab(it, at(0.0, 1.25, -0.55), at(1.15, 1.15, 1.05), WHITE);
    slab(it, at(0.0, 1.86, -0.5), at(1.35, 0.07, 1.35), color);
    for x in [-0.28, 0.28] {
        label(it, (x, 1.5), -1.078, (0.46, 0.38), DARK);
    }
    for side in [-1.0_f32, 1.0] {
        label_side(it, side * 0.578, (1.5, -0.55), (0.6, 0.36), DARK);
        ring(it, at(side * 0.6, 1.1, -0.55), Vec3::X, 0.17, 0.035, ORANGE);
        orb(it, at(side * 0.98, 0.5, 0.6), at(0.2, 0.34, 0.2), 9, WHITE);
    }
    rod(it, at(0.0, 1.88, -0.2), at(0.0, 3.0, -0.2), 0.03, WOOD);
    rod(it, at(0.0, 2.0, -0.15), at(0.0, 2.7, 1.5), 0.025, WOOD);
    rod(it, at(0.0, 2.95, -0.2), at(0.0, 2.68, 1.45), 0.006, IRON);
    it.turned(
        (at(-0.45, 0.6, 1.2), Vec3::X),
        &[
            (0.0, 0.22),
            (0.05, 0.22),
            (0.06, 0.12),
            (0.84, 0.12),
            (0.85, 0.22),
            (0.9, 0.22),
        ],
        14,
        IRON,
    );
    for (x, z) in [(-0.4, 1.9), (0.3, 1.8)] {
        slab(it, at(x, 0.48, z), at(0.5, 0.26, 0.36), BLUE);
    }
    settle(it);
}

/// A pedal boat like a swan.
pub(crate) fn swan_pedal_boat(it: &mut Solid, color: Color) {
    orb(it, at(0.0, 0.42, 0.15), at(1.35, 0.75, 2.2), 18, color);
    slab(it, at(0.0, 0.62, 0.15), at(0.9, 0.34, 1.0), BLUE);
    slab(it, at(0.0, 0.95, 0.68), at(0.9, 0.6, 0.1), BLUE);
    it.pipe(
        &[
            at(0.0, 0.5, -0.75),
            at(0.0, 0.95, -1.15),
            at(0.0, 1.4, -1.1),
            at(0.0, 1.75, -0.95),
            at(0.0, 1.98, -1.05),
            at(0.0, 1.98, -1.25),
        ],
        0.13,
        12,
        color,
    );
    orb(it, at(0.0, 1.95, -1.25), at(0.27, 0.26, 0.36), 12, color);
    it.turned(
        (at(0.0, 1.92, -1.4), at(0.0, -0.2, -1.0)),
        &[(0.0, 0.08), (0.24, 0.02)],
        9,
        ORANGE,
    );
    for side in [-1.0_f32, 1.0] {
        orb(it, at(side * 0.12, 2.0, -1.33), cube(0.05), 7, DARK);
        turned(
            it,
            at(side * 0.66, 0.62, 0.25),
            (Vec3::Z, side * -0.25),
            |it| {
                orb(it, Vec3::ZERO, at(0.16, 0.7, 1.5), 12, color);
                for z in [0.45, 0.62, 0.78] {
                    orb(
                        it,
                        at(0.0, 0.16, z),
                        at(0.12, 0.34, 0.5),
                        8,
                        shade(color, 0.92),
                    );
                }
            },
        );
    }
    it.turned(
        (at(0.0, 0.5, 1.15), at(0.0, 0.55, 0.9)),
        &[(0.0, 0.26), (0.5, 0.02)],
        10,
        color,
    );
    ring(
        it,
        at(0.0, 0.98, -0.32),
        at(0.0, 0.5, 0.9),
        0.16,
        0.016,
        IRON,
    );
    rod(it, at(0.0, 0.6, -0.42), at(0.0, 0.97, -0.33), 0.02, IRON);
    settle(it);
}

/// A long sea kayak.
pub(crate) fn sea_kayak(it: &mut Solid, color: Color) {
    for (z, next, wide, to_wide) in [
        (-2.3_f32, -1.3_f32, 0.02_f32, 0.2_f32),
        (-1.3, -0.3, 0.2, 0.28),
        (-0.3, 0.7, 0.28, 0.27),
        (0.7, 1.6, 0.27, 0.17),
        (1.6, 2.3, 0.17, 0.02),
    ] {
        let lift = |z: f32| 0.14 * (z.abs() / 2.3).powi(3);
        let rim = |wide: f32, z: f32| {
            [
                at(-wide, 0.2 + lift(z), z),
                at(-wide * 0.6, 0.03 + lift(z), z),
                at(wide * 0.6, 0.03 + lift(z), z),
                at(wide, 0.2 + lift(z), z),
                at(wide * 0.5, 0.31 + lift(z) * 0.9, z),
                at(-wide * 0.5, 0.31 + lift(z) * 0.9, z),
            ]
        };
        let (a, b) = (rim(wide, z), rim(to_wide, next));
        let heart = at(0.0, 0.18 + lift((z + next) * 0.5), (z + next) * 0.5);
        for step in 0..6 {
            let on = (step + 1) % 6;
            let tone = if (step == 0 || step == 1) || step == 2 {
                WHITE
            } else {
                color
            };
            it.face_from(heart, &[a[step], a[on], b[on], b[step]], tone);
        }
    }
    it.hoop(
        &round(at(0.0, 0.325, 0.25), Vec3::Y, (0.21, 0.4), 18),
        0.022,
        6,
        IRON,
    );
    fan(it, at(0.0, 0.325, 0.25), &oval(0.2, 0.39), 0.012, DARK);
    slab(it, at(0.0, 0.42, 0.5), at(0.3, 0.2, 0.05), IRON);
    for z in [-1.25, 1.25] {
        fan(it, at(0.0, 0.34, z), &oval(0.12, 0.16), 0.03, IRON);
    }
    for (z, other) in [(-0.9, -0.5), (-0.5, -0.9)] {
        rod(it, at(-0.16, 0.335, z), at(0.16, 0.335, other), 0.006, DARK);
    }
    turned(it, at(0.0, 0.42, -0.35), (Vec3::Y, 0.25), |it| {
        rod(it, at(-1.0, 0.0, 0.0), at(1.0, 0.0, 0.0), 0.016, IRON);
        for side in [-1.0_f32, 1.0] {
            slab(it, at(side * 1.02, 0.0, 0.0), at(0.44, 0.02, 0.17), YELLOW);
        }
    });
    settle(it);
}

/// A rowing shell on trestles.
pub(crate) fn racing_shell(it: &mut Solid, color: Color) {
    for z in [-1.6, 1.6] {
        for side in [-1.0_f32, 1.0] {
            rod(
                it,
                at(side * 0.1, 0.0, z - 0.3),
                at(side * 0.34, 0.9, z + 0.05),
                0.018,
                IRON,
            );
            rod(
                it,
                at(side * 0.1, 0.0, z + 0.3),
                at(side * 0.34, 0.9, z - 0.05),
                0.018,
                IRON,
            );
        }
        it.pipe(
            &[
                at(-0.34, 0.9, z),
                at(-0.18, 0.76, z),
                at(0.18, 0.76, z),
                at(0.34, 0.9, z),
            ],
            0.02,
            6,
            BLUE,
        );
    }
    turned(it, at(0.0, 0.78, 0.0), (Vec3::Y, 0.0), |it| {
        hull(it, (0.46, 0.26, 5.8), (color, CREAM))
    });
    for (z, tone) in [(-2.1, CREAM), (2.0, CREAM)] {
        fan(
            it,
            at(0.0, 1.02, z),
            &[(-0.13, -0.75), (0.13, -0.75), (0.13, 0.75), (-0.13, 0.75)],
            0.01,
            tone,
        );
    }
    slab(it, at(0.0, 0.95, 0.15), at(0.28, 0.05, 0.28), IRON);
    for side in [-1.0_f32, 1.0] {
        it.pipe(
            &[
                at(side * 0.18, 1.0, 0.2),
                at(side * 0.75, 1.1, -0.1),
                at(side * 0.18, 1.0, -0.35),
            ],
            0.012,
            6,
            STEEL,
        );
        rod(
            it,
            at(side * 0.1, 1.13, -0.08),
            at(side * 2.0, 1.1, -0.5),
            0.018,
            CREAM,
        );
        turned(
            it,
            at(side * 2.15, 1.1, -0.53),
            (Vec3::Y, side * 0.21),
            |it| slab(it, Vec3::ZERO, at(0.45, 0.2, 0.02), RED),
        );
    }
    settle(it);
}

/// A rack of kayaks.
pub(crate) fn kayak_rack(it: &mut Solid, color: Color) {
    for z in [-0.9, 0.9] {
        for side in [-1.0_f32, 1.0] {
            slab(it, at(side * 0.42, 1.0, z), at(0.09, 2.0, 0.09), color);
        }
        for y in [0.18, 0.78, 1.38] {
            slab(it, at(0.0, y, z), at(1.0, 0.07, 0.07), color);
        }
        slab(it, at(0.0, 0.04, z), at(1.15, 0.08, 0.1), color);
    }
    for side in [-1.0_f32, 1.0] {
        slab(it, at(side * 0.42, 1.95, 0.0), at(0.07, 0.07, 1.8), color);
    }
    for (x, y, number) in each(2, 3) {
        let middle = at(x * 0.42, 0.97 + y * 0.6, 0.0);
        let tone = [ORANGE, BLUE, YELLOW, RED, GREEN, WHITE][usize::from(number)];
        orb(it, middle, at(0.36, 0.3, 3.1), 12, tone);
        orb(
            it,
            middle + at(0.0, 0.1, 0.1),
            at(0.28, 0.14, 0.7),
            10,
            DARK,
        );
    }
    settle(it);
}

/// A boat on stands under a cover.
pub(crate) fn boat_on_stands(it: &mut Solid, color: Color) {
    turned(it, at(0.0, 0.75, 0.0), (Vec3::Y, 0.0), |it| {
        hull(it, (1.9, 0.95, 5.2), (WHITE, WHITE))
    });
    for z in [-1.3, 0.2, 1.6] {
        slab(it, at(0.0, 0.3, z), at(0.34, 0.6, 0.3), WOOD);
        slab(it, at(0.0, 0.7, z), at(0.24, 0.24, 0.24), WOOD);
    }
    for (z, side) in [(-0.9, -1.0_f32), (-0.9, 1.0), (1.3, -1.0), (1.3, 1.0)] {
        let top = at(side * 0.75, 1.08, z);
        rod(it, at(side * 1.05, 0.35, z), top, 0.03, ORANGE);
        for (x, out) in [(0.35, 0.3), (0.35, -0.3), (-0.25, 0.0)] {
            rod(
                it,
                at(side * 1.05, 0.38, z),
                at(side * (1.05 + x), 0.0, z + out),
                0.022,
                ORANGE,
            );
        }
        slab(it, top, at(0.14, 0.2, 0.2), WOOD);
    }
    let spots = [
        (-2.55_f32, 0.06_f32, 1.72_f32),
        (-1.5, 0.72, 2.0),
        (0.0, 0.95, 2.3),
        (1.4, 0.92, 2.2),
        (2.62, 0.78, 1.75),
    ];
    for pair in spots.windows(2) {
        let [a, b] = *pair else { continue };
        for side in [-1.0_f32, 1.0] {
            let low = |(z, wide, _): (f32, f32, f32)| {
                at(side * wide, 1.48 + if z < -1.0 { 0.14 } else { 0.0 }, z)
            };
            let top = |(z, _, high): (f32, f32, f32)| at(0.0, high, z);
            two_sided(
                it,
                &[low(a), low(b), top(b), top(a)],
                shade(color, if side > 0.0 { 1.0 } else { 0.85 }),
            );
        }
    }
    two_sided(
        it,
        &[
            at(-0.78, 1.48, 2.62),
            at(0.78, 1.48, 2.62),
            at(0.0, 1.75, 2.62),
        ],
        color,
    );
    slab(it, at(0.0, 1.0, 2.68), at(0.28, 0.55, 0.14), IRON);
    settle(it);
}

/// A boat trailer.
pub(crate) fn dinghy_trailer(it: &mut Solid, color: Color) {
    for side in [-1.0_f32, 1.0] {
        it.pipe(
            &[
                at(side * 0.5, 0.42, 1.5),
                at(side * 0.5, 0.42, -0.4),
                at(side * 0.06, 0.42, -1.6),
            ],
            0.035,
            7,
            color,
        );
        turned(it, at(side * 0.72, 0.27, 0.55), (Vec3::Y, 0.0), |it| {
            wheel(it, Vec3::ZERO, (0.27, 0.16), WHITE)
        });
        slab(it, at(side * 0.72, 0.6, 0.55), at(0.22, 0.03, 0.66), IRON);
        slab(it, at(side * 0.33, 0.57, 0.6), at(0.09, 0.06, 1.5), BLUE);
        slab(it, at(side * 0.55, 0.45, 1.56), at(0.16, 0.1, 0.05), RED);
    }
    for z in [-0.35, 0.55, 1.45] {
        rod(it, at(-0.55, 0.42, z), at(0.55, 0.42, z), 0.03, color);
        it.turned(
            (at(-0.1, 0.5, z), Vec3::X),
            &[(0.0, 0.07), (0.1, 0.04), (0.2, 0.07)],
            10,
            IRON,
        );
    }
    rod(it, at(0.0, 0.42, -1.5), at(0.0, 0.42, -2.0), 0.035, color);
    orb(it, at(0.0, 0.43, -2.02), at(0.13, 0.12, 0.2), 9, IRON);
    rod(it, at(0.0, 0.42, -1.45), at(0.0, 0.95, -1.25), 0.03, color);
    it.turned(
        (at(-0.07, 0.95, -1.22), Vec3::X),
        &[(0.0, 0.08), (0.02, 0.05), (0.12, 0.05), (0.14, 0.08)],
        10,
        BLUE,
    );
    rod(it, at(0.0, 0.0, -1.7), at(0.0, 0.55, -1.7), 0.025, IRON);
    it.turned(
        (at(-0.03, 0.08, -1.7), Vec3::X),
        &[(0.0, 0.08), (0.06, 0.08)],
        10,
        RUBBER,
    );
    settle(it);
}

/// A rack of paddles and life vests.
pub(crate) fn paddle_rack(it: &mut Solid, color: Color) {
    for x in [-0.8, 0.8] {
        slab(it, at(x, 0.95, 0.0), at(0.08, 1.9, 0.08), color);
        slab(it, at(x, 0.04, 0.0), at(0.1, 0.08, 0.7), color);
    }
    for y in [0.4, 1.45, 1.86] {
        slab(it, at(0.0, y, 0.0), at(1.68, 0.07, 0.06), color);
    }
    for (x, _, number) in each(4, 1) {
        let x = -0.42 + x * 0.19;
        rod(it, at(x, 0.5, -0.07), at(x, 1.72, -0.07), 0.016, CREAM);
        slab(it, at(x, 0.32, -0.07), at(0.15, 0.46, 0.02), gay(number));
        rod(
            it,
            at(x - 0.05, 1.73, -0.07),
            at(x + 0.05, 1.73, -0.07),
            0.014,
            CREAM,
        );
    }
    for (x, _, number) in each(2, 1) {
        let x = 0.42 + x * 0.42;
        let tone = if number == 0 { ORANGE } else { YELLOW };
        rod(it, at(x, 1.45, -0.02), at(x, 1.5, -0.12), 0.012, IRON);
        for side in [-1.0_f32, 1.0] {
            cushion(
                it,
                at(x + side * 0.09, 1.1, -0.11),
                at(0.16, 0.5, 0.09),
                tone,
            );
            slab(
                it,
                at(x + side * 0.11, 1.39, -0.1),
                at(0.07, 0.14, 0.05),
                tone,
            );
        }
        for y in [0.98, 1.16] {
            slab(it, at(x, y, -0.11), at(0.36, 0.035, 0.1), DARK);
        }
    }
    settle(it);
}
