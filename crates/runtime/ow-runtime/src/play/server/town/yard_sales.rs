//! Yard sales: on the mornings of a weekend some people sell what they no longer want from a
//! table on the grass before their house.
//!
//! The map does not say where the grass is. A sale is held beside the path from a front door
//! to the street, where there is room for it, so that no two sessions differ.

use super::buskers::{Stage, StageKind, is_in_building, is_on_road};
use super::homes::number_of;
use super::market::{Pitch, before, is_by_tree, solid_of};
use super::street_turns::StreetTurns;
use super::{
    APPEAR_WITHIN_M, INDOORS_BEYOND_M, KEEPER_COLOR, KEEPER_SALT, Premises, ShopUnit, Town,
    VANISH_BEYOND_M, offset,
};
use crate::play::GroundTiles;
use crate::play::ground::BuiltWork;
use crate::play::server::PlayServer;
use crate::spawn_replicated;
use crate::yard_sale_mesh::{YARD_SALE_M, yard_sale_solids};
use ow_agents::identity;
use ow_built::{BuiltTile, GeoPoint};
use ow_economy::Shop;
use ow_entity::World;
use ow_geo::{Geodetic, LocalFrame, TileId};
use ow_math::{DVec3, SeededRng, Vec3, hypot};
use ow_port_physics::{BodyId, PhysicsPort};
use ow_session::{Appearance, Dents, ServerArea, StandIn};

/// Mixed into the number of a house for where it stands in the order they are looked at.
const ORDER_SALT: u64 = 0x6c61_776e;
/// How far the middle of a sale is from the street's end of the path, along it, and from the
/// middle of the path, to its side, in metres.
const FROM_STREET_M: f64 = 2.6;
const BESIDE_PATH_M: f64 = 3.2;
/// The shortest path there is a sale beside, in metres.
const PATH_FROM_M: f64 = 4.2;
/// How far the ground may be over or under that under the middle, in metres.
const LEVEL_WITHIN_M: f64 = 0.35;
/// How near a trunk may be to the middle and to where those who come stand, in metres.
const CLEAR_OF_TREES_M: f64 = 1.3;
/// How far apart two places for one are, in metres.
const APART_M: f64 = 90.0;
/// How many houses are looked at closely in a tile, and at how many there may be a sale.
const HOUSES_TRIED: usize = 40;
const PLACES_MOST: usize = 6;
/// How many times the streets are looked over before a tile that has arrived is looked over
/// for sales: what stands over its edges has arrived by then.
const LOOKS_AFTER_ROUNDS: u32 = 6;
/// How many times at most a tile is waited for whose ground has not arrived.
const LOOKS_AT_LAST_ROUNDS: u32 = 60;
/// The colours of the blankets.
const BLANKETS: [[f32; 4]; 5] = [
    [0.32, 0.05, 0.06, 1.0],
    [0.06, 0.12, 0.3, 1.0],
    [0.4, 0.33, 0.2, 1.0],
    [0.08, 0.22, 0.12, 1.0],
    [0.3, 0.2, 0.32, 1.0],
];

/// A house with a good place for a yard sale before it.
pub(super) struct YardSale {
    pub(super) tile: TileId,
    /// Its number.
    house: u64,
    /// Which of the shops it is.
    shop: usize,
    /// Which way those who sell look, as a compass direction in radians.
    faces_rad: f64,
    /// On which day what is there was put out.
    day: Option<u64>,
    /// Whether it has been looked at since a player came near.
    seen: bool,
    /// What makes it solid while it is there.
    solid: Option<BodyId>,
}

impl YardSale {
    /// Lets whoever comes by go where it stood.
    pub(super) fn clear(&mut self, physics: &mut dyn PhysicsPort) {
        if let Some(body) = self.solid.take() {
            let _ = physics.remove_body(body);
        }
    }
}

/// Where a sale could be beside the path from a door to the street: on either side of it.
pub(super) fn beside_path(door: Geodetic, gate: Geodetic) -> Option<[Pitch; 2]> {
    let frame = LocalFrame::at(gate);
    let to_door = frame.to_local(door.to_ecef());
    let (east, north) = (to_door.x, -to_door.z);
    let long_m = hypot(east, north);
    if long_m < PATH_FROM_M {
        return None;
    }
    let (east, north) = (east / long_m, north / long_m);
    let faces_rad = (-east).atan2(-north);
    Some([1.0, -1.0].map(|side| {
        let aside_m = BESIDE_PATH_M * side;
        let at = offset(
            &frame,
            east * FROM_STREET_M + north * aside_m,
            north * FROM_STREET_M - east * aside_m,
            gate.height_m,
        );
        (at, faces_rad)
    }))
}

