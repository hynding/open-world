//! What a workshop sells, and boxes to keep things in.

use super::{IRON, RUBBER, STEEL, WHITE, at};
use crate::solid::{Color, Solid, round, shade};
use ow_math::{Quat, Vec3};
use std::f32::consts::{FRAC_PI_2, TAU};

pub(crate) fn toolbox(it: &mut Solid, color: Color) {
    it.bevelled(at(0.0, -0.05, 0.0), at(0.43, 0.14, 0.2), 0.012, color);
    // The lid slopes in to the handle.
    let half =
        |up: f32, w: f32, d: f32| [at(-w, up, d), at(w, up, d), at(w, up, -d), at(-w, up, -d)];
    let (low, high) = (half(0.024, 0.218, 0.1), half(0.07, 0.205, 0.05));
    for side in 0..4 {
        let next = (side + 1) % 4;
        let pick =
            |ring: &[Vec3; 4], corner: usize| ring.get(corner).copied().unwrap_or(Vec3::ZERO);
        it.face(
            &[
                pick(&low, side),
                pick(&low, next),
                pick(&high, next),
                pick(&high, side),
            ],
            shade(color, 0.8),
        );
    }
    it.face(&high, shade(color, 0.8));
    let [a, b, c, d] = low;
    it.face(&[d, c, b, a], shade(color, 0.5));
    for x in [-0.13, 0.13] {
        it.bevelled(at(x, 0.018, -0.103), at(0.035, 0.05, 0.008), 0.002, STEEL);
        it.bevelled(at(x * 0.7, 0.085, 0.0), at(0.014, 0.04, 0.02), 0.003, IRON);
    }
    it.bar(
        at(-0.1, 0.106, 0.0),
        at(0.1, 0.106, 0.0),
        0.0125,
        10,
        RUBBER,
    );
    it.bevelled(at(0.0, -0.05, -0.101), at(0.12, 0.05, 0.003), 0.001, WHITE);
}

pub(crate) fn paint_tin(it: &mut Solid, color: Color) {
    let foot = (at(0.0, -0.12, 0.0), Vec3::Y);
    it.turned(
        foot,
        &[(0.0, 0.082), (0.004, 0.086), (0.01, 0.084), (0.19, 0.084)],
        24,
        STEEL,
    );
    // The label shows the colour, and a run of it has come down the side.
    it.turned(foot, &[(0.03, 0.0848), (0.165, 0.0848)], 24, WHITE);
    it.band(foot, ((0.05, 0.0852), (0.145, 0.0852)), 24, color);
    let rim = [
        (0.186, 0.087),
        (0.196, 0.087),
        (0.196, 0.079),
        (0.19, 0.077),
        (0.19, 0.0),
    ];
    for pair in rim.windows(2) {
        if let [low, high] = pair {
            it.band(foot, (*low, *high), 24, STEEL);
        }
    }
    it.turned(
        foot,
        &[(0.188, 0.066), (0.194, 0.064)],
        20,
        shade(STEEL, 1.2),
    );
    let drip = [
        at(0.02, 0.078, -0.085),
        at(0.022, 0.05, -0.0865),
        at(0.022, 0.018, -0.0865),
    ];
    it.pipe(&drip, 0.004, 6, color);
    for side in [-1.0, 1.0] {
        it.ball(
            at(side * 0.086, 0.05, 0.0),
            at(0.014, 0.02, 0.02),
            8,
            &|_| STEEL,
        );
    }
    let handle: Vec<Vec3> = (0..=10_u8)
        .map(|step| {
            let (sin, cos) = (f32::from(step) / 10.0 * TAU * 0.5).sin_cos();
            at(-cos * 0.091, 0.05 + sin * 0.068, 0.0)
        })
        .collect();
    it.pipe(&handle, 0.0022, 5, STEEL);
}

/// A gear wheel lying flat, with its teeth.
fn gear_wheel(it: &mut Solid, middle: Vec3, (radius, thick): (f32, f32), teeth: u16, color: Color) {
    let outline: Vec<(f32, f32)> = (0..teeth * 4)
        .map(|step| {
            let (sin, cos) = (f32::from(step) / f32::from(teeth * 4) * TAU).sin_cos();
            let out = if step % 4 < 2 { radius } else { radius * 0.86 };
            (cos * out, sin * out)
        })
        .collect();
    it.placed(middle, Quat::from_rotation_x(-FRAC_PI_2), |it| {
        it.plate(Vec3::ZERO, &outline, thick, (color, shade(color, 0.7)));
        it.turned(
            (Vec3::Z * (thick * 0.4), Vec3::Z),
            &[(0.0, radius * 0.4), (thick * 0.4, radius * 0.36)],
            12,
            shade(color, 0.8),
        );
        it.band(
            (Vec3::Z * (thick * 0.81), Vec3::Z),
            ((0.0, radius * 0.16), (0.0, 0.0)),
            10,
            RUBBER,
        );
    });
}

