//! Signs that show the way.

use super::bits::{
    BLUE, CONCRETE, CREAM, LEAF, SAND, YELLOW, cube, drum, each, gay, orb, ring, rod, settle, slab,
    turned,
};
use super::parts::{BARK, arrow, crown, drawn, masonry, oblong, plate, road_sign, words};
use super::{IRON, STEEL, WHITE, at};
use crate::solid::{Color, Solid};
use ow_math::Vec3;
use std::f32::consts::{FRAC_PI_2, PI};

/// Two street name signs.
pub(crate) fn street_name_sign(it: &mut Solid, color: Color) {
    drum(it, Vec3::ZERO, (0.09, 0.03), IRON);
    rod(it, Vec3::ZERO, at(0.0, 2.95, 0.0), 0.03, STEEL);
    for (turn, high, word) in [(0.0, 2.68, "OCEAN"), (FRAC_PI_2, 2.9, "MAIN")] {
        for back in [0.0, PI] {
            turned(it, at(0.0, high, 0.0), (Vec3::Y, turn + back), |it| {
                it.plate(
                    at(0.0, 0.0, -0.006),
                    &oblong(0.86, 0.2),
                    0.012,
                    (color, WHITE),
                );
                words(it, at(0.06, 0.0, -0.014), 0.12, word, WHITE);
                words(it, at(-0.33, 0.03, -0.014), 0.055, "ST", WHITE);
            });
        }
    }
    orb(it, at(0.0, 3.02, 0.0), cube(0.07), 8, STEEL);
}

/// A parking sign.
pub(crate) fn parking_place_sign(it: &mut Solid, color: Color) {
    road_sign(it, &oblong(0.61, 0.61), 2.35, (color, WHITE));
    words(it, at(0.0, 2.35, -0.002), 0.4, "P", WHITE);
    plate(it, at(0.0, 1.93, 0.0), &oblong(0.61, 0.17), (WHITE, color));
    arrow(
        it,
        at(0.0, 1.93, -0.002),
        &[(-0.17, 0.0), (0.1, 0.0)],
        0.045,
        color,
    );
}

/// A hospital sign.
pub(crate) fn hospital_sign(it: &mut Solid, color: Color) {
    road_sign(it, &oblong(0.61, 0.61), 2.35, (color, WHITE));
    words(it, at(0.0, 2.35, -0.002), 0.4, "H", WHITE);
    plate(it, at(0.0, 1.9, 0.0), &oblong(0.5, 0.24), (color, WHITE));
    arrow(
        it,
        at(0.0, 1.9, -0.002),
        &[(0.0, -0.08), (0.0, 0.02)],
        0.05,
        WHITE,
    );
}

/// A highway number sign.
pub(crate) fn highway_shield(it: &mut Solid, color: Color) {
    let spade = [
        (-0.28, -0.24),
        (-0.1, -0.31),
        (0.1, -0.31),
        (0.28, -0.24),
        (0.31, -0.06),
        (0.24, 0.12),
        (0.1, 0.24),
        (0.0, 0.36),
        (-0.1, 0.24),
        (-0.24, 0.12),
        (-0.31, -0.06),
    ];
    road_sign(it, &spade, 2.4, (color, WHITE));
    words(it, at(0.0, 2.3, -0.002), 0.27, "1", WHITE);
    words(it, at(0.0, 2.55, -0.002), 0.055, "COAST", WHITE);
    plate(it, at(0.0, 2.88, 0.0), &oblong(0.5, 0.2), (color, WHITE));
    words(it, at(0.0, 2.88, -0.002), 0.11, "NORTH", WHITE);
    plate(it, at(0.0, 1.93, 0.0), &oblong(0.4, 0.28), (color, WHITE));
    arrow(
        it,
        at(0.0, 1.93, -0.002),
        &[(0.08, -0.09), (0.08, 0.02), (-0.04, 0.02)],
        0.04,
        WHITE,
    );
}

/// A bike route sign.
pub(crate) fn bike_route_sign(it: &mut Solid, color: Color) {
    road_sign(it, &oblong(0.61, 0.46), 2.3, (color, WHITE));
    let middle = at(0.0, 2.34, 0.0);
    for x in [-0.12, 0.12] {
        ring(
            it,
            middle + at(x, -0.02, -0.004),
            Vec3::Z,
            0.07,
            0.008,
            WHITE,
        );
    }
    let lines = middle + at(0.0, 0.0, -0.008);
    drawn(
        it,
        lines,
        &[
            (-0.12, -0.02),
            (-0.05, 0.07),
            (0.07, 0.07),
            (0.0, -0.02),
            (-0.12, -0.02),
        ],
        0.014,
        WHITE,
    );
    drawn(it, lines, &[(-0.0, -0.02), (-0.06, 0.1)], 0.014, WHITE);
    drawn(
        it,
        lines,
        &[(0.12, -0.02), (0.07, 0.11), (0.11, 0.12)],
        0.014,
        WHITE,
    );
    drawn(it, lines, &[(-0.1, 0.1), (-0.03, 0.1)], 0.018, WHITE);
    words(it, at(0.0, 2.17, -0.002), 0.07, "BIKE ROUTE", WHITE);
}

