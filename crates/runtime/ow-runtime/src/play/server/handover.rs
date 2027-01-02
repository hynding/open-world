//! Passing players to and from the neighbouring servers of one map.
//!
//! A server with an area hands a player on foot or at the wheel of a
//! car to the neighbour whose area they have gone into, once they are a
//! few metres past the edge: the neighbour is told who they are, where
//! they are, what they carry and what they drive, and their client is
//! told where to connect. A driven car goes with its driver. A player
//! handed to this server is kept like one who left a short while ago,
//! so that their hello puts them where they were.

use super::craft::{Craft, Worked};
use super::{Parked, PlayServer};
use crate::{Handovers, OutgoingHandover, ServerContext, ServerKey, spawn_replicated};
use ow_entity::Entity;
use ow_flight::{FLAPS_FULL, Flyer, Helicopter, HelicopterMake, PlaneMake, Rigging};
use ow_geo::Geodetic;
use ow_inventory::Inventory;
use ow_math::{DVec3, Transform, Vec3};
use ow_port_net::{Delivery, PeerId};
use ow_port_physics::BodyId;
use ow_port_telemetry::Severity;
use ow_session::{
    Across, Appearance, Guise, NetId, ReplicatedEntity, ServerArea, Snapshot, StandIn,
};
use ow_session::{HandedCar, HandedRide, Handover, MoveTo, RideKind, Rigged};
use ow_vehicles::{Bike, Boat, Dinghy, JetSki, Leap, MachineKind, Paddleboard, Sub, Windsurfer};
use std::collections::BTreeMap;

/// How far past the edge of this server's area a player is before they
/// are handed over, in metres. Coming back takes as far again on the
/// other side, so nobody standing on the edge goes to and fro.
const HANDOVER_PAST_M: f64 = 5.0;
/// The least time a handed player's place is kept for their hello, in
/// seconds.
const HANDOVER_KEPT_S: f64 = 30.0;
/// How long a client that says it was sent here waits for word of it
/// from the server that sent it, before it starts as a new player, in
/// seconds.
const HANDOVER_WAIT_S: f64 = 5.0;
/// How long after being told to move a client is cut off if it is
/// still connected, in seconds.
const MOVED_LINGER_S: f64 = 5.0;

/// How near a neighbour's area a player is before the neighbour is
/// shown them, in metres.
const ACROSS_REACH_M: f64 = 150.0;
/// How often a neighbour is shown what is near the edge, in times a
/// second.
const ACROSS_HZ: f64 = 10.0;
/// How long what a neighbour showed is kept without being renewed, in
/// seconds.
const ACROSS_KEPT_S: f64 = 1.0;
/// How near a neighbour's area a player is for the neighbour to put its
/// townspeople and traffic out for them, in metres: as far as cars in
/// traffic are kept on the roads from whoever sees them.
const VIEW_OVER_M: f64 = 300.0;
/// How little something a neighbour shows moves to be standing, in
/// metres.
const STILL_WITHIN_M: f64 = 0.03;
/// How long it has not moved for before it is standing, in seconds:
/// a few times as long as it takes the neighbour to show it again.
const STILL_AFTER_S: f64 = 0.4;

impl HeldAcross {
    /// Whether it is a car.
    pub(super) fn is_car(&self) -> bool {
        self.car_size.is_some()
    }
}

/// Something a neighbour shows, as it is kept in this server's world.
pub(super) struct HeldAcross {
    entity: Entity,
    /// What it is known as to this server's clients.
    id: NetId,
    /// The solid body of a car in traffic or one left standing.
    body: Option<BodyId>,
    /// Whether it is nobody's: one of the townspeople, a car in traffic
    /// or a vehicle left standing.
    roams: bool,
    /// The size of a car, in metres, and how far below its origin its
    /// wheels reach. Nothing for what is not a car.
    car_size: Option<(Vec3, f32)>,
    /// Whether it is a person.
    person: bool,
    /// Whether it is something a person has in the hand or on them.
    carried: bool,
    /// Where it is and which way it faces.
    pub(super) transform: Transform,
    /// Where it was when it last moved, in Earth-centred metres, and
    /// when that was, in seconds of play.
    at: DVec3,
    moved_s: f64,
    /// How fast it goes, in metres per second.
    pub(super) speed_m_s: f64,
}
/// How far ahead a neighbour's clock may be, in seconds of play, before
/// this server puts its own forward. What a neighbour says of its clock
/// is a moment old when it arrives, so two servers that agree each see
/// the other a little behind.
const CLOCK_SLACK_S: f64 = 1.0;

/// What people think of a player, as it is kept.
pub(super) fn kept_regard(regard: &ow_agents::Regard) -> Vec<(u64, f32)> {
    regard
        .all()
        .map(|(id, thinks)| (id, thinks as f32))
        .collect()
}

