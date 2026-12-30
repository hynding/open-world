//! Bodies that fall limp.
//!
//! Someone knocked off their feet is, where the physics can join bodies,
//! no longer one stiff figure: each part of them becomes a body of its own,
//! joined to the next as in life, and the physics lets the whole of it
//! tumble, slide and come to rest against whatever is there. Every part is
//! an entity that clients are shown. Getting up, the parts are taken out of
//! the physics and moved from how they lie to how they stand, still joined.

use super::PlayServer;
use crate::spawn_replicated;
use ow_bodies::{BodyPlan, LimbKind, RagdollRules, Tone};
use ow_entity::{Entity, World};
use ow_geo::{Geodetic, LocalFrame};
use ow_math::{DVec3, Transform, Vec3};
use ow_port_physics::{
    BodyDesc, BodyId, BodyKind, ColliderDesc, JointDesc, JointKind, PhysicsPort, Shape,
};
use ow_session::{Appearance, PrimitiveShape, StandIn};

/// The colour of bare skin.
const SKIN: [f32; 4] = [0.78, 0.6, 0.48, 1.0];
/// The size of a part's solid as a share of its drawn size, so that parts
/// that touch do not start out pressing on each other.
const SOLID_SHARE: f32 = 0.94;
/// The lightest a part is, in kilograms, so that a small animal's parts
/// can be joined at all.
const LEAST_PART_KG: f32 = 0.05;
/// How much more than its own weight the sea lifts a part that is under.
const LIFT_IN_WATER: f32 = 1.35;
/// How quickly the sea slows a part that is under, per second.
const DRAG_IN_WATER_PER_S: f32 = 2.5;
/// The fastest a part goes, in metres per second, and turns, in radians per second. The limbs
/// of a small animal weigh next to nothing, and joints and ground between them can wind such a
/// part up without end where nothing holds it.
const PART_MOST_M_S: f32 = 90.0;
const PART_MOST_RAD_S: f32 = 40.0;
/// How far under the terrain a trunk is taken to have gone through it, in
/// metres.
const THROUGH_GROUND_M: f64 = 1.5;

/// A speed or a spin that is no longer than `most`; none at all where it is no number.
fn held_to(fast: Vec3, most: f32) -> Vec3 {
    let length = fast.length();
    if !length.is_finite() {
        Vec3::ZERO
    } else if length > most {
        fast * (most / length)
    } else {
        fast
    }
}

/// How someone goes down.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Fall {
    /// How they are thrown, in metres per second in the world's frame.
    pub(super) velocity: Vec3,
    /// How much faster their head is thrown than their feet, as a share of
    /// the throw: above 0 for a push, below it for a blow to the legs.
    pub(super) topple: f32,
    /// The compass direction they faced, in radians.
    pub(super) facing_rad: f64,
}

/// Who falls: their parts, how they are drawn, and whether they are a
/// person, whose head and trunk have shapes of their own.
pub(super) struct Falling<'a> {
    pub(super) plan: &'a BodyPlan,
    pub(super) entity: Entity,
    pub(super) color: [f32; 4],
    pub(super) person: bool,
    /// Where they stand, facing their -Z.
    pub(super) feet: Transform,
    pub(super) velocity: Vec3,
    pub(super) topple: f32,
}

/// A body lying or tumbling limp, or getting up.
pub(super) struct Ragdoll {
    plan: BodyPlan,
    /// The solid of each part; none once they are getting up.
    bodies: Vec<BodyId>,
    /// What is drawn of each part. The first is the entity of whoever fell,
    /// which stands for their trunk meanwhile.
    entities: Vec<Entity>,
    /// Where each part is.
    poses: Vec<Transform>,
    /// How they are drawn on their feet.
    stood: Appearance,
    /// Where they went down, in Earth-centred metres.
    from: DVec3,
    age_s: f64,
    still_s: f64,
    /// Whether they have come to rest.
    still: bool,
}

