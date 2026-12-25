//! The world the simulation stands on: terrain and buildings near the
//! players, held as data and as static colliders.
//!
//! The client streams tiles to draw them; the server streams its own, much
//! smaller, set to collide with. It keeps the finest tiles around each
//! player and gives each to the physics adapter as a triangle mesh when the
//! adapter can take one. Heights are answered from the tile data itself, so
//! the ground is known even on an adapter with no collisions.

use ow_built::{BuiltTile, GeoPoint, barriers_mesh, bridges_mesh, buildings_mesh, deck_height_m};
use ow_geo::{Geodetic, TileId};
use ow_math::Transform;
use ow_port_geodata::{GeodataPort, TileAddress, TileRequestId};
use ow_port_physics::{BodyDesc, BodyId, BodyKind, ColliderDesc, PhysicsPort, Shape};
use ow_port_telemetry::{Severity, TelemetryPort};
use ow_terrain::{TerrainTile, build_mesh};
use ow_world::TilesetIndex;
use std::collections::BTreeMap;

/// The state every tileset has.
const BASE_STATE: &str = "base";
/// How many ticks a tile is kept after the last player needed it.
const KEEP_TICKS: u64 = 600;
/// How many problems one layer may write to the log.
const MAX_LOGGED: u32 = 6;
/// How far above someone the deck of a bridge may be for them to be on it,
/// in metres.
const STEP_ONTO_DECK_M: f64 = 1.5;
/// How far from the middle of its road the deck of the widest bridge
/// reaches, in metres.
const WIDEST_HALF_DECK_M: f64 = 10.0;
/// The earth's radius, to measure a few metres by, in metres.
const EARTH_RADIUS_M: f64 = 6_371_009.0;
/// The friction of the ground and of walls.
const WORLD_FRICTION: f32 = 0.9;

/// One kind of tile the simulation collides with.
trait Collidable: Sized {
    fn decode(bytes: &[u8]) -> Result<Self, String>;
    /// The triangles to collide with, relative to a centre, or `None` when
    /// the tile holds nothing solid.
    fn solid(&self) -> Option<(ow_math::DVec3, Vec<[f32; 3]>, Vec<u32>)>;
}

impl Collidable for TerrainTile {
    fn decode(bytes: &[u8]) -> Result<Self, String> {
        TerrainTile::decode(bytes).map_err(|error| error.to_string())
    }

    fn solid(&self) -> Option<(ow_math::DVec3, Vec<[f32; 3]>, Vec<u32>)> {
        let mesh = build_mesh(self, 0.0, 1.0);
        Some((mesh.center, mesh.positions, mesh.indices))
    }
}

impl Collidable for BuiltTile {
    fn decode(bytes: &[u8]) -> Result<Self, String> {
        BuiltTile::decode(bytes).map_err(|error| error.to_string())
    }

    fn solid(&self) -> Option<(ow_math::DVec3, Vec<[f32; 3]>, Vec<u32>)> {
        let mut mesh = buildings_mesh(self);
        // Each is measured from the same middle of the tile.
        for more in [bridges_mesh(self), barriers_mesh(self)] {
            let first = u32::try_from(mesh.positions.len()).ok()?;
            mesh.positions.extend(more.positions);
            let corners = more.indices.iter();
            mesh.indices.extend(corners.map(|index| index + first));
        }
        (!mesh.is_empty()).then_some((mesh.center, mesh.positions, mesh.indices))
    }
}

enum Slot<T> {
    Requested,
    /// The source has no such tile or it could not be read.
    Missing,
    Ready {
        tile: T,
        body: Option<BodyId>,
    },
}

struct Layer<T> {
    name: &'static str,
    state: String,
    index_request: Option<TileRequestId>,
    index: Option<TilesetIndex>,
    /// True when the layer has no index at all, so there is nothing to wait for.
    absent: bool,
    tiles: BTreeMap<TileId, (Slot<T>, u64)>,
    pending: BTreeMap<TileRequestId, TileId>,
    logged: u32,
}

