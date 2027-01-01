//! The parts of machines that are worked, each where it is held: its origin is the pin it turns
//! about, or the middle of the machine on the ground.

use super::bits::{
    CONCRETE, DARK, ORANGE, RED, YELLOW, corners, cube, drum, each, orb, ring, rod, slab, turned,
    upright, wheel,
};
use super::{IRON, RUBBER, STEEL, at};
use crate::solid::{Color, Solid, round};
use ow_math::Vec3;
use std::f32::consts::FRAC_PI_2;

/// A forklift without what goes up.
pub(crate) fn forklift_body(it: &mut Solid, color: Color) {
    for (x, z, r) in [
        (-0.48, -0.55, 0.3),
        (0.48, -0.55, 0.3),
        (-0.45, 0.65, 0.24),
        (0.45, 0.65, 0.24),
    ] {
        wheel(it, at(x, r, z), (r, 0.2), STEEL);
    }
    it.bevelled(at(0.0, 0.55, 0.15), at(0.85, 0.5, 1.5), 0.05, color);
    it.bevelled(at(0.0, 0.7, 0.88), at(1.0, 0.75, 0.42), 0.1, IRON);
    slab(it, at(0.0, 0.88, 0.3), at(0.5, 0.16, 0.5), DARK);
    slab(it, at(0.0, 1.15, 0.55), at(0.48, 0.5, 0.12), DARK);
    for (x, z) in corners(0.44, 0.48) {
        rod(
            it,
            at(x, 0.8, z),
            at(x * 0.95, 2.05, z * 0.8 + 0.08),
            0.028,
            IRON,
        );
    }
    for (_, z, _) in each(1, 6) {
        slab(
            it,
            at(0.0, 2.06, 0.08 + z * 0.15),
            at(0.9, 0.04, 0.05),
            IRON,
        );
    }
    for x in [-0.43, 0.43] {
        slab(it, at(x, 2.06, 0.08), at(0.06, 0.05, 0.86), IRON);
    }
    rod(it, at(0.0, 0.8, -0.35), at(0.0, 1.15, -0.18), 0.025, IRON);
    ring(
        it,
        at(0.0, 1.17, -0.17),
        at(0.0, 1.0, 0.5),
        0.15,
        0.013,
        RUBBER,
    );
    for x in [-0.33, 0.33] {
        slab(it, at(x, 1.1, -0.9), at(0.07, 2.0, 0.14), IRON);
    }
    for y in [0.3, 2.06] {
        slab(it, at(0.0, y, -0.85), at(0.72, 0.07, 0.05), IRON);
    }
    drum(it, at(0.0, 2.08, 0.3), (0.05, 0.1), ORANGE);
}

/// The inner half of its mast, which comes out at the top.
pub(crate) fn forklift_mast(it: &mut Solid, _: Color) {
    for x in [-0.25, 0.25] {
        slab(it, at(x, 1.12, -0.9), at(0.06, 2.0, 0.1), STEEL);
    }
    for y in [0.2, 2.08] {
        slab(it, at(0.0, y, -0.9), at(0.5, 0.06, 0.06), STEEL);
    }
    rod(it, at(0.0, 0.2, -0.88), at(0.0, 2.0, -0.88), 0.035, STEEL);
}

/// Its forks and the frame they hang on.
pub(crate) fn forklift_forks(it: &mut Solid, _: Color) {
    for x in [-0.27, 0.27] {
        slab(it, at(x, 0.095, -1.5), at(0.11, 0.045, 1.05), STEEL);
        slab(it, at(x, 0.35, -0.99), at(0.11, 0.5, 0.045), STEEL);
        slab(it, at(x, 0.8, -0.97), at(0.04, 0.8, 0.03), IRON);
    }
    for y in [0.2, 0.55, 0.9, 1.2] {
        slab(it, at(0.0, y, -0.96), at(0.8, 0.07, 0.05), IRON);
    }
}

