//! Hands, whose fingers hang loose, lie flat or close round what is held.

use super::form::{PLAIN, push_form};
use super::mesh::{WHITE, push_blob};
use ow_math::{Quat, Vec3};
use ow_port_render::MeshData;

/// The middle of a hand, from the elbow, in metres.
const HAND: Vec3 = Vec3::new(0.0, -0.31, -0.006);
/// Where each finger begins ahead of the middle of the hand, how long it is and how thick, from
/// the first to the last, in metres.
const FINGERS_M: [(f32, f32, f32); 4] = [
    (-0.03, 0.074, 0.0092),
    (-0.0105, 0.084, 0.0095),
    (0.009, 0.078, 0.009),
    (0.0265, 0.06, 0.008),
];
/// How high over the middle of the hand the fingers begin, in metres.
const KNUCKLES_M: f32 = -0.004;
/// How high over the middle of the hand its wrist is, in metres.
const WRIST_M: f32 = 0.075;
/// How far a finger that hangs loose is bent from its knuckle to its tip, and how much further
/// each is than the one ahead of it, in radians.
const LOOSE_RAD: f32 = 0.55;
const LOOSE_MORE_RAD: f32 = 0.13;
/// How far one is bent that is closed round something, in radians, and how far from the middle
/// of what it holds its own middle is, in metres.
const CLOSED_RAD: f32 = 3.5;
const CLOSED_M: f32 = 0.0235;
/// How far the thumb leans across the palm, loose and closed, in radians.
const THUMB_LOOSE_RAD: f32 = 0.16;
const THUMB_CLOSED_RAD: f32 = 0.95;

/// What the fingers of a hand do.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum Fingers {
    /// They are straight, as on something flat.
    Straight,
    /// They hang a little bent, as those of a hand that does nothing.
    Loose,
    /// They are closed round something as thick as a handle.
    Closed,
}

/// A hand: what its fingers do and whether it is a left one.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct Hand {
    fingers: Fingers,
    is_left: bool,
}

impl Hand {
    /// A flat one, which is the same on both sides.
    pub(crate) const STRAIGHT: Self = Self {
        fingers: Fingers::Straight,
        is_left: false,
    };

    pub(super) fn new(fingers: Fingers, is_left: bool) -> Self {
        // A flat one is alike on both sides, and is made once.
        Self {
            fingers,
            is_left: is_left && fingers != Fingers::Straight,
        }
    }

    /// Adds a palm with four fingers and the thumb ahead of it, which hangs from the elbow with
    /// its palm towards the body.
    pub(super) fn push(self, mesh: &mut MeshData) {
        let (first_vertex, first_index) = (mesh.positions.len(), mesh.indices.len());
        let knuckles_m = HAND.y + KNUCKLES_M;
        push_form(
            mesh,
            (10, 2),
            &[
                (HAND.y + WRIST_M, HAND.z + 0.004, 0.02, 0.025),
                (HAND.y + 0.045, HAND.z, 0.0195, 0.034),
                (HAND.y + 0.015, HAND.z, 0.017, 0.0405),
                (knuckles_m - 0.004, HAND.z, 0.0135, 0.039),
            ],
            WHITE,
            |_| PLAIN,
        );
        let steps = if self.fingers == Fingers::Closed {
            3
        } else {
            1
        };
        for (number, (ahead_m, long_m, thick_m)) in FINGERS_M.into_iter().enumerate() {
            let ring = |share: f32, thick: f32| {
                // They are a little closer together at their tips.
                let back_m = HAND.z + ahead_m * (1.0 - 0.12 * share);
                let thick_m = thick_m * thick;
                (knuckles_m - long_m * share, back_m, thick_m, thick_m)
            };
            let rings = [
                ring(-0.1, 0.9),
                ring(0.2, 1.0),
                ring(0.5, 0.94),
                ring(0.8, 0.86),
                ring(1.0, 0.55),
            ];
            let from = mesh.positions.len();
            push_form(mesh, (6, steps), &rings, WHITE, |_| PLAIN);
            bend(mesh, from, knuckles_m, self.bent_per_m(number, long_m));
        }
        let from = mesh.positions.len();
        let thumb = HAND + Vec3::new(0.0, 0.016, -0.041);
        push_blob(mesh, thumb, Vec3::new(0.0105, 0.04, 0.0125), WHITE, |_| 1.0);
        let leans_rad = match self.fingers {
            Fingers::Straight => 0.0,
            Fingers::Loose => THUMB_LOOSE_RAD,
            Fingers::Closed => THUMB_CLOSED_RAD,
        };
        let root = thumb + Vec3::Y * 0.03;
        let leans = Quat::from_rotation_z(-leans_rad);
        each(mesh, from, |at, normal| {
            (root + leans.rotate(at - root), leans.rotate(normal))
        });
        if self.fingers == Fingers::Closed {
            // The palm lies against what is held, whose middle is where the hand's would be.
            let wrist_m = HAND.y + WRIST_M;
            each(mesh, first_vertex, |at, normal| {
                let share = ((wrist_m - at.y) / (wrist_m - knuckles_m)).clamp(0.0, 1.0);
                let out_m = CLOSED_M * share * share * (3.0 - 2.0 * share);
                (at + Vec3::X * out_m, normal)
            });
        }
        if self.is_left {
            each(mesh, first_vertex, |at, normal| {
                (
                    Vec3::new(-at.x, at.y, at.z),
                    Vec3::new(-normal.x, normal.y, normal.z),
                )
            });
            let new = mesh.indices.get_mut(first_index..).unwrap_or_default();
            for [_, b, c] in new.as_chunks_mut::<3>().0 {
                std::mem::swap(b, c);
            }
        }
    }