impl PlayServer {
    /// Shows each neighbour the players near the edge shared with it,
    /// and what they drive or ride, a few times a second.
    pub(super) fn show_across(&mut self, tick: u64, context: &mut ServerContext<'_>) {
        let key = context.world.resource::<ServerKey>().map_or(0, |key| key.0);
        if key == 0 || self.config.area.is_none() || self.config.neighbours.is_empty() {
            return;
        }
        let tick_hz = 1.0 / context.clock.step_seconds();
        let every = ((tick_hz / ACROSS_HZ).round() as u64).max(1);
        if !tick.is_multiple_of(every) {
            return;
        }
        let from = context
            .world
            .resource::<crate::ServerName>()
            .map(|name| name.0.clone())
            .unwrap_or_default();
        let world_seconds = self
            .world_time(context.clock.simulated_seconds())
            .unix_seconds;
        let mut messages = Vec::new();
        for neighbour in &self.config.neighbours {
            let mut entities = Vec::new();
            let mut names = Vec::new();
            for (peer, player) in &self.players {
                if neighbour
                    .area
                    .outside_m(player.place.latitude_rad, player.place.longitude_rad)
                    >= ACROSS_REACH_M
                {
                    continue;
                }
                if let Some(member) = context
                    .world
                    .resource::<crate::Members>()
                    .and_then(|members| members.of(*peer))
                {
                    names.push((player.net_id, member.name.clone()));
                }
                let mut theirs = vec![(player.entity, player.net_id)];
                // What they hold and wear, which goes with them.
                theirs.extend(self.drawn_on(*peer).filter_map(|thing| {
                    let shown = context.world.get::<ow_session::Replicated>(thing)?;
                    Some((thing, shown.id))
                }));
                // And their limbs, while they lie limp.
                theirs.extend(player.ragdoll.iter().flat_map(|ragdoll| {
                    ragdoll.limbs().iter().filter_map(|limb| {
                        let shown = context.world.get::<ow_session::Replicated>(*limb)?;
                        Some((*limb, shown.id))
                    })
                }));
                if let Some(unit) = player.driving.and_then(|index| self.cars.get(index)) {
                    theirs.push((unit.entity, unit.net_id));
                }
                if let Some(unit) = player.riding.and_then(|index| self.crafts.get(index)) {
                    theirs.push((unit.entity, unit.net_id));
                }
                for (entity, id) in theirs {
                    let (Some(transform), Some(appearance)) = (
                        context.world.get::<Transform>(entity),
                        context.world.get::<Appearance>(entity),
                    ) else {
                        continue;
                    };
                    if *appearance != Appearance::Hidden {
                        entities.push(ReplicatedEntity {
                            id,
                            transform: *transform,
                            appearance: appearance.clone(),
                            guise: shown_as(context.world, entity, id),
                        });
                    }
                }
            }
            // The townspeople and the traffic this server puts out, and
            // vehicles left standing with nobody in them, near anyone of the neighbour's who can see them.
            let theirs = context
                .world
                .resource::<Handovers>()
                .and_then(|handovers| handovers.viewers.get(&neighbour.name))
                .cloned()
                .unwrap_or_default();
            let mut roaming = Vec::new();
            let nets = self.nets_near(&theirs, VIEW_OVER_M);
            for entity in self.roaming_near(&theirs).into_iter().chain(nets) {
                let (Some(transform), Some(appearance), Some(replicated)) = (
                    context.world.get::<Transform>(entity),
                    context.world.get::<Appearance>(entity),
                    context.world.get::<ow_session::Replicated>(entity),
                ) else {
                    continue;
                };
                if *appearance != Appearance::Hidden {
                    roaming.push(replicated.id);
                    entities.push(ReplicatedEntity {
                        id: replicated.id,
                        transform: *transform,
                        appearance: appearance.clone(),
                        guise: shown_as(context.world, entity, replicated.id),
                    });
                }
            }
            let viewers = self
                .players
                .values()
                .filter(|player| {
                    neighbour
                        .area
                        .outside_m(player.place.latitude_rad, player.place.longitude_rad)
                        < VIEW_OVER_M
                })
                .map(|player| player.place.to_ecef())
                .collect();
            entities.sort_by_key(|entity| entity.id.0);
            names.sort_by_key(|(id, _)| id.0);
            messages.push(OutgoingHandover {
                to: neighbour.name.clone(),
                address: neighbour.address.clone(),
                bytes: Across {
                    from: from.clone(),
                    world_seconds,
                    shown: Snapshot { tick, entities },
                    names,
                    roaming,
                    viewers,
                }
                .encode(key),
            });
        }
        if context.world.resource::<Handovers>().is_none() {
            context.world.insert_resource(Handovers::default());
        }
        if let Some(handovers) = context.world.resource_mut::<Handovers>() {
            for message in messages {
                handovers
                    .addresses
                    .insert(message.to.clone(), message.address.clone());
                handovers.across.retain(|waiting| waiting.to != message.to);
                handovers.across.push(message);
            }
        }
    }

    /// Keeps one clock with the neighbours: when one of them is ahead,
    /// this server puts its own clock forward to theirs. The clock that
    /// is furthest on leads, so any number of servers settle on one
    /// hour, and with it one sky, and no clock ever runs back.
    pub(super) fn keep_time(&mut self, context: &mut ServerContext<'_>) {
        let told = match context.world.resource_mut::<Handovers>() {
            Some(handovers) => std::mem::take(&mut handovers.clocks),
            None => return,
        };
        if self.time_rules.fixed_hour >= 0.0 {
            // A clock held at one hour has nothing to keep.
            return;
        }
        let slack = CLOCK_SLACK_S * self.time_rules.speed.max(1.0);
        for (from, theirs) in told {
            let ours = self
                .world_time(context.clock.simulated_seconds())
                .unix_seconds;
            let ahead = theirs - ours;
            if ahead <= slack {
                continue;
            }
            self.clock_lead_s += ahead;
            context.ports.telemetry.log(
                ow_port_telemetry::Severity::Info,
                "play",
                &format!("the clock is put forward {ahead:.0} s to keep time with {from}"),
            );
        }
    }

    /// Whether this server puts out the townspeople and the traffic that
    /// start at a place, in Earth-centred metres: everywhere but in the
    /// area of a neighbour that is there to do it.
    pub(super) fn is_ceded(ceded: &[ServerArea], at: DVec3) -> bool {
        if ceded.is_empty() {
            return false;
        }
        let at = Geodetic::from_ecef(at);
        ceded
            .iter()
            .any(|area| area.contains(at.latitude_rad, at.longitude_rad))
    }

    /// Everyone this server puts townspeople and traffic out for, in
    /// Earth-centred metres: its own players, and the neighbours' who
    /// can see over the edge.
    pub(super) fn watchers(&self) -> Vec<DVec3> {
        self.players
            .values()
            .filter(|player| player.world_known)
            .map(|player| player.place.to_ecef())
            .chain(self.viewers.iter().map(|at| at.to_ecef()))
            .collect()
    }

    /// Notes which neighbours are there, and where their players who can
    /// see over the edge are.
    fn note_neighbours(&mut self, seconds: f64, context: &ServerContext<'_>) {
        self.viewers.clear();
        self.ceded.clear();
        let Some(area) = self.config.area else {
            return;
        };
        let Some(handovers) = context.world.resource::<Handovers>() else {
            return;
        };
        for neighbour in &self.config.neighbours {
            let heard = handovers
                .shown
                .get(&neighbour.name)
                .is_some_and(|(since, _)| seconds - since <= ACROSS_KEPT_S);
            if !heard {
                continue;
            }
            self.ceded.push(neighbour.area);
            for at in handovers.viewers.get(&neighbour.name).into_iter().flatten() {
                let at = Geodetic::from_ecef(*at);
                // Whoever is far from this area sees nothing of it, and
                // the ground around them is not loaded for them.
                if area.outside_m(at.latitude_rad, at.longitude_rad) < VIEW_OVER_M {
                    self.viewers.push(at);
                }
            }
        }
    }

