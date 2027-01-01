//! What was taken in, cut into parts that one model of a mod can hold.

use ow_math::{DVec3, Vec3};
use ow_port_models::{ModelData, ModelMaterial, ModelNode, ModelPrimitive};
use ow_port_render::{MeshData, TextureData};
use std::collections::BTreeMap;

/// The narrowest a part is that there has to be more than one of, in metres, and how much wider
/// parts become each time there are too many.
const NARROWEST_M: f64 = 25.0;
const WIDER: f64 = 1.25;
/// The widest a part may be for a model to hold it, in metres: one reaches 100 m from its foot.
const WIDEST_M: f64 = 120.0;
/// A flat thing is put this far from straight up and down when nothing else says.
const UP: [f32; 3] = [0.0, 1.0, 0.0];

/// A triangle of something taken in.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Corner {
    pub(crate) at: DVec3,
    normal: Option<Vec3>,
    uv: Option<[f32; 2]>,
    color: Option<[f32; 4]>,
}

/// The triangles of one thing that have one material.
type Triangles = Vec<(Option<usize>, [Corner; 3])>;

/// Something of its own among what was taken in, such as a building.
#[derive(Debug, Clone, Default)]
pub(crate) struct Thing {
    pub(crate) name: String,
    pub(crate) triangles: Triangles,
}

/// The lowest and the highest corner of some triangles along each axis, in metres.
fn bounds(triangles: &Triangles) -> Option<(DVec3, DVec3)> {
    let corners = triangles.iter().flat_map(|(_, corners)| corners);
    let corners = corners.map(|corner| (corner.at, corner.at));
    corners.reduce(|(low, high), (at, _)| (low.min(at), high.max(at)))
}

/// Where a node is: what its axes and its origin are in the whole model.
#[derive(Clone, Copy)]
struct Stands {
    axes: [DVec3; 3],
    at: DVec3,
}

impl Stands {
    fn direction(&self, along: DVec3) -> DVec3 {
        let [x, y, z] = self.axes;
        x * along.x + y * along.y + z * along.z
    }

    fn carried(&self, node: &ModelNode) -> Self {
        let on = &node.local_transform;
        let axis =
            |axis: Vec3, long: f32| self.direction((on.rotation.rotate(axis) * long).as_dvec3());
        Self {
            axes: [
                axis(Vec3::X, on.scale.x),
                axis(Vec3::Y, on.scale.y),
                axis(Vec3::Z, on.scale.z),
            ],
            at: self.at + self.direction(on.translation),
        }
    }

    fn normal(&self, normal: Vec3) -> Vec3 {
        let [x, y, z] = self.axes;
        let normal = normal.as_dvec3();
        let turned = y.cross(z) * normal.x + z.cross(x) * normal.y + x.cross(y) * normal.z;
        let turned = if self.is_mirrored() { -turned } else { turned };
        turned.normalize_or(DVec3::Y).as_vec3()
    }

    fn is_mirrored(&self) -> bool {
        let [x, y, z] = self.axes;
        x.cross(y).dot(z) < 0.0
    }
}

