//! The phase 0 test scene.
//!
//! A ground slab, a turning box and an orbiting ball, placed where Santa
//! Monica Pier sits in Earth-centred coordinates. It exists to prove the whole
//! path once: server world, snapshot, loopback network, client, render port.
//! It is placed far from zero on purpose, so any adapter that loses precision
//! shows it as jitter straight away.

use crate::{ClientContext, ClientModule, ServerContext, ServerModule};
use ow_entity::Entity;
use ow_math::{DVec3, Quat, Transform, Vec3};
use ow_port_platform::{InputEvent, Key};
use ow_port_render::{CameraDesc, EnvironmentDesc, LightDesc, LightHandle, LightKind, Projection};
use ow_session::{Appearance, NetIdAllocator, PrimitiveShape, Replicated};

/// Where the scene sits: Santa Monica Pier in Earth-centred, Earth-fixed
/// metres (34.0086 N, 118.4986 W, on the WGS 84 ellipsoid).
pub const SCENE_CENTER: DVec3 = DVec3::new(-2_525_199.0, -4_650_914.0, 3_547_266.0);

/// How fast the box turns, in radians per second.
const BOX_TURN_RATE: f64 = 0.8;
/// How fast the ball circles the box, in radians per second.
const BALL_ORBIT_RATE: f64 = 1.2;
/// The radius of the ball's circle, in metres.
const BALL_ORBIT_RADIUS_M: f64 = 4.0;
/// How fast the camera circles the scene, in radians per second.
const CAMERA_ORBIT_RATE: f64 = 0.25;
/// How far the camera stays from the scene centre, in metres.
const CAMERA_DISTANCE_M: f64 = 14.0;
/// How high the camera sits above the ground, in metres.
const CAMERA_HEIGHT_M: f64 = 6.0;
/// How far from the camera shadows are drawn, in metres.
const SHADOWS_TO_M: f32 = 150.0;

/// The server side of the test scene.
#[derive(Default)]
pub struct TestSceneServer {
    turning_box: Option<Entity>,
    ball: Option<Entity>,
}

impl TestSceneServer {
    /// A scene that has not spawned anything yet.
    pub fn new() -> Self {
        Self::default()
    }

    fn spawn(
        context: &mut ServerContext<'_>,
        transform: Transform,
        appearance: Appearance,
    ) -> Entity {
        let id = match context.world.resource_mut::<NetIdAllocator>() {
            Some(ids) => ids.allocate(),
            None => {
                let mut ids = NetIdAllocator::default();
                let id = ids.allocate();
                context.world.insert_resource(ids);
                id
            }
        };
        let entity = context.world.spawn_with(Replicated { id });
        // The entity was spawned on the line above, so these cannot fail.
        let _ = context.world.insert(entity, transform);
        let _ = context.world.insert(entity, appearance);
        entity
    }
}

impl ServerModule for TestSceneServer {
    fn name(&self) -> &str {
        "test_scene"
    }

    fn start(&mut self, context: &mut ServerContext<'_>) {
        let primitive = |shape, size, color| Appearance::Primitive { shape, size, color };
        Self::spawn(
            context,
            Transform::from_translation(SCENE_CENTER + DVec3::new(0.0, -0.25, 0.0)),
            primitive(
                PrimitiveShape::Cuboid,
                Vec3::new(30.0, 0.5, 30.0),
                [0.35, 0.45, 0.35, 1.0],
            ),
        );
        self.turning_box = Some(Self::spawn(
            context,
            Transform::from_translation(SCENE_CENTER + DVec3::new(0.0, 1.0, 0.0)),
            primitive(
                PrimitiveShape::Cuboid,
                Vec3::splat(2.0),
                [0.85, 0.35, 0.2, 1.0],
            ),
        ));
        self.ball = Some(Self::spawn(
            context,
            Transform::from_translation(SCENE_CENTER + DVec3::new(BALL_ORBIT_RADIUS_M, 0.75, 0.0)),
            primitive(
                PrimitiveShape::Sphere,
                Vec3::splat(1.5),
                [0.2, 0.5, 0.9, 1.0],
            ),
        ));
    }

    fn tick(&mut self, context: &mut ServerContext<'_>) {
        let seconds = context.clock.simulated_seconds();
        if let Some(transform) = self
            .turning_box
            .and_then(|entity| context.world.get_mut::<Transform>(entity))
        {
            transform.rotation = Quat::from_rotation_y((seconds * BOX_TURN_RATE) as f32);
        }
        if let Some(transform) = self
            .ball
            .and_then(|entity| context.world.get_mut::<Transform>(entity))
        {
            let angle = seconds * BALL_ORBIT_RATE;
            let offset = DVec3::new(
                angle.cos() * BALL_ORBIT_RADIUS_M,
                0.75,
                angle.sin() * BALL_ORBIT_RADIUS_M,
            );
            transform.translation = SCENE_CENTER + offset;
        }
    }
}

/// The client side of the test scene: a sun, a sky colour and a camera that
/// circles the scene. Escape closes the application.
#[derive(Default)]
pub struct TestSceneClient {
    sun: Option<LightHandle>,
    camera_angle: f64,
}

impl TestSceneClient {
    /// A client module that has not set anything up yet.
    pub fn new() -> Self {
        Self::default()
    }
}

impl ClientModule for TestSceneClient {
    fn name(&self) -> &str {
        "test_scene"
    }

    fn start(&mut self, context: &mut ClientContext<'_>) {
        context
            .ports
            .render
            .set_environment(EnvironmentDesc::default());
        let sun = LightDesc {
            kind: LightKind::Directional {
                illuminance_lux: 80_000.0,
            },
            color: [1.0, 0.96, 0.9],
            transform: Transform::from_translation(SCENE_CENTER + DVec3::new(30.0, 60.0, 20.0))
                .looking_at(SCENE_CENTER, Vec3::Y),
            shadows_to_m: SHADOWS_TO_M,
            mask: None,
        };
        self.sun = context.ports.render.spawn_light(sun).ok();
    }

    fn frame(&mut self, context: &mut ClientContext<'_>) {
        if context.input.iter().any(|event| {
            matches!(
                event,
                InputEvent::Key {
                    key: Key::Escape,
                    pressed: true
                }
            )
        }) {
            context.request_exit();
        }
        self.camera_angle += context.elapsed_seconds * CAMERA_ORBIT_RATE;
        let eye = SCENE_CENTER
            + DVec3::new(
                self.camera_angle.cos() * CAMERA_DISTANCE_M,
                CAMERA_HEIGHT_M,
                self.camera_angle.sin() * CAMERA_DISTANCE_M,
            );
        let look_at = SCENE_CENTER + DVec3::new(0.0, 1.0, 0.0);
        context.set_camera(CameraDesc {
            transform: Transform::from_translation(eye).looking_at(look_at, Vec3::Y),
            exposure_ev100: CameraDesc::SUNLIGHT_EV100,
            projection: Projection::Perspective {
                fov_y_rad: 55.0_f32.to_radians(),
                near_m: 0.1,
                far_m: 5_000.0,
            },
            focus: None,
            follows_m: None,
        });
    }
}
