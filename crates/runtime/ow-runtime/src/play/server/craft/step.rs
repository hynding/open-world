//! One tick of everything in `craft`: each is moved by its own module, and what came of it is
//! told, felt and shown here.

use super::afloat::{self, Breakers};
use super::kind::Craft;
use super::rules::GearRules;
use super::{LIGHT_KG, frame_under, place_of};
use super::{astride, helicopter, plane};
use crate::play::lead::{Wheels, run_dry};
use crate::play::server::car_fires::Which;
use crate::play::server::decks::{craft_body, is_solid, solid_at};
use crate::play::server::parts::{Shed, show_parts};
use crate::play::server::{Air, Around, PlayServer};
use crate::{PlayerInputs, ServerContext};
use ow_destruction::DestructionRules;
use ow_flight::Freefall;
use ow_geo::Geodetic;
use ow_math::{DVec3, Quat, Transform, Vec3};
use ow_port_net::PeerId;
use ow_port_physics::BodyId;
use ow_port_telemetry::Severity;
use ow_session::{Appearance, PlayerInput};
use ow_sound::NoiseKind;
use ow_weather::Weather;
use std::collections::HashSet;

/// Where a craft has got to in the local frame it began the tick in, in metres, and how it is
/// turned in the world.
pub(super) type Placed = (DVec3, Quat);

/// What one craft meets in one tick, and who is on it.
pub(super) struct Tick<'a> {
    /// How long the tick is, in seconds.
    pub(super) dt: f64,
    pub(super) around: &'a Around<'a>,
    /// The rules as they are for it with the parts it has lost, and as they were made.
    pub(super) gear: &'a GearRules,
    pub(super) made: &'a GearRules,
    pub(super) weather: &'a Weather,
    /// The things that are too light to stop an aircraft.
    pub(super) light: &'a HashSet<BodyId>,
    pub(super) breaking: &'a DestructionRules,
    pub(super) place: Geodetic,
    /// The height of its place, in metres.
    pub(super) height_m: f64,
    /// Which of the craft it is, who rides it and what they press.
    pub(super) index: usize,
    pub(super) rider: Option<PeerId>,
    pub(super) input: Option<PlayerInput>,
    /// Whether its tank is empty.
    pub(super) is_dry: bool,
    /// What hangs on a line under it weighs so much, in kilograms.
    pub(super) slung_kg: f64,
}

impl Tick<'_> {
    /// The share of a car's strength that losing so many metres per second at once costs.
    pub(super) fn crash(&self, lost_m_s: f64) -> f64 {
        ow_destruction::crash(lost_m_s, self.dt, self.breaking).0
    }
}

