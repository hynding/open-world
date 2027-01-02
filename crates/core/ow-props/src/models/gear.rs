//! Gear for the water, the air and the road.

use super::{IRON, RUBBER, STEEL, WHITE, at};
use crate::solid::{Color, Solid, round, shade};
use ow_math::{Quat, Vec3};
use std::f32::consts::TAU;

pub(crate) fn first_aid_kit(it: &mut Solid, color: Color) {
    it.bevelled(at(0.0, -0.015, 0.0), at(0.26, 0.17, 0.082), 0.014, color);
    // The seam between its halves, the clasps, the handle, and a white cross.
    it.bevelled(
        at(0.0, -0.015, 0.0),
        at(0.262, 0.172, 0.004),
        0.001,
        shade(color, 0.5),
    );
    for x in [-0.08, 0.08] {
        it.bevelled(at(x, 0.066, -0.002), at(0.028, 0.014, 0.04), 0.003, WHITE);
    }
    let handle = [
        at(-0.045, 0.068, 0.0),
        at(-0.04, 0.094, 0.0),
        at(0.04, 0.094, 0.0),
        at(0.045, 0.068, 0.0),
    ];
    it.pipe(&handle, 0.006, 7, WHITE);
    for z in [-0.0425, 0.0425] {
        it.block(at(0.0, -0.015, z), at(0.09, 0.03, 0.002), WHITE);
        it.block(at(0.0, -0.015, z), at(0.03, 0.09, 0.0024), WHITE);
    }
}

pub(crate) fn towel(it: &mut Solid, color: Color) {
    let end = (at(-0.2, 0.0, 0.0), Vec3::X);
    // Striped along its length, and its ends show how it is rolled.
    let stripes = [0.0, 0.05, 0.075, 0.1, 0.125, 0.275, 0.3, 0.325, 0.35, 0.4];
    for (number, pair) in stripes.windows(2).enumerate() {
        if let [from, to] = pair {
            let tint = if number % 2 == 0 { color } else { WHITE };
            it.band(end, ((*from, 0.063), (*to, 0.063)), 18, tint);
        }
    }
    for (x, out) in [(-0.2, -1.0_f32), (0.2, 1.0)] {
        for ring in 0..6_u8 {
            let radius = 0.063 - 0.0105 * f32::from(ring);
            let tone = if ring % 2 == 0 { 0.6 } else { 1.0 };
            let inner = (radius - 0.0105).max(0.0);
            it.band(
                (at(x, 0.0, 0.0), Vec3::X * out),
                ((0.0, radius), (0.0, inner)),
                18,
                shade(color, tone),
            );
        }
    }
}

/// A rope that goes round and round, in rings that lie on each other.
fn coil(it: &mut Solid, middle: Vec3, (out, thick): (f32, f32), rings: u8, color: Color) {
    for ring in 0..rings {
        let number = f32::from(ring);
        let level = f32::from(ring / 2);
        let radius = out - if ring % 2 == 0 { 0.0 } else { thick * 1.8 } - level * thick * 0.25;
        let up = level * thick * 1.7;
        let aside = at((number * 2.4).sin(), 0.0, (number * 1.7).cos()) * (thick * 0.3);
        let path: Vec<Vec3> = round(middle + aside + Vec3::Y * up, Vec3::Y, (radius, radius), 20);
        it.hoop(
            &path,
            thick,
            6,
            shade(color, 0.86 + 0.07 * f32::from(ring % 3)),
        );
    }
}

pub(crate) fn rope_coil(it: &mut Solid, color: Color) {
    coil(it, at(0.0, -0.041, 0.0), (0.16, 0.0125), 8, color);
    // Bound twice, with an end left over.
    for side in [-1.0_f32, 1.0] {
        let ring = round(at(side * 0.146, 0.0, 0.0), Vec3::Z, (0.032, 0.05), 12);
        it.hoop(&ring, 0.005, 5, shade(color, 0.6));
    }
    let end = [
        at(0.0, -0.035, 0.12),
        at(0.03, 0.03, 0.08),
        at(0.02, 0.012, 0.03),
        at(-0.02, -0.03, 0.01),
    ];
    it.pipe(&end, 0.0125, 6, color);
}

