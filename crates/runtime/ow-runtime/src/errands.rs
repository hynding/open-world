//! Work that is bytes in and bytes out, so that it can be done by another copy
//! of the program that shares nothing with this one.
//!
//! A page in a browser has one thread. It can have helpers, each a copy of the
//! same program with a memory of its own, to which only bytes can be sent. What
//! takes long while a world loads is written here as errands: known by a name,
//! with everything they go by in their bytes. A helper hands what it is sent to
//! [`run_errand`]. Where there are no helpers the task port runs the same
//! function as a job like any other.

use crate::ClientPorts;
use crate::earth::TileInbox;
use ow_built::{BuiltMesh, BuiltTile};
use ow_geo::TileId;
use ow_math::DVec3;
use ow_port_codec::CodecPort;
use ow_port_physics::{Shape, ShapeMaker, ShapePacker};
use ow_port_render::{MeshData, MeshPacker, MeshSender, ReadyMesh, TextureData, TextureFormat};
use ow_port_task::{Errand, TaskId, TaskPort};
use ow_sound::Recipe;
use ow_terrain::TerrainTile;
use ow_wire::{ByteReader, ByteWriter, WireError};
use std::sync::Arc;

/// Makes a sound, by its place in [`Recipe::all`], as the bytes of a WAV file.
pub(crate) const SOUND: &str = "sound";
/// Draw the pictures of walls, of leaves and of boards.
pub(crate) const WALLS: &str = "walls";
pub(crate) const LEAVES: &str = "leaves";
pub(crate) const CLADDING: &str = "cladding";
pub(crate) const WISPS: &str = "wisps";
/// Makes a strip of the picture of the clouds of the whole globe, or of those round an eye in space.
pub(crate) const GLOBE_CLOUDS: &str = "globe clouds";
/// Makes the ground of a terrain tile and the picture on it.
pub(crate) const GROUND: &str = "ground";
/// Makes the meshes of a built tile.
pub(crate) const TOWN: &str = "town";
/// Work out what there is to run into in a terrain tile and in a built one.
pub(crate) const SOLID_GROUND: &str = "solid ground";
pub(crate) const SOLID_TOWN: &str = "solid town";
/// Makes a mesh ready to run into.
pub(crate) const SOLID_THING: &str = "solid thing";

/// How urgent pictures and sounds are. Nothing is drawn before the first are
/// there, and the second take little and are heard at once.
const PICTURES_PRIORITY: f32 = f32::MAX;
pub(crate) const SOUNDS_PRIORITY: f32 = f32::MAX / 2.0;

/// How shapes to run into are worked out and sent.
pub type Shapes = (ShapeMaker, ShapePacker);

/// How meshes are made ready for the renderer and sent.
pub type Meshes = (MeshPacker, MeshSender);

/// What errands are run with.
pub struct Tools<'a> {
    /// Reads and writes pictures.
    pub codec: &'a dyn CodecPort,
    /// Works out shapes, where the physics engine has some that can be sent.
    pub shapes: Option<Shapes>,
    /// Makes meshes ready, where the renderer has some that can be sent.
    pub meshes: Option<Meshes>,
}

/// Runs the errand `name`. `None` when there is none of that name, or when
/// its bytes are not what it goes by.
pub fn run_errand(name: &str, input: &[u8], tools: &Tools<'_>) -> Option<Vec<u8>> {
    match name {
        SOUND => {
            let number = ByteReader::new(input).u32().ok()?;
            Some(Recipe::all().nth(number as usize)?.wav())
        }
        GROUND => crate::earth::ground_errand(input, tools.codec, tools.meshes.as_ref()),
        TOWN => crate::earth::town_errand(input, tools.meshes.as_ref()),
        SOLID_GROUND => crate::play::solid_errand::<TerrainTile>(input, tools.shapes.as_ref()?),
        SOLID_TOWN => crate::play::solid_errand::<BuiltTile>(input, tools.shapes.as_ref()?),
        SOLID_THING => solid_thing(input, tools.shapes.as_ref()?),
        GLOBE_CLOUDS => crate::earth::cloud_strip(input),
        _ => draw(name),
    }
}