    /// Puts into this server's world what its neighbours last showed
    /// of theirs near the edge. Cars in traffic and cars left standing are
    /// solid, like this server's own; everything else is to be seen, not to be touched.
    pub(super) fn take_across(&mut self, context: &mut ServerContext<'_>) {
        let seconds = context.clock.simulated_seconds();
        self.note_neighbours(seconds, context);
        let shown: Vec<(String, bool, ReplicatedEntity)> = context
            .world
            .resource::<Handovers>()
            .map(|handovers| {
                handovers
                    .shown
                    .iter()
                    .filter(|(_, (since, _))| seconds - since <= ACROSS_KEPT_S)
                    .flat_map(|(from, (_, snapshot))| {
                        let roaming = handovers.roaming.get(from);
                        snapshot.entities.iter().map(move |entity| {
                            let roams = roaming.is_some_and(|ids| ids.contains(&entity.id));
                            (from.clone(), roams, entity.clone())
                        })
                    })
                    .collect()
            })
            .unwrap_or_default();
        let with_bodies = context.ports.physics.capabilities().collisions;
        let mut still = std::collections::BTreeSet::new();
        for (from, roams, mut entity) in shown {
            if let Appearance::Carried { by, .. } = &mut entity.appearance {
                // Whoever has it is known by another number here. They were
                // put into the world before it, so theirs comes first.
                let Some(holder) = self.across.get(&(from.clone(), by.0)) else {
                    continue;
                };
                *by = holder.id;
            }
            let key = (from, entity.id.0);
            let at = entity.transform.translation;
            if let Some(held) = self.across.get_mut(&key) {
                let moved_m = held.at.distance(at);
                let passed_s = seconds - held.moved_s;
                if moved_m > STILL_WITHIN_M {
                    held.speed_m_s = moved_m / passed_s.max(1.0 / ACROSS_HZ);
                    held.at = at;
                    held.moved_s = seconds;
                } else if passed_s > STILL_AFTER_S {
                    held.speed_m_s = 0.0;
                }
                held.transform = entity.transform;
                if held.roams != roams {
                    // Someone got into it or out of it.
                    held.roams = roams;
                    if let Some(body) = held.body.take() {
                        let _ = context.ports.physics.remove_body(body);
                    }
                    held.body = held.car_size.filter(|_| roams && with_bodies).and_then(
                        |(size, ground_drop)| {
                            super::traffic::car_body(
                                &mut *context.ports.physics,
                                entity.transform,
                                size,
                                ground_drop,
                            )
                        },
                    );
                }
                let _ = context.world.insert(held.entity, entity.transform);
                let _ = context.world.insert(held.entity, entity.appearance);
                if let Some(guise) = entity.guise {
                    let _ = context.world.insert(held.entity, guise);
                }
                if let Some(body) = held.body {
                    let _ = context
                        .ports
                        .physics
                        .set_body_transform(body, entity.transform);
                }
            } else {
                let person = matches!(
                    &entity.appearance,
                    Appearance::Figure {
                        kind: StandIn::Person,
                        ..
                    }
                );
                let carried = matches!(&entity.appearance, Appearance::Carried { .. });
                let car_size = match &entity.appearance {
                    Appearance::Figure {
                        kind:
                            StandIn::Car
                            | StandIn::Bus
                            | StandIn::GarbageTruck
                            | StandIn::GarbageTruckReaching
                            | StandIn::GarbageTruckTipping
                            | StandIn::Sweeper
                            | StandIn::IceCreamTruck
                            | StandIn::IceCreamTruckSelling
                            | StandIn::Ambulance
                            | StandIn::AmbulanceHurrying
                            | StandIn::AmbulanceThere
                            | StandIn::FireEngine
                            | StandIn::FireEngineHurrying
                            | StandIn::FireEngineThere
                            | StandIn::PoliceCar
                            | StandIn::PoliceCarHurrying
                            | StandIn::PoliceCarThere
                            | StandIn::Tram
                            | StandIn::Locomotive
                            | StandIn::PassengerCar
                            | StandIn::CabCar
                            | StandIn::FreightLocomotive
                            | StandIn::BoxCar
                            | StandIn::TankCar
                            | StandIn::HopperCar
                            | StandIn::ContainerCar
                            | StandIn::Bike,
                        size,
                        ground_drop,
                        ..
                    } => Some((*size, *ground_drop)),
                    _ => None,
                };
                let body =
                    car_size
                        .filter(|_| roams && with_bodies)
                        .and_then(|(size, ground_drop)| {
                            super::traffic::car_body(
                                &mut *context.ports.physics,
                                entity.transform,
                                size,
                                ground_drop,
                            )
                        });
                let (held, id) =
                    spawn_replicated(context.world, entity.transform, entity.appearance);
                if let Some(guise) = entity.guise {
                    let _ = context.world.insert(held, guise);
                }
                self.across.insert(
                    key.clone(),
                    HeldAcross {
                        entity: held,
                        id,
                        body,
                        roams,
                        car_size,
                        person,
                        carried,
                        transform: entity.transform,
                        at,
                        moved_s: seconds,
                        speed_m_s: 0.0,
                    },
                );
            }
            still.insert(key);
        }
        let gone: Vec<(String, u64)> = self
            .across
            .keys()
            .filter(|key| !still.contains(*key))
            .cloned()
            .collect();
        for key in gone {
            if let Some(held) = self.across.remove(&key) {
                context.world.despawn(held.entity);
                if let Some(body) = held.body {
                    let _ = context.ports.physics.remove_body(body);
                }
            }
        }
        // Who they are, for this server's own players to be told.
        let mut seen = Vec::new();
        let mut known_as = std::collections::BTreeMap::new();
        if let Some(handovers) = context.world.resource::<Handovers>() {
            for (from, names) in &handovers.names {
                for (theirs, name) in names {
                    if let Some(held) = self.across.get(&(from.clone(), theirs.0)) {
                        seen.push((name.clone(), from.clone(), held.id));
                        known_as.insert((from.clone(), *theirs), held.id);
                    }
                }
            }
        }
        if let Some(handovers) = context.world.resource_mut::<Handovers>() {
            handovers.known_as = known_as;
        }
        let seen = crate::SeenAcross(seen);
        if context.world.resource::<crate::SeenAcross>() != Some(&seen) {
            context.world.insert_resource(seen);
        }
        let count = |roams: bool| {
            let of = |held: &&HeldAcross| !held.carried && held.roams == roams;
            self.across.values().filter(of).count()
        };
        let told = (count(false), count(true));
        if told.0 != self.across_told.0 {
            context.ports.telemetry.log(
                Severity::Info,
                "play",
                &format!(
                    "the neighbouring servers show {} of their players and vehicles near the edge",
                    told.0
                ),
            );
        }
        // How many townspeople and cars there are changes all the time:
        // it is said when they first come and when the last has gone.
        if (told.1 == 0) != (self.across_told.1 == 0) {
            context.ports.telemetry.log(
                Severity::Info,
                "play",
                &format!(
                    "the neighbouring servers show {} of their townspeople, cars in traffic and vehicles left standing",
                    told.1
                ),
            );
        }
        self.across_told = told;
    }

