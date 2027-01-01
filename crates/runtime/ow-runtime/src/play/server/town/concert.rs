//! Concerts: on some evenings a band plays on a stage in a street that has
//! markets on other days.
//!
//! Many have come when it begins. Others who walk by stay for some of it. A film crew
//! sets up in the same place on other days.

use super::buskers::{Music, Stage, StageKind, is_in_building, is_on_road};
use super::film::SET_M;
use super::market::{LEVEL_WITHIN_M, is_by_tree, solid_of};
use super::street_turns::StreetTurns;
use super::{
    APPEAR_WITHIN_M, INDOORS_BEYOND_M, Person, Town, VANISH_BEYOND_M, apart, guises, identity,
    is_by_a_car, offset, on_the_street,
};
use crate::film_set_mesh::film_set_solids;
use crate::play::GroundTiles;
use crate::play::server::PlayServer;
use crate::spawn_replicated;
use crate::stage_mesh::{DECK_UP_M, stage_solids};
use ow_entity::{Entity, World};
use ow_geo::{Geodetic, LocalFrame, TileId};
use ow_math::{DVec3, SeededRng, Vec3};
use ow_port_physics::{BodyId, PhysicsPort};
use ow_session::{Appearance, ServerArea, StandIn};

/// A stage's width, height and depth, in metres, and the colour of its cloths.
const STAGE_M: Vec3 = Vec3::new(7.0, 5.2, 4.5);
const CLOTH: [f32; 4] = [0.35, 0.05, 0.09, 1.0];
/// How far behind the place of a stall the middle of a stage is, in metres, so
/// that people can stand before it on the footpath and beyond.
const BEHIND_STALL_M: f64 = 3.2;
/// How far a stage stays from trees and doors, from its middle, in metres.
const CLEAR_OF_TREES_M: f64 = 3.8;
const CLEAR_OF_DOORS_M: f64 = 6.0;
/// How far apart the places are at which the ground under a stage is looked
/// at, as shares of half its width and depth.
const LOOKED_AT: [f64; 3] = [-1.0, 0.0, 1.0];
/// Where the band stands on the stage: to the right of its middle and before
/// it, in metres, and how each is drawn.
const BAND: [(f64, f64, StandIn); 3] = [
    (-1.7, 0.6, StandIn::Strumming),
    (0.0, 1.05, StandIn::Dancing),
    (1.6, 0.5, StandIn::Strumming),
];
/// Mixed into a tile's number for the concert there.
const CONCERT_SALT: u64 = 0x0063_6f6e_6365_7274;

/// A stage that can be put up.
pub(super) struct Concert {
    pub(super) tile: TileId,
    pub(super) stage: Stage,
    /// Whether it has been looked at since a player came near, and if so
    /// whether it was on then.
    seen: Option<bool>,
    /// What is there while it is up: the stage and the band.
    entities: Vec<Entity>,
    solid: Option<BodyId>,
}

impl Concert {
    /// Takes the stage down.
    pub(super) fn clear(&mut self, physics: &mut dyn PhysicsPort, world: &mut World) {
        for entity in self.entities.drain(..) {
            world.despawn(entity);
        }
        if let Some(body) = self.solid.take() {
            let _ = physics.remove_body(body);
        }
    }
}

impl Town {
    /// The bands that play and the films that are shot now.
    pub(super) fn concerts_on(&self) -> impl Iterator<Item = Stage> {
        self.concerts
            .iter()
            .filter(|concert| !concert.entities.is_empty())
            .map(|concert| concert.stage)
    }

