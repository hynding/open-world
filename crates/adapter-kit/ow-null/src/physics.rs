//! A physics world with no collisions.
//!
//! Bodies have mass, fall under gravity and answer to forces and turning
//! forces, so the core's own models (a car held up by its suspension, a
//! character placed on the ground it looks up itself) run headless. Nothing
//! ever touches anything else: rays and sweeps always miss.

use ow_math::{DVec3, Quat, Transform, Vec3};
use ow_port_physics::{
    BodyDesc, BodyId, BodyKind, BodyState, ColliderDesc, ColliderId, ContactEvent, JointDesc,
    JointId, MassProperties, PhysicsCapabilities, PhysicsError, PhysicsPort, RayHit, Shape,
    ShapeHit, ShapePacker,
};
use std::collections::BTreeMap;

/// The mass in kilograms of a dynamic body that has no solid collider yet.
const BARE_BODY_MASS_KG: f32 = 1.0;
/// The turning resistance in kilogram metres squared of such a body.
const BARE_BODY_INERTIA_KG_M2: f32 = 1.0;

/// One collider's share of its body's mass.
#[derive(Clone, Copy)]
struct Part {
    mass_kg: f32,
    /// The part's own turning resistance about its centre, per body axis.
    inertia_kg_m2: Vec3,
    offset_m: Vec3,
}

struct Body {
    desc: BodyDesc,
    state: BodyState,
    pending_force: Vec3,
    pending_torque: Vec3,
    colliders: Vec<ColliderId>,
    mass_kg: f32,
    /// The balance point in the body's own space, in metres.
    center_m: Vec3,
    inertia_kg_m2: Vec3,
}

impl Body {
    fn center_of_mass(&self) -> DVec3 {
        self.state.transform.translation
            + self
                .state
                .transform
                .rotation
                .rotate(self.center_m)
                .as_dvec3()
    }
}

/// A physics adapter that integrates motion and never collides.
#[derive(Default)]
pub struct NullPhysics {
    next_id: u64,
    gravity: Vec3,
    bodies: BTreeMap<BodyId, Body>,
    colliders: BTreeMap<ColliderId, (BodyId, Option<Part>)>,
    takes_meshes: bool,
}

impl NullPhysics {
    /// An empty world with no gravity until it is set.
    pub fn new() -> Self {
        Self::default()
    }

