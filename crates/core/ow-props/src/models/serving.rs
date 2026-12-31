//! More fixtures of shops, and machines behind the counters of cafes and restaurants. Each
//! stands on what is under it at zero, its front away from the hand.

use super::bits::{
    BRASS, COCOA, CREAM, CRUST, DARK, LINEN, PANE, RED, WALNUT, YELLOW, bowl, corners, cube, each,
    flask, gay, knob, label, legs, orb, patch, pull, stand, turned, turns, upright, wheel,
};
use super::{IRON, STEEL, WHITE, WOOD, at, lathe};
use crate::solid::{Color, Solid, round, shade};
use ow_math::Vec3;

/// Ice and the light it throws back.
const ICE: Color = [0.72, 0.82, 0.86, 1.0];
/// Light of a screen.
const LIT: Color = [0.12, 0.42, 0.55, 1.0];

/// An open wall of cold shelves with milk, juice and cheese.
pub(crate) fn fridge_wall(it: &mut Solid, color: Color) {
    it.bevelled(at(0.0, 0.17, 0.0), at(1.8, 0.34, 0.66), 0.015, color);
    it.block(at(0.0, 1.05, 0.305), at(1.8, 1.8, 0.05), WHITE);
    for x in [-0.88, 0.88] {
        it.bevelled(at(x, 1.05, 0.05), at(0.04, 1.8, 0.56), 0.008, color);
    }
    it.bevelled(at(0.0, 1.99, 0.0), at(1.8, 0.14, 0.66), 0.015, color);
    label(it, (0.0, 1.99), -0.3315, (1.5, 0.08), WHITE);
    for (row, y) in [0.36_f32, 0.78, 1.16, 1.52].into_iter().enumerate() {
        let deep = 0.55 - 0.08 * row as f32;
        let front = 0.28 - deep;
        if row > 0 {
            it.block(
                at(0.0, y - 0.012, 0.28 - deep * 0.5),
                at(1.72, 0.02, deep),
                STEEL,
            );
        }
        label(it, (0.0, y - 0.01), front - 0.004, (1.72, 0.035), YELLOW);
        for (x, _, number) in each(12, 1) {
            let place = at(x * 0.14, y, front + 0.1);
            let tone = gay(number / 3 + row as u8);
            match (usize::from(number) / 4 + row) % 3 {
                0 => {
                    it.block(place + at(0.0, 0.11, 0.06), at(0.1, 0.22, 0.24), WHITE);
                    label(it, (place.x, y + 0.1), place.z - 0.0615, (0.1, 0.1), tone);
                }
                1 => {
                    upright(
                        it,
                        place,
                        &[(0.0, 0.045), (0.17, 0.045), (0.21, 0.02), (0.24, 0.02)],
                        8,
                        [0.75, 0.32, 0.03, 1.0],
                    );
                    upright(
                        it,
                        place + Vec3::Y * 0.235,
                        &[(0.0, 0.024), (0.025, 0.024)],
                        8,
                        tone,
                    );
                }
                _ => {
                    for layer in 0..3_u8 {
                        it.block(
                            place + at(0.0, 0.035 + 0.066 * f32::from(layer), 0.03),
                            at(0.125, 0.06, 0.18),
                            if layer % 2 == 0 { tone } else { CREAM },
                        );
                    }
                }
            }
        }
    }
}

/// Fish on ice.
pub(crate) fn fish_counter(it: &mut Solid, color: Color) {
    it.bevelled(at(0.0, 0.38, 0.05), at(1.5, 0.76, 0.7), 0.012, color);
    label(it, (0.0, 0.42), -0.3015, (0.8, 0.18), WHITE);
    turned(it, at(0.0, 0.83, 0.0), (Vec3::X, -0.2), |it| {
        it.bevelled(Vec3::ZERO, at(1.56, 0.1, 0.86), 0.01, STEEL);
        it.bevelled(at(0.0, 0.045, 0.0), at(1.48, 0.05, 0.78), 0.012, ICE);
        for (x, z, number) in each(6, 2) {
            let place = at(x * 0.23, 0.095, -0.17 + z * 0.33);
            let tone =
                [STEEL, [0.62, 0.22, 0.14, 1.0], [0.25, 0.34, 0.4, 1.0]][usize::from(number % 3)];
            turned(it, place, (Vec3::Y, 0.35), |it| {
                orb(it, Vec3::ZERO, at(0.095, 0.055, 0.25), 10, tone);
                let tail = [
                    at(0.0, 0.0, 0.1),
                    at(0.045, 0.004, 0.17),
                    at(-0.045, 0.004, 0.17),
                ];
                it.face_from(-Vec3::Y, &tail, shade(tone, 0.7));
                it.face_from(Vec3::Y, &tail, shade(tone, 0.7));
                orb(it, at(0.03, 0.018, -0.085), cube(0.014), 5, DARK);
            });
        }
        for (x, _, number) in each(7, 1) {
            let place = at(x * 0.2, 0.08, 0.31);
            if number % 2 == 0 {
                it.turned(
                    (place, at(1.0, 0.0, 0.3)),
                    &[
                        (-0.06, 0.004),
                        (-0.03, 0.02),
                        (0.02, 0.024),
                        (0.05, 0.012),
                        (0.08, 0.001),
                    ],
                    8,
                    [0.75, 0.3, 0.18, 1.0],
                );
            } else {
                it.turned(
                    (place, at(0.1, 1.0, -0.4)),
                    &[(0.0, 0.035), (0.03, 0.035), (0.034, 0.02)],
                    10,
                    YELLOW,
                );
            }
        }
    });
    for x in [-0.45, 0.1, 0.55] {
        it.bar(at(x, 0.84, -0.3), at(x, 0.98, -0.32), 0.004, 5, STEEL);
        it.block(at(x, 1.0, -0.32), at(0.13, 0.08, 0.006), WHITE);
        label(it, (x, 1.0), -0.325, (0.08, 0.03), RED);
    }
}

