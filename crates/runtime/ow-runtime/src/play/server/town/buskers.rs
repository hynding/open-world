//! People who play the guitar outside shops, and those who stop to listen.
//!
//! Whether somebody plays outside a shop follows from the shop and the hour
//! alone. They are people like any other: they talk, they run from trouble,
//! and when their turn is over they walk on. Some of those who walk by come
//! and stand before them for a while, and some of these leave a coin.

use super::super::traffic::PATH_WITHIN_M;
use super::riders::nearest_path;
use super::{
    APPEAR_WITHIN_M, BESIDE_PARKED_M, BESIDE_ROAD_M, INDOORS_BEYOND_M, Person, REACH_HEIGHT_M,
    ShopUnit, Stretch, Town, apart, inside, offset,
};
use crate::play::GroundTiles;
use crate::play::server::PlayServer;
use crate::play::server::open_ground::from_side_m;
use crate::{ServerContext, spawn_replicated};
use ow_agents::{Composure, Deed};
use ow_built::RoadKind;
use ow_entity::{Entity, World};
use ow_geo::{Geodetic, LocalFrame, TileId};
use ow_inventory::money_text;
use ow_math::{DVec3, Vec3};
use ow_port_net::PeerId;
use ow_session::{Appearance, PrimitiveShape, ServerArea, StandIn};
use std::collections::BTreeMap;

/// How far to either side of a shop's door they stand, in metres, the first
/// choice first, and how far before its wall.
const ASIDE_M: [f64; 4] = [2.4, -2.4, 3.4, -3.4];
const BEFORE_WALL_M: f64 = 0.8;
/// How far they stay from the door of another shop, in metres.
const CLEAR_OF_DOORS_M: f64 = 1.8;
/// The most the ground there may be above or below the shop's floor, in
/// metres.
const LEVEL_WITHIN_M: f64 = 1.2;
/// Where those who listen stand: how far to the side of straight ahead, in
/// radians, and how far off, in metres.
const LISTENS_AT: [(f64, f64); 8] = [
    (0.55, 2.7),
    (-0.6, 2.6),
    (1.0, 2.5),
    (-1.05, 2.7),
    (0.2, 3.4),
    (-0.25, 3.5),
    (1.35, 3.0),
    (-1.35, 3.0),
];
/// How far off a building's first corner may be for its walls to be looked at,
/// in degrees: a few hundred metres.
const LOOKED_AT_DEG: f64 = 0.003;
/// Where those who look a stall over stand, likewise from its keeper.
const STANDS_AT: [(f64, f64); 3] = [(-0.3, 2.0), (0.32, 2.05), (0.0, 1.95)];
/// How near a stall those who walk by see what it has, in metres.
const SEES_WITHIN_M: f64 = 6.5;
/// The case for coins: where its middle is before their feet, in metres, its
/// size and its colours: the leather and the lining.
const CASE_AHEAD_M: f64 = 1.05;
const CASE_M: Vec3 = Vec3::new(1.05, 0.1, 0.38);
const LINING_M: Vec3 = Vec3::new(0.95, 0.02, 0.29);
const LID_M: Vec3 = Vec3::new(1.05, 0.38, 0.05);
const LEATHER: [f32; 4] = [0.03, 0.025, 0.022, 1.0];
const LINING: [f32; 4] = [0.35, 0.03, 0.05, 1.0];

/// What someone has to do with music on the street.
#[derive(Debug, Clone, PartialEq)]
pub(super) enum Music {
    /// They play, in the turn of this number, with these things before them.
    Plays { turn: u64, things: Vec<Entity> },
    /// They listen to someone, or look a stall over.
    Stops {
        /// The number of whoever plays, or of the stall.
        to: u64,
        /// Which of the places before them is theirs.
        place: usize,
        at: Geodetic,
        /// Which way to look, as a compass direction in radians.
        faces_rad: f64,
        /// How much longer they stay, in seconds.
        left_s: f64,
        /// What they leave as they go, in cents.
        leaves_cents: i64,
        is_stall: bool,
    },
    /// Going back to the path they walk along.
    Leaves,
}

/// Someone who plays, or a stall: what people stop for.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Stage {
    pub(super) id: u64,
    pub(super) at: Geodetic,
    /// The compass direction it faces, in radians.
    pub(super) faces_rad: f64,
    pub(super) is_stall: bool,
}

