//! Decorations of feasts round the world.

use super::bits::{
    BLUE, BRASS, CONCRETE, DARK, GREEN, LEAF, RED, YELLOW, blades, cube, drum, each, gay, label,
    leaf, orb, ring, rod, settle, slab, thick_leaf, turned, turns, two_sided, upright,
};
use super::parts::{PINK, VIOLET, strewn, words};
use super::{IRON, STEEL, WHITE, WOOD, at};
use crate::solid::{Color, Solid};
use ow_math::Vec3;
use std::f32::consts::TAU;

/// The head of a dancing lion.
pub(crate) fn lion_dance_head(it: &mut Solid, color: Color) {
    it.bevelled(at(0.0, 0.6, 0.0), at(0.95, 0.72, 0.8), 0.22, color);
    it.bevelled(at(0.0, 0.25, -0.12), at(0.8, 0.14, 0.72), 0.06, color);
    label(it, (0.0, 0.34), -0.35, (0.6, 0.12), DARK);
    for (x, _, _) in each(7, 1) {
        slab(it, at(x * 0.09, 0.335, -0.44), at(0.07, 0.06, 0.03), WHITE);
    }
    for side in [-1.0_f32, 1.0] {
        orb(it, at(side * 0.24, 0.78, -0.37), cube(0.25), 12, WHITE);
        orb(
            it,
            at(side * 0.24, 0.78, -0.47),
            at(0.12, 0.12, 0.08),
            10,
            DARK,
        );
        ring(
            it,
            at(side * 0.24, 0.78, -0.38),
            Vec3::Z,
            0.15,
            0.035,
            YELLOW,
        );
        for step in 0..5_u8 {
            let up = f32::from(step);
            orb(
                it,
                at(side * (0.12 + up * 0.07), 0.98 + 0.02 * up, -0.36),
                cube(0.1),
                6,
                WHITE,
            );
        }
        thick_leaf(
            it,
            at(side * 0.44, 0.85, 0.0),
            at(side * 0.78, 1.02, -0.05),
            0.26,
            YELLOW,
        );
        for step in 0..5_u8 {
            orb(
                it,
                at(
                    side * 0.47,
                    0.42 + 0.09 * f32::from(step),
                    -0.2 + 0.1 * f32::from(step),
                ),
                cube(0.15),
                6,
                WHITE,
            );
        }
    }
    it.turned(
        (at(0.0, 0.94, -0.1), at(0.0, 1.0, -0.15)),
        &[(0.0, 0.1), (0.1, 0.08), (0.3, 0.01)],
        10,
        GREEN,
    );
    orb(it, at(0.0, 0.58, -0.44), at(0.24, 0.16, 0.18), 10, GREEN);
    it.turned(
        (at(0.0, 0.94, -0.36), -Vec3::Z),
        &[(0.0, 0.07), (0.03, 0.07)],
        14,
        STEEL,
    );
    for (x, _, number) in each(9, 1) {
        leaf(
            it,
            at(x * 0.085, 0.2, -0.46),
            at(x * 0.095, 0.0, -0.5),
            0.09,
            if number % 2 == 0 { WHITE } else { YELLOW },
        );
    }
    for step in 0..5_u8 {
        let back = 0.35 + 0.18 * f32::from(step);
        let tone = [YELLOW, color, GREEN, color, YELLOW][usize::from(step)];
        it.turned(
            (at(0.0, 0.55 - 0.03 * f32::from(step), back), Vec3::Z),
            &[(0.0, 0.4), (0.09, 0.44), (0.18, 0.38)],
            12,
            tone,
        );
    }
    settle(it);
}

/// Red paper lanterns on a line.
pub(crate) fn paper_lantern_string(it: &mut Solid, color: Color) {
    for x in [-1.9, 1.9] {
        rod(it, at(x, 0.0, 0.0), at(x, 2.7, 0.0), 0.03, WOOD);
        upright(it, at(x, 0.0, 0.0), &[(0.0, 0.2), (0.18, 0.16)], 12, IRON);
    }
    let place = |step: f32| {
        let x = step / 5.0 - 1.0;
        at(x * 1.9, 2.35 + 0.32 * x * x, 0.0)
    };
    for step in 0..10_u8 {
        it.bar(
            place(f32::from(step)),
            place(f32::from(step) + 1.0),
            0.007,
            4,
            DARK,
        );
    }
    for step in [1.0, 3.0, 5.0, 7.0, 9.0] {
        let top = place(step);
        drum(it, top - Vec3::Y * 0.1, (0.06, 0.03), BRASS);
        it.turned(
            (top - Vec3::Y * 0.4, Vec3::Y),
            &[
                (0.0, 0.06),
                (0.06, 0.15),
                (0.15, 0.19),
                (0.24, 0.15),
                (0.3, 0.06),
            ],
            12,
            color,
        );
        drum(it, top - Vec3::Y * 0.43, (0.06, 0.03), BRASS);
        for (sin, cos, _) in turns(3) {
            rod(
                it,
                top + at(sin * 0.02, -0.43, cos * 0.02),
                top + at(sin * 0.035, -0.62, cos * 0.035),
                0.006,
                YELLOW,
            );
        }
        rod(it, top, top - Vec3::Y * 0.08, 0.005, DARK);
    }
}