/// Sends an errand off.
pub(crate) fn send(
    task: &mut dyn TaskPort,
    codec: &Arc<dyn CodecPort>,
    priority: f32,
    name: &'static str,
    input: Vec<u8>,
) -> TaskId {
    let codec = Arc::clone(codec);
    let run = move |input: &[u8]| {
        let tools = Tools {
            codec: codec.as_ref(),
            shapes: None,
            // Whoever asked makes them ready after.
            meshes: None,
        };
        run_errand(name, input, &tools).unwrap_or_default()
    };
    task.spawn_errand(
        priority,
        Errand {
            name,
            input,
            run: Box::new(run),
        },
    )
}

/// Sends off the errand that works out what there is to run into in a tile, before anything
/// else: nobody can stand anywhere until it is back. Here it comes to nothing, for whoever asked
/// then does it in steps.
pub(crate) fn send_solid(task: &mut dyn TaskPort, name: &'static str, input: Vec<u8>) -> TaskId {
    task.spawn_errand(
        f32::INFINITY,
        Errand {
            name,
            input,
            run: Box::new(|_| Vec::new()),
        },
    )
}

/// What the errand [`SOLID_THING`] goes by, for a shape that is a mesh.
pub(crate) fn solid_thing_input(shape: &Shape) -> Option<Vec<u8>> {
    let Shape::TriangleMesh { vertices, indices } = shape else {
        return None;
    };
    let mesh = MeshData {
        positions: vertices.clone(),
        indices: indices.clone(),
        ..MeshData::default()
    };
    let mut writer = ByteWriter::new();
    put_mesh(&mut writer, DVec3::ZERO, &mesh);
    Some(writer.into_bytes())
}

fn solid_thing(input: &[u8], (make_ready, packer): &Shapes) -> Option<Vec<u8>> {
    let (_, mesh) = mesh(&mut ByteReader::new(input)).ok()?;
    (packer.pack)(&make_ready(Shape::TriangleMesh {
        vertices: mesh.positions,
        indices: mesh.indices,
    }))
}

/// What came of an errand that [`send`] sent off: nothing at all if it failed.
pub(crate) fn answer(output: ow_port_task::TaskOutput) -> Vec<u8> {
    output
        .downcast::<Vec<u8>>()
        .map_or_else(|_| Vec::new(), |bytes| *bytes)
}

/// What a sound's errand goes by.
pub(crate) fn sound_input(recipe: Recipe) -> Option<Vec<u8>> {
    let number = Recipe::all().position(|one| one == recipe)?;
    let mut writer = ByteWriter::new();
    writer.u32(number as u32);
    Some(writer.into_bytes())
}

/// Draws the pictures one of the errands above is for, all of the same size.
fn draw(name: &str) -> Option<Vec<u8>> {
    let (width, height, pictures) = match name {
        WALLS => {
            let walls = ow_built::facade_pictures();
            let pictures = vec![walls.color, walls.light, walls.rough];
            (walls.width_px, walls.height_px, pictures)
        }
        LEAVES => {
            let leaves = ow_built::leaf_picture();
            (leaves.side_px, leaves.side_px, vec![leaves.pixels])
        }
        CLADDING => {
            let boards = ow_built::cladding_picture();
            (boards.width_px, boards.height_px, vec![boards.pixels])
        }
        WISPS => {
            let (side_px, pixels) = crate::earth::wisps_picture();
            (side_px, side_px, vec![pixels])
        }
        _ => return None,
    };
    let bytes: usize = pictures.iter().map(Vec::len).sum();
    let mut writer = ByteWriter::with_room(bytes + 64);
    writer.u32(width);
    writer.u32(height);
    for picture in pictures {
        writer.bytes(&picture);
    }
    Some(writer.into_bytes())
}

/// Pictures that take long to draw and are needed once.
#[derive(Debug)]
pub(crate) struct Pictures {
    name: &'static str,
    asked: Option<TaskId>,
    come: Option<Vec<u8>>,
    is_taken: bool,
}

impl Pictures {
    /// The pictures of one of the errands, not asked for yet.
    pub(crate) fn of(name: &'static str) -> Self {
        Self {
            name,
            asked: None,
            come: None,
            is_taken: false,
        }
    }

    /// Whether they can be taken without anybody waiting for them. It asks for
    /// them when nobody has. Where jobs run within the frame it is always so.
    pub(crate) fn are_here(&mut self, ports: &mut ClientPorts, inbox: &mut TileInbox) -> bool {
        if self.is_taken || self.come.is_some() || ports.task.capabilities().runs_inline {
            return true;
        }
        let Some(asked) = self.asked else {
            let task = ports.task.as_mut();
            let job = send(task, &ports.codec, PICTURES_PRIORITY, self.name, Vec::new());
            self.asked = Some(job);
            return false;
        };
        let come = inbox.take_job(|job| (job == asked).then_some(()));
        self.come = come.map(|(_, output)| answer(output));
        self.come.is_some()
    }