/// How a part is drawn.
fn looks(kind: LimbKind, size: Vec3, tone: Tone, color: [f32; 4], person: bool) -> Appearance {
    let own = |share: f32| {
        [
            color[0] * share,
            color[1] * share,
            color[2] * share,
            color[3],
        ]
    };
    let color = match tone {
        Tone::Own(share) => own(share),
        Tone::Skin => SKIN,
    };
    let figure = match kind {
        LimbKind::Head if person => Some(StandIn::Head),
        LimbKind::Trunk if person => Some(StandIn::Torso),
        LimbKind::Hips => Some(StandIn::Hips),
        LimbKind::UpperArm => Some(StandIn::UpperArm),
        LimbKind::Forearm => Some(StandIn::Forearm),
        LimbKind::Thigh => Some(StandIn::Thigh),
        LimbKind::Shin => Some(StandIn::Shin),
        _ => None,
    };
    match figure {
        // Which of it is cloth and which is skin is for the client to say.
        Some(kind) => Appearance::Figure {
            kind,
            size,
            color: own(1.0),
            ground_drop: size.y * 0.5,
            dents: ow_session::Dents::NONE,
        },
        None => Appearance::Primitive {
            shape: PrimitiveShape::Cuboid,
            size,
            color,
        },
    }
}

impl Ragdoll {
    /// Lets someone go limp. `None` when the physics cannot join bodies or
    /// will not have these; they then go down stiff.
    pub(super) fn start(
        who: &Falling<'_>,
        rules: &RagdollRules,
        physics: &mut dyn PhysicsPort,
        world: &mut World,
    ) -> Option<Self> {
        if rules.enabled < 0.5 || !physics.capabilities().joints {
            return None;
        }
        let stood = world.get::<Appearance>(who.entity)?.clone();
        let poses = who.plan.standing(&who.feet);
        let mut bodies = Vec::with_capacity(poses.len());
        if Self::make(who, rules, &poses, physics, &mut bodies).is_none() {
            for body in bodies {
                let _ = physics.remove_body(body);
            }
            return None;
        }
        let entities = who
            .plan
            .limbs
            .iter()
            .zip(&poses)
            .enumerate()
            .map(|(index, (limb, pose))| {
                let look = looks(limb.kind, limb.size_m, limb.tone, who.color, who.person);
                if index == 0 {
                    let _ = world.insert(who.entity, look);
                    let _ = world.insert(who.entity, *pose);
                    who.entity
                } else {
                    spawn_replicated(world, *pose, look).0
                }
            })
            .collect();
        Some(Self {
            plan: who.plan.clone(),
            bodies,
            entities,
            poses,
            stood,
            from: who.feet.translation,
            age_s: 0.0,
            still_s: 0.0,
            still: false,
        })
    }

