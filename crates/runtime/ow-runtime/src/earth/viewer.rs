//! The client module that puts the camera, the terrain and the sky together.

use super::drains::DrainLayer;
use super::globe_clouds::GlobeClouds;
use crate::airliners::AirRoute;
use crate::body::Fineness;
use crate::dates::moment_text;
use crate::deeds::Tally;
use crate::earth::aim::{Aim, Around, Thrower};
use crate::earth::air_show::{AirShowLayer, ShowSite};
use crate::earth::airliners::AirlinerLayer;
use crate::earth::bathers::{self, Bathers, BeachDay};
use crate::earth::bay::{self, BayLife};
use crate::earth::beacons::BeaconLayer;
use crate::earth::blown::BlownLayer;
use crate::earth::bolts::Bolts;
use crate::earth::builder_layer::BuilderLayer;
use crate::earth::burials::BurialLayer;
use crate::earth::characters::CharacterLayer;
use crate::earth::clear_view;
use crate::earth::climb_help::ClimbHelp;
use crate::earth::cranes::CraneLayer;
use crate::earth::crawlers::{self, Crawlers};
use crate::earth::cross::Cross;
use crate::earth::curtains::Curtains;
use crate::earth::deep;
use crate::earth::docks::DockLayer;
use crate::earth::drive_help::{DriveHelp, LOOKS_M, Now, Signal, somebody_comes};
use crate::earth::drives::DriveLayer;
use crate::earth::dust::DustLayer;
use crate::earth::eelgrass::{EelgrassBed, EelgrassLayer};
use crate::earth::escalators::EscalatorLayer;
use crate::earth::explore::Sight;
use crate::earth::flags::{Air, FlagLayer, SHOWN_WITHIN_M as FLAGS_WITHIN_M};
use crate::earth::flames::{Burns, Fire, FlameLayer, lit, plumes_over};
use crate::earth::flora::{KnownFineness, Land};
use crate::earth::flyway::FlywayLayer;
use crate::earth::footing::FootingLayer;
use crate::earth::friends::{self, FriendLayer, looked_at};
use crate::earth::garlands::GarlandLights;
use crate::earth::glow::GlowLayer;
use crate::earth::grills;
use crate::earth::grunion::GrunionLayer;
use crate::earth::guide::ShopSign;
use crate::earth::hailstones::Hailstones;
use crate::earth::headlights::{HeadlightLayer, Outside};
use crate::earth::hearing::Surroundings;
use crate::earth::heavens::{HeavensLayer, HeavensStats, Looks};
use crate::earth::hidden::{Hidden, may_be_short_m};
use crate::earth::hints::{Hints, go_on_line, saved_line, whereabouts};
use crate::earth::holidays::{self, HolidayLayer};
use crate::earth::hoses::{HoseLayer, Spray};
use crate::earth::inspect_layer::{Budget, InspectLayer};
use crate::earth::kelp::KelpLayer;
use crate::earth::kerb_bins::{self, BinLayer, Comer};
use crate::earth::kites::KiteLayer;
use crate::earth::labels::{LabelReach, SIGN_REACH_M, floats_at, project, put_before};
use crate::earth::lamps::{Lit, Overhead, StreetLamps};
use crate::earth::lawn::LawnLayer;
use crate::earth::litter::LitterLayer;
use crate::earth::low_deck::LowDeck;
use crate::earth::maker_layer::MakerLayer;
use crate::earth::marks::MarkLayer;
use crate::earth::outlines::Outlines;
use crate::earth::perchers::{self, Perchers, Posts, way_to_sea};
use crate::earth::photo::{Asked, Photo};
use crate::earth::pigeons::{self, Pigeons};
use crate::earth::pins::covers;
use crate::earth::plans::Plans;
use crate::earth::puddles::PuddleLayer;
use crate::earth::rainbow::Rainbow;
use crate::earth::rips::{RipLayer, SeaNow, shown};
use crate::earth::roam::{Roam, World};
use crate::earth::run_layer::RunLayer;
use crate::earth::runoff::{self, RunoffLayer};
use crate::earth::scope::{SCOPE_LENS_RAD, SCOPE_TURNS, ScopeEdge};
use crate::earth::seabed::SeabedLife;
use crate::earth::shoals::ShoalLayer;
use crate::earth::signals::SignalLayer;
use crate::earth::skins::SkinLayer;
use crate::earth::skirting::SkirtingLayer;
use crate::earth::sky::{over_fires, shimmer};
use crate::earth::small::{self, Haunts, SmallLife};
use crate::earth::sparks::SparkLayer;
use crate::earth::spouts::SpoutLayer;
use crate::earth::sprinklers::{Morning, running};
use crate::earth::squirrels::{self, Squirrels};
use crate::earth::standing::StandsOn;
use crate::earth::studio::{Ask, Studio};
use crate::earth::surprises::SurpriseLayer;
use crate::earth::survey::{self, Survey, Surveyed};
use crate::earth::swash::SwashLayer;
use crate::earth::swimmers::{Swimmers, Water};
use crate::earth::terrain::MEAN_TIDE_M;
use crate::earth::terrain::{SEA_BREEZE_M_S, SEA_BREEZE_TOWARD_RAD};
use crate::earth::tide_pools::TidePoolLife;
use crate::earth::towers::Towers;
use crate::earth::voyages::VoyageLayer;
use crate::earth::waders::{self, Waders};
use crate::earth::wakes::WakeLayer;
use crate::earth::waterspouts::WaterspoutLayer;
use crate::earth::welcome::{Newcomers, Outing, Welcome};
use crate::earth::whirls::{self, WhirlLayer};
use crate::earth::wisps::Wisps;
use crate::earth::wrack::WrackLayer;
use crate::earth::{
    AtlasLayer, BuiltLayer, CameraPose, CloudLayer, FloraLayer, FloraStats, FlyCamera, Guide,
    LandmarkLayer, LayerStats, Moment, Pins, RainLayer, SkyLayer, TerrainLayer, TerrainStats,
    TileInbox, Tour, WheelLayer, find, flat_distance_m, place_labels, place_names, place_signs,
    plan,
};
use crate::garbage_truck_mesh::reached_m;
use crate::play::building::Site;
use crate::play::lamps::shown_by;
use crate::play::runs::RunsAsk;
use crate::play::sound::{FixedSound, FromMods, Hearing, Ride, SoundScene, Underfoot};
use crate::play::{
    CameraRoom, Hud, MapShape, MapSign, PlayControls, Ring, TOP_LINES_PX, VoiceChat, VoiceMode,
    WorldSound, horizon, is_wheel,
};
use crate::play::{is_marker, round_of_tile};
use crate::sea::swell_trains;
use crate::speed_page::{Shown, SpeedPage};
use crate::telescope_mesh::LOOKS_FROM_M;
use crate::voyages::SeaRoute;
use crate::{
    ClientContext, ClientModule, Device, DoorRequest, DoorStands, Entry, Menu, PlacedLandmark,
    PlacedWheel, Pressed, Settings, Spelling, Steadiness, Steering, StoredGame,
};
use ow_agents::Holiday;
use ow_assembly::{BigWheel, WheelRules, WheelState, riders_share};
use ow_built::{Building, Label, LabelKind, PavedArea, Road};
use ow_geo::{GeoRect, Geodetic, LocalFrame};
use ow_math::{DVec3, Quat, Transform, Vec3, hypot, smoothstep};
use ow_ocean::{SeaRules, SwellTrain, TideBefore, TideRules, mean_square_slope, white_share};
use ow_port_platform::{InputEvent, Key};
use ow_port_render::{
    Focus, InstanceDesc, InstanceHandle, MAX_PLUMES, MaterialDesc, MaterialHandle, MeshHandle,
    Plume, RenderPort, SeaDesc,
};
use ow_port_telemetry::Severity;
use ow_port_ui::{Anchor, PlacedWidget, UiFrame, Widget};
use ow_session::{
    Appearance, Dents, NetId, PlayerActivity, PlayerStatus, ReplicatedEntity, Snapshot, StandIn,
};
use ow_sky::{WorldTime, sun_direction};
use ow_sound::NoiseKind;
use ow_terrain::{Ground, TerrainTile};
use ow_traffic::Lamp;
use ow_viewer::{MapStyle, ground_at};
use ow_weather::{Climate, Weather};
use ow_wildlife::Outdoors;
use ow_world::{DeviceReport, Governor, QualitySettings, QualityTier, Resolution, Saver};
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::f64::consts::FRAC_PI_3;

/// How far round from the way somebody on a drop tower faces the view of them is, in radians:
/// from outside and beside them, with the tower at one side and the coast at the other.
const BESIDE_MAST_RAD: f64 = 1.9;
/// Where the engine of a car steams, in shares of its height above its balance point and
/// of its length ahead of it.
const BONNET: (f32, f32) = (0.3, 0.33);
/// How many times as high as its radius a burning car's flames stand, and how high over the
/// road they begin, in metres.
const CAR_FLAMES: f32 = 3.0;
const ENGINE_UP_M: f64 = 0.8;
/// How far off what somebody has put down hums, in metres.
const MACHINES_HEARD_M: f64 = 20.0;
/// How far off fountains are seen and heard, in metres.
const FOUNTAIN_SEEN_M: f64 = 400.0;
const FOUNTAIN_HEARD_M: f64 = 60.0;
/// The farthest off a dust devil is heard, in metres.
const WHIRL_HEARD_M: f64 = 60.0;
/// How far off a waterspout is heard, in metres.
const SPOUT_HEARD_M: f64 = 1_800.0;
/// How far one sees where the weather is not known, in metres.
const CLEAR_SEES_M: f64 = 40_000.0;
/// The farthest off docks, masts and what stands there are heard, in metres.
const HARBOR_HEARD_M: f64 = 70.0;
/// How long something said stays on the screen, in seconds.
const TALK_SHOWN_S: f64 = 10.0;
/// How tall most of what shadows fall on is, in metres.
const TALL_M: f64 = 40.0;
/// How far off what is sharp in a picture is taken to be when nothing is in the middle of it,
/// in metres.
const FAR_FOCUS_M: f64 = 300.0;
/// How near a name on the map has to be to say where a picture was taken, in metres.
const NAMED_WITHIN_M: f64 = 120.0;
/// Something no farther than this over or under the land, in metres, stands on it.
const ON_LAND_WITHIN_M: f64 = 0.9;
/// How far across the window the lines of a list reach while the globe is looked at, in logical
/// pixels. No name of a place is written there meanwhile.
const LIST_WIDE_PX: f32 = 460.0;
/// The weather is clear for whoever looks from space with less of the sky in cloud than this.
const CLEAR_COVER: f64 = 0.1;
/// Once detail is this many times coarser than the tier's own, because the
/// device cannot keep up, the sun's shadows go too.
const NO_SHADOWS_FROM_SCALE: f64 = 3.0;
/// The key that shows how fast the game is, and hides it again.
const SPEED_KEY: Key = Key::F3;
/// How long the device has to keep up in full detail before they come back,
/// in seconds.
const SHADOWS_BACK_AFTER_S: f64 = 60.0;

/// How far a player goes before the log says again where they are, in
/// metres.
const TOLD_EVERY_M: f64 = 50.0;
/// The least time between two such lines, in seconds.
const TOLD_EVERY_S: f64 = 2.0;
/// How long the eyes of somebody who falls asleep take to shut, in seconds, and how much darker
/// everything is to shut ones, in stops.
const EYES_SHUT_IN_S: f64 = 1.2;
const SHUT_STOPS: f32 = 14.0;
/// How many kinds of surface of the town the log names as the heaviest.
const HEAVIEST_NAMED: usize = 12;
/// How many times a second the view moves up and down in an earthquake.
const SHAKE_HZ: f64 = 2.3;
/// How far the view turns for each metre the ground travels in an
/// earthquake, in radians.
const SHAKE_TURN_RAD_PER_M: f64 = 0.2;
/// The lowest the camera sits when the map view opens, in metres above the
/// ellipsoid, so a neighbourhood fits on screen.
const MAP_MIN_HEIGHT_M: f64 = 1_500.0;
/// The farthest the near plane may be while the camera follows a player,
/// in metres: nearer than the player is to the camera in any activity.
const FOLLOW_NEAR_M: f64 = 0.5;
/// How near it comes where the camera is beside a wall, in metres, so that the wall is not cut
/// open at the edge of the picture, and how much of the way to the wall it is.
const WALLED_NEAR_M: f64 = 0.12;
const WALLED_NEAR_SHARE: f64 = 0.7;
/// How high the head of a player is over their feet, and how far from it the camera has to be for
/// that, in metres: from nearer, they are not drawn themselves.
const HEAD_UP_M: f64 = 1.6;
const PAST_HEAD_M: f64 = 0.55;
/// The map view looks this far from straight down, in radians, so that
/// north stays up on screen.
const MAP_TILT_RAD: f64 = 0.01;
/// The map view shows names from this many times further than the ground
/// view does.
const MAP_LABEL_REACH: f64 = 4.0;
/// How many frames after the first view has loaded the camera still
/// returns to its starting height.
const FRAMES_HELD_AFTER_LOADING: u64 = 3;
/// How many layers lie on the ground and grow a patch at a time: docks, graves, drives, the foot
/// of walls, lawns, and petals and leaves.
const GROUND_LAYERS: u64 = 6;
/// The terrain may use the whole tile budget and the built layer half as
/// much again.
const BUILT_AND_TERRAIN_SHARES: f64 = 1.5;
/// How much of its tile memory the terrain lends the built layer at most, as a share, in how
/// many steps, and how much more than it needs now it keeps, as a factor.
const LENT_SHARE: f64 = 0.375;
const LENT_STEPS: f64 = 6.0;
const TERRAIN_KEEPS: f64 = 1.25;
/// The least and the most memory the map may be given while the game runs, in megabytes, how
/// far shadows may be drawn, in metres, and how few and how many frames a second may be aimed at.
const TILES_MB: (f64, f64) = (48.0, 8_192.0);
const SHADOWS_MOST_M: f64 = 2_000.0;
const FRAMES_AIMED: (f64, f64) = (10.0, 240.0);
/// How far below the level the sun is when the trails of airliners are dark, in radians, and how
/// much light is left on them then.
const TRAILS_DARK_RAD: f64 = 0.12;
const TRAILS_BY_NIGHT: f64 = 0.06;
/// How fast the gusts of the sea breeze are where no weather is known, in metres per second.
const SEA_BREEZE_GUSTS_M_S: f64 = 5.4;
/// The height the wind over the sea is measured at, in metres.
const WIND_AT_M: f64 = 10.0;
/// How full creeks are while the ground is wet from rain, against when all the soil is,
/// as a share.
const RAIN_IN_CREEKS: f64 = 0.85;
/// Ground lower than this, in metres above the ellipsoid's sea level, is
/// drawn as water on the small map.
const MAP_WATER_BELOW_M: f64 = -0.02;
/// How quickly the speed the player is heard to move at follows them, in
/// seconds, and the most it can be, in metres per second: more is being
/// put somewhere.
const EAR_STEADIES_S: f64 = 0.15;
const EAR_MOST_M_S: f64 = 150.0;
/// How often the way to a place is worked out again as the player moves,
/// in frames.
const GUIDE_REFRESH_FRAMES: u32 = 90;
/// How near the place a player must come to have arrived, in metres.
const ARRIVED_WITHIN_M: f64 = 12.0;
/// How far somebody on foot is moved from one frame to the next, in metres, when they did not
/// go there but were brought.
const SET_DOWN_BEYOND_M: f64 = 60.0;
/// How little they go from one frame to the next once they are there, in metres.
const SET_DOWN_WITHIN_M: f64 = 1.0;
/// How far over the ground heights are looked for from, in metres: over every roof.
const TALLEST_M: f64 = 400.0;
/// How long something the player is told stays up, in seconds.
const NOTICE_S: f64 = 6.0;
/// How a list tells players to choose, and what those with only a screen are told instead.
const BY_NUMBER: &str = "Choose by number";
const TAP_ONE: &str = "Tap one to choose it";
/// What somebody who has just stepped into the world is told.
const STEPPED_IN: &str = "You are in the world";
const MENU: &str = "Menu";
/// What somebody is told who has taken the last of their first steps.
const KNOWS_THE_WAY: &str = "You know your way now. The menu has things to do";
/// The colour of the line drawn along the way to a place.
const GUIDE_COLORS: [[f32; 4]; 2] = [[0.1, 0.75, 1.0, 1.0], [1.0, 0.68, 0.0, 1.0]];
/// How far the line along the way is pulled toward the camera, as a
/// fraction of its depth, so the road under it does not show through.
const GUIDE_DEPTH_BIAS_FRACTION: f32 = 0.006;
/// The height of the credit line, in logical pixels.
const CREDIT_TEXT_PX: f32 = 11.0;
/// The same in a window lower than this, both in logical pixels.
const CREDIT_SMALL_TEXT_PX: f32 = 9.0;
const CREDIT_SMALL_BELOW_PX: f32 = 360.0;
/// A window narrower than the first and lower than the second is a small phone's held upright,
/// in logical pixels.
const SMALL_UPRIGHT_PX: [f32; 2] = [480.0, 700.0];
/// How far apart its lines are, as a share of its height.
const CREDIT_LINE_SHARE: f32 = 1.2;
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
    /// What the weather is like there, and where the land ends. When playing, the server must
    /// be given the same.
    pub climate: Climate,
    /// Where eelgrass grows on the floor of the sea.
    pub eelgrass: Vec<EelgrassBed>,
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
    /// The kind of map the ground is drawn as while nobody plays. B goes to the next.
    pub style: MapStyle,
    /// Play rather than fly: the keys steer the player's character, the
    /// camera follows it, and the play interface and sounds are on. The
    /// server needs a [`crate::play::PlayServer`] for anything to happen.
    pub play: bool,
    /// When the player is heard by those nearby, in a session with others.
    pub voice: VoiceMode,
    /// How the player hears the world.
    pub hearing: Hearing,
    /// What stands somewhere and plays by itself.
    pub fixed_sounds: Vec<FixedSound>,
    /// The big wheels of the world. When playing, the server must be
    /// given the same ones.
    pub wheels: Vec<PlacedWheel>,
    /// The landmarks of the world. When playing, the server must be given
    /// the same ones.
    pub landmarks: Vec<PlacedLandmark>,
    /// Where nobody on the beach settles down and nothing wild grows, such as the courts there,
    /// each with how far round it, in metres.
    pub beach_kept_clear: Vec<(Geodetic, f64)>,
    /// How somebody is received who has just come.
    pub newcomers: Newcomers,
    /// Where fireworks are let off from on the nights that have them, such as a barge.
    pub fireworks_from: Option<Geodetic>,
    /// Where aeroplanes show figures over the sea on the days that have an air show.
    pub air_show_at: Option<ShowSite>,
    /// The ways airliners take over the world.
    pub air_routes: Vec<AirRoute>,
    /// The ways boats take over the sea. When playing, the server must be given the same ones.
    pub sea_routes: Vec<SeaRoute>,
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
            climate: Climate::sample(),
            eelgrass: Vec::new(),
            time_rate: 1.0,
            tier: None,
            adaptive_detail: true,
            tour: None,
            built: true,
            labels: true,
            map: false,
            style: MapStyle::default(),
            play: false,
            voice: VoiceMode::default(),
            hearing: Hearing::default(),
            fixed_sounds: Vec::new(),
            wheels: Vec::new(),
            landmarks: Vec::new(),
            beach_kept_clear: Vec::new(),
            newcomers: Newcomers::default(),
            fireworks_from: None,
            air_show_at: None,
            air_routes: Vec::new(),
            sea_routes: Vec::new(),
        }
    }
}

/// Draws the Earth from wherever the camera is.
///
/// Controls: the ground is dragged with the pointer and comes nearer with the wheel, a
/// second button or Shift leads round what is looked at, and near the street a held button
/// looks around. W, A, S and D fly, E and Q rise and sink, the arrow keys look around, Shift
/// flies faster, T finds a place by its name, Enter steps into the world where its host has a
/// way in, H lists every other key, M opens and closes the map view, a click in it puts a pin in or takes
/// one out, K puts one in under the camera or the player, L shows and hides place
/// names, Tab starts or stops the tour and Escape opens the menu, which leads to everything
/// else and out of the application. While playing, H lists what can be done just then.
///
/// When playing, the movement keys belong to the character instead; see
/// [`PlayControls`].
pub struct EarthViewer {
    play: Option<Play>,
    /// The player's own runs of a challenge.
    runs: RunLayer,
    /// The wheel of what can be held, as it is drawn.
    ring: Ring,
    /// The heights between the pins in the map.
    survey: Survey,
    /// Their pictures, and the films they make of what happened.
    studio: Studio,
    /// The player's challenges, and the one they are making.
    maker: MakerLayer,
    inspector: InspectLayer,
    builder: BuilderLayer,
    /// Who the player is together with.
    friends: FriendLayer,
    /// Receiving the player, if they have just come.
    welcome: Welcome,
    /// Whether the player asked to be taken to the place to practise in, and is not yet.
    wants_practice: bool,
    /// What the player does, until it is put with what they have done before.
    tally: Tally,
    /// Whether the menu was open in the frame before.
    reads_menu: bool,
    config: EarthViewerConfig,
    camera: FlyCamera,
    /// The units the player reads.
    units: crate::settings::Units,
    /// Puts what is shown in the player's language.
    interpreter: crate::settings::Interpreter,
    terrain: Option<TerrainLayer>,
    built: Option<BuiltLayer>,
    /// The count of damage records from the server that the built layer
    /// was last drawn to.
    damage_shown: Option<u64>,
    /// How many times mods and places had become known when the map was last changed as they
    /// have it.
    map_changes: Option<(u64, u64)>,
    inbox: TileInbox,
    labels_on: bool,
    map_on: bool,
    pins: Pins,
    /// Looking at the world while nobody plays.
    roam: Roam,
    /// The names and borders of the world.
    atlas: AtlasLayer,
    /// What to say about the pins when nobody plays, and for how many more seconds.
    pins_said: (String, f64),
    /// True until the first view has loaded or the player moves: the
    /// camera keeps returning to its starting height, so that a start at
    /// street level is not left hanging where coarse early terrain pushed it.
    holding_start_height: bool,
    /// The frame on which the first view finished loading.
    settled_at: Option<u64>,
    /// The tier's tile memory budget for one layer, in bytes.
    tile_memory_bytes: u64,
    /// What of it the terrain lends the built layer now, in steps of [`LENT_STEPS`].
    lent_steps: f64,
    /// Which names walls hide.
    hidden: RefCell<Hidden>,
    /// The heading and pitch to return to when the map view closes.
    before_map: Option<(f64, f64)>,
    sky: SkyLayer,
    /// The time the waves are drawn at when there is no server's to go
    /// by, in seconds.
    sea_seconds: f64,
    /// Where the tide has the sea, in metres above the ellipsoid.
    sea_level_m: f64,
    /// What the tide did in the day before.
    tide_before: RefCell<TideBefore>,
    /// How wet the land is, 0 to 1, for the water in the creeks.
    wet: f64,
    flora: FloraLayer,
    drives: DriveLayer,
    skirting: SkirtingLayer,
    litter: LitterLayer,
    burials: BurialLayer,
    docks: DockLayer,
    cranes: CraneLayer,
    lawn: LawnLayer,
    clouds: CloudLayer,
    globe_clouds: GlobeClouds,
    rain: RainLayer,
    /// The hail that falls, and that lies on the ground.
    hail: RainLayer,
    hailstones: Hailstones,
    wakes: WakeLayer,
    spouts: SpoutLayer,
    dust: DustLayer,
    blown: BlownLayer,
    whirls: WhirlLayer,
    waterspouts: WaterspoutLayer,
    /// Which effects of the weather are in sight: hot air, what the wind drives, and rain or
    /// fog far off.
    effects_shown: [bool; 5],
    marks: MarkLayer,
    puddles: PuddleLayer,
    runoff: RunoffLayer,
    kelp: KelpLayer,
    rips: RipLayer,
    seabed: SeabedLife,
    eelgrass: EelgrassLayer,
    bay: BayLife,
    /// The birds that fly home of an evening, and the compass direction to the land.
    flyway: FlywayLayer,
    inland_rad: f64,
    /// The shoals of fish at the top of the sea.
    shoals: ShoalLayer,
    bathers: Bathers,
    swimmers: Swimmers,
    kites: KiteLayer,
    sparks: SparkLayer,
    rainbow: Rainbow,
    low_deck: LowDeck,
    curtains: Curtains,
    /// The heaped clouds in the distance.
    towers: Towers,
    wisps: Wisps,
    bolts: Bolts,
    airliners: AirlinerLayer,
    air_show: AirShowLayer,
    /// Bees, smoke and holes in the ground.
    surprises: SurpriseLayer,
    voyages: VoyageLayer,
    /// The dark edge of what is seen through a telescope, and whether the player looks
    /// through one.
    scope: (ScopeEdge, bool),
    /// The cross of whoever takes aim at a stall, and whether the player plays a game: then
    /// whether they take aim.
    cross: (Cross, Option<bool>),
    /// How far the player's eyes are shut in sleep, 0 to 1.
    eyes_shut: f64,
    flags: FlagLayer,
    /// The steps of escalators.
    escalators: EscalatorLayer,
    /// The storm drains the player is in.
    drains: DrainLayer,
    /// What everything near stands on.
    stands_on: StandsOn,
    hoses: HoseLayer,
    footing: FootingLayer,
    headlights: HeadlightLayer,
    flames: FlameLayer,
    /// The hot air over the fires of the last frame.
    plumes: [Plume; MAX_PLUMES],
    small: SmallLife,
    pigeons: Pigeons,
    perchers: Perchers,
    waders: Waders,
    crawlers: Crawlers,
    tide_pools: TidePoolLife,
    /// The sea that runs up the sand.
    swash: SwashLayer,
    /// What it leaves on the beach.
    wrack: WrackLayer,
    squirrels: Squirrels,
    kerb_bins: BinLayer,
    holidays: HolidayLayer,
    /// What is cooked on the grills in gardens near by, in Earth-centred metres.
    hot_grills: Vec<DVec3>,
    garlands: GarlandLights,
    heavens: HeavensLayer,
    beacons: BeaconLayer,
    glow: GlowLayer,
    signals: SignalLayer,
    grunion: GrunionLayer,
    wheels: WheelLayer,
    landmarks: LandmarkLayer,
    skins: SkinLayer,
    characters: CharacterLayer,
    /// How long the viewer has run, in seconds: the clock trains keep while
    /// there is no server to share one.
    viewed_seconds: f64,
    lamps: StreetLamps,
    /// How high the sun was last drawn, in radians.
    sun_rad: f64,
    /// How much the waves make of the light on the floor of the sea: see [`SeaDesc::dapples`].
    dapples: f32,
    /// How high it would be for the light there is, in radians: lower in an eclipse.
    by_light_rad: f64,
    /// How far under the sea the eye is, in metres, when it is.
    under_sea_m: Option<f64>,
    /// The trains of the swell.
    trains: Vec<SwellTrain>,
    /// The wheels turning by themselves, while no server says how they
    /// stand.
    turning: Vec<BigWheel>,
    governor: Governor,
    /// What spares the battery.
    saver: Saver,
    /// The page that shows how fast the game is, while the player wants it.
    speed: SpeedPage,
    /// The most dots the tier draws, what share of the screen's that is now, and what the
    /// renderer was last told.
    most_px: f64,
    resolution: Resolution,
    sharpness: f32,
    /// How far the tier draws the sun's shadows, in metres.
    shadows_to_m: f64,
    /// How many frames a second are aimed at.
    frames_aimed_at: f64,
    /// Seconds until shadows are drawn, or zero while the device keeps up
    /// with them.
    no_shadows_s: f64,
    tier: QualityTier,
    /// How many times as many tiles as usual are taken in with a frame, while frames are slow.
    pace: usize,
    touring: bool,
    tour_seconds: f64,
    pointer_captured: bool,
    announced_settled: bool,
    /// How long the tiles have not been to be had, in seconds.
    cut_off_s: f64,
    /// Whether the log has been told what the wild plants come to.
    flora_told: bool,
    frames: u64,
    /// The settings, while they are open.
    menu: Option<Menu>,
    hints: Hints,
    /// Whether an open list needs the room of the credits.
    credits_aside: bool,
    /// What the player chose to spell out, from the next frame on.
    spells: Option<Spelling>,
}

