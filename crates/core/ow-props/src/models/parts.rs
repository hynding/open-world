//! Parts that signs, plants and the outsides of houses are put together from.

use super::bits::{
    DARK, at_each, corners, cube, drum, each, leaf, orb, rod, slab, stone_as, turned, turns,
    two_sided,
};
use super::fits::{boxes, hoops, rods};
use super::{IRON, RUBBER, STEEL, WHITE, WOOD, at};
use crate::solid::{Color, Solid, shade};
use ow_math::Vec3;
use std::f32::consts::TAU;

/// The glass of a lamp that is not lit.
pub(crate) const LAMP: Color = [0.9, 0.88, 0.78, 1.0];
/// Pipes of copper.
pub(crate) const COPPER: Color = [0.55, 0.22, 0.09, 1.0];
/// Boxes of brown cardboard.
pub(crate) const CARTON: Color = [0.44, 0.27, 0.13, 1.0];
/// Paint between green and blue.
pub(crate) const TEAL: Color = [0.03, 0.32, 0.34, 1.0];
/// Bark of a brown tree.
pub(crate) const BARK: Color = [0.13, 0.08, 0.045, 1.0];
/// Red brick.
pub(crate) const BRICK: Color = [0.36, 0.12, 0.07, 1.0];
/// The yellow of signs that warn.
pub(crate) const WARNING: Color = [0.85, 0.5, 0.01, 1.0];
/// A pink flower.
pub(crate) const PINK: Color = [0.75, 0.16, 0.34, 1.0];
/// A violet flower.
pub(crate) const VIOLET: Color = [0.24, 0.1, 0.45, 1.0];
/// Leaves with some grey in them, as those of plants that stand drought.
pub(crate) const SAGE: Color = [0.2, 0.27, 0.17, 1.0];

/// The lines a letter or a digit is written with, on a grid two wide and four high: places one
/// after the other, and a space where the pen is lifted.
fn pen(letter: char) -> &'static str {
    match letter {
        'A' => "0003142320 0222",
        'B' => "000414231202 12211000",
        'C' => "231403011021",
        'D' => "00041423211000",
        'E' => "24040020 0212",
        'F' => "240400 0212",
        'G' => "2314030110212212",
        'H' => "0004 2024 0222",
        'I' | 'l' => "1014",
        'J' => "24211001",
        'K' => "0004 240220",
        'L' => "040020",
        'M' => "0004122420",
        'N' => "00042024",
        'O' | '0' => "01031423211001",
        'P' => "000414231202",
        'Q' => "01031423211001 1120",
        'R' => "000414231202 1220",
        'S' => "23140312211001",
        'T' => "0424 1410",
        'U' => "0401102124",
        'V' => "041024",
        'W' => "0400122024",
        'X' => "0024 0420",
        'Y' => "041224 1210",
        'Z' => "04240020",
        '1' => "031410",
        '2' => "0314230020",
        '3' => "03142312211001",
        '4' => "20240121",
        '5' => "24040212211000",
        '6' => "2314030110211202",
        '7' => "042410",
        '8' => "120314231201102112",
        '9' => "0110212314031222",
        '-' => "0222",
        _ => "",
    }
}

/// Lines drawn on a side that faces forward, through places to the reader's right and up.
pub(crate) fn drawn(it: &mut Solid, middle: Vec3, path: &[(f32, f32)], wide: f32, color: Color) {
    for pair in path.windows(2) {
        let &[a, b] = pair else { continue };
        let (along, up) = (b.0 - a.0, b.1 - a.1);
        let long = along.hypot(up).max(1e-6);
        let (along, up) = (along / long * wide * 0.5, up / long * wide * 0.5);
        // Whoever reads it looks the other way, so their right is the other side.
        let corner = |from: (f32, f32), on: f32, aside: f32| {
            middle
                + at(
                    -(from.0 + along * on - up * aside),
                    from.1 + up * on + along * aside,
                    0.0,
                )
        };
        let corners = [
            corner(a, -1.0, 1.0),
            corner(a, -1.0, -1.0),
            corner(b, 1.0, -1.0),
            corner(b, 1.0, 1.0),
        ];
        it.face_from(middle + Vec3::Z, &corners, color);
    }
}

