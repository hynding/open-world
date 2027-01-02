//! What is held to work or to play with. Every one points along -Z.

use super::{IRON, RUBBER, STEEL, WHITE, WOOD, at};
use crate::solid::{Color, Solid, round, shade};
use ow_math::{Quat, Vec3};
use std::f32::consts::FRAC_PI_2;

/// The way from the hand to the far end.
const AWAY: Vec3 = Vec3::new(0.0, 0.0, -1.0);

pub(crate) fn bat(it: &mut Solid, color: Color) {
    let hand = (at(0.0, 0.0, 0.42), AWAY);
    it.turned(
        hand,
        &[(0.0, 0.02), (0.012, 0.025), (0.024, 0.014)],
        14,
        color,
    );
    // The grip is wound with tape.
    let tape = |ring: u16| {
        (
            0.024 + 0.02 * f32::from(ring),
            0.0135 + 0.0015 * f32::from(ring % 2),
        )
    };
    let grip: Vec<_> = (0..14).map(tape).collect();
    it.turned(hand, &grip, 14, RUBBER);
    let barrel = [
        (0.28, 0.0135),
        (0.4, 0.017),
        (0.54, 0.027),
        (0.62, 0.0325),
        (0.8, 0.033),
        (0.83, 0.028),
        (0.84, 0.018),
    ];
    it.turned(hand, &barrel, 18, color);
    it.band(
        hand,
        ((0.655, 0.0335), (0.662, 0.0335)),
        18,
        shade(color, 0.35),
    );
    it.band(
        hand,
        ((0.7, 0.0335), (0.707, 0.0335)),
        18,
        shade(color, 0.35),
    );
}

pub(crate) fn crowbar(it: &mut Solid, color: Color) {
    // The hook goes up and back at the far end, and the foot bends a little at the near one.
    let path = [
        at(0.0, -0.012, 0.29),
        at(0.0, 0.0, 0.25),
        at(0.0, 0.0, -0.24),
        at(0.0, 0.008, -0.285),
        at(0.0, 0.032, -0.31),
        at(0.0, 0.06, -0.312),
        at(0.0, 0.076, -0.295),
    ];
    it.pipe(&path, 0.0115, 6, color);
    let tip = shade(STEEL, 0.8);
    for side in [-1.0, 1.0] {
        let turned = Quat::from_rotation_y(side * 0.12);
        it.placed(at(side * 0.008, 0.08, -0.283), turned, |it| {
            it.bevelled(Vec3::ZERO, at(0.011, 0.01, 0.04), 0.002, tip);
        });
    }
    let foot = Quat::from_rotation_x(0.25);
    it.placed(at(0.0, -0.018, 0.307), foot, |it| {
        it.bevelled(Vec3::ZERO, at(0.03, 0.008, 0.045), 0.002, tip);
    });
}

pub(crate) fn broom(it: &mut Solid, color: Color) {
    let hand = (at(0.0, 0.0, 0.65), AWAY);
    it.turned(
        hand,
        &[(0.0, 0.009), (0.01, 0.0125), (1.14, 0.0125)],
        10,
        color,
    );
    it.turned(hand, &[(1.09, 0.018), (1.15, 0.022)], 10, IRON);
    it.bevelled(
        at(0.0, 0.0, -0.515),
        at(0.3, 0.045, 0.045),
        0.008,
        shade(color, 0.75),
    );
    // The bristles stand in tufts and spread a little.
    let straw = [0.62, 0.5, 0.24, 1.0];
    for row in [-1.0_f32, 0.0, 1.0] {
        for tuft in 0..13_u8 {
            let share = f32::from(tuft) / 6.0 - 1.0;
            let from = at(share * 0.14, row * 0.013, -0.535);
            let long = 0.105 + 0.006 * f32::from((tuft * 7 + (row + 1.0) as u8 * 5) % 3);
            let to = from + at(share * 0.018, row * 0.008, -long);
            let tone = 0.8 + 0.1 * f32::from((tuft * 5 + 3) % 4);
            it.bar(from, to, 0.0075, 5, shade(straw, tone));
        }
    }
}

