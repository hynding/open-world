//! Checks for the rendering port.

use crate::report::{Report, ensure, ensure_eq, ensure_err, must};
use ow_math::{DVec3, Transform};
use ow_port_render::{
    BlockFormat, Bluffs, CameraDesc, EnvironmentDesc, Finish, Foam, Grain, InstanceDesc,
    InstanceHandle, LightDesc, LightKind, LightMask, MAX_RIPPLES, MAX_SWELL, MaterialDesc,
    MaterialHandle, MeshBones, MeshData, MeshHandle, Plume, ReadyMesh, Relief, RenderError,
    RenderPort, Ripple, Rooms, SeaDesc, Shallows, Shimmer, Slabs, Swell, TextureData,
    TextureFormat, TextureHandle,
};

fn triangle() -> MeshData {
    MeshData {
        positions: vec![[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]],
        normals: vec![[0.0, 0.0, 1.0]; 3],
        indices: vec![0, 1, 2],
        ..MeshData::default()
    }
}

fn white() -> TextureData {
    TextureData {
        width: 2,
        height: 2,
        format: TextureFormat::Rgba8Srgb,
        pixels: vec![255; 16],
        repeat: true,
    }
}

/// Four by four dots of one gray, with its two smaller copies: blocks of nothing but zeros are
/// a picture in every format.
fn gray_in_blocks(format: BlockFormat) -> TextureData {
    TextureData {
        width: 4,
        height: 4,
        format: TextureFormat::Blocks(format),
        pixels: vec![0; BlockFormat::chain_bytes(4, 4) as usize],
        repeat: false,
    }
}

fn sun() -> LightDesc {
    LightDesc {
        kind: LightKind::Directional {
            illuminance_lux: 100_000.0,
        },
        color: [1.0, 1.0, 1.0],
        transform: Transform::IDENTITY,
        shadows_to_m: 100.0,
        mask: None,
    }
}

