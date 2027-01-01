//! A renderer that draws nothing but tracks every resource.

use ow_math::{DVec3, Transform};
use ow_port_render::{
    CameraDesc, CopiedPicture, EnvironmentDesc, InstanceDesc, InstanceHandle, LightDesc,
    LightHandle, MaterialDesc, MaterialHandle, MeshBones, MeshData, MeshHandle, MeshPacker,
    MeshSender, PictureRequest, ReadyMesh, RenderCapabilities, RenderError, RenderPort,
    RenderStats, SeaDesc, TextureData, TextureHandle, check_bones, sharpness_of, validate_look,
};
use std::collections::BTreeMap;

/// A render adapter with no output. It validates what it is given and keeps
/// the scene in memory, so tests can inspect what the core asked to be drawn.
#[derive(Debug, Default)]
pub struct NullRender {
    next_handle: u64,
    meshes: BTreeMap<MeshHandle, u64>,
    /// How many bones each mesh that bends has, and how each instance of one is bent.
    boned: BTreeMap<MeshHandle, usize>,
    bent: BTreeMap<InstanceHandle, Vec<Transform>>,
    textures: BTreeMap<TextureHandle, u64>,
    materials: BTreeMap<MaterialHandle, MaterialDesc>,
    instances: BTreeMap<InstanceHandle, InstanceDesc>,
    lights: BTreeMap<LightHandle, LightDesc>,
    camera: CameraDesc,
    environment: EnvironmentDesc,
    pictures: Vec<String>,
    copied: Vec<CopiedPicture>,
    sea: SeaDesc,
    /// What was asked for, if anything was.
    sharpness: Option<f32>,
    origin: DVec3,
}

impl NullRender {
    /// An empty scene.
    pub fn new() -> Self {
        Self::default()
    }

    fn allocate(&mut self) -> u64 {
        self.next_handle += 1;
        self.next_handle
    }

    /// Checks the picture a light shines through, if it has one.
    fn check_mask(&self, light: &LightDesc) -> Result<(), RenderError> {
        let Some(mask) = light.mask else {
            return Ok(());
        };
        mask.validate()?;
        if self.textures.contains_key(&mask.picture) {
            Ok(())
        } else {
            Err(RenderError::UnknownHandle(mask.picture.0))
        }
    }

    /// The description of a live instance, for tests.
    pub fn instance(&self, handle: InstanceHandle) -> Option<&InstanceDesc> {
        self.instances.get(&handle)
    }

    /// How a live instance of a mesh with bones was last bent, for tests.
    pub fn bones(&self, handle: InstanceHandle) -> Option<&[Transform]> {
        self.bent.get(&handle).map(Vec::as_slice)
    }

    /// Every live instance, ordered by handle.
    pub fn instances(&self) -> impl Iterator<Item = (InstanceHandle, &InstanceDesc)> {
        self.instances.iter().map(|(handle, desc)| (*handle, desc))
    }

    /// The description of a live material, for tests.
    pub fn material(&self, handle: MaterialHandle) -> Option<&MaterialDesc> {
        self.materials.get(&handle)
    }

    /// The camera most recently set.
    pub fn camera(&self) -> &CameraDesc {
        &self.camera
    }

    /// The sea most recently set.
    pub fn sea(&self) -> &SeaDesc {
        &self.sea
    }

    /// The share of the window's dots the scene is drawn with.
    pub fn sharpness(&self) -> f32 {
        self.sharpness.unwrap_or(1.0)
    }

    /// The environment most recently set.
    pub fn environment(&self) -> &EnvironmentDesc {
        &self.environment
    }

    /// The origin most recently set, in world metres.
    pub fn origin(&self) -> DVec3 {
        self.origin
    }
}

/// A mesh found to be sound ahead of time, as how many triangles it has.
struct Checked(u64);

fn checked_ahead(mesh: MeshData, within_m: f32) -> ReadyMesh {
    if mesh.validate().is_err() {
        return ReadyMesh::plain(mesh, within_m);
    }
    let triangles = Checked(mesh.triangle_count() as u64);
    ReadyMesh::own(mesh.packed_bytes(within_m), triangles)
}