/// An electric pallet truck without its forks.
pub(crate) fn pallet_truck_body(it: &mut Solid, color: Color) {
    it.bevelled(at(0.0, 0.48, -0.08), at(0.72, 0.68, 0.62), 0.06, color);
    slab(it, at(0.0, 0.84, -0.08), at(0.6, 0.05, 0.5), IRON);
    slab(it, at(0.0, 1.1, -0.3), at(0.64, 0.5, 0.04), IRON);
    wheel(it, at(0.0, 0.12, 0.02), (0.12, 0.2), STEEL);
    for x in [-0.28, 0.28] {
        wheel(it, at(x, 0.08, 0.2), (0.08, 0.07), STEEL);
    }
    // The bar it is steered by.
    rod(it, at(0.0, 0.6, 0.22), at(0.0, 1.05, 0.48), 0.028, IRON);
    rod(it, at(-0.16, 1.07, 0.5), at(0.16, 1.07, 0.5), 0.022, RUBBER);
    slab(it, at(0.0, 1.09, 0.48), at(0.14, 0.07, 0.1), DARK);
    orb(it, at(0.0, 1.13, 0.48), cube(0.045), 7, RED);
}

/// Its forks, with the wheels under their tips.
pub(crate) fn pallet_truck_forks(it: &mut Solid, color: Color) {
    for x in [-0.19, 0.19] {
        slab(it, at(x, 0.055, -1.0), at(0.16, 0.05, 1.3), color);
        wheel(it, at(x, 0.03, -1.5), (0.03, 0.09), STEEL);
    }
    slab(it, at(0.0, 0.3, -0.4), at(0.6, 0.55, 0.05), color);
}

/// The tracks and the blade of a small digger.
pub(crate) fn digger_tracks(it: &mut Solid, color: Color) {
    for x in [-0.55, 0.55] {
        let track: Vec<(f32, f32)> = round(Vec3::ZERO, Vec3::Z, (0.75, 0.22), 14)
            .into_iter()
            .map(|p| (p.x.signum() * p.x.abs().powf(0.6) * 0.84, p.y + 0.22))
            .collect();
        turned(it, at(x, 0.0, 0.0), (Vec3::Y, FRAC_PI_2), |it| {
            it.plate(Vec3::ZERO, &track, 0.28, (IRON, RUBBER))
        });
        for z in [-0.5, 0.0, 0.5] {
            it.turned(
                (at(x - 0.15, 0.2, z), Vec3::X),
                &[(0.0, 0.1), (0.3, 0.1)],
                10,
                STEEL,
            );
        }
    }
    slab(it, at(0.0, 0.3, 0.0), at(0.9, 0.18, 0.6), IRON);
    drum(it, at(0.0, 0.38, 0.0), (0.36, 0.1), IRON);
    slab(it, at(0.0, 0.25, 1.0), at(1.4, 0.34, 0.07), color);
    for x in [-0.4, 0.4] {
        slab(it, at(x, 0.27, 0.8), at(0.08, 0.1, 0.45), color);
    }
}

/// What turns on them, with the seat and the roof.
pub(crate) fn digger_cab(it: &mut Solid, color: Color) {
    it.bevelled(at(0.0, 0.66, 0.3), at(1.15, 0.42, 1.0), 0.08, color);
    it.bevelled(at(0.0, 0.95, 0.55), at(1.1, 0.34, 0.5), 0.08, color);
    slab(it, at(-0.12, 0.92, 0.1), at(0.5, 0.14, 0.45), DARK);
    slab(it, at(-0.12, 1.2, 0.32), at(0.48, 0.5, 0.12), DARK);
    for (x, z) in [(-0.5, -0.1), (0.3, -0.1), (-0.5, 0.7), (0.3, 0.7)] {
        rod(it, at(x, 0.85, z), at(x, 2.1, z), 0.028, IRON);
    }
    slab(it, at(-0.1, 2.13, 0.3), at(0.95, 0.07, 1.0), color);
    for x in [-0.32, 0.1] {
        rod(it, at(x, 0.9, -0.12), at(x, 1.22, -0.18), 0.015, IRON);
        orb(it, at(x, 1.24, -0.18), cube(0.05), 7, RED);
    }
    slab(it, at(0.42, 0.62, -0.16), at(0.2, 0.26, 0.2), IRON);
}

