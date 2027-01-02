#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
//! The Earth viewer, headless: a small made-up tileset streamed through the
//! null adapters.

use ow_built::{
    Building, BuiltTile, GeoPoint, Label, LabelKind, Road, RoadKind, RoadPoint, Roof, Tree,
    TreeSpecies,
};
use ow_geo::{Geodetic, TileId, great_circle_distance_m};
use ow_null::NullGeodata;
use ow_port_geodata::TileAddress;
use ow_port_platform::{FrameControl, InputEvent, Key, PlatformPort};
use ow_port_task::{Job, TaskCapabilities, TaskId, TaskOutput, TaskPort};
use ow_runtime::earth::{CameraPose, EarthViewer, EarthViewerConfig, Tour, TourStop};
use ow_runtime::play::{PlayConfig, PlayServer};
use ow_runtime::{
    Client, ClientContext, ClientModule, ClientPorts, Server, ServerPorts, Simulation,
};
use ow_sky::WorldTime;
use ow_terrain::TerrainTile;
use ow_viewer::{Atlas, AtlasArea, AtlasPlace, PlaceKind};
use ow_world::{QualityTier, TilesetIndex};
use std::collections::VecDeque;
use std::sync::{Arc, Mutex};

const FRAME: f64 = 1.0 / 60.0;
const SAMPLES: u16 = 17;
/// The height of the made-up ground, in metres.
const GROUND_M: f32 = 120.0;
const FINEST: u8 = 12;

fn pier(height_m: f64, pitch_deg: f64) -> CameraPose {
    CameraPose::from_degrees(34.0086, -118.4986, height_m, 0.0, pitch_deg)
}

/// A tileset that covers the globe to level 3 and the pier to `FINEST`.
fn geodata() -> NullGeodata {
    let mut index = TilesetIndex::new("terrain", "base", SAMPLES, "made up for a test");
    let mut geodata = NullGeodata::new();
    let place = Geodetic::from_degrees(34.0086, -118.4986, 0.0);
    for level in 0..=FINEST {
        let (x0, y0, x1, y1) = if level <= 3 {
            (0, 0, TileId::columns(level) - 1, TileId::rows(level) - 1)
        } else {
            let at = TileId::containing(level, place.latitude_rad, place.longitude_rad);
            // Whole sibling groups, so every parent has all four children.
            (at.x & !1, at.y & !1, at.x | 1, at.y | 1)
        };
        index.add_range(level, x0, y0, x1, y1);
        for y in y0..=y1 {
            for x in x0..=x1 {
                let id = TileId::new(level, x, y).unwrap();
                let tile = TerrainTile::flat(id, SAMPLES, GROUND_M).unwrap();
                let address = TileAddress {
                    layer: "terrain".to_owned(),
                    state: "base".to_owned(),
                    level,
                    x,
                    y,
                };
                geodata.insert_tile(address, tile.encode());
            }
        }
    }
    geodata.insert_index("terrain", "base", index.to_text().into_bytes());
    geodata
}

/// Shares a viewer between the test and the client that runs it.
struct Shared(Arc<Mutex<EarthViewer>>);

impl ClientModule for Shared {
    fn name(&self) -> &str {
        "shared_viewer"
    }
    fn start(&mut self, context: &mut ClientContext<'_>) {
        self.0.lock().unwrap().start(context);
    }
    fn frame(&mut self, context: &mut ClientContext<'_>) {
        self.0.lock().unwrap().frame(context);
    }
}

fn viewer(config: EarthViewerConfig) -> (Simulation, Arc<Mutex<EarthViewer>>) {
    let mut ports = ClientPorts::null();
    ports.geodata = Box::new(geodata());
    let mut simulation = Simulation::single_player(ServerPorts::null(), ports, 60.0);
    let viewer = Arc::new(Mutex::new(EarthViewer::new(config)));
    simulation
        .client_mut()
        .unwrap()
        .add_module(Box::new(Shared(viewer.clone())));
    (simulation, viewer)
}

fn config(start: CameraPose) -> EarthViewerConfig {
    EarthViewerConfig {
        tier: Some(QualityTier::High),
        adaptive_detail: false,
        time_rate: 0.0,
        ..EarthViewerConfig::new(start, WorldTime::from_utc(2024, 9, 4, 20, 0, 0.0))
    }
}

fn run_until_settled(simulation: &mut Simulation, viewer: &Arc<Mutex<EarthViewer>>) -> u32 {
    for frame in 0..2_000 {
        assert_eq!(simulation.advance(FRAME), FrameControl::Continue);
        if frame > 2 && viewer.lock().unwrap().is_settled() {
            return frame;
        }
    }
    panic!(
        "the terrain never settled: {:?}",
        viewer.lock().unwrap().terrain_stats()
    );
}

