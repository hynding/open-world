//! Unit quaternions for rotations.

use crate::{DVec3, Vec3};
use std::ops::Mul;

macro_rules! quat_type {
    ($(#[$doc:meta])* $name:ident, $scalar:ty, $vec3:ident) => {
        $(#[$doc])*
        #[derive(Debug, Clone, Copy, PartialEq)]
        pub struct $name {
            /// The vector part, X.
            pub x: $scalar,
            /// The vector part, Y.
            pub y: $scalar,
            /// The vector part, Z.
            pub z: $scalar,
            /// The scalar part.
            pub w: $scalar,
        }

        impl Default for $name {
            fn default() -> Self { Self::IDENTITY }
        }

        impl $name {
            /// The rotation that changes nothing.
            pub const IDENTITY: Self = Self { x: 0.0, y: 0.0, z: 0.0, w: 1.0 };

            /// Builds a quaternion from raw components. The caller keeps it unit length.
            pub const fn from_xyzw(x: $scalar, y: $scalar, z: $scalar, w: $scalar) -> Self {
                Self { x, y, z, w }
            }

            /// A rotation of `angle` radians about `axis`. A zero axis gives the identity.
            pub fn from_axis_angle(axis: $vec3, angle: $scalar) -> Self {
                match axis.try_normalize() {
                    Some(a) => {
                        let (s, c) = (angle * 0.5).sin_cos();
                        Self { x: a.x * s, y: a.y * s, z: a.z * s, w: c }
                    }
                    None => Self::IDENTITY,
                }
            }

            /// A rotation of `angle` radians about the X axis.
            pub fn from_rotation_x(angle: $scalar) -> Self { Self::from_axis_angle($vec3::X, angle) }
            /// A rotation of `angle` radians about the Y axis.
            pub fn from_rotation_y(angle: $scalar) -> Self { Self::from_axis_angle($vec3::Y, angle) }
            /// A rotation of `angle` radians about the Z axis.
            pub fn from_rotation_z(angle: $scalar) -> Self { Self::from_axis_angle($vec3::Z, angle) }
            /// The shortest turn that takes straight up, +Y, to a unit direction that points
            /// upward too: how something stands on ground with that normal.
            pub fn leaning_to(up: $vec3) -> Self {
                let axis = $vec3::Y.cross(up);
                let sin = axis.length();
                if sin < 1e-6 {
                    return Self::IDENTITY;
                }
                Self::from_axis_angle(axis.normalize_or($vec3::X), sin.min(1.0).asin())
            }

            /// The shortest turn that takes the direction `from` to the direction `to`. None at
            /// all where either is no direction.
            pub fn between(from: $vec3, to: $vec3) -> Self {
                let (Some(from), Some(to)) = (from.try_normalize(), to.try_normalize()) else {
                    return Self::default();
                };
                let cos = from.dot(to);
                if cos < -0.999_999 {
                    // Half a turn, about anything across it.
                    return Self::from_axis_angle(from.any_orthonormal(), (-1.0 as $scalar).acos());
                }
                let across = from.cross(to);
                Self::from_xyzw(across.x, across.y, across.z, 1.0 + cos).normalize()
            }

            /// Yaw about Y, then pitch about X, then roll about Z, in radians.
            /// This is the order a camera or vehicle uses in a Y-up frame.
            pub fn from_yaw_pitch_roll(yaw: $scalar, pitch: $scalar, roll: $scalar) -> Self {
                Self::from_rotation_y(yaw) * Self::from_rotation_x(pitch) * Self::from_rotation_z(roll)
            }

            /// The rotation whose local axes are the given orthonormal, right-handed
            /// basis vectors.
            pub fn from_basis(x_axis: $vec3, y_axis: $vec3, z_axis: $vec3) -> Self {
                let (m00, m01, m02) = (x_axis.x, y_axis.x, z_axis.x);
                let (m10, m11, m12) = (x_axis.y, y_axis.y, z_axis.y);
                let (m20, m21, m22) = (x_axis.z, y_axis.z, z_axis.z);
                let trace = m00 + m11 + m22;
                let q = if trace > 0.0 {
                    let s = (trace + 1.0).sqrt() * 2.0;
                    Self { w: 0.25 * s, x: (m21 - m12) / s, y: (m02 - m20) / s, z: (m10 - m01) / s }
                } else if m00 > m11 && m00 > m22 {
                    let s = (1.0 + m00 - m11 - m22).sqrt() * 2.0;
                    Self { w: (m21 - m12) / s, x: 0.25 * s, y: (m01 + m10) / s, z: (m02 + m20) / s }
                } else if m11 > m22 {
                    let s = (1.0 + m11 - m00 - m22).sqrt() * 2.0;
                    Self { w: (m02 - m20) / s, x: (m01 + m10) / s, y: 0.25 * s, z: (m12 + m21) / s }
                } else {
                    let s = (1.0 + m22 - m00 - m11).sqrt() * 2.0;
                    Self { w: (m10 - m01) / s, x: (m02 + m20) / s, y: (m12 + m21) / s, z: 0.25 * s }
                };
                q.normalize()
            }

            /// The rotation that points local -Z along `forward` with local +Y as close
            /// to `up` as possible. Falls back to the identity when `forward` has no direction.
            pub fn look_to(forward: $vec3, up: $vec3) -> Self {
                let Some(f) = forward.try_normalize() else { return Self::IDENTITY };
                let back = -f;
                let right = up.cross(back).try_normalize().unwrap_or_else(|| back.any_orthonormal());
                let true_up = back.cross(right);
                Self::from_basis(right, true_up, back)
            }

            /// The dot product of the two quaternions as four component vectors.
            pub fn dot(self, o: Self) -> $scalar {
                self.x * o.x + self.y * o.y + self.z * o.z + self.w * o.w
            }

            /// The same rotation scaled back to unit length. A degenerate quaternion
            /// becomes the identity.
            pub fn normalize(self) -> Self {
                let len = self.dot(self).sqrt();
                if len > <$scalar>::EPSILON && len.is_finite() {
                    Self { x: self.x / len, y: self.y / len, z: self.z / len, w: self.w / len }
                } else {
                    Self::IDENTITY
                }
            }

            /// The opposite rotation, for a unit quaternion.
            pub fn inverse(self) -> Self {
                Self { x: -self.x, y: -self.y, z: -self.z, w: self.w }
            }

            /// Rotates a vector.
            pub fn rotate(self, v: $vec3) -> $vec3 {
                let u = $vec3::new(self.x, self.y, self.z);
                let t = u.cross(v) * 2.0;
                v + t * self.w + u.cross(t)
            }

            /// Spherical interpolation towards `other` by the fraction `t`, along the
            /// shorter arc.
            pub fn slerp(self, other: Self, t: $scalar) -> Self {
                let mut cos = self.dot(other);
                let mut end = other;
                if cos < 0.0 {
                    cos = -cos;
                    end = Self { x: -other.x, y: -other.y, z: -other.z, w: -other.w };
                }
                if cos > 0.9995 {
                    return Self {
                        x: self.x + (end.x - self.x) * t,
                        y: self.y + (end.y - self.y) * t,
                        z: self.z + (end.z - self.z) * t,
                        w: self.w + (end.w - self.w) * t,
                    }
                    .normalize();
                }
                let theta = cos.acos();
                let sin = theta.sin();
                let a = ((1.0 - t) * theta).sin() / sin;
                let b = (t * theta).sin() / sin;
                Self {
                    x: self.x * a + end.x * b,
                    y: self.y * a + end.y * b,
                    z: self.z * a + end.z * b,
                    w: self.w * a + end.w * b,
                }
            }

            /// The angle in radians between this rotation and `other`.
            pub fn angle_between(self, other: Self) -> $scalar {
                2.0 * self.dot(other).abs().min(1.0).acos()
            }

            /// The components as `[x, y, z, w]`.
            pub const fn to_array(self) -> [$scalar; 4] {
                [self.x, self.y, self.z, self.w]
            }

            /// Builds from `[x, y, z, w]`.
            pub const fn from_array(a: [$scalar; 4]) -> Self {
                Self { x: a[0], y: a[1], z: a[2], w: a[3] }
            }
        }

        impl Mul for $name {
            type Output = Self;
            /// Composes rotations: `a * b` applies `b` first, then `a`.
            fn mul(self, o: Self) -> Self {
                Self {
                    x: self.w * o.x + self.x * o.w + self.y * o.z - self.z * o.y,
                    y: self.w * o.y - self.x * o.z + self.y * o.w + self.z * o.x,
                    z: self.w * o.z + self.x * o.y - self.y * o.x + self.z * o.w,
                    w: self.w * o.w - self.x * o.x - self.y * o.y - self.z * o.z,
                }
            }
        }

        impl Mul<$vec3> for $name {
            type Output = $vec3;
            fn mul(self, v: $vec3) -> $vec3 { self.rotate(v) }
        }
    };
}

quat_type!(
    /// A 32-bit rotation.
    Quat,
    f32,
    Vec3
);
quat_type!(
    /// A 64-bit rotation.
    DQuat,
    f64,
    DVec3
);

impl DQuat {
    /// Narrows to 32 bits.
    pub fn as_quat(self) -> Quat {
        Quat::from_xyzw(self.x as f32, self.y as f32, self.z as f32, self.w as f32)
    }
}

impl Quat {
    /// Widens to 64 bits.
    pub fn as_dquat(self) -> DQuat {
        DQuat::from_xyzw(
            f64::from(self.x),
            f64::from(self.y),
            f64::from(self.z),
            f64::from(self.w),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::SeededRng;
    use std::f64::consts::{FRAC_PI_2, PI};

    fn random_quat(rng: &mut SeededRng) -> DQuat {
        let axis = DVec3::new(
            rng.range(-1.0, 1.0),
            rng.range(-1.0, 1.0),
            rng.range(-1.0, 1.0),
        );
        DQuat::from_axis_angle(axis, rng.range(-PI, PI))
    }

    #[test]
    fn leaning_takes_up_to_the_normal_of_the_ground() {
        for normal in [
            DVec3::new(0.5, 1.0, 0.0),
            DVec3::new(-0.2, 1.0, 0.7),
            DVec3::Y,
        ] {
            let normal = normal.normalize_or(DVec3::Y);
            let up = DQuat::leaning_to(normal).rotate(DVec3::Y);
            assert!(up.approx_eq(normal, 1e-12), "{up:?} for {normal:?}");
        }
    }

    #[test]
    fn the_shortest_turn_goes_from_one_direction_to_the_other() {
        let mut rng = SeededRng::new(5);
        for _ in 0..200 {
            let [from, to] = [0, 1].map(|_| random_quat(&mut rng).rotate(DVec3::X));
            let turn = DQuat::between(from * 3.0, to);
            assert!(turn.rotate(from).approx_eq(to, 1e-9), "{from:?} {to:?}");
            let about = DQuat::between(from, -from);
            assert!(about.rotate(from).approx_eq(-from, 1e-9));
        }
        assert_eq!(DQuat::between(DVec3::ZERO, DVec3::X), DQuat::IDENTITY);
    }

    #[test]
    fn rotation_about_y_turns_x_towards_minus_z() {
        let q = DQuat::from_rotation_y(FRAC_PI_2);
        assert!(q.rotate(DVec3::X).approx_eq(-DVec3::Z, 1e-12));
    }

    #[test]
    fn rotation_preserves_length_and_inverse_undoes_it() {
        let mut rng = SeededRng::new(11);
        for _ in 0..500 {
            let q = random_quat(&mut rng);
            let v = DVec3::new(
                rng.range(-9.0, 9.0),
                rng.range(-9.0, 9.0),
                rng.range(-9.0, 9.0),
            );
            let r = q.rotate(v);
            assert!((r.length() - v.length()).abs() < 1e-9);
            assert!(q.inverse().rotate(r).approx_eq(v, 1e-9));
        }
    }

    #[test]
    fn composition_matches_sequential_rotation() {
        let mut rng = SeededRng::new(12);
        for _ in 0..200 {
            let (a, b) = (random_quat(&mut rng), random_quat(&mut rng));
            let v = DVec3::new(1.0, 2.0, 3.0);
            assert!((a * b).rotate(v).approx_eq(a.rotate(b.rotate(v)), 1e-9));
        }
    }

    #[test]
    fn basis_round_trips_through_quaternion() {
        let mut rng = SeededRng::new(13);
        for _ in 0..500 {
            let q = random_quat(&mut rng);
            let back =
                DQuat::from_basis(q.rotate(DVec3::X), q.rotate(DVec3::Y), q.rotate(DVec3::Z));
            assert!(q.angle_between(back) < 1e-6);
        }
    }

    #[test]
    fn look_to_points_minus_z_along_forward() {
        let q = DQuat::look_to(DVec3::new(1.0, 0.0, 0.0), DVec3::Y);
        assert!(q.rotate(-DVec3::Z).approx_eq(DVec3::X, 1e-12));
        assert!(q.rotate(DVec3::Y).approx_eq(DVec3::Y, 1e-12));
        let straight_up = DQuat::look_to(DVec3::Y, DVec3::Y);
        assert!(straight_up.rotate(-DVec3::Z).approx_eq(DVec3::Y, 1e-9));
        assert_eq!(DQuat::look_to(DVec3::ZERO, DVec3::Y), DQuat::IDENTITY);
    }

    #[test]
    fn slerp_hits_both_ends_and_the_middle() {
        let a = DQuat::IDENTITY;
        let b = DQuat::from_rotation_y(1.0);
        assert!(a.slerp(b, 0.0).angle_between(a) < 1e-9);
        assert!(a.slerp(b, 1.0).angle_between(b) < 1e-9);
        assert!(a.slerp(b, 0.5).angle_between(DQuat::from_rotation_y(0.5)) < 1e-9);
    }
}
