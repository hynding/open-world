//! The tables in the rooms of restaurants and cafés.
//!
//! They stand to either side of the counter where the room is wide enough. While the place is
//! open some of the chairs are taken by people from the town, and players sit down on the rest.
//!
//! A bar has a jukebox too, which plays while it is open and is heard out in the street, and
//! many have a floor to dance on where a restaurant has its other tables.

use super::super::bench::{Bench, BenchWay};
use super::super::damage::StandingKey;
use super::buskers::number_of;
use super::halls::{HallKey, Seated};
use super::{Premises, guises, identity, inside, offset, on_the_street};
use crate::play::server::PlayServer;
use crate::{ServerContext, spawn_replicated};
use ow_built::{BuiltTile, Place, door_of};
use ow_economy::ShopKind;
use ow_entity::Entity;
use ow_geo::{Geodetic, LocalFrame};
use ow_math::{DVec3, SeededRng, Vec3};
use ow_port_physics::{BodyDesc, BodyId, BodyKind, ColliderDesc, PhysicsPort, Shape};
use ow_props::Prop;

use ow_session::{Appearance, PrimitiveShape, StandIn};

/// How near a player is to the door of a place to eat before its tables are put out, and how
/// near they stay there, in metres.
const NEAR_M: (f64, f64) = (45.0, 60.0);
/// Where tables stand if there is room: so far to either side of the door and in from it, in
/// metres. The counter is straight ahead.
const SPOTS_M: [(f64, f64); 6] = [
    (2.7, 2.1),
    (-2.7, 2.1),
    (2.7, 4.0),
    (-2.7, 4.0),
    (2.7, 5.9),
    (-2.7, 5.9),
];
/// How much room there has to be from the middle of a table to the walls, to either side and to
/// the front and back, in metres: for its chairs, for whoever goes by, and for the shelves.
const ROOM_M: (f64, f64) = (1.9, 0.95);
/// Where the middle of the floor to dance on is in the same way, how far from it they dance, and
/// how much room that takes to every side, in metres.
const FLOOR_M: (f64, f64) = (-2.5, 3.1);
const DANCES_M: f64 = 0.85;
const FLOOR_ROOM_M: f64 = 1.35;
/// Where a jukebox stands if there is room, the first choice first, how much it needs to every
/// side, and how far it stays from the middle of a table and of the floor, in metres.
const JUKEBOX_M: [(f64, f64); 6] = [
    (-2.6, 5.2),
    (2.6, 5.9),
    (2.0, 4.6),
    (-1.9, 1.0),
    (1.9, 1.0),
    (0.0, 4.2),
];
const JUKEBOX_ROOM_M: f64 = 0.5;
const JUKEBOX_CLEAR_M: f64 = 1.45;
/// What else a bar has in one of those places, by its own number, with its colour as a linear
/// one, and how much room it needs to every side and stays from the jukebox, in metres.
const ALSO_IN_A_BAR: [(Prop, [f32; 4]); 5] = [
    (Prop::OneArmedBandit, [0.5, 0.05, 0.06, 1.0]),
    (Prop::BarrelTable, [0.3, 0.16, 0.07, 1.0]),
    (Prop::KaraokeCorner, [0.1, 0.12, 0.3, 1.0]),
    (Prop::HighBarTable, [0.2, 0.1, 0.05, 1.0]),
    (Prop::MirrorBall, [0.45, 0.47, 0.53, 1.0]),
];
const ALSO_ROOM_M: f64 = 0.85;
const ALSO_APART_M: f64 = 1.6;
/// What stands on tables while people eat there, and in bars, with its colour as a linear one,
/// and where: to the right of the middle of the table and ahead of it, and how high, in metres.
const SERVED: [(Prop, [f32; 4]); 5] = [
    (Prop::CandleAndWine, [0.19, 0.02, 0.03, 1.0]),
    (Prop::BowlOfSalad, [0.3, 0.14, 0.05, 1.0]),
    (Prop::BowlOfNoodleSoup, [0.07, 0.15, 0.3, 1.0]),
    (Prop::FishAndChips, [0.2, 0.3, 0.45, 1.0]),
    (Prop::SoupInACup, [0.6, 0.5, 0.35, 1.0]),
];
const DRUNK: [(Prop, [f32; 4]); 4] = [
    (Prop::BeerMugs, [0.75, 0.42, 0.06, 1.0]),
    (Prop::RowOfBeerBottles, [0.2, 0.09, 0.03, 1.0]),
    (Prop::ShotGlasses, [0.7, 0.6, 0.4, 1.0]),
    (Prop::BarNuts, [0.35, 0.18, 0.08, 1.0]),
];
const ON_TABLE_M: (f64, f64, f64) = (0.19, 0.2, 0.753);
const JUKEBOX_COLOR: [f32; 4] = [0.42, 0.1, 0.07, 1.0];
/// Mixed into the number of a bar for who dances there.
const DANCER_SALT: u64 = 0x6461_6e63;
/// How far the middle of a chair is from that of its table, and how far from it somebody stands
/// who gets up, in metres.
const CHAIR_M: f64 = 0.66;
const STANDS_M: f64 = 1.25;
/// What the tops are made of, as linear colours.
const TOPS: [[f32; 4]; 3] = [
    [0.32, 0.17, 0.08, 1.0],
    [0.55, 0.38, 0.2, 1.0],
    [0.62, 0.6, 0.56, 1.0],
];

