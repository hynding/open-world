//! Cars parked at the kerb.
//!
//! A share of the places along residential streets have a car in them.
//! They stand still and cost next to nothing until someone wants one: a car
//! that a player gets into, or is about to run into, becomes a car like the
//! player's own. Taking someone's car draws the law's attention. A place
//! whose car has gone stays empty for the session, and a car left far from
//! everyone is taken away.

use super::town::CLEAR_OF_CARS_M;
use super::traffic::{car_body, car_paint, car_transform, plain_paint, shape_of, tile_seed};
use super::{CAR_REACH_M, Panel, PlayServer, Player};
use crate::play::GroundTiles;
use crate::{ServerContext, spawn_replicated};
use ow_built::{ParkingPlace, ParkingRoom, parking_places};
use ow_entity::{Entity, World};
use ow_geo::{Geodetic, LocalFrame, TileId};
use ow_math::{DVec3, SeededRng, Transform, Vec3};
use ow_port_net::PeerId;
use ow_port_physics::BodyId;
use ow_port_telemetry::Severity;
use ow_session::{Appearance, NetId, Replicated, StandIn};
use ow_vehicles::{CarKind, CarRules, TRAILER_PAINTS};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

/// How often the kerbs are looked over, in ticks.
const LOOK_EVERY_TICKS: u64 = 20;
/// Parked cars this near a player are put out, in metres.
const OUT_WITHIN_M: f64 = 150.0;
/// Parked cars this far from every player are taken in, in metres.
const IN_BEYOND_M: f64 = 180.0;
/// The most parked cars that are out at once. The nearest come first.
const MOST_OUT: usize = 120;
/// Parked cars this near a player or a car can be walked and run into, in
/// metres.
const SOLID_WITHIN_M: f64 = 45.0;
/// Parked cars this far from every player and car no longer are, in metres.
const SOLID_BEYOND_M: f64 = 60.0;
/// A place this near another vehicle is left empty, in metres.
const ROOM_FROM_CARS_M: f64 = 6.0;
/// A place this near a player is left empty for the session, in metres.
const ROOM_FROM_PLAYERS_M: f64 = 3.5;
/// Cars this far from every player leave a street that is to be swept and come back to it
/// afterwards, in metres: nobody sees them go.
const UNSEEN_FROM_M: f64 = 70.0;
/// The most cars from the kerb that are awake because they were run into.
/// Past that, one that is run into stands like a wall.
const MOST_AWAKE: usize = 16;
/// How far from every player a car taken from the kerb and left must be to
/// be taken away, in metres.
const LEFT_BEYOND_M: f64 = 220.0;
/// The slowest a car wakes a parked one it is about to touch, in metres per
/// second.
const WAKE_FROM_M_S: f32 = 1.0;
/// How near a parked car's side a moving car must come to wake it, in
/// metres, besides what it covers in the ticks to come.
const WAKE_MARGIN_M: f32 = 0.2;
/// How many ticks of its own movement ahead a car wakes a parked one.
const WAKE_TICKS_AHEAD: f32 = 2.0;
/// How far above or below a car a parked one may be and still be run into,
/// in metres.
const WAKE_UP_DOWN_M: f32 = 2.5;
/// A parked car moved faster than this has been run into, in metres per
/// second: more than it settles on its springs with.
const SHOVED_FROM_M_S: f32 = 0.6;
/// How long after it wakes a car may be found to have been run into, in
/// seconds. One that was only passed close by has not.
const SHOVED_WITHIN_S: f64 = 1.5;
/// How long a player is told what they did, in seconds.
const TOLD_FOR_S: f64 = 6.0;
/// How far from the middle of a car its length counts for how near somebody is, in metres.
const LONG_M: f64 = 2.5;
/// The share of the places with something in them where a trailer stands.
const TRAILERS_SHARE: f64 = 0.025;
/// A truck needs this much of the kerb to itself, in metres from middle to middle. Where cars
/// stand side by side, this near, there is room for neither a truck nor a van.
const TRUCK_ROOM_M: f64 = 7.4;
/// The same for any other car.
const CAR_ROOM_M: f64 = 5.6;
const SIDE_BY_SIDE_M: f64 = 3.6;
/// Mixed into a tile's seed so that parked cars differ from traffic.
const PARKED_SALT: u64 = 0x7061_726b_6564;

/// Mixed into a place's seed for what is in the tank of the car there.
const TANK_SALT: u64 = 0x7461_6e6b;

