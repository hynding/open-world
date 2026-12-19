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
use ow_terrain::{TerrainTile, build_mesh, build_water_mesh, skirt_height_m};
use ow_world::{QualitySettings, View};

/// The largest side, in pixels, of a tile picture that will be accepted.
const MAX_PICTURE_SIZE_PX: u32 = 2_048;
/// The colour of ground whose picture is missing or unreadable.
const BARE_GROUND_COLOR: [f32; 4] = [0.42, 0.46, 0.38, 1.0];
/// Ground is rough: it has no mirror-like shine.
const GROUND_ROUGHNESS: f32 = 1.0;
/// Heights are drawn at true scale.
const TRUE_SCALE: f64 = 1.0;
/// The level of the sea's surface, in metres above the ellipsoid.
const SEA_LEVEL_M: f64 = 0.0;
/// Water is drawn over ground lower than this far above the sea's level,
/// in metres, so it reaches a little way under the shore.
const WATER_REACH_M: f64 = 0.3;
/// The colour of the water's surface: a deep blue-green that lets the
/// ground beneath show through near the shore.
const WATER_COLOR: [f32; 4] = [0.03, 0.17, 0.24, 0.78];
/// Water is smooth enough to glint in the sun.
const WATER_ROUGHNESS: f32 = 0.12;
/// Bytes per mesh vertex: a position, a normal and a picture coordinate.
const BYTES_PER_VERTEX: u64 = 32;

/// One tile held by the renderer.
pub(crate) struct DrawnTile {
    mesh: MeshHandle,
    texture: Option<TextureHandle>,
    material: MaterialHandle,
    instance: InstanceHandle,
    /// The water surface over the tile's sea, when it has any.
    water: Option<(MeshHandle, InstanceHandle)>,
    /// The heights, kept for ground queries.
    tile: TerrainTile,
}

/// Counts describing what the terrain layer holds.
pub type TerrainStats = LayerStats;

/// How terrain tiles are built.
#[derive(Default)]
pub(crate) struct TerrainContent {
    /// The one material every tile's water shares, made when first needed.
    water_material: Option<MaterialHandle>,
}

impl TerrainContent {
    /// Adds the water surface over a tile's sea. A tile with no ground
    /// below the sea's level has none, and a renderer that refuses it
    /// leaves the tile without, which is not worth losing the ground for.
    fn water(
        &mut self,
        render: &mut dyn RenderPort,
        tile: &TerrainTile,
    ) -> Option<(MeshHandle, InstanceHandle, u64)> {
        // Only ground truly under the sea counts; a shore at the sea's own
        // level is not water.
        if f64::from(tile.height_range_m().0) >= SEA_LEVEL_M - WATER_REACH_M {
            return None;
        }
        let water = build_water_mesh(tile, SEA_LEVEL_M, WATER_REACH_M)?;
        let material = match self.water_material {
            Some(material) => material,
            None => {
                let material = render
                    .create_material(MaterialDesc {
                        base_color: WATER_COLOR,
                        roughness: WATER_ROUGHNESS,
                        alpha_blend: true,
                        double_sided: true,
                        ..MaterialDesc::default()
                    })
                    .ok()?;
                self.water_material = Some(material);
                material
            }
        };
        let bytes =
            water.positions.len() as u64 * BYTES_PER_VERTEX + water.indices.len() as u64 * 4;
        let mesh = render
            .create_mesh(MeshData {
                positions: water.positions,
                normals: water.normals,
                uvs: water.uvs,
                colors: Vec::new(),
                indices: water.indices,
            })
            .ok()?;
        match render.spawn_instance(InstanceDesc {
            mesh,
            material,
            transform: Transform::from_translation(water.center),
            casts_shadows: false,
            visible: false,
        }) {
            Ok(instance) => Some((mesh, instance, bytes)),
            Err(_) => {
                let _ = render.destroy_mesh(mesh);
                None
            }
        }
    }
}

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
        let water = self.water(render, &tile).map(|(mesh, instance, bytes)| {
            size += bytes;
            (mesh, instance)
        });
        Ok(Built {
            drawn: DrawnTile {
                mesh: mesh_handle,
                texture,
                material,
                instance,
                water,
                tile,
            },
            bytes: size,
            low_m: f64::from(low),
            high_m: f64::from(high),
        })
    }

    fn set_visible(&mut self, render: &mut dyn RenderPort, drawn: &DrawnTile, visible: bool) {
        let _ = render.set_instance_visible(drawn.instance, visible);
        if let Some((_, water)) = drawn.water {
            let _ = render.set_instance_visible(water, visible);
        }
    }

    fn release(&mut self, render: &mut dyn RenderPort, drawn: &DrawnTile) {
        // Each handle was created by this layer and is released once, so a
        // failure here could only mean the renderer already dropped it.
        let _ = render.despawn_instance(drawn.instance);
        if let Some((mesh, instance)) = drawn.water {
            let _ = render.despawn_instance(instance);
            let _ = render.destroy_mesh(mesh);
        }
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
                TerrainContent::default(),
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
