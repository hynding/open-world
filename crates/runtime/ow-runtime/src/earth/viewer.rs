//! The client module that puts the camera, the terrain and the sky together.

use crate::earth::{CameraPose, FlyCamera, SkyLayer, TerrainLayer, TerrainStats, Tour};
use crate::{ClientContext, ClientModule};
use ow_port_platform::{InputEvent, Key};
use ow_port_telemetry::Severity;
use ow_sky::WorldTime;
use ow_world::{DeviceReport, Governor, QualityTier};

/// How an [`EarthViewer`] starts.
#[derive(Debug, Clone, PartialEq)]
pub struct EarthViewerConfig {
    /// The tile layer to draw, such as `terrain`.
    pub layer: String,
    /// The named version of the world, such as `base`.
    pub state: String,
    /// Where the camera starts.
    pub start: CameraPose,
    /// The moment the sun and sky start at.
    pub start_time: WorldTime,
    /// World seconds that pass per real second: 1 is real time and 0 holds
    /// the moment still.
    pub time_rate: f64,
    /// The quality tier to use. `None` picks one from what the device
    /// reports.
    pub tier: Option<QualityTier>,
    /// Let detail drop when frames run slow. Captures that must be the same
    /// on every machine turn this off.
    pub adaptive_detail: bool,
    /// A camera path to follow from the start. Tab hands control to the
    /// player and back.
    pub tour: Option<Tour>,
}

impl EarthViewerConfig {
    /// The `terrain` layer in the `base` state seen from `start` at
    /// `start_time`, with the tier chosen from the device, adaptive detail,
    /// time passing at its real rate and no tour.
    pub fn new(start: CameraPose, start_time: WorldTime) -> Self {
        Self {
            layer: "terrain".to_owned(),
            state: "base".to_owned(),
            start,
            start_time,
            time_rate: 1.0,
            tier: None,
            adaptive_detail: true,
            tour: None,
        }
    }
}

/// Draws the Earth from wherever the camera is.
///
/// Controls: W, A, S and D fly, E and Q rise and sink, a held pointer
/// button or the arrow keys look around, the wheel changes height, Shift
/// flies faster, Tab starts or stops the tour and Escape closes the
/// application.
pub struct EarthViewer {
    config: EarthViewerConfig,
    camera: FlyCamera,
    terrain: Option<TerrainLayer>,
    sky: SkyLayer,
    governor: Governor,
    tier: QualityTier,
    touring: bool,
    tour_seconds: f64,
    pointer_captured: bool,
    announced_settled: bool,
    frames: u64,
}

impl EarthViewer {
    /// A viewer that starts as `config` says.
    pub fn new(config: EarthViewerConfig) -> Self {
        let touring = config.tour.as_ref().is_some_and(|tour| !tour.is_empty());
        Self {
            camera: FlyCamera::new(config.start),
            terrain: None,
            sky: SkyLayer::new(config.start_time, config.time_rate),
            governor: Governor::new(60.0),
            tier: config.tier.unwrap_or(QualityTier::Medium),
            touring,
            tour_seconds: 0.0,
            pointer_captured: false,
            announced_settled: false,
            frames: 0,
            config,
        }
    }

    /// Where the camera is and which way it looks.
    pub fn pose(&self) -> CameraPose {
        self.camera.pose()
    }

    /// The quality tier in use.
    pub fn tier(&self) -> QualityTier {
        self.tier
    }

    /// What the terrain layer holds.
    pub fn terrain_stats(&self) -> TerrainStats {
        self.terrain
            .as_ref()
            .map(TerrainLayer::stats)
            .unwrap_or_default()
    }

    /// True once the terrain for the current view is fully loaded.
    pub fn is_settled(&self) -> bool {
        self.terrain.as_ref().is_some_and(TerrainLayer::is_settled)
    }

    fn pressed(input: &[InputEvent], wanted: Key) -> bool {
        input
            .iter()
            .any(|event| matches!(event, InputEvent::Key { key, pressed: true } if *key == wanted))
    }
}

impl ClientModule for EarthViewer {
    fn name(&self) -> &str {
        "earth_viewer"
    }

    fn start(&mut self, context: &mut ClientContext<'_>) {
        let render = context.ports.render.capabilities();
        let platform = context.ports.platform.capabilities();
        let device = DeviceReport {
            low_power_graphics: render.low_power_device,
            graphics_memory_bytes: render.graphics_memory_bytes,
            memory_bytes: platform.memory_bytes,
            worker_threads: platform.worker_threads,
            browser: platform.browser,
        };
        self.tier = self
            .config
            .tier
            .unwrap_or_else(|| QualityTier::for_device(&device));
        let settings = self.tier.settings(platform.browser);
        self.governor = Governor::new(settings.target_frames_per_second);
        self.terrain = Some(TerrainLayer::new(
            &self.config.layer,
            &self.config.state,
            settings,
        ));
        context.ports.telemetry.log(
            Severity::Info,
            "earth_viewer",
            &format!(
                "quality tier {} on {} ({})",
                self.tier.name(),
                render.adapter_name,
                platform.adapter_name
            ),
        );
    }

    fn frame(&mut self, context: &mut ClientContext<'_>) {
        self.frames += 1;
        if Self::pressed(context.input, Key::Escape) {
            context.request_exit();
        }
        if Self::pressed(context.input, Key::Tab) && self.config.tour.is_some() {
            self.touring = !self.touring;
        }
        let place = self.camera.pose().position;
        let ground = self
            .terrain
            .as_ref()
            .and_then(|terrain| terrain.ground_height_m(place.latitude_rad, place.longitude_rad));

        let tour_pose = self
            .config
            .tour
            .as_ref()
            .filter(|_| self.touring)
            .and_then(|tour| tour.pose_at(self.tour_seconds));
        if let Some(pose) = tour_pose {
            if context.elapsed_seconds.is_finite() {
                self.tour_seconds += context.elapsed_seconds.max(0.0);
            }
            self.camera.set_pose(pose);
            if let Some(ground) = ground {
                self.camera.keep_above(ground);
            }
        } else {
            self.camera.apply_input(context.input);
            self.camera.advance(context.elapsed_seconds, ground);
        }
        if self.camera.is_looking() != self.pointer_captured {
            self.pointer_captured = self.camera.is_looking();
            context
                .ports
                .platform
                .set_pointer_captured(self.pointer_captured);
        }

        let error_scale = if self.config.adaptive_detail {
            self.governor.frame(context.elapsed_seconds)
        } else {
            1.0
        };
        let view = self.camera.view(context.viewport);
        if let Some(terrain) = &mut self.terrain {
            terrain.update(context.ports, &view, error_scale);
            let stats = terrain.stats();
            let telemetry = &mut context.ports.telemetry;
            telemetry.gauge("terrain.tiles_shown", stats.shown as f64);
            telemetry.gauge("terrain.tiles_waiting", stats.waiting as f64);
            telemetry.gauge("terrain.megabytes", stats.bytes as f64 / 1_048_576.0);
            if terrain.is_settled() && !self.announced_settled {
                self.announced_settled = true;
                telemetry.log(
                    Severity::Info,
                    "earth_viewer",
                    &format!(
                        "terrain settled after {} frames: {} tiles shown to level {}, {} loaded",
                        self.frames, stats.shown, stats.finest_level_shown, stats.loaded
                    ),
                );
            }
        }
        let light = self
            .sky
            .update(context.ports, self.camera.eye(), context.elapsed_seconds);
        context.set_camera(self.camera.camera_desc(ground, light.exposure_ev100));
    }
}
