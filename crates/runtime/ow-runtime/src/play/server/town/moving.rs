//! People who move house: on a Saturday now and then those who lived in a house carry their
//! things out in the morning, and others carry theirs in in the afternoon.
//!
//! Which houses those are follows from [`ow_agents::LifeRules`]: who opens the door there on
//! the next day is somebody else. A truck stands at the kerb, what is still to be carried
//! stands on the grass, and two people go to and fro with boxes.

use super::buskers::Music;
use super::homes::Home;
use super::market::solid_of;
use super::treats::{BOX_COLOR, BOX_M};
use super::trucks::CLEAR_OF_CARS_M;
use super::yard_sales::beside_path;
use super::{APPEAR_WITHIN_M, INDOORS_BEYOND_M, Person, Town, VANISH_BEYOND_M, apart, offset};
use crate::ServerContext;
use crate::play::GroundTiles;
use crate::play::server::PlayServer;
use crate::play::server::traffic::{CarShape, car_transform, shape_of};
use crate::spawn_replicated;
use ow_built::{GeoPoint, ParkingPlace, loading_places_near, parking_places_near};
use ow_entity::{Entity, World};
use ow_geo::{Geodetic, LocalFrame, TileId};
use ow_math::{DVec3, SeededRng, Vec3, hypot};
use ow_port_physics::{BodyId, PhysicsPort};
use ow_port_telemetry::Severity;
use ow_props::Prop;
use ow_session::{Appearance, Dents, PrimitiveShape, StandIn};
use ow_vehicles::{BOX_TRUCK_PAINTS, CarKind};

/// How hard a full box comes down on the ground, in joules.
pub(super) const BOX_DOWN_J: f64 = 6.0;
/// People move while at least this share of those who would be out are not kept in by the
/// weather, from 0 to 1.
const MOVES_WEATHER: f64 = 0.5;
/// How far apart two houses are with somebody moving at once, in metres.
const APART_M: f64 = 120.0;
/// How far from the end of the path the truck stands at most, in metres, and how steeply the
/// road may climb there, in metres up for each metre along.
const TRUCK_WITHIN_M: f64 = 32.0;
const LEVEL_CLIMB: f64 = 0.1;
/// How far to the side of the path each of the two who carry goes, in metres.
const ASIDE_M: f64 = 0.45;
/// How long somebody takes to pick something up or put it down, in seconds.
const TAKES_S: f64 = 3.5;
/// Mixed into the number of a house for who carries.
const MOVER_SALT: u64 = 0x626f_7865;
/// How far before and behind the middle of the truck its place at the kerb is told of, in
/// metres: it is longer than the cars there is room for.
const ENDS_M: f64 = 1.9;
/// What stands on the grass: what it is, how far to the right of the middle and how far ahead
/// it is, in metres, how far it is turned, in radians, and its colour.
const THINGS: [(Prop, f64, f64, f64, [f32; 4]); 4] = [
    (Prop::SlimSofa, -0.1, -0.75, 0.0, [0.16, 0.22, 0.3, 1.0]),
    (Prop::Armchair, 1.35, 0.35, 0.5, [0.35, 0.16, 0.08, 1.0]),
    (Prop::FloorLamp, -1.45, -0.6, 0.0, [0.7, 0.66, 0.55, 1.0]),
    (Prop::PottedPlant, -1.5, 0.35, 0.0, [1.0, 1.0, 1.0, 1.0]),
];
/// Where the boxes are, in the same way, and how many lie under each.
const BOXES: [(f64, f64, f64, u8); 5] = [
    (-0.55, 0.45, 0.1, 0),
    (0.05, 0.5, -0.12, 0),
    (-0.28, 0.46, 0.3, 1),
    (0.62, 0.55, 0.4, 0),
    (0.4, 1.05, 0.0, 0),
];
/// What they say.
const MOVES_IN: &str = "We're moving in today. Hello, neighbor!";
const MOVES_OUT: &str = "We're moving out today. I'll miss this street.";
/// What whoever brings goods to a shop says.
const BRINGS: &str =
    "Goods for the shop. Take a box in if you have a hand free, and they'll pay you.";