/// Bread on sloping shelves.
pub(crate) fn bread_shelves(it: &mut Solid, color: Color) {
    for x in [-0.66, 0.66] {
        it.bevelled(at(x, 0.95, 0.0), at(0.04, 1.9, 0.5), 0.006, color);
    }
    it.block(at(0.0, 0.95, 0.235), at(1.3, 1.9, 0.02), shade(color, 0.6));
    it.bevelled(at(0.0, 1.93, 0.0), at(1.4, 0.08, 0.52), 0.008, color);
    it.bevelled(
        at(0.0, 0.1, 0.0),
        at(1.3, 0.2, 0.46),
        0.008,
        shade(color, 0.7),
    );
    for (row, y) in [0.36_f32, 0.74, 1.12, 1.5].into_iter().enumerate() {
        turned(it, at(0.0, y, 0.0), (Vec3::X, -0.24), |it| {
            it.block(Vec3::ZERO, at(1.28, 0.02, 0.44), color);
            it.block(
                at(0.0, 0.03, -0.215),
                at(1.28, 0.06, 0.012),
                shade(color, 1.3),
            );
            let count = [5_u8, 6, 8, 6][row];
            for (x, _, number) in each(count, 1) {
                let x = x * 1.22 / f32::from(count);
                let tone = shade(CRUST, 0.85 + 0.12 * f32::from(number % 4));
                match row {
                    0 => orb(it, at(x, 0.07, 0.0), at(0.22, 0.13, 0.24), 10, tone),
                    1 => {
                        it.bevelled(at(x, 0.065, 0.0), at(0.13, 0.11, 0.3), 0.03, tone);
                        for z in [-0.08, 0.0, 0.08] {
                            it.block(at(x, 0.1205, z), at(0.08, 0.005, 0.016), CREAM);
                        }
                    }
                    2 => it.bar(
                        at(x, 0.045, -0.18),
                        at(x + 0.02, 0.045, 0.18),
                        0.034,
                        8,
                        tone,
                    ),
                    _ => {
                        for z in [-0.12, 0.0, 0.12] {
                            orb(it, at(x, 0.04, z), at(0.12, 0.07, 0.1), 8, tone);
                        }
                    }
                }
            }
        });
    }
}

/// A flat glass case with rings, watches and chains.
pub(crate) fn jewellery_case(it: &mut Solid, color: Color) {
    it.bevelled(at(0.0, 0.38, 0.0), at(1.2, 0.76, 0.5), 0.01, color);
    for x in [-0.3, 0.3] {
        label(it, (x, 0.38), -0.2515, (0.5, 0.56), shade(color, 1.4));
    }
    let velvet = [0.04, 0.04, 0.09, 1.0];
    turned(it, at(0.0, 0.83, 0.0), (Vec3::X, -0.12), |it| {
        it.bevelled(Vec3::ZERO, at(1.14, 0.03, 0.44), 0.004, velvet)
    });
    for (x, z) in corners(0.585, 0.235) {
        it.block(at(x, 0.87, z), at(0.02, 0.22, 0.02), BRASS);
    }
    for z in [-0.235, 0.235] {
        it.block(at(0.0, 0.985, z), at(1.2, 0.018, 0.02), BRASS);
    }
    for x in [-0.59, 0.59] {
        it.block(at(x, 0.985, 0.0), at(0.02, 0.018, 0.46), BRASS);
    }
    for (x, z, number) in each(8, 3) {
        let place = at(x * 0.13, 0.852 + z * 0.0145, z * 0.12);
        match number / 8 {
            0 => {
                it.bevelled(place, at(0.05, 0.02, 0.05), 0.004, LINEN);
                it.hoop(
                    &round(place + Vec3::Y * 0.022, Vec3::Z, (0.012, 0.012), 8),
                    0.0025,
                    4,
                    BRASS,
                );
                orb(it, place + Vec3::Y * 0.037, cube(0.012), 5, gay(number));
            }
            1 => {
                it.block(
                    place + Vec3::Y * 0.003,
                    at(0.018, 0.006, 0.1),
                    if number % 2 == 0 { WALNUT } else { STEEL },
                );
                upright(
                    it,
                    place,
                    &[(0.0, 0.018), (0.012, 0.018)],
                    10,
                    if number % 3 == 0 { STEEL } else { BRASS },
                );
                upright(it, place, &[(0.0, 0.014), (0.0135, 0.014)], 10, WHITE);
            }
            _ => {
                for bead in 0..7_u8 {
                    let turn = (f32::from(bead) / 6.0 - 0.5) * 4.0;
                    orb(
                        it,
                        place + at(turn.sin() * 0.035, 0.006, -turn.cos() * 0.035),
                        cube(0.012),
                        4,
                        if number % 2 == 0 { BRASS } else { WHITE },
                    );
                }
            }
        }
    }
}