    /// One that says it takes triangle meshes, for who gives it some to do all the work of
    /// that. Nothing touches them either.
    pub fn taking_meshes() -> Self {
        Self {
            takes_meshes: true,
            ..Self::default()
        }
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

    /// Works a body's mass out again from the colliders it has now.
    fn refresh_mass(&mut self, id: BodyId) {
        let Some(body) = self.bodies.get(&id) else {
            return;
        };
        let parts: Vec<Part> = body
            .colliders
            .iter()
            .filter_map(|collider| self.colliders.get(collider).and_then(|entry| entry.1))
            .collect();
        let mass: f32 = parts.iter().map(|part| part.mass_kg).sum();
        let (mass_kg, center_m, inertia_kg_m2) = if mass > 0.0 {
            let mut center = Vec3::ZERO;
            for part in &parts {
                center += part.offset_m * (part.mass_kg / mass);
            }
            let mut inertia = Vec3::ZERO;
            for part in &parts {
                let arm = part.offset_m - center;
                // The parallel axis rule, one body axis at a time.
                inertia += part.inertia_kg_m2
                    + Vec3::new(
                        arm.y * arm.y + arm.z * arm.z,
                        arm.x * arm.x + arm.z * arm.z,
                        arm.x * arm.x + arm.y * arm.y,
                    ) * part.mass_kg;
            }
            (mass, center, inertia)
        } else {
            (
                BARE_BODY_MASS_KG,
                Vec3::ZERO,
                Vec3::splat(BARE_BODY_INERTIA_KG_M2),
            )
        };
        if let Some(body) = self.bodies.get_mut(&id) {
            body.mass_kg = mass_kg;
            body.center_m = center_m;
            body.inertia_kg_m2 = inertia_kg_m2;
        }
    }
}

/// The mass of a solid collider, or `None` for sensors and for shapes with no
/// volume of their own.
fn part_of(collider: &ColliderDesc) -> Option<Part> {
    if collider.sensor || !collider.density_kg_m3.is_finite() || collider.density_kg_m3 <= 0.0 {
        return None;
    }
    let (volume_m3, inertia_per_kg) = match &collider.shape {
        Shape::Sphere { radius_m } => {
            let r = *radius_m;
            (
                4.0 / 3.0 * std::f32::consts::PI * r * r * r,
                Vec3::splat(0.4 * r * r),
            )
        }
        Shape::Cuboid { half_extents_m } => {
            let h = *half_extents_m;
            (
                8.0 * h.x * h.y * h.z,
                Vec3::new(
                    (h.y * h.y + h.z * h.z) / 3.0,
                    (h.x * h.x + h.z * h.z) / 3.0,
                    (h.x * h.x + h.y * h.y) / 3.0,
                ),
            )
        }
        Shape::Capsule {
            half_height_m,
            radius_m,
        } => {
            // Treated as a cylinder as tall as the whole capsule; close
            // enough for an adapter that never collides.
            let r = *radius_m;
            let half = *half_height_m + r;
            let across = r * r / 4.0 + half * half / 3.0;
            (
                std::f32::consts::PI * r * r * 2.0 * half,
                Vec3::new(across, r * r / 2.0, across),
            )
        }
        Shape::TriangleMesh { .. } | Shape::HeightField { .. } | Shape::Ready(_) => return None,
    };
    let mass_kg = volume_m3 * collider.density_kg_m3;
    if !mass_kg.is_finite() || mass_kg <= 0.0 {
        return None;
    }
    // The collider's own rotation is ignored: its turning resistance is taken
    // as if it were aligned with the body.
    Some(Part {
        mass_kg,
        inertia_kg_m2: inertia_per_kg * mass_kg,
        offset_m: collider.offset_m,
    })
}

fn integrate_rotation(rotation: Quat, angular_velocity: Vec3, dt: f32) -> Quat {
    let angle = angular_velocity.length() * dt;
    if angle <= f32::EPSILON {
        rotation
    } else {
        (Quat::from_axis_angle(angular_velocity, angle) * rotation).normalize()
    }
}

/// A triangle mesh as bytes: how many vertices, those, and the indices, each in four bytes with
/// the least first.
fn mesh_bytes(shape: &Shape) -> Option<Vec<u8>> {
    let Shape::TriangleMesh { vertices, indices } = shape else {
        return None;
    };
    let count = u32::try_from(vertices.len()).ok()?;
    let corners = vertices.iter().flatten().map(|side| side.to_le_bytes());
    let indices = indices.iter().map(|index| index.to_le_bytes());
    let all = std::iter::once(count.to_le_bytes());
    Some(all.chain(corners).chain(indices).flatten().collect())
}

/// The mesh that [`mesh_bytes`] wrote.
fn mesh_of(bytes: &[u8]) -> Option<Shape> {
    let (count, rest) = bytes.split_first_chunk::<4>()?;
    let corners = (u32::from_le_bytes(*count) as usize).checked_mul(12)?;
    let (corners, indices) = rest.split_at_checked(corners)?;
    let (indices, []) = indices.as_chunks::<4>() else {
        return None;
    };
    let numbers = corners.as_chunks::<4>().0;
    let vertices = numbers.as_chunks::<3>().0.iter();
    Some(Shape::TriangleMesh {
        vertices: vertices
            .map(|corner| corner.map(f32::from_le_bytes))
            .collect(),
        indices: indices.iter().copied().map(u32::from_le_bytes).collect(),
    })
}

impl PhysicsPort for NullPhysics {
    fn capabilities(&self) -> PhysicsCapabilities {
        PhysicsCapabilities {
            adapter_name: "null".to_owned(),
            collisions: false,
            continuous_collision: false,
            cross_platform_deterministic: true,
            triangle_meshes: self.takes_meshes,
            height_fields: false,
            shape_casts: false,
            joints: false,
        }
    }

    fn shape_packer(&self) -> Option<ShapePacker> {
        Some(ShapePacker {
            pack: mesh_bytes,
            unpack: mesh_of,
        })
    }

    fn set_gravity(&mut self, gravity: Vec3) {
        if gravity.is_finite() {
            self.gravity = gravity;
        }
    }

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
                pending_torque: Vec3::ZERO,
                colliders: Vec::new(),
                mass_kg: BARE_BODY_MASS_KG,
                center_m: Vec3::ZERO,
                inertia_kg_m2: Vec3::splat(BARE_BODY_INERTIA_KG_M2),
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
        collider: ColliderDesc,
    ) -> Result<ColliderId, PhysicsError> {
        if !self.bodies.contains_key(&body) {
            return Err(PhysicsError::UnknownBody(body));
        }
        let id = ColliderId(self.allocate());
        self.colliders.insert(id, (body, part_of(&collider)));
        self.body_mut(body)?.colliders.push(id);
        self.refresh_mass(body);
        Ok(id)
    }

