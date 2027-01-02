//! Big wheels put down in the world.
//!
//! The server turns them and the viewer draws them, so both are given the
//! same list. Where the map has a plain block standing in for the wheel,
//! both leave the block out.

use crate::landmarks::Cleared;
use ow_assembly::WheelShape;
use ow_geo::{Geodetic, LocalFrame};
use ow_math::{DQuat, Quat, Transform, Vec3};

/// A building that covers more than this is not a block standing in for a
/// wheel, in square metres.
const BLOCK_MOST_M2: f64 = 400.0;

/// A big wheel and where it stands.
#[derive(Debug, Clone, PartialEq)]
pub struct PlacedWheel {
    /// What it is called.
    pub name: String,
    /// The ground under the middle of its axle.
    pub foot: Geodetic,
    /// The compass direction its axle points, in radians.
    pub facing_rad: f64,
    /// Its size and colours.
    pub shape: WheelShape,
}

impl PlacedWheel {
    /// Where something is in the world, given where it is from the foot of
    /// the wheel in metres (X along the wheel, Y up, Z along the axle) and
    /// how it is turned there.
    pub fn place(&self, at: Vec3, rotation: Quat) -> Transform {
        let frame = LocalFrame::at(self.foot);
        let turn = frame.orientation() * DQuat::from_rotation_y(-self.facing_rad);
        Transform::from_translation(frame.origin + turn.rotate(at.as_dvec3()))
            .with_rotation(turn.as_quat() * rotation)
    }

    /// The block of the map it stands in place of.
    pub(crate) fn cleared(&self) -> Cleared {
        Cleared::at(self.foot, BLOCK_MOST_M2)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn placed() -> PlacedWheel {
        PlacedWheel {
            name: "Test wheel".to_owned(),
            foot: Geodetic::from_degrees(34.0, -118.5, 7.0),
            facing_rad: std::f64::consts::FRAC_PI_2,
            shape: WheelShape::default(),
        }
    }

    #[test]
    fn a_wheel_whose_axle_points_east_stands_north_and_south() {
        let wheel = placed();
        let frame = LocalFrame::at(wheel.foot);
        let along = wheel.place(Vec3::X * 3.0, Quat::IDENTITY);
        let local = frame.to_local(along.translation);
        assert!((local.z.abs() - 3.0).abs() < 1e-5, "{local:?}");
        let up = wheel.place(Vec3::Y * 5.0, Quat::IDENTITY);
        assert!((Geodetic::from_ecef(up.translation).height_m - 12.0).abs() < 1e-3);
    }
}