/// Sunglasses in rows on a tower that turns.
pub(crate) fn sunglasses_rack(it: &mut Solid, color: Color) {
    lathe(
        it,
        &[(0.0, 0.24), (0.03, 0.24), (0.05, 0.05), (0.4, 0.04)],
        20,
        IRON,
    );
    it.bevelled(at(0.0, 1.05, 0.0), at(0.3, 1.3, 0.3), 0.01, color);
    it.bevelled(
        at(0.0, 1.76, 0.0),
        at(0.34, 0.12, 0.34),
        0.01,
        shade(color, 0.6),
    );
    for side in 0..4_u8 {
        turned(
            it,
            Vec3::ZERO,
            (Vec3::Y, f32::from(side) * std::f32::consts::FRAC_PI_2),
            |it| {
                label(it, (0.0, 1.76), -0.1715, (0.24, 0.06), WHITE);
                for row in 0..6_u8 {
                    let y = 0.54 + 0.2 * f32::from(row);
                    let tone = gay(row + side);
                    if side % 2 == 0 && row == 3 {
                        label(it, (0.0, y), -0.1515, (0.24, 0.16), PANE);
                        continue;
                    }
                    for x in [-0.037, 0.037] {
                        it.block(at(x, y, -0.166), at(0.062, 0.044, 0.008), tone);
                        label(it, (x, y), -0.17, (0.05, 0.034), DARK);
                        it.bar(
                            at(x * 1.75, y + 0.012, -0.165),
                            at(x * 1.75, y + 0.012, -0.15),
                            0.003,
                            4,
                            tone,
                        );
                    }
                    it.block(at(0.0, y + 0.01, -0.166), at(0.02, 0.006, 0.006), tone);
                }
            },
        );
    }
}

/// Shoes on steps, a seat before them.
pub(crate) fn shoe_stand(it: &mut Solid, color: Color) {
    it.block(at(0.0, 0.62, 0.36), at(1.3, 1.24, 0.03), color);
    for (row, (y, z)) in [(0.24_f32, 0.02_f32), (0.52, 0.12), (0.8, 0.2), (1.08, 0.24)]
        .into_iter()
        .enumerate()
    {
        it.bevelled(at(0.0, y, z + 0.02), at(1.3, 0.025, 0.28), 0.004, WOOD);
        for (x, _, number) in each(5, 1) {
            let x = x * 0.25;
            let tone = [
                DARK,
                [0.35, 0.16, 0.06, 1.0],
                RED,
                WHITE,
                [0.04, 0.14, 0.42, 1.0],
            ][(usize::from(number) + row * 2) % 5];
            for side in [-0.05, 0.05] {
                let foot = at(x + side, y + 0.013, z);
                it.block(
                    foot + Vec3::Y * 0.01,
                    at(0.08, 0.02, 0.26),
                    if number % 2 == 0 { CREAM } else { DARK },
                );
                it.bevelled(
                    foot + at(0.0, 0.04, 0.0),
                    at(0.074, 0.045, 0.24),
                    0.018,
                    tone,
                );
                it.block(foot + at(0.0, 0.075, 0.055), at(0.066, 0.055, 0.12), tone);
            }
        }
    }
    it.bevelled(
        at(0.0, 0.1, 0.1),
        at(1.28, 0.2, 0.44),
        0.008,
        shade(color, 0.6),
    );
}

/// A till with its drawer, a screen and a reader for cards.
pub(crate) fn till(it: &mut Solid, color: Color) {
    it.bevelled(at(0.0, 0.05, 0.0), at(0.42, 0.1, 0.4), 0.008, color);
    it.bevelled(
        at(0.0, 0.05, 0.205),
        at(0.38, 0.07, 0.014),
        0.003,
        shade(color, 1.4),
    );
    knob_behind(it, (0.0, 0.05), 0.212);
    it.bevelled(at(-0.04, 0.12, 0.02), at(0.16, 0.04, 0.14), 0.008, IRON);
    it.bar(at(-0.04, 0.13, 0.02), at(-0.04, 0.26, 0.0), 0.02, 9, IRON);
    // Whoever sells looks at it from behind.
    turned(it, at(-0.04, 0.31, 0.01), (Vec3::X, -0.3), |it| {
        it.bevelled(Vec3::ZERO, at(0.34, 0.24, 0.025), 0.006, DARK);
        it.block(at(0.0, 0.0, 0.0135), at(0.31, 0.21, 0.003), LIT);
        for (x, y, number) in each(4, 3) {
            it.block(
                at(-0.035 + x * 0.05, y * 0.055, 0.0155),
                at(0.042, 0.045, 0.003),
                gay(number),
            );
        }
        it.bevelled(at(0.0, 0.05, -0.02), at(0.18, 0.06, 0.02), 0.004, IRON);
        label(
            it,
            (0.0, 0.05),
            -0.0315,
            (0.15, 0.036),
            [0.1, 0.65, 0.3, 1.0],
        );
    });
    turned(it, at(0.15, 0.13, -0.1), (Vec3::X, 0.5), |it| {
        it.bevelled(Vec3::ZERO, at(0.08, 0.03, 0.15), 0.008, DARK);
        patch(it, (0.0, -0.035), 0.0155, (0.06, 0.05), LIT);
        for (x, z, number) in each(3, 3) {
            it.block(
                at(x * 0.02, 0.016, 0.022 + z * 0.016),
                at(0.015, 0.004, 0.011),
                if number == 0 { RED } else { WHITE },
            );
        }
    });
    it.bevelled(at(0.15, 0.15, 0.11), at(0.1, 0.1, 0.14), 0.008, IRON);
    turned(it, at(0.15, 0.215, 0.1), (Vec3::X, 0.2), |it| {
        it.block(Vec3::ZERO, at(0.06, 0.06, 0.002), WHITE)
    });
}

fn knob_behind(it: &mut Solid, (x, y): (f32, f32), z: f32) {
    it.turned(
        (at(x, y, z), Vec3::Z),
        &[(0.0, 0.012), (0.008, 0.011)],
        12,
        STEEL,
    );
}

