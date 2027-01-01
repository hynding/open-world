//! Road signs that warn of what is ahead.

use super::at;
use super::bits::{DARK, GREEN, RED, YELLOW, turned};
use super::parts::{
    WARNING, arrow, drawn, oblong, plate, polygon, road_sign, walker, warning, words,
};
use crate::solid::{Color, Solid};
use ow_math::Vec3;

/// A sign for people crossing.
pub(crate) fn walkers_ahead_sign(it: &mut Solid, color: Color) {
    warning(it, color);
    walker(it, at(0.0, 2.35, -0.002), 0.55, DARK);
    plate(it, at(0.0, 1.66, 0.0), &oblong(0.5, 0.25), (color, DARK));
    arrow(
        it,
        at(0.0, 1.66, -0.002),
        &[(0.14, 0.07), (-0.07, -0.035)],
        0.045,
        DARK,
    );
}

/// A school crossing sign.
pub(crate) fn school_sign(it: &mut Solid, color: Color) {
    let house = [
        (-0.4, -0.4),
        (0.4, -0.4),
        (0.4, 0.05),
        (0.0, 0.45),
        (-0.4, 0.05),
    ];
    road_sign(it, &house, 2.3, (color, DARK));
    walker(it, at(0.12, 2.24, -0.002), 0.5, DARK);
    walker(it, at(-0.16, 2.19, -0.002), 0.4, DARK);
    plate(it, at(0.0, 1.7, 0.0), &oblong(0.6, 0.2), (color, DARK));
    words(it, at(0.0, 1.7, -0.002), 0.1, "SCHOOL", DARK);
}

/// A sign for a winding road.
pub(crate) fn bends_sign(it: &mut Solid, color: Color) {
    warning(it, color);
    let _ = color;
    arrow(
        it,
        at(0.0, 2.35, -0.002),
        &[
            (0.05, -0.3),
            (0.05, -0.2),
            (-0.1, -0.1),
            (-0.1, 0.0),
            (0.08, 0.1),
            (0.08, 0.18),
        ],
        0.065,
        DARK,
    );
}

/// A steep hill sign.
pub(crate) fn steep_hill_sign(it: &mut Solid, color: Color) {
    warning(it, color);
    it.plate(
        at(0.0, 2.25, -0.003),
        &[(-0.3, 0.0), (0.3, -0.12), (0.3, -0.16), (-0.3, -0.16)],
        0.004,
        (DARK, DARK),
    );
    turned(it, at(0.02, 2.33, -0.004), (Vec3::Z, -0.2), |it| {
        it.block(at(-0.07, 0.03, 0.0), at(0.26, 0.15, 0.004), DARK);
        it.block(at(0.1, 0.01, 0.0), at(0.07, 0.11, 0.004), DARK);
        for x in [-0.14, 0.0, 0.1] {
            it.plate(
                at(x, -0.055, 0.0),
                &polygon(12, 0.03, 0.0),
                0.006,
                (DARK, color),
            );
        }
    });
}

/// A sign for deer on the road.
pub(crate) fn deer_sign(it: &mut Solid, color: Color) {
    warning(it, color);
    let _ = color;
    let middle = at(0.0, 2.33, -0.002);
    drawn(it, middle, &[(-0.16, -0.02), (0.08, 0.06)], 0.11, DARK);
    drawn(
        it,
        middle,
        &[(0.08, 0.08), (0.17, 0.2), (0.24, 0.18)],
        0.05,
        DARK,
    );
    for path in [
        [(-0.17, -0.04), (-0.26, -0.1), (-0.3, -0.22)],
        [(-0.14, -0.05), (-0.1, -0.14), (-0.17, -0.22)],
        [(0.08, 0.02), (0.2, 0.02), (0.18, -0.08)],
        [(0.06, 0.01), (0.12, -0.08), (0.2, -0.14)],
    ] {
        drawn(it, middle, &path, 0.03, DARK);
    }
    for path in [
        [(0.16, 0.22), (0.1, 0.3), (0.14, 0.36)],
        [(0.18, 0.22), (0.2, 0.3), (0.27, 0.34)],
    ] {
        drawn(it, middle, &path, 0.016, DARK);
    }
}

/// A slippery road sign.
pub(crate) fn slippery_sign(it: &mut Solid, color: Color) {
    warning(it, color);
    let _ = color;
    it.plate(
        at(0.0, 2.52, -0.003),
        &oblong(0.26, 0.09),
        0.004,
        (DARK, DARK),
    );
    it.plate(
        at(0.0, 2.58, -0.003),
        &oblong(0.17, 0.09),
        0.004,
        (DARK, DARK),
    );
    for x in [-0.08, 0.08] {
        drawn(
            it,
            at(0.0, 2.46, -0.002),
            &[(x, 0.02), (x, -0.02)],
            0.035,
            DARK,
        );
        let path = [
            (x, -0.06),
            (x + 0.08, -0.13),
            (x - 0.06, -0.24),
            (x + 0.02, -0.33),
        ];
        drawn(it, at(0.0, 2.46, -0.002), &path, 0.03, DARK);
    }
}

/// A dead end sign.
pub(crate) fn dead_end_sign(it: &mut Solid, color: Color) {
    warning(it, color);
    let _ = color;
    words(it, at(0.0, 2.44, -0.002), 0.15, "DEAD", DARK);
    words(it, at(0.0, 2.24, -0.002), 0.15, "END", DARK);
}

/// A speed bump sign.
pub(crate) fn bump_ahead_sign(it: &mut Solid, color: Color) {
    warning(it, color);
    let _ = color;
    words(it, at(0.0, 2.35, -0.002), 0.16, "BUMP", DARK);
    plate(it, at(0.0, 1.66, 0.0), &oblong(0.4, 0.4), (WARNING, DARK));
    words(it, at(0.0, 1.74, -0.002), 0.14, "15", DARK);
    words(it, at(0.0, 1.57, -0.002), 0.08, "MPH", DARK);
}

/// A sign for traffic lights ahead.
pub(crate) fn lights_ahead_sign(it: &mut Solid, color: Color) {
    warning(it, color);
    let _ = color;
    it.plate(
        at(0.0, 2.35, -0.003),
        &oblong(0.18, 0.44),
        0.004,
        (DARK, DARK),
    );
    for (up, tone) in [(0.13, RED), (0.0, YELLOW), (-0.13, GREEN)] {
        it.plate(
            at(0.0, 2.35 + up, -0.007),
            &polygon(16, 0.052, 0.0),
            0.004,
            (tone, tone),
        );
    }
}