impl RenderPort for NullRender {
    fn capabilities(&self) -> RenderCapabilities {
        RenderCapabilities {
            bones: true,
            ..RenderCapabilities::headless("null")
        }
    }

    fn create_mesh(&mut self, mesh: MeshData) -> Result<MeshHandle, RenderError> {
        mesh.validate()?;
        let handle = MeshHandle(self.allocate());
        self.meshes.insert(handle, mesh.triangle_count() as u64);
        Ok(handle)
    }

    fn create_boned_mesh(
        &mut self,
        mesh: MeshData,
        bones: MeshBones,
    ) -> Result<MeshHandle, RenderError> {
        bones.validate(&mesh)?;
        let handle = self.create_mesh(mesh)?;
        self.boned.insert(handle, bones.count);
        Ok(handle)
    }

    fn mesh_packer(&self) -> MeshPacker {
        checked_ahead
    }

    fn mesh_sender(&self) -> Option<MeshSender> {
        Some(MeshSender {
            pack: |mesh| {
                let Checked(triangles) = mesh.own_ref()?;
                Some([mesh.bytes(), *triangles].map(u64::to_le_bytes).concat())
            },
            unpack: |bytes| {
                let ([bytes, triangles], []) = bytes.as_chunks::<8>() else {
                    return None;
                };
                let triangles = Checked(u64::from_le_bytes(*triangles));
                Some(ReadyMesh::own(u64::from_le_bytes(*bytes), triangles))
            },
        })
    }

    fn create_ready_mesh(&mut self, mesh: ReadyMesh) -> Result<MeshHandle, RenderError> {
        let triangles = match mesh.into_own::<Checked>() {
            Ok(Checked(triangles)) => triangles,
            Err(other) => {
                let plain = other.into_plain().map_err(|_| {
                    RenderError::InvalidData(
                        "the mesh was made ready for another renderer".to_owned(),
                    )
                });
                return self.create_mesh(plain?.0);
            }
        };
        let handle = MeshHandle(self.allocate());
        self.meshes.insert(handle, triangles);
        Ok(handle)
    }

    fn destroy_mesh(&mut self, mesh: MeshHandle) -> Result<(), RenderError> {
        self.boned.remove(&mesh);
        self.meshes
            .remove(&mesh)
            .map(|_| ())
            .ok_or(RenderError::UnknownHandle(mesh.0))
    }

    fn create_texture(&mut self, texture: TextureData) -> Result<TextureHandle, RenderError> {
        texture.validate()?;
        texture.is_taken_by(&self.capabilities())?;
        let handle = TextureHandle(self.allocate());
        self.textures.insert(handle, texture.pixels.len() as u64);
        Ok(handle)
    }

    fn destroy_texture(&mut self, texture: TextureHandle) -> Result<(), RenderError> {
        self.textures
            .remove(&texture)
            .map(|_| ())
            .ok_or(RenderError::UnknownHandle(texture.0))
    }

    fn create_material(&mut self, material: MaterialDesc) -> Result<MaterialHandle, RenderError> {
        material.validate()?;
        let pictures = [
            material.base_color_texture,
            material.roughness_texture,
            material.emissive_texture,
        ];
        for texture in pictures.into_iter().flatten() {
            if !self.textures.contains_key(&texture) {
                return Err(RenderError::UnknownHandle(texture.0));
            }
        }
        let handle = MaterialHandle(self.allocate());
        self.materials.insert(handle, material);
        Ok(handle)
    }

    fn set_material_look(
        &mut self,
        material: MaterialHandle,
        base_color: [f32; 4],
        roughness: f32,
    ) -> Result<(), RenderError> {
        validate_look(base_color, roughness)?;
        let desc = self
            .materials
            .get_mut(&material)
            .ok_or(RenderError::UnknownHandle(material.0))?;
        (desc.base_color, desc.roughness) = (base_color, roughness);
        Ok(())
    }

    fn destroy_material(&mut self, material: MaterialHandle) -> Result<(), RenderError> {
        self.materials
            .remove(&material)
            .map(|_| ())
            .ok_or(RenderError::UnknownHandle(material.0))
    }

