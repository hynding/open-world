//! What stands on a roof or hangs at the front of a shop.

use super::bits::{
    BLUE, BRASS, CREAM, DARK, PANE, RED, YELLOW, corners, cube, drum, each, label, orb, ring, rod,
    settle, slab, turned, turns, upright,
};
use super::parts::{drawn, oblong, polygon, words};
use super::{IRON, STEEL, WHITE, at};
use crate::glow::GLOW;
use crate::solid::{Color, Solid, shade};
use ow_math::Vec3;
use std::f32::consts::{FRAC_PI_2, PI};

/// A sign that hangs over a door.
pub(crate) fn hanging_shop_sign(it: &mut Solid, color: Color) {
    slab(it, at(0.0, 1.05, 0.0), at(0.1, 0.34, 0.03), IRON);
    rod(it, at(0.0, 1.1, 0.0), at(0.0, 1.1, -1.0), 0.016, IRON);
    it.pipe(
        &[at(0.0, 0.95, 0.0), at(0.0, 0.98, -0.25), at(0.0, 1.1, -0.5)],
        0.01,
        6,
        IRON,
    );
    orb(it, at(0.0, 1.1, -1.02), cube(0.05), 8, BRASS);
    for z in [-0.25, -0.8] {
        rod(it, at(0.0, 0.86, z), at(0.0, 1.1, z), 0.006, IRON);
    }
    turned(it, at(0.0, 0.45, -0.53), (Vec3::Y, FRAC_PI_2), |it| {
        it.plate(Vec3::ZERO, &polygon(24, 0.42, 0.0), 0.05, (color, BRASS));
        for side in [0.0, PI] {
            turned(it, Vec3::ZERO, (Vec3::Y, side), |it| {
                words(it, at(0.0, 0.08, -0.027), 0.15, "OPEN", CREAM);
                words(it, at(0.0, -0.13, -0.027), 0.08, "DAILY", CREAM);
            });
        }
    });
    settle(it);
}

/// A striped barber pole.
pub(crate) fn barber_pole(it: &mut Solid, color: Color) {
    drum(it, at(0.0, 0.0, 0.0), (0.12, 0.06), STEEL);
    drum(it, at(0.0, 0.06, 0.0), (0.085, 0.6), WHITE);
    for strand in 0..3_u8 {
        let tone = if strand == 1 { BLUE } else { color };
        for step in 0..22_u8 {
            let place = |step: f32| {
                let (sin, cos) = (step * 0.3 + f32::from(strand) * 2.094).sin_cos();
                (
                    at(sin * 0.087, 0.07 + step * 0.0264, cos * 0.087),
                    at(sin, 0.0, cos),
                )
            };
            let ((a, out), (b, _)) = (place(f32::from(step)), place(f32::from(step) + 1.0));
            let wide = Vec3::Y * 0.07;
            let clip = |it: Vec3| at(it.x, it.y.clamp(0.07, 0.65), it.z);
            it.face_from(
                a - out,
                &[clip(a), clip(b), clip(b + wide), clip(a + wide)],
                tone,
            );
        }
    }
    drum(it, at(0.0, 0.66, 0.0), (0.12, 0.05), STEEL);
    orb(it, at(0.0, 0.79, 0.0), cube(0.2), 14, GLOW);
    slab(it, at(0.0, 0.36, 0.12), at(0.05, 0.5, 0.06), STEEL);
}

/// A neon sign that says open.
pub(crate) fn neon_open_sign(it: &mut Solid, color: Color) {
    it.bevelled(at(0.0, 0.25, 0.03), at(1.0, 0.46, 0.03), 0.01, DARK);
    words(it, at(0.0, 0.25, 0.012), 0.22, "OPEN", color);
    let path: Vec<Vec3> = oblong(0.9, 0.38)
        .iter()
        .map(|(x, y)| at(*x, 0.25 + y, 0.005))
        .collect();
    it.hoop(&path, 0.009, 6, [0.1, 0.55, 1.0, 1.0]);
    for x in [-0.35, 0.35] {
        rod(it, at(x, 0.46, 0.03), at(x, 0.72, 0.03), 0.004, STEEL);
    }
    settle(it);
}