    /// What the neighbours show that walkers and drivers here must not
    /// walk or drive into: everything but their townspeople and what anyone
    /// carries.
    pub(super) fn across_in_the_way(&self) -> impl Iterator<Item = &HeldAcross> {
        self.across
            .values()
            .filter(|held| !held.carried && !(held.person && held.roams))
    }

    /// Gives a place to every player the neighbours have handed over
    /// since the last tick, to be taken up when their client says
    /// hello.
    pub(super) fn take_handovers(&mut self, context: &mut ServerContext<'_>) {
        let arrived = context
            .world
            .resource_mut::<Handovers>()
            .map(|handovers| std::mem::take(&mut handovers.incoming))
            .unwrap_or_default();
        let seconds = context.clock.simulated_seconds();
        for handover in arrived {
            if handover.token == 0 {
                continue;
            }
            // Whoever helps carry it arrives a moment later.
            let mut inventory = Inventory::new(handover.money_cents, f64::INFINITY);
            let belongings = handover.belongings.iter();
            inventory.bring(
                belongings.map(|(item, count)| (item.as_str(), *count)),
                &self.town.catalogue,
            );
            inventory.capacity_kg = self.starting_inventory().capacity_kg;
            for (item, count) in &handover.stolen {
                inventory.mark_stolen(item, *count);
            }
            inventory.take_up(
                handover.in_use.iter().map(String::as_str),
                &self.town.catalogue,
            );
            self.parked.insert(
                handover.token,
                Parked {
                    place: Geodetic::new(handover.latitude_rad, handover.longitude_rad, 0.0),
                    deck_m: None,
                    facing_rad: handover.facing_rad,
                    health: f64::from(handover.health) * self.character_rules.health,
                    injuries: ow_bodies::Injuries::default(),
                    fate: (0, false),
                    heat: 0.0,
                    stunts: ow_games::StuntBests(handover.stunts),
                    left_s: seconds,
                    last_here_s: 0.0,
                    inventory,
                    errand: handover
                        .errand
                        .map(|kept| super::town::Errand::taken_up(kept, seconds)),
                    missions: handover.missions,
                    work: super::town::Work::taken_up(handover.work, seconds),
                    homes: handover.homes,
                    brings: handover.company,
                    regard: ow_agents::Regard::kept(
                        handover
                            .regard
                            .iter()
                            .map(|(id, thinks)| (*id, f64::from(*thinks))),
                    ),
                    car: None,
                    brought: handover.car,
                    rode: handover.ride,
                    rides_with: handover.rides_with,
                    until_s: seconds + self.lobby_rules.rejoin_seconds.max(HANDOVER_KEPT_S),
                    handed: true,
                },
            );
        }
    }

    /// Whether a member with no player yet may be given one this tick.
    /// One who was told to move is not; one who says it was sent here
    /// waits a little for the word of the server that sent it.
    pub(super) fn may_join(&mut self, peer: PeerId, context: &ServerContext<'_>) -> bool {
        if self.moved.contains_key(&peer) {
            return false;
        }
        let Some(member) = context
            .world
            .resource::<crate::Members>()
            .and_then(|members| members.of(peer))
        else {
            return true;
        };
        if !member.handed || self.parked.contains_key(&member.token) {
            self.waiting.remove(&peer);
            return true;
        }
        let seconds = context.clock.simulated_seconds();
        let since = *self.waiting.entry(peer).or_insert(seconds);
        if seconds - since < HANDOVER_WAIT_S {
            return false;
        }
        self.waiting.remove(&peer);
        true
    }

    /// Forgets what was kept about a connection that has ended.
    pub(super) fn forget_moved(&mut self, peer: PeerId) {
        self.moved.remove(&peer);
        self.waiting.remove(&peer);
        self.arriving.remove(&peer);
        self.arriving_rides.remove(&peer);
    }

    /// Gives every player who was handed over at the wheel their car,
    /// under them and going as fast as it went, once the ground they
    /// arrive on is here.
    pub(super) fn seat_arrivals(&mut self, context: &mut ServerContext<'_>) {
        let waiting: Vec<(PeerId, HandedCar)> = self
            .arriving
            .iter()
            .map(|(peer, car)| (*peer, car.clone()))
            .collect();
        for (peer, car) in waiting {
            let Some(at) = self
                .players
                .get(&peer)
                .filter(|player| player.driving.is_none())
                .map(|player| player.place)
            else {
                self.arriving.remove(&peer);
                continue;
            };
            let Some(index) = self.put_car(
                at,
                None,
                car.heading_rad,
                f64::from(car.health),
                super::opaque(car.look.made_rgb),
                context,
            ) else {
                continue;
            };
            self.arriving.remove(&peer);
            self.paint_car(index, car.look.now_rgb, context);
            self.fit_car(index, car.fit);
            self.fill_boot(index, &car.boot);
            let mut going = Vec3::ZERO;
            if let Some(unit) = self.cars.get_mut(index) {
                unit.car.speed_m_s = car.speed_m_s;
                // Cars face -Z.
                if let Some(transform) = context.world.get::<Transform>(unit.entity) {
                    going = transform
                        .rotation
                        .rotate(Vec3::new(0.0, 0.0, -car.speed_m_s));
                    let _ = context
                        .ports
                        .physics
                        .set_body_velocity(unit.body, going, Vec3::ZERO);
                }
            }
            self.car_put_down_going(index, going);
            self.enter_car(peer, index, context);
            context.ports.telemetry.log(
                Severity::Info,
                "play",
                "a player handed over at the wheel has their car",
            );
        }
    }

