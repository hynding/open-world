//! Road signs that say what one must do.

use super::bits::{DARK, label, ring};
use super::parts::{arrow, drawn, oblong, plate, polygon, road_sign, words};
use super::{WHITE, at};
use crate::solid::{Color, Solid};
use ow_math::Vec3;

/// A speed limit sign.
pub(crate) fn speed_limit_sign(it: &mut Solid, color: Color) {
    road_sign(it, &oblong(0.61, 0.76), 2.3, (color, DARK));
    words(it, at(0.0, 2.56, -0.002), 0.1, "SPEED", DARK);
    words(it, at(0.0, 2.42, -0.002), 0.1, "LIMIT", DARK);
    words(it, at(0.0, 2.15, -0.002), 0.3, "25", DARK);
}

/// A no entry sign.
pub(crate) fn no_entry_sign(it: &mut Solid, color: Color) {
    road_sign(it, &oblong(0.76, 0.76), 2.3, (WHITE, WHITE));
    it.plate(
        at(0.0, 2.3, -0.003),
        &polygon(24, 0.34, 0.0),
        0.006,
        (color, color),
    );
    label(it, (0.0, 2.3), -0.008, (0.48, 0.1), WHITE);
    words(it, at(0.0, 2.46, -0.008), 0.1, "DO NOT", WHITE);
    words(it, at(0.0, 2.15, -0.008), 0.1, "ENTER", WHITE);
}

/// A one way sign.
pub(crate) fn one_way_sign(it: &mut Solid, color: Color) {
    road_sign(it, &oblong(0.91, 0.31), 2.4, (DARK, DARK));
    arrow(
        it,
        at(0.0, 2.4, -0.002),
        &[(-0.38, 0.0), (0.2, 0.0)],
        0.13,
        color,
    );
    words(it, at(0.07, 2.4, -0.004), 0.075, "ONE WAY", DARK);
}

/// A wrong way sign.
pub(crate) fn wrong_way_sign(it: &mut Solid, color: Color) {
    road_sign(it, &oblong(0.91, 0.61), 2.3, (color, WHITE));
    words(it, at(0.0, 2.43, -0.002), 0.18, "WRONG", WHITE);
    words(it, at(0.0, 2.17, -0.002), 0.18, "WAY", WHITE);
}

/// A no U-turn sign.
pub(crate) fn no_u_turn_sign(it: &mut Solid, color: Color) {
    road_sign(it, &oblong(0.61, 0.61), 2.35, (WHITE, DARK));
    arrow(
        it,
        at(0.0, 2.35, -0.002),
        &[
            (0.1, -0.16),
            (0.1, 0.06),
            (0.05, 0.13),
            (-0.05, 0.13),
            (-0.1, 0.06),
            (-0.1, -0.04),
        ],
        0.055,
        DARK,
    );
    ring(it, at(0.0, 2.35, -0.005), Vec3::Z, 0.235, 0.02, color);
    drawn(
        it,
        at(0.0, 2.35, -0.008),
        &[(-0.15, 0.15), (0.15, -0.15)],
        0.045,
        color,
    );
}

/// A keep right sign.
pub(crate) fn keep_right_sign(it: &mut Solid, color: Color) {
    road_sign(it, &oblong(0.61, 0.76), 2.3, (color, DARK));
    arrow(
        it,
        at(0.0, 2.3, -0.002),
        &[(-0.08, -0.27), (-0.08, -0.12), (0.12, 0.02), (0.12, 0.17)],
        0.075,
        DARK,
    );
    it.plate(
        at(0.12, 2.42, -0.004),
        &oblong(0.13, 0.28),
        0.006,
        (DARK, DARK),
    );
}

/// A sign for turning lanes.
pub(crate) fn turn_lanes_sign(it: &mut Solid, color: Color) {
    road_sign(it, &oblong(0.91, 0.76), 2.3, (color, DARK));
    for x in [-0.15, 0.15] {
        drawn(it, at(0.0, 2.3, -0.002), &[(x, -0.3), (x, 0.3)], 0.02, DARK);
    }
    arrow(
        it,
        at(0.0, 2.3, -0.002),
        &[(-0.24, -0.2), (-0.24, 0.02), (-0.32, 0.1)],
        0.05,
        DARK,
    );
    arrow(
        it,
        at(0.0, 2.3, -0.002),
        &[(0.0, -0.2), (0.0, 0.12)],
        0.05,
        DARK,
    );
    arrow(
        it,
        at(0.0, 2.3, -0.002),
        &[(0.24, -0.2), (0.24, 0.02), (0.32, 0.1)],
        0.05,
        DARK,
    );
}

/// A sign for street cleaning days.
pub(crate) fn street_cleaning_sign(it: &mut Solid, color: Color) {
    road_sign(it, &oblong(0.31, 0.46), 2.2, (WHITE, color));
    it.plate(
        at(0.085, 2.33, -0.003),
        &polygon(18, 0.055, 0.0),
        0.004,
        (color, color),
    );
    words(it, at(0.085, 2.33, -0.006), 0.07, "P", WHITE);
    words(it, at(-0.05, 2.33, -0.002), 0.07, "NO", color);
    words(it, at(0.0, 2.21, -0.002), 0.055, "8-10", color);
    words(it, at(0.0, 2.12, -0.002), 0.05, "TUE", color);
    arrow(
        it,
        at(0.0, 2.04, -0.002),
        &[(-0.08, 0.0), (0.06, 0.0)],
        0.02,
        color,
    );
}

/// A sign for disabled parking.
pub(crate) fn disabled_parking_sign(it: &mut Solid, color: Color) {
    road_sign(it, &oblong(0.31, 0.46), 1.9, (color, WHITE));
    let mark = at(0.0, 1.94, -0.002);
    drawn(
        it,
        mark,
        &[(-0.02, 0.09), (-0.01, -0.01), (0.06, -0.01), (0.09, -0.09)],
        0.024,
        WHITE,
    );
    drawn(it, mark, &[(-0.015, 0.045), (0.04, 0.045)], 0.02, WHITE);
    drawn(it, mark, &[(-0.02, 0.125), (-0.02, 0.13)], 0.035, WHITE);
    drawn(
        it,
        mark,
        &[
            (-0.03, 0.03),
            (-0.07, -0.01),
            (-0.07, -0.07),
            (-0.02, -0.11),
            (0.035, -0.09),
            (0.05, -0.05),
        ],
        0.018,
        WHITE,
    );
    plate(it, at(0.0, 1.58, 0.0), &oblong(0.31, 0.15), (WHITE, color));
    words(it, at(0.0, 1.58, -0.002), 0.06, "VAN", color);
}