/// How the parked cars stand, kept as a resource of the server's world for
/// checks and tools to read.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct KerbWatch {
    /// Where each parked car that is out stands, and the compass direction
    /// it faces, in radians.
    pub out: Vec<(Geodetic, f64)>,
    /// How many can be walked and run into.
    pub solid: usize,
    /// How many players have driven off in someone's car.
    pub taken: u32,
    /// How many parked cars have been run into.
    pub struck: u32,
    /// How many cars from the kerb are awake: taken, or run into.
    pub awake: usize,
}

/// A place's tile and its number there.
pub(super) type PlaceKey = (TileId, u32);

/// The number that what is so of the car at a place is made from.
fn seed_of(key: PlaceKey) -> u64 {
    tile_seed(key.0) ^ (u64::from(key.1) << 32)
}

/// How high a car at a place stands, in metres above the ellipsoid, once the ground there is
/// known: on the road, or on the floor of a garage that the place is on.
fn stands_at_m(place: &ParkingPlace, ground: &GroundTiles) -> Option<f64> {
    let (latitude_rad, longitude_rad) = (
        place.point.latitude_deg.to_radians(),
        place.point.longitude_deg.to_radians(),
    );
    let base_m = f64::from(place.base_m);
    let ground_m = ground.surface_m(latitude_rad, longitude_rad, base_m)?;
    Some(if place.on_floor { base_m } else { ground_m })
}

/// What somebody is told when a car's alarm goes off, with a space before it, if it does.
fn alarm_words(goes_off: bool) -> &'static str {
    if goes_off { " Its alarm goes off." } else { "" }
}

/// A place with a car in it, whether or not the car is out.
struct Kept {
    /// The number the car is made from.
    id: u64,
    kind: CarKind,
    place: ParkingPlace,
    /// Its place in Earth-centred metres.
    at: DVec3,
    color: [f32; 4],
}

/// A car whose battery is this full, as a share, is unplugged by whoever drives it off.
const CHARGED_ENOUGH: f64 = 0.8;

/// A parked car that is out.
struct Out {
    kind: CarKind,
    /// Its width, height and length, in metres.
    size: Vec3,
    ground_drop: f32,
    entity: Entity,
    body: Option<BodyId>,
    /// The middle of the car.
    place: Geodetic,
    at: DVec3,
    transform: Transform,
    heading_rad: f64,
    color: [f32; 4],
    /// What is left in its tank or battery, if a driver left it here, as a share of a full
    /// one, and the pieces of the cable it is charged by.
    left: Option<f64>,
    cable: Vec<Entity>,
}

/// A parked car as somebody who looks at it is told of it.
pub(super) struct Stands<'a> {
    pub(super) key: PlaceKey,
    car: &'a Out,
}

impl Stands<'_> {
    pub(super) fn entity(&self) -> Entity {
        self.car.entity
    }

    pub(super) fn place(&self) -> Geodetic {
        self.car.place
    }

    /// What it is, such as "a parked van".
    pub(super) fn name(&self) -> String {
        self.car.kind.name().replacen("this", "a parked", 1)
    }

    /// Why it stands there.
    pub(super) fn why(&self) -> &'static str {
        match self.car.left {
            Some(left) if !self.car.cable.is_empty() && left < 1.0 => "it is being charged",
            Some(_) => "somebody who drove here left it",
            None => "somebody who lives or works near by left it at the kerb",
        }
    }

    /// What is left in its tank or battery, as a share of a full one, if that is settled yet.
    pub(super) fn left(&self) -> Option<f64> {
        self.car.left
    }
}

/// Takes the cable away that a car is charged by.
fn unplug(car: &mut Out, world: &mut World) {
    for piece in car.cable.drain(..) {
        world.despawn(piece);
    }
}

/// A car handed over between the kerb and the traffic.
pub(super) struct Parked {
    /// The number it is made from.
    pub(super) id: u64,
    pub(super) kind: CarKind,
    pub(super) place: ParkingPlace,
    pub(super) color: [f32; 4],
    pub(super) entity: Entity,
    pub(super) body: Option<BodyId>,
    /// What is left in its tank or battery, if that is known, as a share of a full one.
    pub(super) left: Option<f64>,
}

/// A car from the kerb that has become a car like the player's own.
struct Awake {
    index: usize,
    net_id: NetId,
    /// Who is about to run into it, and until when that counts, in
    /// simulated seconds.
    run_into: Option<(Option<PeerId>, f64)>,
    /// The number that what is so of it is made from.
    seed: u64,
}

/// The cars parked at the kerbs around the players.
#[derive(Default)]
pub(super) struct Kerb {
    /// The places with cars in them, of the tiles the session holds.
    kept: BTreeMap<TileId, (Arc<ParkingRoom>, Vec<Kept>)>,
    out: BTreeMap<PlaceKey, Out>,
    /// The places whose cars have gone.
    empty: BTreeSet<PlaceKey>,
    /// The places whose cars are elsewhere because the street is swept, or just was.
    swept: BTreeSet<PlaceKey>,
    awake: Vec<Awake>,
    ticks: u64,
    taken: u32,
    struck: u32,
}

