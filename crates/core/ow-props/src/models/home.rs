//! What stands in the rooms of a home. Each stands on the floor at zero, with its back to a wall
//! and its front away from the hand.

use super::{IRON, STEEL, WHITE, at};
use crate::solid::{Color, Solid, shade};
use ow_math::{Quat, Vec3};

/// Dark polished wood.
const WALNUT: Color = [0.18, 0.09, 0.04, 1.0];
/// White bed linen.
const LINEN: Color = [0.8, 0.77, 0.7, 1.0];
/// Polished stone.
const STONE: Color = [0.11, 0.105, 0.1, 1.0];
/// A pane that is dark from outside.
const DARK: Color = [0.015, 0.015, 0.018, 1.0];
/// The covers of books.
const COVERS: [Color; 7] = [
    [0.27, 0.035, 0.03, 1.0],
    [0.025, 0.08, 0.17, 1.0],
    [0.04, 0.14, 0.085, 1.0],
    [0.6, 0.38, 0.065, 1.0],
    [0.72, 0.66, 0.55, 1.0],
    [0.19, 0.11, 0.055, 1.0],
    [0.05, 0.05, 0.06, 1.0],
];

/// A cushion: a ball flattened until it has corners.
fn cushion(it: &mut Solid, middle: Vec3, size: Vec3, color: Color) {
    let from = it.positions.len();
    it.ball(Vec3::ZERO, Vec3::ONE, 12, &|_| color);
    for (position, normal) in it.positions.iter_mut().zip(&mut it.normals).skip(from) {
        // Each way is drawn out toward the side of a box, as stuffing fills a cover.
        let square = |part: f32, power: f32| part.signum() * part.abs().powf(power);
        let way = Vec3::from_array(*position) * 2.0;
        let place = Vec3::new(
            square(way.x, 0.38),
            square(way.y, 0.62),
            square(way.z, 0.38),
        );
        *position = (middle + place.mul_elements(size) * 0.5).to_array();
        let out = Vec3::new(
            square(way.x, 1.8) / size.x,
            square(way.y, 1.3) / size.y,
            square(way.z, 1.8) / size.z,
        );
        *normal = out.normalize_or(Vec3::Y).to_array();
    }
}

pub(crate) fn bed(it: &mut Solid, color: Color) {
    // A headboard of three panels, a low foot, rails between them, and four legs.
    it.bevelled(at(0.0, 0.52, 0.975), at(1.5, 0.96, 0.05), 0.012, WALNUT);
    for x in [-0.49, 0.0, 0.49] {
        it.bevelled(
            at(x, 0.76, 0.95),
            at(0.44, 0.34, 0.02),
            0.008,
            shade(WALNUT, 1.35),
        );
    }
    it.bevelled(at(0.0, 0.3, -0.97), at(1.5, 0.3, 0.05), 0.012, WALNUT);
    for x in [-0.72, 0.72] {
        it.bevelled(at(x, 0.24, 0.0), at(0.05, 0.18, 1.92), 0.01, WALNUT);
        for z in [-0.95, 0.94] {
            it.bevelled(at(x, 0.09, z), at(0.07, 0.18, 0.07), 0.008, WALNUT);
        }
    }
    it.bevelled(at(0.0, 0.36, -0.01), at(1.4, 0.24, 1.88), 0.05, LINEN);
    // The blanket hangs over both sides and is turned back at the top.
    it.bevelled(at(0.0, 0.41, -0.29), at(1.46, 0.26, 1.32), 0.05, color);
    it.bevelled(
        at(0.0, 0.535, 0.3),
        at(1.45, 0.035, 0.24),
        0.014,
        shade(LINEN, 0.92),
    );
    for z in [-0.72, -0.5] {
        it.bevelled(
            at(0.0, 0.537, z),
            at(1.37, 0.012, 0.09),
            0.004,
            shade(color, 0.7),
        );
    }
    for x in [-0.35, 0.35] {
        it.placed(
            at(x, 0.555, 0.68),
            Quat::from_axis_angle(Vec3::X, -0.22),
            |it| {
                cushion(it, Vec3::ZERO, at(0.62, 0.15, 0.4), LINEN);
            },
        );
    }
}