/// A carved sign to the beach.
pub(crate) fn beach_way_sign(it: &mut Solid, color: Color) {
    for x in [-0.62, 0.62] {
        slab(it, at(x, 0.9, 0.03), at(0.11, 1.8, 0.11), BARK);
        orb(it, at(x, 1.83, 0.03), cube(0.12), 8, BARK);
    }
    it.bevelled(at(0.0, 1.25, 0.0), at(1.4, 0.72, 0.07), 0.02, color);
    words(it, at(0.0, 1.38, -0.037), 0.17, "BEACH", CREAM);
    words(it, at(0.0, 1.16, -0.037), 0.09, "ACCESS", CREAM);
    for row in 0..2_u8 {
        let y = 1.02 - f32::from(row) * 0.05;
        let path: Vec<(f32, f32)> = (0..13_u8)
            .map(|step| {
                (
                    f32::from(step) * 0.09 - 0.54,
                    if step % 2 == 0 { 0.0 } else { 0.03 },
                )
            })
            .collect();
        drawn(it, at(0.0, y, -0.037), &path, 0.015, CREAM);
    }
}

/// A stone sign at the edge of town.
pub(crate) fn welcome_to_town(it: &mut Solid, color: Color) {
    masonry(it, Vec3::ZERO, (3.0, 0.55, 0.5), (8, 3), SAND);
    for x in [-1.38, 1.38] {
        masonry(it, at(x, 0.55, 0.0), (0.5, 1.1, 0.5), (1, 5), SAND);
        slab(it, at(x, 1.7, 0.0), at(0.62, 0.1, 0.62), CONCRETE);
        orb(it, at(x, 1.88, 0.0), cube(0.28), 10, CONCRETE);
    }
    let arch = [
        (-1.1, 0.0),
        (1.1, 0.0),
        (1.1, 0.75),
        (0.7, 1.0),
        (0.0, 1.1),
        (-0.7, 1.0),
        (-1.1, 0.75),
    ];
    it.plate(at(0.0, 0.55, 0.0), &arch, 0.16, (color, CREAM));
    words(it, at(0.0, 1.25, -0.085), 0.2, "WELCOME", CREAM);
    words(it, at(0.0, 0.95, -0.085), 0.13, "TO OUR TOWN", CREAM);
    for (x, _, number) in each(7, 1) {
        crown(it, at(x * 0.42, 0.1, -0.42), cube(0.34), 3, LEAF);
        orb(it, at(x * 0.42, 0.28, -0.46), cube(0.1), 6, gay(number));
    }
    settle(it);
}

/// A sign for a scenic view.
pub(crate) fn viewpoint_sign(it: &mut Solid, color: Color) {
    for x in [-0.45, 0.45] {
        slab(it, at(x, 1.0, 0.04), at(0.1, 2.0, 0.1), BARK);
    }
    it.bevelled(at(0.0, 1.6, 0.0), at(1.2, 0.62, 0.06), 0.02, color);
    words(it, at(0.1, 1.72, -0.032), 0.13, "SCENIC", YELLOW);
    words(it, at(0.1, 1.5, -0.032), 0.13, "VIEW", YELLOW);
    it.plate(
        at(-0.43, 1.6, -0.033),
        &[
            (-0.11, -0.1),
            (0.11, -0.1),
            (0.03, 0.1),
            (-0.02, 0.0),
            (-0.05, 0.05),
        ],
        0.006,
        (YELLOW, YELLOW),
    );
}

/// A freeway entrance sign.
pub(crate) fn freeway_entrance_sign(it: &mut Solid, color: Color) {
    for x in [-0.45, 0.45] {
        slab(it, at(x, 1.35, 0.035), at(0.06, 2.7, 0.04), STEEL);
    }
    plate(it, at(0.0, 2.2, 0.0), &oblong(1.22, 1.0), (color, WHITE));
    words(it, at(0.0, 2.56, -0.002), 0.13, "FREEWAY", WHITE);
    words(it, at(0.0, 2.36, -0.002), 0.13, "ENTRANCE", WHITE);
    it.plate(
        at(0.22, 2.02, -0.003),
        &[
            (-0.17, 0.14),
            (-0.19, 0.02),
            (-0.12, -0.12),
            (0.0, -0.2),
            (0.12, -0.12),
            (0.19, 0.02),
            (0.17, 0.14),
            (0.0, 0.17),
        ],
        0.004,
        (BLUE, WHITE),
    );
    words(it, at(0.22, 2.0, -0.007), 0.14, "10", WHITE);
    arrow(
        it,
        at(-0.25, 2.0, -0.002),
        &[(-0.1, -0.14), (0.07, 0.03)],
        0.07,
        WHITE,
    );
}
