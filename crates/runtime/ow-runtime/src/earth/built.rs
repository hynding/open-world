//! Streaming the built layer: buildings, roads, trees and place names.

use crate::ClientPorts;
use crate::earth::guide::ShopSign;
use crate::earth::tiles::{Built, LayerStats, Need, ProblemLog, TileContent, TileInbox, TileLayer};
use ow_built::{
    BuiltMesh, BuiltTile, DOOR_HEIGHT_M, Label, Road, buildings_mesh, door_of, roads_mesh,
    trees_mesh,
};
use ow_economy::{ShopKind, shop_name};
use ow_geo::{Geodetic, TileId};
use ow_math::Transform;
use ow_port_render::{
    InstanceDesc, InstanceHandle, MaterialDesc, MaterialHandle, MeshData, MeshHandle, RenderError,
    RenderPort,
};
use ow_world::{QualitySettings, View};

/// The name of the layer that holds buildings, roads, trees and names.
pub const BUILT_LAYER: &str = "built";
/// Walls and roofs are matt.
const BUILDING_ROUGHNESS: f32 = 0.9;
/// Road surfaces are a little smoother than walls.
const ROAD_ROUGHNESS: f32 = 0.85;
/// Leaves are matt.
const TREE_ROUGHNESS: f32 = 1.0;
/// Roads are treated as this fraction of their distance nearer than they
/// are, so that they stay on top of ground drawn with less detail than the
/// heights they were laid on.
const ROAD_DEPTH_BIAS_FRACTION: f32 = 0.003;
/// Bytes per mesh vertex: a position, a normal and a colour.
const BYTES_PER_VERTEX: u64 = 40;
/// The share of the tier's tile memory the built layer may use; the terrain
/// has its own full share.
const MEMORY_SHARE: f64 = 0.5;
/// How far above the top of its doorway a shop's name is shown, in metres.
const SIGN_ABOVE_DOOR_M: f64 = 0.6;

/// The three kinds of surface in a built tile, each with its own material.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Part {
    Buildings,
    Roads,
    Trees,
}

/// One built tile held by the renderer.
pub(crate) struct DrawnBuilt {
    parts: Vec<(MeshHandle, InstanceHandle)>,
    labels: Vec<Label>,
    /// The tile's roads, kept for the map; emptied for tiles coarser than
    /// the finest, which repeat the same roads with less detail.
    roads: Vec<Road>,
    /// The names of the tile's shops, over their doors.
    signs: Vec<ShopSign>,
}

/// How built tiles are built. The three materials are shared by every tile
/// and made on first use.
#[derive(Default)]
pub(crate) struct BuiltContent {
    buildings: Option<MaterialHandle>,
    roads: Option<MaterialHandle>,
    trees: Option<MaterialHandle>,
}

impl BuiltContent {
    fn material(
        &mut self,
        render: &mut dyn RenderPort,
        part: Part,
    ) -> Result<MaterialHandle, RenderError> {
        let (slot, desc) = match part {
            Part::Buildings => (
                &mut self.buildings,
                MaterialDesc {
                    roughness: BUILDING_ROUGHNESS,
                    ..MaterialDesc::default()
                },
            ),
            Part::Roads => (
                &mut self.roads,
                MaterialDesc {
                    roughness: ROAD_ROUGHNESS,
                    depth_bias_fraction: ROAD_DEPTH_BIAS_FRACTION,
                    ..MaterialDesc::default()
                },
            ),
            Part::Trees => (
                &mut self.trees,
                MaterialDesc {
                    roughness: TREE_ROUGHNESS,
                    ..MaterialDesc::default()
                },
            ),
        };
        if let Some(handle) = *slot {
            return Ok(handle);
        }
        let handle = render.create_material(desc)?;
        *slot = Some(handle);
        Ok(handle)
    }

    fn add_part(
        &mut self,
        render: &mut dyn RenderPort,
        part: Part,
        mesh: BuiltMesh,
        drawn: &mut DrawnBuilt,
    ) -> Result<u64, RenderError> {
        if mesh.is_empty() {
            return Ok(0);
        }
        let bytes = mesh.positions.len() as u64 * BYTES_PER_VERTEX + mesh.indices.len() as u64 * 4;
        let material = self.material(render, part)?;
        let handle = render.create_mesh(MeshData {
            positions: mesh.positions,
            normals: mesh.normals,
            uvs: Vec::new(),
            colors: mesh.colors,
            indices: mesh.indices,
        })?;
        let instance = match render.spawn_instance(InstanceDesc {
            mesh: handle,
            material,
            transform: Transform::from_translation(mesh.center),
            casts_shadows: part == Part::Buildings,
            visible: false,
        }) {
            Ok(instance) => instance,
            Err(error) => {
                let _ = render.destroy_mesh(handle);
                return Err(error);
            }
        };
        drawn.parts.push((handle, instance));
        Ok(bytes)
    }
}

impl TileContent for BuiltContent {
    type Drawn = DrawnBuilt;

