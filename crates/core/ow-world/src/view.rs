//! Where the camera is and what it can see.

use ow_math::DVec3;

/// The camera, as the streaming rules need it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct View {
    /// The eye position in Earth-centred metres.
    pub position: DVec3,
    /// The unit direction the camera looks along.
    pub forward: DVec3,
    /// A direction that is up on screen; it need not be exactly
    /// perpendicular to `forward`.
    pub up: DVec3,
    /// The vertical field of view, in radians.
    pub fov_y_rad: f64,
    /// The width of the picture divided by its height.
    pub aspect_ratio: f64,
    /// The height of the picture, in pixels.
    pub viewport_height_px: f64,
}

impl View {
    /// How many pixels on screen an error of `error_m` metres covers when it
    /// is `distance_m` metres from the eye.
    pub fn screen_space_error_px(&self, error_m: f64, distance_m: f64) -> f64 {
        let distance = distance_m.max(1.0e-3);
        error_m * self.viewport_height_px / (2.0 * distance * (self.fov_y_rad / 2.0).tan())
    }

    /// Whether a sphere is at least partly inside the picture.
    pub fn sees_sphere(&self, center: DVec3, radius_m: f64) -> bool {
        self.frustum().sees_sphere(center, radius_m)
    }

    /// The space inside the picture.
    pub(crate) fn frustum(&self) -> Frustum {
        let forward = self.forward.normalize_or(DVec3::X);
        let right = forward
            .cross(self.up)
            .normalize_or(forward.any_orthonormal());
        let up = right.cross(forward);
        let half_vertical = self.fov_y_rad / 2.0;
        let half_horizontal = (half_vertical.tan() * self.aspect_ratio).atan();
        let (sin_h, cos_h) = half_horizontal.sin_cos();
        let (sin_v, cos_v) = half_vertical.sin_cos();
        Frustum {
            eye: self.position,
            planes: [
                right * cos_h + forward * sin_h,
                right * -cos_h + forward * sin_h,
                up * cos_v + forward * sin_v,
                up * -cos_v + forward * sin_v,
                forward,
            ],
        }
    }
}

/// The space inside the picture, for asking about many spheres.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Frustum {
    /// The eye, in Earth-centred metres.
    eye: DVec3,
    /// The inward-facing normals of the four side planes, then the plane
    /// through the eye facing forward.
    planes: [DVec3; 5],
}

impl Frustum {
    /// Whether a sphere is at least partly inside the picture.
    pub(crate) fn sees_sphere(&self, center: DVec3, radius_m: f64) -> bool {
        let to_center = center - self.eye;
        self.planes
            .iter()
            .all(|normal| normal.dot(to_center) > -radius_m)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn view() -> View {
        View {
            position: DVec3::new(10.0, 0.0, 0.0),
            forward: DVec3::new(0.0, 0.0, -1.0),
            up: DVec3::Y,
            fov_y_rad: 60.0_f64.to_radians(),
            aspect_ratio: 16.0 / 9.0,
            viewport_height_px: 1080.0,
        }
    }

    #[test]
    fn screen_error_falls_with_distance() {
        let view = view();
        let near = view.screen_space_error_px(1.0, 100.0);
        let far = view.screen_space_error_px(1.0, 200.0);
        assert!((near / far - 2.0).abs() < 1.0e-12);
        // One metre at 100 m with a 60 degree view on 1080 pixels.
        assert!((near - 9.353).abs() < 0.01, "{near}");
        assert!(view.screen_space_error_px(1.0, 0.0).is_finite());
    }

    #[test]
    fn spheres_are_seen_only_inside_the_picture() {
        let view = view();
        assert!(view.sees_sphere(DVec3::new(10.0, 0.0, -100.0), 1.0));
        assert!(
            !view.sees_sphere(DVec3::new(10.0, 0.0, 100.0), 1.0),
            "behind the camera"
        );
        assert!(
            !view.sees_sphere(DVec3::new(10.0, 500.0, -100.0), 1.0),
            "far above the picture"
        );
        assert!(
            view.sees_sphere(DVec3::new(10.0, 500.0, -100.0), 450.0),
            "big enough to reach in"
        );
        assert!(
            !view.sees_sphere(DVec3::new(400.0, 0.0, -100.0), 1.0),
            "off to the side"
        );
        assert!(
            view.sees_sphere(DVec3::new(10.0, 0.0, 5.0), 10.0),
            "the eye is inside it"
        );
    }
}