    /// Takes them, drawing them now if they are not here. Each repeats.
    /// `formats` says what each is a picture of.
    pub(crate) fn take<const N: usize>(
        &mut self,
        formats: [TextureFormat; N],
    ) -> Option<[TextureData; N]> {
        self.is_taken = true;
        let come = self.come.take().filter(|bytes| !bytes.is_empty());
        let bytes = come.or_else(|| draw(self.name))?;
        let mut reader = ByteReader::new(&bytes);
        let (width, height) = (reader.u32().ok()?, reader.u32().ok()?);
        let mut pictures = Vec::with_capacity(N);
        for format in formats {
            pictures.push(TextureData {
                width,
                height,
                format,
                pixels: reader.own_bytes().ok()?.to_vec(),
                repeat: true,
            });
        }
        pictures.try_into().ok()
    }
}

/// Writes the address of a tile.
pub(crate) fn put_tile_id(writer: &mut ByteWriter, id: TileId) {
    writer.u8(id.level);
    writer.u32(id.x);
    writer.u32(id.y);
}

/// Reads what [`put_tile_id`] wrote.
pub(crate) fn tile_id(reader: &mut ByteReader<'_>) -> Option<TileId> {
    let (level, x, y) = (reader.u8().ok()?, reader.u32().ok()?, reader.u32().ok()?);
    Some(TileId { level, x, y })
}

/// Reads what [`put_point`] wrote.
pub(crate) fn point(reader: &mut ByteReader<'_>) -> Result<DVec3, WireError> {
    Ok(DVec3::new(reader.f64()?, reader.f64()?, reader.f64()?))
}

/// Writes a point in Earth-centred metres.
pub(crate) fn put_point(writer: &mut ByteWriter, at: DVec3) {
    for part in [at.x, at.y, at.z] {
        writer.f64(part);
    }
}

/// Writes the bytes of many small rows of numbers.
fn put_rows<const N: usize>(writer: &mut ByteWriter, rows: &[[f32; N]]) {
    let mut bytes = Vec::with_capacity(rows.len() * N * 4);
    for number in rows.as_flattened() {
        bytes.extend_from_slice(&number.to_le_bytes());
    }
    writer.bytes(&bytes);
}

/// Reads what [`put_rows`] wrote.
fn rows<const N: usize>(reader: &mut ByteReader<'_>) -> Result<Vec<[f32; N]>, WireError> {
    let numbers = reader.own_bytes()?.as_chunks::<4>().0;
    let rows = numbers.as_chunks::<N>().0.iter();
    Ok(rows.map(|row| row.map(f32::from_le_bytes)).collect())
}

/// Writes a mesh whose points are measured from `center`, in Earth-centred
/// metres.
pub(crate) fn put_mesh(writer: &mut ByteWriter, center: DVec3, mesh: &MeshData) {
    put_point(writer, center);
    put_rows(writer, &mesh.positions);
    put_rows(writer, &mesh.normals);
    put_rows(writer, &mesh.uvs);
    put_rows(writer, &mesh.colors);
    let mut bytes = Vec::with_capacity(mesh.indices.len() * 4);
    for index in &mesh.indices {
        bytes.extend_from_slice(&index.to_le_bytes());
    }
    writer.bytes(&bytes);
}

/// Reads what [`put_mesh`] wrote.
pub(crate) fn mesh(reader: &mut ByteReader<'_>) -> Result<(DVec3, MeshData), WireError> {
    let center = point(reader)?;
    let mesh = MeshData {
        positions: rows(reader)?,
        normals: rows(reader)?,
        uvs: rows(reader)?,
        colors: rows(reader)?,
        indices: {
            let indices = reader.own_bytes()?.as_chunks::<4>().0.iter();
            indices.map(|index| u32::from_le_bytes(*index)).collect()
        },
    };
    Ok((center, mesh))
}

/// A mesh that an errand brought.
pub(crate) enum BroughtMesh {
    /// As it was built.
    Plain(MeshData),
    /// Ready for the renderer.
    Ready(ReadyMesh),
}