/// Writes a word on a side that faces forward, its letters `high` metres high.
pub(crate) fn words(it: &mut Solid, middle: Vec3, high: f32, word: &str, color: Color) {
    let (unit, step) = (high * 0.25, high * 0.74);
    let count = word.chars().count() as f32;
    for (number, letter) in word.chars().enumerate() {
        let x = step * (number as f32 - (count - 1.0) * 0.5);
        for line in pen(letter).split(' ') {
            let digits: Vec<f32> = line
                .chars()
                .filter_map(|digit| digit.to_digit(10))
                .map(|digit| digit as f32)
                .collect();
            let path: Vec<(f32, f32)> = digits
                .as_chunks::<2>()
                .0
                .iter()
                .map(|[right, up]| (x + (right - 1.0) * unit, (up - 2.0) * unit))
                .collect();
            drawn(it, middle, &path, high * 0.15, color);
        }
    }
}

/// An arrow drawn on a side that faces forward, along a path to its tip.
pub(crate) fn arrow(it: &mut Solid, middle: Vec3, path: &[(f32, f32)], wide: f32, color: Color) {
    drawn(it, middle, path, wide, color);
    let [.., from, tip] = path else { return };
    let (x, y) = (tip.0 - from.0, tip.1 - from.1);
    let long = x.hypot(y).max(1e-6);
    let (x, y) = (x / long * wide, y / long * wide);
    let corner = |on: f32, aside: f32| {
        middle
            + at(
                -(tip.0 + x * on - y * aside),
                tip.1 + y * on + x * aside,
                -0.0005,
            )
    };
    let head = [corner(2.2, 0.0), corner(0.0, 1.5), corner(0.0, -1.5)];
    it.face_from(middle + Vec3::Z, &head, color);
}

/// An outline with so many corners, the first `turn` of a whole turn on from straight up.
pub(crate) fn polygon(corners: u8, radius: f32, turn: f32) -> Vec<(f32, f32)> {
    (0..corners)
        .map(|step| {
            let (sin, cos) = ((f32::from(step) / f32::from(corners) + turn) * TAU).sin_cos();
            (sin * radius, cos * radius)
        })
        .collect()
}

/// An oblong with its corners cut.
pub(crate) fn oblong(wide: f32, high: f32) -> Vec<(f32, f32)> {
    let (x, y) = (wide * 0.5, high * 0.5);
    let cut = wide.min(high) * 0.08;
    vec![
        (-x + cut, -y),
        (x - cut, -y),
        (x, -y + cut),
        (x, y - cut),
        (x - cut, y),
        (-x + cut, y),
        (-x, y - cut),
        (-x, -y + cut),
    ]
}

/// A sheet of metal that faces forward with an edge of another colour, its front at the middle.
pub(crate) fn plate(
    it: &mut Solid,
    middle: Vec3,
    outline: &[(f32, f32)],
    (color, edge): (Color, Color),
) {
    let back = at(0.0, 0.0, 0.006);
    it.plate(middle + back, outline, 0.006, (edge, STEEL));
    let inner: Vec<(f32, f32)> = outline.iter().map(|(x, y)| (x * 0.92, y * 0.92)).collect();
    it.plate(middle + at(0.0, 0.0, 0.002), &inner, 0.004, (color, color));
}

/// The post of a road sign, its front at zero, and its foot.
pub(crate) fn sign_post(it: &mut Solid, high: f32) {
    drum(it, at(0.0, 0.0, 0.035), (0.09, 0.03), IRON);
    slab(it, at(0.0, high * 0.5, 0.035), at(0.055, high, 0.04), STEEL);
}

/// A road sign on its post: the outline of its sheet, how high its middle is, and its colours.
pub(crate) fn road_sign(it: &mut Solid, outline: &[(f32, f32)], high: f32, colors: (Color, Color)) {
    let reach = outline.iter().map(|place| place.1).fold(0.0, f32::max);
    sign_post(it, high + reach * 0.9);
    plate(it, at(0.0, high, 0.0), outline, colors);
}

/// A sign on a tip that warns of what is ahead.
pub(crate) fn warning(it: &mut Solid, color: Color) {
    road_sign(it, &polygon(4, 0.53, 0.0), 2.35, (color, super::bits::DARK));
}

