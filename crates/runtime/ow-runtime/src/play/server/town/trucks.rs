//! Food trucks: one stands at a kerb or in a car park near shops at lunch
//! and in the evening, and sells from its window as a stall does.
//!
//! The map does not say where they stop. One stops where a car would be
//! parked and where shops are near, always in the same places.

use super::buskers::{Stage, StageKind, is_in_building, is_on_road, number_of};
use super::market::{before, is_by_tree, solid_of};
use super::street_turns::StreetTurns;
use super::{
    APPEAR_WITHIN_M, INDOORS_BEYOND_M, KEEPER_COLOR, KEEPER_SALT, Premises, ShopUnit, Town,
    VANISH_BEYOND_M, offset,
};
use crate::play::GroundTiles;
use crate::play::server::PlayServer;
use crate::play::server::traffic::car_transform;
use crate::spawn_replicated;
use crate::truck_mesh::{TRUCK_FLOOR_M, TRUCK_M};
use ow_agents::identity;
use ow_built::{GeoPoint, ParkingPlace};
use ow_economy::{Shop, ShopKind};
use ow_entity::World;
use ow_geo::{Geodetic, LocalFrame, TileId};
use ow_math::{DVec3, SeededRng, Vec3};
use ow_port_physics::{BodyId, PhysicsPort};
use ow_session::{Appearance, ServerArea, StandIn};
use std::f64::consts::FRAC_PI_2;

/// Mixed into a tile's number for the truck that stops in it.
const TRUCK_SALT: u64 = 0x7472_7563_6b73;
/// How near a shop has to be to count, in metres.
const SHOPS_WITHIN_M: f64 = 70.0;
/// How far apart two trucks of the same tile are, in metres.
const TRUCKS_APART_M: f64 = 200.0;
/// How far one is from the edges of its tile, in metres, so that trucks of
/// two tiles are not side by side.
const FROM_EDGES_M: f64 = 25.0;
/// A radian of latitude, in metres.
const M_PER_RAD: f64 = 6_371_000.0;
/// How steeply the road may climb where one stops, in metres up for each
/// metre along.
const LEVEL_CLIMB: f64 = 0.05;
/// How far the ground before the window may be over or under that under the
/// truck, in metres.
const LEVEL_WITHIN_M: f64 = 0.4;
/// How near a trunk may be to where those who buy stand, in metres.
const CLEAR_OF_TREES_M: f64 = 1.0;
/// How many times the streets are looked over before a tile that has arrived is
/// looked over for trucks: about three seconds.
const LOOKS_AFTER_ROUNDS: u32 = 6;
/// How many times at most a tile is waited for whose ground has not arrived.
const LOOKS_AT_LAST_ROUNDS: u32 = 60;
/// How many places are looked at closely in a tile, and at how many of them a
/// truck may stop.
const PLACES_TRIED: usize = 40;
const TRUCKS_MOST: usize = 5;
/// How near the middle of a truck no car may stand, in metres: that is its
/// own place, and in a car park those beside it.
pub(in crate::play::server) const CLEAR_OF_CARS_M: f64 = 5.0;
/// How far from the middle of the truck to its window whoever sells stands,
/// in metres.
const KEEPER_ASIDE_M: f64 = 0.4;
/// The colours of the trucks.
const PAINTS: [[f32; 4]; 6] = [
    [0.62, 0.09, 0.05, 1.0],
    [0.05, 0.3, 0.32, 1.0],
    [0.78, 0.4, 0.04, 1.0],
    [0.12, 0.13, 0.15, 1.0],
    [0.2, 0.36, 0.1, 1.0],
    [0.42, 0.1, 0.27, 1.0],
];

/// A good place for a food truck to stop.
pub(super) struct FoodTruck {
    pub(super) tile: TileId,
    /// Which of the shops it is, if one comes: not every good place has one.
    shop: Option<usize>,
    /// Where it stands, in Earth-centred metres.
    at: DVec3,
    /// The compass direction it faces, in radians, and how steeply the road
    /// climbs that way.
    heading_rad: f64,
    climb: f64,
    /// Whether it has been looked at since a player came near.
    seen: bool,
    /// What makes it solid while it is there.
    solid: Option<BodyId>,
}

impl FoodTruck {
    /// Lets whoever comes by go where it stood.
    pub(super) fn clear(&mut self, physics: &mut dyn PhysicsPort) {
        if let Some(body) = self.solid.take() {
            let _ = physics.remove_body(body);
        }
    }
}

