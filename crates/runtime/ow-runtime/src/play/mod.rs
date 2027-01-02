//! Play: a person and a car in the streamed world.
//!
//! The simulation runs on the server half, in [`PlayServer`]: it streams
//! the ground around each player, moves characters with `ow-character`,
//! drives cars with `ow-vehicles` through the physics port, follows a
//! scenario with `ow-scenario`, and tells each player how they are doing.
//! The client half sends controls and follows its player with a camera; it
//! is part of the Earth viewer.

/// How thick the line of a machine is that something hangs on, in metres, and its colour as
/// linear red, green, blue and alpha: the camera finds the load by them.
pub(crate) const MACHINE_LINE_THICK_M: f32 = 0.045;
pub(crate) const MACHINE_LINE_COLOR: [f32; 4] = [0.05, 0.05, 0.05, 1.0];

pub(crate) mod building;
pub(crate) mod chase;
pub mod check;
mod client;
mod course;
mod echo;
pub mod experiment;
mod film;
pub(crate) mod films;
mod ground;
mod hud;
mod key_wheel;
pub(crate) mod lamps;
pub(crate) mod lead;
mod level;
pub(crate) mod making;
mod near_tiles;
mod replay;
mod ring;
pub mod runs;
mod server;
pub(crate) mod treads;
pub(crate) use server::{is_marker, road_marks, round_of_tile};
pub mod sound;
mod voice;

pub use client::{CameraRoom, PlayControls};
pub(crate) use client::{digit, key_of, typed, typed_in_arabic, typed_with_shift};
pub use course::{CarMark, CraftMark, MARK_EVERY_TICKS, Mark, PlayerMark, Seated};
pub(crate) use ground::solid_errand;
pub use ground::{GroundPorts, GroundTiles, MakeTiles};
#[cfg(test)]
pub(crate) use hud::panel_line_middle_px;
pub(crate) use hud::{
    BAR_WIDE_PX, MAP_ENDS_PX, MAP_UPRIGHT_PX, TOP_LINES_PX, broken_to, panel_line_at_px,
    prompt_lines, text_width_px,
};
pub use hud::{Hud, MapShape, MapSign, Minimap};
pub(crate) use level::horizon;
pub use replay::{Begin, DIGEST_EVERY_TICKS, Digest, Maker, Recording, ReplayOutcome, TickInputs};
pub(crate) use ring::{Ring, is_wheel, on_ring, reach_px, toward};
pub(crate) use server::town::inside as inside_footprint;
#[cfg(test)]
pub(crate) use server::whats_on_told;
pub use server::{
    AdriftWatch, AskingWatch, BayWatch, BellKind, BellWatch, BenchWatch, Blackout, BlastWatch,
    BlockSewer, BreakBridge, BreakdownWatch, BridgeWatch, BrigadeWatch, BucketWatch, BurnCar,
    BurstMain, COURT_KEPT_CLEAR_M, CabStop, CampWatch, CarFireWatch, CarpentryWatch, ChargingWatch,
    ChessWatch, CollapseWatch, CompanyWatch, ConflictWatch, CordonWatch, CraftWatch, CrossingWatch,
    DailyWatch, DamageWatch, DeliveryWatch, DetectorWatch, DigWatch, DivingWatch, DrainWatch,
    EquipmentWatch, ExerciseWatch, FailSupply, FarRescueWatch, FareWatch, FishingWatch,
    FixtureWatch, FlatsWatch, Flood, FlowerWatch, GardenWatch, GasWatch, GetIntoTrouble, GetStuck,
    GoOff, GolfWatch, GroupWatch, GrowingWatch, HAPPENINGS, HOST_FUNCTIONS, HallWatch, HaulWatch,
    HauloutWatch, HitchWatch, HorseWatch, HouseWatch, HurtWatch, HydrantWatch, Ignite, KerbWatch,
    LandmarkWatch, LapWatch, Lasting, LawWatch, LeakGas, LiftWatch, LookFrom, MOD_CALLED,
    MOD_FUNCTIONS, MachineWatch, MedicsWatch, MendBridges, MendingWatch, MeterWatch, MissionState,
    MissionWatch, ModLookedOver, ModWatch, NightWatch, NoiseWatch, OF_SCENARIOS, OccasionWatch,
    OpenFlats, OrchardWatch, PetSeen, PetWatch, PetsWatch, PierWatch, PlaceWatch, PlacedChessTable,
    PlacedCourt, PlacedRings, PlacedTelescope, PlayConfig, PlayServer, PlaygroundWatch, PowerWatch,
    QuakeWatch, QuarrelWatch, RailwayWatch, RefreshWatch, RefuelWatch, Refuge, ReportScene,
    RescueStations, RescueWatch, RiderWatch, RingsWatch, RoundWatch, RunWatch, SandcastleWatch,
    SceneKind, SceneWatch, ScooterWatch, Seek, SeenFrom, Shake, ShutterWatch, SiteWatch,
    SkunkWatch, SleepWatch, SlideWatch, SlingWatch, Slip, SnakeWatch, SportWatch, Stable,
    StreetWatch, StrikeWatch, StuntWatch, SupplyWatch, SurfWatch, SurgeWatch, Surprise,
    SurpriseWatch, TakeIll, TelescopeWatch, TheftWatch, ThicketWatch, TillWatch, TimeRules,
    TrafficWatch, TrainWatch, TramWatch, TreetopWatch, TsunamiWave, TurnoverWatch, VisitWatch,
    VisitedHome, VolleyWatch, VoyageWatch, WashWatch, WheelWatch, WildlifeWatch,
    WindowCleanerWatch, WishWatch, WorksWatch, Yard, YardKind, YardWatch, look_over_mod,
    permission_for,
};
pub use server::{ArmWatch, FunRunWatch, GalaWatch};
pub(crate) use server::{
    BUILDER_COLORS, CAR_COLOR, STREET_COLORS, UNIFORM_COLORS, is_own_color, look_of, own_color,
};
pub(crate) use server::{InTalk, OWN_WORDS, SaidInTalk, WHEEL_HEADING};
pub use server::{LifterWatch, RaiseSpout, SpoutWatch};
pub(crate) use server::{lies_open, rider_on};
pub(crate) use sound::LONGEST_MOD_SOUND_S;
pub use sound::{Hearing, Volumes, WorldSound};
pub use voice::{VoiceChat, VoiceMode};
