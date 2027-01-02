//! What moves on a playground, and what people climb to and pick outdoors. Each stands on what
//! is under it at zero, its front away from the hand.

use super::{IRON, RUBBER, STEEL, at, lathe};
use crate::solid::{Color, Solid, shade};
use ow_math::{Quat, Vec3};
use std::f32::consts::{FRAC_PI_2, TAU};

const STEM: Color = [0.09, 0.2, 0.05, 1.0];
const LEAF: Color = [0.08, 0.17, 0.04, 1.0];
const POLLEN: Color = [0.62, 0.42, 0.05, 1.0];

/// The seat of a swing with the chains it hangs by, whose upper ends are its top.
pub(crate) fn swing_seat(it: &mut Solid, color: Color) {
    it.bevelled(at(0.0, 0.02, 0.0), at(0.54, 0.04, 0.24), 0.012, color);
    for x in [-0.25, 0.25] {
        // Thicker in turns, so that it reads as links and not as a rod.
        let rims: Vec<(f32, f32)> = (0..=38_u8)
            .map(|link| {
                let thick = if link % 2 == 0 { 0.013 } else { 0.007 };
                (0.035 + 1.905 * f32::from(link) / 38.0, thick)
            })
            .collect();
        it.turned((at(x, 0.0, 0.0), Vec3::Y), &rims, 5, STEEL);
        it.block(at(x, 0.05, 0.0), at(0.03, 0.03, 0.1), IRON);
    }
}

/// The stand of a diving board with the back half of the board on it. Its roller, where the front
/// half goes on, is 0.8 m before its middle.
pub(crate) fn diving_stand(it: &mut Solid, color: Color) {
    for x in [-0.26, 0.26] {
        let feet = [(0.0, -0.8), (0.48, -0.8), (0.52, -0.7), (0.52, 0.66)];
        let mut frame: Vec<Vec3> = feet.iter().map(|(up, along)| at(x, *up, *along)).collect();
        frame.extend([at(x, 0.48, 0.76), at(x, 0.0, 0.76)]);
        it.pipe(&frame, 0.028, 7, STEEL);
        let rail = [
            (0.0, 0.82),
            (1.1, 0.8),
            (1.2, 0.7),
            (1.2, -0.45),
            (1.1, -0.55),
        ];
        let mut hand: Vec<Vec3> = (rail.iter())
            .map(|(up, along)| at(x * 1.15, *up, *along))
            .collect();
        hand.push(at(x * 1.15, 0.0, -0.56));
        it.pipe(&hand, 0.02, 7, STEEL);
    }
    it.bevelled(at(0.0, 0.575, 0.0), at(0.46, 0.05, 1.6), 0.015, color);
    it.block(at(0.0, 0.602, 0.0), at(0.4, 0.006, 1.5), shade(color, 0.45));
    it.turned(
        (at(-0.26, 0.525, -0.8), Vec3::X),
        &[(0.0, 0.03), (0.52, 0.03)],
        10,
        RUBBER,
    );
    it.bevelled(at(0.0, 0.26, 0.94), at(0.52, 0.04, 0.22), 0.01, STEEL);
}

/// The front half of a diving board, whose back end lies on the roller.
pub(crate) fn diving_plank(it: &mut Solid, color: Color) {
    it.bevelled(at(0.0, 0.025, 0.0), at(0.46, 0.05, 1.7), 0.015, color);
    it.block(at(0.0, 0.052, 0.0), at(0.4, 0.006, 1.6), shade(color, 0.45));
    it.block(at(0.0, 0.053, -0.79), at(0.42, 0.006, 0.05), RUBBER);
}

