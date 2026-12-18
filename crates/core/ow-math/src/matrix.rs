//! Four by four matrices, stored by column.

use crate::{DQuat, DVec3, DVec4, Quat, Vec3, Vec4};
use std::ops::Mul;

macro_rules! mat4_type {
    ($(#[$doc:meta])* $name:ident, $scalar:ty, $vec3:ident, $vec4:ident, $quat:ident) => {
        $(#[$doc])*
        #[derive(Debug, Clone, Copy, PartialEq)]
        pub struct $name {
            /// The four columns, each `[x, y, z, w]`.
            pub cols: [[$scalar; 4]; 4],
        }

        impl Default for $name {
            fn default() -> Self { Self::IDENTITY }
        }

        impl $name {
            /// The matrix that changes nothing.
            pub const IDENTITY: Self = Self {
                cols: [[1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0], [0.0, 0.0, 1.0, 0.0], [0.0, 0.0, 0.0, 1.0]],
            };

            /// Builds a matrix from its columns.
            pub const fn from_cols(cols: [[$scalar; 4]; 4]) -> Self {
                Self { cols }
            }

            /// A matrix that scales, then rotates, then translates.
            pub fn from_scale_rotation_translation(scale: $vec3, rotation: $quat, translation: $vec3) -> Self {
                let x = rotation.rotate($vec3::X) * scale.x;
                let y = rotation.rotate($vec3::Y) * scale.y;
                let z = rotation.rotate($vec3::Z) * scale.z;
                Self {
                    cols: [
                        [x.x, x.y, x.z, 0.0],
                        [y.x, y.y, y.z, 0.0],
                        [z.x, z.y, z.z, 0.0],
                        [translation.x, translation.y, translation.z, 1.0],
                    ],
                }
            }

            /// A translation matrix.
            pub fn from_translation(t: $vec3) -> Self {
                Self::from_scale_rotation_translation($vec3::ONE, $quat::IDENTITY, t)
            }

            /// A right-handed view matrix for an eye at `eye` looking along `forward`.
            pub fn look_to_rh(eye: $vec3, forward: $vec3, up: $vec3) -> Self {
                let rotation = $quat::look_to(forward, up);
                Self::from_scale_rotation_translation($vec3::ONE, rotation, eye).inverse_rigid()
            }

            /// A right-handed perspective projection with depth running 0 at the near
            /// plane to 1 at the far plane.
            ///
            /// `fov_y` is the full vertical field of view in radians, `aspect` is width
            /// over height, and `near` and `far` are distances in metres.
            pub fn perspective_rh(fov_y: $scalar, aspect: $scalar, near: $scalar, far: $scalar) -> Self {
                let f = 1.0 / (fov_y * 0.5).tan();
                let range = near - far;
                Self {
                    cols: [
                        [f / aspect, 0.0, 0.0, 0.0],
                        [0.0, f, 0.0, 0.0],
                        [0.0, 0.0, far / range, -1.0],
                        [0.0, 0.0, near * far / range, 0.0],
                    ],
                }
            }

            /// Multiplies a four component vector.
            pub fn mul_vec4(&self, v: $vec4) -> $vec4 {
                let c = &self.cols;
                $vec4::new(
                    c[0][0] * v.x + c[1][0] * v.y + c[2][0] * v.z + c[3][0] * v.w,
                    c[0][1] * v.x + c[1][1] * v.y + c[2][1] * v.z + c[3][1] * v.w,
                    c[0][2] * v.x + c[1][2] * v.y + c[2][2] * v.z + c[3][2] * v.w,
                    c[0][3] * v.x + c[1][3] * v.y + c[2][3] * v.z + c[3][3] * v.w,
                )
            }

            /// Transforms a point, applying translation.
            pub fn transform_point(&self, p: $vec3) -> $vec3 {
                let r = self.mul_vec4($vec4::new(p.x, p.y, p.z, 1.0));
                $vec3::new(r.x, r.y, r.z)
            }

            /// Transforms a direction, ignoring translation.
            pub fn transform_vector(&self, v: $vec3) -> $vec3 {
                let r = self.mul_vec4($vec4::new(v.x, v.y, v.z, 0.0));
                $vec3::new(r.x, r.y, r.z)
            }

            /// Projects a point and divides by `w`, giving normalised device
            /// coordinates. Returns `None` for a point on the camera plane.
            pub fn project_point(&self, p: $vec3) -> Option<$vec3> {
                let r = self.mul_vec4($vec4::new(p.x, p.y, p.z, 1.0));
                if r.w.abs() <= <$scalar>::EPSILON { None } else { Some($vec3::new(r.x / r.w, r.y / r.w, r.z / r.w)) }
            }

            /// The inverse of a matrix made only of rotation and translation.
            pub fn inverse_rigid(&self) -> Self {
                let c = &self.cols;
                let t = $vec3::new(c[3][0], c[3][1], c[3][2]);
                let rows = [
                    $vec3::new(c[0][0], c[0][1], c[0][2]),
                    $vec3::new(c[1][0], c[1][1], c[1][2]),
                    $vec3::new(c[2][0], c[2][1], c[2][2]),
                ];
                Self {
                    cols: [
                        [rows[0].x, rows[1].x, rows[2].x, 0.0],
                        [rows[0].y, rows[1].y, rows[2].y, 0.0],
                        [rows[0].z, rows[1].z, rows[2].z, 0.0],
                        [-rows[0].dot(t), -rows[1].dot(t), -rows[2].dot(t), 1.0],
                    ],
                }
            }

            /// The matrix as sixteen values, column by column.
            pub fn to_cols_array(&self) -> [$scalar; 16] {
                let mut out = [0.0; 16];
                for (i, col) in self.cols.iter().enumerate() {
                    out[i * 4..i * 4 + 4].copy_from_slice(col);
                }
                out
            }
        }

        impl Mul for $name {
            type Output = Self;
            /// Composes transforms: `a * b` applies `b` first, then `a`.
            fn mul(self, o: Self) -> Self {
                let mut cols = [[0.0; 4]; 4];
                for (i, col) in cols.iter_mut().enumerate() {
                    let v = self.mul_vec4($vec4::from_array(o.cols[i]));
                    *col = v.to_array();
                }
                Self { cols }
            }
        }
    };
}

mat4_type!(
    /// A 32-bit four by four matrix.
    Mat4,
    f32,
    Vec3,
    Vec4,
    Quat
);
mat4_type!(
    /// A 64-bit four by four matrix.
    DMat4,
    f64,
    DVec3,
    DVec4,
    DQuat
);

#[cfg(test)]
mod tests {
    use super::*;
    use std::f64::consts::FRAC_PI_2;

    #[test]
    fn scale_rotation_translation_applies_in_that_order() {
        let m = DMat4::from_scale_rotation_translation(
            DVec3::splat(2.0),
            DQuat::from_rotation_y(FRAC_PI_2),
            DVec3::new(10.0, 0.0, 0.0),
        );
        assert!(
            m.transform_point(DVec3::X)
                .approx_eq(DVec3::new(10.0, 0.0, -2.0), 1e-12)
        );
        assert!(
            m.transform_vector(DVec3::X)
                .approx_eq(DVec3::new(0.0, 0.0, -2.0), 1e-12)
        );
    }

    #[test]
    fn rigid_inverse_undoes_the_transform() {
        let m = DMat4::from_scale_rotation_translation(
            DVec3::ONE,
            DQuat::from_yaw_pitch_roll(0.4, -0.2, 0.9),
            DVec3::new(5.0, -3.0, 8.0),
        );
        let p = DVec3::new(1.0, 2.0, 3.0);
        assert!(
            m.inverse_rigid()
                .transform_point(m.transform_point(p))
                .approx_eq(p, 1e-12)
        );
        let identity = m * m.inverse_rigid();
        for (a, b) in identity
            .to_cols_array()
            .iter()
            .zip(DMat4::IDENTITY.to_cols_array())
        {
            assert!((a - b).abs() < 1e-12);
        }
    }

    #[test]
    fn perspective_maps_near_to_zero_and_far_to_one() {
        let p = DMat4::perspective_rh(1.0, 16.0 / 9.0, 0.5, 1000.0);
        let near = p.project_point(DVec3::new(0.0, 0.0, -0.5)).unwrap();
        let far = p.project_point(DVec3::new(0.0, 0.0, -1000.0)).unwrap();
        assert!(near.z.abs() < 1e-12);
        assert!((far.z - 1.0).abs() < 1e-9);
        assert_eq!(p.project_point(DVec3::ZERO), None);
    }

    #[test]
    fn look_to_puts_the_target_on_the_view_axis() {
        let eye = DVec3::new(0.0, 2.0, 5.0);
        let view = DMat4::look_to_rh(eye, DVec3::new(0.0, 0.0, -1.0), DVec3::Y);
        let seen = view.transform_point(DVec3::new(0.0, 2.0, -5.0));
        assert!(seen.approx_eq(DVec3::new(0.0, 0.0, -10.0), 1e-12));
    }
}
