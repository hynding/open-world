//! Street markets: rows of stalls along wide footpaths on some mornings.
//!
//! The map does not say where markets are held. One is held where a footpath
//! near shops has room beside it for enough stalls: a street without cars.
//! A stall is a shop whose keeper stands in the open.

use super::buskers::{Music, Stage, StageKind, is_in_building, is_on_road, number_of};
use super::{
    APPEAR_WITHIN_M, INDOORS_BEYOND_M, KEEPER_COLOR, KEEPER_SALT, Person, ShopUnit, Stretch, Town,
    VANISH_BEYOND_M, apart, offset,
};
use crate::play::GroundTiles;
use crate::play::server::PlayServer;
use crate::play::server::open_ground::from_side_m;
use crate::spawn_replicated;
use crate::stall_mesh::{TABLE_AHEAD_M, TABLE_M, TABLE_UP_M, stall_solids};
use ow_agents::identity;
use ow_built::RoadKind;
use ow_economy::{Shop, ShopKind};
use ow_entity::World;
use ow_geo::{Geodetic, LocalFrame, TileId};
use ow_math::{DVec3, SeededRng, Vec3};
use ow_port_physics::{BodyDesc, BodyId, BodyKind, ColliderDesc, PhysicsPort, Shape};
use ow_session::{Appearance, PrimitiveShape, ServerArea, StandIn};

/// How far apart the middles of two stalls beside each other are, how far
/// they are from the middle of the footpath, and how far from its ends, in
/// metres.
const STALL_EVERY_M: f64 = 4.4;
const FROM_PATH_M: f64 = 3.3;
const FROM_ENDS_M: f64 = 6.0;
/// A stall's width, height and depth, in metres.
const STALL_M: Vec3 = Vec3::new(3.0, 3.1, 2.6);
/// The colour of its table.
const TABLE_COLOR: [f32; 4] = [0.55, 0.55, 0.5, 1.0];
/// The colours of the cloth over the stalls.
const CLOTHS: [[f32; 4]; 6] = [
    [0.75, 0.74, 0.7, 1.0],
    [0.55, 0.06, 0.05, 1.0],
    [0.06, 0.24, 0.1, 1.0],
    [0.05, 0.16, 0.42, 1.0],
    [0.72, 0.4, 0.05, 1.0],
    [0.7, 0.68, 0.6, 1.0],
];
/// How far each corner of a stall may be over or under its middle, in metres.
pub(super) const LEVEL_WITHIN_M: f64 = 0.35;
/// How far a stall stays from the doors of shops, from trees and from the
/// middle of other footpaths, in metres.
const CLEAR_OF_DOORS_M: f64 = 3.2;
const CLEAR_OF_TREES_M: f64 = 1.9;
const CLEAR_OF_PATHS_M: f64 = 2.8;
/// How far a stall stays from the middle of every road for cars, in metres:
/// farther than the pavement beside one.
const CLEAR_OF_ROADS_M: f64 = 20.0;
/// The fewest stalls that make a market, and the most there are.
const STALLS_LEAST: usize = 8;
const STALLS_MOST: usize = 18;
/// How near a stall a shop has to be to be on its street, in metres.
const SHOPS_WITHIN_M: f64 = 30.0;
/// How far apart two markets are, in metres.
const MARKETS_APART_M: f64 = 800.0;
/// Mixed into a tile's number for the stalls of its market.
const STALLS_SALT: u64 = 0x6d61_726b_6574;

/// A place for a stall, and the compass direction its keeper faces.
type Pitch = (Geodetic, f64);

/// A market that can be held.
pub(super) struct Market {
    pub(super) tile: TileId,
    /// Its stalls, as places among the shops.
    pub(super) stalls: std::ops::Range<usize>,
    /// Whether it has been looked at since a player came near, and if so
    /// whether it was held then.
    seen: Option<bool>,
    /// What makes the stalls that are out solid.
    solid: Vec<BodyId>,
}