impl Kerb {
    /// The parked car nearest a place and within a car's reach of it, and
    /// how far off it is in metres.
    pub(super) fn in_reach(&self, here: DVec3) -> Option<(PlaceKey, f64)> {
        self.out
            .iter()
            .filter(|(_, car)| super::is_on_a_level(here, car.at))
            .map(|(key, car)| {
                let longer_m = (f64::from(car.size.z) * 0.5 - LONG_M).max(0.0);
                (*key, car.at.distance(here) - longer_m)
            })
            .filter(|(_, away)| *away <= CAR_REACH_M)
            .min_by(|a, b| a.1.total_cmp(&b.1))
    }

    /// Every parked car: its place and where it stands, in Earth-centred metres.
    pub(super) fn all(&self) -> impl Iterator<Item = (PlaceKey, DVec3)> + '_ {
        self.out.iter().map(|(key, car)| (*key, car.at))
    }

    /// Where the car of a place stands, in Earth-centred metres, if one is out there.
    pub(super) fn at(&self, key: PlaceKey) -> Option<DVec3> {
        self.out.get(&key).map(|car| car.at)
    }

    /// The place of the parked car whose body this is.
    pub(super) fn key_of(&self, body: BodyId) -> Option<PlaceKey> {
        let mut out = self.out.iter();
        out.find(|(_, car)| car.body == Some(body))
            .map(|(key, _)| *key)
    }

    /// The places with a car in them in each tile, each also in Earth-centred
    /// metres.
    pub(super) fn places(
        &self,
    ) -> impl Iterator<Item = (TileId, Vec<(&ParkingPlace, DVec3)>)> + '_ {
        self.kept.iter().map(|(tile, (_, kept))| {
            let places = kept.iter().map(|kept| (&kept.place, kept.at));
            (*tile, places.collect())
        })
    }

    /// Every car that is out: its place, its kind, where its middle is and the compass
    /// direction it faces, in radians.
    pub(super) fn standing(&self) -> impl Iterator<Item = (PlaceKey, CarKind, Geodetic, f64)> {
        let out = self.out.iter();
        out.map(|(key, car)| (*key, car.kind, car.place, car.heading_rad))
    }

    /// What room each tile leaves at its kerbs.
    pub(super) fn rooms(&self) -> impl Iterator<Item = (TileId, &ParkingRoom)> {
        self.kept.iter().map(|(tile, (room, _))| (*tile, &**room))
    }

    /// The same for one tile.
    pub(super) fn room_of(&self, tile: TileId) -> Option<&ParkingRoom> {
        self.kept.get(&tile).map(|(room, _)| &**room)
    }

    /// The place with a number, if a car stands there that is out.
    pub(super) fn place_of(&self, key: PlaceKey) -> Option<&ParkingPlace> {
        self.out.get(&key)?;
        let (_, kept) = self.kept.get(&key.0)?;
        let mut kept = kept.iter().filter(|kept| kept.place.number == key.1);
        kept.next().map(|kept| &kept.place)
    }

    /// Where the middle of the car in a place is, if it is out.
    pub(super) fn stands_at(&self, key: PlaceKey) -> Option<Geodetic> {
        self.out.get(&key).map(|car| car.place)
    }

    /// Whether no car stands in a place, or is to, or so near that there is no room.
    pub(super) fn is_free(&self, key: PlaceKey, at: DVec3) -> bool {
        self.kept.values().flat_map(|(_, kept)| kept).all(|kept| {
            let apart_m = if kept.kind.is_large() || kept.kind.needs_room() {
                TRUCK_ROOM_M
            } else {
                CAR_ROOM_M
            };
            kept.at.distance(at) > apart_m
        }) && !self.out.contains_key(&key)
    }

    /// The cars that are out and that anybody may drive off in, each with where its middle is
    /// and half its width and length, in metres.
    pub(super) fn ordinary(
        &self,
    ) -> impl Iterator<Item = (PlaceKey, &ParkingPlace, Geodetic, (f64, f64))> {
        self.kept.iter().flat_map(move |(tile, (_, kept))| {
            kept.iter().filter_map(move |kept| {
                let key = (*tile, kept.place.number);
                let out = self.out.get(&key)?;
                let is_charging = !out.cable.is_empty() && out.left < Some(CHARGED_ENOUGH);
                let is_ordinary = !is_charging
                    && !(kept.kind.is_large() || kept.kind.needs_room())
                    && car_paint(kept.id) == kept.color;
                let half_m = (f64::from(out.size.x) * 0.5, f64::from(out.size.z) * 0.5);
                is_ordinary.then_some((key, &kept.place, out.place, half_m))
            })
        })
    }

    /// Hands over the car in a place, which is free then.
    pub(super) fn gives(&mut self, key: PlaceKey, world: &mut World) -> Option<Parked> {
        let (_, kept) = self.kept.get_mut(&key.0)?;
        let index = kept.iter().position(|kept| kept.place.number == key.1)?;
        let mut out = self.out.remove(&key)?;
        unplug(&mut out, world);
        let Kept {
            id,
            kind,
            place,
            color,
            ..
        } = kept.remove(index);
        Some(Parked {
            id,
            kind,
            place,
            color,
            entity: out.entity,
            body: out.body,
            left: out.left,
        })
    }

    /// The electric cars that drivers have left here, each with where it stands and what is in
    /// its battery, as a share, and whether a cable is in it.
    pub(super) fn to_charge(
        &self,
    ) -> impl Iterator<Item = (PlaceKey, Geodetic, Transform, f64, bool)> {
        self.out.iter().filter_map(|(key, car)| {
            let left = car.left.filter(|_| car.kind.is_electric())?;
            Some((*key, car.place, car.transform, left, !car.cable.is_empty()))
        })
    }

    /// Has the battery of a car hold a share, and hangs a cable on it or takes it away.
    pub(super) fn charge_to(
        &mut self,
        key: PlaceKey,
        share: f64,
        cable: Option<Vec<Entity>>,
        world: &mut World,
    ) {
        if let Some(car) = self.out.get_mut(&key) {
            car.left = Some(share);
            if let Some(cable) = cable {
                unplug(car, world);
                car.cable = cable;
            }
        }
    }

    /// Where the cars stand that are being charged here, in Earth-centred metres.
    pub(super) fn being_charged(&self) -> impl Iterator<Item = DVec3> {
        let is_charging = |car: &&Out| !car.cable.is_empty() && car.left < Some(1.0);
        self.out.values().filter(is_charging).map(|car| car.at)
    }

    /// The cars that are parked here and out.
    pub(super) fn parked(&self) -> impl Iterator<Item = Stands<'_>> {
        self.out.iter().map(|(key, car)| Stands { key: *key, car })
    }

    /// How many cars are being charged here.
    pub(super) fn charging(&self) -> usize {
        self.being_charged().count()
    }

    fn watch(&self) -> KerbWatch {
        KerbWatch {
            out: self
                .out
                .values()
                .map(|car| (car.place, car.heading_rad))
                .collect(),
            solid: self.out.values().filter(|car| car.body.is_some()).count(),
            taken: self.taken,
            struck: self.struck,
            awake: self.awake.len(),
        }
    }
}