/// What came of a tick besides where a craft is.
#[derive(Default)]
pub(super) struct Toll {
    /// The blows it took: what lay so in its own axes, and the share of a car's strength
    /// that cost.
    pub(super) blows: Vec<(Vec3, f64)>,
    /// The parts that came off.
    pub(super) off: Vec<usize>,
    /// Riders who were hurt, at how many metres per second, and off which craft they fell.
    /// `usize::MAX` leaves them on theirs.
    pub(super) thrown: Vec<(PeerId, usize, f64)>,
    /// What is written in the log.
    pub(super) told: Vec<String>,
    /// What was heard of it where it is, each with how hard in joules.
    pub(super) heard: Vec<(NoiseKind, f64)>,
    /// What riders are told on the screen.
    pub(super) said: Vec<(PeerId, &'static str)>,
    /// Loose things that were run into, and the push each is given, in kilogram metres per
    /// second in the world.
    pub(super) shoved: Vec<(BodyId, DVec3)>,
    /// What its engine gave, in watts.
    pub(super) power_w: f64,
    /// How much higher than its place it is shown, in metres.
    pub(super) lift_m: f64,
}

/// How long a rider is told something, in seconds.
const SAID_FOR_S: f64 = 2.0;

/// What a craft that is ridden on the ground goes on.
fn wheels_of(craft: &Craft) -> Wheels {
    match craft {
        Craft::Cycle(_) | Craft::DockCycle(_) => Wheels::Bicycle,
        Craft::Scooter(_) => Wheels::Scooter,
        Craft::Skateboard(_) => Wheels::Skateboard,
        Craft::Skates(_) => Wheels::Skates,
        Craft::Horse { .. } => Wheels::Hooves,
        Craft::DirtBike(_) => Wheels::DirtBike,
        _ => Wheels::Motorcycle,
    }
}

impl PlayServer {
    /// Moves everything in this module that is ridden, flown, sailed or dived in.
    pub(in crate::play::server) fn step_crafts(
        &mut self,
        inputs: &PlayerInputs,
        dt: f64,
        context: &mut ServerContext<'_>,
    ) {
        let physics = &*context.ports.physics;
        let made = self.gear;
        let skies = self.skies();
        let breaking = self.damage.rules;
        let mut shed: Vec<Shed> = Vec::new();
        let mut thrown = Vec::new();
        let mut told = Vec::new();
        let mut said = Vec::new();
        let mut shoved = Vec::new();
        let (surf, surf_map) = (self.surf.rules, self.surf_map());
        let breakers = Breakers {
            rules: &surf,
            map: &surf_map,
        };
        // What an aircraft does not run into.
        let light: HashSet<BodyId> = self
            .props
            .iter()
            .filter(|prop| prop.mass_kg <= LIGHT_KG)
            .map(|prop| prop.body)
            .chain(self.damage.loose())
            .chain(self.slings.bodies())
            .collect();
        // Where the boats with decks are now.
        let mut decks: Vec<(BodyId, Transform)> = Vec::new();
        for (index, unit) in self.crafts.iter_mut().enumerate() {
            let rider = unit.rider;
            let weather = rider
                .and_then(|peer| self.players.get(&peer))
                .map_or_else(|| *skies.at(unit.place.to_ecef()), |player| player.weather);
            let frame = frame_under(unit.place);
            let gear = match unit.wear.worn() {
                Some((build, parts)) => made.worn(build, parts),
                None => made,
            };
            let went = unit.craft.velocity();
            let around = Around {
                frame,
                ground: &self.ground,
                physics,
                ocean: &self.config.ocean,
                inflow: &self.surges.inflow,
                seconds: context.clock.simulated_seconds(),
                ignore: unit.solid,
                rules: &self.character_rules,
                people: &[],
                ladders: &[],
                stems: &[],
                escalators: (&[], 0.0),
                carried_m_s: DVec3::ZERO,
                traffic: &[],
                others: &[],
            };
            let is_dry = unit.is_dry(&self.garage.fuel);
            let activity = unit.craft.activity();
            let input = rider.and_then(|peer| inputs.of(peer)).map(|input| {
                if is_dry {
                    run_dry(input, activity)
                } else {
                    *input
                }
            });
            if is_dry {
                unit.craft.close_throttle();
            }
            let tick = Tick {
                dt,
                around: &around,
                gear: &gear,
                made: &made,
                weather: &weather,
                light: &light,
                breaking: &breaking,
                place: unit.place,
                height_m: unit.place.height_m,
                index,
                rider,
                input,
                is_dry,
                slung_kg: self.slings.felt_kg(unit.entity),
            };
            let mut toll = Toll::default();
            let wheels = wheels_of(&unit.craft);
            let mut going = astride::Going {
                wheels,
                footing: self.garage.ground.footing(
                    unit.ground,
                    weather.wetness,
                    gear.grip_in(&weather),
                ),
                sprints: false,
                props: &self.props,
            };
            match wheels {
                Wheels::DirtBike => going.footing = gear.dirt_bike.grips(going.footing),
                Wheels::Bicycle => {
                    // Sprinting on the pedals costs what it costs on
                    // foot.
                    let hard = input.is_some_and(|input| input.sprint && input.forward > 0.0);
                    going.sprints = rider
                        .and_then(|peer| self.players.get_mut(&peer))
                        .is_some_and(|player| {
                            player.character.exert(dt, hard, &self.character_rules)
                        });
                }
                // Whoever sits has their breath back in a while.
                _ => {
                    if let Some(player) = rider.and_then(|peer| self.players.get_mut(&peer)) {
                        player.character.exert(dt, false, &self.character_rules);
                    }
                }
            }
            let look = context.world.get_mut::<Appearance>(unit.entity);
            let placed = match &mut unit.craft {
                craft @ Craft::Plane { .. } => plane::step(
                    craft,
                    &tick,
                    &mut unit.wear,
                    (context.world, unit.entity),
                    &mut toll,
                ),
                craft @ Craft::Helicopter { .. } => {
                    helicopter::step(craft, &tick, &mut unit.wear, look, &mut toll)
                }
                craft @ (Craft::Boat(_)
                | Craft::Dinghy(_)
                | Craft::JetSki(_)
                | Craft::Paddleboard(_)
                | Craft::Kayak(_)
                | Craft::Windsurfer(_)) => afloat::step(craft, &tick, &breakers, look, &mut toll),
                Craft::Sub(sub) => afloat::dive(sub, &tick, &mut toll),
                Craft::Machine(worked) => {
                    let lifts_kg = gear.machine.lifts_kg(worked.machine.kind);
                    let work = self.machines.work(unit.net_id, lifts_kg, physics);
                    super::machine::step(worked, &tick, &work, look)
                }
                Craft::Horse { horse, leap, .. } => {
                    let rose_m = leap.step(
                        dt,
                        input.is_some_and(|input| input.jump),
                        horse.speed_m_s,
                        &gear.horse,
                        gear.nature.gravity_m_s2,
                    );
                    if leap.is_up() {
                        self.horses.jumped.extend(rider);
                        astride::leap(horse, leap, rose_m, &tick)
                    } else {
                        astride::step(horse, &going, &tick, &mut toll)
                    }
                }
                Craft::Bike(bike)
                | Craft::DirtBike(bike)
                | Craft::Cycle(bike)
                | Craft::DockCycle(bike)
                | Craft::Scooter(bike)
                | Craft::Skateboard(bike)
                | Craft::Skates(bike) => astride::step(bike, &going, &tick, &mut toll),
            };
            // Where nothing is known of the world under it, it holds still.
            let Some((position, rotation)) = placed else {
                continue;
            };
            for (towards, share) in toll.blows {
                let had = unit.wear.health;
                unit.wear
                    .crashed(towards, share, &gear.parts, &mut toll.off);
                let which = Which::Craft(unit.net_id);
                let (cost, left) = (had - unit.wear.health, unit.wear.health);
                self.car_fires.struck(which, towards, cost, left);
            }
            if let Some(fixings) = &mut unit.wear.fixings {
                toll.off
                    .extend(fixings.dragged(went.length() * dt, &gear.parts));
            }
            show_parts(context.world, unit.entity, unit.wear.parts());
            if !toll.off.is_empty() {
                shed.push(Shed {
                    entity: unit.entity,
                    parts: toll.off,
                    velocity: frame.direction_to_world(went).as_vec3(),
                });
            }
            thrown.extend(toll.thrown);
            told.extend(toll.told);
            said.extend(toll.said);
            shoved.extend(toll.shoved);
            unit.place = place_of(&frame, position);
            for (kind, energy_j) in toll.heard {
                self.noise.make(kind, unit.place.to_ecef(), energy_j);
            }
            if rider.is_some() {
                unit.burn(toll.power_w, dt, &self.garage.fuel);
            }
            if let Some(transform) = context.world.get_mut::<Transform>(unit.entity) {
                // On one wheel its middle is higher.
                transform.translation = unit.place.to_ecef() + frame.up * toll.lift_m;
                transform.rotation = rotation;
                let at = solid_at(&unit.craft, *transform);
                decks.extend(unit.solid.map(|solid| (solid, at)));
            }
        }
        for (solid, transform) in decks {
            let _ = context.ports.physics.set_body_transform(solid, transform);
        }
        self.solidify_crafts(context);
        self.throw_parts(shed, context);

        let until_s = context.clock.simulated_seconds() + SAID_FOR_S;
        for (peer, words) in said {
            if let Some(player) = self.players.get_mut(&peer) {
                player.said = Some((words.to_owned(), until_s));
            }
        }
        for line in told {
            context.ports.telemetry.log(Severity::Info, "play", &line);
        }

        if !shoved.is_empty() {
            self.craft_watch.shoved += shoved.len() as u32;
            for (body, push) in shoved {
                let _ = context.ports.physics.apply_impulse(body, push.as_vec3());
            }
        }
        context.world.insert_resource(self.craft_watch);
        for (peer, index, speed_m_s) in thrown {
            self.throw_rider(peer, index, speed_m_s);
        }
    }

