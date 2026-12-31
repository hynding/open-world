//! The townspeople on a big wheel: who sits in which car, and who gets off and on.
//!
//! The operator stops the wheel for them now and then. Who sits where is told in one number,
//! so that everybody sees the same people, those who come later too.

use crate::{BigWheel, WheelRules};
use ow_math::SeededRng;

/// How many parties are told apart, by a number from 1. Those with an even number are two people,
/// the others one.
const PARTIES: u8 = 7;
/// How many bits a party takes, and how many cars at most have any: what is left over in 64 bits
/// holds the party that waits.
const PARTY_BITS: u32 = 3;
const CARS_MOST: usize = 20;
/// How long it takes the last of them to walk away once a car has stopped, in seconds.
const CHANGE_S: f64 = 9.0;
/// What the seeds of the wheels differ by from what else is drawn by lot.
const SALT: u64 = 0x5_7EE1;

/// A car that has stopped for townspeople.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct PartyChange {
    /// Which car.
    pub car: u8,
    /// The party that got off, 0 for none.
    pub off: u8,
    /// How long ago it stopped, in seconds.
    pub since_s: f32,
}

/// The townspeople on a wheel, enough for another computer to show them.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct WheelParties {
    /// Three bits for each of 20 cars, and three for whoever waits for the next one.
    pub packed: u64,
    /// The car that changes its people or has just done so.
    pub change: Option<PartyChange>,
}

impl WheelParties {
    fn at(self, place: usize) -> u8 {
        (self.packed >> (place as u32 * PARTY_BITS)) as u8 & PARTIES
    }

    fn put(&mut self, place: usize, party: u8) {
        let shift = place as u32 * PARTY_BITS;
        self.packed &= !(u64::from(PARTIES) << shift);
        self.packed |= u64::from(party & PARTIES) << shift;
    }

    /// The party in a car, by its number, 0 for none.
    pub fn in_car(self, car: usize) -> u8 {
        if car < CARS_MOST { self.at(car) } else { 0 }
    }

    /// The party that waits at the foot, 0 for none.
    pub fn waiting(self) -> u8 {
        self.at(CARS_MOST)
    }

    /// How many people a party is.
    pub fn people(party: u8) -> usize {
        match party {
            0 => 0,
            party if party.is_multiple_of(2) => 2,
            _ => 1,
        }
    }

    /// The same some seconds later.
    pub(crate) fn after(mut self, seconds: f64) -> Self {
        if let Some(change) = &mut self.change {
            change.since_s = (change.since_s + seconds as f32).max(0.0);
        }
        self
    }
}

/// How the operator looks after the townspeople of a wheel.
#[derive(Debug, Clone, PartialEq, Default)]
pub(crate) struct Operator {
    /// The car stopped for townspeople next.
    stops_for: Option<usize>,
    /// How long until the next stop, in seconds.
    next_in_s: f64,
    /// How long each car has had its party, in seconds.
    rode_s: Vec<f64>,
    /// How many have been drawn by lot.
    drawn: u64,
    /// Whether the wheel has its first people.
    has_begun: bool,
}

impl Operator {
    /// A lot, 0 to 1.
    fn draw(&mut self) -> f64 {
        self.drawn += 1;
        SeededRng::new(SALT ^ self.drawn).next_f64()
    }

    /// The next party to come.
    fn party(&mut self) -> u8 {
        1 + ((self.draw() * f64::from(PARTIES)) as u8).min(PARTIES - 1)
    }
}

impl BigWheel {
    /// Whether a car is not to be given to a player: townspeople sit in it, or it is about to
    /// be theirs.
    pub fn is_townspeoples(&self, car: usize) -> bool {
        self.state().parties.in_car(car) != 0 || self.operator.stops_for == Some(car)
    }

