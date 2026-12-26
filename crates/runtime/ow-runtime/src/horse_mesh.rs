//! Horses, drawn from smooth tubes: a body with a saddle on it, and four legs of two
//! parts each that step as fast as the horse goes.

use crate::primitives::{push_box, shade};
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

/// A ring of a tube in the plane down the middle: its height, how far behind the
/// middle it is, half its width and half its depth, in metres.
type Ring = (f32, f32, f32, f32);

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

/// A part of a leg, which hangs from its joint.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum LegPart {
    /// A foreleg from the shoulder to the knee.
    Foreleg,
    /// A foreleg from the knee to the hoof.
    ForeCannon,
    /// A hind leg from the hip to the hock.
    HindLeg,
    /// A hind leg from the hock to the hoof.
    HindCannon,
}

/// Where the forelegs and the hind legs hang on the trunk: how high, how far behind the
/// middle and how far aside, in metres.
const SHOULDER_M: Vec3 = Vec3::new(0.14, 1.12, -0.43);
const HIP_M: Vec3 = Vec3::new(0.15, 1.16, 0.6);
/// Where the knee and the hock are from there, in metres.
const KNEE_M: Vec3 = Vec3::new(0.0, -0.57, 0.0);
const HOCK_M: Vec3 = Vec3::new(0.0, -0.62, 0.12);

