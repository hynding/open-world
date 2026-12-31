#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
//! The whole path, headless: server world to client scene through the ports.

use ow_null::{HeadlessHost, NullRender};
use ow_port_platform::{FrameControl, FrameHandler, HostPort, InputEvent, Key, PlatformPort};
use ow_port_render::RenderPort;
use ow_runtime::test_scene::{SCENE_CENTER, TestSceneClient, TestSceneServer};
use ow_runtime::{ClientPorts, ServerPorts, Simulation};
use std::sync::{Arc, Mutex};

const FRAME: f64 = 1.0 / 60.0;

fn test_scene() -> Simulation {
    let mut simulation = Simulation::single_player(ServerPorts::null(), ClientPorts::null(), 60.0);
    simulation
        .server_mut()
        .unwrap()
        .add_module(Box::new(TestSceneServer::new()));
    simulation
        .client_mut()
        .unwrap()
        .add_module(Box::new(TestSceneClient::new()));
    simulation
}

#[test]
fn the_server_world_reaches_the_renderer_through_the_network_port() {
    let mut simulation = test_scene();
    for _ in 0..120 {
        assert_eq!(simulation.advance(FRAME), FrameControl::Continue);
    }
    let server = simulation.server().unwrap();
    let client = simulation.client().unwrap();
    assert!(
        (119..=120).contains(&server.clock().tick().0),
        "tick {:?}",
        server.clock().tick()
    );
    assert_eq!(server.world().entity_count(), 3);
    assert!(client.snapshots_received() >= 119);
    assert_eq!(client.snapshot().entities.len(), 3);
    let stats = client.ports().render.stats();
    assert_eq!(stats.instances, 3, "one instance per replicated entity");
    assert_eq!(stats.lights, 1);
}

#[test]
fn two_runs_with_the_same_frame_times_end_in_the_same_state() {
    let run = || {
        let mut simulation = test_scene();
        for frame in 0..500 {
            // Uneven frame times, as a real display would give.
            simulation.advance(if frame % 3 == 0 { 0.021 } else { 0.012 });
        }
        simulation.client().unwrap().snapshot().clone()
    };
    assert_eq!(run(), run());
}

#[test]
fn the_ball_orbits_at_the_expected_radius_far_from_zero() {
    let mut simulation = test_scene();
    for _ in 0..90 {
        simulation.advance(FRAME);
    }
    let snapshot = simulation.client().unwrap().snapshot();
    let ball = &snapshot.entities[2];
    let offset = ball.transform.translation - SCENE_CENTER;
    let radius = (offset.x * offset.x + offset.z * offset.z).sqrt();
    assert!((radius - 4.0).abs() < 1e-6, "radius {radius}");
}

/// A render adapter shared with the test so it can inspect the origin.
struct SharedRender(Arc<Mutex<NullRender>>);

macro_rules! forward {
    ($($name:ident(&mut self $(, $arg:ident: $ty:ty)*) -> $ret:ty;)*) => {
        $(fn $name(&mut self $(, $arg: $ty)*) -> $ret { self.0.lock().unwrap().$name($($arg),*) })*
    };
}

impl RenderPort for SharedRender {
    fn capabilities(&self) -> ow_port_render::RenderCapabilities {
        self.0.lock().unwrap().capabilities()
    }
    fn stats(&self) -> ow_port_render::RenderStats {
        self.0.lock().unwrap().stats()
    }
    forward! {
        create_mesh(&mut self, m: ow_port_render::MeshData) -> Result<ow_port_render::MeshHandle, ow_port_render::RenderError>;
        destroy_mesh(&mut self, m: ow_port_render::MeshHandle) -> Result<(), ow_port_render::RenderError>;
        create_texture(&mut self, t: ow_port_render::TextureData) -> Result<ow_port_render::TextureHandle, ow_port_render::RenderError>;
        destroy_texture(&mut self, t: ow_port_render::TextureHandle) -> Result<(), ow_port_render::RenderError>;
        create_material(&mut self, m: ow_port_render::MaterialDesc) -> Result<ow_port_render::MaterialHandle, ow_port_render::RenderError>;
        set_material_look(&mut self, m: ow_port_render::MaterialHandle, c: [f32; 4], r: f32) -> Result<(), ow_port_render::RenderError>;
        destroy_material(&mut self, m: ow_port_render::MaterialHandle) -> Result<(), ow_port_render::RenderError>;
        spawn_instance(&mut self, i: ow_port_render::InstanceDesc) -> Result<ow_port_render::InstanceHandle, ow_port_render::RenderError>;
        set_instance_transform(&mut self, i: ow_port_render::InstanceHandle, t: ow_math::Transform) -> Result<(), ow_port_render::RenderError>;
        set_instance_visible(&mut self, i: ow_port_render::InstanceHandle, v: bool) -> Result<(), ow_port_render::RenderError>;
        despawn_instance(&mut self, i: ow_port_render::InstanceHandle) -> Result<(), ow_port_render::RenderError>;
        spawn_light(&mut self, l: ow_port_render::LightDesc) -> Result<ow_port_render::LightHandle, ow_port_render::RenderError>;
        update_light(&mut self, l: ow_port_render::LightHandle, d: ow_port_render::LightDesc) -> Result<(), ow_port_render::RenderError>;
        despawn_light(&mut self, l: ow_port_render::LightHandle) -> Result<(), ow_port_render::RenderError>;
        set_camera(&mut self, c: ow_port_render::CameraDesc) -> ();
        set_environment(&mut self, e: ow_port_render::EnvironmentDesc) -> ();
        set_sea(&mut self, s: ow_port_render::SeaDesc) -> ();
        set_sharpness(&mut self, s: f32) -> ();
        set_origin(&mut self, o: ow_math::DVec3) -> ();
        take_picture(&mut self, n: &str) -> Result<String, ow_port_render::RenderError>;
        copy_picture(&mut self, p: u32) -> Result<ow_port_render::PictureRequest, ow_port_render::RenderError>;
        copied_pictures(&mut self) -> Vec<ow_port_render::CopiedPicture>;
    }
}