/// How far before the place where they put a box down the floor of a shop begins, in metres.
const STEP_BEFORE_M: f64 = 1.6;
/// All of it, for the check of the phrase books.
#[cfg(test)]
pub(super) const SAID: [&str; 3] = [MOVES_IN, MOVES_OUT, BRINGS];

/// A house somebody moves into or out of today.
pub(super) struct MovingDay {
    house: u64,
    tile: TileId,
    /// Where its path comes to the street, in Earth-centred metres.
    gate: DVec3,
    /// Whether things are carried in.
    is_in: bool,
    things: Vec<Entity>,
    solid: Option<BodyId>,
    movers: [u64; 2],
    truck: Option<Truck>,
    /// Whether a place for one has been looked for.
    has_looked: bool,
}

/// Where the truck stands: on the ground, which way as a compass direction in radians, and how
/// steeply the road climbs that way.
pub(super) struct Truck {
    pub(super) place: Geodetic,
    pub(super) heading_rad: f64,
    climb: f64,
    shape: CarShape,
    pub(super) out: Option<(Entity, Option<BodyId>)>,
}

impl Truck {
    pub(super) fn at(
        (place, heading_rad, climb): (Geodetic, f64, f64),
        cars: &ow_vehicles::CarRules,
    ) -> Self {
        Self {
            place,
            heading_rad,
            climb,
            shape: shape_of(CarKind::BoxTruck, cars),
            out: None,
        }
    }

    /// Has it stand there, painted so.
    pub(super) fn stand(&mut self, [r, g, b]: [f32; 3], context: &mut ServerContext<'_>) {
        let (size, ground_drop) = (self.shape.size, self.shape.ground_drop);
        let look = Appearance::Figure {
            kind: StandIn::Car,
            size,
            color: [r, g, b, 1.0],
            ground_drop,
            dents: Dents::NONE,
        };
        let place = Geodetic {
            height_m: self.place.height_m + f64::from(ground_drop),
            ..self.place
        };
        let stands = car_transform(place, self.heading_rad, self.climb.atan());
        let solid = [(Vec3::new(0.0, size.y * 0.5, 0.0), size)];
        let physics = &mut *context.ports.physics;
        let solid = solid_of(physics, self.place, self.heading_rad, &solid);
        self.out = Some((spawn_replicated(context.world, stands, look).0, solid));
    }

    /// Half its width and half its length, in metres.
    pub(super) fn half_m(&self) -> (f64, f64) {
        let size = self.shape.size;
        (f64::from(size.x) * 0.5, f64::from(size.z) * 0.5)
    }

    /// Takes it away.
    pub(super) fn clear(&mut self, physics: &mut dyn PhysicsPort, world: &mut World) {
        if let Some((entity, body)) = self.out.take() {
            world.despawn(entity);
            if let Some(body) = body {
                let _ = physics.remove_body(body);
            }
        }
    }
}

/// Somebody's way to and fro with boxes.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Moves {
    door: Geodetic,
    gate: Geodetic,
    /// Whether boxes go into the house, and whether they are on the way to its door.
    is_in: bool,
    to_door: bool,
    /// How much longer they stand, in seconds.
    waits_s: f64,
    /// How many boxes they have carried.
    boxes: u32,
    /// The number of the shop the boxes are for and how high its floor is, in metres, if it is
    /// not a house they go to.
    shop: Option<(u64, f64)>,
}

impl Moves {
    /// Somebody brings boxes from the street into the shop of a number, to a place on its floor.
    /// They begin in the street.
    pub(super) fn into_shop(shop: u64, inside: Geodetic, gate: Geodetic) -> Self {
        Self {
            door: inside,
            gate,
            is_in: true,
            to_door: true,
            waits_s: TAKES_S,
            boxes: 0,
            shop: Some((shop, inside.height_m)),
        }
    }
}

impl MovingDay {
    fn clear(&mut self, physics: &mut dyn PhysicsPort, world: &mut World) {
        for thing in self.things.drain(..) {
            world.despawn(thing);
        }
        if let Some(body) = self.solid.take() {
            let _ = physics.remove_body(body);
        }
        if let Some(truck) = &mut self.truck {
            truck.clear(physics, world);
        }
    }
}