    /// Lets townspeople off and on for `dt_s` seconds, with so large a `share` of the cars
    /// theirs, 0 to 1. `stopped` is the car that has just stopped at the bottom, and
    /// `is_players` says which cars are kept for players. While a player waits for a car to
    /// come down, `is_busy`, it is stopped for nobody else.
    pub fn serve_townspeople(
        &mut self,
        dt_s: f64,
        rules: &WheelRules,
        share: f32,
        stopped: Option<usize>,
        is_busy: bool,
        is_players: impl Fn(usize) -> bool,
    ) {
        let cars = self.shape().cars.min(CARS_MOST);
        let share = f64::from(share) * rules.townspeople_share.clamp(0.0, 1.0);
        let mut parties = self.state().parties.after(dt_s);
        if parties
            .change
            .is_some_and(|change| f64::from(change.since_s) > CHANGE_S)
        {
            parties.change = None;
        }
        self.operator.rode_s.resize(cars, 0.0);
        for rode_s in &mut self.operator.rode_s {
            *rode_s += dt_s;
        }
        if !self.operator.has_begun {
            self.operator.has_begun = true;
            for car in (0..cars).filter(|car| !is_players(*car)) {
                if self.operator.draw() < share {
                    let party = self.operator.party();
                    parties.put(car, party);
                }
                // As if they had got on one after the other.
                self.operator.rode_s[car] = self.operator.draw() * rules.ride_s;
            }
            self.operator.next_in_s = rules.stops_every_s;
        }
        let taken = |parties: WheelParties| (0..cars).filter(move |car| parties.in_car(*car) != 0);
        let wanted = (cars as f64 * share).round() as usize;
        if wanted == 0 {
            parties.put(CARS_MOST, 0);
        } else if parties.waiting() == 0 && parties.change.is_none() {
            let party = self.operator.party();
            parties.put(CARS_MOST, party);
        }
        if let Some(car) = stopped.filter(|car| self.operator.stops_for == Some(*car)) {
            self.operator.stops_for = None;
            let off = parties.in_car(car);
            let others = taken(parties).filter(|other| *other != car).count();
            let on = if others < wanted && !is_players(car) {
                parties.waiting()
            } else {
                0
            };
            parties.put(car, on);
            if on != 0 {
                parties.put(CARS_MOST, 0);
            }
            self.operator.rode_s[car] = 0.0;
            parties.change = Some(PartyChange {
                car: car as u8,
                off,
                since_s: 0.0,
            });
        }
        self.state_mut().parties = parties;
        self.operator.next_in_s -= dt_s;
        let is_free = self.operator.stops_for.is_none() && !is_busy && self.state().powered;
        if rules.enabled < 0.5 || !is_free || self.operator.next_in_s > 0.0 {
            return;
        }
        let count = taken(parties).count();
        let is_wanted = |car: usize| {
            let has_people = parties.in_car(car) != 0;
            let has_ridden = self
                .operator
                .rode_s
                .get(car)
                .is_some_and(|s| *s >= rules.ride_s);
            car < cars
                && !is_players(car)
                && match has_people {
                    true => has_ridden || count > wanted,
                    false => count < wanted && parties.waiting() != 0,
                }
        };
        if !(0..cars).any(is_wanted) {
            return;
        }
        if let Some(car) = self.next_car(rules, |car| !is_wanted(car)) {
            self.operator.stops_for = Some(car);
            self.operator.next_in_s = rules.stops_every_s;
            self.call(car);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::WheelShape;

    const DT: f64 = 1.0 / 60.0;

    fn run(wheel: &mut BigWheel, share: f32, seconds: f64, mut each: impl FnMut(&BigWheel)) {
        let rules = WheelRules::default();
        for _ in 0..(seconds / DT) as usize {
            let stopped = wheel.step(DT, &rules, true);
            wheel.serve_townspeople(DT, &rules, share, stopped, false, |car| car == 4);
            each(wheel);
        }
    }

    fn taken(wheel: &BigWheel) -> usize {
        let parties = wheel.state().parties;
        (0..20).filter(|car| parties.in_car(*car) != 0).count()
    }

    #[test]
    fn people_get_on_and_off_only_at_the_bottom() {
        let mut wheel = BigWheel::new(WheelShape::default());
        run(&mut wheel, 0.6, 1.0, |_| {});
        assert!((6..=17).contains(&taken(&wheel)), "{}", taken(&wheel));
        let mut before = wheel.state().parties;
        let mut changes = 0;
        run(&mut wheel, 0.6, 1_200.0, |wheel| {
            let now = wheel.state().parties;
            for car in (0..20).filter(|car| now.in_car(*car) != before.in_car(*car)) {
                assert_eq!(wheel.held_car(), Some(car));
                changes += 1;
            }
            assert_eq!(now.in_car(4), 0, "a car of a player has other people in it");
            before = now;
        });
        assert!(changes > 20, "{changes}");
        assert!((10..=13).contains(&taken(&wheel)), "{}", taken(&wheel));
    }

    #[test]
    fn at_night_the_last_get_off_and_nobody_waits() {
        let mut wheel = BigWheel::new(WheelShape::default());
        run(&mut wheel, 0.6, 1.0, |_| {});
        run(&mut wheel, 0.0, 900.0, |_| {});
        assert_eq!(wheel.state().parties.packed, 0);
    }

    #[test]
    fn a_party_is_one_or_two() {
        assert_eq!([0, 1, 2, 7].map(WheelParties::people), [0, 1, 2, 1]);
    }
}
