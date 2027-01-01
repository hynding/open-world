//! What moves fast enough to knock someone down, and the players it hits.
//!
//! Cars and motorcycles are gathered into one list each tick. The people
//! on the streets, the players on foot and the animals are all judged
//! against it by the same measure: whether they are inside the vehicle's
//! outline, or will be before the next tick.

use super::craft::Craft;
use super::ragdoll::{Fall, Falling, Ragdoll};
use super::{Around, PlayServer};
use crate::ServerContext;
use ow_agents::ConflictRules;
use ow_bodies::Region;
use ow_character::Mode;
use ow_entity::World;
use ow_flight::{HelicopterMake, PlaneMake};
use ow_geo::{Geodetic, LocalFrame};
use ow_math::{DVec3, Quat, Vec3};
use ow_port_net::PeerId;
use ow_port_physics::PhysicsPort;
use ow_vehicles::MachineKind;

/// How far past the sides and ends of a vehicle a player drives someone is
/// still struck by it, in metres: about half a person.
const BODY_REACH_M: f32 = 0.35;
/// How far past the sides and ends of a car in traffic someone is struck by
/// it, in metres. Its driver steers past people, so it has to touch them.
const TRAFFIC_REACH_M: f32 = 0.1;
/// How far above and below a vehicle's middle someone's feet may be and
/// still be struck, in metres.
const FEET_WITHIN_M: f32 = 1.6;
/// How much slower the head of someone struck by a vehicle is thrown than
/// their legs, as a share of the throw.
pub(super) const STRUCK_LOW: f32 = -0.4;
/// A vehicle this fast hurts someone as much as any does, in metres per
/// second, and how sore it then leaves their legs, 0 to 1.
pub(super) const HURTS_MOST_M_S: f64 = 15.0;
pub(super) const HURTS_MOST: f64 = 0.7;
/// How wide and long a motorcycle with its rider is where it strikes, in
/// metres.
const BIKE_SIZE_M: (f32, f32) = (0.7, 2.0);
const HORSE_SIZE_M: (f32, f32) = (0.7, 2.3);
const SCOOTER_SIZE_M: (f32, f32) = (0.5, 1.2);
/// The same for an aeroplane: its nose and body, not its wings.
const PLANE_SIZE_M: (f32, f32) = (1.6, 7.0);
/// The same for a helicopter: its cabin, not its tail or rotor.
const HELICOPTER_SIZE_M: (f32, f32) = (1.6, 4.0);
const JET_SIZE_M: (f32, f32) = (1.9, 13.0);
const HEAVY_HELICOPTER_SIZE_M: (f32, f32) = (2.6, 7.0);
/// The same for a boat.
const BOAT_SIZE_M: (f32, f32) = (2.2, 6.0);
/// The same for a sailing dinghy.
const DINGHY_SIZE_M: (f32, f32) = (1.6, 4.2);
/// The same for a jet ski.
const JET_SKI_SIZE_M: (f32, f32) = (1.2, 3.3);
const PADDLEBOARD_SIZE_M: (f32, f32) = (0.8, 3.4);
const KAYAK_SIZE_M: (f32, f32) = (0.62, 4.4);
const WINDSURFER_SIZE_M: (f32, f32) = (0.65, 2.45);

/// How far a car in traffic has come into somebody before it pushes them aside, in metres.
const NUDGES_FROM_M: f32 = 0.02;
/// The highest over its middle that the feet of whoever it pushes are, in metres: whoever is
/// higher stands on it.
const NUDGES_UP_TO_M: f32 = 0.5;
/// How fast it does, in metres per second: faster than cars come up to people whom they do
/// not knock down.
const NUDGES_M_S: f64 = 4.0;

/// A moving vehicle as whoever is in its way meets it.
pub(super) struct Oncoming {
    /// The player at its controls, if there is one.
    pub(super) by: Option<PeerId>,
    /// What it is, as a sentence names it.
    pub(super) name: &'static str,
    /// Whether it is a car in traffic.
    pub(super) in_traffic: bool,
    /// Where its middle is, in Earth-centred metres.
    pub(super) middle: DVec3,
    /// Which way it is turned.
    pub(super) rotation: Quat,
    /// How it is moving, in metres per second in the world's frame.
    pub(super) velocity: Vec3,
    /// Half its width and half its length, with the reach of a body added,
    /// in metres.
    pub(super) half_m: (f32, f32),
}

