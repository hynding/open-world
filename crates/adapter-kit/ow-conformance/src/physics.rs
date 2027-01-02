//! Checks for the physics port.

use crate::report::{Report, ensure, ensure_eq, ensure_err, must};
use ow_math::{DVec3, Transform, Vec3};
use ow_port_physics::{
    BodyDesc, BodyId, BodyKind, ColliderDesc, ColliderId, JointDesc, JointId, JointKind,
    PhysicsPort, Shape, Surfaces,
};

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

/// How far a box pushed over a flat floor slides before it lies still, and how high a ball
/// let fall on it comes back up as a share of how far it fell, on these surfaces. The floor
/// is there before the surfaces are said and the things on it only after.
fn slides_and_bounces(
    port: &mut dyn PhysicsPort,
    surfaces: Surfaces,
) -> Result<(f64, f64), String> {
    const FALLS_M: f64 = 2.0;
    let floor = must(
        port.create_body(BodyDesc::new(
            BodyKind::Static,
            Transform::from_translation(FAR_ORIGIN - DVec3::Y),
        )),
        "create_body",
    )?;
    let solid = |half_extents_m: Vec3| ColliderDesc::new(Shape::Cuboid { half_extents_m });
    must(
        port.add_collider(floor, solid(Vec3::new(60.0, 1.0, 60.0))),
        "add_collider",
    )?;
    port.set_surfaces(surfaces);
    let mut pushed = BodyDesc::new(
        BodyKind::Dynamic,
        Transform::from_translation(FAR_ORIGIN + DVec3::new(-20.0, 0.26, 0.0)),
    );
    pushed.linear_velocity = Vec3::new(4.0, 0.0, 0.0);
    let pushed = must(port.create_body(pushed), "create_body")?;
    must(
        port.add_collider(pushed, solid(Vec3::new(0.5, 0.25, 0.5))),
        "add_collider",
    )?;
    let ball = must(
        port.create_body(BodyDesc::new(
            BodyKind::Dynamic,
            Transform::from_translation(FAR_ORIGIN + DVec3::new(0.0, 0.25 + FALLS_M, 10.0)),
        )),
        "create_body",
    )?;
    let round = ColliderDesc::new(Shape::Sphere { radius_m: 0.25 });
    must(port.add_collider(ball, round), "add_collider")?;
    let (mut has_hit, mut back_m) = (false, 0.0_f64);
    for _ in 0..180 {
        port.step(STEP_SECONDS);
        let up_m = must(port.body_state(ball), "body_state")?
            .transform
            .translation
            .y
            - FAR_ORIGIN.y
            - 0.25;
        has_hit |= up_m < 0.05;
        if has_hit {
            back_m = back_m.max(up_m);
        }
    }
    let went_m = must(port.body_state(pushed), "body_state")?
        .transform
        .translation
        .x
        - FAR_ORIGIN.x
        + 20.0;
    for body in [ball, pushed, floor] {
        must(port.remove_body(body), "remove_body")?;
    }
    port.set_surfaces(Surfaces::default());
    Ok((went_m, back_m / FALLS_M))
}

/// Checks [`PhysicsPort::set_surfaces`].
fn check_surfaces(port: &mut dyn PhysicsPort) -> Result<(), String> {
    let (usual_m, dead) = slides_and_bounces(port, Surfaces::default())?;
    let ice = Surfaces {
        grip: 0.05,
        bounce: 0.0,
    };
    let (on_ice_m, _) = slides_and_bounces(port, ice)?;
    let rubber = Surfaces {
        grip: 1.0,
        bounce: 0.9,
    };
    let (_, lively) = slides_and_bounces(port, rubber)?;
    ensure((0.5..3.0).contains(&usual_m) && on_ice_m > 9.0, || {
        format!("a box slides {usual_m:.2} m as usual and {on_ice_m:.2} m on ice")
    })?;
    ensure(dead < 0.1 && (0.55..1.0).contains(&lively), || {
        format!("a ball comes back {dead:.2} of the way as usual and {lively:.2} on rubber")
    })?;
    let broken = Surfaces {
        grip: f32::NAN,
        bounce: f32::INFINITY,
    };
    let (after_m, still) = slides_and_bounces(port, broken)?;
    ensure((after_m - usual_m).abs() < 0.5 && still < 0.1, || {
        format!("surfaces that are no numbers let a box slide {after_m:.2} m")
    })
}