pub(crate) fn engine_kit(it: &mut Solid, color: Color) {
    // An open tray, with what is to go into the engine in it.
    it.bevelled(at(0.0, -0.082, 0.0), at(0.42, 0.014, 0.3), 0.004, color);
    for side in [-1.0_f32, 1.0] {
        it.bevelled(
            at(0.0, -0.06, side * 0.146),
            at(0.42, 0.055, 0.008),
            0.002,
            color,
        );
        it.bevelled(
            at(side * 0.206, -0.06, 0.0),
            at(0.008, 0.055, 0.29),
            0.002,
            color,
        );
    }
    gear_wheel(it, at(-0.11, -0.05, 0.05), (0.075, 0.025), 16, STEEL);
    gear_wheel(
        it,
        at(-0.1, -0.02, 0.055),
        (0.05, 0.022),
        12,
        shade(STEEL, 1.3),
    );
    // The belt lies round, with two filters and two plugs beside it.
    it.hoop(
        &round(at(0.11, -0.06, -0.06), Vec3::Y, (0.075, 0.055), 20),
        0.01,
        5,
        RUBBER,
    );
    for (x, tint) in [
        (0.05, [0.7, 0.3, 0.03, 1.0]),
        (0.15, [0.05, 0.15, 0.5, 1.0]),
    ] {
        let foot = (at(x, -0.075, 0.075), Vec3::Y);
        it.turned(
            foot,
            &[(0.0, 0.034), (0.01, 0.04), (0.14, 0.04), (0.155, 0.034)],
            16,
            tint,
        );
        it.turned(foot, &[(0.155, 0.022), (0.165, 0.022)], 12, STEEL);
    }
    for x in [-0.15_f32, -0.1] {
        let foot = (at(x, -0.063, -0.11), at(0.2, 0.0, 1.0));
        it.turned(foot, &[(0.0, 0.004), (0.03, 0.006)], 6, STEEL);
        it.turned(foot, &[(0.03, 0.0105), (0.04, 0.0105)], 6, STEEL);
        it.turned(foot, &[(0.04, 0.007), (0.075, 0.005)], 8, WHITE);
    }
}

pub(crate) fn brake_kit(it: &mut Solid, color: Color) {
    for (up, aside) in [(-0.06, -0.01), (0.0, 0.01)] {
        let foot = (at(aside, up - 0.018, 0.02), Vec3::Y);
        // Two faces with a gap between them, and the hub.
        it.turned(
            foot,
            &[(0.0, 0.15), (0.008, 0.155), (0.012, 0.155)],
            28,
            STEEL,
        );
        it.turned(foot, &[(0.012, 0.14), (0.02, 0.14)], 28, IRON);
        it.turned(foot, &[(0.02, 0.155), (0.032, 0.155)], 28, STEEL);
        it.band(foot, ((0.0325, 0.085), (0.0325, 0.0)), 24, IRON);
        it.turned(foot, &[(0.03, 0.075), (0.05, 0.07)], 20, shade(STEEL, 0.6));
        for hole in 0..12_u8 {
            let (sin, cos) = (f32::from(hole) / 12.0 * TAU).sin_cos();
            let out = if hole % 2 == 0 { 0.105 } else { 0.13 };
            let place = at(aside + cos * out, up + 0.0145, 0.02 + sin * out);
            it.band((place, Vec3::Y), ((0.0, 0.006), (0.0, 0.0)), 6, RUBBER);
        }
    }
    for (x, turn) in [(-0.075, 0.35_f32), (0.075, -0.3)] {
        it.placed(at(x, 0.05, -0.11), Quat::from_rotation_y(turn), |it| {
            it.bevelled(Vec3::ZERO, at(0.13, 0.055, 0.07), 0.014, color);
            for x in [-0.03, 0.03] {
                it.bar(
                    at(x, 0.02, 0.0),
                    at(x, 0.0315, 0.0),
                    0.017,
                    12,
                    shade(color, 0.7),
                );
            }
        });
    }
}

pub(crate) fn tyre(it: &mut Solid, color: Color) {
    let foot = (at(0.0, -0.1, 0.0), Vec3::Y);
    // Round the tyre from the inner edge below, out over the tread and back in above.
    let rims = [
        (0.03, 0.19),
        (0.008, 0.21),
        (0.0, 0.25),
        (0.012, 0.29),
        (0.035, 0.314),
        (0.165, 0.314),
        (0.188, 0.29),
        (0.2, 0.25),
        (0.192, 0.21),
        (0.17, 0.19),
        (0.03, 0.19),
    ];
    for pair in rims.windows(2) {
        if let [low, high] = pair {
            it.band(foot, (*low, *high), 28, color);
        }
    }
    // Blocks of tread, in two rows that miss each other, and a white ring on the side.
    for row in [0.0_f32, 1.0] {
        for block in 0..24_u8 {
            let turn = (f32::from(block) + row * 0.5) / 24.0 * TAU;
            it.placed(
                at(0.0, -0.034 + row * 0.068, 0.0),
                Quat::from_rotation_y(turn),
                |it| {
                    it.bevelled(
                        at(0.0, 0.0, 0.315),
                        at(0.05, 0.056, 0.01),
                        0.003,
                        shade(color, 1.4),
                    );
                },
            );
        }
    }
    it.band(foot, ((0.2005, 0.262), (0.2005, 0.25)), 28, WHITE);
}