    /// Hurts a rider who was stopped at `speed_m_s` metres per second, and tips them out of
    /// the craft at `index` unless that is `usize::MAX`. Whoever rides along with them fares no
    /// better.
    fn throw_rider(&mut self, peer: PeerId, index: usize, speed_m_s: f64) {
        let riding = self.players.get(&peer).and_then(|player| player.riding);
        let craft = riding.and_then(|index| self.crafts.get(index));
        let craft = craft.map(|unit| (unit.net_id, unit.place, unit.craft.velocity()));
        let friends: Vec<PeerId> = craft.map_or_else(Vec::new, |(id, ..)| {
            let all = self.players.iter();
            all.filter(|(_, player)| player.along.is_some_and(|along| along.vehicle == id))
                .map(|(peer, _)| *peer)
                .collect()
        });
        self.stopped_short(peer, speed_m_s);
        for friend in &friends {
            self.stopped_short(*friend, speed_m_s);
        }
        // Who has nothing left falls off what they ride.
        let off = self
            .players
            .get(&peer)
            .filter(|player| !player.character.is_alive())
            .and_then(|player| player.riding);
        let off = off.or(Some(index).filter(|index| *index != usize::MAX));
        if let Some(index) = off {
            // Out of a ditched aeroplane or a drowned motorcycle,
            // whatever speed it had is gone.
            self.thrown_off_craft(peer, index);
        }
        let Some((_, from, velocity)) = craft else {
            return;
        };
        for friend in friends {
            let is_gone = (self.players.get(&friend)).is_some_and(|it| !it.character.is_alive());
            if off.is_some() || is_gone {
                self.thrown_beside(friend, peer, from, velocity);
            }
        }
    }