/// A body with one collider.
fn body_with(
    port: &mut dyn PhysicsPort,
    (kind, at): (BodyKind, DVec3),
    collider: ColliderDesc,
) -> Result<BodyId, String> {
    let desc = BodyDesc::new(kind, Transform::from_translation(at));
    let body = must(port.create_body(desc), "create_body")?;
    must(port.add_collider(body, collider), "add_collider")?;
    Ok(body)
}

fn cuboid(x: f32, y: f32, z: f32) -> ColliderDesc {
    ColliderDesc::new(Shape::Cuboid {
        half_extents_m: Vec3::new(x, y, z),
    })
}

/// How far a body is above a place, in metres.
fn above(port: &dyn PhysicsPort, body: BodyId, place: DVec3) -> Result<f64, String> {
    let state = must(port.body_state(body), "body_state")?;
    Ok(state.transform.translation.y - place.y)
}

fn remove_all(port: &mut dyn PhysicsPort, bodies: &[BodyId]) -> Result<(), String> {
    for body in bodies {
        must(port.remove_body(*body), "remove_body")?;
    }
    Ok(())
}

/// Checks [`Surfaces::between`]: a box and a ball on a floor of something else.
fn check_between(port: &mut dyn PhysicsPort) -> Result<(), String> {
    const PUSHED_M_S: f32 = 4.0;
    const FALLS_M: f64 = 2.0;
    let at = FAR_ORIGIN + DVec3::new(0.0, 0.0, 300.0);
    let mut floor = cuboid(60.0, 1.0, 60.0);
    (floor.friction, floor.restitution) = (0.8, 0.0);
    let mut smooth = cuboid(0.5, 0.25, 0.5);
    smooth.friction = 0.2;
    let mut lively = ColliderDesc::new(Shape::Sphere { radius_m: 0.25 });
    lively.restitution = 0.8;
    let floor = body_with(port, (BodyKind::Static, at - DVec3::Y), floor)?;
    let pushed = at + DVec3::new(-20.0, 0.25, 0.0);
    let pushed = body_with(port, (BodyKind::Dynamic, pushed), smooth)?;
    let ball = at + DVec3::new(0.0, 0.25 + FALLS_M, 10.0);
    let ball = body_with(port, (BodyKind::Dynamic, ball), lively)?;
    must(
        port.set_body_velocity(pushed, Vec3::new(PUSHED_M_S, 0.0, 0.0), Vec3::ZERO),
        "set_body_velocity",
    )?;
    let (mut has_hit, mut back_m) = (false, 0.0_f64);
    for _ in 0..180 {
        port.step(STEP_SECONDS);
        let up_m = above(port, ball, at)? - 0.25;
        has_hit |= up_m < 0.05;
        if has_hit {
            back_m = back_m.max(up_m);
        }
    }
    let went = must(port.body_state(pushed), "body_state")?;
    let went_m = went.transform.translation.x - at.x + 20.0;
    remove_all(port, &[ball, pushed, floor])?;
    let friction = f64::from(Surfaces::between(0.8, 0.2));
    let expected_m = f64::from(PUSHED_M_S).powi(2) / (2.0 * friction * 9.81);
    ensure((went_m - expected_m).abs() < expected_m * 0.12, || {
        format!("a box slides {went_m:.2} m, expected {expected_m:.2}")
    })?;
    // It comes back with this share of its speed, and so this squared of the way.
    let expected = f64::from(Surfaces::between(0.8, 0.0)).powi(2);
    let back = back_m / FALLS_M;
    ensure((back - expected).abs() < 0.05, || {
        format!("a ball comes back {back:.2} of the way, expected {expected:.2}")
    })
}

