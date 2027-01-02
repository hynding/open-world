//! What children climb, turn and slide on.

use super::bits::{
    BLUE, CONCRETE, GREEN, RED, YELLOW, cube, drum, each, gay, orb, ring, rod, settle, slab,
    turned, turns, two_sided, upright,
};
use super::parts::PINK;
use super::{IRON, STEEL, WHITE, WOOD, at};
use crate::solid::{Color, Solid, round, shade};
use ow_math::Vec3;
use std::f32::consts::{FRAC_PI_2, TAU};

/// A slide that winds down.
pub(crate) fn spiral_slide(it: &mut Solid, color: Color) {
    rod(it, Vec3::ZERO, at(0.0, 3.1, 0.0), 0.06, YELLOW);
    for step in 0..28_u8 {
        let place = |step: f32, out: f32, up: f32| {
            let (sin, cos) = (step * 0.28).sin_cos();
            at(sin * out, 0.3 + step * 0.062 + up, cos * out)
        };
        let (a, b) = (f32::from(step), f32::from(step) + 1.0);
        for (one, other) in [
            ((0.2, 0.12), (0.34, 0.0)),
            ((0.34, 0.0), (0.68, 0.0)),
            ((0.68, 0.0), (0.86, 0.26)),
        ] {
            let p = [
                place(a, one.0, one.1),
                place(a, other.0, other.1),
                place(b, other.0, other.1),
                place(b, one.0, one.1),
            ];
            two_sided(it, &[p[0], p[1], p[2]], color);
            two_sided(it, &[p[0], p[2], p[3]], color);
        }
    }
    let (sin, cos) = (28.0_f32 * 0.28).sin_cos();
    let deck = at(sin * 0.8 + cos * 0.5, 2.02, cos * 0.8 - sin * 0.5);
    drum(it, deck - Vec3::Y * 0.04, (0.6, 0.06), YELLOW);
    for (out_x, out_z, _) in turns(5) {
        let foot = at(deck.x + out_x * 0.56, 0.0, deck.z + out_z * 0.56);
        rod(it, foot, foot + Vec3::Y * 2.9, 0.035, RED);
    }
    upright(
        it,
        at(deck.x, 2.85, deck.z),
        &[(0.0, 0.78), (0.03, 0.78), (0.6, 0.03)],
        8,
        RED,
    );
    for step in 0..7_u8 {
        let up = 0.28 * f32::from(step) + 0.25;
        rod(
            it,
            at(deck.x + 0.56, up, deck.z - 0.2),
            at(deck.x + 0.56, up, deck.z + 0.2),
            0.02,
            YELLOW,
        );
    }
    for z in [-0.2, 0.2] {
        rod(
            it,
            at(deck.x + 0.56, 0.0, deck.z + z),
            at(deck.x + 0.56, 2.5, deck.z + z),
            0.022,
            YELLOW,
        );
    }
}

/// A pyramid of ropes to climb.
pub(crate) fn rope_pyramid(it: &mut Solid, color: Color) {
    rod(it, Vec3::ZERO, at(0.0, 3.3, 0.0), 0.06, STEEL);
    orb(it, at(0.0, 3.32, 0.0), cube(0.2), 10, YELLOW);
    for (sin, cos, number) in turns(6) {
        let foot = at(sin * 1.9, 0.0, cos * 1.9);
        rod(it, foot, at(0.0, 3.25, 0.0), 0.016, color);
        upright(it, foot, &[(0.0, 0.1), (0.1, 0.05)], 8, STEEL);
        let (next_sin, next_cos) = ((f32::from(number) + 1.0) / 6.0 * TAU).sin_cos();
        let next = at(next_sin * 1.9, 0.0, -next_cos * 1.9);
        for step in 1..8_u8 {
            let share = f32::from(step) / 8.5;
            let up = |from: Vec3| from * (1.0 - share) + at(0.0, 3.25 * share, 0.0);
            let (a, b) = (up(foot), up(next));
            it.bar(a, b, 0.012, 5, color);
            it.bar(a, at(0.0, a.y, 0.0), 0.01, 4, color);
            if step < 6 {
                let middle = (a + b) * 0.5;
                let higher = (foot + next) * 0.5 * (1.0 - share - 0.118)
                    + at(0.0, 3.25 * (share + 0.118), 0.0);
                it.bar(middle, higher, 0.01, 4, color);
            }
        }
    }
    settle(it);
}