pub(crate) fn wardrobe(it: &mut Solid, color: Color) {
    it.bevelled(
        at(0.0, 0.05, 0.03),
        at(1.5, 0.1, 0.48),
        0.006,
        shade(color, 0.5),
    );
    it.bevelled(
        at(0.0, 1.02, 0.03),
        at(1.54, 1.86, 0.52),
        0.01,
        shade(color, 0.75),
    );
    it.bevelled(
        at(0.0, 1.97, 0.0),
        at(1.6, 0.06, 0.6),
        0.014,
        shade(color, 0.85),
    );
    for side in [-1.0_f32, 1.0] {
        let x = 0.385 * side;
        it.bevelled(at(x, 1.02, -0.245), at(0.75, 1.8, 0.03), 0.006, color);
        // Two panels sunk in a frame in each door.
        for (y, high) in [(1.42, 0.86), (0.5, 0.62)] {
            it.bevelled(
                at(x, y, -0.262),
                at(0.56, high, 0.008),
                0.003,
                shade(color, 0.8),
            );
            it.bevelled(
                at(x, y, -0.266),
                at(0.48, high - 0.08, 0.012),
                0.005,
                shade(color, 1.12),
            );
        }
        let handle = [
            at(0.045 * side, 0.92, -0.258),
            at(0.045 * side, 0.93, -0.29),
            at(0.045 * side, 1.08, -0.29),
            at(0.045 * side, 1.09, -0.258),
        ];
        it.pipe(&handle, 0.007, 6, STEEL);
    }
}

