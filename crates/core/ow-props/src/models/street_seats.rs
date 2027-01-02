//! Seats, and things to do, for streets and squares.

use super::bits::{
    BLUE, CONCRETE, CREAM, DARK, EARTH, GREEN, LEAF, RED, YELLOW, corners, drum, each, label, orb,
    ring, rod, settle, slab, turned, turns, upright,
};
use super::{IRON, STEEL, WHITE, WOOD, at};
use crate::solid::{Color, Solid, shade};
use ow_math::Vec3;

/// A curved bench.
pub(crate) fn curved_bench(it: &mut Solid, color: Color) {
    let place = |turn: f32, radius: f32| at(turn.sin() * radius, 0.0, 1.9 - turn.cos() * radius);
    for (row, radius) in [1.55_f32, 1.7, 1.85].into_iter().enumerate() {
        for step in 0..8_u8 {
            let turn = |share: f32| -0.75 + 1.5 * share / 8.0;
            let (from, to) = (
                place(turn(f32::from(step)), radius),
                place(turn(f32::from(step) + 0.94), radius),
            );
            let middle = (from + to) * 0.5;
            let along = to - from;
            turned(
                it,
                middle + Vec3::Y * 0.45,
                (Vec3::Y, -along.z.atan2(along.x)),
                |it| {
                    slab(
                        it,
                        Vec3::ZERO,
                        at(along.length(), 0.045, 0.13),
                        if row == 1 { color } else { shade(color, 0.85) },
                    )
                },
            );
        }
    }
    for turn in [-0.6_f32, 0.0, 0.6] {
        turned(
            it,
            place(turn, 1.7) + Vec3::Y * 0.21,
            (Vec3::Y, -turn),
            |it| slab(it, Vec3::ZERO, at(0.16, 0.42, 0.4), CONCRETE),
        );
    }
    settle(it);
}

/// A bench that swings from a frame.
pub(crate) fn swing_bench(it: &mut Solid, color: Color) {
    for side in [-1.0_f32, 1.0] {
        for z in [-0.6, 0.6] {
            rod(
                it,
                at(side * 1.15, 0.0, z),
                at(side * 1.0, 2.15, 0.0),
                0.045,
                IRON,
            );
        }
        for z in [-0.2, 0.22] {
            rod(
                it,
                at(side * 0.78, 2.12, 0.0),
                at(side * 0.78, 0.5, z),
                0.01,
                STEEL,
            );
        }
        slab(it, at(side * 0.76, 0.72, 0.0), at(0.06, 0.04, 0.48), color);
    }
    rod(it, at(-1.05, 2.15, 0.0), at(1.05, 2.15, 0.0), 0.05, IRON);
    for (z, _, _) in each(4, 1) {
        slab(it, at(0.0, 0.5, z * 0.125), at(1.6, 0.035, 0.11), color);
    }
    for y in [0.66, 0.8, 0.94] {
        slab(it, at(0.0, y, 0.2 + y * 0.1), at(1.6, 0.1, 0.03), color);
    }
    settle(it);
}

/// A bench with arms of iron.
pub(crate) fn iron_bench(it: &mut Solid, color: Color) {
    for side in [-1.0_f32, 1.0] {
        it.pipe(
            &[
                at(side * 0.82, 0.0, -0.3),
                at(side * 0.82, 0.2, -0.22),
                at(side * 0.82, 0.42, -0.26),
                at(side * 0.82, 0.62, -0.24),
                at(side * 0.82, 0.66, -0.08),
                at(side * 0.82, 0.62, 0.22),
            ],
            0.022,
            8,
            color,
        );
        it.pipe(
            &[
                at(side * 0.82, 0.0, 0.34),
                at(side * 0.82, 0.4, 0.2),
                at(side * 0.82, 0.7, 0.28),
                at(side * 0.82, 0.95, 0.36),
            ],
            0.024,
            8,
            color,
        );
        rod(
            it,
            at(side * 0.82, 0.42, -0.24),
            at(side * 0.82, 0.42, 0.2),
            0.02,
            color,
        );
        ring(it, at(side * 0.82, 0.54, 0.0), Vec3::X, 0.07, 0.01, color);
    }
    for (z, _, _) in each(5, 1) {
        slab(
            it,
            at(0.0, 0.44, z * 0.1 - 0.02),
            at(1.64, 0.03, 0.075),
            WOOD,
        );
    }
    for (y, z) in [(0.48, 0.23), (0.94, 0.36)] {
        rod(it, at(-0.82, y, z), at(0.82, y, z), 0.018, color);
    }
    for (x, _, _) in each(15, 1) {
        rod(
            it,
            at(x * 0.105, 0.48, 0.23),
            at(x * 0.105, 0.94, 0.36),
            0.008,
            color,
        );
    }
    settle(it);
}

