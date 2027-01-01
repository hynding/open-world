//! What those who look after a beach put there.

use super::bits::{
    BLUE, BRASS, COCOA, CONCRETE, CRUST, DARK, GREEN, ORANGE, RED, SAND, SPRAY, WALNUT, YELLOW,
    board_outline, corners, cube, cushion, drum, each, fan, gable, gay, label, label_side, orb,
    ring, rod, settle, slab, stone_as, turned, turns, two_sided, upright, wheel,
};
use super::{IRON, STEEL, WHITE, WOOD, at};
use crate::solid::{Color, Solid, shade};
use ow_math::Vec3;

/// A rack of surfboards.
pub(crate) fn surfboard_rack(it: &mut Solid, color: Color) {
    for x in [-1.1, 1.1] {
        slab(it, at(x, 0.75, 0.05), at(0.08, 1.5, 0.08), color);
        slab(it, at(x, 0.04, -0.05), at(0.09, 0.08, 0.9), color);
    }
    for (y, z) in [(0.16, -0.25), (1.3, 0.05)] {
        slab(it, at(0.0, y, z), at(2.3, 0.07, 0.07), color);
    }
    for (x, _, _) in each(6, 1) {
        rod(
            it,
            at(x * 0.4, 1.34, 0.05),
            at(x * 0.4, 1.36, -0.2),
            0.02,
            color,
        );
    }
    for (x, _, number) in each(5, 1) {
        let tone = [WHITE, BLUE, YELLOW, ORANGE, [0.1, 0.5, 0.5, 1.0]][usize::from(number)];
        let long = 2.1 + 0.18 * f32::from(number % 3);
        turned(it, at(x * 0.4, 0.06, -0.3), (Vec3::X, 0.16), |it| {
            let outline: Vec<(f32, f32)> = board_outline(long, 0.34)
                .into_iter()
                .map(|(x, y)| (x, y + long * 0.5))
                .collect();
            it.plate(Vec3::ZERO, &outline, 0.05, (tone, WHITE));
            slab(
                it,
                at(0.0, long * 0.5, -0.026),
                at(0.03, long * 0.9, 0.004),
                gay(number + 2),
            );
        });
    }
    settle(it);
}

/// A rescue board on a stand.
pub(crate) fn rescue_board(it: &mut Solid, color: Color) {
    for z in [-0.8, 0.8] {
        for side in [-1.0_f32, 1.0] {
            rod(
                it,
                at(side * 0.4, 0.0, z),
                at(side * 0.25, 0.62, z),
                0.025,
                WOOD,
            );
        }
        rod(it, at(-0.3, 0.6, z), at(0.3, 0.6, z), 0.025, WOOD);
    }
    fan(
        it,
        at(0.0, 0.7, 0.0),
        &board_outline(3.1, 0.56),
        0.12,
        color,
    );
    fan(
        it,
        at(0.0, 0.763, 0.25),
        &board_outline(1.9, 0.36),
        0.01,
        WHITE,
    );
    for side in [-1.0_f32, 1.0] {
        for z in [-0.6, 0.1, 0.7] {
            it.pipe(
                &[
                    at(side * 0.22, 0.75, z - 0.12),
                    at(side * 0.23, 0.82, z - 0.06),
                    at(side * 0.23, 0.82, z + 0.06),
                    at(side * 0.22, 0.75, z + 0.12),
                ],
                0.014,
                6,
                IRON,
            );
        }
    }
    for (x, z) in [(0.0, 0.3), (0.001, -1.0)] {
        slab(it, at(x, 0.768, z), at(0.24, 0.012, 0.07), color);
        slab(it, at(x, 0.768, z), at(0.07, 0.013, 0.24), color);
    }
    settle(it);
}