pub(crate) fn snorkel(it: &mut Solid, color: Color) {
    // The mask: a skirt of rubber, a frame of two panes, and its strap.
    let frame = round(at(-0.03, -0.09, -0.03), Vec3::Z, (0.075, 0.05), 20);
    it.hoop(&frame, 0.0125, 8, color);
    let skirt = round(at(-0.03, -0.09, 0.0), Vec3::Z, (0.068, 0.045), 20);
    it.hoop(&skirt, 0.018, 8, RUBBER);
    let pane: Vec<(f32, f32)> = round(Vec3::ZERO, Vec3::Z, (0.07, 0.045), 20)
        .into_iter()
        .map(|at| (at.x, at.y))
        .collect();
    let glass = [0.2, 0.34, 0.4, 1.0];
    it.plate(at(-0.03, -0.09, -0.03), &pane, 0.006, (glass, glass));
    it.bevelled(
        at(-0.03, -0.112, -0.035),
        at(0.026, 0.05, 0.03),
        0.008,
        color,
    );
    let strap = [
        at(-0.105, -0.09, -0.01),
        at(-0.1, -0.09, 0.05),
        at(-0.03, -0.09, 0.08),
        at(0.04, -0.09, 0.05),
        at(0.045, -0.09, -0.01),
    ];
    it.pipe(&strap, 0.007, 6, RUBBER);
    // The tube, bent at the mouth.
    let tube = [
        at(0.03, -0.165, -0.01),
        at(0.06, -0.182, 0.0),
        at(0.088, -0.165, 0.0),
        at(0.094, -0.11, 0.0),
        at(0.094, 0.1, 0.0),
        at(0.088, 0.17, 0.0),
    ];
    it.pipe(&tube, 0.0115, 9, color);
    it.bar(
        at(0.0935, 0.115, 0.0),
        at(0.087, 0.2, 0.0),
        0.0135,
        9,
        [0.85, 0.35, 0.03, 1.0],
    );
    it.bevelled(
        at(0.025, -0.163, -0.012),
        at(0.03, 0.026, 0.02),
        0.006,
        RUBBER,
    );
}

pub(crate) fn scuba_tank(it: &mut Solid, color: Color) {
    let foot = (at(0.0, -0.34, 0.05), Vec3::Y);
    it.turned(
        foot,
        &[(0.0, 0.085), (0.05, 0.092), (0.055, 0.09)],
        18,
        RUBBER,
    );
    let tank = [
        (0.03, 0.088),
        (0.48, 0.088),
        (0.53, 0.078),
        (0.565, 0.05),
        (0.58, 0.022),
        (0.6, 0.02),
    ];
    it.turned(foot, &tank, 20, color);
    it.turned(foot, &[(0.44, 0.0885), (0.475, 0.0885)], 20, WHITE);
    it.turned(foot, &[(0.6, 0.026), (0.64, 0.026)], 10, STEEL);
    it.bar(at(0.02, 0.28, 0.05), at(0.08, 0.28, 0.05), 0.02, 10, RUBBER);
    // The harness: a plate, the jacket's two sides, and the bands round the tank.
    it.bevelled(at(0.0, -0.04, -0.06), at(0.25, 0.42, 0.045), 0.02, IRON);
    for up in [0.0, 0.14] {
        it.turned(foot, &[(0.15 + up, 0.0925), (0.19 + up, 0.0925)], 20, IRON);
    }
    for side in [-1.0_f32, 1.0] {
        let strap = [
            at(side * 0.08, 0.16, -0.06),
            at(side * 0.085, 0.13, -0.115),
            at(side * 0.1, -0.02, -0.128),
            at(side * 0.115, -0.18, -0.08),
        ];
        it.pipe(&strap, 0.012, 6, IRON);
        it.ball(
            at(side * 0.105, -0.12, -0.05),
            at(0.09, 0.2, 0.1),
            10,
            &|_| shade(IRON, 1.6),
        );
    }
    // The hose to its mouthpiece.
    let hose = [
        at(-0.02, 0.28, 0.05),
        at(-0.1, 0.3, 0.04),
        at(-0.14, 0.2, -0.02),
        at(-0.115, 0.06, -0.09),
    ];
    it.pipe(&hose, 0.008, 6, RUBBER);
    it.ball(at(-0.11, 0.045, -0.095), at(0.06, 0.06, 0.045), 10, &|_| {
        [0.75, 0.55, 0.03, 1.0]
    });
}

