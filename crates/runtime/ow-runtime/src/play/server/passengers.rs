//! Riding along with a friend: in the car they drive, behind them on a motorcycle, or in
//! their boat, aeroplane or helicopter.
//!
//! Whoever rides along is carried like somebody on a bus. They see what the vehicle does and
//! have nothing to do with how it goes, and get out as whoever drives does: when it is slow
//! enough, or into the air. Only friends of one group get in with each other.

use super::craft::{Craft, DISMOUNT_SPEED_M_S, LANDS_FROM_M};
use super::decks::beside_the_helm;
use super::town::{Panel, on_foot};
use super::{Air, CAR_REACH_M, EXIT_SPEED_M_S, PlayServer, Player, PlayerInputs, steps_down};
use crate::ServerContext;
use ow_character::{Character, Mode, heading_vector};
use ow_flight::{Freefall, HelicopterMake, PlaneMake};
use ow_geo::{Geodetic, LocalFrame};
use ow_math::DVec3;
use ow_port_net::PeerId;
use ow_port_telemetry::Severity;
use ow_session::NetId;
use ow_vehicles::CarKind;
use std::f64::consts::FRAC_PI_2;

/// How near the middle of something small or large that is ridden a friend gets on, in metres.
const GETS_ON_WITHIN_M: f64 = 3.0;
const GETS_ABOARD_WITHIN_M: f64 = 6.0;
/// How far to the side of it they stand when they get off, in metres.
const OFF_ASIDE_M: f64 = 1.3;
const OUT_OF_AIRCRAFT_M: f64 = 3.0;
/// How far ahead of the middle of a jet they step down, a little behind its pilot, in metres.
const JET_DOOR_AHEAD_M: f64 = 3.0;
/// How far under an aircraft they are when they jump, in metres.
const JUMPS_BELOW_M: f64 = 2.5;
/// How long somebody handed over by another server waits for whoever drives them, in seconds.
pub(super) const WAITS_FOR_DRIVER_S: f64 = 20.0;

/// A place in what a friend drives or rides.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Along {
    /// What it is.
    pub(super) vehicle: NetId,
    /// The seat, counted from 1: whoever steers has 0.
    pub(super) seat: usize,
    /// Whether they are drawn on it, and not out of sight inside.
    pub(super) is_shown: bool,
}

/// What somebody rides along in.
struct Vehicle {
    /// Its place among the cars, or among the other vehicles.
    car: Option<usize>,
    craft: Option<usize>,
    driver: Option<PeerId>,
    place: Geodetic,
    speed_m_s: f64,
    /// How many fit in besides whoever steers.
    room: usize,
}

impl Player {
    /// Whether they sit in a car, at its wheel or beside whoever is.
    pub(super) fn is_in_car(&self) -> bool {
        self.driving.is_some() || self.along.is_some_and(|along| !along.is_shown)
    }

    /// Whether what burns or comes down beside them reaches them: they neither sit in nor ride
    /// anything, at its wheel or along with whoever is, nor are they under the street.
    pub(super) fn is_in_the_open(&self) -> bool {
        self.driving.is_none()
            && self.riding.is_none()
            && self.along.is_none()
            && self.bus.is_none()
            && self.berth.is_none()
            && self.hoist.is_none()
            && self.fetched.is_none()
            && !self.is_below()
    }
}