/// How far a car has to have moved since it was first seen to be marked on
/// the small map, in metres.
const MOVED_M: f64 = 2.0;

/// When the player is told that tiles cannot be had: from so long after it began, since
/// one that fails is had a moment later, and until this long after, in seconds.
const CUT_OFF_TOLD_S: std::ops::Range<f64> = 3.0..12.0;
/// What they are told.
const CUT_OFF: &str = "Parts of the map cannot be loaded. Trying again...";
/// How often the log says how the line to the server does, in seconds.
const LINE_TOLD_EVERY_S: f64 = 10.0;

/// The names of those heard speaking now.
/// Whether the pumps of a fountain at a place in Earth-centred metres have power and water.
fn runs_at(supply: &ow_session::SupplyNews, at: DVec3) -> bool {
    let place = Geodetic::from_ecef(at);
    supply.has_power_at(place) && supply.has_water_at(place)
}

fn speaking_now(voice: &VoiceChat, session: &crate::SessionNews) -> Vec<String> {
    voice
        .speaking()
        .filter_map(|who| session.roster.name_of(who))
        .map(str::to_owned)
        .collect()
}

/// The land wild plants grow on, read from the layers drawn.
struct DrawnLand<'a> {
    terrain: &'a TerrainLayer,
    built: Option<&'a BuiltLayer>,
}

impl Land for DrawnLand<'_> {
    fn height_m(&self, latitude_rad: f64, longitude_rad: f64) -> Option<f64> {
        self.terrain.ground_height_m(latitude_rad, longitude_rad)
    }

    fn fineness(&self, latitude_rad: f64, longitude_rad: f64) -> KnownFineness {
        let ground = self.terrain.level_at(latitude_rad, longitude_rad);
        let built = self
            .built
            .and_then(|built| built.level_at(latitude_rad, longitude_rad));
        let here = GeoRect::around(Geodetic::new(latitude_rad, longitude_rad, 0.0), 0.0);
        let renewals = self.built.map_or(0, |built| built.renewals_in(&here));
        (ground.unwrap_or(0), built.unwrap_or(0), renewals)
    }

    fn paved_in(&self, area: &GeoRect, take: &mut dyn FnMut(&[PavedArea])) {
        if let Some(built) = self.built {
            built.paved_in(area, take);
        }
    }

    fn built_in(&self, area: &GeoRect, take: &mut dyn FnMut(&[Building], &[Road])) {
        if let Some(built) = self.built {
            built.built_in(area, take);
        }
    }

    fn ground_in(&self, area: &GeoRect, take: &mut dyn FnMut(&TerrainTile)) {
        self.terrain.ground_in(area, take);
    }
}

/// The shade behind text for everybody else: enough to read white by over a pale sky.
const TEXT_SHADE: [f32; 4] = [0.005, 0.005, 0.01, 0.34];
/// The ground behind text for whoever asked for one: nearly black.
const TEXT_BACKING: [f32; 4] = [0.005, 0.005, 0.01, 0.82];

/// What the viewer keeps while the player plays.
struct Play {
    controls: PlayControls,
    hud: Hud,
    sound: WorldSound,
    surroundings: Surroundings,
    /// Where the player was last heard from, in Earth-centred metres, and
    /// how fast they move, in metres per second.
    heard_from: Option<(DVec3, DVec3)>,
    /// Whether what was last heard was a film.
    hears_film: bool,
    voice: VoiceChat,
    /// Who the log was last told is speaking.
    speaking_told: Vec<String>,
    /// For how long the line to the server has been watched since it was last
    /// told of, in seconds, and what had been counted then: frames, uneven frames,
    /// frames of speech and those of them that were made up.
    line_told: (f64, [u64; 4]),
    /// Where each car drawn was first seen, in Earth-centred metres.
    cars_seen: BTreeMap<NetId, DVec3>,
    /// Where the followed entity was last seen.
    followed: Option<Geodetic>,
    /// Where the player was when the log last said so, in Earth-centred
    /// metres, and how many seconds ago that was.
    told_at: Option<(DVec3, f64)>,
    /// What the player was last seen doing, so a change can be logged.
    activity: Option<PlayerActivity>,
    /// Whether the last line logged for `activity` could say how high the
    /// player was.
    height_logged: bool,
    /// Whether the player is being brought somewhere.
    brought: Brought,
    /// The way to a place the player asked for.
    guide: Option<Guide>,
    /// What helps the player drive, if they want it.
    drive_help: DriveHelp,
    /// What climbs for them, if they want it.
    climb_help: ClimbHelp,
    aim: Aim,
    plans: Plans,
    outlines: Outlines,
    /// Frames since the way was last worked out.
    guide_age: u32,
    /// The line drawn along the way.
    guide_drawn: Option<(MeshHandle, InstanceHandle)>,
    guide_materials: [Option<MaterialHandle>; 2],
    /// Something to say about the search when there is no way to show,
    /// and for how many more seconds.
    notice: (String, f64),
    /// How many things the host has had to tell that were taken in.
    notices_seen: u64,
    /// The money the player was last seen to have, so a change can be logged.
    money_cents: Option<i64>,
    /// How many things said the player has been shown, and for how many
    /// more seconds the last of them stay up.
    talk: (u64, f64),
    /// What of the session the log has been told: whether the welcome,
    /// how many members, and what of its end.
    session_told: (bool, usize, Option<String>),
    /// Who the log was last told can be seen on neighbouring servers:
    /// each name with its server.
    across_told: Vec<(String, String)>,
    /// The camera the player takes pictures with, while they do.
    photo: Option<Photo>,
}

impl Play {
    /// Somebody who starts to play facing a compass direction, in radians.
    fn new(config: &EarthViewerConfig, heading_rad: f64) -> Self {
        Self {
            controls: PlayControls::new(heading_rad),
            hud: Hud::new(),
            sound: WorldSound::new(config.hearing),
            surroundings: Surroundings::default(),
            heard_from: None,
            hears_film: false,
            voice: VoiceChat::new(config.voice),
            speaking_told: Vec::new(),
            line_told: (0.0, [0; 4]),
            cars_seen: BTreeMap::new(),
            followed: None,
            told_at: None,
            activity: None,
            height_logged: false,
            brought: Brought::default(),
            guide: None,
            drive_help: DriveHelp::default(),
            climb_help: ClimbHelp::default(),
            aim: Aim::default(),
            plans: Plans::default(),
            outlines: Outlines::default(),
            guide_age: 0,
            guide_drawn: None,
            guide_materials: [None; 2],
            notice: (String::new(), 0.0),
            notices_seen: 0,
            talk: (0, 0.0),
            session_told: (false, 0, None),
            across_told: Vec::new(),
            photo: None,
            money_cents: None,
        }
    }

    /// Shows the way to a place from the next frame on.
    fn lead_to(&mut self, name: String, target: Geodetic) {
        self.notice = (String::new(), 0.0);
        self.guide = Some(Guide {
            name,
            target,
            line: Vec::new(),
            length_m: 0.0,
            seconds: 0.0,
            driving: false,
        });
        self.guide_age = GUIDE_REFRESH_FRAMES;
    }

    /// Takes the drawn line away.
    fn erase_guide(&mut self, render: &mut dyn RenderPort) {
        if let Some((mesh, instance)) = self.guide_drawn.take() {
            let _ = render.despawn_instance(instance);
            let _ = render.destroy_mesh(mesh);
        }
    }

    /// Draws the line along the way afresh.
    fn draw_guide(
        &mut self,
        render: &mut dyn RenderPort,
        from_m: f64,
        ground_m: super::guide::GroundUnder<'_>,
        easy_colors: bool,
    ) {
        self.erase_guide(render);
        let guide = self.guide.as_ref();
        let Some((origin, mesh)) = guide.and_then(|guide| guide.ribbon(from_m, ground_m)) else {
            return;
        };
        let which = usize::from(easy_colors);
        let material = match self.guide_materials[which] {
            Some(material) => material,
            None => {
                let Ok(material) = render.create_material(MaterialDesc {
                    base_color: GUIDE_COLORS[which],
                    unlit: true,
                    double_sided: true,
                    depth_bias_fraction: GUIDE_DEPTH_BIAS_FRACTION,
                    ..MaterialDesc::default()
                }) else {
                    return;
                };
                self.guide_materials[which] = Some(material);
                material
            }
        };
        let Ok(mesh) = render.create_mesh(mesh) else {
            return;
        };
        match render.spawn_instance(InstanceDesc {
            mesh,
            material,
            transform: Transform::from_translation(origin),
            casts_shadows: false,
            visible: true,
        }) {
            Ok(instance) => self.guide_drawn = Some((mesh, instance)),
            Err(_) => {
                let _ = render.destroy_mesh(mesh);
            }
        }
    }
}

impl Play {
    /// Where the cars to mark on the small map are: the player's own, and
    /// those that have moved since they were first seen. A street of parked
    /// cars would hide the street.
    fn cars_on_map(&mut self, snapshot: &Snapshot, own: NetId) -> Vec<Geodetic> {
        let seen = std::mem::take(&mut self.cars_seen);
        let mut marks = Vec::new();
        for entity in &snapshot.entities {
            let Appearance::Figure {
                kind:
                    StandIn::Car
                    | StandIn::Bus
                    | StandIn::GarbageTruck
                    | StandIn::GarbageTruckReaching
                    | StandIn::GarbageTruckTipping
                    | StandIn::Sweeper
                    | StandIn::IceCreamTruck
                    | StandIn::IceCreamTruckSelling
                    | StandIn::Ambulance
                    | StandIn::AmbulanceHurrying
                    | StandIn::AmbulanceThere
                    | StandIn::FireEngine
                    | StandIn::FireEngineHurrying
                    | StandIn::FireEngineThere
                    | StandIn::PoliceCar
                    | StandIn::PoliceCarHurrying
                    | StandIn::PoliceCarThere
                    | StandIn::Tram
                    | StandIn::Locomotive
                    | StandIn::FreightLocomotive
                    | StandIn::Bike,
                color,
                ..
            } = entity.appearance
            else {
                continue;
            };
            let at = entity.transform.translation;
            let first = seen.get(&entity.id).copied().unwrap_or(at);
            self.cars_seen.insert(entity.id, first);
            let known = color == crate::play::CAR_COLOR || first.distance(at) > MOVED_M;
            if known && entity.id != own {
                marks.push(Geodetic::from_ecef(at));
            }
        }
        marks
    }
}

/// The markers that stand where a player is asked to go, as signs for the small map.
fn goals_on_map(snapshot: &Snapshot) -> impl Iterator<Item = MapSign> + '_ {
    let markers = (snapshot.entities.iter()).filter(|entity| is_marker(&entity.appearance));
    markers.map(|entity| MapSign {
        at: Geodetic::from_ecef(entity.transform.translation),
        shape: MapShape::Goal,
    })
}

/// A frame that takes this long, in seconds, is a slow one, and the most times as many tiles as
/// usual that are taken in with one.
const SLOW_FRAME_S: f64 = 0.2;
const FASTEST_PACE: usize = 8;

/// How many times as many tiles as usual are taken in with a frame that came so many seconds
/// after the last, when it was `pace` times. Tiles are limited by the frame so that none takes
/// long; where all take long, the world would only come slower for it.
fn pace_after(pace: usize, elapsed_s: f64) -> usize {
    if elapsed_s >= SLOW_FRAME_S {
        (pace * 2).min(FASTEST_PACE)
    } else {
        (pace / 2).max(1)
    }
}

/// Grass greener than this, and soil with more water in it, each 0 to 1, hold their dust.
const DUST_UNDER_GREEN: f64 = 0.55;
const DUST_UNDER_WATER: f64 = 0.4;
/// Sand is dry from so high over the sea, in metres, and a beach lies up to so high over it and
/// so near the coast.
const DRY_SAND_FROM_M: f64 = 1.2;
const BEACH_UP_TO_M: f64 = 5.5;
const BEACH_WITHIN_M: f64 = 350.0;
/// The share of the sky under low cloud from which it begins to hide the clouds over it, and
/// at which it hides them all.
const HIDES_CLOUDS: (f64, f64) = (0.6, 0.95);

/// A weather with only the clouds over the low ones off the sea, for an eye in Earth-centred
/// metres that is so far from the sea, in metres.
fn over_low_cloud(weather: &Weather, coast_m: f64, eye: DVec3) -> Weather {
    let height_m = Geodetic::from_ecef(eye).height_m;
    let low = weather.low_cloud.over(coast_m, height_m);
    let over_it = (1.0 - (1.0 - weather.cloud_cover) / (1.0 - low).max(0.01)).clamp(0.0, 1.0);
    Weather {
        // Nothing is seen of them through a whole deck.
        cloud_cover: over_it * (1.0 - smoothstep(HIDES_CLOUDS.0, HIDES_CLOUDS.1, low)),
        ..*weather
    }
}