impl Stage {
    /// The places before it, by how far to the side of straight ahead, in
    /// radians, and how far off, in metres.
    fn places(&self) -> &'static [(f64, f64)] {
        if self.is_stall {
            &STANDS_AT
        } else {
            &LISTENS_AT
        }
    }

    /// Where the place of a number before it is, and which way to look there.
    pub(super) fn spot(&self, place: usize) -> (Geodetic, f64) {
        let (aside_rad, away_m) = self.places().get(place).copied().unwrap_or((0.0, 2.0));
        let way = self.faces_rad + aside_rad;
        let frame = LocalFrame::at(self.at);
        let (east, north) = (way.sin() * away_m, way.cos() * away_m);
        let at = offset(&frame, east, north, self.at.height_m);
        (at, way + std::f64::consts::PI)
    }
}

impl Music {
    /// Someone stops before a stage, at the place of a number, for so many
    /// seconds, and leaves so many cents.
    pub(super) fn stops(
        stage: &Stage,
        place: usize,
        (at, faces_rad): (Geodetic, f64),
        left_s: f64,
        leaves_cents: i64,
    ) -> Self {
        Self::Stops {
            to: stage.id,
            place,
            at,
            faces_rad,
            left_s,
            leaves_cents,
            is_stall: stage.is_stall,
        }
    }
}

/// What there has been of music and markets on the streets of a session, for checks and
/// tools.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct StreetWatch {
    /// How many people play now.
    pub playing: usize,
    /// How many stand and listen now.
    pub listening: usize,
    /// How many times somebody has begun to play.
    pub begun: u32,
    /// How many times somebody has stopped.
    pub ended: u32,
    /// What people from the streets have left, in cents.
    pub left_cents: i64,
    /// What players have given, in cents.
    pub given_cents: i64,
    /// How many times a market was set up.
    pub markets: u32,
    /// How many stalls are out now.
    pub stalls: usize,
    /// How many stand before a stall now.
    pub browsing: usize,
    /// How many times someone from the street has stopped at a stall.
    pub browsed: u32,
}

/// A moment on the streets, as it matters to whoever plays there.
pub(super) struct Turn {
    /// Which turn at playing it is, and whether anyone plays in it.
    pub(super) number: u64,
    pub(super) plays: bool,
    /// Whether markets are held.
    pub(super) has_market: bool,
}

/// The number of a shop that buskers are chosen by.
pub(super) fn number_of(unit: &ShopUnit) -> u64 {
    u64::from(unit.seed) ^ (u64::from(unit.tile.x) << 32) ^ (u64::from(unit.tile.y) << 48)
}

/// Whether a place is on the part of a road that cars use.
pub(super) fn is_on_road(stretches: &BTreeMap<TileId, Vec<Stretch>>, at: Geodetic) -> bool {
    let place = at.to_ecef();
    stretches
        .values()
        .flatten()
        .filter(|stretch| stretch.kind != RoadKind::Path)
        .any(|stretch| {
            let beside_m = if stretch.kind == RoadKind::Residential {
                BESIDE_PARKED_M
            } else {
                BESIDE_ROAD_M
            };
            let half_m = stretch.side_m - beside_m;
            let local = stretch.frame.to_local(place);
            let place = (local.x, -local.z);
            stretch.line.windows(2).any(|side| match side {
                [a, b] => from_side_m(place, *a, *b) < half_m,
                _ => false,
            })
        })
}

impl Person {
    /// Whether they play on the street now.
    pub(super) fn plays(&self) -> bool {
        matches!(self.music, Some(Music::Plays { .. }))
    }

    /// Stops playing: the guitar goes, and what they had out.
    pub(super) fn packs_up(&mut self, world: &mut World) {
        if let Some(Music::Plays { things, .. }) = self.music.take() {
            for thing in things {
                world.despawn(thing);
            }
            self.pose(StandIn::Person, world);
        }
    }

    /// What they have before them as they play.
    pub(super) fn things(&self) -> &[Entity] {
        match &self.music {
            Some(Music::Plays { things, .. }) => things,
            _ => &[],
        }
    }
}

