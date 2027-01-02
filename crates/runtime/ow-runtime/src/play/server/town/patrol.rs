//! Police cars on patrol, and what they stop players for.
//!
//! A few of the cars in traffic are police cars that drive as everybody else does. A player
//! who drives much faster than the road is meant for, or over a red light, within sight of
//! one of them is followed by that very car, with its siren on, and told to pull over.
//! Where no police car sees it nothing comes of it. Whoever is timed in a challenge is let be.
//! How many there are and what they mind is in the `law` rules.

use super::apart;
use super::lookout::SEEN_IN_CAR_M;
use crate::ServerContext;
use crate::play::server::PlayServer;
use ow_agents::{Offence, Standing};
use ow_geo::{Geodetic, TileId};
use ow_port_net::PeerId;
use ow_port_telemetry::Severity;
use std::collections::BTreeMap;

/// How often it is looked how players drive, in ticks.
const LOOKS_EVERY_TICKS: u64 = 6;
/// How high over the road the eyes of an officer at the wheel are, in metres.
const EYES_M: f64 = 1.3;
/// How long after somebody drove too fast it is minded again, in seconds.
const MINDS_AGAIN_AFTER_S: f64 = 20.0;
/// How long a player is told why they are to stop, in seconds.
const TOLD_FOR_S: f64 = 8.0;

/// Of those who saw it, how many are asked whether they can turn to a player.
const ASKED_MOST: usize = 4;

/// How a player at the wheel drives.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(super) struct Driven {
    /// The road they are on, as its tile, its number there and which way they go, and how far
    /// they had to the stop line of its lights, in metres.
    before: Option<((TileId, usize, bool), f64)>,
    /// How long they have driven too fast, in seconds.
    fast_s: f64,
    /// The second of play from which they are minded again.
    again_s: f64,
}

impl PlayServer {
    /// Has the police on patrol mind how players drive.
    pub(super) fn step_patrols(&mut self, context: &mut ServerContext<'_>) {
        let rules = self.town.law;
        self.traffic.patrol_share = if rules.enabled < 0.5 || rules.cars < 0.5 {
            0.0
        } else {
            rules.patrol_share
        };
        let tick = context.clock.tick().0;
        if !tick.is_multiple_of(LOOKS_EVERY_TICKS) {
            return;
        }
        let dt = LOOKS_EVERY_TICKS as f64 * context.clock.step_seconds();
        let now = context.clock.simulated_seconds();
        let mut driven = BTreeMap::new();
        let mut seen = Vec::new();
        for (peer, player) in &self.players {
            let Some(unit) = player.driving.and_then(|index| self.cars.get(index)) else {
                continue;
            };
            let mut how = self.town.driven.get(peer).copied().unwrap_or_default();
            let speed_m_s = f64::from(unit.car.speed_m_s);
            let road = self
                .traffic
                .road_under((unit.place, unit.heading_rad), now)
                .filter(|_| player.chosen.is_none() && speed_m_s > 0.0);
            let before = how.before.take();
            how.before = road.and_then(|road| Some((road.road, road.light?.0)));
            let most_m_s = road.map_or(f64::MAX, |road| road.usual_m_s * rules.too_fast_times);
            how.fast_s = if most_m_s > 0.0 && speed_m_s > most_m_s {
                how.fast_s + dt
            } else {
                0.0
            };
            let went_over = road.is_some_and(|road| {
                road.light.is_some_and(|(left_m, is_red)| {
                    let was_before =
                        before.is_some_and(|(on, left_m)| on == road.road && left_m > 0.0);
                    is_red && left_m <= 0.0 && was_before && speed_m_s >= rules.red_light_from_m_s
                })
            });
            let offence = if went_over {
                Some(Offence::RedLight)
            } else if how.fast_s >= rules.too_fast_s.max(dt) {
                Some(Offence::Speeding)
            } else {
                None
            };
            if let Some(offence) = offence
                && now >= how.again_s
            {
                let by = self.patrols_that_see(unit.place, context);
                if !by.is_empty() {
                    (how.fast_s, how.again_s) = (0.0, now + MINDS_AGAIN_AFTER_S);
                    seen.push((*peer, offence, by, (speed_m_s, most_m_s)));
                }
            }
            driven.insert(*peer, how);
        }
        self.town.driven = driven;
        for (peer, offence, by, speeds) in seen {
            self.is_seen_driving(peer, offence, &by, speeds, context);
        }
    }

    /// The numbers of the police cars on patrol that see a car at `place`, the nearest first, and
    /// no more than could be asked to come.
    fn patrols_that_see(&self, place: Geodetic, context: &ServerContext<'_>) -> Vec<u64> {
        let within_m = self.town.law.patrol_sees_m;
        let mut near: Vec<(f64, u64, Geodetic)> = self
            .traffic
            .patrols()
            .map(|(number, at)| (apart(at, place).0, number, at))
            .filter(|(away_m, ..)| *away_m <= within_m)
            .collect();
        near.sort_by(|a, b| a.0.total_cmp(&b.0));
        near.into_iter()
            .filter(|(_, _, at)| {
                let eyes = Geodetic::new(at.latitude_rad, at.longitude_rad, at.height_m + EYES_M);
                self.is_in_line(eyes, place, SEEN_IN_CAR_M, context.ports.physics.as_ref())
            })
            .map(|(_, number, _)| number)
            .take(ASKED_MOST)
            .collect()
    }

    /// The police cars of these numbers saw a player drive as they may not, at so many metres per
    /// second where so many are the most that is let be, and one of them comes after them.
    fn is_seen_driving(
        &mut self,
        peer: PeerId,
        offence: Offence,
        by: &[u64],
        (speed_m_s, most_m_s): (f64, f64),
        context: &mut ServerContext<'_>,
    ) {
        if self.practises(peer) {
            return;
        }
        let rules = self.town.law;
        self.town.law_watch.seen_driving += 1;
        let Some(player) = self.players.get_mut(&peer) else {
            return;
        };
        let place = player.place;
        let was_sought = matches!(player.attention.standing(&rules), Standing::Sought(_));
        let raised = player.attention.commit(offence, 1.0, &rules);
        let is_sought = matches!(player.attention.standing(&rules), Standing::Sought(_));
        player.said = Some((
            match offence {
                Offence::Speeding => format!(
                    "The police saw you drive {:.0} km/h, too fast for this road.",
                    speed_m_s * 3.6
                ),
                _ => "The police saw you drive over a red light.".to_owned(),
            },
            context.clock.simulated_seconds() + TOLD_FOR_S,
        ));
        context.ports.telemetry.log(
            Severity::Info,
            "play",
            &format!(
                "a police car on patrol saw a player {}, at {speed_m_s:.0} m/s where {most_m_s:.0} \
                 is let be",
                offence.words()
            ),
        );
        if is_sought && !was_sought {
            // The nearest of those who saw it and can turn to them comes, and nobody else is sent.
            self.town.law_watch.searches += 1;
            self.town.last_seen.insert(peer, place);
            let mut by = by.iter().copied();
            if let Some(by) = by.find(|by| self.traffic.redirect(*by, place)) {
                self.patrol_follows(peer, by);
            } else {
                self.send_officer(peer, true, context);
            }
        } else {
            self.answers(peer, raised, context);
        }
    }
}