pub(crate) fn jerry_can(it: &mut Solid, color: Color) {
    it.bevelled(at(0.0, -0.04, 0.0), at(0.165, 0.32, 0.32), 0.022, color);
    // An X pressed into either side.
    for side in [-1.0_f32, 1.0] {
        for tilt in [-0.72_f32, 0.72] {
            it.placed(
                at(side * 0.0825, -0.05, 0.0),
                Quat::from_rotation_x(tilt),
                |it| {
                    it.bevelled(Vec3::ZERO, at(0.005, 0.3, 0.022), 0.002, shade(color, 0.72));
                },
            );
        }
    }
    // Three handles side by side, and the spout with its cap.
    for x in [-0.045_f32, 0.0, 0.045] {
        let handle = [
            at(x, 0.115, 0.1),
            at(x, 0.175, 0.08),
            at(x, 0.175, -0.03),
            at(x, 0.115, -0.05),
        ];
        it.pipe(&handle, 0.0095, 7, color);
    }
    let spout = at(0.0, 0.55, -0.8).normalize_or(Vec3::Y);
    let foot = at(0.0, 0.1, -0.1);
    it.turned((foot, spout), &[(0.0, 0.032), (0.05, 0.026)], 12, color);
    it.turned(
        (foot, spout),
        &[(0.05, 0.03), (0.07, 0.03), (0.074, 0.026)],
        12,
        IRON,
    );
}

pub(crate) fn pack(it: &mut Solid, color: Color) {
    let dark = shade(color, 0.5);
    it.bevelled(at(0.0, 0.0, 0.0), at(0.32, 0.48, 0.15), 0.04, color);
    // The lid, a pocket with its zip, and the sides.
    it.bevelled(at(0.0, 0.2, 0.004), at(0.34, 0.1, 0.17), 0.035, dark);
    it.bevelled(
        at(0.0, -0.09, 0.08),
        at(0.25, 0.2, 0.05),
        0.02,
        shade(color, 0.85),
    );
    it.bevelled(at(0.0, 0.0, 0.106), at(0.2, 0.006, 0.004), 0.001, STEEL);
    for side in [-1.0_f32, 1.0] {
        it.bevelled(
            at(side * 0.16, -0.12, 0.0),
            at(0.036, 0.18, 0.1),
            0.014,
            dark,
        );
        let strap = [
            at(side * 0.08, 0.2, -0.07),
            at(side * 0.09, 0.16, -0.112),
            at(side * 0.105, 0.0, -0.122),
            at(side * 0.12, -0.16, -0.1),
            at(side * 0.13, -0.2, -0.07),
        ];
        it.pipe(&strap, 0.014, 6, dark);
        it.bevelled(
            at(side * 0.07, 0.03, 0.079),
            at(0.02, 0.4, 0.006),
            0.002,
            dark,
        );
    }
    let loop_up = [
        at(-0.035, 0.235, -0.03),
        at(-0.03, 0.247, -0.03),
        at(0.03, 0.247, -0.03),
        at(0.035, 0.235, -0.03),
    ];
    it.pipe(&loop_up, 0.006, 6, dark);
}

pub(crate) fn jetpack(it: &mut Solid, color: Color) {
    for side in [-1.0_f32, 1.0] {
        let x = side * 0.14;
        let tank = [
            (0.0, 0.05),
            (0.03, 0.085),
            (0.08, 0.095),
            (0.4, 0.095),
            (0.46, 0.075),
            (0.49, 0.03),
        ];
        it.turned((at(x, -0.13, 0.03), Vec3::Y), &tank, 18, color);
        for up in [0.12, 0.34] {
            it.turned(
                (at(x, -0.13, 0.03), Vec3::Y),
                &[(up, 0.098), (up + 0.02, 0.098)],
                18,
                IRON,
            );
        }
        // The nozzle flares below, dark inside.
        let nozzle = (at(x, -0.13, 0.03), -Vec3::Y);
        for (low, high) in [
            ((0.0, 0.045), (0.05, 0.035)),
            ((0.05, 0.035), (0.2, 0.075)),
            ((0.2, 0.075), (0.2, 0.068)),
            ((0.2, 0.068), (0.08, 0.0)),
        ] {
            let tint = if high.1 < 0.07 && low.1 > 0.05 {
                RUBBER
            } else {
                STEEL
            };
            it.band(nozzle, (low, high), 18, tint);
        }
        let pipe = [
            at(x, 0.34, 0.03),
            at(x * 0.7, 0.355, 0.03),
            at(0.0, 0.345, 0.03),
        ];
        it.pipe(&pipe, 0.011, 7, STEEL);
        // An arm forward to a grip for the hand.
        let arm = [
            at(side * 0.19, -0.1, 0.0),
            at(side * 0.225, -0.12, -0.07),
            at(side * 0.225, -0.12, -0.15),
        ];
        it.pipe(&arm, 0.012, 7, STEEL);
        it.bar(
            at(side * 0.225, -0.125, -0.15),
            at(side * 0.225, -0.05, -0.155),
            0.0165,
            8,
            RUBBER,
        );
        let strap = [
            at(side * 0.07, 0.24, -0.04),
            at(side * 0.08, 0.2, -0.1),
            at(side * 0.085, 0.0, -0.11),
            at(side * 0.08, -0.12, -0.05),
        ];
        it.pipe(&strap, 0.012, 6, IRON);
    }
    it.bevelled(at(0.0, 0.08, -0.03), at(0.26, 0.42, 0.05), 0.018, IRON);
    it.bevelled(
        at(0.0, 0.1, 0.05),
        at(0.08, 0.22, 0.09),
        0.015,
        shade(color, 0.6),
    );
    it.ball(at(0.0, 0.17, 0.095), at(0.045, 0.045, 0.02), 10, &|_| WHITE);
}