impl Town {
    /// Has somebody begin to play outside each shop near `players` whose
    /// turn it is, unless someone is near enough to see them appear.
    pub(super) fn set_buskers_out(
        &mut self,
        turn: &Turn,
        players: &[DVec3],
        ceded: &[ServerArea],
        ground: &GroundTiles,
        world: &mut World,
    ) {
        for index in 0..self.shops.len() {
            let Some(unit) = self.shops.get_mut(index) else {
                continue;
            };
            let door = unit.door.to_ecef();
            let near_m = players
                .iter()
                .map(|player| player.distance(door))
                .fold(f64::MAX, f64::min);
            if unit.is_stall || unit.entities.is_empty() || near_m > APPEAR_WITHIN_M {
                // Whoever comes here later finds them playing.
                unit.busked = None;
                continue;
            }
            if unit.busked == Some(turn.number) || !turn.plays {
                continue;
            }
            // Players who were here before the turn began would see it.
            if unit.busked.is_some() && near_m < INDOORS_BEYOND_M {
                continue;
            }
            unit.busked = Some(turn.number);
            let shop = number_of(unit);
            let Some(who) = self.street.plays_outside(shop, turn.number) else {
                continue;
            };
            let Some(unit) = self.shops.get(index) else {
                continue;
            };
            let place = self.pitch_by(unit, ground);
            if let Some((at, faces_rad)) = place
                && !PlayServer::is_ceded(ceded, at.to_ecef())
                && !self.people.iter().any(|person| person.id == who)
            {
                self.begin_to_play(who, turn.number, (at, faces_rad), world);
            }
        }
    }

    /// Where someone can play outside a shop, and which way they face: by its
    /// wall, off the road, and clear of every door.
    fn pitch_by(&self, unit: &ShopUnit, ground: &GroundTiles) -> Option<(Geodetic, f64)> {
        let frame = LocalFrame::at(unit.door);
        let inside_it = frame.to_local(unit.counter.to_ecef());
        let deep_m = inside_it.x.hypot(inside_it.z);
        if deep_m < 0.1 {
            return None;
        }
        let out = (-inside_it.x / deep_m, inside_it.z / deep_m);
        ASIDE_M.into_iter().find_map(|aside_m| {
            let east = out.0 * BEFORE_WALL_M - out.1 * aside_m;
            let north = out.1 * BEFORE_WALL_M + out.0 * aside_m;
            let mut at = offset(&frame, east, north, unit.door.height_m);
            at.height_m = ground.surface_m(at.latitude_rad, at.longitude_rad, at.height_m)?;
            let is_level = (at.height_m - unit.door.height_m).abs() < LEVEL_WITHIN_M;
            let is_clear = self
                .shops
                .iter()
                .all(|other| apart(at, other.door).0 > CLEAR_OF_DOORS_M);
            (is_level
                && is_clear
                && !is_on_road(&self.stretches, at)
                && !is_in_building(ground, at)
                && nearest_path(&self.stretches, at.to_ecef(), PATH_WITHIN_M).is_some())
            .then(|| (at, out.0.atan2(out.1)))
        })
    }

    fn begin_to_play(
        &mut self,
        id: u64,
        turn: u64,
        (at, faces_rad): (Geodetic, f64),
        world: &mut World,
    ) {
        let mut person = self.someone_at(id, at, faces_rad, world);
        let frame = LocalFrame::at(at);
        let mut put = |ahead_m: f64, up_m: f32, size: Vec3, color: [f32; 4]| {
            let middle = offset(
                &frame,
                faces_rad.sin() * ahead_m,
                faces_rad.cos() * ahead_m,
                at.height_m + f64::from(up_m),
            );
            let look = Appearance::Primitive {
                shape: PrimitiveShape::Cuboid,
                size,
                color,
            };
            let place = PlayServer::person_transform(middle, faces_rad);
            spawn_replicated(world, place, look).0
        };
        let lid_ahead_m = CASE_AHEAD_M - f64::from(CASE_M.z) * 0.5;
        let things = vec![
            put(CASE_AHEAD_M, CASE_M.y * 0.5, CASE_M, LEATHER),
            put(CASE_AHEAD_M, CASE_M.y, LINING_M, LINING),
            put(lid_ahead_m, CASE_M.y + LID_M.y * 0.4, LID_M, LEATHER),
        ];
        person.pose(StandIn::Strumming, world);
        person.music = Some(Music::Plays { turn, things });
        self.people.push(person);
        self.street_watch.begun += 1;
    }

