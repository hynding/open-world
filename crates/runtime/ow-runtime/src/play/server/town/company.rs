//! People hired to come along.
//!
//! Someone hired walks where the player walked, a few steps behind, and
//! carries things for them. They run when they are left behind, get into
//! the player's car and out of it again, and go back to their own day when
//! the time paid for is over, when they are told to, or when they have been
//! left too far behind.

use super::{Panel, Person, Topic, Town, apart, given, offset, on_the_street, say};
use crate::ServerContext;
use crate::play::server::{PlayServer, Player};
use ow_agents::{Composure, Deed, Identity, Stance};
use ow_character::Mode;
use ow_geo::{Geodetic, LocalFrame};
use ow_inventory::money_text;
use ow_math::Transform;
use ow_port_net::PeerId;
use ow_port_telemetry::Severity;
use ow_session::Appearance;
use std::collections::VecDeque;

/// How near whoever hired them someone stops, in metres.
const KEEPS_BEHIND_M: f64 = 1.7;
/// How much further behind each one more along walks, in metres.
const NEXT_BEHIND_M: f64 = 0.8;
/// How far apart the steps they follow are, in metres.
const STEP_EVERY_M: f64 = 0.6;
/// The most steps they remember: enough for as far as they may be left.
const STEPS_MOST: usize = 600;
/// How far behind they start to run, in metres.
const RUNS_BEYOND_M: f64 = 4.0;
/// How near a car they are to get into it, in metres.
const GETS_IN_WITHIN_M: f64 = 4.5;
/// How far behind the player they stand when they get out, in metres.
const GETS_OUT_BEHIND_M: f64 = 0.9;
/// How near the player must be to talk to someone who is along, in metres.
const TOLD_WITHIN_M: f64 = 3.0;
/// How long a player is told what someone said, in seconds.
const TOLD_FOR_S: f64 = 5.0;

/// Someone's agreement to come along.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Hired {
    /// Whom they go with.
    by: PeerId,
    /// The second of play it is over.
    until_s: f64,
    /// Where the player walked, the oldest first.
    steps: VecDeque<Geodetic>,
}

/// Someone who sits in the car of whoever hired them.
pub(super) struct Passenger {
    person: Person,
    by: PeerId,
}

/// Who is along with players, kept as a resource of the server's world for
/// checks and tools to read.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct CompanyWatch {
    /// How many times someone has been hired.
    pub hired: u32,
    /// Where those who are along on foot are.
    pub along: Vec<Geodetic>,
    /// How many sit in a player's car.
    pub in_cars: usize,
    /// How many people remember a player for harm, and how many as a
    /// friend.
    pub wary: usize,
    /// See `wary`.
    pub friends: usize,
}

impl Hired {
    /// Notes where the player is, if they have gone a step.
    fn follow(&mut self, player: Geodetic) {
        let gone = self
            .steps
            .back()
            .is_none_or(|last| last.to_ecef().distance(player.to_ecef()) >= STEP_EVERY_M);
        if gone {
            self.steps.push_back(player);
            if self.steps.len() > STEPS_MOST {
                self.steps.pop_front();
            }
        }
    }

    /// Goes `go_m` metres from `at` along the player's steps, and says where
    /// that is and which way they face, as east and north.
    fn step(&mut self, at: Geodetic, mut go_m: f64) -> (Geodetic, (f64, f64)) {
        let mut at = at;
        let mut faces = (0.0, 0.0);
        while let Some(next) = self.steps.front().copied() {
            let frame = LocalFrame::at(at);
            let local = frame.to_local(next.to_ecef());
            let (east, north) = (local.x, -local.z);
            let far = east.hypot(north);
            if far > 1e-6 {
                faces = (east / far, north / far);
            }
            if far > go_m {
                let share = go_m / far;
                let rise_m = (next.height_m - at.height_m) * share;
                at = offset(&frame, east * share, north * share, at.height_m + rise_m);
                break;
            }
            go_m -= far;
            at = next;
            self.steps.pop_front();
        }
        (at, faces)
    }
}

impl Person {
    /// Ends their agreement and sends them back to where they were going.
    fn is_let_go(&mut self) {
        self.hired = None;
        if matches!(self.composure, Composure::Calm | Composure::Fleeing { .. }) {
            self.composure = Composure::Returning;
        }
    }
}