/// A place to eat near a player, with its tables put out.
pub(super) struct Dining {
    pub(super) seated: Seated,
    tables: Vec<Entity>,
    bodies: Vec<BodyId>,
    /// Whether people from the town have come in.
    is_busy: bool,
    seed: u32,
    bar: Option<BarRoom>,
}

/// What a bar has besides.
struct BarRoom {
    /// The number it is known by.
    shop: u64,
    /// Where its jukebox stands and the compass direction it faces, in radians.
    jukebox: Option<(Geodetic, f64)>,
    /// The middle of the floor people dance on.
    floor: Option<Geodetic>,
    /// What is there only while it is open, and who dances.
    plays: Vec<Entity>,
    dancers: Vec<Entity>,
}

/// Where things go in a room.
struct Laid {
    tables: Vec<Geodetic>,
    /// The compass direction from the door into it, in radians.
    inward_rad: f64,
    jukebox: Option<Geodetic>,
    /// Where there is room for something else a bar has.
    also: Option<Geodetic>,
    floor: Option<Geodetic>,
}

/// What stands where on the floor of a place to eat or of a bar, which has people dance if
/// `dances` says so.
fn lay_out(tile: &BuiltTile, place: &Place, is_bar: bool, dances: bool) -> Option<Laid> {
    let mut in_the_building = tile.places.iter();
    let shares = in_the_building.any(|other| other.building == place.building && other != place);
    if shares && !is_bar {
        // They share the room.
        return None;
    }
    let door = door_of(tile, place)?;
    let building = tile.buildings.get(place.building as usize)?;
    let floor_m = f64::from(door.floor_m);
    let at = |point: &ow_built::GeoPoint| {
        Geodetic::from_degrees(point.latitude_deg, point.longitude_deg, floor_m)
    };
    let frame = LocalFrame::at(at(&door.point));
    let corners: Vec<(f64, f64)> = building
        .footprint
        .iter()
        .map(|corner| {
            let local = frame.to_local(at(corner).to_ecef());
            (local.x, -local.z)
        })
        .collect();
    let (east, north) = door.inward_rad.sin_cos();
    let spot = |right_m: f64, in_m: f64| {
        (
            north * right_m + east * in_m,
            -east * right_m + north * in_m,
        )
    };
    let has_room = |(right_m, in_m): (f64, f64), (aside_m, deep_m): (f64, f64)| {
        [
            (-1.0, -1.0),
            (1.0, -1.0),
            (1.0, 1.0),
            (-1.0, 1.0),
            (0.0, 1.0),
        ]
        .iter()
        .all(|(x, y)| inside(&corners, spot(right_m + x * aside_m, in_m + y * deep_m)))
    };
    let on_floor = |(right_m, in_m): (f64, f64)| {
        let (east_m, north_m) = spot(right_m, in_m);
        offset(&frame, east_m, north_m, floor_m)
    };
    let floor =
        Some(FLOOR_M).filter(|at| dances && !shares && has_room(*at, (FLOOR_ROOM_M, FLOOR_ROOM_M)));
    let tables: Vec<(f64, f64)> = SPOTS_M
        .into_iter()
        .filter(|at| !shares && has_room(*at, ROOM_M))
        // The side with the floor is kept free.
        .filter(|(right_m, _)| floor.is_none() || *right_m > 0.0)
        .collect();
    let is_clear = |at: &(f64, f64)| {
        let mut taken = tables.iter().chain(&floor);
        taken.all(|it| (it.0 - at.0).hypot(it.1 - at.1) > JUKEBOX_CLEAR_M)
    };
    let jukebox: Option<(f64, f64)> = JUKEBOX_M
        .into_iter()
        .filter(|at| is_bar && has_room(*at, (JUKEBOX_ROOM_M, JUKEBOX_ROOM_M)))
        .find(is_clear);
    let also = jukebox.and_then(|music| {
        let mut others = JUKEBOX_M.into_iter();
        others.find(|at| {
            has_room(*at, (ALSO_ROOM_M, ALSO_ROOM_M))
                && is_clear(at)
                && (music.0 - at.0).hypot(music.1 - at.1) > ALSO_APART_M
        })
    });
    Some(Laid {
        inward_rad: door.inward_rad,
        also: also.map(on_floor),
        jukebox: jukebox.map(on_floor),
        floor: floor.map(on_floor),
        tables: tables.into_iter().map(on_floor).collect(),
    })
}

