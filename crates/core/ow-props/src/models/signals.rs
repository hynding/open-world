//! Lights and signals of a street.

use super::bits::{
    CONCRETE, DARK, YELLOW, cube, drum, each, label, orb, rod, slab, turned, two_sided, upright,
};
use super::parts::{PANEL_BLUE, oblong, plate, polygon, sign_post, walker, words};
use super::{IRON, STEEL, at};
use crate::glow::{AMBER, GLOW, SIGNAL_RED, WALK_WHITE};
use crate::solid::{Color, Solid, round};
use ow_math::Vec3;

/// A traffic light on a post.
pub(crate) fn traffic_light(it: &mut Solid, color: Color) {
    drum(it, Vec3::ZERO, (0.16, 0.12), IRON);
    rod(it, Vec3::ZERO, at(0.0, 3.35, 0.0), 0.055, IRON);
    it.bevelled(at(0.0, 2.95, -0.14), at(0.34, 1.0, 0.18), 0.02, color);
    it.plate(
        at(0.0, 2.95, -0.05),
        &oblong(0.56, 1.25),
        0.01,
        (DARK, DARK),
    );
    for (up, tone) in [
        (0.31, SIGNAL_RED),
        (0.0, [0.3, 0.16, 0.01, 1.0]),
        (-0.31, [0.01, 0.12, 0.05, 1.0]),
    ] {
        let face = at(0.0, 2.95 + up, -0.23);
        it.turned((face, -Vec3::Z), &[(0.0, 0.115), (0.02, 0.1)], 16, tone);
        let hood: Vec<Vec3> = round(face, Vec3::Z, (0.13, 0.13), 20)
            .into_iter()
            .filter(|place| place.y > face.y - 0.04)
            .collect();
        for pair in hood.windows(2) {
            if let &[a, b] = pair
                && a.distance(b) < 0.1
            {
                let out = at(0.0, 0.0, -0.17);
                two_sided(it, &[a, b, b + out, a + out], DARK);
            }
        }
    }
    for up in [2.55, 3.3] {
        slab(it, at(0.0, up, -0.05), at(0.07, 0.05, 0.12), IRON);
    }
    it.bevelled(at(0.0, 1.05, -0.09), at(0.13, 0.28, 0.07), 0.015, color);
    orb(it, at(0.0, 1.03, -0.13), at(0.06, 0.06, 0.03), 8, STEEL);
}

/// A signal for people crossing.
pub(crate) fn walk_signal(it: &mut Solid, color: Color) {
    drum(it, Vec3::ZERO, (0.14, 0.1), IRON);
    rod(it, Vec3::ZERO, at(0.0, 2.75, 0.0), 0.05, STEEL);
    it.bevelled(at(0.0, 2.5, -0.14), at(0.46, 0.44, 0.18), 0.02, color);
    label(it, (0.0, 2.5), -0.232, (0.4, 0.38), DARK);
    walker(it, at(0.09, 2.5, -0.236), 0.28, WALK_WHITE);
    words(it, at(-0.1, 2.5, -0.236), 0.17, "12", SIGNAL_RED);
    slab(it, at(0.0, 2.74, -0.19), at(0.48, 0.02, 0.28), color);
    it.bevelled(at(0.0, 1.08, -0.09), at(0.13, 0.3, 0.07), 0.015, YELLOW);
    orb(it, at(0.0, 1.04, -0.13), at(0.06, 0.06, 0.03), 8, STEEL);
}

/// A flashing light at a crossing.
pub(crate) fn flashing_beacon(it: &mut Solid, color: Color) {
    sign_post(it, 3.1);
    plate(it, at(0.0, 2.35, 0.0), &polygon(4, 0.5, 0.0), (color, DARK));
    walker(it, at(0.0, 2.35, -0.002), 0.5, DARK);
    it.bevelled(at(0.0, 1.68, 0.0), at(0.66, 0.14, 0.08), 0.02, DARK);
    for x in [-0.2, 0.2] {
        it.bevelled(at(x, 1.68, -0.045), at(0.18, 0.08, 0.02), 0.006, AMBER);
    }
    turned(it, at(0.0, 3.145, 0.035), (Vec3::X, -0.5), |it| {
        slab(it, Vec3::ZERO, at(0.5, 0.03, 0.34), DARK);
    });
    slab(it, at(0.0, 2.94, 0.1), at(0.18, 0.26, 0.12), STEEL);
}

/// A street lamp with two arms.
pub(crate) fn double_street_lamp(it: &mut Solid, color: Color) {
    upright(
        it,
        Vec3::ZERO,
        &[
            (0.0, 0.2),
            (0.25, 0.18),
            (0.35, 0.1),
            (0.8, 0.075),
            (4.0, 0.05),
            (4.05, 0.07),
            (4.15, 0.04),
        ],
        12,
        color,
    );
    for side in [-1.0_f32, 1.0] {
        it.pipe(
            &[
                at(0.0, 3.7, 0.0),
                at(side * 0.3, 4.1, 0.0),
                at(side * 0.65, 4.2, 0.0),
                at(side * 0.85, 4.05, 0.0),
            ],
            0.022,
            7,
            color,
        );
        it.pipe(
            &[
                at(0.0, 3.45, 0.0),
                at(side * 0.28, 3.72, 0.0),
                at(side * 0.5, 4.1, 0.0),
            ],
            0.012,
            6,
            color,
        );
        let lamp = at(side * 0.85, 3.72, 0.0);
        upright(
            it,
            lamp,
            &[(0.0, 0.14), (0.16, 0.2), (0.26, 0.17)],
            14,
            GLOW,
        );
        upright(
            it,
            lamp + at(0.0, 0.26, 0.0),
            &[(0.0, 0.23), (0.03, 0.2), (0.12, 0.06), (0.16, 0.02)],
            14,
            color,
        );
    }
    orb(it, at(0.0, 4.22, 0.0), cube(0.13), 10, color);
}