/// The things of a model: one for each node that is on no other, with all that is on it.
pub(crate) fn things_of(model: &ModelData) -> Vec<Thing> {
    let mut stands: Vec<Stands> = Vec::with_capacity(model.nodes.len());
    let mut of: Vec<usize> = Vec::with_capacity(model.nodes.len());
    let mut things: Vec<Thing> = Vec::new();
    for node in &model.nodes {
        let parent = node.parent.and_then(|at| stands.get(at)).copied();
        let here = Stands {
            axes: [DVec3::X, DVec3::Y, DVec3::Z],
            at: DVec3::ZERO,
        };
        let here = parent.unwrap_or(here).carried(node);
        let thing = node.parent.and_then(|at| of.get(at)).copied();
        let thing = thing.unwrap_or_else(|| {
            things.push(Thing {
                name: node.name.clone(),
                triangles: Vec::new(),
            });
            things.len() - 1
        });
        stands.push(here);
        of.push(thing);
        let Some(thing) = things.get_mut(thing) else {
            continue;
        };
        for primitive in &node.primitives {
            let mesh = &primitive.mesh;
            let corner = |index: u32| {
                let index = index as usize;
                let at = Vec3::from_array(*mesh.positions.get(index)?).as_dvec3();
                let normal = mesh.normals.get(index).copied().map(Vec3::from_array);
                Some(Corner {
                    at: here.at + here.direction(at),
                    normal: normal.map(|normal| here.normal(normal)),
                    uv: mesh.uvs.get(index).copied(),
                    color: mesh.colors.get(index).copied(),
                })
            };
            let (triangles, _) = mesh.indices.as_chunks::<3>();
            for [a, b, c] in triangles {
                // What is seen in a mirror runs the other way round.
                let order = if here.is_mirrored() {
                    [a, c, b]
                } else {
                    [a, b, c]
                };
                if let [Some(a), Some(b), Some(c)] = order.map(|index| corner(*index)) {
                    let corners = [a, b, c];
                    if corners.iter().all(|corner| corner.at.is_finite()) {
                        thing.triangles.push((primitive.material, corners));
                    }
                }
            }
        }
    }
    things.retain(|thing| !thing.triangles.is_empty());
    things
}

/// A part of what was taken in that becomes one model of the mod.
#[derive(Debug, Clone)]
pub(crate) struct Part {
    pub(crate) name: String,
    pub(crate) triangles: Triangles,
    /// The middle of its foot.
    pub(crate) foot: DVec3,
}

/// Puts things together into at most `most` parts, each small enough for a model. Things stay
/// whole where they are not larger than a part. `None` if there is too much of it for so many.
pub(crate) fn parts_of(things: Vec<Thing>, most: usize) -> Option<Vec<Part>> {
    let is_small = |thing: &Thing| {
        bounds(&thing.triangles).is_none_or(|(low, high)| {
            let across = high - low;
            across.x.max(across.z) <= WIDEST_M
        })
    };
    if things.len() <= most && things.iter().all(is_small) {
        return Some(things.into_iter().filter_map(part_of).collect());
    }
    let mut wide_m = NARROWEST_M;
    while wide_m <= WIDEST_M {
        let gathered = gathered(&things, wide_m, most);
        if gathered.is_some() {
            return gathered;
        }
        wide_m *= WIDER;
    }
    gathered(&things, WIDEST_M, most)
}

/// Things gathered by the squares of a grid they stand on.
fn gathered(things: &[Thing], wide_m: f64, most: usize) -> Option<Vec<Part>> {
    let mut squares: BTreeMap<(i64, i64), Thing> = BTreeMap::new();
    let square = |at: DVec3| {
        (
            (at.x / wide_m).floor() as i64,
            (at.z / wide_m).floor() as i64,
        )
    };
    for thing in things {
        let Some((low, high)) = bounds(&thing.triangles) else {
            continue;
        };
        let across = high - low;
        let stays_whole = across.x.max(across.z) <= wide_m;
        for (material, corners) in &thing.triangles {
            let at = if stays_whole {
                (low + high) * 0.5
            } else {
                corners
                    .iter()
                    .fold(DVec3::ZERO, |sum, corner| sum + corner.at)
                    * (1.0 / 3.0)
            };
            let into = squares.entry(square(at)).or_insert_with(|| Thing {
                name: thing.name.clone(),
                triangles: Vec::new(),
            });
            into.triangles.push((*material, *corners));
        }
        if squares.len() > most {
            return None;
        }
    }
    Some(squares.into_values().filter_map(part_of).collect())
}

fn part_of(thing: Thing) -> Option<Part> {
    let (low, high) = bounds(&thing.triangles)?;
    let middle = (low + high) * 0.5;
    Some(Part {
        name: thing.name,
        triangles: thing.triangles,
        foot: DVec3::new(middle.x, low.y, middle.z),
    })
}