/// Flags that tell of the surf.
pub(crate) fn warning_flags(it: &mut Solid, color: Color) {
    drum(it, Vec3::ZERO, (0.24, 0.12), CONCRETE);
    upright(
        it,
        at(0.0, 0.1, 0.0),
        &[(0.0, 0.035), (3.3, 0.025), (3.33, 0.05), (3.38, 0.02)],
        9,
        WHITE,
    );
    for (y, tone) in [(3.2, color), (2.55, YELLOW)] {
        for step in 0..4_u8 {
            let (from, to) = (f32::from(step) * 0.2, f32::from(step + 1) * 0.2);
            let wave = |x: f32| 0.06 * (x * 8.0).sin();
            two_sided(
                it,
                &[
                    at(from + 0.03, y, wave(from)),
                    at(from + 0.03, y - 0.5, wave(from)),
                    at(to + 0.03, y - 0.5, wave(to)),
                    at(to + 0.03, y, wave(to)),
                ],
                tone,
            );
        }
    }
    slab(it, at(0.0, 1.5, -0.05), at(0.55, 0.72, 0.03), WHITE);
    for (_, y, number) in each(1, 4) {
        label(
            it,
            (-0.17, 1.5 + y * 0.15),
            -0.067,
            (0.1, 0.09),
            [color, YELLOW, GREEN, [0.3, 0.1, 0.45, 1.0]][usize::from(number)],
        );
        label(it, (0.08, 1.5 + y * 0.15), -0.067, (0.28, 0.035), DARK);
    }
    settle(it);
}

/// A sign that tells of currents.
pub(crate) fn rip_current_sign(it: &mut Solid, color: Color) {
    for x in [-0.42, 0.42] {
        slab(it, at(x, 0.9, 0.03), at(0.08, 1.8, 0.08), WOOD);
    }
    slab(it, at(0.0, 1.4, -0.03), at(1.1, 0.85, 0.03), WHITE);
    label(it, (0.0, 1.74), -0.047, (1.06, 0.15), color);
    label(it, (0.0, 1.38), -0.047, (1.0, 0.5), [0.15, 0.42, 0.55, 1.0]);
    label(it, (0.0, 1.17), -0.05, (1.0, 0.09), SAND);
    for side in [-1.0_f32, 1.0] {
        slab(
            it,
            at(side * 0.1, 1.38, -0.052),
            at(0.03, 0.3, 0.005),
            WHITE,
        );
        for (y, _, _) in each(3, 1) {
            slab(
                it,
                at(side * 0.32, 1.4 + y * 0.1, -0.052),
                at(0.24, 0.025, 0.005),
                WHITE,
            );
        }
    }
    it.plate(
        at(0.0, 1.55, -0.053),
        &[(-0.11, 0.0), (0.0, 0.1), (0.11, 0.0)],
        0.005,
        (RED, RED),
    );
    settle(it);
}

/// A tap to wash sand off feet.
pub(crate) fn foot_wash(it: &mut Solid, color: Color) {
    drum(it, Vec3::ZERO, (0.75, 0.08), color);
    drum(it, at(0.0, 0.065, 0.0), (0.16, 0.02), IRON);
    upright(
        it,
        at(0.0, 0.06, 0.25),
        &[(0.0, 0.12), (0.8, 0.1), (0.86, 0.06)],
        12,
        BLUE,
    );
    for side in [-1.0_f32, 0.0, 1.0] {
        let out = at(side * 0.2, 0.0, -0.2 + side.abs() * 0.12);
        it.pipe(
            &[
                at(0.0, 0.6, 0.25),
                at(0.0, 0.62, 0.25) + out * 0.7,
                at(0.0, 0.55, 0.25) + out,
            ],
            0.02,
            7,
            STEEL,
        );
        it.turned(
            (at(0.0, 0.54, 0.25) + out, -Vec3::Y + out * 0.3),
            &[(0.0, 0.012), (0.4, 0.04)],
            6,
            SPRAY,
        );
        orb(it, at(side * 0.1, 0.75, 0.16), cube(0.05), 8, STEEL);
    }
    settle(it);
}

/// Two huts to change in.
pub(crate) fn changing_hut(it: &mut Solid, color: Color) {
    for (side, tone) in [(-1.0_f32, color), (1.0, YELLOW)] {
        let x = side * 0.72;
        slab(it, at(x, 1.1, 0.0), at(1.3, 2.0, 1.4), WHITE);
        for (_, y, number) in each(1, 7) {
            if number % 2 == 0 {
                slab(it, at(x, 1.1 + y * 0.28, 0.0), at(1.32, 0.27, 1.42), tone);
            }
        }
        slab(it, at(x, 0.05, 0.0), at(1.4, 0.1, 1.5), WOOD);
        slab(it, at(x, 1.05, -0.72), at(0.72, 1.75, 0.04), WHITE);
        slab(it, at(x, 1.05, -0.735), at(0.6, 1.6, 0.03), tone);
        orb(it, at(x + 0.22, 1.05, -0.77), cube(0.06), 8, BRASS);
        it.turned(
            (at(x, 1.55, -0.748), -Vec3::Z),
            &[(0.0, 0.1), (0.006, 0.1)],
            14,
            DARK,
        );
        gable(it, at(x, 2.1, 0.0), (1.55, 0.45, 1.6), tone);
    }
    settle(it);
}

