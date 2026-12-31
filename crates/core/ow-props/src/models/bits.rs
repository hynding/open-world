//! Pieces that many models have: legs, cushions, labels, wheels, handles, dishes and leaves.

use super::{RUBBER, STEEL, at};
use crate::solid::{Color, Rim, Solid, shade};
use ow_math::{Quat, Vec3};
use std::f32::consts::TAU;

/// Dark polished wood.
pub(crate) const WALNUT: Color = [0.18, 0.09, 0.04, 1.0];
/// Yellow metal.
pub(crate) const BRASS: Color = [0.62, 0.42, 0.12, 1.0];
/// Leaves.
pub(crate) const LEAF: Color = [0.06, 0.2, 0.05, 1.0];
/// Soil in a pot.
pub(crate) const EARTH: Color = [0.06, 0.035, 0.02, 1.0];
/// Pale cloth.
pub(crate) const LINEN: Color = [0.8, 0.77, 0.7, 1.0];
/// Burnt clay.
pub(crate) const CLAY: Color = [0.48, 0.19, 0.09, 1.0];
/// Glass of a screen that is off.
pub(crate) const DARK: Color = [0.012, 0.014, 0.018, 1.0];
/// Glass one looks through, drawn solid and pale.
pub(crate) const PANE: Color = [0.5, 0.62, 0.64, 1.0];
/// A strong red.
pub(crate) const RED: Color = [0.55, 0.03, 0.02, 1.0];
/// A strong yellow.
pub(crate) const YELLOW: Color = [0.8, 0.52, 0.03, 1.0];
/// Baked dough.
pub(crate) const CRUST: Color = [0.5, 0.24, 0.07, 1.0];
/// Chocolate and coffee.
pub(crate) const COCOA: Color = [0.09, 0.035, 0.015, 1.0];
/// Milk, cream and icing.
pub(crate) const CREAM: Color = [0.86, 0.78, 0.62, 1.0];
/// Some colours of things that lie together.
pub(crate) const GAY: [Color; 5] = [
    RED,
    YELLOW,
    [0.05, 0.3, 0.1, 1.0],
    [0.04, 0.14, 0.42, 1.0],
    [0.75, 0.7, 0.6, 1.0],
];

/// One of the colours of [`GAY`] by a number.
pub(crate) fn gay(number: u8) -> Color {
    GAY[usize::from(number) % GAY.len()]
}

/// Places in so many columns and rows about the middle, one unit apart, with their number.
pub(crate) fn each(columns: u8, rows: u8) -> impl Iterator<Item = (f32, f32, u8)> {
    let from = move |index: u8, count: u8| f32::from(index) - (f32::from(count) - 1.0) * 0.5;
    (0..rows).flat_map(move |row| {
        (0..columns).map(move |column| {
            (
                from(column, columns),
                from(row, rows),
                row * columns + column,
            )
        })
    })
}

/// The corners of an oblong, `x` to either side and `z` before and behind.
pub(crate) fn corners(x: f32, z: f32) -> [(f32, f32); 4] {
    [(-x, -z), (x, -z), (-x, z), (x, z)]
}

/// So many directions round the way up, as sine and cosine, the first toward the front.
pub(crate) fn turns(count: u8) -> impl Iterator<Item = (f32, f32, u8)> {
    (0..count).map(move |step| {
        let (sin, cos) = (f32::from(step) / f32::from(count) * TAU).sin_cos();
        (sin, -cos, step)
    })
}

/// A shape turned about an upright axis over a place.
pub(crate) fn upright(it: &mut Solid, foot: Vec3, rims: &[Rim], sides: u32, color: Color) {
    it.turned((foot, Vec3::Y), rims, sides, color);
}

/// Something put together about the origin, turned about an axis and moved.
pub(crate) fn turned(
    it: &mut Solid,
    place: Vec3,
    (axis, by): (Vec3, f32),
    make: impl FnOnce(&mut Solid),
) {
    it.placed(place, Quat::from_axis_angle(axis, by), make);
}

/// Four round legs between two heights.
pub(crate) fn legs(
    it: &mut Solid,
    (x, z): (f32, f32),
    (low, high): (f32, f32),
    radius: f32,
    color: Color,
) {
    for (x, z) in corners(x, z) {
        it.bar(at(x, low, z), at(x, high, z), radius, 6, color);
    }
}

/// Four square legs from the floor.
pub(crate) fn posts(it: &mut Solid, (x, z): (f32, f32), high: f32, thick: f32, color: Color) {
    for (x, z) in corners(x, z) {
        it.bevelled(
            at(x, high * 0.5, z),
            at(thick, high, thick),
            thick * 0.12,
            color,
        );
    }
}

/// A cushion with soft edges.
pub(crate) fn cushion(it: &mut Solid, middle: Vec3, size: Vec3, color: Color) {
    let least = size.x.min(size.y).min(size.z);
    it.bevelled(middle, size, least * 0.3, color);
}

/// A patch of another colour on a front that is `z` away from the hand.
pub(crate) fn label(
    it: &mut Solid,
    (x, y): (f32, f32),
    z: f32,
    (wide, high): (f32, f32),
    color: Color,
) {
    it.block(at(x, y, z), at(wide, high, 0.004), color);
}

/// A patch of another colour on a top that is `y` high.
pub(crate) fn patch(
    it: &mut Solid,
    (x, z): (f32, f32),
    y: f32,
    (wide, long): (f32, f32),
    color: Color,
) {
    it.block(at(x, y, z), at(wide, 0.004, long), color);
}

