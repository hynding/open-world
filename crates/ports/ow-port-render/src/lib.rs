//! The rendering port.
//!
//! The core describes a scene with plain data and handles; an adapter turns
//! that into draw calls for one renderer. No renderer type crosses this
//! boundary. Positions are 64-bit world metres: the adapter subtracts the
//! origin set with [`RenderPort::set_origin`] before narrowing to 32 bits, which
//! is what keeps distant places free of jitter.

mod bones;
mod capabilities;
mod packing;
mod ready;
mod scene;
mod surface;

pub use bones::{MOST_BONES, MeshBones, check_bones};
pub use capabilities::{RenderCapabilities, RenderStats};
pub use packing::{ColorPacking, MeshPacking, ten_bits};
pub use ready::{MeshPacker, MeshSender, ReadyMesh};
pub use scene::{
    CameraDesc, EnvironmentDesc, Focus, InstanceDesc, LightDesc, LightKind, LightMask, MAX_PLUMES,
    Plume, Projection, SeaDesc, Shimmer,
};
pub use surface::{
    BlockFormat, Bluffs, Finish, Foam, Grain, MAX_RIPPLES, MAX_SWELL, MaterialDesc, MeshData,
    Relief, Ripple, Rooms, Shallows, Slabs, Swell, TextureData, TextureFormat, validate_look,
};

use ow_math::{DVec3, Transform};
use std::fmt;

/// A mesh held by the renderer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct MeshHandle(pub u64);
/// A texture held by the renderer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct TextureHandle(pub u64);
/// A material held by the renderer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct MaterialHandle(pub u64);
/// One placed copy of a mesh.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct InstanceHandle(pub u64);
/// One light.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct LightHandle(pub u64);

/// A picture asked for with [`RenderPort::copy_picture`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct PictureRequest(pub u64);

/// A frame that was drawn, as a picture for the core.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CopiedPicture {
    /// The request this answers.
    pub request: PictureRequest,
    /// Its size in pixels.
    pub width_px: u32,
    /// Its size in pixels.
    pub height_px: u32,
    /// The bytes of a JPEG file.
    pub jpeg: Vec<u8>,
}

/// Why a render call failed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RenderError {
    /// The handle does not name a live resource of that kind.
    UnknownHandle(u64),
    /// The data handed over was inconsistent; the text says how.
    InvalidData(String),
    /// The adapter cannot do this at all; the text names the missing capability.
    Unsupported(String),
}

impl fmt::Display for RenderError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnknownHandle(h) => write!(f, "unknown render handle {h}"),
            Self::InvalidData(why) => write!(f, "invalid render data: {why}"),
            Self::Unsupported(what) => write!(f, "renderer does not support {what}"),
        }
    }
}

impl std::error::Error for RenderError {}

/// The least share of the window's dots along each side that
/// [`RenderPort::set_sharpness`] draws.
pub const LEAST_SHARPNESS: f32 = 0.4;

/// The share a renderer draws when asked for `share`: from [`LEAST_SHARPNESS`] to 1, and 1 for
/// what is no number.
pub fn sharpness_of(share: f32) -> f32 {
    if share.is_nan() {
        1.0
    } else {
        share.clamp(LEAST_SHARPNESS, 1.0)
    }
}

/// What the core needs from a renderer.
///
/// Calls take effect on the next frame the adapter draws. Handles are valid as
/// soon as they are returned.
pub trait RenderPort: Send {
    /// What this renderer can do. The core picks a quality tier from this and
    /// never asks which adapter is running.
    fn capabilities(&self) -> RenderCapabilities;

    /// Uploads a mesh.
    fn create_mesh(&mut self, mesh: MeshData) -> Result<MeshHandle, RenderError>;
    /// Uploads a mesh whose vertices may each be moved up to `within_m` along any axis, in
    /// metres, so that it takes less memory: see [`MeshPacking`]. A renderer that has no use
    /// for that keeps them where they are.
    fn create_rough_mesh(
        &mut self,
        mesh: MeshData,
        within_m: f32,
    ) -> Result<MeshHandle, RenderError> {
        let _ = within_m;
        self.create_mesh(mesh)
    }
    /// How to make a mesh ready for [`RenderPort::create_ready_mesh`] ahead of time, away from
    /// the renderer and on any thread. An adapter that has nothing to gain leaves this alone.
    fn mesh_packer(&self) -> MeshPacker {
        ReadyMesh::plain
    }
    /// How to send what the [`RenderPort::mesh_packer`] makes to another copy of this program. An
    /// adapter that cannot leaves this alone, and its meshes are made ready where they are
    /// needed.
    fn mesh_sender(&self) -> Option<MeshSender> {
        None
    }
    /// Uploads a mesh that this renderer's [`RenderPort::mesh_packer`] has made ready, or a
    /// plain one. It is the same mesh that [`RenderPort::create_rough_mesh`] would have made.
    fn create_ready_mesh(&mut self, mesh: ReadyMesh) -> Result<MeshHandle, RenderError> {
        match mesh.into_plain() {
            Ok((mesh, within_m)) => self.create_rough_mesh(mesh, within_m),
            Err(_) => Err(RenderError::InvalidData(
                "the mesh was made ready for another renderer".to_owned(),
            )),
        }
    }
    /// Uploads a mesh that bends with bones. Its instances stand as it was made until
    /// [`RenderPort::set_instance_bones`] says otherwise. A renderer whose
    /// [`RenderCapabilities::bones`] is false cannot do this.
    fn create_boned_mesh(
        &mut self,
        mesh: MeshData,
        bones: MeshBones,
    ) -> Result<MeshHandle, RenderError> {
        let _ = (mesh, bones);
        Err(RenderError::Unsupported("meshes with bones".to_owned()))
    }
    /// Releases a mesh. Instances still using it stop being drawn.
    fn destroy_mesh(&mut self, mesh: MeshHandle) -> Result<(), RenderError>;