    /// Puts the stages near `players` up when there is something `on`, and
    /// takes them down after. Nobody sees either happen. Returns where one was
    /// put up and how many came, if one was.
    pub(super) fn set_concerts_up(
        &mut self,
        turns: &StreetTurns,
        players: &[DVec3],
        ceded: &[ServerArea],
        ground: &GroundTiles,
        physics: &mut dyn PhysicsPort,
        world: &mut World,
    ) -> Option<(usize, Geodetic)> {
        if turns.any(|turn| turn.on_stage().is_some()) {
            self.look_for_stages(ceded, ground);
        }
        let mut put_up = None;
        for index in 0..self.concerts.len() {
            let Some(concert) = self.concerts.get_mut(index) else {
                continue;
            };
            let at = concert.stage.at.to_ecef();
            let near_m = players
                .iter()
                .map(|player| player.distance(at))
                .fold(f64::MAX, f64::min);
            let on = turns.at(at).on_stage();
            let is_up = !concert.entities.is_empty();
            let is_held = on.is_some_and(|kind| !is_up || kind == concert.stage.kind);
            let first_seen = concert.seen.is_none();
            concert.seen = (near_m < APPEAR_WITHIN_M).then_some(is_held);
            let is_there = self.stretches.contains_key(&concert.tile);
            let unseen = near_m > INDOORS_BEYOND_M;
            if is_up && (near_m > VANISH_BEYOND_M || (!is_held && unseen)) {
                concert.clear(physics, world);
            } else if is_held
                && is_there
                && !is_up
                && near_m < APPEAR_WITHIN_M
                && (first_seen || unseen)
            {
                concert.stage.kind = on.unwrap_or(concert.stage.kind);
                let stage = concert.stage;
                let is_film = stage.kind == StageKind::Film;
                let solids: &[(Vec3, Vec3)] = if is_film {
                    &film_set_solids(SET_M)
                } else {
                    &stage_solids(STAGE_M)
                };
                concert.solid = solid_of(physics, stage.at, stage.faces_rad, solids);
                let shown = if is_film {
                    self.set_scene(&stage, world)
                } else {
                    self.put_up(&stage, world)
                };
                if let Some(concert) = self.concerts.get_mut(index) {
                    concert.entities = shown;
                }
                put_up = Some((self.crowd_comes(&stage, ground, world), stage.at));
            }
        }
        put_up
    }

    /// Finds where a stage can stand in each street that has markets.
    pub(super) fn look_for_stages(&mut self, ceded: &[ServerArea], ground: &GroundTiles) {
        for market in &self.markets {
            let known = |concert: &Concert| concert.tile == market.tile;
            if self.concerts.iter().any(known) || !self.stretches.contains_key(&market.tile) {
                continue;
            }
            let stalls = self.shops.get(market.stalls.clone()).unwrap_or_default();
            // From the middle of the market outwards.
            let middle = stalls.len() / 2;
            let mut order: Vec<usize> = (0..stalls.len()).collect();
            order.sort_by_key(|place| place.abs_diff(middle));
            let found = order.into_iter().find_map(|place| {
                let unit = stalls.get(place)?;
                let ahead = LocalFrame::at(unit.counter).to_local(unit.door.to_ecef());
                let faces_rad = ahead.x.atan2(-ahead.z);
                self.stage_behind(unit.counter, faces_rad, ground)
                    .map(|at| (at, faces_rad))
            });
            let Some((at, faces_rad)) = found else {
                continue;
            };
            if PlayServer::is_ceded(ceded, at.to_ecef()) {
                continue;
            }
            let salted = (u64::from(market.tile.x) << 32) ^ u64::from(market.tile.y) ^ CONCERT_SALT;
            self.concerts.push(Concert {
                tile: market.tile,
                stage: Stage {
                    id: SeededRng::new(salted).next_u64(),
                    at,
                    faces_rad,
                    kind: StageKind::Concert,
                },
                seen: None,
                entities: Vec::new(),
                solid: None,
            });
        }
    }

