//! Streaming terrain tiles from the geodata port to the renderer.

use crate::ClientPorts;
use ow_geo::TileId;
use ow_math::Transform;
use ow_port_geodata::{GeodataError, TileAddress, TileRequestId};
use ow_port_render::{
    InstanceDesc, InstanceHandle, MaterialDesc, MaterialHandle, MeshData, MeshHandle, RenderError,
    RenderPort, TextureHandle,
};
use ow_port_telemetry::Severity;
use ow_terrain::{TerrainTile, build_mesh, skirt_height_m};
use ow_world::{QualitySettings, TileStreamer, TilesetIndex, View};
use std::collections::{BTreeMap, BTreeSet, HashMap, VecDeque};

/// The largest side, in pixels, of a tile picture that will be accepted.
const MAX_PICTURE_SIZE_PX: u32 = 2_048;
/// The colour of ground whose picture is missing or unreadable.
const BARE_GROUND_COLOR: [f32; 4] = [0.42, 0.46, 0.38, 1.0];
/// Ground is rough: it has no mirror-like shine.
const GROUND_ROUGHNESS: f32 = 1.0;
/// Heights are drawn at true scale.
const TRUE_SCALE: f64 = 1.0;
/// Bytes per mesh vertex: a position, a normal and a picture coordinate.
const BYTES_PER_VERTEX: u64 = 32;
/// The most problems of one kind written to the log, so a broken tileset
/// cannot flood it.
const MAX_LOGGED_PROBLEMS: u32 = 8;

/// One tile held by the renderer.
struct DrawnTile {
    mesh: MeshHandle,
    texture: Option<TextureHandle>,
    material: MaterialHandle,
    instance: InstanceHandle,
    /// The heights, kept for ground queries.
    tile: TerrainTile,
    shown: bool,
}

/// Counts describing what the terrain layer holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct TerrainStats {
    /// Tiles drawn this frame.
    pub shown: usize,
    /// Tiles held by the renderer, shown or not.
    pub loaded: usize,
    /// Tiles asked for and not yet built.
    pub waiting: usize,
    /// The finest quadtree level drawn this frame.
    pub finest_level_shown: u8,
    /// Bytes of meshes, pictures and heights held.
    pub bytes: u64,
}

/// Streams one terrain layer: asks the geodata port for the tiles the view
/// needs, builds them a few per frame, and frees them when memory runs short.
pub struct TerrainLayer {
    layer: String,
    state: String,
    settings: QualitySettings,
    index_request: Option<TileRequestId>,
    index_failed: bool,
    streamer: Option<TileStreamer>,
    in_flight: HashMap<TileRequestId, TileId>,
    request_of: HashMap<TileId, TileRequestId>,
    arrived: VecDeque<(TileId, Vec<u8>)>,
    drawn: BTreeMap<TileId, DrawnTile>,
    stats: TerrainStats,
    logged_problems: u32,
}

impl TerrainLayer {
    /// A layer that has asked for nothing yet. `layer` and `state` name the
    /// tileset, such as `terrain` and `base`.
    pub fn new(layer: &str, state: &str, settings: QualitySettings) -> Self {
        Self {
            layer: layer.to_owned(),
            state: state.to_owned(),
            settings,
            index_request: None,
            index_failed: false,
            streamer: None,
            in_flight: HashMap::new(),
            request_of: HashMap::new(),
            arrived: VecDeque::new(),
            drawn: BTreeMap::new(),
            stats: TerrainStats::default(),
            logged_problems: 0,
        }
    }

    /// Changes the quality settings, for example when the player picks
    /// another tier.
    pub fn set_settings(&mut self, settings: QualitySettings) {
        self.settings = settings;
        if let Some(streamer) = &mut self.streamer {
            streamer.set_settings(settings);
        }
    }

    /// What the layer holds, as of the last update.
    pub fn stats(&self) -> TerrainStats {
        self.stats
    }

    /// The credit that must be shown for the data, once the index has
    /// arrived.
    pub fn attribution(&self) -> Option<&str> {
        self.streamer
            .as_ref()
            .map(|streamer| streamer.index().attribution.as_str())
    }

    /// True once the index has arrived and nothing is being fetched or
    /// built: what is drawn is the best the tileset has for the view.
    pub fn is_settled(&self) -> bool {
        self.streamer.is_some() && self.stats.waiting == 0
    }

    /// True when the tileset's index could not be read, so nothing will
    /// ever be drawn.
    pub fn has_failed(&self) -> bool {
        self.index_failed
    }