/// A street lamp with five globes.
pub(crate) fn globe_street_lamp(it: &mut Solid, color: Color) {
    upright(
        it,
        Vec3::ZERO,
        &[
            (0.0, 0.22),
            (0.12, 0.22),
            (0.2, 0.15),
            (0.6, 0.13),
            (0.68, 0.17),
            (0.74, 0.08),
            (2.6, 0.055),
            (2.66, 0.1),
            (2.74, 0.05),
            (3.0, 0.04),
        ],
        14,
        color,
    );
    for (x, _, _) in each(2, 1) {
        for (dx, dz) in [(x, 0.0), (0.0, x)] {
            let out = at(dx * 0.9, 0.0, dz * 0.9);
            it.pipe(
                &[
                    at(0.0, 2.62, 0.0),
                    out * 0.6 + at(0.0, 2.5, 0.0),
                    out + at(0.0, 2.62, 0.0),
                    out + at(0.0, 2.78, 0.0),
                ],
                0.02,
                6,
                color,
            );
            upright(
                it,
                out + at(0.0, 2.76, 0.0),
                &[(0.0, 0.06), (0.05, 0.08)],
                10,
                color,
            );
            orb(it, out + at(0.0, 2.95, 0.0), cube(0.29), 14, GLOW);
        }
    }
    upright(
        it,
        at(0.0, 2.98, 0.0),
        &[(0.0, 0.07), (0.06, 0.1)],
        10,
        color,
    );
    orb(it, at(0.0, 3.22, 0.0), cube(0.38), 14, GLOW);
}

/// A low light beside a path.
pub(crate) fn path_light(it: &mut Solid, color: Color) {
    drum(it, Vec3::ZERO, (0.09, 0.72), color);
    drum(it, at(0.0, 0.72, 0.0), (0.075, 0.14), GLOW);
    for up in [0.75, 0.79, 0.83] {
        upright(
            it,
            at(0.0, up, 0.0),
            &[(0.0, 0.11), (0.012, 0.085)],
            16,
            color,
        );
    }
    drum(it, at(0.0, 0.86, 0.0), (0.11, 0.05), color);
}

/// A street lamp with its own solar panel.
pub(crate) fn solar_street_lamp(it: &mut Solid, color: Color) {
    drum(it, Vec3::ZERO, (0.2, 0.04), IRON);
    upright(it, Vec3::ZERO, &[(0.0, 0.09), (4.3, 0.05)], 10, color);
    rod(it, at(0.0, 3.75, 0.0), at(0.0, 3.95, -1.1), 0.03, color);
    it.bevelled(at(0.0, 3.97, -1.25), at(0.24, 0.07, 0.5), 0.02, color);
    it.block(at(0.0, 3.93, -1.27), at(0.18, 0.012, 0.38), GLOW);
    turned(it, at(0.0, 4.4, 0.0), (Vec3::X, 0.5), |it| {
        slab(it, Vec3::ZERO, at(1.0, 0.04, 0.66), STEEL);
        for (x, z, _) in each(4, 2) {
            it.block(
                at(x * 0.24, 0.022, z * 0.31),
                at(0.22, 0.006, 0.29),
                PANEL_BLUE,
            );
        }
    });
    it.bevelled(at(0.0, 1.0, 0.13), at(0.22, 0.5, 0.16), 0.02, color);
}

/// A mast with floodlights.
pub(crate) fn floodlight_mast(it: &mut Solid, color: Color) {
    drum(it, Vec3::ZERO, (0.34, 0.3), CONCRETE);
    upright(
        it,
        at(0.0, 0.3, 0.0),
        &[(0.0, 0.13), (6.2, 0.07)],
        10,
        color,
    );
    for up in [5.9, 6.5] {
        slab(it, at(0.0, up, 0.0), at(2.0, 0.08, 0.08), color);
        for (x, _, _) in each(4, 1) {
            turned(it, at(x * 0.5, up + 0.02, -0.14), (Vec3::X, 0.45), |it| {
                it.bevelled(Vec3::ZERO, at(0.38, 0.36, 0.16), 0.03, IRON);
                label(it, (0.0, 0.0), -0.082, (0.33, 0.31), GLOW);
            });
        }
    }
    for step in 0..14_u8 {
        let up = 1.6 + f32::from(step) * 0.3;
        let side = if step % 2 == 0 { -1.0 } else { 1.0 };
        rod(it, at(0.0, up, 0.0), at(side * 0.26, up, 0.0), 0.012, color);
    }
}