/// Somebody who walks, drawn on a side that faces forward: `high` metres from foot to head.
pub(crate) fn walker(it: &mut Solid, middle: Vec3, high: f32, color: Color) {
    let line = |it: &mut Solid, path: &[(f32, f32)], wide: f32| {
        let path: Vec<(f32, f32)> = path.iter().map(|(x, y)| (x * high, y * high)).collect();
        drawn(it, middle, &path, wide * high, color);
    };
    line(it, &[(0.02, 0.2), (0.0, -0.05)], 0.14);
    line(it, &[(0.0, -0.05), (0.1, -0.25), (0.09, -0.46)], 0.075);
    line(it, &[(0.0, -0.05), (-0.05, -0.26), (-0.17, -0.45)], 0.075);
    line(it, &[(0.02, 0.2), (0.14, 0.05), (0.22, 0.08)], 0.055);
    line(it, &[(0.02, 0.2), (-0.1, 0.08), (-0.11, -0.05)], 0.055);
    line(it, &[(0.035, 0.37), (0.035, 0.4)], 0.13);
}

/// A bushy crown of leaves: a dark heart with lumps over it, some of them lighter.
pub(crate) fn crown(it: &mut Solid, middle: Vec3, size: Vec3, lumps: u8, color: Color) {
    stone_as(it, middle, size * 0.86, (3, 10, 0.2), shade(color, 0.7));
    for (way, number) in at_each(lumps) {
        let place = middle + way.mul_elements(size * 0.31);
        let light = 0.85 + 0.12 * f32::from(number * 5 % 4);
        stone_as(
            it,
            place,
            size * (0.42 + 0.04 * f32::from(number % 3)),
            (number, 8, 0.24),
            shade(color, light),
        );
    }
}

/// Small round flowers or fruit over the outside of a crown.
pub(crate) fn dotted(
    it: &mut Solid,
    middle: Vec3,
    size: Vec3,
    count: u8,
    (wide, color): (f32, Color),
) {
    for (way, number) in at_each(count) {
        let light = 0.85 + 0.1 * f32::from(number % 3);
        let place = middle + way.mul_elements(size * 0.5);
        orb(
            it,
            place,
            at(wide, wide * 0.8, wide),
            6,
            shade(color, light),
        );
    }
}

/// Loose leaves that stand out all over a crown.
pub(crate) fn leafy(
    it: &mut Solid,
    middle: Vec3,
    size: Vec3,
    count: u8,
    (long, color): (f32, Color),
) {
    for (way, number) in at_each(count) {
        let from = middle + way.mul_elements(size * 0.42);
        let droop = way - Vec3::Y * (0.2 + 0.1 * f32::from(number % 4));
        let to = from + droop.normalize_or(Vec3::X) * long;
        leaf(
            it,
            from,
            to,
            long * 0.45,
            shade(color, 0.85 + 0.12 * f32::from(number % 4)),
        );
    }
}

/// A trunk that parts into so many boughs at `fork`, which reach `out` and up to `high`.
pub(crate) fn boughs(
    it: &mut Solid,
    (fork, high, out): (f32, f32, f32),
    count: u8,
    thick: f32,
    color: Color,
) {
    it.turned(
        (Vec3::ZERO, Vec3::Y),
        &[
            (0.0, thick * 1.5),
            (fork * 0.15, thick),
            (fork, thick * 0.8),
        ],
        9,
        color,
    );
    for (sin, cos, number) in turns(count) {
        let up = high * (0.9 + 0.1 * f32::from(number % 2));
        let heart = at(0.0, fork - thick, 0.0);
        let bend = at(
            sin * out * 0.45,
            fork + (up - fork) * 0.45,
            cos * out * 0.45,
        );
        it.pipe(
            &[heart, bend, at(sin * out, up, cos * out)],
            thick * 0.5,
            6,
            color,
        );
    }
}

/// Bricks or stones in rows, one wall of them that faces forward and back: how wide, high and
/// deep it is.
pub(crate) fn masonry(
    it: &mut Solid,
    foot: Vec3,
    (wide, high, deep): (f32, f32, f32),
    (columns, rows): (u8, u8),
    color: Color,
) {
    let (long, tall) = (wide / f32::from(columns), high / f32::from(rows));
    it.block(
        foot + Vec3::Y * (high * 0.5),
        at(wide - 0.02, high, deep - 0.03),
        shade(color, 0.55),
    );
    for row in 0..rows {
        let shift = if row % 2 == 0 { 0.0 } else { 0.5 };
        let count = columns + row % 2;
        for column in 0..count {
            let from = ((f32::from(column) - shift) * long).max(0.0);
            let to = ((f32::from(column) + 1.0 - shift) * long).min(wide);
            let middle = at(
                (from + to) * 0.5 - wide * 0.5,
                (f32::from(row) + 0.5) * tall,
                0.0,
            );
            let light = 0.85 + 0.09 * f32::from((column * 3 + row * 5) % 4);
            it.block(
                foot + middle,
                at(to - from - 0.012, tall - 0.012, deep),
                shade(color, light),
            );
        }
    }
}

