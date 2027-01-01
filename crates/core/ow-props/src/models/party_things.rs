//! What a party for children needs.

use super::bits::{
    BLUE, CONCRETE, CREAM, DARK, GREEN, ORANGE, RED, YELLOW, bowl, corners, cube, dish, drum, each,
    gable, gay, label, orb, rod, settle, slab, spoked, stone_as, turns, two_sided, upright,
};
use super::parts::{PINK, VIOLET, cloth_table, words};
use super::{IRON, STEEL, WHITE, at};
use crate::glow::{GLOW, PARTY_LIGHTS};
use crate::solid::{Color, Solid, shade};
use ow_math::Vec3;
use std::f32::consts::PI;

/// A castle to jump in.
pub(crate) fn bounce_castle(it: &mut Solid, color: Color) {
    it.bevelled(at(0.0, 0.25, 0.0), at(3.6, 0.5, 3.4), 0.18, YELLOW);
    for (_, z, number) in each(1, 7) {
        if number % 2 == 0 {
            it.turned(
                (at(-1.45, 0.44, z * 0.42), Vec3::X),
                &[(0.0, 0.1), (2.9, 0.1)],
                8,
                BLUE,
            );
        }
    }
    for (x, z) in corners(1.6, 1.5) {
        upright(
            it,
            at(x, 0.1, z),
            &[(0.0, 0.24), (0.1, 0.3), (2.0, 0.3), (2.1, 0.24)],
            14,
            color,
        );
        upright(
            it,
            at(x, 2.12, z),
            &[(0.0, 0.36), (0.08, 0.36), (0.75, 0.02)],
            14,
            BLUE,
        );
        for up in [0.75, 1.3, 1.85] {
            it.turned(
                (at(x, up, z), Vec3::Y),
                &[(0.0, 0.3), (0.05, 0.34), (0.1, 0.3)],
                14,
                YELLOW,
            );
        }
    }
    for x in [-1.6, 1.6] {
        for row in 0..4_u8 {
            it.turned(
                (at(x, 0.62 + 0.28 * f32::from(row), -1.3), Vec3::Z),
                &[(0.0, 0.15), (2.6, 0.15)],
                9,
                if row % 2 == 0 { GREEN } else { YELLOW },
            );
        }
    }
    for row in 0..5_u8 {
        it.turned(
            (at(-1.35, 0.62 + 0.28 * f32::from(row), 1.5), Vec3::X),
            &[(0.0, 0.15), (2.7, 0.15)],
            9,
            if row % 2 == 0 { BLUE } else { YELLOW },
        );
    }
    let arch: Vec<Vec3> = (0..11_u8)
        .map(|step| {
            let (sin, cos) = (f32::from(step) / 10.0 * PI).sin_cos();
            at(-cos * 1.5, 1.95 + sin * 0.55, -1.5)
        })
        .collect();
    it.pipe(&arch, 0.17, 9, GREEN);
    it.bevelled(at(0.0, 0.14, -2.0), at(1.5, 0.28, 0.8), 0.1, color);
    settle(it);
}