    fn remove_collider(&mut self, collider: ColliderId) -> Result<(), PhysicsError> {
        let (body, _) = self
            .colliders
            .remove(&collider)
            .ok_or(PhysicsError::UnknownCollider(collider))?;
        if let Some(owner) = self.bodies.get_mut(&body) {
            owner.colliders.retain(|c| *c != collider);
        }
        self.refresh_mass(body);
        Ok(())
    }

    fn create_joint(&mut self, _desc: JointDesc) -> Result<JointId, PhysicsError> {
        Err(PhysicsError::Unsupported("joints".to_owned()))
    }

    fn remove_joint(&mut self, joint: JointId) -> Result<(), PhysicsError> {
        Err(PhysicsError::UnknownJoint(joint))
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

    fn apply_force_at_point(
        &mut self,
        body: BodyId,
        force: Vec3,
        point: DVec3,
    ) -> Result<(), PhysicsError> {
        let target = self.body_mut(body)?;
        let arm = (point - target.center_of_mass()).as_vec3();
        target.pending_force += force;
        target.pending_torque += arm.cross(force);
        Ok(())
    }

    fn apply_impulse(&mut self, body: BodyId, impulse: Vec3) -> Result<(), PhysicsError> {
        let target = self.body_mut(body)?;
        if target.desc.kind == BodyKind::Dynamic {
            target.state.linear_velocity += impulse / target.mass_kg;
        }
        Ok(())
    }

    fn apply_torque(&mut self, body: BodyId, torque: Vec3) -> Result<(), PhysicsError> {
        self.body_mut(body)?.pending_torque += torque;
        Ok(())
    }

    fn body_mass(&self, body: BodyId) -> Result<MassProperties, PhysicsError> {
        let found = self
            .bodies
            .get(&body)
            .ok_or(PhysicsError::UnknownBody(body))?;
        Ok(MassProperties {
            mass_kg: found.mass_kg,
            center_of_mass: found.center_of_mass(),
            inertia_kg_m2: found.inertia_kg_m2,
        })
    }

    fn step(&mut self, dt_seconds: f32) {
        if !dt_seconds.is_finite() || dt_seconds <= 0.0 {
            return;
        }
        let gravity = self.gravity;
        for body in self.bodies.values_mut() {
            if body.desc.kind == BodyKind::Static {
                continue;
            }
            if body.desc.kind == BodyKind::Dynamic {
                let acceleration =
                    gravity * body.desc.gravity_scale + body.pending_force / body.mass_kg;
                body.state.linear_velocity += acceleration * dt_seconds;
                let keep = (1.0 - body.desc.linear_damping * dt_seconds).clamp(0.0, 1.0);
                body.state.linear_velocity *= keep;

                if !body.desc.lock_rotation {
                    // Turning forces are worked out in the body's own axes,
                    // where its turning resistance is one number per axis.
                    // The balance point stays where it is while the body
                    // turns about it.
                    let before = body.center_of_mass();
                    let rotation = body.state.transform.rotation;
                    let local = rotation.inverse().rotate(body.pending_torque);
                    let spin = Vec3::new(
                        local.x / body.inertia_kg_m2.x.max(f32::EPSILON),
                        local.y / body.inertia_kg_m2.y.max(f32::EPSILON),
                        local.z / body.inertia_kg_m2.z.max(f32::EPSILON),
                    );
                    body.state.angular_velocity += rotation.rotate(spin) * dt_seconds;
                    let keep = (1.0 - body.desc.angular_damping * dt_seconds).clamp(0.0, 1.0);
                    body.state.angular_velocity *= keep;
                    body.state.transform.rotation =
                        integrate_rotation(rotation, body.state.angular_velocity, dt_seconds);
                    let after = body.center_of_mass();
                    body.state.transform.translation += before - after;
                }
            } else if !body.desc.lock_rotation {
                body.state.transform.rotation = integrate_rotation(
                    body.state.transform.rotation,
                    body.state.angular_velocity,
                    dt_seconds,
                );
            }
            body.pending_force = Vec3::ZERO;
            body.pending_torque = Vec3::ZERO;
            let state = &mut body.state;
            state.transform.translation += (state.linear_velocity * dt_seconds).as_dvec3();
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

    fn cast_shape(
        &self,
        _shape: &Shape,
        _from: Transform,
        _direction: Vec3,
        _max_distance_m: f64,
        _ignore: Option<BodyId>,
    ) -> Option<ShapeHit> {
        None
    }

    fn set_origin(&mut self, _origin: DVec3) {}

    fn body_count(&self) -> usize {
        self.bodies.len()
    }
}