fn client(simulation: &Simulation) -> &Client {
    simulation.client().unwrap()
}

#[test]
fn from_orbit_the_whole_globe_is_drawn_coarsely() {
    let (mut simulation, viewer) = viewer(config(pier(20_000_000.0, -90.0)));
    run_until_settled(&mut simulation, &viewer);
    let stats = viewer.lock().unwrap().terrain_stats();
    assert!(stats.shown >= 2, "{stats:?}");
    assert!(stats.finest_level_shown <= 3, "{stats:?}");
    let render = client(&simulation).ports().render.stats();
    // The stars, the sun, the moon and the rim of the air, and no sky.
    let heavens = viewer.lock().unwrap().heavens_stats();
    assert_eq!((heavens.meshes, heavens.materials), (4, 1), "{heavens:?}");
    // The clouds of the whole globe are one thing more.
    assert_eq!(render.instances, stats.loaded + heavens.meshes + 1);
    assert_eq!(render.lights, 1, "one sun");
}

#[test]
fn near_the_ground_the_finest_tiles_are_drawn_and_the_camera_stands_on_them() {
    let (mut simulation, viewer) = viewer(config(pier(0.0, -10.0)));
    run_until_settled(&mut simulation, &viewer);
    let stats = viewer.lock().unwrap().terrain_stats();
    assert_eq!(stats.finest_level_shown, FINEST, "{stats:?}");
    let height = viewer.lock().unwrap().pose().position.height_m;
    assert!(
        (height - (f64::from(GROUND_M) + 1.7)).abs() < 0.05,
        "the camera rests at eye height on the ground, not at {height}"
    );
}

/// Jobs that are finished some polls after they are asked for, and not in
/// the order they were asked for, as on threads.
#[derive(Default)]
struct SlowTasks {
    /// How many jobs it says it can run at once. With one, tiles are made a
    /// step at a time.
    parallelism: u32,
    /// Whether it says that errands are run apart, by another copy of the
    /// program.
    has_helpers: bool,
    next: u64,
    waiting: VecDeque<(u32, TaskId, Job)>,
}

impl TaskPort for SlowTasks {
    fn capabilities(&self) -> TaskCapabilities {
        TaskCapabilities {
            adapter_name: "slow".to_owned(),
            parallelism: self.parallelism,
            runs_inline: false,
        }
    }

    fn spawn(&mut self, _priority: f32, job: Job) -> TaskId {
        self.next += 1;
        let polls = 1 + (self.next % 3) as u32 * 4;
        self.waiting.push_back((polls, TaskId(self.next), job));
        TaskId(self.next)
    }

    fn runs_errands_apart(&self) -> bool {
        self.has_helpers
    }

    fn poll(&mut self) -> Vec<(TaskId, TaskOutput)> {
        let (done, waiting) = std::mem::take(&mut self.waiting)
            .into_iter()
            .map(|(polls, id, job)| (polls - 1, id, job))
            .partition(|(polls, _, _)| *polls == 0);
        self.waiting = waiting;
        let done: VecDeque<(u32, TaskId, Job)> = done;
        done.into_iter().map(|(_, id, job)| (id, job())).collect()
    }

    fn pending(&self) -> usize {
        self.waiting.len()
    }
}

#[test]
fn tiles_made_beside_the_frame_come_to_the_same_picture() {
    let (mut simulation, at_once) =
        city_viewer(geodata_with_city("base"), config(pier(300.0, -30.0)));
    run_until_settled(&mut simulation, &at_once);
    let inline = client(&simulation).ports().render.stats();

    let shown = |viewer: &Arc<Mutex<EarthViewer>>| {
        let viewer = viewer.lock().unwrap();
        (viewer.terrain_stats(), viewer.built_stats())
    };
    for (parallelism, has_helpers) in [(4, false), (1, false), (1, true)] {
        let (mut simulation, beside) =
            city_viewer(geodata_with_city("base"), config(pier(300.0, -30.0)));
        simulation.client_mut().unwrap().ports_mut().task = Box::new(SlowTasks {
            parallelism,
            has_helpers,
            ..SlowTasks::default()
        });
        run_until_settled(&mut simulation, &beside);
        assert_eq!(client(&simulation).ports().render.stats(), inline);
        assert_eq!(shown(&beside), shown(&at_once));
    }
}

