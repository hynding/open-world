//! Landmarks: places built by hand, in place of what the map has there.
//!
//! The map knows a landmark as an outline and a height. A
//! [`LandmarkModel`] is what it really looks like, made of pieces, and a
//! [`PlacedLandmark`] is one put down in the world. The viewer draws it and
//! the server makes it solid, so both are given the same list, and both
//! leave out of the tiles the blocks it stands in place of.

use crate::PlacedWheel;
use ow_assembly::{Assembly, Piece, Train};
use ow_built::{BuiltTile, GeoPoint};
use ow_geo::{Geodetic, LocalFrame};
use ow_math::{DQuat, Quat, Transform, Vec3};
use std::sync::Arc;

/// A block of the map that something stands in place of.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Cleared {
    /// A point inside its outline.
    pub at: GeoPoint,
    /// A block that covers more than this is not the one meant, in square
    /// metres.
    pub most_m2: f64,
}

impl Cleared {
    /// The smallest block under a place, if it covers no more than
    /// `most_m2` square metres.
    pub fn at(place: Geodetic, most_m2: f64) -> Self {
        Self {
            at: GeoPoint::new(
                place.longitude_rad.to_degrees(),
                place.latitude_rad.to_degrees(),
            ),
            most_m2,
        }
    }
}

/// Leaves blocks out of a tile.
pub(crate) fn make_room(tile: &mut BuiltTile, cleared: &[Cleared]) {
    for block in cleared {
        tile.leave_out_building(block.at, block.most_m2);
    }
}

/// The blocks of the map that wheels and landmarks stand in place of.
pub(crate) fn cleared_by(wheels: &[PlacedWheel], landmarks: &[PlacedLandmark]) -> Vec<Cleared> {
    wheels
        .iter()
        .map(PlacedWheel::cleared)
        .chain(landmarks.iter().flat_map(|it| it.cleared.iter().copied()))
        .collect()
}

/// What a landmark is made of. Its own axes have Y up from the ground, its
/// front looks along -Z, and +X is on the right of someone looking out from
/// the front.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct LandmarkModel {
    /// What stands still.
    pub assembly: Assembly,
    /// The trains that run on it.
    pub trains: Vec<Train>,
}

impl LandmarkModel {
    /// Every piece that stands still, where it is on the landmark.
    pub fn pieces(&self) -> Vec<Piece> {
        self.assembly
            .parts()
            .iter()
            .zip(self.assembly.placed(&[]))
            .flat_map(|(part, placed)| {
                part.pieces
                    .iter()
                    .map(move |piece| piece.carried(placed.at, placed.rotation))
            })
            .collect()
    }

    /// How far its furthest piece reaches from its foot, in metres.
    pub fn reach_m(&self) -> f32 {
        self.pieces()
            .iter()
            .map(|piece| piece.center.length() + piece.extent_m() * 0.5)
            .fold(0.0, f32::max)
    }
}

/// A landmark and where it stands.
#[derive(Debug, Clone, PartialEq)]
pub struct PlacedLandmark {
    /// What it is called.
    pub name: String,
    /// The ground under its middle.
    pub foot: Geodetic,
    /// The compass direction its front looks, in radians.
    pub facing_rad: f64,
    /// What it is made of. Landmarks that are alike share one model.
    pub model: Arc<LandmarkModel>,
    /// The blocks of the map it stands in place of.
    pub cleared: Vec<Cleared>,
}

impl PlacedLandmark {
    /// Where something is in the world, given where it is on the model in
    /// metres and how it is turned there.
    pub fn place(&self, at: Vec3, rotation: Quat) -> Transform {
        let frame = LocalFrame::at(self.foot);
        let turn = frame.orientation() * DQuat::from_rotation_y(-self.facing_rad);
        Transform::from_translation(frame.origin + turn.rotate(at.as_dvec3()))
            .with_rotation(turn.as_quat() * rotation)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_assembly::{Connection, Part};
    use std::f64::consts::FRAC_PI_2;

    fn part(on: Option<usize>, at: Vec3) -> Part {
        Part {
            name: String::new(),
            on,
            at,
            connection: Connection::Fixed,
            pieces: vec![Piece::block(Vec3::Y, Vec3::ONE, [1.0; 4])],
        }
    }

    #[test]
    fn a_front_that_faces_east_looks_east() {
        let landmark = PlacedLandmark {
            name: "Test".to_owned(),
            foot: Geodetic::from_degrees(34.0, -118.5, 7.0),
            facing_rad: FRAC_PI_2,
            model: Arc::default(),
            cleared: Vec::new(),
        };
        let frame = LocalFrame::at(landmark.foot);
        let front = frame.to_local(landmark.place(-Vec3::Z * 5.0, Quat::IDENTITY).translation);
        assert!((front.x - 5.0).abs() < 1e-5, "{front:?}");
        // Someone looking out east has the south on their right.
        let right = frame.to_local(landmark.place(Vec3::X * 5.0, Quat::IDENTITY).translation);
        assert!((right.z - 5.0).abs() < 1e-5, "{right:?}");
    }

    #[test]
    fn pieces_are_carried_with_their_parts() {
        let model = LandmarkModel {
            assembly: Assembly::new(vec![part(None, Vec3::X), part(Some(0), Vec3::X * 2.0)])
                .unwrap(),
            trains: Vec::new(),
        };
        let pieces = model.pieces();
        assert_eq!(pieces[1].center, Vec3::new(3.0, 1.0, 0.0));
        assert!((model.reach_m() - (10.0_f32.sqrt() + 0.5)).abs() < 1e-5);
    }
}