impl Town {
    /// Finds the houses that could have a yard sale in one of the tiles there are that has
    /// not been looked over yet: the one nearest to a player.
    pub(super) fn look_for_yard_sales(
        &mut self,
        players: &[DVec3],
        ceded: &[ServerArea],
        ground: &GroundTiles,
    ) {
        let mut nearest: Option<(f64, &BuiltTile, &BuiltWork)> = None;
        for (tile, worked) in ground.built_worked() {
            if self.looked_for_yard_sales.contains(&tile.id) || !self.settled.contains(&tile.id) {
                continue;
            }
            let rounds = self.looks_for_yard_sales.entry(tile.id).or_default();
            *rounds += 1;
            // Without the ground under it no place would be found, and none is looked for again.
            let has_ground = *rounds >= LOOKS_AT_LAST_ROUNDS || ground.has_ground_under(tile.id);
            if *rounds < LOOKS_AFTER_ROUNDS || !has_ground {
                continue;
            }
            let middle = tile.id.bounds().center().to_ecef();
            let away_m = players
                .iter()
                .map(|player| player.distance(middle))
                .fold(f64::MAX, f64::min);
            if nearest.is_none_or(|(least_m, ..)| away_m < least_m) {
                nearest = Some((away_m, tile, worked));
            }
        }
        // The others have their turn: it takes a while.
        if let Some((_, tile, worked)) = nearest {
            self.looks_for_yard_sales.remove(&tile.id);
            self.looked_for_yard_sales.insert(tile.id);
            self.add_yard_sales((tile, &worked.paths), ceded, ground);
        }
    }

    /// `paths` go from the doors of the houses of the tile to the street.
    fn add_yard_sales(
        &mut self,
        (tile, paths): (&BuiltTile, &[(u32, GeoPoint, GeoPoint)]),
        ceded: &[ServerArea],
        ground: &GroundTiles,
    ) {
        let mut houses: Vec<(u64, u64, [Pitch; 2])> = paths
            .iter()
            .filter_map(|&(_, door, gate)| {
                let house = number_of(door);
                let at = |point: GeoPoint| {
                    let flat = Geodetic::from_degrees(point.latitude_deg, point.longitude_deg, 0.0);
                    let near_m = tile.buildings.first().map_or(0.0, |b| f64::from(b.base_m));
                    ground
                        .surface_m(flat.latitude_rad, flat.longitude_rad, near_m)
                        .map(|height_m| Geodetic { height_m, ..flat })
                };
                let order = SeededRng::new(house ^ ORDER_SALT).next_u64();
                Some((order, house, beside_path(at(door)?, at(gate)?)?))
            })
            .collect();
        houses.sort_by_key(|(order, house, _)| (*order, *house));
        let mut places = 0;
        for (_, house, pitches) in houses.into_iter().take(HOUSES_TRIED) {
            if places >= PLACES_MOST {
                break;
            }
            let pitch = pitches
                .into_iter()
                .find_map(|pitch| self.has_room_for_sale(pitch, ground));
            let Some((at, faces_rad)) = pitch else {
                continue;
            };
            let is_apart = self
                .yard_sales
                .iter()
                .filter_map(|sale| self.shops.get(sale.shop))
                .all(|unit| super::apart(unit.counter, at).0 > APART_M);
            if !is_apart || PlayServer::is_ceded(ceded, at.to_ecef()) {
                continue;
            }
            places += 1;
            self.yard_sales.push(YardSale {
                tile: tile.id,
                house,
                shop: self.shops.len(),
                faces_rad,
                day: None,
                seen: false,
                solid: None,
            });
            self.shops.push(ShopUnit {
                shop: Shop::yard_sale(house, &self.catalogue, &self.economy),
                tile: tile.id,
                // No place on the map has this number in a tile.
                seed: SeededRng::new(house).next_u64() as u32,
                door: before((at, faces_rad)),
                counter: at,
                keeper: identity(house ^ KEEPER_SALT),
                inward_rad: 0.0,
                has_room: false,
                at_work: None,
                stands: false,
                entities: Vec::new(),
                busked: None,
                premises: Premises::Lawn,
                stage: Default::default(),
            });
        }
    }

