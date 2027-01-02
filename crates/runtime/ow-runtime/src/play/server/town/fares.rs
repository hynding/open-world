//! Driving people for money: a player who says so on the phone is told of somebody near who
//! wants a ride. They walk up to the car once it stands by them, get in, name a place, and
//! pay when they are there, with something on top for a quick ride without a scratch.

use super::missions::WorkTold;
use super::work::{roughly, way};
use super::{Composure, Panel, Person, Town, apart, given, offset, on_the_street};
use crate::ServerContext;
use crate::play::server::{PlayServer, Player};
use ow_agents::Deed;
use ow_entity::World;
use ow_geo::{Geodetic, LocalFrame};
use ow_inventory::money_text;
use ow_math::{SeededRng, Transform};
use ow_port_net::PeerId;
use ow_port_telemetry::Severity;
use ow_session::Appearance;

/// How long after one ride, or after nobody was found, somebody is looked for again, in
/// seconds.
const LOOKS_EVERY_S: f64 = 6.0;
/// How near a car stands for somebody who wants a ride to walk up to it, in metres, and how
/// slow it is then, in metres per second.
const WALKS_UP_WITHIN_M: f64 = 25.0;
const STANDS_M_S: f64 = 0.8;
/// How near the place a ride may end, in metres.
const ARRIVES_WITHIN_M: f64 = 40.0;
/// How much of its strength a car may lose on a ride that is still a smooth one, 0 to 1.
const SMOOTH_TO: f64 = 0.02;
/// How far beside the middle of the car they stand when they get out, in metres.
const GETS_OUT_ASIDE_M: f64 = 1.7;
/// How long a player is told what somebody said, in seconds.
const TOLD_FOR_S: f64 = 6.0;
/// Mixed into the number of a ride for whether it is a far one.
const FAR_SALT: u64 = 0x0066_6172;

/// A player's work as a driver.
#[derive(Debug, Clone, Default, PartialEq)]
pub(in crate::play::server) struct Shift {
    /// How long until somebody is looked for, in seconds.
    looks_s: f64,
    fare: Option<Fare>,
    /// How many rides were paid for.
    rides: u32,
}

/// Somebody who wants a ride, or has one.
#[derive(Debug, Clone, PartialEq)]
struct Fare {
    /// Their number and their given name.
    id: u64,
    name: String,
    /// How long they have waited, in seconds.
    waited_s: f64,
    ride: Option<Ride>,
}

/// A ride somebody is on.
#[derive(Debug, Clone, PartialEq)]
struct Ride {
    /// Where to: what it is called and where it is.
    to: String,
    place: Geodetic,
    pays_cents: i64,
    /// The second of play until which it is a quick one.
    due_s: f64,
    /// The share of its strength the car had when they got in, 0 to 1.
    car_had: f64,
}

/// What has come of driving people, kept as a resource of the server's world for checks and
/// tools to read.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct FareWatch {
    /// Where whoever waits for a ride is.
    pub waits_at: Option<Geodetic>,
    /// Where whoever has one goes.
    pub goes_to: Option<Geodetic>,
    /// How many rides were paid for.
    pub rides: u32,
}

impl Town {
    /// Somebody going about their day who may want a ride, as far from a place as the rules
    /// say.
    fn wants_a_ride(&self, from: Geodetic) -> Option<&Person> {
        let rules = &self.fares;
        self.people
            .iter()
            .filter(|person| {
                person.hired.is_none()
                    && person.composure == Composure::Calm
                    && person.crossing.is_none()
                    && person.at_stop.is_none()
                    && person.rest.is_none()
                    && person.home.is_none()
                    && !person.on_wide_path
                    && !person.runs
                    && !person.is_ill
            })
            .map(|person| (person, apart(from, person.place)))
            .filter(|(_, (away_m, up_m))| {
                (rules.least_away_m..rules.most_away_m).contains(away_m)
                    && up_m.abs() < rules.most_away_m
            })
            .min_by(|a, b| a.1.0.total_cmp(&b.1.0))
            .map(|(person, _)| person)
    }