pub(crate) fn grapnel(it: &mut Solid, color: Color) {
    coil(
        it,
        at(0.0, -0.085, 0.035),
        (0.125, 0.007),
        10,
        [0.08, 0.08, 0.1, 1.0],
    );
    // The hook lies across the coil, with its line made fast to a ring.
    it.bar(at(0.0, -0.01, 0.1), at(0.0, -0.01, -0.115), 0.01, 8, color);
    it.hoop(
        &round(at(0.0, -0.01, 0.112), Vec3::X, (0.016, 0.016), 10),
        0.004,
        5,
        STEEL,
    );
    for claw in 0..4_u8 {
        let (sin, cos) = (f32::from(claw) / 4.0 * TAU + TAU / 8.0).sin_cos();
        let out = |far: f32, z: f32| at(cos * far, -0.01 + sin * far, z);
        let path = [
            out(0.0, -0.09),
            out(0.03, -0.135),
            out(0.075, -0.145),
            out(0.115, -0.115),
            out(0.142, -0.07),
        ];
        it.pipe(&path, 0.0075, 6, color);
    }
}

pub(crate) fn fishing_rod(it: &mut Solid, color: Color) {
    let butt = (at(0.0, 0.05, 0.9), at(0.0, 0.0, -1.0));
    let cork = [0.56, 0.4, 0.22, 1.0];
    it.turned(butt, &[(0.0, 0.013), (0.02, 0.014), (0.2, 0.012)], 10, cork);
    it.turned(butt, &[(0.2, 0.0125), (0.32, 0.0125)], 10, IRON);
    it.turned(butt, &[(0.32, 0.013), (0.4, 0.009)], 10, cork);
    it.turned(
        butt,
        &[(0.4, 0.0065), (1.1, 0.0045), (1.8, 0.002)],
        7,
        color,
    );
    // The rings the line goes through, and the line itself.
    let mut line = vec![at(0.0, -0.01, 0.62)];
    for (z, radius) in [
        (0.3, 0.014_f32),
        (0.0, 0.011),
        (-0.28, 0.009),
        (-0.54, 0.007),
        (-0.76, 0.006),
        (-0.895, 0.005),
    ] {
        let middle = at(0.0, 0.05 - radius - 0.006, z);
        it.hoop(
            &round(middle, Vec3::Z, (radius, radius), 10),
            0.0014,
            4,
            STEEL,
        );
        line.push(middle);
    }
    it.pipe(&line, 0.0009, 3, WHITE);
    // The reel hangs below with its spool and its crank.
    it.bevelled(at(0.0, 0.022, 0.635), at(0.012, 0.045, 0.03), 0.004, IRON);
    let reel = [
        (0.0, 0.026),
        (0.005, 0.028),
        (0.008, 0.02),
        (0.03, 0.02),
        (0.033, 0.028),
        (0.04, 0.024),
    ];
    it.turned(
        (at(0.0, -0.015, 0.655), at(0.0, 0.0, -1.0)),
        &reel,
        14,
        STEEL,
    );
    it.bar(
        at(0.0, -0.015, 0.65),
        at(0.03, -0.015, 0.65),
        0.004,
        6,
        IRON,
    );
    it.bar(
        at(0.03, -0.015, 0.65),
        at(0.03, -0.045, 0.665),
        0.003,
        6,
        STEEL,
    );
    it.bar(
        at(0.028, -0.046, 0.665),
        at(0.052, -0.046, 0.665),
        0.0065,
        8,
        RUBBER,
    );
}

