//! The landmarks, made solid.
//!
//! A landmark near a player has a body that does not move, in the shape it
//! is drawn in, so that people, cars and props come up against it. One that
//! nobody is near has none.

use super::PlayServer;
use crate::pieces::pieces_mesh;
use crate::play::MakeTiles;
use crate::{LandmarkModel, PlacedLandmark, ServerContext};
use ow_math::{DVec3, Quat, Vec3};
use ow_port_physics::{BodyDesc, BodyId, BodyKind, ColliderDesc, PhysicsPort, Shape, ShapeMaker};
use ow_port_task::{TaskId, TaskOutput};
use std::sync::Arc;

/// How near a player must come for a landmark to be made solid, and how
/// far everyone must be for it to be let go again, in metres from its foot.
const SOLID_WITHIN_M: f64 = 500.0;
const LET_GO_BEYOND_M: f64 = 700.0;
/// Someone nearer than this, in metres, may be about to touch it: it is made
/// solid at once and not beside the tick.
const AT_ONCE_WITHIN_M: f64 = 200.0;
/// How soon a landmark's shape is worked out among the jobs that wait, larger
/// first: after the ground, before anything only looked at.
const MAKING_PRIORITY: f32 = 1.0e8;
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
    /// The job that is working its shape out.
    making: Option<TaskId>,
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
                    making: None,
                })
                .collect(),
        }
    }
}

/// The shape of a landmark to collide with. It takes a while to work out.
fn shape_of(model: &LandmarkModel, make_ready: &ShapeMaker) -> Option<Shape> {
    let pieces = model.pieces();
    let mesh = pieces_mesh(
        pieces
            .iter()
            .filter(|piece| piece.extent_m() >= SOLID_LEAST_M),
    );
    (!mesh.indices.is_empty()).then(|| {
        make_ready(Shape::TriangleMesh {
            vertices: mesh.positions,
            indices: mesh.indices,
        })
    })
}

fn body_of(
    physics: &mut dyn PhysicsPort,
    landmark: &PlacedLandmark,
    shape: Shape,
) -> Option<BodyId> {
    let body = physics
        .create_body(BodyDesc::new(
            BodyKind::Static,
            landmark.place(Vec3::ZERO, Quat::IDENTITY),
        ))
        .ok()?;
    if physics
        .add_collider(body, ColliderDesc::new(shape))
        .is_err()
    {
        let _ = physics.remove_body(body);
        return None;
    }
    Some(body)
}

impl PlayServer {
    /// Makes the landmarks near players solid, and lets go of the rest.
    /// `finished` holds the jobs that have ended and are not the ground's.
    pub(super) fn step_landmarks(
        &mut self,
        how: MakeTiles,
        finished: Vec<(TaskId, TaskOutput)>,
        context: &mut ServerContext<'_>,
    ) {
        let physics = context.ports.physics.as_mut();
        for (job, output) in finished {
            let made_for = self
                .landmarks
                .standing
                .iter_mut()
                .find(|standing| standing.making == Some(job));
            if let Some(standing) = made_for {
                standing.making = None;
                standing.body = output
                    .downcast::<Option<Shape>>()
                    .ok()
                    .and_then(|shape| *shape)
                    .and_then(|shape| body_of(physics, &standing.placed, shape));
            }
        }
        let solid = physics.capabilities().triangle_meshes;
        let beside = how == MakeTiles::AsTheyCome && !context.ports.task.capabilities().runs_inline;
        for standing in &mut self.landmarks.standing {
            let nearest_m = self
                .players
                .values()
                .map(|player| player.place.to_ecef().distance(standing.foot))
                .fold(f64::INFINITY, f64::min);
            if nearest_m < SOLID_WITHIN_M && !standing.tried {
                standing.tried = true;
                if !solid {
                    continue;
                }
                let make_ready = physics.shape_maker();
                if beside && nearest_m > AT_ONCE_WITHIN_M {
                    let model = Arc::clone(&standing.placed.model);
                    standing.making = Some(context.ports.task.spawn(
                        MAKING_PRIORITY,
                        Box::new(move || Box::new(shape_of(&model, &make_ready))),
                    ));
                } else {
                    standing.body = shape_of(&standing.placed.model, &make_ready)
                        .and_then(|shape| body_of(physics, &standing.placed, shape));
                }
            } else if nearest_m > LET_GO_BEYOND_M && standing.tried {
                standing.tried = false;
                standing.making = None;
                if let Some(body) = standing.body.take() {
                    // It was made here and is let go once, so this cannot
                    // name a body that is not there.
                    let _ = physics.remove_body(body);
                }
            }
        }
    }
}