/// The paint of what is parked in a place, made from a number, where `lot` from 0 to 1 is
/// drawn for it: now and then somebody's trailer.
fn parked_paint(id: u64, lot: f64) -> [f32; 4] {
    let trailers = TRAILER_PAINTS.len() as u64;
    match TRAILER_PAINTS.get((id % trailers) as usize) {
        Some([r, g, b]) if lot < TRAILERS_SHARE => [*r, *g, *b, 1.0],
        _ => car_paint(id),
    }
}

/// Clears the places before and behind each truck and each trailer, and puts a smaller car where one would
/// stand side by side with others, in the bays of a car park.
fn make_room_for_trucks(kept: &mut Vec<Kept>) {
    let places: Vec<DVec3> = kept.iter().map(|kept| kept.at).collect();
    let is_beside = |at: DVec3| {
        places
            .iter()
            .any(|other| (0.1..SIDE_BY_SIDE_M).contains(&other.distance(at)))
    };
    let is_big = |kind: CarKind| kind.is_large() || kind.needs_room();
    for car in kept.iter_mut().filter(|car| is_big(car.kind)) {
        if is_beside(car.at) {
            car.color = plain_paint(u64::from(car.place.number));
            let [r, g, b, _] = car.color;
            car.kind = CarKind::of_paint([r, g, b]);
        }
    }
    let mut trucks: Vec<DVec3> = Vec::new();
    for car in kept.iter().filter(|car| car.kind.needs_room()) {
        if trucks.iter().all(|at| at.distance(car.at) > TRUCK_ROOM_M) {
            trucks.push(car.at);
        }
    }
    kept.retain(|car| {
        trucks
            .iter()
            .all(|at| *at == car.at || at.distance(car.at) > TRUCK_ROOM_M)
    });
}

