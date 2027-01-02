//! Where a camera is, and what of the ground lies on a line from it.

use ow_geo::{Geodetic, LocalFrame};
use ow_math::DVec3;
use std::f64::consts::FRAC_PI_2;

/// The steepest a camera looks up or down, in radians.
pub const MAX_PITCH_RAD: f64 = 1.553;
/// How often a place on the ground is worked out again with the height of the
/// ground found there. The ground is far flatter than it is far away, so few are
/// needed.
const GROUND_LOOKS: u32 = 4;

/// Where a camera is and which way it looks.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CameraPose {
    /// The position; the height is above the ellipsoid, in metres.
    pub position: Geodetic,
    /// The compass direction looked along, in radians clockwise from north.
    pub heading_rad: f64,
    /// The angle above the horizon, in radians. Negative looks down.
    pub pitch_rad: f64,
}

impl CameraPose {
    /// A pose from degrees and metres.
    pub fn from_degrees(
        latitude_deg: f64,
        longitude_deg: f64,
        height_m: f64,
        heading_deg: f64,
        pitch_deg: f64,
    ) -> Self {
        Self {
            position: Geodetic::from_degrees(latitude_deg, longitude_deg, height_m),
            heading_rad: heading_deg.to_radians(),
            pitch_rad: pitch_deg.to_radians(),
        }
    }

    /// The unit direction looked along, in Earth-centred axes.
    pub fn forward(&self) -> DVec3 {
        LocalFrame::at(self.position)
            .direction_to_world(local_way(self.heading_rad, self.pitch_rad))
    }
}

/// The unit direction with a compass direction and an angle above the level, in a
/// local frame: east is +X, up is +Y and north is -Z there.
pub(crate) fn local_way(heading_rad: f64, pitch_rad: f64) -> DVec3 {
    DVec3::new(
        heading_rad.sin() * pitch_rad.cos(),
        pitch_rad.sin(),
        -heading_rad.cos() * pitch_rad.cos(),
    )
}

/// The place on the ground that a line from `from` along the unit vector `way`
/// comes to first, both Earth-centred. `ground_m` gives the height of the ground
/// at a latitude and longitude in radians; where it knows none the ground is
/// taken to be at the ellipsoid. `None` where the line passes the Earth by.
pub fn ground_at(
    from: DVec3,
    way: DVec3,
    ground_m: &dyn Fn(f64, f64) -> Option<f64>,
) -> Option<Geodetic> {
    let mut height_m = 0.0;
    let mut place = None;
    for _ in 0..GROUND_LOOKS {
        let at = Geodetic::from_ecef(meet(from, way, height_m)?);
        height_m = ground_m(at.latitude_rad, at.longitude_rad).unwrap_or(0.0);
        place = Some(Geodetic::new(at.latitude_rad, at.longitude_rad, height_m));
    }
    place
}

/// Where a line from `from` along the unit vector `way` first comes down to
/// `height_m` above the ellipsoid.
pub(crate) fn meet(from: DVec3, way: DVec3, height_m: f64) -> Option<DVec3> {
    // The Earth pulled out along its axis until it is a ball.
    let equator = Geodetic::new(0.0, 0.0, height_m).to_ecef().length();
    let pole = Geodetic::new(FRAC_PI_2, 0.0, height_m).to_ecef().length();
    let round = |v: DVec3| DVec3::new(v.x / equator, v.y / equator, v.z / pole);
    let (o, d) = (round(from), round(way));
    let (a, b, c) = (d.dot(d), o.dot(d), o.dot(o) - 1.0);
    let under = b * b - a * c;
    if under < 0.0 {
        return None;
    }
    let t = (-b - under.sqrt()) / a;
    (t > 0.0).then(|| from + way * t)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn straight_down_is_the_ground_under_the_camera_and_up_is_none() {
        let mut pose = CameraPose::from_degrees(34.0, -118.5, 5_000.0, 0.0, -90.0);
        let below = ground_at(pose.position.to_ecef(), pose.forward(), &|_, _| Some(120.0))
            .expect("the ground");
        assert!((below.latitude_deg() - 34.0).abs() < 1e-3);
        assert!((below.height_m - 120.0).abs() < 1e-9);
        pose.pitch_rad = 0.4;
        assert!(ground_at(pose.position.to_ecef(), pose.forward(), &|_, _| None).is_none());
    }
}