impl EarthViewer {
    /// A viewer that starts as `config` says.
    pub fn new(config: EarthViewerConfig) -> Self {
        let touring = config.tour.as_ref().is_some_and(|tour| !tour.is_empty());
        Self {
            play: config
                .play
                .then(|| Play::new(&config, config.start.heading_rad)),
            runs: RunLayer::default(),
            ring: Ring::default(),
            survey: Survey::default(),
            studio: Studio::default(),
            maker: MakerLayer::default(),
            inspector: InspectLayer::default(),
            builder: BuilderLayer::default(),
            friends: FriendLayer::default(),
            menu: None,
            hints: Hints::default(),
            welcome: Welcome::default(),
            wants_practice: false,
            tally: Tally::default(),
            reads_menu: false,
            credits_aside: false,
            spells: None,
            camera: FlyCamera::new(config.start),
            units: crate::settings::Units::default(),
            interpreter: crate::settings::Interpreter::default(),
            terrain: None,
            built: None,
            damage_shown: None,
            map_changes: None,
            inbox: TileInbox::new(),
            labels_on: config.labels,
            map_on: false,
            pins: Pins::default(),
            roam: Roam::new(config.start_time, config.style, config.climate.clone()),
            atlas: AtlasLayer::new(&config.state),
            pins_said: (String::new(), 0.0),
            holding_start_height: true,
            settled_at: None,
            tile_memory_bytes: 0,
            lent_steps: 0.0,
            hidden: RefCell::default(),
            before_map: None,
            sky: SkyLayer::new(config.start_time, config.time_rate),
            sea_seconds: 0.0,
            sea_level_m: 0.0,
            tide_before: RefCell::default(),
            wet: 0.0,
            flora: FloraLayer::new(config.climate.clone())
                .keeping_clear(config.beach_kept_clear.clone()),
            drives: DriveLayer::default(),
            skirting: SkirtingLayer::default(),
            litter: LitterLayer::default(),
            burials: BurialLayer::default(),
            docks: DockLayer::default(),
            cranes: CraneLayer::default(),
            lawn: LawnLayer::default(),
            clouds: CloudLayer::new(),
            globe_clouds: GlobeClouds::default(),
            rain: RainLayer::new(),
            hail: RainLayer::of_hail(),
            hailstones: Hailstones::default(),
            wakes: WakeLayer::default(),
            spouts: SpoutLayer::default(),
            dust: DustLayer::default(),
            blown: BlownLayer::default(),
            whirls: WhirlLayer::default(),
            waterspouts: WaterspoutLayer::default(),
            effects_shown: [false; 5],
            marks: MarkLayer::default(),
            puddles: PuddleLayer::default(),
            runoff: RunoffLayer::default(),
            kelp: KelpLayer::default(),
            rips: RipLayer::default(),
            seabed: SeabedLife::default(),
            eelgrass: EelgrassLayer::new(config.eelgrass.clone()),
            bay: BayLife::default(),
            flyway: FlywayLayer::default(),
            // Weather comes off the sea.
            inland_rad: config.climate.fronts_from_rad + std::f64::consts::PI,
            shoals: ShoalLayer::default(),
            sparks: SparkLayer::default(),
            rainbow: Rainbow::default(),
            low_deck: LowDeck::off(config.climate.coast.clone()),
            curtains: Curtains::off(config.climate.coast.clone()),
            towers: Towers::off(config.climate.coast.clone()),
            wisps: Wisps::default(),
            bolts: Bolts::default(),
            airliners: AirlinerLayer::default(),
            air_show: AirShowLayer::default(),
            surprises: SurpriseLayer::default(),
            voyages: VoyageLayer::default(),
            scope: (ScopeEdge::default(), false),
            cross: (Cross::default(), None),
            eyes_shut: 0.0,
            bathers: Bathers::keeping_clear(config.beach_kept_clear.clone()),
            swimmers: Swimmers::default(),
            kites: KiteLayer::default(),
            flags: FlagLayer::default(),
            escalators: EscalatorLayer::default(),
            drains: DrainLayer::default(),
            stands_on: StandsOn::default(),
            hoses: HoseLayer::default(),
            footing: FootingLayer::default(),
            headlights: HeadlightLayer::default(),
            flames: FlameLayer::default(),
            plumes: [Plume::NONE; MAX_PLUMES],
            small: SmallLife::default(),
            pigeons: Pigeons::default(),
            perchers: Perchers::default(),
            waders: Waders::default(),
            crawlers: Crawlers::default(),
            tide_pools: TidePoolLife::default(),
            swash: SwashLayer::default(),
            wrack: WrackLayer::default(),
            squirrels: Squirrels::default(),
            kerb_bins: BinLayer::default(),
            holidays: HolidayLayer::default(),
            hot_grills: Vec::new(),
            garlands: GarlandLights::default(),
            heavens: HeavensLayer::default(),
            beacons: BeaconLayer::default(),
            glow: GlowLayer::default(),
            signals: SignalLayer::default(),
            grunion: GrunionLayer::default(),
            wheels: WheelLayer::new(config.wheels.clone()),
            landmarks: LandmarkLayer::new(config.landmarks.clone()),
            skins: SkinLayer::default(),
            characters: CharacterLayer::default(),
            viewed_seconds: 0.0,
            lamps: StreetLamps::default(),
            sun_rad: 0.0,
            dapples: 0.0,
            by_light_rad: 0.0,
            under_sea_m: None,
            trains: swell_trains(),
            turning: config
                .wheels
                .iter()
                .map(|wheel| BigWheel::new(wheel.shape.clone()))
                .collect(),
            governor: Governor::new(60.0),
            saver: Saver::default(),
            speed: SpeedPage::default(),
            most_px: f64::INFINITY,
            resolution: Resolution::default(),
            sharpness: 1.0,
            shadows_to_m: 0.0,
            frames_aimed_at: 60.0,
            no_shadows_s: 0.0,
            tier: config.tier.unwrap_or(QualityTier::Medium),
            pace: 1,
            touring,
            tour_seconds: 0.0,
            pointer_captured: false,
            announced_settled: false,
            cut_off_s: 0.0,
            flora_told: false,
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

    /// What the layer of wild plants holds.
    pub fn flora_stats(&self) -> FloraStats {
        self.flora.stats()
    }

    /// How many shoals of fish are at the top of the sea near by.
    pub fn shoals(&self) -> usize {
        self.shoals.count()
    }

    /// What is drawn of the sky and what stands in it.
    pub fn heavens_stats(&self) -> HeavensStats {
        self.heavens.stats()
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
        self.is_land_settled() && self.are_plants_settled()
    }

    fn is_land_settled(&self) -> bool {
        self.terrain.as_ref().is_some_and(TerrainLayer::is_settled)
            && self.built.as_ref().is_none_or(BuiltLayer::is_settled)
    }

    fn are_plants_settled(&self) -> bool {
        self.lawn.is_settled()
            && self.drives.is_settled()
            && self.skirting.is_settled()
            && self.litter.is_settled()
            && self.burials.is_settled()
            && self.docks.is_settled()
            && self.terrain.as_ref().is_some_and(|terrain| {
                self.flora.is_settled_on(&DrawnLand {
                    terrain,
                    built: self.built.as_ref(),
                })
            })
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

    /// Whether buildings keep the sun from the player.
    fn is_shaded(&self, sun_direction: DVec3) -> bool {
        self.sun_rad > 0.0
            && self
                .play
                .as_ref()
                .is_some_and(|play| play.surroundings.is_shaded(sun_direction))
    }

    /// Whether `eye`, in Earth-centred metres, is under the ceiling of a tunnel, a storm drain
    /// or a cave.
    fn in_tunnel(&self, eye: DVec3) -> bool {
        let terrain = self.terrain.as_ref();
        self.drains.holds(eye)
            || terrain.is_some_and(|terrain| terrain.is_in_tunnel(Geodetic::from_ecef(eye)))
    }

    /// Whether `eye`, in Earth-centred metres, is in a tunnel or a cave, or in a room of a
    /// landmark, of a shop or of a house with an open door.
    fn indoors(&self, eye: DVec3) -> bool {
        self.in_tunnel(eye)
            || self.landmarks.indoors(eye)
            || self.built.as_ref().is_some_and(|built| built.indoors(eye))
    }

    /// Moves the camera in the map view: the keys slide the map and change
    /// height, and the view stays straight down with north up.
    fn advance_map(
        &mut self,
        context: &ClientContext<'_>,
        input: &[InputEvent],
        ground: Option<f64>,
    ) {
        let mut pose = self.camera.pose();
        pose.heading_rad = 0.0;
        pose.pitch_rad = 0.0;
        self.camera.set_pose(pose);
        self.camera.apply_input(input);
        self.camera.steer(context.steering);
        self.camera.advance(context.elapsed_seconds, ground);
        let mut pose = self.camera.pose();
        pose.heading_rad = 0.0;
        pose.pitch_rad = MAP_TILT_RAD - std::f64::consts::FRAC_PI_2;
        self.camera.set_pose(pose);
    }

    /// Says what the town in sight takes most memory for, so that a new feature that weighs too
    /// much is found by name: each kind of surface with the level of its tiles.
    fn log_what_weighs_most(&self, context: &mut ClientContext<'_>) {
        let Some(built) = &self.built else {
            return;
        };
        let megabytes = |bytes: u64| bytes as f64 / 1_048_576.0;
        let heaviest: Vec<String> = built
            .weights()
            .iter()
            .take(HEAVIEST_NAMED)
            .map(|(name, bytes)| format!("{name} {:.1}", megabytes(*bytes)))
            .collect();
        context.ports.telemetry.log(
            Severity::Info,
            "earth_viewer",
            &format!(
                "built detail drawn, in MB by kind and tile level: {}",
                heaviest.join(", ")
            ),
        );
    }

    /// Notes whether the tiles can be had at all, for the player and the log.
    fn watch_the_source(&mut self, context: &mut ClientContext<'_>) {
        let is_cut_off = self
            .terrain
            .as_ref()
            .is_some_and(|layer| layer.is_cut_off())
            || self.built.as_ref().is_some_and(|layer| layer.is_cut_off());
        let was_s = self.cut_off_s;
        self.cut_off_s = if is_cut_off {
            was_s + context.real_seconds
        } else {
            0.0
        };
        let told = CUT_OFF_TOLD_S.start;
        let words = if was_s < told && self.cut_off_s >= told {
            CUT_OFF
        } else if was_s >= told && !is_cut_off {
            "The map loads again."
        } else {
            return;
        };
        context
            .ports
            .telemetry
            .log(Severity::Info, "earth_viewer", words);
    }

    /// What is drawn about the middle of the screen whatever is written round it: the wheel of
    /// what can be held, or the horizon for somebody who is carried and wants it.
    fn over_the_middle(
        &mut self,
        status: Option<&PlayerStatus>,
        steady: Steadiness,
        view: &ow_world::View,
        (high_px, text_scale): (f32, f32),
    ) -> Vec<PlacedWidget> {
        let Some(status) = status.filter(|_| self.play.is_some() && self.menu.is_none()) else {
            return Vec::new();
        };
        if is_wheel(&status.panel) {
            return self.ring.widgets(&status.panel, high_px, text_scale);
        }
        if !steady.has_horizon() || self.map_on || !status.panel.is_empty() {
            return Vec::new();
        }
        let over_horizon = view
            .forward
            .dot(view.position.normalize_or(DVec3::Y))
            .clamp(-1.0, 1.0);
        horizon(
            status.activity,
            over_horizon.asin(),
            view.fov_y_rad,
            high_px,
        )
    }

    /// The names and the data credit to draw over the scene.
    fn interface(
        &self,
        view: &ow_world::View,
        viewport: ow_port_platform::Viewport,
        above_ground_m: f64,
        status: Option<&PlayerStatus>,
        session: &crate::SessionNews,
        snapshot: &Snapshot,
    ) -> (Vec<PlacedWidget>, Vec<PlacedWidget>) {
        // What belongs to places in the view, and what belongs to the screen.
        let mut placed = Vec::new();
        let mut widgets = Vec::new();
        if let Some(play) = &self.play {
            let lines: Vec<String> = if play.talk.1 > 0.0 || play.controls.saying().is_some() {
                session
                    .chat
                    .iter()
                    .map(|chat| {
                        if chat.from.is_empty() {
                            format!("* {}", chat.text)
                        } else if chat.to_group {
                            // What is said to friends only is marked as such.
                            format!("[/g] {}: {}", chat.from, chat.text)
                        } else {
                            format!("{}: {}", chat.from, chat.text)
                        }
                    })
                    .collect()
            } else {
                Vec::new()
            };
            let mut notice = session.standing();
            if self.credits_aside && session.is_only_slow() {
                // On a phone it would lie over the open list.
                notice.clear();
            }
            if notice.is_empty() && CUT_OFF_TOLD_S.contains(&self.cut_off_s) {
                notice.push_str(CUT_OFF);
            }
            if !session.board.is_empty() {
                // The servers there are to join, under why there is a choice.
                if !notice.is_empty() {
                    notice.push_str("\n\n");
                }
                notice.push_str(&session.board.join("\n"));
            }
            self.interpreter.turn(&mut notice);
            widgets.extend(Hud::talk_widgets(
                &lines,
                play.controls.saying(),
                play.controls.other_letters(),
                &notice,
                &|line| self.interpreter.turn(line),
            ));
            let mut voice: Vec<PlacedWidget> = Hud::voice_widget(
                play.voice.is_talking(),
                play.voice.problem(),
                &speaking_now(&play.voice, session),
            )
            .into_iter()
            .collect();
            self.interpreter.reword(voice.iter_mut());
            widgets.append(&mut voice);
        }
        // What people said stays as they said it.
        let said = widgets.len();
        // An open list is read without names written across it.
        let list_open = self.menu.is_some()
            || self.play.is_some() && status.is_some_and(|status| !status.panel.is_empty());
        // Nor are the names of the town seen through the walls of a room.
        // Nor through the sea.
        let in_room =
            !self.map_on && (self.under_sea_m.is_some() || self.indoors(self.camera.eye()));
        let covered = match self.play {
            Some(_) => Vec::new(),
            None => self.roam.covered(viewport),
        };
        if self.labels_on
            && !list_open
            && !in_room
            && let Some(built) = &self.built
        {
            let reach = if self.map_on {
                LabelReach::on_map(MAP_LABEL_REACH)
            } else {
                LabelReach::from_height(above_ground_m)
            };
            // In a street a name is not read through the walls before it.
            let sees = |at: Geodetic, kind: Option<LabelKind>| {
                if self.map_on || !reach.is_in_streets() {
                    return true;
                }
                let place = at.to_ecef();
                let most_m = kind.map_or(SIGN_REACH_M, |_| reach.most_m);
                let is_near = view.position.distance(place) <= most_m;
                if !is_near || project(view, viewport, place).is_none() {
                    return false;
                }
                let between = (Geodetic::from_ecef(view.position), at);
                let wall_m = |from, to| built.wall_between(from, to);
                let mut hidden = self.hidden.borrow_mut();
                hidden.sees(between, may_be_short_m(kind), &wall_m)
            };
            self.hidden.borrow_mut().next_frame();
            let labels = built.labels();
            placed.extend(place_labels(
                labels,
                &|label| sees(floats_at(label), Some(label.kind)),
                view,
                viewport,
                (reach, covered.clone()),
            ));
            if self.play.is_some() && !self.map_on {
                let signs = built.signs().filter(|sign| sees(sign.at, None));
                put_before(&mut placed, place_signs(signs, view, viewport));
            }
        }
        if self.labels_on && !list_open && !in_room && (self.play.is_none() || self.map_on) {
            put_before(&mut placed, self.atlas.names(view, viewport, covered));
        }
        if self.play.is_some() && self.labels_on && !list_open && !self.map_on {
            // Everyone in the session but this player, where they are drawn.
            let own = session
                .welcome
                .as_ref()
                .map(|welcome| welcome.name.as_str());
            let others = session.roster.members.iter().filter_map(|(name, figure)| {
                if Some(name.as_str()) == own {
                    return None;
                }
                let figure = (*figure)?;
                let drawn = snapshot
                    .entities
                    .iter()
                    .find(|entity| entity.id == figure)?;
                Some((name.as_str(), drawn.transform.translation))
            });
            // And those seen on a neighbouring server, over its edge.
            let across = session
                .roster
                .across
                .iter()
                .filter_map(|(name, _, figure)| {
                    let drawn = snapshot
                        .entities
                        .iter()
                        .find(|entity| entity.id == *figure)?;
                    Some((name.as_str(), drawn.transform.translation))
                });
            put_before(
                &mut placed,
                place_names(others.chain(across), view, viewport),
            );
        }
        if self.play.is_some() {
            // The top of the screen says what the player is told, has and what time
            // it is.
            placed.retain(|name| covers(name).is_none_or(|[_, top, _, _]| top > TOP_LINES_PX));
        }
        if (self.map_on || self.labels_on) && !list_open && !in_room {
            self.pins.write_over(&mut placed, view, viewport);
        }
        if let Some(from) = self.play.as_ref().and_then(|play| play.followed)
            && (self.map_on || self.labels_on)
            && !list_open
        {
            let own = session.welcome.as_ref();
            let own = own.map_or("", |welcome| welcome.name.as_str());
            let places = friends::places(&session.group, snapshot, own);
            let signs = friends::signs(&places, from, view, viewport, self.map_on);
            put_before(&mut placed, signs);
        }
        if self.play.is_none() {
            let scale = viewport.scale_factor.max(0.1);
            let wide_px = viewport.width_px as f32 / scale;
            let high_px = viewport.height_px as f32 / scale;
            // While someone plays it is among what they are told, and the list has it as well.
            let words = if self.survey.is_open() {
                String::new()
            } else if self.pins_said.1 > 0.0 {
                survey::fitting(&self.pins_said.0, wide_px).to_owned()
            } else if self.map_on {
                survey::fitting(&self.pins.measure(), wide_px).to_owned()
            } else {
                String::new()
            };
            widgets.extend((!words.is_empty()).then(|| Hud::told(words)));
            let is_listing = self.survey.is_open() || self.roam.is_busy() || self.menu.is_some();
            let heights = if is_listing {
                Vec::new()
            } else {
                self.survey.widgets(high_px)
            };
            let is_over = survey::is_low(high_px) && !heights.is_empty();
            let has_bottom = self.survey.is_open() || is_over;
            widgets.extend(heights);
            let said = self.roam.widgets(self.menu.is_some()).into_iter();
            widgets.extend(said.filter(|it| !has_bottom || it.anchor != Anchor::BottomCenter));
        }
        placed.extend(self.credits(viewport));
        if let (Some(play), Some(status)) = (&self.play, status) {
            // News shows for a moment even with a way being followed.
            let guidance = match &play.guide {
                Some(guide) if play.notice.0.is_empty() => guide.words(),
                _ => play.notice.0.clone(),
            };
            // What is being typed to say stands where the way does.
            let guidance = match (play.controls.saying(), play.controls.naming()) {
                (None, None) if play.controls.commanding().is_some() => {
                    format!("Line: {}_", play.controls.commanding().unwrap_or_default())
                }
                (None, None) if play.controls.writing().is_some() => {
                    self.maker.asks(play.controls.writing().unwrap_or_default())
                }
                (Some(_), _) => String::new(),
                (None, Some(name)) => format!("Name: {name}_"),
                (None, None) => match (play.controls.telling(), play.controls.seeking()) {
                    (Some(line), _) => format!("They say: {line}_"),
                    (None, Some(thing)) => format!("Look for: {thing}_"),
                    (None, None) => guidance,
                },
            };
            let guidance = guidance.as_str();
            widgets.extend(play.hud.widgets(status, play.controls.typing(), guidance));
            if status.world_seconds > 0.0 && status.activity != PlayerActivity::Waiting {
                let longitude_deg = play.followed.map_or_else(
                    || {
                        Geodetic::from_ecef(self.camera.eye())
                            .longitude_rad
                            .to_degrees()
                    },
                    |place| place.longitude_rad.to_degrees(),
                );
                widgets.push(Hud::sky_line(status, longitude_deg));
                widgets.extend(Hud::captions(&play.sound.captions()));
            }
        }
        self.units.reword(widgets.iter_mut().skip(said));
        self.interpreter.reword(widgets.iter_mut().skip(said));
        (placed, widgets)
    }

    /// Where the lawn sprinklers that run near `eye` stand, in Earth-centred metres.
    fn sprinklers_near(&self, status: Option<&PlayerStatus>, eye: DVec3) -> Vec<DVec3> {
        let (Some(built), Some(status)) = (&self.built, status) else {
            return Vec::new();
        };
        let longitude_deg = Geodetic::from_ecef(eye).longitude_rad.to_degrees();
        let morning = Morning {
            day: (status.world_seconds / 86_400.0 + longitude_deg / 360.0).floor() as i64,
            hour: Hud::hour(status, longitude_deg),
            rain_mm_h: status.weather.rain_mm_h,
        };
        running(
            built.house_fronts(),
            eye,
            &morning,
            &|latitude, longitude| self.terrain.as_ref()?.ground_height_m(latitude, longitude),
        )
    }

    /// Keeps the words over a bare view within the window and clear of the credits.
    fn break_words(&self, widgets: &mut [PlacedWidget], viewport: ow_port_platform::Viewport) {
        let credits_px = self.credits_px(viewport);
        let wide_px = viewport.width_px as f32 / viewport.scale_factor.max(0.1);
        Hud::break_words(widgets, wide_px, credits_px);
    }

    /// About how far up a window the credits reach now, in logical pixels.
    fn credits_px(&self, viewport: ow_port_platform::Viewport) -> f32 {
        let credits = self.credits(viewport);
        credits.map_or(0.0, |credits| credits_high_px(&credits))
    }

    /// Whom the map is owed to, which every picture of it shows.
    fn credits(&self, viewport: ow_port_platform::Viewport) -> Option<PlacedWidget> {
        if self.credits_aside {
            return None;
        }
        let credits = credits_once([
            self.terrain.as_ref().and_then(TerrainLayer::attribution),
            self.built.as_ref().and_then(BuiltLayer::attribution),
        ]);
        // Broken here, as what draws the words knows only how wide the window is.
        let size_px = credit_text_px(viewport);
        let wide_px = viewport.width_px as f32 / viewport.scale_factor.max(0.1);
        let room_px = (wide_px - 2.0 * CREDIT_MARGIN_PX).max(1.0);
        let lines = crate::play::broken_to(&credits.join(" | "), room_px, size_px);
        (!credits.is_empty()).then(|| PlacedWidget {
            anchor: Anchor::BottomLeft,
            offset_px: [CREDIT_MARGIN_PX, -CREDIT_MARGIN_PX],
            widget: Widget::Text {
                text: lines.join("\n"),
                size_px,
                color: [1.0, 1.0, 1.0, 0.85],
            },
        })
    }

    /// True while the keys steer a character rather than the camera.
    pub fn is_playing(&self) -> bool {
        self.play.is_some()
    }

    /// Sends the player's controls, puts the camera behind whatever the
    /// server says to follow, and keeps the small map and the sounds up to
    /// date. Returns false until there is something to follow.
    fn advance_play(&mut self, context: &mut ClientContext<'_>) -> bool {
        let wind_m_s = self.wind_m_s();
        let is_choosing = self.menu.is_some() || self.has_layer_keys();
        let Some(play) = &mut self.play else {
            return false;
        };
        play.sound
            .hear_as(context.ports.audio.as_mut(), context.settings.hearing);
        if play.followed.is_none() {
            play.sound
                .get_ready(context.ports.audio.as_mut(), &self.config.fixed_sounds);
        }
        // While pictures are taken the camera has the controls, and the
        // player stands as they were.
        let walks = (play.photo.as_ref())
            .is_some_and(|photo| photo.is_in_hand() && !photo.is_of_self() && !is_choosing);
        let input = if walks {
            // The phone turns the view; the feet still do as they are told.
            play.controls.steer(Steering {
                forward: context.steering.forward,
                right: context.steering.right,
                ..Steering::default()
            });
            let feet: Vec<InputEvent> = (context.input.iter().copied())
                .filter(|event| {
                    let goes =
                        |key| matches!(key, Key::W | Key::A | Key::S | Key::D | Key::ShiftLeft);
                    matches!(event, InputEvent::Key { key, .. } if goes(*key))
                })
                .collect();
            play.controls.handle(&feet, context.elapsed_seconds)
        } else if play.photo.is_some() || is_choosing {
            play.controls.let_go();
            play.controls.handle(&[], 0.0)
        } else {
            play.controls.steer(context.steering);
            play.controls
                .help_with(context.settings.keys_ease, context.settings.fly_help);
            let mut input = play.controls.handle(context.input, context.elapsed_seconds);
            play.drive_help.drive(&mut input, context.elapsed_seconds);
            if let Some(status) = context.status.filter(|_| context.settings.climbs) {
                let on_foot = status.activity == PlayerActivity::OnFoot;
                play.climb_help.climb(
                    &mut input,
                    on_foot,
                    status.speed_m_s,
                    context.elapsed_seconds,
                );
            }
            play.aim.send(&mut input, context.elapsed_seconds);
            input
        };
        context.send_input(&input);
        if let Some(text) = play.controls.take_said() {
            context.say(&text);
        }
        play.voice.frame(context, play.controls.is_talking());
        let session = context.session;
        let mut news = Vec::new();
        let speaking = speaking_now(&play.voice, session);
        if speaking != play.speaking_told {
            if !speaking.is_empty() {
                news.push(format!("session: speaking nearby: {}", speaking.join(", ")));
            }
            play.speaking_told = speaking;
        }
        if session.line.late_s > 0.0 {
            play.line_told.0 += context.real_seconds;
        }
        if play.line_told.0 >= LINE_TOLD_EVERY_S {
            let (frames, uneven) = session.line.frames;
            let (heard, made_up) = (play.voice.frames_heard(), play.voice.frames_made_up());
            let now = [frames, uneven, heard, made_up];
            let before = std::mem::replace(&mut play.line_told, (0.0, now)).1;
            // On another server it is counted anew.
            let since = |place: usize| now[place].checked_sub(before[place]).unwrap_or(now[place]);
            news.push(format!(
                "session: the line: others shown {:.2} s late, uneven in {} of {} frames, \
                 {} frames of speech played, {} of them made up",
                session.line.late_s,
                since(1),
                since(0),
                since(2),
                since(3)
            ));
        }
        if session.welcome.is_none() {
            // Not welcomed yet, or moving to another server of the map:
            // its welcome is news when it comes, and so is what the
            // player is doing there, even if it is what they did here.
            // Play with no server has no welcome, and is never moved.
            if std::mem::take(&mut play.session_told.0) {
                play.activity = None;
            }
        }
        if let (Some(welcome), false) = (&session.welcome, play.session_told.0) {
            play.session_told.0 = true;
            // A new player looks the way the server starts them, and waits
            // over that place. One who came back or was sent here from
            // another server goes on looking where they looked.
            let fresh = !welcome.back && play.followed.is_none();
            if let (Some(start), true) = (welcome.start, fresh) {
                play.controls.face(start.heading_rad);
                let mut pose = self.camera.pose();
                pose.position.latitude_rad = start.latitude_rad;
                pose.position.longitude_rad = start.longitude_rad;
                pose.heading_rad = start.heading_rad;
                self.camera.set_pose(pose);
            }
            news.push(format!(
                "session: welcomed to \"{}\" as {}{}; it holds {}",
                welcome.server_name,
                welcome.name,
                if welcome.back {
                    ", back where they were"
                } else {
                    ""
                },
                welcome.max_players
            ));
        }
        if session.roster.members.len() != play.session_told.1 {
            play.session_told.1 = session.roster.members.len();
            let names: Vec<&str> = session
                .roster
                .members
                .iter()
                .map(|(name, _)| name.as_str())
                .collect();
            news.push(format!(
                "session: {} here: {}",
                names.len(),
                names.join(", ")
            ));
        }
        let mut across: Vec<(String, String)> = session
            .roster
            .across
            .iter()
            .map(|(name, server, _)| (name.clone(), server.clone()))
            .collect();
        across.sort();
        if across != play.across_told {
            news.push(if across.is_empty() {
                "session: nobody is in sight on another server".to_owned()
            } else {
                format!(
                    "session: in sight on another server: {}",
                    across
                        .iter()
                        .map(|(name, server)| format!("{name} on {server}"))
                        .collect::<Vec<_>>()
                        .join(", ")
                )
            });
            play.across_told = across;
        }
        if session.chat_count != play.talk.0 {
            // Only the newest lines are kept, so at most that many are told.
            let fresh = usize::try_from(session.chat_count - play.talk.0).unwrap_or(usize::MAX);
            let skip = session.chat.len().saturating_sub(fresh);
            for chat in session.chat.iter().skip(skip) {
                let from = if chat.from.is_empty() {
                    "the server"
                } else {
                    &chat.from
                };
                news.push(format!("session: {from} said: {}", chat.text));
            }
        }
        let ending = match (&session.refusal, session.lost()) {
            (Some(refusal), _) => Some(format!("session: refused: {}", refusal.words)),
            (None, _) if session.is_coming_back() => {
                Some("session: the connection was lost; trying to join again".to_owned())
            }
            (None, Some(why)) => Some(format!("session: the connection ended: {why}")),
            (None, None) => None,
        };
        if ending != play.session_told.2 {
            news.extend(ending.clone());
            play.session_told.2 = ending;
        }
        for line in &news {
            context
                .ports
                .telemetry
                .log(Severity::Info, "earth_viewer", line);
        }
        if context.session.chat_count != play.talk.0 {
            play.talk = (context.session.chat_count, TALK_SHOWN_S);
        } else {
            play.talk.1 = (play.talk.1 - context.real_seconds).max(0.0);
        }
        let Some(status) = context.status else {
            return false;
        };
        if status.world_seconds > 0.0 {
            // The server keeps the clock and the weather; the sky shows them.
            self.sky.set_time(WorldTime::from_unix_seconds(
                status.world_seconds
                    + play
                        .photo
                        .as_ref()
                        .map_or(0.0, |photo| photo.hours * 3600.0),
            ));
            self.sky.set_weather(Some(status.weather));
        }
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
        let place = Geodetic::from_ecef(followed.transform.translation);
        self.drains.look(&context.snapshot.entities);
        // In a storm drain the camera follows along its middle.
        let mut seen_at = followed.transform;
        seen_at.translation = (self.drains).followed(seen_at.translation, context.elapsed_seconds);
        let hook = crate::machine_mesh::watched(followed, &context.snapshot.entities);
        if let Some(hook) = &hook {
            seen_at = hook.at;
            let down = hook.bare_from.and_then(|from| {
                let [top, end] = [from, seen_at.translation].map(Geodetic::from_ecef);
                let roof_m = self.built.as_ref()?.wall_between(top, end)?;
                Some(from + (seen_at.translation - from).normalize_or(DVec3::Y) * roof_m)
            });
            seen_at.translation = down.unwrap_or(seen_at.translation);
        }
        let terrain = self.terrain.as_ref();
        let drains = &self.drains;
        let is_below = status.activity.is_under_street();
        // To whoever is in a tunnel its roadway is the ground, and not the hill above.
        let ground_m = |latitude_rad: f64, longitude_rad: f64| {
            let near_m = place.height_m;
            if is_below {
                let at = Geodetic::new(latitude_rad, longitude_rad, near_m + 1.0);
                return Some(drains.floor_m(at).unwrap_or(near_m));
            }
            terrain.and_then(|terrain| terrain.ground_under_m(latitude_rad, longitude_rad, near_m))
        };
        // A train or a carousel turns whoever is on it.
        let turns = matches!(
            status.activity,
            PlayerActivity::OnTrain | PlayerActivity::OnCarousel
        );
        let carried = turns.then(|| {
            let ahead = followed.transform.rotation.rotate(-Vec3::Z).as_dvec3();
            let frame = LocalFrame::at(Geodetic::from_ecef(followed.transform.translation));
            let ahead = frame.direction_to_local(ahead);
            ahead.x.atan2(-ahead.z)
        });
        let shows_look = self.menu.as_ref().is_some_and(Menu::shows_look);
        play.controls.show_self(shows_look);
        play.controls.turn_with(carried);
        // Whoever is brought somewhere else, to a hospital or the start of a challenge, looks the
        // way they were set down, and not at the wall behind them.
        let at = followed.transform.translation;
        if play.brought.is_set_down(at, status.activity) {
            let ahead = followed.transform.rotation.rotate(-Vec3::Z).as_dvec3();
            let ahead = LocalFrame::at(place).direction_to_local(ahead);
            play.controls.face(ahead.x.atan2(-ahead.z));
        }
        if play.photo.is_none() && !is_choosing {
            let ahead = followed.transform.rotation.rotate(-Vec3::Z).as_dvec3();
            let ahead = LocalFrame::at(place).direction_to_local(ahead);
            let mut heading_rad = ahead.x.atan2(-ahead.z);
            // On a drop tower the mast is right behind them.
            if status.activity == PlayerActivity::OnTrain && self.landmarks.at_drop(at) {
                heading_rad += BESIDE_MAST_RAD;
            }
            let vehicle = crate::play::chase::Course {
                heading_rad,
                speed_m_s: f64::from(status.speed_m_s),
                nose_up_rad: ahead.y.clamp(-1.0, 1.0).asin(),
            };
            play.controls
                .chase(status.activity, vehicle, context.elapsed_seconds);
        }
        if context.settings.drive_help && status.activity == PlayerActivity::Driving {
            let ahead = followed.transform.rotation.rotate(-Vec3::Z).as_dvec3();
            let ahead = LocalFrame::at(place).direction_to_local(ahead);
            let now = Now {
                place,
                heading_rad: ahead.x.atan2(-ahead.z),
                speed_m_s: f64::from(status.speed_m_s),
            };
            let others: Vec<Geodetic> = context
                .snapshot
                .entities
                .iter()
                .filter(|entity| {
                    entity.id != followed.id
                        && matches!(entity.appearance, Appearance::Figure { .. })
                })
                .map(|entity| Geodetic::from_ecef(entity.transform.translation))
                .collect();
            let signals: Vec<Signal> = context
                .snapshot
                .entities
                .iter()
                .filter_map(|entity| {
                    let Appearance::Figure {
                        kind: StandIn::TrafficLight,
                        color,
                        ..
                    } = entity.appearance
                    else {
                        return None;
                    };
                    let place = Geodetic::from_ecef(entity.transform.translation);
                    let faces = entity.transform.rotation.rotate(-Vec3::Z).as_dvec3();
                    let faces = LocalFrame::at(place).direction_to_local(faces);
                    Some(Signal {
                        place,
                        faces_rad: faces.x.atan2(-faces.z),
                        lamp: shown_by(color).lamp?,
                    })
                })
                .collect();
            let area = GeoRect::around(place, LOOKS_M);
            let roads = self.built.iter().flat_map(|built| built.roads_around(area));
            let way = play.guide.as_ref().map_or(&[][..], |guide| &guide.line);
            let signs: Vec<Signal> = self
                .built
                .iter()
                .flat_map(|built| built.signs_before_junctions(place, LOOKS_M))
                .filter(|(sign, faces_rad, gives_way)| {
                    !gives_way || somebody_comes(*sign, *faces_rad, &others)
                })
                .map(|(place, faces_rad, _)| Signal {
                    place,
                    faces_rad,
                    lamp: Lamp::Red,
                })
                .collect();
            play.drive_help
                .look(&now, roads, way, &others, &signals, &signs);
        } else {
            play.drive_help.rest();
        }
        let built = self.built.as_ref();
        // Signs go by too quickly for the camera to come in before each of them.
        let signs: Vec<Geodetic> = built
            .filter(|_| status.speed_m_s.abs() < clear_view::SIGNS_UP_TO_M_S)
            .into_iter()
            .flat_map(|built| built.signs_before_junctions(place, clear_view::LOOKS_M))
            .map(|(foot, _, _)| foot)
            .collect();
        let things = &context.snapshot.entities;
        let wall_m = |from, to| built.and_then(|built| built.wall_between(from, to));
        let rock_m = |from, to| terrain.and_then(|terrain| terrain.rock_before_camera(from, to));
        let landmarks = &self.landmarks;
        let first_m = |from, to| {
            let thing = clear_view::met_m(things, &signs, followed.id, from, to);
            wall_m(from, to)
                .into_iter()
                .chain(thing)
                .chain(landmarks.met_m(from, to))
                .chain(rock_m(from, to))
                .chain(drains.wall_between(from, to))
                .min_by(f64::total_cmp)
        };
        let room = CameraRoom {
            ground_m: &ground_m,
            wall_m: &first_m,
            elapsed_s: context.elapsed_seconds,
            looks_past: status.throws.is_some()
                || status.planned.is_some()
                || !status.panel.is_empty(),
            low_m: low_m(&followed.appearance),
            towed_m: hook.as_ref().map_or_else(
                || crate::client::towed_m(things, followed.id),
                |hook| hook.back_m,
            ),
            leans: leans_out(followed).dot(heads_right(place, play.controls.rig().heading_rad)),
            is_beneath: place.height_m < self.sea_level_m
                && built.is_some_and(|built| {
                    built.has_dock_over(place.latitude_rad, place.longitude_rad)
                }),
        };
        let thrower = status.throws.map(|throws| Thrower {
            id: followed.id,
            place,
            leans_m: leans_out(followed),
            throws,
            is_helped: context.settings.aim_help,
        });
        let around = Around {
            // Decks and flat roofs are ground to what falls on them.
            ground_m: &|at| {
                let top_m = built.and_then(|built| {
                    built.flat_top_under(at.latitude_rad, at.longitude_rad, at.height_m)
                });
                let ground_m = ground_m(at.latitude_rad, at.longitude_rad)?;
                Some(top_m.map_or(ground_m, |top_m| top_m.max(ground_m)))
            },
            wall_m: &wall_m,
            wind_m_s,
            nature: context.session.nature,
        };
        play.aim.look(
            thrower.as_ref(),
            &context.snapshot.entities,
            &around,
            context.elapsed_seconds,
        );
        let feet = followed.transform.translation;
        play.plans.draw(context.ports, feet, status.planned);
        play.controls.keep_level(context.settings.steady.is_level());
        let (mut eye, mut heading_rad, mut pitch_rad) =
            play.controls.view(&seen_at, status.activity, &room);
        if status.looks_through && !self.scope.1 {
            play.controls.look_level();
        }
        self.scope.1 = status.looks_through;
        play.controls.set_turning(if status.looks_through {
            SCOPE_TURNS
        } else {
            1.0
        });
        if status.looks_through {
            let (up_m, ahead_m) = LOOKS_FROM_M;
            let ahead = ow_character::heading_vector(heading_rad) * ahead_m;
            eye = Geodetic::from_ecef(LocalFrame::at(place).to_world(ahead));
            eye.height_m = place.height_m + up_m;
        }
        if let Some(near) = status.close_up {
            if self.cross.1.is_none() {
                let away_m = play.controls.rig().distance_m;
                let (heading_rad, pitch_rad) = (near.heading_rad, near.pitch_rad);
                play.controls
                    .aim_at(f64::from(heading_rad), f64::from(pitch_rad), away_m);
            }
            eye = Geodetic::from_ecef(followed.transform.translation + near.to_eye_m.as_dvec3());
            (heading_rad, pitch_rad) = if near.aims {
                (
                    play.controls.rig().heading_rad,
                    play.controls.rig().pitch_rad,
                )
            } else {
                (f64::from(near.heading_rad), f64::from(near.pitch_rad))
            };
            context.leave_out(followed.id);
        }
        self.cross.1 = status.close_up.map(|near| near.aims);
        if status.shaking_m_s > 0.0 && !context.settings.steady.ignores_shaking() {
            // The view moves with the ground: up and down by about what
            // ground moving this fast travels, and a little from side
            // to side.
            let phase = status.tick as f64 / 60.0 * std::f64::consts::TAU * SHAKE_HZ;
            let travel_m = f64::from(status.shaking_m_s) / (std::f64::consts::TAU * SHAKE_HZ);
            eye.height_m += travel_m * phase.sin();
            heading_rad += travel_m * SHAKE_TURN_RAD_PER_M * (phase * 1.7).sin();
        }
        play.followed = Some(place);
        let near_m = near_beside_walls_m(eye, heading_rad, &wall_m);
        if near_m < FOLLOW_NEAR_M && is_at_head(place, eye) {
            context.leave_out(followed.id);
        }
        // A change is logged as it happens. The line says how far above the
        // ground the player is only when the finest ground there has come, and
        // what is built on it; a coarse tile can be hundreds of metres out. A
        // line that could not say is written again when the ground arrives.
        let (latitude_rad, longitude_rad) = (place.latitude_rad, place.longitude_rad);
        let drawn = terrain.is_some_and(|terrain| {
            terrain.is_settled()
                || (terrain.has_finest_at(latitude_rad, longitude_rad)
                    && self
                        .built
                        .as_ref()
                        .is_none_or(|built| built.has_finest_at(latitude_rad, longitude_rad)))
        });
        // Where a film goes is not where the player is.
        let is_present = !context.is_another_moment();
        let changed = is_present && play.activity != Some(status.activity);
        let above = (is_present && drawn && (changed || !play.height_logged))
            .then_some(place)
            .and_then(|place| ground_m(place.latitude_rad, place.longitude_rad))
            .map(|ground| {
                // A pier's deck, or a flat roof, is ground to whoever is on it.
                let top = self.built.as_ref().and_then(|built| {
                    built.flat_top_under(place.latitude_rad, place.longitude_rad, place.height_m)
                });
                place.height_m - top.map_or(ground, |top| top.max(ground))
            });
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
        // So is how far they have come, every so often, for whoever reads
        // the log of a run to see where it went.
        let here = followed.transform.translation;
        let since_s = play.told_at.map_or(0.0, |told| told.1) + context.elapsed_seconds;
        let went_m = play.told_at.map_or(0.0, |told| told.0.distance(here));
        if changed || (is_present && play.told_at.is_none()) {
            play.told_at = Some((here, 0.0));
        } else if is_present && went_m >= TOLD_EVERY_M && since_s >= TOLD_EVERY_S {
            play.told_at = Some((here, 0.0));
            context.ports.telemetry.log(
                Severity::Info,
                "earth_viewer",
                &format!(
                    "play: still {} at {:.5}, {:.5}, {went_m:.0} m further on",
                    status.activity.words(),
                    place.latitude_rad.to_degrees(),
                    place.longitude_rad.to_degrees(),
                ),
            );
        } else if let Some(told) = &mut play.told_at {
            told.1 = since_s;
        }
        // Money changing hands is logged, as is what the player has open.
        if play
            .money_cents
            .is_some_and(|before| before != status.money_cents)
        {
            context.ports.telemetry.log(
                Severity::Info,
                "earth_viewer",
                &format!(
                    "play: money is now {}",
                    ow_inventory::money_text(status.money_cents)
                ),
            );
        }
        play.money_cents = Some(status.money_cents);

        // The search: a name typed and entered, then the way to it, kept
        // up to date as the player moves.
        let driving = status.activity.in_vehicle();
        let mut replan = false;
        let own = context.session.welcome.as_ref();
        let own = own.map_or("", |welcome| welcome.name.as_str());
        let friends = friends::places(&context.session.group, context.snapshot, own);
        if let Some(name) = self.friends.take_way()
            && let Some((name, target, _)) = friends.iter().find(|friend| friend.0 == name)
        {
            play.notice = (String::new(), 0.0);
            play.guide = Some(Guide {
                name: name.clone(),
                target: *target,
                line: Vec::new(),
                length_m: 0.0,
                seconds: 0.0,
                driving,
            });
            replan = true;
        }
        // Friends walk about, and the way to them goes where they are.
        if let Some(guide) = &mut play.guide
            && let Some((_, target, _)) = friends.iter().find(|friend| friend.0 == guide.name)
        {
            guide.target = *target;
        }
        if let Some(query) = play.controls.take_search() {
            let mut pins = self.pins.signs();
            pins.extend(friends.iter().map(|(name, at, _)| ShopSign {
                name: name.clone(),
                at: *at,
            }));
            let labels = self.built.iter().flat_map(BuiltLayer::labels);
            let signs = self.built.iter().flat_map(BuiltLayer::signs);
            let found = find(&query, labels, signs.chain(&pins), place);
            play.notice = (String::new(), 0.0);
            match found {
                Some((name, target)) => {
                    play.guide = Some(Guide {
                        name,
                        target,
                        line: Vec::new(),
                        length_m: 0.0,
                        seconds: 0.0,
                        driving,
                    });
                    replan = true;
                }
                None => {
                    play.guide = None;
                    play.erase_guide(context.ports.render.as_mut());
                    if !query.trim().is_empty() {
                        play.notice = (
                            format!("Nothing called \"{}\" is near here", query.trim()),
                            NOTICE_S,
                        );
                    }
                }
            }
        }
        play.guide_age += 1;
        if let Some(guide) = &play.guide {
            if guide.is_reached(place, ARRIVED_WITHIN_M) {
                play.notice = (format!("You have arrived at {}", guide.name), NOTICE_S);
                context.ports.telemetry.log(
                    Severity::Info,
                    "earth_viewer",
                    &format!("play: arrived at {}", guide.name),
                );
                play.guide = None;
                play.erase_guide(context.ports.render.as_mut());
            } else if replan || play.guide_age >= GUIDE_REFRESH_FRAMES {
                let roads = self.built.iter().flat_map(BuiltLayer::roads);
                let fresh = plan(&guide.name, roads, place, guide.target, driving);
                if replan {
                    context.ports.telemetry.log(
                        Severity::Info,
                        "earth_viewer",
                        &format!("play: the way to {}", fresh.words()),
                    );
                }
                play.guide = Some(fresh);
                play.guide_age = 0;
                let under = |latitude_rad: f64, longitude_rad: f64, near_m: f64| {
                    terrain?.ground_under_m(latitude_rad, longitude_rad, near_m)
                };
                play.draw_guide(
                    context.ports.render.as_mut(),
                    place.height_m,
                    &under,
                    context.settings.easy_colors,
                );
            }
        }
        if play.controls.take_save() {
            context.request_save();
        }
        if context.session.notice_count != play.notices_seen {
            play.notices_seen = context.session.notice_count;
            play.notice = (context.session.notice.clone(), NOTICE_S);
        }
        if play.notice.1 > 0.0 {
            play.notice.1 -= context.real_seconds.max(0.0);
            if play.notice.1 <= 0.0 {
                play.notice.0.clear();
            }
        }

        // High in the air the near plane would otherwise cut the player away.
        self.camera.set_near_cap((!self.map_on).then_some(near_m));
        if self.map_on {
            // It stays over the player, from as high as the wheel or two
            // fingers ask for.
            let nearer: Vec<InputEvent> = context
                .input
                .iter()
                .filter(|event| {
                    matches!(event, InputEvent::Scroll { .. } | InputEvent::Pinch { .. })
                })
                .copied()
                .collect();
            self.camera.apply_input(&nearer);
            self.camera
                .advance(0.0, ground_m(place.latitude_rad, place.longitude_rad));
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
        let taking = Self::pressed(context.input, Key::P)
            && play.photo.is_none()
            && self.menu.is_none()
            && !(self.runs.has_keys()
                || self.maker.has_keys()
                || self.inspector.has_keys()
                || self.friends.has_keys()
                || self.studio.has_keys())
            && !play.controls.is_typing()
            && status.panel.is_empty()
            && !self.map_on;
        if taking {
            play.photo = Some(Photo::from_view(self.camera.pose()));
        } else if let Some(photo) = &mut play.photo {
            let asked = photo.frame(
                context.input,
                context.steering,
                context.elapsed_seconds,
                followed.transform.translation,
                &ground_m,
            );
            if photo.is_in_hand() {
                if !photo.is_of_self() {
                    let (heading_rad, pitch_rad) = (photo.pose.heading_rad, photo.pose.pitch_rad);
                    let away_m = play.controls.rig().distance_m;
                    play.controls.aim_at(heading_rad, pitch_rad, away_m);
                }
                let transform = &followed.transform;
                let eyes = play.controls.eyes(transform, status.activity, &room);
                let frame = LocalFrame::at(place);
                let ahead = frame.direction_to_local((transform.rotation * -Vec3::Z).as_dvec3());
                photo.hold(eyes, ahead.x.atan2(-ahead.z));
            }
            self.camera.set_pose(photo.pose);
            self.camera.set_lens(Some((photo.lens_rad, photo.lean_rad)));
            let here = || {
                let built = self.built.as_ref();
                told_here(built, &self.atlas, place, status.world_seconds)
            };
            match asked {
                Asked::Nothing => {}
                Asked::Picture => {
                    let hour = Hud::hour(status, place.longitude_rad.to_degrees()) + photo.hours;
                    let name = photo.name(hour);
                    let kept = self.studio.picture(context, here(), name.clone());
                    // What it is of may be asked for.
                    if photo.is_in_hand() && !photo.is_of_self() {
                        play.controls.takes_picture(photo.lens_rad);
                    }
                    play.sound.takes_picture();
                    let words = match kept {
                        // The phone keeps it; the other camera makes a file as well.
                        Ok(()) if photo.is_in_hand() => "The picture is in your phone".to_owned(),
                        Err(why) if photo.is_in_hand() => why,
                        _ => match context.ports.render.take_picture(&name) {
                            Ok(place) => format!("The picture goes to {place}"),
                            Err(error) => format!("No picture was taken: {error}"),
                        },
                    };
                    context.ports.telemetry.log(
                        Severity::Info,
                        "earth_viewer",
                        &format!("play: {words}"),
                    );
                    photo.say(words);
                }
                Asked::Leave => {
                    play.photo = None;
                    self.camera.set_lens(None);
                }
            }
        }
        match &play.photo {
            Some(photo) if photo.is_in_hand() => {
                let own = !photo.is_of_self() && status.activity == PlayerActivity::OnFoot;
                context.film_in_hand(own.then_some(followed.id));
            }
            Some(_) => {
                context.take_pictures();
            }
            None => {
                if let Some(pose) = self.builder.pose() {
                    self.camera.set_pose(pose);
                }
            }
        }
        if play.hud.map_is_due() {
            let cars = play.cars_on_map(context.snapshot, followed.id);
            // Whoever watches a run sees where that was.
            let (place, heading_rad) = self.runs.looked_at().unwrap_or((place, heading_rad));
            let area = play.hud.map_mut().reach(place);
            let roads = self.built.iter().flat_map(|built| built.roads_around(area));
            let way = play.guide.as_ref().map_or(&[][..], |guide| &guide.line);
            let mut signs = friends::map_signs(&friends);
            signs.extend(goals_on_map(context.snapshot));
            play.hud.map_mut().draw(
                place,
                heading_rad,
                roads,
                (&cars, &signs),
                way,
                |latitude, longitude| {
                    ground_m(latitude, longitude).is_some_and(|height| height < MAP_WATER_BELOW_M)
                },
            );
        }
        // The player hears from where they stand, turned as they look, and whoever builds from
        // where their camera is, as a film is heard.
        let film = self.studio.listened();
        if film.as_ref().map_or(play.hears_film, |film| film.begins)
            || film.is_some() != play.hears_film
        {
            play.sound.cut();
            play.heard_from = None;
        }
        play.hears_film = film.is_some();
        let builds_at = self.builder.eye().filter(|_| film.is_none());
        let world = (film.as_ref().and_then(|film| film.ear))
            .or(builds_at)
            .unwrap_or(followed.transform.translation);
        let place = if film.is_some() || builds_at.is_some() {
            Geodetic::from_ecef(world)
        } else {
            place
        };
        let elapsed_s = context.elapsed_seconds;
        let velocity = match play.heard_from {
            Some((before, velocity)) if elapsed_s > 1e-6 => {
                let went = (world - before) / elapsed_s;
                if went.length() < EAR_MOST_M_S {
                    velocity + (went - velocity) * (1.0 - (-elapsed_s / EAR_STEADIES_S).exp())
                } else {
                    DVec3::ZERO
                }
            }
            Some((_, velocity)) => velocity,
            None => DVec3::ZERO,
        };
        play.heard_from = Some((world, velocity));
        let ear = Transform {
            translation: world,
            rotation: self.camera.camera_desc(None, 0.0).transform.rotation,
            ..Transform::default()
        };
        context.ports.audio.set_listener(ear, velocity.as_vec3());
        let is_under = place.height_m < f64::from(status.sea_level_m);
        let filmed_status = film.as_ref().map(|_| PlayerStatus {
            activity: if is_under {
                PlayerActivity::Diving
            } else {
                PlayerActivity::OnFoot
            },
            ..status.clone()
        });
        let status = filmed_status.as_ref().unwrap_or(status);
        let as_doing = film.as_ref().and_then(|film| film.as_doing);
        let around = play.surroundings.at(
            place,
            as_doing.unwrap_or(status.activity),
            self.built.as_ref(),
            &self.config.landmarks,
            &ground_m,
        );
        let cave = self.drains.cave_near(place).or_else(|| {
            let terrain = self.terrain.as_ref();
            terrain.and_then(|terrain| terrain.cave_near(place))
        });
        around.go_by_a_cave(cave);
        around.rip = self.rips.heard(ear.translation);
        around.placed = (self.landmarks).library_models_near(ear.translation, MACHINES_HEARD_M);
        around.placed.extend_from_slice(self.holidays.heard());
        around.grills.clone_from(&self.hot_grills);
        if let Some(built) = &self.built {
            around.harbor = self.docks.heard(ear.translation, HARBOR_HEARD_M, built);
        }
        around.creek = self.terrain.as_ref().and_then(|terrain| {
            terrain.creek_near(place.latitude_rad, place.longitude_rad, self.wet)
        });
        let spouts = self.waterspouts.feet().iter().copied();
        around.waterspouts = spouts
            .filter(|at| at.distance(ear.translation) < SPOUT_HEARD_M)
            .collect();
        let whirls = self.whirls.places().iter().map(|at| at.to_ecef());
        around.whirls = whirls
            .filter(|at| at.distance(ear.translation) < WHIRL_HEARD_M)
            .collect();
        around.fountains = match &self.terrain {
            Some(terrain) => terrain
                .fountains_near(place.to_ecef(), FOUNTAIN_HEARD_M)
                .into_iter()
                .map(|(at, _)| at)
                .filter(|at| runs_at(&context.session.supply, *at))
                .collect(),
            _ => Vec::new(),
        };
        let seconds = context.play_seconds().unwrap_or(self.viewed_seconds);
        around.run_up = self.swash.run_up(ear.translation, seconds);
        let around = &*around;
        let turning = self.config.wheels.iter().zip(&status.wheels);
        let rides: Vec<Ride> = turning
            .map(|(wheel, state)| {
                let hub = wheel.place(Vec3::Y * wheel.shape.hub_m, Quat::IDENTITY);
                Ride::Wheel(hub.translation, state.rate_rad_s)
            })
            .chain(self.landmarks.trains().map(Ride::Train))
            .collect();
        let crabs_off = self.crawlers.take_fled();
        let mut small_calls = self.small.take_calls();
        small_calls.extend(self.swimmers.take_calls());
        play.sound.turn_dial(play.controls.take_dial());
        let has_mods = !context.session.mods.mods.is_empty() && film.is_none();
        let scene = SoundScene {
            snapshot: context.snapshot,
            status,
            own: followed.id,
            ear,
            seconds,
            elapsed_s,
            noises: (film.as_ref()).map_or(context.noises, |film| &film.noises),
            around,
            rides: &rides,
            fixed: &self.config.fixed_sounds,
            fireworks_from: self.config.fireworks_from,
            airliners: self.airliners.heard(),
            show_planes: self.air_show.heard(),
            flocks_up: self.pigeons.rose(),
            crabs_off: &crabs_off,
            small_calls: &small_calls,
            sun_rad: self.by_light_rad,
            hour: Hud::hour(status, place.longitude_rad.to_degrees()),
            film: film.as_ref().map(|film| film.film),
            from_mods: has_mods.then_some(FromMods {
                mods: &context.session.mods,
                played: context.mod_sounds,
                quiet: self.landmarks.ruined(),
            }),
        };
        let telemetry = &mut context.ports.telemetry;
        let span = telemetry.begin_span("view.sound");
        let audio = context.ports.audio.as_mut();
        if film.as_ref().is_some_and(|film| film.is_made) {
            let fixed = &self.config.fixed_sounds;
            let ear_m_s = velocity.as_vec3();
            self.studio.record(&scene, ear_m_s, fixed);
            // One frame of it takes as long as it takes, so nobody listens meanwhile.
            play.sound.rest(audio, &scene);
        } else {
            play.sound.update(audio, &scene);
        }
        telemetry.end_span(span);
        true
    }

    /// Puts the camera behind whoever is in the run that is watched, if one is.
    fn watch_run(&mut self, elapsed_s: f64) {
        let Some((place, _)) = self.runs.looked_at() else {
            return;
        };
        let (terrain, built) = (self.terrain.as_ref(), self.built.as_ref());
        let ground_m = |latitude_rad: f64, longitude_rad: f64| {
            terrain?.ground_under_m(latitude_rad, longitude_rad, place.height_m)
        };
        let room = CameraRoom {
            ground_m: &ground_m,
            wall_m: &|from, to| built?.wall_between(from, to),
            elapsed_s,
            looks_past: false,
            low_m: 0.0,
            towed_m: 0.0,
            leans: 0.0,
            is_beneath: false,
        };
        if let Some((position, heading_rad, pitch_rad)) = self.runs.view(&room) {
            self.camera.set_pose(CameraPose {
                position,
                heading_rad,
                pitch_rad,
            });
        }
    }

    /// Takes the keys that are for the player's pictures and films. `busy` is whether the keys
    /// are for something else.
    fn step_studio(&mut self, context: &mut ClientContext<'_>, busy: bool) {
        let settled = self.is_settled();
        let at = (self.play.as_ref()).and_then(|play| play.followed);
        let world_s = context.status.map_or(0.0, |status| status.world_seconds);
        let here = || {
            at.map_or_else(String::new, |at| {
                told_here(self.built.as_ref(), &self.atlas, at, world_s)
            })
        };
        if let Some(words) = self.studio.step(context, busy, settled, &here) {
            self.tell(words);
        }
        if let Some(play) = &self.play {
            (self.studio).open_tape(context.ports.audio.as_mut(), &play.sound);
        }
        if let Some(Ask::Camera(front)) = self.studio.take_ask()
            && let Some(play) = &mut self.play
        {
            play.photo = Some(Photo::in_hand(self.camera.pose(), front));
        }
        if self.studio.is_up() && self.map_on {
            self.set_map(false);
        }
    }

    /// How far off the player is whom the camera follows from behind on foot, in metres, if it does.
    fn follows_m(&self, status: Option<&PlayerStatus>) -> Option<f32> {
        let (play, status) = (self.play.as_ref()?, status?);
        let follows = play.controls.rig().kind == ow_character::CameraKind::ThirdPerson
            && play.photo.is_none()
            && status.close_up.is_none()
            && !(status.looks_through || self.map_on || self.studio.is_up());
        if !follows {
            return None;
        }
        sight_m(play.followed?, self.camera.pose().position, status.activity)
    }

    /// What is sharp in the picture the player is about to take, if not all of it is.
    fn photo_focus(&self, context: &ClientContext<'_>) -> Option<Focus> {
        let photo = self.play.as_ref()?.photo.as_ref()?;
        // What is looked at is not looked for when everything is sharp.
        photo.blur.focus(FAR_FOCUS_M)?;
        let view = self.camera.view(context.viewport);
        let ahead = view.forward.try_normalize()?;
        let eye = view.position;
        let thing_m = middle_m(eye, ahead, &context.snapshot.entities);
        let place = self.place_looked_at(context.viewport);
        let place_m = place.map(|place| place.to_ecef().distance(eye));
        let at_m = thing_m.into_iter().chain(place_m).min_by(f64::total_cmp);
        photo.blur.focus(at_m.unwrap_or(FAR_FOCUS_M))
    }

    /// Puts the camera where that of a shot is, if one is seen.
    fn watch_moment(&mut self, context: &ClientContext<'_>) {
        let Some(place) = self.studio.looked_at() else {
            return;
        };
        let (terrain, built) = (self.terrain.as_ref(), self.built.as_ref());
        let ground_m = |latitude_rad: f64, longitude_rad: f64| {
            terrain?.ground_under_m(latitude_rad, longitude_rad, place.height_m)
        };
        let room = CameraRoom {
            ground_m: &ground_m,
            wall_m: &|from, to| built?.wall_between(from, to),
            elapsed_s: context.elapsed_seconds,
            looks_past: false,
            low_m: 0.0,
            towed_m: 0.0,
            leans: 0.0,
            is_beneath: false,
        };
        if let Some(sight) = self.studio.sight(&room) {
            self.camera.set_pose(CameraPose {
                position: sight.at,
                heading_rad: sight.heading_rad,
                pitch_rad: sight.pitch_rad,
            });
        }
    }

    /// Keeps the season that plants and ground are drawn in.
    fn step_season(&mut self, context: &mut ClientContext<'_>) {
        // The server knows the rain there has been; without one it is
        // worked out for the date.
        let told = context
            .status
            .filter(|status| self.play.is_some() && status.world_seconds > 0.0);
        self.flora
            .set_season(self.sky.time(), told.map(|status| status.growth));
        let density = told.map_or(1.0, |status| f64::from(status.plants));
        self.flora
            .set_density(context.ports.render.as_mut(), density);
        if let Some(built) = &mut self.built {
            built.show_day(context.ports.render.as_mut(), self.flora.day_of_year());
        }
        if let (Some(terrain), Some(growth)) = (&mut self.terrain, self.flora.growth()) {
            terrain.set_growth(growth);
            // Creeks run on what the soil gives back, and rise while it rains.
            let rain = told.map_or(0.0, |status| status.weather.wetness);
            self.wet = growth.topsoil.max(rain * RAIN_IN_CREEKS);
            terrain.set_wet(context.ports.render.as_mut(), self.wet);
        }
    }

    /// Draws the wild plants near the camera as the season has them.
    fn grow_plants(&mut self, context: &mut ClientContext<'_>) {
        // A map shows the land, not what grows on it, and without a built
        // layer there is no telling where the streets are.
        let Some(terrain) = self.terrain.as_ref().filter(|_| self.config.built) else {
            return;
        };
        let land = DrawnLand {
            terrain,
            built: self.built.as_ref(),
        };
        self.flora.show_damage(context.damage);
        let session = context.session;
        self.flora.show_grove((&session.grove, session.grove_count));
        let eye = self.camera.eye();
        // Each does so much and no more at a time: where frames are slow, several times.
        for turn in 0..self.pace {
            if turn == 0 || !self.flora.is_settled_on(&land) {
                self.flora
                    .update(context.ports, &mut self.inbox, eye, &land);
            }
        }
        if let (Some(built), Some(growth)) = (&self.built, self.flora.growth()) {
            // Once all has grown they take turns to look whether there is anything new: that is
            // most of what they do.
            let turns = self.flora_told.then_some(self.frames % GROUND_LAYERS);
            let looks = |turn, layer| turn == 0 && turns.is_none_or(|whose| whose == layer);
            let render = context.ports.render.as_mut();
            self.cranes.update(render, eye, context.snapshot, built);
            for turn in 0..self.pace {
                if looks(turn, 0) || !self.docks.is_settled() {
                    let render = context.ports.render.as_mut();
                    self.docks.update(render, eye, self.sea_level_m, built);
                }
                if looks(turn, 1) || !self.burials.is_settled() {
                    let render = context.ports.render.as_mut();
                    self.burials.update(render, eye, terrain, built);
                }
                if looks(turn, 2) || !self.drives.is_settled() {
                    self.drives
                        .update(context.ports, &mut self.inbox, eye, terrain, built);
                }
                if looks(turn, 3) || !self.skirting.is_settled() {
                    let render = context.ports.render.as_mut();
                    self.skirting.update(render, eye, terrain, built);
                }
                if looks(turn, 5) || !self.litter.is_settled() {
                    let render = context.ports.render.as_mut();
                    let day = self.flora.day_of_year();
                    self.litter.update(render, (eye, day), terrain, built);
                }
                if looks(turn, 4) || !self.lawn.is_settled() {
                    let layers = (terrain, built, &self.drives);
                    self.lawn.update(context.ports, eye, growth, layers);
                }
            }
        }
        let stats = self.flora.stats();
        let telemetry = &mut context.ports.telemetry;
        telemetry.gauge("flora.plants", stats.plants as f64);
        telemetry.gauge("flora.triangles", stats.triangles as f64);
        telemetry.gauge("litter.trees", self.litter.count() as f64);
        telemetry.gauge("lawn.triangles", self.lawn.triangles() as f64);
        telemetry.gauge("flora.megabytes", stats.bytes as f64 / 1_048_576.0);
        if !self.flora_told && self.settled_at.is_some() && self.are_plants_settled() {
            self.flora_told = true;
            telemetry.log(
                Severity::Info,
                "earth_viewer",
                &format!(
                    "wild plants grown after {} frames: {} plants in {} cells, {} triangles, {:.1} MB",
                    self.frames,
                    stats.plants,
                    stats.cells,
                    stats.triangles,
                    stats.bytes as f64 / 1_048_576.0,
                ),
            );
        }
    }

    /// Shows the insects and lizards round the eye.
    fn show_small_life(&mut self, context: &mut ClientContext<'_>, eye: DVec3, sun_rad: f64) {
        let Some(weather) = self.sky.weather() else {
            return;
        };
        let day = Outdoors {
            air_c: weather.temperature_c,
            wind_m_s: hypot(weather.wind_east_m_s, weather.wind_north_m_s),
            rain_mm_h: weather.rain_mm_h,
            sun_rad,
            day_of_year: self.flora.day_of_year(),
        };
        let seconds = context.play_seconds().unwrap_or(self.viewed_seconds);
        if self.small.wants_a_look(eye, seconds) {
            let within_m = small::SEEN_WITHIN_M;
            let built = self.built.as_mut();
            let (trees, lamps) = built.map_or_else(Default::default, |built| {
                let lamps = built.lamps_near(eye, within_m, small::LAMPS);
                (built.trees_near(eye, within_m), lamps)
            });
            let haunts = Haunts {
                plants: self.flora.homes_near(eye, within_m),
                trees,
                day_of_year: day.day_of_year,
                lamps,
            };
            let terrain = self.terrain.as_ref();
            let ground_m =
                |latitude, longitude| terrain.and_then(|t| t.ground_height_m(latitude, longitude));
            self.small.look(eye, seconds, haunts, &ground_m);
        }
        let entities = context.snapshot.entities.iter();
        let near: Vec<DVec3> = entities
            .filter(|entity| matches!(entity.appearance, Appearance::Figure { .. }))
            .map(|entity| entity.transform.translation)
            .filter(|at| at.distance(eye) < small::SEEN_WITHIN_M * 1.2)
            .collect();
        self.small.update(context.ports, &day, seconds, &near);
        let telemetry = &mut context.ports.telemetry;
        telemetry.gauge("wildlife.small", self.small.count() as f64);
        if self.pigeons.wants_a_look(eye, seconds) {
            let built = self.built.as_ref();
            let spots = built.map_or_else(Vec::new, |built| {
                built.picnickers_near(eye, pigeons::SEEN_WITHIN_M)
            });
            let terrain = self.terrain.as_ref();
            // On the pavement, or on the deck of a pier.
            let ground_m = |at: Geodetic| {
                let (latitude, longitude) = (at.latitude_rad, at.longitude_rad);
                let ground_m = terrain?.ground_height_m(latitude, longitude)?;
                let laid_m = built.map_or(0.0, |built| built.laid_at_m(at.to_ecef()));
                let deck_m = built
                    .and_then(|built| built.flat_top_under(latitude, longitude, at.height_m + 0.3));
                Some((ground_m + laid_m).max(deck_m.unwrap_or(f64::MIN)))
            };
            self.pigeons.look(eye, seconds, spots, &ground_m);
        }
        let figures = context.snapshot.entities.iter().filter_map(|entity| {
            let within_m = pigeons::SEEN_WITHIN_M.max(waders::SEEN_WITHIN_M);
            let is_near = entity.transform.translation.distance(eye) < within_m;
            let is_figure = matches!(entity.appearance, Appearance::Figure { .. });
            (is_figure && is_near).then_some((entity.id, entity.transform.translation))
        });
        let figures: Vec<(NetId, DVec3)> = figures.collect();
        if self.squirrels.wants_a_look(eye, seconds) {
            let built = self.built.as_ref();
            let within_m = squirrels::SEEN_WITHIN_M;
            let trees =
                built.map_or_else(Vec::new, |built| built.crowned_trees_near(eye, within_m));
            let terrain = self.terrain.as_ref();
            let ground_m = |at: Geodetic| {
                let ground_m = terrain?.ground_height_m(at.latitude_rad, at.longitude_rad)?;
                Some(ground_m + built.map_or(0.0, |built| built.laid_at_m(at.to_ecef())))
            };
            self.squirrels.look(eye, seconds, trees, &ground_m);
        }
        self.squirrels
            .update(context.ports, &day, seconds, &figures);
        if let Some(terrain) = &self.terrain {
            let ground_m = |latitude, longitude| terrain.ground_height_m(latitude, longitude);
            let now = (&day, seconds, self.sea_level_m, self.swash.waves());
            self.waders
                .update(context.ports, eye, now, &figures, &ground_m);
        }
        self.look_for_perchers(eye, seconds);
        self.perchers.update(context.ports, &day, seconds, &figures);
        self.pigeons.update(context.ports, &day, seconds, figures);
        let place = Geodetic::from_ecef(eye);
        let local_hours =
            self.sky.time().unix_seconds / 3_600.0 + place.longitude_rad.to_degrees() / 15.0;
        let is_evening = local_hours.rem_euclid(24.0) > 12.0;
        let terrain = self.terrain.as_ref();
        let ground_m =
            terrain.and_then(|t| t.ground_height_m(place.latitude_rad, place.longitude_rad));
        let over = (
            ground_m.unwrap_or(self.sea_level_m).max(self.sea_level_m),
            self.inland_rad,
        );
        self.flyway
            .update(context.ports, eye, seconds, (&day, is_evening), over);
        let telemetry = &mut context.ports.telemetry;
        telemetry.gauge("wildlife.flying_home", self.flyway.count() as f64);
        telemetry.gauge("wildlife.pigeons", self.pigeons.count() as f64);
        telemetry.gauge("wildlife.perchers", self.perchers.count() as f64);
        telemetry.gauge("wildlife.squirrels", self.squirrels.count() as f64);
        telemetry.gauge("wildlife.sanderlings", self.waders.count() as f64);
        self.show_kerb_bins(context, eye);
        self.show_holidays(context, eye, sun_rad);
    }

    /// Finds the posts by the water round the eye that a bird may rest on, if it is time to.
    fn look_for_perchers(&mut self, eye: DVec3, seconds: f64) {
        if !self.perchers.wants_a_look(eye, seconds) {
            return;
        }
        let mut posts = Posts::default();
        if let (Some(built), Some(terrain)) = (&self.built, &self.terrain) {
            let within_m = perchers::SEEN_WITHIN_M;
            let level_m = self.sea_level_m;
            let ground_m = |latitude, longitude| terrain.ground_height_m(latitude, longitude);
            posts.piles = built.pile_tops_near(eye, within_m, level_m);
            if way_to_sea(Geodetic::from_ecef(eye), level_m, &ground_m).is_some() {
                posts.lights = built.light_tops_near(eye, within_m);
            }
        }
        self.perchers.look(eye, seconds, &posts);
    }

    /// Shows what the houses and trees round the eye are dressed up with near a holiday.
    fn show_holidays(&mut self, context: &mut ClientContext<'_>, eye: DVec3, sun_rad: f64) {
        let (Some(built), Some(terrain)) = (&self.built, &self.terrain) else {
            return;
        };
        let status = context.status;
        let holiday = status.and_then(|status| Holiday::of_number(status.holiday));
        let tiles = built.tiles_shown();
        if self.holidays.wants_a_look(eye, holiday, tiles) {
            let near = if holiday.is_some() {
                (
                    built.facades_near(eye, holidays::HOUSES_WITHIN_M),
                    built.crowned_trees_near(eye, holidays::TREES_WITHIN_M),
                )
            } else {
                Default::default()
            };
            let share = status.map_or(0.0, |status| f64::from(status.dressed_share));
            let ground_m =
                |at: Geodetic| terrain.ground_height_m(at.latitude_rad, at.longitude_rad);
            self.holidays
                .look(eye, (holiday, share), tiles, near, &ground_m);
        }
        let power_on = context
            .session
            .supply
            .has_power_at(Geodetic::from_ecef(eye));
        self.holidays.update(context.ports, sun_rad, power_on);
        let telemetry = &mut context.ports.telemetry;
        telemetry.gauge("street.dressed", self.holidays.count() as f64);
    }

    /// Shows the bins at the kerb round the eye where they are to be emptied today.
    fn show_kerb_bins(&mut self, context: &mut ClientContext<'_>, eye: DVec3) {
        let Some(built) = &self.built else {
            return;
        };
        let rounds = context.status.map_or(0, |status| status.bins_out);
        let tiles = built.tiles_with_bins();
        if self.kerb_bins.wants_a_look(eye, rounds, tiles) {
            let are_out = |tile| rounds & (1 << round_of_tile(tile)) != 0;
            let near = built.kerb_bins_near(eye, kerb_bins::SEEN_WITHIN_M, are_out);
            self.kerb_bins.look(eye, rounds, tiles, near);
        }
        let (mut comers, mut gripped) = (Vec::new(), Vec::new());
        for entity in &context.snapshot.entities {
            let at = entity.transform;
            let Appearance::Figure { kind, size, .. } = &entity.appearance else {
                continue;
            };
            if at.translation.distance(eye) > kerb_bins::SEEN_WITHIN_M {
                continue;
            }
            match kind {
                StandIn::GarbageTruckReaching | StandIn::GarbageTruckTipping => {
                    let (right_m, ahead_m) = reached_m(*size);
                    let away = Vec3::new(right_m as f32, 0.0, -ahead_m as f32);
                    gripped.push(at.translation + (at.rotation * away).as_dvec3());
                }
                _ => comers.push(Comer {
                    at,
                    half_m: (size.x * 0.5, size.z * 0.5),
                }),
            }
        }
        self.kerb_bins.update(context.ports, &comers, &gripped);
        let telemetry = &mut context.ports.telemetry;
        telemetry.gauge("street.bins", self.kerb_bins.count() as f64);
        telemetry.gauge("street.bins_down", self.kerb_bins.fallen() as f64);
    }

    /// Draws the sun, the moon and the stars as they are now.
    fn draw_heavens(&mut self, context: &mut ClientContext<'_>, light: &ow_sky::SkyLight) {
        let view = self.camera.view(context.viewport);
        let looks = Looks {
            eye: view.position,
            far_m: self.camera.far_m(),
            pixel_rad: view.fov_y_rad / view.viewport_height_px,
            cloud: self.sky.cloud_over(view.position),
            town: self.lamps.lights_the_sky(context.elapsed_seconds),
            seconds: context.play_seconds().unwrap_or(self.viewed_seconds),
            is_under_sea: self.under_sea_m.is_some(),
        };
        self.heavens
            .update(context.ports, self.sky.time(), light, looks);
    }

    /// Shows the lightning there is and lights up the sky with it.
    fn strike(&mut self, context: &mut ClientContext<'_>) {
        let eye = self.camera.eye();
        let seconds = context.play_seconds().unwrap_or(self.viewed_seconds);
        let weather = self.sky.weather().filter(|_| self.under_sea_m.is_none());
        let is_calm = context.settings.calm_lights;
        self.bolts
            .update(context.ports, eye, weather, seconds, is_calm);
        self.sky.set_flash(self.bolts.flash());
        if let Some(away_m) = self.bolts.struck_m() {
            let line = format!("lightning {:.1} km away", away_m / 1_000.0);
            context
                .ports
                .telemetry
                .log(Severity::Info, "earth_viewer", &line);
        }
        let coast_m = self.low_deck.coast_m(eye);
        let height_m = Geodetic::from_ecef(eye).height_m;
        let low = self
            .sky
            .weather()
            .map_or(0.0, |weather| weather.low_cloud.over(coast_m, height_m));
        self.sky.set_low_cloud_over(low);
        let telemetry = &mut context.ports.telemetry;
        telemetry.gauge("sky.lightning", self.bolts.count() as f64);
        telemetry.gauge("sky.low_cloud", f64::from(self.low_deck.is_drawn()));
    }

    /// How high an eye is over the ground, in metres, where that is known.
    fn over_ground_m(&self, eye: DVec3) -> Option<f64> {
        let place = Geodetic::from_ecef(eye);
        let ground_m = self
            .terrain
            .as_ref()?
            .ground_height_m(place.latitude_rad, place.longitude_rad)?;
        Some(place.height_m - ground_m)
    }

    /// Has the air waver where the sun has heated the ground.
    fn waver(&mut self, context: &mut ClientContext<'_>) {
        let eye = self.camera.eye();
        let seconds = context.play_seconds().unwrap_or(self.viewed_seconds);
        let coast_m = self.low_deck.coast_m(eye);
        let shimmer = self
            .sky
            .weather()
            .filter(|_| self.under_sea_m.is_none())
            .zip(self.over_ground_m(eye))
            .and_then(|(weather, over_m)| {
                let up = eye.normalize_or(DVec3::Y);
                shimmer(weather, (over_m, coast_m), self.sun_rad, up, seconds)
            });
        // Those of the frame before, which is as near as the eye can tell.
        let plumes = if self.under_sea_m.is_none() {
            self.plumes
        } else {
            [Plume::NONE; MAX_PLUMES]
        };
        let up = eye.normalize_or(DVec3::Y);
        self.sky
            .set_shimmer(over_fires(shimmer, plumes, up, seconds));
        let wavers = shimmer.map_or(0.0, |shimmer| f64::from(shimmer.wavers));
        let words = "sky: the air wavers over hot ground";
        self.begins_to_show(context, 0, wavers > 0.0, words);
        context.ports.telemetry.gauge("sky.shimmer", wavers);
    }

    /// Shows the waterspouts over the sea before a horizon of the colour `haze`, linear.
    fn show_waterspouts(&mut self, context: &mut ClientContext<'_>, eye: DVec3, haze: [f32; 3]) {
        let hidden = self.under_sea_m.is_some() || self.in_tunnel(eye);
        let spouts = match context.status.filter(|_| !hidden) {
            Some(status) => status.spouts.as_slice(),
            None => &[],
        };
        let seconds = context.play_seconds().unwrap_or(self.viewed_seconds);
        let sees_m = self
            .sky
            .weather()
            .map_or(CLEAR_SEES_M, |now| now.visibility_m);
        let (sea_m, terrain) = (self.sea_level_m, &self.terrain);
        let foot_m = |latitude_rad: f64, longitude_rad: f64| {
            let ground_m = terrain
                .as_ref()
                .and_then(|terrain| terrain.ground_height_m(latitude_rad, longitude_rad));
            ground_m.map_or(sea_m, |ground_m| ground_m.max(sea_m))
        };
        self.waterspouts
            .update(context.ports, spouts, seconds, eye, (haze, sees_m), &foot_m);
        let count = self.waterspouts.feet().len();
        let words = "sky: a waterspout is in sight";
        self.begins_to_show(context, 4, count > 0, words);
        let telemetry = &mut context.ports.telemetry;
        telemetry.gauge("sky.waterspouts", count as f64);
    }

    /// Shows the sand and the dust that the wind drives over the ground, `lit` as light as it
    /// is as a share of by day.
    fn blow(&mut self, context: &mut ClientContext<'_>, eye: DVec3, lit: f32) {
        let hidden = self.under_sea_m.is_some()
            || self.in_tunnel(eye)
            || self
                .play
                .as_ref()
                .is_some_and(|play| play.surroundings.is_indoors());
        let weather = self.sky.weather().filter(|_| !hidden);
        let coast_m = self.low_deck.coast_m(eye);
        let over_m = self.over_ground_m(eye).unwrap_or(f64::MAX);
        let (sea_m, terrain, built) = (self.sea_level_m, &self.terrain, &self.built);
        // Green grass and wet soil hold the dust.
        let growth = self.flora.growth().unwrap_or_default();
        let is_bare = growth.grass < DUST_UNDER_GREEN && growth.topsoil < DUST_UNDER_WATER;
        let ground = |at: Geodetic| {
            let height_m = terrain
                .as_ref()?
                .ground_height_m(at.latitude_rad, at.longitude_rad)?;
            let above_m = height_m - sea_m;
            if above_m < DRY_SAND_FROM_M {
                return None;
            }
            let at = Geodetic::new(at.latitude_rad, at.longitude_rad, height_m).to_ecef();
            if let Some(built) = built.as_ref().filter(|built| built.is_paved(at)) {
                return Some((height_m + built.laid_at_m(at), Ground::Paved));
            }
            if coast_m < BEACH_WITHIN_M && above_m < BEACH_UP_TO_M {
                Some((height_m, Ground::Sand))
            } else {
                is_bare.then_some((height_m, Ground::Earth))
            }
        };
        let elapsed_s = context.elapsed_seconds;
        self.blown.update(
            context.ports,
            (eye, over_m),
            elapsed_s,
            weather,
            lit,
            &ground,
        );
        let now = weather.map(|weather| whirls::Now {
            seconds: context.play_seconds().unwrap_or(self.viewed_seconds),
            wavers: weather.wavers(self.sun_rad),
            wind_m_s: (weather.wind_east_m_s, weather.wind_north_m_s),
            lit,
        });
        self.whirls
            .update(context.ports, (eye, over_m), now, &ground);
        let words = self
            .whirls
            .places()
            .first()
            .map_or_else(String::new, |place| {
                format!(
                    "sky: a dust devil is in sight at {:.6}, {:.6}",
                    place.latitude_rad.to_degrees(),
                    place.longitude_rad.to_degrees()
                )
            });
        self.begins_to_show(context, 3, !words.is_empty(), &words);
        let whirls = self.whirls.places().len() as f64;
        context.ports.telemetry.gauge("sky.dust_devils", whirls);
        let count = self.blown.count() as f64;
        let words = "sky: the wind drives sand or dust along the ground";
        self.begins_to_show(context, 1, count > 0.0, words);
        let words = "sky: rain or fog far off is in sight";
        self.begins_to_show(context, 2, self.curtains.count() > 0, words);
        context.ports.telemetry.gauge("sky.blown", count);
    }

    /// Notes in the log that one of the effects of the weather has come into sight.
    fn begins_to_show(
        &mut self,
        context: &mut ClientContext<'_>,
        which: usize,
        shows: bool,
        words: &str,
    ) {
        let Some(shown) = self.effects_shown.get_mut(which) else {
            return;
        };
        if shows && !*shown {
            context
                .ports
                .telemetry
                .log(Severity::Info, "earth_viewer", words);
        }
        *shown = shows;
    }

    /// Shows the airliners that pass over.
    fn show_airliners(&mut self, context: &mut ClientContext<'_>, light: &ow_sky::SkyLight) {
        let eye = self.camera.eye();
        let seconds = context.play_seconds().unwrap_or(self.viewed_seconds);
        let longitude_deg = Geodetic::from_ecef(eye).longitude_rad.to_degrees();
        let world_hours = self.sky.time().unix_seconds / 3_600.0 + longitude_deg / 15.0;
        let sun_rad = light.sun_elevation_rad;
        // High up the sun is still seen after it has set below.
        let day = ((sun_rad + TRAILS_DARK_RAD) / TRAILS_DARK_RAD).clamp(TRAILS_BY_NIGHT, 1.0);
        let trails = light
            .sun_color
            .map(|part| (0.35 + 0.65 * part) * day as f32);
        // Without any ground there is no city for them to fly to.
        let has_ground = self
            .terrain
            .as_ref()
            .is_some_and(|terrain| terrain.stats().shown > 0);
        let routes: &[AirRoute] = if has_ground && self.under_sea_m.is_none() {
            &self.config.air_routes
        } else {
            &[]
        };
        let weather = self.sky.weather();
        let gusts_m_s = weather.map_or(SEA_BREEZE_GUSTS_M_S, |weather| weather.gust_m_s);
        self.airliners.update(
            context.ports,
            routes,
            eye,
            (seconds, world_hours.rem_euclid(24.0), gusts_m_s),
            (sun_rad, trails),
        );
        context
            .ports
            .telemetry
            .gauge("sky.airliners", self.airliners.count() as f64);
        let wind = weather.map_or((0.0, 0.0), |weather| {
            (weather.wind_east_m_s, weather.wind_north_m_s)
        });
        let is_on = context.status.is_some_and(|status| status.has_air_show);
        let site = self
            .config
            .air_show_at
            .filter(|_| is_on && self.under_sea_m.is_none());
        self.air_show
            .update(context.ports, site, eye, seconds, (trails, wind));
        self.surprises.update(
            context.ports,
            context.snapshot,
            eye,
            (seconds, wind),
            trails,
        );
        let telemetry = &mut context.ports.telemetry;
        telemetry.gauge("sky.air_show", self.air_show.count() as f64);
        telemetry.gauge("wildlife.bees", self.surprises.bees() as f64);
    }

    /// Shows the boats that are out at sea.
    fn show_voyages(&mut self, context: &mut ClientContext<'_>, sea: &SeaDesc) {
        let eye = self.camera.eye();
        let seconds = context.play_seconds().unwrap_or(self.viewed_seconds);
        let longitude_deg = Geodetic::from_ecef(eye).longitude_rad.to_degrees();
        let world_hours = self.sky.time().unix_seconds / 3_600.0 + longitude_deg / 15.0;
        // None while there is no world to sail in.
        let terrain = self.terrain.as_ref();
        let has_ground = terrain.is_some_and(|terrain| terrain.stats().shown > 0);
        let routes: &[SeaRoute] = if has_ground {
            &self.config.sea_routes
        } else {
            &[]
        };
        let wind = self.wind_m_s();
        let weather = self.sky.weather();
        let gusts_m_s = weather.map_or(SEA_BREEZE_GUSTS_M_S, |weather| weather.gust_m_s);
        self.voyages.update(
            context.ports,
            routes,
            eye,
            (seconds, world_hours.rem_euclid(24.0), (wind, gusts_m_s)),
            (sea, self.sea_level_m),
        );
        context
            .ports
            .telemetry
            .gauge("sea.voyages", self.voyages.count() as f64);
    }

    /// How the wind blows some way up, in metres per second east and north: the sea breeze
    /// where no weather is known.
    fn wind_m_s(&self) -> (f64, f64) {
        self.sky.weather().map_or(
            (
                SEA_BREEZE_TOWARD_RAD.sin() * SEA_BREEZE_M_S,
                SEA_BREEZE_TOWARD_RAD.cos() * SEA_BREEZE_M_S,
            ),
            |weather| weather.wind_at_height_m_s(WIND_AT_M),
        )
    }

    /// How the sea is at the moment drawn: the server's when playing, and
    /// that of a light breeze, on the viewer's own clock, when not.
    fn sea(&mut self, context: &ClientContext<'_>) -> SeaDesc {
        self.sea_seconds += context.elapsed_seconds;
        let (east_m_s, north_m_s) = self.wind_m_s();
        let wind_m_s = hypot(east_m_s, north_m_s);
        let here = LocalFrame::at(Geodetic::from_ecef(self.camera.eye()));
        let told = context
            .status
            .filter(|status| self.play.is_some() && status.activity != PlayerActivity::Waiting)
            .zip(context.play_seconds());
        let (seconds, swell_m) = match told {
            Some((status, seconds)) => (seconds, status.wave_height_m),
            None => (
                self.sea_seconds,
                SeaRules::default().height_m(wind_m_s) as f32,
            ),
        };
        let steeper = mean_square_slope(wind_m_s) / mean_square_slope(SEA_BREEZE_M_S);
        SeaDesc {
            seconds,
            swell_m,
            ripple_scale: steeper.sqrt() as f32,
            white: white_share(wind_m_s) as f32,
            tide_m: (self.sea_level_m - MEAN_TIDE_M) as f32,
            dapples: self.dapples,
            rips: {
                let laws = &context.session.sea;
                let tide = laws.tide.at_julian_day(self.sky.time().julian_day());
                let runs_m_s = laws.rips.strongest_m_s(f64::from(swell_m), &tide);
                // The surface has them where they usually are, and nowhere else.
                let is_usual = laws.rips.are_where(&ow_ocean::RipRules::default());
                if is_usual {
                    shown(runs_m_s) as f32
                } else {
                    0.0
                }
            },
            wind: (here.east * east_m_s + here.north * north_m_s).as_vec3(),
        }
    }

    /// Where the tide has the sea, in metres above the ellipsoid: as the server
    /// says when playing, and otherwise as it is on this coast at the time shown.
    fn tide_level_m(&self, context: &ClientContext<'_>) -> f64 {
        let told = context
            .status
            .filter(|status| self.play.is_some() && status.activity != PlayerActivity::Waiting);
        match told {
            Some(status) => f64::from(status.sea_level_m),
            None => TideRules::default().level_at_julian_day_m(self.sky.time().julian_day()),
        }
    }

    /// How far a surge or a tsunami has the sea over its tides, in metres: less than nothing
    /// when it has drawn back.
    fn flood_m(&self) -> f64 {
        let day = self.sky.time().julian_day();
        let mut before = self.tide_before.borrow_mut();
        before.beyond_m(&TideRules::default(), self.sea_level_m, day)
    }

    /// Has the scene drawn with as many of the screen's dots as the device can.
    fn set_sharpness(&mut self, context: &mut ClientContext<'_>, error_scale: f64) {
        let screen = [context.viewport.width_px, context.viewport.height_px];
        let share = self.resolution.share(screen, self.most_px, error_scale);
        // A picture taken to be kept has all of them.
        let is_picturing = self.play.as_ref().is_some_and(|play| play.photo.is_some());
        let sharpness = if is_picturing { 1.0 } else { share as f32 };
        if sharpness != self.sharpness {
            self.sharpness = sharpness;
            context.ports.render.set_sharpness(sharpness);
        }
        let telemetry = &mut context.ports.telemetry;
        telemetry.gauge("render.sharpness", f64::from(sharpness));
    }

    /// Draws the soft shade under what stands near the eye.
    fn shade_under_things(&mut self, context: &mut ClientContext<'_>, eye: DVec3) {
        let (terrain, built) = (self.terrain.as_ref(), self.built.as_ref());
        // Most stands on the land. The rest may be on a pier, or in the air.
        let ground_m = |foot: Geodetic| {
            let (latitude, longitude) = (foot.latitude_rad, foot.longitude_rad);
            let land_m = terrain?.ground_height_m(latitude, longitude);
            let on_land = |height_m: &f64| (foot.height_m - height_m).abs() < ON_LAND_WITHIN_M;
            land_m
                .filter(on_land)
                .or_else(|| built?.flat_top_under(latitude, longitude, foot.height_m))
        };
        self.footing
            .update(context.ports, context.snapshot, eye, &ground_m);
        let count = self.footing.count() as f64;
        context.ports.telemetry.gauge("shade.things", count);
    }

    /// How far under `sea` the eye is, in metres, when it is.
    fn depth_of_eye_m(&self, sea: &SeaDesc) -> Option<f64> {
        if self.drains.holds(self.camera.eye()) {
            return None;
        }
        let eye = Geodetic::from_ecef(self.camera.eye());
        let ground = self.terrain.as_ref().and_then(|terrain| {
            terrain.ground_under_m(eye.latitude_rad, eye.longitude_rad, eye.height_m)
        });
        let swell = (f64::from(sea.swell_m), sea.seconds);
        deep::depth_m(eye, ground, &self.trains, self.sea_level_m, swell)
    }

    /// How each big wheel stands at the moment being drawn: as the server
    /// says when playing, and turning by itself otherwise.
    fn wheel_states(&mut self, context: &ClientContext<'_>) -> Vec<WheelState> {
        if let Some(status) = context.status.filter(|_| self.play.is_some()) {
            // The world is drawn a little behind what the server last
            // said, but for the player themselves. The wheels go with whoever
            // is looked at, so that a rider stays in their car.
            let aboard = status.activity == PlayerActivity::OnWheel;
            let seconds = context.seconds_since_status(aboard).clamp(-1.0, 1.0);
            return status
                .wheels
                .iter()
                .map(|wheel| wheel.after(seconds))
                .collect();
        }
        let rules = WheelRules::default();
        let elapsed = context.elapsed_seconds.clamp(0.0, 1.0);
        self.turning
            .iter_mut()
            .map(|wheel| {
                wheel.step(elapsed, &rules, true);
                wheel.state()
            })
            .collect()
    }

    /// Puts the page over the game that shows how fast it is, or takes it down.
    fn show_speed(&mut self, context: &mut ClientContext<'_>, widgets: &mut Vec<PlacedWidget>) {
        if Self::pressed(context.input, SPEED_KEY) {
            context.settings.shows_speed = !context.settings.shows_speed;
        }
        if !context.settings.shows_speed {
            self.speed.close();
            return;
        }
        let fineness = Shown {
            tier: self.tier.name(),
            for_time: self.governor.scale(),
            for_battery: self.saver.scale(),
            sharpness: self.sharpness,
            tile_memory_bytes: self.tile_memory_bytes as f64 * BUILT_AND_TERRAIN_SHARES,
        };
        let text_scale = context.settings.text_scale(context.viewport);
        let ports = &*context.ports;
        let tell = || {
            let recent = ports.telemetry.recent();
            (recent, ports.render.stats(), fineness)
        };
        widgets.extend_from_slice(self.speed.widgets(
            context.real_seconds,
            (context.viewport, text_scale),
            &self.interpreter,
            tell,
            context.health,
        ));
    }

    /// Opens the settings, takes what is chosen in them, and closes them.
    /// `busy` is whether the keys are for something else. Returns whether they
    /// were open.
    fn step_menu(&mut self, context: &mut ClientContext<'_>, busy: bool) -> bool {
        let was_open = self.menu.is_some();
        match (self.spells.take(), &mut self.play) {
            (Some(spelling), Some(play)) => play.controls.spell(spelling),
            (Some(Spelling::Finding), None) => self.roam.find(),
            _ => {}
        }
        if let Some(menu) = &mut self.menu {
            menu.know(context.in_hand());
            menu.feel(context.input, context.real_seconds, context.settings);
            for event in context.input {
                let InputEvent::Key { key, pressed: true } = event else {
                    continue;
                };
                match menu.press(*key, context.settings) {
                    Pressed::Open => {}
                    Pressed::Closed => {
                        self.menu = None;
                        break;
                    }
                    Pressed::Friends => {
                        self.menu = None;
                        self.friends.ask_for();
                        break;
                    }
                    Pressed::Challenges => {
                        self.menu = None;
                        if self.maker.is_making() || !self.runs.open(self.maker.can_begin_again()) {
                            self.maker.open();
                        }
                        break;
                    }
                    Pressed::Pins => {
                        self.menu = None;
                        self.survey.open();
                        break;
                    }
                    Pressed::Places => {
                        self.menu = None;
                        self.builder.open();
                        break;
                    }
                    Pressed::Studio => {
                        self.menu = None;
                        self.studio.open();
                        break;
                    }
                    Pressed::Press(key) => {
                        self.menu = None;
                        context.press_for_them(key);
                        break;
                    }
                    Pressed::Save(wish) => {
                        self.menu = None;
                        context.wish_save(wish);
                        break;
                    }
                    Pressed::WriteSpeed => {
                        self.menu = None;
                        context.health.ask_to_write();
                        break;
                    }
                    Pressed::Report(is_kept) => {
                        self.menu = None;
                        context.end_report(is_kept);
                        break;
                    }
                    Pressed::Leave => {
                        self.menu = None;
                        context.request_exit();
                        break;
                    }
                    asked @ (Pressed::StepIn(_)
                    | Pressed::ShowRound(_)
                    | Pressed::LeaveOut
                    | Pressed::Outing(_)
                    | Pressed::Practise(_)) => {
                        self.menu = None;
                        self.receive(context, asked);
                        break;
                    }
                    Pressed::Spell(spelling) => {
                        self.menu = None;
                        // The key that chose it is not its first letter.
                        self.spells = Some(spelling);
                        break;
                    }
                }
            }
        } else if !busy && self.welcome.is_due(context, &self.config.newcomers) {
            let mut at = whereabouts(context, self.play.is_some());
            at.todo.practice = self.config.newcomers.practice_stands(context);
            at.saved = self.saved_words(context);
            if let Some((_, words)) = at.saved.first_mut() {
                *words = go_on_line(words);
            }
            self.menu = Some(Menu::with_told(context.told.iter()).at_welcome(at));
        } else if !busy {
            self.open_menu(context);
        }
        if let Some(menu) = &self.menu {
            context.show_list(&menu.lines(context.settings));
            if menu.shows_look() {
                context.dress();
            }
            if menu.takes_any_button() {
                context.take_buttons_as_they_are();
            }
            if menu.takes_any_key() {
                context.take_keys_as_they_are();
            }
        }
        let controls = self.play.as_ref().map(|play| &play.controls);
        if let Some((controls, spelling)) = controls.and_then(|it| Some((it, it.spelling()?))) {
            context.spell(spelling, controls.alphabet());
        }
        was_open
    }

    /// Does what the player chose of the ways to begin and the things there are to do.
    fn receive(&mut self, context: &mut ClientContext<'_>, asked: Pressed) {
        match asked {
            Pressed::StepIn(shown_round) => {
                if shown_round {
                    self.welcome.begin(context);
                } else {
                    context.settings.first_steps.stop();
                }
                self.step_in(context);
            }
            Pressed::ShowRound(true) => self.welcome.begin(context),
            Pressed::ShowRound(false) => context.settings.first_steps.stop(),
            Pressed::LeaveOut => self.welcome.leave_out(context),
            Pressed::Practise(true) => {
                // The server takes them there once they are in the world.
                self.wants_practice = true;
                if self.play.is_none() {
                    context.settings.first_steps.stop();
                    self.step_in(context);
                }
            }
            Pressed::Practise(false) => self.maker.leave(context),
            Pressed::Outing(place) => {
                if let (Some(play), Some(outing)) = (&mut self.play, self.welcome.offered(place)) {
                    play.lead_to(outing.words, outing.at);
                }
            }
            _ => {}
        }
    }

    /// Steps into the world where somebody new does, or where the camera looks if no place
    /// is known for that.
    fn step_in(&mut self, context: &mut ClientContext<'_>) {
        let Some((at, heading_rad)) = self.config.newcomers.start else {
            context.press_for_them(Key::Enter);
            return;
        };
        let terrain = self.terrain.as_ref();
        let sight = Sight {
            viewport: context.viewport,
            ground_m: &|latitude, longitude| terrain?.ground_height_m(latitude, longitude),
            is_map: false,
        };
        let entry = self
            .roam
            .enter_at(at, heading_rad, &self.sky, &self.camera, &sight);
        self.enter_world(context, entry);
    }

    /// Counts what the player does, puts it with what they have done before now and then and as
    /// they open the menu, and tells them of a milestone they have come to.
    fn count_deeds(&mut self, context: &mut ClientContext<'_>) {
        let reads = std::mem::replace(&mut self.reads_menu, self.menu.is_some());
        let opens = self.menu.is_some() && !reads;
        let Some(play) = &mut self.play else {
            self.tally.keep(&mut context.settings.deeds);
            return;
        };
        if let Some(status) = context.status {
            self.tally.look(context.elapsed_seconds, status);
        }
        if !self.tally.is_due() && !opens {
            return;
        }
        if let Some(reached) = self.tally.keep(&mut context.settings.deeds).pop() {
            play.notice = (format!("Milestone: {reached}"), NOTICE_S);
            let line = format!("play: milestone: {reached}");
            context
                .ports
                .telemetry
                .log(Severity::Info, "earth_viewer", &line);
        }
    }

    /// Watches the player take their first steps, and shows them the way where one has to go
    /// somewhere for them.
    fn step_welcome(&mut self, context: &mut ClientContext<'_>) {
        let menu_open = self.menu.as_ref().is_some_and(Menu::is_at_game);
        self.count_deeds(context);
        let Some(play) = &mut self.play else {
            return;
        };
        let looks_rad = play.controls.rig().heading_rad;
        let seen = (looks_rad, menu_open, self.map_on, play.photo.is_some());
        if self.welcome.step(context, seen) {
            play.notice = (KNOWS_THE_WAY.to_owned(), NOTICE_S);
        }
        if let Some(guide) = &play.guide
            && self.welcome.is_past(&guide.name, context)
        {
            play.guide = None;
            play.erase_guide(context.ports.render.as_mut());
        }
        let Some(here) = play.followed.filter(|_| play.guide.is_none()) else {
            return;
        };
        let built = self.built.as_ref();
        let shop = || {
            let signs = built.into_iter().flat_map(BuiltLayer::signs);
            let near = signs.min_by(|a, b| {
                flat_distance_m(here, a.at).total_cmp(&flat_distance_m(here, b.at))
            })?;
            Some(Outing {
                words: near.name.clone(),
                at: near.at,
            })
        };
        let leads = self
            .welcome
            .leads_to(context, &self.config.newcomers, here, &shop);
        if let Some(place) = leads {
            context.ports.telemetry.log(
                Severity::Info,
                "earth_viewer",
                &format!(
                    "play: shown the way to {} at {:.5}, {:.5}",
                    place.words,
                    place.at.latitude_deg(),
                    place.at.longitude_deg()
                ),
            );
            play.lead_to(place.words, place.at);
        }
    }

    /// Opens the menu, the settings or what can be done, whichever the player asks for.
    fn open_menu(&mut self, context: &ClientContext<'_>) {
        let plays = self.play.is_some();
        let list_open = plays
            && context
                .status
                .is_some_and(|status| !status.panel.is_empty());
        // From outside the world the key has a list of its own.
        let asks = plays && Self::pressed(context.input, Key::H);
        // A browser takes the pointer back with the same key, and keeps that to itself.
        let freed = context
            .input
            .iter()
            .any(|event| matches!(event, InputEvent::PointerFreed { by_player: true }));
        let wants_out = freed || Self::pressed(context.input, Key::Escape);
        if list_open || !(asks || wants_out || Self::pressed(context.input, Key::O)) {
            return;
        }
        let menu = Menu::with_told(context.told.iter());
        self.menu = Some(if wants_out {
            let mut at = whereabouts(context, plays);
            at.saved = self.saved_words(context);
            let here = self.play.as_ref().and_then(|play| play.followed);
            at.todo = self.welcome.todo(context, &self.config.newcomers, here);
            menu.at_game(at)
        } else if asks {
            menu.at_doable(whereabouts(context, plays))
        } else {
            menu
        });
    }

    /// The saved games there are, with the words for each.
    fn saved_words(&self, context: &ClientContext<'_>) -> Vec<(StoredGame, String)> {
        let games = context.saved_games().iter();
        games
            .map(|game| {
                let (latitude_rad, longitude_rad) = game.at_rad;
                let at = Geodetic::new(latitude_rad, longitude_rad, 0.0);
                (*game, saved_line(game, self.atlas.whereabouts(at)))
            })
            .collect()
    }

    /// Takes the keys that are for the player's runs and challenges, and tells them what came
    /// of it. `busy` is whether the keys are for something else.
    fn step_challenges(&mut self, context: &mut ClientContext<'_>, busy: bool) {
        let Some(play) = &mut self.play else {
            return;
        };
        let looks_deg = play.controls.rig().heading_rad.to_degrees();
        if let Some(name) = play.controls.take_name() {
            if self.inspector.awaits_line() {
                // The next line is typed at once.
                self.spells = self.inspector.typed(&name, context);
            } else if self.builder.awaits_words() {
                self.builder.typed(&name, context);
            } else {
                self.maker.named(&name, context);
            }
        } else if self.builder.awaits_words() && self.spells.is_none() && !play.controls.is_typing()
        {
            // They thought better of it.
            self.builder.typed("", context);
        }
        if self.maker.is_up() {
            // It asks for files too.
            self.builder.forget_files();
        }
        let can_begin_again = self.maker.can_begin_again();
        // The key for one is the key for the other: a list that is open has it, and whoever
        // is making a challenge goes on with that, also while they try it.
        let runs_busy = busy || self.maker.is_up() || self.maker.is_making();
        if let Some(words) = self.runs.step(context, runs_busy, can_begin_again) {
            self.tell(words);
        }
        if self.wants_practice && context.status.is_some() {
            self.wants_practice = false;
            if let Some(place) = &self.config.newcomers.practice {
                self.maker.take_to(place, context);
            }
        }
        match self.runs.take_asked() {
            Some(RunsAsk::Again) => self.maker.begin_again(context),
            Some(RunsAsk::Leave) => self.maker.leave(context),
            Some(RunsAsk::Others) => self.maker.open(),
            None => {}
        }
        let maker_busy = busy || self.runs.has_keys();
        let (told, spelling) = self.maker.step(context, maker_busy, looks_deg);
        if let Some(words) = told {
            self.tell(words);
        }
        // The key that chose it is not its first letter.
        self.spells = spelling.or(self.spells.take());
    }

    /// Takes the keys that are for the player's places, and tells them what came of it. `busy`
    /// is whether the keys are for something else.
    fn step_places(&mut self, context: &mut ClientContext<'_>, busy: bool) {
        let Some(play) = &self.play else {
            return;
        };
        let own = context.status.and_then(|status| status.follow);
        let own = own.and_then(|own| {
            let mut entities = context.snapshot.entities.iter();
            entities.find(|entity| entity.id == own)
        });
        let Some(subject) = own.map(|own| own.transform.translation) else {
            self.builder.land();
            return;
        };
        let looks_rad = play.controls.rig().heading_rad;
        let lens_rad = self.camera.view(context.viewport).fov_y_rad;
        let (terrain, built) = (self.terrain.as_ref(), self.built.as_ref());
        let sea_m = self.sea_level_m;
        let site = Site {
            ground_m: &|latitude, longitude| terrain?.ground_height_m(latitude, longitude),
            wall_m: &|from, to| built?.wall_between(from, to),
            top_m: &|at| built?.flat_top_under(at.latitude_rad, at.longitude_rad, at.height_m),
            own: &|eye, along, far_m| built?.own_along(eye, along, (far_m, sea_m)),
            stands: &|added| built.is_some_and(|built| built.has_added(added)),
        };
        let (told, spelling) =
            (self.builder).step(context, busy, (subject, looks_rad), lens_rad, &site);
        if let Some(words) = told {
            self.tell(words);
        }
        if let (Some((puts_down, is_large)), Some(play)) =
            (self.builder.take_touched(), &mut self.play)
        {
            play.sound.builds(puts_down, is_large);
        }
        if self.builder.is_flying() && self.map_on {
            self.set_map(false);
        }
        // The key that chose it is not its first letter.
        self.spells = spelling.or(self.spells.take());
    }

    /// Whether the keys are for one of the player's lists or for a run they watch.
    fn has_layer_keys(&self) -> bool {
        self.runs.has_keys()
            || self.maker.has_keys()
            || self.builder.has_keys()
            || self.friends.has_keys()
            || self.studio.has_keys()
            || self.inspector.has_keys()
    }

    /// Follows what the player looks at, if they want to know of it, and takes the keys that
    /// are for that. `busy` is whether the keys are for something else.
    fn step_inspector(&mut self, context: &mut ClientContext<'_>, busy: bool) {
        let pose = self.camera.pose();
        let eye = self.camera.eye();
        let frame = LocalFrame::at(pose.position);
        let (sin, cos) = pose.pitch_rad.sin_cos();
        let level = frame.north * pose.heading_rad.cos() + frame.east * pose.heading_rad.sin();
        let along = (level * cos + frame.up * sin).as_vec3();
        let spelling = self.inspector.step(context, busy, (eye, along));
        // The key that chose it is not its first letter.
        self.spells = spelling.or(self.spells.take());
        if let Some((name, much)) = self.inspector.take_budget() {
            if !name.is_empty() {
                self.set_budget(&name, much, context);
            }
            let budgets = self.budgets();
            self.inspector.tell_budgets(budgets);
        }
    }

    /// What may be used up on this device, and how much is.
    fn budgets(&self) -> Vec<Budget> {
        const MB: f64 = 1_048_576.0;
        let used = (self.terrain_stats().bytes + self.built_stats().bytes) as f64 / MB;
        let most = self.tile_memory_bytes as f64 * BUILT_AND_TERRAIN_SHARES / MB;
        vec![
            Budget {
                name: "tiles",
                told: format!("{used:.0} MB of {most:.0} MB used by the map"),
            },
            Budget {
                name: "shadows",
                told: format!("as far as {:.0} m", self.shadows_to_m),
            },
            Budget {
                name: "frames",
                told: format!("{:.0} a second are aimed at", self.frames_aimed_at),
            },
        ]
    }

    /// Changes one of them. What is no budget, or makes no sense for it, changes nothing.
    fn set_budget(&mut self, name: &str, much: f64, context: &ClientContext<'_>) {
        match name {
            "tiles" => {
                let (least, most) = TILES_MB;
                let layer_mb = much.clamp(least, most) / BUILT_AND_TERRAIN_SHARES;
                self.tile_memory_bytes = (layer_mb * 1_048_576.0) as u64;
                // The layers are given their shares anew.
                self.lent_steps = -LENT_STEPS;
                self.share_memory(context);
            }
            "shadows" => self.shadows_to_m = much.clamp(0.0, SHADOWS_MOST_M),
            "frames" => {
                self.frames_aimed_at = much.clamp(FRAMES_AIMED.0, FRAMES_AIMED.1);
                self.governor = Governor::new(self.frames_aimed_at);
            }
            _ => {}
        }
    }

    /// Takes the keys that are for the player's friends, and tells what is new of them.
    /// `busy` is whether the keys are for something else.
    fn step_friends(&mut self, context: &mut ClientContext<'_>, busy: bool) {
        let marks = !busy
            && !self.friends.is_up()
            && context.status.is_some_and(|status| status.panel.is_empty())
            && Self::pressed(context.input, Key::J);
        if marks || self.friends.take_mark() {
            let words = if self.map_on && self.pins.signs().is_empty() {
                "Put a pin in the map to mark a place there".to_owned()
            } else {
                FriendLayer::mark(context, self.place_looked_at(context.viewport))
            };
            self.tell(words);
        }
        if let Some(words) = self.friends.step(context, busy) {
            self.tell(words);
        }
    }

    /// The place in the middle of the view, or on the map the last pin.
    fn place_looked_at(&self, viewport: ow_port_platform::Viewport) -> Option<Geodetic> {
        if self.map_on {
            return self.pins.signs().last().map(|pin| pin.at);
        }
        let view = self.camera.view(viewport);
        let (terrain, built) = (self.terrain.as_ref(), self.built.as_ref());
        looked_at(
            view.position,
            view.forward.try_normalize()?,
            &|latitude_rad, longitude_rad| terrain?.ground_height_m(latitude_rad, longitude_rad),
            &|from, to| built?.wall_between(from, to),
        )
    }

    /// Tells the player something for a moment.
    fn tell(&mut self, words: String) {
        if let Some(play) = &mut self.play {
            play.notice = (words, NOTICE_S);
        }
    }

    /// The list of the pins, and the heights between them. Returns whether the keys are for it.
    fn step_survey(&mut self, context: &mut ClientContext<'_>, busy: bool) -> bool {
        let was_open = self.survey.is_open();
        if was_open {
            let keys = context.input.iter().filter_map(|event| match event {
                InputEvent::Key { key, pressed: true } => Some(*key),
                _ => None,
            });
            for key in keys {
                match self.survey.press(key) {
                    Some(Surveyed::Put) => {
                        let view = self.camera.view(context.viewport);
                        let terrain = self.terrain.as_ref();
                        let ground_m =
                            |latitude, longitude| terrain?.ground_height_m(latitude, longitude);
                        let at = ground_at(view.position, view.forward, &ground_m);
                        let came = at.map(|at| self.pins.add(at).words());
                        let words = came.as_deref().unwrap_or("There is no ground there");
                        self.survey.say(words);
                    }
                    Some(Surveyed::TakeLast) => {
                        if let Some(came) = self.pins.take_last() {
                            self.survey.say(&came.words());
                        }
                    }
                    Some(Surveyed::TakeAll) => self.pins.clear(),
                    _ => {}
                }
            }
        } else if self.play.is_none() && !busy && Self::pressed(context.input, Key::P) {
            self.survey.open();
        }
        if self.survey.is_open() {
            context.show_list(&self.survey.lines(&self.pins));
        }
        let (terrain, built) = (self.terrain.as_ref(), self.built.as_ref());
        let ground_m = |at: Geodetic| terrain?.ground_height_m(at.latitude_rad, at.longitude_rad);
        // What is met on the way down from over everything that stands there.
        let top_m = |at: Geodetic| {
            let under_m = ground_m(at)?;
            let over = Geodetic::new(at.latitude_rad, at.longitude_rad, under_m + TALLEST_M);
            let under = Geodetic::new(at.latitude_rad, at.longitude_rad, under_m);
            let down_m = built?.wall_between(over, under)?;
            Some(over.height_m - down_m)
        };
        if self.play.is_none() || self.map_on || self.survey.is_open() {
            let elapsed_s = context.real_seconds;
            self.survey.follow(&self.pins, elapsed_s, &ground_m, &top_m);
        }
        was_open || self.survey.is_open()
    }

    /// Puts pins in the map and takes them out.
    fn step_pins(&mut self, context: &mut ClientContext<'_>, busy: bool) {
        self.pins_said.1 = (self.pins_said.1 - context.real_seconds.max(0.0)).max(0.0);
        let ground_m = |latitude_rad: f64, longitude_rad: f64| {
            self.terrain
                .as_ref()?
                .ground_height_m(latitude_rad, longitude_rad)
        };
        let open = self.map_on && !busy && context.session.board.is_empty();
        let clicked = self.pins.follow(
            context.input,
            open,
            &self.camera.view(context.viewport),
            context.viewport,
            &ground_m,
        );
        let here = (Self::pressed(context.input, Key::K) && !busy).then(|| {
            // In the map and from outside it is put where one looks.
            let seen = (self.play.is_none() || self.map_on)
                .then(|| self.camera.view(context.viewport))
                .and_then(|view| ground_at(view.position, view.forward, &ground_m));
            self.pins.add(seen.unwrap_or_else(|| {
                let under = self
                    .play
                    .as_ref()
                    .and_then(|play| play.followed)
                    .unwrap_or(self.camera.pose().position);
                let (latitude, longitude) = (under.latitude_rad, under.longitude_rad);
                let height_m = ground_m(latitude, longitude).unwrap_or(0.0);
                Geodetic::new(latitude, longitude, height_m)
            }))
        });
        let Some(came) = clicked.or(here) else {
            return;
        };
        let mut words = came.words();
        let measure = self.pins.measure();
        if !measure.is_empty() {
            words = format!("{words}. {measure}");
        }
        context
            .ports
            .telemetry
            .log(Severity::Info, "earth_viewer", &format!("map: {words}"));
        match &mut self.play {
            Some(play) => play.notice = (words, NOTICE_S),
            None => self.pins_said = (words, NOTICE_S),
        }
    }

    /// One frame of looking at the world from outside. Gives back the input that is left for
    /// the camera. `busy` is whether the keys are for something else.
    fn step_roam(&mut self, context: &mut ClientContext<'_>, busy: bool) -> Vec<InputEvent> {
        let terrain = self.terrain.as_ref();
        let sight = Sight {
            viewport: context.viewport,
            ground_m: &|latitude, longitude| terrain?.ground_height_m(latitude, longitude),
            is_map: self.map_on,
        };
        let world = World {
            camera: &mut self.camera,
            sky: &mut self.sky,
            atlas: &self.atlas,
            pins: &self.pins,
            shops: self.built.iter().flat_map(BuiltLayer::signs).collect(),
            built: self.built.as_ref(),
        };
        let busy = busy && !self.roam.is_busy() || self.menu.is_some();
        if self.menu.is_some() {
            self.roam.hold_hint();
        }
        let roamed = self.roam.step(context, world, &sight, busy);
        if let Some(entry) = roamed.enters {
            self.enter_world(context, entry);
        }
        roamed.left
    }

    /// What of looking at the world is open as a list, in the player's language.
    fn roam_list(&self) -> Option<Vec<String>> {
        let mut lines = self.roam.list()?;
        for line in &mut lines {
            self.interpreter.turn(line);
        }
        Some(lines)
    }

    /// Steps into the world as somebody who plays in it.
    fn enter_world(&mut self, context: &mut ClientContext<'_>, entry: Entry) {
        self.begin_play(context, entry.heading_rad);
        let at = Geodetic::new(entry.latitude_rad, entry.longitude_rad, 0.0);
        context.ports.telemetry.log(
            Severity::Info,
            "earth_viewer",
            &format!(
                "stepping into the world at {:.5}, {:.5}",
                at.latitude_deg(),
                at.longitude_deg()
            ),
        );
        context.ask_door(DoorRequest::Enter(entry));
    }

    /// Follows the player from here on, who faces a compass direction in radians.
    fn begin_play(&mut self, context: &ClientContext<'_>, heading_rad: f64) {
        self.set_map(false);
        self.touring = false;
        let mut play = Play::new(&self.config, heading_rad);
        // The button on a touch screen says by itself what it is.
        let words = match context.name_of(Key::Escape).filter(|name| name != MENU) {
            Some(name) => format!("{STEPPED_IN}. {MENU}: {name}"),
            None => STEPPED_IN.to_owned(),
        };
        play.notice = (words, NOTICE_S);
        play.notices_seen = context.session.notice_count;
        play.talk.0 = context.session.chat_count;
        self.play = Some(play);
    }

    /// Steps out of the world to look at it from outside, where that can be done.
    fn leave_world(&mut self, context: &mut ClientContext<'_>) {
        if context.door() != DoorStands::Inside {
            return;
        }
        let Some(mut play) = self.play.take() else {
            return;
        };
        play.sound.end(context.ports.audio.as_mut());
        play.erase_guide(context.ports.render.as_mut());
        self.runs.leave();
        self.studio.leave();
        self.set_map(false);
        self.scope.1 = false;
        self.cross.1 = None;
        self.camera.set_near_cap(None);
        self.camera.set_lens(None);
        self.holding_start_height = false;
        context.ask_door(DoorRequest::Leave);
        context
            .ports
            .telemetry
            .log(Severity::Info, "earth_viewer", "stepping out of the world");
        let from = self.camera.pose();
        let terrain = self.terrain.as_ref();
        let sight = Sight {
            viewport: context.viewport,
            ground_m: &|latitude, longitude| terrain?.ground_height_m(latitude, longitude),
            is_map: false,
        };
        let at = play.followed.unwrap_or(from.position);
        self.roam.step_out(from, at, &mut self.sky, &sight);
    }

    /// Reads the names of the world and draws its borders.
    fn show_atlas(&mut self, context: &mut ClientContext<'_>, above_m: f64) {
        let Some(terrain) = &self.terrain else {
            return;
        };
        let is_shown = self.labels_on && (self.play.is_none() || self.map_on);
        let ground_m = terrain.drawn_height_m();
        self.atlas.update(
            context.ports,
            &mut self.inbox,
            self.camera.eye(),
            above_m,
            is_shown,
            &ground_m,
        );
        // A map is drawn as if it were day everywhere.
        let is_photo = self.play.is_some() || self.roam.style() == MapStyle::Satellite;
        let sun = (is_photo && !self.map_on).then(|| sun_direction(self.sky.time()));
        self.atlas
            .light_cities(context.ports.render.as_mut(), sun, above_m, &ground_m);
    }

    fn pressed(input: &[InputEvent], wanted: Key) -> bool {
        input
            .iter()
            .any(|event| matches!(event, InputEvent::Key { key, pressed: true } if *key == wanted))
    }
}

/// Notices when a player has been brought somewhere else. They wait there until the ground has
/// come, and stand the way they were set down only then.
#[derive(Debug, Default)]
struct Brought {
    /// Where they were in the last frame, in Earth-centred metres.
    was: Option<DVec3>,
    is_on_the_way: bool,
}

impl Brought {
    /// Whether they have just been set down, at a place in Earth-centred metres.
    fn is_set_down(&mut self, now: DVec3, activity: PlayerActivity) -> bool {
        let went_m = self.was.replace(now).map_or(0.0, |was| was.distance(now));
        let is_there = match activity {
            PlayerActivity::Waiting => {
                self.is_on_the_way |= went_m > SET_DOWN_BEYOND_M;
                false
            }
            PlayerActivity::OnFoot => {
                self.is_on_the_way |= went_m > SET_DOWN_BEYOND_M;
                self.is_on_the_way && went_m < SET_DOWN_WITHIN_M
            }
            // Whoever falls or drives goes as far by themselves.
            _ => {
                self.is_on_the_way = false;
                false
            }
        };
        self.is_on_the_way &= !is_there;
        is_there
    }
}

/// How much of its tile memory the terrain can lend, in steps, when it needs `in_use_bytes`
/// of `tier_bytes` and lends `lent` steps now. It takes back at once what it needs, and lends
/// more only once that is two steps, so that it does not go to and fro.
fn steps_to_lend(tier_bytes: u64, in_use_bytes: u64, lent: f64) -> f64 {
    let whole = tier_bytes.max(1) as f64;
    let spare = 1.0 - in_use_bytes as f64 * TERRAIN_KEEPS / whole;
    let steps = (spare / LENT_SHARE).clamp(0.0, 1.0) * LENT_STEPS;
    let steps = steps.floor();
    if steps < lent || steps >= lent + 2.0 || steps >= LENT_STEPS {
        steps
    } else {
        lent
    }
}

impl EarthViewer {
    /// Has the town use what memory the ground does without.
    fn share_memory(&mut self, context: &ClientContext<'_>) {
        let (Some(terrain), Some(built)) = (&mut self.terrain, &mut self.built) else {
            return;
        };
        let needs = terrain.stats().in_use_bytes;
        let steps = steps_to_lend(self.tile_memory_bytes, needs, self.lent_steps);
        if (steps - self.lent_steps).abs() < 0.5 {
            return;
        }
        self.lent_steps = steps;
        let settings = QualitySettings {
            tile_memory_bytes: self.tile_memory_bytes,
            ..self
                .tier
                .settings(context.ports.platform.capabilities().browser)
        };
        let step_bytes = settings.tile_memory_bytes as f64 * LENT_SHARE / LENT_STEPS;
        let lent = (step_bytes * steps) as u64;
        built.lend(settings, lent);
        terrain.set_settings(QualitySettings {
            tile_memory_bytes: settings.tile_memory_bytes - lent,
            ..settings
        });
    }
}

impl ClientModule for EarthViewer {
    fn name(&self) -> &str {
        "earth_viewer"
    }

    fn start(&mut self, context: &mut ClientContext<'_>) {
        if self.config.hearing != Hearing::default() {
            // What a session is started with goes before what was kept.
            context.settings.hearing = self.config.hearing;
        }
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
        self.frames_aimed_at = settings.target_frames_per_second;
        self.governor = Governor::new(settings.target_frames_per_second);
        self.tile_memory_bytes = settings.tile_memory_bytes;
        self.shadows_to_m = settings.shadows_to_m;
        self.most_px = settings.most_px;
        self.terrain = Some(TerrainLayer::new(
            &self.config.layer,
            &self.config.state,
            settings,
        ));
        // A tab has little memory. Where there is more, the pictures stay as they are.
        let blocks = render.block_pictures.filter(|_| platform.browser);
        if let Some(terrain) = &mut self.terrain {
            terrain.set_blocks(blocks);
        }
        if self.config.built {
            let mut built = BuiltLayer::new(&self.config.state, settings);
            built.leave_out(&crate::landmarks::cleared_by(
                &self.config.wheels,
                &self.config.landmarks,
            ));
            self.built = Some(built);
            self.damage_shown = None;
            self.map_changes = None;
        }
        self.flora.set_tier(self.tier);
        if self.tier == QualityTier::Low {
            context.draw_plainly();
        }
        self.lawn.set_tier(self.tier);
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
        // While a name is being typed the keys spell it.
        let typing = self.play.as_ref().map_or(self.roam.is_busy(), |play| {
            play.controls.is_typing() || play.photo.is_some()
        });
        let spelling = typing;
        // Nor while they are for the camera that a place is built at.
        let typing = typing || self.builder.is_flying();
        // Neither do the settings open over a run that is watched.
        let is_busy = typing
            || self.runs.is_up()
            || self.maker.is_up()
            || self.builder.is_up()
            || self.friends.is_up()
            || self.studio.is_up()
            || self.inspector.is_up()
            || self.survey.is_open();
        let typing = self.step_menu(context, is_busy) || typing;
        if self.play.is_some() {
            let others = self.runs.is_up()
                || self.maker.is_up()
                || self.builder.is_up()
                || self.inspector.is_up()
                || self.friends.is_up();
            self.step_studio(context, typing || others);
        }
        // What they follow is the present.
        if self.play.is_some() && !(self.studio.is_up() || context.is_another_moment()) {
            let busy = spelling
                || self.menu.is_some()
                || self.runs.is_up()
                || self.maker.is_up()
                || self.inspector.is_up()
                || self.friends.is_up();
            self.step_places(context, busy);
            let typing = typing || self.builder.has_keys() || self.inspector.is_up();
            self.step_challenges(context, typing || self.friends.is_up());
            self.step_friends(
                context,
                typing || self.runs.has_keys() || self.maker.has_keys(),
            );
            let others = self.runs.has_keys()
                || self.maker.has_keys()
                || self.friends.has_keys()
                || self.studio.has_keys();
            self.step_inspector(context, typing && !self.inspector.is_up() || others);
            if self.runs.is_watching() && self.map_on {
                self.set_map(false);
            }
        }
        let typing = typing || self.has_layer_keys();
        // Whoever goes back to a saved game while they look at the world from outside is in
        // it without having stepped in.
        if self.play.is_none() && context.door() == DoorStands::Inside && context.status.is_some() {
            let heading_rad = self.camera.pose().heading_rad;
            self.begin_play(context, heading_rad);
            if let Some(play) = &mut self.play {
                play.notice = (context.session.notice.clone(), NOTICE_S);
            }
        }
        self.step_welcome(context);
        let list_open = self.play.is_some()
            && context
                .status
                .is_some_and(|status| !status.panel.is_empty());
        if Self::pressed(context.input, Key::Tab)
            && self.config.tour.is_some()
            && self.play.is_none()
        {
            self.touring = !self.touring;
        }
        if Self::pressed(context.input, Key::M) && !typing {
            self.set_map(!self.map_on);
        }
        if Self::pressed(context.input, Key::L) && !typing {
            self.labels_on = !self.labels_on;
        }
        let typing = self.step_survey(context, typing) || typing;
        self.step_pins(context, typing);
        if Self::pressed(context.input, Key::Z) && !typing && !list_open {
            self.leave_world(context);
        }
        if !context.session.board.is_empty()
            && self.menu.is_none()
            && let Some(number) = context.input.iter().find_map(|event| match event {
                InputEvent::Key { key, pressed: true } => crate::play::digit(*key),
                _ => None,
            })
        {
            context.choose_server(usize::from(number));
        }
        let place = self.camera.pose().position;
        let ground = self.terrain.as_ref().and_then(|terrain| {
            terrain.ground_under_m(place.latitude_rad, place.longitude_rad, place.height_m)
        });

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
        } else if self.play.is_some() && self.roam.is_flying() {
            // On the way to where the player has just stepped in.
            let sight = Sight {
                viewport: context.viewport,
                ground_m: &|latitude, longitude| {
                    self.terrain.as_ref()?.ground_height_m(latitude, longitude)
                },
                is_map: false,
            };
            self.roam
                .go_on(context.elapsed_seconds, &mut self.camera, &sight);
        } else if self.play.is_some() {
            // Until the server has put the player in the world the camera
            // waits where it started.
            if let Some(play) = &mut self.play {
                // Before the first sound is made, so that none is made here.
                play.sound.make_beside(context.ports, &mut self.inbox);
                Fineness::make_beside(context.ports.task.as_mut());
            }
            self.advance_play(context);
            self.watch_run(context.elapsed_seconds);
            self.watch_moment(context);
        } else if self.map_on {
            let left = self.step_roam(context, typing);
            self.advance_map(context, &left, ground);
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
                        | InputEvent::Pinch { .. }
                )
            }) || context.steering != crate::Steering::default();
            // The ground height read this frame comes from the tiles of the
            // frame before, so hold on for a few frames after the view has
            // loaded to pick up the finest ground.
            let loaded = self
                .settled_at
                .is_some_and(|frame| self.frames > frame + FRAMES_HELD_AFTER_LOADING);
            if steered || loaded {
                self.holding_start_height = false;
            }
            let left = self.step_roam(context, typing);
            if self.roam.is_flying() {
                self.holding_start_height = false;
            }
            if self.holding_start_height {
                let mut pose = self.camera.pose();
                pose.position.height_m = self.config.start.position.height_m;
                self.camera.set_pose(pose);
            }
            if self.menu.is_none() {
                self.camera.apply_input(&left);
                self.camera.steer(context.steering);
            }
            self.camera.advance(context.elapsed_seconds, ground);
        }
        if self.play.as_ref().is_none_or(|play| play.photo.is_none()) {
            let chosen = context.settings.view_deg;
            let chosen_rad = (chosen != Settings::default().view_deg)
                .then(|| (f64::from(chosen).to_radians(), 0.0));
            let is_scope = self.scope.1 && self.play.is_some();
            let of_shot = self.studio.lens_rad().map(|lens_rad| (lens_rad, 0.0));
            self.camera.set_lens(
                of_shot
                    .or(is_scope.then_some((SCOPE_LENS_RAD, 0.0)))
                    .or(chosen_rad),
            );
        }
        let points = self.map_on
            || self.menu.is_some()
            || self.has_layer_keys()
            || !context.session.board.is_empty()
            || context
                .status
                .is_some_and(|status| !status.panel.is_empty());
        if let Some(play) = &mut self.play {
            let free = context.settings.mouse_looks
                && context.device == Device::Keyboard
                && !points
                && !play.controls.is_typing()
                && play.photo.is_none();
            play.controls.free_pointer(free);
            if self.hints.is_past(&play.notice.0, context.status) {
                play.notice = (String::new(), 0.0);
            }
            let is_shown_how = self.welcome.is_guiding(context)
                && context
                    .status
                    .is_some_and(|status| self.welcome.shows_how(context, status.activity));
            let quiet = play.notice.1 > 0.0 || play.guide.is_some() || points || is_shown_how;
            let wide_px = context.viewport.width_px as f32 / context.viewport.scale_factor.max(0.1);
            let interpreter = &self.interpreter;
            self.hints.step(context, quiet, &|line| {
                let mut line = line.to_owned();
                interpreter.turn(&mut line);
                Hud::told_fits(&line, wide_px)
            });
        }
        let looking = match &self.play {
            Some(play) => play
                .photo
                .as_ref()
                .map(Photo::is_looking)
                .or(self.builder.is_looking())
                .or(self.runs.is_looking())
                .or(self.studio.is_looking())
                .unwrap_or(play.controls.is_looking()),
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
            let power = context.health.vitals().power;
            let charge = power
                .running_down()
                .filter(|_| context.settings.spares_battery);
            self.governor.frame(context.real_seconds)
                * self.saver.frame(charge, context.real_seconds)
        } else {
            1.0
        };
        self.set_sharpness(context, error_scale);
        // Detail far off goes first, then some of the dots, then the shadows, which come back when
        // there is time to spare again.
        if self.governor.scale() > NO_SHADOWS_FROM_SCALE {
            self.no_shadows_s = SHADOWS_BACK_AFTER_S;
        } else if self.governor.scale() <= 1.0 {
            self.no_shadows_s = (self.no_shadows_s - context.elapsed_seconds).max(0.0);
        }
        // From higher over the ground than they reach there is nothing for
        // them to fall on.
        let above_m = Geodetic::from_ecef(self.camera.eye()).height_m - ground.unwrap_or(0.0);
        let out_of_reach = above_m > self.shadows_to_m + TALL_M;
        let shadows_to_m = if self.no_shadows_s > 0.0 || out_of_reach {
            0.0
        } else {
            self.shadows_to_m
        };
        self.sky.set_shadows(shadows_to_m);
        let view = self.camera.view(context.viewport);
        self.step_season(context);
        self.inbox.collect(context.ports, context.elapsed_seconds);
        self.pace = pace_after(self.pace, context.elapsed_seconds);
        let openings = self.surprises.openings(context.snapshot);
        if let Some(built) = &mut self.built {
            built.set_openings(&openings);
        }
        if let Some(terrain) = &mut self.terrain {
            terrain.set_openings(&openings);
            terrain.set_pace(self.pace);
            // Whoever is in the world sees it as it is.
            let style = self.roam.style();
            terrain.set_style(if self.play.is_none() {
                style
            } else {
                MapStyle::Satellite
            });
        }
        if let Some(built) = &mut self.built {
            built.set_pace(self.pace);
        }
        self.show_atlas(context, above_m);
        self.share_memory(context);
        self.sea_level_m = self.tide_level_m(context);
        let sea_level_m = self.sea_level_m;
        if let Some(terrain) = &mut self.terrain {
            context.ports.timed("client.terrain", |ports| {
                terrain.set_tide(ports.render.as_mut(), sea_level_m);
                terrain.update(ports, &mut self.inbox, &view, error_scale);
            });
            let stats = terrain.stats();
            let telemetry = &mut context.ports.telemetry;
            telemetry.gauge("terrain.tiles_shown", stats.shown as f64);
            telemetry.gauge("terrain.tiles_waiting", stats.waiting as f64);
            telemetry.gauge("terrain.megabytes", stats.bytes as f64 / 1_048_576.0);
        }
        if let Some(built) = &mut self.built {
            let mods = &context.session.mods;
            if self.map_changes != Some((mods.count, mods.up_count)) {
                self.map_changes = Some((mods.count, mods.up_count));
                built.change(mods.map_changes());
            }
            if self.damage_shown != Some(context.damage.1) {
                self.damage_shown = Some(context.damage.1);
                let redrawn = built.show_damage(context.ports.render.as_mut(), context.damage.0);
                if redrawn > 0 {
                    context.ports.telemetry.log(
                        Severity::Info,
                        "earth_viewer",
                        &format!(
                            "{} things in the world are not as built; {redrawn} tiles drawn again",
                            context.damage.0.len()
                        ),
                    );
                }
            }
            let session = context.session;
            let _ = built.show_grove((&session.grove, session.grove_count));
            context.ports.timed("client.built", |ports| {
                built.update(ports, &mut self.inbox, &view, error_scale);
            });
            let stats = built.stats();
            let telemetry = &mut context.ports.telemetry;
            telemetry.gauge("built.tiles_shown", stats.shown as f64);
            telemetry.gauge("built.tiles_waiting", stats.waiting as f64);
            telemetry.gauge("built.megabytes", stats.bytes as f64 / 1_048_576.0);
        }
        self.watch_the_source(context);
        if !self.announced_settled && self.is_settled() {
            self.announced_settled = true;
            self.settled_at = Some(self.frames);
            self.log_what_weighs_most(context);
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
        let span = context.ports.telemetry.begin_span("client.interface");
        if let Some(play) = &mut self.play {
            let most_px = if is_small_upright(context.viewport) {
                crate::play::MAP_UPRIGHT_PX
            } else {
                u32::MAX
            };
            let text_scale = context.settings.text_scale(context.viewport);
            play.hud.fit(text_scale, most_px);
            play.hud.set_easy_colors(context.settings.easy_colors);
            play.hud.set_past(self.studio.is_showing());
            play.controls
                .know_arabic(context.settings.language == crate::settings::Language::Arabic);
            play.hud.set_crowded(Hud::is_crowded(
                !context.on_screen.is_empty(),
                context.viewport,
            ));
        }
        self.credits_aside = false;
        let picturing = self.play.as_ref().and_then(|play| play.photo.as_ref());
        self.interpreter
            .speak(context.settings.language, &context.settings.books);
        let interface = if let Some(photo) = picturing {
            let place = self.camera.pose().position;
            let hour = context.status.map_or(0.0, |status| {
                Hud::hour(status, place.longitude_rad.to_degrees()) + photo.hours
            });
            let mut widgets: Vec<PlacedWidget> =
                self.credits(context.viewport).into_iter().collect();
            widgets.extend(photo.widgets(
                hour,
                context.world_can_wait(),
                context.device,
                &context.settings.keys,
            ));
            if !photo.is_taking() {
                widgets.extend_from_slice(context.on_screen);
            }
            self.interpreter.reword(widgets.iter_mut());
            self.break_words(&mut widgets, context.viewport);
            context.leave_room_below(self.credits_px(context.viewport));
            UiFrame {
                widgets,
                ..UiFrame::default()
            }
        } else if self.builder.is_flying()
            && !self.builder.is_up()
            && !self.map_on
            && self.menu.is_none()
            && !(self.play.as_ref()).is_some_and(|play| play.controls.is_typing())
        {
            let mut widgets: Vec<PlacedWidget> =
                self.credits(context.viewport).into_iter().collect();
            widgets.extend(self.builder.widgets(
                context.device,
                &context.settings.keys,
                context.viewport,
                &|line| self.interpreter.turn(line),
            ));
            widgets.extend_from_slice(context.on_screen);
            self.interpreter.reword(widgets.iter_mut());
            self.break_words(&mut widgets, context.viewport);
            context.leave_room_below(self.credits_px(context.viewport));
            UiFrame {
                widgets,
                ..UiFrame::default()
            }
        } else if self.studio.is_bare() {
            let mut widgets: Vec<PlacedWidget> =
                self.credits(context.viewport).into_iter().collect();
            widgets.extend(self.studio.bare_widgets(context));
            self.interpreter.reword(widgets.iter_mut());
            self.break_words(&mut widgets, context.viewport);
            context.leave_room_below(self.credits_px(context.viewport));
            UiFrame {
                widgets,
                ..UiFrame::default()
            }
        } else {
            self.units = context.settings.units;
            let text_scale = context.settings.text_scale(context.viewport);
            // The settings are drawn like any other list, in place of one.
            let list = match &self.menu {
                Some(menu) => Some(menu.lines(context.settings)),
                None => self
                    .runs
                    .list(context)
                    .or_else(|| self.maker.list(context))
                    .or_else(|| self.builder.list(context))
                    .or_else(|| self.inspector.list())
                    .or_else(|| self.studio.list(context))
                    .or_else(|| self.friends.list(context))
                    .or_else(|| self.survey.is_open().then(|| self.survey.lines(&self.pins)))
                    .or_else(|| self.roam.almanac().filter(|_| self.play.is_none())),
            };
            let settings = list.map(|mut lines| {
                if let Some(line) = context.at_line.and_then(|line| lines.get_mut(line)) {
                    line.insert_str(0, "> ");
                }
                if let Some(line) = lines.get_mut(1).filter(|_| context.device == Device::Touch)
                    && line == BY_NUMBER
                {
                    TAP_ONE.clone_into(line);
                }
                for line in &mut lines {
                    self.interpreter.turn(line);
                }
                lines
            });
            let first_step = self.welcome.told(context);
            if let Some(told) = &first_step {
                context.show_task(told);
            }
            // The button for it is there only while it is of use.
            let on_screen = (context.device == Device::Touch).then(|| "Hold".to_owned());
            let inspect_key = context.name_of(Key::Backquote).or(on_screen);
            let set_aside = context
                .status
                .zip(settings.as_ref())
                .map(|(status, lines)| PlayerStatus {
                    panel: lines.clone(),
                    prompt: String::new(),
                    ..status.clone()
                })
                .or_else(|| self.runs.told(context))
                .or_else(|| {
                    let typed = (self.play.as_ref()).and_then(|play| play.controls.commanding());
                    let told = self.inspector.told(
                        context.status?,
                        typed,
                        inspect_key.as_deref(),
                        context.device != Device::Keyboard,
                    );
                    told.map(|mut status| {
                        for line in &mut status.panel {
                            self.interpreter.turn(line);
                        }
                        status
                    })
                })
                .or(first_step);
            let list_open = settings.is_some()
                || context
                    .status
                    .is_some_and(|status| !status.panel.is_empty());
            // So does the board of letters, which they would show through.
            let is_spelling =
                (self.play.as_ref()).is_some_and(|play| play.controls.spelling().is_some());
            self.credits_aside = (list_open || is_spelling)
                && Hud::is_crowded(!context.on_screen.is_empty(), context.viewport);
            if let Some(play) = &mut self.play
                && (context.status).is_some_and(|told| told.activity == PlayerActivity::Driving)
            {
                let names = context.names_that_differ([Key::Comma, Key::Period]);
                play.sound.call_dial_keys(names);
            }
            let (mut widgets, mut own) = self.interface(
                &view,
                context.viewport,
                place.height_m - ground.unwrap_or(0.0),
                set_aside.as_ref().or(context.status),
                context.session,
                context.snapshot,
            );
            let is_listing = self.survey.is_open() || self.roam.is_busy() || self.menu.is_some();
            if self.play.is_none() && is_listing {
                // Names would stand among the lines of a list.
                let clear_px = LIST_WIDE_PX * text_scale;
                widgets.retain(|name| covers(name).is_none_or(|[left, ..]| left > clear_px));
            }
            if self.play.is_none()
                && let Some(lines) = settings.or_else(|| self.roam_list())
            {
                let mut hud = Hud::new();
                hud.set_crowded(Hud::is_crowded(
                    !context.on_screen.is_empty(),
                    context.viewport,
                ));
                own.extend(hud.list_widgets(&lines));
            }
            Hud::enlarge(&mut own, text_scale);
            let credits_px = self.credits_px(context.viewport);
            context.leave_room_below(credits_px);
            Hud::clear_credits(&mut own, credits_px, text_scale);
            let logical = context.viewport.scale_factor.max(0.1);
            let room_px = [context.viewport.width_px, context.viewport.height_px];
            let [wide_px, high_px] = room_px.map(|side| side as f32 / logical);
            if let Some(play) = &self.play {
                let list_lines = set_aside
                    .as_ref()
                    .or(context.status)
                    .map_or(0, |status| status.panel.len());
                if !context.on_screen.is_empty() {
                    Hud::fit_phone(&mut own, wide_px, list_lines > 0);
                }
                play.hud.fit_task(&mut own, wide_px, text_scale, list_lines);
            }
            Hud::fit_lines(&mut own, (wide_px, high_px));
            Hud::clear_bars(&mut own, wide_px, text_scale);
            if is_spelling && !context.on_screen.is_empty() {
                let board_px = taken_by(context.on_screen, None)
                    .iter()
                    .map(|[_, top, ..]| *top)
                    .fold(high_px, f32::min);
                Hud::leave_to_board(&mut own, board_px);
            }
            if context.on_screen.is_empty() {
                Hud::break_lines(&mut own, (wide_px, high_px));
                Hud::clear_task(&mut own, wide_px);
            } else {
                // First what is at the sides, which what is in the middle keeps clear of.
                let mirrored = context.settings.touch.left_handed.then_some(wide_px);
                let buttons = taken_by(context.on_screen, mirrored);
                if !is_spelling {
                    Hud::clear_left(&mut own, &buttons, list_open);
                }
                Hud::clear_task(&mut own, wide_px);
                Hud::clear_top_buttons(&mut own, &buttons, wide_px);
                Hud::clear_buttons(&mut own, &buttons, (wide_px, high_px), text_scale);
            }
            Hud::clear_talk(&mut own, wide_px);
            // On a touch screen it goes by the hand, for the buttons are in the way.
            let turned_round = if context.on_screen.is_empty() {
                context.settings.language.is_from_the_right()
            } else {
                context.settings.touch.left_handed
            };
            if turned_round {
                Hud::mirror(&mut own, text_scale - 1.0);
            }
            let told = own.iter().chain(context.on_screen);
            super::pins::clear_of_told(&mut widgets, told, (wide_px, high_px));
            widgets.append(&mut own);
            widgets.extend(self.inspector.widget());
            widgets.extend(self.over_the_middle(
                context.status,
                context.settings.steady,
                &view,
                (high_px, text_scale),
            ));
            let mut interface = UiFrame {
                widgets,
                enlarged: text_scale - 1.0,
                backing: if context.settings.contrast {
                    TEXT_BACKING
                } else {
                    TEXT_SHADE
                },
            };
            interface.widgets.extend(self.studio.beside(context));
            self.show_speed(context, &mut interface.widgets);
            interface.widgets.extend_from_slice(context.on_screen);
            interface
        };
        let _ = context.ports.ui.submit(interface);
        context.ports.telemetry.end_span(span);
        // What follows is told apart for whoever looks at how fast the game is.
        let mut part = None;
        context.ports.next_span(&mut part, "view.sky");
        let sea = self.sea(context);
        context.ports.render.set_sea(sea);
        self.under_sea_m = self.depth_of_eye_m(&sea);
        self.sky.set_under_sea(self.under_sea_m);
        self.sky.set_deep(self.drains.holds(self.camera.eye()));
        self.sky.set_roofed(self.indoors(self.camera.eye()));
        let shade = self
            .sky
            .toward()
            .filter(|_| self.under_sea_m.is_none())
            .and_then(|toward| {
                let (eye, elapsed) = (self.camera.eye(), context.elapsed_seconds);
                self.clouds.shade(context.ports, eye, toward, elapsed)
            });
        self.sky.set_shade(shade);
        self.strike(context);
        self.waver(context);
        let light = self
            .sky
            .update(context.ports, self.camera.eye(), context.elapsed_seconds);
        self.sun_rad = light.sun_elevation_rad;
        self.dapples = deep::dapples(&light);
        let by_light_rad = light.sun_by_light_rad();
        self.by_light_rad = by_light_rad;
        self.draw_heavens(context, &light);
        self.show_airliners(context, &light);
        self.show_voyages(context, &sea);
        // Nothing of the sky is seen from under the water.
        context.ports.next_span(&mut part, "view.plants");
        self.grow_plants(context);
        context.ports.next_span(&mut part, "view.life");
        self.show_small_life(context, self.camera.eye(), by_light_rad);
        context.ports.next_span(&mut part, "view.effects");
        self.shade_under_things(context, self.camera.eye());
        context.ports.next_span(&mut part, "view.sky");
        let weather = self.sky.weather().filter(|_| self.under_sea_m.is_none());
        let (eye, elapsed) = (self.camera.eye(), context.elapsed_seconds);
        // The deck off the sea is drawn where it is, and the other clouds over it.
        let coast_m = self.low_deck.coast_m(eye);
        let over = weather.map(|weather| over_low_cloud(weather, coast_m, eye));
        self.clouds
            .update(context.ports, eye, elapsed, over.as_ref(), &light);
        self.low_deck
            .update(context.ports, eye, elapsed, weather, &light);
        let world_s = self.sky.time().unix_seconds;
        // Whoever looks at a map, or has asked for clear weather, wants to see the ground.
        let is_clear = weather.is_some_and(|weather| weather.cloud_cover < CLEAR_COVER);
        let is_photo = !self.map_on && self.roam.style() == MapStyle::Satellite;
        self.globe_clouds.update(
            (context.ports, &mut self.inbox),
            Geodetic::from_ecef(eye),
            world_s,
            is_photo && !is_clear,
        );
        self.curtains
            .update(context.ports, eye, world_s, weather, &light);
        let (toward, flash) = (self.sky.toward(), self.bolts.flash());
        self.towers.update(
            context.ports,
            eye,
            world_s,
            weather,
            (&light, toward, flash),
        );
        let telemetry = &mut context.ports.telemetry;
        telemetry.gauge("sky.towers", self.towers.count() as f64);
        telemetry.gauge("sky.tower_m", self.towers.tallest_m());
        let cloud = weather.map(|weather| weather.cloud_cover);
        let time = self.sky.time();
        self.wisps
            .update(context.ports, &mut self.inbox, eye, time, cloud, &light);
        let falling = weather.filter(|_| !self.in_tunnel(eye));
        self.rain.update(context.ports, eye, elapsed, falling);
        let seconds = context.play_seconds().unwrap_or(self.viewed_seconds);
        let hail = falling.map_or(0.0, |weather| weather.hail(seconds));
        self.hail
            .update_hail(context.ports, eye, elapsed, (hail, falling));
        let (terrain, built) = (self.terrain.as_ref(), self.built.as_ref());
        let lies_m = |latitude, longitude| {
            let ground_m = terrain?.ground_height_m(latitude, longitude)?;
            let at = Geodetic::new(latitude, longitude, ground_m).to_ecef();
            Some(ground_m + built.map_or(0.0, |built| built.laid_at_m(at)))
        };
        // Under a roof there is none on the floor.
        let on_ground = if self.indoors(eye) { 0.0 } else { hail };
        self.hailstones
            .update(context.ports, eye, seconds, on_ground, &lies_m);
        let telemetry = &mut context.ports.telemetry;
        telemetry.gauge("sky.hail", hail);
        telemetry.gauge("sky.hailstones", self.hailstones.count() as f64);
        self.rainbow.update(context.ports, eye, &light, weather);
        context
            .ports
            .telemetry
            .gauge("sky.rainbow", f64::from(self.rainbow.shows()));
        let curtains = self.curtains.count() as f64;
        context.ports.telemetry.gauge("sky.curtains", curtains);
        let glow = context.status.map_or(0.0, |status| status.sea_glow);
        self.runs.draw(context, eye, elapsed);
        let (terrain, built) = (self.terrain.as_ref(), self.built.as_ref());
        let sea_m = self.sea_level_m;
        let site = Site {
            ground_m: &|latitude, longitude| terrain?.ground_height_m(latitude, longitude),
            wall_m: &|from, to| built?.wall_between(from, to),
            top_m: &|at| built?.flat_top_under(at.latitude_rad, at.longitude_rad, at.height_m),
            own: &|eye, along, far_m| built?.own_along(eye, along, (far_m, sea_m)),
            stands: &|added| built.is_some_and(|built| built.has_added(added)),
        };
        self.builder.draw(context, eye, elapsed, &site);
        self.maker
            .draw(context, eye, elapsed, &|latitude_rad, longitude_rad| {
                terrain?.ground_height_m(latitude_rad, longitude_rad)
            });
        context.ports.next_span(&mut part, "view.sea");
        self.wakes.update(
            context.ports,
            (context.snapshot, self.voyages.hulls()),
            eye,
            (&sea, self.sea_level_m, glow),
            elapsed,
        );
        self.glow.update(context.ports, context.snapshot, eye, glow);
        self.signals.update(context.ports, context.snapshot, eye);
        let run = context.status.map_or(0.0, |status| status.grunion);
        let laws = context.session.sea;
        if let Some(terrain) = &self.terrain {
            let ground_m = |latitude, longitude| terrain.ground_height_m(latitude, longitude);
            self.grunion.update(
                context.ports,
                eye,
                (f64::from(run), self.sea_level_m),
                sea.seconds,
                &ground_m,
            );
            let tide = laws.tide.at_julian_day(self.sky.time().julian_day());
            self.kelp.update(
                context.ports,
                eye,
                (&sea, self.sea_level_m),
                laws.stream.runs(&tide),
                &ground_m,
            );
            let now_at_sea = SeaNow {
                laws: &laws,
                sea: &sea,
                level_m: self.sea_level_m,
                tide,
                sun_rad: self.sun_rad,
            };
            self.rips
                .update(context.ports, eye, &now_at_sea, elapsed, &ground_m);
            let (rips, signs) = self.rips.count();
            let telemetry = &mut context.ports.telemetry;
            telemetry.gauge("sea.rips", rips as f64);
            telemetry.gauge("sea.rip_signs", signs as f64);
            let now = (sea.seconds, self.sea_level_m);
            self.seabed.update(context.ports, eye, now, &ground_m);
            let stream = laws.stream.runs(&tide);
            let level_m = self.sea_level_m;
            self.eelgrass
                .update(context.ports, eye, level_m, stream, &ground_m);
            let season = self.flora.day_of_year();
            let divers = bay::divers(context.snapshot, eye);
            self.bay
                .update(context.ports, eye, (now, season), &divers, &ground_m);
            let seconds = context.play_seconds().unwrap_or(self.viewed_seconds);
            self.shoals.update(
                context.ports,
                eye,
                seconds,
                (&sea, self.sea_level_m),
                &ground_m,
            );
            let drawn_m = terrain.drawn_height_m();
            let near = crawlers::who_is_near(context.snapshot, eye);
            self.crawlers
                .update(context.ports, eye, now, &near, &drawn_m);
            let rock = |within_m| terrain.rock_pieces_near(eye, within_m);
            self.tide_pools
                .update(context.ports, eye, now, &near, &rock);
            let now = (sea.seconds, self.sea_level_m, f64::from(sea.swell_m));
            self.swash
                .update(context.ports, context.snapshot, eye, now, &drawn_m);
            if let Some(waves) = self.swash.at_sea() {
                let day = self.sky.time().julian_day();
                let mut before = self.tide_before.borrow_mut();
                let high_m = before.highest_m(&TideRules::default(), day);
                let now = (sea.seconds, high_m.max(self.sea_level_m));
                self.wrack.update(context.ports, eye, now, &waves, &drawn_m);
            }
            if let (Some(weather), Some(status)) = (self.sky.weather(), context.status) {
                let longitude_deg = Geodetic::from_ecef(eye).longitude_rad.to_degrees();
                let local_hours = status.world_seconds / 3_600.0 + longitude_deg / 15.0;
                let day = BeachDay {
                    hour: local_hours.rem_euclid(24.0),
                    day: (local_hours / 24.0).floor() as i64,
                    air_c: weather.temperature_c,
                    rain_mm_h: weather.rain_mm_h,
                    wind_m_s: hypot(weather.wind_east_m_s, weather.wind_north_m_s),
                    flood_m: self.flood_m(),
                };
                let built = self.built.as_ref();
                let fine_m = |latitude, longitude| {
                    let is_fine =
                        terrain.level_at(latitude, longitude) >= Some(bathers::GROUND_FROM_LEVEL);
                    is_fine.then(|| ground_m(latitude, longitude)).flatten()
                };
                self.bathers.make_room(context.snapshot);
                self.bathers.update(context.ports, eye, day, built, &fine_m);
                let water = Water {
                    sea: &sea,
                    level_m: self.sea_level_m,
                    surf: &context.session.sea.surf,
                };
                self.swimmers.update(
                    context.ports,
                    context.snapshot,
                    eye,
                    (day, water),
                    built,
                    &fine_m,
                );
                self.kites.update(
                    context.ports,
                    eye,
                    &self.bathers.fliers(),
                    self.wind_m_s(),
                    sea.seconds,
                );
            }
            let telemetry = &mut context.ports.telemetry;
            telemetry.gauge("beach.groups", self.bathers.count() as f64);
            let (swimmers, surfers) = self.swimmers.count();
            telemetry.gauge("sea.swimmers", (swimmers - surfers) as f64);
            telemetry.gauge("sea.surfers", surfers as f64);
            telemetry.gauge("sea.surfers_riding", self.swimmers.riding() as f64);
            telemetry.gauge("beach.kites", self.kites.count() as f64);
            telemetry.gauge("sea.kelp", self.kelp.count() as f64);
            telemetry.gauge("sea.wrack", self.wrack.count() as f64);
            telemetry.gauge("sea.swash", self.swash.count() as f64);
            telemetry.gauge("sea.eelgrass", self.eelgrass.count() as f64);
            telemetry.gauge("sea.floor", self.seabed.count() as f64);
            telemetry.gauge("sea.crawlers", self.crawlers.count() as f64);
            telemetry.gauge("sea.on_rocks", self.tide_pools.count() as f64);
            telemetry.gauge("sea.fish", self.bay.count() as f64);
            telemetry.gauge("sea.shoals", self.shoals.count() as f64);
            telemetry.gauge("sea.grunion", self.grunion.count() as f64);
        }
        context.ports.next_span(&mut part, "view.effects");
        if let Some(from) = self.config.fireworks_from {
            let is_seen = self.under_sea_m.is_none() && !context.settings.calm_lights;
            let on = context
                .status
                .filter(|status| status.has_fireworks && is_seen)
                .map(|status| status.fireworks_of);
            let seconds = context.play_seconds().unwrap_or(self.viewed_seconds);
            self.sparks.update(context.ports, from, on, eye, seconds);
            context
                .ports
                .telemetry
                .gauge("sky.fireworks", self.sparks.count() as f64);
        }
        let calm = context.settings.calm_lights;
        self.beacons.update(
            context.ports,
            context.snapshot,
            eye,
            (self.viewed_seconds, calm),
        );
        self.spouts
            .update(context.ports, context.snapshot, eye, elapsed);
        let mut fires = self
            .built
            .as_ref()
            .map(BuiltLayer::fires)
            .unwrap_or_default();
        fires.extend(context.snapshot.entities.iter().filter_map(|entity| {
            let Appearance::Figure {
                kind, size, dents, ..
            } = entity.appearance
            else {
                return None;
            };
            let mut crown = entity.transform.translation;
            if kind == StandIn::OpenHood
                || (kind == StandIn::Car && dents.sides()[0] == Dents::WORST)
            {
                let bonnet = Vec3::new(0.0, size.y * BONNET.0, -size.z * BONNET.1);
                crown += entity.transform.rotation.rotate(bonnet).as_dvec3();
                return Some(Fire {
                    burns: Burns::Engine,
                    crown,
                    radius_m: 1.0,
                });
            }
            Some(Fire {
                burns: match kind {
                    StandIn::GasLeak => Burns::Unlit,
                    StandIn::GasFlame => Burns::Gas,
                    StandIn::CarFire => {
                        // Over the engine, and out of the cabin behind it once it has grown.
                        let radius_m = size.y / CAR_FLAMES;
                        let back = Vec3::new(0.0, 0.0, radius_m * 0.8);
                        let up = LocalFrame::at_ecef(crown).up * ENGINE_UP_M;
                        crown += up + entity.transform.rotation.rotate(back).as_dvec3();
                        return Some(Fire {
                            burns: Burns::Car,
                            crown,
                            radius_m,
                        });
                    }
                    _ => return None,
                },
                crown,
                radius_m: size.y / 3.0,
            })
        }));
        if let (Some(status), Some(built)) = (context.status, &self.built) {
            let longitude_deg = Geodetic::from_ecef(eye).longitude_rad.to_degrees();
            let local_hours = status.world_seconds / 3_600.0 + longitude_deg / 15.0;
            let rain_mm_h = weather.map_or(0.0, |weather| weather.rain_mm_h);
            let hot = (built.grills_near(eye, grills::COOKING_WITHIN_M).into_iter())
                .filter(|at| grills::is_hot(*at, local_hours, rain_mm_h));
            let hot: Vec<Fire> = hot.map(grills::over_grill).collect();
            self.hot_grills = hot.iter().map(|fire| fire.crown).collect();
            fires.extend(hot);
            fires.extend(grills::over_trucks(context.snapshot, eye));
        }
        for noise in context.noises {
            if noise.kind == NoiseKind::Blast {
                self.flames
                    .goes_off(noise.at, noise.energy_j, self.viewed_seconds);
            }
        }
        self.plumes = plumes_over(&fires, eye, self.sky.weather());
        self.flames.update(
            context.ports,
            &fires,
            eye,
            (self.viewed_seconds, calm),
            weather,
            by_light_rad,
        );
        context
            .ports
            .telemetry
            .gauge("fire.blasts", self.flames.fireballs() as f64);
        let supply = &context.session.supply;
        let mut sprays: Vec<(DVec3, Spray)> = self
            .sprinklers_near(context.status, eye)
            .into_iter()
            .filter(|at| supply.has_water_at(Geodetic::from_ecef(*at)))
            .map(|at| (at, Spray::Sprinkler))
            .collect();
        if let Some(terrain) = &self.terrain {
            let near = terrain.fountains_near(eye, FOUNTAIN_SEEN_M).into_iter();
            let near = near.filter(|(at, _)| runs_at(supply, *at));
            sprays.extend(near.map(|(at, room_m)| (at, Spray::Fountain(room_m))));
        }
        self.hoses.update(
            context.ports,
            (context.snapshot, &sprays),
            eye,
            self.viewed_seconds,
            by_light_rad,
        );
        let driven = context
            .status
            .filter(|status| {
                matches!(
                    status.activity,
                    PlayerActivity::Driving | PlayerActivity::Riding | PlayerActivity::Passenger
                )
            })
            .and_then(|status| status.follow);
        if let Some(terrain) = &self.terrain {
            let underfoot = self
                .play
                .as_ref()
                .map_or(Underfoot::Paving, |play| play.surroundings.underfoot());
            let near_m = Geodetic::from_ecef(eye).height_m;
            let ground_m =
                |latitude, longitude| terrain.ground_under_m(latitude, longitude, near_m);
            for noise in context.noises {
                if noise.kind == NoiseKind::Blast {
                    self.marks
                        .goes_off(noise.at, f64::from(noise.energy_j), &ground_m);
                }
            }
            let burning = fires.iter().filter_map(|fire| {
                let reach_m = f64::from(fire.radius_m);
                matches!(fire.burns, Burns::Tree | Burns::Gas | Burns::Car)
                    .then_some((fire.crown, reach_m))
            });
            self.marks.burn(burning, eye, &ground_m);
            let shore = self
                .swash
                .waves()
                .map(|waves| (waves, sea.seconds, self.sea_level_m));
            self.marks.update(
                context.ports,
                (context.status, context.snapshot),
                (underfoot, eye, shore),
                elapsed,
                (&ground_m, &|at| {
                    self.built.as_ref().is_some_and(|built| built.is_paved(at))
                }),
            );
            self.lawn
                .trodden
                .update(context.snapshot, eye, elapsed, &ground_m);
            self.lawn.show_trodden(context.ports.render.as_mut());
            self.puddles.update(
                context.ports,
                eye,
                elapsed,
                weather.map_or((0.0, 0.0, light.haze_color), |now| {
                    (now.wetness, now.rain_mm_h, light.haze_color)
                }),
                (
                    // The road under a hill is no reason for a puddle on the hill.
                    &|latitude, longitude| {
                        let deep = Geodetic::new(latitude, longitude, f64::NEG_INFINITY);
                        let is_over = terrain.is_in_tunnel(deep);
                        let height_m = terrain.ground_height_m(latitude, longitude);
                        height_m.filter(|_| !is_over)
                    },
                    &|at| self.built.as_ref().is_some_and(|built| built.is_paved(at)),
                ),
            );
            let place = Geodetic::from_ecef(eye);
            let over_m = terrain
                .ground_height_m(place.latitude_rad, place.longitude_rad)
                .map_or(f64::MAX, |ground| place.height_m - ground);
            self.runoff.update(
                context.ports,
                (eye, over_m),
                elapsed,
                weather.map_or(0.0, |now| now.rain_mm_h),
                || {
                    let near = GeoRect::around(place, runoff::SEEN_M);
                    let built = self.built.iter();
                    built.flat_map(move |built| built.roads_around(near))
                },
                || {
                    let near = GeoRect::around(place, runoff::SEEN_M);
                    let built = self.built.iter();
                    let holes = built.flat_map(move |built| built.potholes_around(near));
                    holes.copied().collect()
                },
            );
            context
                .ports
                .telemetry
                .gauge("gutters run", self.runoff.much());
            let wetness = weather.map_or(0.0, |now| now.wetness);
            if let Some(terrain) = &mut self.terrain {
                terrain.dampen(context.ports.render.as_mut(), wetness);
            }
            if let Some(built) = &mut self.built {
                built.wet_streets(context.ports.render.as_mut(), wetness);
            }
            let puddles = self.puddles.count() as f64;
            context.ports.telemetry.gauge("puddles", puddles);
        }
        self.dust.comes_down(context.noises);
        self.dust.update(
            context.ports,
            (context.status, context.snapshot),
            eye,
            elapsed,
            lit(by_light_rad),
        );
        self.headlights.update(
            context.ports,
            context.snapshot,
            eye,
            self.viewed_seconds,
            driven,
            Outside {
                sun_rad: by_light_rad,
                rain_mm_h: weather.map_or(0.0, |weather| weather.rain_mm_h),
                signals: context
                    .status
                    .map_or(&[], |status| status.signals.as_slice()),
            },
        );
        self.blow(context, eye, lit(by_light_rad));
        self.show_waterspouts(context, eye, light.haze_color);
        let wheels = self.wheel_states(context);
        let seconds = context.play_seconds();
        self.wheels
            .update(context.ports, eye, &wheels, by_light_rad);
        let supply = context.session.supply.clone();
        let power = supply.has_power_at(Geodetic::from_ecef(eye));
        self.viewed_seconds += elapsed;
        let moment = Moment {
            eye,
            seconds: seconds.unwrap_or(self.viewed_seconds),
            sun_rad: by_light_rad,
            powered: !supply.is_all_dark,
        };
        self.landmarks.show_supply(&supply);
        self.landmarks
            .take_mods(context.ports, &context.session.mods);
        self.landmarks.show_damage(context.damage);
        self.skins.update(
            context.ports,
            &mut self.inbox,
            &context.session.mods,
            &mut self.landmarks,
            &moment,
        );
        let wanted = context.take_wanted_characters();
        let mods = &context.session.mods;
        let made = (self.characters).update(context.ports, &mut self.inbox, mods, wanted);
        context.give_characters(made);
        self.landmarks.update(context.ports, &moment);
        let (shown, failed) = self.skins.count();
        let telemetry = &mut context.ports.telemetry;
        telemetry.gauge("mods.files_shown", shown as f64);
        telemetry.gauge("mods.files_failed", failed as f64);
        // They are drawn with the next frame, and are to be on their ride then.
        let next = Moment {
            seconds: moment.seconds + elapsed,
            ..moment
        };
        let share = context.status.map_or(0.0, |status| {
            let longitude_deg = Geodetic::from_ecef(eye).longitude_rad.to_degrees();
            let local_hours = status.world_seconds / 3_600.0 + longitude_deg / 15.0;
            riders_share(local_hours.rem_euclid(24.0))
        });
        let mut riders = self.landmarks.riders(&next, share);
        riders.extend(self.wheels.people(eye, &wheels));
        context.also_show(riders);
        let air = Air {
            wind_m_s: self.wind_m_s(),
            waves_m: context.status.map_or(0.0, |status| {
                // Waves that make strong rips count as the higher ones they are as bad as.
                let laws = &context.session.sea;
                let tide = laws.tide.at_julian_day(self.sky.time().julian_day());
                let waves_m = f64::from(status.wave_height_m);
                (waves_m * laws.rips.times(&tide).max(1.0)) as f32
            }),
            is_sea_unsafe: bathers::is_sea_unsafe(self.flood_m()),
            sun_rad: by_light_rad as f32,
            seconds: self.viewed_seconds,
        };
        let poles = || {
            self.built.as_ref().map_or(Vec::new(), |built| {
                built.flagpoles_near(Geodetic::from_ecef(eye), FLAGS_WITHIN_M)
            })
        };
        self.flags
            .update(context.ports, eye, self.landmarks.placed(), poles, &air);
        let flying = self.flags.count() as f64;
        context.ports.telemetry.gauge("flags", flying);
        let is_hidden = self.menu.is_some() || self.has_layer_keys();
        if let Some(play) = &mut self.play {
            play.aim
                .draw(context.ports, eye, is_hidden || play.photo.is_some());
            let is_framed = context
                .settings
                .framing
                .is_on(context.settings.first_steps.is_on());
            let offered = context
                .status
                .filter(|status| is_framed && status.panel.is_empty())
                .filter(|_| !is_hidden && play.photo.is_none() && !self.map_on)
                .and_then(|status| status.offered);
            // What is looked at comes before what can be used, and is framed in any case.
            let offered = (self.inspector.mark().filter(|_| !self.map_on)).or(offered);
            let things = &context.snapshot.entities;
            play.outlines.draw(
                context.ports,
                eye,
                context.settings.contrast,
                offered,
                things,
            );
        }
        context.ports.next_span(&mut part, "view.near");
        if let Some(built) = self.built.as_mut() {
            built.let_fall(context.ports.render.as_mut(), elapsed);
            built.detail_near(context.ports, &mut self.inbox, eye);
            let falling = built.falling() as f64;
            context.ports.telemetry.gauge("built.falling", falling);
            built.stock_near(context.ports, &mut self.inbox, eye);
            built.models_near(context.ports, &mut self.inbox, eye);
            built.plant_again(context.ports, &mut self.inbox, eye);
            let speed_m_s = context.session.escalators.goes_m_s(power);
            self.escalators
                .update(context.ports, eye, built.escalators(), (elapsed, speed_m_s));
            context.carry_on(self.escalators.carrying(speed_m_s));
            let laid_m = |at: DVec3| built.laid_at_m(at);
            let raised_m = self.stands_on.look(context.snapshot, eye, elapsed, laid_m);
            context.raise(raised_m);
            context
                .ports
                .telemetry
                .gauge("built.escalators", self.escalators.count() as f64);
        }
        context.ports.next_span(&mut part, "view.effects");
        let stages: Vec<Transform> = context
            .snapshot
            .entities
            .iter()
            .filter(|entity| {
                matches!(
                    entity.appearance,
                    Appearance::Figure {
                        kind: StandIn::Stage,
                        ..
                    }
                )
            })
            .map(|entity| entity.transform)
            .collect();
        let is_lit = (light.sun_by_light_rad(), power);
        let garlands = self
            .garlands
            .update(context.ports, context.snapshot, eye, is_lit);
        let shining = self.garlands.count() as f64;
        let telemetry = &mut context.ports.telemetry;
        telemetry.gauge("street.garlands", shining);
        self.lamps.update(
            context.ports,
            Lit {
                built: self.built.as_mut(),
                landmarks: &self.landmarks,
                tunnels: self.terrain.as_ref(),
                stages: &stages,
                garlands,
                drains: &self.drains,
            },
            eye,
            &light,
            &supply,
        );
        context.ports.end_spans(&mut part);
        let under = if self.indoors(eye) {
            Overhead::Room
        } else if self.is_shaded(light.sun_direction) {
            Overhead::Shade
        } else {
            Overhead::Sky
        };
        // In the shadow of a cloud the shade of a house is hardly darker than the rest.
        let sunny = self.sky.sun_at_eye();
        let opened = self.lamps.eye_opens(under, (&light, sunny), elapsed);
        let stops = self
            .play
            .as_ref()
            .and_then(|play| play.photo.as_ref())
            .map_or(0.0, |photo| photo.stops);
        let asleep = context
            .status
            .is_some_and(|status| status.activity == PlayerActivity::Sleeping);
        let shuts = if asleep { 1.0 } else { -1.0 } * elapsed / EYES_SHUT_IN_S;
        self.eyes_shut = (self.eyes_shut + shuts).clamp(0.0, 1.0);
        // The hours go by behind shut eyes.
        let shut = self.eyes_shut as f32 * SHUT_STOPS;
        let exposure_ev100 = light.exposure_ev100 - opened - stops as f32 + shut;
        let mut desc = self.camera.camera_desc(ground, exposure_ev100);
        desc.focus = self.studio.focus().or_else(|| self.photo_focus(context));
        desc.follows_m = self.follows_m(context.status);
        self.studio.copy_frame(context);
        let aims = self.cross.1 == Some(true) && self.play.is_some();
        self.cross
            .0
            .update(context.ports, aims.then_some(desc.transform));
        let through = self.scope.1 && self.play.is_some();
        self.scope
            .0
            .update(context.ports, through.then_some(desc.transform));
        context.set_camera(desc);
    }
}

/// How far from a camera at `eye` the head is of a player who stands at `place` and whom it looks
/// at from behind, in metres, or `None` while they ride something, which hides them anyway.
fn sight_m(place: Geodetic, eye: Geodetic, activity: PlayerActivity) -> Option<f32> {
    let head = Geodetic {
        height_m: place.height_m + HEAD_UP_M,
        ..place
    };
    let far_m = head.to_ecef().distance(eye.to_ecef());
    (!activity.in_vehicle() && far_m > PAST_HEAD_M).then_some(far_m as f32)
}

/// Whether a camera at `eye` is at the head of a player who stands at `place`.
fn is_at_head(place: Geodetic, eye: Geodetic) -> bool {
    let head = Geodetic {
        height_m: place.height_m + HEAD_UP_M,
        ..place
    };
    head.to_ecef().distance(eye.to_ecef()) < PAST_HEAD_M
}

/// How near the near plane has to be, in metres, for a camera at `eye` that looks along a heading
/// in radians, so that no wall beside it is cut open. `wall_m` says how far from one place
/// towards another the first wall is.
fn near_beside_walls_m(
    eye: Geodetic,
    heading_rad: f64,
    wall_m: &dyn Fn(Geodetic, Geodetic) -> Option<f64>,
) -> f64 {
    let frame = LocalFrame::at(eye);
    let reach_m = FOLLOW_NEAR_M / WALLED_NEAR_SHARE;
    // To either side and a little ahead, and up to a low ceiling.
    let aside = |aside_rad: f64| ow_character::heading_vector(heading_rad + aside_rad);
    let nearest_m = [aside(-FRAC_PI_3), aside(FRAC_PI_3), DVec3::Y]
        .into_iter()
        .filter_map(|way| wall_m(eye, Geodetic::from_ecef(frame.to_world(way * reach_m))))
        .fold(reach_m, f64::min);
    (nearest_m * WALLED_NEAR_SHARE).clamp(WALLED_NEAR_M, FOLLOW_NEAR_M)
}

/// When and where something is, in one line.
fn told_here(built: Option<&BuiltLayer>, atlas: &AtlasLayer, at: Geodetic, world_s: f64) -> String {
    let near = built.and_then(|built| named_near(built.labels(), at));
    let when = moment_text(world_s, at.longitude_rad);
    match near.or_else(|| atlas.whereabouts(at)) {
        Some(words) => format!("{when}, {words}"),
        None => when,
    }
}

/// How far off what is in the middle of a view is, in metres: the first thing or person of
/// those `things`, whose middle is within a hand's breadth of it.
fn middle_m(eye: DVec3, ahead: DVec3, things: &[ReplicatedEntity]) -> Option<f64> {
    let up = eye.normalize_or(DVec3::Y);
    things
        .iter()
        .filter(|thing| thing.appearance != Appearance::Hidden)
        .filter_map(|thing| {
            let to = thing.transform.translation + up * 0.9 - eye;
            let far_m = to.dot(ahead);
            let beside_m = (to - ahead * far_m).length();
            (far_m > 0.4 && beside_m < 0.8 + far_m * 0.03).then_some(far_m)
        })
        .min_by(f64::total_cmp)
}

/// The name on the map that belongs nearest to a place, if one is near.
fn named_near<'a>(labels: impl Iterator<Item = &'a Label>, at: Geodetic) -> Option<String> {
    labels
        .map(|label| (flat_distance_m(at, floats_at(label)), label))
        .filter(|(away_m, _)| *away_m < NAMED_WITHIN_M)
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .map(|(_, label)| label.text.clone())
}