impl Town {
    /// Someone hired by a player and near a place.
    fn along_near(&self, peer: PeerId, place: Geodetic) -> Option<&Person> {
        self.people
            .iter()
            .filter(|person| person.is_with(peer) && !person.composure.is_down())
            .map(|person| (person, apart(place, person.place)))
            .filter(|(_, (flat, up))| *flat <= TOLD_WITHIN_M && up.abs() <= TOLD_WITHIN_M)
            .min_by(|a, b| a.1.0.total_cmp(&b.1.0))
            .map(|(person, _)| person)
    }
}

impl Person {
    /// Whether they go with a player.
    pub(super) fn is_with(&self, peer: PeerId) -> bool {
        self.hired.as_ref().is_some_and(|hired| hired.by == peer)
    }
}

impl PlayServer {
    /// Has someone remember what a player did to them. Nobody goes on with
    /// a player who does them harm.
    pub(super) fn note_deed(&mut self, peer: PeerId, id: u64, deed: Deed) {
        if let Some(player) = self.players.get_mut(&peer) {
            player.regard.note(id, deed, &self.town.regard);
        }
        if matches!(deed, Deed::Harmed | Deed::Held)
            && let Some(person) = self.town.people.iter_mut().find(|person| person.id == id)
            && person.is_with(peer)
        {
            person.is_let_go();
        }
    }

    /// How someone takes a player.
    pub(super) fn stance(&self, player: &Player, id: u64) -> Stance {
        player.regard.stance(id, &self.town.regard)
    }

    /// The line of a talk that asks someone along, if anyone may be.
    pub(super) fn hire_line(&self, player: &Player, id: u64) -> Option<String> {
        if self.town.hire.enabled < 0.5 {
            return None;
        }
        let friend = self.stance(player, id) == Stance::Friend;
        Some(format!(
            "5 Come along and carry some things, for {}",
            money_text(self.town.hire.wage_cents(friend))
        ))
    }

    /// Asks someone to come along. Returns what they say.
    pub(super) fn ask_along(
        &mut self,
        peer: PeerId,
        id: u64,
        who: &Identity,
        context: &mut ServerContext<'_>,
    ) -> String {
        let rules = self.town.hire;
        let along = self.town.people.iter().filter(|p| p.is_with(peer)).count();
        let friend = self
            .players
            .get(&peer)
            .is_some_and(|player| self.stance(player, id) == Stance::Friend);
        let wage_cents = rules.wage_cents(friend);
        let Some(player) = self.players.get_mut(&peer) else {
            return String::new();
        };
        if along as f64 >= rules.most {
            return "You have company enough already.".to_owned();
        }
        if player.inventory.money_cents < wage_cents {
            return format!("For {} I would.", money_text(wage_cents));
        }
        let Some(person) = self.town.people.iter_mut().find(|person| person.id == id) else {
            return String::new();
        };
        if person.composure != Composure::Calm || person.crossing.is_some() {
            return "Not just now.".to_owned();
        }
        player.inventory.money_cents -= wage_cents;
        person.at_stop = None;
        person.hired = Some(Hired {
            by: peer,
            until_s: context.clock.simulated_seconds() + rules.minutes.max(0.0) * 60.0,
            steps: VecDeque::new(),
        });
        self.town.company_watch.hired += 1;
        context.ports.telemetry.log(
            Severity::Info,
            "play",
            &format!("a player hired someone for {}", money_text(wage_cents)),
        );
        format!(
            "{} Lead the way. I can take {:.0} kilos.",
            if who.traits.friendliness > 0.5 {
                "With pleasure."
            } else {
                "Fine."
            },
            rules.carries_kg.max(0.0)
        )
    }

    /// The use control by someone who is along: they are let go.
    pub(in crate::play::server) fn let_go_along(
        &mut self,
        peer: PeerId,
        context: &mut ServerContext<'_>,
    ) -> bool {
        let Some(player) = self.players.get(&peer).filter(|p| on_foot(p)) else {
            return false;
        };
        let Some(id) = self.town.along_near(peer, player.place).map(|p| p.id) else {
            return false;
        };
        let Some(person) = self.town.people.iter_mut().find(|person| person.id == id) else {
            return false;
        };
        person.is_let_go();
        let said = format!(
            "{}: {}",
            given(&person.identity),
            say(&person.identity, &Topic::Farewell)
        );
        if let Some(player) = self.players.get_mut(&peer) {
            player.said = Some((said, context.clock.simulated_seconds() + TOLD_FOR_S));
        }
        true
    }