/// Bags of ice in a chest with a sloping door.
pub(crate) fn ice_chest(it: &mut Solid, color: Color) {
    turned(
        it,
        Vec3::ZERO,
        (Vec3::Y, std::f32::consts::FRAC_PI_2),
        |it| {
            let side = [
                (-0.4, 0.05),
                (0.4, 0.05),
                (0.4, 1.0),
                (0.05, 1.75),
                (-0.4, 1.75),
            ];
            it.plate(Vec3::ZERO, &side, 1.4, (color, color));
        },
    );
    for x in [-0.36, 0.36] {
        it.bevelled(at(x, 0.54, -0.405), at(0.62, 0.7, 0.02), 0.006, WHITE);
        pull(it, (x * 0.35, 0.45), (x * 0.35, 0.7), -0.415, STEEL);
        // Big blue letters nobody reads, over a block of ice.
        label(it, (x, 0.62), -0.4165, (0.42, 0.1), [0.04, 0.2, 0.55, 1.0]);
        it.bevelled(at(x, 0.38, -0.42), at(0.2, 0.16, 0.02), 0.006, ICE);
    }
    legs(it, (0.6, 0.32), (0.0, 0.06), 0.035, IRON);
    for (x, _, number) in each(4, 1) {
        let foot = at(x * 0.32, 1.75, 0.18 + 0.02 * f32::from(number % 2));
        it.bevelled(foot + Vec3::Y * 0.09, at(0.27, 0.18, 0.3), 0.05, ICE);
        it.bevelled(foot + Vec3::Y * 0.2, at(0.09, 0.07, 0.09), 0.02, ICE);
        label(
            it,
            (foot.x, foot.y + 0.09),
            foot.z - 0.1515,
            (0.14, 0.07),
            [0.04, 0.2, 0.55, 1.0],
        );
    }
}

/// A cart that makes popcorn.
pub(crate) fn popcorn_machine(it: &mut Solid, color: Color) {
    for x in [-0.36, 0.36] {
        it.hoop(
            &round(at(x, 0.3, 0.12), Vec3::X, (0.27, 0.27), 22),
            0.015,
            6,
            BRASS,
        );
        for (sin, cos, _) in turns(8) {
            it.bar(
                at(x, 0.3, 0.12),
                at(x, 0.3 + sin * 0.27, 0.12 + cos * 0.27),
                0.006,
                4,
                BRASS,
            );
        }
        it.bar(
            at(x * 0.8, 0.002, -0.2),
            at(x * 0.8, 0.6, -0.2),
            0.016,
            7,
            IRON,
        );
    }
    it.bar(at(-0.38, 0.3, 0.12), at(0.38, 0.3, 0.12), 0.014, 7, IRON);
    it.bevelled(at(0.0, 0.74, 0.0), at(0.62, 0.3, 0.5), 0.012, color);
    label(it, (0.0, 0.74), -0.2515, (0.4, 0.14), CREAM);
    for (x, z) in corners(0.285, 0.225) {
        it.block(at(x, 1.2, z), at(0.025, 0.62, 0.025), BRASS);
    }
    it.bevelled(at(0.0, 1.56, 0.0), at(0.66, 0.1, 0.54), 0.012, color);
    it.bevelled(at(0.0, 1.65, 0.0), at(0.5, 0.1, 0.4), 0.03, color);
    for (x, _, number) in each(9, 1) {
        it.block(
            at(x * 0.073, 1.48, -0.272),
            at(0.072, 0.07, 0.006),
            if number % 2 == 0 { WHITE } else { color },
        );
    }
    let corn = [0.9, 0.78, 0.42, 1.0];
    it.bevelled(at(0.0, 0.95, 0.0), at(0.55, 0.12, 0.43), 0.03, corn);
    for (x, z, number) in each(9, 6) {
        orb(
            it,
            at(
                x * 0.058,
                1.01 + 0.012 * f32::from(number * 3 % 5),
                z * 0.07,
            ),
            cube(0.06),
            5,
            if number % 4 == 0 { CREAM } else { corn },
        );
    }
    upright(
        it,
        at(0.0, 1.27, 0.0),
        &[(0.0, 0.08), (0.02, 0.1), (0.13, 0.1), (0.14, 0.03)],
        16,
        STEEL,
    );
    it.bar(at(0.0, 1.4, 0.0), at(0.0, 1.52, 0.0), 0.012, 6, STEEL);
}

/// A machine that lets down soft ice cream.
pub(crate) fn soft_serve_machine(it: &mut Solid, color: Color) {
    it.bevelled(at(0.0, 0.4, 0.05), at(0.5, 0.8, 0.55), 0.015, STEEL);
    it.bevelled(at(0.0, 0.66, -0.02), at(0.46, 0.28, 0.5), 0.015, color);
    it.bevelled(at(0.0, 0.03, -0.25), at(0.44, 0.03, 0.22), 0.006, STEEL);
    for (x, tone) in [(-0.14, CREAM), (0.0, [0.75, 0.4, 0.42, 1.0]), (0.14, COCOA)] {
        it.turned(
            (at(x, 0.62, -0.28), -Vec3::Y),
            &[(-0.08, 0.035), (0.05, 0.035), (0.08, 0.016)],
            12,
            STEEL,
        );
        it.bar(at(x, 0.66, -0.31), at(x, 0.74, -0.36), 0.008, 6, STEEL);
        orb(it, at(x, 0.75, -0.365), cube(0.036), 8, DARK);
        label(it, (x, 0.75), -0.2715, (0.1, 0.06), tone);
    }
    let foot = at(0.0, 0.05, -0.28);
    upright(
        it,
        foot,
        &[(0.0, 0.018), (0.1, 0.03), (0.1, 0.034), (0.13, 0.034)],
        12,
        CRUST,
    );
    for (y, radius) in [
        (0.13_f32, 0.04),
        (0.16, 0.034),
        (0.19, 0.026),
        (0.215, 0.015),
    ] {
        upright(
            it,
            foot + Vec3::Y * y,
            &[(0.0, radius * 0.7), (0.016, radius), (0.034, radius * 0.6)],
            12,
            CREAM,
        );
    }
    it.bevelled(at(0.0, 0.83, 0.05), at(0.4, 0.05, 0.4), 0.012, IRON);
    for (x, _, number) in each(6, 1) {
        knob(
            it,
            (x * 0.06, 0.3),
            -0.224,
            0.012,
            if number == 0 { RED } else { IRON },
        );
    }
}