    /// Uploads a texture.
    fn create_texture(&mut self, texture: TextureData) -> Result<TextureHandle, RenderError>;
    /// Releases a texture.
    fn destroy_texture(&mut self, texture: TextureHandle) -> Result<(), RenderError>;

    /// Creates a material.
    fn create_material(&mut self, material: MaterialDesc) -> Result<MaterialHandle, RenderError>;
    /// Gives a live material another base colour, linear red, green, blue and alpha, and
    /// another roughness, both from 0 to 1. All that is drawn with it changes with it.
    fn set_material_look(
        &mut self,
        material: MaterialHandle,
        base_color: [f32; 4],
        roughness: f32,
    ) -> Result<(), RenderError>;
    /// Releases a material.
    fn destroy_material(&mut self, material: MaterialHandle) -> Result<(), RenderError>;

    /// Places a copy of a mesh in the scene.
    fn spawn_instance(&mut self, instance: InstanceDesc) -> Result<InstanceHandle, RenderError>;
    /// Moves an instance.
    fn set_instance_transform(
        &mut self,
        instance: InstanceHandle,
        transform: Transform,
    ) -> Result<(), RenderError>;
    /// Bends an instance of a mesh that [`RenderPort::create_boned_mesh`] gave. There is one
    /// transform for each bone: from where what goes with it is at rest to where it is now,
    /// both by the axes of the instance, in metres.
    fn set_instance_bones(
        &mut self,
        instance: InstanceHandle,
        bones: &[Transform],
    ) -> Result<(), RenderError> {
        let _ = (instance, bones);
        Err(RenderError::Unsupported("meshes with bones".to_owned()))
    }
    /// Shows or hides an instance without removing it.
    fn set_instance_visible(
        &mut self,
        instance: InstanceHandle,
        visible: bool,
    ) -> Result<(), RenderError>;
    /// Removes an instance from the scene.
    fn despawn_instance(&mut self, instance: InstanceHandle) -> Result<(), RenderError>;

    /// Adds a light.
    fn spawn_light(&mut self, light: LightDesc) -> Result<LightHandle, RenderError>;
    /// Replaces a light's description.
    fn update_light(&mut self, light: LightHandle, desc: LightDesc) -> Result<(), RenderError>;
    /// Removes a light.
    fn despawn_light(&mut self, light: LightHandle) -> Result<(), RenderError>;

    /// Sets the camera the scene is drawn from.
    fn set_camera(&mut self, camera: CameraDesc);
    /// Sets the background, ambient light and fog.
    fn set_environment(&mut self, environment: EnvironmentDesc);
    /// Sets how the sea is, for materials with ripples or swell.
    fn set_sea(&mut self, sea: SeaDesc);
    /// Draws the scene with this share of the window's dots along each side, and enlarges it to
    /// fill the window: 1, as at the start, for all of them. The interface over it keeps all.
    /// It is taken as [`sharpness_of`] says. A renderer that cannot do this draws all of them.
    fn set_sharpness(&mut self, share: f32);
    /// Sets the world position, in metres, that the renderer treats as its
    /// local zero. The core moves it to stay near the camera.
    fn set_origin(&mut self, origin: DVec3);

    /// Keeps the next frame drawn, with whatever interface is over it, as a
    /// picture for the player. `name` has no folder and no ending, and holds
    /// letters, digits, `.`, `-` and `_`; the adapter adds what it needs to
    /// and never writes over another picture. Returns words for where the
    /// picture goes, which it reaches a few frames later.
    fn take_picture(&mut self, name: &str) -> Result<String, RenderError>;

    /// Gives the core the next frame drawn, with whatever interface is over it, made smaller
    /// until its longer side has at most `most_px` pixels. It arrives through
    /// [`RenderPort::copied_pictures`] a few frames later.
    fn copy_picture(&mut self, most_px: u32) -> Result<PictureRequest, RenderError>;
    /// The pictures that have arrived since this was last asked, in the order they were asked
    /// for.
    fn copied_pictures(&mut self) -> Vec<CopiedPicture>;

    /// Counts of live resources, for budgets and tests.
    fn stats(&self) -> RenderStats;
}