/// A large tent for a party.
pub(crate) fn party_marquee(it: &mut Solid, color: Color) {
    for z in [-2.9, 0.0, 2.9] {
        for x in [-2.4, 2.4] {
            rod(it, at(x, 0.0, z), at(x, 2.2, z), 0.04, WHITE);
        }
    }
    for side in [-1.0_f32, 1.0] {
        for (a, b) in [(-3.0_f32, 0.0_f32), (0.0, 3.0)] {
            let peak = at(0.0, 3.5, (a + b) * 0.5);
            let (one, other) = (at(side * 2.5, 2.2, a), at(side * 2.5, 2.2, b));
            two_sided(
                it,
                &[one, other, peak],
                if side < 0.0 {
                    color
                } else {
                    shade(color, 0.92)
                },
            );
        }
        for step in 0..12_u8 {
            let (a, b) = (f32::from(step) * 0.5 - 3.0, f32::from(step) * 0.5 - 2.5);
            two_sided(
                it,
                &[
                    at(side * 2.5, 2.2, a),
                    at(side * 2.5, 2.2, b),
                    at(side * 2.5, 1.95, b),
                    at(side * 2.5, 1.9, (a + b) * 0.5),
                    at(side * 2.5, 1.95, a),
                ],
                color,
            );
        }
        let z = side * 3.0;
        two_sided(
            it,
            &[at(-2.5, 2.2, z), at(2.5, 2.2, z), at(0.0, 3.5, side * 1.5)],
            shade(color, 0.96),
        );
        for step in 0..10_u8 {
            let (a, b) = (f32::from(step) * 0.5 - 2.5, f32::from(step) * 0.5 - 2.0);
            two_sided(
                it,
                &[
                    at(a, 2.2, z),
                    at(b, 2.2, z),
                    at(b, 1.95, z),
                    at((a + b) * 0.5, 1.9, z),
                    at(a, 1.95, z),
                ],
                color,
            );
        }
        two_sided(
            it,
            &[
                at(-2.5, 2.2, 0.0),
                at(0.0, 3.5, side * 1.5),
                at(0.0, 2.75, 0.0),
            ],
            shade(color, 0.85),
        );
        two_sided(
            it,
            &[
                at(2.5, 2.2, 0.0),
                at(0.0, 3.5, side * 1.5),
                at(0.0, 2.75, 0.0),
            ],
            shade(color, 0.85),
        );
        rod(
            it,
            at(0.0, 3.45, side * 1.5),
            at(0.0, 3.8, side * 1.5),
            0.02,
            WHITE,
        );
        two_sided(
            it,
            &[
                at(0.0, 3.8, side * 1.5),
                at(0.3, 3.72, side * 1.5),
                at(0.0, 3.64, side * 1.5),
            ],
            RED,
        );
    }
}

/// An arch of balloons.
pub(crate) fn balloon_arch(it: &mut Solid, color: Color) {
    for step in 0..25_u8 {
        let (sin, cos) = (f32::from(step) / 24.0 * PI).sin_cos();
        let middle = at(-cos * 1.36, 0.15 + sin * 2.0, 0.0);
        for (number, (a, b)) in [(0.0, -0.12), (0.11, 0.08), (-0.11, 0.08)]
            .into_iter()
            .enumerate()
        {
            let tone = [color, WHITE, VIOLET, YELLOW][(usize::from(step) + number) % 4];
            orb(
                it,
                middle + at(-cos * a, sin * a, b),
                cube(0.23 + 0.03 * ((step + number as u8) % 3) as f32),
                7,
                tone,
            );
        }
    }
    settle(it);
}

/// A donkey of paper full of candy.
pub(crate) fn paper_pinata(it: &mut Solid, color: Color) {
    let stripe = |number: u8| [color, YELLOW, GREEN, BLUE, ORANGE][usize::from(number % 5)];
    for step in 0..6_u8 {
        it.turned(
            (at(0.0, 0.42, 0.28 - 0.1 * f32::from(step)), -Vec3::Z),
            &[(0.0, 0.17), (0.085, 0.15), (0.1, 0.13)],
            12,
            stripe(step),
        );
    }
    for (x, z) in corners(0.1, 0.2) {
        for step in 0..3_u8 {
            upright(
                it,
                at(x, 0.1 * f32::from(step), z),
                &[(0.0, 0.065), (0.1, 0.05)],
                9,
                stripe(step + 2),
            );
        }
    }
    for step in 0..3_u8 {
        let share = f32::from(step);
        it.turned(
            (
                at(0.0, 0.46 + 0.1 * share, -0.24 - 0.05 * share),
                at(0.0, 1.0, -0.45),
            ),
            &[(0.0, 0.11), (0.12, 0.09)],
            10,
            stripe(step + 1),
        );
    }
    it.turned(
        (at(0.0, 0.8, -0.3), at(0.0, -0.35, -1.0)),
        &[(0.0, 0.06), (0.05, 0.1), (0.26, 0.075), (0.3, 0.05)],
        11,
        YELLOW,
    );
    for side in [-1.0_f32, 1.0] {
        it.turned(
            (at(side * 0.05, 0.84, -0.32), at(side * 0.3, 1.0, 0.1)),
            &[(0.0, 0.02), (0.08, 0.035), (0.2, 0.004)],
            7,
            color,
        );
        orb(it, at(side * 0.085, 0.8, -0.42), cube(0.035), 6, DARK);
    }
    rod(it, at(0.0, 0.5, 0.33), at(0.0, 0.3, 0.45), 0.02, GREEN);
    rod(it, at(0.0, 0.55, 0.0), at(0.0, 1.5, 0.0), 0.007, CREAM);
}