/// A wheelchair for sand.
pub(crate) fn sand_wheelchair(it: &mut Solid, color: Color) {
    for side in [-1.0_f32, 1.0] {
        it.turned(
            (at(side * 0.42 - 0.13, 0.24, 0.3), Vec3::X),
            &[(0.0, 0.17), (0.05, 0.24), (0.21, 0.24), (0.26, 0.17)],
            16,
            color,
        );
        it.turned(
            (at(side * 0.28 - 0.08, 0.16, -0.55), Vec3::X),
            &[(0.0, 0.1), (0.04, 0.16), (0.12, 0.16), (0.16, 0.1)],
            14,
            color,
        );
        it.pipe(
            &[
                at(side * 0.27, 1.0, 0.42),
                at(side * 0.27, 0.95, 0.3),
                at(side * 0.27, 0.45, 0.2),
                at(side * 0.27, 0.42, -0.25),
                at(side * 0.24, 0.2, -0.5),
            ],
            0.02,
            7,
            WHITE,
        );
        it.pipe(
            &[
                at(side * 0.29, 0.45, 0.15),
                at(side * 0.29, 0.66, 0.1),
                at(side * 0.29, 0.66, -0.22),
                at(side * 0.28, 0.42, -0.24),
            ],
            0.018,
            7,
            WHITE,
        );
    }
    rod(it, at(-0.42, 0.24, 0.3), at(0.42, 0.24, 0.3), 0.022, WHITE);
    rod(
        it,
        at(-0.3, 0.16, -0.55),
        at(0.3, 0.16, -0.55),
        0.018,
        WHITE,
    );
    cushion(it, at(0.0, 0.46, -0.04), at(0.5, 0.06, 0.46), BLUE);
    turned(it, at(0.0, 0.74, 0.25), (Vec3::X, -0.15), |it| {
        cushion(it, Vec3::ZERO, at(0.5, 0.5, 0.05), BLUE)
    });
    slab(it, at(0.0, 0.12, -0.74), at(0.42, 0.025, 0.2), IRON);
    settle(it);
}

/// A wagon with things for the beach.
pub(crate) fn beach_wagon(it: &mut Solid, color: Color) {
    slab(it, at(0.0, 0.32, 0.0), at(0.52, 0.03, 0.95), IRON);
    for side in [-1.0_f32, 1.0] {
        slab(it, at(side * 0.26, 0.46, 0.0), at(0.02, 0.3, 0.95), color);
        slab(it, at(0.0, 0.46, side * 0.475), at(0.52, 0.3, 0.02), color);
        for z in [-0.34, 0.34] {
            turned(it, at(side * 0.33, 0.15, z), (Vec3::Y, 0.0), |it| {
                wheel(it, Vec3::ZERO, (0.15, 0.11), YELLOW)
            });
        }
    }
    it.pipe(
        &[
            at(0.0, 0.3, -0.48),
            at(0.0, 0.42, -0.75),
            at(0.0, 0.85, -1.05),
        ],
        0.015,
        7,
        IRON,
    );
    rod(it, at(-0.1, 0.85, -1.05), at(0.1, 0.85, -1.05), 0.018, IRON);
    slab(it, at(-0.05, 0.5, -0.24), at(0.36, 0.3, 0.32), RED);
    slab(it, at(-0.05, 0.67, -0.24), at(0.38, 0.05, 0.34), WHITE);
    it.bar(at(0.16, 0.45, 0.42), at(0.16, 1.1, 0.3), 0.06, 9, BLUE);
    orb(it, at(-0.08, 0.66, 0.24), cube(0.34), 12, WHITE);
    it.bar(at(-0.1, 0.48, 0.43), at(0.12, 0.48, 0.43), 0.06, 9, YELLOW);
    settle(it);
}