impl Kerb {
    /// Has a car from the traffic stand in a place. Gives where its middle is then, on the
    /// road, and the compass direction it faces, in radians; nothing if the street has gone.
    pub(super) fn takes(
        &mut self,
        key: PlaceKey,
        car: Parked,
        made: &CarRules,
        ground: &GroundTiles,
        context: &mut ServerContext<'_>,
    ) -> Option<(Geodetic, f64)> {
        let physics = &mut *context.ports.physics;
        let point = car.place.point;
        let (latitude_rad, longitude_rad) = (
            point.latitude_deg.to_radians(),
            point.longitude_deg.to_radians(),
        );
        let near_m = f64::from(car.place.base_m);
        let height_m = stands_at_m(&car.place, ground);
        let (Some((_, kept)), Some(height_m)) = (self.kept.get_mut(&key.0), height_m) else {
            context.world.despawn(car.entity);
            if let Some(body) = car.body {
                let _ = physics.remove_body(body);
            }
            return None;
        };
        let shape = shape_of(car.kind, made);
        let on_road = Geodetic::new(latitude_rad, longitude_rad, height_m);
        let place = Geodetic::new(
            latitude_rad,
            longitude_rad,
            height_m + f64::from(shape.ground_drop),
        );
        let heading_rad = car.place.heading_rad;
        let transform = car_transform(place, heading_rad, car.place.climb.atan());
        if let Some(shown) = context.world.get_mut::<Transform>(car.entity) {
            *shown = transform;
        }
        if let Some(body) = car.body {
            let _ = physics.set_body_transform(body, transform);
        }
        kept.push(Kept {
            id: car.id,
            kind: car.kind,
            place: car.place,
            at: Geodetic::new(latitude_rad, longitude_rad, near_m).to_ecef(),
            color: car.color,
        });
        self.empty.remove(&key);
        self.swept.remove(&key);
        let out = Out {
            kind: car.kind,
            size: shape.size,
            ground_drop: shape.ground_drop,
            entity: car.entity,
            body: car.body,
            place,
            at: place.to_ecef(),
            transform,
            heading_rad,
            color: car.color,
            left: car.left,
            cable: Vec::new(),
        };
        self.out.insert(key, out);
        Some((on_road, heading_rad))
    }
}

impl PlayServer {
    /// Keeps the parked cars in step with the tiles and the players, and
    /// wakes those about to be run into.
    pub(super) fn step_kerb(&mut self, dt: f64, context: &mut ServerContext<'_>) {
        self.kerb.ticks += 1;
        if self.kerb.ticks % LOOK_EVERY_TICKS == 1 {
            self.look_along_kerbs(context);
        }
        self.wake_struck(dt, context);
        self.tell_struck(context);
        context.world.insert_resource(self.kerb.watch());
    }