pub(crate) fn surfboard(it: &mut Solid, color: Color) {
    const STEPS: u16 = 22;
    let half_long = 0.975;
    // Pointed at the nose, square-ish at the tail, with the nose turned up.
    let station = |step: u16| {
        let z = -half_long + 2.0 * half_long * f32::from(step) / f32::from(STEPS);
        let share = z / half_long;
        let wide = if share < 0.1 {
            0.27 * (1.0 - ((0.1 - share) / 1.1).powf(2.4)).max(0.0).powf(0.62)
        } else {
            0.27 * (1.0 - 0.55 * ((share - 0.1) / 0.9).powf(2.6))
        };
        let up = 0.045 + 0.09 * (-share).max(0.0).powi(3) + 0.02 * share.max(0.0).powi(3);
        let thick = 0.032 * (1.0 - share.abs().powi(4)).max(0.0) + 0.002;
        (z, wide.max(0.004), up, thick)
    };
    let stripe = shade(color, 0.35);
    let ring = |step: u16| {
        let (z, wide, up, thick) = station(step);
        [
            at(wide, up, z),
            at(wide * 0.82, up + thick, z),
            at(0.018_f32.min(wide * 0.5), up + thick * 1.15, z),
            at(-(0.018_f32.min(wide * 0.5)), up + thick * 1.15, z),
            at(-wide * 0.82, up + thick, z),
            at(-wide, up, z),
            at(-wide * 0.8, up - thick, z),
            at(wide * 0.8, up - thick, z),
        ]
    };
    let tints = [color, color, stripe, color, color, WHITE, WHITE, WHITE];
    for step in 0..STEPS {
        let (front, back) = (ring(step), ring(step + 1));
        for (side, tint) in tints.into_iter().enumerate() {
            let next = (side + 1) % 8;
            let pick =
                |ring: &[Vec3; 8], corner: usize| ring.get(corner).copied().unwrap_or(Vec3::ZERO);
            it.face(
                &[
                    pick(&front, side),
                    pick(&front, next),
                    pick(&back, next),
                    pick(&back, side),
                ],
                tint,
            );
        }
    }
    it.face(&ring(STEPS), WHITE);
    let nose: Vec<Vec3> = ring(0).into_iter().rev().collect();
    it.face(&nose, WHITE);
    for (x, z) in [(0.0, 0.84), (-0.13, 0.72), (0.13, 0.72)] {
        let fin = [
            (z + 0.05, 0.03),
            (z - 0.06, 0.03),
            (z + 0.01, -0.03),
            (z + 0.055, -0.055),
        ];
        it.placed(
            at(x, 0.0, 0.0),
            Quat::from_rotation_y(-std::f32::consts::FRAC_PI_2),
            |it| {
                it.plate(Vec3::ZERO, &fin, 0.008, (IRON, IRON));
            },
        );
    }
}

pub(crate) fn net_bundle(it: &mut Solid, color: Color) {
    // Folds of net on each other, tied, with a weight at each corner.
    for (up, wide, turn) in [
        (-0.028, 0.19, 0.04_f32),
        (-0.004, 0.18, -0.06),
        (0.02, 0.17, 0.08),
    ] {
        it.placed(at(0.0, up, 0.0), Quat::from_rotation_y(turn), |it| {
            it.ball(Vec3::ZERO, at(wide, 0.03, 0.17), 10, &|_| shade(color, 0.5));
            for cord in 0..7_u8 {
                let share = f32::from(cord) / 3.0 - 1.0;
                let reach = (1.0 - share * share * 0.8).sqrt();
                let (x, z) = (share * wide * 0.47, share * 0.08);
                it.bar(
                    at(x, 0.012 * reach, -0.085 * reach),
                    at(x, 0.012 * reach, 0.085 * reach),
                    0.0035,
                    4,
                    color,
                );
                it.bar(
                    at(-wide * 0.5 * reach, 0.013 * reach, z),
                    at(wide * 0.5 * reach, 0.013 * reach, z),
                    0.0035,
                    4,
                    color,
                );
            }
        });
    }
    it.hoop(
        &round(Vec3::ZERO, Vec3::X, (0.088, 0.045), 16),
        0.005,
        5,
        WHITE,
    );
    for (x, z) in [(-0.09, -0.08), (0.09, -0.08), (0.09, 0.08), (-0.09, 0.08)] {
        it.ball(
            at(x * 0.72, -0.033, z * 0.72),
            Vec3::splat(0.034),
            8,
            &|_| STEEL,
        );
    }
}