    /// Gives every player who was handed over riding what they rode,
    /// under them and going as fast as it went, once the ground they
    /// arrive on is here.
    pub(super) fn mount_arrivals(&mut self, context: &mut ServerContext<'_>) {
        let waiting: Vec<(PeerId, HandedRide)> = self
            .arriving_rides
            .iter()
            .map(|(peer, ride)| (*peer, *ride))
            .collect();
        for (peer, ride) in waiting {
            let Some(at) = self
                .players
                .get(&peer)
                .filter(|player| player.riding.is_none() && player.driving.is_none())
                .map(|player| player.place)
            else {
                self.arriving_rides.remove(&peer);
                continue;
            };
            // An aeroplane in the air flies on over whatever comes. All
            // else waits for the ground or the sea floor under it.
            let flying = ride.kind.flies() && !ride.on_ground;
            let ground = self
                .ground
                .height_m(at.latitude_rad, at.longitude_rad)
                .filter(|_| self.ground.is_ready_at(at.latitude_rad, at.longitude_rad));
            let height = match ground {
                Some(ground) if ride.kind.keeps_to_the_ground() => ground,
                Some(_) => ride.height_m,
                None if flying => ride.height_m,
                None => continue,
            };
            self.arriving_rides.remove(&peer);
            let place = Geodetic::new(at.latitude_rad, at.longitude_rad, height);
            let craft = arriving_craft(&ride, height);
            let index = self.add_craft(context, craft, place, ride.heading_rad);
            if let Some(unit) = self.crafts.get_mut(index) {
                unit.fuel = f64::from(ride.fuel);
            }
            self.wear_craft(index, (ride.health, ride.parts), context);
            self.mount(peer, index, context);
            context.ports.telemetry.log(
                Severity::Info,
                "play",
                "a player handed over riding has what they rode",
            );
        }
        // Whoever no longer has a vehicle coming is done waiting for it.
        for (peer, player) in &mut self.players {
            player.awaits_vehicle = player.awaits_vehicle
                && (self.arriving.contains_key(peer)
                    || self.arriving_rides.contains_key(peer)
                    || player.awaits_friend.is_some());
        }
    }

    /// Takes a car that was driven to a neighbour out of this world.
    pub(super) fn send_off_car(&mut self, index: usize, context: &mut ServerContext<'_>) {
        let Some(unit) = self.cars.get_mut(index).filter(|unit| !unit.gone) else {
            return;
        };
        unit.gone = true;
        unit.driver = None;
        unit.mending = false;
        let _ = context.ports.physics.remove_body(unit.body);
        context.world.despawn(unit.entity);
    }

