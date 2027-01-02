//! Ways to put many plain pieces together from a table of their places and sizes.

use super::bits::{drum, gay, knob, orb, ring, slab, wheel};
use super::parts::strewn;
use super::{STEEL, at};
use crate::solid::{Color, Solid, round, shade};
use ow_math::Vec3;

/// What is thinner than this has sharp edges: nobody sees that they are broken.
const FINE_M: f32 = 0.035;
/// A round block with a smaller radius than this has sharp edges too, and a bar with a smaller
/// one than the second has fewer sides.
const SMALL_M: f32 = 0.08;
const THIN_M: f32 = 0.013;

/// Boxes of one colour, each by the middle of its foot and its size: to the side, up and along.
pub(crate) fn boxes(it: &mut Solid, color: Color, all: &[[f32; 6]]) {
    for &[x, foot, z, wide, high, deep] in all {
        let (middle, size) = (at(x, foot + high * 0.5, z), at(wide, high, deep));
        if wide.min(high).min(deep) < FINE_M {
            it.block(middle, size, color);
        } else {
            slab(it, middle, size, color);
        }
    }
}

/// Upright round blocks, each by the middle of its foot, its radius and how high it is.
pub(crate) fn cans(it: &mut Solid, color: Color, all: &[[f32; 5]]) {
    for &[x, foot, z, radius, high] in all {
        if radius < SMALL_M {
            it.turned(
                (at(x, foot, z), Vec3::Y),
                &[(0.0, radius), (high, radius)],
                9,
                color,
            );
        } else {
            drum(it, at(x, foot, z), (radius, high), color);
        }
    }
}

/// Round bars of one thickness, each from one place to another.
pub(crate) fn rods(it: &mut Solid, radius: f32, color: Color, all: &[[f32; 6]]) {
    for &[x, y, z, to_x, to_y, to_z] in all {
        let sides = if radius < THIN_M { 5 } else { 7 };
        it.bar(at(x, y, z), at(to_x, to_y, to_z), radius, sides, color);
    }
}

/// Round lumps, each by its middle and its size.
pub(crate) fn orbs(it: &mut Solid, color: Color, all: &[[f32; 6]]) {
    for &[x, y, z, wide, high, deep] in all {
        orb(it, at(x, y, z), at(wide, high, deep), 9, color);
    }
}

/// Boxes with sharp edges, for what there is a lot of: each by the middle of its foot and its
/// size.
pub(crate) fn plain(it: &mut Solid, color: Color, all: &[[f32; 6]]) {
    for &[x, foot, z, wide, high, deep] in all {
        it.block(at(x, foot + high * 0.5, z), at(wide, high, deep), color);
    }
}

/// Upright round blocks with few sides, for what there is a lot of.
pub(crate) fn pegs(it: &mut Solid, color: Color, all: &[[f32; 5]]) {
    for &[x, foot, z, radius, high] in all {
        let rims = [(0.0, radius), (high, radius)];
        it.turned((at(x, foot, z), Vec3::Y), &rims, 7, color);
    }
}

/// Round lumps with few sides, for what there is a lot of.
pub(crate) fn beads(it: &mut Solid, color: Color, all: &[[f32; 6]]) {
    for &[x, y, z, wide, high, deep] in all {
        orb(it, at(x, y, z), at(wide, high, deep), 6, color);
    }
}

/// Rings with few corners, for what there is a lot of.
pub(crate) fn hoops(
    it: &mut Solid,
    along: Vec3,
    (radius, thick): (f32, f32),
    color: Color,
    all: &[[f32; 3]],
) {
    for &[x, y, z] in all {
        let path = round(at(x, y, z), along, (radius, radius), 10);
        it.hoop(&path, thick, 4, color);
    }
}

/// Patches on sides that face forward, each by its middle, how wide and how high it is.
pub(crate) fn labels(it: &mut Solid, color: Color, all: &[[f32; 5]]) {
    for &[x, y, z, wide, high] in all {
        it.block(at(x, y, z), at(wide, high, 0.005), color);
    }
}

/// Wheels that roll forward, each by its middle.
pub(crate) fn wheels(it: &mut Solid, size: (f32, f32), hub: Color, all: &[[f32; 3]]) {
    for &[x, y, z] in all {
        wheel(it, at(x, y, z), size, hub);
    }
}

/// Thin rings about ways of the same direction, each by its middle.
pub(crate) fn rings(
    it: &mut Solid,
    along: Vec3,
    (radius, thick): (f32, f32),
    color: Color,
    all: &[[f32; 3]],
) {
    for &[x, y, z] in all {
        ring(it, at(x, y, z), along, radius, thick, color);
    }
}

/// How high the top of a board of shelves is, of `count` boards between the foot and `high`.
pub(crate) fn board_up(high: f32, count: u8, number: u8) -> f32 {
    0.06 + (high - 0.1) * f32::from(number) / f32::from(count.max(2) - 1)
}

/// A set of shelves with two sides and a back: how wide, high and deep it is.
pub(crate) fn shelving(
    it: &mut Solid,
    (wide, high, deep): (f32, f32, f32),
    count: u8,
    color: Color,
) {
    for side in [-0.5_f32, 0.5] {
        let middle = at(side * (wide - 0.03), high * 0.5, 0.0);
        it.block(middle, at(0.03, high, deep), color);
    }
    let back = at(0.0, high * 0.5, deep * 0.5 - 0.008);
    it.block(back, at(wide - 0.06, high, 0.015), shade(color, 0.75));
    for number in 0..count {
        let middle = at(0.0, board_up(high, count, number) - 0.012, -0.008);
        it.block(middle, at(wide - 0.06, 0.024, deep - 0.016), color);
    }
}

/// Packets side by side on a board, from one side to the other: how high it is and how far
/// toward the hand their middles are, how high and deep they are, how many, and which colours
/// they begin with.
pub(crate) fn packets(
    it: &mut Solid,
    (from, to): (f32, f32),
    (foot, z): (f32, f32),
    (high, deep): (f32, f32),
    (count, seed): (u8, u8),
) {
    let step = (to - from) / f32::from(count.max(1));
    for number in 0..count {
        let (tall, other) = strewn(number.wrapping_add(seed.wrapping_mul(17)));
        let high = high * (0.68 + 0.32 * tall);
        let middle = at(
            from + step * (f32::from(number) + 0.5),
            foot + high * 0.5,
            z,
        );
        let color = shade(
            gay(number.wrapping_mul(3).wrapping_add(seed)),
            0.8 + 0.4 * other,
        );
        it.block(middle, at(step * 0.84, high, deep), color);
    }
}

/// The fronts of drawers or doors in columns and rows, each with a knob: the left and the
/// lowest place of them all, `z` away from the hand, and how wide and high they are together.
pub(crate) fn drawers(
    it: &mut Solid,
    [left, foot, z]: [f32; 3],
    (wide, high): (f32, f32),
    (columns, rows): (u8, u8),
    color: Color,
) {
    let (long, tall) = (wide / f32::from(columns), high / f32::from(rows));
    for column in 0..columns {
        for row in 0..rows {
            let x = left + long * (f32::from(column) + 0.5);
            let y = foot + tall * (f32::from(row) + 0.5);
            it.block(
                at(x, y, z - 0.006),
                at(long - 0.015, tall - 0.015, 0.012),
                color,
            );
            knob(it, (x, y + tall * 0.2), z - 0.012, 0.012, STEEL);
        }
    }
}