impl Person {
    /// Whether they carry things into a house or out of it.
    pub(super) fn moves_house(&self) -> bool {
        matches!(self.music, Some(Music::Moves(_)))
    }

    /// What they say of it.
    pub(super) fn speaks_of_moving(&self) -> Option<&'static str> {
        match &self.music {
            Some(Music::Moves(moves)) if moves.shop.is_some() => Some(BRINGS),
            Some(Music::Moves(moves)) if moves.is_in => Some(MOVES_IN),
            Some(Music::Moves(_)) => Some(MOVES_OUT),
            _ => None,
        }
    }

    /// The number of the shop they bring goods to, if they do.
    pub(super) fn brings_to(&self) -> Option<u64> {
        match &self.music {
            Some(Music::Moves(moves)) => moves.shop.map(|(shop, _)| shop),
            _ => None,
        }
    }

    /// Has them stand in the street and wait for as long as it takes, when all is brought in.
    pub(super) fn is_done_bringing(&mut self, world: &mut World) {
        if let Some(Music::Moves(moves)) = &mut self.music
            && !moves.to_door
        {
            // They are on their way back to the truck.
            return;
        }
        if let Some(Music::Moves(moves)) = &mut self.music {
            moves.waits_s = f64::INFINITY;
        }
        self.puts_down(world);
    }

    /// Goes to and fro with boxes for `dt` seconds. Returns whether they put one down.
    pub(super) fn moves_things(
        &mut self,
        dt: f64,
        ground: &GroundTiles,
        world: &mut World,
    ) -> bool {
        let Some(Music::Moves(mut moves)) = self.music else {
            return false;
        };
        let mut is_down = false;
        if moves.waits_s > 0.0 {
            moves.waits_s -= dt;
            if moves.waits_s <= 0.0 && moves.to_door == moves.is_in {
                self.takes_box(world);
            }
        } else {
            let to = if moves.to_door {
                moves.door
            } else {
                moves.gate
            };
            let is_there = self.go_toward(to, dt, ground, world);
            if let Some((_, floor_m)) = moves.shop {
                // The floor of a shop is not that of the street.
                let off_m = apart(self.place, moves.door).0;
                let share = 1.0 - (off_m / STEP_BEFORE_M).clamp(0.0, 1.0);
                self.place.height_m += (floor_m - self.place.height_m) * share;
                self.show(world);
            }
            if is_there {
                is_down = moves.to_door == moves.is_in;
                moves.boxes += u32::from(is_down);
                self.puts_down(world);
                moves.to_door = !moves.to_door;
                moves.waits_s = TAKES_S;
            }
        }
        self.music = Some(Music::Moves(moves));
        is_down
    }
}

/// Two places in a truck's length, in Earth-centred metres.
fn ends_of(place: Geodetic, heading_rad: f64) -> [DVec3; 2] {
    let frame = LocalFrame::at(place);
    let (east, north) = (heading_rad.sin(), heading_rad.cos());
    let along = |m: f64| offset(&frame, east * m, north * m, place.height_m).to_ecef();
    [along(ENDS_M), along(-ENDS_M)]
}

