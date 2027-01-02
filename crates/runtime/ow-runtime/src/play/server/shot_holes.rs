//! The holes that shots leave in what they go through: in the boards of a fence, and in the sides
//! of a vehicle, where they ride along.
//!
//! A hole closes when its fence falls, when its vehicle is mended or gone, and after the time in
//! the `shot` rules.

use super::damage::{Damage, StandingKey};
use crate::carried::facing_out;
use crate::spawn_replicated;
use ow_entity::{Entity, World};
use ow_math::{DVec3, Transform, Vec3};
use ow_port_physics::{BodyId, PhysicsPort};
use ow_props::Prop;
use ow_session::{Appearance, CarriedAt, NetId, OnHull, PrimitiveShape};

/// The most holes at once. The oldest close first.
const HOLES_AT_MOST: usize = 80;
/// How wide a hole is where a shot goes in, in metres: so many times what is shot, and no less
/// than can be seen. Where it comes out more is torn off.
const WIDE_TIMES: f32 = 3.0;
const WIDE_LEAST_M: f32 = 0.045;
const OUT_TIMES: f32 = 1.35;
/// What is laid bare at the rim of a hole in wood and in painted steel.
const FRESH_WOOD: [f32; 4] = [0.5, 0.34, 0.18, 1.0];
const BARE_STEEL: [f32; 4] = [0.42, 0.43, 0.45, 1.0];
/// How far a hole is drawn over the surface it is in, in metres.
const OVER_M: f32 = 0.001;
/// How far a vehicle may go before the server moves the place it keeps for a hole in it, in
/// metres. Clients draw it on the vehicle either way.
const LAG_M: f64 = 5.0;

/// What a hole is in.
#[derive(Debug, Clone, Copy)]
pub(super) enum Holed {
    /// A length of fence.
    Panel(StandingKey),
    /// A vehicle with this body.
    Vehicle(BodyId, NetId),
}

struct Hole {
    entity: Entity,
    until_s: f64,
    of: Holed,
    /// Where it is on a vehicle, in metres along the vehicle's own axes.
    on: Vec3,
}

/// The holes there are.
#[derive(Default)]
pub(super) struct ShotHoles {
    holes: Vec<Hole>,
    /// The bodies of the vehicles that were mended since the last tick.
    mended: Vec<BodyId>,
}

impl ShotHoles {
    /// How many there are.
    pub(super) fn count(&self) -> usize {
        self.holes.len()
    }

    /// Closes the holes in a vehicle that is as good as new again.
    pub(super) fn mend(&mut self, body: BodyId) {
        self.mended.push(body);
    }

    /// Makes the two holes of something `radius_m` in radius that went through something: where
    /// it went in and where it came out, each with the direction out of the surface there, in the
    /// world's axes. They close at `until_s`.
    pub(super) fn pierce(
        &mut self,
        of: Holed,
        [into, out]: [(DVec3, Vec3); 2],
        (radius_m, until_s): (f64, f64),
        physics: &dyn PhysicsPort,
        world: &mut World,
    ) {
        for ((at, normal), times) in [(into, 1.0), (out, OUT_TIMES)] {
            let wide_m = (radius_m as f32 * 2.0 * WIDE_TIMES).max(WIDE_LEAST_M) * times;
            let made = Prop::ShotHole.size_m();
            let size = made * (wide_m / made.x);
            // It lies on the surface, and its middle half its height over it.
            let at = at + (normal * (size.y * 0.5 + OVER_M)).as_dvec3();
            let shape = PrimitiveShape::Prop(Prop::ShotHole);
            let mut on = Vec3::ZERO;
            let look = match of {
                Holed::Panel(_) => Appearance::Primitive {
                    shape,
                    size,
                    color: FRESH_WOOD,
                },
                Holed::Vehicle(body, by) => {
                    let Ok(state) = physics.body_state(body) else {
                        continue;
                    };
                    let back = state.transform.rotation.inverse();
                    on = back.rotate((at - state.transform.translation).as_vec3());
                    Appearance::Carried {
                        by,
                        at: CarriedAt::Hull(OnHull::new(on, back.rotate(normal))),
                        shape,
                        size,
                        color: BARE_STEEL,
                        lights_m: 0.0,
                    }
                }
            };
            let turned = Transform::from_translation(at).with_rotation(facing_out(normal));
            let (entity, _) = spawn_replicated(world, turned, look);
            self.holes.push(Hole {
                entity,
                until_s,
                of,
                on,
            });
        }
        let over = self.holes.len().saturating_sub(HOLES_AT_MOST);
        for hole in self.holes.drain(..over) {
            world.despawn(hole.entity);
        }
    }

    /// One tick: closes those whose time is over or whose thing is gone, and keeps those in
    /// vehicles near them.
    pub(super) fn step(
        &mut self,
        seconds: f64,
        damage: &Damage,
        physics: &dyn PhysicsPort,
        world: &mut World,
    ) {
        let mended = std::mem::take(&mut self.mended);
        self.holes.retain(|hole| {
            let stays = seconds < hole.until_s
                && match hole.of {
                    Holed::Panel(key) => damage.panel_stands(&key),
                    Holed::Vehicle(body, _) if mended.contains(&body) => false,
                    Holed::Vehicle(body, _) => match physics.body_state(body) {
                        Ok(state) => {
                            let turned = state.transform.rotation;
                            let at =
                                state.transform.translation + turned.rotate(hole.on).as_dvec3();
                            if let Some(kept) = world.get_mut::<Transform>(hole.entity)
                                && kept.translation.distance(at) > LAG_M
                            {
                                kept.translation = at;
                            }
                            true
                        }
                        Err(_) => false,
                    },
                };
            if !stays {
                world.despawn(hole.entity);
            }
            stays
        });
    }
}
