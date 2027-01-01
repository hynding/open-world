//! Characters that mods bring, bent as people are.
//!
//! A file shows somebody with their arms out, looking along +Z or -Z, as large as whoever made
//! it liked. Here it is made ready once: each vertex is put where it is at rest, tied to the
//! joints that [`Frames`] has, and as large as its legs have to be to walk in step with the
//! ground. Then a pose of anybody's bends it. The arms and the legs keep the lengths they have
//! in the file, and reach for where the hands and feet of an ordinary person are.

use super::form::eased;
use super::mesh::{ANKLE_M, FOREARM_M, SHIN_M, THIGH_M};
use super::pose::{Frames, Joint};
use crate::stands::Stands;
use ow_math::{Quat, Transform, Vec3};
use ow_port_models::{HumanBone as H, ModelData, ModelMaterial};
use ow_port_render::{MeshBones, MeshData, TextureData};
use std::collections::BTreeMap;

/// How many bones one is bent with.
const BONES: usize = 13;
/// How high the hips of an ordinary person are, and how tall a character may be drawn, in
/// metres. One with short legs and a large head comes out with its hips lower.
const HIPS_UP_M: f32 = THIGH_M + SHIN_M + ANKLE_M;
const TALLEST_M: f32 = 2.1;
/// How large and how small one may be in its file, in metres from the soles to the hips.
const HIPS_UP_IN_FILE_M: std::ops::RangeInclusive<f32> = 0.01..=1_000.0;
/// How far anything of one may be from its hips, in metres.
const REACH_M: f32 = 4.0;
/// How much of the way to where an elbow or a knee points is given to a limb that is straight.
const BENDS_ANYWAY: f32 = 0.02;
/// Nothing of somebody shines like metal or wet stone.
const LEAST_ROUGH: f32 = 0.75;

const HIPS: usize = 0;
const CHEST: usize = 1;
const HEAD: usize = 2;
const UPPER_ARM: usize = 3;
const FOREARM: usize = 5;
const THIGH: usize = 7;
const SHIN: usize = 9;
const FOOT: usize = 11;

/// The bone that goes with one of a file.
fn bone_of(bone: H) -> usize {
    match bone {
        H::Hips => HIPS,
        H::Spine | H::Chest | H::UpperChest | H::LeftShoulder | H::RightShoulder => CHEST,
        H::Neck | H::Head => HEAD,
        H::LeftUpperArm => UPPER_ARM,
        H::RightUpperArm => UPPER_ARM + 1,
        H::LeftLowerArm | H::LeftHand => FOREARM,
        H::RightLowerArm | H::RightHand => FOREARM + 1,
        H::LeftUpperLeg => THIGH,
        H::RightUpperLeg => THIGH + 1,
        H::LeftLowerLeg => SHIN,
        H::RightLowerLeg => SHIN + 1,
        H::LeftFoot => FOOT,
        H::RightFoot => FOOT + 1,
    }
}

/// Where the joints of a character are at rest, and how it is bent by them.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Fit {
    /// Where each bone turns, from between the hip joints, in metres.
    joints: [Vec3; BONES],
    /// What turns each limb from how it is at rest to hanging straight down.
    hangs: [Quat; BONES],
    wrists: [Vec3; 2],
    /// How high the ankles are over the soles, in metres.
    ankle_m: f32,
    /// How high the hips are, as a share of how high those of others are.
    hips_share: f32,
}

/// Part of a character that is drawn with one material.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct FigurePart {
    /// It at rest, looking along -Z, from between its hip joints, in metres for somebody 1.8 m
    /// tall.
    pub(crate) mesh: MeshData,
    pub(crate) bones: MeshBones,
    /// Its material, by its number in [`Figure::materials`].
    pub(crate) material: usize,
}

/// A character, ready to be drawn.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Figure {
    pub(crate) parts: Vec<FigurePart>,
    pub(crate) materials: Vec<ModelMaterial>,
    pub(crate) textures: Vec<TextureData>,
    pub(crate) fit: Fit,
    /// How tall it is drawn, in metres, for somebody 1.8 m tall.
    pub(crate) height_m: f32,
}