impl Market {
    /// Lets whoever comes by walk where the stalls were.
    pub(super) fn clear(&mut self, physics: &mut dyn PhysicsPort) {
        for body in self.solid.drain(..) {
            let _ = physics.remove_body(body);
        }
    }
}

impl Town {
    /// Puts the stalls out in the markets near `players` that are to be held,
    /// and takes them in after it. Nobody sees either happen. Returns how
    /// many stalls were put out and where, if any were.
    pub(super) fn set_markets_out(
        &mut self,
        is_held: bool,
        players: &[DVec3],
        physics: &mut dyn PhysicsPort,
        world: &mut World,
    ) -> Option<(usize, Geodetic)> {
        let mut put_out = None;
        for index in 0..self.markets.len() {
            let Some(market) = self.markets.get(index) else {
                continue;
            };
            let stalls = market.stalls.clone();
            let near_m = self
                .shops
                .get(stalls.clone())
                .unwrap_or_default()
                .iter()
                .flat_map(|unit| {
                    let at = unit.counter.to_ecef();
                    players.iter().map(move |player| player.distance(at))
                })
                .fold(f64::MAX, f64::min);
            let is_out = self
                .shops
                .get(stalls.start)
                .is_some_and(|unit| !unit.entities.is_empty());
            let is_there = self.stretches.contains_key(&market.tile);
            let first_seen = market.seen.is_none();
            let puts_out = is_held
                && is_there
                && !is_out
                && near_m < APPEAR_WITHIN_M
                && (first_seen || near_m > INDOORS_BEYOND_M);
            let takes_in =
                is_out && (near_m > VANISH_BEYOND_M || (!is_held && near_m > INDOORS_BEYOND_M));
            if let Some(market) = self.markets.get_mut(index) {
                market.seen = (near_m < APPEAR_WITHIN_M).then_some(is_held);
            }
            if puts_out {
                let first = self.shops.get(stalls.start).map(|unit| unit.counter);
                put_out = first.map(|at| (stalls.len(), at));
                let solid = self.put_stalls_out(stalls, physics, world);
                if let Some(market) = self.markets.get_mut(index) {
                    market.solid = solid;
                }
            } else if takes_in {
                if let Some(market) = self.markets.get_mut(index) {
                    market.clear(physics);
                }
                for unit in self.shops.get_mut(stalls).unwrap_or_default() {
                    for entity in unit.entities.drain(..) {
                        world.despawn(entity);
                    }
                }
            }
        }
        put_out
    }

