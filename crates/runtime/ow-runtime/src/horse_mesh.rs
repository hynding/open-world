//! Horses, drawn from smooth tubes: a body with a saddle on it, and four legs of two
//! parts each that step as fast as the horse goes.

use crate::beasts::{Motion, Stride, Way, hangs, leaps};
use crate::primitives::{push_box, shade};
use crate::tube::{self, Ring, Tube};
use ow_math::{Quat, Transform, Vec3};
use ow_port_render::MeshData;
use std::f32::consts::TAU;

/// The size all of it is made at, in metres: how wide, how high and how long.
const MADE_AT_M: Vec3 = Vec3::new(0.6, 2.15, 2.45);
/// How high the seat of the saddle is, as a share of the height.
pub(crate) const HORSE_SEAT_UP_SHARE: f32 = 0.735;
/// How far before its middle the seat is, as a share of the length.
pub(crate) const HORSE_SEAT_AHEAD_SHARE: f32 = 0.02;

/// How many corners a tube has round it.
const SIDES: usize = 14;
const LEATHER: [f32; 4] = [0.09, 0.035, 0.015, 1.0];
const CLOTH: [f32; 4] = [0.35, 0.05, 0.05, 1.0];
const HOOF: [f32; 4] = [0.05, 0.042, 0.035, 1.0];
const EYE: [f32; 4] = [0.008, 0.007, 0.007, 1.0];

/// The trunk from the chest to the rump.
const TRUNK: [Ring; 9] = [
    (1.17, -0.66, 0.05, 0.08),
    (1.18, -0.62, 0.15, 0.2),
    (1.2, -0.48, 0.22, 0.28),
    (1.21, -0.25, 0.26, 0.31),
    (1.19, 0.05, 0.29, 0.31),
    (1.21, 0.35, 0.28, 0.3),
    (1.26, 0.58, 0.27, 0.28),
    (1.25, 0.76, 0.2, 0.22),
    (1.23, 0.86, 0.07, 0.1),
];
/// The neck from the shoulders to behind the ears.
const NECK: [Ring; 5] = [
    (1.24, -0.4, 0.17, 0.27),
    (1.42, -0.57, 0.13, 0.22),
    (1.63, -0.73, 0.1, 0.165),
    (1.82, -0.86, 0.085, 0.13),
    (1.95, -0.94, 0.07, 0.09),
];
/// The head from the poll to the lips.
const HEAD: [Ring; 6] = [
    (1.99, -0.9, 0.05, 0.05),
    (1.95, -0.97, 0.095, 0.13),
    (1.83, -1.06, 0.1, 0.135),
    (1.68, -1.14, 0.07, 0.09),
    (1.57, -1.19, 0.06, 0.07),
    (1.51, -1.21, 0.045, 0.05),
];
/// The mane down the back of the neck, and the tail.
const MANE: [Ring; 5] = [
    (2.01, -0.98, 0.02, 0.05),
    (1.97, -0.85, 0.035, 0.07),
    (1.83, -0.75, 0.035, 0.09),
    (1.65, -0.59, 0.035, 0.09),
    (1.5, -0.4, 0.02, 0.05),
];
const TAIL: [Ring; 6] = [
    (1.34, 0.82, 0.03, 0.03),
    (1.29, 0.93, 0.05, 0.05),
    (1.12, 1.0, 0.065, 0.065),
    (0.88, 1.02, 0.075, 0.075),
    (0.65, 1.0, 0.055, 0.055),
    (0.5, 0.98, 0.015, 0.015),
];

/// A part that moves by itself, hanging from its joint.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum HorsePart {
    /// A foreleg from the shoulder to the knee.
    Foreleg,
    /// A foreleg from the knee to the hoof.
    ForeCannon,
    /// A hind leg from the hip to the hock.
    HindLeg,
    /// A hind leg from the hock to the hoof.
    HindCannon,
    /// The neck with the head, the mane and the bridle on it.
    Neck,
    Tail,
}

/// Where the forelegs and the hind legs hang on the trunk: how high, how far behind the
/// middle and how far aside, in metres.
const SHOULDER_M: Vec3 = Vec3::new(0.14, 1.12, -0.43);
const HIP_M: Vec3 = Vec3::new(0.15, 1.16, 0.6);
/// Where the knee and the hock are from there, in metres.
const KNEE_M: Vec3 = Vec3::new(0.0, -0.57, 0.0);
const HOCK_M: Vec3 = Vec3::new(0.0, -0.62, 0.12);