/// The two chairs of a table.
fn chairs(table: Geodetic, heading_rad: f64) -> [(Geodetic, f64, Geodetic); 2] {
    let frame = LocalFrame::at(table);
    [-1.0, 1.0].map(|side| {
        let to = |away_m: f64| {
            let (east, north) = heading_rad.sin_cos();
            offset(
                &frame,
                north * side * away_m,
                -east * side * away_m,
                table.height_m,
            )
        };
        let looks_rad = heading_rad - side * std::f64::consts::FRAC_PI_2;
        (to(CHAIR_M), looks_rad, to(STANDS_M))
    })
}

fn solid(
    physics: &mut dyn PhysicsPort,
    prop: Prop,
    table: Geodetic,
    heading_rad: f64,
) -> Option<BodyId> {
    if !physics.capabilities().collisions {
        return None;
    }
    let size = prop.size_m();
    let at = PlayServer::person_transform(table, heading_rad);
    let body = physics
        .create_body(BodyDesc::new(BodyKind::Static, at))
        .ok()?;
    let mut top = ColliderDesc::new(Shape::Cuboid {
        half_extents_m: size * 0.5,
    });
    top.offset_m = Vec3::new(0.0, size.y * 0.5, 0.0);
    if physics.add_collider(body, top).is_err() {
        let _ = physics.remove_body(body);
        return None;
    }
    Some(body)
}

/// Shows a thing that stands on the floor.
fn stands(
    world: &mut ow_entity::World,
    prop: Prop,
    (foot, heading_rad): (Geodetic, f64),
    color: [f32; 4],
) -> Entity {
    let size = prop.size_m();
    let middle = Geodetic {
        height_m: foot.height_m + f64::from(size.y) * 0.5,
        ..foot
    };
    let look = Appearance::Primitive {
        shape: PrimitiveShape::Prop(prop),
        size,
        color,
    };
    spawn_replicated(
        world,
        PlayServer::person_transform(middle, heading_rad),
        look,
    )
    .0
}