/// Someone knocked down: which player did it, where, and how fast they
/// were going in metres per second.
pub(super) struct Knocked {
    pub(super) by: Option<PeerId>,
    /// The number of the person on the street who was struck, unless it was
    /// a player.
    pub(super) id: Option<u64>,
    /// What struck them, as a sentence names it.
    pub(super) name: &'static str,
    pub(super) at: Geodetic,
    pub(super) speed_m_s: f64,
}

impl Oncoming {
    /// How fast it goes, in metres per second.
    pub(super) fn speed_m_s(&self) -> f64 {
        f64::from(self.velocity.length())
    }

    /// Whether it weighs as much as a car, which crushes what it comes over.
    pub(super) fn is_heavy(&self) -> bool {
        self.in_traffic || self.name == "a car"
    }

    /// Half its own width and half its length, in metres.
    pub(super) fn outline_m(&self) -> (f32, f32) {
        let reach_m = if self.in_traffic {
            TRAFFIC_REACH_M
        } else {
            BODY_REACH_M
        };
        (self.half_m.0 - reach_m, self.half_m.1 - reach_m)
    }

    /// Whether it strikes someone whose feet are at a place now or in the
    /// next `dt` seconds.
    pub(super) fn strikes(&self, feet: DVec3, dt: f64) -> bool {
        let way = (feet - self.middle).as_vec3();
        let goes_m = self.velocity.length() * dt as f32;
        let farthest_m = self.half_m.0 + self.half_m.1 + FEET_WITHIN_M + goes_m;
        // Nearly everyone is nowhere near.
        if way.length_squared() > farthest_m * farthest_m {
            return false;
        }
        let to_vehicle = self.rotation.inverse();
        let offset = to_vehicle * way;
        let ahead = to_vehicle * self.velocity * dt as f32;
        offset.y.abs() < FEET_WITHIN_M
            && [offset, offset - ahead]
                .into_iter()
                .any(|offset| offset.x.abs() < self.half_m.0 && offset.z.abs() < self.half_m.1)
    }

    /// The ways out of its way for whoever has their feet at a place, and how far
    /// each is in metres, the nearest first. Empty for whoever is not in it.
    fn ways_out(&self, feet: DVec3) -> Vec<(Vec3, f32)> {
        let offset = self.rotation.inverse() * (feet - self.middle).as_vec3();
        let (wide_m, long_m) = self.half_m;
        let is_in = offset.x.abs() < wide_m && offset.z.abs() < long_m;
        if !(-FEET_WITHIN_M..NUDGES_UP_TO_M).contains(&offset.y) || !is_in {
            return Vec::new();
        }
        let mut ways = vec![
            (Vec3::X, wide_m - offset.x),
            (-Vec3::X, wide_m + offset.x),
            (Vec3::Z, long_m - offset.z),
            (-Vec3::Z, long_m + offset.z),
        ];
        ways.sort_by(|a, b| a.1.total_cmp(&b.1));
        for (way, _) in &mut ways {
            *way = self.rotation * *way;
        }
        ways
    }

    /// How someone at a place, who faces a compass direction in radians,
    /// is sent flying by it.
    pub(super) fn throws(&self, at: Geodetic, facing_rad: f64, rules: &ConflictRules) -> Fall {
        let up = LocalFrame::at(at).up.as_vec3();
        Fall {
            velocity: self.velocity * rules.throw_share.clamp(0.0, 2.0) as f32
                + up * rules.lift_m_s.max(0.0) as f32,
            topple: STRUCK_LOW,
            facing_rad,
        }
    }
}