/// Where the neck and the tail turn, in metres.
const NECK_AT_M: Vec3 = Vec3::new(0.0, 1.36, -0.36);
const TAIL_AT_M: Vec3 = Vec3::new(0.0, 1.34, 0.82);

/// A horse that goes slower than this hardly moves but its legs, in metres per second.
const MOVES_FROM_M_S: f32 = 0.8;
/// How far its body goes up and down with each step at a walk, a trot and a gallop, in metres.
const BOBS_M: [f32; 3] = [0.012, 0.035, 0.0];
/// How far a gallop takes it up and down, in metres, and how far its nose goes up and down, in
/// radians.
const GALLOPS: (f32, f32) = (0.12, 0.07);
/// How far its head nods with each step at each, how far down and out the neck is carried, and
/// how far the tail is, in radians.
const NODS_RAD: [f32; 3] = [0.055, 0.015, 0.13];
const STRETCHES_RAD: [f32; 3] = [0.06, 0.02, 0.26];
const TAIL_RAD: [f32; 3] = [0.05, 0.2, 0.75];
/// How far its neck goes up and down as it stands and breathes, and its tail from side to side.
const BREATHES_RAD: f32 = 0.018;
const SWISHES_RAD: f32 = 0.22;

impl HorsePart {
    /// The part, hanging down from its joint at the origin, on a horse with this coat.
    pub(crate) fn mesh(self, coat: [f32; 4]) -> MeshData {
        let mut mesh = MeshData::default();
        let sock = shade(coat, 0.45);
        match self {
            Self::Foreleg => push_tube(
                &mut mesh,
                &[
                    (0.12, 0.0, 0.05, 0.1),
                    (0.0, 0.0, 0.085, 0.13),
                    (-0.18, 0.0, 0.075, 0.1),
                    (-0.4, 0.0, 0.05, 0.06),
                    (-0.57, 0.0, 0.045, 0.05),
                    (-0.61, 0.0, 0.035, 0.04),
                ],
                coat,
            ),
            Self::HindLeg => push_tube(
                &mut mesh,
                &[
                    (0.14, 0.0, 0.06, 0.12),
                    (0.0, 0.0, 0.1, 0.2),
                    (-0.2, -0.01, 0.09, 0.16),
                    (-0.42, 0.06, 0.055, 0.08),
                    (-0.62, 0.12, 0.045, 0.06),
                    (-0.67, 0.12, 0.035, 0.045),
                ],
                coat,
            ),
            Self::Neck => {
                push_neck(&mut mesh, coat);
                hang(&mut mesh, NECK_AT_M);
            }
            Self::Tail => {
                push_tube(&mut mesh, &TAIL, shade(coat, 0.3));
                hang(&mut mesh, TAIL_AT_M);
            }
            Self::ForeCannon | Self::HindCannon => {
                let long_m = self.reach_m();
                push_tube(
                    &mut mesh,
                    &[
                        (0.04, 0.0, 0.035, 0.04),
                        (0.0, 0.0, 0.044, 0.05),
                        (-0.12, 0.0, 0.033, 0.037),
                        (-long_m + 0.2, 0.0, 0.032, 0.036),
                        (-long_m + 0.14, -0.005, 0.042, 0.048),
                        (-long_m + 0.07, -0.03, 0.036, 0.042),
                    ],
                    sock,
                );
                push_tube(
                    &mut mesh,
                    &[
                        (-long_m + 0.09, -0.035, 0.045, 0.05),
                        (-long_m + 0.02, -0.05, 0.06, 0.07),
                    ],
                    HOOF,
                );
            }
        }
        mesh
    }

    /// How far the bottom of the hoof is under the knee or the hock, in metres.
    fn reach_m(self) -> f32 {
        match self {
            Self::ForeCannon => SHOULDER_M.y + KNEE_M.y,
            _ => HIP_M.y + HOCK_M.y,
        }
    }
}

/// Moves a part so that its joint is at the origin.
fn hang(mesh: &mut MeshData, from: Vec3) {
    for [x, y, z] in &mut mesh.positions {
        (*x, *y, *z) = (*x - from.x, *y - from.y, *z - from.z);
    }
}

/// Whether each leg is a hind one, and which side it is on.
const LEGS: [(bool, f32); 4] = [(true, -1.0), (false, -1.0), (true, 1.0), (false, 1.0)];

/// How a horse strides at a speed in metres per second.
fn stride(speed_m_s: f32) -> Stride {
    Stride::of(Way::Gallops, HIP_M.y, speed_m_s)
}