/// A frame of four bars that faces forward.
pub(crate) fn frame(
    it: &mut Solid,
    middle: Vec3,
    (wide, high): (f32, f32),
    (thick, deep): (f32, f32),
    color: Color,
) {
    for side in [-0.5_f32, 0.5] {
        let up = at(0.0, side * (high - thick), 0.0);
        slab(it, middle + up, at(wide, thick, deep), color);
        let aside = at(side * (wide - thick), 0.0, 0.0);
        slab(
            it,
            middle + aside,
            at(thick, high - thick * 2.0, deep),
            color,
        );
    }
}

/// Bars side by side between two heights, so many over so wide.
pub(crate) fn bars(
    it: &mut Solid,
    middle: Vec3,
    (wide, high): (f32, f32),
    count: u8,
    radius: f32,
    color: Color,
) {
    for (x, _, _) in each(count, 1) {
        let foot = middle + at(x * wide / f32::from(count), -high * 0.5, 0.0);
        rod(it, foot, foot + Vec3::Y * high, radius, color);
    }
}

/// A frame that lies flat, its middle `y` high.
pub(crate) fn frame_flat(
    it: &mut Solid,
    y: f32,
    (wide, long): (f32, f32),
    thick: f32,
    color: Color,
) {
    for side in [-0.5_f32, 0.5] {
        let ahead = at(0.0, y, side * (long - thick));
        slab(it, ahead, at(wide, 0.04, thick), color);
        let aside = at(side * (wide - thick), y, 0.0);
        slab(it, aside, at(thick, 0.04, long - thick * 2.0), color);
    }
}

/// The dark blue of solar panels.
pub(crate) const PANEL_BLUE: Color = [0.012, 0.025, 0.075, 1.0];

/// A petal of an open flower that looks the way `out`, from its heart along `along`.
pub(crate) fn petal_out(
    it: &mut Solid,
    from: Vec3,
    along: Vec3,
    out: Vec3,
    wide: f32,
    color: Color,
) {
    let aside = along.cross(out).normalize_or(Vec3::X) * (wide * 0.5);
    let middle = from + along * 0.65;
    two_sided(
        it,
        &[from, middle - aside, from + along, middle + aside],
        color,
    );
}

/// A hedge cut square: a dark block with tufts of leaves all over it.
pub(crate) fn leafy_block(it: &mut Solid, middle: Vec3, size: Vec3, color: Color) {
    it.bevelled(middle, size * 0.94, 0.04, shade(color, 0.6));
    let area = (size.x * size.y + size.x * size.z * 0.5 + size.y * size.z) * 2.0;
    let step = (area / 105.0).sqrt().max(0.15);
    let count = |long: f32| ((long / step).round() as u8).max(1);
    let (columns, rows, deep) = (count(size.x), count(size.y), count(size.z));
    let mut tuft = |place: Vec3, number: u8| {
        let light = 0.8 + 0.13 * f32::from(number.wrapping_mul(7) % 4);
        let sway = (f32::from(number) * 2.3).sin() * 0.02;
        stone_as(
            it,
            middle + place + at(sway, -sway, sway),
            Vec3::ONE * (step * 1.75),
            (number, 4, 0.3),
            shade(color, light),
        );
    };
    let inner = size * 0.5 - Vec3::ONE * (step * 0.5);
    let cell = |long: f32, count: u8| long / f32::from(count);
    for (x, y, number) in each(columns, rows) {
        for z in [-inner.z, inner.z] {
            tuft(
                at(x * cell(size.x, columns), y * cell(size.y, rows), z),
                number,
            );
        }
    }
    for (x, z, number) in each(columns, deep) {
        tuft(
            at(x * cell(size.x, columns), inner.y, z * cell(size.z, deep)),
            number,
        );
    }
    for (z, y, number) in each(deep, rows) {
        for x in [-inner.x, inner.x] {
            tuft(
                at(x, y * cell(size.y, rows), z * cell(size.z, deep)),
                number,
            );
        }
    }
}

