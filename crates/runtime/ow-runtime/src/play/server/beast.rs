//! What wild animals and pets have in common as bodies.
//!
//! An animal looks ahead of itself and does not go through what is solid.
//! One that a vehicle hits goes tumbling limb by limb, lies stunned for a
//! moment, gets up and is as it was. Nothing dies.

use super::ragdoll::{Fall, Falling, Ragdoll};
use super::struck::Oncoming;
use crate::play::GroundTiles;
use ow_agents::{Composure, ConflictRules};
use ow_bodies::{BodyPlan, RagdollRules};
use ow_entity::{Entity, World};
use ow_geo::{Geodetic, LocalFrame};
use ow_math::{DQuat, DVec3, Quat, Transform, Vec3};
use ow_port_physics::{BodyDesc, BodyId, BodyKind, ColliderDesc, PhysicsPort, Shape, ShapeHit};

/// How long an animal lies after a vehicle has hit it, in seconds.
const STUNNED_S: f64 = 3.0;
/// How long it takes to get up, in seconds.
const RISES_S: f64 = 0.8;
/// How big the ball is that is sent ahead of an animal to find what is in
/// its way, as a share of how wide and tall its trunk is.
const FEELER_SHARE: f32 = 0.35;

/// Where an animal stands: at a place, facing a compass direction, with its
/// nose up by `pitch_rad`, both in radians.
pub(super) fn beast_transform(place: Geodetic, heading_rad: f64, pitch_rad: f64) -> Transform {
    let frame = LocalFrame::at(place);
    let rotation = frame.orientation()
        * DQuat::from_rotation_y(-heading_rad)
        * DQuat::from_rotation_x(pitch_rad);
    Transform::from_translation(frame.origin).with_rotation(rotation.as_quat())
}

/// The solid of an animal that others come up against, moved by hand: a box
/// of its size in metres, standing on its origin.
pub(super) fn beast_body(
    physics: &mut dyn PhysicsPort,
    at: Transform,
    size: Vec3,
) -> Option<BodyId> {
    let body = physics
        .create_body(BodyDesc::new(BodyKind::Kinematic, at))
        .ok()?;
    let mut collider = ColliderDesc::new(Shape::Cuboid {
        half_extents_m: size * 0.5,
    });
    collider.offset_m = Vec3::new(0.0, size.y * 0.5, 0.0);
    let _ = physics.add_collider(body, collider);
    Some(body)
}

/// What is solid within `reach_m` metres of an animal of a size in metres,
/// whose middle is at `from`, the way it goes, in the world's frame.
pub(super) fn in_its_way(
    physics: &dyn PhysicsPort,
    from: DVec3,
    way: Vec3,
    reach_m: f64,
    size: Vec3,
    ignore: Option<BodyId>,
) -> Option<ShapeHit> {
    physics.cast_shape(
        &Shape::Sphere {
            radius_m: (size.x.min(size.y) * FEELER_SHARE).max(0.05),
        },
        Transform::from_translation(from),
        way,
        reach_m,
        ignore,
    )
}

/// What an animal that has been hit needs of the world for a tick.
pub(super) struct Hurt<'a> {
    pub(super) rules: RagdollRules,
    /// Whether one more body may fall limp.
    pub(super) room: bool,
    /// The height of the sea's surface, in metres above the ellipsoid.
    pub(super) sea_m: f64,
    /// The pull of gravity in metres per second squared.
    pub(super) gravity_m_s2: f64,
    pub(super) ground: &'a GroundTiles,
    pub(super) physics: &'a mut dyn PhysicsPort,
    pub(super) world: &'a mut World,
}

/// An animal knocked over by a vehicle, until it is up again.
pub(super) struct Downed {
    composure: Composure,
    fall: Option<Fall>,
    ragdoll: Option<Ragdoll>,
    place: Geodetic,
    heading_rad: f64,
}