/// Where the pictures among widgets at the top left are, which a touch screen's buttons are: the
/// left, top, right and bottom of each in logical pixels. With the width of a window they are as
/// if they were on its other side.
fn taken_by(widgets: &[PlacedWidget], mirrored: Option<f32>) -> Vec<[f32; 4]> {
    let pictures = widgets.iter().filter_map(|placed| match placed.widget {
        Widget::Image {
            width_px,
            height_px,
            ..
        } => {
            let [x, y] = placed.offset_px;
            Some([x, y, x + width_px as f32, y + height_px as f32])
        }
        _ => None,
    });
    pictures
        .map(|[left, top, right, bottom]| match mirrored {
            Some(wide_px) => [wide_px - right, top, wide_px - left, bottom],
            None => [left, top, right, bottom],
        })
        .collect()
}

/// Whether a window is a small phone's held upright, where everything takes many lines.
fn is_small_upright(viewport: ow_port_platform::Viewport) -> bool {
    let [wide_px, high_px] = [viewport.width_px, viewport.height_px]
        .map(|side| side as f32 / viewport.scale_factor.max(0.1));
    wide_px < SMALL_UPRIGHT_PX[0] && high_px < SMALL_UPRIGHT_PX[1]
}

/// How high the letters of the credits are in a window, in logical pixels.
fn credit_text_px(viewport: ow_port_platform::Viewport) -> f32 {
    let [wide_px, high_px] = [viewport.width_px, viewport.height_px]
        .map(|side| side as f32 / viewport.scale_factor.max(0.1));
    if high_px < CREDIT_SMALL_BELOW_PX || wide_px < SMALL_UPRIGHT_PX[0] {
        CREDIT_SMALL_TEXT_PX
    } else {
        CREDIT_TEXT_PX
    }
}