/// How many materials and pictures one file may have.
pub(crate) struct Most {
    pub(crate) materials: usize,
    pub(crate) textures: usize,
}

/// A part as a model of its own, by the axes of its foot, with only the materials and the
/// pictures that are on it. Also says how many materials had to go without their pictures.
pub(crate) fn model_of(part: &Part, from: &ModelData, most: &Most) -> (ModelData, usize) {
    let mut by_material: BTreeMap<Option<usize>, Vec<&[Corner; 3]>> = BTreeMap::new();
    for (material, corners) in &part.triangles {
        by_material.entry(*material).or_default().push(corners);
    }
    let mut model = ModelData::default();
    let mut textures: BTreeMap<usize, usize> = BTreeMap::new();
    let mut bare = 0;
    let mut primitives = Vec::new();
    for (material, triangles) in by_material {
        let own = material.and_then(|at| from.materials.get(at));
        let number = own.map(|own| {
            if model.materials.len() >= most.materials {
                // The last one stands for all the rest.
                return model.materials.len() - 1;
            }
            let own = own.clone();
            let mut is_bare = false;
            let mut take = |at: Option<usize>| {
                let at = at?;
                if let Some(known) = textures.get(&at) {
                    return Some(*known);
                }
                let texture: &TextureData = from.textures.get(at)?;
                if model.textures.len() >= most.textures {
                    is_bare = true;
                    return None;
                }
                model.textures.push(texture.clone());
                textures.insert(at, model.textures.len() - 1);
                Some(model.textures.len() - 1)
            };
            let taken = ModelMaterial {
                base_color_texture: take(own.base_color_texture),
                roughness_texture: take(own.roughness_texture),
                emissive_texture: take(own.emissive_texture),
                ..own
            };
            bare += usize::from(is_bare);
            model.materials.push(taken);
            model.materials.len() - 1
        });
        primitives.push(ModelPrimitive {
            mesh: mesh_of(&triangles, part.foot),
            material: number,
            bones: None,
        });
    }
    model.nodes.push(ModelNode {
        name: part.name.clone(),
        primitives,
        ..ModelNode::default()
    });
    (model, bare)
}

/// Triangles as one mesh by the axes of `foot`, in which corners that are alike are one.
fn mesh_of(triangles: &[&[Corner; 3]], foot: DVec3) -> MeshData {
    let corners = || triangles.iter().flat_map(|corners| corners.iter());
    let has_normals = corners().all(|corner| corner.normal.is_some());
    let has_uvs = corners().any(|corner| corner.uv.is_some());
    let has_colors = corners().any(|corner| corner.color.is_some());
    let mut mesh = MeshData::default();
    let mut known: BTreeMap<Vec<u32>, u32> = BTreeMap::new();
    for corners in triangles {
        let [a, b, c] = corners.each_ref().map(|corner| corner.at);
        let flat = (b - a)
            .cross(c - a)
            .as_vec3()
            .normalize_or(Vec3::from_array(UP));
        for corner in *corners {
            let position = (corner.at - foot).as_vec3().to_array();
            let normal = if has_normals {
                corner.normal.unwrap_or(flat)
            } else {
                flat
            };
            let normal = normal.to_array();
            let uv = corner.uv.unwrap_or_default();
            let color = corner.color.unwrap_or([1.0; 4]);
            let key = (position.iter().chain(&normal).chain(&uv).chain(&color))
                .map(|number| number.to_bits())
                .collect();
            let next = mesh.positions.len() as u32;
            let index = *known.entry(key).or_insert(next);
            if index == next {
                mesh.positions.push(position);
                mesh.normals.push(normal);
                if has_uvs {
                    mesh.uvs.push(uv);
                }
                if has_colors {
                    mesh.colors.push(color);
                }
            }
            mesh.indices.push(index);
        }
    }
    mesh
}