    /// Puts parked cars out near the players, takes in those far away, and
    /// makes solid those that someone could reach.
    fn look_along_kerbs(&mut self, context: &mut ServerContext<'_>) {
        let share = self.traffic.rules.parked_share.clamp(0.0, 1.0);
        let held: BTreeSet<TileId> = self.ground.built_tiles().map(|tile| tile.id).collect();
        self.kerb.kept.retain(|tile, _| held.contains(tile));
        self.kerb.swept.retain(|(tile, _)| held.contains(tile));
        // One new tile at a time: there are hundreds of places to a tile.
        if let Some((tile, worked)) = self
            .ground
            .built_worked()
            .find(|(tile, _)| !self.kerb.kept.contains_key(&tile.id))
            && let Some(room) = worked.parking.clone()
        {
            let seed = tile_seed(tile.id) ^ PARKED_SALT;
            // Nor may a car stand in the way of what is over the edge in
            // the next tile.
            let next: Vec<TileId> = self
                .kerb
                .kept
                .keys()
                .filter(|other| {
                    other.level == tile.id.level
                        && other.x.abs_diff(tile.id.x) <= 1
                        && other.y.abs_diff(tile.id.y) <= 1
                })
                .copied()
                .collect();
            for id in &next {
                if let Some((_, theirs)) = self.kerb.kept.get_mut(id) {
                    theirs.retain(|kept| room.leaves(&kept.place));
                }
            }
            let draw = |number: u32| SeededRng::new(seed).fork(u64::from(number) + 1);
            let filled = |number: u32| draw(number).next_f64() < share;
            let mut kept: Vec<Kept> = parking_places(tile, &room, filled)
                .into_iter()
                .filter(|place| {
                    next.iter()
                        .filter_map(|id| self.kerb.kept.get(id))
                        .all(|(room, _)| room.leaves(place))
                })
                .map(|place| {
                    let mut rng = draw(place.number);
                    // The first number drawn said that there is a car.
                    let _ = rng.next_f64();
                    let id = rng.next_u64();
                    let color = parked_paint(id, rng.next_f64());
                    let at = Geodetic::from_degrees(
                        place.point.latitude_deg,
                        place.point.longitude_deg,
                        place.base_m.into(),
                    );
                    Kept {
                        id,
                        kind: CarKind::of_paint([color[0], color[1], color[2]]),
                        place,
                        at: at.to_ecef(),
                        color,
                    }
                })
                .collect();
            make_room_for_trucks(&mut kept);
            self.kerb.kept.insert(tile.id, (room, kept));
        }

        let watchers = self.watchers();
        let nearest = |to: &[DVec3], at: DVec3| {
            to.iter()
                .map(|spot| spot.distance(at))
                .fold(f64::INFINITY, f64::min)
        };
        let cars: Vec<DVec3> = self
            .car_spots()
            .chain(self.crafts.iter().map(|unit| unit.place))
            .map(|at| at.to_ecef())
            .collect();
        // Where a food truck or a mail truck stops nobody parks.
        let trucks: Vec<DVec3> = self
            .town
            .truck_places()
            .chain(self.town.mail_truck_places())
            .collect();
        let physics = &mut *context.ports.physics;
        let world = &mut *context.world;
        let kept = &self.kerb.kept;
        let traffic = &self.traffic;
        self.kerb.out.retain(|(tile, number), car| {
            let away = nearest(&watchers, car.at);
            let leaves = away > UNSEEN_FROM_M && traffic.is_swept_now(*tile, car.at);
            let stays = away <= IN_BEYOND_M
                && !leaves
                && nearest(&trucks, car.at) > CLEAR_OF_CARS_M
                && kept
                    .get(tile)
                    .is_some_and(|(_, kept)| kept.iter().any(|kept| kept.place.number == *number));
            if !stays {
                unplug(car, world);
                world.despawn(car.entity);
                if let Some(body) = car.body {
                    let _ = physics.remove_body(body);
                }
            }
            stays
        });

        // The nearest come first, in case there are more than may be out.
        let mut wanted: Vec<(f64, PlaceKey, &Kept)> = self
            .kerb
            .kept
            .iter()
            .flat_map(|(tile, (_, kept))| {
                kept.iter().map(|kept| ((*tile, kept.place.number), kept))
            })
            .filter(|(key, _)| !self.kerb.out.contains_key(key) && !self.kerb.empty.contains(key))
            .map(|(key, kept)| (nearest(&watchers, kept.at), key, kept))
            .filter(|(away, _, kept)| {
                *away <= OUT_WITHIN_M
                    && nearest(&cars, kept.at) > ROOM_FROM_CARS_M
                    && nearest(&trucks, kept.at) > CLEAR_OF_CARS_M
            })
            .collect();
        let swept = &mut self.kerb.swept;
        wanted.retain(|(away, key, kept)| {
            if traffic.is_swept_now(key.0, kept.at) {
                swept.insert(*key);
                return false;
            }
            if *away > UNSEEN_FROM_M {
                swept.remove(key);
            }
            !swept.contains(key)
        });
        wanted.sort_by(|a, b| a.0.total_cmp(&b.0));
        // A place someone is standing in, as after a load, has no car today.
        let stood_in: Vec<PlaceKey> = wanted
            .iter()
            .filter(|(away, _, _)| *away < ROOM_FROM_PLAYERS_M)
            .map(|(_, key, _)| *key)
            .collect();
        wanted.retain(|(_, key, _)| !stood_in.contains(key));
        let made = self.car_rules;
        let room = MOST_OUT.saturating_sub(self.kerb.out.len());
        let mut arrived = Vec::new();
        for (_, key, kept) in wanted.into_iter().take(room) {
            let (latitude_rad, longitude_rad) = (
                kept.place.point.latitude_deg.to_radians(),
                kept.place.point.longitude_deg.to_radians(),
            );
            let Some(height_m) = stands_at_m(&kept.place, &self.ground) else {
                continue;
            };
            let shape = shape_of(kept.kind, &made);
            let (size, ground_drop) = (shape.size, shape.ground_drop);
            let place = Geodetic::new(
                latitude_rad,
                longitude_rad,
                height_m + f64::from(ground_drop),
            );
            let transform = car_transform(place, kept.place.heading_rad, kept.place.climb.atan());
            let (entity, _) = spawn_replicated(
                world,
                transform,
                Appearance::Figure {
                    kind: StandIn::Car,
                    size,
                    color: kept.color,
                    ground_drop,
                    dents: ow_session::Dents::NONE,
                },
            );
            arrived.push((
                key,
                Out {
                    kind: kept.kind,
                    size,
                    ground_drop,
                    entity,
                    body: None,
                    place,
                    at: place.to_ecef(),
                    transform,
                    heading_rad: kept.place.heading_rad,
                    color: kept.color,
                    left: None,
                    cable: Vec::new(),
                },
            ));
        }
        self.kerb.out.extend(arrived);
        self.kerb.empty.extend(stood_in);

        if physics.capabilities().collisions {
            let near: Vec<DVec3> = watchers.iter().chain(&cars).copied().collect();
            for car in self.kerb.out.values_mut() {
                let away = nearest(&near, car.at);
                match car.body {
                    None if away <= SOLID_WITHIN_M => {
                        car.body = car_body(physics, car.transform, car.size, car.ground_drop);
                    }
                    Some(body) if away > SOLID_BEYOND_M => {
                        let _ = physics.remove_body(body);
                        car.body = None;
                    }
                    _ => {}
                }
            }
        }

        // Cars from the kerb that were left far from everyone go, unless somebody has driven
        // them: those are written down.
        let left: Vec<usize> = self
            .kerb
            .awake
            .iter()
            .filter_map(|awake| {
                let unit = self.cars.get(awake.index)?;
                (!unit.gone
                    && unit.net_id == awake.net_id
                    && unit.driver.is_none()
                    && unit.used_s.is_none()
                    && nearest(&watchers, unit.place.to_ecef()) > LEFT_BEYOND_M
                    && !self.is_by_a_home(unit.place.to_ecef()))
                .then_some(awake.index)
            })
            .collect();
        for index in left {
            self.send_off_car(index, context);
        }
        let cars = &self.cars;
        self.kerb.awake.retain(|awake| {
            cars.get(awake.index)
                .is_some_and(|unit| !unit.gone && unit.net_id == awake.net_id)
        });
    }

