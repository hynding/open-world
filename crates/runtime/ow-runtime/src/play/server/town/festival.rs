//! Festivals: on a long weekend in each season the streets without cars have stalls and a band
//! until night, and are hung with garlands between a gate at either end.
//!
//! The stalls and the stage are those of markets and concerts on other days. Here is what is
//! put up besides, over the footpath between them.

use super::buskers::{Stage, Turn, is_in_building, is_on_road};
use super::market::{FROM_PATH_M, LEVEL_WITHIN_M, STALL_EVERY_M, is_by_tree, solid_of};
use super::street_turns::StreetTurns;
use super::{
    APPEAR_WITHIN_M, INDOORS_BEYOND_M, REACH_HEIGHT_M, Town, VANISH_BEYOND_M, apart, offset,
};
use crate::garland_mesh::{GARLAND_M, GATE_M, color_of, garland_solids, gate_solids};
use crate::play::GroundTiles;
use crate::play::server::PlayServer;
use crate::spawn_replicated;
use ow_agents::{Festival, Held};
use ow_entity::{Entity, World};
use ow_geo::{Geodetic, LocalFrame, TileId};
use ow_math::{DVec3, Vec3};
use ow_port_physics::{BodyId, PhysicsPort};
use ow_session::{Appearance, Dents, ServerArea, StandIn};

/// How far apart garlands are along the street, and from the gates, at least, in metres.
const GARLANDS_APART_M: f64 = 8.0;
/// How far beyond the last stall a gate stands, the first choice first, in metres.
const GATE_BEYOND_M: [f64; 4] = [4.4, 6.6, 8.8, 2.2];
/// How far a pole stays from the trunks of trees and from the doors of shops, in metres.
const CLEAR_OF_TREES_M: f64 = 0.7;
const CLEAR_OF_DOORS_M: f64 = 1.6;
/// How far a pole stays from the middle of a stage, in metres.
const CLEAR_OF_STAGES_M: f64 = 5.4;

/// What hangs over one street, or can.
pub(super) struct Decked {
    pub(super) tile: TileId,
    /// Where garlands and gates stand, and the compass direction of the path under each.
    garlands: Vec<(Geodetic, f64)>,
    gates: Vec<(Geodetic, f64)>,
    /// Whether it has been looked at since a player came near, and if so for which festival.
    seen: Option<Option<Festival>>,
    /// Which festival it hangs there for.
    up: Option<Festival>,
    entities: Vec<Entity>,
    solid: Vec<BodyId>,
}

impl Decked {
    /// Takes everything down.
    pub(super) fn clear(&mut self, physics: &mut dyn PhysicsPort, world: &mut World) {
        for entity in self.entities.drain(..) {
            world.despawn(entity);
        }
        for body in self.solid.drain(..) {
            let _ = physics.remove_body(body);
        }
        self.up = None;
    }
}

/// The compass direction that a stall or a stage at a place faces whose front is at another.
pub(super) fn faces(at: Geodetic, front: Geodetic) -> f64 {
    let ahead = LocalFrame::at(at).to_local(front.to_ecef());
    ahead.x.atan2(-ahead.z)
}

/// The place so far along a compass direction from another, at its height, in metres.
pub(super) fn along(from: Geodetic, way_rad: f64, by_m: f64) -> Geodetic {
    let (east, north) = (way_rad.sin() * by_m, way_rad.cos() * by_m);
    offset(&LocalFrame::at(from), east, north, from.height_m)
}

impl Town {
    /// Hangs the streets near `players` that have markets for the festival that is `held`, and
    /// takes it down after. Nobody sees either happen. Returns where and with how many garlands
    /// that was done, if it was.
    pub(super) fn deck_streets(
        &mut self,
        turns: &StreetTurns,
        players: &[DVec3],
        ceded: &[ServerArea],
        ground: &GroundTiles,
        physics: &mut dyn PhysicsPort,
        world: &mut World,
    ) -> Option<(usize, Geodetic)> {
        if turns.any(|turn| turn.festival.is_some()) {
            self.look_for_stages(ceded, ground);
            self.look_what_to_deck(ground);
        }
        let of = |turn: &Turn| turn.festival.map(|held| held.festival);
        self.street_watch.festival = turns.find(of);
        let mut hung = None;
        for street in &mut self.decked {
            let places = street.gates.iter().chain(&street.garlands);
            let near_m = places
                .flat_map(|(at, _)| {
                    let at = at.to_ecef();
                    players.iter().map(move |player| player.distance(at))
                })
                .fold(f64::MAX, f64::min);
            let first = street.garlands.first().or(street.gates.first());
            let on = first.and_then(|(at, _)| of(turns.at(at.to_ecef())));
            let first_seen = street.seen.is_none();
            street.seen = (near_m < APPEAR_WITHIN_M).then_some(on);
            let unseen = near_m > INDOORS_BEYOND_M;
            let is_there = self.stretches.contains_key(&street.tile);
            if street.up.is_some() && (near_m > VANISH_BEYOND_M || (street.up != on && unseen)) {
                street.clear(physics, world);
            }
            let Some(festival) = on.filter(|_| {
                street.up.is_none()
                    && is_there
                    && near_m < APPEAR_WITHIN_M
                    && (first_seen || unseen)
            }) else {
                continue;
            };
            let kinds = [
                (
                    StandIn::Garland,
                    GARLAND_M,
                    garland_solids(),
                    &street.garlands,
                ),
                (StandIn::FestivalGate, GATE_M, gate_solids(), &street.gates),
            ];
            for (kind, size, solids, places) in kinds {
                for (at, faces_rad) in places {
                    let look = Appearance::Figure {
                        kind,
                        size,
                        color: color_of(festival),
                        ground_drop: 0.0,
                        dents: Dents::NONE,
                    };
                    let place = PlayServer::person_transform(*at, *faces_rad);
                    street.entities.push(spawn_replicated(world, place, look).0);
                    street
                        .solid
                        .extend(solid_of(physics, *at, *faces_rad, &solids));
                }
            }
            street.up = Some(festival);
            self.street_watch.decked += 1;
            let first = street.garlands.first().or(street.gates.first());
            hung = first.map(|(at, _)| (street.garlands.len(), *at));
        }
        let up = self.decked.iter().filter(|street| street.up.is_some());
        self.street_watch.garlands = up.map(|street| street.garlands.len()).sum();
        hung
    }

