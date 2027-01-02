//! Those whom a mission has the players bring somewhere safely: whoever is after them, and what
//! frightens them on the way.

use super::{Does, TOLD_FOR_S, apart};
use crate::ServerContext;
use crate::play::server::PlayServer;
use ow_geo::Geodetic;
use ow_sound::NoiseKind;
use std::collections::{BTreeMap, BTreeSet};

/// How much of the way at which somebody frightens another they come up to them, as a share.
const COMES_UP_TO: f64 = 0.6;
/// How many times as far as that they have to be for the other to take heart again.
const LEAVES_ALONE: f64 = 4.0;
/// How fast whoever is after somebody turns to them, in radians per second.
const TURNS_TO_RAD_S: f64 = 4.0;
/// How often they are heard, in seconds.
const SPEAKS_EVERY_S: f64 = 2.5;
/// How fast a vehicle gets faster or slower with nothing wrong, in metres per second squared:
/// a little more than tyres hold.
const SMOOTH_M_S2: f64 = 12.0;

/// How fast somebody of a cast is carried along who sits in a vehicle, in metres per second, if
/// they do.
pub(super) type Ride = Option<f64>;

/// How hard a knock is, in metres per second, that a vehicle gets that was this fast a moment
/// ago and is so fast now. What its engine and its brakes do is none.
fn knock_m_s(was_m_s: f64, now_m_s: f64, dt: f64) -> f64 {
    ((now_m_s - was_m_s).abs() - SMOOTH_M_S2 * dt).max(0.0)
}

impl PlayServer {
    /// Where everybody who is after somebody goes, by their number, and how near they come to
    /// them, in metres.
    pub(super) fn menaced(&self) -> BTreeMap<u64, (Geodetic, f64)> {
        let within_m = self.missions.rules.frightens_within_m * COMES_UP_TO;
        let mut menaced = BTreeMap::new();
        for offer in &self.missions.offers {
            for role in &offer.cast {
                let Does::Menaces(whom) = role.does else {
                    continue;
                };
                if let Some(spot) = offer.cast.get(whom).and_then(|it| it.spot) {
                    menaced.insert(role.id, (spot.at, within_m));
                }
            }
        }
        menaced
    }

    /// Has those who are after somebody frighten them where they are near, and give up when
    /// they are knocked down or held, and those on the way take heart again where nobody is by
    /// them. Returns the numbers of those whom it is no offence to stop.
    pub(super) fn step_escorts(
        &mut self,
        dt: f64,
        context: &mut ServerContext<'_>,
    ) -> BTreeSet<u64> {
        let rules = self.missions.rules;
        let mut blameless = BTreeSet::new();
        for index in 0..self.missions.offers.len() {
            let Some(offer) = self.missions.offers.get(index) else {
                continue;
            };
            let Some((lead, runner)) = self.run_by(offer) else {
                continue;
            };
            // With how much heart each is left.
            let escorted: BTreeMap<usize, f64> = (runner.escorted().into_iter())
                .map(|member| (member, runner.heart(member)))
                .collect();
            let after: Vec<(usize, usize, bool)> = (offer.cast.iter().enumerate())
                .filter_map(|(member, role)| match role.does {
                    Does::Menaces(whom) => Some((member, whom, runner.menaces(member).is_some())),
                    _ => None,
                })
                .collect();
            let mut alone = escorted.clone();
            for (member, whom, goes_on) in after {
                let Some(offer) = self.missions.offers.get(index) else {
                    continue;
                };
                let (Some(role), Some(other)) = (offer.cast.get(member), offer.cast.get(whom))
                else {
                    continue;
                };
                let id = role.id;
                blameless.insert(id);
                let is_aboard = self.town.passengers.iter().any(|it| it.is(other.id));
                let whom_at = other.spot.map(|it| it.at);
                let Some(person) = self.town.somebody(id) else {
                    continue;
                };
                let is_stopped = person.composure.is_down() || person.composure.is_held();
                if is_stopped || !goes_on {
                    // That is enough for them: they go as soon as they can stand.
                    person.is_let_go();
                    if let Some(role) = (self.missions.offers.get_mut(index))
                        .and_then(|offer| offer.cast.get_mut(member))
                    {
                        role.does = Does::Stands;
                        role.spot = None;
                    }
                    if let Some(runner) = self.runner_of(lead) {
                        runner.rout(member);
                    }
                    continue;
                }
                let Some(whom_at) = whom_at else {
                    continue;
                };
                let (away_m, up_m) = apart(person.place, whom_at);
                let away_m = away_m.max(up_m.abs());
                if away_m <= rules.frightens_within_m * LEAVES_ALONE {
                    alone.remove(&whom);
                }
                // Nobody gets at whoever sits in a vehicle.
                if is_aboard || away_m > rules.frightens_within_m {
                    continue;
                }
                person.turn_toward(whom_at, TURNS_TO_RAD_S * dt, context.world);
                let from = person.place.to_ecef();
                let role = (self.missions.offers.get_mut(index))
                    .and_then(|offer| offer.cast.get_mut(member));
                let speaks = role.is_some_and(|role| {
                    role.strikes_s -= dt;
                    let speaks = role.strikes_s <= 0.0;
                    if speaks {
                        role.strikes_s = SPEAKS_EVERY_S;
                    }
                    speaks
                });
                if speaks {
                    self.noise.make(NoiseKind::Says, from, 0.0);
                }
                if let Some(runner) = self.runner_of(lead) {
                    runner.frighten(whom, dt / rules.frightens_in_s.max(0.1));
                }
            }
            if let Some(runner) = self.runner_of(lead) {
                for member in alone.keys() {
                    runner.calm(*member, dt / rules.takes_heart_in_s.max(0.1));
                }
            }
            self.feel_knocks(index, &escorted, dt, context.clock.simulated_seconds());
        }
        blameless
    }