/// Wetsuits hung up to dry.
pub(crate) fn wetsuit_rail(it: &mut Solid, color: Color) {
    for side in [-1.0_f32, 1.0] {
        rod(
            it,
            at(side * 0.95, 0.0, 0.0),
            at(side * 0.95, 1.85, 0.0),
            0.025,
            color,
        );
        rod(
            it,
            at(side * 0.95, 0.025, -0.32),
            at(side * 0.95, 0.025, 0.32),
            0.025,
            color,
        );
    }
    rod(it, at(-1.0, 1.85, 0.0), at(1.0, 1.85, 0.0), 0.025, color);
    for (x, _, number) in each(3, 1) {
        let (x, trim) = (
            x * 0.58,
            [BLUE, RED, [0.1, 0.5, 0.45, 1.0]][usize::from(number)],
        );
        it.pipe(&[at(x, 1.86, 0.0), at(x, 1.75, 0.0)], 0.007, 5, STEEL);
        cushion(it, at(x, 1.38, 0.0), at(0.36, 0.56, 0.09), DARK);
        cushion(it, at(x, 1.68, 0.0), at(0.16, 0.08, 0.08), trim);
        for side in [-1.0_f32, 1.0] {
            it.pipe(
                &[
                    at(x + side * 0.15, 1.6, 0.0),
                    at(x + side * 0.23, 1.3, 0.0),
                    at(x + side * 0.23, 1.02, 0.0),
                ],
                0.045,
                8,
                DARK,
            );
            it.pipe(
                &[
                    at(x + side * 0.09, 1.15, 0.0),
                    at(x + side * 0.1, 0.8, 0.0),
                    at(x + side * 0.1, 0.42, 0.0),
                ],
                0.06,
                8,
                DARK,
            );
            slab(
                it,
                at(x + side * 0.14, 1.38, -0.045),
                at(0.05, 0.4, 0.012),
                trim,
            );
        }
    }
    settle(it);
}

/// A ring of concrete for a beach fire.
pub(crate) fn beach_fire_ring(it: &mut Solid, color: Color) {
    upright(
        it,
        Vec3::ZERO,
        &[(0.0, 0.75), (0.45, 0.75), (0.45, 0.6), (0.06, 0.6)],
        20,
        color,
    );
    drum(it, at(0.0, 0.05, 0.0), (0.6, 0.06), DARK);
    for (number, (sin, cos, _)) in turns(6).enumerate() {
        it.bar(
            at(sin * 0.4, 0.13, cos * 0.4),
            at(sin * -0.05, 0.42, cos * -0.05),
            0.045,
            7,
            if number % 2 == 0 { COCOA } else { DARK },
        );
    }
    for (x, z) in [(0.2, 0.3), (-0.3, 0.1), (0.1, -0.35)] {
        stone_as(it, at(x, 0.12, z), at(0.16, 0.08, 0.13), (4, 6, 0.3), IRON);
    }
    settle(it);
}

/// A snack bar on the beach.
pub(crate) fn beach_snack_bar(it: &mut Solid, color: Color) {
    slab(it, at(0.0, 0.08, 0.0), at(2.9, 0.16, 2.3), WOOD);
    for (x, z) in corners(1.2, 0.85) {
        rod(it, at(x, 0.1, z), at(x, 2.4, z), 0.07, WOOD);
    }
    slab(it, at(0.0, 0.65, -0.85), at(2.4, 1.0, 0.1), color);
    for side in [-1.0_f32, 1.0] {
        slab(it, at(side * 1.2, 0.65, 0.0), at(0.1, 1.0, 1.7), color);
    }
    slab(it, at(0.0, 1.35, 0.85), at(2.4, 2.1, 0.08), WOOD);
    slab(it, at(0.0, 1.18, -0.95), at(2.7, 0.07, 0.5), WOOD);
    for (x, _, number) in each(8, 1) {
        for (y, out) in [(1.5, 0), (1.85, 2)] {
            upright(
                it,
                at(x * 0.24, y, 0.72),
                &[(0.0, 0.035), (0.14, 0.035), (0.18, 0.014), (0.24, 0.014)],
                8,
                gay(number + out),
            );
        }
    }
    for y in [1.48, 1.83] {
        slab(it, at(0.0, y, 0.72), at(2.1, 0.03, 0.18), WHITE);
    }
    for (low, high, wide, to) in [(2.25, 2.75, 1.0, 0.62), (2.65, 3.25, 0.66, 0.05)] {
        let rim = |share: f32, y: f32| {
            [
                at(-1.75 * share, y, -1.4 * share),
                at(1.75 * share, y, -1.4 * share),
                at(1.75 * share, y, 1.4 * share),
                at(-1.75 * share, y, 1.4 * share),
            ]
        };
        let (a, b) = (rim(wide, low), rim(to, high));
        for step in 0..4 {
            let next = (step + 1) % 4;
            two_sided(
                it,
                &[a[step], a[next], b[next], b[step]],
                shade(CRUST, 1.0 + 0.1 * (step % 2) as f32),
            );
        }
    }
    for x in [-0.8, 0.0, 0.8] {
        rod(it, at(x, 0.16, -1.35), at(x, 0.85, -1.35), 0.035, IRON);
        drum(it, at(x, 0.85, -1.35), (0.18, 0.06), YELLOW);
    }
    slab(it, at(0.0, 0.68, -0.91), at(1.5, 0.4, 0.03), WHITE);
    settle(it);
}