    /// Hands every player on foot or driving a car who has gone into a
    /// neighbour's area to that neighbour, and cuts off clients that
    /// were told to move a while ago and are still here.
    pub(super) fn hand_over(&mut self, context: &mut ServerContext<'_>) {
        let seconds = context.clock.simulated_seconds();
        let lingering: Vec<PeerId> = self
            .moved
            .iter()
            .filter(|(_, since)| seconds - **since > MOVED_LINGER_S)
            .map(|(peer, _)| *peer)
            .collect();
        for peer in lingering {
            context.ports.net.disconnect(peer);
            self.moved.remove(&peer);
        }
        let Some(area) = self.config.area else {
            return;
        };
        let key = context.world.resource::<ServerKey>().map_or(0, |key| key.0);
        if key == 0 || self.config.neighbours.is_empty() {
            return;
        }
        let mut going = Vec::new();
        let mut tokens: BTreeMap<PeerId, u64> = BTreeMap::new();
        // Whoever rides along goes when the one at the wheel does.
        let mut players: Vec<_> = self.players.iter().collect();
        players.sort_by_key(|(_, player)| player.along.is_some());
        for (peer, player) in players {
            let (latitude_rad, longitude_rad) =
                (player.place.latitude_rad, player.place.longitude_rad);
            // Whoever rides, sails, dives in a submersible or flies an
            // aeroplane crosses with it. A wrecked aeroplane stays, and
            // so does whoever falls, glides or surfs.
            let ride = match player.riding.map(|index| self.crafts.get(index)) {
                None => None,
                Some(Some(unit)) => {
                    match handed_ride(&unit.craft, unit.place.height_m, unit.fuel) {
                        Some(ride) => Some(HandedRide {
                            health: unit.wear.health as f32,
                            parts: unit.wear.parts(),
                            ..ride
                        }),
                        None => continue,
                    }
                }
                Some(None) => continue,
            };
            let driver = self.driver_of(player);
            let rides_with = driver.and_then(|driver| tokens.get(&driver).copied());
            if player.air.is_some()
                || player.practice.is_some()
                || player.surf.is_some()
                || player.is_carried() && rides_with.is_none()
                || area.outside_m(latitude_rad, longitude_rad) < HANDOVER_PAST_M
            {
                continue;
            }
            let Some(neighbour) = self
                .config
                .neighbours
                .iter()
                .find(|neighbour| neighbour.area.contains(latitude_rad, longitude_rad))
            else {
                continue;
            };
            let Some(member) = context
                .world
                .resource::<crate::Members>()
                .and_then(|members| members.of(*peer))
                .filter(|member| member.token != 0)
            else {
                continue;
            };
            let handover = Handover {
                token: member.token,
                name: member.name.clone(),
                latitude_rad,
                longitude_rad,
                facing_rad: player.character.facing_rad,
                health: (player.character.health / self.character_rules.health.max(f64::EPSILON))
                    .clamp(0.0, 1.0) as f32,
                money_cents: player.inventory.money_cents,
                belongings: Self::own_belongings(player),
                stolen: player.inventory.all_stolen(),
                in_use: player.inventory.in_use().map(str::to_owned).collect(),
                errand: player.errand.as_ref().map(|errand| errand.kept(seconds)),
                regard: kept_regard(&player.regard),
                stunts: player.stunts.bests.0,
                homes: player.homes.clone(),
                missions: self.kept_missions(player, true),
                work: player.work.kept(seconds),
                // Those who are near enough go too, once it is settled that
                // the player does.
                company: Vec::new(),
                car: player
                    .driving
                    .and_then(|index| self.cars.get(index))
                    .map(|unit| HandedCar {
                        heading_rad: unit.heading_rad,
                        speed_m_s: unit.car.speed_m_s,
                        health: unit.health.clamp(0.0, 1.0) as f32,
                        look: unit.look,
                        fit: unit.fit(),
                        boot: super::boots::kept_boot(&unit.boot),
                    }),
                ride,
                group: context
                    .world
                    .resource::<crate::Groups>()
                    .and_then(|groups| groups.handed(*peer)),
                rides_with: rides_with.unwrap_or(0),
                unheard: context
                    .world
                    .resource::<crate::UnheardHere>()
                    .and_then(|unheard| unheard.0.get(&member.token).cloned())
                    .unwrap_or_default(),
            };
            tokens.insert(*peer, handover.token);
            going.push((
                *peer,
                neighbour.clone(),
                handover,
                player.driving,
                player.riding,
            ));
        }
        for (peer, neighbour, mut handover, driving, riding) in going {
            handover.company = self.send_company(peer, context);
            context.ports.telemetry.log(
                Severity::Info,
                "play",
                &format!(
                    "{} is handed over to {}{}",
                    handover.name,
                    neighbour.name,
                    if handover.car.is_some() {
                        " at the wheel"
                    } else {
                        match handover.ride.map(|ride| ride.kind) {
                            Some(
                                RideKind::Motorcycle
                                | RideKind::Bicycle
                                | RideKind::DockBicycle
                                | RideKind::Scooter
                                | RideKind::JetSki
                                | RideKind::Paddleboard
                                | RideKind::Windsurfer
                                | RideKind::DirtBike
                                | RideKind::Horse,
                            ) => " riding",
                            Some(RideKind::Kayak) => " in a kayak",
                            Some(RideKind::Boat | RideKind::Dinghy) => " at the helm",
                            Some(RideKind::Submersible) => " in a submersible",
                            Some(RideKind::Aeroplane | RideKind::Seaplane | RideKind::Jet) => {
                                " flying"
                            }
                            Some(RideKind::Helicopter | RideKind::HeavyHelicopter) => {
                                " flying a helicopter"
                            }
                            Some(RideKind::Forklift) => " in a forklift",
                            Some(RideKind::PalletTruck) => " with a pallet truck",
                            Some(RideKind::Digger) => " in a digger",
                            None => "",
                        }
                    }
                ),
            );
            if context.world.resource::<Handovers>().is_none() {
                context.world.insert_resource(Handovers::default());
            }
            if let Some(handovers) = context.world.resource_mut::<Handovers>() {
                handovers.outgoing.push(OutgoingHandover {
                    to: neighbour.name.clone(),
                    address: neighbour.address.clone(),
                    bytes: handover.encode(key),
                });
            }
            let told = MoveTo {
                server_name: neighbour.name,
                address: neighbour.address,
            };
            if let Err(error) =
                context
                    .ports
                    .net
                    .send(peer, Delivery::ReliableOrdered, told.encode())
            {
                context.ports.telemetry.log(
                    Severity::Warning,
                    "play",
                    &format!("peer {} was not told to move: {error}", peer.0),
                );
            }
            self.take_out(peer, context, false);
            if let Some(index) = driving {
                self.send_off_car(index, context);
            }
            if let Some(index) = riding {
                self.send_off_craft(index, context);
            }
            self.moved.insert(peer, seconds);
        }
    }
}

/// What a flying craft is as its pilot is passed on.
/// How somebody looks here, for a neighbour who knows them by another number. A guise says
/// nothing of what is no person, and is not drawn there.
fn shown_as(world: &ow_entity::World, entity: Entity, id: NetId) -> Option<Guise> {
    let is_person = matches!(
        world.get::<Appearance>(entity),
        Some(Appearance::Figure { kind, .. }) if kind.is_person()
    );
    let own = world.get::<Guise>(entity).copied();
    is_person.then(|| own.unwrap_or_else(|| Guise::invented(id.0)))
}

fn handed_flyer(
    kind: RideKind,
    flyer: &Flyer,
    throttle: f64,
    on_ground: bool,
    height_m: f64,
    fuel: f64,
) -> HandedRide {
    HandedRide {
        kind,
        heading_rad: flyer.heading_rad,
        speed_m_s: flyer.velocity.x.hypot(flyer.velocity.z) as f32,
        height_m,
        climb_m_s: flyer.velocity.y as f32,
        throttle: throttle.clamp(0.0, 1.0) as f32,
        on_ground,
        fuel: fuel as f32,
        look: 0,
        health: 1.0,
        parts: ow_vehicles::Parts::WHOLE,
    }
}