impl Around<'_> {
    /// Moves whoever has their feet at `feet` in the frame for `dt` seconds out of the way of
    /// a car in traffic or a tram that has come up against them. They go the nearest way that
    /// is free all the way out. `others` are the places of everyone else, in Earth-centred
    /// metres.
    pub(super) fn nudge(
        &self,
        feet: &mut DVec3,
        traffic: &[Oncoming],
        others: impl Iterator<Item = DVec3> + Clone,
        dt: f64,
    ) {
        let at = self.frame.to_world(*feet);
        let near = traffic.iter().filter(|car| {
            let reach_m = f64::from(car.half_m.0 + car.half_m.1);
            car.middle.distance(at) < reach_m
        });
        for car in near {
            let from = *feet;
            let towards = |(way, left_m): (Vec3, f32)| {
                let way = self.frame.direction_to_local(way.as_dvec3());
                (DVec3::new(way.x, 0.0, way.z), f64::from(left_m))
            };
            let is_free = |(way, left_m): &(DVec3, f64)| {
                let motion = *way * *left_m;
                let out = self.frame.to_world(from + motion);
                let mut others = others.clone();
                !others.any(|at| at.distance(out) < self.rules.radius_m * 2.0)
                    && self
                        .sweep_body(from, motion)
                        .is_none_or(|(_, body)| self.traffic.contains(&body))
            };
            let mut ways = car.ways_out(at).into_iter().map(towards);
            if let Some((way, left_m)) = ways.find(is_free) {
                *feet += way * left_m.min(NUDGES_M_S * dt);
            }
        }
    }
}

impl PlayServer {
    /// The cars in traffic and the trams as they come up against people without striking them.
    pub(super) fn nudging(&self) -> Vec<Oncoming> {
        let reach_m = self.character_rules.radius_m as f32 - NUDGES_FROM_M;
        let trams = self.trams.oncoming(reach_m);
        let trains = self.railway.oncoming(reach_m);
        self.traffic
            .oncoming(reach_m)
            .chain(trams)
            .chain(trains)
            .collect()
    }

    /// Everything that moves fast enough to knock someone down.
    pub(super) fn oncoming(&self, physics: &dyn PhysicsPort) -> Vec<Oncoming> {
        let least_m_s = self.town.conflict.knock_least_m_s;
        self.every_vehicle(physics)
            .filter(|vehicle| vehicle.speed_m_s() >= least_m_s)
            .filter(|vehicle| {
                let is_safe = |middle| self.safety.covers(Geodetic::from_ecef(middle));
                self.safety.is_nowhere() || !is_safe(vehicle.middle)
            })
            .collect()
    }