/// Two tubs in which coloured ice turns.
pub(crate) fn slush_machine(it: &mut Solid, color: Color) {
    it.bevelled(at(0.0, 0.14, 0.0), at(0.46, 0.28, 0.46), 0.015, color);
    it.bevelled(at(0.0, 0.02, -0.28), at(0.42, 0.04, 0.12), 0.006, IRON);
    for (x, tone) in [
        (-0.11, [0.75, 0.05, 0.08, 1.0]),
        (0.11, [0.04, 0.3, 0.75, 1.0]),
    ] {
        it.bevelled(at(x, 0.42, -0.03), at(0.18, 0.28, 0.44), 0.03, tone);
        it.bevelled(at(x, 0.585, -0.03), at(0.186, 0.05, 0.446), 0.01, PANE);
        it.bevelled(at(x, 0.625, -0.03), at(0.19, 0.03, 0.45), 0.008, WHITE);
        for (_, z, _) in each(1, 5) {
            turned(it, at(x, 0.4, -0.03 + z * 0.08), (Vec3::X, 0.4), |it| {
                it.block(Vec3::ZERO, at(0.1805, 0.2, 0.012), shade(tone, 1.7));
            });
        }
        it.turned(
            (at(x, 0.32, -0.25), at(0.0, -0.3, -1.0)),
            &[(0.0, 0.022), (0.06, 0.02)],
            10,
            WHITE,
        );
        it.bar(at(x, 0.31, -0.3), at(x, 0.23, -0.31), 0.012, 8, WHITE);
        it.bevelled(at(x, 0.36, -0.3), at(0.05, 0.05, 0.02), 0.004, DARK);
        label(it, (x, 0.16), -0.2315, (0.15, 0.1), shade(tone, 1.4));
    }
}

/// Hot dogs that roll on hot tubes.
pub(crate) fn hot_dog_roller(it: &mut Solid, color: Color) {
    legs(it, (0.24, 0.16), (0.0, 0.04), 0.018, IRON);
    it.bevelled(at(0.0, 0.1, 0.0), at(0.58, 0.13, 0.42), 0.01, STEEL);
    label(it, (0.0, 0.1), -0.2115, (0.3, 0.07), color);
    for x in [-0.22, 0.22] {
        knob(it, (x, 0.1), -0.212, 0.018, DARK);
    }
    for (_, z, number) in each(1, 7) {
        let (y, z) = (0.185 + 0.008 * f32::from(number), z * 0.052);
        it.bar(at(-0.27, y, z), at(0.27, y, z), 0.019, 10, STEEL);
        if number > 0 {
            for (x, _, dog) in each(3, 1) {
                if (dog + number) % 4 == 3 {
                    continue;
                }
                let place = at(x * 0.17, y + 0.026, z - 0.026);
                let long = Vec3::X * 0.065;
                it.bar(
                    place - long,
                    place + long,
                    0.014,
                    8,
                    [0.45, 0.11, 0.05, 1.0],
                );
            }
        }
    }
    for x in [-0.28, 0.28] {
        it.bevelled(at(x, 0.26, 0.0), at(0.012, 0.2, 0.4), 0.003, STEEL);
    }
    it.pipe(
        &[
            at(-0.28, 0.36, -0.17),
            at(-0.28, 0.4, 0.0),
            at(-0.28, 0.36, 0.17),
        ],
        0.006,
        5,
        STEEL,
    );
    it.block(at(0.0, 0.375, 0.05), at(0.56, 0.006, 0.28), PANE);
}

