//! The client module that puts the camera, the terrain and the sky together.

use crate::earth::{
    BuiltLayer, CameraPose, FlyCamera, LayerStats, SkyLayer, TerrainLayer, TerrainStats, TileInbox,
    Tour, place_labels,
};
use crate::play::{Hud, PlayControls, PlaySounds};
use crate::{ClientContext, ClientModule};
use ow_geo::Geodetic;
use ow_port_platform::{InputEvent, Key};
use ow_port_telemetry::Severity;
use ow_port_ui::{Anchor, PlacedWidget, UiFrame, Widget};
use ow_session::{Appearance, PlayerActivity, PlayerStatus, StandIn};
use ow_sky::WorldTime;
use ow_world::{DeviceReport, Governor, QualityTier};

/// The lowest the camera sits when the map view opens, in metres above the
/// ellipsoid, so a neighbourhood fits on screen.
const MAP_MIN_HEIGHT_M: f64 = 1_500.0;
/// The farthest the near plane may be while the camera follows a player,
/// in metres: nearer than the player is to the camera in any activity.
const FOLLOW_NEAR_M: f64 = 0.5;
/// The map view looks this far from straight down, in radians, so that
/// north stays up on screen.
const MAP_TILT_RAD: f64 = 0.01;
/// The map view shows names from this many times further than the ground
/// view does.
const MAP_LABEL_REACH: f64 = 4.0;
/// How many frames after the first view has loaded the camera still
/// returns to its starting height.
const FRAMES_HELD_AFTER_LOADING: u64 = 3;
/// The terrain may use the whole tile budget and the built layer half as
/// much again.
const BUILT_AND_TERRAIN_SHARES: f64 = 1.5;
/// From this height above the ground, in metres, names are shown from
/// their full distance.
const FULL_LABEL_REACH_HEIGHT_M: f64 = 150.0;
/// The share of their full distance names are shown from at eye height.
const GROUND_LABEL_REACH: f64 = 0.12;
/// Ground lower than this, in metres above the ellipsoid's sea level, is
/// drawn as water on the small map.
const MAP_WATER_BELOW_M: f64 = -0.02;
/// Standing on ground this high or higher, in metres, the surf is not heard.
const SURF_HEARD_BELOW_M: f64 = 12.0;
/// The height of the credit line, in logical pixels.
const CREDIT_TEXT_PX: f32 = 11.0;
/// The gap between the credit line and the screen's corner, in logical
/// pixels.
const CREDIT_MARGIN_PX: f32 = 8.0;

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
    /// Draw buildings, roads and trees where the tileset has them.
    pub built: bool,
    /// Show place names. L turns them on and off.
    pub labels: bool,
    /// Start in the map view: straight down with north up. M switches
    /// between the map and the ground view.
    pub map: bool,
    /// Play rather than fly: the keys steer the player's character, the
    /// camera follows it, and the play interface and sounds are on. The
    /// server needs a [`crate::play::PlayServer`] for anything to happen.
    pub play: bool,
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
            built: true,
            labels: true,
            map: false,
            play: false,
        }
    }
}

/// Draws the Earth from wherever the camera is.
///
/// Controls: W, A, S and D fly, E and Q rise and sink, a held pointer
/// button or the arrow keys look around, the wheel changes height, Shift
/// flies faster, M opens and closes the map view, L shows and hides place
/// names, Tab starts or stops the tour and Escape closes the application.
///
/// When playing, the movement keys belong to the character instead; see
/// [`PlayControls`].
pub struct EarthViewer {
    play: Option<Play>,
    config: EarthViewerConfig,
    camera: FlyCamera,
    terrain: Option<TerrainLayer>,
    built: Option<BuiltLayer>,
    inbox: TileInbox,
    labels_on: bool,
    map_on: bool,
    /// True until the first view has loaded or the player moves: the
    /// camera keeps returning to its starting height, so that a start at
    /// street level is not left hanging where coarse early terrain pushed it.
    holding_start_height: bool,
    /// The frame on which the first view finished loading.
    settled_at: Option<u64>,
    /// The tier's tile memory budget for one layer, in bytes.
    tile_memory_bytes: u64,
    /// The heading and pitch to return to when the map view closes.
    before_map: Option<(f64, f64)>,
    sky: SkyLayer,
    governor: Governor,
    tier: QualityTier,
    touring: bool,
    tour_seconds: f64,
    pointer_captured: bool,
    announced_settled: bool,
    frames: u64,
}