/// About how far up a window the credits reach, in logical pixels.
fn credits_high_px(credits: &PlacedWidget) -> f32 {
    let Widget::Text { text, size_px, .. } = &credits.widget else {
        return 0.0;
    };
    CREDIT_MARGIN_PX + text.lines().count() as f32 * size_px * CREDIT_LINE_SHARE
}

/// The credits that are not empty, without one that an earlier one already holds: the ground
/// is painted from the buildings as well, and names whom they are owed to.
fn credits_once<'a>(credits: impl IntoIterator<Item = Option<&'a str>>) -> Vec<&'a str> {
    let mut kept: Vec<&str> = Vec::new();
    for credit in credits.into_iter().flatten() {
        if !kept.iter().any(|earlier| earlier.contains(credit)) && !credit.is_empty() {
            kept.push(credit);
        }
    }
    kept
}

/// How far from over their feet the head and the hands of somebody are who leans out from
/// behind something, in Earth-centred metres.
fn leans_out(entity: &ow_session::ReplicatedEntity) -> DVec3 {
    let side = match entity.appearance {
        ow_session::Appearance::Figure { kind, .. } => match kind {
            ow_session::StandIn::LookingLeft => -1.0,
            ow_session::StandIn::LookingRight => 1.0,
            _ => return DVec3::ZERO,
        },
        _ => return DVec3::ZERO,
    };
    (entity.transform.rotation * Vec3::X).as_dvec3() * (side * ow_character::LEANS_OUT_M)
}