/// A bench that charges phones.
pub(crate) fn charging_bench(it: &mut Solid, color: Color) {
    for side in [-1.0_f32, 1.0] {
        it.bevelled(
            at(side * 0.75, 0.21, 0.0),
            at(0.18, 0.42, 0.46),
            0.03,
            color,
        );
        orb(
            it,
            at(side * 0.75, 0.3, -0.235),
            at(0.07, 0.07, 0.01),
            8,
            BLUE,
        );
    }
    it.bevelled(at(0.0, 0.46, 0.0), at(1.8, 0.09, 0.5), 0.03, color);
    for (x, _, _) in each(3, 1) {
        slab(
            it,
            at(x * 0.58, 0.508, 0.0),
            at(0.54, 0.012, 0.42),
            [0.02, 0.04, 0.12, 1.0],
        );
        for (a, _, _) in each(3, 1) {
            slab(
                it,
                at(x * 0.58 + a * 0.16, 0.515, 0.0),
                at(0.008, 0.006, 0.4),
                STEEL,
            );
        }
    }
    slab(it, at(0.0, 0.33, -0.1), at(0.5, 0.14, 0.2), IRON);
    for x in [-0.12, 0.0, 0.12] {
        slab(it, at(x, 0.33, -0.205), at(0.05, 0.02, 0.012), WHITE);
    }
    settle(it);
}

/// A small deck with seats and plants.
pub(crate) fn street_deck(it: &mut Solid, color: Color) {
    for (x, _, number) in each(10, 1) {
        slab(
            it,
            at(x * 0.38, 0.08, 0.0),
            at(0.365, 0.05, 1.8),
            if number % 2 == 0 {
                color
            } else {
                shade(color, 0.88)
            },
        );
    }
    slab(it, at(0.0, 0.03, 0.0), at(3.7, 0.06, 1.7), IRON);
    for (x, wide, z, deep) in [
        (0.0_f32, 3.8_f32, 0.78_f32, 0.24_f32),
        (-1.78, 0.24, 0.0, 1.32),
        (1.78, 0.24, 0.0, 1.32),
    ] {
        slab(it, at(x, 0.36, z), at(wide, 0.55, deep), color);
        slab(
            it,
            at(x, 0.64, z),
            at(wide - 0.08, 0.02, deep - 0.08),
            EARTH,
        );
        for step in 0..6_u8 {
            let share = (f32::from(step) - 2.5) / 6.0;
            orb(
                it,
                at(
                    x + if wide > 1.0 { wide * share } else { 0.0 },
                    0.72,
                    z + if deep > 1.0 { deep * share } else { 0.0 },
                ),
                at(if wide > 1.0 { 0.6 } else { 0.24 }, 0.32, 0.26),
                7,
                if step % 2 == 0 { LEAF } else { GREEN },
            );
        }
    }
    slab(it, at(0.0, 0.46, 0.45), at(2.9, 0.05, 0.4), color);
    for x in [-1.3, 0.0, 1.3] {
        slab(it, at(x, 0.27, 0.45), at(0.08, 0.34, 0.36), color);
    }
    drum(it, at(0.0, 0.8, -0.3), (0.34, 0.04), STEEL);
    rod(it, at(0.0, 0.1, -0.3), at(0.0, 0.8, -0.3), 0.03, IRON);
    for x in [-0.65, 0.65] {
        drum(it, at(x, 0.5, -0.3), (0.18, 0.05), RED);
        for (sin, cos, _) in turns(3) {
            rod(
                it,
                at(x + sin * 0.16, 0.1, -0.3 + cos * 0.16),
                at(x + sin * 0.06, 0.5, -0.3 + cos * 0.06),
                0.014,
                IRON,
            );
        }
    }
    settle(it);
}