    /// Finds where a market can be held in the tiles near `players` that
    /// have not been looked over yet.
    pub(super) fn look_for_markets(
        &mut self,
        players: &[DVec3],
        ceded: &[ServerArea],
        ground: &GroundTiles,
    ) {
        let near: Vec<TileId> = self
            .stretches
            .iter()
            .filter(|(tile, _)| !self.looked_for_markets.contains(tile))
            .filter(|(_, list)| {
                list.iter()
                    .filter(|stretch| stretch.kind == RoadKind::Path)
                    .flat_map(|stretch| &stretch.slots)
                    .any(|slot| {
                        players
                            .iter()
                            .any(|at| at.distance(slot.home) < APPEAR_WITHIN_M)
                    })
            })
            .map(|(tile, _)| *tile)
            .collect();
        let mut found: Vec<(usize, TileId, Vec<Pitch>)> = Vec::new();
        for tile in near {
            self.looked_for_markets.insert(tile);
            let best = self
                .stretches
                .get(&tile)
                .into_iter()
                .flatten()
                .filter(|stretch| stretch.kind == RoadKind::Path)
                .map(|stretch| self.pitches_along(stretch, ground))
                .filter(|pitches| pitches.len() >= STALLS_LEAST)
                .map(|pitches| self.best_part(&pitches))
                .max_by_key(|(shops, pitches)| (*shops, pitches.len()));
            if let Some((shops, pitches)) =
                best.filter(|(shops, _)| *shops as f64 >= self.street.market_shops_least)
            {
                found.push((shops, tile, pitches));
            }
        }
        // The streets with the most shops are chosen first.
        found.sort_by_key(|(shops, tile, _)| (std::cmp::Reverse(*shops), *tile));
        for (_, tile, best) in found {
            let Some((first, _)) = best.first() else {
                continue;
            };
            let crowded = self.markets.iter().any(|other| {
                self.shops
                    .get(other.stalls.start)
                    .is_some_and(|unit| apart(unit.counter, *first).0 < MARKETS_APART_M)
            });
            if crowded || PlayServer::is_ceded(ceded, first.to_ecef()) {
                continue;
            }
            let begins = self.shops.len();
            for (number, (at, faces_rad)) in best.iter().enumerate() {
                let salted = (u64::from(tile.x) << 32) ^ u64::from(tile.y) ^ STALLS_SALT;
                let seed = SeededRng::new(salted).fork(number as u64).next_u64();
                // Most sell what was grown, and every third what was baked.
                let kind = if number % 3 == 2 {
                    ShopKind::Cafe
                } else {
                    ShopKind::Grocery
                };
                self.shops.push(ShopUnit {
                    shop: Shop::stocked(kind, seed, &self.catalogue, &self.economy),
                    tile,
                    // No place on the map has this number in a tile.
                    seed: seed as u32,
                    door: before((*at, *faces_rad)),
                    counter: *at,
                    keeper: identity(seed ^ KEEPER_SALT),
                    entities: Vec::new(),
                    busked: None,
                    is_stall: true,
                });
            }
            self.markets.push(Market {
                tile,
                stalls: begins..self.shops.len(),
                seen: None,
                solid: Vec::new(),
            });
        }
    }

    /// How many shops stand along a row of stalls.
    fn shops_by(&self, pitches: &[Pitch]) -> usize {
        self.shops
            .iter()
            .filter(|unit| {
                !unit.is_stall
                    && pitches
                        .iter()
                        .any(|(at, _)| apart(*at, unit.door).0 < SHOPS_WITHIN_M)
            })
            .count()
    }

    /// Where stalls can stand along a footpath, on both sides of it.
    fn pitches_along(&self, stretch: &Stretch, ground: &GroundTiles) -> Vec<Pitch> {
        let length_m = ow_traffic::length_of(&stretch.line);
        let many = ((length_m - 2.0 * FROM_ENDS_M) / STALL_EVERY_M).floor();
        if many < 1.0 {
            return Vec::new();
        }
        let mut pitches = Vec::new();
        for place in 0..many as usize {
            let along_m = FROM_ENDS_M + (place as f64 + 0.5) * STALL_EVERY_M;
            for side in [1.0, -1.0] {
                pitches.extend(self.pitch_at(stretch, along_m, side, ground));
            }
        }
        pitches
    }

    /// The part of a row of places for stalls with the most shops beside it,
    /// as long as a market is at most, and how many shops that is.
    fn best_part(&self, pitches: &[Pitch]) -> (usize, Vec<Pitch>) {
        if pitches.len() <= STALLS_MOST {
            return (self.shops_by(pitches), pitches.to_vec());
        }
        pitches
            .windows(STALLS_MOST)
            .step_by(STALLS_MOST / 3)
            .map(|part| (self.shops_by(part), part.to_vec()))
            .max_by_key(|(shops, _)| *shops)
            .unwrap_or_default()
    }

