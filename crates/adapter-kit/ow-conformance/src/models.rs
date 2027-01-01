//! Checks for the model port.

use crate::report::{Report, ensure, ensure_eq, ensure_err, must};
use ow_math::SeededRng;
use ow_port_models::{HumanBone, ModelData, ModelLimits, ModelPort, VertexBones};

/// How many spoiled copies of a good file an adapter is given.
const SPOILED: u32 = 3_000;

/// A binary glTF file with this JSON and these bytes beside it.
pub fn glb(json: &str, buffer: &[u8]) -> Vec<u8> {
    let mut json = json.as_bytes().to_vec();
    json.resize(json.len().next_multiple_of(4), b' ');
    let mut buffer = buffer.to_vec();
    buffer.resize(buffer.len().next_multiple_of(4), 0);
    let mut file = b"glTF".to_vec();
    let whole = 12 + 8 + json.len() + 8 + buffer.len();
    file.extend(2_u32.to_le_bytes());
    file.extend((whole as u32).to_le_bytes());
    for (kind, chunk) in [(b"JSON", &json), (b"BIN\0", &buffer)] {
        file.extend((chunk.len() as u32).to_le_bytes());
        file.extend(kind);
        file.extend(chunk);
    }
    file
}

/// The corners of a triangle and the order they come in.
fn triangle() -> Vec<u8> {
    let corners: [f32; 9] = [0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0, 0.0];
    let mut bytes: Vec<u8> = corners.iter().flat_map(|it| it.to_le_bytes()).collect();
    bytes.extend([0_u16, 1, 2].iter().flat_map(|it| it.to_le_bytes()));
    bytes
}

/// A red triangle drawn by two nodes, the second on the first and two metres
/// up, with some of the text put differently.
fn two_triangles(put: &[(&str, &str)]) -> Vec<u8> {
    let mut json = r#"{"asset":{"version":"2.0"},"scene":0,"scenes":[{"nodes":[0]}],
"nodes":[{"name":"base","mesh":0,"children":[1]},
{"name":"top","mesh":0,"translation":[0,2,0],"scale":[2,2,2]}],
"meshes":[{"primitives":[{"attributes":{"POSITION":0},"indices":1,"material":0}]}],
"materials":[{"pbrMetallicRoughness":{"baseColorFactor":[1,0,0,1],"roughnessFactor":0.25}}],
"accessors":[{"bufferView":0,"componentType":5126,"count":3,"type":"VEC3",
"min":[0,0,0],"max":[1,1,0]},
{"bufferView":1,"componentType":5123,"count":3,"type":"SCALAR"}],
"bufferViews":[{"buffer":0,"byteOffset":0,"byteLength":36},
{"buffer":0,"byteOffset":36,"byteLength":6}],
"buffers":[{"byteLength":44}]}"#
        .to_owned();
    for (from, to) in put {
        json = json.replacen(from, to, 1);
    }
    glb(&json, &triangle())
}

/// Says what is wrong with how the vertices of a mesh are tied to so many bones.
fn fits(tied: &VertexBones, vertices: usize, bones: usize) -> Result<(), String> {
    ensure(
        tied.bones.len() == vertices && tied.shares.len() == vertices,
        || "vertices that are tied to nothing".to_owned(),
    )?;
    ensure(
        (tied.bones.iter().flatten()).all(|bone| usize::from(*bone) < bones),
        || "a vertex tied to a bone that is not there".to_owned(),
    )?;
    let adds_up = |shares: &[f32; 4]| {
        shares.iter().all(|share| (0.0..=1.0).contains(share))
            && (shares.iter().sum::<f32>() - 1.0).abs() < 0.01
    };
    ensure(tied.shares.iter().all(adds_up), || {
        "shares that do not add up to 1".to_owned()
    })
}