impl BarRoom {
    /// Has the music play while the bar is open and as many dance as `many`.
    fn keep(&mut self, is_open: bool, many: usize, world: &mut ow_entity::World, size: Vec3) {
        if is_open && self.plays.is_empty() {
            let jukebox = self.jukebox;
            self.plays
                .extend(jukebox.map(|at| stands(world, Prop::Jukebox, at, JUKEBOX_COLOR)));
        } else if !is_open {
            self.clear(world);
        }
        let Some(floor) = self.floor.filter(|_| is_open) else {
            return;
        };
        while self.dancers.len() > many {
            if let Some(dancer) = self.dancers.pop() {
                world.despawn(dancer);
            }
        }
        for number in self.dancers.len()..many {
            let way = (number as f64 + 0.3) / 5.0 * std::f64::consts::TAU;
            let frame = LocalFrame::at(floor);
            let (east, north) = (way.sin() * DANCES_M, way.cos() * DANCES_M);
            let at = offset(&frame, east, north, floor.height_m);
            let id = SeededRng::new(self.shop ^ DANCER_SALT)
                .fork(number as u64)
                .next_u64();
            let mut look = on_the_street(id, size);
            if let Appearance::Figure { kind, .. } = &mut look {
                *kind = StandIn::Dancing;
            }
            // They face the middle.
            let faces_rad = way + std::f64::consts::PI;
            let place = PlayServer::person_transform(at, faces_rad);
            let (entity, _) = spawn_replicated(world, place, look);
            guises::put_on(world, entity, guises::guise_of(&identity(id)));
            self.dancers.push(entity);
        }
    }

    fn clear(&mut self, world: &mut ow_entity::World) {
        for entity in self.plays.drain(..).chain(self.dancers.drain(..)) {
            world.despawn(entity);
        }
    }
}

