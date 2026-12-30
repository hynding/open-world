//! What people who sell something or play for coins put out. Each stands on the ground at zero,
//! with its front away from the hand.

use super::{IRON, RUBBER, STEEL, WHITE, at};
use crate::solid::{Color, Solid, shade};
use ow_math::{Quat, Vec3};
use std::f32::consts::TAU;

/// The red velvet a case is lined with.
const VELVET: Color = [0.35, 0.03, 0.05, 1.0];

pub(crate) fn shop_counter(it: &mut Solid, color: Color) {
    let dark = shade(color, 0.62);
    it.bevelled(at(0.0, 0.05, 0.02), at(1.5, 0.1, 0.4), 0.006, IRON);
    it.bevelled(at(0.0, 0.49, 0.01), at(1.56, 0.8, 0.44), 0.008, color);
    // Boards up its front between a rail above and one below, and a thick top.
    for board in 0..12_u8 {
        let x = -0.7 + 0.1273 * f32::from(board);
        let tone = shade(color, 0.94 + 0.07 * f32::from(board * 2 % 3));
        it.bevelled(at(x, 0.49, -0.214), at(0.118, 0.66, 0.016), 0.005, tone);
    }
    for y in [0.13, 0.85] {
        it.bevelled(at(0.0, y, -0.218), at(1.57, 0.06, 0.03), 0.007, dark);
    }
    it.bevelled(at(0.0, 0.905, 0.0), at(1.6, 0.04, 0.5), 0.012, dark);
    // A till with its screen to whoever serves, and the reader for cards to the front.
    let x = 0.45;
    it.bevelled(at(x, 0.945, 0.06), at(0.34, 0.045, 0.3), 0.008, RUBBER);
    it.bar(at(x, 0.96, 0.03), at(x, 1.03, 0.03), 0.018, 8, RUBBER);
    it.placed(
        at(x, 1.09, 0.04),
        Quat::from_axis_angle(Vec3::X, 0.22),
        |it| {
            it.bevelled(Vec3::ZERO, at(0.31, 0.2, 0.022), 0.006, RUBBER);
            it.block(
                at(0.0, 0.0, 0.0115),
                at(0.285, 0.175, 0.002),
                [0.1, 0.32, 0.42, 1.0],
            );
        },
    );
    it.placed(
        at(0.12, 0.945, -0.13),
        Quat::from_axis_angle(Vec3::X, -0.35),
        |it| {
            it.bevelled(Vec3::ZERO, at(0.08, 0.025, 0.15), 0.006, IRON);
            it.block(
                at(0.0, 0.0125, -0.04),
                at(0.06, 0.002, 0.045),
                [0.3, 0.42, 0.34, 1.0],
            );
            for key in 0..9_u8 {
                let (row, column) = (f32::from(key / 3), f32::from(key % 3));
                let place = at(0.02 * (column - 1.0), 0.0125, 0.005 + 0.022 * row);
                it.block(place, at(0.014, 0.005, 0.015), WHITE);
            }
        },
    );
    // A jar for tips and a stand of leaflets.
    let jar = [
        (0.0, 0.04),
        (0.005, 0.05),
        (0.085, 0.05),
        (0.1, 0.04),
        (0.11, 0.042),
    ];
    it.turned(
        (at(-0.2, 0.925, -0.12), Vec3::Y),
        &jar,
        12,
        [0.36, 0.45, 0.46, 1.0],
    );
    it.block(at(-0.2, 0.98, -0.171), at(0.05, 0.035, 0.003), WHITE);
    for (number, tint) in [[0.6, 0.12, 0.05, 1.0], [0.05, 0.25, 0.4, 1.0]]
        .into_iter()
        .enumerate()
    {
        it.placed(
            at(-0.62 + 0.13 * number as f32, 0.995, -0.08),
            Quat::from_axis_angle(Vec3::X, 0.25),
            |it| {
                it.block(Vec3::ZERO, at(0.1, 0.15, 0.02), tint);
                it.block(at(0.0, 0.04, -0.011), at(0.08, 0.025, 0.002), WHITE);
            },
        );
    }
    it.bevelled(at(-0.555, 0.935, -0.08), at(0.27, 0.03, 0.09), 0.006, STEEL);
}

/// The outline of a guitar lying along X, its body to the left, so much larger all round.
fn guitar(more: f32) -> Vec<(f32, f32)> {
    let half = [
        (-0.5, 0.06),
        (-0.485, 0.11),
        (-0.44, 0.15),
        (-0.36, 0.17),
        (-0.28, 0.16),
        (-0.2, 0.128),
        (-0.13, 0.12),
        (-0.06, 0.13),
        (0.0, 0.128),
        (0.06, 0.1),
        (0.12, 0.062),
        (0.2, 0.05),
        (0.38, 0.055),
        (0.48, 0.066),
        (0.5, 0.045),
    ];
    let grown = |(x, y): (f32, f32)| (x + if x < 0.0 { -more } else { more }, y + more);
    let up = half.iter().copied().map(grown);
    let back = half.iter().rev().copied().map(grown);
    up.map(|(x, y)| (x, -y)).chain(back).collect()
}