/// A roundabout children push round.
pub(crate) fn spinning_roundabout(it: &mut Solid, color: Color) {
    rod(it, Vec3::ZERO, at(0.0, 0.95, 0.0), 0.05, STEEL);
    drum(it, at(0.0, 0.12, 0.0), (1.15, 0.05), STEEL);
    for (sin, cos, number) in turns(8) {
        let (next_sin, next_cos) = ((f32::from(number) + 1.0) / 8.0 * TAU).sin_cos();
        it.face_from(
            at(0.0, -1.0, 0.0),
            &[
                at(0.0, 0.176, 0.0),
                at(sin * 1.1, 0.176, cos * 1.1),
                at(next_sin * 1.1, 0.176, -next_cos * 1.1),
            ],
            if number % 2 == 0 { color } else { YELLOW },
        );
        if number % 2 == 0 {
            it.pipe(
                &[
                    at(sin * 1.08, 0.15, cos * 1.08),
                    at(sin * 1.08, 0.75, cos * 1.08),
                    at(sin * 1.0, 0.85, cos * 1.0),
                    at(sin * 0.05, 0.85, cos * 0.05),
                ],
                0.022,
                7,
                BLUE,
            );
        }
    }
    upright(
        it,
        at(0.0, 0.8, 0.0),
        &[(0.0, 0.09), (0.13, 0.09), (0.18, 0.03)],
        12,
        YELLOW,
    );
    settle(it);
}

/// A dome of bars to climb.
pub(crate) fn climbing_dome(it: &mut Solid, color: Color) {
    let place = |ring: u8, step: f32| {
        let (high, out) = (f32::from(ring) * 0.42).sin_cos();
        let (sin, cos) = ((step + 0.5 * f32::from(ring)) / 10.0 * TAU).sin_cos();
        at(sin * out * 1.6, high * 1.6, cos * out * 1.6)
    };
    for ring in 0..4_u8 {
        for step in 0..10_u8 {
            let step = f32::from(step);
            let tone = [RED, YELLOW, color, BLUE][usize::from(ring)];
            let low = place(ring, step);
            it.bar(low, place(ring, step + 1.0), 0.022, 6, tone);
            if ring < 3 {
                it.bar(low, place(ring + 1, step), 0.02, 6, tone);
                it.bar(low, place(ring + 1, step - 1.0), 0.02, 6, tone);
            } else {
                it.bar(low, at(0.0, 1.62, 0.0), 0.02, 6, tone);
            }
            if ring < 3 {
                orb(it, low, cube(0.07), 4, STEEL);
            }
        }
    }
    settle(it);
}

/// A tunnel to crawl through.
pub(crate) fn crawl_tunnel(it: &mut Solid, color: Color) {
    for (number, tone) in [color, YELLOW, GREEN, BLUE].into_iter().enumerate() {
        let from = number as f32 * 0.6 - 1.2;
        let ring = |radius: f32, x: f32| round(at(x, 0.5, 0.0), Vec3::X, (radius, radius), 18);
        let (out_a, out_b, in_a, in_b) = (
            ring(0.5, from),
            ring(0.5, from + 0.6),
            ring(0.45, from),
            ring(0.45, from + 0.6),
        );
        for step in 0..18 {
            let next = (step + 1) % 18;
            if number == 1 && (3..6).contains(&step) {
                continue;
            }
            let axis = at(from + 0.3, 0.5, 0.0);
            it.face_from(
                axis,
                &[out_a[step], out_a[next], out_b[next], out_b[step]],
                tone,
            );
            let out = (in_a[step] - at(from, 0.5, 0.0)) * 3.0;
            it.face_from(
                axis + out,
                &[in_a[step], in_a[next], in_b[next], in_b[step]],
                shade(tone, 0.6),
            );
        }
        it.hoop(&ring(0.49, from), 0.035, 6, shade(tone, 0.8));
    }
    it.hoop(
        &round(at(1.2, 0.5, 0.0), Vec3::X, (0.49, 0.49), 18),
        0.035,
        6,
        BLUE,
    );
    for x in [-0.8, 0.8] {
        slab(it, at(x, 0.03, 0.0), at(0.2, 0.06, 0.8), CONCRETE);
    }
    settle(it);
}

/// Bars to swing along by the hands.
pub(crate) fn monkey_bars(it: &mut Solid, color: Color) {
    for x in [-1.5, 1.5] {
        for z in [-0.4, 0.4] {
            rod(it, at(x, 0.0, z), at(x, 2.25, z), 0.035, color);
            orb(it, at(x, 2.27, z), cube(0.09), 8, YELLOW);
        }
        for step in 0..5_u8 {
            rod(
                it,
                at(x, 0.3 + 0.35 * f32::from(step), -0.4),
                at(x, 0.3 + 0.35 * f32::from(step), 0.4),
                0.02,
                RED,
            );
        }
    }
    for z in [-0.4, 0.4] {
        rod(it, at(-1.5, 2.15, z), at(1.5, 2.15, z), 0.028, color);
    }
    for (x, _, _) in each(9, 1) {
        rod(
            it,
            at(x * 0.32, 2.15, -0.4),
            at(x * 0.32, 2.15, 0.4),
            0.018,
            RED,
        );
    }
}