impl PlayServer {
    fn vehicle(&self, id: NetId) -> Option<Vehicle> {
        let car = self.cars.iter().position(|it| !it.gone && it.net_id == id);
        if let Some(unit) = car.and_then(|index| self.cars.get(index)) {
            return Some(Vehicle {
                car,
                craft: None,
                driver: unit.driver,
                place: unit.place,
                speed_m_s: f64::from(unit.car.speed_m_s.abs()),
                room: match unit.kind {
                    CarKind::Sports
                    | CarKind::Pickup
                    | CarKind::Van
                    | CarKind::BoxTruck
                    | CarKind::TowTruck
                    | CarKind::CarCarrier
                    | CarKind::GolfCart => 1,
                    CarKind::Trailer => 0,
                    CarKind::Saloon | CarKind::Hatchback | CarKind::Estate | CarKind::Electric => 3,
                },
            });
        }
        let craft = self.crafts.iter().position(|it| it.net_id == id);
        let unit = craft.and_then(|index| self.crafts.get(index))?;
        Some(Vehicle {
            car: None,
            craft,
            driver: unit.rider,
            place: unit.place,
            speed_m_s: unit.craft.velocity().length(),
            room: match unit.craft {
                Craft::Helicopter {
                    make: HelicopterMake::Heavy,
                    ..
                } => 11,
                Craft::Plane {
                    make: PlaneMake::Jet,
                    ..
                } => 7,
                Craft::Boat(_) | Craft::Helicopter { .. } => 3,
                Craft::Bike(_)
                | Craft::DirtBike(_)
                | Craft::JetSki(_)
                | Craft::Plane { .. }
                | Craft::Sub(_) => 1,
                Craft::Cycle(_)
                | Craft::DockCycle(_)
                | Craft::Scooter(_)
                | Craft::Skateboard(_)
                | Craft::Skates(_)
                | Craft::Horse { .. }
                | Craft::Dinghy(_)
                | Craft::Paddleboard(_)
                | Craft::Kayak(_)
                | Craft::Machine(_)
                | Craft::Windsurfer(_) => 0,
            },
        })
    }

    /// What a player drives or rides.
    pub(super) fn driven_by(&self, player: &Player) -> Option<NetId> {
        let car = player.driving.and_then(|index| self.cars.get(index));
        let craft = self.ridden(player).map(|unit| unit.net_id);
        car.map(|unit| unit.net_id).or(craft)
    }

    /// Who steers what a player rides along in.
    pub(super) fn driver_of(&self, player: &Player) -> Option<PeerId> {
        self.vehicle(player.along?.vehicle)?.driver
    }

