//! What moves and runs in a house: its doors, its bathroom, its water and its alarm.

use super::at;
use crate::solid::{Color, Solid, shade};
use ow_math::Vec3;

const STEEL: Color = [0.4, 0.41, 0.43, 1.0];
const WHITE: Color = [0.82, 0.82, 0.8, 1.0];
const TILE: Color = [0.13, 0.32, 0.35, 1.0];
const GROUT: Color = [0.42, 0.55, 0.56, 1.0];
const FROSTED: Color = [0.42, 0.62, 0.7, 1.0];
const MIRROR: Color = [0.2, 0.27, 0.3, 1.0];
const DARK: Color = [0.05, 0.05, 0.06, 1.0];

/// A garage door of four boards that lie over one another, its outside away from the hand.
pub(crate) fn garage_door(it: &mut Solid, color: Color) {
    it.block(at(0.0, 1.075, 0.01), at(2.7, 2.15, 0.04), shade(color, 0.8));
    for row in 0..4_u8 {
        let y = 0.269 + 0.5375 * f32::from(row);
        it.bevelled(at(0.0, y, -0.018), at(2.68, 0.52, 0.02), 0.006, color);
        for column in 0..4_u8 {
            let x = -0.99 + 0.66 * f32::from(column);
            it.bevelled(
                at(x, y, -0.027),
                at(0.56, 0.36, 0.01),
                0.004,
                shade(color, 1.12),
            );
        }
    }
    it.bar(
        at(-0.12, 0.75, -0.04),
        at(0.12, 0.75, -0.04),
        0.01,
        7,
        STEEL,
    );
}

/// A door between two rooms with two panels and a handle on either side, hung on its left as
/// seen from the hand.
pub(crate) fn inside_door(it: &mut Solid, color: Color) {
    it.block(at(0.0, 1.0, 0.0), at(0.82, 2.0, 0.036), color);
    for side in [-1.0_f32, 1.0] {
        for (y, high) in [(0.5, 0.72), (1.4, 0.92)] {
            it.bevelled(
                at(0.0, y, side * 0.018),
                at(0.58, high, 0.008),
                0.003,
                shade(color, 0.88),
            );
        }
        it.bar(
            at(0.35, 1.02, side * 0.018),
            at(0.35, 1.02, side * 0.055),
            0.01,
            7,
            STEEL,
        );
        it.bar(
            at(0.35, 1.02, side * 0.055),
            at(0.24, 1.02, side * 0.055),
            0.009,
            7,
            STEEL,
        );
    }
}