impl<T: Collidable> Layer<T> {
    fn new(name: &'static str, state: &str) -> Self {
        Self {
            name,
            state: state.to_owned(),
            index_request: None,
            index: None,
            absent: false,
            tiles: BTreeMap::new(),
            pending: BTreeMap::new(),
            logged: 0,
        }
    }

    fn log(&mut self, telemetry: &mut dyn TelemetryPort, severity: Severity, message: &str) {
        if self.logged < MAX_LOGGED {
            self.logged += 1;
            telemetry.log(
                severity,
                "play_ground",
                &format!("{}: {message}", self.name),
            );
        }
    }

    /// The finest tile the index lists that contains a place.
    fn finest(&self, latitude_rad: f64, longitude_rad: f64) -> Option<TileId> {
        let index = self.index.as_ref()?;
        let finest = index.max_level()?;
        let coarsest = index.min_level()?;
        (coarsest..=finest)
            .rev()
            .map(|level| TileId::containing(level, latitude_rad, longitude_rad))
            .find(|id| index.contains(*id))
    }

    /// Asks for the layer's index, and takes it from `arrived` when it is
    /// there. Both layers read the same answers, so the caller polls once.
    fn load_index(
        &mut self,
        geodata: &mut dyn GeodataPort,
        arrived: &[ow_port_geodata::IndexResponse],
        telemetry: &mut dyn TelemetryPort,
    ) {
        if self.index.is_some() || self.absent {
            return;
        }
        let Some(request) = self.index_request else {
            self.index_request = Some(geodata.request_index(self.name, &self.state));
            return;
        };
        for response in arrived {
            if response.id != request {
                continue;
            }
            let parsed = response
                .result
                .clone()
                .map_err(|error| error.to_string())
                .and_then(|bytes| String::from_utf8(bytes).map_err(|error| error.to_string()))
                .and_then(|text| TilesetIndex::parse(&text).map_err(|error| error.to_string()));
            match parsed {
                Ok(index) => self.index = Some(index),
                Err(_) if self.state != BASE_STATE => {
                    // This state has no such layer; the base world stands in.
                    self.state = BASE_STATE.to_owned();
                    self.index_request = None;
                }
                Err(error) => {
                    self.absent = true;
                    self.log(
                        telemetry,
                        Severity::Info,
                        &format!("no tiles to collide with ({error})"),
                    );
                }
            }
        }
    }

    /// Marks the tiles around a place as needed now and asks for the ones
    /// not held.
    fn need(&mut self, at: Geodetic, tick: u64, geodata: &mut dyn GeodataPort) {
        let Some(center) = self.finest(at.latitude_rad, at.longitude_rad) else {
            return;
        };
        let size = TileId::size_rad(center.level);
        for row in -1..=1 {
            for column in -1..=1 {
                let latitude = at.latitude_rad + f64::from(row) * size;
                let longitude = at.longitude_rad + f64::from(column) * size;
                let Some(id) = self.finest(latitude, longitude) else {
                    continue;
                };
                if let Some(held) = self.tiles.get_mut(&id) {
                    held.1 = tick;
                    continue;
                }
                // The tile under the player matters most.
                let priority = if row == 0 && column == 0 {
                    1.0e9
                } else {
                    1.0e8
                };
                let request = geodata.request(
                    TileAddress {
                        layer: self.name.to_owned(),
                        state: self.state.clone(),
                        level: id.level,
                        x: id.x,
                        y: id.y,
                    },
                    priority,
                );
                self.pending.insert(request, id);
                self.tiles.insert(id, (Slot::Requested, tick));
            }
        }
    }

