//! What is in the model and picture files of mods, made ready to draw.
//!
//! A file is worked on in a job, apart from the frame. Whoever wrote it is a
//! stranger: the adapters hold it to [`FILE_LIMITS`], and what comes of them
//! is made into one mesh for each material, so that no file can ask for more
//! drawing than the numbers here say.

use crate::body::Figure;
use crate::stands::Stands;
use ow_assembly::{Piece, Solid};
use ow_math::{Quat, Vec3};
use ow_mods::FileKind;
use ow_port_codec::{CodecPort, PictureAsk};
use ow_port_models::{CharacterNotes, ModelData, ModelLimits, ModelMaterial, ModelPort};
use ow_port_render::{BlockFormat, MaterialDesc, MeshData, TextureData, TextureFormat};
use std::collections::{BTreeMap, BTreeSet};

/// What one file of a mod may hold.
pub(crate) const FILE_LIMITS: ModelLimits = ModelLimits {
    max_vertices: 100_000,
    max_texture_size: 1_024,
    max_textures: 8,
    max_materials: 32,
    max_nodes: 1_024,
    blocks: None,
};
/// What one character of a mod may hold: fewer corners, for several may stand about, and more
/// pictures, for a face has some of its own.
const CHARACTER_LIMITS: ModelLimits = ModelLimits {
    max_vertices: 80_000,
    max_textures: 16,
    ..FILE_LIMITS
};
/// The most that the pictures of a character may take where they are drawn, in bytes.
const MOST_CHARACTER_TEXTURE_BYTES: usize = 24 * 1024 * 1024;
/// How far from its origin a file's model may reach, in metres, before it is
/// made larger or smaller.
const REACH_M: f32 = 100_000.0;
/// How brightly what gives off light in a file does so, in candela per square
/// metre for a light of 1, and the most that comes of it: a window
/// with the light on behind it, and a bare lamp.
const GLOW_CD_M2: f32 = 3.0;
const MOST_GLOW_CD_M2: f32 = 900.0;
/// Below which alpha a picture has a hole.
const HOLE_BELOW: f32 = 0.5;
/// A picture lies on what is behind it, and is taken to be this much nearer,
/// as a share of its distance.
const ON_TOP: f32 = 0.002;

/// Part of a file that is drawn with one material.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct FilePart {
    /// Its triangles, by the axes of the file, in metres.
    pub(crate) mesh: MeshData,
    /// Its material, by its number in [`Ready::materials`].
    pub(crate) material: usize,
}

/// A file, ready to be drawn.
#[derive(Debug, Clone, PartialEq, Default)]
pub(crate) struct Ready {
    pub(crate) parts: Vec<FilePart>,
    pub(crate) materials: Vec<ModelMaterial>,
    pub(crate) textures: Vec<TextureData>,
    /// The corners of the box round all of it, in metres.
    pub(crate) lowest: Vec3,
    pub(crate) highest: Vec3,
    /// Whether it is a picture, which gives off light only where it is lit.
    pub(crate) is_picture: bool,
}

impl Ready {
    /// How many corners it is drawn with.
    pub(crate) fn vertices(&self) -> usize {
        let parts = self.parts.iter();
        parts.map(|part| part.mesh.positions.len()).sum()
    }

    /// How many triangles it has.
    pub(crate) fn triangles(&self) -> usize {
        let parts = self.parts.iter();
        parts.map(|part| part.mesh.indices.len() / 3).sum()
    }

    /// How much its pictures take once they are drawn with, in bytes.
    pub(crate) fn texture_bytes(&self) -> usize {
        self.textures.iter().map(|it| it.pixels.len()).sum()
    }

    /// How far it reaches from its origin, in metres.
    pub(crate) fn reach_m(&self) -> f32 {
        let far = |a: f32, b: f32| a.abs().max(b.abs());
        let (low, high) = (self.lowest, self.highest);
        Vec3::new(far(low.x, high.x), far(low.y, high.y), far(low.z, high.z)).length()
    }
}

/// Makes a file ready, or says what is wrong with it. A sound is nothing to
/// be drawn, and of a character see [`make_character`]. `blocks` are those the renderer takes.
pub(crate) fn make_ready(
    models: &dyn ModelPort,
    codec: &dyn CodecPort,
    kind: FileKind,
    bytes: &[u8],
    blocks: Option<BlockFormat>,
) -> Result<Ready, String> {
    match kind {
        FileKind::Model => {
            let limits = ModelLimits {
                blocks,
                ..FILE_LIMITS
            };
            let model = models.decode(bytes, limits);
            flattened(model.map_err(|error| error.to_string())?)
        }
        FileKind::Picture => {
            let ask = PictureAsk {
                max_size: FILE_LIMITS.max_texture_size,
                blocks,
            };
            let picture = codec.decode_picture(bytes, ask);
            Ok(framed(picture.map_err(|error| error.to_string())?))
        }
        FileKind::Character => Err("a character is not to be seen by itself".to_owned()),
        FileKind::Sound => Err("a sound is not to be seen".to_owned()),
    }
}