#[test]
fn each_loaded_tile_holds_one_mesh_one_material_and_one_instance() {
    let (mut simulation, viewer) = viewer(config(pier(300.0, -30.0)));
    run_until_settled(&mut simulation, &viewer);
    let near = client(&simulation).ports().render.stats();
    let wild = viewer.lock().unwrap().flora_stats();
    assert!(wild.cells > 0 && wild.plants > 0, "{wild:?}");
    assert_eq!(near.meshes, near.instances);
    let heavens = viewer.lock().unwrap().heavens_stats();
    // Every mesh of wild plants shares one material.
    assert_eq!(
        near.materials - heavens.materials,
        near.instances - heavens.meshes - wild.meshes + 1
    );
}

#[test]
fn a_tour_carries_the_camera_from_orbit_to_the_ground_without_losing_the_origin() {
    let tour = Tour::new(vec![
        TourStop {
            at_seconds: 0.0,
            pose: pier(15_000_000.0, -90.0),
        },
        TourStop {
            at_seconds: 6.0,
            pose: pier(400.0, -20.0),
        },
    ]);
    let (mut simulation, viewer) = viewer(EarthViewerConfig {
        tour: Some(tour),
        ..config(pier(15_000_000.0, -90.0))
    });
    for _ in 0..480 {
        simulation.advance(FRAME);
    }
    let pose = viewer.lock().unwrap().pose();
    assert!((pose.position.height_m - 400.0).abs() < 1.0, "{pose:?}");
    run_until_settled(&mut simulation, &viewer);
    assert_eq!(
        viewer.lock().unwrap().terrain_stats().finest_level_shown,
        FINEST
    );
}

#[test]
fn a_missing_tileset_draws_nothing_and_does_not_stop_the_client() {
    let mut simulation = Simulation::single_player(ServerPorts::null(), ClientPorts::null(), 60.0);
    let viewer = Arc::new(Mutex::new(EarthViewer::new(config(pier(1_000.0, -45.0)))));
    simulation
        .client_mut()
        .unwrap()
        .add_module(Box::new(Shared(viewer.clone())));
    for _ in 0..30 {
        assert_eq!(simulation.advance(FRAME), FrameControl::Continue);
    }
    // Nothing but the sky.
    assert_eq!(
        client(&simulation).ports().render.stats().instances,
        viewer.lock().unwrap().heavens_stats().meshes
    );
}

/// The coarsest and finest levels of the made-up built layer.
const BUILT_LEVELS: (u8, u8) = (11, 12);

fn point(east_deg: f64, north_deg: f64) -> GeoPoint {
    GeoPoint {
        longitude_deg: -118.4986 + east_deg,
        latitude_deg: 34.0086 + north_deg,
    }
}

/// One house, one street, one tree and one name beside the pier.
fn city_block(id: TileId) -> BuiltTile {
    let ground = GROUND_M;
    BuiltTile {
        id,
        buildings: vec![Building {
            footprint: vec![
                point(0.0001, 0.0001),
                point(0.0003, 0.0001),
                point(0.0003, 0.0002),
                point(0.0001, 0.0002),
            ],
            base_m: ground,
            height_m: 9.0,
            roof: Roof::Gabled,
            roof_height_m: 2.0,
            wall_color: [220, 210, 190],
            roof_color: [150, 80, 60],
            purpose: ow_built::Purpose::Other,
            style: ow_built::Style::Plain,
            ground_m: Vec::new(),
            courts: Vec::new(),
            stilts: None,
        }],
        roads: vec![Road {
            points: vec![
                RoadPoint {
                    point: point(0.0, 0.00005),
                    height_m: ground,
                },
                RoadPoint {
                    point: point(0.0005, 0.00005),
                    height_m: ground,
                },
            ],
            width_m: 8.0,
            kind: RoadKind::Residential,
            ..Road::default()
        }],
        trees: vec![Tree {
            point: point(0.0004, 0.00015),
            base_m: ground,
            height_m: 12.0,
            crown_radius_m: 2.0,
            species: TreeSpecies::Palm,
        }],
        labels: vec![Label {
            point: point(0.0002, 0.00015),
            height_m: ground,
            text: "Made-up Pier".to_owned(),
            kind: LabelKind::Landmark,
            rank: 1,
        }],
        places: Vec::new(),
        ..BuiltTile::empty(id)
    }
}