/// Says what is wrong with a decoded model that the port does not allow.
pub(crate) fn sound(model: &ModelData, limits: ModelLimits) -> Result<(), String> {
    let (mut vertices, mut indices) = (0, 0);
    for (at, node) in model.nodes.iter().enumerate() {
        ensure(node.parent.is_none_or(|parent| parent < at), || {
            format!("node {at} comes before its parent")
        })?;
        for primitive in &node.primitives {
            must(primitive.mesh.validate(), "a mesh of the model")?;
            vertices += primitive.mesh.positions.len();
            if let Some(tied) = &primitive.bones {
                let skin = node.skin.and_then(|skin| model.skins.get(skin));
                let skin = skin.ok_or("bones of a skin that is not there")?;
                fits(tied, primitive.mesh.positions.len(), skin.bones.len())?;
            }
            indices += primitive.mesh.indices.len();
            ensure(
                (primitive.material).is_none_or(|it| it < model.materials.len()),
                || "a material that is not there".to_owned(),
            )?;
        }
    }
    for bone in model.skins.iter().flat_map(|skin| &skin.bones) {
        ensure(bone.node < model.nodes.len(), || {
            "a bone that is no node".to_owned()
        })?;
        ensure(
            bone.from_mesh.iter().flatten().all(|it| it.is_finite()),
            || "a bone that is at no place".to_owned(),
        )?;
    }
    if let Some(character) = &model.character {
        for bone in HumanBone::ALL.iter().filter(|bone| bone.is_needed()) {
            ensure(character.node(*bone).is_some(), || {
                format!("somebody without a {}", bone.word())
            })?;
        }
        let mut bones: Vec<_> = character.bones.iter().map(|(bone, _)| *bone).collect();
        bones.sort();
        bones.dedup();
        ensure(
            bones.len() == character.bones.len()
                && (character.bones.iter()).all(|(_, node)| *node < model.nodes.len()),
            || "a bone that is there twice or is no node".to_owned(),
        )?;
    }
    for texture in &model.textures {
        must(texture.validate(), "a texture of the model")?;
        ensure(
            texture.width.max(texture.height) <= limits.max_texture_size,
            || "a texture is larger than was allowed".to_owned(),
        )?;
    }
    for material in &model.materials {
        for texture in [
            material.base_color_texture,
            material.roughness_texture,
            material.emissive_texture,
        ] {
            ensure(texture.is_none_or(|it| it < model.textures.len()), || {
                "a texture that is not there".to_owned()
            })?;
        }
    }
    ensure(
        vertices <= limits.max_vertices
            && indices <= limits.max_indices()
            && model.nodes.len() <= limits.max_nodes
            && model.textures.len() <= limits.max_textures
            && model.materials.len() <= limits.max_materials,
        || "the model is past its limits".to_owned(),
    )
}

