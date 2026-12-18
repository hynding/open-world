//! Streaming terrain tiles from the geodata port to the renderer.

use crate::ClientPorts;
use crate::earth::tiles::{Built, LayerStats, Need, ProblemLog, TileContent, TileInbox, TileLayer};
use ow_geo::TileId;
use ow_math::Transform;
use ow_port_render::{
    InstanceDesc, InstanceHandle, MaterialDesc, MaterialHandle, MeshData, MeshHandle, RenderError,
    RenderPort, TextureHandle,
};
use ow_port_telemetry::Severity;
use ow_terrain::{TerrainTile, build_mesh, skirt_height_m};
use ow_world::{QualitySettings, View};

/// The largest side, in pixels, of a tile picture that will be accepted.
const MAX_PICTURE_SIZE_PX: u32 = 2_048;
/// The colour of ground whose picture is missing or unreadable.
const BARE_GROUND_COLOR: [f32; 4] = [0.42, 0.46, 0.38, 1.0];
/// Ground is rough: it has no mirror-like shine.
const GROUND_ROUGHNESS: f32 = 1.0;
/// Open water is smooth enough to shine under the sun.
const WATER_ROUGHNESS: f32 = 0.35;
/// A tile is open water when all of it lies within this many metres of sea
/// level.
const WATER_FLATNESS_M: f32 = 0.3;
/// Heights are drawn at true scale.
const TRUE_SCALE: f64 = 1.0;
/// Bytes per mesh vertex: a position, a normal and a picture coordinate.
const BYTES_PER_VERTEX: u64 = 32;

/// One tile held by the renderer.
pub(crate) struct DrawnTile {
    mesh: MeshHandle,
    texture: Option<TextureHandle>,
    material: MaterialHandle,
    instance: InstanceHandle,
    /// The heights, kept for ground queries.
    tile: TerrainTile,
}

/// Counts describing what the terrain layer holds.
pub type TerrainStats = LayerStats;

/// How terrain tiles are built.
pub(crate) struct TerrainContent;

impl TileContent for TerrainContent {
    type Drawn = DrawnTile;

    fn build(
        &mut self,
        ports: &mut ClientPorts,
        id: TileId,
        bytes: &[u8],
        problems: &mut ProblemLog,
    ) -> Result<Built<DrawnTile>, String> {
        let tile = TerrainTile::decode(bytes).map_err(|error| error.to_string())?;
        if tile.id() != id {
            return Err("the tile's own address does not match its file".to_owned());
        }
        let mesh = build_mesh(&tile, skirt_height_m(id.level, tile.samples()), TRUE_SCALE);
        let mut size = mesh.positions.len() as u64 * BYTES_PER_VERTEX
            + mesh.indices.len() as u64 * 4
            + bytes.len() as u64;
        let (low, high) = tile.height_range_m();
        let is_water = low.abs() <= WATER_FLATNESS_M && high.abs() <= WATER_FLATNESS_M;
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
                    problems.log(ports.telemetry.as_mut(), Severity::Warning, &message);
                    None
                }
            }
        };
        let render = ports.render.as_mut();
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
            roughness: if is_water {
                WATER_ROUGHNESS
            } else {
                GROUND_ROUGHNESS
            },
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
        Ok(Built {
            drawn: DrawnTile {
                mesh: mesh_handle,
                texture,
                material,
                instance,
                tile,
            },
            bytes: size,
            low_m: f64::from(low),
            high_m: f64::from(high),
        })
    }

    fn set_visible(&mut self, render: &mut dyn RenderPort, drawn: &DrawnTile, visible: bool) {
        let _ = render.set_instance_visible(drawn.instance, visible);
    }

    fn release(&mut self, render: &mut dyn RenderPort, drawn: &DrawnTile) {
        // Each handle was created by this layer and is released once, so a
        // failure here could only mean the renderer already dropped it.
        let _ = render.despawn_instance(drawn.instance);
        let _ = render.destroy_material(drawn.material);
        if let Some(texture) = drawn.texture {
            let _ = render.destroy_texture(texture);
        }
        let _ = render.destroy_mesh(drawn.mesh);
    }
}

/// Streams one terrain layer: asks the geodata port for the tiles the view
/// needs, builds them a few per frame, and frees them when memory runs short.
pub struct TerrainLayer {
    tiles: TileLayer<TerrainContent>,
}

impl TerrainLayer {
    /// A layer that has asked for nothing yet. `layer` and `state` name the
    /// tileset, such as `terrain` and `base`. A tileset with no terrain for
    /// `state` is drawn with its `base` terrain.
    pub fn new(layer: &str, state: &str, settings: QualitySettings) -> Self {
        Self {
            tiles: TileLayer::new(
                layer,
                state,
                Some(crate::earth::BASE_STATE),
                Need::Required,
                settings,
                TerrainContent,
            ),
        }
    }

    /// Changes the quality settings, for example when the player picks
    /// another tier.
    pub fn set_settings(&mut self, settings: QualitySettings) {
        self.tiles.set_settings(settings);
    }

    /// What the layer holds, as of the last update.
    pub fn stats(&self) -> TerrainStats {
        self.tiles.stats()
    }

    /// The credit that must be shown for the data, once the index has
    /// arrived.
    pub fn attribution(&self) -> Option<&str> {
        self.tiles.index().map(|index| index.attribution.as_str())
    }

    /// True once the index has arrived and nothing is being fetched or
    /// built: what is drawn is the best the tileset has for the view.
    pub fn is_settled(&self) -> bool {
        !self.tiles.has_failed() && self.tiles.is_settled()
    }

    /// True when the tileset's index could not be read, so nothing will
    /// ever be drawn.
    pub fn has_failed(&self) -> bool {
        self.tiles.has_failed()
    }

    /// The height of the ground above the ellipsoid at a place, in metres,
    /// from the finest tile loaded there. `None` where nothing is loaded.
    pub fn ground_height_m(&self, latitude_rad: f64, longitude_rad: f64) -> Option<f64> {
        let finest = self.tiles.finest_level_held()?;
        (0..=finest).rev().find_map(|level| {
            let id = TileId::containing(level, latitude_rad, longitude_rad);
            let drawn = self.tiles.get(id)?;
            let bounds = id.bounds();
            let u = (longitude_rad - bounds.west_rad) / bounds.width_rad();
            let v = (latitude_rad - bounds.south_rad) / bounds.height_rad();
            Some(drawn.tile.sample_height_m(u, v))
        })
    }

    /// Runs one frame of streaming for `view`, taking this layer's answers
    /// from `inbox`. `error_scale` multiplies the allowed screen error; pass
    /// the governor's scale, or 1 for the tier's own detail.
    pub fn update(
        &mut self,
        ports: &mut ClientPorts,
        inbox: &mut TileInbox,
        view: &View,
        error_scale: f64,
    ) {
        self.tiles.update(ports, inbox, view, error_scale);
    }
}