/// The terrain of [`geodata`] with a built layer in `state` around the pier.
fn geodata_with_city(state: &str) -> NullGeodata {
    let mut geodata = geodata();
    let mut index = TilesetIndex::new("built", state, SAMPLES, "made-up buildings");
    let place = Geodetic::from_degrees(34.0086, -118.4986, 0.0);
    for level in BUILT_LEVELS.0..=BUILT_LEVELS.1 {
        let at = TileId::containing(level, place.latitude_rad, place.longitude_rad);
        let (x0, y0, x1, y1) = if level == BUILT_LEVELS.0 {
            (at.x, at.y, at.x, at.y)
        } else {
            (at.x & !1, at.y & !1, at.x | 1, at.y | 1)
        };
        index.add_range(level, x0, y0, x1, y1);
        for y in y0..=y1 {
            for x in x0..=x1 {
                let id = TileId::new(level, x, y).unwrap();
                let tile = if id == at {
                    city_block(id)
                } else {
                    BuiltTile::empty(id)
                };
                let address = TileAddress {
                    layer: "built".to_owned(),
                    state: state.to_owned(),
                    level,
                    x,
                    y,
                };
                geodata.insert_tile(address, tile.encode());
            }
        }
    }
    geodata.insert_index("built", state, index.to_text().into_bytes());
    geodata
}

fn city_viewer(
    geodata: NullGeodata,
    config: EarthViewerConfig,
) -> (Simulation, Arc<Mutex<EarthViewer>>) {
    let mut ports = ClientPorts::null();
    ports.geodata = Box::new(geodata);
    let mut simulation = Simulation::single_player(ServerPorts::null(), ports, 60.0);
    let viewer = Arc::new(Mutex::new(EarthViewer::new(config)));
    simulation
        .client_mut()
        .unwrap()
        .add_module(Box::new(Shared(viewer.clone())));
    (simulation, viewer)
}

#[test]
fn near_the_ground_the_city_is_drawn_on_top_of_the_terrain() {
    let (mut simulation, viewer) =
        city_viewer(geodata_with_city("base"), config(pier(300.0, -30.0)));
    run_until_settled(&mut simulation, &viewer);
    let terrain = viewer.lock().unwrap().terrain_stats();
    let built = viewer.lock().unwrap().built_stats();
    assert_eq!(terrain.finest_level_shown, FINEST, "{terrain:?}");
    assert_eq!(built.finest_level_shown, BUILT_LEVELS.1, "{built:?}");
    assert!(built.shown >= 1, "{built:?}");
    let render = client(&simulation).ports().render.stats();
    let wild = viewer.lock().unwrap().flora_stats().meshes;
    let heavens = viewer.lock().unwrap().heavens_stats();
    // Each loaded built level holds the block once: an instance each for its
    // roads and trees and two for its buildings, with their windows dark and
    // lit, drawn with four materials shared by every tile.
    let blocks = usize::from(BUILT_LEVELS.1 - BUILT_LEVELS.0) + 1;
    assert_eq!(
        render.instances,
        terrain.loaded + 4 * blocks + wild + heavens.meshes
    );
    assert_eq!(render.materials, terrain.loaded + 4 + 1 + heavens.materials);
}

#[test]
fn from_orbit_no_city_is_asked_for() {
    let (mut simulation, viewer) =
        city_viewer(geodata_with_city("base"), config(pier(20_000_000.0, -90.0)));
    run_until_settled(&mut simulation, &viewer);
    let built = viewer.lock().unwrap().built_stats();
    assert_eq!((built.shown, built.loaded), (0, 0), "{built:?}");
}

#[test]
fn a_state_without_its_own_layers_is_drawn_from_the_base_state() {
    let (mut simulation, viewer) = city_viewer(
        geodata_with_city("base"),
        EarthViewerConfig {
            state: "aftermath".to_owned(),
            ..config(pier(300.0, -30.0))
        },
    );
    run_until_settled(&mut simulation, &viewer);
    let viewer = viewer.lock().unwrap();
    assert_eq!(viewer.terrain_stats().finest_level_shown, FINEST);
    assert!(viewer.built_stats().shown >= 1);
}

#[test]
fn a_state_with_its_own_city_uses_it_and_the_base_terrain() {
    let mut geodata = geodata_with_city("aftermath");
    // The base state has a built index with no tiles at all.
    let empty = TilesetIndex::new("built", "base", SAMPLES, "nothing");
    geodata.insert_index("built", "base", empty.to_text().into_bytes());
    let (mut simulation, viewer) = city_viewer(
        geodata,
        EarthViewerConfig {
            state: "aftermath".to_owned(),
            ..config(pier(300.0, -30.0))
        },
    );
    run_until_settled(&mut simulation, &viewer);
    let viewer = viewer.lock().unwrap();
    assert_eq!(viewer.terrain_stats().finest_level_shown, FINEST);
    assert!(viewer.built_stats().shown >= 1);
}