impl PlayServer {
    /// Puts out the tables of the places to eat that players come near, has people from the town
    /// sit there while they are open, and clears them away again.
    pub(super) fn step_tables(
        &mut self,
        hour: f64,
        players: &[DVec3],
        sat_on: &[StandingKey],
        context: &mut ServerContext<'_>,
    ) {
        let rules = *self.town.halls.rules();
        let is_near = |at: DVec3, within_m: f64| {
            rules.enabled >= 0.5 && players.iter().any(|eye| eye.distance(at) < within_m)
        };
        let size = self.person_size();
        let mut wanted: Vec<HallKey> = Vec::new();
        let mut found: Vec<(HallKey, u32, Option<u64>, Laid)> = Vec::new();
        for tile in self.ground.built_tiles() {
            let units = self.town.shops.iter().filter(|unit| {
                unit.tile == tile.id
                    && unit.premises == Premises::Room
                    && unit.is_set_up()
                    && matches!(
                        unit.shop.kind,
                        ShopKind::Food | ShopKind::Cafe | ShopKind::Bar
                    )
                    && is_near(unit.door.to_ecef(), NEAR_M.1)
            });
            for unit in units {
                let Some(place) = tile.places.iter().find(|place| place.seed == unit.seed) else {
                    continue;
                };
                let key = (tile.id, place.building);
                wanted.push(key);
                let is_open = unit.shop.is_open(hour, &self.town.economy);
                let known = self.town.halls.dining.get_mut(&key);
                let Some(dining) = known else {
                    let is_bar = unit.shop.kind == ShopKind::Bar;
                    let shop = number_of(unit);
                    let is_known = (found.iter()).any(|(other, ..)| *other == key);
                    if is_near(unit.door.to_ecef(), NEAR_M.0) && !is_known {
                        // Busy enough or not, the floor is there on every night.
                        let dances = is_bar && self.town.nights.rules.dancers(shop, 1.0) > 0;
                        let laid = lay_out(tile, place, is_bar, dances);
                        found.extend(
                            laid.map(|laid| (key, unit.seed, is_bar.then_some(shop), laid)),
                        );
                    }
                    continue;
                };
                if let Some(bar) = &mut dining.bar {
                    let nights = &self.town.nights;
                    let many = nights.rules.dancers(bar.shop, nights.busy);
                    bar.keep(is_open, many, context.world, size);
                }
                if is_open && !dining.is_busy {
                    let seed = u64::from(dining.seed);
                    dining
                        .seated
                        .fill(seed, &rules, sat_on, context.world, size);
                } else if !is_open && dining.is_busy {
                    dining.seated.empty(context.world);
                }
                dining.is_busy = is_open;
            }
        }
        let known = self.town.halls.dining.keys().copied();
        let left: Vec<HallKey> = known.filter(|key| !wanted.contains(key)).collect();
        for key in left {
            let Some(mut dining) = self.town.halls.dining.remove(&key) else {
                continue;
            };
            dining.seated.empty(context.world);
            if let Some(bar) = &mut dining.bar {
                bar.clear(context.world);
            }
            for table in dining.tables {
                context.world.despawn(table);
            }
            for body in dining.bodies {
                let _ = context.ports.physics.remove_body(body);
            }
        }
        let mut dancing = 0;
        for dining in self.town.halls.dining.values() {
            dancing += dining.bar.as_ref().map_or(0, |bar| bar.dancers.len());
        }
        self.town.nights.watch.dancing = dancing;
        for (key, seed, bar, laid) in found {
            let inward_rad = laid.inward_rad;
            let faces_door_rad = inward_rad + std::f64::consts::PI;
            let mut rng = SeededRng::new(u64::from(seed));
            let color = TOPS[rng.index(TOPS.len())];
            let mut dining = Dining {
                seated: Seated::default(),
                tables: Vec::new(),
                bodies: Vec::new(),
                is_busy: false,
                seed,
                bar: bar.map(|shop| BarRoom {
                    shop,
                    jukebox: laid.jukebox.map(|at| (at, faces_door_rad)),
                    floor: laid.floor,
                    plays: Vec::new(),
                    dancers: Vec::new(),
                }),
            };
            if let Some(at) = laid.jukebox {
                let physics = context.ports.physics.as_mut();
                dining
                    .bodies
                    .extend(solid(physics, Prop::Jukebox, at, faces_door_rad));
            }
            let (also, color_of_it) = ALSO_IN_A_BAR[rng.index(ALSO_IN_A_BAR.len())];
            if let Some(at) = laid.also {
                let way = (at, faces_door_rad);
                let entity = stands(context.world, also, way, color_of_it);
                dining.tables.push(entity);
                let physics = context.ports.physics.as_mut();
                dining
                    .bodies
                    .extend(solid(physics, also, at, faces_door_rad));
            }
            let served: &[(Prop, [f32; 4])] = if dining.bar.is_some() {
                &DRUNK
            } else {
                &SERVED
            };
            for table in laid.tables {
                if let Some((thing, color)) = served.get(rng.index(served.len())) {
                    let (right_m, ahead_m, up_m) = ON_TABLE_M;
                    let (east, north) = inward_rad.sin_cos();
                    let on_it = offset(
                        &LocalFrame::at(table),
                        north * right_m + east * ahead_m,
                        -east * right_m + north * ahead_m,
                        table.height_m + up_m,
                    );
                    let entity = stands(context.world, *thing, (on_it, inward_rad), *color);
                    dining.tables.push(entity);
                }
                let entity = stands(context.world, Prop::TableForTwo, (table, inward_rad), color);
                dining.tables.push(entity);
                let body = solid(
                    context.ports.physics.as_mut(),
                    Prop::TableForTwo,
                    table,
                    inward_rad,
                );
                dining.bodies.extend(body);
                for (foot, heading_rad, beside) in chairs(table, inward_rad) {
                    let number = dining.seated.seats.len() as u32;
                    dining.seated.seats.push(Bench {
                        key: Seated::key(key, number),
                        foot,
                        heading_rad,
                        way: BenchWay::Chair { beside },
                    });
                }
            }
            self.town.halls.dining.insert(key, dining);
        }
    }
}