/// How long a stride of all four legs is at a speed, in metres.
pub(crate) fn horse_stride_m(speed_m_s: f32) -> f32 {
    stride(speed_m_s).long_m
}

fn scale_of(size: Vec3) -> Vec3 {
    Vec3::new(
        size.x / MADE_AT_M.x,
        size.y / MADE_AT_M.y,
        size.z / MADE_AT_M.z,
    )
}

/// How long the legs of a horse of `size` are, and where its feet are as it stands, from the
/// ground under its middle: the hind and the fore one of the left side, then those of the right,
/// in metres.
pub(crate) fn horse_feet(size: Vec3) -> (f32, [Vec3; 4]) {
    let scale = scale_of(size);
    let homes = LEGS.map(|(is_hind, side)| {
        let (joint, bend) = if is_hind {
            (HIP_M, HOCK_M)
        } else {
            (SHOULDER_M, KNEE_M)
        };
        Vec3::new(joint.x * side, 0.0, joint.z + bend.z).mul_elements(scale)
    });
    (HIP_M.y * scale.y, homes)
}

/// Where the whole of a horse is, from where it is said to be: over its feet, up and down with
/// its steps, and its nose up and down in a gallop.
pub(crate) fn horse_posed(size: Vec3, motion: &Motion) -> Transform {
    let stride = stride(motion.speed_m_s);
    let (leg_m, _) = horse_feet(size);
    let moves = (motion.speed_m_s / MOVES_FROM_M_S).min(1.0);
    let (leaps, tips) = leaps(Way::Gallops, motion.strides);
    let bobs = (motion.strides * 2.0 * TAU).cos() * stride.at(BOBS_M);
    let up_m = (leaps - 0.5) * GALLOPS.0 * stride.gallops + bobs * moves;
    let lower_m = motion.paces.lowers_m(Way::Gallops, &stride, leg_m);
    let tips_rad = tips * GALLOPS.1 * stride.gallops;
    motion.paces.rides(up_m - lower_m, tips_rad)
}

/// Where the parts of a horse of `size` are that move by themselves, on its body.
pub(crate) fn horse_parts(size: Vec3, motion: &Motion) -> [(HorsePart, Transform); 10] {
    let stride = stride(motion.speed_m_s);
    let scale = scale_of(size);
    let placed = |at: Vec3, rotation: Quat| Transform {
        translation: at.mul_elements(scale).as_dvec3(),
        rotation,
        scale,
    };
    let moves = (motion.speed_m_s / MOVES_FROM_M_S).min(1.0);
    // The head goes down with each step of a walk, hardly at a trot, and with the body at a
    // gallop.
    let walks = (motion.strides * 2.0 * TAU).cos() * moves * stride.at(NODS_RAD);
    let gallops = leaps(Way::Gallops, motion.strides).1 * stride.gallops * NODS_RAD[2];
    let nods = walks * (1.0 - stride.gallops) - gallops + BREATHES_RAD * motion.wave(0.21);
    // It carries its neck lower and further out the faster it goes.
    let neck = Quat::from_rotation_x(nods - stride.at(STRETCHES_RAD) * moves);
    let swishes = Quat::from_rotation_y(SWISHES_RAD * motion.wave(0.31).powi(3))
        * Quat::from_rotation_z(SWISHES_RAD * 0.5 * (motion.strides * TAU).sin() * moves);
    let tail = swishes * Quat::from_rotation_x(-stride.at(TAIL_RAD) * moves);
    let mut parts = [(HorsePart::Foreleg, Transform::IDENTITY); 10];
    parts[8] = (HorsePart::Neck, placed(NECK_AT_M, neck));
    parts[9] = (HorsePart::Tail, placed(TAIL_AT_M, tail));
    let rides = horse_posed(size, motion);
    let (leg_m, homes) = horse_feet(size);
    for ((index, (is_hind, side)), parts) in LEGS.into_iter().enumerate().zip(parts.chunks_mut(2)) {
        let (joint, down, upper, lower) = if is_hind {
            (HIP_M, HOCK_M, HorsePart::HindLeg, HorsePart::HindCannon)
        } else {
            (
                SHOULDER_M,
                KNEE_M,
                HorsePart::Foreleg,
                HorsePart::ForeCannon,
            )
        };
        let joint = Vec3::new(joint.x * side, joint.y, joint.z);
        let sole = motion.paces.sole(index, &rides, leg_m, &stride, 0.0);
        let sole = sole.unwrap_or(homes[index]);
        let sole = Vec3::new(sole.x / scale.x, sole.y / scale.y, sole.z / scale.z);
        let lower_m = joint.y + down.y;
        let (upper_turned, lower_turned) = hangs(sole - joint, (-down.y, down.z), lower_m, is_hind);
        let knee = joint + upper_turned.rotate(down);
        if let [first, second] = parts {
            *first = (upper, placed(joint, upper_turned));
            *second = (lower, placed(knee, lower_turned));
        }
    }
    parts
}