    fn receive(
        &mut self,
        arrived: &[ow_port_geodata::TileResponse],
        physics: &mut dyn PhysicsPort,
        telemetry: &mut dyn TelemetryPort,
        prepare: &dyn Fn(&mut T),
    ) {
        let meshes = physics.capabilities().triangle_meshes;
        for response in arrived {
            let Some(id) = self.pending.remove(&response.id) else {
                continue;
            };
            let decoded = match &response.result {
                Ok(bytes) => T::decode(bytes),
                Err(error) => Err(error.to_string()),
            };
            let slot = match decoded {
                Ok(mut tile) => {
                    prepare(&mut tile);
                    let body = if meshes {
                        tile.solid().and_then(|(center, vertices, indices)| {
                            let body = physics
                                .create_body(BodyDesc::new(
                                    BodyKind::Static,
                                    Transform::from_translation(center),
                                ))
                                .ok()?;
                            let mut collider =
                                ColliderDesc::new(Shape::TriangleMesh { vertices, indices });
                            collider.friction = WORLD_FRICTION;
                            match physics.add_collider(body, collider) {
                                Ok(_) => Some(body),
                                Err(_) => {
                                    let _ = physics.remove_body(body);
                                    None
                                }
                            }
                        })
                    } else {
                        None
                    };
                    Slot::Ready { tile, body }
                }
                Err(error) => {
                    self.log(
                        telemetry,
                        Severity::Warning,
                        &format!("tile {}/{}/{} not usable: {error}", id.level, id.x, id.y),
                    );
                    Slot::Missing
                }
            };
            if let Some(held) = self.tiles.get_mut(&id) {
                held.0 = slot;
            } else if let Slot::Ready {
                body: Some(body), ..
            } = slot
            {
                // Nobody wants it any more.
                let _ = physics.remove_body(body);
            }
        }
    }

    fn forget_old(
        &mut self,
        tick: u64,
        geodata: &mut dyn GeodataPort,
        physics: &mut dyn PhysicsPort,
    ) {
        let old: Vec<TileId> = self
            .tiles
            .iter()
            .filter(|(_, held)| held.1 + KEEP_TICKS < tick)
            .map(|(id, _)| *id)
            .collect();
        for id in old {
            match self.tiles.remove(&id) {
                Some((
                    Slot::Ready {
                        body: Some(body), ..
                    },
                    _,
                )) => {
                    let _ = physics.remove_body(body);
                }
                Some((Slot::Requested, _)) => {
                    let requests: Vec<TileRequestId> = self
                        .pending
                        .iter()
                        .filter(|(_, pending)| **pending == id)
                        .map(|(request, _)| *request)
                        .collect();
                    for request in requests {
                        self.pending.remove(&request);
                        geodata.cancel(request);
                    }
                }
                _ => {}
            }
        }
    }

    /// The tile holding a place, when it has arrived. `Err(true)` means it
    /// is still on its way, `Err(false)` that there is none.
    fn at(&self, latitude_rad: f64, longitude_rad: f64) -> Result<&T, bool> {
        if self.index.is_none() {
            return Err(!self.absent);
        }
        let Some(id) = self.finest(latitude_rad, longitude_rad) else {
            return Err(false);
        };
        match self.tiles.get(&id) {
            Some((Slot::Ready { tile, .. }, _)) => Ok(tile),
            Some((Slot::Missing, _)) => Err(false),
            Some((Slot::Requested, _)) | None => Err(true),
        }
    }

    fn body_count(&self) -> usize {
        self.tiles
            .values()
            .filter(|held| matches!(held.0, Slot::Ready { body: Some(_), .. }))
            .count()
    }
}

/// The terrain and buildings near the players.
pub struct GroundTiles {
    terrain: Layer<TerrainTile>,
    built: Layer<BuiltTile>,
    /// The big wheels that stand in place of what the tiles have there.
    wheels: Vec<crate::PlacedWheel>,
    tick: u64,
}

impl GroundTiles {
    /// An empty ground for a world state; nothing is asked for until
    /// [`GroundTiles::update`] is given somewhere to look.
    pub fn new(terrain_layer: &'static str, built_layer: &'static str, state: &str) -> Self {
        Self {
            terrain: Layer::new(terrain_layer, state),
            built: Layer::new(built_layer, state),
            wheels: Vec::new(),
            tick: 0,
        }
    }

    /// Leaves out of the tiles still to come the blocks that stand where
    /// big wheels do.
    pub fn leave_room_for(&mut self, wheels: &[crate::PlacedWheel]) {
        self.wheels = wheels.to_vec();
    }

