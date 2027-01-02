//! Street markets: rows of stalls along wide footpaths on some mornings.
//!
//! The map does not say where markets are held. One is held where a footpath
//! near shops has room beside it for enough stalls: a street without cars.
//! A stall is a shop whose keeper stands in the open.

use super::booths::Booths;
use super::buskers::{Music, Stage, StageKind, is_in_one, is_looked_at, looked_at_m, number_of};
use super::street_turns::StreetTurns;
use super::{
    APPEAR_WITHIN_M, INDOORS_BEYOND_M, KEEPER_COLOR, KEEPER_SALT, POPULATE_EVERY_TICKS, Person,
    Premises, ShopUnit, Stretch, Town, VANISH_BEYOND_M, apart, offset,
};
use crate::garland_mesh::color_of;
use crate::play::GroundTiles;
use crate::play::server::PlayServer;
use crate::spawn_replicated;
use crate::stall_mesh::{TABLE_AHEAD_M, TABLE_M, TABLE_UP_M, stall_solids};
use ow_agents::{Festival, identity};
use ow_built::{Building, Nearby, RoadKind};
use ow_economy::{Shop, ShopKind};
use ow_entity::World;
use ow_geo::{Geodetic, LocalFrame, TileId};
use ow_math::{DVec3, SeededRng, Vec3};
use ow_port_physics::{BodyDesc, BodyId, BodyKind, ColliderDesc, PhysicsPort, Shape};
use ow_props::Prop;
use ow_session::{Appearance, PrimitiveShape, ServerArea, StandIn};
use std::collections::BTreeMap;

/// How far apart the middles of two stalls beside each other are, how far
/// they are from the middle of the footpath, and how far from its ends, in
/// metres.
pub(super) const STALL_EVERY_M: f64 = 4.4;
pub(super) const FROM_PATH_M: f64 = 3.3;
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
/// How far from the middle of its footpath any part of a stall is at most, in
/// metres, and a little more, as every footpath is measured in its own frame.
const STALL_REACH_M: f64 = 8.0;
/// The fewest stalls that make a market, and the most there are.
const STALLS_LEAST: usize = 8;
const STALLS_MOST: usize = 18;
/// How near a stall a shop has to be to be on its street, in metres.
const SHOPS_WITHIN_M: f64 = 30.0;
/// How far apart two markets are, in metres.
const MARKETS_APART_M: f64 = 800.0;
/// Mixed into a tile's number for the stalls of its market.
const STALLS_SALT: u64 = 0x6d61_726b_6574;

/// Less than a radian of latitude is anywhere, in metres.
const LEAST_M_PER_RAD: f64 = 6_300_000.0;
/// A place for a stall, and the compass direction its keeper faces.
pub(super) type Pitch = (Geodetic, f64);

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
    /// The festival its stalls are out for, while they are.
    pub(super) out_for: Option<Festival>,
    /// The festival the stalls have their goods for.
    stocked_for: Option<Festival>,
    /// The booths with games that stand among them at a festival.
    pub(super) booths: Booths,
}

/// How many places along a footpath are looked at in a tick. Each takes up to a tenth of a
/// millisecond.
const PLACES_A_TICK: usize = 16;

/// The footpaths that are looked over for where a market can be held, a stretch a tick.
pub(super) struct Search {
    /// Those still to be looked over, the next one last: the tile, the place among its
    /// stretches, and the doors of the shops that may be near.
    footpaths: Vec<(TileId, usize, Vec<Geodetic>)>,
    /// How many places along the next one have been looked at, and those where a stall can
    /// stand.
    looked: (usize, Vec<Pitch>),
    /// The best place found so far in each tile, after how many shops are by it.
    found: BTreeMap<TileId, (usize, Vec<Pitch>)>,
}

impl Market {
    /// Lets whoever comes by walk where the stalls were.
    pub(super) fn clear(&mut self, physics: &mut dyn PhysicsPort) {
        self.out_for = None;
        for body in self.solid.drain(..) {
            let _ = physics.remove_body(body);
        }
    }
}

/// How many stalls fit along one side of a footpath.
fn stalls_beside(stretch: &Stretch) -> usize {
    let length_m = ow_traffic::length_of(&stretch.line);
    ((length_m - 2.0 * FROM_ENDS_M) / STALL_EVERY_M)
        .floor()
        .max(0.0) as usize
}

/// Those of `doors`, each also in Earth-centred metres, that may be near a
/// stall beside a footpath: at least all that are.
fn doors_by(stretch: &Stretch, doors: &[(Geodetic, DVec3)]) -> Vec<Geodetic> {
    doors
        .iter()
        .filter(|(_, at)| stretch.is_near(*at, SHOPS_WITHIN_M + STALL_REACH_M))
        .map(|(door, _)| *door)
        .collect()
}