pub(crate) fn torch(it: &mut Solid, color: Color) {
    let tail = (at(0.0, 0.0, 0.11), AWAY);
    let body = [(0.0, 0.014), (0.006, 0.018), (0.03, 0.018)];
    it.turned(tail, &body, 16, color);
    // The grip is cut with rings.
    let ring = |step: u16| {
        (
            0.03 + 0.008 * f32::from(step),
            if step.is_multiple_of(2) {
                0.018
            } else {
                0.0165
            },
        )
    };
    let grip: Vec<_> = (0..12).map(ring).collect();
    it.turned(tail, &grip, 16, shade(color, 0.8));
    let head = [
        (0.118, 0.018),
        (0.15, 0.018),
        (0.168, 0.027),
        (0.215, 0.028),
        (0.22, 0.026),
    ];
    it.turned(tail, &head, 18, color);
    it.band(
        tail,
        ((0.2205, 0.0235), (0.2205, 0.0)),
        18,
        [0.95, 0.93, 0.82, 1.0],
    );
    it.bevelled(
        at(0.0, 0.0185, -0.022),
        at(0.01, 0.005, 0.02),
        0.0015,
        [0.5, 0.05, 0.04, 1.0],
    );
}

pub(crate) fn slingshot(it: &mut Solid, color: Color) {
    let fork = |side: f32| {
        [
            at(0.0, -0.015, 0.0),
            at(side * 0.03, 0.015, 0.0),
            at(side * 0.052, 0.05, 0.0),
            at(side * 0.052, 0.095, 0.0),
        ]
    };
    it.turned(
        (at(0.0, -0.1, 0.0), Vec3::Y),
        &[(0.0, 0.012), (0.01, 0.015), (0.09, 0.012)],
        10,
        color,
    );
    it.turned(
        (at(0.0, -0.09, 0.0), Vec3::Y),
        &[(0.0, 0.0165), (0.055, 0.0145)],
        10,
        RUBBER,
    );
    for side in [-1.0, 1.0] {
        it.pipe(&fork(side), 0.011, 8, color);
        it.band(
            (at(side * 0.052, 0.076, 0.0), Vec3::Y),
            ((0.0, 0.013), (0.01, 0.013)),
            8,
            IRON,
        );
        // The band hangs back from the fork to its leather.
        let band = [
            at(side * 0.052, 0.081, 0.012),
            at(side * 0.014, 0.068, 0.03),
        ];
        it.pipe(&band, 0.003, 5, [0.55, 0.32, 0.12, 1.0]);
    }
    it.bevelled(
        at(0.0, 0.068, 0.031),
        at(0.034, 0.02, 0.005),
        0.001,
        [0.2, 0.09, 0.04, 1.0],
    );
}

pub(crate) fn bow(it: &mut Solid, color: Color) {
    let limb = |up: f32| {
        [
            at(0.0, up * 0.07, -0.09),
            at(0.0, up * 0.25, -0.1),
            at(0.0, up * 0.45, -0.04),
            at(0.0, up * 0.58, 0.05),
            at(0.0, up * 0.64, 0.11),
        ]
    };
    it.bevelled(at(0.0, 0.0, -0.085), at(0.04, 0.2, 0.05), 0.008, RUBBER);
    for up in [-1.0, 1.0] {
        it.pipe(&limb(up), 0.011, 8, color);
    }
    let string = [at(0.0, -0.64, 0.11), at(0.0, 0.64, 0.11)];
    it.pipe(&string, 0.002, 5, [0.7, 0.68, 0.6, 1.0]);
}