#[test]
fn the_map_view_looks_straight_down_with_north_up_and_gives_the_view_back() {
    let start = pier(300.0, -10.0);
    let (mut simulation, viewer) = city_viewer(
        geodata_with_city("base"),
        EarthViewerConfig {
            map: true,
            ..config(CameraPose {
                heading_rad: 1.0,
                ..start
            })
        },
    );
    run_until_settled(&mut simulation, &viewer);
    let mut viewer = viewer.lock().unwrap();
    assert!(viewer.is_map());
    let pose = viewer.pose();
    assert!(pose.pitch_rad < -1.5, "{pose:?}");
    assert_eq!(pose.heading_rad, 0.0);
    assert!(pose.position.height_m >= 1_500.0);
    viewer.set_map(false);
    let pose = viewer.pose();
    assert!((pose.heading_rad - 1.0).abs() < 1e-9, "{pose:?}");
    assert!((pose.pitch_rad - start.pitch_rad).abs() < 1e-9, "{pose:?}");
}

/// A platform that holds W down from a given poll onwards.
struct HoldsForward {
    polls: u32,
    from: u32,
}

impl ow_port_platform::PlatformPort for HoldsForward {
    fn capabilities(&self) -> ow_port_platform::PlatformCapabilities {
        ow_null::NullPlatform::new().capabilities()
    }
    fn viewport(&self) -> ow_port_platform::Viewport {
        ow_port_platform::Viewport::default()
    }
    fn poll_input(&mut self) -> Vec<ow_port_platform::InputEvent> {
        self.polls += 1;
        if self.polls == self.from {
            vec![ow_port_platform::InputEvent::Key {
                key: ow_port_platform::Key::W,
                pressed: true,
            }]
        } else {
            Vec::new()
        }
    }
    fn set_pointer_captured(&mut self, _captured: bool) {}
    fn watch_tilt(&mut self, _watched: bool) {}
    fn rumble(&mut self, _: ow_port_platform::Rumble) {}
    fn copy_text(&mut self, _: &str) -> Result<(), String> {
        Ok(())
    }
    fn request_exit(&mut self) {}
}

#[test]
fn when_playing_the_camera_follows_the_person_the_keys_move() {
    const WALK_FROM: u32 = 400;
    let start = pier(GROUND_M as f64 + 2.0, -10.0);
    let mut client_ports = ClientPorts::null();
    client_ports.geodata = Box::new(geodata());
    client_ports.platform = Box::new(HoldsForward {
        polls: 0,
        from: WALK_FROM,
    });
    let mut server_ports = ServerPorts::null();
    server_ports.geodata = Box::new(geodata());
    let mut simulation = Simulation::single_player(server_ports, client_ports, 60.0);
    simulation
        .server_mut()
        .unwrap()
        .add_module(Box::new(ow_runtime::play::PlayServer::new(
            ow_runtime::play::PlayConfig::free_play(start.position, 0.0),
        )));
    let viewer = Arc::new(Mutex::new(EarthViewer::new(EarthViewerConfig {
        play: true,
        ..config(start)
    })));
    simulation
        .client_mut()
        .unwrap()
        .add_module(Box::new(Shared(viewer.clone())));
    for _ in 0..WALK_FROM - 1 {
        simulation.advance(FRAME);
    }
    let metres_north =
        |pose: CameraPose| (pose.position.latitude_rad - start.position.latitude_rad) * 6_371_000.0;
    let standing = viewer.lock().unwrap().pose();
    assert!(viewer.lock().unwrap().is_playing());
    let status = client(&simulation).status().unwrap();
    assert_eq!(status.activity, ow_session::PlayerActivity::OnFoot);
    assert!(status.follow.is_some());
    // The camera sits behind and above a person standing on the ground and
    // facing north.
    let behind = -metres_north(standing);
    assert!((3.0..6.0).contains(&behind), "{behind} m behind");
    let above = standing.position.height_m - f64::from(GROUND_M);
    assert!((1.5..4.5).contains(&above), "{above} m above the ground");

    for _ in 0..180 {
        simulation.advance(FRAME);
    }
    let walked = metres_north(viewer.lock().unwrap().pose()) - metres_north(standing);
    assert!(
        (2.0..15.0).contains(&walked),
        "the camera went {walked} m north"
    );
    let status = client(&simulation).status().unwrap();
    assert!(status.speed_m_s > 1.0, "{status:?}");
    assert!(status.footsteps > 0);
}