/// Rockets and a box of fireworks.
pub(crate) fn fireworks_rack(it: &mut Solid, color: Color) {
    it.bevelled(at(0.0, 0.16, 0.0), at(0.5, 0.32, 0.4), 0.01, color);
    words(it, at(0.0, 0.2, -0.204), 0.13, "BOOM", YELLOW);
    for (sin, cos, number) in turns(8) {
        if number % 2 == 0 {
            label(
                it,
                (sin * 0.17, 0.08 + cos * 0.02),
                -0.203,
                (0.05, 0.05),
                YELLOW,
            );
        }
    }
    for (x, z, number) in each(4, 3) {
        drum(it, at(x * 0.11, 0.32, z * 0.11), (0.045, 0.05), gay(number));
    }
    for (x, tone) in [(-0.45, BLUE), (-0.55, YELLOW), (0.45, GREEN), (0.57, PINK)] {
        upright(
            it,
            at(x, 0.0, 0.05),
            &[(0.0, 0.05), (0.26, 0.05), (0.26, 0.04), (0.03, 0.04)],
            9,
            GREEN,
        );
        rod(it, at(x, 0.02, 0.05), at(x, 0.75, 0.05), 0.007, WOOD);
        upright(
            it,
            at(x, 0.5, 0.025),
            &[(0.0, 0.032), (0.24, 0.032), (0.24, 0.045), (0.34, 0.003)],
            10,
            tone,
        );
        drum(it, at(x, 0.57, 0.025), (0.0335, 0.05), WHITE);
    }
}

/// Large painted eggs in grass.
pub(crate) fn painted_eggs(it: &mut Solid, color: Color) {
    for (x, z, size, tone, band, lean) in [
        (-0.5, 0.05, 0.6, color, WHITE, 0.15_f32),
        (0.05, 0.15, 0.8, PINK, YELLOW, -0.08),
        (0.55, 0.0, 0.52, YELLOW, VIOLET, -0.25),
        (0.15, -0.38, 0.36, GREEN, WHITE, 0.3),
    ] {
        turned(it, at(x, 0.0, z), (Vec3::Z, lean), |it| {
            let rims = [
                (0.0, 0.1),
                (0.05, 0.2),
                (0.16, 0.31),
                (0.32, 0.36),
                (0.5, 0.34),
                (0.7, 0.26),
                (0.88, 0.14),
                (0.97, 0.05),
            ]
            .map(|(up, out)| (up * size, out * size));
            upright(it, Vec3::ZERO, &rims, 16, tone);
            for (up, out) in [(0.32, 0.365), (0.6, 0.31)] {
                it.turned(
                    (at(0.0, up * size - 0.02, 0.0), Vec3::Y),
                    &[(0.0, out * size), (0.04, out * size)],
                    16,
                    band,
                );
            }
            for (sin, cos, _) in turns(8) {
                orb(
                    it,
                    at(sin * 0.345 * size, 0.46 * size, cos * 0.345 * size),
                    cube(0.09 * size),
                    4,
                    band,
                );
            }
        });
    }
    for number in 0..14_u8 {
        let (a, b) = strewn(number);
        blades(
            it,
            at(a * 1.5 - 0.75, 0.0, b * 0.9 - 0.45),
            4,
            (0.05, 0.2),
            0.025,
            LEAF,
        );
    }
    settle(it);
}

/// An arch of roses like a heart.
pub(crate) fn heart_arch(it: &mut Solid, color: Color) {
    let place = |step: u8| {
        let turn = f32::from(step) / 40.0 * TAU;
        let (sin, cos) = turn.sin_cos();
        let y =
            13.0 * cos - 5.0 * (2.0 * turn).cos() - 2.0 * (3.0 * turn).cos() - (4.0 * turn).cos();
        at(16.0 * sin * sin * sin * 0.075, 1.38 + y * 0.075, 0.0)
    };
    for step in 0..40_u8 {
        let tone = [color, PINK, WHITE, color][usize::from(step % 4)];
        let sway = if step % 2 == 0 { -0.06 } else { 0.05 };
        it.bar(place(step), place(step + 1), 0.03, 5, LEAF);
        orb(it, place(step) + at(0.0, 0.0, sway), cube(0.17), 6, tone);
        let (a, b) = (f32::from(step) * 2.1).sin_cos();
        leaf(
            it,
            place(step),
            place(step) + at(a * 0.15, b * 0.15, -sway * 2.0),
            0.08,
            LEAF,
        );
    }
    slab(it, at(0.0, 0.05, 0.0), at(1.0, 0.1, 0.5), WHITE);
    settle(it);
}

/// Small flags on a line.
pub(crate) fn flag_bunting(it: &mut Solid, color: Color) {
    for x in [-2.0, 2.0] {
        rod(it, at(x, 0.0, 0.0), at(x, 2.5, 0.0), 0.025, WOOD);
        upright(
            it,
            at(x, 0.0, 0.0),
            &[(0.0, 0.18), (0.16, 0.14)],
            12,
            CONCRETE,
        );
    }
    let place = |step: u8| {
        let x = f32::from(step) / 14.0 * 2.0 - 1.0;
        at(x * 2.0, 2.05 + 0.4 * x * x, 0.0)
    };
    for step in 0..14_u8 {
        let (a, b) = (place(step), place(step + 1));
        it.bar(a, b, 0.006, 4, DARK);
        let sway = if step % 2 == 0 { 0.05 } else { -0.04 };
        two_sided(
            it,
            &[
                a + (b - a) * 0.1,
                b - (b - a) * 0.1,
                (a + b) * 0.5 + at(0.0, -0.3, sway),
            ],
            [color, WHITE, RED][usize::from(step % 3)],
        );
    }
}