#[test]
fn the_render_origin_is_moved_next_to_the_camera() {
    let shared = Arc::new(Mutex::new(NullRender::new()));
    let mut client_ports = ClientPorts::null();
    client_ports.render = Box::new(SharedRender(Arc::clone(&shared)));
    let mut simulation = Simulation::single_player(ServerPorts::null(), client_ports, 60.0);
    simulation
        .server_mut()
        .unwrap()
        .add_module(Box::new(TestSceneServer::new()));
    simulation
        .client_mut()
        .unwrap()
        .add_module(Box::new(TestSceneClient::new()));
    for _ in 0..10 {
        simulation.advance(FRAME);
    }
    let render = shared.lock().unwrap();
    let camera = render.camera().transform.translation;
    assert!(
        (camera - render.origin()).length() < 2_000.0,
        "origin is {} m from the camera",
        (camera - render.origin()).length()
    );
    assert!(
        render.origin().length() > 6.0e6,
        "origin was never moved from zero"
    );
}

#[test]
fn escape_closes_the_application() {
    struct EscapeOnce(bool);
    impl PlatformPort for EscapeOnce {
        fn capabilities(&self) -> ow_port_platform::PlatformCapabilities {
            ow_null::NullPlatform::new().capabilities()
        }
        fn viewport(&self) -> ow_port_platform::Viewport {
            ow_port_platform::Viewport::default()
        }
        fn poll_input(&mut self) -> Vec<InputEvent> {
            if std::mem::replace(&mut self.0, true) {
                Vec::new()
            } else {
                vec![InputEvent::Key {
                    key: Key::Escape,
                    pressed: true,
                }]
            }
        }
        fn set_pointer_captured(&mut self, _captured: bool) {}
        fn watch_tilt(&mut self, _watched: bool) {}
        fn rumble(&mut self, _rumble: ow_port_platform::Rumble) {}
        fn copy_text(&mut self, _: &str) -> Result<(), String> {
            Ok(())
        }
        fn request_exit(&mut self) {}
    }
    let mut client_ports = ClientPorts::null();
    client_ports.platform = Box::new(EscapeOnce(false));
    let mut simulation = Simulation::single_player(ServerPorts::null(), client_ports, 60.0);
    simulation
        .client_mut()
        .unwrap()
        .add_module(Box::new(TestSceneClient::new()));
    assert_eq!(simulation.frame(FRAME), FrameControl::Exit);
}

#[test]
fn a_dedicated_server_ticks_under_a_headless_host() {
    struct Counting(Simulation, Arc<Mutex<u64>>);
    impl FrameHandler for Counting {
        fn frame(&mut self, elapsed_seconds: f64) -> FrameControl {
            let control = self.0.frame(elapsed_seconds);
            *self.1.lock().unwrap() = self.0.server().unwrap().clock().tick().0;
            control
        }
    }
    let mut simulation = Simulation::dedicated_server(ServerPorts::null(), 60.0);
    simulation
        .server_mut()
        .unwrap()
        .add_module(Box::new(TestSceneServer::new()));
    let ticks = Arc::new(Mutex::new(0));
    Box::new(HeadlessHost::new(600, FRAME))
        .run(Box::new(Counting(simulation, Arc::clone(&ticks))))
        .unwrap();
    let ticks = *ticks.lock().unwrap();
    assert!((599..=600).contains(&ticks), "{ticks} ticks in 600 frames");
}