pub(crate) fn kitchen(it: &mut Solid, color: Color) {
    it.bevelled(at(0.0, 0.05, 0.05), at(2.38, 0.1, 0.48), 0.004, IRON);
    for (x, y, wide, high) in [
        // Whole below the sink, and beside it up to the top.
        (0.0, 0.41, 2.4, 0.62),
        (0.735, 0.79, 0.93, 0.14),
        (-0.77, 0.79, 0.86, 0.14),
    ] {
        it.bevelled(
            at(x, y, 0.03),
            at(wide, high, 0.54),
            0.004,
            shade(color, 0.8),
        );
    }
    // The worktop, cut for the sink, and tiles up to the cupboards.
    let top = 0.88;
    it.bevelled(at(0.735, top, 0.0), at(0.93, 0.04, 0.6), 0.008, STONE);
    it.bevelled(at(-0.77, top, 0.0), at(0.86, 0.04, 0.6), 0.008, STONE);
    it.bevelled(at(-0.035, top, 0.25), at(0.63, 0.04, 0.1), 0.006, STONE);
    it.bevelled(at(-0.035, top, -0.25), at(0.63, 0.04, 0.1), 0.006, STONE);
    it.block(
        at(0.0, 1.17, 0.295),
        at(2.4, 0.55, 0.008),
        shade(WHITE, 0.85),
    );
    for row in 1..4_u8 {
        let y = 0.9 + 0.137 * f32::from(row);
        it.block(at(0.0, y, 0.2905), at(2.4, 0.005, 0.002), shade(WHITE, 0.5));
    }
    for column in 1..8_u8 {
        let x = -1.2 + 0.3 * f32::from(column);
        it.block(
            at(x, 1.17, 0.2905),
            at(0.005, 0.55, 0.002),
            shade(WHITE, 0.5),
        );
    }
    // Doors and drawers with bars for handles, but for the oven.
    let door = |it: &mut Solid, x: f32, (y, high): (f32, f32), z: f32| {
        it.bevelled(at(x, y, z), at(0.57, high, 0.022), 0.005, color);
        it.block(
            at(x, y, z - 0.011),
            at(0.45, (high - 0.1).max(0.05), 0.006),
            shade(color, 0.92),
        );
    };
    let bar = |it: &mut Solid, x: f32, y: f32, z: f32| {
        it.bar(at(x - 0.08, y, z), at(x + 0.08, y, z), 0.006, 6, STEEL);
        for end in [-0.065, 0.065] {
            it.bar(
                at(x + end, y, z),
                at(x + end, y, z + 0.022),
                0.004,
                5,
                STEEL,
            );
        }
    };
    for x in [-0.895, -0.3, 0.895] {
        door(it, x, (0.765, 0.15), -0.25);
        bar(it, x, 0.77, -0.285);
        door(it, x, (0.39, 0.56), -0.25);
        bar(it, x, 0.63, -0.285);
    }
    // The oven under the hob, with its window, its knobs and its rail.
    let x = 0.3;
    it.bevelled(at(x, 0.47, -0.25), at(0.57, 0.72, 0.026), 0.006, STEEL);
    it.bevelled(at(x, 0.42, -0.264), at(0.44, 0.32, 0.01), 0.004, DARK);
    it.bar(
        at(x - 0.22, 0.65, -0.29),
        at(x + 0.22, 0.65, -0.29),
        0.009,
        7,
        STEEL,
    );
    for end in [-0.2, 0.2] {
        it.bar(
            at(x + end, 0.65, -0.29),
            at(x + end, 0.65, -0.26),
            0.006,
            5,
            STEEL,
        );
    }
    for knob in 0..4_u8 {
        let x = x - 0.18 + 0.12 * f32::from(knob);
        it.turned(
            (at(x, 0.76, -0.262), -Vec3::Z),
            &[(0.0, 0.019), (0.018, 0.016)],
            8,
            IRON,
        );
    }
    it.bevelled(at(x, 0.905, 0.0), at(0.52, 0.012, 0.44), 0.004, DARK);
    for (dx, dz, radius) in [
        (-0.13, 0.1, 0.075),
        (0.13, 0.1, 0.09),
        (-0.13, -0.11, 0.09),
        (0.13, -0.11, 0.07),
    ] {
        let place = (at(x + dx, 0.911, dz), Vec3::Y);
        it.turned(place, &[(0.0, radius), (0.003, radius)], 14, IRON);
        it.turned(
            place,
            &[(0.0, radius * 0.6), (0.005, radius * 0.6)],
            12,
            shade(IRON, 2.2),
        );
    }
    // A pot on it.
    let pot = (at(x - 0.13, 0.915, 0.1), Vec3::Y);
    it.turned(
        pot,
        &[(0.0, 0.07), (0.1, 0.075), (0.108, 0.08), (0.125, 0.02)],
        14,
        STEEL,
    );
    it.turned(pot, &[(0.12, 0.013), (0.145, 0.016)], 7, IRON);
    // The sink, with its bowl let into the top, and a tap over it.
    let (x, deep) = (-0.035, 0.74);
    it.block(at(x, deep, 0.0), at(0.63, 0.01, 0.4), shade(STEEL, 0.8));
    for (place, size) in [
        (at(x - 0.31, 0.82, 0.0), at(0.012, 0.17, 0.4)),
        (at(x + 0.31, 0.82, 0.0), at(0.012, 0.17, 0.4)),
        (at(x, 0.82, 0.197), at(0.63, 0.17, 0.012)),
        (at(x, 0.82, -0.197), at(0.63, 0.17, 0.012)),
    ] {
        it.block(place, size, STEEL);
    }
    it.turned(
        (at(x, 0.745, 0.0), Vec3::Y),
        &[(0.0, 0.03), (0.003, 0.03)],
        9,
        IRON,
    );
    let tap = [
        at(x, 0.9, 0.245),
        at(x, 1.1, 0.245),
        at(x, 1.16, 0.22),
        at(x, 1.17, 0.16),
        at(x, 1.15, 0.1),
        at(x, 1.11, 0.09),
    ];
    it.pipe(&tap, 0.012, 7, shade(STEEL, 1.3));
    it.bar(
        at(x + 0.02, 0.93, 0.245),
        at(x + 0.09, 0.95, 0.24),
        0.007,
        6,
        shade(STEEL, 1.3),
    );
    // Cupboards over the top at both ends, and a hood over the hob.
    for (x, doors) in [(-0.605, 2_u8), (0.9, 1)] {
        let wide = 0.6 * f32::from(doors) - 0.01;
        it.bevelled(
            at(x, 1.775, 0.14),
            at(wide, 0.65, 0.31),
            0.004,
            shade(color, 0.8),
        );
        for number in 0..doors {
            let x = x + 0.595 * (f32::from(number) - 0.5 * f32::from(doors - 1));
            door(it, x, (1.775, 0.63), -0.02);
            bar(it, x, 1.52, -0.055);
        }
    }
    it.bevelled(at(0.3, 1.6, 0.06), at(0.58, 0.07, 0.46), 0.012, STEEL);
    it.bevelled(at(0.3, 1.86, 0.17), at(0.24, 0.47, 0.24), 0.008, STEEL);
}