/// What a whole vehicle at a height above the ellipsoid, in metres, is as its
/// rider is passed on, with its tank as full as `fuel` says from 0 to 1, or
/// nothing when it stays behind, as a wrecked
/// aeroplane does, or goes in the bag.
fn handed_ride(craft: &Craft, height_m: f64, fuel: f64) -> Option<HandedRide> {
    let still = HandedRide {
        kind: RideKind::Motorcycle,
        heading_rad: 0.0,
        speed_m_s: 0.0,
        height_m,
        climb_m_s: 0.0,
        throttle: 0.0,
        on_ground: false,
        fuel: fuel as f32,
        look: 0,
        health: 1.0,
        parts: ow_vehicles::Parts::WHOLE,
    };
    Some(match craft {
        // It goes in its rider's bag.
        Craft::Skateboard(_) | Craft::Skates(_) => return None,
        Craft::Bike(bike)
        | Craft::DirtBike(bike)
        | Craft::Cycle(bike)
        | Craft::DockCycle(bike)
        | Craft::Scooter(bike) => HandedRide {
            kind: match craft {
                Craft::Cycle(_) => RideKind::Bicycle,
                Craft::DockCycle(_) => RideKind::DockBicycle,
                Craft::Scooter(_) => RideKind::Scooter,
                Craft::DirtBike(_) => RideKind::DirtBike,
                _ => RideKind::Motorcycle,
            },
            heading_rad: bike.heading_rad,
            speed_m_s: bike.speed_m_s.max(0.0) as f32,
            ..still
        },
        // What it lifted stays behind, and a crane stays where it stands.
        Craft::Machine(worked) => HandedRide {
            kind: ridden_machine(worked.machine.kind)?,
            heading_rad: worked.machine.heading_rad,
            speed_m_s: worked.machine.speed_m_s.max(0.0) as f32,
            ..still
        },
        Craft::Horse { horse, coat, .. } => HandedRide {
            kind: RideKind::Horse,
            heading_rad: horse.heading_rad,
            speed_m_s: horse.speed_m_s.max(0.0) as f32,
            look: *coat,
            ..still
        },
        Craft::Boat(boat) => HandedRide {
            kind: RideKind::Boat,
            heading_rad: boat.heading_rad,
            speed_m_s: boat.speed_m_s as f32,
            ..still
        },
        Craft::JetSki(ski) => HandedRide {
            kind: RideKind::JetSki,
            heading_rad: ski.hull.heading_rad,
            speed_m_s: ski.hull.speed_m_s as f32,
            ..still
        },
        Craft::Paddleboard(board) | Craft::Kayak(board) => HandedRide {
            kind: if matches!(craft, Craft::Kayak(_)) {
                RideKind::Kayak
            } else {
                RideKind::Paddleboard
            },
            heading_rad: board.hull.heading_rad,
            speed_m_s: board.hull.speed_m_s as f32,
            ..still
        },
        Craft::Windsurfer(Windsurfer { board, .. }) => HandedRide {
            kind: RideKind::Windsurfer,
            heading_rad: board.hull.heading_rad,
            speed_m_s: board.hull.speed_m_s as f32,
            ..still
        },
        Craft::Dinghy(dinghy) => HandedRide {
            kind: RideKind::Dinghy,
            heading_rad: dinghy.hull.heading_rad,
            speed_m_s: dinghy.hull.speed_m_s as f32,
            ..still
        },
        Craft::Sub(sub) => HandedRide {
            kind: RideKind::Submersible,
            heading_rad: sub.heading_rad,
            speed_m_s: sub.speed_m_s as f32,
            climb_m_s: sub.climb_m_s as f32,
            ..still
        },
        Craft::Plane {
            flyer,
            make: _,
            rigging,
            throttle,
            on_ground,
            wrecked,
        } => {
            if *wrecked {
                return None;
            }
            let rigged = Rigged {
                flaps: rigging.flaps,
                wheels_up: !rigging.wheels,
                runs: rigging.runs > 0.0,
            };
            HandedRide {
                look: rigged.to_byte(),
                ..handed_flyer(
                    super::kept::kind_of(craft)?,
                    flyer,
                    *throttle,
                    *on_ground,
                    height_m,
                    fuel,
                )
            }
        }
        Craft::Helicopter {
            machine,
            on_ground,
            wrecked,
            ..
        } => {
            if *wrecked {
                return None;
            }
            let share = machine.rotor_share;
            handed_flyer(
                super::kept::kind_of(craft)?,
                &machine.flyer,
                share,
                *on_ground,
                height_m,
                fuel,
            )
        }
    })
}

/// What a machine is called where somebody takes it along. A crane stays where it stands.
pub(super) fn ridden_machine(kind: MachineKind) -> Option<RideKind> {
    match kind {
        MachineKind::Forklift => Some(RideKind::Forklift),
        MachineKind::PalletTruck => Some(RideKind::PalletTruck),
        MachineKind::Digger => Some(RideKind::Digger),
        MachineKind::QuayCrane | MachineKind::TowerCrane => None,
    }
}

/// The vehicle a rider who was passed on arrives with, moving as it was.
/// Its height is given apart, since what keeps to the ground arrives at
/// the height of the ground here.
pub(super) fn arriving_craft(ride: &HandedRide, height_m: f64) -> Craft {
    let at = DVec3::new(0.0, height_m, 0.0);
    let speed_m_s = f64::from(ride.speed_m_s);
    let bike = Bike {
        speed_m_s,
        ..Bike::new(ride.heading_rad)
    };
    match ride.kind {
        RideKind::Motorcycle => Craft::Bike(bike),
        RideKind::DirtBike => Craft::DirtBike(bike),
        RideKind::Forklift | RideKind::PalletTruck | RideKind::Digger => {
            let kind = match ride.kind {
                RideKind::Forklift => MachineKind::Forklift,
                RideKind::PalletTruck => MachineKind::PalletTruck,
                _ => MachineKind::Digger,
            };
            let mut worked = Worked::at_rest(kind, ride.heading_rad, 0.0);
            worked.machine.speed_m_s = speed_m_s;
            Craft::Machine(worked)
        }
        RideKind::Bicycle => Craft::Cycle(bike),
        RideKind::DockBicycle => Craft::DockCycle(bike),
        RideKind::Scooter => Craft::Scooter(bike),
        RideKind::Horse => Craft::Horse {
            horse: bike,
            coat: ride.look,
            leap: Leap::default(),
        },
        RideKind::Boat => {
            let mut boat = Boat::new(at, ride.heading_rad);
            boat.speed_m_s = speed_m_s;
            Craft::Boat(boat)
        }
        RideKind::JetSki => {
            let mut ski = JetSki::new(at, ride.heading_rad);
            ski.hull.speed_m_s = speed_m_s;
            Craft::JetSki(ski)
        }
        RideKind::Paddleboard | RideKind::Kayak => {
            let mut board = Paddleboard::new(at, ride.heading_rad);
            board.hull.speed_m_s = speed_m_s;
            if ride.kind == RideKind::Kayak {
                Craft::Kayak(board)
            } else {
                Craft::Paddleboard(board)
            }
        }
        RideKind::Windsurfer => {
            let mut surfer = Windsurfer::new(at, ride.heading_rad);
            surfer.board.hull.speed_m_s = speed_m_s;
            Craft::Windsurfer(surfer)
        }
        RideKind::Dinghy => {
            let mut dinghy = Dinghy::new(at, ride.heading_rad);
            dinghy.hull.speed_m_s = speed_m_s;
            Craft::Dinghy(dinghy)
        }
        RideKind::Submersible => {
            let mut sub = Sub::new(at, ride.heading_rad);
            sub.speed_m_s = speed_m_s;
            sub.climb_m_s = f64::from(ride.climb_m_s);
            Craft::Sub(sub)
        }
        RideKind::Aeroplane
        | RideKind::Seaplane
        | RideKind::Jet
        | RideKind::Helicopter
        | RideKind::HeavyHelicopter => {
            let (sin, cos) = ride.heading_rad.sin_cos();
            let velocity = DVec3::new(sin * speed_m_s, f64::from(ride.climb_m_s), -cos * speed_m_s);
            let mut flyer = Flyer::new(at, velocity, ride.heading_rad);
            flyer.heading_rad = ride.heading_rad;
            let helicopter = match ride.kind {
                RideKind::Helicopter => Some(HelicopterMake::Light),
                RideKind::HeavyHelicopter => Some(HelicopterMake::Heavy),
                _ => None,
            };
            if let Some(make) = helicopter {
                // It flies level whichever way it climbs.
                flyer.pitch_rad = 0.0;
                return Craft::Helicopter {
                    machine: Helicopter {
                        flyer,
                        rotor_share: f64::from(ride.throttle),
                        turning_rad_s: 0.0,
                    },
                    make,
                    on_ground: ride.on_ground,
                    wrecked: false,
                };
            }
            let make = match ride.kind {
                RideKind::Seaplane => PlaneMake::Seaplane,
                RideKind::Jet => PlaneMake::Jet,
                _ => PlaneMake::Light,
            };
            Craft::Plane {
                flyer,
                make,
                rigging: arriving_rigging(ride, make),
                throttle: f64::from(ride.throttle),
                on_ground: ride.on_ground,
                wrecked: false,
            }
        }
    }
}