/// Checks [`PhysicsPort::drain_contacts`]: something lands and then lies there, until it is
/// asleep and after.
fn check_contacts(port: &mut dyn PhysicsPort) -> Result<(), String> {
    let at = FAR_ORIGIN + DVec3::new(300.0, 0.0, 300.0);
    let slab = body_with(
        port,
        (BodyKind::Static, at - DVec3::Y),
        cuboid(5.0, 1.0, 5.0),
    )?;
    let ready = (BodyKind::Dynamic, at + DVec3::new(0.0, 1.5, 0.0));
    let fallen = body_with(port, ready, cuboid(0.5, 0.25, 0.5))?;
    let _ = port.drain_contacts();
    let mut told = Vec::new();
    for _ in 0..300 {
        port.step(STEP_SECONDS);
        told.extend(port.drain_contacts());
    }
    remove_all(port, &[fallen, slab])?;
    let first = told.first().ok_or("nothing was told of the landing")?;
    let pair = [first.first, first.second];
    ensure(pair.contains(&fallen) && pair.contains(&slab), || {
        format!("the contact is told of {pair:?}")
    })?;
    // It may hop once as it lands.
    ensure(told.len() <= 3, || {
        format!("one landing was told {} times", told.len())
    })
}

/// Checks that a loose body does not stay in one that nothing moves, be it ever so little:
/// people keep two centimetres from what they walk against, and push it on when it is nearer.
fn check_parting(port: &mut dyn PhysicsPort) -> Result<(), String> {
    const INTO_M: f64 = 0.018;
    const LEFT_M: f64 = 0.01;
    let at = FAR_ORIGIN + DVec3::new(-300.0, 0.0, 300.0);
    let slab = (BodyKind::Static, at - DVec3::Y);
    let slab = body_with(port, slab, cuboid(5.0, 1.0, 5.0))?;
    let crate_at = at + DVec3::new(0.0, 0.25, 0.0);
    let loose = body_with(
        port,
        (BodyKind::Dynamic, crate_at),
        cuboid(0.25, 0.25, 0.25),
    )?;
    let walker = at + DVec3::new(-0.55 + INTO_M, 0.9, 0.0);
    let capsule = ColliderDesc::new(Shape::Capsule {
        half_height_m: 0.5,
        radius_m: 0.3,
    });
    let walker = body_with(port, (BodyKind::Kinematic, walker), capsule)?;
    // The capsule's round end begins above the crate's middle, where it is at its widest.
    step_for(port, 1.0);
    let went = must(port.body_state(loose), "body_state")?;
    let went_m = went.transform.translation.x - at.x;
    remove_all(port, &[walker, loose, slab])?;
    ensure(went_m > INTO_M - LEFT_M, || {
        format!("a crate {INTO_M} m into someone was moved {went_m:.4} m")
    })
}

/// Checks a mesh of two triangles, seen from in front and from behind.
fn check_both_sides(port: &mut dyn PhysicsPort, sweeps: bool) -> Result<(), String> {
    let at = FAR_ORIGIN + DVec3::new(0.0, 0.0, 600.0);
    let corners = [[-5.0, -5.0], [5.0, -5.0], [5.0, 5.0], [-5.0, 5.0]];
    for (is_back, indices) in [(false, [0, 2, 1, 0, 3, 2]), (true, [0, 1, 2, 0, 2, 3])] {
        let sheet = ColliderDesc::new(Shape::TriangleMesh {
            vertices: corners.map(|[x, z]| [x, 0.0, z]).to_vec(),
            indices: indices.to_vec(),
        });
        let sheet = body_with(port, (BodyKind::Static, at), sheet)?;
        let ball = at + DVec3::new(1.0, 1.5, 0.5);
        let round = ColliderDesc::new(Shape::Sphere { radius_m: 0.5 });
        let ball = body_with(port, (BodyKind::Dynamic, ball), round)?;
        step_for(port, 3.0);
        let rests_m = above(port, ball, at)?;
        let mut wrong = None;
        for up in [1.0_f32, -1.0] {
            let side = DVec3::new(-2.0, f64::from(up), 0.5);
            let toward = Vec3::new(0.0, -up, 0.0);
            let normal = Vec3::new(0.0, up, 0.0);
            let seen = port.raycast(at + side * 2.0, toward, 10.0, None);
            if !seen.is_some_and(|hit| {
                (hit.distance_m - 2.0).abs() < 0.01 && hit.normal.approx_eq(normal, 0.01)
            }) {
                wrong = wrong.or(Some(format!("a ray from {up} m up finds {seen:?}")));
            }
            if !sweeps {
                continue;
            }
            // Across it already, with its middle a little to this side.
            let from = Transform::from_translation(at + DVec3::new(-2.0, f64::from(up) * 0.1, 0.5));
            let shape = Shape::Sphere { radius_m: 0.3 };
            let out = port.cast_shape(&shape, from, normal, 1.0, None);
            let further = port.cast_shape(&shape, from, toward, 1.0, None);
            if out.is_some() || further.is_none_or(|hit| hit.distance_m > 0.01) {
                wrong = wrong.or(Some(format!(
                    "across it from {up}: out of it {out:?}, further in {further:?}"
                )));
            }
        }
        remove_all(port, &[ball, sheet])?;
        // What falls on the back of one may go through it or stay.
        ensure(is_back || (rests_m - 0.5).abs() < 0.05, || {
            format!("a ball rests {rests_m:.2} m above a sheet wound {indices:?}, expected 0.5")
        })?;
        if let Some(wrong) = wrong {
            return Err(format!("a sheet wound {indices:?}: {wrong}"));
        }
    }
    Ok(())
}