pub(crate) fn arrow(it: &mut Solid, color: Color) {
    let shaft = [at(0.0, 0.0, -0.33), at(0.0, 0.0, 0.37)];
    it.pipe(&shaft, 0.004, 8, color);
    it.pipe(&[at(0.0, 0.0, -0.37), at(0.0, 0.0, -0.33)], 0.0055, 8, IRON);
    for turn in [0.0_f32, 2.094, 4.189] {
        let (sin, cos) = turn.sin_cos();
        let out = at(sin * 0.013, cos * 0.013, 0.31);
        let wide = at(0.002 + sin.abs() * 0.016, 0.002 + cos.abs() * 0.016, 0.08);
        it.bevelled(out, wide, 0.0005, [0.8, 0.25, 0.1, 1.0]);
    }
}

pub(crate) fn pepper_spray(it: &mut Solid, color: Color) {
    it.turned(
        (at(0.0, -0.08, 0.0), Vec3::Y),
        &[(0.0, 0.019), (0.004, 0.022), (0.1, 0.022), (0.115, 0.014)],
        14,
        color,
    );
    it.band(
        (at(0.0, -0.045, 0.0), Vec3::Y),
        ((0.0, 0.0225), (0.045, 0.0225)),
        14,
        [0.75, 0.72, 0.68, 1.0],
    );
    it.bevelled(at(0.0, 0.055, 0.0), at(0.03, 0.045, 0.034), 0.005, RUBBER);
    it.bevelled(
        at(0.0, 0.07, -0.018),
        at(0.01, 0.01, 0.012),
        0.002,
        [0.6, 0.1, 0.05, 1.0],
    );
}

pub(crate) fn handcuffs(it: &mut Solid, color: Color) {
    const AROUND: usize = 16;
    for side in [-1.0_f32, 1.0] {
        let ring: Vec<Vec3> = (0..=AROUND)
            .map(|step| {
                let turn = std::f32::consts::TAU * step as f32 / AROUND as f32;
                at(side * 0.06 + turn.sin() * 0.034, 0.0, turn.cos() * 0.039)
            })
            .collect();
        it.pipe(&ring, 0.005, 8, color);
        it.bevelled(
            at(side * 0.024, 0.0, 0.0),
            at(0.014, 0.016, 0.026),
            0.003,
            color,
        );
    }
    it.pipe(&[at(-0.018, 0.0, 0.0), at(0.018, 0.0, 0.0)], 0.004, 6, IRON);
}

/// The grip of something fired, with a guard before it, below `under` and at `z`.
fn trigger_grip(it: &mut Solid, under: f32, z: f32) {
    it.placed(
        at(0.0, under - 0.045, z),
        Quat::from_rotation_x(-0.25),
        |it| {
            it.bevelled(Vec3::ZERO, at(0.03, 0.1, 0.04), 0.008, RUBBER);
            for ridge in 0..3_u8 {
                let up = 0.02 - 0.022 * f32::from(ridge);
                it.bevelled(at(0.0, up, -0.02), at(0.027, 0.006, 0.006), 0.002, RUBBER);
            }
        },
    );
    let guard = [
        at(0.0, under, z - 0.02),
        at(0.0, under - 0.034, z - 0.026),
        at(0.0, under - 0.036, z - 0.062),
        at(0.0, under, z - 0.072),
    ];
    it.pipe(&guard, 0.0035, 5, IRON);
    it.bevelled(
        at(0.0, under - 0.014, z - 0.042),
        at(0.007, 0.028, 0.006),
        0.002,
        STEEL,
    );
}