    /// The place beside a footpath so far along it, if a stall can stand
    /// there: `side` is 1 for the right of it and -1 for the left.
    fn pitch_at(
        &self,
        stretch: &Stretch,
        along_m: f64,
        side: f64,
        ground: &GroundTiles,
    ) -> Option<Pitch> {
        let height_m = ow_traffic::height_on(&stretch.line, &stretch.heights, along_m)?;
        let ((east, north), way_rad) = ow_traffic::place_on(&stretch.line, along_m, true, 0.0)?;
        // To the right of the way, and back to the path from there.
        let out = (way_rad.cos() * side, -way_rad.sin() * side);
        let along = (way_rad.sin(), way_rad.cos());
        let faces_rad = (-out.0).atan2(-out.1);
        let at = |out_m: f64, on_m: f64| {
            let east = east + out.0 * out_m + along.0 * on_m;
            let north = north + out.1 * out_m + along.1 * on_m;
            let mut place = offset(&stretch.frame, east, north, height_m);
            place.height_m = ground.surface_m(place.latitude_rad, place.longitude_rad, height_m)?;
            Some(place)
        };
        let middle = at(FROM_PATH_M, 0.0)?;
        let (half_w, half_l) = (f64::from(STALL_M.x) * 0.5, f64::from(STALL_M.z) * 0.5);
        for (out_m, on_m) in [
            (0.0, 0.0),
            (-half_l, -half_w),
            (-half_l, half_w),
            (half_l, -half_w),
            (half_l, half_w),
        ] {
            let corner = at(FROM_PATH_M + out_m, on_m)?;
            // Nothing is known of what stands where no tile has arrived.
            let level = self.settled.first()?.level;
            let tile = TileId::containing(level, corner.latitude_rad, corner.longitude_rad);
            let is_free = (corner.height_m - middle.height_m).abs() < LEVEL_WITHIN_M
                && self.settled.contains(&tile)
                && !is_on_road(&self.stretches, corner)
                && !is_in_building(ground, corner);
            if !is_free {
                return None;
            }
        }
        let is_by_door = self
            .shops
            .iter()
            .any(|unit| !unit.is_stall && apart(middle, unit.door).0 < CLEAR_OF_DOORS_M);
        (!is_by_door
            && !self.is_near(middle, CLEAR_OF_ROADS_M, |other| {
                other.kind != RoadKind::Path
            })
            && !self.is_near(middle, CLEAR_OF_PATHS_M, |other| {
                other.kind == RoadKind::Path && !std::ptr::eq(other, stretch)
            })
            && !is_by_tree(ground, middle, CLEAR_OF_TREES_M))
        .then_some((middle, faces_rad))
    }

    /// Whether a road that `is_one` picks has its middle this near a place.
    pub(super) fn is_near(
        &self,
        at: Geodetic,
        within_m: f64,
        is_one: impl Fn(&Stretch) -> bool,
    ) -> bool {
        let place = at.to_ecef();
        self.stretches
            .values()
            .flatten()
            .filter(|other| is_one(other))
            .any(|other| {
                let local = other.frame.to_local(place);
                other.line.windows(2).any(|part| match part {
                    [a, b] => from_side_m((local.x, -local.z), *a, *b) < within_m,
                    _ => false,
                })
            })
    }