/// A fence that holds the sand.
pub(crate) fn sand_fence(it: &mut Solid, color: Color) {
    for (x, _, _) in each(4, 1) {
        rod(
            it,
            at(x * 0.95, 0.0, 0.03),
            at(x * 0.95, 1.25, 0.03),
            0.035,
            WALNUT,
        );
    }
    for (x, _, number) in each(30, 1) {
        let lean = 0.03 * (f32::from(number) * 1.7).sin();
        turned(it, at(x * 0.1, 0.56 + lean, 0.0), (Vec3::Z, lean), |it| {
            it.block(
                Vec3::ZERO,
                at(0.045, 1.1, 0.012),
                shade(color, 0.85 + 0.08 * f32::from(number % 4)),
            )
        });
    }
    for y in [0.25, 0.6, 0.95] {
        rod(it, at(-1.5, y, 0.0), at(1.5, y, 0.0), 0.009, IRON);
    }
    settle(it);
}

/// A mat to walk over the sand on.
pub(crate) fn boardwalk_mat(it: &mut Solid, color: Color) {
    for (_, z, number) in each(1, 10) {
        slab(
            it,
            at(0.0, 0.02, z * 0.3),
            at(1.5, 0.04, 0.285),
            if number % 2 == 0 {
                color
            } else {
                shade(color, 0.85)
            },
        );
    }
    for side in [-1.0_f32, 1.0] {
        slab(it, at(side * 0.73, 0.027, 0.0), at(0.05, 0.04, 3.0), YELLOW);
    }
    it.bar(at(-0.75, 0.2, 1.62), at(0.75, 0.2, 1.62), 0.2, 14, color);
    settle(it);
}

/// A tractor that cleans the sand.
pub(crate) fn beach_tractor(it: &mut Solid, color: Color) {
    for side in [-1.0_f32, 1.0] {
        turned(it, at(side * 0.75, 0.68, 0.5), (Vec3::Y, 0.0), |it| {
            wheel(it, Vec3::ZERO, (0.68, 0.38), color)
        });
        turned(it, at(side * 0.62, 0.42, -1.15), (Vec3::Y, 0.0), |it| {
            wheel(it, Vec3::ZERO, (0.42, 0.26), color)
        });
        slab(it, at(side * 0.72, 1.4, 0.45), at(0.42, 0.06, 1.15), color);
        for z in [-0.1, 0.95] {
            rod(
                it,
                at(side * 0.5, 1.35, z),
                at(side * 0.5, 2.5, z),
                0.035,
                IRON,
            );
        }
    }
    it.bevelled(at(0.0, 1.05, -0.95), at(0.72, 0.65, 1.5), 0.06, color);
    label(it, (0.0, 1.05), -1.703, (0.55, 0.42), DARK);
    for x in [-0.22, 0.22] {
        label(it, (x, 1.28), -1.706, (0.13, 0.1), WHITE);
    }
    slab(it, at(0.0, 0.75, 0.3), at(0.7, 0.5, 1.3), IRON);
    slab(it, at(0.0, 2.54, 0.42), at(1.2, 0.08, 1.3), WHITE);
    cushion(it, at(0.0, 1.15, 0.55), at(0.48, 0.14, 0.45), DARK);
    cushion(it, at(0.0, 1.45, 0.78), at(0.48, 0.5, 0.12), DARK);
    ring(it, at(0.0, 1.5, 0.02), at(0.0, 0.8, 0.5), 0.19, 0.018, DARK);
    rod(it, at(0.28, 1.3, -1.2), at(0.28, 2.1, -1.2), 0.035, IRON);
    slab(it, at(0.0, 0.6, 1.9), at(1.9, 0.75, 1.2), shade(color, 0.9));
    rod(it, at(0.0, 0.6, 0.9), at(0.0, 0.6, 1.4), 0.06, IRON);
    for (x, _, _) in each(12, 1) {
        rod(
            it,
            at(x * 0.15, 0.3, 2.45),
            at(x * 0.15, 0.0, 2.62),
            0.014,
            STEEL,
        );
    }
    settle(it);
}