    /// Has a car taken away once everyone has left it far behind, unless it
    /// stands by its owner's house or somebody has driven it.
    pub(super) fn goes_when_left(&mut self, index: usize) {
        if let Some(unit) = self.cars.get(index) {
            self.kerb.awake.push(Awake {
                index,
                net_id: unit.net_id,
                run_into: None,
                seed: 0,
            });
        }
    }

    /// Turns a parked car into one like the player's own, standing where it
    /// stood. Gives its number among the cars.
    pub(super) fn wake(&mut self, key: PlaceKey, context: &mut ServerContext<'_>) -> Option<usize> {
        let mut car = self.kerb.out.remove(&key)?;
        unplug(&mut car, context.world);
        if let Some(body) = car.body {
            let _ = context.ports.physics.remove_body(body);
        }
        let index = self.put_car(car.place, None, car.heading_rad, 1.0, car.color, context);
        let Some(index) = index else {
            // There is no ground there for the moment: it stays parked.
            self.kerb.out.insert(key, Out { body: None, ..car });
            return None;
        };
        let was = context.world.get::<Replicated>(car.entity).map(|it| it.id);
        self.car_keeps_load(index, was, context.world);
        context.world.despawn(car.entity);
        self.kerb.empty.insert(key);
        // Whatever the number stood for before has nothing to do with this.
        self.car_put_down_going(index, Vec3::ZERO);
        let least = self.garage.fuel.found_least.clamp(0.0, 1.0);
        if let Some(unit) = self.cars.get_mut(index) {
            // Nobody leaves every car with a full tank.
            let seed = seed_of(key) ^ TANK_SALT;
            let share = (SeededRng::new(seed).next_u64() >> 32) as f64 / f64::from(u32::MAX);
            unit.fuel = car.left.unwrap_or(least + (1.0 - least) * share);
        }
        self.goes_when_left(index);
        Some(index)
    }

    /// Wakes the parked cars that a moving car is about to touch.
    fn wake_struck(&mut self, dt: f64, context: &mut ServerContext<'_>) {
        let mut struck: Vec<(PlaceKey, Option<PeerId>)> = Vec::new();
        for unit in self.cars.iter().filter(|unit| !unit.gone) {
            let Ok(state) = context.ports.physics.body_state(unit.body) else {
                continue;
            };
            if state.linear_velocity.length() < WAKE_FROM_M_S {
                continue;
            }
            let to_car = state.transform.rotation.inverse();
            let ahead = to_car.rotate(state.linear_velocity) * (dt as f32 * WAKE_TICKS_AHEAD);
            let half_wide = unit.made.width_m as f32 * 0.5;
            let half_long = unit.made.length_m as f32 * 0.5;
            for (key, car) in &self.kerb.out {
                let (its_wide, its_long) = (car.size.x * 0.5, car.size.z * 0.5);
                let ends_m = (its_long - its_wide).max(0.0);
                if car.at.distance(state.transform.translation)
                    > f64::from(half_long + its_long * 2.0)
                {
                    continue;
                }
                let middle = to_car.rotate((car.at - state.transform.translation).as_vec3());
                let along = to_car.rotate(car.transform.rotation.rotate(Vec3::new(0.0, 0.0, -1.0)));
                let touches = [-ends_m, 0.0, ends_m].into_iter().any(|end| {
                    let offset = middle + along * end;
                    offset.x.abs() < half_wide + its_wide + WAKE_MARGIN_M + ahead.x.abs()
                        && offset.z.abs() < half_long + its_wide + WAKE_MARGIN_M + ahead.z.abs()
                        && offset.y.abs() < WAKE_UP_DOWN_M
                });
                if touches && !struck.iter().any(|(other, _)| other == key) {
                    struck.push((*key, unit.driver));
                }
            }
        }
        let until = context.clock.simulated_seconds() + SHOVED_WITHIN_S;
        for (key, driver) in struck {
            if self.kerb.awake.len() >= MOST_AWAKE {
                return;
            }
            if self.wake(key, context).is_some()
                && let Some(awake) = self.kerb.awake.last_mut()
            {
                awake.run_into = Some((driver, until));
                awake.seed = seed_of(key);
            }
        }
    }