/// Makes the character in a file ready, with what its maker says of it, or says what is wrong.
pub(crate) fn make_character(
    models: &dyn ModelPort,
    bytes: &[u8],
    blocks: Option<BlockFormat>,
) -> Result<(Figure, CharacterNotes), String> {
    let limits = ModelLimits {
        blocks,
        ..CHARACTER_LIMITS
    };
    let model = models.decode(bytes, limits);
    let model = model.map_err(|error| error.to_string())?;
    let notes = model.character.as_ref().map(|it| it.notes.clone());
    let figure = Figure::of(model)?;
    if figure.texture_bytes() > MOST_CHARACTER_TEXTURE_BYTES {
        return Err(format!(
            "its pictures take {} MB where they are drawn, and those of a character at most {}: \
             smaller ones will do",
            figure.texture_bytes() >> 20,
            MOST_CHARACTER_TEXTURE_BYTES >> 20
        ));
    }
    Ok((figure, notes.unwrap_or_default()))
}

/// A picture a metre wide and high round its middle, seen from the front,
/// which looks along -Z.
fn framed(picture: TextureData) -> Ready {
    // Pictures with holes do not come in blocks.
    let is_dots = !matches!(picture.format, TextureFormat::Blocks(_));
    let has_holes = is_dots && picture.pixels.chunks(4).any(|dot| dot.get(3) != Some(&255));
    let corners = [(0.5, 0.5), (-0.5, 0.5), (-0.5, -0.5), (0.5, -0.5)];
    let mesh = MeshData {
        positions: corners.map(|(x, y)| [x, y, 0.0]).to_vec(),
        normals: vec![[0.0, 0.0, -1.0]; 4],
        // Its left is to the left of who looks at it, which is at +X.
        uvs: corners.map(|(x, y)| [0.5 - x, 0.5 - y]).to_vec(),
        colors: Vec::new(),
        indices: vec![0, 2, 1, 0, 3, 2],
    };
    Ready {
        parts: vec![FilePart { mesh, material: 0 }],
        materials: vec![ModelMaterial {
            desc: MaterialDesc {
                roughness: 0.8,
                alpha_cutoff: if has_holes { HOLE_BELOW } else { 0.0 },
                depth_bias_fraction: ON_TOP,
                ..MaterialDesc::default()
            },
            base_color_texture: Some(0),
            ..ModelMaterial::default()
        }],
        textures: vec![picture],
        lowest: Vec3::new(-0.5, -0.5, 0.0),
        highest: Vec3::new(0.5, 0.5, 0.0),
        is_picture: true,
    }
}

/// Adds the triangles of one mesh to another, where a node stands.
fn add(to: &mut MeshData, from: &MeshData, stands: &Stands) {
    // Without normals each triangle is flat, and shares no corner.
    let is_flat = from.normals.is_empty();
    let mut take = |corner: usize, normal: Option<Vec3>| {
        let point =
            |numbers: Option<&[f32; 3]>| numbers.map_or(Vec3::ZERO, |it| Vec3::from_array(*it));
        let own = || stands.normal(point(from.normals.get(corner)));
        let at = stands.point(point(from.positions.get(corner)));
        to.positions.push(at.to_array());
        to.normals.push(normal.unwrap_or_else(own).to_array());
        to.uvs
            .push(from.uvs.get(corner).copied().unwrap_or_default());
        let color = from.colors.get(corner).copied();
        to.colors.push(color.unwrap_or([1.0; 4]));
        to.positions.len() as u32 - 1
    };
    let mut order = Vec::with_capacity(from.indices.len());
    if is_flat {
        for triangle in from.indices.as_chunks::<3>().0 {
            let corner = |at: usize| triangle.get(at).map_or(0, |it| *it as usize);
            let at = |which: usize| {
                let corner = from.positions.get(corner(which));
                corner.map_or(Vec3::ZERO, |it| stands.point(Vec3::from_array(*it)))
            };
            let (a, b, c) = (at(0), at(1), at(2));
            let normal = (b - a).cross(c - a).normalize_or(Vec3::Y);
            let normal = if stands.is_mirrored() {
                -normal
            } else {
                normal
            };
            for which in 0..3 {
                order.push(take(corner(which), Some(normal)));
            }
        }
    } else {
        let first = (0..from.positions.len()).map(|corner| take(corner, None));
        let first = first.min().unwrap_or(0);
        order.extend(from.indices.iter().map(|corner| first + corner));
    }
    if stands.is_mirrored() {
        for triangle in order.as_chunks_mut::<3>().0 {
            triangle.swap(1, 2);
        }
    }
    to.indices.extend(order);
}