    /// Makes the solids and joins them, adding each to `bodies` as it is
    /// made. `None` when the physics refuses one.
    fn make(
        who: &Falling<'_>,
        rules: &RagdollRules,
        poses: &[Transform],
        physics: &mut dyn PhysicsPort,
        bodies: &mut Vec<BodyId>,
    ) -> Option<()> {
        let most = rules.most_m_s.max(0.0) as f32;
        let velocity = who.velocity * (most / who.velocity.length().max(most).max(1e-6));
        let up = who.feet.rotation * Vec3::Y;
        let tall = who
            .plan
            .limbs
            .iter()
            .map(|limb| limb.middle_m.y + limb.size_m.y * 0.5)
            .fold(0.1, f32::max);
        // The head goes faster than the feet: the whole of them turns about
        // the line across the throw.
        let along = velocity - up * velocity.dot(up);
        let spin = up.cross(along) * (who.topple / tall);
        for (limb, pose) in who.plan.limbs.iter().zip(poses) {
            let mut desc = BodyDesc::new(BodyKind::Dynamic, *pose);
            desc.linear_velocity = velocity + along * (who.topple * (limb.middle_m.y / tall - 0.5));
            desc.angular_velocity = spin;
            desc.angular_damping = rules.damping.max(0.0) as f32;
            desc.continuous_collision = true;
            let body = physics.create_body(desc).ok()?;
            bodies.push(body);
            let solid = limb.size_m * SOLID_SHARE;
            let mut collider = ColliderDesc::new(Shape::Cuboid {
                half_extents_m: solid * 0.5,
            });
            let mass = (who.plan.mass_kg * limb.mass_share).max(LEAST_PART_KG);
            collider.density_kg_m3 = mass / (solid.x * solid.y * solid.z).max(1e-9);
            collider.friction = rules.friction.max(0.0) as f32;
            physics.add_collider(body, collider).ok()?;
        }
        for link in &who.plan.links {
            let part = |index: usize| {
                Some((
                    *bodies.get(index)?,
                    link.at_m - who.plan.limbs.get(index)?.middle_m,
                ))
            };
            let (first, first_anchor_m) = part(link.from)?;
            let (second, second_anchor_m) = part(link.to)?;
            physics
                .create_joint(JointDesc {
                    first,
                    second,
                    first_anchor_m,
                    second_anchor_m,
                    kind: match link.bend {
                        ow_bodies::Bend::Ball {
                            axis,
                            swing_rad,
                            twist_rad,
                        } => JointKind::Ball {
                            axis,
                            swing_rad,
                            twist_rad,
                        },
                        ow_bodies::Bend::Hinge {
                            axis,
                            least_rad,
                            most_rad,
                        } => JointKind::Hinge {
                            axis,
                            least_rad,
                            most_rad,
                        },
                    },
                })
                .ok()?;
        }
        Some(())
    }

    /// True while the physics has them, tumbling or lying.
    pub(super) fn is_limp(&self) -> bool {
        !self.bodies.is_empty()
    }

    /// True once they have come to rest.
    pub(super) fn is_still(&self) -> bool {
        self.still
    }

    /// Follows the parts for a tick of `dt` seconds. `ground_m` is the
    /// height of the terrain under them and `water` that of any water, in
    /// metres above the ellipsoid, with the pull of gravity in metres per second squared.
    /// Returns how far over the ground they
    /// were thrown, in metres, in the tick they come to rest.
    pub(super) fn step(
        &mut self,
        dt: f64,
        ground_m: Option<f64>,
        water: Option<(f64, f64)>,
        rules: &RagdollRules,
        physics: &mut dyn PhysicsPort,
        world: &mut World,
    ) -> Option<f64> {
        let up = LocalFrame::at(self.place()).up.as_vec3();
        let mut trunk_m_s = 0.0;
        for (index, (body, pose)) in self.bodies.iter().zip(&mut self.poses).enumerate() {
            let Ok(state) = physics.body_state(*body) else {
                continue;
            };
            let velocity = held_to(state.linear_velocity, PART_MOST_M_S);
            let spin = held_to(state.angular_velocity, PART_MOST_RAD_S);
            if velocity != state.linear_velocity || spin != state.angular_velocity {
                let _ = physics.set_body_velocity(*body, velocity, spin);
            }
            pose.translation = state.transform.translation;
            pose.rotation = state.transform.rotation;
            if index == 0 {
                trunk_m_s = f64::from(state.linear_velocity.length());
            }
            let height_m = Geodetic::from_ecef(pose.translation).height_m;
            if let Some((_, gravity_m_s2)) = water.filter(|(water_m, _)| height_m < *water_m)
                && let Some(limb) = self.plan.limbs.get(index)
            {
                let mass = (self.plan.mass_kg * limb.mass_share).max(LEAST_PART_KG);
                let lift = up * (gravity_m_s2 as f32 * LIFT_IN_WATER);
                let drag = state.linear_velocity * -DRAG_IN_WATER_PER_S;
                let _ = physics.apply_force(*body, (lift + drag) * mass);
            }
        }
        self.draw(world);
        if self.still {
            return None;
        }
        self.age_s += dt;
        self.still_s = if trunk_m_s < rules.still_m_s {
            self.still_s + dt
        } else {
            0.0
        };
        let fell_through =
            ground_m.is_some_and(|ground_m| self.trunk_height_m() < ground_m - THROUGH_GROUND_M);
        self.still =
            self.still_s >= rules.still_for_s || self.age_s >= rules.longest_s || fell_through;
        self.still.then(|| {
            let there = LocalFrame::at(Geodetic::from_ecef(self.from)).to_local(self.trunk());
            there.x.hypot(there.z)
        })
    }

