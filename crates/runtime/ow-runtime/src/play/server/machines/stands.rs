//! Things of the map that machines take from where they stand, and machines that stand about
//! the map and can be worked.
//!
//! What was taken is as gone from there as if it had been broken, so that every client shows it
//! so. Once everybody has left, or the town has mended it, it stands where it stood.

use super::{Taken, TakenAs};
use crate::play::server::craft::{Craft, Worked};
use crate::play::server::damage::StandingKey;
use crate::play::server::{PlayServer, Player, Prop};
use crate::{ServerContext, spawn_replicated};
use ow_built::OutdoorKind;
use ow_destruction::Condition;
use ow_geo::{Geodetic, LocalFrame};
use ow_math::{DQuat, DVec3, Transform, Vec3};
use ow_port_physics::{BodyDesc, BodyId, BodyKind, ColliderDesc, PhysicsPort, Shape};
use ow_props::{DIGGER_BACK_M, QUAY_CRANE_BACK_M};
use ow_session::{Appearance, PrimitiveShape};
use ow_vehicles::MachineKind;

/// How near somebody has to be to a machine that stands about, in metres.
const REACH_M: f64 = 3.2;
/// How far everybody has gone before what was taken is back, in metres.
const BACK_BEYOND_M: f64 = 350.0;
/// How often that is looked at, in ticks.
const LOOK_EVERY_TICKS: u64 = 90;

/// What such a thing is when somebody works it.
fn machine_of(kind: OutdoorKind) -> Option<MachineKind> {
    match kind {
        OutdoorKind::MiniDigger => Some(MachineKind::Digger),
        OutdoorKind::QuayCrane => Some(MachineKind::QuayCrane),
        _ => None,
    }
}

/// A colour given as sRGB, as linear red, green, blue and alpha.
pub(in crate::play::server) fn linear(color: [u8; 3]) -> [f32; 4] {
    let [red, green, blue] = color.map(|one| (f32::from(one) / 255.0).powf(2.2));
    [red, green, blue, 1.0]
}

/// How something stands at a place, facing a compass direction.
pub(super) fn standing(at: Geodetic, heading_rad: f64) -> Transform {
    let frame = LocalFrame::at(at);
    let turned = frame.orientation() * DQuat::from_rotation_y(-heading_rad);
    Transform::from_translation(frame.origin).with_rotation(turned.as_quat())
}

impl PlayServer {
    /// Makes a thing of the map loose, for a machine to lift.
    pub(super) fn take_loose(
        &mut self,
        key: StandingKey,
        context: &mut ServerContext<'_>,
    ) -> Option<BodyId> {
        let physics = context.ports.physics.as_mut();
        let (kind, foot, heading_rad) = self.damage.take_away(key, physics)?;
        let at = Geodetic::from_ecef(foot);
        let size_m = kind.model().size_m();
        let look = (PrimitiveShape::Prop(kind.model()), linear(kind.color()));
        let body = self.put_load(look, size_m, kind.mass_kg(), (at, heading_rad), context)?;
        self.machines.taken.push(Taken {
            key,
            foot,
            what: TakenAs::Loose(body),
        });
        Some(body)
    }

    /// Puts something loose of a size in metres and a mass in kilograms on a place, facing a
    /// compass direction.
    pub(in crate::play::server) fn put_load(
        &mut self,
        (shape, color): (PrimitiveShape, [f32; 4]),
        size_m: Vec3,
        mass_kg: f64,
        (foot, heading_rad): (Geodetic, f64),
        context: &mut ServerContext<'_>,
    ) -> Option<BodyId> {
        let middle = Geodetic {
            height_m: foot.height_m + f64::from(size_m.y) * 0.5,
            ..foot
        };
        let transform = standing(middle, heading_rad);
        let physics = context.ports.physics.as_mut();
        let body = physics
            .create_body(BodyDesc::new(BodyKind::Dynamic, transform))
            .ok()?;
        let solid = Shape::Cuboid {
            half_extents_m: size_m * 0.5,
        };
        let mut collider = ColliderDesc::new(solid.clone());
        collider.density_kg_m3 = mass_kg as f32 / (size_m.x * size_m.y * size_m.z).max(1e-3);
        collider.friction = 0.8;
        let _ = physics.add_collider(body, collider);
        let loose = crate::play::server::adrift::sits_as(&solid, body, physics);
        let (entity, _) = spawn_replicated(
            context.world,
            transform,
            Appearance::Primitive {
                shape,
                size: size_m,
                color,
            },
        );
        self.props.push(Prop {
            body,
            entity,
            mass_kg: mass_kg as f32,
            size_m,
            loose,
            bursts: false,
            is_wet: false,
        });
        Some(body)
    }

    /// Takes something loose out of the world.
    pub(in crate::play::server) fn take_load_away(
        &mut self,
        body: BodyId,
        context: &mut ServerContext<'_>,
    ) {
        if let Some(index) = self.props.iter().position(|prop| prop.body == body) {
            let prop = self.props.remove(index);
            context.world.despawn(prop.entity);
            let _ = context.ports.physics.remove_body(body);
        }
    }