/// The same seen from the other side: half a turn about Y.
fn turned_about(at: Vec3) -> Vec3 {
    Vec3::new(-at.x, at.y, -at.z)
}

/// The mesh of one material while it is put together.
#[derive(Default)]
struct Making {
    mesh: MeshData,
    shares: Vec<[f32; BONES]>,
}

impl Figure {
    /// How many corners it is drawn with.
    pub(crate) fn vertices(&self) -> usize {
        let parts = self.parts.iter();
        parts.map(|part| part.mesh.positions.len()).sum()
    }

    /// How much its pictures take, in bytes.
    pub(crate) fn texture_bytes(&self) -> usize {
        self.textures.iter().map(|it| it.pixels.len()).sum()
    }

    /// Makes the character of a file ready.
    pub(crate) fn of(model: ModelData) -> Result<Self, String> {
        let Some(character) = &model.character else {
            return Err("there is no character in it".to_owned());
        };
        let faces = |at: Vec3| {
            if character.looks_along_minus_z {
                at
            } else {
                turned_about(at)
            }
        };
        // Where each node is, and which bone it goes with: its own, or that of what it is on.
        let mut stands: Vec<Stands> = Vec::with_capacity(model.nodes.len());
        let mut bone: Vec<usize> = Vec::with_capacity(model.nodes.len());
        let own: BTreeMap<usize, usize> = (character.bones.iter())
            .map(|(human, node)| (*node, bone_of(*human)))
            .collect();
        for (number, node) in model.nodes.iter().enumerate() {
            let parent = node.parent.and_then(|at| stands.get(at));
            let here = parent
                .unwrap_or(&Stands::HERE)
                .carried(&node.local_transform);
            let on = node.parent.and_then(|at| bone.get(at)).copied();
            stands.push(here);
            bone.push(own.get(&number).copied().or(on).unwrap_or(HIPS));
        }
        let joint = |human: H| {
            let node = character.node(human)?;
            Some(faces(stands.get(node)?.at))
        };
        let needed = |human: H| {
            let why = || format!("it has no {}", human.word());
            joint(human).ok_or_else(why)
        };
        let hips = [needed(H::LeftUpperLeg)?, needed(H::RightUpperLeg)?];
        let origin = (hips[0] + hips[1]) * 0.5;

        let plain = model.materials.len();
        let mut parts: BTreeMap<usize, Making> = BTreeMap::new();
        for (number, node) in model.nodes.iter().enumerate() {
            let here = stands.get(number).copied().unwrap_or(Stands::HERE);
            let with_node = bone.get(number).copied().unwrap_or(HIPS);
            // Where each bone of the skin has a vertex, and which of these bones it goes with.
            let skin: Vec<(Stands, usize)> = node
                .skin
                .and_then(|at| model.skins.get(at))
                .map(|skin| {
                    let bones = skin.bones.iter().filter_map(|it| {
                        let from_mesh = Stands::of_matrix(&it.from_mesh);
                        let to = stands.get(it.node)?.then(&from_mesh);
                        Some((to, bone.get(it.node).copied()?))
                    });
                    bones.collect()
                })
                .unwrap_or_default();
            for primitive in &node.primitives {
                let material = primitive.material.filter(|it| *it < plain).unwrap_or(plain);
                let making = parts.entry(material).or_default();
                let tied = primitive.bones.as_ref().filter(|_| !skin.is_empty());
                let first = making.mesh.positions.len() as u32;
                let mesh = &primitive.mesh;
                let has_normals = !mesh.normals.is_empty();
                for (vertex, at) in mesh.positions.iter().enumerate() {
                    let at = Vec3::from_array(*at);
                    let normal = mesh.normals.get(vertex).map(|it| Vec3::from_array(*it));
                    let normal = normal.unwrap_or(Vec3::Y);
                    let mut shares = [0.0; BONES];
                    let mut rest = (Vec3::ZERO, Vec3::ZERO);
                    let mut tie = |to: &Stands, bone: usize, share: f32| {
                        rest.0 += to.point(at) * share;
                        rest.1 += to.normal(normal) * share;
                        if let Some(own) = shares.get_mut(bone) {
                            *own += share;
                        }
                    };
                    let ties = tied
                        .and_then(|tied| Some((tied.bones.get(vertex)?, tied.shares.get(vertex)?)));
                    match ties {
                        Some((bones, its)) => {
                            for (bone, share) in bones.iter().zip(its) {
                                if let Some((to, bone)) = skin.get(usize::from(*bone))
                                    && *share > 0.0
                                {
                                    tie(to, *bone, *share);
                                }
                            }
                        }
                        None => tie(&here, with_node, 1.0),
                    }
                    let to = &mut making.mesh;
                    to.positions.push((faces(rest.0) - origin).to_array());
                    let normal = faces(rest.1).normalize_or(Vec3::Y);
                    to.normals.push(normal.to_array());
                    to.uvs
                        .push(mesh.uvs.get(vertex).copied().unwrap_or_default());
                    let color = mesh.colors.get(vertex).copied().unwrap_or([1.0; 4]);
                    to.colors.push(color);
                    making.shares.push(shares);
                }
                let order = mesh.indices.iter().map(|it| first + it);
                let begins = making.mesh.indices.len();
                making.mesh.indices.extend(order);
                if tied.is_none() && here.is_mirrored() {
                    let own = making.mesh.indices.get_mut(begins..).unwrap_or_default();
                    for triangle in own.as_chunks_mut::<3>().0 {
                        triangle.swap(1, 2);
                    }
                }
                if !has_normals {
                    smooth(&mut making.mesh, begins);
                }
            }
        }
        parts.retain(|_, making| !making.mesh.indices.is_empty());
        let heights = (parts.values()).flat_map(|it| it.mesh.positions.iter().map(|at| at[1]));
        let (lowest, highest) = heights.fold((f32::MAX, f32::MIN), |(low, high), up| {
            (low.min(up), high.max(up))
        });
        if parts.is_empty() || !HIPS_UP_IN_FILE_M.contains(&-lowest) {
            return Err("its hips are not over its feet".to_owned());
        }
        let scale = (HIPS_UP_M / -lowest).min(TALLEST_M / (highest - lowest));
        for making in parts.values_mut() {
            for at in &mut making.mesh.positions {
                *at = at.map(|it| it * scale);
                if !at.iter().all(|it| it.abs() < REACH_M) {
                    return Err("it reaches too far from its hips".to_owned());
                }
            }
        }

        let rest = |human: H| needed(human).map(|at| (at - origin) * scale);
        let neck = joint(H::Neck).map(|at| (at - origin) * scale);
        let both = |left: H, right: H| Ok::<_, String>([rest(left)?, rest(right)?]);
        let arms = both(H::LeftUpperArm, H::RightUpperArm)?;
        let elbows = both(H::LeftLowerArm, H::RightLowerArm)?;
        let wrists = both(H::LeftHand, H::RightHand)?;
        let thighs = both(H::LeftUpperLeg, H::RightUpperLeg)?;
        let knees = both(H::LeftLowerLeg, H::RightLowerLeg)?;
        let ankles = both(H::LeftFoot, H::RightFoot)?;
        let neck = neck.map_or_else(|| rest(H::Head), Ok)?;
        let mut hangs = [Quat::IDENTITY; BONES];
        for side in 0..2 {
            for (bone, from, to) in [
                (UPPER_ARM, arms, elbows),
                (FOREARM, elbows, wrists),
                (THIGH, thighs, knees),
                (SHIN, knees, ankles),
            ] {
                let (Some(from), Some(to)) = (from.get(side), to.get(side)) else {
                    continue;
                };
                if let Some(hang) = hangs.get_mut(bone + side) {
                    *hang = Quat::between(*to - *from, -Vec3::Y);
                }
            }
        }
        let [l_arm, r_arm] = arms;
        let [l_elbow, r_elbow] = elbows;
        let [l_hip, r_hip] = thighs;
        let [l_knee, r_knee] = knees;
        let [l_ankle, r_ankle] = ankles;
        let fit = Fit {
            joints: [
                Vec3::ZERO,
                Vec3::ZERO,
                neck,
                l_arm,
                r_arm,
                l_elbow,
                r_elbow,
                l_hip,
                r_hip,
                l_knee,
                r_knee,
                l_ankle,
                r_ankle,
            ],
            hangs,
            wrists,
            ankle_m: ((l_ankle.y + r_ankle.y) * 0.5 - lowest * scale).max(0.0),
            hips_share: -lowest * scale / HIPS_UP_M,
        };
        if !fit
            .joints
            .iter()
            .chain(&fit.wrists)
            .all(|at| at.is_finite())
        {
            return Err("its bones are nowhere".to_owned());
        }

        let mut materials = model.materials;
        materials.push(ModelMaterial::default());
        for material in &mut materials {
            let desc = &mut material.desc;
            desc.unlit = false;
            desc.metallic = 0.0;
            desc.roughness = desc.roughness.max(LEAST_ROUGH);
            desc.emissive = [0.0; 3];
            material.emissive_texture = None;
        }
        Ok(Self {
            parts: (parts.into_iter())
                .map(|(material, making)| FigurePart {
                    bones: tied(&making.shares),
                    mesh: making.mesh,
                    material,
                })
                .collect(),
            materials,
            textures: model.textures,
            fit,
            height_m: (highest - lowest) * scale,
        })
    }
}

