//! Road blocks.
//!
//! When several officers are after a player who drives on and on, others close the road ahead:
//! a police car stands across each of its lanes, with an officer behind it and a strip of
//! spikes on the way there. It is put up out of sight, where the road goes on the straightest,
//! so that whoever sees it in time turns off before it or goes round. It is taken away once
//! the player is past it or no longer looked for. When it comes to that is in the `law` rules.

use super::apart;
use super::law::{POLICE_CAR_IDS, PULLED_OVER_M_S, TOLD_FOR_S};
use crate::ServerContext;
use crate::play::server::PlayServer;
use crate::play::server::traffic::placed;
use ow_agents::Standing;
use ow_entity::{Entity, World};
use ow_geo::Geodetic;
use ow_port_net::PeerId;
use ow_port_telemetry::Severity;

/// How often it is looked who is to be stopped, in ticks.
const LOOKS_EVERY_TICKS: u64 = 12;
/// The numbers of the cars that stand across a road, apart from those that are sent out.
const BLOCK_CAR_IDS: u64 = POLICE_CAR_IDS + 0x1_0000_0000;
/// How long after no place was found for one it is tried again, in seconds.
const TRIES_AGAIN_S: f64 = 3.0;
/// A player so near who drives towards it is told of it, in metres.
const TOLD_WITHIN_M: f64 = 110.0;
/// One farther than this from it has got away from it, in metres.
const PAST_BEYOND_M: f64 = 320.0;
/// What is left when it is over goes when nobody is within this, in metres, or after so many
/// seconds all the same.
const NOBODY_WITHIN_M: f64 = 140.0;
const GOES_AFTER_S: f64 = 25.0;
/// How far before the cars the spikes lie, in metres, and how far behind them the officers
/// stand.
const SPIKES_BEFORE_M: f64 = 13.0;
const OFFICERS_BEHIND_M: f64 = 3.2;
/// What the spikes are called in the catalogue.
const SPIKES: &str = "spike-strip";

/// A road the police have closed.
pub(super) struct Block {
    /// Whom it is to stop.
    peer: PeerId,
    /// Where it is.
    place: Geodetic,
    /// The numbers of its cars.
    cars: Vec<u64>,
    officers: Vec<Entity>,
    spikes: Vec<Entity>,
    /// Whether the player was told of it.
    is_told: bool,
    /// How long it has been over, in seconds, once it is.
    over_s: Option<f64>,
}

impl PlayServer {
    /// Closes the road ahead of players whom the police have been after for long, and opens it
    /// again.
    pub(super) fn step_blocks(&mut self, context: &mut ServerContext<'_>) {
        if !context.clock.tick().0.is_multiple_of(LOOKS_EVERY_TICKS) {
            return;
        }
        let dt = LOOKS_EVERY_TICKS as f64 * context.clock.step_seconds();
        let rules = self.town.law;
        let mut to_stop = Vec::new();
        for (peer, player) in &self.players {
            let wanted = match player.attention.standing(&rules) {
                Standing::Sought(wanted) => f64::from(wanted),
                _ => 0.0,
            };
            let unit = player.driving.and_then(|index| self.cars.get(index));
            let is_wanted = rules.block_from >= 1.0 && rules.cars >= 0.5;
            if !is_wanted || wanted < rules.block_from {
                self.town.driven_on_s.remove(peer);
                continue;
            }
            let Some(unit) = unit else {
                continue;
            };
            let driven_s = self.town.driven_on_s.entry(*peer).or_default();
            let speed_m_s = f64::from(unit.car.speed_m_s);
            if speed_m_s > PULLED_OVER_M_S {
                *driven_s += dt;
            }
            let has_one = (self.town.blocks.iter())
                .any(|block| block.peer == *peer && block.over_s.is_none());
            if *driven_s >= rules.block_after_s && speed_m_s > PULLED_OVER_M_S && !has_one {
                *driven_s -= TRIES_AGAIN_S;
                to_stop.push((*peer, (unit.place, unit.heading_rad)));
            }
        }
        for (peer, driver) in to_stop {
            if self.block_road(peer, driver, context) {
                let next_s = rules.block_after_s - rules.block_every_s.max(0.0);
                self.town.driven_on_s.insert(peer, next_s);
            }
        }
        let players = &self.players;
        self.town
            .driven_on_s
            .retain(|peer, _| players.contains_key(peer));
        self.tend_blocks(dt, context);
    }