/// A ping-pong table of stone.
pub(crate) fn stone_ping_pong(it: &mut Solid, color: Color) {
    for x in [-0.8, 0.8] {
        it.bevelled(at(x, 0.35, 0.0), at(0.22, 0.7, 0.9), 0.03, CONCRETE);
    }
    it.bevelled(at(0.0, 0.73, 0.0), at(2.74, 0.07, 1.52), 0.015, color);
    for z in [-0.74, 0.0, 0.74] {
        slab(it, at(0.0, 0.767, z), at(2.7, 0.005, 0.02), WHITE);
    }
    for x in [-1.34, 1.34] {
        slab(it, at(x, 0.767, 0.0), at(0.02, 0.005, 1.5), WHITE);
    }
    slab(it, at(0.0, 0.84, 0.0), at(0.02, 0.15, 1.6), STEEL);
    settle(it);
}

/// A painted piano for everyone.
pub(crate) fn street_piano(it: &mut Solid, color: Color) {
    slab(it, at(0.0, 0.62, 0.12), at(1.45, 1.15, 0.34), color);
    slab(it, at(0.0, 0.68, -0.18), at(1.45, 0.1, 0.34), color);
    slab(it, at(0.0, 0.745, -0.22), at(1.24, 0.03, 0.18), WHITE);
    for key in 0..16_u8 {
        if key % 7 != 2 && key % 7 != 6 {
            it.block(
                at(-0.56 + 0.075 * f32::from(key), 0.768, -0.18),
                at(0.03, 0.02, 0.1),
                DARK,
            );
        }
    }
    slab(it, at(0.0, 1.22, 0.1), at(1.52, 0.05, 0.42), BLUE);
    slab(it, at(0.0, 0.06, -0.02), at(1.45, 0.12, 0.6), BLUE);
    for side in [-1.0_f32, 1.0] {
        rod(
            it,
            at(side * 0.66, 0.1, -0.28),
            at(side * 0.66, 0.64, -0.28),
            0.03,
            YELLOW,
        );
        for (sin, cos, number) in turns(6) {
            orb(
                it,
                at(side * 0.42 + sin * 0.13, 0.99 + cos * 0.11, -0.055),
                at(0.11, 0.11, 0.015),
                7,
                if number % 2 == 0 { WHITE } else { RED },
            );
        }
        orb(
            it,
            at(side * 0.42, 0.99, -0.06),
            at(0.1, 0.1, 0.02),
            7,
            GREEN,
        );
    }
    slab(it, at(0.0, 0.97, -0.07), at(0.34, 0.22, 0.02), CREAM);
    slab(it, at(0.0, 0.47, -0.78), at(0.75, 0.06, 0.34), RED);
    for (x, z) in corners(0.32, 0.13) {
        rod(
            it,
            at(x, 0.0, -0.78 + z),
            at(x, 0.46, -0.78 + z),
            0.022,
            BLUE,
        );
    }
    settle(it);
}

/// Round seats of stone.
pub(crate) fn stone_seats(it: &mut Solid, color: Color) {
    for (x, z, radius, high) in [
        (-0.75, 0.1, 0.36, 0.46),
        (0.1, -0.2, 0.3, 0.38),
        (0.8, 0.15, 0.4, 0.5),
        (0.05, 0.6, 0.26, 0.32),
    ] {
        upright(
            it,
            at(x, 0.0, z),
            &[
                (0.0, radius * 0.8),
                (high * 0.35, radius),
                (high * 0.75, radius),
                (high * 0.95, radius * 0.86),
                (high, radius * 0.6),
            ],
            16,
            color,
        );
    }
    settle(it);
}

/// A bike pump for everyone.
pub(crate) fn bike_pump(it: &mut Solid, color: Color) {
    drum(it, Vec3::ZERO, (0.2, 0.04), IRON);
    drum(it, at(0.0, 0.04, 0.0), (0.075, 0.95), color);
    label(it, (0.0, 0.7), -0.078, (0.09, 0.25), WHITE);
    rod(it, at(0.0, 0.98, 0.0), at(0.0, 1.18, 0.0), 0.014, STEEL);
    rod(it, at(-0.2, 1.18, 0.0), at(0.2, 1.18, 0.0), 0.02, DARK);
    it.pipe(
        &[
            at(0.07, 0.15, 0.0),
            at(0.2, 0.12, 0.0),
            at(0.27, 0.35, 0.0),
            at(0.22, 0.65, 0.0),
            at(0.09, 0.78, 0.0),
        ],
        0.012,
        7,
        DARK,
    );
    it.turned(
        (at(0.0, 0.9, -0.07), -Vec3::Z),
        &[(0.0, 0.055), (0.03, 0.055)],
        12,
        CREAM,
    );
    settle(it);
}