#[test]
fn sea_tiles_get_a_water_surface_and_dry_tiles_do_not() {
    // The same made-up tileset, with the finest tiles under 5 m of sea.
    let mut index = TilesetIndex::new("terrain", "base", SAMPLES, "made up for a test");
    let mut geodata = NullGeodata::new();
    let place = Geodetic::from_degrees(34.0086, -118.4986, 0.0);
    for level in 0..=FINEST {
        let (x0, y0, x1, y1) = if level <= 3 {
            (0, 0, TileId::columns(level) - 1, TileId::rows(level) - 1)
        } else {
            let at = TileId::containing(level, place.latitude_rad, place.longitude_rad);
            (at.x & !1, at.y & !1, at.x | 1, at.y | 1)
        };
        index.add_range(level, x0, y0, x1, y1);
        for y in y0..=y1 {
            for x in x0..=x1 {
                let id = TileId::new(level, x, y).unwrap();
                let height = if level == FINEST { -5.0 } else { GROUND_M };
                let tile = TerrainTile::flat(id, SAMPLES, height).unwrap();
                let address = TileAddress {
                    layer: "terrain".to_owned(),
                    state: "base".to_owned(),
                    level,
                    x,
                    y,
                };
                geodata.insert_tile(address, tile.encode());
            }
        }
    }
    geodata.insert_index("terrain", "base", index.to_text().into_bytes());
    let (mut simulation, viewer) = city_viewer(geodata, config(pier(60.0, -30.0)));
    run_until_settled(&mut simulation, &viewer);
    let stats = client(&simulation).ports().render.stats();
    let loaded = viewer.lock().unwrap().terrain_stats().loaded;
    // Each of the four finest tiles holds a second mesh and instance for
    // its water, and all of them share one more material.
    // Wild plants stand on the dry, coarser land round about and share one
    // material.
    let wild = viewer.lock().unwrap().flora_stats().meshes;
    let heavens = viewer.lock().unwrap().heavens_stats();
    // A shoal of fish at the top of that sea is a dark patch and the white of its splashes.
    let shoals = 2 * viewer.lock().unwrap().shoals().min(1);
    let meshes = loaded + 4 + wild + heavens.meshes + shoals;
    assert_eq!(stats.meshes, meshes, "{stats:?}");
    assert_eq!(stats.instances, meshes, "{stats:?}");
    assert_eq!(
        stats.materials,
        loaded + 2 + heavens.materials + shoals,
        "{stats:?}"
    );
}

/// An interface that keeps what it was last given to draw.
struct KeepsWords(Arc<Mutex<Vec<String>>>);

impl ow_port_ui::UiPort for KeepsWords {
    fn capabilities(&self) -> ow_port_ui::UiCapabilities {
        ow_null::NullUi::new().capabilities()
    }
    fn submit(&mut self, frame: ow_port_ui::UiFrame) -> Result<(), ow_port_ui::UiError> {
        *self.0.lock().unwrap() = frame
            .widgets
            .iter()
            .filter_map(|placed| match &placed.widget {
                ow_port_ui::Widget::Text { text, .. } => Some(text.clone()),
                _ => None,
            })
            .collect();
        Ok(())
    }
    fn poll(&mut self) -> Vec<ow_port_ui::UiEvent> {
        Vec::new()
    }
}

#[test]
fn a_notice_and_the_names_of_places_are_shown_together() {
    let mut ports = ClientPorts::null();
    ports.geodata = Box::new(geodata_with_city("base"));
    let words = Arc::new(Mutex::new(Vec::new()));
    ports.ui = Box::new(KeepsWords(words.clone()));
    let mut simulation = Simulation::single_player(ServerPorts::null(), ports, 60.0);
    let viewer = Arc::new(Mutex::new(EarthViewer::new(EarthViewerConfig {
        play: true,
        ..config(pier(900.0, -89.0))
    })));
    let client = simulation.client_mut().unwrap();
    client.add_module(Box::new(Shared(viewer.clone())));
    client.show_board(vec!["1 here: The bay".to_owned()]);
    run_until_settled(&mut simulation, &viewer);
    simulation.advance(FRAME);
    let shown = words.lock().unwrap().clone();
    assert!(
        shown.iter().any(|text| text == "1 here: The bay"),
        "{shown:?}"
    );
    assert!(shown.iter().any(|text| text == "Made-up Pier"), "{shown:?}");
}

/// A platform whose keys are pressed and let go at given polls.
struct Types {
    polls: u32,
    keys: Vec<(u32, ow_port_platform::Key)>,
    asked_to_exit: Arc<Mutex<bool>>,
}