/// A wooden water tank on legs.
pub(crate) fn roof_water_tank(it: &mut Solid, color: Color) {
    for (x, z) in corners(0.95, 0.95) {
        slab(it, at(x, 0.8, z), at(0.14, 1.6, 0.14), IRON);
        rod(it, at(x, 0.15, z), at(-x, 1.45, z), 0.022, IRON);
        rod(it, at(x, 0.15, z), at(x, 1.45, -z), 0.022, IRON);
    }
    for z in [-0.9, -0.3, 0.3, 0.9] {
        slab(it, at(0.0, 1.66, z), at(2.3, 0.13, 0.13), IRON);
    }
    for (sin, cos, number) in turns(24) {
        turned(
            it,
            at(sin * 1.16, 2.85, cos * 1.16),
            (Vec3::Y, sin.atan2(cos)),
            |it| {
                it.block(
                    Vec3::ZERO,
                    at(0.3, 2.2, 0.06),
                    shade(color, 0.85 + 0.1 * f32::from(number * 5 % 4)),
                );
            },
        );
    }
    for up in [1.95, 2.35, 2.75, 3.2, 3.7] {
        ring(it, at(0.0, up, 0.0), Vec3::Y, 1.2, 0.016, STEEL);
    }
    upright(
        it,
        at(0.0, 3.9, 0.0),
        &[(0.0, 1.34), (0.04, 1.34), (0.75, 0.08), (0.85, 0.04)],
        20,
        [0.2, 0.18, 0.16, 1.0],
    );
    it.pipe(&[at(0.0, 1.8, 0.0), at(0.0, 0.0, 0.0)], 0.07, 9, STEEL);
    for step in 0..12_u8 {
        rod(
            it,
            at(-0.16, 1.7 + 0.19 * f32::from(step), -1.3),
            at(0.16, 1.7 + 0.19 * f32::from(step), -1.3),
            0.011,
            STEEL,
        );
    }
    for x in [-0.17, 0.17] {
        rod(it, at(x, 0.0, -1.3), at(x, 3.95, -1.3), 0.016, STEEL);
    }
}

/// A weather vane with a rooster.
pub(crate) fn weather_vane(it: &mut Solid, color: Color) {
    rod(it, Vec3::ZERO, at(0.0, 1.1, 0.0), 0.014, IRON);
    upright(
        it,
        Vec3::ZERO,
        &[(0.0, 0.1), (0.03, 0.09), (0.06, 0.02)],
        12,
        IRON,
    );
    orb(it, at(0.0, 0.55, 0.0), cube(0.1), 10, BRASS);
    for (turn, letter) in [(0.0, "N"), (FRAC_PI_2, "E"), (PI, "S"), (-FRAC_PI_2, "W")] {
        turned(it, at(0.0, 0.4, 0.0), (Vec3::Y, turn), |it| {
            rod(it, Vec3::ZERO, at(0.0, 0.0, -0.33), 0.008, IRON);
            words(it, at(0.0, 0.0, -0.34), 0.11, letter, BRASS);
            turned(it, at(0.0, 0.0, -0.335), (Vec3::Y, PI), |it| {
                words(it, Vec3::ZERO, 0.11, letter, BRASS)
            });
        });
    }
    rod(it, at(-0.42, 0.8, 0.0), at(0.42, 0.8, 0.0), 0.01, IRON);
    it.plate(
        at(0.45, 0.8, 0.0),
        &[(-0.06, -0.06), (0.1, 0.0), (-0.06, 0.06)],
        0.012,
        (color, color),
    );
    it.plate(
        at(-0.42, 0.8, 0.0),
        &[(-0.12, -0.08), (0.08, -0.02), (0.08, 0.02), (-0.12, 0.08)],
        0.012,
        (color, color),
    );
    it.plate(
        at(0.0, 1.05, 0.0),
        &[
            (-0.16, -0.06),
            (-0.04, -0.14),
            (0.1, -0.12),
            (0.17, -0.02),
            (0.16, 0.06),
            (0.02, 0.03),
            (-0.12, 0.06),
        ],
        0.016,
        (color, color),
    );
    it.plate(
        at(0.17, 1.15, 0.0),
        &[
            (-0.05, -0.1),
            (0.05, -0.08),
            (0.06, 0.02),
            (0.02, 0.07),
            (-0.04, 0.03),
        ],
        0.016,
        (color, color),
    );
    it.plate(
        at(0.18, 1.24, 0.0),
        &[(-0.04, -0.02), (0.04, -0.02), (0.05, 0.05), (-0.02, 0.04)],
        0.012,
        (RED, RED),
    );
    it.plate(
        at(0.26, 1.15, 0.0),
        &[(-0.03, -0.02), (0.04, 0.0), (-0.03, 0.02)],
        0.012,
        (YELLOW, YELLOW),
    );
    it.plate(
        at(-0.21, 1.14, 0.0),
        &[
            (0.09, -0.12),
            (0.06, 0.05),
            (-0.05, 0.16),
            (-0.13, 0.08),
            (-0.1, -0.06),
        ],
        0.014,
        (shade(color, 1.4), color),
    );
}