/// How an aeroplane that arrives is rigged: its flaps and its wheels are where their levers
/// are.
fn arriving_rigging(ride: &HandedRide, make: PlaneMake) -> Rigging {
    let rigged = Rigged::from_byte(ride.look);
    let wheels = !rigged.wheels_up || !make.folds() || ride.on_ground;
    let share = |is: bool| f64::from(u8::from(is));
    Rigging {
        flaps: rigged.flaps,
        wheels,
        flaps_out: f64::from(rigged.flaps) / f64::from(FLAPS_FULL),
        wheels_out: share(wheels),
        runs: share(rigged.runs) * f64::from(ride.throttle),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_is_handed_over_arrives_as_it_left() {
        let at = DVec3::new(0.0, 120.0, 0.0);
        let mut boat = Boat::new(at, 0.4);
        boat.speed_m_s = -2.5;
        let mut dinghy = Dinghy::new(at, 1.2);
        dinghy.hull.speed_m_s = 2.0;
        let mut ski = JetSki::new(at, 1.8);
        ski.hull.speed_m_s = 19.0;
        let mut board = Paddleboard::new(at, 0.7);
        board.hull.speed_m_s = 1.6;
        let mut surfer = Windsurfer::new(at, 2.7);
        surfer.board.hull.speed_m_s = 8.0;
        let mut sub = Sub::new(at, 2.0);
        sub.speed_m_s = 1.5;
        sub.climb_m_s = -0.5;
        let mut bike = Bike::new(1.0);
        bike.speed_m_s = 14.0;
        let mut flyer = Flyer::new(at, DVec3::new(30.0, 3.0, -40.0), 0.0);
        flyer.bank_rad = 0.0;
        for craft in [
            Craft::Boat(boat),
            Craft::Dinghy(dinghy),
            Craft::JetSki(ski),
            Craft::Paddleboard(board),
            Craft::Kayak(board),
            Craft::Windsurfer(surfer),
            Craft::Sub(sub),
            Craft::Bike(bike),
            Craft::DirtBike(bike),
            Craft::Cycle(bike),
            Craft::DockCycle(bike),
            Craft::Scooter(bike),
            Craft::Horse {
                horse: bike,
                coat: 3,
                leap: Leap::default(),
            },
            Craft::Plane {
                flyer,
                make: PlaneMake::Seaplane,
                rigging: Rigging {
                    runs: 0.5,
                    ..Rigging::default()
                },
                throttle: 0.5,
                on_ground: false,
                wrecked: false,
            },
            Craft::Helicopter {
                machine: Helicopter {
                    flyer,
                    rotor_share: 1.0,
                    turning_rad_s: 0.0,
                },
                make: HelicopterMake::Heavy,
                on_ground: false,
                wrecked: false,
            },
            Craft::Plane {
                flyer,
                make: PlaneMake::Jet,
                rigging: Rigging::taken_in(0.5),
                throttle: 0.5,
                on_ground: false,
                wrecked: false,
            },
        ] {
            let ride = handed_ride(&craft, 120.0, 1.0).unwrap();
            let bytes = Handover {
                token: 1,
                name: "Ada".to_owned(),
                latitude_rad: 0.5,
                longitude_rad: -2.0,
                facing_rad: 0.0,
                health: 1.0,
                money_cents: 0,
                belongings: Vec::new(),
                stolen: Vec::new(),
                in_use: Vec::new(),
                errand: None,
                regard: Vec::new(),
                stunts: ow_session::KeptStunts::default(),
                homes: Vec::new(),
                company: Vec::new(),
                missions: ow_session::KeptMissions::default(),
                work: ow_session::KeptWork::default(),
                car: None,
                ride: Some(ride),
                group: None,
                rides_with: 0,
                unheard: ow_session::Unheard::default(),
            }
            .encode(7);
            let (_, taken) = Handover::decode(&bytes).unwrap();
            let arrived = arriving_craft(&taken.ride.unwrap(), 120.0);
            let apart = (arrived.velocity() - craft.velocity()).length();
            assert!(apart < 1.0e-3, "{craft:?} arrived as {arrived:?}");
            assert_eq!(
                std::mem::discriminant(&arrived),
                std::mem::discriminant(&craft)
            );
        }
        // A wrecked aeroplane stays where it fell.
        assert!(
            handed_ride(
                &Craft::Plane {
                    flyer,
                    make: PlaneMake::Light,
                    rigging: Rigging::default(),
                    throttle: 0.0,
                    on_ground: true,
                    wrecked: true,
                },
                3.0,
                1.0
            )
            .is_none()
        );
    }
}