/// A small bathroom of its own four walls, with its doorway away from the hand: a shower, a
/// basin with a mirror over it and a toilet.
pub(crate) fn bathroom(it: &mut Solid, color: Color) {
    // The side walls, what is left of the front beside and over the doorway, and the lid. Its
    // back is the wall it stands against, with tiles on it.
    it.block(at(-1.11, 1.075, 0.0), at(0.08, 2.15, 1.9), color);
    it.block(at(1.11, 1.075, 0.0), at(0.08, 2.15, 1.9), color);
    it.block(at(-0.96, 1.075, -0.91), at(0.22, 2.15, 0.08), color);
    it.block(at(0.51, 1.075, -0.91), at(1.12, 2.15, 0.08), color);
    it.block(at(-0.45, 2.075, -0.91), at(0.8, 0.15, 0.08), color);
    it.block(at(0.0, 2.175, 0.0), at(2.3, 0.05, 1.9), color);
    it.block(at(0.0, 1.075, 0.942), at(2.14, 2.15, 0.016), TILE);
    it.block(
        at(0.0, 0.004, 0.02),
        at(2.14, 0.008, 1.78),
        shade(TILE, 0.45),
    );
    // Tiles as high as a shoulder on the sides, with a lighter rim, and rows of them at the back.
    for side in [-1.0_f32, 1.0] {
        it.block(at(side * 1.063, 0.7, 0.03), at(0.014, 1.4, 1.78), TILE);
        it.block(at(side * 1.058, 1.41, 0.03), at(0.024, 0.03, 1.78), GROUT);
    }
    for row in 1..7_u8 {
        let y = 0.3 * f32::from(row);
        it.block(at(0.0, y, 0.933), at(2.12, 0.008, 0.004), GROUT);
    }
    for (x, wide) in [(-0.866, 0.016), (-0.034, 0.016)] {
        it.block(at(x, 1.03, -0.91), at(wide, 2.06, 0.1), WHITE);
    }
    it.block(at(-0.45, 2.02, -0.91), at(0.85, 0.02, 0.1), WHITE);
    // The shower in the corner, with a screen beside it.
    it.bevelled(at(0.67, 0.045, 0.545), at(0.8, 0.09, 0.8), 0.01, WHITE);
    it.block(at(0.252, 1.0, 0.545), at(0.02, 1.85, 0.8), FROSTED);
    it.bar(at(0.67, 0.95, 0.9), at(0.67, 2.0, 0.9), 0.012, 7, STEEL);
    it.bar(at(0.67, 2.0, 0.9), at(0.67, 2.0, 0.65), 0.012, 7, STEEL);
    it.turned(
        (at(0.67, 2.0, 0.65), -Vec3::Y),
        &[(0.0, 0.02), (0.03, 0.08), (0.045, 0.08)],
        12,
        STEEL,
    );
    it.bevelled(at(0.67, 1.05, 0.9), at(0.16, 0.05, 0.05), 0.008, STEEL);
    // The basin on its foot, its tap and the mirror over it.
    it.bevelled(at(-0.155, 0.38, 0.78), at(0.2, 0.74, 0.2), 0.02, WHITE);
    it.bevelled(at(-0.155, 0.78, 0.74), at(0.55, 0.12, 0.4), 0.025, WHITE);
    it.bevelled(
        at(-0.155, 0.842, 0.71),
        at(0.4, 0.008, 0.26),
        0.003,
        shade(WHITE, 0.7),
    );
    it.pipe(
        &[
            at(-0.155, 0.84, 0.88),
            at(-0.155, 0.98, 0.88),
            at(-0.155, 1.0, 0.84),
            at(-0.155, 0.98, 0.75),
        ],
        0.011,
        7,
        STEEL,
    );
    it.bevelled(at(-0.155, 1.5, 0.926), at(0.54, 0.69, 0.014), 0.004, WHITE);
    it.bevelled(at(-0.155, 1.5, 0.918), at(0.5, 0.65, 0.012), 0.003, MIRROR);
    // The toilet with its tank.
    it.bevelled(at(-0.75, 0.2, 0.6), at(0.26, 0.38, 0.42), 0.03, WHITE);
    it.bevelled(at(-0.75, 0.41, 0.56), at(0.38, 0.05, 0.48), 0.02, WHITE);
    it.bevelled(at(-0.75, 0.6, 0.85), at(0.38, 0.4, 0.17), 0.015, WHITE);
    it.bevelled(at(-0.75, 0.805, 0.85), at(0.4, 0.025, 0.18), 0.006, WHITE);
}

/// Water that falls from a tap, in strands that wind about one another.
pub(crate) fn running_water(it: &mut Solid, color: Color) {
    for strand in 0..3_u8 {
        let turn = f32::from(strand) * 2.094;
        let path: Vec<Vec3> = (0..=8_u8)
            .map(|step| {
                let share = f32::from(step) / 8.0;
                let (east, north) = (turn + share * 5.0).sin_cos();
                let wide = 0.006 + 0.005 * share;
                at(east * wide, 0.2 * (1.0 - share), north * wide)
            })
            .collect();
        it.pipe(&path, 0.005, 6, shade(color, 0.9 + 0.1 * f32::from(strand)));
    }
}

/// The box of an alarm on a wall, its front with the lamp away from the hand.
pub(crate) fn alarm_box(it: &mut Solid, color: Color) {
    it.bevelled(at(0.0, 0.14, 0.02), at(0.26, 0.28, 0.08), 0.015, WHITE);
    it.bevelled(
        at(0.0, 0.08, -0.022),
        at(0.2, 0.1, 0.012),
        0.004,
        shade(WHITE, 0.8),
    );
    for slot in 0..4_u8 {
        let y = 0.05 + 0.02 * f32::from(slot);
        it.block(at(0.0, y, -0.0285), at(0.16, 0.007, 0.003), DARK);
    }
    it.ball(at(0.0, 0.2, -0.025), at(0.11, 0.11, 0.07), 12, &|_| color);
}
