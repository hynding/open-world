//! Passing players to and from the neighbouring servers of one map.
//!
//! A server with an area hands a player on foot or at the wheel of a
//! car to the neighbour whose area they have gone into, once they are a
//! few metres past the edge: the neighbour is told who they are, where
//! they are, what they carry and what they drive, and their client is
//! told where to connect. A driven car goes with its driver. A player
//! handed to this server is kept like one who left a short while ago,
//! so that their hello puts them where they were.

use super::craft::Craft;
use super::{Parked, PlayServer};
use crate::{Handovers, OutgoingHandover, ServerContext, ServerKey, spawn_replicated};
use ow_flight::Flyer;
use ow_geo::Geodetic;
use ow_inventory::Inventory;
use ow_math::{DVec3, Transform, Vec3};
use ow_port_net::{Delivery, PeerId};
use ow_port_telemetry::Severity;
use ow_session::{Across, Appearance, ReplicatedEntity, Snapshot};
use ow_session::{HandedCar, HandedRide, Handover, MoveTo, RideKind};
use ow_vehicles::{Bike, Boat, Sub};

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
/// How far ahead a neighbour's clock may be, in seconds of play, before
/// this server puts its own forward. What a neighbour says of its clock
/// is a moment old when it arrives, so two servers that agree each see
/// the other a little behind.
const CLOCK_SLACK_S: f64 = 1.0;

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
                        });
                    }
                }
            }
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
                }
                .encode(key),
            });
        }
        if context.world.resource::<Handovers>().is_none() {
            context.world.insert_resource(Handovers::default());
        }
        if let Some(handovers) = context.world.resource_mut::<Handovers>() {
            for message in messages {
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

    /// Puts into this server's world what its neighbours last showed
    /// of theirs near the edge: to be seen, not to be touched.
    pub(super) fn take_across(&mut self, context: &mut ServerContext<'_>) {
        let seconds = context.clock.simulated_seconds();
        let shown: Vec<(String, ReplicatedEntity)> = context
            .world
            .resource::<Handovers>()
            .map(|handovers| {
                handovers
                    .shown
                    .iter()
                    .filter(|(_, (since, _))| seconds - since <= ACROSS_KEPT_S)
                    .flat_map(|(from, (_, snapshot))| {
                        snapshot
                            .entities
                            .iter()
                            .map(|entity| (from.clone(), entity.clone()))
                    })
                    .collect()
            })
            .unwrap_or_default();
        let mut still = std::collections::BTreeSet::new();
        for (from, entity) in shown {
            let key = (from, entity.id.0);
            match self.across.get(&key) {
                Some(held) => {
                    let _ = context.world.insert(*held, entity.transform);
                    let _ = context.world.insert(*held, entity.appearance);
                }
                None => {
                    let (held, id) =
                        spawn_replicated(context.world, entity.transform, entity.appearance);
                    self.across.insert(key.clone(), held);
                    self.across_ids.insert(key.clone(), id);
                }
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
            self.across_ids.remove(&key);
            if let Some(held) = self.across.remove(&key) {
                context.world.despawn(held);
            }
        }
        // Who they are, for this server's own players to be told.
        let mut seen = Vec::new();
        if let Some(handovers) = context.world.resource::<Handovers>() {
            for (from, names) in &handovers.names {
                for (theirs, name) in names {
                    if let Some(here) = self.across_ids.get(&(from.clone(), theirs.0)) {
                        seen.push((name.clone(), from.clone(), *here));
                    }
                }
            }
        }
        let seen = crate::SeenAcross(seen);
        if context.world.resource::<crate::SeenAcross>() != Some(&seen) {
            context.world.insert_resource(seen);
        }
        if self.across.len() != self.across_told {
            self.across_told = self.across.len();
            context.ports.telemetry.log(
                ow_port_telemetry::Severity::Info,
                "play",
                &format!(
                    "the neighbouring servers show {} of their players and vehicles near the edge",
                    self.across_told
                ),
            );
        }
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
            let mut inventory =
                Inventory::new(handover.money_cents, self.starting_inventory().capacity_kg);
            for (item, count) in &handover.belongings {
                // A thing this server's catalogue does not list is left
                // behind.
                let _ = inventory.add(item, *count, &self.town.catalogue);
            }
            self.parked.insert(
                handover.token,
                Parked {
                    place: Geodetic::new(handover.latitude_rad, handover.longitude_rad, 0.0),
                    facing_rad: handover.facing_rad,
                    health: f64::from(handover.health) * self.character_rules.health,
                    inventory,
                    car: None,
                    brought: handover.car,
                    rode: handover.ride,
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
            .map(|(peer, car)| (*peer, *car))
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
            let Some(index) = self.put_car(at, car.heading_rad, f64::from(car.health), context)
            else {
                continue;
            };
            self.arriving.remove(&peer);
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
            let flying = ride.kind == RideKind::Aeroplane && !ride.on_ground;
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
                && (self.arriving.contains_key(peer) || self.arriving_rides.contains_key(peer));
        }
    }

    /// Takes a car that was driven to a neighbour out of this world.
    fn send_off_car(&mut self, index: usize, context: &mut ServerContext<'_>) {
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
        for (peer, player) in &self.players {
            let (latitude_rad, longitude_rad) =
                (player.place.latitude_rad, player.place.longitude_rad);
            // Whoever rides, sails, dives in a submersible or flies an
            // aeroplane crosses with it. A wrecked aeroplane stays, and
            // so does whoever falls, glides or surfs.
            let ride = match player.riding.map(|index| self.crafts.get(index)) {
                None => None,
                Some(Some(unit)) => match handed_ride(&unit.craft, unit.place.height_m) {
                    Some(ride) => Some(ride),
                    None => continue,
                },
                Some(None) => continue,
            };
            if player.air.is_some()
                || player.surf.is_some()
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
                belongings: player
                    .inventory
                    .stacks()
                    .iter()
                    .map(|stack| (stack.item.clone(), stack.count))
                    .collect(),
                car: player
                    .driving
                    .and_then(|index| self.cars.get(index))
                    .map(|unit| HandedCar {
                        heading_rad: unit.heading_rad,
                        speed_m_s: unit.car.speed_m_s,
                        health: unit.health.clamp(0.0, 1.0) as f32,
                    }),
                ride,
            };
            going.push((
                *peer,
                neighbour.clone(),
                handover,
                player.driving,
                player.riding,
            ));
        }
        for (peer, neighbour, handover, driving, riding) in going {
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
                            Some(RideKind::Motorcycle | RideKind::Bicycle) => " riding",
                            Some(RideKind::Boat) => " at the helm",
                            Some(RideKind::Submersible) => " in a submersible",
                            Some(RideKind::Aeroplane) => " flying",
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

/// What a vehicle at a height above the ellipsoid, in metres, is as its
/// rider is passed on, or nothing when it stays behind: a wrecked
/// aeroplane does.
fn handed_ride(craft: &Craft, height_m: f64) -> Option<HandedRide> {
    let still = HandedRide {
        kind: RideKind::Motorcycle,
        heading_rad: 0.0,
        speed_m_s: 0.0,
        height_m,
        climb_m_s: 0.0,
        throttle: 0.0,
        on_ground: false,
    };
    Some(match craft {
        Craft::Bike(bike) | Craft::Cycle(bike) => HandedRide {
            kind: if matches!(craft, Craft::Cycle(_)) {
                RideKind::Bicycle
            } else {
                RideKind::Motorcycle
            },
            heading_rad: bike.heading_rad,
            speed_m_s: bike.speed_m_s.max(0.0) as f32,
            ..still
        },
        Craft::Boat(boat) => HandedRide {
            kind: RideKind::Boat,
            heading_rad: boat.heading_rad,
            speed_m_s: boat.speed_m_s as f32,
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
            throttle,
            on_ground,
            wrecked,
        } => {
            if *wrecked {
                return None;
            }
            HandedRide {
                kind: RideKind::Aeroplane,
                heading_rad: flyer.heading_rad,
                speed_m_s: flyer.velocity.x.hypot(flyer.velocity.z) as f32,
                climb_m_s: flyer.velocity.y as f32,
                throttle: throttle.clamp(0.0, 1.0) as f32,
                on_ground: *on_ground,
                ..still
            }
        }
    })
}

/// The vehicle a rider who was passed on arrives with, moving as it was.
/// Its height is given apart, since what keeps to the ground arrives at
/// the height of the ground here.
fn arriving_craft(ride: &HandedRide, height_m: f64) -> Craft {
    let at = DVec3::new(0.0, height_m, 0.0);
    let speed_m_s = f64::from(ride.speed_m_s);
    let bike = Bike {
        heading_rad: ride.heading_rad,
        speed_m_s,
        lean_rad: 0.0,
    };
    match ride.kind {
        RideKind::Motorcycle => Craft::Bike(bike),
        RideKind::Bicycle => Craft::Cycle(bike),
        RideKind::Boat => {
            let mut boat = Boat::new(at, ride.heading_rad);
            boat.speed_m_s = speed_m_s;
            Craft::Boat(boat)
        }
        RideKind::Submersible => {
            let mut sub = Sub::new(at, ride.heading_rad);
            sub.speed_m_s = speed_m_s;
            sub.climb_m_s = f64::from(ride.climb_m_s);
            Craft::Sub(sub)
        }
        RideKind::Aeroplane => {
            let (sin, cos) = ride.heading_rad.sin_cos();
            let velocity = DVec3::new(sin * speed_m_s, f64::from(ride.climb_m_s), -cos * speed_m_s);
            let mut flyer = Flyer::new(at, velocity, ride.heading_rad);
            flyer.heading_rad = ride.heading_rad;
            Craft::Plane {
                flyer,
                throttle: f64::from(ride.throttle),
                on_ground: ride.on_ground,
                wrecked: false,
            }
        }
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
        let mut sub = Sub::new(at, 2.0);
        sub.speed_m_s = 1.5;
        sub.climb_m_s = -0.5;
        let mut bike = Bike::new(1.0);
        bike.speed_m_s = 14.0;
        let mut flyer = Flyer::new(at, DVec3::new(30.0, 3.0, -40.0), 0.0);
        flyer.bank_rad = 0.0;
        for craft in [
            Craft::Boat(boat),
            Craft::Sub(sub),
            Craft::Bike(bike),
            Craft::Cycle(bike),
            Craft::Plane {
                flyer,
                throttle: 0.5,
                on_ground: false,
                wrecked: false,
            },
        ] {
            let ride = handed_ride(&craft, 120.0).unwrap();
            let bytes = Handover {
                token: 1,
                name: "Ada".to_owned(),
                latitude_rad: 0.5,
                longitude_rad: -2.0,
                facing_rad: 0.0,
                health: 1.0,
                money_cents: 0,
                belongings: Vec::new(),
                car: None,
                ride: Some(ride),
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
                    throttle: 0.0,
                    on_ground: true,
                    wrecked: true,
                },
                3.0
            )
            .is_none()
        );
    }
}