pub(crate) fn dining_table(it: &mut Solid, color: Color) {
    let plank = 0.1586;
    for number in 0..5_u8 {
        let tone = shade(color, 0.92 + 0.07 * f32::from(number * 2 % 3));
        let z = (f32::from(number) - 2.0) * 0.16;
        it.bevelled(at(0.0, 0.733, z), at(1.4, 0.034, plank), 0.004, tone);
    }
    let under = shade(color, 0.8);
    for z in [-0.33, 0.33] {
        it.bevelled(at(0.0, 0.675, z), at(1.2, 0.08, 0.024), 0.004, under);
    }
    for x in [-0.61, 0.61] {
        it.bevelled(at(x, 0.675, 0.0), at(0.024, 0.08, 0.64), 0.004, under);
        for z in [-0.33, 0.33] {
            let leg = [
                (0.0, 0.019),
                (0.03, 0.026),
                (0.3, 0.03),
                (0.5, 0.034),
                (0.52, 0.027),
                (0.545, 0.036),
                (0.7, 0.036),
            ];
            it.turned((at(x, 0.0, z), Vec3::Y), &leg, 10, under);
        }
    }
    // A bowl of fruit, and two plates.
    let place = (at(0.0, 0.75, 0.0), Vec3::Y);
    let bowl = [
        (0.0, 0.055),
        (0.012, 0.055),
        (0.03, 0.095),
        (0.075, 0.135),
        (0.08, 0.13),
        (0.04, 0.09),
        (0.035, 0.0),
    ];
    for pair in bowl.windows(2) {
        if let [low, high] = pair {
            it.band(place, (*low, *high), 16, [0.09, 0.2, 0.3, 1.0]);
        }
    }
    let fruit: [(f32, f32, Color); 4] = [
        (-0.045, 0.03, [0.6, 0.05, 0.03, 1.0]),
        (0.045, 0.035, [0.75, 0.3, 0.02, 1.0]),
        (0.0, -0.05, [0.35, 0.5, 0.06, 1.0]),
        (0.03, -0.01, [0.65, 0.08, 0.04, 1.0]),
    ];
    for (number, (x, z, tint)) in fruit.into_iter().enumerate() {
        let y = if number == 3 { 0.87 } else { 0.82 };
        it.ball(at(x, y, z), at(0.076, 0.072, 0.076), 9, &|_| tint);
    }
    for x in [-0.45, 0.45] {
        let plate = [
            (0.0, 0.07),
            (0.006, 0.075),
            (0.018, 0.125),
            (0.021, 0.12),
            (0.01, 0.075),
        ];
        it.turned((at(x, 0.75, -0.18), Vec3::Y), &plate, 16, WHITE);
    }
}