    /// The height of the ground above the ellipsoid at a place, in metres,
    /// from the finest tile loaded there. `None` where nothing is loaded.
    pub fn ground_height_m(&self, latitude_rad: f64, longitude_rad: f64) -> Option<f64> {
        let finest = self.drawn.keys().map(|id| id.level).max()?;
        (0..=finest).rev().find_map(|level| {
            let id = TileId::containing(level, latitude_rad, longitude_rad);
            let drawn = self.drawn.get(&id)?;
            let bounds = id.bounds();
            let u = (longitude_rad - bounds.west_rad) / bounds.width_rad();
            let v = (latitude_rad - bounds.south_rad) / bounds.height_rad();
            Some(drawn.tile.sample_height_m(u, v))
        })
    }

    fn log(&mut self, ports: &mut ClientPorts, severity: Severity, message: &str) {
        if self.logged_problems < MAX_LOGGED_PROBLEMS {
            self.logged_problems += 1;
            ports.telemetry.log(severity, "terrain", message);
        }
    }

    fn address(&self, id: TileId) -> TileAddress {
        TileAddress {
            layer: self.layer.clone(),
            state: self.state.clone(),
            level: id.level,
            x: id.x,
            y: id.y,
        }
    }

    /// Asks for the index, then waits for it.
    fn load_index(&mut self, ports: &mut ClientPorts) {
        if self.index_failed {
            return;
        }
        let Some(request) = self.index_request else {
            self.index_request = Some(ports.geodata.request_index(&self.layer, &self.state));
            return;
        };
        for response in ports.geodata.poll_indexes() {
            if response.id != request {
                continue;
            }
            let parsed = response
                .result
                .map_err(|error| error.to_string())
                .and_then(|bytes| String::from_utf8(bytes).map_err(|error| error.to_string()))
                .and_then(|text| TilesetIndex::parse(&text).map_err(|error| error.to_string()));
            match parsed {
                Ok(index) => self.streamer = Some(TileStreamer::new(index, self.settings)),
                Err(why) => {
                    self.index_failed = true;
                    let message = format!(
                        "no terrain will be drawn: the index of {}/{} could not be read: {why}",
                        self.layer, self.state
                    );
                    self.log(ports, Severity::Error, &message);
                }
            }
        }
    }

    /// Collects finished tile requests.
    fn receive(&mut self, ports: &mut ClientPorts) {
        for response in ports.geodata.poll() {
            let Some(id) = self.in_flight.remove(&response.id) else {
                continue;
            };
            self.request_of.remove(&id);
            match response.result {
                Ok(bytes) => self.arrived.push_back((id, bytes)),
                Err(GeodataError::Cancelled) => {}
                Err(error) => {
                    if let Some(streamer) = &mut self.streamer {
                        streamer.tile_failed(id);
                    }
                    let message =
                        format!("tile {}/{}/{} not loaded: {error}", id.level, id.x, id.y);
                    self.log(ports, Severity::Warning, &message);
                }
            }
        }
    }

    /// Turns one arrived tile into a mesh, a picture and a hidden instance.
    fn build(
        &mut self,
        ports: &mut ClientPorts,
        id: TileId,
        bytes: &[u8],
    ) -> Result<(DrawnTile, u64), String> {
        let tile = TerrainTile::decode(bytes).map_err(|error| error.to_string())?;
        if tile.id() != id {
            return Err("the tile's own address does not match its file".to_owned());
        }
        let mesh = build_mesh(&tile, skirt_height_m(id.level, tile.samples()), TRUE_SCALE);
        let mut size = mesh.positions.len() as u64 * BYTES_PER_VERTEX
            + mesh.indices.len() as u64 * 4
            + bytes.len() as u64;
        let render = ports.render.as_mut();
        let failed = |error: RenderError| error.to_string();
        let picture = if tile.imagery().is_empty() {
            None
        } else {
            match ports
                .codec
                .decode_image(tile.imagery(), MAX_PICTURE_SIZE_PX)
            {
                Ok(picture) => Some(picture),
                Err(error) => {
                    let message = format!(
                        "picture of tile {}/{}/{} unreadable: {error}",
                        id.level, id.x, id.y
                    );
                    if self.logged_problems < MAX_LOGGED_PROBLEMS {
                        self.logged_problems += 1;
                        ports.telemetry.log(Severity::Warning, "terrain", &message);
                    }
                    None
                }
            }
        };
        let mesh_handle = render
            .create_mesh(MeshData {
                positions: mesh.positions,
                normals: mesh.normals,
                uvs: mesh.uvs,
                colors: Vec::new(),
                indices: mesh.indices,
            })
            .map_err(failed)?;
        let texture = match picture {
            Some(picture) => {
                size += picture.pixels.len() as u64;
                match render.create_texture(picture) {
                    Ok(handle) => Some(handle),
                    Err(error) => {
                        let _ = render.destroy_mesh(mesh_handle);
                        return Err(failed(error));
                    }
                }
            }
            None => None,
        };
        let release = |render: &mut dyn RenderPort| {
            if let Some(texture) = texture {
                let _ = render.destroy_texture(texture);
            }
            let _ = render.destroy_mesh(mesh_handle);
        };
        let material = match render.create_material(MaterialDesc {
            base_color: if texture.is_some() {
                [1.0, 1.0, 1.0, 1.0]
            } else {
                BARE_GROUND_COLOR
            },
            base_color_texture: texture,
            roughness: GROUND_ROUGHNESS,
            ..MaterialDesc::default()
        }) {
            Ok(handle) => handle,
            Err(error) => {
                release(render);
                return Err(failed(error));
            }
        };
        let instance = match render.spawn_instance(InstanceDesc {
            mesh: mesh_handle,
            material,
            transform: Transform::from_translation(mesh.center),
            casts_shadows: false,
            visible: false,
        }) {
            Ok(handle) => handle,
            Err(error) => {
                let _ = render.destroy_material(material);
                release(render);
                return Err(failed(error));
            }
        };
        Ok((
            DrawnTile {
                mesh: mesh_handle,
                texture,
                material,
                instance,
                tile,
                shown: false,
            },
            size,
        ))
    }