/// A table set for a birthday.
pub(crate) fn birthday_table(it: &mut Solid, color: Color) {
    cloth_table(it, (1.8, 0.76, 0.85), color);
    upright(
        it,
        at(0.0, 0.77, 0.05),
        &[(0.0, 0.24), (0.02, 0.24), (0.021, 0.19), (0.15, 0.19)],
        18,
        WHITE,
    );
    upright(
        it,
        at(0.0, 0.92, 0.05),
        &[(0.0, 0.125), (0.11, 0.125)],
        16,
        PINK,
    );
    for (sin, cos, number) in turns(7) {
        orb(
            it,
            at(sin * 0.18, 0.925, 0.05 + cos * 0.18),
            cube(0.04),
            5,
            RED,
        );
        if number < 6 {
            let foot = at(sin * 0.08, 1.03, 0.05 + cos * 0.08);
            drum(it, foot, (0.006, 0.08), gay(number));
            orb(
                it,
                foot + Vec3::Y * 0.095,
                at(0.016, 0.03, 0.016),
                5,
                YELLOW,
            );
        }
    }
    for (x, z) in [
        (-0.65, -0.25),
        (-0.3, -0.28),
        (0.3, -0.28),
        (0.65, -0.25),
        (-0.65, 0.25),
        (0.65, 0.25),
    ] {
        dish(it, at(x, 0.77, z), 0.1, WHITE);
        upright(
            it,
            at(x + 0.14, 0.77, z + 0.04),
            &[(0.0, 0.028), (0.1, 0.038)],
            9,
            RED,
        );
    }
    for (x, tone) in [
        (-0.75, YELLOW),
        (-0.55, VIOLET),
        (0.6, GREEN),
        (0.78, ORANGE),
    ] {
        it.turned(
            (at(x, 0.77, 0.05), Vec3::Y),
            &[(0.0, 0.06), (0.17, 0.003)],
            10,
            tone,
        );
        orb(it, at(x, 0.95, 0.05), cube(0.035), 6, WHITE);
    }
}

/// A booth that takes pictures.
pub(crate) fn photo_booth(it: &mut Solid, color: Color) {
    slab(it, at(0.0, 0.04, 0.0), at(1.7, 0.08, 0.85), IRON);
    it.bevelled(at(0.5, 1.05, 0.0), at(0.68, 1.95, 0.8), 0.02, color);
    slab(it, at(-0.8, 1.05, 0.0), at(0.05, 1.95, 0.8), color);
    slab(it, at(-0.3, 1.05, 0.38), at(1.0, 1.95, 0.04), color);
    slab(it, at(0.0, 2.05, 0.0), at(1.7, 0.08, 0.85), RED);
    label(it, (0.0, 2.18), -0.42, (1.5, 0.2), GLOW);
    it.block(at(0.0, 2.18, 0.0), at(1.6, 0.26, 0.83), RED);
    words(it, at(0.0, 2.18, -0.424), 0.16, "PHOTOS", RED);
    for (x, _, number) in each(7, 1) {
        let x = x * 0.09 - 0.48;
        it.turned(
            (at(x, 0.75, -0.38 + 0.02 * f32::from(number % 2)), Vec3::Y),
            &[(0.0, 0.05), (1.22, 0.05)],
            6,
            shade(RED, 0.9 + 0.15 * f32::from(number % 2)),
        );
    }
    rod(
        it,
        at(-0.8, 1.97, -0.37),
        at(0.16, 1.97, -0.37),
        0.012,
        STEEL,
    );
    drum(it, at(-0.45, 0.08, 0.05), (0.04, 0.42), STEEL);
    drum(it, at(-0.45, 0.5, 0.05), (0.18, 0.05), DARK);
    for row in 0..4_u8 {
        label(
            it,
            (0.4, 1.65 - 0.24 * f32::from(row)),
            -0.403,
            (0.2, 0.2),
            CREAM,
        );
        orb(
            it,
            at(0.4, 1.65 - 0.24 * f32::from(row), -0.405),
            at(0.09, 0.12, 0.04),
            7,
            [PINK, BLUE, ORANGE, GREEN][usize::from(row)],
        );
    }
    label(it, (0.68, 1.1), -0.403, (0.1, 0.3), STEEL);
}

