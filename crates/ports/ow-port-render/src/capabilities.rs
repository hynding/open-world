//! What a renderer can do, and what it currently holds.

use crate::BlockFormat;

/// The features and limits a renderer reports at start-up.
#[derive(Debug, Clone, PartialEq)]
pub struct RenderCapabilities {
    /// A name for logs, such as the adapter and graphics back end in use.
    pub adapter_name: String,
    /// False for a renderer that draws nothing, such as the null adapter.
    pub draws_pixels: bool,
    /// Hardware ray tracing is available.
    pub ray_tracing: bool,
    /// Mesh shaders are available.
    pub mesh_shaders: bool,
    /// Compute shaders are available.
    pub compute_shaders: bool,
    /// A directional light can shine through a picture ([`crate::LightMask`]).
    pub light_masks: bool,
    /// How pictures can be handed over in blocks, which take an eighth of the memory. None
    /// when they cannot.
    pub block_pictures: Option<BlockFormat>,
    /// Meshes can bend with bones ([`crate::MeshBones`]).
    pub bones: bool,
    /// The largest texture side, in pixels.
    pub max_texture_size: u32,
    /// Graphics memory the renderer may use, in bytes, when it can tell.
    pub graphics_memory_bytes: Option<u64>,
    /// The graphics processor is integrated or software, not a discrete card.
    pub low_power_device: bool,
}

impl RenderCapabilities {
    /// The capabilities of a renderer that draws nothing.
    pub fn headless(adapter_name: &str) -> Self {
        Self {
            adapter_name: adapter_name.to_owned(),
            draws_pixels: false,
            ray_tracing: false,
            mesh_shaders: false,
            compute_shaders: false,
            light_masks: false,
            block_pictures: Some(BlockFormat::Bc1),
            bones: false,
            max_texture_size: 0,
            graphics_memory_bytes: None,
            low_power_device: true,
        }
    }
}

/// Counts of what the renderer currently holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct RenderStats {
    /// Live meshes.
    pub meshes: usize,
    /// Live textures.
    pub textures: usize,
    /// Live materials.
    pub materials: usize,
    /// Live instances.
    pub instances: usize,
    /// Live lights.
    pub lights: usize,
    /// Triangles across all live meshes.
    pub mesh_triangles: u64,
    /// Bytes of texture pixels across all live textures.
    pub texture_bytes: u64,
}