    /// Builds as many arrived tiles as the settings allow in one frame.
    fn build_arrived(&mut self, ports: &mut ClientPorts) {
        for _ in 0..self.settings.max_tile_builds_per_frame.max(1) {
            let Some((id, bytes)) = self.arrived.pop_front() else {
                break;
            };
            match self.build(ports, id, &bytes) {
                Ok((drawn, size)) => {
                    let (low, high) = drawn.tile.height_range_m();
                    if let Some(old) = self.drawn.insert(id, drawn) {
                        Self::release(ports.render.as_mut(), &old);
                    }
                    if let Some(streamer) = &mut self.streamer {
                        streamer.tile_ready(id, size, f64::from(low), f64::from(high));
                    }
                }
                Err(why) => {
                    if let Some(streamer) = &mut self.streamer {
                        streamer.tile_failed(id);
                    }
                    let message = format!("tile {}/{}/{} not drawn: {why}", id.level, id.x, id.y);
                    self.log(ports, Severity::Warning, &message);
                }
            }
        }
    }

    fn release(render: &mut dyn RenderPort, drawn: &DrawnTile) {
        // Each handle was created by this layer and is released once, so a
        // failure here could only mean the renderer already dropped it.
        let _ = render.despawn_instance(drawn.instance);
        let _ = render.destroy_material(drawn.material);
        if let Some(texture) = drawn.texture {
            let _ = render.destroy_texture(texture);
        }
        let _ = render.destroy_mesh(drawn.mesh);
    }

    /// Runs one frame of streaming for `view`. `error_scale` multiplies the
    /// allowed screen error; pass the governor's scale, or 1 for the tier's
    /// own detail.
    pub fn update(&mut self, ports: &mut ClientPorts, view: &View, error_scale: f64) {
        if self.streamer.is_none() {
            self.load_index(ports);
        }
        self.receive(ports);
        self.build_arrived(ports);
        let Some(streamer) = &mut self.streamer else {
            return;
        };
        let update = streamer.update(view, error_scale);
        let ready_bytes = streamer.stats().ready_bytes;

        for id in &update.cancellations {
            if let Some(request) = self.request_of.remove(id) {
                self.in_flight.remove(&request);
                ports.geodata.cancel(request);
            }
            self.arrived.retain(|(arrived, _)| arrived != id);
        }
        for (id, priority) in &update.requests {
            let request = ports.geodata.request(self.address(*id), *priority);
            self.in_flight.insert(request, *id);
            self.request_of.insert(*id, request);
        }
        for id in &update.evictions {
            if let Some(drawn) = self.drawn.remove(id) {
                Self::release(ports.render.as_mut(), &drawn);
            }
        }
        let visible: BTreeSet<TileId> = update.visible.iter().copied().collect();
        for (id, drawn) in &mut self.drawn {
            let show = visible.contains(id);
            if drawn.shown != show {
                drawn.shown = show;
                let _ = ports.render.set_instance_visible(drawn.instance, show);
            }
        }
        self.stats = TerrainStats {
            shown: self.drawn.values().filter(|drawn| drawn.shown).count(),
            loaded: self.drawn.len(),
            waiting: self.in_flight.len() + self.arrived.len(),
            finest_level_shown: self
                .drawn
                .iter()
                .filter(|(_, drawn)| drawn.shown)
                .map(|(id, _)| id.level)
                .max()
                .unwrap_or(0),
            bytes: ready_bytes,
        };
    }
}