/// An oven of bricks with a fire and a pizza.
pub(crate) fn pizza_oven(it: &mut Solid, color: Color) {
    it.bevelled(at(0.0, 0.42, 0.0), at(1.3, 0.84, 1.2), 0.015, color);
    label(it, (0.0, 0.36), -0.6015, (0.7, 0.56), DARK);
    for (x, y, number) in each(6, 3) {
        it.turned(
            (
                at(
                    x * 0.105 + if y > 0.5 { 0.0 } else { 0.01 },
                    0.16 + (y + 1.0) * 0.1,
                    -0.605,
                ),
                -Vec3::Z,
            ),
            &[(0.0, 0.046), (0.02, 0.046)],
            8,
            shade(WOOD, 0.7 + 0.12 * f32::from(number % 4)),
        );
    }
    it.bevelled(
        at(0.0, 0.87, -0.03),
        at(1.4, 0.06, 1.3),
        0.012,
        [0.42, 0.4, 0.37, 1.0],
    );
    it.ball(at(0.0, 0.93, 0.05), at(1.2, 1.24, 1.1), 24, &|way| {
        if way.y < -0.02 { DARK } else { CREAM }
    });
    // The arch of its mouth.
    let mouth: Vec<(f32, f32)> = (0..=10_u8)
        .map(|step| {
            let (sin, cos) = (f32::from(step) / 10.0 * std::f32::consts::PI).sin_cos();
            (cos * 0.27, sin * 0.3)
        })
        .collect();
    let brick = [0.42, 0.13, 0.07, 1.0];
    for step in 0..9_u8 {
        let turn = (f32::from(step) + 0.5) / 9.0 * std::f32::consts::PI;
        turned(
            it,
            at(turn.cos() * 0.31, 0.9 + turn.sin() * 0.34, -0.5),
            (Vec3::Z, turn),
            |it| {
                it.bevelled(
                    Vec3::ZERO,
                    at(0.1, 0.105, 0.2),
                    0.008,
                    shade(brick, 0.85 + 0.15 * f32::from(step % 3)),
                );
            },
        );
    }
    it.plate(at(0.0, 0.9, -0.53), &mouth, 0.02, (DARK, DARK));
    label(
        it,
        (0.0, 0.94),
        -0.542,
        (0.36, 0.05),
        [0.95, 0.35, 0.05, 1.0],
    );
    for (x, high) in [(-0.13, 0.13), (-0.05, 0.19), (0.05, 0.15), (0.13, 0.1)] {
        it.plate(
            at(x, 0.93, -0.545),
            &[(-0.045, 0.0), (0.045, 0.0), (0.0, high)],
            0.006,
            ([1.0, 0.55, 0.1, 1.0], [1.0, 0.55, 0.1, 1.0]),
        );
    }
    upright(
        it,
        at(0.0, 1.42, 0.2),
        &[(0.0, 0.11), (0.5, 0.1), (0.52, 0.13), (0.56, 0.13)],
        14,
        brick,
    );
    let pizza = at(0.48, 0.9, -0.5);
    upright(
        it,
        pizza,
        &[(0.0, 0.15), (0.02, 0.15), (0.024, 0.13)],
        16,
        CRUST,
    );
    upright(it, pizza, &[(0.0, 0.128), (0.026, 0.126)], 16, RED);
    for (sin, cos, _) in turns(5) {
        upright(
            it,
            pizza + at(sin * 0.075, 0.024, cos * 0.075),
            &[(0.0, 0.03), (0.006, 0.026)],
            8,
            CREAM,
        );
    }
}

/// A tower with taps for beer.
pub(crate) fn beer_taps(it: &mut Solid, color: Color) {
    it.bevelled(at(0.0, 0.012, -0.06), at(0.6, 0.024, 0.2), 0.004, STEEL);
    for (x, _, _) in each(14, 1) {
        patch(it, (x * 0.04, -0.09), 0.0255, (0.02, 0.1), IRON);
    }
    for x in [-0.2, 0.2] {
        upright(
            it,
            at(x, 0.02, 0.04),
            &[(0.0, 0.05), (0.012, 0.05), (0.02, 0.03), (0.32, 0.03)],
            14,
            BRASS,
        );
    }
    it.bar(
        at(-0.28, 0.35, 0.04),
        at(0.28, 0.35, 0.04),
        0.045,
        14,
        BRASS,
    );
    for (x, _, number) in each(4, 1) {
        let x = x * 0.135;
        it.bar(at(x, 0.35, 0.0), at(x, 0.35, -0.08), 0.014, 8, STEEL);
        it.bar(at(x, 0.355, -0.075), at(x, 0.28, -0.095), 0.01, 8, STEEL);
        it.turned(
            (at(x, 0.36, -0.07), at(0.0, 1.0, 0.1)),
            &[(0.0, 0.008), (0.03, 0.012), (0.15, 0.024), (0.17, 0.014)],
            10,
            if number % 2 == 0 { color } else { WALNUT },
        );
        label(it, (x, 0.47), -0.082, (0.022, 0.05), CREAM);
    }
    let glass = at(-0.07, 0.026, -0.1);
    upright(
        it,
        glass,
        &[(0.0, 0.03), (0.13, 0.038)],
        14,
        [0.8, 0.42, 0.04, 1.0],
    );
    upright(
        it,
        glass + Vec3::Y * 0.13,
        &[(0.0, 0.0385), (0.025, 0.039), (0.034, 0.028)],
        14,
        WHITE,
    );
}

/// A machine that presses oranges.
pub(crate) fn juice_press(it: &mut Solid, color: Color) {
    it.bevelled(at(0.0, 0.02, 0.0), at(0.34, 0.04, 0.4), 0.008, IRON);
    it.bevelled(at(0.0, 0.28, 0.1), at(0.3, 0.5, 0.16), 0.012, color);
    it.bevelled(at(0.0, 0.36, -0.01), at(0.28, 0.28, 0.08), 0.008, DARK);
    let orange = [0.85, 0.34, 0.02, 1.0];
    for x in [-0.065, 0.065] {
        it.turned(
            (at(x, 0.42, -0.05), -Vec3::Z),
            &[(0.0, 0.055), (0.04, 0.055), (0.045, 0.02)],
            16,
            WHITE,
        );
        it.turned(
            (at(x, 0.31, -0.05), -Vec3::Z),
            &[(0.0, 0.05), (0.03, 0.05), (0.032, 0.044)],
            16,
            orange,
        );
    }
    for (x, z, number) in each(4, 3) {
        orb(
            it,
            at(
                x * 0.075,
                0.6 + 0.01 * f32::from(number % 2),
                0.09 + z * 0.072,
            ),
            cube(0.074),
            9,
            orange,
        );
    }
    it.hoop(
        &round(at(0.0, 0.57, 0.09), Vec3::Y, (0.17, 0.14), 18),
        0.005,
        5,
        STEEL,
    );
    it.hoop(
        &round(at(0.0, 0.63, 0.09), Vec3::Y, (0.18, 0.15), 18),
        0.005,
        5,
        STEEL,
    );
    for (sin, cos, _) in turns(6) {
        it.bar(
            at(sin * 0.17, 0.53, 0.09 + cos * 0.14),
            at(sin * 0.18, 0.63, 0.09 + cos * 0.15),
            0.004,
            5,
            STEEL,
        );
    }
    it.bar(at(0.0, 0.23, -0.04), at(0.0, 0.18, -0.08), 0.012, 8, STEEL);
    let jug = at(0.0, 0.04, -0.1);
    upright(it, jug, &[(0.0, 0.045), (0.08, 0.05)], 14, orange);
    upright(
        it,
        jug + Vec3::Y * 0.08,
        &[(0.0, 0.05), (0.04, 0.052), (0.038, 0.046), (0.004, 0.044)],
        14,
        PANE,
    );
}

