//! How a kayak is drawn: one that is sat on top of, pointed at both ends, with a hollow for
//! whoever paddles it, a seat with a back and rests for the feet.

use crate::car_mesh::push_face;
use crate::primitives::{push_box, shade};
use ow_math::Vec3;
use ow_port_render::MeshData;

/// The seat, its back and the straps over the hatch, as linear red, green, blue and alpha.
const SEAT: [f32; 4] = [0.035, 0.035, 0.04, 1.0];
/// How many pieces it is drawn in from end to end.
const PIECES: usize = 16;
/// Half a section across it from the keel out and up to the rim: how far out, as a share of
/// half its width there, and how high, as a share of the height of its side.
const SIDE: [(f32, f32); 5] = [
    (0.0, 0.0),
    (0.55, 0.05),
    (0.9, 0.32),
    (1.0, 0.7),
    (0.9, 1.0),
];
/// How high its side is amidships, as a share of its height: the ends stand higher.
const SIDE_UP: f32 = 0.8;
/// Where the hollow is, along the kayak from its middle as a share of its length, negative
/// ahead, how wide, as a share of its width there, and how high its floor is over the keel, as
/// a share of its height.
const HOLLOW: (f32, f32) = (-0.27, 0.13);
const HOLLOW_WIDE: f32 = 0.76;
pub(crate) const HOLLOW_UP: f32 = 0.42;
/// How far behind its middle whoever paddles it sits, as a share of its length.
pub(crate) const SEAT_BACK: f32 = 0.06;

/// Half its width at `along`, from -0.5 at the bow to 0.5, as a share of its width.
fn half_wide(along: f32) -> f32 {
    let out = (along.abs() * 2.0).min(1.0);
    0.5 * (1.0 - out.powf(2.4)).max(0.0).powf(0.8)
}

/// How high its keel and its rim are at `along`, as shares of its height.
fn keel_and_rim(along: f32) -> (f32, f32) {
    let out = (along.abs() * 2.0).min(1.0);
    (0.4 * out.powi(5), SIDE_UP + (1.0 - SIDE_UP) * out.powi(3))
}

/// Adds a kayak of `size` with its keel on `floor` and its bow towards -Z.
pub(crate) fn push_kayak(mesh: &mut MeshData, size: Vec3, floor: f32, color: [f32; 4]) {
    let at = |along: f32, side: f32, up: f32| {
        let x = side * half_wide(along) * size.x;
        Vec3::new(x, floor + up * size.y, along * size.z)
    };
    // The ends of the hollow are places of their own, so that it is cut off square.
    let mut places: Vec<f32> = (0..=PIECES)
        .map(|piece| piece as f32 / PIECES as f32 - 0.5)
        .filter(|along| (along - HOLLOW.0).abs() > 0.02 && (along - HOLLOW.1).abs() > 0.02)
        .collect();
    places.extend([HOLLOW.0, HOLLOW.1]);
    places.sort_by(f32::total_cmp);
    let mut both_sides = |[a, b, c, d]: [Vec3; 4], color: [f32; 4]| {
        push_face(mesh, [a, b, c, d], color);
        let over = |at: Vec3| Vec3::new(-at.x, at.y, at.z);
        push_face(mesh, [over(d), over(c), over(b), over(a)], color);
    };
    let side = |along: f32, (out, up): (f32, f32)| {
        let (keel, rim) = keel_and_rim(along);
        at(along, out, keel + (rim - keel) * up)
    };
    for pair in places.windows(2) {
        let &[from, to] = pair else { continue };
        for (index, step) in SIDE.windows(2).enumerate() {
            let &[low, high] = step else { continue };
            let face = [
                side(from, low),
                side(from, high),
                side(to, high),
                side(to, low),
            ];
            both_sides(face, shade(color, 0.72 + 0.08 * index as f32));
        }
        let rim = SIDE[SIDE.len() - 1];
        let middle = (from + to) * 0.5;
        let is_hollow = (HOLLOW.0..HOLLOW.1).contains(&middle);
        let inner = if is_hollow { HOLLOW_WIDE } else { 0.0 };
        // The deck is a little higher in the middle than at the rim.
        let deck = |along: f32| {
            let (_, up) = keel_and_rim(along);
            at(
                along,
                inner,
                up + if is_hollow { 0.0 } else { 0.06 * (1.0 - up) },
            )
        };
        both_sides(
            [side(from, rim), deck(from), deck(to), side(to, rim)],
            color,
        );
        if is_hollow {
            let low = |along: f32, out: f32| at(along, out, HOLLOW_UP);
            let wall = [deck(from), low(from, inner), low(to, inner), deck(to)];
            both_sides(wall, shade(color, 0.7));
            let bottom = [
                low(from, inner),
                low(from, 0.0),
                low(to, 0.0),
                low(to, inner),
            ];
            both_sides(bottom, shade(color, 0.6));
        }
    }
    for (along, faces_back) in [(HOLLOW.0, true), (HOLLOW.1, false)] {
        let (_, up) = keel_and_rim(along);
        let half = HOLLOW_WIDE;
        let [a, b, c, d] = [
            at(along, -half, up),
            at(along, -half, HOLLOW_UP),
            at(along, half, HOLLOW_UP),
            at(along, half, up),
        ];
        let face = if faces_back {
            [a, b, c, d]
        } else {
            [d, c, b, a]
        };
        push_face(mesh, face, shade(color, 0.7));
    }
    // The seat and its back, the rests for the feet, and straps over what is stowed behind.
    let wide = size.x * HOLLOW_WIDE * 0.8;
    let seat = at(SEAT_BACK, 0.0, HOLLOW_UP) + Vec3::Y * 0.02;
    push_box(mesh, seat, Vec3::new(wide, 0.04, 0.36), SEAT);
    let back = seat + Vec3::new(0.0, 0.13, 0.2);
    push_box(mesh, back, Vec3::new(wide, 0.24, 0.04), SEAT);
    let rest = at(HOLLOW.0 + 0.04, 0.0, HOLLOW_UP) + Vec3::Y * 0.05;
    push_box(mesh, rest, Vec3::new(wide, 0.1, 0.05), SEAT);
    for along in [0.2, 0.26, 0.32] {
        let (_, up) = keel_and_rim(along);
        let strap = Vec3::new(half_wide(along) * size.x * 1.6, 0.012, 0.03);
        push_box(mesh, at(along, 0.0, up), strap, SEAT);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_kayak_is_closed_and_as_large_as_it_says() {
        let size = Vec3::new(0.62, 0.34, 4.4);
        let mut mesh = MeshData::default();
        push_kayak(&mut mesh, size, 0.0, [0.8, 0.3, 0.1, 1.0]);
        let reach = |axis: usize| {
            let of = mesh.positions.iter().map(|at| at[axis]);
            of.fold((f32::MAX, f32::MIN), |(low, high), v| {
                (low.min(v), high.max(v))
            })
        };
        let (low, high) = reach(0);
        assert!((high - low - size.x).abs() < 0.03, "{low} {high}");
        let (low, high) = reach(2);
        assert!((high - low - size.z).abs() < 0.01, "{low} {high}");
        assert!(reach(1).0 >= -1e-4);
        assert!(mesh.indices.len() / 3 < 700, "{}", mesh.indices.len() / 3);
    }
}