pub(crate) fn paint_marker(it: &mut Solid, color: Color) {
    // The body, the barrel with its ports, the bottle of air behind and the hopper on top.
    it.bevelled(at(0.0, 0.01, 0.03), at(0.04, 0.06, 0.2), 0.008, color);
    it.bevelled(at(0.0, 0.043, 0.03), at(0.022, 0.008, 0.19), 0.002, IRON);
    let muzzle = (at(0.0, 0.018, -0.07), AWAY);
    it.turned(
        muzzle,
        &[(0.0, 0.016), (0.03, 0.016), (0.03, 0.0115), (0.19, 0.0115)],
        12,
        IRON,
    );
    it.band(
        muzzle,
        ((0.1905, 0.007), (0.1905, 0.0)),
        10,
        [0.0, 0.0, 0.0, 1.0],
    );
    for port in 0..4_u8 {
        let z = -0.17 - 0.02 * f32::from(port);
        it.block(at(0.0, 0.0295, z), at(0.004, 0.001, 0.008), STEEL);
    }
    let bottle = (at(0.0, -0.005, 0.13), -AWAY);
    let round_ends = [
        (0.0, 0.012),
        (0.018, 0.014),
        (0.03, 0.03),
        (0.11, 0.03),
        (0.125, 0.02),
        (0.13, 0.008),
    ];
    it.turned(bottle, &round_ends, 14, shade(color, 0.45));
    it.bar(at(0.0, 0.04, 0.0), at(0.0, 0.07, 0.0), 0.012, 10, IRON);
    it.ball(at(0.0, 0.1, 0.015), at(0.08, 0.08, 0.15), 14, &|_| {
        [0.05, 0.05, 0.06, 1.0]
    });
    it.bevelled(at(0.0, 0.137, 0.03), at(0.04, 0.008, 0.05), 0.002, color);
    trigger_grip(it, -0.02, 0.06);
}

pub(crate) fn net_launcher(it: &mut Solid, color: Color) {
    let back = (at(0.0, 0.04, 0.2), AWAY);
    it.turned(
        back,
        &[(0.0, 0.03), (0.012, 0.036), (0.3, 0.036)],
        16,
        color,
    );
    // It widens to a mouth, in which the folded net shows.
    let mouth = [
        (0.3, 0.036),
        (0.36, 0.045),
        (0.47, 0.062),
        (0.48, 0.065),
        (0.48, 0.056),
        (0.44, 0.05),
    ];
    for pair in mouth.windows(2) {
        if let [low, high] = pair {
            it.band(back, (*low, *high), 16, shade(color, 0.55));
        }
    }
    it.band(
        back,
        ((0.44, 0.052), (0.45, 0.0)),
        16,
        [0.32, 0.4, 0.3, 1.0],
    );
    for ring in [0.05, 0.27] {
        it.turned(back, &[(ring, 0.039), (ring + 0.018, 0.039)], 16, IRON);
    }
    it.bevelled(at(0.0, 0.086, 0.04), at(0.014, 0.022, 0.1), 0.004, IRON);
    it.bevelled(at(0.0, 0.03, 0.24), at(0.03, 0.07, 0.08), 0.01, RUBBER);
    it.bar(
        at(0.0, -0.004, -0.09),
        at(0.0, -0.07, -0.09),
        0.015,
        10,
        RUBBER,
    );
    trigger_grip(it, 0.006, 0.12);
}

pub(crate) fn cutters(it: &mut Solid, color: Color) {
    for side in [-1.0_f32, 1.0] {
        let handle = [
            at(side * 0.014, 0.0, -0.17),
            at(side * 0.03, 0.0, -0.1),
            at(side * 0.055, 0.0, 0.06),
            at(side * 0.068, 0.0, 0.16),
        ];
        it.pipe(&handle, 0.011, 8, color);
        let grip = [at(side * 0.067, 0.0, 0.15), at(side * 0.07, 0.0, 0.32)];
        it.pipe(&grip, 0.0145, 10, RUBBER);
        // The jaws close on each other at the far end.
        let outline = [
            (side * 0.002, -0.32),
            (side * 0.016, -0.3),
            (side * 0.032, -0.24),
            (side * 0.026, -0.165),
            (side * 0.004, -0.165),
            (side * 0.002, -0.235),
        ];
        it.placed(
            at(0.0, side * 0.002, 0.0),
            Quat::from_rotation_x(FRAC_PI_2),
            |it| {
                it.plate(Vec3::ZERO, &outline, 0.018, (STEEL, shade(STEEL, 0.7)));
            },
        );
    }
    it.bevelled(at(0.0, 0.0, -0.18), at(0.05, 0.03, 0.03), 0.004, IRON);
    for z in [-0.18, -0.215] {
        it.bar(at(0.0, -0.021, z), at(0.0, 0.021, z), 0.007, 8, STEEL);
    }
}