/// An aerial for television.
pub(crate) fn roof_aerial(it: &mut Solid, color: Color) {
    for (sin, cos, _) in turns(3) {
        rod(
            it,
            at(0.0, 0.5, 0.0),
            at(sin * 0.4, 0.0, cos * 0.4),
            0.012,
            color,
        );
    }
    rod(it, Vec3::ZERO, at(0.0, 2.3, 0.0), 0.02, color);
    rod(it, at(0.0, 2.15, -0.9), at(0.0, 2.15, 0.7), 0.014, color);
    for step in 0..10_u8 {
        let share = f32::from(step);
        let half = 0.22 + share * 0.05;
        rod(
            it,
            at(-half, 2.15, -0.85 + share * 0.16),
            at(half, 2.15, -0.85 + share * 0.16),
            0.007,
            color,
        );
    }
    for up in [-0.25, -0.12, 0.12, 0.25] {
        rod(
            it,
            at(-0.3, 2.15 + up, 0.68 + up.abs() * 0.3),
            at(0.3, 2.15 + up, 0.68 + up.abs() * 0.3),
            0.007,
            color,
        );
    }
    it.pipe(
        &[at(0.03, 2.1, 0.0), at(0.03, 1.2, 0.02), at(0.03, 0.1, 0.02)],
        0.007,
        5,
        DARK,
    );
    settle(it);
}

/// A window in a roof.
pub(crate) fn roof_skylight(it: &mut Solid, color: Color) {
    slab(it, at(0.0, 0.1, 0.0), at(1.2, 0.2, 1.0), color);
    upright(it, at(0.0, 0.2, 0.0), &[(0.0, 0.1), (0.01, 0.1)], 4, color);
    let (x, z, up) = (0.54, 0.44, 0.2);
    let ridge = [at(-0.25, 0.5, 0.0), at(0.25, 0.5, 0.0)];
    let foot = [at(-x, up, -z), at(x, up, -z), at(x, up, z), at(-x, up, z)];
    let heart = at(0.0, 0.1, 0.0);
    it.face_from(heart, &[foot[0], foot[1], ridge[1], ridge[0]], PANE);
    it.face_from(
        heart,
        &[foot[2], foot[3], ridge[0], ridge[1]],
        shade(PANE, 1.1),
    );
    it.face_from(heart, &[foot[1], foot[2], ridge[1]], shade(PANE, 0.9));
    it.face_from(heart, &[foot[3], foot[0], ridge[0]], shade(PANE, 0.9));
    rod(it, ridge[0], ridge[1], 0.02, color);
    for (from, to) in [(0, 0), (1, 1), (2, 1), (3, 0)] {
        rod(it, foot[from], ridge[to], 0.018, color);
    }
    for z in [-1.0, 1.0] {
        for x in [-0.18, 0.18] {
            rod(it, at(x * 1.6, up, z * 0.44), at(x, 0.5, 0.0), 0.012, color);
        }
    }
}