/// A box stays where it is in the world, and a ray finds it there, when the origin moves: before
/// the next step and after it.
fn check_origin(port: &mut dyn PhysicsPort) -> Result<(), String> {
    let at = FAR_ORIGIN + DVec3::new(5.0, 0.0, 400.0);
    let wall = must(
        port.create_body(BodyDesc::new(
            BodyKind::Static,
            Transform::from_translation(at),
        )),
        "create",
    )?;
    must(port.add_collider(wall, cuboid(1.0, 1.0, 1.0)), "collider")?;
    port.step(STEP_SECONDS);
    port.set_origin(FAR_ORIGIN + DVec3::new(2_000.0, 0.0, 0.0));
    let from = at + DVec3::new(0.0, 10.0, 0.0);
    let down = Vec3::new(0.0, -1.0, 0.0);
    let before = port.raycast(from, down, 50.0, None);
    port.step(STEP_SECONDS);
    let after = port.raycast(from, down, 50.0, None);
    let state = port.body_state(wall);
    must(port.remove_body(wall), "remove")?;
    port.set_origin(FAR_ORIGIN);
    let place = must(state, "state")?.transform.translation;
    ensure(place.approx_eq(at, 1e-3), || {
        format!("the box went from {at:?} to {place:?}")
    })?;
    for (hit, when) in [(before, "before"), (after, "after")] {
        let hit = hit.ok_or_else(|| format!("the ray missed the box {when} the step"))?;
        ensure((hit.distance_m - 9.0).abs() < 0.01, || {
            format!("hit at {} m {when} the step, expected 9", hit.distance_m)
        })?;
    }
    Ok(())
}

