//! Position, rotation and scale of an object in the world.

use crate::{DMat4, DVec3, Quat, Vec3};

/// Where an object is, which way it faces and how large it is.
///
/// The position is 64-bit metres so it stays exact anywhere on the planet. The
/// rotation and scale are 32-bit because they never grow with distance.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Transform {
    /// Position in metres.
    pub translation: DVec3,
    /// Orientation.
    pub rotation: Quat,
    /// Scale factor along each local axis (unitless).
    pub scale: Vec3,
}

impl Default for Transform {
    fn default() -> Self {
        Self::IDENTITY
    }
}

impl Transform {
    /// The transform that changes nothing.
    pub const IDENTITY: Self = Self {
        translation: DVec3::ZERO,
        rotation: Quat::IDENTITY,
        scale: Vec3::ONE,
    };

    /// A transform at `translation` with no rotation and unit scale.
    pub const fn from_translation(translation: DVec3) -> Self {
        Self {
            translation,
            rotation: Quat::IDENTITY,
            scale: Vec3::ONE,
        }
    }

    /// The same transform with a new rotation.
    pub const fn with_rotation(mut self, rotation: Quat) -> Self {
        self.rotation = rotation;
        self
    }

    /// The same transform with a new scale.
    pub const fn with_scale(mut self, scale: Vec3) -> Self {
        self.scale = scale;
        self
    }

    /// The same transform turned so that local -Z points at `target`.
    pub fn looking_at(mut self, target: DVec3, up: Vec3) -> Self {
        let forward = (target - self.translation).as_vec3();
        self.rotation = Quat::look_to(forward, up);
        self
    }

    /// The direction local -Z points in, which is forward for cameras and vehicles.
    pub fn forward(&self) -> Vec3 {
        self.rotation.rotate(-Vec3::Z)
    }

    /// The direction local +X points in.
    pub fn right(&self) -> Vec3 {
        self.rotation.rotate(Vec3::X)
    }

    /// The direction local +Y points in.
    pub fn up(&self) -> Vec3 {
        self.rotation.rotate(Vec3::Y)
    }

    /// Maps a point from this object's local space into world space.
    pub fn transform_point(&self, local: Vec3) -> DVec3 {
        self.translation
            + self
                .rotation
                .rotate(local.mul_elements(self.scale))
                .as_dvec3()
    }

    /// The same transform with its position measured from `origin`, ready to be
    /// narrowed to 32 bits for a renderer.
    pub fn relative_to(&self, origin: DVec3) -> Self {
        Self {
            translation: self.translation - origin,
            ..*self
        }
    }

    /// The transform as a 64-bit matrix.
    pub fn to_matrix(&self) -> DMat4 {
        DMat4::from_scale_rotation_translation(
            self.scale.as_dvec3(),
            self.rotation.as_dquat(),
            self.translation,
        )
    }

    /// Interpolates position and scale linearly and rotation spherically.
    pub fn interpolate(&self, other: &Self, t: f32) -> Self {
        Self {
            translation: self.translation.lerp(other.translation, f64::from(t)),
            rotation: self.rotation.slerp(other.rotation, t),
            scale: self.scale.lerp(other.scale, t),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn looking_at_faces_the_target() {
        let t = Transform::from_translation(DVec3::new(0.0, 0.0, 10.0))
            .looking_at(DVec3::ZERO, Vec3::Y);
        assert!(t.forward().approx_eq(-Vec3::Z, 1e-6));
        assert!(t.up().approx_eq(Vec3::Y, 1e-6));
    }

    #[test]
    fn transform_point_matches_the_matrix() {
        let t = Transform::from_translation(DVec3::new(6_378_137.0, 12.0, -4.0))
            .with_rotation(Quat::from_yaw_pitch_roll(0.3, 0.1, -0.2))
            .with_scale(Vec3::new(2.0, 3.0, 4.0));
        let local = Vec3::new(1.0, -2.0, 0.5);
        let direct = t.transform_point(local);
        let by_matrix = t.to_matrix().transform_point(local.as_dvec3());
        assert!(direct.approx_eq(by_matrix, 1e-5));
    }

    #[test]
    fn relative_to_keeps_far_positions_exact() {
        let origin = DVec3::new(-2_500_000.0, -4_650_000.0, 3_560_000.0);
        let t = Transform::from_translation(origin + DVec3::new(0.25, 0.5, 0.125));
        assert_eq!(
            t.relative_to(origin).translation.as_vec3(),
            Vec3::new(0.25, 0.5, 0.125)
        );
    }

    #[test]
    fn interpolate_reaches_both_ends() {
        let a = Transform::IDENTITY;
        let b = Transform::from_translation(DVec3::new(10.0, 0.0, 0.0))
            .with_rotation(Quat::from_rotation_y(1.0));
        assert!(
            a.interpolate(&b, 0.0)
                .translation
                .approx_eq(a.translation, 1e-12)
        );
        assert!(
            a.interpolate(&b, 1.0)
                .translation
                .approx_eq(b.translation, 1e-12)
        );
        assert!(
            a.interpolate(&b, 0.5)
                .translation
                .approx_eq(DVec3::new(5.0, 0.0, 0.0), 1e-12)
        );
    }
}