    /// Puts stalls out, and returns what makes them solid.
    fn put_stalls_out(
        &mut self,
        stalls: std::ops::Range<usize>,
        physics: &mut dyn PhysicsPort,
        world: &mut World,
    ) -> Vec<BodyId> {
        let mut solid = Vec::new();
        let mut visitors: Vec<Person> = Vec::new();
        let size = self.person_size;
        for index in stalls {
            let Some(unit) = self.shops.get(index) else {
                continue;
            };
            let (at, front) = (unit.counter, unit.door);
            let frame = LocalFrame::at(at);
            let ahead = frame.to_local(front.to_ecef());
            let faces_rad = ahead.x.atan2(-ahead.z);
            let table = offset(
                &frame,
                faces_rad.sin() * f64::from(TABLE_AHEAD_M),
                faces_rad.cos() * f64::from(TABLE_AHEAD_M),
                at.height_m + f64::from(TABLE_UP_M) * 0.5,
            );
            let cloth = CLOTHS[unit.seed as usize % CLOTHS.len()];
            let put = [
                (
                    at,
                    Appearance::Figure {
                        kind: StandIn::Stall,
                        size: STALL_M,
                        color: cloth,
                        ground_drop: 0.0,
                    },
                ),
                (
                    table,
                    Appearance::Primitive {
                        shape: PrimitiveShape::Cuboid,
                        size: TABLE_M,
                        color: TABLE_COLOR,
                    },
                ),
                (
                    at,
                    Appearance::Figure {
                        kind: StandIn::Person,
                        size,
                        color: KEEPER_COLOR,
                        ground_drop: 0.0,
                    },
                ),
            ]
            .map(|(place, look)| {
                let place = PlayServer::person_transform(place, faces_rad);
                spawn_replicated(world, place, look).0
            });
            solid.extend(solid_of(physics, at, faces_rad, &stall_solids(STALL_M)));
            // Some are at the stalls already.
            let stall = Stage {
                id: number_of(unit),
                at,
                faces_rad,
                kind: StageKind::Stall,
            };
            let mut rng = SeededRng::new(stall.id).fork(1);
            if rng.next_f64() < self.street.visitors_per_stall {
                let id = rng.next_u64();
                let for_s = rng.range(0.0, self.street.browses_most_s.max(1.0));
                let spot = stall.spot(0);
                if !self.people.iter().any(|person| person.id == id) {
                    let mut person = self.someone_at(id, spot.0, spot.1, world);
                    person.music = Some(Music::stops(&stall, 0, spot, for_s, 0));
                    person.heard = Some(stall.id);
                    person.at_market = true;
                    visitors.push(person);
                }
            }
            if let Some(unit) = self.shops.get_mut(index) {
                unit.entities.extend(put);
            }
        }
        self.people.append(&mut visitors);
        self.street_watch.markets += 1;
        solid
    }

    /// The stalls that are out.
    pub(super) fn stalls_out(&self) -> impl Iterator<Item = Stage> {
        self.shops
            .iter()
            .filter(|unit| unit.is_stall && !unit.entities.is_empty())
            .map(|unit| {
                let ahead = LocalFrame::at(unit.counter).to_local(unit.door.to_ecef());
                Stage {
                    id: number_of(unit),
                    at: unit.counter,
                    faces_rad: ahead.x.atan2(-ahead.z),
                    kind: StageKind::Stall,
                }
            })
    }
}

/// Makes something solid that stands at a place: `boxes` are the middle and the
/// size of each of its parts, in metres.
pub(super) fn solid_of(
    physics: &mut dyn PhysicsPort,
    at: Geodetic,
    faces_rad: f64,
    boxes: &[(Vec3, Vec3)],
) -> Option<BodyId> {
    let place = PlayServer::person_transform(at, faces_rad);
    let body = physics
        .create_body(BodyDesc::new(BodyKind::Static, place))
        .ok()?;
    for (offset_m, size_m) in boxes {
        let shape = Shape::Cuboid {
            half_extents_m: *size_m * 0.5,
        };
        let _ = physics.add_collider(
            body,
            ColliderDesc {
                offset_m: *offset_m,
                ..ColliderDesc::new(shape)
            },
        );
    }
    Some(body)
}

/// Where those who come to a stall stand.
fn before((at, faces_rad): Pitch) -> Geodetic {
    let ahead_m = f64::from(TABLE_AHEAD_M) + 1.0;
    let (east, north) = (faces_rad.sin() * ahead_m, faces_rad.cos() * ahead_m);
    offset(&LocalFrame::at(at), east, north, at.height_m)
}

/// Whether a tree stands this near a place, in metres.
pub(super) fn is_by_tree(ground: &GroundTiles, at: Geodetic, within_m: f64) -> bool {
    ground.built_tiles().any(|tile| {
        tile.trees.iter().any(|tree| {
            let point = tree.point;
            let foot = Geodetic::from_degrees(point.latitude_deg, point.longitude_deg, at.height_m);
            apart(at, foot).0 < within_m
        })
    })
}