/// The unit direction to the right of a view along a compass heading, Earth-centred.
fn heads_right(place: Geodetic, heading_rad: f64) -> DVec3 {
    let (sin, cos) = heading_rad.sin_cos();
    LocalFrame::at(place).direction_to_world(DVec3::new(cos, 0.0, sin))
}

/// How much lower than usual somebody holds their head, in metres.
fn low_m(appearance: &ow_session::Appearance) -> f64 {
    let ow_session::Appearance::Figure { kind, .. } = appearance else {
        return 0.0;
    };
    match kind {
        ow_session::StandIn::Crouching
        | ow_session::StandIn::InCover
        | ow_session::StandIn::LookingLeft
        | ow_session::StandIn::LookingRight => 0.55,
        ow_session::StandIn::LookingOver => 0.15,
        ow_session::StandIn::Rolling => 0.65,
        ow_session::StandIn::Sliding => 0.75,
        _ => 0.0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_picture_begins_nearer_beside_a_wall() {
        let place = Geodetic::from_degrees(34.0, -118.0, 10.0);
        let near_m = |wall: Option<f64>| near_beside_walls_m(place, 0.0, &|_, _| wall);
        assert!((near_m(None) - FOLLOW_NEAR_M).abs() < 1e-9);
        assert!((near_m(Some(0.4)) - 0.28).abs() < 1e-9);
        assert!((near_m(Some(0.0)) - WALLED_NEAR_M).abs() < 1e-9);
        let from = |back_m: f64| {
            let at = LocalFrame::at(place).to_world(DVec3::new(0.0, 1.8, back_m));
            is_at_head(place, Geodetic::from_ecef(at))
        };
        assert!(from(0.1) && !from(0.8));
        // Leaves before them are thinned out, unless they sit in something that hides them.
        let sight = |back_m: f64, activity| {
            let at = LocalFrame::at(place).to_world(DVec3::new(0.0, HEAD_UP_M, back_m));
            sight_m(place, Geodetic::from_ecef(at), activity)
        };
        let seen_m = sight(4.0, PlayerActivity::OnFoot).unwrap();
        assert!((seen_m - 4.0).abs() < 1e-3, "{seen_m}");
        assert_eq!(sight(0.1, PlayerActivity::OnFoot), None);
        assert_eq!(sight(4.0, PlayerActivity::Driving), None);
    }

    #[test]
    fn slow_frames_take_in_more_tiles_and_quick_ones_as_many_as_ever() {
        let after = |elapsed_s: [f64; 5]| elapsed_s.into_iter().fold(1, pace_after);
        assert_eq!(after([0.016, 0.1, 0.05, 0.016, 0.1]), 1);
        assert_eq!(after([0.25; 5]), FASTEST_PACE);
        assert_eq!(after([0.016, 0.25, 0.016, 0.016, 0.016]), 1);
    }

    #[test]
    fn who_is_brought_somewhere_is_set_down_once_they_are_there() {
        use PlayerActivity::{Down, Freefall, OnFoot, Waiting};
        let mut brought = Brought::default();
        let mut set_down = |(east_m, activity): (f64, PlayerActivity)| {
            brought.is_set_down(DVec3::new(east_m, 0.0, 0.0), activity)
        };
        let walks = [0.0, 0.1, 0.2, 5.0, 5.1].map(|at| set_down((at, OnFoot)));
        assert_eq!(walks, [false; 5]);
        // To a hospital, where they wait for the ground and then stand on it.
        let hurt = [
            (5.1, Down),
            (1_600.0, Waiting),
            (1_600.0, Waiting),
            (1_649.0, OnFoot),
            (1_649.0, OnFoot),
            (1_649.1, OnFoot),
        ];
        assert_eq!(
            hurt.map(&mut set_down),
            [false, false, false, false, true, false]
        );
        // A long fall in slow frames is no such thing.
        let falls = [(1_720.0, Freefall), (1_790.0, Freefall), (1_790.0, OnFoot)];
        assert_eq!(falls.map(&mut set_down), [false; 3]);
    }

    #[test]
    fn the_ground_lends_what_it_does_without_and_takes_it_back() {
        // Nothing drawn yet: all there is to lend.
        assert_eq!(steps_to_lend(1000, 0, 0.0), LENT_STEPS);
        assert_eq!(steps_to_lend(1000, 500, 0.0), LENT_STEPS);
        // It keeps a quarter more than it needs.
        let some = steps_to_lend(1000, 600, LENT_STEPS);
        assert!(some > 0.0 && some < LENT_STEPS, "{some}");
        assert_eq!(steps_to_lend(1000, 800, some), 0.0);
        // A little less need changes nothing yet.
        assert_eq!(steps_to_lend(1000, 750, 0.0), 0.0);
    }

    #[test]
    fn everybody_the_map_is_owed_to_is_named_once() {
        let (ground, built) = ("Elevation: A. Buildings: B", "Buildings: B");
        assert_eq!(credits_once([Some(ground), Some(built)]), [ground]);
        assert_eq!(
            credits_once([Some("A"), Some(""), Some(built)]),
            ["A", built]
        );
        assert!(credits_once([None, Some("")]).is_empty());
    }
}