pub(crate) fn spike_strip(it: &mut Solid, color: Color) {
    const LINKS: u16 = 12;
    let long = 3.0 / f32::from(LINKS);
    for link in 0..LINKS {
        let x = (f32::from(link) + 0.5) * long - 1.5;
        // Bars crossed as a gate that folds, with a spike at each joint.
        for turn in [-0.75_f32, 0.75] {
            it.placed(at(x, -0.022, 0.0), Quat::from_rotation_y(turn), |it| {
                it.bevelled(Vec3::ZERO, at(0.335, 0.014, 0.026), 0.003, color);
            });
        }
        for z in [-0.1_f32, 0.0, 0.1] {
            let aside = if z == 0.0 { 0.0 } else { long * 0.42 };
            let foot = (at(x + aside, -0.015, z), Vec3::Y);
            it.turned(
                foot,
                &[(0.0, 0.011), (0.006, 0.009), (0.045, 0.0)],
                6,
                STEEL,
            );
        }
    }
}

/// A trolley jack: a long low body on wheels, a cup on its raised arm and a bar to pump it with.
pub(crate) fn car_jack(it: &mut Solid, color: Color) {
    // Two cheeks of steel with the ram between them.
    for side in [-1.0_f32, 1.0] {
        it.bevelled(
            at(side * 0.085, 0.075, -0.02),
            at(0.018, 0.08, 0.5),
            0.004,
            color,
        );
    }
    it.bevelled(
        at(0.0, 0.06, 0.16),
        at(0.15, 0.07, 0.14),
        0.008,
        shade(color, 0.7),
    );
    it.bar(at(0.0, 0.08, 0.1), at(0.0, 0.1, -0.1), 0.022, 10, STEEL);
    // The arm, and the cup a car stands on.
    it.bar(at(0.0, 0.08, 0.08), at(0.0, 0.17, -0.2), 0.026, 8, color);
    it.turned(
        (at(0.0, 0.165, -0.2), Vec3::Y),
        &[(0.0, 0.03), (0.012, 0.052), (0.035, 0.052)],
        14,
        STEEL,
    );
    // Its wheels, the front ones wider.
    for (z, wide) in [(-0.23_f32, 0.05_f32), (0.2, 0.03)] {
        for side in [-1.0_f32, 1.0] {
            let hub = at(side * (0.1 + wide * 0.5) - wide * 0.5, 0.035, z);
            it.turned((hub, Vec3::X), &[(0.0, 0.035), (wide, 0.035)], 14, RUBBER);
        }
    }
    // The bar, leaning back to the hand.
    it.bar(at(0.0, 0.1, 0.2), at(0.0, 0.42, 0.62), 0.013, 8, STEEL);
    it.bar(at(0.0, 0.35, 0.528), at(0.0, 0.43, 0.633), 0.018, 8, RUBBER);
}

/// A wheel with its tyre, lying on its side.
pub(crate) fn spare_wheel(it: &mut Solid, color: Color) {
    let foot = at(0.0, 0.0, 0.0);
    // The tyre: round at both shoulders, with the rim set into it.
    it.turned(
        (foot, Vec3::Y),
        &[
            (0.012, 0.215),
            (0.0, 0.25),
            (0.022, 0.31),
            (0.06, 0.325),
            (0.15, 0.325),
            (0.188, 0.31),
            (0.21, 0.25),
            (0.198, 0.215),
        ],
        28,
        RUBBER,
    );
    it.turned(
        (foot, Vec3::Y),
        &[(0.03, 0.2), (0.03, 0.214), (0.194, 0.214), (0.194, 0.2)],
        28,
        shade(color, 0.7),
    );
    // Five spokes round a hub.
    it.turned(
        (at(0.0, 0.12, 0.0), Vec3::Y),
        &[(0.0, 0.07), (0.062, 0.062), (0.07, 0.045)],
        16,
        color,
    );
    for spoke in 0_u8..5 {
        let turn = f32::from(spoke) * std::f32::consts::TAU / 5.0;
        it.placed(Vec3::ZERO, Quat::from_rotation_y(turn), |it| {
            it.bevelled(at(0.0, 0.165, 0.128), at(0.05, 0.03, 0.17), 0.006, color);
        });
    }
}