/// Shapes that cannot be are refused.
fn check_bad_shapes(port: &mut dyn PhysicsPort) -> Result<(), String> {
    let desc = BodyDesc::new(BodyKind::Static, Transform::from_translation(FAR_ORIGIN));
    let body = must(port.create_body(desc), "create")?;
    let corners = || vec![[0.0; 3]; 3];
    let bad = [
        Shape::Sphere { radius_m: 0.0 },
        Shape::Cuboid {
            half_extents_m: Vec3::new(1.0, f32::NAN, 1.0),
        },
        Shape::TriangleMesh {
            vertices: corners(),
            indices: vec![0, 1, 7],
        },
        Shape::TriangleMesh {
            vertices: corners(),
            indices: vec![0, 1],
        },
        Shape::HeightField {
            heights_m: vec![0.0; 4],
            rows: 2,
            columns: 2,
            size_m: [1.0, 1.0],
        },
    ];
    let taken: Vec<usize> = (0..)
        .zip(bad)
        .filter_map(|(at, shape)| {
            let added = port.add_collider(body, ColliderDesc::new(shape));
            added.is_ok().then_some(at)
        })
        .collect();
    must(port.remove_body(body), "remove")?;
    ensure(taken.is_empty(), || format!("took bad shapes {taken:?}"))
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

        if capabilities.triangle_meshes {
            report.check("a mesh worked out ahead holds what the mesh would", || {
                let rests_at_m = |port: &mut dyn PhysicsPort, shape: Shape, east_m: f64| {
                    let at = FAR_ORIGIN + DVec3::new(east_m, 0.0, -200.0);
                    let place =
                        |up_m: f64| Transform::from_translation(at + DVec3::new(0.3, up_m, 0.2));
                    let ground = must(
                        port.create_body(BodyDesc::new(
                            BodyKind::Static,
                            Transform::from_translation(at),
                        )),
                        "create the mesh's body",
                    )?;
                    must(
                        port.add_collider(ground, ColliderDesc::new(shape)),
                        "add the mesh",
                    )?;
                    let ball = must(
                        port.create_body(BodyDesc::new(BodyKind::Dynamic, place(2.0))),
                        "create a ball",
                    )?;
                    must(
                        port.add_collider(ball, ColliderDesc::new(Shape::Sphere { radius_m: 0.5 })),
                        "add the ball's shape",
                    )?;
                    step_for(port, 3.0);
                    let rests = must(port.body_state(ball), "body_state")?;
                    must(port.remove_body(ball), "remove the ball")?;
                    must(port.remove_body(ground), "remove the mesh")?;
                    Ok::<f64, String>(rests.transform.translation.y - at.y)
                };
                let mesh = Shape::TriangleMesh {
                    vertices: vec![
                        [-5.0, 0.0, -5.0],
                        [-5.0, 0.0, 5.0],
                        [5.0, 0.0, 5.0],
                        [5.0, 0.0, -5.0],
                    ],
                    indices: vec![0, 1, 2, 0, 2, 3],
                };
                let maker = port.shape_maker();
                let given = mesh.clone();
                // On another thread, as it is meant to be used.
                let ready = std::thread::spawn(move || maker(given))
                    .join()
                    .map_err(|_| "the shape maker panicked".to_owned())?;
                let plain_m = rests_at_m(port, mesh, 0.0)?;
                let ready_m = rests_at_m(port, ready, 0.0)?;
                ensure((plain_m - 0.5).abs() < 0.05, || {
                    format!("the ball rests {plain_m} m up on the plain mesh")
                })?;
                ensure((plain_m - ready_m).abs() < 1e-3, || {
                    format!("{plain_m} m up on the plain mesh, {ready_m} m on the ready one")
                })
            });
            report.check("a ready mesh comes back from its bytes", || {
                let Some(packer) = port.shape_packer() else {
                    return Ok(());
                };
                let mesh = Shape::TriangleMesh {
                    vertices: vec![[-5.0, 0.0, -5.0], [-5.0, 0.0, 5.0], [5.0, 0.0, 5.0]],
                    indices: vec![0, 1, 2],
                };
                let bytes =
                    (packer.pack)(&port.shape_maker()(mesh)).ok_or("a ready mesh has no bytes")?;
                let back = (packer.unpack)(&bytes).ok_or("its bytes are of nothing")?;
                ensure((packer.pack)(&back).as_ref() == Some(&bytes), || {
                    "it came back as another".to_owned()
                })?;
                ensure((packer.unpack)(&bytes[..bytes.len() / 2]).is_none(), || {
                    "half of the bytes passed for a mesh".to_owned()
                })?;
                let body = must(
                    port.create_body(BodyDesc::new(
                        BodyKind::Static,
                        Transform::from_translation(FAR_ORIGIN),
                    )),
                    "create a body",
                )?;
                must(
                    port.add_collider(body, ColliderDesc::new(back)),
                    "add what came back",
                )?;
                must(port.remove_body(body), "remove_body")
            });
            report.check("a bad mesh is refused after the maker as before it", || {
                let bad = Shape::TriangleMesh {
                    vertices: vec![[0.0; 3]; 3],
                    indices: vec![0, 1, 7],
                };
                let made = port.shape_maker()(bad);
                let body = must(
                    port.create_body(BodyDesc::new(
                        BodyKind::Static,
                        Transform::from_translation(FAR_ORIGIN),
                    )),
                    "create a body",
                )?;
                ensure_err(
                    port.add_collider(body, ColliderDesc::new(made)),
                    "add_collider",
                )?;
                must(port.remove_body(body), "remove_body")
            });
        }

        report.check("surfaces grip and bounce as the world says", || {
            check_surfaces(port)
        });
        report.check("two surfaces meet halfway between theirs", || {
            check_between(port)
        });
        report.check("a contact is told once, when it begins", || {
            check_contacts(port)
        });
        report.check("a body pushes a loose one out of itself", || {
            check_parting(port)
        });
        if capabilities.triangle_meshes {
            report.check(
                "a mesh is met from both sides and carries on its front",
                || check_both_sides(port, capabilities.shape_casts),
            );
        }

        report.check("shapes that cannot be are refused", || {
            check_bad_shapes(port)
        });

        report.check("moving the origin leaves bodies where they are", || {
            check_origin(port)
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

    if capabilities.joints {
        check_joints(port, &mut report);
    } else {
        report.check("an adapter without joints says so", || {
            let desc = arm_on_a_post(BodyId(1), BodyId(2), BALL);
            ensure_err(port.create_joint(desc), "create_joint")?;
            ensure_err(port.remove_joint(JointId(1)), "remove_joint")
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

/// Half the length of the arm the joint checks hang on a post, in metres.
const ARM_HALF_M: f32 = 0.5;
/// How far the ball joint of the checks may swing, in radians.
const SWING_RAD: f32 = 0.6;
/// How far it may twist, in radians.
const TWIST_RAD: f32 = 0.4;
/// How far the hinge of the checks may turn: a little one way and more the
/// other, in radians.
const HINGE_RAD: (f32, f32) = (-0.2, 0.9);
/// How far past a limit a joint may be found, in radians.
const LIMIT_SLACK_RAD: f32 = 0.12;
/// The ball joint of the checks: an arm along Y.
const BALL: JointKind = JointKind::Ball {
    axis: Vec3::Y,
    swing_rad: SWING_RAD,
    twist_rad: TWIST_RAD,
};
/// The hinge of the checks, about X.
const HINGE: JointKind = JointKind::Hinge {
    axis: Vec3::X,
    least_rad: HINGE_RAD.0,
    most_rad: HINGE_RAD.1,
};

/// A joint at the middle of `post` and the top end of `arm`.
fn arm_on_a_post(post: BodyId, arm: BodyId, kind: JointKind) -> JointDesc {
    JointDesc {
        first: post,
        second: arm,
        first_anchor_m: Vec3::ZERO,
        second_anchor_m: Vec3::new(0.0, ARM_HALF_M, 0.0),
        kind,
    }
}

/// Makes a post that does not move and a weightless arm hanging from it.
fn post_and_arm(port: &mut dyn PhysicsPort, at: DVec3) -> Result<(BodyId, BodyId), String> {
    let post = must(
        port.create_body(BodyDesc::new(
            BodyKind::Static,
            Transform::from_translation(at),
        )),
        "create post",
    )?;
    must(
        port.add_collider(post, ColliderDesc::new(Shape::Sphere { radius_m: 0.2 })),
        "post collider",
    )?;
    let mut desc = BodyDesc::new(
        BodyKind::Dynamic,
        Transform::from_translation(at - DVec3::new(0.0, f64::from(ARM_HALF_M), 0.0)),
    );
    desc.gravity_scale = 0.0;
    let arm = must(port.create_body(desc), "create arm")?;
    let mut collider = ColliderDesc::new(Shape::Cuboid {
        half_extents_m: Vec3::new(0.1, ARM_HALF_M, 0.1),
    });
    collider.density_kg_m3 = 100.0;
    must(port.add_collider(arm, collider), "arm collider")?;
    Ok((post, arm))
}

/// Turns the arm for two seconds with a steady turning force, and returns
/// how its axes then lie.
fn turned_by(
    port: &mut dyn PhysicsPort,
    at: DVec3,
    kind: JointKind,
    torque: Vec3,
) -> Result<(Vec3, Vec3), String> {
    let (post, arm) = post_and_arm(port, at)?;
    must(
        port.create_joint(arm_on_a_post(post, arm, kind)),
        "create_joint",
    )?;
    for _ in 0..120 {
        must(port.apply_torque(arm, torque), "apply_torque")?;
        port.step(STEP_SECONDS);
    }
    let state = must(port.body_state(arm), "body_state")?;
    must(port.remove_body(arm), "remove arm")?;
    must(port.remove_body(post), "remove post")?;
    let held = state.transform.translation
        + state
            .transform
            .rotation
            .rotate(Vec3::new(0.0, ARM_HALF_M, 0.0))
            .as_dvec3();
    ensure(held.approx_eq(at, 0.03), || {
        format!("the arm's end is {} m off its joint", held.distance(at))
    })?;
    Ok((
        state.transform.rotation.rotate(Vec3::Y),
        state.transform.rotation.rotate(Vec3::Z),
    ))
}

/// The checks of an adapter that has joints.
fn check_joints(port: &mut dyn PhysicsPort, report: &mut Report) {
    let at = FAR_ORIGIN + DVec3::new(-600.0, 200.0, 0.0);

    report.check("a hanging body stays on its joint", || {
        let (post, arm) = post_and_arm(port, at)?;
        let joint = must(
            port.create_joint(arm_on_a_post(post, arm, BALL)),
            "create_joint",
        )?;
        must(
            port.apply_impulse(arm, Vec3::new(4.0, -2.0, 3.0)),
            "apply_impulse",
        )?;
        step_for(port, 1.0);
        let state = must(port.body_state(arm), "body_state")?;
        let off_m = state.transform.translation.distance(at);
        ensure((off_m - f64::from(ARM_HALF_M)).abs() < 0.03, || {
            format!("the arm's middle is {off_m} m from its joint, expected {ARM_HALF_M}")
        })?;
        // Let go, it flies off.
        must(port.remove_joint(joint), "remove_joint")?;
        must(
            port.set_body_velocity(arm, Vec3::new(3.0, 0.0, 0.0), Vec3::ZERO),
            "set_body_velocity",
        )?;
        step_for(port, 1.0);
        let free_m = must(port.body_state(arm), "body_state")?
            .transform
            .translation
            .distance(at);
        must(port.remove_body(arm), "remove arm")?;
        must(port.remove_body(post), "remove post")?;
        ensure(free_m > 2.0, || {
            format!("the arm let go is still {free_m} m from the post")
        })
    });

    report.check("a ball joint swings as far as its limit", || {
        for torque in [Vec3::X, Vec3::Z, Vec3::new(-0.7, 0.0, 0.7)] {
            let (along, _) = turned_by(port, at, BALL, torque * 4.0)?;
            let swung = along.dot(Vec3::Y).clamp(-1.0, 1.0).acos();
            ensure((swung - SWING_RAD).abs() < LIMIT_SLACK_RAD, || {
                format!("pushed about {torque:?} it swung {swung} rad, limit {SWING_RAD}")
            })?;
        }
        Ok(())
    });

    report.check("a ball joint twists as far as its limit", || {
        for way in [1.0, -1.0] {
            let (_, side) = turned_by(port, at, BALL, Vec3::Y * way)?;
            // Turning right-handed about Y takes Z towards X.
            let twisted = side.x.atan2(side.z);
            ensure((twisted - TWIST_RAD * way).abs() < LIMIT_SLACK_RAD, || {
                format!("it twisted {twisted} rad, limit {}", TWIST_RAD * way)
            })?;
        }
        Ok(())
    });

    report.check("a hinge turns between its limits and no other way", || {
        for (way, limit) in [(1.0, HINGE_RAD.1), (-1.0, HINGE_RAD.0)] {
            let (along, _) = turned_by(port, at, HINGE, Vec3::X * (4.0 * way))?;
            // Turning right-handed about X takes Y towards Z.
            let turned = along.z.atan2(along.y);
            ensure((turned - limit).abs() < LIMIT_SLACK_RAD, || {
                format!("it turned {turned} rad, limit {limit}")
            })?;
        }
        let (along, _) = turned_by(port, at, HINGE, Vec3::Z * 4.0)?;
        ensure(along.x.abs() < LIMIT_SLACK_RAD, || {
            format!("pushed sideways the hinge leant to {along:?}")
        })
    });

    report.check(
        "a joint goes with its body, and nonsense is refused",
        || {
            let (post, arm) = post_and_arm(port, at)?;
            ensure_err(
                port.create_joint(arm_on_a_post(post, post, BALL)),
                "joining a body to itself",
            )?;
            ensure_err(
                port.create_joint(arm_on_a_post(post, BodyId(0xDEAD_BEEF), BALL)),
                "joining a body that does not exist",
            )?;
            let joint = must(
                port.create_joint(arm_on_a_post(post, arm, HINGE)),
                "create_joint",
            )?;
            must(port.remove_body(arm), "remove arm")?;
            ensure_err(port.remove_joint(joint), "remove_joint after its body")?;
            step_for(port, 0.1);
            must(port.remove_body(post), "remove post")
        },
    );
}
