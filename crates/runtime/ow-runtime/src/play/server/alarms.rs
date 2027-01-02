//! The alarms of parked cars.
//!
//! Some of the cars at the kerb have an alarm. It goes off when somebody takes the car or runs
//! into it: the horn sounds again and again and all its signals flash for a while. Whoever
//! drives off in one is heard by somebody, even where nobody sees them. Stooping by such a car,
//! or down to its wires at the wheel, stops it. Which cars have one follows from the car, and
//! how many and how long they sound is in the `alarm` rules.

use super::haul::TOLD_FOR_S;
use super::town::apart;
use super::{CAR_REACH_M, PlayServer, Player};
use crate::ServerContext;
use ow_geo::Geodetic;
use ow_math::SeededRng;
use ow_port_net::PeerId;
use ow_port_telemetry::Severity;
use ow_rules::rule_struct;
use ow_session::{MAX_SIGNALS, NetId, Signal};
use ow_sound::NoiseKind;
use ow_vehicles::CarKind;

/// Sets the draw of which cars have an alarm apart from the others made from the same number.
const ALARM_SALT: u64 = 0x616c_6172_6d00_0001;
/// How near a car has to be for somebody to be told that its signals flash, in metres.
const TOLD_WITHIN_M: f64 = 120.0;

rule_struct! {
    /// How the alarms of parked cars go.
    pub struct AlarmRules under "alarm" {
        /// The share of the cars at the kerb that have one, 0 to 1.
        share: 0.35,
        /// How long one sounds, in seconds.
        sounds_s: 20.0,
        /// How long it is from one sounding of the horn to the next, in seconds.
        every_s: 0.8,
    }
}

/// One that sounds.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Sounding {
    /// The number of the car among those of the players, and what it is known as.
    index: usize,
    net_id: NetId,
    /// How much longer it sounds, and how long until the horn does again, in seconds.
    left_s: f64,
    next_s: f64,
}

/// The alarms of parked cars.
#[derive(Debug, Default)]
pub(super) struct Alarms {
    pub(super) rules: AlarmRules,
    sounding: Vec<Sounding>,
}

impl Alarms {
    /// Whether the car made from a number has one.
    pub(super) fn has_one(&self, seed: u64) -> bool {
        SeededRng::new(seed ^ ALARM_SALT).next_f64() < self.rules.share
    }
}

impl PlayServer {
    /// Has the alarm of a car go off, if the number it is made from says it has one. Returns
    /// whether it has.
    pub(super) fn set_off_alarm(
        &mut self,
        index: usize,
        seed: u64,
        context: &mut ServerContext<'_>,
    ) -> bool {
        let Some(unit) = self.cars.get(index).filter(|unit| !unit.gone) else {
            return false;
        };
        if matches!(unit.kind, CarKind::Trailer | CarKind::GolfCart) {
            return false;
        }
        if !self.alarms.has_one(seed) || self.alarms.rules.sounds_s <= 0.0 {
            return false;
        }
        let net_id = unit.net_id;
        self.alarms.sounding.retain(|it| it.net_id != net_id);
        self.alarms.sounding.push(Sounding {
            index,
            net_id,
            left_s: self.alarms.rules.sounds_s,
            next_s: 0.0,
        });
        context.ports.telemetry.log(
            Severity::Info,
            "play",
            &format!(
                "the alarm of a parked car goes off at {:.6}, {:.6}",
                unit.place.latitude_deg(),
                unit.place.longitude_deg()
            ),
        );
        true
    }

    /// Which of the alarms that sound a player can stop: that of the car they are at the wheel
    /// of, or of the nearest within reach of their free hands.
    fn alarm_near(&self, player: &Player) -> Option<usize> {
        if self.alarms.sounding.is_empty() || !player.character.is_alive() {
            return None;
        }
        if let Some(driven) = player.driving {
            return self.alarms.sounding.iter().position(|it| {
                let unit = self.cars.get(it.index);
                it.index == driven && unit.is_some_and(|unit| unit.net_id == it.net_id)
            });
        }
        if !Self::has_hands_free(player) {
            return None;
        }
        let here = player.place.to_ecef();
        self.alarms
            .sounding
            .iter()
            .enumerate()
            .filter_map(|(number, it)| {
                let unit = self.cars.get(it.index)?;
                let away_m = unit.away_m(here);
                let reached = !unit.gone && unit.net_id == it.net_id && away_m <= CAR_REACH_M;
                reached.then_some((number, away_m))
            })
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(number, _)| number)
    }

    /// Whether a player stands by a car whose alarm they can stop.
    pub(super) fn can_stop_alarm(&self, player: &Player) -> bool {
        self.alarm_near(player).is_some()
    }

    /// Stops the alarm that a player can reach. Returns false when none sounds there.
    pub(super) fn stop_alarm(&mut self, peer: PeerId, context: &mut ServerContext<'_>) -> bool {
        let near = self.players.get(&peer).and_then(|it| self.alarm_near(it));
        let Some(number) = near else {
            return false;
        };
        let stopped = self.alarms.sounding.swap_remove(number);
        if let Some(unit) = self.cars.get(stopped.index) {
            self.noise
                .make(NoiseKind::AlarmOff, unit.place.to_ecef(), 0.0);
        }
        context.ports.telemetry.log(
            Severity::Info,
            "play",
            "somebody stopped the alarm of a car",
        );
        let until = context.clock.simulated_seconds() + TOLD_FOR_S;
        if let Some(player) = self.players.get_mut(&peer) {
            player.said = Some(("You stop the car's alarm.".to_owned(), until));
        }
        true
    }

    /// Lets the alarms sound for `dt` more seconds.
    pub(super) fn step_alarms(&mut self, dt: f64) {
        let every_s = self.alarms.rules.every_s.max(0.1);
        let (cars, noise) = (&self.cars, &mut self.noise);
        self.alarms.sounding.retain_mut(|it| {
            it.left_s -= dt;
            it.next_s -= dt;
            let car = cars
                .get(it.index)
                .filter(|unit| !unit.gone && unit.net_id == it.net_id);
            let Some(unit) = car.filter(|_| it.left_s > 0.0) else {
                return false;
            };
            if it.next_s <= 0.0 {
                it.next_s = every_s;
                noise.make(NoiseKind::Horn, unit.place.to_ecef(), 0.0);
            }
            true
        });
    }

    /// The signals that flash near a place: those of cars whose alarm sounds, and then those
    /// of `others`, as many as a player is told of.
    pub(super) fn with_alarms(&self, place: Geodetic, others: Vec<Signal>) -> Vec<Signal> {
        let near = self.alarms.sounding.iter().filter(|it| {
            let unit = self.cars.get(it.index);
            unit.is_some_and(|unit| apart(unit.place, place).0 <= TOLD_WITHIN_M)
        });
        let mut all: Vec<Signal> = near
            .flat_map(|it| {
                [false, true].map(|to_right| Signal {
                    id: it.net_id,
                    to_right,
                })
            })
            .chain(others)
            .collect();
        all.truncate(MAX_SIGNALS);
        all
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn as_many_cars_have_an_alarm_as_the_rules_say() {
        let mut alarms = Alarms::default();
        let count = |alarms: &Alarms| (0..1_000).filter(|seed| alarms.has_one(*seed)).count();
        assert!((300..400).contains(&count(&alarms)), "{}", count(&alarms));
        alarms.rules.share = 0.0;
        assert_eq!(count(&alarms), 0);
        alarms.rules.share = 1.0;
        assert_eq!(count(&alarms), 1_000);
    }
}