impl Town {
    /// Where the trucks of those who move and of those who bring goods stand, in Earth-centred metres.
    pub(super) fn moving_truck_places(&self) -> impl Iterator<Item = DVec3> + '_ {
        let trucks = self.moves.iter().filter_map(|moves| moves.truck.as_ref());
        let moving = trucks.map(|truck| (truck.place, truck.heading_rad));
        let goods = self
            .goods_trucks()
            .map(|(at, heading_rad, _)| (at, heading_rad));
        moving
            .chain(goods)
            .flat_map(|(at, heading_rad)| ends_of(at, heading_rad))
    }

    /// Whether no car stands where a truck is to stand, facing a compass direction in radians.
    pub(super) fn is_clear_of_cars(&self, place: Geodetic, heading_rad: f64) -> bool {
        let ends = ends_of(place, heading_rad);
        let mut cars = self.parked.iter().map(|car| car.to_ecef());
        cars.all(|car| ends.iter().all(|at| car.distance(*at) >= CLEAR_OF_CARS_M))
    }

    /// Counts who moves house now, for checks and tools.
    pub(super) fn count_moves(&mut self) {
        let busy = self.people.iter().filter_map(|person| match &person.music {
            Some(Music::Moves(moves)) if moves.shop.is_none() => Some(moves.boxes),
            _ => None,
        });
        let (movers, boxes) = busy.fold((0, 0), |sum, boxes| (sum.0 + 1, sum.1 + boxes));
        let trucks = self.moves.iter().filter_map(|moves| moves.truck.as_ref());
        self.group_watch.trucks = trucks.filter(|truck| truck.out.is_some()).count();
        self.group_watch.movers = movers;
        self.group_watch.boxes = boxes;
    }

    /// The next house near `players` that somebody moves into or out of today. Those that
    /// players have come near to before nothing was seen there stay as they are.
    fn next_to_move(&mut self, players: &[DVec3]) -> Option<(TileId, u64, Home, DVec3)> {
        let mut found = None;
        let mut near = Vec::new();
        for (tile, houses) in &self.doors {
            for house in houses {
                let away = players.iter().map(|eye| eye.distance(house.gate));
                let away_m = away.fold(f64::MAX, f64::min);
                if away_m > APPEAR_WITHIN_M {
                    continue;
                }
                near.push(house.number);
                let was_looked_at = self.looked_for_moves.contains(&house.number);
                let is_apart = self
                    .moves
                    .iter()
                    .all(|other| other.gate.distance(house.gate) > APART_M);
                if (was_looked_at && away_m < INDOORS_BEYOND_M)
                    || !is_apart
                    || found.is_some()
                    || !self.life.moves_on(house.number, self.today)
                {
                    continue;
                }
                found = Some((*tile, house.number, house.home, house.gate));
            }
        }
        self.looked_for_moves = near.into_iter().collect();
        found
    }

    /// Puts out what there is to carry, beside the path to the door, if there is room.
    fn put_things_out(
        &self,
        home: &Home,
        ground: &GroundTiles,
        physics: &mut dyn PhysicsPort,
        world: &mut World,
    ) -> (Vec<Entity>, Option<BodyId>) {
        let pitch = beside_path(home.door(), home.gate()).and_then(|pitches| {
            let mut pitches = pitches.into_iter();
            pitches.find_map(|pitch| self.has_room_for_sale(pitch, ground))
        });
        let Some((at, faces_rad)) = pitch else {
            return (Vec::new(), None);
        };
        let frame = LocalFrame::at(at);
        let (sin, cos) = faces_rad.sin_cos();
        let mut solids: Vec<(Vec3, Vec3)> = Vec::new();
        let mut out =
            |(prop, size): (Prop, Vec3), at_m: (f64, f64, f64), turned_rad: f64, color| {
                let (right, up, ahead) = at_m;
                let (east, north) = (cos * right + sin * ahead, cos * ahead - sin * right);
                let middle_m = up + f64::from(size.y) * 0.5;
                let place = offset(&frame, east, north, at.height_m + middle_m);
                let middle = Vec3::new(right as f32, middle_m as f32, -ahead as f32);
                solids.push((middle, size));
                let look = Appearance::Primitive {
                    shape: PrimitiveShape::Prop(prop),
                    size,
                    color,
                };
                let stands = PlayServer::person_transform(place, faces_rad + turned_rad);
                spawn_replicated(world, stands, look).0
            };
        let mut things: Vec<Entity> = Vec::new();
        for (prop, right, ahead, turned_rad, color) in THINGS {
            things.push(out(
                (prop, prop.size_m()),
                (right, 0.0, ahead),
                turned_rad,
                color,
            ));
        }
        for (right, ahead, turned_rad, under) in BOXES {
            let up_m = f64::from(under) * f64::from(BOX_M.y);
            things.push(out(
                (Prop::Carton, BOX_M),
                (right, up_m, ahead),
                turned_rad,
                BOX_COLOR,
            ));
        }
        (things, solid_of(physics, at, faces_rad, &solids))
    }

    /// Has two people begin to carry boxes between a door and the street.
    fn send_movers(
        &mut self,
        (house, home): (u64, &Home),
        is_in: bool,
        world: &mut World,
    ) -> [u64; 2] {
        let mut rng = SeededRng::new(house ^ MOVER_SALT).fork(self.today as u64);
        let family = self.life.who_now(house, self.today - i64::from(!is_in));
        let movers = [family ^ MOVER_SALT, rng.next_u64()];
        let frame = LocalFrame::at(home.gate());
        let to_door = frame.to_local(home.door().to_ecef());
        let (east, north) = (to_door.x, -to_door.z);
        let long_m = hypot(east, north).max(0.1);
        let aside = (north / long_m * ASIDE_M, -east / long_m * ASIDE_M);
        for (number, id) in movers.into_iter().enumerate() {
            let way = if number == 0 { 1.0 } else { -1.0 };
            let beside = |at: Geodetic| {
                offset(
                    &LocalFrame::at(at),
                    aside.0 * way,
                    aside.1 * way,
                    at.height_m,
                )
            };
            let (door, gate) = (beside(home.door()), beside(home.gate()));
            if self.people.iter().any(|person| person.id == id) {
                continue;
            }
            // One begins at the door and the other in the street.
            let at = if number == 0 { door } else { gate };
            let faces_rad = east.atan2(north);
            let mut person = self.someone_at(id, at, faces_rad, world);
            person.music = Some(Music::Moves(Moves {
                door,
                gate,
                is_in,
                to_door: number != 0,
                waits_s: TAKES_S * 0.5,
                boxes: 0,
                shop: None,
            }));
            self.people.push(person);
        }
        movers
    }
}

