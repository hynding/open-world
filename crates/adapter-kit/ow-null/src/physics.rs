//! A physics world with no collisions.

use ow_math::{DVec3, Quat, Transform, Vec3};
use ow_port_physics::{
    BodyDesc, BodyId, BodyKind, BodyState, ColliderDesc, ColliderId, ContactEvent,
    PhysicsCapabilities, PhysicsError, PhysicsPort, RayHit,
};
use std::collections::BTreeMap;

/// The mass, in kilograms, given to a null body. Without shapes there is no
/// volume to derive a mass from.
const NULL_BODY_MASS_KG: f32 = 1.0;

struct Body {
    desc: BodyDesc,
    state: BodyState,
    pending_force: Vec3,
    colliders: Vec<ColliderId>,
}

/// A physics adapter that moves bodies by their velocities and nothing else.
///
/// Nothing collides and gravity is ignored, because with no ground to land on
/// gravity would only make every body fall for ever. Forces and impulses act
/// on a nominal mass of one kilogram. This is enough for the core's own logic
/// to run headless; behaviour that depends on contact needs a real adapter.
#[derive(Default)]
pub struct NullPhysics {
    next_id: u64,
    bodies: BTreeMap<BodyId, Body>,
    colliders: BTreeMap<ColliderId, BodyId>,
}

impl NullPhysics {
    /// An empty world.
    pub fn new() -> Self {
        Self::default()
    }

    fn allocate(&mut self) -> u64 {
        self.next_id += 1;
        self.next_id
    }

    fn body_mut(&mut self, body: BodyId) -> Result<&mut Body, PhysicsError> {
        self.bodies
            .get_mut(&body)
            .ok_or(PhysicsError::UnknownBody(body))
    }
}

fn integrate_rotation(rotation: Quat, angular_velocity: Vec3, dt: f32) -> Quat {
    let angle = angular_velocity.length() * dt;
    if angle <= f32::EPSILON {
        rotation
    } else {
        (Quat::from_axis_angle(angular_velocity, angle) * rotation).normalize()
    }
}

impl PhysicsPort for NullPhysics {
    fn capabilities(&self) -> PhysicsCapabilities {
        PhysicsCapabilities {
            adapter_name: "null".to_owned(),
            collisions: false,
            continuous_collision: false,
            cross_platform_deterministic: true,
            triangle_meshes: false,
            height_fields: false,
        }
    }

    fn set_gravity(&mut self, _gravity: Vec3) {}

    fn create_body(&mut self, desc: BodyDesc) -> Result<BodyId, PhysicsError> {
        if !desc.transform.translation.is_finite() {
            return Err(PhysicsError::InvalidData(
                "body position is not finite".to_owned(),
            ));
        }
        let id = BodyId(self.allocate());
        let state = BodyState {
            transform: desc.transform,
            linear_velocity: desc.linear_velocity,
            angular_velocity: desc.angular_velocity,
            sleeping: false,
        };
        self.bodies.insert(
            id,
            Body {
                desc,
                state,
                pending_force: Vec3::ZERO,
                colliders: Vec::new(),
            },
        );
        Ok(id)
    }

    fn remove_body(&mut self, body: BodyId) -> Result<(), PhysicsError> {
        let removed = self
            .bodies
            .remove(&body)
            .ok_or(PhysicsError::UnknownBody(body))?;
        for collider in removed.colliders {
            self.colliders.remove(&collider);
        }
        Ok(())
    }

    fn add_collider(
        &mut self,
        body: BodyId,
        _collider: ColliderDesc,
    ) -> Result<ColliderId, PhysicsError> {
        if !self.bodies.contains_key(&body) {
            return Err(PhysicsError::UnknownBody(body));
        }
        let id = ColliderId(self.allocate());
        self.colliders.insert(id, body);
        self.body_mut(body)?.colliders.push(id);
        Ok(id)
    }

    fn remove_collider(&mut self, collider: ColliderId) -> Result<(), PhysicsError> {
        let body = self
            .colliders
            .remove(&collider)
            .ok_or(PhysicsError::UnknownCollider(collider))?;
        if let Some(owner) = self.bodies.get_mut(&body) {
            owner.colliders.retain(|c| *c != collider);
        }
        Ok(())
    }

    fn body_state(&self, body: BodyId) -> Result<BodyState, PhysicsError> {
        self.bodies
            .get(&body)
            .map(|b| b.state)
            .ok_or(PhysicsError::UnknownBody(body))
    }

    fn set_body_transform(
        &mut self,
        body: BodyId,
        transform: Transform,
    ) -> Result<(), PhysicsError> {
        self.body_mut(body)?.state.transform = transform;
        Ok(())
    }

    fn set_body_velocity(
        &mut self,
        body: BodyId,
        linear: Vec3,
        angular: Vec3,
    ) -> Result<(), PhysicsError> {
        let state = &mut self.body_mut(body)?.state;
        state.linear_velocity = linear;
        state.angular_velocity = angular;
        Ok(())
    }

    fn apply_force(&mut self, body: BodyId, force: Vec3) -> Result<(), PhysicsError> {
        self.body_mut(body)?.pending_force += force;
        Ok(())
    }

    fn apply_impulse(&mut self, body: BodyId, impulse: Vec3) -> Result<(), PhysicsError> {
        let target = self.body_mut(body)?;
        if target.desc.kind == BodyKind::Dynamic {
            target.state.linear_velocity += impulse / NULL_BODY_MASS_KG;
        }
        Ok(())
    }

    fn apply_torque(&mut self, body: BodyId, _torque: Vec3) -> Result<(), PhysicsError> {
        self.body_mut(body).map(|_| ())
    }

    fn step(&mut self, dt_seconds: f32) {
        if !dt_seconds.is_finite() || dt_seconds <= 0.0 {
            return;
        }
        for body in self.bodies.values_mut() {
            if body.desc.kind == BodyKind::Static {
                continue;
            }
            if body.desc.kind == BodyKind::Dynamic {
                body.state.linear_velocity += body.pending_force / NULL_BODY_MASS_KG * dt_seconds;
                let keep = (1.0 - body.desc.linear_damping * dt_seconds).clamp(0.0, 1.0);
                body.state.linear_velocity *= keep;
            }
            body.pending_force = Vec3::ZERO;
            let state = &mut body.state;
            state.transform.translation += (state.linear_velocity * dt_seconds).as_dvec3();
            if !body.desc.lock_rotation {
                state.transform.rotation = integrate_rotation(
                    state.transform.rotation,
                    state.angular_velocity,
                    dt_seconds,
                );
            }
        }
    }

    fn drain_contacts(&mut self) -> Vec<ContactEvent> {
        Vec::new()
    }

    fn raycast(
        &self,
        _origin: DVec3,
        _direction: Vec3,
        _max_distance_m: f64,
        _ignore: Option<BodyId>,
    ) -> Option<RayHit> {
        None
    }

    fn set_origin(&mut self, _origin: DVec3) {}

    fn body_count(&self) -> usize {
        self.bodies.len()
    }
}