/// Gives the corners of the triangles from a place on the normals of those they are part of.
fn smooth(mesh: &mut MeshData, begins: usize) {
    let order = mesh.indices.get(begins..).unwrap_or_default();
    let mut sums: BTreeMap<u32, Vec3> = BTreeMap::new();
    for triangle in order.as_chunks::<3>().0 {
        let [a, b, c] = triangle.map(|it| {
            let at = mesh.positions.get(it as usize).copied();
            Vec3::from_array(at.unwrap_or_default())
        });
        let normal = (b - a).cross(c - a);
        for corner in triangle {
            *sums.entry(*corner).or_insert(Vec3::ZERO) += normal;
        }
    }
    for (corner, sum) in sums {
        if let Some(normal) = mesh.normals.get_mut(corner as usize) {
            *normal = sum.normalize_or(Vec3::Y).to_array();
        }
    }
}

/// Ties each vertex to the four bones it goes with most.
fn tied(shares: &[[f32; BONES]]) -> MeshBones {
    let mut made = MeshBones {
        count: BONES,
        bones: Vec::with_capacity(shares.len()),
        shares: Vec::with_capacity(shares.len()),
    };
    for own in shares {
        let mut most: Vec<(u8, f32)> = (0..).zip(own.iter().copied()).collect();
        most.sort_by(|(_, a), (_, b)| b.total_cmp(a));
        most.truncate(4);
        let sum: f32 = most.iter().map(|(_, share)| share).sum();
        let (mut bones, mut parts) = ([HIPS as u8; 4], [1.0, 0.0, 0.0, 0.0]);
        if sum > 1e-4 && sum.is_finite() {
            for ((bone, part), (its, share)) in bones.iter_mut().zip(&mut parts).zip(most) {
                (*bone, *part) = (its, share / sum);
            }
        }
        made.bones.push(bones);
        made.shares.push(parts);
    }
    made
}