impl PlayServer {
    /// Has people near `players` move house when it is the day and the hour for it, and takes
    /// away what is left of it once nobody sees that.
    pub(super) fn set_moves_out(
        &mut self,
        hour: f64,
        players: &[DVec3],
        context: &mut ServerContext<'_>,
    ) {
        let today = self.town.life.carries_in(hour);
        let carries_in = |at: DVec3| {
            let outdoors = self.weather_near(at).outdoor_share();
            today.filter(|_| outdoors >= MOVES_WEATHER)
        };
        // Whoever is in fair weather may see one begin.
        let dry: Vec<DVec3> = (players.iter().copied())
            .filter(|at| carries_in(*at).is_some())
            .collect();
        let goes_on: Vec<bool> = (self.town.moves.iter())
            .map(|moves| carries_in(moves.gate) == Some(moves.is_in))
            .collect();
        let mut over: Vec<u64> = Vec::new();
        let under_way = std::mem::take(&mut self.town.moves);
        for (mut moves, goes_on) in under_way.into_iter().zip(goes_on) {
            let away = players.iter().map(|eye| eye.distance(moves.gate));
            let away_m = away.fold(f64::MAX, f64::min);
            let is_on = goes_on && self.town.life.moves_on(moves.house, self.town.today);
            let is_gone = !self.town.settled.contains(&moves.tile) || away_m > VANISH_BEYOND_M;
            if !is_on || is_gone {
                over.extend(moves.movers);
            }
            if is_gone || (!is_on && away_m > INDOORS_BEYOND_M) {
                moves.clear(context.ports.physics.as_mut(), context.world);
            } else {
                self.town.moves.push(moves);
            }
        }
        for person in &mut self.town.people {
            if over.contains(&person.id) && person.moves_house() {
                person.puts_down(context.world);
                person.music = Some(Music::Leaves);
            }
        }
        if let Some(is_in) = today.filter(|_| !dry.is_empty()) {
            self.begin_a_move(is_in, &dry, context);
        }
        self.put_trucks_out(players, context);
    }

    fn begin_a_move(&mut self, is_in: bool, players: &[DVec3], context: &mut ServerContext<'_>) {
        let Some((tile, house, mut home, gate)) = self.town.next_to_move(players) else {
            return;
        };
        if Self::is_ceded(&self.ceded, gate) || !home.stands_on(&self.ground) {
            return;
        }
        let (things, solid) = self.town.put_things_out(
            &home,
            &self.ground,
            context.ports.physics.as_mut(),
            context.world,
        );
        let movers = self.town.send_movers((house, &home), is_in, context.world);
        self.town.moves.push(MovingDay {
            house,
            tile,
            gate,
            is_in,
            things,
            solid,
            movers,
            truck: None,
            has_looked: false,
        });
        let line = format!(
            "somebody moves {} a house at {:.6}, {:.6}",
            if is_in { "into" } else { "out of" },
            home.gate().latitude_deg(),
            home.gate().longitude_deg()
        );
        context.ports.telemetry.log(Severity::Info, "play", &line);
    }