    /// Closes the road ahead of a player who drives at a place in a compass direction, in
    /// radians. Returns whether there was a place for it.
    fn block_road(
        &mut self,
        peer: PeerId,
        driver: (Geodetic, f64),
        context: &mut ServerContext<'_>,
    ) -> bool {
        let first = BLOCK_CAR_IDS + u64::from(self.town.law_watch.blocks) * 16;
        let players = self.watchers();
        let shapes = self.traffic_shapes();
        let ahead_m = self.town.law.block_ahead_m.max(0.0);
        let closed = self.traffic.close_road(
            first,
            driver,
            ahead_m,
            &players,
            &shapes,
            (context.world, &mut *context.ports.physics),
        );
        let Some(closed) = closed else {
            return false;
        };
        let Some(place) = closed.cars.first().map(|(_, at)| *at) else {
            return false;
        };
        let now = context.clock.simulated_seconds();
        let mut block = Block {
            peer,
            place,
            cars: closed.cars.iter().map(|(number, _)| *number).collect(),
            officers: Vec::new(),
            spikes: Vec::new(),
            is_told: false,
            over_s: None,
        };
        let strip = self.town.catalogue.get(SPIKES).cloned();
        for (_, at) in &closed.cars {
            let on_ground = |mut at: Geodetic| {
                let level = self
                    .ground
                    .surface_m(at.latitude_rad, at.longitude_rad, at.height_m);
                at.height_m = level.unwrap_or(at.height_m);
                at
            };
            let behind = on_ground(placed(*at, closed.heading_rad, OFFICERS_BEHIND_M, 0.0));
            let before = on_ground(placed(*at, closed.heading_rad, -SPIKES_BEFORE_M, 0.0));
            // They look at whoever comes.
            let faces_rad = closed.heading_rad + std::f64::consts::PI;
            let officer = self.officer_figure(behind, faces_rad, context);
            block.officers.push(officer);
            if let Some(strip) = &strip {
                let lies = (before, (closed.heading_rad, 0.0));
                let entity = self.equipment.lay(strip, 1, lies, now, context.world);
                block.spikes.push(entity);
            }
        }
        self.town.law_watch.blocks += 1;
        self.town.law_watch.last_block = Some(place);
        context.ports.telemetry.log(
            Severity::Info,
            "play",
            &format!(
                "the police closed the road {:.0} m ahead of a player with {} cars",
                apart(place, driver.0).0,
                closed.cars.len()
            ),
        );
        self.town.blocks.push(block);
        true
    }

    /// Tells players of the road blocks ahead of them, and clears away those that are over.
    fn tend_blocks(&mut self, dt: f64, context: &mut ServerContext<'_>) {
        let rules = self.town.law;
        let now = context.clock.simulated_seconds();
        let mut blocks = std::mem::take(&mut self.town.blocks);
        blocks.retain_mut(|block| {
            let player = self.players.get_mut(&block.peer);
            let away_m = player
                .as_ref()
                .map_or(f64::MAX, |player| apart(player.place, block.place).0);
            let is_sought = player.as_ref().is_some_and(|player| {
                matches!(player.attention.standing(&rules), Standing::Sought(_))
            });
            if !is_sought || away_m > PAST_BEYOND_M {
                block.over_s.get_or_insert(0.0);
            }
            if let Some(player) = player
                && !block.is_told
                && block.over_s.is_none()
                && away_m < TOLD_WITHIN_M
            {
                block.is_told = true;
                let words = "The police have closed the road ahead.".to_owned();
                player.said = Some((words, now + TOLD_FOR_S * 0.5));
            }
            let Some(over_s) = &mut block.over_s else {
                return true;
            };
            *over_s += dt;
            let goes = *over_s >= GOES_AFTER_S
                || (self.players.values())
                    .all(|player| apart(player.place, block.place).0 > NOBODY_WITHIN_M);
            if goes {
                self.clear_block(block, context.world);
            }
            !goes
        });
        self.town.blocks = blocks;
        let stands = |number: &&u64| self.traffic.blocks(**number);
        let cars = self.town.blocks.iter().flat_map(|block| &block.cars);
        self.town.law_watch.blocking = cars.filter(stands).count();
    }

    /// Has the cars of a road block drive off, and takes up the rest.
    fn clear_block(&mut self, block: &Block, world: &mut World) {
        for number in &block.cars {
            self.traffic.dismiss_responder(*number);
        }
        for officer in &block.officers {
            world.despawn(*officer);
        }
        for strip in &block.spikes {
            // Unless somebody has picked it up.
            if self.equipment.take_up(*strip).is_some() {
                world.despawn(*strip);
            }
        }
    }
}