    /// What the use control would do with someone who is along.
    pub(in crate::play::server) fn company_prompt(
        &self,
        peer: PeerId,
        player: &Player,
    ) -> Option<String> {
        if player.panel != Panel::Closed || !on_foot(player) {
            return None;
        }
        let person = self.town.along_near(peer, player.place)?;
        Some(format!(
            "Press E to tell {} you can manage from here",
            given(&person.identity)
        ))
    }

    /// One tick of the people who are along with players.
    pub(super) fn step_company(&mut self, dt: f64, context: &mut ServerContext<'_>) {
        let rules = self.town.hire;
        let now = context.clock.simulated_seconds();
        let mut told: Vec<(PeerId, String)> = Vec::new();
        self.ride_along(context);
        let mut places: Vec<PeerId> = Vec::new();
        let mut boards: Vec<usize> = Vec::new();
        for (index, person) in self.town.people.iter_mut().enumerate() {
            let Some(hired) = &mut person.hired else {
                continue;
            };
            let by = hired.by;
            let Some(player) = self.players.get(&by) else {
                person.is_let_go();
                continue;
            };
            let name = given(&person.identity);
            let (away_m, up_m) = apart(person.place, player.place);
            if now >= hired.until_s {
                told.push((by, format!("{name}: That was the time you paid for. Bye!")));
                person.is_let_go();
                continue;
            }
            if away_m > rules.loses_beyond_m.max(KEEPS_BEHIND_M) {
                told.push((by, format!("You left {name} behind.")));
                person.is_let_go();
                continue;
            }
            if on_foot(player) {
                hired.follow(player.place);
            }
            if person.composure.is_down() || person.composure.is_held() {
                continue;
            }
            // They stay by whoever pays them, whatever goes on around them.
            person.composure = Composure::Calm;
            person.crossing = None;
            if let Some(car) = player.driving.and_then(|index| self.cars.get(index))
                && car.place.to_ecef().distance(person.place.to_ecef()) <= GETS_IN_WITHIN_M
            {
                boards.push(index);
                continue;
            }
            let before_them = places.iter().filter(|other| **other == by).count();
            places.push(by);
            let keeps_m = KEEPS_BEHIND_M + NEXT_BEHIND_M * before_them as f64;
            let behind_m = away_m.max(up_m.abs());
            if on_foot(player) && behind_m <= keeps_m {
                continue;
            }
            let runs_m_s = rules.runs_m_s.max(person.walker.speed_m_s);
            let speed_m_s = if behind_m > RUNS_BEYOND_M {
                runs_m_s
            } else {
                person.walker.speed_m_s.max(f64::from(player.speed_m_s))
            };
            let pace = person.fighter.pace(&self.town.strike);
            let (at, faces) = hired.step(person.place, speed_m_s.min(runs_m_s) * pace * dt);
            person.place = at;
            if faces.0.hypot(faces.1) > 0.5 {
                person.heading_rad = faces.0.atan2(faces.1);
            }
            if let Some(transform) = context.world.get_mut::<Transform>(person.entity) {
                *transform = Self::person_transform(person.place, person.heading_rad);
            }
        }
        for index in boards.into_iter().rev() {
            let person = self.town.people.remove(index);
            let Some(by) = person.hired.as_ref().map(|hired| hired.by) else {
                self.town.people.push(person);
                continue;
            };
            if let Some(appearance) = context.world.get_mut::<Appearance>(person.entity) {
                *appearance = Appearance::Hidden;
            }
            self.town.passengers.push(Passenger { person, by });
        }
        for (peer, said) in told {
            if let Some(player) = self.players.get_mut(&peer) {
                player.said = Some((said, now + TOLD_FOR_S));
            }
        }
        for (peer, player) in &mut self.players {
            let with_them = |person: &Person| person.is_with(*peer);
            let along = self.town.people.iter().filter(|p| with_them(p)).count()
                + self
                    .town
                    .passengers
                    .iter()
                    .filter(|p| p.by == *peer)
                    .count();
            let helped_kg = along as f64 * rules.carries_kg.max(0.0);
            player.inventory.capacity_kg = self.town.economy.carry_kg + helped_kg;
            // What the hired carry weighs on them.
            player.bag_pace = self.haul.rules.pace_with_bag(
                player.inventory.mass_kg(&self.town.catalogue) - helped_kg,
                self.town.economy.carry_kg,
            );
            player.regard.pass(dt, &self.town.regard);
        }
        self.watch_company(context);
    }