impl ow_port_platform::PlatformPort for Types {
    fn capabilities(&self) -> ow_port_platform::PlatformCapabilities {
        ow_null::NullPlatform::new().capabilities()
    }
    fn viewport(&self) -> ow_port_platform::Viewport {
        ow_port_platform::Viewport {
            width_px: 1920,
            height_px: 1080,
            scale_factor: 1.0,
        }
    }
    fn poll_input(&mut self) -> Vec<ow_port_platform::InputEvent> {
        self.polls += 1;
        self.keys
            .iter()
            .filter_map(|(at, key)| {
                let pressed = self.polls == *at;
                (pressed || self.polls == at + 1)
                    .then_some(ow_port_platform::InputEvent::Key { key: *key, pressed })
            })
            .collect()
    }
    fn set_pointer_captured(&mut self, _captured: bool) {}
    fn watch_tilt(&mut self, _watched: bool) {}
    fn rumble(&mut self, _: ow_port_platform::Rumble) {}
    fn copy_text(&mut self, _: &str) -> Result<(), String> {
        Ok(())
    }
    fn request_exit(&mut self) {
        *self.asked_to_exit.lock().unwrap() = true;
    }
}

#[test]
fn settings_stop_the_world_change_and_close_without_closing_the_game() {
    use ow_port_platform::Key;
    const OPENED: u32 = 200;
    let start = pier(GROUND_M as f64 + 2.0, -10.0);
    let words = Arc::new(Mutex::new(Vec::new()));
    let asked_to_exit = Arc::new(Mutex::new(false));
    let mut client_ports = ClientPorts::null();
    client_ports.geodata = Box::new(geodata());
    client_ports.ui = Box::new(KeepsWords(words.clone()));
    client_ports.platform = Box::new(Types {
        polls: 0,
        keys: vec![
            (OPENED, Key::O),
            // The screen, and then the size of text.
            (OPENED + 10, Key::Digit1),
            (OPENED + 20, Key::Digit1),
            (OPENED + 60, Key::Escape),
            (OPENED + 70, Key::Escape),
        ],
        asked_to_exit: asked_to_exit.clone(),
    });
    let mut server_ports = ServerPorts::null();
    server_ports.geodata = Box::new(geodata());
    let mut simulation = Simulation::single_player(server_ports, client_ports, 60.0);
    simulation
        .server_mut()
        .unwrap()
        .add_module(Box::new(ow_runtime::play::PlayServer::new(
            ow_runtime::play::PlayConfig::free_play(start.position, 0.0),
        )));
    let viewer = Arc::new(Mutex::new(EarthViewer::new(EarthViewerConfig {
        play: true,
        ..config(start)
    })));
    let client = simulation.client_mut().unwrap();
    client.add_module(Box::new(Shared(viewer)));
    client.keep_settings(Box::new(ow_null::MemoryStorage::new()));
    let run = |simulation: &mut Simulation, frames: u32| {
        for _ in 0..frames {
            simulation.advance(FRAME);
        }
        let ticks = simulation.server_mut().unwrap().clock().tick();
        (ticks, words.lock().unwrap().clone())
    };
    let (open_at, shown) = run(&mut simulation, OPENED + 5);
    assert!(shown.iter().any(|text| text == "Settings"), "{shown:?}");
    let (waited, shown) = run(&mut simulation, 45);
    assert_eq!(waited, open_at, "the world went on");
    assert!(
        shown.iter().any(|text| text == "1 Text size: 120%"),
        "{shown:?}"
    );
    let (went_on, shown) = run(&mut simulation, 40);
    assert!(went_on > waited, "the world still waits");
    assert!(
        !shown.iter().any(|text| text.starts_with("Settings")),
        "{shown:?}"
    );
    assert!(!*asked_to_exit.lock().unwrap());
    let settings = simulation.client_mut().unwrap().settings();
    assert_eq!(settings.text_percent, 120);
}

/// A platform that reports what a test puts in.
struct Pressed(Arc<Mutex<Vec<InputEvent>>>);

impl PlatformPort for Pressed {
    fn capabilities(&self) -> ow_port_platform::PlatformCapabilities {
        ow_null::NullPlatform::new().capabilities()
    }
    fn viewport(&self) -> ow_port_platform::Viewport {
        ow_port_platform::Viewport::default()
    }
    fn poll_input(&mut self) -> Vec<InputEvent> {
        std::mem::take(&mut self.0.lock().unwrap())
    }
    fn set_pointer_captured(&mut self, _captured: bool) {}
    fn watch_tilt(&mut self, _watched: bool) {}
    fn rumble(&mut self, _: ow_port_platform::Rumble) {}
    fn copy_text(&mut self, _: &str) -> Result<(), String> {
        Ok(())
    }
    fn request_exit(&mut self) {}
}