/// Whether a place is well away from the edges of its tile.
fn is_well_within(tile: TileId, point: GeoPoint) -> bool {
    let bounds = tile.bounds();
    let (east, north) = (
        point.longitude_deg.to_radians(),
        point.latitude_deg.to_radians(),
    );
    let north_m = (north - bounds.south_rad).min(bounds.north_rad - north) * M_PER_RAD;
    let east_m = (east - bounds.west_rad).min(bounds.east_rad - east) * M_PER_RAD * north.cos();
    north_m > FROM_EDGES_M && east_m > FROM_EDGES_M
}

/// The compass direction its window faces, in radians.
fn sells_to(heading_rad: f64) -> f64 {
    heading_rad + FRAC_PI_2
}

impl Town {
    /// Where trucks stop, whether or not they are there, in Earth-centred
    /// metres.
    pub(in crate::play::server) fn truck_places(&self) -> impl Iterator<Item = DVec3> + '_ {
        let comes = self.trucks.iter().filter(|truck| truck.shop.is_some());
        comes.map(|truck| truck.at)
    }

    /// Finds where a truck stops in the tiles near `players` that have not
    /// been looked over yet. `places` are the places in each tile where cars
    /// are parked.
    pub(super) fn look_for_trucks<'a>(
        &mut self,
        places: impl Iterator<Item = (TileId, Vec<(&'a ParkingPlace, DVec3)>)>,
        players: &[DVec3],
        ceded: &[ServerArea],
        ground: &GroundTiles,
    ) {
        for (tile, places) in places {
            let is_near = |at: DVec3| players.iter().any(|to| to.distance(at) < APPEAR_WITHIN_M);
            if self.looked_for_trucks.contains(&tile)
                || !self.settled.contains(&tile)
                || !places.iter().any(|(_, at)| is_near(*at))
            {
                continue;
            }
            // Once what is over its edges has had time to arrive, so that everybody
            // finds the same places.
            let rounds = self.looks_for_trucks.entry(tile).or_default();
            *rounds += 1;
            // Without the ground under it no place would be found, and none is looked for again.
            let has_ground = *rounds >= LOOKS_AT_LAST_ROUNDS || ground.has_ground_under(tile);
            if *rounds < LOOKS_AFTER_ROUNDS || !has_ground {
                continue;
            }
            self.looks_for_trucks.remove(&tile);
            self.looked_for_trucks.insert(tile);
            let salted = (u64::from(tile.x) << 32) ^ u64::from(tile.y) ^ TRUCK_SALT;
            let seed = SeededRng::new(salted).next_u64();
            let doors: Vec<DVec3> = self
                .shops
                .iter()
                .filter(|unit| unit.is_indoors())
                .map(|unit| unit.door.to_ecef())
                .collect();
            let mut near: Vec<(u64, &ParkingPlace, DVec3)> = places
                .into_iter()
                .filter(|(place, _)| {
                    place.climb.abs() < LEVEL_CLIMB && is_well_within(tile, place.point)
                })
                .filter(|(_, at)| {
                    let by = doors
                        .iter()
                        .filter(|door| door.distance(*at) < SHOPS_WITHIN_M);
                    by.count() as f64 >= self.street.truck_shops_least.max(1.0)
                        && !PlayServer::is_ceded(ceded, *at)
                })
                .map(|(place, at)| {
                    let drawn = SeededRng::new(seed).fork(u64::from(place.number));
                    (drawn.clone().next_u64(), place, at)
                })
                .collect();
            near.sort_by_key(|(drawn, _, _)| *drawn);
            let mut tried = 0;
            let mut chosen = 0;
            for (seed, place, at) in near {
                let is_apart = self
                    .trucks
                    .iter()
                    .filter(|other| other.tile == tile)
                    .all(|other| other.at.distance(at) > TRUCKS_APART_M);
                if !is_apart {
                    continue;
                }
                tried += 1;
                if tried > PLACES_TRIED || chosen >= TRUCKS_MOST {
                    break;
                }
                let Some(under) = self.can_sell_from(place, ground) else {
                    continue;
                };
                chosen += 1;
                self.add_truck(tile, seed, (place, at), under);
            }
        }
    }

    /// Notes that a truck of this number stops at a place, over the ground
    /// `under` it.
    fn add_truck(
        &mut self,
        tile: TileId,
        seed: u64,
        (place, at): (&ParkingPlace, DVec3),
        under: Geodetic,
    ) {
        let comes = SeededRng::new(seed).next_f64() < self.street.truck_share;
        self.trucks.push(FoodTruck {
            tile,
            shop: comes.then_some(self.shops.len()),
            at,
            heading_rad: place.heading_rad,
            climb: place.climb,
            seen: false,
            solid: None,
        });
        if !comes {
            return;
        }
        self.shops.push(ShopUnit {
            shop: Shop::stocked(ShopKind::Food, seed, &self.catalogue, &self.economy),
            tile,
            // No place on the map has this number in a tile.
            seed: seed as u32,
            door: before((under, sells_to(place.heading_rad))),
            counter: under,
            keeper: identity(seed ^ KEEPER_SALT),
            inward_rad: 0.0,
            has_room: false,
            at_work: None,
            stands: false,
            entities: Vec::new(),
            busked: None,
            premises: Premises::Truck,
            stage: Default::default(),
        });
    }

    /// The ground under a truck at a place, if there is room before its
    /// window for those who buy.
    fn can_sell_from(&self, place: &ParkingPlace, ground: &GroundTiles) -> Option<Geodetic> {
        let point = place.point;
        let near_m = f64::from(place.base_m);
        let mut under = Geodetic::from_degrees(point.latitude_deg, point.longitude_deg, near_m);
        let height = |at: Geodetic| ground.surface_m(at.latitude_rad, at.longitude_rad, near_m);
        under.height_m = height(under)?;
        let faces_rad = sells_to(place.heading_rad);
        let stage = Stage {
            id: 0,
            at: under,
            faces_rad,
            kind: StageKind::Stall,
        };
        if is_in_building(ground, under) {
            return None;
        }
        let is_free = (0..stage.places())
            .map(|place| stage.spot(place).0)
            .all(|at| {
                height(at).is_some_and(|up| (up - under.height_m).abs() < LEVEL_WITHIN_M)
                    && !is_on_road(&self.stretches, at)
                    && !is_in_building(ground, at)
                    && !is_by_tree(ground, at, CLEAR_OF_TREES_M)
            });
        is_free.then_some(under)
    }

    /// Has the trucks near `players` come when they are to be there, and
    /// leave after it. Nobody sees either happen. Returns where one came to,
    /// if any did.
    pub(super) fn set_trucks_out(
        &mut self,
        turns: &StreetTurns,
        players: &[DVec3],
        physics: &mut dyn PhysicsPort,
        world: &mut World,
    ) -> Option<Geodetic> {
        let mut came = None;
        for truck in &mut self.trucks {
            let Some(unit) = truck.shop.and_then(|shop| self.shops.get_mut(shop)) else {
                continue;
            };
            let near_m = players
                .iter()
                .map(|player| player.distance(truck.at))
                .fold(f64::MAX, f64::min);
            let are_out = turns.at(truck.at).has_trucks;
            let is_there = unit.is_set_up();
            let first_seen = !truck.seen;
            truck.seen = near_m < APPEAR_WITHIN_M;
            let is_taken = self
                .parked
                .iter()
                .any(|car| car.to_ecef().distance(truck.at) < CLEAR_OF_CARS_M);
            let comes = are_out
                && !is_there
                && !is_taken
                && self.stretches.contains_key(&truck.tile)
                && near_m < APPEAR_WITHIN_M
                && (first_seen || near_m > INDOORS_BEYOND_M);
            let leaves =
                is_there && (near_m > VANISH_BEYOND_M || (!are_out && near_m > INDOORS_BEYOND_M));
            if comes {
                truck.solid = put_out(unit, truck, self.person_size, physics, world);
                came = Some(unit.counter);
            } else if leaves {
                truck.clear(physics);
                for entity in unit.entities.drain(..) {
                    world.despawn(entity);
                }
            }
        }
        came
    }
}