pub(crate) fn carton(it: &mut Solid, color: Color) {
    let size = at(0.34, 0.24, 0.26);
    it.bevelled(Vec3::ZERO, size, 0.004, color);
    // The flaps meet along the top under tape, and a label is stuck beside it.
    let tape = [0.62, 0.48, 0.28, 1.0];
    it.block(
        at(0.0, 0.12, 0.0),
        at(0.336, 0.0006, 0.003),
        shade(color, 0.45),
    );
    it.block(at(0.0, 0.1203, 0.0), at(0.341, 0.001, 0.045), tape);
    for side in [-1.0_f32, 1.0] {
        it.block(at(side * 0.1703, 0.09, 0.0), at(0.001, 0.061, 0.045), tape);
    }
    it.block(at(0.09, 0.1205, 0.075), at(0.1, 0.001, 0.07), WHITE);
    for line in 0..3_u8 {
        let z = 0.055 + 0.018 * f32::from(line);
        it.block(at(0.08, 0.121, z), at(0.06, 0.001, 0.005), RUBBER);
    }
    // Two arrows on the front say which way is up.
    for x in [-0.12_f32, -0.085] {
        it.block(
            at(x, -0.05, -0.1303),
            at(0.008, 0.04, 0.001),
            shade(color, 0.25),
        );
        let head = [(x - 0.012, -0.032), (x + 0.012, -0.032), (x, -0.012)];
        it.plate(
            at(0.0, 0.0, -0.1303),
            &head,
            0.001,
            (shade(color, 0.25), shade(color, 0.25)),
        );
    }
}

/// A panel of boards across a frame of beams, about its middle.
pub(crate) fn panel(it: &mut Solid, color: Color) {
    const BOARDS: u8 = 12;
    let (half, wide) = (1.2, 2.4 / f32::from(BOARDS));
    for board in 0..BOARDS {
        let z = (f32::from(board) + 0.5) * wide - half;
        // Each board has a shade of its own, and a gap to the next.
        let tone = 0.84 + 0.07 * f32::from((board * 5 + 2) % 4);
        it.bevelled(
            at(0.0, 0.034, z),
            at(half * 2.0, 0.032, wide - 0.008),
            0.004,
            shade(color, tone),
        );
    }
    let beam = shade(color, 0.7);
    for x in [-1.0_f32, -0.34, 0.34, 1.0] {
        let x = x * (half - 0.03);
        it.block(at(x, -0.016, 0.0), at(0.06, 0.068, half * 2.0), beam);
        for board in 0..BOARDS {
            let z = (f32::from(board) + 0.5) * wide - half;
            let nail = at(x, 0.0499, z);
            it.band((nail, Vec3::Y), ((0.0, 0.007), (0.0001, 0.0)), 5, IRON);
        }
    }
}

pub(crate) fn crate_of_slats(it: &mut Solid, color: Color) {
    let half = 0.3;
    let inner = half - 0.035;
    it.block(Vec3::ZERO, Vec3::splat(inner * 2.0), shade(color, 0.25));
    // Every side is a frame of four boards round five slats, each of its own shade, with a
    // board across.
    let sides = [
        Quat::IDENTITY,
        Quat::from_rotation_y(FRAC_PI_2),
        Quat::from_rotation_y(FRAC_PI_2 * 2.0),
        Quat::from_rotation_y(-FRAC_PI_2),
        Quat::from_rotation_x(FRAC_PI_2),
        Quat::from_rotation_x(-FRAC_PI_2),
    ];
    for (number, turned) in (0_u8..).zip(sides) {
        it.placed(Vec3::ZERO, turned, |it| {
            for slat in 0..5_u8 {
                let y = (f32::from(slat) - 2.0) * 0.106;
                let tone = 0.78 + 0.09 * f32::from((slat * 3 + number * 5) % 4);
                it.block(
                    at(0.0, y, inner + 0.006),
                    at(0.54, 0.098, 0.014),
                    shade(color, tone),
                );
            }
            let board = shade(color, 1.08);
            for side in [-1.0_f32, 1.0] {
                let z = half - 0.011;
                it.bevelled(
                    at(0.0, side * (half - 0.036), z),
                    at(0.6, 0.07, 0.022),
                    0.004,
                    board,
                );
                let post = at(side * (half - 0.036), 0.0, z - 0.0008);
                it.bevelled(post, at(0.07, 0.6, 0.022), 0.004, shade(color, 0.98));
                for up in [-1.0_f32, 1.0] {
                    let nail = at(side * (half - 0.036), up * (half - 0.036), half);
                    it.band((nail, Vec3::Z), ((0.0002, 0.006), (0.0002, 0.0)), 6, IRON);
                }
            }
            if number < 4 {
                it.placed(
                    at(0.0, 0.0, half - 0.0125),
                    Quat::from_rotation_z(0.79),
                    |it| {
                        it.bevelled(Vec3::ZERO, at(0.66, 0.06, 0.018), 0.004, shade(color, 0.9));
                    },
                );
            }
        });
    }
}