/// The atlas of the world the made-up tiles are of.
fn atlas() -> Atlas {
    let pier = AtlasPlace {
        name: "Santa Monica Pier".to_owned(),
        within: "Santa Monica".to_owned(),
        kind: PlaceKind::Landmark,
        latitude_deg: 34.0086,
        longitude_deg: -118.4986,
        zoom: 10.0,
        people: 0,
    };
    let area = AtlasArea {
        name: "Santa Monica".to_owned(),
        edges_deg: [-118.6, 33.95, -118.4, 34.1],
    };
    Atlas::new(vec![pier], Vec::new(), vec![area])
}

#[test]
fn from_orbit_a_place_is_found_flown_to_stepped_into_and_left_again() {
    let mut geodata = geodata();
    let mut index = TilesetIndex::new("atlas", "base", 0, "made up for a test");
    index.add_range(0, 0, 0, 0, 0);
    geodata.insert_index("atlas", "base", index.to_text().into_bytes());
    let address = TileAddress {
        layer: "atlas".to_owned(),
        state: "base".to_owned(),
        level: 0,
        x: 0,
        y: 0,
    };
    geodata.insert_tile(address, atlas().encode());
    let events = Arc::new(Mutex::new(Vec::new()));
    let mut ports = ClientPorts::null();
    ports.geodata = Box::new(geodata);
    ports.platform = Box::new(Pressed(Arc::clone(&events)));
    let mut server_ports = ServerPorts::null();
    server_ports.geodata = Box::new(self::geodata());
    let entries = Arc::new(Mutex::new(Vec::new()));
    let seen = Arc::clone(&entries);
    let mut simulation = Simulation::from_outside(
        server_ports,
        ports,
        60.0,
        Box::new(move |ports, entry, left| {
            seen.lock().unwrap().push((entry, left.is_some()));
            let mut server = Server::new(ports, 60.0);
            server.add_module(Box::new(PlayServer::new(PlayConfig::free_play(
                Geodetic::new(entry.latitude_rad, entry.longitude_rad, 0.0),
                entry.heading_rad,
            ))));
            server
        }),
    );
    let viewer = Arc::new(Mutex::new(EarthViewer::new(config(pier(
        9_000_000.0,
        -89.0,
    )))));
    let client = simulation.client_mut().unwrap();
    client.add_module(Box::new(Shared(viewer.clone())));
    run_until_settled(&mut simulation, &viewer);
    assert!(simulation.server().is_none(), "nobody is in the world yet");

    let height_m = |viewer: &Arc<Mutex<EarthViewer>>| {
        let pose = viewer.lock().unwrap().pose();
        pose.position.height_m
    };
    let press = |simulation: &mut Simulation, key: Key, frames: u32| {
        for pressed in [true, false] {
            events
                .lock()
                .unwrap()
                .push(InputEvent::Key { key, pressed });
            simulation.advance(FRAME);
        }
        for _ in 0..frames {
            simulation.advance(FRAME);
        }
    };
    for key in [Key::T, Key::P, Key::I, Key::E, Key::R] {
        press(&mut simulation, key, 1);
    }
    press(&mut simulation, Key::Enter, 1_200);
    let above = height_m(&viewer);
    assert!(
        (200.0..3_000.0).contains(&above),
        "down at the pier: {above} m"
    );
    assert!(entries.lock().unwrap().is_empty());

    press(&mut simulation, Key::Enter, 600);
    {
        let entries = entries.lock().unwrap();
        let (entry, had_left) = entries.first().unwrap();
        let place = Geodetic::new(entry.latitude_rad, entry.longitude_rad, 0.0);
        let pier = Geodetic::from_degrees(34.0086, -118.4986, 0.0);
        assert!(great_circle_distance_m(place, pier) < 60.0);
        assert!(!had_left && entries.len() == 1);
    }
    assert!(simulation.server().is_some());
    let above = height_m(&viewer) - f64::from(GROUND_M);
    assert!((0.0..12.0).contains(&above), "behind the player: {above} m");

    press(&mut simulation, Key::Z, 600);
    assert!(
        simulation.server().is_none(),
        "the world stands still without them"
    );
    assert!(height_m(&viewer) > 200.0, "and is seen from above");
    press(&mut simulation, Key::Enter, 600);
    assert!(simulation.server().is_some());
    assert_eq!(entries.lock().unwrap().len(), 2);
}