/// Whether two places are less than so many metres apart over the ground.
/// Most are far north or south of each other, which is quick to find out.
fn is_within(at: Geodetic, other: Geodetic, within_m: f64) -> bool {
    let north_m = (other.latitude_rad - at.latitude_rad).abs() * LEAST_M_PER_RAD;
    north_m <= within_m && apart(at, other).0 < within_m
}

/// How many of these doors of shops are by a row of stalls.
fn shops_by(pitches: &[Pitch], doors: &[Geodetic]) -> usize {
    doors
        .iter()
        .filter(|door| {
            pitches
                .iter()
                .any(|(at, _)| is_within(*at, **door, SHOPS_WITHIN_M))
        })
        .count()
}

/// The part of a row of places for stalls with the most shops beside it, as
/// long as a market is at most, and how many shops that is.
fn best_part(pitches: &[Pitch], doors: &[Geodetic]) -> (usize, Vec<Pitch>) {
    if pitches.len() <= STALLS_MOST {
        return (shops_by(pitches, doors), pitches.to_vec());
    }
    pitches
        .windows(STALLS_MOST)
        .step_by(STALLS_MOST / 3)
        .map(|part| (shops_by(part, doors), part.to_vec()))
        .max_by_key(|(shops, _)| *shops)
        .unwrap_or_default()
}

/// Whether a place is on the part of one of these roads that cars use.
fn is_driven(roads: &[&Stretch], at: Geodetic) -> bool {
    let place = at.to_ecef();
    roads.iter().any(|road| road.is_driven_at(place))
}

impl Town {
    /// Whether a stall of a market, held now or not, has its place within so many metres.
    pub(in crate::play::server) fn has_market_at(&self, at: Geodetic, within_m: f64) -> bool {
        let mut stalls = (self.markets.iter())
            .filter_map(|market| self.shops.get(market.stalls.clone()))
            .flatten();
        stalls.any(|stall| is_within(at, stall.counter, within_m))
    }