    fn trunk(&self) -> DVec3 {
        self.poses
            .first()
            .map_or(self.from, |pose| pose.translation)
    }

    fn trunk_height_m(&self) -> f64 {
        Geodetic::from_ecef(self.trunk()).height_m
    }

    /// The place under the middle of them, as high as the side they lie on.
    pub(super) fn place(&self) -> Geodetic {
        let mut place = Geodetic::from_ecef(self.trunk());
        place.height_m -= self
            .plan
            .limbs
            .first()
            .map_or(0.0, |trunk| f64::from(trunk.size_m.z) * 0.5);
        place
    }

    /// Takes the parts out of the physics: they are getting up.
    pub(super) fn gather(&mut self, physics: &mut dyn PhysicsPort) {
        for body in self.bodies.drain(..) {
            let _ = physics.remove_body(body);
        }
    }

    /// Shows them with `share` of getting up done, on the way to standing
    /// at `feet`.
    pub(super) fn show_rising(&self, share: f64, feet: &Transform, world: &mut World) {
        let poses = self.plan.getting_up(&self.poses, feet, share);
        Self::draw_as(&self.entities, &poses, world);
    }

    fn draw(&self, world: &mut World) {
        Self::draw_as(&self.entities, &self.poses, world);
    }

    fn draw_as(entities: &[Entity], poses: &[Transform], world: &mut World) {
        for (entity, pose) in entities.iter().zip(poses) {
            if let Some(shown) = world.get_mut::<Transform>(*entity) {
                *shown = *pose;
            }
        }
    }

    /// What is drawn of them beside the entity of their own.
    pub(super) fn limbs(&self) -> &[Entity] {
        self.entities.get(1..).unwrap_or_default()
    }

    /// Takes every part away and draws whoever it was as they were.
    pub(super) fn end(mut self, physics: &mut dyn PhysicsPort, world: &mut World) {
        self.gather(physics);
        for entity in self.limbs() {
            world.despawn(*entity);
        }
        if let Some(own) = self.entities.first()
            && let Some(look) = world.get_mut::<Appearance>(*own)
        {
            *look = self.stood;
        }
    }
}

impl PlayServer {
    /// How many bodies lie limp or are getting up now.
    pub(super) fn limp_count(&self) -> usize {
        self.town.limp_count()
            + self
                .players
                .values()
                .filter(|player| player.ragdoll.is_some())
                .count()
            + self.traffic.limp_count()
            + self.wildlife.limp_count()
            + self.pets.limp_count()
    }

    /// True when the rules let one more body fall limp.
    pub(super) fn may_go_limp(&self) -> bool {
        (self.limp_count() as f64) < self.ragdoll_rules.most
    }

    /// The parts of a person as they are drawn.
    pub(super) fn person_plan(&self) -> BodyPlan {
        BodyPlan::person(
            self.person_size(),
            self.ragdoll_rules.person_kg.max(1.0) as f32,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_part_keeps_its_way_but_not_an_endless_speed() {
        let slow = Vec3::new(3.0, 4.0, 0.0);
        assert_eq!(held_to(slow, 5.0), slow);
        let fast = held_to(slow * 1.0e6, 10.0);
        assert!((fast - Vec3::new(6.0, 8.0, 0.0)).length() < 1.0e-4);
        assert_eq!(held_to(Vec3::new(f32::NAN, 0.0, 0.0), 5.0), Vec3::ZERO);
        assert_eq!(held_to(Vec3::new(f32::INFINITY, 0.0, 0.0), 5.0), Vec3::ZERO);
    }
}