    /// Has somebody who sits in a car stand beside it again, on its right, and go about
    /// their day.
    fn lets_out(&mut self, id: u64, (at, heading_rad): (Geodetic, f64), world: &mut World) {
        let Some(index) = self.passengers.iter().position(|along| along.is(id)) else {
            return;
        };
        let mut person = self.passengers.remove(index).into_person();
        let (sine, cosine) = heading_rad.sin_cos();
        person.place = offset(
            &LocalFrame::at(at),
            cosine * GETS_OUT_ASIDE_M,
            -sine * GETS_OUT_ASIDE_M,
            at.height_m,
        );
        person.heading_rad = heading_rad;
        person.is_let_go();
        person.trail = super::Trail::default();
        if let Some(transform) = world.get_mut::<Transform>(person.entity) {
            *transform = PlayServer::person_transform(person.place, person.heading_rad);
        }
        if let Some(appearance) = world.get_mut::<Appearance>(person.entity) {
            *appearance = on_the_street(person.id, self.person_size);
        }
        self.people.push(person);
    }
}

impl PlayServer {
    /// The line of a phone about driving people, if anybody may.
    pub(in crate::play::server) fn shift_line(&self, player: &Player) -> Option<&'static str> {
        (self.town.fares.enabled >= 0.5).then_some(match player.shift {
            None => "6 Drive people for money",
            Some(_) => "6 Stop driving people",
        })
    }

    /// Has a player begin to drive people, or stop.
    pub(in crate::play::server) fn turn_shift(&mut self, peer: PeerId, seconds: f64) {
        if self.town.fares.enabled < 0.5 {
            return;
        }
        let Some(player) = self.players.get_mut(&peer) else {
            return;
        };
        player.panel = Panel::Closed;
        let words = match player.shift.take() {
            None => {
                player.shift = Some(Shift::default());
                "You drive people now. Get into a car, and whoever wants a ride is shown to you."
                    .to_owned()
            }
            Some(shift) => {
                if let Some(fare) = shift.fare.filter(|fare| fare.ride.is_none())
                    && let Some(person) = self.town.people.iter_mut().find(|p| p.id == fare.id)
                    && person.is_with(peer)
                {
                    person.is_let_go();
                }
                "You have stopped driving people.".to_owned()
            }
        };
        player.said = Some((words, seconds + TOLD_FOR_S));
    }

    /// What a player has to do for the work they have taken on, if they have any and are on
    /// nothing else that they are told about in that place.
    pub(in crate::play::server) fn work_told(
        &self,
        peer: PeerId,
        player: &Player,
        seconds: f64,
    ) -> Option<WorkTold> {
        let is_free = self.on_mission(player).is_none()
            && !player.jobs.is_told_ending(seconds)
            && player.runner.current_step().is_none();
        if !is_free {
            return None;
        }
        if player.shift.is_none() {
            return self.round_told(peer, player);
        }
        let (text, at) = match (self.fare_prompt(player), player.driving) {
            (Some(text), _) => (text, self.fare_at(player)),
            (None, Some(_)) => ("Drive about until somebody wants a ride.".to_owned(), None),
            (None, None) => ("Get into a car to drive people.".to_owned(), None),
        };
        Some(WorkTold {
            title: "Driving people for money".to_owned(),
            text,
            at,
        })
    }

    /// Where somebody waits for a player who drives people, or wants to go with them.
    fn fare_at(&self, player: &Player) -> Option<Geodetic> {
        let fare = player.shift.as_ref()?.fare.as_ref()?;
        if let Some(ride) = &fare.ride {
            return Some(ride.place);
        }
        let person = self.town.people.iter().find(|p| p.id == fare.id)?;
        // Once they walk up to the car there is nothing left to look for.
        (way(player.place, person.place).0 >= WALKS_UP_WITHIN_M).then_some(person.place)
    }

    /// The way a player has to go for their work who is told about something else in the place
    /// for that.
    pub(in crate::play::server) fn way_besides(
        &self,
        peer: PeerId,
        player: &Player,
        seconds: f64,
    ) -> Option<String> {
        if self.work_told(peer, player, seconds).is_some() {
            return None;
        }
        self.fare_prompt(player)
            .or_else(|| self.tow_prompt(player))
            .or_else(|| self.round_prompt(peer, player))
    }

    /// What a player who drives people is told on the way.
    pub(in crate::play::server) fn fare_prompt(&self, player: &Player) -> Option<String> {
        let fare = player.shift.as_ref()?.fare.as_ref()?;
        let name = &fare.name;
        if let Some(ride) = &fare.ride {
            let (far_m, direction) = way(player.place, ride.place);
            return Some(if far_m < ARRIVES_WITHIN_M {
                format!("Stop here to let {name} out")
            } else {
                format!(
                    "Drive {name} to {}: {} {direction}",
                    ride.to,
                    roughly(far_m)
                )
            });
        }
        let person = self.town.people.iter().find(|p| p.id == fare.id)?;
        let (far_m, direction) = way(player.place, person.place);
        Some(if far_m < WALKS_UP_WITHIN_M {
            format!("Stop here to let {name} in")
        } else {
            format!("Pick up {name}: {} {direction}", roughly(far_m))
        })
    }

    /// Where somebody wants to go from a place: what it is called, where it is and how far
    /// that is, in metres. Now and then it is in another part of the world, if there is one.
    fn ride_from(&self, from: Geodetic, seed: u64) -> Option<(String, Geodetic, f64)> {
        let rules = &self.town.fares;
        let area = self.config.area;
        let stops = self.config.cab_stops.iter();
        let shops = self.town.shops.iter().filter(|unit| unit.is_indoors());
        let mut places: Vec<(String, Geodetic, f64)> = stops
            .map(|stop| (stop.name.clone(), stop.place))
            .chain(shops.map(|unit| (unit.shop.name.clone(), unit.door)))
            .filter(|(_, place)| {
                area.is_none_or(|area| area.contains(place.latitude_rad, place.longitude_rad))
            })
            .map(|(name, place)| (name, place, apart(from, place).0))
            .filter(|(.., far_m)| (rules.least_ride_m..rules.longest_ride_m()).contains(far_m))
            .collect();
        places.sort_by(|a, b| a.2.total_cmp(&b.2));
        let farther = places.split_off(places.partition_point(|it| it.2 < rules.most_ride_m));
        let mut rng = SeededRng::new(seed);
        let goes_far = rng.fork(FAR_SALT).next_f64() < rules.far_share;
        if (goes_far || places.is_empty()) && !farther.is_empty() && rules.far_share > 0.0 {
            places = farther;
        }
        if places.is_empty() {
            return None;
        }
        let which = rng.index(places.len());
        Some(places.swap_remove(which))
    }

    /// One tick of those who drive people.
    pub(super) fn step_fares(&mut self, dt: f64, context: &mut ServerContext<'_>) {
        let mut watch = FareWatch::default();
        let peers: Vec<PeerId> = self.players.keys().copied().collect();
        for peer in peers {
            let Some(shift) = self
                .players
                .get_mut(&peer)
                .and_then(|player| player.shift.take())
            else {
                continue;
            };
            let shift = self.step_shift(peer, shift, dt, context);
            let fare = shift.fare.as_ref();
            if let Some(ride) = fare.and_then(|fare| fare.ride.as_ref()) {
                watch.goes_to = Some(ride.place);
            } else if let Some(fare) = fare {
                let person = self.town.people.iter().find(|p| p.id == fare.id);
                watch.waits_at = person.map(|person| person.place);
            }
            watch.rides += shift.rides;
            if let Some(player) = self.players.get_mut(&peer) {
                player.shift = Some(shift);
            }
        }
        context.world.insert_resource(watch);
    }

    /// One tick of one player's work as a driver: what it is then.
    fn step_shift(
        &mut self,
        peer: PeerId,
        mut shift: Shift,
        dt: f64,
        context: &mut ServerContext<'_>,
    ) -> Shift {
        let now = context.clock.simulated_seconds();
        let car = self
            .players
            .get(&peer)
            .and_then(|player| player.driving)
            .and_then(|index| self.cars.get(index))
            .map(|unit| {
                let speed_m_s = f64::from(unit.car.speed_m_s.abs());
                ((unit.place, unit.heading_rad), speed_m_s, unit.health)
            });
        let Some(mut fare) = shift.fare.take() else {
            shift.looks_s -= dt;
            if let Some(((at, _), ..)) = car
                && shift.looks_s <= 0.0
            {
                shift.looks_s = LOOKS_EVERY_S;
                shift.fare = self.finds_a_fare(peer, at, context);
            }
            return shift;
        };
        let tells = |server: &mut Self, words: String| {
            if let Some(player) = server.players.get_mut(&peer) {
                player.said = Some((words, now + TOLD_FOR_S));
            }
        };
        let is_in = self.town.passengers.iter().any(|along| along.is(fare.id));
        let Some(ride) = fare.ride.clone() else {
            fare.waited_s += dt;
            if is_in && let Some(((at, _), _, car_had)) = car {
                let seed = fare.id ^ (u64::from(shift.rides) << 48);
                let Some((to, place, far_m)) = self.ride_from(at, seed) else {
                    tells(self, format!("{}: It is not far, I'll walk.", fare.name));
                    self.lets_out_of(peer, fare.id, context);
                    shift.looks_s = LOOKS_EVERY_S;
                    return shift;
                };
                tells(self, format!("{}: To {to}, please.", fare.name));
                fare.ride = Some(Ride {
                    to,
                    place,
                    pays_cents: self.cab_rules.fare_cents(far_m),
                    due_s: now + self.town.fares.allows_s(far_m),
                    car_had,
                });
                shift.fare = Some(fare);
                return shift;
            }
            let waits_s = self.town.fares.waits_s;
            let person = self.town.people.iter_mut().find(|p| p.id == fare.id);
            let Some(person) = person.filter(|person| person.is_with(peer)) else {
                shift.looks_s = LOOKS_EVERY_S;
                return shift;
            };
            if fare.waited_s > waits_s {
                person.is_let_go();
                tells(self, format!("{} has found another ride.", fare.name));
                shift.looks_s = LOOKS_EVERY_S;
                return shift;
            }
            // Up to the car, once it stands by them.
            let comes = car.filter(|((at, _), speed_m_s, _)| {
                *speed_m_s < STANDS_M_S && apart(*at, person.place).0 < WALKS_UP_WITHIN_M
            });
            person.walks_up_to(comes.map(|((at, _), ..)| at));
            shift.fare = Some(fare);
            return shift;
        };
        shift.looks_s = LOOKS_EVERY_S;
        let Some((at, speed_m_s, health)) = car.filter(|_| is_in) else {
            // The player got out on the way.
            if let Some(person) = self.town.people.iter_mut().find(|p| p.id == fare.id) {
                person.is_let_go();
            }
            tells(self, format!("{}: I'll walk from here.", fare.name));
            return shift;
        };
        if speed_m_s > STANDS_M_S || apart(at.0, ride.place).0 > ARRIVES_WITHIN_M {
            shift.fare = Some(fare);
            return shift;
        }
        let is_good = now <= ride.due_s && ride.car_had - health <= SMOOTH_TO;
        let tip_cents = if is_good {
            self.town.fares.tip_cents(ride.pays_cents)
        } else {
            0
        };
        self.lets_out_of(peer, fare.id, context);
        shift.rides += 1;
        let paid = money_text(ride.pays_cents + tip_cents);
        if let Some(player) = self.players.get_mut(&peer) {
            player.inventory.money_cents += ride.pays_cents + tip_cents;
            if is_good {
                player.regard.note(fare.id, Deed::Served, &self.town.regard);
            }
        }
        tells(
            self,
            if is_good {
                format!("{}: That was quick! Here is {paid}.", fare.name)
            } else {
                format!("{}: Here is {paid}. Bye.", fare.name)
            },
        );
        context.ports.telemetry.log(
            Severity::Info,
            "play",
            &format!("a player drove someone to {} for {paid}", ride.to),
        );
        shift
    }

    /// Lets somebody out of the car a player drives.
    fn lets_out_of(&mut self, peer: PeerId, id: u64, context: &mut ServerContext<'_>) {
        let unit = self
            .players
            .get(&peer)
            .and_then(|player| self.cars.get(player.driving?));
        if let Some(at) = unit.map(|unit| (unit.place, unit.heading_rad)) {
            self.town.lets_out(id, at, context.world);
        }
    }

    /// Somebody near a place who waits for a player from now on.
    fn finds_a_fare(
        &mut self,
        peer: PeerId,
        at: Geodetic,
        context: &mut ServerContext<'_>,
    ) -> Option<Fare> {
        let id = self.town.wants_a_ride(at)?.id;
        let person = self.town.people.iter_mut().find(|person| person.id == id)?;
        person.waits_for(peer);
        let name = given(&person.identity);
        let far_m = apart(at, person.place).0;
        context.ports.telemetry.log(
            Severity::Info,
            "play",
            &format!(
                "someone at {:.6}, {:.6}, {far_m:.0} m from a player, wants a ride",
                person.place.latitude_rad.to_degrees(),
                person.place.longitude_rad.to_degrees()
            ),
        );
        Some(Fare {
            id,
            name: name.to_owned(),
            waited_s: 0.0,
            ride: None,
        })
    }
}