/// A machine with a round knife for ham.
pub(crate) fn meat_slicer(it: &mut Solid, color: Color) {
    legs(it, (0.17, 0.12), (0.0, 0.03), 0.02, IRON);
    it.bevelled(at(0.0, 0.075, 0.0), at(0.44, 0.09, 0.32), 0.02, color);
    turned(it, at(0.02, 0.26, 0.02), (Vec3::X, 0.2), |it| {
        it.turned(
            (at(0.0, 0.0, 0.02), -Vec3::Z),
            &[(0.0, 0.14), (0.02, 0.15), (0.024, 0.14)],
            26,
            STEEL,
        );
        it.turned(
            (at(0.0, 0.0, -0.002), -Vec3::Z),
            &[(0.0, 0.07), (0.012, 0.06)],
            18,
            color,
        );
        it.turned(
            (at(0.0, 0.0, 0.02), Vec3::Z),
            &[(0.0, 0.06), (0.09, 0.055)],
            16,
            color,
        );
        it.bevelled(
            at(-0.02, -0.06, -0.075),
            at(0.26, 0.012, 0.13),
            0.003,
            STEEL,
        );
        let ham = [0.6, 0.22, 0.2, 1.0];
        it.turned(
            (at(-0.02, 0.005, -0.02), -Vec3::Z),
            &[(0.0, 0.055), (0.1, 0.058), (0.13, 0.04)],
            14,
            ham,
        );
        it.turned(
            (at(-0.02, 0.005, -0.025), -Vec3::Z),
            &[(0.0, 0.0605), (0.08, 0.062)],
            14,
            CREAM,
        );
    });
    it.bar(at(-0.2, 0.18, -0.08), at(-0.2, 0.27, -0.1), 0.014, 8, DARK);
    for layer in 0..4_u8 {
        upright(
            it,
            at(0.13, 0.12 + 0.004 * f32::from(layer), -0.1),
            &[(0.0, 0.045), (0.0035, 0.045)],
            12,
            [0.65, 0.28 + 0.02 * f32::from(layer), 0.26, 1.0],
        );
    }
}

/// Glass jars full of sweets, on steps.
pub(crate) fn sweet_jars(it: &mut Solid, color: Color) {
    for (y, z) in [(0.03, -0.12), (0.09, 0.02), (0.15, 0.16)] {
        it.bevelled(at(0.0, y, z), at(0.66, y * 2.0, 0.14), 0.005, color);
    }
    for (x, z, number) in each(4, 3) {
        let foot = at(x * 0.158, 0.06 + 0.12 * (z + 1.0), 0.02 + z * 0.14);
        let tone = [
            RED,
            YELLOW,
            [0.1, 0.5, 0.12, 1.0],
            [0.75, 0.25, 0.5, 1.0],
            [0.1, 0.35, 0.75, 1.0],
        ][usize::from(number * 2 % 5)];
        upright(
            it,
            foot,
            &[(0.0, 0.055), (0.01, 0.062), (0.12, 0.062)],
            10,
            tone,
        );
        upright(
            it,
            foot,
            &[(0.115, 0.0625), (0.15, 0.0625), (0.165, 0.045)],
            10,
            PANE,
        );
        upright(
            it,
            foot,
            &[(0.163, 0.05), (0.19, 0.05), (0.195, 0.015), (0.21, 0.012)],
            8,
            STEEL,
        );
        label(
            it,
            (foot.x, foot.y + 0.06),
            foot.z - 0.0625,
            (0.05, 0.035),
            WHITE,
        );
        for (sin, cos, sweet) in turns(5) {
            orb(
                it,
                foot + at(sin * 0.052, 0.03 + 0.03 * f32::from(sweet % 3), cos * 0.052),
                cube(0.03),
                4,
                shade(tone, 1.5),
            );
        }
    }
}

/// Scales that weigh fruit and print its price.
pub(crate) fn shop_scales(it: &mut Solid, color: Color) {
    it.bevelled(at(0.0, 0.05, 0.0), at(0.36, 0.1, 0.36), 0.015, color);
    it.bevelled(at(0.0, 0.115, 0.0), at(0.36, 0.014, 0.3), 0.004, STEEL);
    it.bar(at(0.0, 0.08, 0.16), at(0.0, 0.46, 0.16), 0.02, 9, STEEL);
    it.bevelled(at(0.0, 0.5, 0.15), at(0.3, 0.13, 0.05), 0.01, color);
    label(it, (0.0, 0.51), 0.1235, (0.25, 0.07), LIT);
    it.block(at(0.0, 0.5, 0.1765), at(0.25, 0.09, 0.004), LIT);
    bowl(it, at(0.0, 0.122, -0.02), (0.13, 0.05), STEEL);
    for (sin, cos, number) in turns(5) {
        orb(
            it,
            at(sin * 0.06, 0.175, -0.02 + cos * 0.06),
            cube(0.075),
            9,
            if number % 2 == 0 {
                RED
            } else {
                [0.35, 0.5, 0.08, 1.0]
            },
        );
    }
}

