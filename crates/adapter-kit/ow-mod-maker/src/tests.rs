//! Mods made of things as adapters give them.

use super::*;
use ow_mods::{FileKind, Shows};
use ow_port_models::{ModelMaterial, ModelNode, ModelPrimitive};
use ow_port_render::{MeshData, TextureData, TextureFormat};

/// A block standing on the ground.
fn block(name: &str, at: DVec3, size: [f32; 3], material: usize) -> ModelNode {
    let [wide, high, long] = size;
    let corner = |bits: u8| {
        let pick = |bit: u8, far: f32| if bits & bit == 0 { 0.0 } else { far };
        [pick(1, wide), pick(2, high), pick(4, long)]
    };
    let sides = [
        [0, 2, 3, 1],
        [4, 5, 7, 6],
        [2, 6, 7, 3],
        [0, 4, 6, 2],
        [1, 3, 7, 5],
    ];
    ModelNode {
        name: name.to_owned(),
        local_transform: Transform::from_translation(at),
        primitives: vec![ModelPrimitive {
            mesh: MeshData {
                positions: (0..8).map(corner).collect(),
                indices: (sides.iter())
                    .flat_map(|[a, b, c, d]| [*a, *b, *c, *a, *c, *d])
                    .collect(),
                ..MeshData::default()
            },
            material: Some(material),
            bones: None,
        }],
        ..ModelNode::default()
    }
}

/// So many houses in a row 30 m apart, each with a picture of its own.
fn street(houses: usize) -> Imported {
    let texture = |_| TextureData {
        width: 1,
        height: 1,
        format: TextureFormat::Rgba8Srgb,
        pixels: vec![255; 4],
        repeat: false,
    };
    let material = |at| ModelMaterial {
        base_color_texture: Some(at),
        ..ModelMaterial::default()
    };
    Imported {
        model: ModelData {
            nodes: (0..houses)
                .map(|at| {
                    let place = DVec3::new(at as f64 * 30.0, 4.0, -10.0);
                    block(&format!("House\n{at}"), place, [10.0, 6.0, 8.0], at)
                })
                .collect(),
            materials: (0..houses).map(material).collect(),
            textures: (0..houses).map(texture).collect(),
            ..ModelData::default()
        },
        origin: Some(Origin {
            latitude_deg: 34.01,
            longitude_deg: -118.49,
        }),
        credits: vec!["The City of Nowhere".to_owned()],
        notes: Vec::new(),
    }
}

fn making() -> Making {
    Making {
        name: "a-street".to_owned(),
        scale: 1.0,
        ..Making::default()
    }
}

fn write(model: &ModelData) -> Result<Vec<u8>, String> {
    assert!(model.textures.len() <= 8 && model.materials.len() <= 32);
    for primitive in model.nodes.iter().flat_map(|node| &node.primitives) {
        primitive.mesh.validate().unwrap();
        assert!(primitive.material.unwrap() < model.materials.len());
    }
    Ok(b"glTF and so on".to_vec())
}

#[test]
fn houses_stand_where_they_are_and_are_solid() {
    let made = make_mod(street(3), &making(), &write).unwrap();
    let read = Mod::parse(&made.text).unwrap();
    assert_eq!((read.things.places.len(), made.files.len()), (3, 3));
    assert!(made.text.contains("# House 0\n") && made.text.contains("by The City of Nowhere"));
    for place in &read.things.places {
        let model = &read.things.models[&place.model];
        let (low, high) = model.bounds_m();
        // It stands on the ground by its foot, whatever height it was surveyed at.
        assert!(
            low.y.abs() < 0.01 && (high.y - 6.0).abs() < 0.3,
            "{low:?} {high:?}"
        );
        assert!((high.x - low.x - 10.0).abs() < 0.3);
        assert_eq!(model.skins[0].shows, Shows::Mesh { scale: 1.0 });
    }
    assert_eq!(read.things.files[0].kind, FileKind::Model);
    assert!(made.text.contains("34.0100"));
}

#[test]
fn many_things_share_models_and_too_many_are_refused() {
    let made = make_mod(street(80), &making(), &write).unwrap();
    assert!((2..=30).contains(&made.files.len()), "{}", made.files.len());
    let refused = make_mod(street(400), &making(), &write).unwrap_err();
    assert!(refused.contains("too large"), "{refused}");
    let heavy = |_: &ModelData| Ok(vec![0; MOST_FILE_BYTES + 1]);
    assert!(make_mod(street(1), &making(), &heavy).is_err());
    assert!(make_mod(Imported::default(), &making(), &write).is_err());
}

#[test]
fn one_can_say_where_it_goes_and_how_large_it_is() {
    let there = Making {
        at: Some(Origin {
            latitude_deg: 34.02,
            longitude_deg: -118.5,
        }),
        facing_deg: 90.0,
        scale: 0.5,
        made_of: "wood".to_owned(),
        ..making()
    };
    let nowhere = Imported {
        origin: None,
        ..street(1)
    };
    assert!(make_mod(nowhere.clone(), &making(), &write).is_err());
    let made = make_mod(nowhere, &there, &write).unwrap();
    let read = Mod::parse(&made.text).unwrap();
    let (low, high) = read.things.models["part-1"].bounds_m();
    // It was 10 m wide and 8 m long, and lies on its side now.
    let across = high - low;
    assert!(
        (across.x - 4.0).abs() < 0.3 && (across.z - 5.0).abs() < 0.3,
        "{across:?}"
    );
    assert!(made.text.contains("34.0200000 -118.5000000") && made.text.contains("made-of wood"));
    let bad = Making {
        name: "Not A Name".to_owned(),
        ..there
    };
    assert!(make_mod(street(1), &bad, &write).is_err());
}

#[test]
fn a_long_thing_is_cut() {
    let mut wall = street(1);
    wall.model.nodes = vec![block("Wall", DVec3::ZERO, [1.0, 2.0, 1.0], 0); 1];
    let mesh = &mut wall.model.nodes[0].primitives[0].mesh;
    // A strip 400 m long of 100 squares.
    mesh.positions = (0..=100)
        .flat_map(|at| [[at as f32 * 4.0, 0.0, 0.0], [at as f32 * 4.0, 3.0, 0.0]])
        .collect();
    mesh.indices = (0..100)
        .flat_map(|at| [0, 2, 3, 0, 3, 1].map(|it| it + at * 2))
        .collect();
    let made = make_mod(wall, &making(), &write).unwrap();
    assert!(made.files.len() > 3, "{}", made.files.len());
}

#[test]
fn a_tower_is_solid_as_far_as_a_mod_reaches() {
    let tower = Imported {
        model: ModelData {
            nodes: vec![block("tower", DVec3::ZERO, [20.0, 250.0, 130.0], 0)],
            ..street(1).model
        },
        ..street(1)
    };
    let made = make_mod(tower, &making(), &write).unwrap();
    let solids = made.text.lines().filter(|it| it.starts_with("solid box"));
    assert!(solids.count() >= 2, "{}", made.text);

    let whole = SolidBox {
        middle: Vec3::new(1.0, 2.0, 3.0),
        size: Vec3::new(4.0, 2.0, 30.0),
        turned_rad: 0.5,
    };
    let cut = whole.cut(10.0);
    assert_eq!(cut.len(), 3);
    // They lie in a line that runs as the whole one does.
    let along = cut[2].middle - cut[0].middle;
    assert!((along.length() - 20.0).abs() < 1e-4);
    let (sin, cos) = 0.5_f32.sin_cos();
    assert!(
        along.cross(Vec3::new(-sin, 0.0, cos)).length() < 1e-4,
        "{along:?}"
    );
}