    /// Puts the stalls out in the markets near `players` that are to be held,
    /// and takes them in after it. Nobody sees either happen. Returns how
    /// many stalls were put out and where, if any were. None is put where one of `stages` or
    /// its crowd is. At a festival they sell its food, and some places are left to booths.
    pub(super) fn set_markets_out(
        &mut self,
        turns: &StreetTurns,
        stages: &[Stage],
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
            let first = self.shops.get(stalls.start).map(|unit| unit.counter);
            let turn = first.map(|at| *turns.at(at.to_ecef())).unwrap_or_default();
            let (is_held, festival) = (turn.has_market, turn.festival.map(|held| held.festival));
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
                .get(stalls.clone())
                .is_some_and(|units| units.iter().any(|unit| unit.is_set_up()));
            let is_there = self.stretches.contains_key(&market.tile);
            let first_seen = market.seen.is_none();
            // For a festival they are set out anew.
            let stays = is_held && market.out_for == festival;
            let puts_out = is_held
                && is_there
                && !is_out
                && near_m < APPEAR_WITHIN_M
                && (first_seen || near_m > INDOORS_BEYOND_M);
            let takes_in =
                is_out && (near_m > VANISH_BEYOND_M || (!stays && near_m > INDOORS_BEYOND_M));
            if let Some(market) = self.markets.get_mut(index) {
                market.seen = (near_m < APPEAR_WITHIN_M).then_some(is_held);
            }
            if puts_out {
                put_out = first.map(|at| (stalls.len(), at));
                self.stock_for(index, festival);
                let solid = self.put_stalls_out(stalls, (stages, festival), physics, world);
                if let Some(market) = self.markets.get_mut(index) {
                    market.solid = solid;
                    market.out_for = festival;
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

    /// Has the stalls of a market sell the food of a festival, or what they usually do after it.
    fn stock_for(&mut self, index: usize, festival: Option<Festival>) {
        let Some(market) = self.markets.get_mut(index) else {
            return;
        };
        if market.stocked_for == festival {
            return;
        }
        market.stocked_for = festival;
        let (catalogue, rules) = (&self.catalogue, &self.economy);
        let stalls = market.stalls.clone();
        for unit in self.shops.get_mut(stalls).unwrap_or_default() {
            let (kind, seed) = (unit.shop.kind, u64::from(unit.seed));
            unit.shop = match festival {
                // Those that sell what was grown stay as they are.
                Some(festival) if kind == ShopKind::Cafe => {
                    Shop::stocked_with(kind, festival.word(), seed, catalogue, rules)
                }
                _ => Shop::stocked(kind, seed, catalogue, rules),
            };
        }
    }

    /// Begins to look for where a market can be held in the tiles near `players` that
    /// have not been looked over yet, unless others are still being looked over.
    pub(super) fn look_for_markets(&mut self, players: &[DVec3]) {
        if self.market_search.is_some() {
            return;
        }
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
        if near.is_empty() {
            return;
        }
        let doors: Vec<(Geodetic, DVec3)> = self
            .shops
            .iter()
            .filter(|unit| unit.is_indoors())
            .map(|unit| (unit.door, unit.door.to_ecef()))
            .collect();
        let least = self.street.market_shops_least;
        let mut footpaths = Vec::new();
        for tile in near {
            self.looked_for_markets.insert(tile);
            for (index, stretch) in self.stretches.get(&tile).into_iter().flatten().enumerate() {
                if stretch.kind != RoadKind::Path || stalls_beside(stretch) * 2 < STALLS_LEAST {
                    continue;
                }
                let doors = doors_by(stretch, &doors);
                // There are never more shops by a market than these.
                if doors.len() as f64 >= least {
                    footpaths.push((tile, index, doors));
                }
            }
        }
        // The first is taken from the end.
        footpaths.reverse();
        self.market_search = Some(Search {
            footpaths,
            looked: (0, Vec::new()),
            found: BTreeMap::new(),
        });
    }

    /// Looks over a little more of the next footpath that a market may be held on, and once the
    /// last is done chooses where the markets are.
    pub(super) fn search_for_markets(&mut self, ceded: &[ServerArea], ground: &GroundTiles) {
        let Some(mut search) = self.market_search.take() else {
            return;
        };
        if let Some((tile, index, doors)) = search.footpaths.pop() {
            let stretch = self.stretches.get(&tile).and_then(|list| list.get(index));
            let (looked_at, mut pitches) = std::mem::take(&mut search.looked);
            if let Some(stretch) = stretch {
                let until = stalls_beside(stretch).min(looked_at + PLACES_A_TICK);
                pitches.extend(self.pitches_along(stretch, looked_at..until, &doors, ground));
                if until < stalls_beside(stretch) {
                    search.looked = (until, pitches);
                    search.footpaths.push((tile, index, doors));
                    self.market_search = Some(search);
                    return;
                }
                if pitches.len() >= STALLS_LEAST {
                    let (shops, pitches) = best_part(&pitches, &doors);
                    let best = search.found.get(&tile);
                    let is_best = best
                        .is_none_or(|(most, best)| (shops, pitches.len()) >= (*most, best.len()));
                    if is_best {
                        search.found.insert(tile, (shops, pitches));
                    }
                }
            }
            self.market_search = Some(search);
            return;
        }
        let least = self.street.market_shops_least;
        let mut found: Vec<(usize, TileId, Vec<Pitch>)> = search
            .found
            .into_iter()
            .filter(|(_, (shops, _))| *shops as f64 >= least)
            .map(|(tile, (shops, pitches))| (shops, tile, pitches))
            .collect();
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
                    inward_rad: 0.0,
                    has_room: false,
                    at_work: None,
                    stands: false,
                    entities: Vec::new(),
                    busked: None,
                    premises: Premises::Stall,
                    stage: Default::default(),
                });
            }
            self.markets.push(Market {
                tile,
                stalls: begins..self.shops.len(),
                seen: None,
                solid: Vec::new(),
                out_for: None,
                stocked_for: None,
                booths: Booths::default(),
            });
            // Whether it is held now is found out at once.
            self.since_populated = POPULATE_EVERY_TICKS;
        }
    }

    /// Where stalls can stand along a footpath, on both sides of it, clear of
    /// the `doors` of shops. Only these of its places are looked at, by their numbers.
    fn pitches_along(
        &self,
        stretch: &Stretch,
        places: std::ops::Range<usize>,
        doors: &[Geodetic],
        ground: &GroundTiles,
    ) -> Vec<Pitch> {
        let roads = self.roads_by(stretch);
        let middle = stretch.middle();
        let reach_m = stretch.reach_m() + STALL_REACH_M;
        let buildings: Vec<&Building> = ground
            .built_tiles_near(middle, looked_at_m(reach_m))
            .flat_map(|tile| &tile.buildings)
            .filter(|building| is_looked_at(building, middle, reach_m))
            .collect();
        let mut pitches = Vec::new();
        for place in places {
            let along_m = FROM_ENDS_M + (place as f64 + 0.5) * STALL_EVERY_M;
            for side in [1.0, -1.0] {
                pitches.extend(self.pitch_at(
                    stretch,
                    (&roads, &buildings, doors),
                    along_m,
                    side,
                    ground,
                ));
            }
        }
        pitches
    }

    /// The place beside a footpath so far along it, if a stall can stand
    /// there: `side` is 1 for the right of it and -1 for the left. `roads`,
    /// `buildings` and `doors` of shops are those that may come near it.
    fn pitch_at(
        &self,
        stretch: &Stretch,
        (roads, buildings, doors): (&[&Stretch], &[&Building], &[Geodetic]),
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
        // Most places are too near a road, which is quick to find out.
        let place = middle.to_ecef();
        let is_by_road = roads.iter().any(|other| {
            if other.kind == RoadKind::Path {
                !std::ptr::eq(*other, stretch) && other.is_near(place, CLEAR_OF_PATHS_M)
            } else {
                other.is_near(place, CLEAR_OF_ROADS_M)
            }
        });
        if is_by_road {
            return None;
        }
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
                && !is_driven(roads, corner)
                && !is_in_one(buildings.iter().copied(), corner);
            if !is_free {
                return None;
            }
        }
        let is_by_door = doors
            .iter()
            .any(|door| is_within(middle, *door, CLEAR_OF_DOORS_M));
        (!is_by_door && !is_by_tree(ground, middle, CLEAR_OF_TREES_M))
            .then_some((middle, faces_rad))
    }

    /// The roads and footpaths that may be near a stall beside a footpath.
    fn roads_by(&self, stretch: &Stretch) -> Vec<&Stretch> {
        let (middle, reach_m) = (stretch.middle().to_ecef(), stretch.reach_m());
        // The widest road keeps stalls no farther off than this, and the corner of the square
        // that is looked at below is half as far again.
        let clear_m = self.stretches.widest_m().max(CLEAR_OF_ROADS_M);
        let most_m = (reach_m + STALL_REACH_M + clear_m) * 1.5;
        self.stretches
            .tiles_near(middle, most_m)
            .flat_map(|(_, list)| list)
            .filter(|other| {
                let local = other.frame.to_local(middle);
                // How far out cars drive, or a stall has to stay.
                let clear_m = other.side_m.max(CLEAR_OF_ROADS_M);
                let within_m = reach_m + STALL_REACH_M + clear_m;
                other.may_be_near((local.x, -local.z), within_m)
            })
            .collect()
    }

    /// Puts stalls out, and returns what makes them solid.
    fn put_stalls_out(
        &mut self,
        stalls: std::ops::Range<usize>,
        (stages, festival): (&[Stage], Option<Festival>),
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
            let of = self.markets.iter().find(|it| it.stalls.contains(&index));
            let has_booth = festival.is_some() && of.is_some_and(|it| it.booths.has(index));
            if has_booth || stages.iter().any(|stage| stage.needs(at)) {
                continue;
            }
            let frame = LocalFrame::at(at);
            let ahead = frame.to_local(front.to_ecef());
            let faces_rad = ahead.x.atan2(-ahead.z);
            let table = offset(
                &frame,
                faces_rad.sin() * f64::from(TABLE_AHEAD_M),
                faces_rad.cos() * f64::from(TABLE_AHEAD_M),
                at.height_m + f64::from(TABLE_UP_M) * 0.5,
            );
            // Those that sell the food of a festival have its colour.
            let cloth = match festival {
                Some(festival) if unit.shop.kind == ShopKind::Cafe => color_of(festival),
                _ => CLOTHS[unit.seed as usize % CLOTHS.len()],
            };
            let put = [
                (
                    at,
                    Appearance::Figure {
                        kind: StandIn::Stall,
                        size: STALL_M,
                        color: cloth,
                        ground_drop: 0.0,
                        dents: ow_session::Dents::NONE,
                    },
                ),
                (
                    table,
                    Appearance::Primitive {
                        shape: PrimitiveShape::Prop(Prop::StallTable),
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
                        dents: ow_session::Dents::NONE,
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

    /// The stalls and the food trucks that are out.
    pub(super) fn stalls_out(&self) -> impl Iterator<Item = Stage> {
        self.shops
            .iter()
            .filter(|unit| !unit.is_indoors() && unit.is_set_up())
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
pub(in crate::play::server) fn solid_of(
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
pub(super) fn before((at, faces_rad): Pitch) -> Geodetic {
    let ahead_m = f64::from(TABLE_AHEAD_M) + 1.0;
    let (east, north) = (faces_rad.sin() * ahead_m, faces_rad.cos() * ahead_m);
    offset(&LocalFrame::at(at), east, north, at.height_m)
}

/// Whether a tree stands this near a place, in metres.
pub(in crate::play::server) fn is_by_tree(
    ground: &GroundTiles,
    at: Geodetic,
    within_m: f64,
) -> bool {
    let nearby = Nearby::new(at, within_m);
    ground.built_tiles_round(at, within_m).any(|tile| {
        let mut trees =
            (tile.trees.iter()).filter(|tree| !tree.is_gone() && nearby.has(tree.point));
        trees.any(|tree| {
            let point = tree.point;
            let foot = Geodetic::from_degrees(point.latitude_deg, point.longitude_deg, at.height_m);
            is_within(at, foot, within_m)
        })
    })
}

#[cfg(test)]
mod tests {
    use super::super::buskers::is_in_one;
    use super::super::inside;
    use super::*;
    use crate::play::server::open_ground::from_side_m;
    use ow_built::{GeoPoint, Roof};

    fn start() -> Geodetic {
        Geodetic::from_degrees(34.015, -118.497, 0.0)
    }

    /// Places all over a square of 160 m around the start.
    fn places() -> impl Iterator<Item = Geodetic> {
        let frame = LocalFrame::at(start());
        (0..6_400).map(move |number| {
            let (east, north) = ((number % 80) as f64, (number / 80) as f64);
            offset(&frame, east * 2.0 - 79.3, north * 2.0 - 79.1, 25.0)
        })
    }

    #[test]
    fn a_road_is_near_exactly_where_its_line_is() {
        let line = vec![(-30.0, -12.0), (4.0, 9.0), (6.0, 41.0)];
        let mut road = Stretch {
            is_on_foot: false,
            kind: RoadKind::Residential,
            frame: LocalFrame::at(start()),
            bounds: Stretch::bounds_of(&line),
            heights: vec![20.0; line.len()],
            line,
            side_m: 9.0,
            stops: (None, None),
            slots: Vec::new(),
        };
        let mut near = 0;
        for at in places() {
            let place = at.to_ecef();
            let local = road.frame.to_local(place);
            let off_m = road
                .line
                .windows(2)
                .map(|side| from_side_m((local.x, -local.z), side[0], side[1]))
                .fold(f64::MAX, f64::min);
            assert_eq!(road.is_near(place, 20.0), off_m < 20.0);
            near += usize::from(off_m < 20.0);
        }
        assert!((500..6_000).contains(&near), "{near} places are near it");
        // Cars drive on a road, and never on a footpath.
        let on_it = offset(&road.frame, -13.0, -1.5, 20.0).to_ecef();
        assert!(road.is_driven_at(on_it));
        road.kind = RoadKind::Path;
        assert!(!road.is_driven_at(on_it));
    }

    #[test]
    fn a_place_is_in_a_building_exactly_where_its_walls_are_around_it() {
        let frame = LocalFrame::at(start());
        // An L that stands askew.
        let corners = [
            (-31.0, -22.0),
            (24.0, -35.0),
            (30.0, -9.0),
            (2.0, -3.0),
            (11.0, 33.0),
            (-16.0, 40.0),
        ];
        let building = Building {
            footprint: corners
                .iter()
                .map(|(east, north)| {
                    let at = offset(&frame, *east, *north, 0.0);
                    GeoPoint {
                        longitude_deg: at.longitude_deg(),
                        latitude_deg: at.latitude_deg(),
                    }
                })
                .collect(),
            base_m: 0.0,
            height_m: 6.0,
            roof: Roof::Flat,
            roof_height_m: 0.0,
            wall_color: [0; 3],
            roof_color: [0; 3],
            purpose: ow_built::Purpose::Other,
            style: ow_built::Style::Plain,
            ground_m: Vec::new(),
            courts: Vec::new(),
            stilts: None,
        };
        let mut within = 0;
        for at in places() {
            let local = frame.to_local(at.to_ecef());
            let is_in = inside(&corners, (local.x, -local.z));
            assert_eq!(is_in_one([&building], at), is_in);
            // Whatever is looked at from a place is looked at from near it.
            assert!(!is_in || is_looked_at(&building, start(), 120.0));
            within += usize::from(is_in);
        }
        assert!((300..3_000).contains(&within), "{within} places are in it");
    }

    #[test]
    fn places_are_within_reach_exactly_when_they_are_that_near() {
        for at in places() {
            assert_eq!(is_within(start(), at, 30.0), apart(start(), at).0 < 30.0);
        }
    }
}
