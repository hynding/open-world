//! People who get out of a car they have parked and walk on, and those who walk to a parked
//! car and get in.

use super::parties::Party;
use super::riders::AtStop;
use super::{Town, apart};
use crate::play::GroundTiles;
use crate::play::server::kerb::PlaceKey;
use ow_entity::World;
use ow_geo::Geodetic;
use ow_math::SeededRng;
use ow_port_physics::PhysicsPort;

/// How near the back of a parked car somebody walks by who is going to it, in metres.
const TO_CAR_WITHIN_M: f64 = 9.0;
/// One in so many of the people on the streets has a car standing somewhere.
const DRIVERS_ONE_IN: u64 = 2;

/// On the way round a parked car.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct RoundCar {
    /// The places they go to in turn, and how many of them they have come to.
    ways: [Geodetic; 3],
    been: usize,
    /// The car they are to get into, if they are.
    to: Option<PlaceKey>,
}

impl RoundCar {
    /// Where they go now; nowhere once they are round.
    pub(super) fn next(&self) -> Option<Geodetic> {
        self.ways.get(self.been).copied()
    }

    /// The same for somebody who has come to the next place.
    pub(super) fn onward(self) -> Self {
        Self {
            been: self.been + 1,
            ..self
        }
    }

    /// Whether they are to get into it.
    pub(super) fn gets_in(&self) -> bool {
        self.to.is_some()
    }
}

impl Town {
    /// Has somebody get out of a car that has come to stand and walk round it by `ways`, the
    /// first beside its door, and on along the street.
    pub(in crate::play::server) fn gets_out(
        &mut self,
        id: u64,
        ways: [Geodetic; 3],
        heading_rad: f64,
        ground: &GroundTiles,
        world: &mut World,
    ) {
        if self.people.iter().any(|person| person.id == id) {
            return;
        }
        let [door, ..] = ways;
        let mut person = self.someone_at(id, door, heading_rad, world);
        person.at_stop = Some(AtStop::Round(RoundCar {
            ways,
            been: 1,
            to: None,
        }));
        person.stand_on(ground);
        person.show(world);
        self.people.push(person);
        if let Some(group) = self.groups.out_with(&self.daily, id) {
            self.bring_company(id, Party::out_of(group, door), world);
        }
    }

    /// Has somebody who walks by one of these parked cars, each with the ways round it from
    /// its door, go and get in. Returns whether anybody does.
    pub(in crate::play::server) fn sends_to_a_car(
        &mut self,
        cars: &[(PlaceKey, [Geodetic; 3])],
    ) -> bool {
        let is_driver = |id: u64| SeededRng::new(id).next_u64().is_multiple_of(DRIVERS_ONE_IN);
        let has_done = |person: &super::Person, at: Geodetic| {
            // Whoever has just got off or out of something here walks on first.
            person
                .done_with
                .is_some_and(|been| apart(been, at).0 < TO_CAR_WITHIN_M * 4.0)
        };
        for person in &mut self.people {
            if !person.is_free() || person.home.is_some() || !is_driver(person.id) {
                continue;
            }
            let here = person.place;
            let near = cars
                .iter()
                .map(|(key, ways)| (apart(here, ways[2]), key, ways))
                .filter(|((away_m, up_m), ..)| *away_m < TO_CAR_WITHIN_M && up_m.abs() < 2.0)
                .min_by(|a, b| a.0.0.total_cmp(&b.0.0));
            if let Some((_, key, [door, street, kerb])) = near
                && !has_done(person, *kerb)
            {
                person.at_stop = Some(AtStop::Round(RoundCar {
                    ways: [*kerb, *street, *door],
                    been: 0,
                    to: Some(*key),
                }));
                return true;
            }
        }
        false
    }

    /// Those who stand at the door of the car they are to get into, each by their number.
    pub(in crate::play::server) fn at_their_cars(&self) -> Vec<(u64, PlaceKey)> {
        let at_door = self
            .people
            .iter()
            .filter_map(|person| match person.at_stop {
                Some(AtStop::Round(round)) if round.next().is_none() => {
                    Some((person.id, round.to?))
                }
                _ => None,
            });
        at_door.collect()
    }

    /// Has somebody get into a car with those who are out with them, or walk on if it
    /// `has_gone`.
    pub(in crate::play::server) fn gets_in(
        &mut self,
        id: u64,
        has_gone: bool,
        world: &mut World,
        physics: &mut dyn PhysicsPort,
    ) {
        let Some(index) = self.people.iter().position(|person| person.id == id) else {
            return;
        };
        if has_gone {
            if let Some(person) = self.people.get_mut(index) {
                person.at_stop = Some(AtStop::Leaving);
            }
            return;
        }
        let mut person = self.people.remove(index);
        self.goes_home(&mut person, world, physics);
        let (with, rest): (Vec<_>, Vec<_>) = std::mem::take(&mut self.people)
            .into_iter()
            .partition(|other| other.beside() == Some(id));
        self.people = rest;
        for mut other in with {
            self.goes_home(&mut other, world, physics);
        }
    }
}
