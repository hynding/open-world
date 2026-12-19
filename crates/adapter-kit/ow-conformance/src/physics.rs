//! Checks for the physics port.

use crate::report::{Report, ensure, ensure_eq, ensure_err, must};
use ow_math::{DVec3, Transform, Vec3};
use ow_port_physics::{BodyDesc, BodyId, BodyKind, ColliderDesc, ColliderId, PhysicsPort, Shape};

const STEP_SECONDS: f32 = 1.0 / 60.0;
/// A point far from the world's zero, about where Santa Monica sits in
/// Earth-centred coordinates, to prove the adapter stays accurate there.
const FAR_ORIGIN: DVec3 = DVec3::new(-2_503_000.0, -4_660_000.0, 3_551_000.0);

fn step_for(port: &mut dyn PhysicsPort, seconds: f32) {
    let steps = (seconds / STEP_SECONDS).round() as u32;
    for _ in 0..steps {
        port.step(STEP_SECONDS);
    }
}

/// Runs the physics checks against a freshly made adapter with an empty world.
pub fn check_physics(port: &mut dyn PhysicsPort) -> Report {
    let mut report = Report::new("physics");
    let capabilities = port.capabilities();
    port.set_origin(FAR_ORIGIN);
    port.set_gravity(Vec3::new(0.0, -9.81, 0.0));

    report.check("capabilities name the adapter", || {
        ensure(!capabilities.adapter_name.is_empty(), || {
            "adapter_name is empty".to_owned()
        })
    });

    report.check("bodies report the state they were created with", || {
        let transform = Transform::from_translation(FAR_ORIGIN + DVec3::new(3.0, 50.0, -2.0));
        let mut desc = BodyDesc::new(BodyKind::Kinematic, transform);
        desc.linear_velocity = Vec3::new(1.0, 0.0, 0.0);
        let body = must(port.create_body(desc), "create_body")?;
        let state = must(port.body_state(body), "body_state")?;
        ensure(
            state
                .transform
                .translation
                .approx_eq(transform.translation, 1e-3),
            || {
                format!(
                    "position {:?} differs from {:?}",
                    state.transform.translation, transform.translation
                )
            },
        )?;
        ensure(
            state.linear_velocity.approx_eq(desc.linear_velocity, 1e-4),
            || "velocity differs".to_owned(),
        )?;
        must(port.remove_body(body), "remove_body")?;
        ensure_eq(port.body_count(), 0, "bodies after removal")
    });

    report.check("unknown bodies and colliders are errors", || {
        let ghost = BodyId(0xDEAD_BEEF);
        ensure_err(port.body_state(ghost), "body_state")?;
        ensure_err(port.remove_body(ghost), "remove_body")?;
        ensure_err(
            port.set_body_velocity(ghost, Vec3::ZERO, Vec3::ZERO),
            "set_body_velocity",
        )?;
        ensure_err(port.apply_impulse(ghost, Vec3::Y), "apply_impulse")?;
        ensure_err(
            port.add_collider(ghost, ColliderDesc::new(Shape::Sphere { radius_m: 1.0 })),
            "add_collider",
        )?;
        ensure_err(
            port.remove_collider(ColliderId(0xDEAD_BEEF)),
            "remove_collider",
        )
    });

    report.check("a kinematic body moves by its velocity", || {
        let start = FAR_ORIGIN + DVec3::new(0.0, 100.0, 0.0);
        let mut desc = BodyDesc::new(BodyKind::Kinematic, Transform::from_translation(start));
        desc.linear_velocity = Vec3::new(2.0, 0.0, -1.0);
        let body = must(port.create_body(desc), "create_body")?;
        step_for(port, 1.0);
        let moved = must(port.body_state(body), "body_state")?
            .transform
            .translation
            - start;
        must(port.remove_body(body), "remove_body")?;
        ensure(moved.approx_eq(DVec3::new(2.0, 0.0, -1.0), 0.02), || {
            format!("moved {moved:?} in one second")
        })
    });

    report.check("a static body never moves", || {
        let start = FAR_ORIGIN + DVec3::new(10.0, 0.0, 10.0);
        let body = must(
            port.create_body(BodyDesc::new(
                BodyKind::Static,
                Transform::from_translation(start),
            )),
            "create_body",
        )?;
        must(
            port.add_collider(
                body,
                ColliderDesc::new(Shape::Cuboid {
                    half_extents_m: Vec3::ONE,
                }),
            ),
            "add_collider",
        )?;
        step_for(port, 0.5);
        let end = must(port.body_state(body), "body_state")?
            .transform
            .translation;
        must(port.remove_body(body), "remove_body")?;
        ensure(end.approx_eq(start, 1e-6), || {
            format!("static body moved to {end:?}")
        })
    });

    report.check("an impulse changes a dynamic body's velocity", || {
        let mut desc = BodyDesc::new(
            BodyKind::Dynamic,
            Transform::from_translation(FAR_ORIGIN + DVec3::new(0.0, 500.0, 0.0)),
        );
        desc.gravity_scale = 0.0;
        let body = must(port.create_body(desc), "create_body")?;
        must(
            port.add_collider(body, ColliderDesc::new(Shape::Sphere { radius_m: 0.5 })),
            "add_collider",
        )?;
        must(
            port.apply_impulse(body, Vec3::new(100.0, 0.0, 0.0)),
            "apply_impulse",
        )?;
        port.step(STEP_SECONDS);
        let velocity = must(port.body_state(body), "body_state")?.linear_velocity;
        must(port.remove_body(body), "remove_body")?;
        ensure(velocity.x > 0.0 && velocity.y.abs() < 1e-3, || {
            format!("velocity after impulse is {velocity:?}")
        })
    });

    report.check("free fall matches half g t squared", || {
        let start = FAR_ORIGIN + DVec3::new(-300.0, 1_000.0, 0.0);
        let ball = must(
            port.create_body(BodyDesc::new(
                BodyKind::Dynamic,
                Transform::from_translation(start),
            )),
            "create",
        )?;
        must(
            port.add_collider(ball, ColliderDesc::new(Shape::Sphere { radius_m: 0.5 })),
            "collider",
        )?;
        step_for(port, 2.0);
        let fallen = start.y
            - must(port.body_state(ball), "body_state")?
                .transform
                .translation
                .y;
        must(port.remove_body(ball), "remove")?;
        // 0.5 * 9.81 * 2^2 = 19.62 m; fixed-step integration is allowed 2 percent.
        ensure((fallen - 19.62).abs() < 0.4, || {
            format!("fell {fallen} m in two seconds, expected 19.62")
        })
    });

    report.check("mass comes from the colliders", || {
        let at = FAR_ORIGIN + DVec3::new(40.0, 300.0, 40.0);
        let mut desc = BodyDesc::new(BodyKind::Dynamic, Transform::from_translation(at));
        desc.gravity_scale = 0.0;
        let body = must(port.create_body(desc), "create_body")?;
        let mut collider = ColliderDesc::new(Shape::Cuboid {
            half_extents_m: Vec3::new(1.0, 0.5, 2.0),
        });
        collider.density_kg_m3 = 250.0;
        must(port.add_collider(body, collider), "add_collider")?;
        let mass = must(port.body_mass(body), "body_mass")?;
        must(port.remove_body(body), "remove_body")?;
        // 2 x 1 x 4 metres at 250 kilograms a cubic metre.
        ensure((mass.mass_kg - 2_000.0).abs() < 2.0, || {
            format!("mass is {} kg, expected 2000", mass.mass_kg)
        })?;
        ensure(mass.center_of_mass.approx_eq(at, 1e-3), || {
            format!("balance point {:?}, expected {at:?}", mass.center_of_mass)
        })?;
        // A box turns most easily about its longest axis.
        let inertia = mass.inertia_kg_m2;
        ensure(inertia.z < inertia.x && inertia.x < inertia.y, || {
            format!("turning resistance {inertia:?} is not ordered z < x < y")
        })?;
        ensure_err(port.body_mass(BodyId(0xDEAD_BEEF)), "body_mass")
    });

    report.check("a force gives force over mass", || {
        let at = FAR_ORIGIN + DVec3::new(-40.0, 300.0, 40.0);
        let mut desc = BodyDesc::new(BodyKind::Dynamic, Transform::from_translation(at));
        desc.gravity_scale = 0.0;
        let body = must(port.create_body(desc), "create_body")?;
        must(
            port.add_collider(
                body,
                ColliderDesc::new(Shape::Cuboid {
                    half_extents_m: Vec3::splat(0.5),
                }),
            ),
            "add_collider",
        )?;
        // One cubic metre of water is 1000 kg; 2000 N for one second.
        for _ in 0..60 {
            must(
                port.apply_force(body, Vec3::new(2_000.0, 0.0, 0.0)),
                "apply_force",
            )?;
            port.step(STEP_SECONDS);
        }
        let state = must(port.body_state(body), "body_state")?;
        must(port.remove_body(body), "remove_body")?;
        ensure((state.linear_velocity.x - 2.0).abs() < 0.05, || {
            format!(
                "speed after one second is {} m/s, expected 2",
                state.linear_velocity.x
            )
        })?;
        ensure(state.angular_velocity.length() < 1e-3, || {
            "a force through the balance point made the body spin".to_owned()
        })
    });

    report.check("a force off centre also turns the body", || {
        let at = FAR_ORIGIN + DVec3::new(-40.0, 300.0, -40.0);
        let mut desc = BodyDesc::new(BodyKind::Dynamic, Transform::from_translation(at));
        desc.gravity_scale = 0.0;
        let body = must(port.create_body(desc), "create_body")?;
        must(
            port.add_collider(
                body,
                ColliderDesc::new(Shape::Cuboid {
                    half_extents_m: Vec3::splat(0.5),
                }),
            ),
            "add_collider",
        )?;
        // Pushing along +X at a point on the +Z side turns the body about +Y.
        for _ in 0..30 {
            let now = must(port.body_state(body), "body_state")?
                .transform
                .translation;
            must(
                port.apply_force_at_point(
                    body,
                    Vec3::new(500.0, 0.0, 0.0),
                    now + DVec3::new(0.0, 0.0, 0.5),
                ),
                "apply_force_at_point",
            )?;
            port.step(STEP_SECONDS);
        }
        let state = must(port.body_state(body), "body_state")?;
        must(port.remove_body(body), "remove_body")?;
        ensure(state.linear_velocity.x > 0.1, || {
            format!("the body did not move: {:?}", state.linear_velocity)
        })?;
        ensure(state.angular_velocity.y > 0.1, || {
            format!("the body did not turn: {:?}", state.angular_velocity)
        })?;
        ensure_err(
            port.apply_force_at_point(BodyId(0xDEAD_BEEF), Vec3::X, at),
            "apply_force_at_point",
        )
    });

    report.check("a turning force spins a body about its axis", || {
        let at = FAR_ORIGIN + DVec3::new(40.0, 300.0, -40.0);
        let mut desc = BodyDesc::new(BodyKind::Dynamic, Transform::from_translation(at));
        desc.gravity_scale = 0.0;
        let body = must(port.create_body(desc), "create_body")?;
        must(
            port.add_collider(body, ColliderDesc::new(Shape::Sphere { radius_m: 0.5 })),
            "add_collider",
        )?;
        for _ in 0..30 {
            must(
                port.apply_torque(body, Vec3::new(0.0, 100.0, 0.0)),
                "apply_torque",
            )?;
            port.step(STEP_SECONDS);
        }
        let state = must(port.body_state(body), "body_state")?;
        must(port.remove_body(body), "remove_body")?;
        ensure(
            state.angular_velocity.y > 0.1
                && state.angular_velocity.x.abs() < 1e-3
                && state.angular_velocity.z.abs() < 1e-3,
            || format!("spin is {:?}", state.angular_velocity),
        )?;
        ensure(state.transform.translation.approx_eq(at, 1e-3), || {
            "a pure turning force moved the body".to_owned()
        })
    });

    if !capabilities.shape_casts {
        report.check("an adapter without sweeps says nothing was hit", || {
            let hit = port.cast_shape(
                &Shape::Sphere { radius_m: 0.5 },
                Transform::from_translation(FAR_ORIGIN),
                Vec3::new(0.0, -1.0, 0.0),
                100.0,
                None,
            );
            ensure(hit.is_none(), || "a sweep hit something".to_owned())
        });
    }

    if capabilities.collisions {
        report.check("a falling sphere comes to rest on a static box", || {
            let ground_at = FAR_ORIGIN + DVec3::new(200.0, 0.0, 200.0);
            let ground = must(
                port.create_body(BodyDesc::new(
                    BodyKind::Static,
                    Transform::from_translation(ground_at),
                )),
                "create ground",
            )?;
            let slab = Shape::Cuboid {
                half_extents_m: Vec3::new(20.0, 0.5, 20.0),
            };
            must(
                port.add_collider(ground, ColliderDesc::new(slab)),
                "ground collider",
            )?;
            let ball = must(
                port.create_body(BodyDesc::new(
                    BodyKind::Dynamic,
                    Transform::from_translation(ground_at + DVec3::new(0.0, 3.0, 0.0)),
                )),
                "create ball",
            )?;
            must(
                port.add_collider(ball, ColliderDesc::new(Shape::Sphere { radius_m: 0.5 })),
                "ball collider",
            )?;
            step_for(port, 4.0);
            let state = must(port.body_state(ball), "body_state")?;
            let height = state.transform.translation.y - ground_at.y;
            must(port.remove_body(ball), "remove ball")?;
            must(port.remove_body(ground), "remove ground")?;
            ensure((height - 1.0).abs() < 0.05, || {
                format!("ball centre rests {height} m above the slab centre, expected 1")
            })?;
            ensure(state.linear_velocity.length() < 0.05, || {
                format!("ball still moving at {:?}", state.linear_velocity)
            })
        });

        report.check("a ray finds the surface it points at", || {
            let at = FAR_ORIGIN + DVec3::new(0.0, 0.0, -400.0);
            let wall = must(
                port.create_body(BodyDesc::new(
                    BodyKind::Static,
                    Transform::from_translation(at),
                )),
                "create",
            )?;
            must(
                port.add_collider(
                    wall,
                    ColliderDesc::new(Shape::Cuboid {
                        half_extents_m: Vec3::splat(1.0),
                    }),
                ),
                "collider",
            )?;
            port.step(STEP_SECONDS);
            let hit = port.raycast(
                at + DVec3::new(0.0, 10.0, 0.0),
                Vec3::new(0.0, -1.0, 0.0),
                50.0,
                None,
            );
            let miss = port.raycast(
                at + DVec3::new(0.0, 10.0, 0.0),
                Vec3::new(0.0, 1.0, 0.0),
                50.0,
                None,
            );
            let ignored = port.raycast(
                at + DVec3::new(0.0, 10.0, 0.0),
                Vec3::new(0.0, -1.0, 0.0),
                50.0,
                Some(wall),
            );
            must(port.remove_body(wall), "remove")?;
            let hit = hit.ok_or("the ray missed the box below it")?;
            ensure_eq(hit.body, wall, "the body hit")?;
            ensure((hit.distance_m - 9.0).abs() < 0.01, || {
                format!("hit distance {} m, expected 9", hit.distance_m)
            })?;
            ensure(hit.normal.approx_eq(Vec3::Y, 0.01), || {
                format!("hit normal {:?}, expected up", hit.normal)
            })?;
            ensure(miss.is_none(), || {
                "a ray pointing away still hit".to_owned()
            })?;
            ensure(ignored.is_none(), || {
                "the ignored body was still hit".to_owned()
            })
        });
    }

    if capabilities.collisions && capabilities.shape_casts {
        report.check("a swept shape stops where it touches", || {
            let at = FAR_ORIGIN + DVec3::new(600.0, 0.0, -400.0);
            let wall = must(
                port.create_body(BodyDesc::new(
                    BodyKind::Static,
                    Transform::from_translation(at),
                )),
                "create",
            )?;
            must(
                port.add_collider(
                    wall,
                    ColliderDesc::new(Shape::Cuboid {
                        half_extents_m: Vec3::new(5.0, 5.0, 1.0),
                    }),
                ),
                "collider",
            )?;
            port.step(STEP_SECONDS);
            let capsule = Shape::Capsule {
                half_height_m: 0.6,
                radius_m: 0.3,
            };
            let from = Transform::from_translation(at + DVec3::new(0.0, 0.0, 10.0));
            let hit = port.cast_shape(&capsule, from, Vec3::new(0.0, 0.0, -1.0), 50.0, None);
            let short = port.cast_shape(&capsule, from, Vec3::new(0.0, 0.0, -1.0), 5.0, None);
            let away = port.cast_shape(&capsule, from, Vec3::new(0.0, 0.0, 1.0), 50.0, None);
            let ignored =
                port.cast_shape(&capsule, from, Vec3::new(0.0, 0.0, -1.0), 50.0, Some(wall));
            must(port.remove_body(wall), "remove")?;
            let hit = hit.ok_or("the sweep missed the wall ahead of it")?;
            ensure_eq(hit.body, wall, "the body hit")?;
            // The wall's face is at +1, the capsule's side 0.3 from its axis.
            ensure((hit.distance_m - 8.7).abs() < 0.02, || {
                format!("sweep distance {} m, expected 8.7", hit.distance_m)
            })?;
            ensure(hit.normal.approx_eq(Vec3::Z, 0.02), || {
                format!("sweep normal {:?}, expected +Z", hit.normal)
            })?;
            ensure(short.is_none(), || {
                "a sweep shorter than the gap still hit".to_owned()
            })?;
            ensure(away.is_none(), || {
                "a sweep pointing away still hit".to_owned()
            })?;
            ensure(ignored.is_none(), || {
                "the ignored body was still hit".to_owned()
            })
        });
    }

    report.check("stepping by a useless time changes nothing", || {
        let start = FAR_ORIGIN + DVec3::new(0.0, 100.0, 0.0);
        let mut desc = BodyDesc::new(BodyKind::Kinematic, Transform::from_translation(start));
        desc.linear_velocity = Vec3::X;
        let body = must(port.create_body(desc), "create_body")?;
        port.step(0.0);
        port.step(f32::NAN);
        port.step(-1.0);
        let end = must(port.body_state(body), "body_state")?
            .transform
            .translation;
        must(port.remove_body(body), "remove_body")?;
        ensure(end.approx_eq(start, 1e-6), || {
            format!("body moved to {end:?}")
        })
    });

    report
}