impl LegPart {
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

/// One of the legs: whether it is a hind one, which side it is on, and when in a stride
/// it is set down at a walk, at a trot and at a gallop, as a share of the stride.
const LEGS: [(bool, f32, [f32; 3]); 4] = [
    (true, -1.0, [0.0, 0.0, 0.0]),
    (false, -1.0, [0.25, 0.5, 0.45]),
    (true, 1.0, [0.5, 0.5, 0.12]),
    (false, 1.0, [0.75, 1.0, 0.6]),
];
/// Between these speeds a walk becomes a trot, and a trot a gallop, in metres per second.
const TROTS_M_S: (f32, f32) = (2.1, 2.7);
const GALLOPS_M_S: (f32, f32) = (5.0, 6.5);
/// How long a stride is at a walk, a trot and a gallop, in metres.
const STRIDES_M: [f32; 3] = [1.7, 2.6, 5.6];
/// How far the legs swing at each, in radians each way.
const SWINGS_RAD: [f32; 3] = [0.36, 0.42, 0.68];
/// How far the knees bend as the legs come forward, in radians.
const BENDS_RAD: [f32; 3] = [0.7, 1.1, 1.35];
/// Slower than this the legs come to rest, in metres per second.
const STEPS_FROM_M_S: f32 = 0.8;

/// How far a horse going at `speed_m_s` is from a walk to a trot, and from there to a
/// gallop, each from 0 to 1.
fn gait(speed_m_s: f32) -> (f32, f32) {
    let share = |(from, to): (f32, f32)| ((speed_m_s - from) / (to - from)).clamp(0.0, 1.0);
    (share(TROTS_M_S), share(GALLOPS_M_S))
}

fn at_gait((trots, gallops): (f32, f32), [walk, trot, gallop]: [f32; 3]) -> f32 {
    let before = walk + (trot - walk) * trots;
    before + (gallop - before) * gallops
}

/// How long a stride of all four legs is at a speed, in metres.
pub(crate) fn horse_stride_m(speed_m_s: f32) -> f32 {
    at_gait(gait(speed_m_s), STRIDES_M)
}

/// Where the parts of the legs of a horse of `size` are, from the ground under its
/// middle, `strides` into its way at `speed_m_s`.
pub(crate) fn horse_legs(size: Vec3, strides: f32, speed_m_s: f32) -> [(LegPart, Transform); 8] {
    let gait = gait(speed_m_s);
    let moves = (speed_m_s / STEPS_FROM_M_S).clamp(0.0, 1.0);
    let swing_rad = at_gait(gait, SWINGS_RAD) * moves;
    let bend_rad = at_gait(gait, BENDS_RAD) * moves;
    let scale = Vec3::new(
        size.x / MADE_AT_M.x,
        size.y / MADE_AT_M.y,
        size.z / MADE_AT_M.z,
    );
    let mut legs = [(LegPart::Foreleg, Transform::IDENTITY); 8];
    for ((is_hind, side, set_down), parts) in LEGS.into_iter().zip(legs.chunks_mut(2)) {
        let turn = (strides - at_gait(gait, set_down)) * TAU;
        // Forward when it is set down, and coming forward again in the second half.
        let swung_rad = swing_rad * turn.cos();
        let bent_rad = bend_rad * (-turn.sin()).max(0.0);
        let (joint, down, upper, lower) = if is_hind {
            (HIP_M, HOCK_M, LegPart::HindLeg, LegPart::HindCannon)
        } else {
            (SHOULDER_M, KNEE_M, LegPart::Foreleg, LegPart::ForeCannon)
        };
        let joint = Vec3::new(joint.x * side, joint.y, joint.z);
        // A turn about X takes what hangs down towards -Z, which is ahead.
        let upper_turned = Quat::from_rotation_x(swung_rad + bent_rad * 0.4);
        let lower_turned = Quat::from_rotation_x(swung_rad - bent_rad * 0.8);
        let knee = joint + upper_turned.rotate(down);
        let placed = |at: Vec3, rotation: Quat| Transform {
            translation: at.mul_elements(scale).as_dvec3(),
            rotation,
            scale,
        };
        if let [first, second] = parts {
            *first = (upper, placed(joint, upper_turned));
            *second = (lower, placed(knee, lower_turned));
        }
    }
    legs
}

/// Adds the body of a horse of `size` that stands on the ground at `floor`, with its
/// saddle and bridle and without its legs.
pub(crate) fn push_horse(mesh: &mut MeshData, size: Vec3, floor: f32, coat: [f32; 4]) {
    let from = mesh.positions.len();
    let dark = shade(coat, 0.3);
    push_tube(mesh, &TRUNK, coat);
    push_tube(mesh, &NECK, coat);
    push_tube(mesh, &HEAD, coat);
    push_tube(mesh, &MANE, dark);
    push_tube(mesh, &TAIL, dark);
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
        // The cheek strap, a rein to the withers and a stirrup on its leather.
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
    // The noseband, the cloth, and the saddle: low in the middle, with a horn before.
    push_tube(
        mesh,
        &[(1.7, -1.135, 0.082, 0.1), (1.67, -1.15, 0.078, 0.094)],
        LEATHER,
    );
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
        Vec3::new(0.0, 1.66, -0.24),
        Vec3::new(0.05, 0.12, 0.05),
        LEATHER,
    );
    // Stretched to its size, and set on the ground.
    let scale = Vec3::new(
        size.x / MADE_AT_M.x,
        size.y / MADE_AT_M.y,
        size.z / MADE_AT_M.z,
    );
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

/// Adds a tube through rings in the plane down the middle of the horse, each across the
/// way it goes there. Both ends are closed and all of it is smooth.
fn push_tube(mesh: &mut MeshData, rings: &[Ring], color: [f32; 4]) {
    let base = mesh.positions.len() as u32;
    let middle = |ring: &Ring| Vec3::new(0.0, ring.0, ring.1);
    let mut vertex = |at: Vec3, normal: Vec3| {
        mesh.positions.push([at.x, at.y, at.z]);
        mesh.normals.push([normal.x, normal.y, normal.z]);
        mesh.colors.push(color);
    };
    let along = |index: usize| {
        let before = &rings[index.saturating_sub(1)];
        let after = &rings[(index + 1).min(rings.len() - 1)];
        let way = middle(after) - middle(before);
        let far = way.length().max(1e-4);
        let widens = ((after.2 + after.3) - (before.2 + before.3)) * 0.5 / far;
        (way * (1.0 / far), widens)
    };
    for (index, ring) in rings.iter().enumerate() {
        let (way, widens) = along(index);
        let across = way.cross(Vec3::X).normalize_or(Vec3::Y);
        let (wide, deep) = (ring.2, ring.3);
        for corner in 0..SIDES {
            let (sin, cos) = (corner as f32 / SIDES as f32 * TAU).sin_cos();
            let out = (Vec3::X * (cos * deep) + across * (sin * wide)).normalize_or(Vec3::Y);
            vertex(
                middle(ring) + Vec3::X * (cos * wide) + across * (sin * deep),
                (out - way * widens).normalize_or(out),
            );
        }
    }
    let last = rings.len() - 1;
    for (index, out) in [(0, -1.0), (last, 1.0)] {
        let way = along(index).0 * out;
        vertex(
            middle(&rings[index]) + way * (rings[index].2.min(rings[index].3) * 0.35),
            way,
        );
    }
    let sides = SIDES as u32;
    let near = base + last as u32 * sides;
    let ends = near + sides;
    for corner in 0..sides {
        let next = (corner + 1) % sides;
        for ring in 0..last as u32 {
            let (a, b) = (base + ring * sides + corner, base + ring * sides + next);
            let (c, d) = (a + sides, b + sides);
            mesh.indices.extend([a, b, c, b, d, c]);
        }
        mesh.indices.extend([ends, base + next, base + corner]);
        mesh.indices.extend([ends + 1, near + corner, near + next]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
        let top = body.positions.iter().map(|at| at[1]).fold(0.0, f32::max);
        let ahead = body.positions.iter().map(|at| -at[2]).fold(0.0, f32::max);
        assert!((top - 2.15).abs() < 0.05, "{top} m high");
        assert!((ahead - 1.25).abs() < 0.05, "{ahead} m ahead");
        for part in [
            LegPart::Foreleg,
            LegPart::ForeCannon,
            LegPart::HindLeg,
            LegPart::HindCannon,
        ] {
            faces_out(&part.mesh([0.3, 0.2, 0.1, 1.0]));
        }
    }

    /// Where the hooves are, from the ground under the horse.
    fn hooves(strides: f32, speed_m_s: f32) -> Vec<Vec3> {
        horse_legs(MADE_AT_M, strides, speed_m_s)
            .iter()
            .filter(|(part, _)| matches!(part, LegPart::ForeCannon | LegPart::HindCannon))
            .map(|(part, at)| {
                at.translation.as_vec3() + at.rotation.rotate(Vec3::Y * -part.reach_m())
            })
            .collect()
    }

    #[test]
    fn it_stands_on_four_hooves_and_steps_with_them_at_every_gait() {
        for hoof in hooves(0.3, 0.0) {
            assert!(hoof.y.abs() < 0.01, "{hoof:?}");
        }
        for speed_m_s in [1.7, 3.9, 13.0] {
            let mut swings_m = [0.0_f32; 4];
            for step in 0..40 {
                let now = hooves(step as f32 / 40.0, speed_m_s);
                let next = hooves(step as f32 / 40.0 + 0.01, speed_m_s);
                for ((now, next), swings_m) in now.iter().zip(&next).zip(&mut swings_m) {
                    assert!((-0.02..0.8).contains(&now.y), "{now:?} at {speed_m_s}");
                    *swings_m = swings_m.max(now.z.abs());
                    // What goes forward is off the ground.
                    assert!(next.z > now.z - 0.004 || now.y > 0.01, "{now:?} {next:?}");
                }
            }
            assert!(swings_m.iter().all(|far_m| *far_m > 0.6), "{swings_m:?}");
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