/// Adds the neck and the head, with the bridle, at the size they are made at.
fn push_neck(mesh: &mut MeshData, coat: [f32; 4]) {
    push_tube(mesh, &NECK, coat);
    push_tube(mesh, &HEAD, coat);
    push_tube(mesh, &MANE, shade(coat, 0.3));
    for side in [-1.0, 1.0] {
        // Ears, eyes and nostrils.
        push_tube(
            mesh,
            &[
                (2.0, -0.93, 0.03, 0.025),
                (2.07, -0.94, 0.024, 0.018),
                (2.13, -0.95, 0.005, 0.005),
            ]
            .map(|ring: Ring| ring),
            coat,
        );
        let ear_from = mesh.positions.len() - (SIDES * 3 + 2);
        for position in &mut mesh.positions[ear_from..] {
            position[0] += side * 0.055;
        }
        push_box(
            mesh,
            Vec3::new(side * 0.093, 1.86, -1.08),
            Vec3::new(0.025, 0.04, 0.045),
            EYE,
        );
        push_box(
            mesh,
            Vec3::new(side * 0.045, 1.57, -1.25),
            Vec3::new(0.03, 0.03, 0.02),
            EYE,
        );
        // The cheek strap, and a rein to the withers.
        push_box(
            mesh,
            Vec3::new(side * 0.098, 1.79, -1.06),
            Vec3::new(0.012, 0.3, 0.02),
            LEATHER,
        );
        push_strap(
            mesh,
            Vec3::new(side * 0.075, 1.62, -1.15),
            Vec3::new(side * 0.13, 1.62, -0.33),
        );
    }
    // The noseband.
    push_tube(
        mesh,
        &[(1.7, -1.135, 0.082, 0.1), (1.67, -1.15, 0.078, 0.094)],
        LEATHER,
    );
}

/// Adds the body of a horse of `size` that stands on the ground at `floor`, with its
/// saddle and without what moves by itself.
pub(crate) fn push_horse(mesh: &mut MeshData, size: Vec3, floor: f32, coat: [f32; 4]) {
    let from = mesh.positions.len();
    push_tube(mesh, &TRUNK, coat);
    for side in [-1.0, 1.0] {
        // A stirrup on its leather.
        push_strap(
            mesh,
            Vec3::new(side * 0.29, 1.4, -0.04),
            Vec3::new(side * 0.35, 0.93, -0.1),
        );
        push_box(
            mesh,
            Vec3::new(side * 0.36, 0.9, -0.1),
            Vec3::new(0.12, 0.025, 0.06),
            LEATHER,
        );
    }
    // The cloth, and the saddle: low in the middle, with a horn before.
    push_tube(
        mesh,
        &[
            (1.235, -0.3, 0.27, 0.32),
            (1.215, 0.0, 0.3, 0.325),
            (1.225, 0.36, 0.292, 0.315),
        ],
        CLOTH,
    );
    push_tube(
        mesh,
        &[
            (1.36, -0.25, 0.2, 0.25),
            (1.33, -0.17, 0.235, 0.25),
            (1.29, -0.02, 0.27, 0.27),
            (1.31, 0.14, 0.25, 0.27),
            (1.37, 0.24, 0.2, 0.26),
            (1.38, 0.28, 0.14, 0.22),
        ],
        LEATHER,
    );
    push_box(
        mesh,
        Vec3::new(0.0, 1.59, -0.18),
        Vec3::new(0.05, 0.12, 0.05),
        LEATHER,
    );
    // Stretched to its size, and set on the ground.
    let scale = scale_of(size);
    for [x, y, z] in &mut mesh.positions[from..] {
        (*x, *y, *z) = (*x * scale.x, *y * scale.y + floor, *z * scale.z);
    }
}