/// Where the joint and the end of a limb come to that reaches from one place toward another.
/// The joint points along `bends`.
fn reaching(from: Vec3, to: Vec3, (upper_m, lower_m): (f32, f32), bends: Vec3) -> (Vec3, Vec3) {
    let along = (to - from).normalize_or(-Vec3::Y);
    let least = (upper_m - lower_m).abs() + 1e-4;
    let far = (to - from)
        .length()
        .clamp(least, (upper_m + lower_m - 1e-4).max(least));
    let cos = (upper_m * upper_m + far * far - lower_m * lower_m) / (2.0 * upper_m * far).max(1e-6);
    let cos = cos.clamp(-1.0, 1.0);
    let aside = bends - along * bends.dot(along);
    let aside = aside.normalize_or(along.any_orthonormal());
    let joint = from + (along * cos + aside * (1.0 - cos * cos).sqrt()) * upper_m;
    (joint, from + along * far)
}

impl Fit {
    fn joint(&self, bone: usize) -> Vec3 {
        self.joints.get(bone).copied().unwrap_or(Vec3::ZERO)
    }

    /// What takes each bone from rest to where a pose has it, in metres for somebody 1.8 m
    /// tall, from between their feet.
    pub(crate) fn bent(&self, frames: &Frames) -> Vec<Transform> {
        let mut bent = vec![Transform::default(); BONES];
        let mut put = |bone: usize, at: Vec3, turned: Quat| {
            if let Some(own) = bent.get_mut(bone) {
                let rest = self.joint(bone);
                *own = Transform {
                    translation: (at - turned.rotate(rest)).as_dvec3(),
                    rotation: turned.normalize(),
                    scale: Vec3::splat(1.0),
                };
            }
        };
        let (hips, hips_turned) = frames.at(Joint::Hips);
        let (_, trunk) = frames.at(Joint::Chest);
        // Somebody with short legs stands lower, but sits as high as others.
        let ankles = [0, 1].map(|side| frames.at(Joint::Ankle(side)).0.y);
        let stands = (hips.y - ankles[0].min(ankles[1])) / (THIGH_M + SHIN_M);
        let stands = eased((stands - 0.5) / 0.4);
        let lower = HIPS_UP_M * (1.0 - self.hips_share) * stands;
        let hips = hips - Vec3::Y * lower;
        put(HIPS, hips, hips_turned);
        put(CHEST, hips, trunk);
        let (_, looks) = frames.at(Joint::Neck);
        put(HEAD, hips + trunk.rotate(self.joint(HEAD)), looks);
        for side in 0..2 {
            let limbs = [
                (
                    (UPPER_ARM, FOREARM),
                    (Joint::Shoulder(side), Joint::Elbow(side)),
                    self.wrists.get(side).copied().unwrap_or(Vec3::ZERO),
                    hips + trunk.rotate(self.joint(UPPER_ARM + side)),
                ),
                (
                    (THIGH, SHIN),
                    (Joint::Hip(side), Joint::Knee(side)),
                    self.joint(FOOT + side),
                    hips + hips_turned.rotate(self.joint(THIGH + side)),
                ),
            ];
            for ((upper, lower), (from_joint, mid_joint), end, from) in limbs {
                let is_arm = upper == UPPER_ARM;
                let ((its_from, its_upper), (its_mid, its_lower)) =
                    (frames.at(from_joint), frames.at(mid_joint));
                let to = if is_arm {
                    its_mid + its_lower.rotate(Vec3::new(0.0, -FOREARM_M, 0.0))
                } else {
                    let (ankle, foot) = frames.at(Joint::Ankle(side));
                    ankle + foot.rotate(Vec3::Y * (self.ankle_m - ANKLE_M))
                };
                let (rest_from, rest_mid) = (self.joint(upper + side), self.joint(lower + side));
                let long = ((rest_mid - rest_from).length(), (end - rest_mid).length());
                // An elbow points back and a knee ahead.
                let points = its_upper.rotate(if is_arm { Vec3::Z } else { -Vec3::Z });
                let bends = its_mid - its_from + points * BENDS_ANYWAY;
                let (mid, reached) = reaching(from, to, long, bends);
                let turned = |its: Quat, way: Vec3, bone: usize| {
                    let hang = self.hangs.get(bone + side).copied().unwrap_or_default();
                    Quat::between(its.rotate(-Vec3::Y), way) * its * hang
                };
                put(upper + side, from, turned(its_upper, mid - from, upper));
                put(lower + side, mid, turned(its_lower, reached - mid, lower));
                if !is_arm {
                    let (_, foot) = frames.at(Joint::Ankle(side));
                    put(FOOT + side, reached, foot);
                }
            }
        }
        bent
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::body::Pose;
    use ow_math::DVec3;
    use ow_port_models::{
        CharacterNotes, ModelCharacter, ModelNode, ModelPrimitive, ModelSkin, SkinBone, VertexBones,
    };

    /// Somebody with arms out, twice as large as life, each bone of whom has a small triangle.
    pub(crate) fn somebody(looks_along_minus_z: bool, legs: f32) -> ModelData {
        let side = if looks_along_minus_z { -1.0 } else { 1.0 };
        let of = |bone: H| {
            let left = match bone.word() {
                word if word.starts_with("left") => side,
                word if word.starts_with("right") => -side,
                _ => 0.0,
            };
            let (out, up) = match bone {
                H::Hips => (0.0, 0.0),
                H::Spine => (0.0, 0.1),
                H::Chest => (0.0, 0.25),
                H::UpperChest => (0.0, 0.4),
                H::Neck => (0.0, 0.6),
                H::Head => (0.0, 0.7),
                H::LeftShoulder | H::RightShoulder => (0.05, 0.5),
                H::LeftUpperArm | H::RightUpperArm => (0.18, 0.5),
                H::LeftLowerArm | H::RightLowerArm => (0.45, 0.5),
                H::LeftHand | H::RightHand => (0.7, 0.5),
                H::LeftUpperLeg | H::RightUpperLeg => (0.1, 0.0),
                H::LeftLowerLeg | H::RightLowerLeg => (0.1, -0.4 * legs),
                H::LeftFoot | H::RightFoot => (0.1, -0.8 * legs),
            };
            Vec3::new(out * left, up, 0.0) * 2.0
        };
        let hips = Vec3::new(0.3, 1.9, 0.0);
        // Each on the hips, and a last one that is the mesh.
        let mut nodes: Vec<ModelNode> = (H::ALL.iter())
            .map(|bone| ModelNode {
                name: bone.word().to_owned(),
                parent: (*bone != H::Hips).then_some(0),
                local_transform: Transform::from_translation(
                    (of(*bone) + if *bone == H::Hips { hips } else { Vec3::ZERO }).as_dvec3(),
                ),
                ..ModelNode::default()
            })
            .collect();
        let mut mesh = MeshData::default();
        let mut ties = VertexBones::default();
        for (number, bone) in H::ALL.iter().enumerate() {
            let at = of(*bone);
            // The soles are under the ankles.
            let down = if bone_of(*bone) >= FOOT { -0.2 } else { 0.0 };
            for (x, y) in [(0.0, down), (0.02, 0.0), (0.0, 0.02)] {
                mesh.positions.push([at.x + x, at.y + y, 0.0]);
                mesh.normals.push([0.0, 0.0, 1.0]);
                mesh.indices.push(mesh.indices.len() as u32);
                ties.bones.push([number as u16, 0, 0, 0]);
                ties.shares.push([1.0, 0.0, 0.0, 0.0]);
            }
        }
        nodes.push(ModelNode {
            primitives: vec![ModelPrimitive {
                mesh,
                bones: Some(ties),
                material: None,
            }],
            skin: Some(0),
            ..ModelNode::default()
        });
        let column = |x: f32, y: f32, z: f32, w: f32| [x, y, z, w];
        let skin = (H::ALL.iter().enumerate())
            .map(|(node, bone)| {
                let at = -of(*bone);
                SkinBone {
                    node,
                    from_mesh: [
                        column(1.0, 0.0, 0.0, 0.0),
                        column(0.0, 1.0, 0.0, 0.0),
                        column(0.0, 0.0, 1.0, 0.0),
                        column(at.x, at.y, at.z, 1.0),
                    ],
                }
            })
            .collect();
        ModelData {
            nodes,
            skins: vec![ModelSkin { bones: skin }],
            character: Some(ModelCharacter {
                bones: (H::ALL.iter().copied().zip(0..)).collect(),
                looks_along_minus_z,
                notes: CharacterNotes::default(),
            }),
            ..ModelData::default()
        }
    }

    /// Where the first corner of each bone of the file is in a pose.
    fn corners(figure: &Figure, pose: &Pose) -> BTreeMap<H, Vec3> {
        let bent = figure.fit.bent(&Frames::of(pose));
        let part = &figure.parts[0];
        part.bones.validate(&part.mesh).unwrap();
        let of = |(number, bone): (usize, &H)| {
            let vertex = number * 3 + 1;
            let at = Vec3::from_array(part.mesh.positions[vertex]);
            let its = (part.bones.bones[vertex].iter()).zip(part.bones.shares[vertex]);
            let moved = its.fold(DVec3::ZERO, |sum, (bone, share)| {
                sum + bent[usize::from(*bone)].transform_point(at) * f64::from(share)
            });
            (*bone, moved.as_vec3())
        };
        H::ALL.iter().enumerate().map(of).collect()
    }

    #[test]
    fn a_character_stands_and_walks_as_people_do() {
        for looks_along_minus_z in [false, true] {
            let figure = Figure::of(somebody(looks_along_minus_z, 1.0)).unwrap();
            assert!((1.5..1.9).contains(&figure.height_m), "{}", figure.height_m);
            let at = corners(&figure, &Pose::default());
            // Its left is at -X, for it looks along -Z now, and its arms hang.
            let (shoulder, hand) = (at[&H::LeftUpperArm], at[&H::LeftHand]);
            assert!(shoulder.x < -0.1 && hand.x < -0.1, "{at:?}");
            assert!((shoulder.y - hand.y - 0.52 * 0.94).abs() < 0.06, "{at:?}");
            assert!(at[&H::RightFoot].x > 0.05 && at[&H::RightFoot].y.abs() < 0.2);
            assert!((at[&H::Hips].y - HIPS_UP_M).abs() < 0.03);
            // Feet and hands go where those of others go.
            for (speed_m_s, turns_rad) in [(1.4, 0.3), (1.4, 2.0), (4.0, 1.0)] {
                let pose = Pose::walking(speed_m_s, turns_rad);
                let at = corners(&figure, &pose);
                let frames = Frames::of(&pose);
                for (side, foot) in [H::LeftFoot, H::RightFoot].into_iter().enumerate() {
                    let (ankle, _) = frames.at(Joint::Ankle(side));
                    assert!(at[&foot].distance(ankle) < 0.12, "{at:?} {ankle:?}");
                }
                let hand = frames.hand();
                assert!(at[&H::RightHand].distance(hand) < 0.25, "{at:?} {hand:?}");
            }
        }
    }

    #[test]
    fn short_legs_reach_the_ground() {
        let figure = Figure::of(somebody(true, 0.25)).unwrap();
        assert!(figure.fit.hips_share < 0.7 && figure.height_m <= TALLEST_M + 0.01);
        let at = corners(&figure, &Pose::default());
        assert!((0.0..0.35).contains(&at[&H::LeftFoot].y), "{at:?}");
        assert!(at[&H::Head].y < TALLEST_M);
    }

    #[test]
    fn what_is_nobody_is_refused() {
        assert!(Figure::of(ModelData::default()).is_err());
        let spoiled: [fn(&mut ModelData); 5] = [
            |it| it.character = None,
            |it| it.nodes.last_mut().unwrap().primitives.clear(),
            |it| it.nodes[0].local_transform.scale = Vec3::ZERO,
            |it| it.nodes[5].local_transform.translation.x = f64::NAN,
            |it| {
                let character = it.character.as_mut().unwrap();
                character.bones.retain(|(bone, _)| *bone != H::LeftFoot);
            },
        ];
        for (number, spoil) in spoiled.into_iter().enumerate() {
            let mut bad = somebody(true, 1.0);
            spoil(&mut bad);
            assert!(Figure::of(bad).is_err(), "{number}");
        }
    }
}