    /// The stages that can be put up, whether they are or not: no stall is to stand before one.
    pub(super) fn stages(&self) -> Vec<Stage> {
        self.concerts.iter().map(|concert| concert.stage).collect()
    }

    /// Finds where garlands and gates stand in each street that has markets.
    fn look_what_to_deck(&mut self, ground: &GroundTiles) {
        let mut found = Vec::new();
        for market in &self.markets {
            let is_known = self.decked.iter().any(|street| street.tile == market.tile);
            if is_known || !self.stretches.contains_key(&market.tile) {
                continue;
            }
            let stalls = self.shops.get(market.stalls.clone()).unwrap_or_default();
            // The middle of the path beside each stall, and which way the path goes there.
            let mut beside: Vec<(Geodetic, f64)> = stalls
                .iter()
                .map(|unit| {
                    let faces_rad = faces(unit.counter, unit.door);
                    let middle = along(unit.counter, faces_rad, FROM_PATH_M);
                    (middle, faces_rad + std::f64::consts::FRAC_PI_2)
                })
                .collect();
            let Some((first, way_rad)) = beside.first().copied() else {
                continue;
            };
            // From end to end.
            let frame = LocalFrame::at(first);
            let on_way = |at: &Geodetic| {
                let local = frame.to_local(at.to_ecef());
                local.x * way_rad.sin() - local.z * way_rad.cos()
            };
            beside.sort_by(|a, b| on_way(&a.0).total_cmp(&on_way(&b.0)));
            let mut gates = Vec::new();
            for (end, side) in [(beside.first(), -1.0), (beside.last(), 1.0)] {
                let Some((at, _)) = end else {
                    continue;
                };
                gates.extend(GATE_BEYOND_M.into_iter().find_map(|beyond_m| {
                    let at = along(*at, way_rad, side * beyond_m);
                    self.stands_over_path(at, way_rad, GATE_M, ground)
                }));
            }
            let mut garlands: Vec<(Geodetic, f64)> = Vec::new();
            for (at, own_way_rad) in &beside {
                // Its poles stand in the gaps between stalls.
                let at = along(*at, *own_way_rad, STALL_EVERY_M * 0.5);
                let is_far = |other: &(Geodetic, f64)| apart(other.0, at).0 >= GARLANDS_APART_M;
                if garlands.iter().chain(&gates).all(is_far) {
                    garlands.extend(self.stands_over_path(at, *own_way_rad, GARLAND_M, ground));
                }
            }
            if !garlands.is_empty() {
                found.push(Decked {
                    tile: market.tile,
                    garlands,
                    gates,
                    seen: None,
                    up: None,
                    entities: Vec::new(),
                    solid: Vec::new(),
                });
            }
        }
        self.decked.append(&mut found);
    }

    /// The place and direction of something `size` metres large over the middle of a path, if
    /// there is room for both of its poles.
    fn stands_over_path(
        &self,
        at: Geodetic,
        way_rad: f64,
        size: Vec3,
        ground: &GroundTiles,
    ) -> Option<(Geodetic, f64)> {
        let on_ground = |mut at: Geodetic| {
            at.height_m = ground.surface_m(at.latitude_rad, at.longitude_rad, at.height_m)?;
            Some(at)
        };
        let middle = on_ground(at)?;
        let half_m = f64::from(size.x) * 0.5;
        let is_free = [-half_m, half_m].into_iter().all(|aside_m| {
            let foot = along(at, way_rad + std::f64::consts::FRAC_PI_2, aside_m);
            on_ground(foot).is_some_and(|foot| {
                let mut doors = self.shops.iter().filter(|unit| unit.is_indoors());
                let mut stages = self.concerts.iter().map(|concert| concert.stage.at);
                (foot.height_m - middle.height_m).abs() < LEVEL_WITHIN_M
                    && !is_on_road(&self.stretches, foot)
                    && !is_in_building(ground, foot)
                    && !is_by_tree(ground, foot, CLEAR_OF_TREES_M)
                    && !stages.any(|stage| apart(stage, foot).0 < CLEAR_OF_STAGES_M)
                    && !doors.any(|unit| {
                        let (away_m, up_m) = apart(unit.door, foot);
                        away_m < CLEAR_OF_DOORS_M && up_m.abs() < REACH_HEIGHT_M
                    })
            })
        });
        is_free.then_some((middle, way_rad))
    }
}

impl PlayServer {
    /// The festival that is held at a second of play, if one is, where the weather lets this
    /// share of people out of doors.
    pub(super) fn festival_held(&self, seconds: f64, outdoors: f64) -> Option<Held> {
        let hours = self.local_hours(seconds);
        self.town.festival.held(hours, outdoors)
    }

    /// What people say of a festival: that it is on, or that it begins before long.
    pub(super) fn festival_told(&self, seconds: f64) -> Option<&'static str> {
        let day = (self.local_hours(seconds) / 24.0).floor() as i64;
        let coming = self.town.festival.is_coming(day);
        coming.map(Festival::is_coming_words)
    }
}