/// Greeting cards in a tall rack.
pub(crate) fn card_wall(it: &mut Solid, color: Color) {
    it.bevelled(at(0.0, 0.92, 0.12), at(1.2, 1.84, 0.05), 0.008, color);
    it.bevelled(at(0.0, 0.08, 0.0), at(1.2, 0.16, 0.34), 0.008, color);
    for row in 0..7_u8 {
        let y = 0.24 + 0.225 * f32::from(row);
        it.block(at(0.0, y, 0.05), at(1.16, 0.012, 0.1), shade(color, 0.6));
        it.block(at(0.0, y + 0.025, 0.0), at(1.16, 0.05, 0.005), PANE);
        for (x, _, number) in each(8, 1) {
            let tone = gay(number * 3 + row * 2);
            turned(it, at(x * 0.143, y + 0.1, 0.055), (Vec3::X, 0.16), |it| {
                it.block(
                    Vec3::ZERO,
                    at(0.12, 0.18, 0.012),
                    if (number + row) % 3 == 0 { tone } else { WHITE },
                );
                let spot = if (number + row) % 3 == 0 { CREAM } else { tone };
                if number % 2 == 0 {
                    it.turned(
                        (at(0.0, 0.02, -0.006), -Vec3::Z),
                        &[(0.0, 0.035), (0.002, 0.034)],
                        8,
                        spot,
                    );
                } else {
                    label(it, (0.0, 0.03), -0.0065, (0.07, 0.05), spot);
                }
            });
        }
    }
    label(it, (0.0, 1.8), 0.0935, (0.7, 0.06), CREAM);
}

/// A tall pole with bars for coats, all in one row of colours.
pub(crate) fn garment_tower(it: &mut Solid, color: Color) {
    stand(it, (0.32, 1.7), IRON);
    for (sin, cos, _) in turns(4) {
        it.bar(
            at(0.0, 1.62, 0.0),
            at(sin * 0.38, 1.62, cos * 0.38),
            0.012,
            7,
            STEEL,
        );
    }
    for (sin, cos, arm) in turns(4) {
        for step in 0..4_u8 {
            let out = 0.16 + 0.065 * f32::from(step);
            let tone = if arm % 2 == 0 {
                shade(color, 0.7 + 0.2 * f32::from(step))
            } else {
                gay(arm + step)
            };
            turned(
                it,
                at(sin * out, 0.0, cos * out),
                (Vec3::Y, sin.abs() * std::f32::consts::FRAC_PI_2),
                |it| {
                    let shirt = [
                        (-0.17, 0.95),
                        (0.17, 0.95),
                        (0.17, 1.34),
                        (0.23, 1.22),
                        (0.27, 1.28),
                        (0.18, 1.5),
                        (0.05, 1.53),
                        (-0.05, 1.53),
                        (-0.18, 1.5),
                        (-0.27, 1.28),
                        (-0.23, 1.22),
                        (-0.17, 1.34),
                    ];
                    it.plate(Vec3::ZERO, &shirt, 0.034, (tone, shade(tone, 0.8)));
                    it.pipe(
                        &[at(0.0, 1.52, 0.0), at(0.0, 1.6, 0.0), at(0.012, 1.638, 0.0)],
                        0.004,
                        4,
                        STEEL,
                    );
                },
            );
        }
    }
}

/// A trolley for restaurants with dishes to clear away.
pub(crate) fn serving_trolley(it: &mut Solid, color: Color) {
    for (x, z) in corners(0.4, 0.21) {
        wheel(it, at(x, 0.05, z), (0.05, 0.025), STEEL);
        it.bar(at(x, 0.08, z), at(x, 0.94, z), 0.012, 7, STEEL);
    }
    for (row, y) in [0.2_f32, 0.52, 0.84].into_iter().enumerate() {
        it.bevelled(
            at(0.0, y, 0.0),
            at(0.84, 0.025, 0.48),
            0.006,
            if row == 1 { color } else { STEEL },
        );
        for (x, _, number) in each(3, 1) {
            let foot = at(x * 0.26, y + 0.013, 0.02);
            match (usize::from(number) + row) % 3 {
                0 => {
                    for plate in 0..3_u8 {
                        upright(
                            it,
                            foot + Vec3::Y * 0.012 * f32::from(plate),
                            &[(0.0, 0.07), (0.01, 0.11), (0.012, 0.105)],
                            14,
                            WHITE,
                        );
                    }
                }
                1 => {
                    for (x, z) in corners(0.045, 0.06) {
                        upright(
                            it,
                            foot + at(x, 0.0, z),
                            &[(0.0, 0.026), (0.1, 0.034)],
                            9,
                            PANE,
                        );
                    }
                }
                _ => {
                    it.bevelled(
                        foot + Vec3::Y * 0.05,
                        at(0.2, 0.1, 0.26),
                        0.01,
                        shade(color, 0.6),
                    );
                    for z in [-0.06, 0.0, 0.06] {
                        it.bar(
                            foot + at(0.0, 0.09, z),
                            foot + at(0.02, 0.17, z),
                            0.005,
                            5,
                            STEEL,
                        );
                    }
                }
            }
        }
    }
    it.pipe(
        &[
            at(-0.4, 0.93, -0.21),
            at(-0.47, 0.95, -0.18),
            at(-0.47, 0.95, 0.18),
            at(-0.4, 0.93, 0.21),
        ],
        0.011,
        7,
        STEEL,
    );
    flask(
        it,
        at(0.3, 0.853, 0.16),
        (0.035, 0.26),
        ([0.05, 0.2, 0.08, 1.0], RED),
    );
}
