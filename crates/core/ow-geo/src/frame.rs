//! A flat frame touching the Earth at one point.

use crate::Geodetic;
use ow_math::{DQuat, DVec3};

/// A local frame whose origin is a point on or near the Earth: +X points
/// east, +Y points up and -Z points north, matching the convention that
/// cameras and vehicles face -Z. Gameplay near the origin can treat the
/// ground as flat in this frame.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LocalFrame {
    /// The origin in Earth-centred, Earth-fixed metres.
    pub origin: DVec3,
    /// The unit vector pointing east at the origin.
    pub east: DVec3,
    /// The unit vector pointing up at the origin.
    pub up: DVec3,
    /// The unit vector pointing north at the origin.
    pub north: DVec3,
}

impl LocalFrame {
    /// The frame at a latitude, longitude and height.
    pub fn at(position: Geodetic) -> Self {
        let (sin_lat, cos_lat) = position.latitude_rad.sin_cos();
        let (sin_lon, cos_lon) = position.longitude_rad.sin_cos();
        Self {
            origin: position.to_ecef(),
            east: DVec3::new(-sin_lon, cos_lon, 0.0),
            up: position.up(),
            north: DVec3::new(-sin_lat * cos_lon, -sin_lat * sin_lon, cos_lat),
        }
    }

    /// The frame at a point given in Earth-centred metres.
    pub fn at_ecef(ecef: DVec3) -> Self {
        let mut frame = Self::at(Geodetic::from_ecef(ecef));
        frame.origin = ecef;
        frame
    }

    /// Converts a point in this frame (east, up, south) to Earth-centred metres.
    #[inline]
    pub fn to_world(&self, local: DVec3) -> DVec3 {
        self.origin + self.direction_to_world(local)
    }

    /// Converts a direction in this frame to the Earth-centred frame.
    #[inline]
    pub fn direction_to_world(&self, local: DVec3) -> DVec3 {
        self.east * local.x + self.up * local.y - self.north * local.z
    }

    /// Converts a point in Earth-centred metres to this frame.
    #[inline]
    pub fn to_local(&self, ecef: DVec3) -> DVec3 {
        self.direction_to_local(ecef - self.origin)
    }

    /// Converts a direction in the Earth-centred frame to this frame.
    #[inline]
    pub fn direction_to_local(&self, world: DVec3) -> DVec3 {
        DVec3::new(
            world.dot(self.east),
            world.dot(self.up),
            -world.dot(self.north),
        )
    }

    /// The rotation that turns this frame's axes into Earth-centred ones, for
    /// placing a model that was built with +Y up.
    pub fn orientation(&self) -> DQuat {
        DQuat::from_basis(self.east, self.up, self.north * -1.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pier() -> Geodetic {
        Geodetic::from_degrees(34.0086, -118.4986, 0.0)
    }

    #[test]
    fn axes_are_orthonormal_and_right_handed() {
        let frame = LocalFrame::at(pier());
        for axis in [frame.east, frame.up, frame.north] {
            assert!((axis.length() - 1.0).abs() < 1.0e-12);
        }
        assert!(frame.east.dot(frame.up).abs() < 1.0e-12);
        assert!(frame.east.dot(frame.north).abs() < 1.0e-12);
        // East cross up is south in a right-handed frame with north along -Z.
        assert!(
            frame
                .east
                .cross(frame.up)
                .approx_eq(frame.north * -1.0, 1.0e-12)
        );
    }

    #[test]
    fn points_round_trip_through_the_frame() {
        let frame = LocalFrame::at(pier());
        let local = DVec3::new(120.0, 35.0, -900.0);
        let world = frame.to_world(local);
        assert!(frame.to_local(world).approx_eq(local, 1.0e-6));
    }

    #[test]
    fn north_in_the_frame_increases_latitude() {
        let frame = LocalFrame::at(pier());
        let north_of = Geodetic::from_ecef(frame.to_world(DVec3::new(0.0, 0.0, -1000.0)));
        let east_of = Geodetic::from_ecef(frame.to_world(DVec3::new(1000.0, 0.0, 0.0)));
        assert!(north_of.latitude_rad > pier().latitude_rad);
        assert!((north_of.longitude_rad - pier().longitude_rad).abs() < 1.0e-9);
        assert!(east_of.longitude_rad > pier().longitude_rad);
    }

    #[test]
    fn the_orientation_matches_the_axes() {
        let frame = LocalFrame::at(pier());
        let rotation = frame.orientation();
        assert!(rotation.rotate(DVec3::X).approx_eq(frame.east, 1.0e-9));
        assert!(rotation.rotate(DVec3::Y).approx_eq(frame.up, 1.0e-9));
        assert!(
            rotation
                .rotate(DVec3::Z)
                .approx_eq(frame.north * -1.0, 1.0e-9)
        );
    }
}
