//! The model port.
//!
//! glTF 2.0 is the only model format at run time, and VRM, which is glTF with a
//! person in it. An adapter decodes the bytes of one file into plain meshes,
//! materials and a node tree that the core can hand to any renderer.

mod character;

pub use character::{CharacterNotes, HumanBone, ModelCharacter};

use ow_math::Transform;
use ow_port_render::{BlockFormat, MaterialDesc, MeshData, TextureData};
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
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ModelMaterial {
    /// The surface description, with its textures left empty.
    pub desc: MaterialDesc,
    /// The index into [`ModelData::textures`] of the base colour image.
    pub base_color_texture: Option<usize>,
    /// The index of the image whose green channel is multiplied into the
    /// roughness, whose values are linear.
    pub roughness_texture: Option<usize>,
    /// The index of the image multiplied into the light given off.
    pub emissive_texture: Option<usize>,
}

/// Which bones of a skin move the vertices of a mesh.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct VertexBones {
    /// The places in [`ModelSkin::bones`] of the bones of each vertex.
    pub bones: Vec<[u16; 4]>,
    /// How much it goes with each: shares that add up to 1.
    pub shares: Vec<[f32; 4]>,
}

/// One bone of a skin.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SkinBone {
    /// The node that is the bone, by its place in [`ModelData::nodes`].
    pub node: usize,
    /// What takes a vertex from where the mesh was made to the axes of the
    /// bone: a matrix of four columns.
    pub from_mesh: [[f32; 4]; 4],
}

/// The bones that meshes of a model are tied to.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ModelSkin {
    /// The bones.
    pub bones: Vec<SkinBone>,
}

/// One drawable piece of a model.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ModelPrimitive {
    /// The geometry.
    pub mesh: MeshData,
    /// Which bones of the skin of its node move it. `None` for what moves with
    /// its node alone.
    pub bones: Option<VertexBones>,
    /// The index into [`ModelData::materials`], if the piece has one.
    pub material: Option<usize>,
}

/// One node of a model's tree.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ModelNode {
    /// The node's name in the file, used to find parts such as doors and wheels.
    pub name: String,
    /// The index of the parent node, or `None` for a root.
    pub parent: Option<usize>,
    /// The transform relative to the parent, in metres.
    pub local_transform: Transform,
    /// The pieces drawn at this node.
    pub primitives: Vec<ModelPrimitive>,
    /// The bones they are tied to, by their place in [`ModelData::skins`]. The
    /// pieces are then where the bones are, and not where the node is.
    pub skin: Option<usize>,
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
    /// The sets of bones that meshes are tied to.
    pub skins: Vec<ModelSkin>,
    /// Who it is, where it is somebody.
    pub character: Option<ModelCharacter>,
}

/// Limits that keep a hostile file from exhausting memory. They count what
/// comes out: a mesh that three nodes draw counts three times. An adapter
/// checks each before it makes room for what the file says it holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ModelLimits {
    /// The most vertices across the whole model. There may be six times as
    /// many indices.
    pub max_vertices: usize,
    /// The largest texture side in pixels.
    pub max_texture_size: u32,
    /// The most textures.
    pub max_textures: usize,
    /// The most materials.
    pub max_materials: usize,
    /// The most nodes.
    pub max_nodes: usize,
    /// The blocks that pictures without holes may come in, where the renderer
    /// takes any. It is no limit but goes the same way.
    pub blocks: Option<BlockFormat>,
}

impl ModelLimits {
    /// The most indices across the whole model.
    pub fn max_indices(&self) -> usize {
        self.max_vertices.saturating_mul(6)
    }
}

impl Default for ModelLimits {
    fn default() -> Self {
        Self {
            max_vertices: 4_000_000,
            max_texture_size: 8192,
            max_textures: 256,
            max_materials: 256,
            max_nodes: 16_384,
            blocks: None,
        }
    }
}

/// What the core needs from a model decoder.
///
/// Several jobs may decode at the same time, so an adapter is shared between
/// threads. It treats every file as hostile: whatever the bytes are it gives a
/// model within the limits or an error, and does not panic. Every mesh it
/// gives passes [`MeshData::validate`] and every texture
/// [`TextureData::validate`].
pub trait ModelPort: Send + Sync {
    /// The file extensions this adapter decodes, lower case without the dot.
    fn supported_extensions(&self) -> Vec<String>;
    /// Decodes one self-contained model file.
    fn decode(&self, bytes: &[u8], limits: ModelLimits) -> Result<ModelData, ModelError>;
}