    /// The seats of a vehicle that friends of its driver have.
    fn seats_of(&self, vehicle: NetId) -> impl Iterator<Item = usize> + '_ {
        let along = self.players.values().filter_map(|player| player.along);
        along
            .filter(move |along| along.vehicle == vehicle)
            .map(|along| along.seat)
            .chain(self.seats_kept(vehicle))
    }

    /// How many players ride along with one who steers.
    pub(super) fn friends_aboard(&self, player: &Player) -> usize {
        self.driven_by(player)
            .map_or(0, |vehicle| self.seats_of(vehicle).count())
    }

    /// The first seat that is free in what a player steers.
    fn free_seat(&self, driver: PeerId, vehicle: &Vehicle, id: NetId) -> Option<usize> {
        let taken: Vec<usize> = self.seats_of(id).collect();
        // Whoever was hired has the one seat there is behind a rider.
        let is_narrow = vehicle.craft.is_some() && vehicle.room == 1;
        if is_narrow && self.town.aboard().any(|(by, ..)| by == driver) {
            return None;
        }
        (1..=vehicle.room).find(|seat| !taken.contains(seat))
    }

    /// The first seat that is free in something a player steers, by what it is.
    pub(super) fn free_seat_of(&self, driver: PeerId, id: NetId) -> Option<usize> {
        self.free_seat(driver, &self.vehicle(id)?, id)
    }

    /// The friend whose vehicle a player could get in: what it is, the seat, and who steers.
    /// A car that nobody sits in comes first only where it is nearer.
    fn ride_near(&self, peer: PeerId, player: &Player) -> Option<(NetId, usize, PeerId)> {
        // Out of the water one climbs into what floats there.
        let swims = player.character.mode == Mode::Swimming;
        let may = player.is_on_own_feet()
            && (swims || on_foot(player))
            && player.character.is_alive()
            && player.holds.is_none()
            && player.lifts.is_none();
        if !may {
            return None;
        }
        let here = player.place.to_ecef();
        let free_m = self.free_car_m(player);
        self.friends.of(peer).iter().find_map(|(friend, _)| {
            let id = self.driven_by(self.players.get(friend)?)?;
            let vehicle = self.vehicle(id)?;
            let craft = vehicle.craft.and_then(|index| self.crafts.get(index));
            if swims && !craft.is_some_and(|unit| unit.craft.is_of_water()) {
                return None;
            }
            let (away_m, within_m, slow_m_s) = match vehicle.car {
                Some(index) => (
                    self.cars.get(index)?.away_m(here),
                    CAR_REACH_M,
                    f64::from(EXIT_SPEED_M_S),
                ),
                None => (
                    vehicle.place.to_ecef().distance(here),
                    if vehicle.room > 1 {
                        GETS_ABOARD_WITHIN_M
                    } else {
                        GETS_ON_WITHIN_M
                    },
                    DISMOUNT_SPEED_M_S,
                ),
            };
            let seat = self.free_seat(*friend, &vehicle, id)?;
            (away_m <= within_m.min(free_m) && vehicle.speed_m_s <= slow_m_s)
                .then_some((id, seat, *friend))
        })
    }

    /// What the use control does for whoever rides along, or could.
    pub(super) fn along_prompt(&self, peer: PeerId, player: &Player) -> Option<String> {
        if let Some(along) = player.along {
            let vehicle = self.vehicle(along.vehicle)?;
            let craft = vehicle.craft.and_then(|index| self.crafts.get(index));
            return Some(match craft.map(|unit| &unit.craft) {
                Some(
                    Craft::Plane {
                        on_ground: false, ..
                    }
                    | Craft::Helicopter {
                        on_ground: false, ..
                    },
                ) => if self.could_go_down(peer).is_some() {
                    "Press E to go down on the line, or C with E to jump out"
                } else {
                    "Press E to jump out"
                }
                .to_owned(),
                Some(Craft::Sub(sub)) if !sub.surfaced => String::new(),
                Some(Craft::Bike(_) | Craft::JetSki(_)) if self.is_slow(&vehicle) => {
                    "Press E to get off".to_owned()
                }
                _ if self.is_slow(&vehicle) => "Press E to get out".to_owned(),
                _ => String::new(),
            });
        }
        if player.panel != Panel::Closed {
            return None;
        }
        let (.., friend) = self.ride_near(peer, player)?;
        let name = self.friends.name(peer, friend);
        Some(format!("Press E to ride with {name}"))
    }

    /// Whether a vehicle is slow enough to be left.
    fn is_slow(&self, vehicle: &Vehicle) -> bool {
        vehicle.speed_m_s
            <= if vehicle.car.is_some() {
                f64::from(EXIT_SPEED_M_S)
            } else {
                DISMOUNT_SPEED_M_S
            }
    }

    /// The use control beside what a friend drives. Returns whether it was for that.
    pub(super) fn get_in_with_friend(
        &mut self,
        peer: PeerId,
        context: &mut ServerContext<'_>,
    ) -> bool {
        let near = self
            .players
            .get(&peer)
            .and_then(|player| self.ride_near(peer, player));
        let Some((vehicle, seat, _)) = near else {
            return false;
        };
        self.seat_along(peer, vehicle, seat, context);
        true
    }

    pub(super) fn seat_along(
        &mut self,
        peer: PeerId,
        vehicle: NetId,
        seat: usize,
        context: &mut ServerContext<'_>,
    ) {
        let Some(player) = self.players.get_mut(&peer) else {
            return;
        };
        player.along = Some(Along {
            vehicle,
            seat,
            is_shown: false,
        });
        player.panel = Panel::Closed;
        player.surf = None;
        player.awaits_vehicle = false;
        if let Some(body) = player.body.take() {
            let _ = context.ports.physics.remove_body(body);
        }
        context
            .ports
            .telemetry
            .log(Severity::Info, "play", "a player rides along with a friend");
    }

    /// Has whoever could go down on the line jump out instead. Returns whether they did.
    pub(super) fn jumps_out(&mut self, peer: PeerId, context: &mut ServerContext<'_>) -> bool {
        if self.could_go_down(peer).is_none() {
            return false;
        }
        let along = self.players.get(&peer).and_then(|player| player.along);
        let Some(vehicle) = along.and_then(|along| self.vehicle(along.vehicle)) else {
            return false;
        };
        self.get_out_of(peer, &vehicle, context);
        true
    }

    /// The use control of whoever rides along: out, if it goes slowly enough, down on the
    /// line of a helicopter that hangs still, or into the air.
    /// Returns whether they rode along.
    pub(super) fn leave_friend(&mut self, peer: PeerId, context: &mut ServerContext<'_>) -> bool {
        let Some(along) = self.players.get(&peer).and_then(|player| player.along) else {
            return false;
        };
        if self.goes_down(peer, context) {
            return true;
        }
        match self.vehicle(along.vehicle) {
            Some(vehicle) => self.get_out_of(peer, &vehicle, context),
            None => self.is_put_out(peer),
        }
        true
    }

    /// Whoever rode along in what is gone stands where it was.
    pub(super) fn is_put_out(&mut self, peer: PeerId) {
        let Some(player) = self.players.get_mut(&peer) else {
            return;
        };
        player.along = None;
        let facing_rad = player.character.facing_rad;
        let (health, stamina_s) = (player.character.health, player.character.stamina_s);
        player.character = Character::new(DVec3::ZERO, facing_rad, &self.character_rules);
        player.character.health = health;
        player.character.stamina_s = stamina_s;
        // They find out for themselves whether they stand, fall or swim.
        player.character.mode = Mode::Falling;
    }

    /// Has everybody who rides along in something come off it at its side, whether or not
    /// somebody steers it, as when it goes down under them.
    pub(super) fn all_put_out(&mut self, id: NetId) {
        let Some(vehicle) = self.vehicle(id) else {
            return;
        };
        let craft = vehicle.craft.and_then(|index| self.crafts.get(index));
        let heading_rad = craft.map_or(0.0, |unit| unit.craft.heading_rad());
        let frame = LocalFrame::at(vehicle.place);
        let riding: Vec<(PeerId, usize)> = (self.players.iter())
            .filter_map(|(peer, player)| Some((*peer, player.along?)))
            .filter(|(_, along)| along.vehicle == id)
            .map(|(peer, along)| (peer, along.seat))
            .collect();
        for (peer, seat) in riding {
            self.is_put_out(peer);
            // One behind the other, so that nobody comes up where another does.
            let out = heading_vector(heading_rad + FRAC_PI_2) * OFF_ASIDE_M
                - heading_vector(heading_rad) * seat as f64;
            if let Some(player) = self.players.get_mut(&peer) {
                player.place = Geodetic::from_ecef(frame.to_world(out));
                player.place.height_m = vehicle.place.height_m;
                player.world_known = true;
            }
        }
    }

    /// Has whoever steers a vessel that goes down in the water beside it, and not on its deck,
    /// across from where its passengers come up.
    pub(super) fn helm_put_out(&mut self, peer: PeerId, index: usize) {
        let Some(unit) = self.crafts.get(index) else {
            return;
        };
        let (place, heading_rad) = (unit.place, unit.craft.heading_rad());
        self.thrown_off_craft(peer, index);
        if let Some(player) = self.players.get_mut(&peer) {
            let out = heading_vector(heading_rad - FRAC_PI_2) * OFF_ASIDE_M;
            player.place = Geodetic::from_ecef(LocalFrame::at(place).to_world(out));
            player.place.height_m = place.height_m;
        }
    }

    fn get_out_of(&mut self, peer: PeerId, vehicle: &Vehicle, context: &mut ServerContext<'_>) {
        let frame = LocalFrame::at(vehicle.place);
        let at = |offset: DVec3| {
            let mut place = Geodetic::from_ecef(frame.to_world(offset));
            place.height_m = vehicle.place.height_m + offset.y;
            place
        };
        let craft = vehicle.craft.and_then(|index| self.crafts.get(index));
        let is_slow = self.is_slow(vehicle);
        let mut falls = None;
        let place = if let Some(unit) = vehicle.car.and_then(|index| self.cars.get(index)) {
            if !is_slow {
                return;
            }
            let Some(out) = self.way_out_of(unit.body, false, context.ports.physics.as_ref())
            else {
                return;
            };
            steps_down(&self.ground, out).0
        } else if let Some(unit) = craft {
            let heading_rad = unit.craft.heading_rad();
            let right = heading_vector(heading_rad + FRAC_PI_2);
            match &unit.craft {
                Craft::Plane {
                    on_ground: false, ..
                }
                | Craft::Helicopter {
                    on_ground: false, ..
                } => {
                    let place = at(right * OFF_ASIDE_M - DVec3::Y * JUMPS_BELOW_M);
                    let from = DVec3::new(0.0, place.height_m, 0.0);
                    falls = Some(Freefall::new(from, unit.craft.velocity()));
                    place
                }
                Craft::Sub(sub) if !is_slow || !sub.surfaced => return,
                _ if !is_slow => return,
                Craft::Plane {
                    make: PlaneMake::Jet,
                    ..
                } => {
                    at(right * -OUT_OF_AIRCRAFT_M + heading_vector(heading_rad) * JET_DOOR_AHEAD_M)
                }
                Craft::Plane { .. } | Craft::Helicopter { .. } => at(right * OUT_OF_AIRCRAFT_M),
                Craft::Boat(_) if unit.solid.is_some() => {
                    let stands = beside_the_helm(&self.gear).as_dvec3();
                    let back = heading_vector(heading_rad) * -stands.z;
                    at(back + DVec3::Y * (stands.y + LANDS_FROM_M))
                }
                _ => at(right * OFF_ASIDE_M),
            }
        } else {
            return;
        };
        self.is_put_out(peer);
        if let Some(player) = self.players.get_mut(&peer) {
            player.place = place;
            player.world_known = true;
            player.air = falls.map(Air::Freefall);
        }
    }

    /// Carries whoever rides along with what they ride in, once it has moved.
    pub(super) fn step_along(&mut self, inputs: &PlayerInputs, context: &mut ServerContext<'_>) {
        self.seat_awaited(context);
        let riding: Vec<(PeerId, Along)> = (self.players.iter())
            .filter_map(|(peer, player)| Some((*peer, player.along?)))
            .collect();
        for (peer, along) in riding {
            let Some(vehicle) = self.vehicle(along.vehicle) else {
                self.is_put_out(peer);
                continue;
            };
            let aloft = vehicle
                .driver
                .and_then(|driver| self.players.get(&driver))
                .map_or((0.0, 0.0), |driver| (driver.above_m, driver.climb_m_s));
            let Some(player) = self.players.get_mut(&peer) else {
                continue;
            };
            if let Some(input) = inputs.of(peer) {
                player.character.facing_rad = f64::from(input.heading_rad);
            }
            player.place = vehicle.place;
            player.world_known = true;
            player.speed_m_s = vehicle.speed_m_s as f32;
            (player.above_m, player.climb_m_s) = aloft;
            player.sprinting = false;
            player.character.position = DVec3::new(0.0, vehicle.place.height_m, 0.0);
            player.character.velocity = DVec3::ZERO;
            player.character.mode = Mode::OnFoot;
        }
    }

    /// Gives whoever was handed over beside a friend at the wheel their seat, once the friend
    /// is here with it.
    fn seat_awaited(&mut self, context: &mut ServerContext<'_>) {
        let seconds = context.clock.simulated_seconds();
        let waiting: Vec<(PeerId, u64, f64)> = (self.players.iter())
            .filter_map(|(peer, player)| {
                let (token, until_s) = player.awaits_friend?;
                Some((*peer, token, until_s))
            })
            .collect();
        for (peer, token, until_s) in waiting {
            let members = context.world.resource::<crate::Members>();
            let friend = members.and_then(|members| {
                let mut all = members.iter();
                all.find(|(_, member)| member.token == token)
                    .map(|(friend, _)| friend)
            });
            let found = friend.and_then(|friend| {
                let id = self.driven_by(self.players.get(&friend)?)?;
                let seat = self.free_seat(friend, &self.vehicle(id)?, id)?;
                Some((id, seat))
            });
            if found.is_none() && seconds < until_s {
                continue;
            }
            if let Some(player) = self.players.get_mut(&peer) {
                player.awaits_friend = None;
                player.awaits_vehicle = false;
            }
            if let Some((vehicle, seat)) = found {
                self.seat_along(peer, vehicle, seat, context);
            }
        }
    }
}