    /// Tells the drivers who ran into a parked car that they did.
    fn tell_struck(&mut self, context: &mut ServerContext<'_>) {
        let now = context.clock.simulated_seconds();
        let mut drivers = Vec::new();
        for awake in &mut self.kerb.awake {
            let Some((driver, until)) = awake.run_into else {
                continue;
            };
            let Some(unit) = self.cars.get(awake.index).filter(|unit| !unit.gone) else {
                continue;
            };
            let Ok(state) = context.ports.physics.body_state(unit.body) else {
                continue;
            };
            // Over the ground: it also drops a little onto its springs.
            let velocity = LocalFrame::at(unit.place)
                .direction_to_local(state.linear_velocity.as_dvec3())
                .as_vec3();
            if velocity.x.hypot(velocity.z) >= SHOVED_FROM_M_S {
                awake.run_into = None;
                drivers.push((driver, awake.index, awake.seed));
            } else if now > until {
                awake.run_into = None;
            }
        }
        for (driver, index, seed) in drivers {
            self.kerb.struck += 1;
            context
                .ports
                .telemetry
                .log(Severity::Info, "play", "a car ran into a parked car");
            let alarm = alarm_words(self.set_off_alarm(index, seed, context));
            let Some(peer) = driver else { continue };
            let law = self.offend_if_seen(peer, ow_agents::Offence::Collision, context);
            if let Some(player) = self.players.get_mut(&peer) {
                player.said = Some((
                    format!("You ran into a parked car.{alarm}{law}"),
                    now + TOLD_FOR_S,
                ));
            }
        }
    }

    /// What to say to a player who could take a parked car.
    pub(super) fn kerb_prompt(&self, player: &Player) -> Option<String> {
        self.kerb
            .in_reach(player.place.to_ecef())
            .filter(|(key, _)| !player.behind_walls.has_parked(*key))
            .and_then(|(key, _)| self.kerb.out.get(&key))
            .filter(|car| car.kind.is_driven())
            .map(|car| format!("Press E to take {}", car.kind.name()))
    }

    /// Has a player on foot drive off in the parked car within reach.
    /// Returns whether there was one.
    pub(super) fn use_kerb(&mut self, peer: PeerId, context: &mut ServerContext<'_>) -> bool {
        let Some(player) = self.players.get(&peer) else {
            return false;
        };
        if !player.character.is_alive() || player.panel != Panel::Closed {
            return false;
        }
        let Some((key, _)) = self.kerb.in_reach(player.place.to_ecef()) else {
            return false;
        };
        if player.behind_walls.has_parked(key) {
            return false;
        }
        if (self.kerb.out.get(&key)).is_none_or(|car| !car.kind.is_driven()) {
            return false;
        }
        let Some(index) = self.wake(key, context) else {
            return false;
        };
        self.enter_car(peer, index, context);
        self.kerb.taken += 1;
        context.ports.telemetry.log(
            Severity::Info,
            "play",
            "a player drove off in someone's parked car",
        );
        // Everybody around hears an alarm.
        let is_heard = self.set_off_alarm(index, seed_of(key), context);
        let law = if is_heard {
            self.offend(peer, ow_agents::Offence::TakeCar, context)
        } else {
            self.offend_if_seen(peer, ow_agents::Offence::TakeCar, context)
        };
        let alarm = alarm_words(is_heard);
        let until = context.clock.simulated_seconds() + TOLD_FOR_S;
        if let Some(player) = self.players.get_mut(&peer) {
            let stops = if is_heard { " C with E stops it." } else { "" };
            player.said = Some((format!("This is someone's car.{alarm}{stops}{law}"), until));
        }
        true
    }
}