/// The plank of a seesaw with a seat and a handle at each end.
pub(crate) fn seesaw_plank(it: &mut Solid, color: Color) {
    it.bevelled(at(0.0, 0.04, 0.0), at(0.16, 0.08, 3.5), 0.015, color);
    it.bar(at(-0.14, 0.012, 0.0), at(0.14, 0.012, 0.0), 0.012, 8, IRON);
    for way in [-1.0_f32, 1.0] {
        let seat = shade(color, 0.55);
        it.bevelled(at(0.0, 0.1, 1.6 * way), at(0.32, 0.04, 0.36), 0.012, seat);
        let handle = 1.2 * way;
        it.bar(
            at(0.0, 0.07, handle),
            at(0.0, 0.38, handle),
            0.016,
            8,
            STEEL,
        );
        it.bar(
            at(-0.2, 0.38, handle),
            at(0.2, 0.38, handle),
            0.017,
            8,
            RUBBER,
        );
        it.block(at(0.0, -0.1, 1.7 * way), at(0.12, 0.2, 0.1), RUBBER);
    }
}

/// A limb of a tree with a few twigs, from the trunk away from the hand.
pub(crate) fn tree_limb(it: &mut Solid, color: Color) {
    let path = [
        at(0.0, 0.1, 1.2),
        at(0.0, 0.12, 0.6),
        at(0.02, 0.15, 0.0),
        at(0.0, 0.2, -0.6),
        at(-0.03, 0.29, -1.2),
    ];
    let thick = [0.1_f32, 0.085, 0.075, 0.058, 0.03];
    for (piece, ends) in path.windows(2).enumerate() {
        let [from, to] = ends else { continue };
        let (Some(first), Some(last)) = (thick.get(piece), thick.get(piece + 1)) else {
            continue;
        };
        let long = from.distance(*to);
        let rims = [(0.0, *first), (long, *last)];
        it.turned(
            (*from, (*to - *from).normalize_or(Vec3::Y)),
            &rims,
            8,
            color,
        );
    }
    let twigs = [
        (at(0.02, 0.17, -0.1), at(0.34, 0.33, -0.55)),
        (at(0.0, 0.2, -0.5), at(-0.36, 0.36, -0.95)),
        (at(-0.01, 0.23, -0.8), at(0.2, 0.42, -1.12)),
    ];
    for (from, to) in twigs {
        it.bar(from, to, 0.016, 5, color);
        for leaf in 0..3_u8 {
            let along = from.lerp(to, 0.55 + 0.2 * f32::from(leaf));
            let turned = Quat::from_rotation_y(f32::from(leaf) * 2.1);
            it.placed(along, turned, |it| {
                it.bevelled(at(0.05, 0.012, 0.0), at(0.1, 0.012, 0.05), 0.005, LEAF);
            });
        }
    }
}

/// A flower on its stem with two leaves.
pub(crate) fn cut_flower(it: &mut Solid, color: Color) {
    lathe(it, &[(0.0, 0.004), (0.27, 0.003)], 6, STEM);
    for (up, way) in [(0.09, 0.4_f32), (0.15, 3.3)] {
        it.placed(at(0.0, up, 0.0), Quat::from_rotation_y(way), |it| {
            it.placed(at(0.0, 0.0, 0.0), Quat::from_rotation_z(0.7), |it| {
                it.bevelled(at(0.032, 0.0, 0.0), at(0.064, 0.005, 0.022), 0.002, LEAF);
            });
        });
    }
    for (ring, count, long, lift) in [(0.0_f32, 7_u8, 0.042, 0.35_f32), (0.4, 6, 0.03, 0.8)] {
        for petal in 0..count {
            let way = ring + f32::from(petal) / f32::from(count) * TAU;
            let shaded = shade(color, if petal % 2 == 0 { 1.0 } else { 0.86 });
            it.placed(at(0.0, 0.272, 0.0), Quat::from_rotation_y(way), |it| {
                it.placed(
                    Vec3::ZERO,
                    Quat::from_rotation_z(lift.min(FRAC_PI_2)),
                    |it| {
                        let size = at(long, 0.006, 0.027);
                        it.bevelled(at(long * 0.5 + 0.004, 0.0, 0.0), size, 0.0025, shaded);
                    },
                );
            });
        }
    }
    it.ball(at(0.0, 0.282, 0.0), Vec3::ONE * 0.02, 8, &|_| POLLEN);
}