    /// Everything that drives, rides, flies or floats, moving or not.
    pub(super) fn every_vehicle<'a>(
        &'a self,
        physics: &'a dyn PhysicsPort,
    ) -> impl Iterator<Item = Oncoming> + 'a {
        let half =
            |width: f32, length: f32, reach: f32| (width * 0.5 + reach, length * 0.5 + reach);
        let cars = self
            .cars
            .iter()
            .filter(|unit| !unit.gone)
            .filter_map(move |unit| {
                let state = physics.body_state(unit.body).ok()?;
                Some(Oncoming {
                    by: unit.driver,
                    name: "a car",
                    in_traffic: false,
                    middle: state.transform.translation,
                    rotation: state.transform.rotation,
                    velocity: state.linear_velocity,
                    half_m: half(
                        unit.made.width_m as f32,
                        unit.made.length_m as f32,
                        BODY_REACH_M,
                    ),
                })
            });
        let crafts = self.crafts.iter().filter_map(move |unit| {
            let velocity = unit.craft.velocity();
            // Under way they face the way they go.
            let heading_rad = velocity.x.atan2(-velocity.z);
            let (name, size) = match &unit.craft {
                Craft::Bike(_) => ("a motorcycle", BIKE_SIZE_M),
                Craft::DirtBike(_) => ("a dirt bike", BIKE_SIZE_M),
                Craft::Kayak(_) => ("a kayak", KAYAK_SIZE_M),
                Craft::Cycle(_) | Craft::DockCycle(_) => ("a bicycle", BIKE_SIZE_M),
                Craft::Scooter(_) => ("a scooter", SCOOTER_SIZE_M),
                Craft::Skateboard(_) => ("a skateboard", SCOOTER_SIZE_M),
                Craft::Skates(_) => ("a skater", SCOOTER_SIZE_M),
                Craft::Horse { .. } => ("a horse", HORSE_SIZE_M),
                Craft::Plane {
                    make: PlaneMake::Jet,
                    ..
                } => ("a jet", JET_SIZE_M),
                Craft::Plane { .. } => ("an aeroplane", PLANE_SIZE_M),
                Craft::Helicopter {
                    make: HelicopterMake::Heavy,
                    ..
                } => ("a heavy helicopter", HEAVY_HELICOPTER_SIZE_M),
                Craft::Helicopter { .. } => ("a helicopter", HELICOPTER_SIZE_M),
                Craft::Boat(_) => ("a boat", BOAT_SIZE_M),
                Craft::Dinghy(_) => ("a dinghy", DINGHY_SIZE_M),
                Craft::JetSki(_) => ("a jet ski", JET_SKI_SIZE_M),
                Craft::Paddleboard(_) => ("a paddleboard", PADDLEBOARD_SIZE_M),
                Craft::Windsurfer(_) => ("a windsurfer", WINDSURFER_SIZE_M),
                Craft::Machine(worked) => {
                    let kind = worked.machine.kind;
                    let name = match kind {
                        MachineKind::Forklift => "a forklift",
                        MachineKind::PalletTruck => "a pallet truck",
                        MachineKind::Digger => "a digger",
                        MachineKind::QuayCrane | MachineKind::TowerCrane => return None,
                    };
                    let [wide_m, _, long_m] = kind.body_m();
                    (name, (wide_m as f32, long_m as f32))
                }
                Craft::Sub(_) => return None,
            };
            let transform = Self::person_transform(unit.place, heading_rad);
            Some(Oncoming {
                by: unit.rider,
                name,
                in_traffic: false,
                middle: transform.translation,
                rotation: transform.rotation,
                velocity: LocalFrame::at(unit.place)
                    .direction_to_world(velocity)
                    .as_vec3(),
                half_m: half(size.0, size.1, BODY_REACH_M),
            })
        });
        cars.chain(crafts)
            .chain(self.traffic.oncoming(TRAFFIC_REACH_M))
            .chain(self.trams.oncoming(TRAFFIC_REACH_M))
            .chain(self.railway.oncoming(TRAFFIC_REACH_M))
            .chain(self.slides.oncoming(TRAFFIC_REACH_M))
            .chain(self.astray().map(|astray| astray.oncoming(TRAFFIC_REACH_M)))
    }

    /// Knocks down the players on foot whom a vehicle has reached.
    pub(super) fn knock_players(&mut self, vehicles: &[Oncoming], dt: f64) -> Vec<Knocked> {
        let rules = self.town.conflict;
        let mut knocked = Vec::new();
        for (peer, player) in &mut self.players {
            let on_foot = player.driving.is_none()
                && player.riding.is_none()
                && player.air.is_none()
                && !player.is_carried()
                && player.world_known
                && player.character.mode == Mode::OnFoot
                && player.character.is_alive();
            if !on_foot || player.composure.is_down() {
                continue;
            }
            let feet = player.place.to_ecef();
            let Some(vehicle) = vehicles.iter().find(|vehicle| {
                let over = LocalFrame::at(player.place)
                    .direction_to_world(player.character.velocity_over_ground());
                // Whoever goes along with it, on its roof, is not run over.
                let nearing_m_s = vehicle.velocity.as_dvec3().distance(over);
                vehicle.by != Some(*peer)
                    && nearing_m_s >= rules.knock_least_m_s
                    && vehicle.strikes(feet, dt)
            }) else {
                continue;
            };
            if !player.composure.knock(vehicle.speed_m_s(), &rules) {
                continue;
            }
            let hurt = (vehicle.speed_m_s() / HURTS_MOST_M_S).clamp(0.0, 1.0) * HURTS_MOST;
            player.fighter.injuries.harm(Region::Legs, hurt);
            player.fighter.injuries.harm(Region::Torso, hurt * 0.5);
            // It costs health as a blow does, and never the last of it.
            let full = self.character_rules.health;
            let least = self.town.strike.health_least.clamp(0.0, 1.0) * full;
            let left = (player.character.health - hurt * full * 0.5).max(least);
            player.character.health = player.character.health.min(left);
            player.fall = Some(vehicle.throws(player.place, player.character.facing_rad, &rules));
            knocked.push(Knocked {
                id: None,
                by: vehicle.by,
                name: vehicle.name,
                at: player.place,
                speed_m_s: vehicle.speed_m_s(),
            });
        }
        knocked
    }

    /// Lets the players who went down fall limp, and follows those who
    /// tumble or lie until they start to get up.
    pub(super) fn step_limp_players(&mut self, dt: f64, context: &mut ServerContext<'_>) {
        let physics = context.ports.physics.as_mut();
        let world = &mut *context.world;
        let conflict = self.town.conflict;
        let rules = self.ragdoll_rules;
        let seconds = context.clock.simulated_seconds();
        let sea_m = self.config.ocean.level_m();
        let gravity_m_s2 = self.nature().gravity_m_s2;
        let peers: Vec<PeerId> = self.players.keys().copied().collect();
        for peer in peers {
            let color = self
                .players
                .get(&peer)
                .map_or(super::PERSON_COLOR, |player| self.color_of(player, seconds));
            let room = self.may_go_limp();
            let plan = self.person_plan();
            let Some(player) = self.players.get_mut(&peer) else {
                continue;
            };
            if let Some(fall) = player.fall.take()
                && room
                && player.ragdoll.is_none()
                && player.composure.is_flat()
            {
                Self::player_goes_limp(player, &fall, (&plan, color), &rules, physics, world);
            }
            let Some(ragdoll) = player.ragdoll.as_mut().filter(|ragdoll| ragdoll.is_limp()) else {
                continue;
            };
            let under = self.ground.surface_m(
                player.place.latitude_rad,
                player.place.longitude_rad,
                player.place.height_m,
            );
            let water = under
                .filter(|under| *under < sea_m)
                .map(|_| (sea_m, gravity_m_s2));
            let before = player.place.to_ecef();
            ragdoll.step(dt, under, water, &rules, physics, world);
            player.place = ragdoll.place();
            let moved = LocalFrame::at(player.place)
                .direction_to_local(player.place.to_ecef() - before)
                / dt.max(1e-6);
            player.speed_m_s = moved.x.hypot(moved.z) as f32;
            player.climb_m_s = moved.y as f32;
            let floor = under
                .unwrap_or(player.place.height_m)
                .max(water.map_or(f64::MIN, |(water_m, _)| water_m));
            player.above_m = (player.place.height_m - floor).max(0.0) as f32;
            player.sprinting = false;
            // Nobody gets up before they have come to rest.
            if ragdoll.is_still() || !player.composure.is_about_to_rise(dt) {
                player.composure.pass(dt, &conflict);
            }
            if !player.composure.is_flat() {
                // From here on they are moved as anyone on foot is.
                ragdoll.gather(physics);
                player.character.velocity = DVec3::ZERO;
                player.character.mode = Mode::Falling;
            }
        }
    }

    fn player_goes_limp(
        player: &mut super::Player,
        fall: &Fall,
        (plan, color): (&ow_bodies::BodyPlan, [f32; 4]),
        rules: &ow_bodies::RagdollRules,
        physics: &mut dyn PhysicsPort,
        world: &mut World,
    ) {
        let who = Falling {
            plan,
            entity: player.entity,
            color,
            person: true,
            feet: Self::person_transform(player.place, fall.facing_rad),
            velocity: fall.velocity,
            topple: fall.topple,
        };
        player.ragdoll = Ragdoll::start(&who, rules, physics, world);
        if player.ragdoll.is_some()
            && let Some(body) = player.body.take()
        {
            let _ = physics.remove_body(body);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_bus_pushes_whoever_it_has_come_over_out_the_nearest_way() {
        let bus = Oncoming {
            by: None,
            name: "a bus",
            in_traffic: true,
            middle: DVec3::new(10.0, 0.6, 0.0),
            rotation: Quat::IDENTITY,
            velocity: Vec3::ZERO,
            half_m: (1.5, 6.0),
        };
        let ways = |x: f64, y: f64, z: f64| bus.ways_out(DVec3::new(x, y, z));
        let aside = ways(11.2, 0.0, 1.0);
        assert!(aside[0].0.x > 0.99 && (aside[0].1 - 0.3).abs() < 1e-5);
        // The other side is next, should somebody stand there.
        assert!(aside[1].0.x < -0.99 && (aside[1].1 - 2.7).abs() < 1e-5);
        let ahead = ways(10.1, 0.0, -5.8);
        assert!(ahead[0].0.z < -0.99 && (ahead[0].1 - 0.2).abs() < 1e-5);
        // Beside it, and on its roof.
        assert!(ways(11.6, 0.0, 0.0).is_empty() && ways(10.0, 3.1, 0.0).is_empty());
    }
}
