//! What a sandcastle is made of, and the bucket it comes out of.

use super::{WHITE, at};
use crate::solid::{Color, Solid, shade};
use ow_math::Vec3;
use std::f32::consts::TAU;

/// The yellow of a toy spade.
const SPADE: Color = [0.85, 0.6, 0.05, 1.0];
/// How much darker sand is where the edge of the bucket has pressed it.
const PRESSED: f32 = 0.82;

/// Teeth round the top of a tower: so many, at a height and so far from its middle.
fn teeth(it: &mut Solid, count: u8, (up, out): (f32, f32), size: Vec3, color: Color) {
    for number in 0..count {
        let round = f32::from(number) / f32::from(count) * TAU;
        let tone = 0.95 + 0.05 * f32::from(number % 3);
        it.bevelled(
            at(round.cos() * out, up, round.sin() * out),
            size,
            0.004,
            shade(color, tone),
        );
    }
}

/// What a bucket leaves when it is turned over: about its middle, 0.3 m high.
pub(crate) fn tower(it: &mut Solid, color: Color) {
    let foot = (at(0.0, -0.15, 0.0), Vec3::Y);
    it.turned(
        foot,
        &[
            (0.0, 0.0),
            (0.0, 0.12),
            (0.02, 0.112),
            (0.2, 0.094),
            (0.262, 0.09),
            (0.262, 0.0),
        ],
        20,
        color,
    );
    let ring = shade(color, PRESSED);
    it.band(foot, ((0.05, 0.1105), (0.062, 0.1093)), 20, ring);
    it.band(foot, ((0.19, 0.0966), (0.202, 0.0954)), 20, ring);
    teeth(it, 6, (0.128, 0.07), at(0.034, 0.044, 0.034), color);
}

/// The keep in the middle: one bucketful on two, 0.52 m high.
pub(crate) fn keep(it: &mut Solid, color: Color) {
    let foot = (at(0.0, -0.26, 0.0), Vec3::Y);
    it.turned(
        foot,
        &[
            (0.0, 0.0),
            (0.0, 0.2),
            (0.025, 0.186),
            (0.24, 0.16),
            (0.26, 0.15),
            (0.26, 0.11),
            (0.45, 0.092),
            (0.475, 0.09),
            (0.475, 0.0),
        ],
        24,
        color,
    );
    let dark = shade(color, 0.45);
    // A gate at the front and a window over it, pressed in with a finger.
    it.bevelled(at(0.0, -0.17, -0.178), at(0.075, 0.13, 0.03), 0.012, dark);
    it.bevelled(at(0.0, 0.09, -0.101), at(0.03, 0.055, 0.02), 0.008, dark);
    teeth(it, 9, (0.0, 0.135), at(0.034, 0.036, 0.034), color);
    teeth(it, 6, (0.238, 0.07), at(0.034, 0.044, 0.034), color);
}

/// A wall between two towers, along the first axis, 0.17 m high.
pub(crate) fn wall(it: &mut Solid, color: Color) {
    it.bevelled(at(0.0, -0.025, 0.0), at(0.62, 0.12, 0.12), 0.02, color);
    for number in 0..6_u8 {
        let along = (f32::from(number) - 2.5) * 0.1;
        let tone = 0.94 + 0.03 * f32::from(number % 3);
        it.bevelled(
            at(along, 0.058, 0.0),
            at(0.05, 0.054, 0.08),
            0.006,
            shade(color, tone),
        );
    }
}

/// A paper flag on a stick, 0.26 m high.
pub(crate) fn flag(it: &mut Solid, color: Color) {
    it.bar(
        at(-0.07, -0.13, 0.0),
        at(-0.07, 0.13, 0.0),
        0.004,
        6,
        shade(SPADE, 0.6),
    );
    it.block(at(0.002, 0.078, 0.0), at(0.136, 0.09, 0.004), color);
    it.block(at(0.002, 0.078, 0.0), at(0.136, 0.022, 0.006), WHITE);
}

/// A toy bucket with a spade in it.
pub(crate) fn bucket(it: &mut Solid, color: Color) {
    let foot = (at(0.0, -0.13, 0.0), Vec3::Y);
    it.turned(
        foot,
        &[
            (0.0, 0.0),
            (0.0, 0.072),
            (0.165, 0.094),
            (0.165, 0.1),
            (0.175, 0.1),
            (0.175, 0.09),
            (0.012, 0.068),
            (0.012, 0.0),
        ],
        20,
        color,
    );
    let hoop: Vec<Vec3> = (0..=8_u8)
        .map(|step| {
            let round = f32::from(step) / 8.0 * TAU * 0.5;
            at(round.cos() * 0.098, 0.03 + round.sin() * 0.075, 0.0)
        })
        .collect();
    it.pipe(&hoop, 0.004, 6, WHITE);
    it.bar(at(0.02, -0.1, 0.03), at(0.05, 0.1, 0.06), 0.009, 8, SPADE);
    it.bevelled(
        at(0.052, 0.112, 0.062),
        at(0.06, 0.018, 0.018),
        0.004,
        SPADE,
    );
}