pub(crate) fn guitar_case(it: &mut Solid, color: Color) {
    let flat = Quat::from_axis_angle(Vec3::X, -TAU * 0.25);
    it.placed(at(0.0, 0.025, 0.0), flat, |it| {
        it.plate(Vec3::ZERO, &guitar(0.02), 0.05, (color, color));
    });
    it.placed(at(0.0, 0.045, 0.0), flat, |it| {
        it.plate(Vec3::ZERO, &guitar(0.004), 0.024, (VELVET, VELVET));
    });
    // The rim that holds the guitar, and the lid open behind it.
    let rim: Vec<Vec3> = guitar(0.012)
        .into_iter()
        .map(|(x, y)| at(x, 0.075, -y))
        .collect();
    it.hoop(&rim, 0.013, 6, shade(color, 1.6));
    let band: Vec<Vec3> = rim.iter().map(|place| *place - Vec3::Y * 0.02).collect();
    it.hoop(&band, 0.012, 6, color);
    it.placed(
        at(0.0, 0.24, 0.2),
        Quat::from_axis_angle(Vec3::X, 0.16),
        |it| {
            it.plate(Vec3::ZERO, &guitar(0.02), 0.035, (color, color));
            it.plate(at(0.0, 0.0, -0.014), &guitar(0.0), 0.016, (VELVET, VELVET));
        },
    );
    for x in [-0.36, -0.06] {
        it.bevelled(at(x, 0.09, 0.168), at(0.05, 0.05, 0.012), 0.003, STEEL);
    }
    // What people have thrown in.
    for coin in 0..9_u8 {
        let number = f32::from(coin);
        let place = at(
            -0.3 + 0.17 * (number * 2.4).sin(),
            0.057,
            0.08 * (number * 1.7).cos(),
        );
        let tint = if coin.is_multiple_of(3) {
            [0.42, 0.2, 0.08, 1.0]
        } else {
            STEEL
        };
        it.turned((place, Vec3::Y), &[(0.0, 0.012), (0.003, 0.012)], 8, tint);
    }
    for (x, z, turn) in [(-0.4, -0.03, 0.5), (-0.08, 0.02, -0.3)] {
        it.placed(
            at(x, 0.059, z),
            Quat::from_axis_angle(Vec3::Y, turn),
            |it| {
                it.block(Vec3::ZERO, at(0.13, 0.003, 0.055), [0.3, 0.38, 0.25, 1.0]);
            },
        );
    }
}

pub(crate) fn stall_table(it: &mut Solid, color: Color) {
    // A folding table under a cloth that hangs in folds.
    it.bevelled(
        at(0.0, 0.79, 0.0),
        at(2.36, 0.03, 0.56),
        0.006,
        shade(WHITE, 0.7),
    );
    for x in [-1.05, 0.0, 1.05] {
        for z in [-0.22, 0.22] {
            it.bar(at(x, 0.0, z), at(x, 0.78, z), 0.014, 7, STEEL);
        }
        it.bar(at(x, 0.2, -0.22), at(x, 0.2, 0.22), 0.01, 6, STEEL);
    }
    it.bevelled(at(0.0, 0.811, 0.0), at(2.39, 0.018, 0.59), 0.006, color);
    let mut hang = |from: Vec3, to: Vec3, out: Vec3, folds: u16| {
        let steps = folds * 4;
        let place = |step: u16, down: f32| {
            let share = f32::from(step) / f32::from(steps);
            // The folds are deeper toward the hem.
            let wave = (share * f32::from(folds) * TAU).cos() * 0.5 - 0.5;
            from + (to - from) * share + out * (wave * 0.035 * down) - Vec3::Y * (0.6 * down)
        };
        for step in 0..steps {
            let tone = shade(color, if step % 4 < 2 { 0.94 } else { 0.8 });
            let [a, b] = [step, step + 1].map(|step| place(step, 0.0));
            let [c, d] = [step + 1, step].map(|step| place(step, 1.0));
            // Its two sides, as thin as cloth is.
            for corners in [[d, c, b], [d, b, a]] {
                it.face(&corners, tone);
                let back = corners.map(|corner| corner - out * 0.004);
                it.face(&[back[2], back[1], back[0]], shade(tone, 0.7));
            }
        }
    };
    let (x, y, z) = (1.195, 0.81, 0.298);
    hang(at(x, y, -z), at(-x, y, -z), -Vec3::Z, 16);
    hang(at(-x, y, -z), at(-x, y, z), -Vec3::X, 4);
    hang(at(x, y, z), at(x, y, -z), Vec3::X, 4);
}