    /// Those who sit in cars go where the cars go, and get out when the
    /// player does.
    fn ride_along(&mut self, context: &mut ServerContext<'_>) {
        for mut passenger in std::mem::take(&mut self.town.passengers) {
            let player = self.players.get(&passenger.by);
            let car = player
                .and_then(|player| player.driving)
                .and_then(|index| self.cars.get(index));
            if let Some(car) = car {
                passenger.person.place = car.place;
                self.town.passengers.push(passenger);
                continue;
            }
            let mut person = passenger.person;
            if let Some(player) = player {
                // Behind the player along the side of the car, clear of it.
                let heading_rad = player.character.facing_rad;
                let (east, north) = heading_rad.sin_cos();
                person.place = offset(
                    &LocalFrame::at(player.place),
                    -east * GETS_OUT_BEHIND_M,
                    -north * GETS_OUT_BEHIND_M,
                    player.place.height_m,
                );
                person.heading_rad = heading_rad;
            } else {
                person.is_let_go();
                person.place.height_m = self
                    .ground
                    .surface_m(
                        person.place.latitude_rad,
                        person.place.longitude_rad,
                        person.place.height_m,
                    )
                    .unwrap_or(person.place.height_m);
            }
            if let Some(hired) = &mut person.hired {
                hired.steps.clear();
            }
            person.trail = super::Trail::default();
            if let Some(transform) = context.world.get_mut::<Transform>(person.entity) {
                *transform = Self::person_transform(person.place, person.heading_rad);
            }
            if let Some(appearance) = context.world.get_mut::<Appearance>(person.entity) {
                *appearance = on_the_street(person.id, self.town.person_size);
            }
            self.town.people.push(person);
        }
    }

    /// Writes down who is along, for checks and tools.
    fn watch_company(&mut self, context: &mut ServerContext<'_>) {
        let count = |stance: Stance| {
            self.players
                .values()
                .flat_map(|player| player.regard.all().map(move |(id, _)| (player, id)))
                .filter(|(player, id)| self.stance(player, *id) == stance)
                .count()
        };
        let (wary, friends) = (count(Stance::Wary), count(Stance::Friend));
        let watch = &mut self.town.company_watch;
        (watch.wary, watch.friends) = (wary, friends);
        watch.in_cars = self.town.passengers.len();
        watch.along = self
            .town
            .people
            .iter()
            .filter(|person| person.hired.is_some())
            .map(|person| person.place)
            .collect();
        context.world.insert_resource(watch.clone());
    }
}

/// Whether a player walks, and is nowhere else than on their own feet.
fn on_foot(player: &Player) -> bool {
    player.driving.is_none()
        && player.riding.is_none()
        && player.air.is_none()
        && player.seat.is_none()
        && player.berth.is_none()
        && player.bus.is_none()
        && player.character.mode == Mode::OnFoot
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn whoever_is_along_goes_where_the_player_went_and_not_straight_there() {
        let start = Geodetic::from_degrees(34.0, -118.5, 10.0);
        let frame = LocalFrame::at(start);
        let mut hired = Hired {
            by: PeerId(1),
            until_s: 60.0,
            steps: VecDeque::new(),
        };
        // Ten metres east, up a step, then ten metres north.
        for step in 0..=20 {
            hired.follow(offset(&frame, f64::from(step) * 0.5, 0.0, 10.0));
        }
        for step in 0..=20 {
            hired.follow(offset(&frame, 10.0, f64::from(step) * 0.5, 11.0));
        }
        let mut at = start;
        let mut corner_m = f64::INFINITY;
        for _ in 0..200 {
            let (next, _) = hired.step(at, 0.1);
            assert!(at.to_ecef().distance(next.to_ecef()) < 1.1);
            at = next;
            let corner = offset(&frame, 10.0, 0.0, 10.5);
            corner_m = corner_m.min(at.to_ecef().distance(corner.to_ecef()));
        }
        assert!(corner_m < 1.0, "{corner_m}");
        let local = frame.to_local(at.to_ecef());
        assert!(
            (local.x - 10.0).abs() < 0.1 && (-local.z - 9.6).abs() < 1.0,
            "{local:?}"
        );
        assert!((at.height_m - 11.0).abs() < 1e-6);
    }
}