/// Painted drums for litter.
pub(crate) fn beach_bins(it: &mut Solid, color: Color) {
    for (x, tone, band) in [(-0.36, color, WHITE), (0.36, GREEN, YELLOW)] {
        upright(
            it,
            at(x, 0.0, 0.0),
            &[
                (0.0, 0.28),
                (0.02, 0.3),
                (0.28, 0.3),
                (0.3, 0.31),
                (0.58, 0.3),
                (0.86, 0.3),
                (0.88, 0.31),
                (0.88, 0.28),
                (0.72, 0.27),
            ],
            18,
            tone,
        );
        upright(
            it,
            at(x, 0.38, 0.0),
            &[(0.0, 0.308), (0.14, 0.308)],
            18,
            band,
        );
        orb(
            it,
            at(x, 0.8, 0.0),
            at(0.5, 0.18, 0.5),
            9,
            if x > 0.0 { WHITE } else { IRON },
        );
    }
    slab(it, at(0.0, 0.6, 0.0), at(0.08, 1.2, 0.08), WOOD);
    slab(it, at(0.0, 1.3, -0.05), at(0.5, 0.3, 0.03), WHITE);
    label(it, (0.0, 1.3), -0.067, (0.36, 0.16), GREEN);
    settle(it);
}

/// A first aid hut.
pub(crate) fn first_aid_hut(it: &mut Solid, color: Color) {
    slab(it, at(0.0, 0.08, 0.0), at(2.3, 0.16, 2.1), WOOD);
    slab(it, at(0.0, 1.2, 0.1), at(2.0, 2.1, 1.7), color);
    gable(it, at(0.0, 2.25, 0.05), (2.35, 0.55, 2.0), RED);
    slab(it, at(-0.5, 1.08, -0.76), at(0.75, 1.85, 0.05), WOOD);
    slab(it, at(0.48, 1.45, -0.76), at(0.75, 0.75, 0.04), BLUE);
    label(it, (0.48, 1.45), -0.783, (0.64, 0.64), DARK);
    slab(it, at(0.48, 1.02, -0.85), at(0.85, 0.05, 0.25), WOOD);
    for (wide, high) in [(0.12, 0.4), (0.4, 0.12)] {
        slab(
            it,
            at(-0.5, 1.45, -0.79),
            at(wide, high, if wide > high { 0.012 } else { 0.014 }),
            RED,
        );
    }
    for side in [-1.0_f32, 1.0] {
        label_side(it, side * 1.003, (1.3, 0.1), (0.9, 0.25), RED);
        label_side(it, side * 1.004, (1.3, 0.1), (0.25, 0.9), RED);
    }
    settle(it);
}

/// Lockers for swimmers.
pub(crate) fn beach_locker_wall(it: &mut Solid, color: Color) {
    slab(it, at(0.0, 0.05, 0.0), at(1.9, 0.1, 0.55), CONCRETE);
    slab(it, at(0.0, 0.95, 0.0), at(1.84, 1.7, 0.5), WHITE);
    for (x, y, number) in each(5, 4) {
        let tone = if (number + number / 5) % 2 == 0 {
            color
        } else {
            YELLOW
        };
        slab(
            it,
            at(x * 0.36, 0.95 + y * 0.42, -0.25),
            at(0.34, 0.39, 0.03),
            tone,
        );
        label(
            it,
            (x * 0.36 + 0.11, 0.95 + y * 0.42),
            -0.267,
            (0.04, 0.07),
            IRON,
        );
        label(
            it,
            (x * 0.36 - 0.06, 1.05 + y * 0.42),
            -0.267,
            (0.09, 0.05),
            WHITE,
        );
    }
    slab(it, at(0.0, 1.85, -0.05), at(2.0, 0.07, 0.75), BLUE);
    settle(it);
}