    /// The nearest machine of the map that a player can reach: which it is, what, where its
    /// foot is and the compass direction it faces in radians.
    pub(in crate::play::server) fn standing_machine(
        &self,
        player: &Player,
    ) -> Option<(StandingKey, MachineKind, Geodetic, f64)> {
        if self.gear.machine.enabled < 0.5 {
            return None;
        }
        let here = player.place.to_ecef();
        self.damage
            .outdoors_near(here, REACH_M)
            .filter_map(|(key, kind, foot, heading_rad)| {
                let far_m = foot.distance(here);
                let machine = machine_of(kind).filter(|_| far_m <= REACH_M)?;
                Some((key, machine, foot, heading_rad, far_m))
            })
            .min_by(|a, b| a.4.total_cmp(&b.4))
            .map(|(key, machine, foot, heading_rad, _)| {
                // The models of these are drawn about the middle of all they are, and machines
                // turn about the middle of what they stand on, which is farther back.
                let back_m = match machine {
                    MachineKind::Digger => DIGGER_BACK_M,
                    MachineKind::QuayCrane => QUAY_CRANE_BACK_M,
                    _ => 0.0,
                };
                let stands = standing(Geodetic::from_ecef(foot), heading_rad);
                let back = stands.rotation * (Vec3::Z * back_m);
                let foot = Geodetic::from_ecef(foot + back.as_dvec3());
                (key, machine, foot, heading_rad)
            })
    }

    /// Makes a machine of the map one that is worked, and gives its number among the crafts.
    pub(in crate::play::server) fn work_standing(
        &mut self,
        (key, kind, foot, heading_rad): (StandingKey, MachineKind, Geodetic, f64),
        context: &mut ServerContext<'_>,
    ) -> Option<usize> {
        self.damage.take_away(key, context.ports.physics.as_mut())?;
        let craft = Craft::Machine(Worked::at_rest(kind, heading_rad, 0.0));
        let index = self.add_craft(context, craft, foot, heading_rad);
        self.machines.taken.push(Taken {
            key,
            foot: foot.to_ecef(),
            what: TakenAs::Machine(self.crafts.get(index)?.net_id),
        });
        Some(index)
    }

    /// Whether a machine came from where it stood on the map.
    pub(in crate::play::server) fn is_of_the_map(&self, id: ow_session::NetId) -> bool {
        let taken = self.machines.taken.iter();
        self.is_over_a_site(id)
            || taken
                .map(|one| &one.what)
                .any(|what| matches!(what, TakenAs::Machine(of) if *of == id))
    }

    /// The record of damage as a save keeps it: what machines have taken from where it stood is
    /// not kept elsewhere, and stands there again, as does what players have off the shelves of
    /// shops and have not paid for.
    pub(in crate::play::server) fn damage_as_kept(&self) -> ow_destruction::DamageBook {
        let mut book = self.damage.book.clone();
        for one in &self.machines.taken {
            book.set(one.key.0, one.key.1, Condition::AS_BUILT);
        }
        self.nobody_owes(&mut book);
        book
    }

    /// Where something that was taken is now. Nothing once it is gone.
    fn taken_is_at(&self, one: &Taken, physics: &dyn PhysicsPort) -> Option<DVec3> {
        match one.what {
            TakenAs::Loose(body) => {
                self.props.iter().find(|prop| prop.body == body)?;
                Some(physics.body_state(body).ok()?.transform.translation)
            }
            TakenAs::Machine(id) => {
                let unit = self.crafts.iter().find(|unit| unit.net_id == id)?;
                Some(unit.place.to_ecef())
            }
        }
    }

    /// Puts what was taken back where it stood, once nobody is near or the town has mended it.
    pub(super) fn put_taken_back(&mut self, context: &mut ServerContext<'_>) {
        if self.machines.taken.is_empty()
            || !context.clock.tick().0.is_multiple_of(LOOK_EVERY_TICKS)
        {
            return;
        }
        let watchers = self.watchers();
        let is_left = |at: DVec3| {
            watchers
                .iter()
                .all(|watcher| watcher.distance(at) > BACK_BEYOND_M)
        };
        for one in std::mem::take(&mut self.machines.taken) {
            let Some(at) = self.taken_is_at(&one, context.ports.physics.as_ref()) else {
                continue;
            };
            let is_used = match one.what {
                TakenAs::Loose(body) => self.machines.holds(body) || !self.slings.holds_not(body),
                TakenAs::Machine(id) => {
                    let unit = self.crafts.iter().find(|unit| unit.net_id == id);
                    unit.is_some_and(|unit| unit.rider.is_some())
                        || self.machines.held_by(id).is_some()
                }
            };
            let (tile, object) = one.key;
            let is_mended = self.damage.book.condition(tile, object) == Condition::AS_BUILT;
            if is_used || !(is_mended || is_left(at) && is_left(one.foot)) {
                self.machines.taken.push(one);
                continue;
            }
            match one.what {
                TakenAs::Loose(body) => self.take_load_away(body, context),
                TakenAs::Machine(id) => {
                    let index = self.crafts.iter().position(|unit| unit.net_id == id);
                    if let Some(index) = index {
                        self.send_off_craft(index, context);
                    }
                }
            }
            self.damage.book.set(tile, object, Condition::AS_BUILT);
        }
    }
}