/// What the viewer keeps while the player plays.
struct Play {
    controls: PlayControls,
    hud: Hud,
    sounds: PlaySounds,
    /// Where the followed entity was last seen.
    followed: Option<Geodetic>,
    /// What the player was last seen doing, so a change can be logged.
    activity: Option<PlayerActivity>,
    /// Whether the last line logged for `activity` could say how high the
    /// player was.
    height_logged: bool,
}

impl EarthViewer {
    /// A viewer that starts as `config` says.
    pub fn new(config: EarthViewerConfig) -> Self {
        let touring = config.tour.as_ref().is_some_and(|tour| !tour.is_empty());
        Self {
            play: config.play.then(|| Play {
                controls: PlayControls::new(config.start.heading_rad),
                hud: Hud::new(),
                sounds: PlaySounds::new(),
                followed: None,
                activity: None,
                height_logged: false,
            }),
            camera: FlyCamera::new(config.start),
            terrain: None,
            built: None,
            inbox: TileInbox::new(),
            labels_on: config.labels,
            map_on: false,
            holding_start_height: true,
            settled_at: None,
            tile_memory_bytes: 0,
            before_map: None,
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

    /// What the built layer holds. All zero when the tileset has none.
    pub fn built_stats(&self) -> LayerStats {
        self.built
            .as_ref()
            .map(BuiltLayer::stats)
            .unwrap_or_default()
    }

    /// True once everything for the current view is fully loaded.
    pub fn is_settled(&self) -> bool {
        self.terrain.as_ref().is_some_and(TerrainLayer::is_settled)
            && self.built.as_ref().is_none_or(BuiltLayer::is_settled)
    }

    /// True while the map view is open.
    pub fn is_map(&self) -> bool {
        self.map_on
    }

    /// Opens or closes the map view.
    pub fn set_map(&mut self, on: bool) {
        if on == self.map_on {
            return;
        }
        self.map_on = on;
        let mut pose = self.camera.pose();
        if on {
            self.before_map = Some((pose.heading_rad, pose.pitch_rad));
            pose.position.height_m = pose.position.height_m.max(MAP_MIN_HEIGHT_M);
            pose.heading_rad = 0.0;
            pose.pitch_rad = MAP_TILT_RAD - std::f64::consts::FRAC_PI_2;
        } else if let Some((heading, pitch)) = self.before_map.take() {
            pose.heading_rad = heading;
            pose.pitch_rad = pitch;
        }
        self.camera.set_pose(pose);
    }

    /// Moves the camera in the map view: the keys slide the map and change
    /// height, and the view stays straight down with north up.
    fn advance_map(&mut self, context: &ClientContext<'_>, ground: Option<f64>) {
        let mut pose = self.camera.pose();
        pose.heading_rad = 0.0;
        pose.pitch_rad = 0.0;
        self.camera.set_pose(pose);
        self.camera.apply_input(context.input);
        self.camera.advance(context.elapsed_seconds, ground);
        let mut pose = self.camera.pose();
        pose.heading_rad = 0.0;
        pose.pitch_rad = MAP_TILT_RAD - std::f64::consts::FRAC_PI_2;
        self.camera.set_pose(pose);
    }

    /// The names and the data credit to draw over the scene.
    fn interface(
        &self,
        view: &ow_world::View,
        viewport: ow_port_platform::Viewport,
        above_ground_m: f64,
        status: Option<&PlayerStatus>,
    ) -> UiFrame {
        let mut widgets = Vec::new();
        if self.labels_on
            && let Some(built) = &self.built
        {
            // Names are not hidden by what stands in front of them, so
            // near the ground, where buildings fill the view, only names
            // close by are shown.
            let reach = if self.map_on {
                MAP_LABEL_REACH
            } else {
                (above_ground_m / FULL_LABEL_REACH_HEIGHT_M).clamp(GROUND_LABEL_REACH, 1.0)
            };
            widgets = place_labels(built.labels(), view, viewport, reach);
        }
        let credits: Vec<&str> = [
            self.terrain.as_ref().and_then(TerrainLayer::attribution),
            self.built.as_ref().and_then(BuiltLayer::attribution),
        ]
        .into_iter()
        .flatten()
        .filter(|credit| !credit.is_empty())
        .collect();
        if !credits.is_empty() {
            widgets.push(PlacedWidget {
                anchor: Anchor::BottomLeft,
                offset_px: [CREDIT_MARGIN_PX, -CREDIT_MARGIN_PX],
                widget: Widget::Text {
                    text: credits.join(" | "),
                    size_px: CREDIT_TEXT_PX,
                    color: [1.0, 1.0, 1.0, 0.85],
                },
            });
        }
        if let (Some(play), Some(status)) = (&self.play, status) {
            widgets.extend(play.hud.widgets(status));
        }
        UiFrame { widgets }
    }

    /// True while the keys steer a character rather than the camera.
    pub fn is_playing(&self) -> bool {
        self.play.is_some()
    }

    /// Sends the player's controls, puts the camera behind whatever the
    /// server says to follow, and keeps the small map and the sounds up to
    /// date. Returns false until there is something to follow.
    fn advance_play(&mut self, context: &mut ClientContext<'_>) -> bool {
        let Some(play) = &mut self.play else {
            return false;
        };
        let input = play.controls.handle(context.input, context.elapsed_seconds);
        context.send_input(&input);
        let Some(status) = context.status else {
            return false;
        };
        let followed = status.follow.and_then(|id| {
            context
                .snapshot
                .entities
                .iter()
                .find(|entity| entity.id == id)
        });
        let Some(followed) = followed else {
            return false;
        };
        let terrain = self.terrain.as_ref();
        let ground_m = |latitude_rad: f64, longitude_rad: f64| {
            terrain.and_then(|terrain| terrain.ground_height_m(latitude_rad, longitude_rad))
        };
        let (eye, heading_rad, pitch_rad) =
            play.controls
                .view(&followed.transform, status.activity, &ground_m);
        let place = Geodetic::from_ecef(followed.transform.translation);
        play.followed = Some(place);
        // A change is logged as it happens. The line says how far above the
        // ground the player is only when the fine ground there is drawn; a
        // coarse tile can be hundreds of metres out. A line that could not
        // say is written again when the ground arrives.
        let drawn = terrain.is_some_and(TerrainLayer::is_settled);
        let above = ground_m(place.latitude_rad, place.longitude_rad)
            .filter(|_| drawn)
            .map(|ground| place.height_m - ground);
        let changed = play.activity != Some(status.activity);
        if changed || (above.is_some() && !play.height_logged) {
            play.activity = Some(status.activity);
            play.height_logged = above.is_some();
            let height = match above {
                Some(above) => format!("{above:.1} m above the ground"),
                None => "the ground there not yet drawn".to_owned(),
            };
            context.ports.telemetry.log(
                Severity::Info,
                "earth_viewer",
                &format!(
                    "play: now {} at {:.5}, {:.5}, {height}",
                    status.activity.words(),
                    place.latitude_rad.to_degrees(),
                    place.longitude_rad.to_degrees(),
                ),
            );
        }
        // High in the air the near plane would otherwise cut the player away.
        self.camera
            .set_near_cap((!self.map_on).then_some(FOLLOW_NEAR_M));
        if self.map_on {
            let mut pose = self.camera.pose();
            pose.position.latitude_rad = place.latitude_rad;
            pose.position.longitude_rad = place.longitude_rad;
            self.camera.set_pose(pose);
        } else {
            self.camera.set_pose(CameraPose {
                position: eye,
                heading_rad,
                pitch_rad,
            });
        }
        if play.hud.map_is_due() {
            let cars: Vec<Geodetic> = context
                .snapshot
                .entities
                .iter()
                .filter(|entity| {
                    entity.id != followed.id
                        && matches!(
                            entity.appearance,
                            Appearance::Figure {
                                kind: StandIn::Car,
                                ..
                            }
                        )
                })
                .map(|entity| Geodetic::from_ecef(entity.transform.translation))
                .collect();
            let roads = self.built.iter().flat_map(BuiltLayer::roads);
            play.hud
                .map_mut()
                .draw(place, heading_rad, roads, &cars, |latitude, longitude| {
                    ground_m(latitude, longitude).is_some_and(|height| height < MAP_WATER_BELOW_M)
                });
        }
        let near_sea = if status.activity == PlayerActivity::Swimming {
            1.0
        } else {
            ground_m(place.latitude_rad, place.longitude_rad).map_or(0.0, |height| {
                1.0 - (height / SURF_HEARD_BELOW_M).clamp(0.0, 1.0)
            })
        };
        play.sounds.update(
            context.ports.audio.as_mut(),
            status,
            near_sea as f32,
            context.elapsed_seconds as f32,
        );
        true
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
        self.tile_memory_bytes = settings.tile_memory_bytes;
        self.terrain = Some(TerrainLayer::new(
            &self.config.layer,
            &self.config.state,
            settings,
        ));
        if self.config.built {
            self.built = Some(BuiltLayer::new(&self.config.state, settings));
        }
        if self.config.map {
            self.set_map(true);
        }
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
        if Self::pressed(context.input, Key::M) {
            self.set_map(!self.map_on);
        }
        if Self::pressed(context.input, Key::L) {
            self.labels_on = !self.labels_on;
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
        } else if self.play.is_some() {
            // Until the server has put the player in the world the camera
            // waits where it started.
            self.advance_play(context);
        } else if self.map_on {
            self.advance_map(context, ground);
        } else {
            // Only a press or a scroll is the player taking the controls; a
            // pointer passing over the window, or a key released as the
            // window opens, is not.
            let steered = context.input.iter().any(|event| {
                matches!(
                    event,
                    InputEvent::Key { pressed: true, .. }
                        | InputEvent::PointerButton { pressed: true, .. }
                        | InputEvent::Scroll { .. }
                )
            });
            // The ground height read this frame comes from the tiles of the
            // frame before, so hold on for a few frames after the view has
            // loaded to pick up the finest ground.
            let loaded = self
                .settled_at
                .is_some_and(|frame| self.frames > frame + FRAMES_HELD_AFTER_LOADING);
            if steered || loaded {
                self.holding_start_height = false;
            }
            if self.holding_start_height {
                let mut pose = self.camera.pose();
                pose.position.height_m = self.config.start.position.height_m;
                self.camera.set_pose(pose);
            }
            self.camera.apply_input(context.input);
            self.camera.advance(context.elapsed_seconds, ground);
        }
        let looking = match &self.play {
            Some(play) => play.controls.is_looking(),
            None => self.camera.is_looking(),
        };
        if looking != self.pointer_captured {
            self.pointer_captured = looking;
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
        self.inbox.collect(context.ports);
        if let Some(terrain) = &mut self.terrain {
            terrain.update(context.ports, &mut self.inbox, &view, error_scale);
            let stats = terrain.stats();
            let telemetry = &mut context.ports.telemetry;
            telemetry.gauge("terrain.tiles_shown", stats.shown as f64);
            telemetry.gauge("terrain.tiles_waiting", stats.waiting as f64);
            telemetry.gauge("terrain.megabytes", stats.bytes as f64 / 1_048_576.0);
        }
        if let Some(built) = &mut self.built {
            built.update(context.ports, &mut self.inbox, &view, error_scale);
            let stats = built.stats();
            let telemetry = &mut context.ports.telemetry;
            telemetry.gauge("built.tiles_shown", stats.shown as f64);
            telemetry.gauge("built.tiles_waiting", stats.waiting as f64);
            telemetry.gauge("built.megabytes", stats.bytes as f64 / 1_048_576.0);
        }
        if self.is_settled() && !self.announced_settled {
            self.announced_settled = true;
            self.settled_at = Some(self.frames);
            let terrain = self.terrain_stats();
            let built = self.built_stats();
            context.ports.telemetry.log(
                Severity::Info,
                "earth_viewer",
                &format!(
                    "terrain settled after {} frames: {} tiles shown to level {}, {} loaded; \
                     built: {} tiles shown to level {}, {} loaded; camera at {:.1} m, ground {:.1} m; \
                     tile memory {:.0} MB of {:.0} MB allowed \
                     (terrain {:.0} MB, built {:.0} MB); detail reduced to fit: terrain x{:.2}, built x{:.2}",
                    self.frames,
                    terrain.shown,
                    terrain.finest_level_shown,
                    terrain.loaded,
                    built.shown,
                    built.finest_level_shown,
                    built.loaded,
                    place.height_m,
                    ground.unwrap_or(f64::NAN),
                    (terrain.bytes + built.bytes) as f64 / 1_048_576.0,
                    self.tile_memory_bytes as f64 * BUILT_AND_TERRAIN_SHARES / 1_048_576.0,
                    terrain.bytes as f64 / 1_048_576.0,
                    built.bytes as f64 / 1_048_576.0,
                    f64::from(terrain.coarsened_percent.max(100)) / 100.0,
                    f64::from(built.coarsened_percent.max(100)) / 100.0
                ),
            );
        }
        // A frame the interface adapter will not draw is not worth stopping
        // for; the scene is still shown.
        let _ = context.ports.ui.submit(self.interface(
            &view,
            context.viewport,
            place.height_m - ground.unwrap_or(0.0),
            context.status,
        ));
        let light = self
            .sky
            .update(context.ports, self.camera.eye(), context.elapsed_seconds);
        context.set_camera(self.camera.camera_desc(ground, light.exposure_ev100));
    }
}
