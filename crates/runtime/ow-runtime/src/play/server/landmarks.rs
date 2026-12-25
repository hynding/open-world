//! The landmarks, made solid.
//!
//! A landmark near a player has a body that does not move, in the shape it
//! is drawn in, so that people, cars and props come up against it. One that
//! nobody is near has none.

use super::PlayServer;
use crate::pieces::pieces_mesh;
use crate::{PlacedLandmark, ServerContext};
use ow_math::{DVec3, Quat, Vec3};
use ow_port_physics::{BodyDesc, BodyId, BodyKind, ColliderDesc, PhysicsPort, Shape};

/// How near a player must come for a landmark to be made solid, and how
/// far everyone must be for it to be let go again, in metres from its foot.
const SOLID_WITHIN_M: f64 = 500.0;
const LET_GO_BEYOND_M: f64 = 700.0;
/// Pieces smaller than this in every direction are drawn and not solid, in
/// metres: letters, lamps, trim.
const SOLID_LEAST_M: f32 = 0.6;

/// One landmark and its body, while it has one.
struct Standing {
    placed: PlacedLandmark,
    foot: DVec3,
    body: Option<BodyId>,
    /// Whether making the body was tried since a player came near.
    tried: bool,
}

/// The landmarks of a session.
pub(super) struct Landmarks {
    standing: Vec<Standing>,
}

impl Landmarks {
    pub(super) fn new(landmarks: &[PlacedLandmark]) -> Self {
        Self {
            standing: landmarks
                .iter()
                .map(|placed| Standing {
                    placed: placed.clone(),
                    foot: placed.foot.to_ecef(),
                    body: None,
                    tried: false,
                })
                .collect(),
        }
    }
}

fn body_of(physics: &mut dyn PhysicsPort, landmark: &PlacedLandmark) -> Option<BodyId> {
    if !physics.capabilities().triangle_meshes {
        return None;
    }
    let pieces = landmark.model.pieces();
    let mesh = pieces_mesh(
        pieces
            .iter()
            .filter(|piece| piece.extent_m() >= SOLID_LEAST_M),
    );
    if mesh.indices.is_empty() {
        return None;
    }
    let body = physics
        .create_body(BodyDesc::new(
            BodyKind::Static,
            landmark.place(Vec3::ZERO, Quat::IDENTITY),
        ))
        .ok()?;
    let collider = ColliderDesc::new(Shape::TriangleMesh {
        vertices: mesh.positions,
        indices: mesh.indices,
    });
    if physics.add_collider(body, collider).is_err() {
        let _ = physics.remove_body(body);
        return None;
    }
    Some(body)
}

impl PlayServer {
    /// Makes the landmarks near players solid, and lets go of the rest.
    pub(super) fn step_landmarks(&mut self, context: &mut ServerContext<'_>) {
        for standing in &mut self.landmarks.standing {
            let nearest_m = self
                .players
                .values()
                .map(|player| player.place.to_ecef().distance(standing.foot))
                .fold(f64::INFINITY, f64::min);
            let physics = context.ports.physics.as_mut();
            if nearest_m < SOLID_WITHIN_M && !standing.tried {
                standing.tried = true;
                standing.body = body_of(physics, &standing.placed);
            } else if nearest_m > LET_GO_BEYOND_M && standing.tried {
                standing.tried = false;
                if let Some(body) = standing.body.take() {
                    // It was made here and is let go once, so this cannot
                    // name a body that is not there.
                    let _ = physics.remove_body(body);
                }
            }
        }
    }
}
