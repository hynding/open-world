#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
//! The Earth viewer, headless: a small made-up tileset streamed through the
//! null adapters.

use ow_geo::{Geodetic, TileId};
use ow_null::NullGeodata;
use ow_port_geodata::TileAddress;
use ow_port_platform::FrameControl;
use ow_runtime::earth::{CameraPose, EarthViewer, EarthViewerConfig, Tour, TourStop};
use ow_runtime::{Client, ClientContext, ClientModule, ClientPorts, ServerPorts, Simulation};
use ow_sky::WorldTime;
use ow_terrain::TerrainTile;
use ow_world::{QualityTier, TilesetIndex};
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
    assert_eq!(render.instances, stats.loaded);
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

#[test]
fn each_loaded_tile_holds_one_mesh_one_material_and_one_instance() {
    let (mut simulation, viewer) = viewer(config(pier(300.0, -30.0)));
    run_until_settled(&mut simulation, &viewer);
    let near = client(&simulation).ports().render.stats();
    assert_eq!(near.meshes, near.instances);
    assert_eq!(near.materials, near.instances);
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
    simulation
        .client_mut()
        .unwrap()
        .add_module(Box::new(EarthViewer::new(config(pier(1_000.0, -45.0)))));
    for _ in 0..30 {
        assert_eq!(simulation.advance(FRAME), FrameControl::Continue);
    }
    assert_eq!(client(&simulation).ports().render.stats().instances, 0);
}