/// Puts a truck out with whoever sells in it, and returns what makes it
/// solid.
fn put_out(
    unit: &mut ShopUnit,
    truck: &FoodTruck,
    person: Vec3,
    physics: &mut dyn PhysicsPort,
    world: &mut World,
) -> Option<BodyId> {
    let figure = |kind, size, color| Appearance::Figure {
        kind,
        size,
        color,
        ground_drop: 0.0,
        dents: ow_session::Dents::NONE,
    };
    let paint = PAINTS[number_of(unit) as usize % PAINTS.len()];
    let stands = car_transform(unit.counter, truck.heading_rad, truck.climb.atan());
    let faces_rad = sells_to(truck.heading_rad);
    let inside = offset(
        &LocalFrame::at(unit.counter),
        faces_rad.sin() * KEEPER_ASIDE_M,
        faces_rad.cos() * KEEPER_ASIDE_M,
        unit.counter.height_m + f64::from(TRUCK_FLOOR_M),
    );
    let sells = PlayServer::person_transform(inside, faces_rad);
    unit.entities.extend([
        spawn_replicated(world, stands, figure(StandIn::FoodTruck, TRUCK_M, paint)).0,
        spawn_replicated(world, sells, figure(StandIn::Person, person, KEEPER_COLOR)).0,
    ]);
    let middle = Vec3::new(0.0, TRUCK_M.y * 0.5, 0.0);
    solid_of(
        physics,
        unit.counter,
        truck.heading_rad,
        &[(middle, TRUCK_M)],
    )
}