    /// Has those who play go on or pack up, and those who walk by stop and
    /// listen, for `dt` seconds. Nobody moves who is `talking`.
    pub(super) fn step_music(
        &mut self,
        dt: f64,
        turn: &Turn,
        talking: &[u64],
        ground: &GroundTiles,
        world: &mut World,
    ) {
        let rules = self.street;
        for person in &mut self.people {
            let Some(Music::Plays { turn: theirs, .. }) = person.music else {
                continue;
            };
            let calm = person.composure == Composure::Calm && person.hired.is_none();
            if calm && turn.plays && theirs == turn.number {
                continue;
            }
            person.packs_up(world);
            person.music = Some(Music::Leaves);
            self.street_watch.ended += 1;
        }
        let mut stages: Vec<Stage> = self.stalls_out().collect();
        self.street_watch.stalls = stages.len();
        let playing = self.people.iter().filter(|person| person.plays());
        stages.extend(playing.map(|person| Stage {
            id: person.id,
            at: person.place,
            faces_rad: person.heading_rad,
            is_stall: false,
        }));
        let mut taken: Vec<(u64, usize)> = self
            .people
            .iter()
            .filter_map(|person| match person.music {
                Some(Music::Stops { to, place, .. }) => Some((to, place)),
                _ => None,
            })
            .collect();
        let stretches = &self.stretches;
        for person in &mut self.people {
            let fleeing = person.composure.is_fleeing();
            let calm = person.composure == Composure::Calm && person.hired.is_none();
            if !calm && !matches!(person.music, None | Some(Music::Leaves)) {
                person.music = Some(Music::Leaves);
            }
            match &mut person.music {
                Some(Music::Plays { .. }) => {}
                Some(Music::Leaves) => {
                    let pace = if fleeing {
                        self.conflict.flee_speed_times.max(1.0)
                    } else {
                        1.0
                    };
                    let path = person.on_path().filter(|_| calm || fleeing);
                    if path.is_none_or(|path| person.go_toward(path, dt * pace, ground, world)) {
                        person.music = None;
                    }
                }
                Some(Music::Stops {
                    to,
                    at,
                    faces_rad,
                    left_s,
                    leaves_cents,
                    ..
                }) => {
                    let there = stages.iter().any(|stage| stage.id == *to);
                    if there && talking.contains(&person.id) {
                        continue;
                    }
                    *left_s -= dt;
                    if !there || *left_s <= 0.0 {
                        if there {
                            self.street_watch.left_cents += *leaves_cents;
                        }
                        person.music = Some(Music::Leaves);
                        continue;
                    }
                    let (at, faces_rad) = (*at, *faces_rad);
                    if person.go_toward(at, dt, ground, world) && person.heading_rad != faces_rad {
                        person.heading_rad = faces_rad;
                        person.show(world);
                    }
                }
                None => {
                    let free = calm
                        && person.crossing.is_none()
                        && person.at_stop.is_none()
                        && person.rest.is_none();
                    if !free || stages.is_empty() {
                        continue;
                    }
                    let here = person.place;
                    let near = stages.iter().find(|stage| {
                        let (away_m, up_m) = apart(here, stage.at);
                        let within_m = if stage.is_stall {
                            SEES_WITHIN_M
                        } else {
                            rules.gathers_within_m
                        };
                        person.heard != Some(stage.id)
                            && away_m < within_m
                            && up_m.abs() < REACH_HEIGHT_M
                    });
                    let Some(stage) = near else {
                        continue;
                    };
                    person.heard = Some(stage.id);
                    let stops = if stage.is_stall {
                        rules.browses(person.id, stage.id).map(|for_s| (for_s, 0))
                    } else {
                        rules.listens(person.id, stage.id)
                    };
                    let Some((for_s, leaves_cents)) = stops else {
                        continue;
                    };
                    let there = taken.iter().filter(|(to, _)| *to == stage.id).count();
                    if !stage.is_stall && there as f64 >= rules.listeners_most {
                        continue;
                    }
                    let spot = (0..stage.places().len())
                        .filter(|place| !taken.contains(&(stage.id, *place)))
                        .map(|place| (place, stage.spot(place)))
                        .find(|(_, (at, _))| {
                            // Nobody crosses a road for it.
                            let halfway = midway(here, *at);
                            [halfway, *at].iter().all(|at| !is_on_road(stretches, *at))
                                && !is_in_building(ground, *at)
                        });
                    if let Some((place, spot)) = spot {
                        taken.push((stage.id, place));
                        self.street_watch.browsed += u32::from(stage.is_stall);
                        person.music = Some(Music::stops(stage, place, spot, for_s, leaves_cents));
                    }
                }
            }
        }
        let stops_at = |stall: bool| {
            let stops = self.people.iter().filter(|person| {
                matches!(person.music, Some(Music::Stops { is_stall, .. }) if is_stall == stall)
            });
            stops.count()
        };
        let (listening, browsing) = (stops_at(false), stops_at(true));
        let plays = self.people.iter().filter(|person| person.plays()).count();
        self.street_watch.playing = plays;
        self.street_watch.listening = listening;
        self.street_watch.browsing = browsing;
    }