/// A large machine for a flat roof.
pub(crate) fn roof_fan_box(it: &mut Solid, color: Color) {
    for z in [-0.6, 0.6] {
        slab(it, at(0.0, 0.08, z), at(2.5, 0.16, 0.14), IRON);
    }
    it.bevelled(at(0.0, 0.75, 0.0), at(2.4, 1.2, 1.5), 0.03, color);
    slab(
        it,
        at(0.0, 1.37, 0.0),
        at(2.46, 0.05, 1.56),
        shade(color, 0.85),
    );
    for x in [-0.6, 0.6] {
        upright(
            it,
            at(x, 1.38, 0.0),
            &[(0.0, 0.5), (0.16, 0.47)],
            20,
            shade(color, 0.8),
        );
        drum(it, at(x, 1.53, 0.0), (0.43, 0.02), DARK);
        for (sin, cos, _) in turns(8) {
            rod(
                it,
                at(x, 1.57, 0.0),
                at(x + sin * 0.46, 1.57, cos * 0.46),
                0.008,
                STEEL,
            );
        }
        for radius in [0.16, 0.3, 0.45] {
            ring(it, at(x, 1.57, 0.0), Vec3::Y, radius, 0.008, STEEL);
        }
    }
    for (x, _, _) in each(3, 1) {
        label(it, (x * 0.76, 0.75), -0.752, (0.68, 1.0), shade(color, 0.9));
        for (_, y, _) in each(1, 9) {
            it.block(
                at(x * 0.76, 0.75 + y * 0.1, -0.758),
                at(0.6, 0.04, 0.012),
                DARK,
            );
        }
    }
    it.bevelled(
        at(1.35, 0.7, 0.3),
        at(0.3, 0.6, 0.6),
        0.02,
        shade(color, 1.1),
    );
    settle(it);
}

/// A clock that stands out from a wall.
pub(crate) fn wall_clock_sign(it: &mut Solid, color: Color) {
    slab(it, at(0.0, 0.62, 0.0), at(0.14, 0.7, 0.04), color);
    it.pipe(
        &[at(0.0, 0.9, 0.0), at(0.0, 1.05, -0.2), at(0.0, 1.05, -0.45)],
        0.02,
        7,
        color,
    );
    rod(it, at(0.0, 0.36, 0.0), at(0.0, 0.5, -0.3), 0.014, color);
    rod(it, at(0.0, 0.95, -0.5), at(0.0, 1.07, -0.5), 0.02, color);
    turned(it, at(0.0, 0.6, -0.5), (Vec3::Y, FRAC_PI_2), |it| {
        it.turned(
            (at(0.0, 0.0, 0.1), -Vec3::Z),
            &[(0.0, 0.33), (0.02, 0.37), (0.18, 0.37), (0.2, 0.33)],
            26,
            color,
        );
        for side in [0.0, PI] {
            turned(it, Vec3::ZERO, (Vec3::Y, side), |it| {
                it.turned(
                    (at(0.0, 0.0, -0.1), -Vec3::Z),
                    &[(0.0, 0.3), (0.006, 0.3)],
                    26,
                    GLOW,
                );
                for (sin, cos, _) in turns(12) {
                    drawn(
                        it,
                        at(0.0, 0.0, -0.108),
                        &[(sin * 0.24, cos * 0.24), (sin * 0.27, cos * 0.27)],
                        0.018,
                        DARK,
                    );
                }
                drawn(
                    it,
                    at(0.0, 0.0, -0.11),
                    &[(0.0, 0.0), (-0.1, 0.1)],
                    0.024,
                    DARK,
                );
                drawn(
                    it,
                    at(0.0, 0.0, -0.112),
                    &[(0.0, 0.0), (0.12, 0.17)],
                    0.016,
                    DARK,
                );
            });
        }
    });
    settle(it);
}