    fn build(
        &mut self,
        ports: &mut ClientPorts,
        id: TileId,
        bytes: &[u8],
        _problems: &mut ProblemLog,
    ) -> Result<Built<DrawnBuilt>, String> {
        let tile = BuiltTile::decode(bytes).map_err(|error| error.to_string())?;
        if tile.id != id {
            return Err("the tile's own address does not match its file".to_owned());
        }
        let render = ports.render.as_mut();
        let mut drawn = DrawnBuilt {
            parts: Vec::new(),
            labels: Vec::new(),
            roads: Vec::new(),
            signs: Vec::new(),
        };
        let mut size = bytes.len() as u64;
        let parts = [
            (Part::Buildings, buildings_mesh(&tile)),
            (Part::Roads, roads_mesh(&tile)),
            (Part::Trees, trees_mesh(&tile)),
        ];
        for (part, mesh) in parts {
            match self.add_part(render, part, mesh, &mut drawn) {
                Ok(bytes) => size += bytes,
                Err(error) => {
                    self.release(render, &drawn);
                    return Err(error.to_string());
                }
            }
        }
        let (low, high) = tile.height_range_m().unwrap_or((0.0, 0.0));
        // A shop is called what the server calls it: the name comes from
        // the same kind and the same number.
        drawn.signs = tile
            .places
            .iter()
            .filter_map(|place| {
                let kind = ShopKind::from_index(place.kind)?;
                let door = door_of(&tile, place)?;
                Some(ShopSign {
                    name: shop_name(kind, u64::from(place.seed)),
                    at: Geodetic::from_degrees(
                        door.point.latitude_deg,
                        door.point.longitude_deg,
                        f64::from(door.floor_m) + DOOR_HEIGHT_M + SIGN_ABOVE_DOOR_M,
                    ),
                })
            })
            .collect();
        drawn.labels = tile.labels;
        drawn.roads = tile.roads;
        Ok(Built {
            drawn,
            bytes: size,
            low_m: f64::from(low),
            high_m: f64::from(high),
        })
    }

    fn set_visible(&mut self, render: &mut dyn RenderPort, drawn: &DrawnBuilt, visible: bool) {
        for (_, instance) in &drawn.parts {
            let _ = render.set_instance_visible(*instance, visible);
        }
    }

    fn release(&mut self, render: &mut dyn RenderPort, drawn: &DrawnBuilt) {
        // Each handle was created by this layer and is released once, so a
        // failure here could only mean the renderer already dropped it.
        for (mesh, instance) in &drawn.parts {
            let _ = render.despawn_instance(*instance);
            let _ = render.destroy_mesh(*mesh);
        }
    }
}

/// Streams the built layer of a tileset: buildings, roads and trees as
/// meshes, and place names for the interface.
///
/// The layer is optional. A tileset without one is drawn as bare terrain.
pub struct BuiltLayer {
    tiles: TileLayer<BuiltContent>,
}

impl BuiltLayer {
    /// A layer that has asked for nothing yet. A tileset with no built
    /// layer for `state` is drawn with its `base` one.
    pub fn new(state: &str, settings: QualitySettings) -> Self {
        Self {
            tiles: TileLayer::new(
                BUILT_LAYER,
                state,
                Some(crate::earth::BASE_STATE),
                Need::Optional,
                Self::share(settings),
                BuiltContent::default(),
            ),
        }
    }

    fn share(settings: QualitySettings) -> QualitySettings {
        QualitySettings {
            tile_memory_bytes: (settings.tile_memory_bytes as f64 * MEMORY_SHARE) as u64,
            ..settings
        }
    }

    /// Changes the quality settings.
    pub fn set_settings(&mut self, settings: QualitySettings) {
        self.tiles.set_settings(Self::share(settings));
    }

    /// What the layer holds, as of the last update.
    pub fn stats(&self) -> LayerStats {
        self.tiles.stats()
    }

    /// The state being drawn: the one asked for, or `base` when the tileset
    /// has no built layer for it.
    pub fn state(&self) -> &str {
        self.tiles.state()
    }

    /// The credit that must be shown for the data, once the index has
    /// arrived.
    pub fn attribution(&self) -> Option<&str> {
        self.tiles.index().map(|index| index.attribution.as_str())
    }

    /// True when the tileset has no built layer.
    pub fn is_absent(&self) -> bool {
        self.tiles.has_failed()
    }

    /// True once nothing more will change for the current view.
    pub fn is_settled(&self) -> bool {
        self.tiles.is_settled()
    }

    /// The place names of the tiles being drawn.
    pub fn labels(&self) -> impl Iterator<Item = &Label> {
        self.tiles
            .held()
            .filter(|(_, _, shown)| *shown)
            .flat_map(|(_, drawn, _)| drawn.labels.iter())
    }

    /// The names of the shops in the tiles being drawn, over their doors.
    pub fn signs(&self) -> impl Iterator<Item = &ShopSign> {
        self.tiles
            .held()
            .filter(|(_, _, shown)| *shown)
            .flat_map(|(_, drawn, _)| drawn.signs.iter())
    }

    /// The roads of the tiles being drawn, for a map.
    pub fn roads(&self) -> impl Iterator<Item = &Road> {
        self.tiles
            .held()
            .filter(|(_, _, shown)| *shown)
            .flat_map(|(_, drawn, _)| drawn.roads.iter())
    }

    /// Runs one frame of streaming for `view`, taking this layer's answers
    /// from `inbox`.
    pub fn update(
        &mut self,
        ports: &mut ClientPorts,
        inbox: &mut TileInbox,
        view: &View,
        error_scale: f64,
    ) {
        // The three shared materials live as long as the layer; the
        // renderer frees them with everything else when it shuts down.
        self.tiles.update(ports, inbox, view, error_scale);
    }
}