/// Writes a mesh and the point it is measured from, in Earth-centred metres: ready for the
/// renderer if `ready` says with what, and how far each corner may be moved, in metres.
pub(crate) fn put_for_renderer(
    writer: &mut ByteWriter,
    (center, mesh): (DVec3, MeshData),
    ready: Option<(&Meshes, f32)>,
) {
    let ready = ready.filter(|_| !mesh.indices.is_empty());
    let packed = ready.and_then(|((packer, sender), within_m)| {
        // One that cannot be sent so goes as it was.
        (sender.pack)(&packer(mesh.clone(), within_m))
    });
    writer.bool(packed.is_some());
    match packed {
        Some(packed) => {
            put_point(writer, center);
            writer.bytes(&packed);
        }
        None => put_mesh(writer, center, &mesh),
    }
}

/// Reads what [`put_for_renderer`] wrote.
pub(crate) fn for_renderer(
    reader: &mut ByteReader<'_>,
    sender: Option<MeshSender>,
) -> Result<(DVec3, BroughtMesh), String> {
    let failed = |error: WireError| error.to_string();
    if !reader.bool().map_err(failed)? {
        let (center, mesh) = mesh(reader).map_err(failed)?;
        return Ok((center, BroughtMesh::Plain(mesh)));
    }
    let center = point(reader).map_err(failed)?;
    let bytes = reader.own_bytes().map_err(failed)?;
    let ready = sender.and_then(|sender| (sender.unpack)(bytes));
    let ready = ready.ok_or("no mesh for this renderer")?;
    Ok((center, BroughtMesh::Ready(ready)))
}

/// A built mesh as [`put_mesh`] takes it, and back.
pub(crate) fn plain(mesh: BuiltMesh) -> (DVec3, MeshData) {
    let data = MeshData {
        positions: mesh.positions,
        normals: mesh.normals,
        uvs: mesh.uvs,
        colors: mesh.colors,
        indices: mesh.indices,
    };
    (mesh.center, data)
}

pub(crate) fn built((center, mesh): (DVec3, MeshData)) -> BuiltMesh {
    BuiltMesh {
        center,
        positions: mesh.positions,
        normals: mesh.normals,
        colors: mesh.colors,
        uvs: mesh.uvs,
        indices: mesh.indices,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_null::NullCodec;

    const TOOLS: Tools<'_> = Tools {
        codec: &NullCodec,
        shapes: None,
        meshes: None,
    };

    #[test]
    fn a_mesh_comes_back_as_it_was_sent() {
        let sent = MeshData {
            positions: vec![[1.0, -2.5, 3.0], [0.1, 0.2, 0.3]],
            normals: vec![[0.0, 1.0, 0.0]; 2],
            uvs: vec![[0.5, 7.0]; 2],
            colors: Vec::new(),
            indices: vec![0, 1, 70_000],
        };
        let center = DVec3::new(-2.5e6, 4.6e6, 3.5e6 + 0.1);
        let mut writer = ByteWriter::new();
        put_mesh(&mut writer, center, &sent);
        let bytes = writer.into_bytes();
        assert_eq!(mesh(&mut ByteReader::new(&bytes)).unwrap(), (center, sent));
        for cut in [0, 30, bytes.len() - 1] {
            assert!(mesh(&mut ByteReader::new(&bytes[..cut])).is_err());
        }
    }

    #[test]
    fn a_sound_is_the_same_when_another_makes_it() {
        let input = sound_input(Recipe::Door).unwrap();
        let made = run_errand(SOUND, &input, &TOOLS);
        assert_eq!(made, Some(Recipe::Door.wav()));
        assert_eq!(run_errand(SOUND, &[1], &TOOLS), None);
        assert_eq!(run_errand("nothing", &input, &TOOLS), None);
    }

    #[test]
    fn pictures_that_did_not_come_are_drawn_when_they_are_taken() {
        let format = TextureFormat::Rgba8Srgb;
        let mut pictures = Pictures::of(LEAVES);
        let [drawn] = pictures.take([format]).unwrap();
        assert!(drawn.validate().is_ok());
        let mut come = Pictures::of(LEAVES);
        come.come = run_errand(LEAVES, &[], &TOOLS);
        assert_eq!(come.take([format]).unwrap(), [drawn]);
        // The largest there are.
        let mut walls = Pictures::of(WALLS);
        walls.come = run_errand(WALLS, &[], &TOOLS);
        assert!(walls.take([format; 3]).is_some());
        // One that failed on the way is made good.
        let mut failed = Pictures::of(CLADDING);
        failed.come = Some(Vec::new());
        assert!(failed.take([format]).is_some());
    }
}