/// Makes a model one mesh for each of its materials.
fn flattened(model: ModelData) -> Result<Ready, String> {
    let mut stands: Vec<Stands> = Vec::with_capacity(model.nodes.len());
    // What has no material is drawn with one more, plain and white.
    let plain = model.materials.len();
    let mut parts: BTreeMap<usize, MeshData> = BTreeMap::new();
    for node in &model.nodes {
        let on = node.parent.and_then(|parent| stands.get(parent));
        let here = on.unwrap_or(&Stands::HERE).carried(&node.local_transform);
        stands.push(here);
        for primitive in &node.primitives {
            let material = primitive.material.filter(|it| *it < plain);
            let mesh = parts.entry(material.unwrap_or(plain)).or_default();
            add(mesh, &primitive.mesh, &here);
        }
    }
    parts.retain(|_, mesh| !mesh.indices.is_empty());
    let mut lowest = Vec3::splat(f32::INFINITY);
    let mut highest = Vec3::splat(f32::NEG_INFINITY);
    let corners = parts.values().flat_map(|mesh| &mesh.positions);
    for corner in corners {
        if corner
            .iter()
            .any(|it| !it.is_finite() || it.abs() > REACH_M)
        {
            return Err(format!("it reaches further than {REACH_M} metres"));
        }
        let corner = Vec3::from_array(*corner);
        lowest = lowest.min(corner);
        highest = highest.max(corner);
    }
    if parts.is_empty() {
        return Err("there are no triangles in it".to_owned());
    }
    let mut materials = model.materials;
    materials.push(ModelMaterial {
        desc: MaterialDesc {
            roughness: 0.8,
            ..MaterialDesc::default()
        },
        ..ModelMaterial::default()
    });
    for material in &mut materials {
        let glow = &mut material.desc.emissive;
        *glow = glow.map(|light| (light * GLOW_CD_M2).clamp(0.0, MOST_GLOW_CD_M2));
    }
    Ok(Ready {
        parts: (parts.into_iter())
            .map(|(material, mesh)| FilePart { mesh, material })
            .collect(),
        materials,
        textures: model.textures,
        lowest,
        highest,
        is_picture: false,
    })
}

/// How brightly a lit picture shines, in candela per square metre.
pub(crate) const PICTURE_GLOW: [f32; 3] = [GLOW_CD_M2; 3];

/// Where a skin is on the model it is part of.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Worn {
    pub(crate) at: Vec3,
    pub(crate) rotation: Quat,
    pub(crate) scale: Vec3,
}

