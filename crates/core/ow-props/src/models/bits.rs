//! Pieces that many models have: legs, cushions, labels, wheels, handles, dishes and leaves.

use super::{RUBBER, STEEL, WHITE, at};
use crate::solid::{Color, Rim, Solid, round, shade};
use ow_math::{Quat, Vec3};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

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

/// So many directions spread over a ball, from the top down, each with its number.
pub(crate) fn at_each(count: u8) -> impl Iterator<Item = (Vec3, u8)> {
    (0..count).map(move |number| {
        let up = 1.0 - 1.72 * (f32::from(number) + 0.5) / f32::from(count);
        let out = (1.0 - up * up).sqrt();
        let (sin, cos) = (f32::from(number) * 2.399_963).sin_cos();
        (at(sin * out, up, cos * out), number)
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

/// Cast concrete.
pub(crate) const CONCRETE: Color = [0.5, 0.49, 0.46, 1.0];
/// Dry sand of a beach.
pub(crate) const SAND: Color = [0.62, 0.48, 0.3, 1.0];
/// Water that stands in a bowl or a barrel.
pub(crate) const BASIN: Color = [0.06, 0.2, 0.24, 1.0];
/// A strong blue.
pub(crate) const BLUE: Color = [0.04, 0.16, 0.45, 1.0];
/// A strong green.
pub(crate) const GREEN: Color = [0.05, 0.3, 0.1, 1.0];
/// A strong orange.
pub(crate) const ORANGE: Color = [0.8, 0.2, 0.02, 1.0];

/// A round bar between two places.
pub(crate) fn rod(it: &mut Solid, from: Vec3, to: Vec3, radius: f32, color: Color) {
    it.bar(from, to, radius, 7, color);
}

/// A box with its edges a little broken.
pub(crate) fn slab(it: &mut Solid, middle: Vec3, size: Vec3, color: Color) {
    let least = size.x.min(size.y).min(size.z);
    it.bevelled(middle, size, least * 0.12, color);
}

/// A round upright block with soft edges, by its radius and how high it is.
pub(crate) fn drum(it: &mut Solid, foot: Vec3, (radius, high): (f32, f32), color: Color) {
    let soft = radius.min(high) * 0.1;
    let rims = [
        (0.0, radius - soft),
        (soft, radius),
        (high - soft, radius),
        (high, radius - soft),
    ];
    upright(it, foot, &rims, 16, color);
}

/// A thin ring about a way through its middle.
pub(crate) fn ring(
    it: &mut Solid,
    middle: Vec3,
    along: Vec3,
    radius: f32,
    thick: f32,
    color: Color,
) {
    let path = round(middle, along, (radius, radius), 20);
    it.hoop(&path, thick, 6, color);
}

/// A flat face seen from both sides.
pub(crate) fn two_sided(it: &mut Solid, places: &[Vec3], color: Color) {
    it.face(places, color);
    let back: Vec<Vec3> = places.iter().rev().copied().collect();
    it.face(&back, color);
}

/// A lump with flat faces, as rough stone is; `seed` gives its form.
pub(crate) fn stone(it: &mut Solid, middle: Vec3, size: Vec3, seed: u8, color: Color) {
    stone_as(it, middle, size, (seed, 10, 0.14), color);
}

/// A lump with flat faces: the seed of its form, its sides, and how much of its radius its
/// corners stand in or out.
pub(crate) fn stone_as(
    it: &mut Solid,
    middle: Vec3,
    size: Vec3,
    (seed, sides, rough): (u8, u8, f32),
    color: Color,
) {
    let bands = sides / 2;
    let place = |band: u8, side: u8| {
        let side = side % sides;
        let (out, up) = (f32::from(band) / f32::from(bands) * PI).sin_cos();
        let (sin, cos) = (f32::from(side) / f32::from(sides) * TAU).sin_cos();
        let lump = if band == 0 || band == bands {
            0.0
        } else {
            let number = f32::from(seed) * 7.13 + f32::from(band) * 2.71 + f32::from(side) * 4.37;
            number.sin() * rough
        };
        let way = at(out * sin, -up, out * cos) * (1.0 - rough * 0.5 + lump * 0.5);
        middle + way.mul_elements(size * 0.5)
    };
    for band in 0..bands {
        for side in 0..sides {
            let light = f32::from((side * 3 + band * 5 + seed) % 4) * 0.05 + 0.92;
            let [a, b] = [side, side + 1].map(|side| place(band, side));
            let [c, d] = [side + 1, side].map(|side| place(band + 1, side));
            let color = shade(color, light);
            if band == 0 {
                it.face_from(middle, &[a, c, d], color);
            } else if band + 1 == bands {
                it.face_from(middle, &[a, b, c], color);
            } else {
                it.face_from(middle, &[a, b, c], color);
                it.face_from(middle, &[a, c, d], color);
            }
        }
    }
}

/// A tuft of blades out of one place: how many, how far out and how high they reach, and how
/// wide each is.
pub(crate) fn blades(
    it: &mut Solid,
    foot: Vec3,
    count: u8,
    (out, high): (f32, f32),
    wide: f32,
    color: Color,
) {
    for number in 0..count {
        let share = (f32::from(number) + 0.5) / f32::from(count);
        let (sin, cos) = (f32::from(number) * 2.4).sin_cos();
        let (far, tall) = (out * share.sqrt(), high * (1.0 - 0.45 * share * share));
        let from = foot + at(sin, 0.0, cos) * (far * 0.12);
        let light = 0.85 + 0.1 * f32::from(number % 4);
        leaf(
            it,
            from,
            foot + at(sin * far, tall, cos * far),
            wide,
            shade(color, light),
        );
    }
}

/// Cuts away what is below the ground, for what is sunk into it: a stone, or a heap.
pub(crate) fn cut_at_ground(it: &mut Solid) {
    for place in &mut it.positions {
        place[1] = place[1].max(0.0);
    }
    let corners = it.indices.as_chunks::<3>().0;
    let kept = corners.iter().filter(|corners| {
        let [a, b, c] = corners.map(|corner| {
            let place = it.positions.get(corner as usize).copied();
            Vec3::from_array(place.unwrap_or_default())
        });
        (b - a).cross(c - a).length() > 1e-7 && a.y + b.y + c.y > 1e-5
    });
    it.indices = kept.flatten().copied().collect();
}

/// Moves everything so that it stands on the ground about the middle.
pub(crate) fn settle(it: &mut Solid) {
    let (low, high) = it.bounds();
    let by = at((low.x + high.x) * 0.5, low.y, (low.z + high.z) * 0.5);
    for place in &mut it.positions {
        *place = (Vec3::from_array(*place) - by).to_array();
    }
}

/// An open boat with its bow to the front: how wide, high and long it is, and its colours
/// without and within.
pub(crate) fn hull(
    it: &mut Solid,
    (wide, high, long): (f32, f32, f32),
    (outside, inside): (Color, Color),
) {
    // Half its width, its keel and its edge, from the stern to the bow.
    const RIBS: [(f32, f32, f32, f32); 7] = [
        (0.5, 0.36, 0.06, 0.84),
        (0.3, 0.45, 0.0, 0.82),
        (0.08, 0.5, 0.0, 0.82),
        (-0.14, 0.48, 0.0, 0.84),
        (-0.32, 0.37, 0.04, 0.89),
        (-0.44, 0.2, 0.15, 0.95),
        (-0.5, 0.015, 0.34, 1.0),
    ];
    let section = |(along, half, keel, edge): (f32, f32, f32, f32), skin: f32| {
        let (half, keel, edge) = (
            (half * wide - skin).max(0.002),
            keel * high + skin,
            edge * high,
        );
        let chine = keel + (edge - keel) * 0.34;
        [
            at(-half, edge, along * long),
            at(-half * 0.74, chine, along * long),
            at(0.0, keel, along * long),
            at(half * 0.74, chine, along * long),
            at(half, edge, along * long),
        ]
    };
    for pair in RIBS.windows(2) {
        let [back, front] = pair else { continue };
        for (skin, color) in [(0.0, outside), (0.025, inside)] {
            let (one, other) = (section(*back, skin), section(*front, skin));
            let heart = (one[0] + one[4] + other[0] + other[4]) * 0.25 + Vec3::Y * 0.01;
            for step in 0..4 {
                let quad = [one[step], one[step + 1], other[step + 1], other[step]];
                let middle = (quad[0] + quad[1] + quad[2] + quad[3]) * 0.25;
                let seen_from = if skin > 0.0 {
                    middle * 2.0 - heart
                } else {
                    heart
                };
                it.face_from(seen_from, &quad, color);
            }
        }
    }
    two_sided(it, &section(RIBS[0], 0.0), outside);
    for side in [0, 4] {
        let path = RIBS.map(|rib| section(rib, 0.01)[side]);
        it.pipe(&path, 0.02, 6, inside);
    }
}

/// The outline of a board to ride on, round at both ends.
pub(crate) fn board_outline(long: f32, wide: f32) -> Vec<(f32, f32)> {
    (0..24_u8)
        .map(|step| {
            let (sin, cos) = (f32::from(step) / 24.0 * TAU).sin_cos();
            let side = sin.abs().powf(0.75) * sin.signum();
            (side * wide * 0.5, cos * long * 0.5)
        })
        .collect()
}

/// A plate that lies flat, its outline given to the side and toward the hand.
pub(crate) fn fan(it: &mut Solid, middle: Vec3, outline: &[(f32, f32)], thick: f32, color: Color) {
    turned(it, middle, (Vec3::X, FRAC_PI_2), |it| {
        it.plate(Vec3::ZERO, outline, thick, (color, color));
    });
}

/// A patch of another colour on a side that is `x` from the middle.
pub(crate) fn label_side(
    it: &mut Solid,
    x: f32,
    (y, z): (f32, f32),
    (long, high): (f32, f32),
    color: Color,
) {
    it.block(at(x, y, z), at(0.004, high, long), color);
}

/// A fleshy leaf from its root to its tip.
pub(crate) fn thick_leaf(it: &mut Solid, from: Vec3, to: Vec3, wide: f32, color: Color) {
    let along = to - from;
    let aside = along.cross(Vec3::Y).normalize_or(Vec3::X);
    let over = aside.cross(along).normalize_or(Vec3::Y);
    let middle = from + along * 0.35;
    let ring = [
        aside * (wide * 0.5),
        over * (wide * 0.05),
        aside * (wide * -0.5),
        over * (wide * -0.2),
    ]
    .map(|out| middle + out);
    for (index, one) in ring.iter().enumerate() {
        let other = ring[(index + 1) % 4];
        let color = if index < 2 { color } else { shade(color, 0.75) };
        it.face_from(middle, &[from, *one, other], color);
        it.face_from(middle, &[to, *one, other], color);
    }
}

/// A petal that faces the front and is seen from both sides.
pub(crate) fn petal(it: &mut Solid, from: Vec3, to: Vec3, wide: f32, color: Color) {
    kite(it, (from, to), (Vec3::Z, wide), color);
}

/// A petal that lies open to the sky and is seen from both sides.
pub(crate) fn petal_flat(it: &mut Solid, from: Vec3, to: Vec3, wide: f32, color: Color) {
    kite(it, (from, to), (Vec3::Y, wide), color);
}

fn kite(it: &mut Solid, (from, to): (Vec3, Vec3), (facing, wide): (Vec3, f32), color: Color) {
    let along = to - from;
    let aside = along.cross(facing).normalize_or(Vec3::X) * (wide * 0.5);
    let middle = from + along * 0.6;
    two_sided(it, &[from, middle - aside, to, middle + aside], color);
}

/// A full head of flowers: many small ones over a ball.
pub(crate) fn ruffle(it: &mut Solid, middle: Vec3, radius: f32, color: Color) {
    orb(it, middle, cube(radius * 1.6), 8, shade(color, 0.75));
    for number in 0..16_u8 {
        let up = 1.0 - 1.5 * (f32::from(number) + 0.5) / 16.0;
        let out = (1.0 - up * up).sqrt();
        let (sin, cos) = (f32::from(number) * 2.4).sin_cos();
        let place = middle + at(sin * out, up, cos * out) * (radius * 0.72);
        let light = 0.9 + 0.1 * f32::from(number % 3);
        orb(it, place, cube(radius * 0.58), 5, shade(color, light));
    }
}

/// A roof of two sheets with its ridge from front to back, over `foot`, closed at both ends:
/// how wide, high and long it is.
pub(crate) fn gable(it: &mut Solid, foot: Vec3, (wide, high, long): (f32, f32, f32), color: Color) {
    let (half, slope) = (wide * 0.5, high.atan2(wide * 0.5));
    for side in [-1.0_f32, 1.0] {
        let middle = foot + at(side * half * 0.5, high * 0.5, 0.0);
        turned(it, middle, (Vec3::Z, -side * slope), |it| {
            slab(
                it,
                Vec3::ZERO,
                at(half.hypot(high), 0.04_f32.min(wide * 0.05), long),
                color,
            );
        });
    }
    let end = [(-half * 0.86, 0.0), (half * 0.86, 0.0), (0.0, high * 0.86)];
    for z in [-0.44, 0.44] {
        it.plate(
            foot + Vec3::Z * (z * long),
            &end,
            long * 0.02,
            (WHITE, WHITE),
        );
    }
}

/// One link of a chain.
pub(crate) fn chain_link(it: &mut Solid, middle: Vec3, along: Vec3, color: Color) {
    let path = round(middle, along, (0.035, 0.045), 10);
    it.hoop(&path, 0.008, 5, color);
}

/// Water that runs and falls.
pub(crate) const SPRAY: Color = [0.6, 0.72, 0.75, 1.0];

/// A wheel with spokes about an axle that goes `along`.
pub(crate) fn spoked(it: &mut Solid, middle: Vec3, along: Vec3, radius: f32, color: Color) {
    let path = round(middle, along, (radius * 0.95, radius * 0.95), 20);
    it.hoop(&path, radius * 0.05, 6, RUBBER);
    it.bar(
        middle - along * 0.05,
        middle + along * 0.05,
        radius * 0.14,
        8,
        color,
    );
    for end in round(middle, along, (radius * 0.92, radius * 0.92), 8) {
        it.bar(middle, end, radius * 0.035, 5, color);
    }
}

/// A striped awning with its ridge from side to side and an edge that hangs down all round:
/// where the middle of its ridge is, how wide and deep it is, and how far it falls.
pub(crate) fn awning(
    it: &mut Solid,
    ridge: Vec3,
    (wide, deep, falls): (f32, f32, f32),
    (one, other): (Color, Color),
) {
    const STRIPES: u8 = 8;
    for (x, _, number) in each(STRIPES, 1) {
        let color = if number % 2 == 0 { one } else { other };
        let strip = wide / f32::from(STRIPES);
        let (from, to) = ((x - 0.5) * strip, (x + 0.5) * strip);
        for side in [-1.0_f32, 1.0] {
            let low = at(0.0, -falls, side * deep * 0.5);
            let hem = low - Vec3::Y * 0.14;
            let [a, b] = [from, to].map(|x| ridge + Vec3::X * x);
            two_sided(it, &[a, b, b + low, a + low], color);
            two_sided(it, &[a + low, b + low, b + hem, a + hem], color);
        }
    }
    for side in [-0.5_f32, 0.5] {
        let end = ridge + Vec3::X * (side * wide);
        let low = Vec3::Y * -falls;
        two_sided(
            it,
            &[
                end,
                end + low + Vec3::Z * (deep * 0.5),
                end + low - Vec3::Z * (deep * 0.5),
            ],
            one,
        );
    }
}

/// A round parasol in panels of two colours by its top: how far it reaches and falls.
pub(crate) fn parasol(
    it: &mut Solid,
    top: Vec3,
    (reach, falls): (f32, f32),
    (one, other): (Color, Color),
) {
    for (sin, cos, number) in turns(10) {
        let (next_sin, next_cos) = (TAU * (f32::from(number) + 1.0) / 10.0).sin_cos();
        let a = top + at(sin * reach, -falls, cos * reach);
        let b = top + at(next_sin * reach, -falls, -next_cos * reach);
        let color = if number % 2 == 0 { one } else { other };
        two_sided(it, &[top, a, b], color);
        two_sided(it, &[a, a - Vec3::Y * 0.12, b - Vec3::Y * 0.12, b], color);
    }
}

/// The stone a statue stands on, with a plate before it: how wide, high and deep it is.
pub(crate) fn plinth(it: &mut Solid, (wide, high, deep): (f32, f32, f32), color: Color) {
    slab(
        it,
        at(0.0, 0.06, 0.0),
        at(wide + 0.3, 0.12, deep + 0.3),
        shade(color, 0.85),
    );
    slab(
        it,
        at(0.0, high * 0.5 + 0.05, 0.0),
        at(wide, high - 0.1, deep),
        color,
    );
    slab(
        it,
        at(0.0, high - 0.05, 0.0),
        at(wide + 0.12, 0.1, deep + 0.12),
        shade(color, 1.08),
    );
    label(
        it,
        (0.0, high * 0.55),
        -deep * 0.5 - 0.002,
        ((wide * 0.5).min(0.6), (high * 0.28).min(0.3)),
        BRASS,
    );
}

/// Somebody cast in metal or cut in stone, by where their joints are, in metres.
pub(crate) struct Cast {
    /// The hips, the neck and the middle of the head.
    pub(crate) spine: [Vec3; 3],
    /// Shoulder, elbow and hand of each arm.
    pub(crate) arms: [[Vec3; 3]; 2],
    /// Hip, knee and ankle of each leg.
    pub(crate) legs: [[Vec3; 3]; 2],
}

impl Cast {
    /// Puts up the body of a grown person in one colour.
    pub(crate) fn stand(&self, it: &mut Solid, color: Color) {
        let [hips, neck, head] = self.spine;
        let way = neck - hips;
        let long = way.length();
        let rims = [
            (-0.06, 0.11),
            (0.0, 0.16),
            (long * 0.35, 0.135),
            (long * 0.78, 0.18),
            (long * 0.94, 0.13),
            (long, 0.06),
        ];
        it.turned((hips, way), &rims, 12, color);
        it.bar(
            neck - way.normalize_or(Vec3::Y) * 0.03,
            head,
            0.055,
            9,
            color,
        );
        orb(it, head, at(0.19, 0.25, 0.22), 12, color);
        orb(
            it,
            head + at(0.0, 0.035, 0.02),
            at(0.215, 0.22, 0.23),
            10,
            shade(color, 0.8),
        );
        for [shoulder, elbow, hand] in self.arms {
            limb(it, [shoulder, elbow, hand], (0.062, 0.05, 0.036), color);
            orb(it, hand, cube(0.095), 8, color);
        }
        for [hip, knee, ankle] in self.legs {
            limb(it, [hip, knee, ankle], (0.1, 0.07, 0.048), color);
            let toe = at(0.0, -0.045, -0.06);
            orb(it, ankle + toe, at(0.1, 0.085, 0.27), 8, color);
        }
    }
}

/// An arm or a leg of two parts that grow thinner, by its three joints and how thick it is at
/// each.
pub(crate) fn limb(
    it: &mut Solid,
    [from, bend, to]: [Vec3; 3],
    (thick, middle, thin): (f32, f32, f32),
    color: Color,
) {
    let part = |it: &mut Solid, a: Vec3, b: Vec3, wide: f32, narrow: f32| {
        let long = (b - a).length();
        let rims = [(0.0, wide * 0.9), (long * 0.3, wide), (long, narrow)];
        it.turned((a, b - a), &rims, 9, color);
    };
    orb(it, from, cube(thick * 1.95), 8, color);
    orb(it, bend, cube(middle * 2.05), 8, color);
    part(it, from, bend, thick, middle);
    part(it, bend, to, middle, thin);
}

/// A stream of water out of a nozzle, up and over to where it falls.
pub(crate) fn jet(it: &mut Solid, from: Vec3, to: Vec3, high: f32, thick: f32) {
    let path: Vec<Vec3> = (0..7_u8)
        .map(|step| {
            let share = f32::from(step) / 6.0;
            from + (to - from) * share + Vec3::Y * (high * 4.0 * share * (1.0 - share))
        })
        .collect();
    it.pipe(&path, thick, 5, SPRAY);
}

/// The outline of an oval that reaches so far to the side and so far along.
pub(crate) fn oval(wide: f32, long: f32) -> Vec<(f32, f32)> {
    turns(18)
        .map(|(sin, cos, _)| (sin * wide, cos * long))
        .collect()
}