/// A tire that hangs from a frame.
pub(crate) fn hanging_tire(it: &mut Solid, color: Color) {
    for x in [-1.5, 1.5] {
        for z in [-0.9, 0.9] {
            rod(it, at(x, 0.0, z), at(x * 0.95, 2.6, 0.0), 0.06, WOOD);
        }
        rod(
            it,
            at(x * 0.98, 0.9, -0.59),
            at(x * 0.98, 0.9, 0.59),
            0.04,
            WOOD,
        );
    }
    rod(it, at(-1.55, 2.6, 0.0), at(1.55, 2.6, 0.0), 0.07, WOOD);
    ring(it, at(0.0, 0.52, 0.0), Vec3::Y, 0.34, 0.12, color);
    for (sin, cos, _) in turns(3) {
        rod(
            it,
            at(sin * 0.34, 0.62, cos * 0.34),
            at(0.0, 1.9, 0.0),
            0.011,
            STEEL,
        );
    }
    rod(it, at(0.0, 1.88, 0.0), at(0.0, 2.6, 0.0), 0.016, STEEL);
    settle(it);
}

/// A panel with games for small children.
pub(crate) fn game_panel(it: &mut Solid, color: Color) {
    for x in [-0.72, 0.72] {
        rod(it, at(x, 0.0, 0.0), at(x, 1.35, 0.0), 0.05, GREEN);
        orb(it, at(x, 1.38, 0.0), cube(0.13), 9, RED);
    }
    it.bevelled(at(0.0, 0.75, 0.0), at(1.38, 0.9, 0.05), 0.015, color);
    for column in 0..3_u8 {
        for row in 0..3_u8 {
            let (x, y) = (-0.45 + 0.2 * f32::from(column), 0.52 + 0.2 * f32::from(row));
            slab(
                it,
                at(x, y, -0.03),
                at(0.15, 0.15, 0.06),
                [RED, BLUE, WHITE][usize::from((column + row * 2) % 3)],
            );
        }
        rod(
            it,
            at(-0.45 + 0.2 * f32::from(column), 0.4, -0.02),
            at(-0.45 + 0.2 * f32::from(column), 1.04, -0.02),
            0.012,
            STEEL,
        );
    }
    it.turned(
        (at(0.4, 0.85, -0.02), -Vec3::Z),
        &[(0.0, 0.2), (0.03, 0.2)],
        20,
        WHITE,
    );
    for (sin, cos, number) in turns(6) {
        it.turned(
            (at(0.4 + sin * 0.13, 0.85 + cos * 0.13, -0.045), -Vec3::Z),
            &[(0.0, 0.04), (0.012, 0.04)],
            9,
            gay(number),
        );
    }
    rod(
        it,
        at(0.15, 0.48, -0.06),
        at(0.62, 0.48, -0.06),
        0.01,
        STEEL,
    );
    for (x, tone) in [(0.2, RED), (0.27, GREEN), (0.34, BLUE), (0.55, PINK)] {
        orb(it, at(x, 0.48, -0.06), cube(0.07), 8, tone);
    }
}

/// A digger to sit on in the sand.
pub(crate) fn sand_digger(it: &mut Solid, color: Color) {
    drum(it, Vec3::ZERO, (0.24, 0.05), IRON);
    rod(it, Vec3::ZERO, at(0.0, 0.45, 0.0), 0.05, IRON);
    it.bevelled(at(0.0, 0.5, 0.2), at(0.3, 0.07, 0.34), 0.03, color);
    rod(it, at(0.0, 0.45, 0.2), at(0.0, 0.55, -0.2), 0.04, color);
    it.pipe(
        &[at(0.0, 0.5, -0.1), at(0.0, 0.85, -0.4), at(0.0, 0.95, -0.7)],
        0.035,
        8,
        color,
    );
    rod(it, at(0.0, 0.95, -0.7), at(0.0, 0.38, -1.05), 0.03, color);
    for (side, up) in [(-0.07, 0.98), (0.07, 0.9)] {
        rod(it, at(side, 0.5, -0.1), at(side, up, -0.22), 0.012, STEEL);
        orb(it, at(side, up, -0.22), cube(0.06), 8, RED);
    }
    let bucket = [
        (-0.16, 0.0),
        (0.08, -0.04),
        (0.16, 0.1),
        (0.14, 0.22),
        (-0.02, 0.2),
    ];
    turned(it, at(0.0, 0.2, -1.05), (Vec3::Y, FRAC_PI_2), |it| {
        it.plate(Vec3::ZERO, &bucket, 0.26, (IRON, color))
    });
    settle(it);
}