/// What is left of each part of a file on a model that has lost some of its
/// pieces. A triangle belongs to the piece nearest its middle and goes with
/// it. A part of which nothing is left is an empty mesh.
pub(crate) fn left_of(
    ready: &Ready,
    worn: Worn,
    pieces: &[Piece],
    lost: &BTreeSet<u32>,
) -> Vec<MeshData> {
    let solids: Vec<(bool, Solid)> = (0..)
        .zip(pieces)
        .map(|(number, piece)| (lost.contains(&number), Solid::of(piece)))
        .collect();
    let is_left = |mesh: &MeshData, triangle: &[u32]| {
        let corners = triangle
            .iter()
            .filter_map(|it| mesh.positions.get(*it as usize));
        let middle = corners.fold(Vec3::ZERO, |sum, it| sum + Vec3::from_array(*it)) / 3.0;
        let middle = worn.at + worn.rotation.rotate(middle.mul_elements(worn.scale));
        let away = |solid: &Solid| (solid.nearest(middle) - middle).length_squared();
        let nearest = (solids.iter()).min_by(|(_, a), (_, b)| away(a).total_cmp(&away(b)));
        nearest.is_none_or(|(is_lost, _)| !is_lost)
    };
    let part = |part: &FilePart| {
        let from = &part.mesh;
        let mut left = MeshData::default();
        let mut known: BTreeMap<u32, u32> = BTreeMap::new();
        let triangles = from.indices.as_chunks::<3>().0.iter();
        for corner in triangles.filter(|it| is_left(from, &it[..])).flatten() {
            let number = *known.entry(*corner).or_insert_with(|| {
                let at = *corner as usize;
                left.positions.extend(from.positions.get(at));
                left.normals.extend(from.normals.get(at));
                left.uvs.extend(from.uvs.get(at));
                left.colors.extend(from.colors.get(at));
                left.positions.len() as u32 - 1
            });
            left.indices.push(number);
        }
        left
    };
    ready.parts.iter().map(part).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_math::{DVec3, Transform};
    use ow_port_models::{ModelNode, ModelPrimitive};
    use ow_port_render::TextureFormat;

    fn triangle(normals: Vec<[f32; 3]>) -> MeshData {
        MeshData {
            positions: vec![[0.0; 3], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]],
            normals,
            indices: vec![0, 1, 2],
            ..MeshData::default()
        }
    }

    fn node(parent: Option<usize>, scale: Vec3, normals: Vec<[f32; 3]>) -> ModelNode {
        ModelNode {
            parent,
            local_transform: Transform {
                translation: DVec3::new(0.0, 2.0, 0.0),
                rotation: Quat::IDENTITY,
                scale,
            },
            primitives: vec![ModelPrimitive {
                mesh: triangle(normals),
                ..ModelPrimitive::default()
            }],
            ..ModelNode::default()
        }
    }

    /// Which way a triangle of a mesh looks by the order of its corners.
    fn looks(mesh: &MeshData, triangle: usize) -> Vec3 {
        let corner = |which: usize| {
            let at = mesh.indices[triangle * 3 + which] as usize;
            Vec3::from_array(mesh.positions[at])
        };
        let (a, b, c) = (corner(0), corner(1), corner(2));
        (b - a).cross(c - a).normalize_or(Vec3::ZERO)
    }

    #[test]
    fn nodes_become_one_mesh_that_looks_the_right_way() {
        let along_z = vec![[0.0, 0.0, 1.0]; 3];
        for normals in [along_z, Vec::new()] {
            let model = ModelData {
                nodes: vec![
                    node(None, Vec3::ONE, normals.clone()),
                    // A mirror image that is twice as high.
                    node(Some(0), Vec3::new(-1.0, 2.0, 1.0), normals),
                ],
                ..ModelData::default()
            };
            let ready = flattened(model).unwrap();
            let [part] = ready.parts.as_slice() else {
                panic!("{} parts", ready.parts.len());
            };
            assert_eq!((ready.triangles(), ready.vertices()), (2, 6));
            assert_eq!(ready.lowest, Vec3::new(-1.0, 2.0, 0.0));
            assert_eq!(ready.highest, Vec3::new(1.0, 6.0, 0.0));
            for triangle in 0..2 {
                assert_eq!(looks(&part.mesh, triangle), Vec3::Z);
            }
            assert!(part.mesh.normals.iter().all(|it| *it == [0.0, 0.0, 1.0]));
            part.mesh.validate().unwrap();
        }
    }

    #[test]
    fn what_has_nothing_to_draw_or_no_end_is_refused() {
        assert!(flattened(ModelData::default()).is_err());
        let huge = Vec3::splat(1.0e6);
        for scale in [huge, Vec3::splat(f32::INFINITY)] {
            let model = ModelData {
                nodes: vec![node(None, scale, Vec::new())],
                ..ModelData::default()
            };
            assert!(flattened(model).is_err());
        }
    }

    #[test]
    fn a_picture_is_the_right_way_round_from_the_front() {
        let ready = framed(TextureData {
            width: 1,
            height: 1,
            format: TextureFormat::Rgba8Srgb,
            pixels: vec![1, 2, 3, 0],
            repeat: false,
        });
        let mesh = &ready.parts[0].mesh;
        assert_eq!(looks(mesh, 0), -Vec3::Z);
        assert_eq!(looks(mesh, 1), -Vec3::Z);
        // Who looks at the front has +X on the left.
        assert_eq!(mesh.positions[0], [0.5, 0.5, 0.0]);
        assert_eq!(mesh.uvs[0], [0.0, 0.0]);
        assert!(ready.materials[0].desc.alpha_cutoff > 0.0);
    }

    #[test]
    fn what_is_nearest_a_lost_piece_goes_with_it() {
        let ready = flattened(ModelData {
            nodes: vec![
                node(None, Vec3::ONE, Vec::new()),
                node(Some(0), Vec3::ONE, Vec::new()),
            ],
            ..ModelData::default()
        })
        .unwrap();
        let block = |y: f32| Piece::block(Vec3::new(0.0, y, 0.0), Vec3::ONE, [1.0; 4]);
        // It is worn half as large.
        let pieces = [block(1.0), block(2.0)];
        let worn = Worn {
            at: Vec3::ZERO,
            rotation: Quat::IDENTITY,
            scale: Vec3::splat(0.5),
        };
        let left = |lost: &[u32]| {
            let lost = lost.iter().copied().collect();
            let meshes = left_of(&ready, worn, &pieces, &lost);
            meshes[0].indices.len() / 3
        };
        assert_eq!((left(&[]), left(&[1]), left(&[0, 1])), (2, 1, 0));
    }
}