/// How long animals lie and how they are thrown: as people are, but sooner
/// up again.
fn timing(conflict: &ConflictRules) -> ConflictRules {
    ConflictRules {
        enabled: 1.0,
        down_seconds: STUNNED_S,
        rise_seconds: RISES_S,
        ..*conflict
    }
}

impl Downed {
    /// An animal at a place, facing a compass direction in radians, is hit.
    pub(super) fn by(
        vehicle: &Oncoming,
        place: Geodetic,
        heading_rad: f64,
        conflict: &ConflictRules,
    ) -> Option<Self> {
        let rules = timing(conflict);
        let mut composure = Composure::Calm;
        composure.knock(vehicle.speed_m_s(), &rules).then(|| Self {
            composure,
            fall: Some(vehicle.throws(place, heading_rad, &rules)),
            ragdoll: None,
            place,
            heading_rad,
        })
    }

    /// Where it is.
    pub(super) fn place(&self) -> Geodetic {
        self.place
    }

    /// Lets `dt` seconds pass for an animal of `plan`, drawn as `entity`
    /// in `color`. Returns true once it is up.
    pub(super) fn step(
        &mut self,
        dt: f64,
        plan: &BodyPlan,
        entity: Entity,
        color: [f32; 4],
        conflict: &ConflictRules,
        hurt: &mut Hurt<'_>,
    ) -> bool {
        let rules = timing(conflict);
        if let Some(fall) = self.fall.take()
            && hurt.room
        {
            let who = Falling {
                plan,
                entity,
                color,
                person: false,
                feet: beast_transform(self.place, self.heading_rad, 0.0),
                velocity: fall.velocity,
                topple: fall.topple,
            };
            self.ragdoll = Ragdoll::start(&who, &hurt.rules, hurt.physics, hurt.world);
        }
        let tumbles = self
            .ragdoll
            .as_ref()
            .is_some_and(|ragdoll| !ragdoll.is_still());
        if !(tumbles && self.composure.is_about_to_rise(dt)) {
            self.composure.pass(dt, &rules);
        }
        let under = hurt.ground.surface_m(
            self.place.latitude_rad,
            self.place.longitude_rad,
            self.place.height_m,
        );
        if self.composure.is_flat() {
            if let Some(ragdoll) = &mut self.ragdoll {
                let water = under
                    .filter(|under| *under < hurt.sea_m)
                    .map(|_| (hurt.sea_m, hurt.gravity_m_s2));
                ragdoll.step(dt, under, water, &hurt.rules, hurt.physics, hurt.world);
                self.place = ragdoll.place();
            } else {
                // Stiff, on its side.
                self.place.height_m = under.unwrap_or(self.place.height_m);
                let upright = beast_transform(self.place, self.heading_rad, 0.0);
                let side = Quat::from_axis_angle(Vec3::Z, std::f32::consts::FRAC_PI_2);
                if let Some(shown) = hurt.world.get_mut::<Transform>(entity) {
                    *shown = upright.with_rotation(upright.rotation * side);
                }
            }
            return false;
        }
        self.place.height_m = under.map_or(self.place.height_m, |under| under.max(hurt.sea_m));
        if let Some(ragdoll) = &mut self.ragdoll {
            ragdoll.gather(hurt.physics);
            if let Some(share) = self.composure.risen_share(&rules) {
                let feet = beast_transform(self.place, self.heading_rad, 0.0);
                ragdoll.show_rising(share, &feet, hurt.world);
            }
        }
        if self.composure.is_down() {
            return false;
        }
        self.end(hurt.physics, hurt.world);
        true
    }

    /// Whether its limbs are bodies or pictures of their own now.
    pub(super) fn is_limp(&self) -> bool {
        self.ragdoll.is_some()
    }

    /// Takes away whatever is drawn or solid of its limbs.
    pub(super) fn end(&mut self, physics: &mut dyn PhysicsPort, world: &mut World) {
        if let Some(ragdoll) = self.ragdoll.take() {
            ragdoll.end(physics, world);
        }
    }
}