    /// Takes from a player's health what it costs to be stopped at so many metres per second.
    fn stopped_short(&mut self, peer: PeerId, speed_m_s: f64) {
        let excess = speed_m_s - self.character_rules.safe_landing_speed_m_s;
        if let Some(player) = self.players.get_mut(&peer).filter(|_| excess > 0.0) {
            player.character.health = (player.character.health
                - excess * self.character_rules.fall_damage_per_m_s)
                .max(0.0);
        }
    }

    /// Throws whoever rode along off a craft at `from` with its velocity in metres per second,
    /// to the other side of it than whoever steered it came off at.
    fn thrown_beside(&mut self, friend: PeerId, rider: PeerId, from: Geodetic, velocity: DVec3) {
        let Some((place, is_falling)) = (self.players.get(&rider))
            .map(|rider| (rider.place, matches!(rider.air, Some(Air::Freefall(_)))))
        else {
            return;
        };
        let frame = frame_under(from);
        let off = frame.to_local(place.to_ecef());
        let beside = place_of(&frame, DVec3::new(-off.x, place.height_m, -off.z));
        self.is_put_out(friend);
        if let Some(player) = self.players.get_mut(&friend) {
            player.place = beside;
            player.world_known = true;
            if is_falling {
                let at = DVec3::new(0.0, beside.height_m, 0.0);
                player.air = Some(Air::Freefall(Freefall::new(at, velocity)));
            } else {
                player.character.velocity = velocity;
            }
        }
    }

    /// Makes aircraft solid while they stand empty, and no longer once somebody is in one.
    fn solidify_crafts(&mut self, context: &mut ServerContext<'_>) {
        let physics = context.ports.physics.as_mut();
        for unit in &mut self.crafts {
            let wants = is_solid(&unit.craft, unit.rider.is_some());
            match unit.solid {
                Some(solid) if !wants => {
                    let _ = physics.remove_body(solid);
                    unit.solid = None;
                }
                None if wants => {
                    if let Some(at) = context.world.get::<Transform>(unit.entity) {
                        unit.solid = craft_body(physics, &unit.craft, *at, &self.gear);
                    }
                }
                _ => {}
            }
        }
    }
}