    /// How far a finger `long_m` metres long is bent, in radians for each metre of it.
    fn bent_per_m(self, number: usize, long_m: f32) -> f32 {
        match self.fingers {
            Fingers::Straight => 0.0,
            Fingers::Loose => (LOOSE_RAD + LOOSE_MORE_RAD * number as f32) / long_m,
            // A short one goes less far round.
            Fingers::Closed => (1.0 / CLOSED_M).min(CLOSED_RAD / long_m),
        }
    }
}

/// Puts each vertex from one on, and its normal, where `put` has them.
fn each(mesh: &mut MeshData, from: usize, put: impl Fn(Vec3, Vec3) -> (Vec3, Vec3)) {
    let own = mesh.positions.iter_mut().zip(&mut mesh.normals).skip(from);
    for (position, normal) in own {
        let (at, looks) = put(Vec3::from_array(*position), Vec3::from_array(*normal));
        (*position, *normal) = (at.to_array(), looks.to_array());
    }
}

/// Bends what hangs down from a height in metres in a round towards -X, by `per_m` radians for
/// each metre.
fn bend(mesh: &mut MeshData, from: usize, top_m: f32, per_m: f32) {
    if per_m <= 0.0 {
        return;
    }
    each(mesh, from, |at, normal| {
        let down_m = top_m - at.y;
        if down_m <= 0.0 {
            return (at, normal);
        }
        let turned_rad = down_m * per_m;
        let (sin, cos) = turned_rad.sin_cos();
        let middle = Vec3::new(-(1.0 - cos) / per_m, top_m - sin / per_m, at.z);
        let turned = Quat::from_rotation_z(-turned_rad);
        (
            middle + turned.rotate(Vec3::X * at.x),
            turned.rotate(normal),
        )
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn made(fingers: Fingers, is_left: bool) -> MeshData {
        let mut mesh = MeshData::default();
        Hand::new(fingers, is_left).push(&mut mesh);
        mesh
    }

    #[test]
    fn closed_fingers_go_round_a_handle_and_leave_it_room() {
        let mesh = made(Fingers::Closed, false);
        mesh.validate().unwrap();
        // The handle lies along the fore and aft of the hand, through its middle.
        let handle = (HAND.x, HAND.y + KNUCKLES_M);
        let low = mesh
            .positions
            .iter()
            .filter(|at| at[2] > -0.03 && at[1] < HAND.y + 0.005);
        let (mut nearest_m, mut beyond) = (f32::MAX, [false; 3]);
        for at in low {
            let (x, y) = (at[0] - handle.0, at[1] - handle.1);
            nearest_m = nearest_m.min(x.hypot(y));
            beyond[0] |= x > 0.02;
            beyond[1] |= y < -0.02;
            beyond[2] |= x < -0.02;
        }
        assert!((0.008..0.02).contains(&nearest_m), "{nearest_m}");
        assert_eq!(beyond, [true; 3]);
    }

    #[test]
    fn a_left_hand_is_a_right_one_in_a_mirror() {
        for fingers in [Fingers::Loose, Fingers::Closed] {
            let (left, right) = (made(fingers, true), made(fingers, false));
            assert_eq!(left.positions.len(), right.positions.len());
            let lowest = |mesh: &MeshData| {
                let all = mesh.positions.iter();
                all.fold(f32::MAX, |low, at| low.min(at[0]))
            };
            let (left_m, right_m) = (lowest(&left), lowest(&right));
            // Loose fingers hang towards the body, which is to the left of a right hand.
            let is_inward = right_m < left_m - 0.005;
            assert!(
                is_inward || fingers == Fingers::Closed,
                "{right_m} {left_m}"
            );
            for (left, right) in left.positions.iter().zip(&right.positions) {
                assert_eq!([-left[0], left[1], left[2]], *right);
            }
        }
        assert_eq!(
            made(Fingers::Straight, true),
            made(Fingers::Straight, false)
        );
    }
}