/// Runs the rendering checks against a freshly made adapter with an empty scene.
pub fn check_render(port: &mut dyn RenderPort) -> Report {
    let mut report = Report::new("render");

    report.check("capabilities name the adapter", || {
        ensure(!port.capabilities().adapter_name.is_empty(), || {
            "adapter_name is empty".to_owned()
        })
    });

    report.check("a new scene holds nothing", || {
        let stats = port.stats();
        ensure_eq(
            (stats.meshes, stats.materials, stats.instances, stats.lights),
            (0, 0, 0, 0),
            "resource counts",
        )
    });

    report.check("invalid meshes and textures are refused", || {
        ensure_err(port.create_mesh(MeshData::default()), "an empty mesh")?;
        let mut bad_index = triangle();
        bad_index.indices = vec![0, 1, 7];
        ensure_err(
            port.create_mesh(bad_index),
            "a mesh with an index past its vertices",
        )?;
        let bad_texture = TextureData {
            width: 4,
            height: 4,
            format: TextureFormat::Rgba8Srgb,
            pixels: vec![0; 3],
            repeat: false,
        };
        ensure_err(
            port.create_texture(bad_texture),
            "a texture with too few pixels",
        )?;
        ensure_eq(port.stats().meshes, 0, "meshes after refused uploads")
    });

    report.check("a rough mesh counts as any other", || {
        ensure_err(
            port.create_rough_mesh(MeshData::default(), 0.01),
            "an empty rough mesh",
        )?;
        let before = port.stats();
        let mesh = must(
            port.create_rough_mesh(triangle(), 0.01),
            "create_rough_mesh",
        )?;
        let with = port.stats();
        ensure_eq(
            (with.meshes, with.mesh_triangles),
            (before.meshes + 1, before.mesh_triangles + 1),
            "meshes and triangles with a rough one",
        )?;
        must(port.destroy_mesh(mesh), "destroy_mesh of a rough one")?;
        ensure_eq(
            port.stats().meshes,
            before.meshes,
            "meshes after it is gone",
        )
    });

    report.check("a mesh made ready is the same as one made at once", || {
        let packer = port.mesh_packer();
        ensure_err(
            port.create_ready_mesh(packer(MeshData::default(), 0.01)),
            "an empty mesh made ready",
        )?;
        let foreign = ReadyMesh::own(0, "of no adapter");
        ensure_err(
            port.create_ready_mesh(foreign),
            "a mesh made ready for another renderer",
        )?;
        let before = port.stats();
        let ready = packer(triangle(), 0.01);
        ensure_eq(
            ready.bytes(),
            triangle().packed_bytes(0.01),
            "bytes of a mesh made ready",
        )?;
        let mesh = must(port.create_ready_mesh(ready), "create_ready_mesh")?;
        let plain = ReadyMesh::plain(triangle(), 0.01);
        let other = must(port.create_ready_mesh(plain), "a plain ready mesh")?;
        let with = port.stats();
        ensure_eq(
            (with.meshes, with.mesh_triangles),
            (before.meshes + 2, before.mesh_triangles + 2),
            "meshes and triangles with two ready ones",
        )?;
        must(port.destroy_mesh(mesh), "destroy_mesh of a ready one")?;
        must(port.destroy_mesh(other), "destroy_mesh of a plain one")
    });

    report.check("a mesh made ready comes back from its bytes", || {
        let Some(sender) = port.mesh_sender() else {
            return Ok(());
        };
        let ready = port.mesh_packer()(triangle(), 0.01);
        let bytes = (sender.pack)(&ready).ok_or("a mesh made ready has no bytes")?;
        let back = (sender.unpack)(&bytes).ok_or("its bytes are of nothing")?;
        ensure_eq(back.bytes(), ready.bytes(), "bytes of what came back")?;
        ensure((sender.pack)(&back).as_ref() == Some(&bytes), || {
            "it came back as another".to_owned()
        })?;
        ensure((sender.unpack)(&bytes[..bytes.len() / 2]).is_none(), || {
            "half of the bytes passed for a mesh".to_owned()
        })?;
        ensure(
            (sender.pack)(&ReadyMesh::plain(triangle(), 0.01)).is_none(),
            || "a plain mesh was sent as a ready one".to_owned(),
        )?;
        let before = port.stats();
        let mesh = must(port.create_ready_mesh(back), "create what came back")?;
        ensure_eq(
            port.stats().mesh_triangles,
            before.mesh_triangles + 1,
            "triangles with what came back",
        )?;
        must(port.destroy_mesh(mesh), "destroy_mesh of what came back")
    });

    report.check(
        "pictures in blocks are taken where the adapter says so",
        || {
            let takes = port.capabilities().block_pictures;
            for format in [BlockFormat::Bc1, BlockFormat::Etc2] {
                let made = port.create_texture(gray_in_blocks(format));
                if takes == Some(format) {
                    let picture = must(made, "a picture in the blocks the adapter names")?;
                    must(port.destroy_texture(picture), "destroy_texture of blocks")?;
                    let mut short = gray_in_blocks(format);
                    short.pixels.pop();
                    ensure_err(port.create_texture(short), "blocks with a byte missing")?;
                } else {
                    ensure_err(made, "a picture in blocks nobody offered")?;
                }
            }
            ensure_eq(port.stats().textures, 0, "textures afterwards")
        },
    );

    report.check(
        "resources are counted and usable as soon as they are created",
        || {
            let mesh = must(port.create_mesh(triangle()), "create_mesh")?;
            let texture = must(port.create_texture(white()), "create_texture")?;
            let material = must(
                port.create_material(MaterialDesc {
                    base_color_texture: Some(texture),
                    ..MaterialDesc::default()
                }),
                "create_material",
            )?;
            let instance = must(
                port.spawn_instance(InstanceDesc::new(mesh, material, Transform::IDENTITY)),
                "spawn_instance",
            )?;
            let stats = port.stats();
            ensure_eq(
                (
                    stats.meshes,
                    stats.textures,
                    stats.materials,
                    stats.instances,
                ),
                (1, 1, 1, 1),
                "resource counts",
            )?;
            ensure_eq(stats.mesh_triangles, 1, "mesh_triangles")?;
            ensure_eq(stats.texture_bytes, 16, "texture_bytes")?;

            must(
                port.set_instance_transform(
                    instance,
                    Transform::from_translation(DVec3::new(6.4e6, 0.0, 0.0)),
                ),
                "move",
            )?;
            must(port.set_instance_visible(instance, false), "hide")?;
            must(port.despawn_instance(instance), "despawn_instance")?;
            ensure_err(
                port.despawn_instance(instance),
                "despawning the same instance twice",
            )?;
            ensure_err(
                port.set_instance_transform(instance, Transform::IDENTITY),
                "moving a despawned instance",
            )?;
            must(
                port.set_material_look(material, [0.2, 0.2, 0.2, 1.0], 0.3),
                "set_material_look",
            )?;
            ensure_err(
                port.set_material_look(material, [0.2, 0.2, 0.2, 1.0], f32::NAN),
                "a roughness that is no number",
            )?;
            ensure_eq(port.stats().materials, 1, "materials after a new look")?;
            must(port.destroy_material(material), "destroy_material")?;
            must(port.destroy_texture(texture), "destroy_texture")?;
            must(port.destroy_mesh(mesh), "destroy_mesh")?;
            ensure_err(port.destroy_mesh(mesh), "destroying the same mesh twice")?;
            let stats = port.stats();
            ensure_eq(
                (
                    stats.meshes,
                    stats.textures,
                    stats.materials,
                    stats.instances,
                ),
                (0, 0, 0, 0),
                "counts after cleanup",
            )
        },
    );

    report.check(
        "a mesh bends with its bones, or the adapter says not",
        || {
            let before = port.stats();
            let bones = MeshBones {
                count: 2,
                bones: vec![[0, 1, 0, 0]; 3],
                shares: vec![[0.5, 0.5, 0.0, 0.0]; 3],
            };
            if !port.capabilities().bones {
                return match port.create_boned_mesh(triangle(), bones) {
                    Err(RenderError::Unsupported(_)) => Ok(()),
                    other => Err(format!("create_boned_mesh gave {other:?}")),
                };
            }
            let past = MeshBones {
                count: 1,
                ..bones.clone()
            };
            ensure_err(
                port.create_boned_mesh(triangle(), past),
                "a vertex that goes with a bone that is not there",
            )?;
            let mesh = must(port.create_boned_mesh(triangle(), bones), "a boned mesh")?;
            let stiff = must(port.create_mesh(triangle()), "create_mesh")?;
            let material = must(
                port.create_material(MaterialDesc::default()),
                "create_material",
            )?;
            let mut spawn = |mesh| {
                let desc = InstanceDesc::new(mesh, material, Transform::IDENTITY);
                must(port.spawn_instance(desc), "spawn_instance")
            };
            let (bends, stays) = (spawn(mesh)?, spawn(stiff)?);
            let up = Transform::from_translation(DVec3::new(0.0, 1.0, 0.0));
            let two = [Transform::IDENTITY, up];
            must(port.set_instance_bones(bends, &two), "set_instance_bones")?;
            ensure_err(port.set_instance_bones(bends, &[up]), "one of two bones")?;
            ensure_err(
                port.set_instance_bones(stays, &two),
                "bones of a mesh that has none",
            )?;
            for instance in [bends, stays] {
                must(port.despawn_instance(instance), "despawn_instance")?;
            }
            ensure_err(
                port.set_instance_bones(bends, &two),
                "bones of what is gone",
            )?;
            must(port.destroy_material(material), "destroy_material")?;
            for mesh in [mesh, stiff] {
                must(port.destroy_mesh(mesh), "destroy_mesh")?;
            }
            ensure_eq(port.stats(), before, "what is live afterwards")
        },
    );

    report.check("unknown handles are errors", || {
        let ghost = 0xDEAD_BEEF;
        ensure_err(port.destroy_mesh(MeshHandle(ghost)), "destroy_mesh")?;
        ensure_err(
            port.destroy_texture(TextureHandle(ghost)),
            "destroy_texture",
        )?;
        ensure_err(
            port.destroy_material(MaterialHandle(ghost)),
            "destroy_material",
        )?;
        ensure_err(
            port.set_material_look(MaterialHandle(ghost), [1.0; 4], 1.0),
            "set_material_look",
        )?;
        ensure_err(
            port.despawn_instance(InstanceHandle(ghost)),
            "despawn_instance",
        )?;
        ensure_err(
            port.set_instance_visible(InstanceHandle(ghost), true),
            "set_instance_visible",
        )?;
        let material_with_ghost = MaterialDesc {
            base_color_texture: Some(TextureHandle(ghost)),
            ..MaterialDesc::default()
        };
        ensure_err(
            port.create_material(material_with_ghost),
            "a material naming an unknown texture",
        )?;
        ensure_err(
            port.create_material(MaterialDesc {
                emissive_texture: Some(TextureHandle(ghost)),
                ..MaterialDesc::default()
            }),
            "a material whose light names an unknown texture",
        )?;
        ensure_err(
            port.create_material(MaterialDesc {
                roughness_texture: Some(TextureHandle(ghost)),
                ..MaterialDesc::default()
            }),
            "a material whose roughness names an unknown texture",
        )?;
        let leaves = must(
            port.create_material(MaterialDesc {
                alpha_cutoff: 0.5,
                double_sided: true,
                ..MaterialDesc::default()
            }),
            "create a material with gaps",
        )?;
        must(
            port.destroy_material(leaves),
            "destroy a material with gaps",
        )?;
        ensure_err(
            port.create_material(MaterialDesc {
                alpha_cutoff: 1.5,
                ..MaterialDesc::default()
            }),
            "a material with gaps where alpha is above 1",
        )?;
        let biased = must(
            port.create_material(MaterialDesc {
                depth_bias_fraction: 0.002,
                ..MaterialDesc::default()
            }),
            "a material with a depth bias",
        )?;
        must(port.destroy_material(biased), "destroy_material")?;
        let ripple = Ripple {
            turns: [3.0, -2.0],
            steepness: 0.1,
            period_s: 2.0,
            phase_rad: 1.0,
        };
        let rippled = |ripple: Ripple, trains: usize| MaterialDesc {
            ripples: vec![ripple; trains],
            ..MaterialDesc::default()
        };
        let water = must(
            port.create_material(rippled(ripple, MAX_RIPPLES)),
            "a material with ripples",
        )?;
        must(port.destroy_material(water), "destroy_material")?;
        ensure_err(
            port.create_material(rippled(ripple, MAX_RIPPLES + 1)),
            "a material with too many trains of ripples",
        )?;
        let still = Ripple {
            period_s: 0.0,
            ..ripple
        };
        ensure_err(
            port.create_material(rippled(still, 1)),
            "ripples that take no time to pass",
        )?;
        let swell = Swell {
            turns: [4.0, 1.0],
            share: 0.2,
            period_s: 8.0,
            phase_rad: 1.0,
        };
        let swelling = |swell: Swell, trains: usize| MaterialDesc {
            swell: vec![swell; trains],
            swell_room_m: 5.0,
            ..MaterialDesc::default()
        };
        let sea = must(
            port.create_material(swelling(swell, MAX_SWELL)),
            "a material with swell",
        )?;
        must(port.destroy_material(sea), "destroy_material")?;
        ensure_err(
            port.create_material(swelling(swell, MAX_SWELL + 1)),
            "a material with too many trains of swell",
        )?;
        ensure_err(
            port.create_material(swelling(
                Swell {
                    share: f32::NAN,
                    ..swell
                },
                1,
            )),
            "swell of no height that can be",
        )?;
        ensure_err(
            port.create_material(MaterialDesc {
                swell_fades_m: [200.0, 100.0],
                ..swelling(swell, 1)
            }),
            "swell that is gone before it fades",
        )?;
        let grain = Grain {
            metres_per_uv: [500.0, 600.0],
            depth: 0.4,
            fades_m: [30.0, 60.0],
            slabs: Some(Slabs {
                from_u: 100.0,
                long_m: 1.5,
                boards_m: 0.25,
            }),
            bluffs: Some(Bluffs {
                up: [0.0, 1.0, 0.0],
                foot_m: 40.0,
                steep: [0.6, 1.1],
                from_m: [200.0, 0.0],
            }),
            shallows: Some(Shallows {
                up: [0.0, 1.0, 0.0],
                foot_m: -3.0,
                metres_per_uv: [500.0, 600.0],
                from_m: [12.0, 0.0],
            }),
        };
        let grained = |grain: Grain| MaterialDesc {
            grain: Some(grain),
            ..MaterialDesc::default()
        };
        let ground = must(
            port.create_material(grained(grain)),
            "a material with grain",
        )?;
        must(port.destroy_material(ground), "destroy_material")?;
        ensure_err(
            port.create_material(grained(Grain {
                depth: 1.5,
                ..grain
            })),
            "grain that is deeper than its colour",
        )?;
        ensure_err(
            port.create_material(grained(Grain {
                metres_per_uv: [0.0, 600.0],
                ..grain
            })),
            "grain on a surface of no size",
        )?;
        ensure_err(
            port.create_material(grained(Grain {
                slabs: Some(Slabs {
                    from_u: 100.0,
                    long_m: 0.0,
                    boards_m: 0.25,
                }),
                ..grain
            })),
            "slabs of no length",
        )?;
        ensure_err(
            port.create_material(grained(Grain {
                bluffs: Some(Bluffs {
                    up: [0.0; 3],
                    foot_m: 0.0,
                    steep: [0.6, 1.1],
                    from_m: [200.0, 0.0],
                }),
                ..grain
            })),
            "bluffs with no way up",
        )?;
        ensure_err(
            port.create_material(grained(Grain {
                shallows: Some(Shallows {
                    up: [0.0, 1.0, 0.0],
                    foot_m: f32::NAN,
                    metres_per_uv: [500.0, 600.0],
                    from_m: [12.0, 0.0],
                }),
                ..grain
            })),
            "a sea floor of no depth that can be",
        )?;
        let foaming = |share: f32| MaterialDesc {
            foam: Some(Foam {
                share,
                metres_per_uv: [500.0, 600.0],
            }),
            ..MaterialDesc::default()
        };
        let sea = must(port.create_material(foaming(1.0)), "a material with foam")?;
        must(port.destroy_material(sea), "destroy_material")?;
        ensure_err(
            port.create_material(foaming(1.5)),
            "more foam than there is",
        )?;
        let relief = Relief {
            deep_m: 0.1,
            level: 0.8,
            moves_m: [20.0, 30.0],
            fades_m: [40.0, 60.0],
            rooms: None,
        };
        let rooms = Rooms {
            cells: [16.0, 24.0],
            deep_m: 4.0,
            fades_m: [30.0, 40.0],
            varies: 0.4,
        };
        let depths = must(
            port.create_texture(TextureData {
                format: TextureFormat::Rgba8Linear,
                ..white()
            }),
            "a picture of depths",
        )?;
        let deep = |relief: Relief, picture: bool| MaterialDesc {
            roughness_texture: picture.then_some(depths),
            relief: Some(relief),
            ..MaterialDesc::default()
        };
        let wall = must(
            port.create_material(deep(relief, true)),
            "a material with relief",
        )?;
        must(port.destroy_material(wall), "destroy_material")?;
        ensure_err(
            port.create_material(deep(relief, false)),
            "relief without a picture of it",
        )?;
        ensure_err(
            port.create_material(deep(
                Relief {
                    deep_m: 0.0,
                    ..relief
                },
                true,
            )),
            "relief of no depth",
        )?;
        ensure_err(
            port.create_material(deep(
                Relief {
                    fades_m: [60.0, 40.0],
                    ..relief
                },
                true,
            )),
            "relief that is gone before it fades",
        )?;
        let with_rooms = |rooms: Rooms| {
            let relief = Relief {
                rooms: Some(rooms),
                ..relief
            };
            deep(relief, true)
        };
        let windows = must(
            port.create_material(with_rooms(rooms)),
            "a material with rooms behind its windows",
        )?;
        must(port.destroy_material(windows), "destroy_material")?;
        for (rooms, what) in [
            (
                Rooms {
                    deep_m: 0.0,
                    ..rooms
                },
                "rooms of no depth",
            ),
            (
                Rooms {
                    cells: [0.0, 24.0],
                    ..rooms
                },
                "a picture without cells",
            ),
            (
                Rooms {
                    varies: 1.5,
                    ..rooms
                },
                "more windows that differ than there are",
            ),
        ] {
            ensure_err(port.create_material(with_rooms(rooms)), what)?;
        }
        must(port.destroy_texture(depths), "destroy_texture")?;
        let swaying = |sway_m: f32| MaterialDesc {
            sway_m,
            ..MaterialDesc::default()
        };
        let leaf = must(port.create_material(swaying(0.4)), "a material that sways")?;
        must(port.destroy_material(leaf), "destroy_material")?;
        ensure_err(
            port.create_material(swaying(f32::NAN)),
            "a material that sways by no distance that can be",
        )?;
        for finish in [
            Finish::Skin,
            Finish::Cloth,
            Finish::Denim,
            Finish::Hair,
            Finish::Lacquer,
            Finish::Glass,
        ] {
            let finished = |alpha_blend: bool| MaterialDesc {
                finish: Some(finish),
                alpha_blend,
                ..MaterialDesc::default()
            };
            let made = must(
                port.create_material(finished(finish == Finish::Glass)),
                "a material with a finish",
            )?;
            must(port.destroy_material(made), "destroy_material")?;
            if finish == Finish::Glass {
                ensure_err(
                    port.create_material(finished(false)),
                    "clear glass that hides what is behind it",
                )?;
            }
        }
        let clear = |clear_within_m: f32| MaterialDesc {
            clear_within_m,
            ..MaterialDesc::default()
        };
        let thinned = must(
            port.create_material(clear(1.2)),
            "a material left out right before the camera",
        )?;
        must(port.destroy_material(thinned), "destroy_material")?;
        ensure_err(
            port.create_material(clear(-1.0)),
            "a material left out within less than nothing",
        )?;
        let mesh = must(port.create_mesh(triangle()), "create_mesh")?;
        let material = must(
            port.create_material(MaterialDesc::default()),
            "create_material",
        )?;
        let no_mesh = InstanceDesc::new(MeshHandle(ghost), material, Transform::IDENTITY);
        ensure_err(
            port.spawn_instance(no_mesh),
            "an instance of an unknown mesh",
        )?;
        let no_material = InstanceDesc::new(mesh, MaterialHandle(ghost), Transform::IDENTITY);
        ensure_err(
            port.spawn_instance(no_material),
            "an instance with an unknown material",
        )?;
        must(port.destroy_material(material), "destroy_material")?;
        must(port.destroy_mesh(mesh), "destroy_mesh")
    });

    report.check("lights can be added, changed and removed", || {
        let light = must(port.spawn_light(sun()), "spawn_light")?;
        ensure_eq(port.stats().lights, 1, "lights")?;
        must(
            port.update_light(
                light,
                LightDesc {
                    shadows_to_m: 0.0,
                    ..sun()
                },
            ),
            "update_light",
        )?;
        for shadows_to_m in [0.0, 1.0, 5_000.0, -1.0, f32::NAN] {
            let changed = LightDesc {
                shadows_to_m,
                ..sun()
            };
            must(port.update_light(light, changed), "changing the shadows")?;
        }
        let picture = must(port.create_texture(white()), "a picture for the light")?;
        let through = |picture: TextureHandle, across_m: [f32; 2]| LightDesc {
            mask: Some(LightMask { picture, across_m }),
            ..sun()
        };
        must(
            port.update_light(light, through(picture, [800.0, 300.0])),
            "shining through a picture",
        )?;
        ensure_err(
            port.update_light(light, through(picture, [800.0, 0.0])),
            "a picture without a height",
        )?;
        ensure_err(
            port.update_light(light, through(TextureHandle(u64::MAX), [1.0, 1.0])),
            "shining through an unknown picture",
        )?;
        must(port.update_light(light, sun()), "a bare sun again")?;
        must(port.destroy_texture(picture), "destroying the picture")?;
        must(port.despawn_light(light), "despawn_light")?;
        ensure_err(port.despawn_light(light), "despawning the same light twice")?;
        ensure_eq(port.stats().lights, 0, "lights after removal")
    });

    report.check("camera, environment and origin are accepted", || {
        for follows_m in [Some(4.5), Some(0.0), Some(f32::NAN), None] {
            port.set_camera(CameraDesc {
                follows_m,
                ..CameraDesc::default()
            });
        }
        port.set_environment(EnvironmentDesc {
            ambient_from: ow_math::Vec3::new(0.2, 0.0, -0.3),
            ambient_below: [1.1, 1.0, 0.8],
            corner_shade: 0.7,
            shimmer: Some(Shimmer {
                wavers: 1.0,
                mirrors: 0.5,
                up: ow_math::Vec3::Y,
                seconds: 12.5,
                plumes: [
                    Plume {
                        foot: DVec3::new(-2.5e6, -4.6e6, 3.5e6),
                        top: DVec3::new(-2.5e6, -4.6e6, 3.5e6 + 9.0),
                        wide_m: 2.0,
                    },
                    Plume {
                        wide_m: f32::NAN,
                        ..Plume::NONE
                    },
                    Plume::NONE,
                    Plume::NONE,
                ],
            }),
            ..EnvironmentDesc::default()
        });
        port.set_environment(EnvironmentDesc::default());
        port.set_sea(SeaDesc {
            seconds: 1.0e6,
            swell_m: 2.0,
            ripple_scale: 1.5,
            white: 0.03,
            tide_m: -0.6,
            dapples: 0.7,
            rips: 0.9,
            wind: ow_math::Vec3::new(3.0, -2.0, 0.5),
        });
        port.set_origin(DVec3::new(-2.5e6, -4.6e6, 3.5e6));
        for share in [0.5, f32::NAN, 0.0, 7.0, 1.0] {
            port.set_sharpness(share);
        }
        Ok(())
    });

    report.check("a picture is taken, or the adapter says it cannot", || {
        let before = port.stats();
        match port.take_picture("conformance_34.0_-118.5_1200") {
            Ok(place) if place.trim().is_empty() => {
                return Err("take_picture did not say where the picture goes".to_owned());
            }
            Ok(_) | Err(RenderError::Unsupported(_)) => {}
            Err(other) => return Err(format!("take_picture failed: {other}")),
        }
        ensure_eq(port.stats(), before, "what is live after a picture")
    });

    report.check(
        "frames are copied for the core, or the adapter says not",
        || {
            let before = port.stats();
            let asked = (port.copy_picture(640), port.copy_picture(1));
            match asked {
                (Ok(first), Ok(second)) if first == second => {
                    return Err("two copies have the same request".to_owned());
                }
                (Ok(_), Ok(_))
                | (Err(RenderError::Unsupported(_)), Err(RenderError::Unsupported(_))) => {}
                other => return Err(format!("copy_picture gave {other:?}")),
            }
            // They may take a few frames; what does come is no larger than was asked for.
            for picture in port.copied_pictures() {
                if picture.width_px.max(picture.height_px) > 640 || picture.jpeg.is_empty() {
                    return Err(format!("{:?} is empty or too large", picture.request));
                }
            }
            ensure_eq(port.stats(), before, "what is live after a copy")
        },
    );

    report.check("many handles stay distinct", || {
        let mesh = must(port.create_mesh(triangle()), "create_mesh")?;
        let material = must(
            port.create_material(MaterialDesc::default()),
            "create_material",
        )?;
        let mut handles = Vec::new();
        for i in 0..200 {
            let transform = Transform::from_translation(DVec3::new(f64::from(i), 0.0, 0.0));
            handles.push(must(
                port.spawn_instance(InstanceDesc::new(mesh, material, transform)),
                "spawn_instance",
            )?);
        }
        let mut unique = handles.clone();
        unique.sort();
        unique.dedup();
        ensure_eq(unique.len(), handles.len(), "distinct instance handles")?;
        for handle in handles {
            must(port.despawn_instance(handle), "despawn_instance")?;
        }
        must(port.destroy_material(material), "destroy_material")?;
        must(port.destroy_mesh(mesh), "destroy_mesh")?;
        ensure_eq(port.stats().instances, 0, "instances after cleanup")
    });

    report
}
