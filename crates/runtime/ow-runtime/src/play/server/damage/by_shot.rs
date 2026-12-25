//! What something thrown or fired breaks: the lamps of street lights.

use super::{Damage, StandingKey, Top};
use crate::ServerContext;
use crate::play::server::PlayServer;
use ow_destruction::{LAMP_GLASS, Material, damage_from, impact_energy_j};
use ow_geo::LocalFrame;
use ow_math::{DVec3, SeededRng, Transform, Vec3};
use ow_port_net::PeerId;
use ow_port_physics::Shape;
use ow_port_telemetry::Severity;
use ow_session::PrimitiveShape;
use ow_sound::NoiseKind;

/// Something that passes a lamp nearer than this hits it, in metres.
const LAMP_REACH_M: f64 = 0.4;
/// How much glass must break for a lamp to go out, in kilograms: its cover is
/// thin.
const GLASS_KG: f64 = 0.15;
/// The glass that comes down: how many shards, how large each is in metres,
/// how fast they fly apart in metres per second, and their colour.
const SHARDS: usize = 3;
const SHARD_M: Vec3 = Vec3::new(0.09, 0.01, 0.06);
const SHARDS_FLY_M_S: f64 = 0.8;
const SHARD_COLOR: [f32; 4] = [0.6, 0.66, 0.66, 1.0];

/// How far along the way from `from` to `to`, as a share of it, `at` is
/// passed within `reach_m` metres, if it is.
fn passes(from: DVec3, to: DVec3, at: DVec3, reach_m: f64) -> Option<f64> {
    let way = to - from;
    let share = ((at - from).dot(way) / way.length_squared().max(1e-12)).clamp(0.0, 1.0);
    ((from + way * share).distance(at) <= reach_m).then_some(share)
}

impl Damage {
    /// Where the lamp of a street light is, in Earth-centred metres, if what
    /// stands there has one that is whole.
    fn whole_lamp(&self, key: &StandingKey) -> Option<DVec3> {
        let trunk = self.trunks.get(key)?;
        let Top::Lamp((east_m, north_m)) = trunk.top else {
            return None;
        };
        if self.book.condition(key.0, key.1).wall_is_lost(LAMP_GLASS) {
            return None;
        }
        let frame = LocalFrame::at(trunk.foot);
        Some(frame.to_world(DVec3::new(east_m, trunk.height_m, -north_m)))
    }

    /// The first whole lamp of a street light that something on its way from
    /// `from` to `to` in `frame` meets, and how far along that is, as a share
    /// of the way.
    pub(in crate::play::server) fn lamp_met(
        &self,
        frame: &LocalFrame,
        (from, to): (DVec3, DVec3),
    ) -> Option<(f64, StandingKey)> {
        self.trunks
            .keys()
            .filter_map(|key| {
                let lamp = frame.to_local(self.whole_lamp(key)?);
                Some((passes(from, to, lamp, LAMP_REACH_M)?, *key))
            })
            .min_by(|a, b| a.0.total_cmp(&b.0))
    }
}

impl PlayServer {
    /// A street lamp is hit by something so heavy, in kilograms, and so fast,
    /// in metres per second, that `by` threw or fired. If that is enough for
    /// its glass it goes out, and the police hear of it.
    pub(in crate::play::server) fn lamp_is_hit(
        &mut self,
        by: PeerId,
        key: StandingKey,
        (mass_kg, speed_m_s): (f64, f64),
        context: &mut ServerContext<'_>,
    ) {
        let Some(lamp) = self.damage.whole_lamp(&key) else {
            return;
        };
        let energy_j = impact_energy_j(mass_kg, speed_m_s);
        let rules = &self.damage.rules;
        if damage_from(energy_j, speed_m_s, Material::Glass, GLASS_KG, rules) < 1.0 {
            self.noise.make(NoiseKind::Ball, lamp, 0.0);
            return;
        }
        let mut condition = self.damage.book.condition(key.0, key.1);
        condition.lose_wall(LAMP_GLASS);
        self.damage.book.set(key.0, key.1, condition);
        self.damage.lamps_broken += 1;
        self.noise
            .make(NoiseKind::Broke(Material::Glass), lamp, energy_j);
        let frame = LocalFrame::at_ecef(lamp);
        let mut rng = SeededRng::new(u64::from(key.1.index) ^ u64::from(key.0.x) << 32);
        for _ in 0..SHARDS {
            let mut any = || rng.range(-1.0, 1.0);
            let aside = DVec3::new(any(), -0.5, any());
            self.damage.throw(
                context,
                Transform::from_translation(lamp + frame.direction_to_world(aside * 0.2))
                    .with_rotation(frame.orientation().as_quat()),
                Shape::Cuboid {
                    half_extents_m: SHARD_M * 0.5,
                },
                (PrimitiveShape::Cuboid, SHARD_M, SHARD_COLOR),
                (Material::Glass, Material::Glass.density_kg_m3() as f32),
                frame.direction_to_world(aside * SHARDS_FLY_M_S).as_vec3(),
                aside.as_vec3() * 6.0,
            );
        }
        let _ = self.offend(by, self.town.law.push_heat, context);
        context.ports.telemetry.log(
            Severity::Info,
            "play",
            "something thrown put a street lamp out",
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_ball_breaks_the_glass_and_a_paint_ball_does_not() {
        let rules = ow_destruction::DestructionRules::default();
        let share = |mass_kg: f64, speed_m_s: f64| {
            let energy_j = impact_energy_j(mass_kg, speed_m_s);
            damage_from(energy_j, speed_m_s, Material::Glass, GLASS_KG, &rules)
        };
        // A rubber ball from a slingshot after some metres, and a tennis ball
        // thrown by hand.
        assert!(share(0.006, 25.0) >= 1.0 && share(0.058, 12.0) >= 1.0);
        assert!(share(0.003, 12.0) < 1.0);
    }

    #[test]
    fn what_goes_by_too_far_off_does_not_meet_it() {
        let (from, to) = (DVec3::ZERO, DVec3::new(10.0, 0.0, 0.0));
        let meets = |aside_m: f64| passes(from, to, DVec3::new(5.0, aside_m, 0.0), 0.4);
        assert_eq!(meets(0.3), Some(0.5));
        assert_eq!(meets(0.5), None);
    }
}