pub(crate) fn sledgehammer(it: &mut Solid, color: Color) {
    let hand = (at(0.0, 0.0, 0.44), AWAY);
    it.turned(
        hand,
        &[(0.0, 0.016), (0.02, 0.019), (0.3, 0.015), (0.88, 0.016)],
        12,
        WOOD,
    );
    it.turned(hand, &[(0.03, 0.0195), (0.24, 0.0175)], 12, RUBBER);
    let face = (at(-0.085, 0.0, -0.395), Vec3::X);
    let head = [(0.0, 0.028), (0.008, 0.034), (0.05, 0.034), (0.06, 0.029)];
    it.turned(face, &head, 8, color);
    it.turned(face, &[(0.06, 0.029), (0.11, 0.029)], 8, shade(color, 0.8));
    it.turned(
        face,
        &[(0.11, 0.029), (0.12, 0.034), (0.162, 0.034), (0.17, 0.028)],
        8,
        color,
    );
}

pub(crate) fn wrench(it: &mut Solid, color: Color) {
    it.bevelled(at(0.0, 0.0, 0.02), at(0.024, 0.011, 0.27), 0.004, color);
    it.bevelled(
        at(0.0, 0.0, 0.02),
        at(0.012, 0.0125, 0.2),
        0.001,
        shade(color, 0.6),
    );
    // The ring by the hand, and the two jaws away from it.
    let ring = round(at(0.0, 0.0, 0.18), Vec3::Y, (0.0215, 0.0215), 14);
    it.hoop(&ring, 0.0085, 8, color);
    for side in [-1.0_f32, 1.0] {
        let jaw = [
            (side * 0.004, -0.115),
            (side * 0.03, -0.135),
            (side * 0.0375, -0.165),
            (side * 0.032, -0.2),
            (side * 0.018, -0.21),
            (side * 0.016, -0.17),
            (side * 0.002, -0.155),
        ];
        it.placed(Vec3::ZERO, Quat::from_rotation_x(FRAC_PI_2), |it| {
            it.plate(Vec3::ZERO, &jaw, 0.017, (color, shade(color, 0.75)));
        });
    }
}

pub(crate) fn skateboard(it: &mut Solid, color: Color) {
    // The deck turns up at the nose and the tail. Its top is gritty, its underside painted.
    let deck = |z: f32| {
        let past = (z.abs() - 0.27).max(0.0);
        let end = ((z.abs() - 0.3) / 0.1).clamp(0.0, 1.0);
        (0.035 + past * past * 1.7, 0.105 * (1.0 - end * end * 0.75))
    };
    const STEPS: u16 = 16;
    let place = |step: u16| (f32::from(step) / f32::from(STEPS) - 0.5) * 0.8;
    let thick = 0.012;
    for step in 0..STEPS {
        let (z, next) = (place(step), place(step + 1));
        let ((up, half), (up_next, half_next)) = (deck(z), deck(next));
        let corner = |side: f32, is_next: bool, down: f32| {
            let (z, up, half) = if is_next {
                (next, up_next, half_next)
            } else {
                (z, up, half)
            };
            at(side * half, up - down, z)
        };
        let top = [
            corner(-1.0, true, 0.0),
            corner(1.0, true, 0.0),
            corner(1.0, false, 0.0),
            corner(-1.0, false, 0.0),
        ];
        it.face(&top, RUBBER);
        let under = [
            corner(-1.0, false, thick),
            corner(1.0, false, thick),
            corner(1.0, true, thick),
            corner(-1.0, true, thick),
        ];
        it.face(&under, color);
        let right = [
            corner(1.0, false, thick),
            corner(1.0, false, 0.0),
            corner(1.0, true, 0.0),
            corner(1.0, true, thick),
        ];
        it.face(&right, WOOD);
        let left = [
            corner(-1.0, true, thick),
            corner(-1.0, true, 0.0),
            corner(-1.0, false, 0.0),
            corner(-1.0, false, thick),
        ];
        it.face(&left, WOOD);
    }
    for end in [-1.0_f32, 1.0] {
        let (up, half) = deck(0.4);
        let mut rim = [
            at(-half, up - thick, end * 0.4),
            at(half, up - thick, end * 0.4),
            at(half, up, end * 0.4),
            at(-half, up, end * 0.4),
        ];
        if end < 0.0 {
            rim.reverse();
        }
        it.face(&rim, WOOD);
        let z = end * 0.21;
        it.bevelled(at(0.0, 0.016, z), at(0.05, 0.014, 0.075), 0.004, STEEL);
        it.bar(at(-0.09, -0.012, z), at(0.09, -0.012, z), 0.007, 8, STEEL);
        it.bevelled(at(0.0, 0.0, z), at(0.07, 0.028, 0.03), 0.008, STEEL);
        for side in [-1.0_f32, 1.0] {
            let wheel = [(0.0, 0.021), (0.005, 0.026), (0.029, 0.026), (0.034, 0.021)];
            it.turned(
                (at(side * 0.08 - 0.017, -0.012, z), Vec3::X),
                &wheel,
                14,
                WHITE,
            );
            it.bar(
                at(side * 0.098, -0.012, z),
                at(side * 0.1, -0.012, z),
                0.008,
                8,
                IRON,
            );
        }
    }
}

