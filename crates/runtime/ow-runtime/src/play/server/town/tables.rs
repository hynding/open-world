//! The tables in the rooms of restaurants and cafés.
//!
//! They stand to either side of the counter where the room is wide enough. While the place is
//! open some of the chairs are taken by people from the town, and players sit down on the rest.

use super::super::bench::{Bench, BenchWay};
use super::super::damage::StandingKey;
use super::halls::{HallKey, Seated};
use super::{Premises, inside, offset};
use crate::play::server::PlayServer;
use crate::{ServerContext, spawn_replicated};
use ow_built::{BuiltTile, Place, door_of};
use ow_economy::ShopKind;
use ow_entity::Entity;
use ow_geo::{Geodetic, LocalFrame};
use ow_math::{DVec3, SeededRng, Vec3};
use ow_port_physics::{BodyDesc, BodyId, BodyKind, ColliderDesc, PhysicsPort, Shape};
use ow_props::Prop;

use ow_session::{Appearance, PrimitiveShape};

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
}

/// Where the tables of a place to eat stand on its floor, and the compass direction from the door
/// into it, in radians, which each of them looks along.
fn table_places(tile: &BuiltTile, place: &Place) -> Option<(Vec<Geodetic>, f64)> {
    let mut in_the_building = tile.places.iter();
    if in_the_building.any(|other| other.building == place.building && other != place) {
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
    let has_room = |(right_m, in_m): &(f64, f64)| {
        [
            (-1.0, -1.0),
            (1.0, -1.0),
            (1.0, 1.0),
            (-1.0, 1.0),
            (0.0, 1.0),
        ]
        .iter()
        .all(|(x, y)| inside(&corners, spot(right_m + x * ROOM_M.0, in_m + y * ROOM_M.1)))
    };
    let spots = SPOTS_M.iter().filter(|spot| has_room(spot));
    let places = spots.map(|(right_m, in_m)| {
        let (east_m, north_m) = spot(*right_m, *in_m);
        offset(&frame, east_m, north_m, floor_m)
    });
    Some((places.collect(), door.inward_rad))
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

fn solid(physics: &mut dyn PhysicsPort, table: Geodetic, heading_rad: f64) -> Option<BodyId> {
    if !physics.capabilities().collisions {
        return None;
    }
    let size = Prop::TableForTwo.size_m();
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
        let mut found = Vec::new();
        for tile in self.ground.built_tiles() {
            let units = self.town.shops.iter().filter(|unit| {
                unit.tile == tile.id
                    && unit.premises == Premises::Room
                    && !unit.entities.is_empty()
                    && matches!(unit.shop.kind, ShopKind::Food | ShopKind::Cafe)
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
                    if is_near(unit.door.to_ecef(), NEAR_M.0) {
                        found.extend(table_places(tile, place).map(|at| (key, unit.seed, at)));
                    }
                    continue;
                };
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
            for table in dining.tables {
                context.world.despawn(table);
            }
            for body in dining.bodies {
                let _ = context.ports.physics.remove_body(body);
            }
        }
        for (key, seed, (places, inward_rad)) in found {
            let mut rng = SeededRng::new(u64::from(seed));
            let color = TOPS[rng.index(TOPS.len())];
            let mut dining = Dining {
                seated: Seated::default(),
                tables: Vec::new(),
                bodies: Vec::new(),
                is_busy: false,
                seed,
            };
            for table in places {
                let table_m = Prop::TableForTwo.size_m();
                let middle = Geodetic {
                    height_m: table.height_m + f64::from(table_m.y) * 0.5,
                    ..table
                };
                let (entity, _) = spawn_replicated(
                    context.world,
                    Self::person_transform(middle, inward_rad),
                    Appearance::Primitive {
                        shape: PrimitiveShape::Prop(Prop::TableForTwo),
                        size: table_m,
                        color,
                    },
                );
                dining.tables.push(entity);
                let body = solid(context.ports.physics.as_mut(), table, inward_rad);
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