    /// Streams the tiles around each of `places` and drops the ones no
    /// longer near anybody. Call once a tick.
    pub fn update(
        &mut self,
        places: &[Geodetic],
        geodata: &mut dyn GeodataPort,
        physics: &mut dyn PhysicsPort,
        telemetry: &mut dyn TelemetryPort,
    ) {
        self.tick += 1;
        let indexes = geodata.poll_indexes();
        self.terrain.load_index(geodata, &indexes, telemetry);
        self.built.load_index(geodata, &indexes, telemetry);
        for place in places {
            self.terrain.need(*place, self.tick, geodata);
            self.built.need(*place, self.tick, geodata);
        }
        let arrived = geodata.poll();
        self.terrain.receive(&arrived, physics, telemetry, &|_| ());
        let wheels = &self.wheels;
        self.built.receive(&arrived, physics, telemetry, &|tile| {
            crate::fairground::make_room(tile, wheels);
        });
        self.terrain.forget_old(self.tick, geodata, physics);
        self.built.forget_old(self.tick, geodata, physics);
    }

    /// The height of the terrain at a place in metres above the ellipsoid,
    /// or `None` while the finest tile there has not arrived.
    pub fn height_m(&self, latitude_rad: f64, longitude_rad: f64) -> Option<f64> {
        let tile = self.terrain.at(latitude_rad, longitude_rad).ok()?;
        let bounds = tile.id().bounds();
        let u = (longitude_rad - bounds.west_rad) / bounds.width_rad();
        let v = (latitude_rad - bounds.south_rad) / bounds.height_rad();
        Some(tile.sample_height_m(u, v))
    }

    /// The height of what there is to stand on at a place, in metres above
    /// the ellipsoid, for whoever is `near_m` metres high: the deck of a
    /// bridge if they are on it, or else the terrain. `None` while the
    /// finest tile of terrain there has not arrived.
    pub fn surface_m(&self, latitude_rad: f64, longitude_rad: f64, near_m: f64) -> Option<f64> {
        let terrain_m = self.height_m(latitude_rad, longitude_rad)?;
        let below_m = near_m + STEP_ONTO_DECK_M;
        let at = GeoPoint::new(longitude_rad.to_degrees(), latitude_rad.to_degrees());
        // A deck may reach over the edge of the tile its road is in.
        let aside = WIDEST_HALF_DECK_M / EARTH_RADIUS_M;
        let mut looked: Vec<TileId> = Vec::with_capacity(4);
        let mut highest_m = terrain_m;
        for (north, east) in [(-1.0, -1.0), (-1.0, 1.0), (1.0, -1.0), (1.0, 1.0)] {
            let latitude = latitude_rad + north * aside;
            let longitude = longitude_rad + east * aside / latitude_rad.cos().max(0.01);
            let Ok(tile) = self.built.at(latitude, longitude) else {
                continue;
            };
            if !looked.contains(&tile.id) {
                looked.push(tile.id);
                if let Some(deck_m) = deck_height_m(tile, at, below_m) {
                    highest_m = highest_m.max(deck_m);
                }
            }
        }
        Some(highest_m)
    }

    /// True when everything solid around a place has arrived: the terrain,
    /// and the buildings if the world has any there.
    pub fn is_ready_at(&self, latitude_rad: f64, longitude_rad: f64) -> bool {
        self.terrain.at(latitude_rad, longitude_rad).is_ok()
            && !matches!(self.built.at(latitude_rad, longitude_rad), Err(true))
    }

    /// The tiles of buildings and roads that have arrived, in the order
    /// of their addresses.
    pub fn built_tiles(&self) -> impl Iterator<Item = &BuiltTile> {
        self.built.tiles.values().filter_map(|held| match &held.0 {
            Slot::Ready { tile, .. } => Some(tile),
            _ => None,
        })
    }

    /// True when the world has no terrain to stand on at all.
    pub fn has_no_terrain(&self) -> bool {
        self.terrain.absent
    }

    /// How many static bodies the ground has given the physics adapter.
    pub fn body_count(&self) -> usize {
        self.terrain.body_count() + self.built.body_count()
    }
}