/// Two shares from 0 to 1 that look drawn at random, the same for the same number.
pub(crate) fn strewn(number: u8) -> (f32, f32) {
    let drawn = |by: f32| ((f32::from(number) + 1.0) * by).sin().abs() * 437.58;
    (drawn(12.989).fract(), drawn(78.233).fract())
}

/// A flat disc on the front of a thing, such as a lamp of a scoreboard.
pub(crate) fn drum_out(it: &mut Solid, middle: Vec3, radius: f32, color: Color) {
    it.turned(
        (middle, -Vec3::Z),
        &[(0.0, radius), (0.012, radius)],
        10,
        color,
    );
}

/// An open crate of thin boards, `wide` metres each way, round its middle.
pub(crate) fn crate_box(it: &mut Solid, middle: Vec3, wide: f32) {
    let half = wide * 0.5;
    it.block(middle - Vec3::Y * 0.07, at(wide, 0.02, wide), WOOD);
    for side in [-1.0_f32, 1.0] {
        for up in [-0.03, 0.06] {
            let board = at(wide, 0.07, 0.016);
            slab(it, middle + at(0.0, up, side * half), board, WOOD);
            let board = at(0.016, 0.07, wide);
            slab(it, middle + at(side * half, up, 0.0), board, WOOD);
        }
    }
    let dark = [0.05, 0.035, 0.02, 1.0];
    it.block(middle, at(wide - 0.03, 0.12, wide - 0.03), dark);
}

/// A crate heaped with round fruit.
pub(crate) fn crate_of(it: &mut Solid, middle: Vec3, wide: f32, seed: u8, color: Color) {
    crate_box(it, middle, wide);
    for (x, z, number) in each(4, 3) {
        let lift = if (number + seed).is_multiple_of(3) {
            0.03
        } else {
            0.0
        };
        let place = middle + at(x * wide * 0.23, 0.1 + lift, z * wide * 0.29);
        let tone = shade(color, 0.85 + 0.1 * f32::from((number * 5 + seed) % 4));
        orb(it, place, cube(wide * 0.25), 5, tone);
    }
}

/// A table with a cloth that hangs to the ground, `(wide, high, deep)` metres.
pub(crate) fn cloth_table(it: &mut Solid, (wide, high, deep): (f32, f32, f32), color: Color) {
    let middle = at(0.0, high * 0.5, 0.0);
    it.bevelled(middle, at(wide, high, deep), 0.02, color);
    let folds = (wide / 0.17) as u8;
    for (x, _, number) in each(folds, 1) {
        if number % 2 == 0 {
            let place = at(x * 0.17, high * 0.25, -deep * 0.5);
            it.block(place, at(0.05, high * 0.5, 0.014), shade(color, 0.8));
        }
    }
}

/// A market stall: a table with a slanted front under a striped roof.
pub(crate) fn awning_stall(it: &mut Solid, color: Color) {
    for (x, z) in corners(1.2, 0.55) {
        slab(it, at(x, 1.05, z), at(0.07, 2.1, 0.07), WOOD);
    }
    slab(it, at(0.0, 0.62, 0.0), at(2.4, 0.06, 1.0), WOOD);
    slab(it, at(0.0, 0.42, -0.5), at(2.4, 0.36, 0.04), color);
    for (x, _, number) in each(10, 1) {
        let tone = if number % 2 == 0 { color } else { WHITE };
        let (from, to) = ((x - 0.5) * 0.27, (x + 0.5) * 0.27);
        let roof = [
            at(from, 2.45, 0.65),
            at(to, 2.45, 0.65),
            at(to, 2.05, -0.85),
            at(from, 2.05, -0.85),
        ];
        two_sided(it, &roof, tone);
        let edge = [
            at(from, 2.05, -0.85),
            at(to, 2.05, -0.85),
            at(to, 1.9, -0.85),
            at((from + to) * 0.5, 1.86, -0.85),
            at(from, 1.9, -0.85),
        ];
        two_sided(it, &edge, tone);
    }
}