/// One half of its arm, from its pin to its end.
fn arm(it: &mut Solid, to: Vec3, thick: f32, color: Color) {
    let tilt = (-to.z).atan2(to.y);
    turned(it, to * 0.5, (Vec3::X, -tilt), |it| {
        slab(it, Vec3::ZERO, at(0.13, to.length() + 0.1, thick), color)
    });
}

/// The half of its arm next to the cab.
pub(crate) fn digger_boom(it: &mut Solid, color: Color) {
    arm(it, at(0.0, 1.25, -0.85), 0.17, color);
    rod(it, at(0.0, 0.1, -0.33), at(0.0, 0.8, -0.72), 0.035, STEEL);
}

/// The half that the bucket hangs on.
pub(crate) fn digger_stick(it: &mut Solid, color: Color) {
    arm(it, at(0.0, -0.95, -0.8), 0.13, color);
    rod(it, at(0.0, -0.02, -0.14), at(0.0, -0.6, -0.68), 0.03, STEEL);
}

/// Its bucket.
pub(crate) fn digger_bucket(it: &mut Solid, _: Color) {
    turned(it, at(0.0, -0.22, 0.07), (Vec3::Y, FRAC_PI_2), |it| {
        it.plate(
            Vec3::ZERO,
            &[
                (-0.1, 0.25),
                (-0.28, 0.0),
                (-0.2, -0.22),
                (0.05, -0.28),
                (0.16, -0.12),
            ],
            0.42,
            (IRON, IRON),
        );
    });
    for x in [-0.15, -0.05, 0.05, 0.15] {
        slab(it, at(x, -0.42, -0.12), at(0.05, 0.14, 0.04), STEEL);
    }
}

/// The foot, the column and the winch of a crane on a quay.
pub(crate) fn quay_crane_column(it: &mut Solid, color: Color) {
    slab(it, at(0.0, 0.15, 0.0), at(1.3, 0.3, 1.3), CONCRETE);
    upright(
        it,
        at(0.0, 0.3, 0.0),
        &[
            (0.0, 0.34),
            (0.08, 0.34),
            (0.1, 0.2),
            (2.1, 0.17),
            (2.15, 0.26),
            (2.3, 0.26),
        ],
        14,
        color,
    );
    slab(it, at(0.0, 1.35, 0.32), at(0.5, 0.5, 0.36), IRON);
    it.turned(
        (at(-0.3, 1.75, 0.36), Vec3::X),
        &[
            (0.0, 0.2),
            (0.05, 0.2),
            (0.06, 0.13),
            (0.54, 0.13),
            (0.55, 0.2),
            (0.6, 0.2),
        ],
        14,
        STEEL,
    );
}

/// Its arm, from the top of the column to its end.
pub(crate) fn quay_crane_arm(it: &mut Solid, color: Color) {
    let tip = at(0.0, 1.55, -2.66);
    orb(it, Vec3::ZERO, cube(0.5), 12, color);
    it.bar(Vec3::ZERO, tip * 0.96, 0.12, 9, color);
    rod(
        it,
        at(0.0, -0.05, -0.28),
        tip * 0.5 - Vec3::Y * 0.12,
        0.05,
        STEEL,
    );
}

/// What slides out of it, with the wheel the line runs over.
pub(crate) fn quay_crane_end(it: &mut Solid, color: Color) {
    let tip = at(0.0, 1.55, -2.66);
    it.bar(tip * 0.2, tip, 0.085, 8, YELLOW);
    it.bar(tip * 0.97, tip, 0.14, 9, color);
    it.turned(
        (tip + at(-0.05, 0.0, 0.0), Vec3::X),
        &[(0.0, 0.14), (0.03, 0.1), (0.07, 0.1), (0.1, 0.14)],
        12,
        IRON,
    );
}

/// A metre of line, hanging down.
pub(crate) fn line(it: &mut Solid, _: Color) {
    rod(it, Vec3::ZERO, at(0.0, -1.0, 0.0), 0.022, DARK);
}

/// A hook under its block, hanging from its upper end.
pub(crate) fn hook(it: &mut Solid, _: Color) {
    it.bevelled(at(0.0, 0.12, 0.0), at(0.16, 0.34, 0.26), 0.03, YELLOW);
    it.pipe(
        &[
            at(0.0, -0.02, 0.0),
            at(0.0, -0.16, 0.0),
            at(0.0, -0.26, -0.07),
            at(0.0, -0.34, 0.0),
            at(0.0, -0.28, 0.09),
            at(0.0, -0.2, 0.1),
        ],
        0.03,
        7,
        STEEL,
    );
}