pub(crate) fn axe(it: &mut Solid, color: Color) {
    // The shaft bends a little and thickens at its end, where the hand would slip off.
    let shaft = [
        at(-0.03, 0.0, 0.375),
        at(-0.036, 0.0, 0.3),
        at(-0.045, 0.0, 0.1),
        at(-0.04, 0.0, -0.15),
        at(-0.045, 0.0, -0.385),
    ];
    it.pipe(&shaft, 0.0125, 10, color);
    it.pipe(
        &[at(-0.028, 0.0, 0.385), at(-0.034, 0.0, 0.33)],
        0.015,
        10,
        shade(color, 0.7),
    );
    // The head: thick at the shaft, and a wide thin edge to one side.
    let head = [
        (-0.075, -0.3),
        (-0.01, -0.305),
        (0.05, -0.27),
        (0.05, -0.375),
        (-0.01, -0.355),
        (-0.075, -0.355),
    ];
    let lying = Quat::from_rotation_x(FRAC_PI_2);
    it.placed(Vec3::ZERO, lying, |it| {
        it.plate(Vec3::ZERO, &head, 0.03, (IRON, shade(IRON, 0.7)));
        let edge = [
            (0.05, -0.27),
            (0.085, -0.25),
            (0.095, -0.32),
            (0.085, -0.39),
            (0.05, -0.375),
        ];
        it.plate(Vec3::ZERO, &edge, 0.01, (STEEL, STEEL));
    });
}

pub(crate) fn binoculars(it: &mut Solid, color: Color) {
    let glass = [0.12, 0.2, 0.32, 1.0];
    for side in [-1.0_f32, 1.0] {
        // A wide barrel before, a body where the light is folded, and an eyepiece behind.
        let far = (at(side * 0.052, 0.0, -0.02), AWAY);
        it.turned(
            far,
            &[(0.0, 0.026), (0.03, 0.03), (0.055, 0.033), (0.06, 0.033)],
            16,
            color,
        );
        it.band(far, ((0.0605, 0.028), (0.0605, 0.0)), 16, glass);
        it.bevelled(
            at(side * 0.045, 0.0, 0.0),
            at(0.05, 0.062, 0.06),
            0.012,
            color,
        );
        let near = (at(side * 0.034, 0.005, 0.03), -AWAY);
        it.turned(
            near,
            &[(0.0, 0.017), (0.03, 0.017), (0.036, 0.021), (0.05, 0.021)],
            14,
            RUBBER,
        );
        it.band(near, ((0.0505, 0.013), (0.0505, 0.0)), 14, glass);
    }
    // The hinge between them, with the wheel that sharpens the picture.
    it.bevelled(at(0.0, 0.0, 0.0), at(0.05, 0.02, 0.05), 0.004, IRON);
    it.bar(at(0.0, 0.012, 0.0), at(0.0, 0.012, 0.035), 0.012, 12, IRON);
}