/// A flat star with five points that looks to the front.
pub(crate) fn star(it: &mut Solid, middle: Vec3, radius: f32, color: Color) {
    let place = |step: u8| {
        let (sin, cos) = (f32::from(step) / 10.0 * TAU).sin_cos();
        let out = if step.is_multiple_of(2) {
            radius
        } else {
            radius * 0.42
        };
        middle + at(sin * out, cos * out, 0.0)
    };
    for tip in [0, 2, 4, 6, 8] {
        let kite = [middle, place(tip + 9), place(tip), place(tip + 1)];
        it.face_from(middle + Vec3::Z, &kite, color);
    }
}

/// A bicycle that rolls forward, its wheels on the ground about a place, turned about the way
/// up by so many radians.
pub(crate) fn bicycle(it: &mut Solid, foot: Vec3, turn: f32, color: Color) {
    turned(it, foot, (Vec3::Y, turn), |it| {
        hoops(
            it,
            Vec3::X,
            (0.33, 0.02),
            RUBBER,
            &[[0.0, 0.34, -0.52], [0.0, 0.34, 0.52]],
        );
        for (z, seed) in [(-0.52_f32, 0_u8), (0.52, 1)] {
            for (sin, cos, _) in turns(8 + seed % 2) {
                let rim = at(0.0, 0.34 + cos * 0.32, z + sin * 0.32);
                it.bar(at(0.0, 0.34, z), rim, 0.003, 3, STEEL);
            }
        }
        rods(
            it,
            0.018,
            color,
            &[
                [0.0, 0.34, 0.52, 0.0, 0.3, 0.08],
                [0.0, 0.34, 0.52, 0.0, 0.78, 0.2],
                [0.0, 0.3, 0.08, 0.0, 0.92, 0.24],
                [0.0, 0.3, 0.08, 0.0, 0.74, -0.33],
                [0.0, 0.84, 0.21, 0.0, 0.84, -0.3],
                [0.0, 0.34, -0.52, 0.0, 0.96, -0.28],
            ],
        );
        rods(
            it,
            0.013,
            DARK,
            &[
                [-0.26, 1.0, -0.33, 0.26, 1.0, -0.33],
                [0.0, 0.94, -0.28, 0.0, 1.0, -0.33],
                [0.04, 0.3, 0.08, 0.08, 0.16, 0.0],
                [-0.04, 0.3, 0.08, -0.08, 0.44, 0.16],
            ],
        );
        boxes(it, DARK, &[[0.0, 0.93, 0.26, 0.13, 0.05, 0.26]]);
        hoops(it, Vec3::X, (0.085, 0.01), STEEL, &[[0.04, 0.3, 0.08]]);
    });
}

/// A canoe, pointed at both ends, its keel at the ground: 4.3 m long and 0.84 m wide.
pub(crate) fn canoe(it: &mut Solid, color: Color) {
    // How far along, half how wide, and how high its keel and its edge are, in metres.
    const RIBS: [(f32, f32, f32, f32); 6] = [
        (0.0, 0.42, 0.0, 0.33),
        (0.6, 0.4, 0.0, 0.335),
        (1.2, 0.31, 0.01, 0.36),
        (1.7, 0.17, 0.03, 0.42),
        (2.0, 0.06, 0.09, 0.49),
        (2.15, 0.008, 0.22, 0.52),
    ];
    let section = |(along, half, keel, edge): (f32, f32, f32, f32), end: f32| {
        let bilge = keel + (edge - keel) * 0.22;
        [
            at(-half, edge, along * end),
            at(-half * 0.9, bilge, along * end),
            at(0.0, keel, along * end),
            at(half * 0.9, bilge, along * end),
            at(half, edge, along * end),
        ]
    };
    for end in [-1.0_f32, 1.0] {
        for pair in RIBS.windows(2) {
            let [near, far] = pair else { continue };
            let (one, other) = (section(*near, end), section(*far, end));
            let heart = (one[0] + one[4] + other[0] + other[4]) * 0.25;
            for step in 0..4 {
                let quad = [one[step], one[step + 1], other[step + 1], other[step]];
                let middle = (quad[0] + quad[1] + quad[2] + quad[3]) * 0.25;
                it.face_from(heart, &quad, color);
                it.face_from(middle * 2.0 - heart, &quad, shade(color, 0.6));
            }
        }
        for side in [0, 4] {
            it.pipe(&RIBS.map(|rib| section(rib, end)[side]), 0.014, 5, WOOD);
        }
        rod(it, at(-0.34, 0.33, end), at(0.34, 0.33, end), 0.015, WOOD);
    }
}