/// Adds a thin strap from one place to another.
fn push_strap(mesh: &mut MeshData, from: Vec3, to: Vec3) {
    const HALF_M: f32 = 0.009;
    let along = (to - from).normalize_or(Vec3::Y);
    let across = along.cross(Vec3::X).normalize_or(Vec3::Y);
    let base = mesh.positions.len() as u32;
    let corners = [
        across * HALF_M,
        Vec3::X * HALF_M,
        across * -HALF_M,
        Vec3::X * -HALF_M,
    ];
    for end in [from, to] {
        for corner in corners {
            let at = end + corner;
            let normal = corner.normalize_or(Vec3::Y);
            mesh.positions.push([at.x, at.y, at.z]);
            mesh.normals.push([normal.x, normal.y, normal.z]);
            mesh.colors.push(LEATHER);
        }
    }
    for side in 0..4 {
        let next = (side + 1) % 4;
        let (a, b) = (base + side, base + next);
        let (c, d) = (a + 4, b + 4);
        mesh.indices.extend([a, c, b, b, c, d]);
    }
}

/// Adds a tube of one colour.
fn push_tube(mesh: &mut MeshData, rings: &[Ring], color: [f32; 4]) {
    let tube = Tube {
        rings,
        sides: SIDES,
        moved: Vec3::ZERO,
    };
    tube::push_tube(mesh, tube, |_, _| color);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::beasts::steps_along;
    use ow_session::{NetId, StandIn};

    /// Checks that the triangles of a mesh face the way its normals do.
    fn faces_out(mesh: &MeshData) {
        assert_eq!(mesh.validate(), Ok(()));
        let at = |index: &u32| Vec3::from_array(mesh.positions[*index as usize]);
        let normal = |index: &u32| Vec3::from_array(mesh.normals[*index as usize]);
        for [a, b, c] in mesh.indices.as_chunks::<3>().0 {
            let face = (at(b) - at(a)).cross(at(c) - at(a));
            let out = normal(a) + normal(b) + normal(c);
            assert!(
                face.dot(out) >= -1e-6,
                "{:?} {:?} {:?} {out:?}",
                at(a),
                at(b),
                at(c)
            );
        }
    }

    #[test]
    fn a_horse_is_as_large_as_it_is_said_and_faces_out() {
        let mut body = MeshData::default();
        push_horse(&mut body, MADE_AT_M, 0.0, [0.3, 0.2, 0.1, 1.0]);
        faces_out(&body);
        let neck = HorsePart::Neck.mesh([0.3, 0.2, 0.1, 1.0]);
        let neck = neck.positions.iter();
        let neck: Vec<Vec3> = neck.map(|at| Vec3::from_array(*at) + NECK_AT_M).collect();
        let top = neck.iter().map(|at| at.y).fold(0.0, f32::max);
        let ahead = neck.iter().map(|at| -at.z).fold(0.0, f32::max);
        assert!((top - 2.15).abs() < 0.05, "{top} m high");
        assert!((ahead - 1.25).abs() < 0.05, "{ahead} m ahead");
        for part in [
            HorsePart::Foreleg,
            HorsePart::ForeCannon,
            HorsePart::HindLeg,
            HorsePart::HindCannon,
            HorsePart::Neck,
            HorsePart::Tail,
        ] {
            faces_out(&part.mesh([0.3, 0.2, 0.1, 1.0]));
        }
    }

    #[test]
    fn it_stands_on_four_hooves_and_steps_with_them_at_every_gait() {
        let hooves = |motion: &Motion| {
            let parts = horse_parts(MADE_AT_M, motion);
            let hoof = |index: usize| {
                let (part, at) = parts[index];
                at.translation.as_vec3() + at.rotation.rotate(Vec3::Y * -part.reach_m())
            };
            let body = horse_posed(MADE_AT_M, motion);
            ([hoof(1), hoof(3), hoof(5), hoof(7)], body)
        };
        for hoof in hooves(&Motion::new(NetId(1))).0 {
            assert!(hoof.y.abs() < 0.01, "{hoof:?}");
        }
        for speed_m_s in [1.5, 3.9, 11.0] {
            let horse = (StandIn::Horse, MADE_AT_M);
            let (low_m, high_m, slid) = steps_along(horse, speed_m_s, hooves);
            assert!(low_m > -0.03 && high_m < 0.8, "{low_m} to {high_m} m");
            assert!(high_m > 0.05, "{high_m} at {speed_m_s}");
            assert!(slid < 0.06, "it slides {slid} of its way at {speed_m_s}");
        }
    }

    #[test]
    fn it_strides_out_further_the_faster_it_goes() {
        let strides = [1.7, 3.9, 13.0].map(horse_stride_m);
        assert!(
            strides[0] < strides[1] && strides[1] < strides[2],
            "{strides:?}"
        );
    }
}