pub(crate) fn line_launcher(it: &mut Solid, color: Color) {
    let back = (at(0.0, 0.05, 0.16), AWAY);
    it.turned(
        back,
        &[(0.0, 0.024), (0.01, 0.028), (0.3, 0.028), (0.31, 0.024)],
        14,
        color,
    );
    for ring in [0.04, 0.26] {
        it.turned(back, &[(ring, 0.031), (ring + 0.02, 0.031)], 14, IRON);
    }
    // The hook in its mouth: a shaft with a point and three barbs.
    it.bar(at(0.0, 0.05, -0.15), at(0.0, 0.05, -0.24), 0.009, 8, STEEL);
    it.turned(
        (at(0.0, 0.05, -0.23), AWAY),
        &[(0.0, 0.016), (0.055, 0.002)],
        8,
        STEEL,
    );
    for barb in 0..3_u8 {
        let turned = Quat::from_rotation_z(f32::from(barb) * std::f32::consts::TAU / 3.0);
        it.placed(at(0.0, 0.05, 0.0), turned, |it| {
            it.pipe(
                &[at(0.0, 0.01, -0.235), at(0.0, 0.034, -0.195)],
                0.004,
                5,
                STEEL,
            );
        });
    }
    // The drum of line across, between two cheeks.
    let drum = |side: f32| (at(side * 0.06, -0.02, -0.04), Vec3::X * -side);
    it.turned(
        drum(1.0),
        &[(0.01, 0.038), (0.11, 0.038)],
        14,
        [0.16, 0.17, 0.18, 1.0],
    );
    for side in [-1.0, 1.0] {
        it.turned(
            drum(side),
            &[(0.0, 0.05), (0.012, 0.05)],
            16,
            shade(color, 0.6),
        );
    }
    it.bevelled(at(0.0, 0.04, 0.24), at(0.03, 0.08, 0.16), 0.01, RUBBER);
    it.bevelled(at(0.0, 0.086, 0.02), at(0.014, 0.02, 0.08), 0.003, IRON);
    trigger_grip(it, 0.022, 0.13);
}

/// Lies flat, with the side that one looks at up.
pub(crate) fn shot_hole(it: &mut Solid, color: Color) {
    const DARK: Color = [0.006, 0.006, 0.006, 1.0];
    it.turned(
        (at(0.0, 0.0, 0.0), Vec3::Y),
        &[(0.0, 0.0165), (0.0015, 0.0165)],
        9,
        DARK,
    );
    // The rim stands up in torn points, some longer than others.
    const POINTS: usize = 9;
    let on = |turn: f32, out: f32, up: f32| {
        let (sin, cos) = (turn * std::f32::consts::TAU / POINTS as f32).sin_cos();
        at(sin * out, up, cos * out)
    };
    for (point, reach) in [
        0.025, 0.0205, 0.023, 0.0195, 0.025, 0.021, 0.024, 0.02, 0.025,
    ]
    .into_iter()
    .enumerate()
    {
        let turn = point as f32;
        let tip = on(turn + 0.5, reach, 0.0);
        let (left, right) = (on(turn, 0.014, 0.0), on(turn + 1.0, 0.014, 0.0));
        let (high_left, high_right) = (
            on(turn, 0.0155, 0.007 * reach / 0.025),
            on(turn + 1.0, 0.0155, 0.004),
        );
        it.face(
            &[high_left, high_right, tip],
            shade(color, 0.85 + 0.3 * (turn % 2.0)),
        );
        it.face(&[left, right, high_right, high_left], shade(color, 0.5));
    }
}