pub(crate) fn couch(it: &mut Solid, color: Color) {
    let seat = shade(color, 1.35);
    for x in [-0.88, 0.88] {
        for z in [-0.36, 0.36] {
            let leg = [(0.0, 0.017), (0.1, 0.026)];
            it.turned((at(x, 0.0, z), Vec3::Y), &leg, 8, WALNUT);
        }
        // Arms with round tops.
        it.bevelled(at(x, 0.33, 0.0), at(0.14, 0.48, 0.83), 0.03, color);
        let along = (at(x, 0.545, -0.42), Vec3::Z);
        it.turned(
            along,
            &[(0.0, 0.06), (0.012, 0.075), (0.8, 0.075)],
            14,
            color,
        );
    }
    it.bevelled(at(0.0, 0.2, 0.0), at(1.66, 0.2, 0.82), 0.02, color);
    it.placed(
        at(0.0, 0.5, 0.33),
        Quat::from_axis_angle(Vec3::X, 0.1),
        |it| {
            it.bevelled(Vec3::ZERO, at(1.68, 0.62, 0.15), 0.05, color);
        },
    );
    for x in [-0.405, 0.405] {
        cushion(it, at(x, 0.365, -0.085), at(0.81, 0.19, 0.7), seat);
        it.placed(
            at(x, 0.6, 0.19),
            Quat::from_axis_angle(Vec3::X, 0.18),
            |it| {
                cushion(it, Vec3::ZERO, at(0.79, 0.42, 0.18), seat);
            },
        );
    }
    it.placed(
        at(-0.62, 0.57, 0.02),
        Quat::from_axis_angle(Vec3::Y, 0.35) * Quat::from_axis_angle(Vec3::X, 0.3),
        |it| cushion(it, Vec3::ZERO, at(0.38, 0.36, 0.13), [0.55, 0.2, 0.05, 1.0]),
    );
}

pub(crate) fn bookcase(it: &mut Solid, color: Color) {
    let (wide, high) = (1.0, 1.8);
    it.block(
        at(0.0, high * 0.5, 0.14),
        at(wide - 0.02, high - 0.02, 0.012),
        shade(color, 0.6),
    );
    for x in [-0.485, 0.485] {
        it.bevelled(at(x, high * 0.5, 0.0), at(0.03, high, 0.3), 0.004, color);
    }
    let shelves = [0.07, 0.495, 0.925, 1.355, 1.785];
    for y in shelves {
        it.bevelled(at(0.0, y, 0.002), at(0.94, 0.03, 0.27), 0.004, color);
    }
    it.block(
        at(0.0, 0.028, -0.12),
        at(0.94, 0.056, 0.02),
        shade(color, 0.7),
    );
    // Books of all sizes side by side, one here and there leaning on the rest.
    let mut number = 0_u32;
    for (shelf, y) in shelves.into_iter().take(4).enumerate() {
        let mut x = -0.455_f32;
        let stop = [0.2, 0.44, 0.05, 0.42].get(shelf).copied().unwrap_or(0.4);
        while x < stop {
            number += 1;
            let mix = |salt: u32, count: u32| (number * salt + number * number * 7) % count;
            let thick = 0.026 + 0.005 * mix(5, 6) as f32;
            let tall = 0.2 + 0.018 * mix(11, 7) as f32;
            let deep = 0.15 + 0.012 * mix(3, 5) as f32;
            let tint = COVERS.get(mix(13, 7) as usize).copied().unwrap_or(WHITE);
            let place = at(x + thick * 0.5, y + 0.016 + tall * 0.5, 0.12 - deep * 0.5);
            it.block(place, at(thick - 0.002, tall, deep), tint);
            if number.is_multiple_of(2) {
                it.block(
                    place + at(0.0, tall * 0.28, -deep * 0.5),
                    at(thick * 0.7, 0.02, 0.002),
                    shade(WHITE, 0.8),
                );
            }
            x += thick;
        }
    }
    // A vase where the books end on one shelf, and a box on another.
    let vase = [
        (0.0, 0.04),
        (0.05, 0.065),
        (0.13, 0.05),
        (0.18, 0.026),
        (0.2, 0.034),
    ];
    it.turned(
        (at(0.32, 0.086, 0.0), Vec3::Y),
        &vase,
        14,
        [0.08, 0.25, 0.27, 1.0],
    );
    it.bevelled(
        at(0.28, 1.02, 0.0),
        at(0.3, 0.16, 0.22),
        0.008,
        [0.45, 0.33, 0.2, 1.0],
    );
}
