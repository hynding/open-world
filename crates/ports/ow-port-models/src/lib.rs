//! The model port.
//!
//! glTF 2.0 is the only model format at run time. An adapter decodes the bytes
//! of one file into plain meshes, materials and a node tree that the core can
//! hand to any renderer.

use ow_math::Transform;
use ow_port_render::{MaterialDesc, MeshData, TextureData};
use std::fmt;

/// Why a model could not be decoded.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ModelError {
    /// The bytes are not a model this adapter understands; the text says why.
    Malformed(String),
    /// The file is valid but uses something the adapter cannot read.
    Unsupported(String),
    /// The file exceeded a size or complexity limit.
    TooLarge(String),
}

impl fmt::Display for ModelError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Malformed(why) => write!(f, "model is malformed: {why}"),
            Self::Unsupported(what) => write!(f, "model uses unsupported {what}"),
            Self::TooLarge(what) => write!(f, "model is too large: {what}"),
        }
    }
}

impl std::error::Error for ModelError {}

/// A material as stored in a model, with textures named by index.
#[derive(Debug, Clone, PartialEq)]
pub struct ModelMaterial {
    /// The surface description, with `base_color_texture` left empty.
    pub desc: MaterialDesc,
    /// The index into [`ModelData::textures`] of the base colour image.
    pub base_color_texture: Option<usize>,
}

/// One drawable piece of a model.
#[derive(Debug, Clone, PartialEq)]
pub struct ModelPrimitive {
    /// The geometry.
    pub mesh: MeshData,
    /// The index into [`ModelData::materials`], if the piece has one.
    pub material: Option<usize>,
}

/// One node of a model's tree.
#[derive(Debug, Clone, PartialEq)]
pub struct ModelNode {
    /// The node's name in the file, used to find parts such as doors and wheels.
    pub name: String,
    /// The index of the parent node, or `None` for a root.
    pub parent: Option<usize>,
    /// The transform relative to the parent, in metres.
    pub local_transform: Transform,
    /// The pieces drawn at this node.
    pub primitives: Vec<ModelPrimitive>,
}

/// A decoded model.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ModelData {
    /// The nodes, parents before children.
    pub nodes: Vec<ModelNode>,
    /// The materials.
    pub materials: Vec<ModelMaterial>,
    /// The decoded images.
    pub textures: Vec<TextureData>,
}

/// Limits that keep a hostile file from exhausting memory.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ModelLimits {
    /// The most vertices across the whole model.
    pub max_vertices: usize,
    /// The largest texture side in pixels.
    pub max_texture_size: u32,
}

impl Default for ModelLimits {
    fn default() -> Self {
        Self {
            max_vertices: 4_000_000,
            max_texture_size: 8192,
        }
    }
}

/// What the core needs from a model decoder.
pub trait ModelPort: Send {
    /// The file extensions this adapter decodes, lower case without the dot.
    fn supported_extensions(&self) -> Vec<String>;
    /// Decodes one self-contained model file.
    fn decode(&self, bytes: &[u8], limits: ModelLimits) -> Result<ModelData, ModelError>;
}