    /// Has those who are brought somewhere in a vehicle feel how it is driven.
    fn feel_knocks(
        &mut self,
        index: usize,
        escorted: &BTreeMap<usize, f64>,
        dt: f64,
        seconds: f64,
    ) {
        let rules = self.missions.rules;
        let Some(offer) = self.missions.offers.get(index) else {
            return;
        };
        let Some((lead, _)) = self.run_by(offer) else {
            return;
        };
        for member in escorted.keys() {
            let offer = self.missions.offers.get(index);
            let Some(role) = offer.and_then(|offer| offer.cast.get(*member)) else {
                continue;
            };
            let (id, was) = (role.id, role.ride);
            let by = self.town.passengers.iter().find(|it| it.is(id));
            let by = by.map_or(lead, super::super::company::Passenger::by);
            let is_aboard = self.town.passengers.iter().any(|it| it.is(id));
            let now = self.players.get(&by).filter(|_| is_aboard).map(|player| {
                let car = player.driving.and_then(|index| self.cars.get(index));
                f64::from(car.map_or(player.speed_m_s, |car| car.car.speed_m_s))
            });
            let offer = self.missions.offers.get_mut(index);
            if let Some(role) = offer.and_then(|offer| offer.cast.get_mut(*member)) {
                role.ride = now;
            }
            let (Some(was), Some(now)) = (was, now) else {
                continue;
            };
            let too_hard_m_s = knock_m_s(was, now, dt) - rules.knock_from_m_s;
            if too_hard_m_s <= 0.0 {
                continue;
            }
            let share = too_hard_m_s / rules.knock_all_m_s.max(0.1);
            if let Some(runner) = self.runner_of(lead) {
                runner.frighten(*member, share);
            }
            let offer = self.missions.offers.get(index);
            let name = offer
                .and_then(|offer| offer.scenario.plot.cast.get(*member))
                .map_or_else(String::new, |it| it.name.clone());
            if let Some(player) = self.players.get_mut(&by) {
                let words = format!("{name}: Careful! Please drive more gently.");
                player.said = Some((words, seconds + TOLD_FOR_S));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn braking_hard_is_no_knock_and_a_wall_is_one() {
        let dt = 1.0 / 60.0;
        assert_eq!(knock_m_s(20.0, 20.0 - 9.0 * dt, dt), 0.0);
        assert!(knock_m_s(15.0, 2.0, dt) > 12.0);
    }
}