    /// The place on the ground, if there is room at it for a sale and for those who come.
    pub(super) fn has_room_for_sale(
        &self,
        (at, faces_rad): Pitch,
        ground: &GroundTiles,
    ) -> Option<Pitch> {
        let height =
            |at: Geodetic| ground.surface_m(at.latitude_rad, at.longitude_rad, at.height_m);
        let under = Geodetic {
            height_m: height(at)?,
            ..at
        };
        let stage = Stage {
            id: 0,
            at: under,
            faces_rad,
            kind: StageKind::Stall,
        };
        let frame = LocalFrame::at(under);
        let half = YARD_SALE_M.as_dvec3() * 0.5;
        let (sin, cos) = faces_rad.sin_cos();
        let corners = [
            (-1.0, -1.0),
            (1.0, -1.0),
            (1.0, 1.0),
            (-1.0, 1.0),
            (0.0, 0.0),
        ];
        let corners = corners.map(|(right, ahead)| {
            let (right, ahead) = (right * half.x, ahead * half.z);
            let (east, north) = (cos * right + sin * ahead, cos * ahead - sin * right);
            offset(&frame, east, north, under.height_m)
        });
        let spots = (0..stage.places()).map(|place| stage.spot(place).0);
        let is_free = corners.into_iter().chain(spots).all(|at| {
            height(at).is_some_and(|up| (up - under.height_m).abs() < LEVEL_WITHIN_M)
                && !is_on_road(&self.stretches, at)
                && !is_in_building(ground, at)
                && !is_by_tree(ground, at, CLEAR_OF_TREES_M)
        });
        is_free.then_some((under, faces_rad))
    }

    /// Has the tables near `players` put out when there are sales, and taken in after it.
    /// `day` is the day it is, on one with sales. Nobody sees either happen. Returns where
    /// one was put out, if any was.
    pub(super) fn set_yard_sales_out(
        &mut self,
        turns: &StreetTurns,
        players: &[DVec3],
        physics: &mut dyn PhysicsPort,
        world: &mut World,
    ) -> Option<Geodetic> {
        let mut came = None;
        for sale in &mut self.yard_sales {
            let Some(unit) = self.shops.get_mut(sale.shop) else {
                continue;
            };
            let at = unit.counter.to_ecef();
            let near_m = players
                .iter()
                .map(|player| player.distance(at))
                .fold(f64::MAX, f64::min);
            let is_there = unit.is_set_up();
            let first_seen = !sale.seen;
            sale.seen = near_m < APPEAR_WITHIN_M;
            let day = turns.at(at).yard_sales;
            let sold = day.and_then(|day| Some((day, self.street.has_yard_sale(sale.house, day)?)));
            let comes = !is_there
                && self.stretches.contains_key(&sale.tile)
                && near_m < APPEAR_WITHIN_M
                && (first_seen || near_m > INDOORS_BEYOND_M);
            let is_over = sold.is_none_or(|(day, _)| sale.day != Some(day));
            let leaves =
                is_there && (near_m > VANISH_BEYOND_M || (is_over && near_m > INDOORS_BEYOND_M));
            if let Some((day, things)) = sold.filter(|_| comes) {
                if sale.day != Some(day) {
                    sale.day = Some(day);
                    unit.shop = Shop::yard_sale(things, &self.catalogue, &self.economy);
                }
                sale.solid = put_out(unit, sale, self.person_size, physics, world);
                came = Some(unit.counter);
            } else if leaves {
                sale.clear(physics);
                for entity in unit.entities.drain(..) {
                    world.despawn(entity);
                }
            }
        }
        came
    }
}

/// Puts the table and all else out, with whoever sells behind it, and returns what makes it
/// solid.
fn put_out(
    unit: &mut ShopUnit,
    sale: &YardSale,
    person: Vec3,
    physics: &mut dyn PhysicsPort,
    world: &mut World,
) -> Option<BodyId> {
    let figure = |kind, size, color| Appearance::Figure {
        kind,
        size,
        color,
        ground_drop: 0.0,
        dents: Dents::NONE,
    };
    let blanket = BLANKETS[(sale.house % BLANKETS.len() as u64) as usize];
    let stands = PlayServer::person_transform(unit.counter, sale.faces_rad);
    unit.entities.extend([
        spawn_replicated(
            world,
            stands,
            figure(StandIn::YardSale, YARD_SALE_M, blanket),
        )
        .0,
        spawn_replicated(world, stands, figure(StandIn::Person, person, KEEPER_COLOR)).0,
    ]);
    solid_of(physics, unit.counter, sale.faces_rad, &yard_sale_solids())
}