/// The arm of a tower crane with what balances it, where its mast ends. What runs along it goes
/// under its lower bars.
pub(crate) fn tower_crane_arm(it: &mut Solid, color: Color) {
    const AHEAD_M: f32 = 30.0;
    const BACK_M: f32 = 10.0;
    const BAY_M: f32 = 2.0;
    let (wide, high) = (0.55, 1.2);
    for x in [-wide, wide] {
        let (back, ahead) = (at(x, 0.1, BACK_M), at(x, 0.1, -AHEAD_M));
        it.bar(back, ahead, 0.08, 6, color);
    }
    it.bar(
        at(0.0, high, -1.0),
        at(0.0, high * 0.8, -AHEAD_M),
        0.07,
        6,
        color,
    );
    let bays = (AHEAD_M / BAY_M) as u8;
    for bay in 0..bays {
        let from = -1.0 - f32::from(bay) * (AHEAD_M - 1.0) / f32::from(bays);
        let to = from - (AHEAD_M - 1.0) / f32::from(bays);
        let middle = (from + to) * 0.5;
        for x in [-wide, wide] {
            it.bar(
                at(x, 0.1, from),
                at(0.0, high * 0.9, middle),
                0.035,
                5,
                color,
            );
            it.bar(at(0.0, high * 0.9, middle), at(x, 0.1, to), 0.035, 5, color);
        }
        it.bar(at(-wide, 0.1, to), at(wide, 0.1, to), 0.035, 5, color);
    }
    // The point that holds both ends up, the cabin below and the weights behind.
    let top = at(0.0, 5.2, 0.4);
    for (x, z) in corners(0.5, 0.6) {
        it.bar(at(x, 0.0, z), top, 0.07, 6, color);
    }
    for end in [
        at(0.0, high * 0.93, -11.0),
        at(0.0, high * 0.855, -22.0),
        at(0.0, 0.2, 9.0),
    ] {
        it.bar(top, end, 0.03, 5, IRON);
    }
    slab(it, at(0.0, 0.05, 5.5), at(1.1, 0.06, 8.6), STEEL);
    slab(it, at(0.0, -0.6, 8.6), at(1.3, 1.9, 1.6), CONCRETE);
    slab(it, at(0.0, 0.5, 4.5), at(0.9, 0.8, 1.5), IRON);
    it.bevelled(at(1.25, -0.5, -0.7), at(1.1, 1.7, 1.5), 0.06, color);
    slab(it, at(1.25, -0.35, -1.46), at(0.9, 1.0, 0.03), DARK);
    for x in [0.69, 1.81] {
        slab(it, at(x, -0.3, -0.8), at(0.03, 0.8, 1.0), DARK);
    }
    drum(it, at(0.0, -0.25, 0.0), (1.0, 0.3), IRON);
}

/// What runs along it with the line.
pub(crate) fn tower_crane_trolley(it: &mut Solid, _: Color) {
    slab(it, at(0.0, -0.06, 0.0), at(1.3, 0.1, 1.1), IRON);
    for (x, z) in corners(0.55, 0.4) {
        wheel(it, at(x, 0.02, z), (0.09, 0.08), STEEL);
    }
}

/// The stand with the levers of a tower crane, behind the foot of its mast.
pub(crate) fn tower_crane_controls(it: &mut Solid, color: Color) {
    let back_m = 1.2;
    slab(it, at(0.0, 0.04, back_m), at(0.5, 0.08, 0.4), IRON);
    rod(it, at(0.0, 0.05, back_m), at(0.0, 0.95, back_m), 0.05, IRON);
    it.bevelled(at(0.0, 1.0, back_m), at(0.6, 0.16, 0.36), 0.03, color);
    for x in [-0.2, 0.2] {
        let foot = at(x, 1.06, back_m);
        rod(it, foot, foot + Vec3::Y * 0.16, 0.015, IRON);
        orb(it, foot + Vec3::Y * 0.17, cube(0.05), 7, RED);
    }
}