    fn spawn_instance(&mut self, instance: InstanceDesc) -> Result<InstanceHandle, RenderError> {
        if !self.meshes.contains_key(&instance.mesh) {
            return Err(RenderError::UnknownHandle(instance.mesh.0));
        }
        if !self.materials.contains_key(&instance.material) {
            return Err(RenderError::UnknownHandle(instance.material.0));
        }
        let handle = InstanceHandle(self.allocate());
        self.instances.insert(handle, instance);
        Ok(handle)
    }

    fn set_instance_transform(
        &mut self,
        instance: InstanceHandle,
        transform: Transform,
    ) -> Result<(), RenderError> {
        let desc = self
            .instances
            .get_mut(&instance)
            .ok_or(RenderError::UnknownHandle(instance.0))?;
        desc.transform = transform;
        Ok(())
    }

    fn set_instance_bones(
        &mut self,
        instance: InstanceHandle,
        bones: &[Transform],
    ) -> Result<(), RenderError> {
        let desc = (self.instances.get(&instance)).ok_or(RenderError::UnknownHandle(instance.0))?;
        check_bones(self.boned.get(&desc.mesh).copied(), bones)?;
        self.bent.insert(instance, bones.to_vec());
        Ok(())
    }

    fn set_instance_visible(
        &mut self,
        instance: InstanceHandle,
        visible: bool,
    ) -> Result<(), RenderError> {
        let desc = self
            .instances
            .get_mut(&instance)
            .ok_or(RenderError::UnknownHandle(instance.0))?;
        desc.visible = visible;
        Ok(())
    }

    fn despawn_instance(&mut self, instance: InstanceHandle) -> Result<(), RenderError> {
        self.bent.remove(&instance);
        self.instances
            .remove(&instance)
            .map(|_| ())
            .ok_or(RenderError::UnknownHandle(instance.0))
    }

    fn spawn_light(&mut self, light: LightDesc) -> Result<LightHandle, RenderError> {
        self.check_mask(&light)?;
        let handle = LightHandle(self.allocate());
        self.lights.insert(handle, light);
        Ok(handle)
    }

    fn update_light(&mut self, light: LightHandle, desc: LightDesc) -> Result<(), RenderError> {
        self.check_mask(&desc)?;
        let slot = self
            .lights
            .get_mut(&light)
            .ok_or(RenderError::UnknownHandle(light.0))?;
        *slot = desc;
        Ok(())
    }

    fn despawn_light(&mut self, light: LightHandle) -> Result<(), RenderError> {
        self.lights
            .remove(&light)
            .map(|_| ())
            .ok_or(RenderError::UnknownHandle(light.0))
    }

    fn set_camera(&mut self, camera: CameraDesc) {
        self.camera = camera;
    }

    fn set_environment(&mut self, environment: EnvironmentDesc) {
        self.environment = environment;
    }

    fn set_sea(&mut self, sea: SeaDesc) {
        self.sea = sea;
    }

    fn set_sharpness(&mut self, share: f32) {
        self.sharpness = Some(sharpness_of(share));
    }

    fn set_origin(&mut self, origin: DVec3) {
        self.origin = origin;
    }

    fn take_picture(&mut self, name: &str) -> Result<String, RenderError> {
        self.pictures.push(name.to_owned());
        Ok("nowhere".to_owned())
    }

    fn copy_picture(&mut self, most_px: u32) -> Result<PictureRequest, RenderError> {
        let request = PictureRequest(self.allocate());
        // As wide as a window is; there is nothing to see in it.
        let width_px = most_px.clamp(1, 1_280);
        self.copied.push(CopiedPicture {
            request,
            width_px,
            height_px: (width_px * 9 / 16).max(1),
            jpeg: vec![0xff, 0xd8, 0xff, 0xd9],
        });
        Ok(request)
    }

    fn copied_pictures(&mut self) -> Vec<CopiedPicture> {
        std::mem::take(&mut self.copied)
    }

    fn stats(&self) -> RenderStats {
        RenderStats {
            meshes: self.meshes.len(),
            textures: self.textures.len(),
            materials: self.materials.len(),
            instances: self.instances.len(),
            lights: self.lights.len(),
            mesh_triangles: self.meshes.values().sum(),
            texture_bytes: self.textures.values().sum(),
        }
    }
}