    /// Whether the person of a number plays on the street now.
    pub(super) fn is_playing(&self, id: u64) -> bool {
        self.people
            .iter()
            .any(|person| person.id == id && person.plays())
    }
}

/// The place half way between two near each other.
fn midway(from: Geodetic, to: Geodetic) -> Geodetic {
    Geodetic::new(
        (from.latitude_rad + to.latitude_rad) * 0.5,
        (from.longitude_rad + to.longitude_rad) * 0.5,
        (from.height_m + to.height_m) * 0.5,
    )
}

/// Whether a place is within the walls of a building.
pub(super) fn is_in_building(ground: &GroundTiles, at: Geodetic) -> bool {
    let frame = LocalFrame::at(Geodetic::new(at.latitude_rad, at.longitude_rad, 0.0));
    ground.built_tiles().any(|tile| {
        let near = tile.buildings.iter().filter(|building| {
            building.footprint.first().is_some_and(|corner| {
                let (east, north) = (
                    corner.longitude_deg - at.longitude_rad.to_degrees(),
                    corner.latitude_deg - at.latitude_rad.to_degrees(),
                );
                east.abs() < LOOKED_AT_DEG && north.abs() < LOOKED_AT_DEG
            })
        });
        near.into_iter().any(|building| {
            let corners: Vec<(f64, f64)> = building
                .footprint
                .iter()
                .map(|corner| {
                    let place =
                        Geodetic::from_degrees(corner.latitude_deg, corner.longitude_deg, 0.0);
                    let local = frame.to_local(place.to_ecef());
                    (local.x, -local.z)
                })
                .collect();
            inside(&corners, (0.0, 0.0))
        })
    })
}

impl PlayServer {
    /// Which turn at playing on the street it is after so many seconds of
    /// play.
    pub(super) fn street_turn(&self, simulated_seconds: f64) -> Turn {
        let time = self.world_time(simulated_seconds);
        let day_hours = self.weather_model.local_day(time) as f64 * 24.0;
        let local_hours = day_hours + self.weather_model.local_hour(time);
        let outdoors = self.weather.outdoor_share();
        let (number, plays) = self.town.street.turn(local_hours, outdoors);
        Turn {
            number,
            plays,
            has_market: self.town.street.market_is_held(local_hours, outdoors),
        }
    }

    /// The line of a talk that gives whoever plays a coin.
    pub(super) fn coin_line(&self) -> String {
        let coin = money_text(self.town.street.tip_cents());
        format!("5 Here is {coin} for the music")
    }

    /// Gives whoever plays a coin. Returns what they say.
    pub(super) fn give_coin(&mut self, peer: PeerId, person: u64) -> String {
        let cents = self.town.street.tip_cents();
        let Some(player) = self.players.get_mut(&peer) else {
            return String::new();
        };
        if player.inventory.money_cents < cents {
            return "Keep it, you need it more than I do.".to_owned();
        }
        player.inventory.money_cents -= cents;
        self.town.street_watch.given_cents += cents;
        self.note_deed(peer, person, Deed::Served);
        "Thank you! This next one is for you.".to_owned()
    }

    /// Notes for checks and tools what there is of music on the streets.
    pub(super) fn note_music(&self, context: &mut ServerContext<'_>) {
        context.world.insert_resource(self.town.street_watch);
    }
}