    /// Where the middle of a stage behind the place of a stall is, if there is
    /// room for one.
    fn stage_behind(
        &self,
        stall: Geodetic,
        faces_rad: f64,
        ground: &GroundTiles,
    ) -> Option<Geodetic> {
        let frame = LocalFrame::at(stall);
        let (ahead, right) = (
            (faces_rad.sin(), faces_rad.cos()),
            (faces_rad.cos(), -faces_rad.sin()),
        );
        let at = |ahead_m: f64, right_m: f64| {
            let east = ahead.0 * ahead_m + right.0 * right_m;
            let north = ahead.1 * ahead_m + right.1 * right_m;
            let mut place = offset(&frame, east, north, stall.height_m);
            place.height_m =
                ground.surface_m(place.latitude_rad, place.longitude_rad, stall.height_m)?;
            Some(place)
        };
        let middle = at(-BEHIND_STALL_M, 0.0)?;
        for deep in LOOKED_AT {
            for wide in LOOKED_AT {
                let under = at(
                    deep * f64::from(STAGE_M.z) * 0.5 - BEHIND_STALL_M,
                    wide * f64::from(STAGE_M.x) * 0.5,
                )?;
                let is_free = (under.height_m - middle.height_m).abs() < LEVEL_WITHIN_M
                    && !is_on_road(&self.stretches, under)
                    && !is_in_building(ground, under);
                if !is_free {
                    return None;
                }
            }
        }
        let is_by_door = self
            .shops
            .iter()
            .any(|unit| unit.is_indoors() && apart(middle, unit.door).0 < CLEAR_OF_DOORS_M);
        (!is_by_door && !is_by_tree(ground, middle, CLEAR_OF_TREES_M)).then_some(middle)
    }

    /// Shows a stage with its band.
    fn put_up(&mut self, stage: &Stage, world: &mut World) -> Vec<Entity> {
        self.street_watch.concerts += 1;
        let look = Appearance::Figure {
            kind: StandIn::Stage,
            size: STAGE_M,
            color: CLOTH,
            ground_drop: 0.0,
            dents: ow_session::Dents::NONE,
        };
        let place = PlayServer::person_transform(stage.at, stage.faces_rad);
        let mut entities = vec![spawn_replicated(world, place, look).0];
        let frame = LocalFrame::at(stage.at);
        let (sin, cos) = stage.faces_rad.sin_cos();
        for (number, (right_m, ahead_m, pose)) in BAND.into_iter().enumerate() {
            let at = offset(
                &frame,
                sin * ahead_m + cos * right_m,
                cos * ahead_m - sin * right_m,
                stage.at.height_m + f64::from(DECK_UP_M),
            );
            let who = SeededRng::new(stage.id).fork(number as u64).next_u64();
            let mut look = on_the_street(who, self.person_size);
            if let Appearance::Figure { kind, .. } = &mut look {
                *kind = pose;
            }
            let place = PlayServer::person_transform(at, stage.faces_rad);
            let (entity, _) = spawn_replicated(world, place, look);
            guises::put_on(world, entity, guises::guise_of(&identity(who)));
            entities.push(entity);
        }
        entities
    }

    /// Puts those who have come before a stage. Returns how many there are.
    fn crowd_comes(&mut self, stage: &Stage, ground: &GroundTiles, world: &mut World) -> usize {
        let mut came: Vec<Person> = Vec::new();
        let come = match stage.kind {
            StageKind::Film => self.street.film_crowd,
            _ => self.street.concert_crowd,
        };
        for place in 0..come.max(0.0) as usize {
            // Not every place is taken.
            let mut rng = SeededRng::new(stage.id).fork(place as u64 + 100);
            let (id, is_taken) = (rng.next_u64(), rng.next_f64() < 0.85);
            let spot = stage.spot(place);
            if place >= stage.places()
                || !is_taken
                || is_on_road(&self.stretches, spot.0)
                || is_in_building(ground, spot.0)
                || is_by_a_car(&self.parked, spot.0)
                || self.people.iter().any(|person| person.id == id)
            {
                continue;
            }
            // Most stay until it is over.
            let for_s = self.street.stays_most_s * rng.range(0.3, 6.0);
            let mut person = self.someone_at(id, spot.0, spot.1, world);
            person.stand_on(ground);
            person.show(world);
            person.music = Some(Music::stops(stage, place, spot, for_s, 0));
            person.heard = Some(stage.id);
            person.at_market = true;
            came.push(person);
        }
        let many = came.len();
        self.people.append(&mut came);
        many
    }
}