/// Coloured lights between two poles.
pub(crate) fn party_lights(it: &mut Solid, color: Color) {
    for x in [-2.0, 2.0] {
        rod(it, at(x, 0.05, 0.0), at(x, 2.6, 0.0), 0.022, color);
        upright(
            it,
            at(x, 0.0, 0.0),
            &[(0.0, 0.17), (0.2, 0.14)],
            12,
            CONCRETE,
        );
    }
    let place = |step: u8| {
        let x = f32::from(step) / 16.0 * 2.0 - 1.0;
        at(x * 2.0, 2.1 + 0.48 * x * x, 0.0)
    };
    for step in 0..16_u8 {
        it.bar(place(step), place(step + 1), 0.007, 4, DARK);
        if step > 0 {
            let under = place(step) - Vec3::Y * 0.03;
            drum(it, under - Vec3::Y * 0.02, (0.016, 0.04), DARK);
            orb(
                it,
                under - Vec3::Y * 0.06,
                at(0.08, 0.1, 0.08),
                6,
                PARTY_LIGHTS[usize::from(step % 4)],
            );
        }
    }
}

/// A cart that sells cotton candy.
pub(crate) fn spun_sugar_cart(it: &mut Solid, color: Color) {
    it.bevelled(at(0.0, 0.62, 0.0), at(1.1, 0.6, 0.62), 0.03, color);
    for x in [-0.58, 0.58] {
        spoked(it, at(x, 0.32, 0.12), Vec3::X, 0.32, WHITE);
    }
    rod(it, at(0.0, 0.35, -0.26), at(0.0, 0.0, -0.26), 0.03, STEEL);
    bowl(it, at(0.0, 0.92, 0.0), (0.36, 0.2), STEEL);
    it.turned(
        (at(0.0, 0.96, 0.0), Vec3::Y),
        &[(0.0, 0.07), (0.1, 0.05)],
        12,
        STEEL,
    );
    for (x, z) in corners(0.5, 0.26) {
        rod(it, at(x, 0.9, z), at(x, 1.95, z), 0.014, WHITE);
    }
    gable(it, at(0.0, 1.92, 0.0), (1.3, 0.22, 0.8), WHITE);
    label(it, (0.0, 0.64), -0.312, (0.9, 0.3), WHITE);
    words(it, at(0.0, 0.64, -0.316), 0.15, "CANDY", color);
    for (x, tone) in [
        (-0.38, PINK),
        (-0.2, [0.45, 0.7, 0.9, 1.0]),
        (0.2, PINK),
        (0.38, [0.8, 0.75, 0.3, 1.0]),
    ] {
        rod(it, at(x, 0.9, -0.2), at(x, 1.25, -0.2), 0.008, CREAM);
        stone_as(
            it,
            at(x, 1.42, -0.2),
            at(0.2, 0.34, 0.2),
            (2, 8, 0.12),
            tone,
        );
    }
}