    /// The place at the kerb of a tile nearest to a place, if one is near, and rather one where
    /// nobody is parked: where it is, the
    /// compass direction a car stands in there, in radians, and how the road climbs.
    /// `for_goods` is whether it may stand on a busier road too while it is unloaded.
    pub(super) fn kerb_near(
        &self,
        tile: TileId,
        at: DVec3,
        for_goods: bool,
    ) -> Option<(Geodetic, f64, f64)> {
        let near = Geodetic::from_ecef(at);
        let (latitude_deg, longitude_deg) = (near.latitude_deg(), near.longitude_deg());
        let near = GeoPoint::new(longitude_deg, latitude_deg);
        // The street before a house may belong to the tile beside its own.
        let rooms = self.kerb.rooms().filter(|(other, _)| {
            other.level == tile.level
                && other.x.abs_diff(tile.x) <= 1
                && other.y.abs_diff(tile.y) <= 1
        });
        let mut places = Vec::new();
        for (id, room) in rooms {
            if let Some(built) = self.ground.built_tile(id) {
                places.extend(if for_goods {
                    loading_places_near(built, room, near, TRUCK_WITHIN_M)
                } else {
                    parking_places_near(built, room, near, TRUCK_WITHIN_M)
                });
            }
        }
        places
            .into_iter()
            .filter(|place| place.climb.abs() < LEVEL_CLIMB)
            .map(|place| {
                let (point, up_m) = (place.point, f64::from(place.base_m));
                let on = Geodetic::from_degrees(point.latitude_deg, point.longitude_deg, up_m);
                (on.to_ecef().distance(at), on, place)
            })
            .min_by(|a, b| {
                let free = |it: &(f64, Geodetic, ParkingPlace)| {
                    self.town.is_clear_of_cars(it.1, it.2.heading_rad)
                };
                (free(b).cmp(&free(a))).then(a.0.total_cmp(&b.0))
            })
            .map(|(_, mut on, place)| {
                let height = self
                    .ground
                    .surface_m(on.latitude_rad, on.longitude_rad, on.height_m);
                on.height_m = height.unwrap_or(on.height_m);
                (on, place.heading_rad, place.climb)
            })
    }

    /// Finds places for the trucks once it is known what room there is at the kerb, and has
    /// them stand there: at once if the place is free, else once nobody sees them come.
    fn put_trucks_out(&mut self, players: &[DVec3], context: &mut ServerContext<'_>) {
        for number in 0..self.town.moves.len() {
            let Some((tile, gate, has_looked)) = (self.town.moves.get(number))
                .map(|moves| (moves.tile, moves.gate, moves.has_looked))
            else {
                continue;
            };
            if !has_looked && self.kerb.room_of(tile).is_none() {
                continue;
            }
            let found = (!has_looked)
                .then(|| self.kerb_near(tile, gate, false))
                .flatten();
            let at = |place: &Geodetic| place.to_ecef();
            let Some(moves) = self.town.moves.get(number) else {
                continue;
            };
            let stands = found.map(|(place, heading_rad, _)| (place, heading_rad));
            let known = moves.truck.as_ref();
            let stands = stands.or(known.map(|truck| (truck.place, truck.heading_rad)));
            let is_clear = stands
                .is_some_and(|(place, heading_rad)| self.town.is_clear_of_cars(place, heading_rad));
            let is_unseen = stands.is_some_and(|(place, _)| {
                let mut eyes = players.iter();
                eyes.all(|eye| eye.distance(at(&place)) > INDOORS_BEYOND_M)
            });
            let Some(moves) = self.town.moves.get_mut(number) else {
                continue;
            };
            moves.has_looked = true;
            if let Some(found) = found {
                moves.truck = Some(Truck::at(found, &self.car_rules));
            }
            let Some(truck) = moves.truck.as_mut().filter(|truck| truck.out.is_none()) else {
                continue;
            };
            if !is_clear || (has_looked && !is_unseen) {
                continue;
            }
            truck.stand(BOX_TRUCK_PAINTS[0], context);
        }
    }
}