/// A wheel that rolls forward: a tyre and a hub.
pub(crate) fn wheel(it: &mut Solid, middle: Vec3, (radius, wide): (f32, f32), hub: Color) {
    let foot = middle - Vec3::X * (wide * 0.5);
    let rims = [
        (0.0, radius * 0.86),
        (wide * 0.2, radius),
        (wide * 0.8, radius),
        (wide, radius * 0.86),
    ];
    it.turned((foot, Vec3::X), &rims, 14, RUBBER);
    let foot = foot - Vec3::X * 0.003;
    let rims = [(0.0, radius * 0.5), (wide + 0.006, radius * 0.5)];
    it.turned((foot, Vec3::X), &rims, 10, hub);
}

/// A handle on a front that is `z` away from the hand: a bar on two short feet, from one place
/// to another.
pub(crate) fn pull(it: &mut Solid, from: (f32, f32), to: (f32, f32), z: f32, color: Color) {
    let out = z - 0.03;
    // Its ends lean in, for a pipe folds where it turns too sharply.
    let whole = at(to.0 - from.0, to.1 - from.1, 0.0);
    let along = whole.normalize_or(Vec3::X) * (whole.length() * 0.3).min(0.02);
    it.pipe(
        &[
            at(from.0, from.1, z),
            at(from.0, from.1, out) + along,
            at(to.0, to.1, out) - along,
            at(to.0, to.1, z),
        ],
        0.007,
        6,
        color,
    );
}

/// A round knob on a front that is `z` away from the hand.
pub(crate) fn knob(it: &mut Solid, (x, y): (f32, f32), z: f32, radius: f32, color: Color) {
    it.turned(
        (at(x, y, z), -Vec3::Z),
        &[(0.0, radius), (radius * 0.8, radius * 0.85)],
        10,
        color,
    );
}

/// A plate.
pub(crate) fn dish(it: &mut Solid, foot: Vec3, radius: f32, color: Color) {
    let rims = [
        (0.0, radius * 0.6),
        (0.016, radius),
        (0.019, radius * 0.98),
        (0.01, radius * 0.66),
    ];
    upright(it, foot, &rims, 20, color);
}

/// A bowl that is empty, `radius` wide from its middle.
pub(crate) fn bowl(it: &mut Solid, foot: Vec3, (radius, high): (f32, f32), color: Color) {
    let rims = [
        (0.0, radius * 0.45),
        (high * 0.12, radius * 0.5),
        (high * 0.5, radius * 0.86),
        (high, radius),
        (high, radius * 0.94),
        (high * 0.5, radius * 0.78),
        (high * 0.2, radius * 0.4),
    ];
    upright(it, foot, &rims, 18, color);
}

/// A leaf from its stalk to its tip, bent down over its middle and seen from both sides.
pub(crate) fn leaf(it: &mut Solid, from: Vec3, to: Vec3, wide: f32, color: Color) {
    let along = to - from;
    let aside = along.cross(Vec3::Y).normalize_or(Vec3::X) * (wide * 0.5);
    let middle = from + along * 0.45 + Vec3::Y * (wide * 0.18);
    let ends = [middle - aside, middle + aside];
    for side in ends {
        it.face(&[from, side, to], color);
        it.face(&[from, to, side], shade(color, 0.7));
    }
}

/// A pot of clay or another colour with soil in it.
pub(crate) fn pot(it: &mut Solid, foot: Vec3, (radius, high): (f32, f32), color: Color) {
    let rims = [
        (0.0, radius * 0.68),
        (high * 0.8, radius * 0.92),
        (high * 0.8, radius),
        (high, radius),
        (high, radius * 0.88),
        (high * 0.9, radius * 0.86),
    ];
    upright(it, foot, &rims, 14, color);
    let soil = foot + Vec3::Y * (high * 0.86);
    upright(
        it,
        soil,
        &[(0.0, radius * 0.84), (high * 0.06, radius * 0.8)],
        14,
        EARTH,
    );
}

/// A flat screen with its frame, its front away from the hand.
pub(crate) fn screen(it: &mut Solid, middle: Vec3, (wide, high): (f32, f32), lit: Color) {
    it.bevelled(middle, at(wide, high, 0.02), 0.004, DARK);
    let front = middle.z - 0.0105;
    label(
        it,
        (middle.x, middle.y),
        front,
        (wide * 0.94, high * 0.9),
        lit,
    );
}

/// A bottle that stands, by the radius of its belly and how high it is, with a cap.
pub(crate) fn flask(
    it: &mut Solid,
    foot: Vec3,
    (radius, high): (f32, f32),
    (color, cap): (Color, Color),
) {
    let rims = [
        (0.0, radius * 0.9),
        (radius * 0.12, radius),
        (high * 0.62, radius),
        (high * 0.76, radius * 0.4),
        (high * 0.9, radius * 0.36),
    ];
    upright(it, foot, &rims, 14, color);
    let top = foot + Vec3::Y * (high * 0.88);
    upright(
        it,
        top,
        &[(0.0, radius * 0.44), (high * 0.12, radius * 0.42)],
        12,
        cap,
    );
}

/// A stand of steel on a round foot, up to `high`.
pub(crate) fn stand(it: &mut Solid, (radius, high): (f32, f32), color: Color) {
    let rims = [(0.0, radius), (0.012, radius), (0.03, radius * 0.2)];
    upright(it, Vec3::ZERO, &rims, 18, color);
    it.bar(at(0.0, 0.02, 0.0), at(0.0, high, 0.0), 0.012, 8, STEEL);
}

/// Something round in one colour.
pub(crate) fn orb(it: &mut Solid, middle: Vec3, size: Vec3, sides: u32, color: Color) {
    it.ball(middle, size, sides, &|_| color);
}

/// As large in every direction.
pub(crate) fn cube(size: f32) -> Vec3 {
    Vec3::ONE * size
}