/// Runs the model checks against an adapter.
pub fn check_models(port: &dyn ModelPort) -> Report {
    let mut report = Report::new("models");
    let extensions = port.supported_extensions();
    let limits = ModelLimits::default();

    report.check("extensions are lower case without a dot", || {
        ensure(
            extensions
                .iter()
                .all(|e| !e.starts_with('.') && *e == e.to_lowercase()),
            || format!("got {extensions:?}"),
        )
    });

    report.check("bytes that are not a model are refused", || {
        ensure_err(
            port.decode(b"this is not a model", limits),
            "decode on text",
        )?;
        ensure_err(port.decode(&[], limits), "decode on nothing")?;
        // A header that claims to be binary glTF and then stops.
        ensure_err(
            port.decode(b"glTF\x02\x00\x00\x00\xff\xff\xff\xff", limits),
            "a truncated binary glTF",
        )
    });
    if !extensions.iter().any(|it| it == "glb") {
        return report;
    }

    report.check("a small model comes out as it was made", || {
        let model = must(port.decode(&two_triangles(&[]), limits), "decode")?;
        sound(&model, limits)?;
        let names: Vec<&str> = model.nodes.iter().map(|it| it.name.as_str()).collect();
        ensure_eq(names, vec!["base", "top"], "the nodes")?;
        let parents: Vec<_> = model.nodes.iter().map(|it| it.parent).collect();
        ensure_eq(parents, vec![None, Some(0)], "their parents")?;
        for node in &model.nodes {
            let [primitive] = node.primitives.as_slice() else {
                return Err(format!("{} primitives", node.primitives.len()));
            };
            ensure_eq(primitive.mesh.indices.clone(), vec![0, 1, 2], "indices")?;
            ensure_eq(
                primitive.mesh.positions.clone(),
                vec![[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]],
                "corners",
            )?;
        }
        let top = model.nodes.get(1).ok_or("no second node")?.local_transform;
        ensure_eq(top.translation.y, 2.0, "how high the second node is")?;
        ensure_eq(top.scale.x, 2.0, "how large the second node is")?;
        let material = model.materials.first().ok_or("no material")?;
        ensure_eq(material.desc.base_color, [1.0, 0.0, 0.0, 1.0], "the colour")?;
        ensure_eq(material.desc.roughness, 0.25, "the roughness")
    });

    report.check("limits hold for what comes out", || {
        let tight = ModelLimits {
            max_vertices: 5,
            ..limits
        };
        ensure_err(
            port.decode(&two_triangles(&[]), tight),
            "three corners drawn twice, with five allowed",
        )?;
        let tight = ModelLimits {
            max_nodes: 1,
            ..limits
        };
        ensure_err(
            port.decode(&two_triangles(&[]), tight),
            "two nodes with one allowed",
        )
    });

    report.check("a file that says what is not so is refused", || {
        for (from, to, what) in [
            (
                r#""count":3"#,
                r#""count":4000000000"#,
                "more corners than bytes",
            ),
            (
                r#""byteOffset":0"#,
                r#""byteOffset":4294967290"#,
                "bytes that are not there",
            ),
            (
                r#""byteLength":36}"#,
                r#""byteLength":36,"byteStride":252}"#,
                "corners far apart",
            ),
            (
                r#""children":[1]"#,
                r#""children":[1,0]"#,
                "a node that is its own child",
            ),
            (r#""indices":1"#, r#""indices":7"#, "indices not there"),
            (r#""mesh":0"#, r#""mesh":9"#, "a mesh not there"),
            (
                r#""byteLength":44"#,
                r#""byteLength":44,"uri":"/etc/passwd""#,
                "a file beside it",
            ),
            (
                r#""scene":0"#,
                r#""extensionsRequired":["NO_such"],"extensionsUsed":["NO_such"],"scene":0"#,
                "an extension nobody knows",
            ),
        ] {
            ensure_err(port.decode(&two_triangles(&[(from, to)]), limits), what)?;
        }
        // The third corner is one that the mesh does not have.
        let good = two_triangles(&[]);
        let mut bad = good.clone();
        let at = bad.len() - 4;
        if let Some(byte) = bad.get_mut(at) {
            *byte = 3;
        }
        ensure(bad != good, || "the file was not spoiled".to_owned())?;
        ensure_err(port.decode(&bad, limits), "a corner that is not there")
    });

    report.check("spoiled files give an error or a sound model", || {
        let good = two_triangles(&[]);
        let mut rng = SeededRng::new(0x676c_7466);
        for _ in 0..SPOILED {
            let mut bad = good.clone();
            for _ in 0..=rng.index(4) {
                let at = rng.index(bad.len());
                let digit = b"0123456789,[]{}\"-e."[rng.index(19)];
                let value = if rng.chance(0.5) {
                    digit
                } else {
                    rng.next_u64() as u8
                };
                if let Some(byte) = bad.get_mut(at) {
                    *byte = value;
                }
            }
            if rng.chance(0.1) {
                bad.truncate(rng.index(bad.len()));
            }
            if let Ok(model) = port.decode(&bad, limits) {
                sound(&model, limits)?;
            }
        }
        Ok(())
    });

    report
}
