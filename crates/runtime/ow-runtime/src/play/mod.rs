//! Play: a person and a car in the streamed world.
//!
//! The simulation runs on the server half, in [`PlayServer`]: it streams
//! the ground around each player, moves characters with `ow-character`,
//! drives cars with `ow-vehicles` through the physics port, follows a
//! scenario with `ow-scenario`, and tells each player how they are doing.
//! The client half sends controls and follows its player with a camera; it
//! is part of the Earth viewer.

pub mod check;
mod client;
mod course;
mod echo;
mod film;
mod ground;
mod hud;
pub(crate) mod lamps;
pub(crate) mod lead;
pub(crate) mod making;
mod replay;
pub mod runs;
mod server;
pub(crate) use server::{road_marks, round_of_tile};
pub mod sound;
mod voice;

pub use client::{CameraRoom, PlayControls};
pub(crate) use client::{digit, key_of, typed};
pub use course::{CarMark, CraftMark, MARK_EVERY_TICKS, Mark, PlayerMark, Seated};
pub use ground::{GroundPorts, GroundTiles, MakeTiles};
#[cfg(test)]
pub(crate) use hud::panel_line_middle_px;
pub use hud::{Hud, Minimap};
pub(crate) use hud::{TOP_LINES_PX, panel_line_at_px, prompt_lines, text_width_px};
pub use replay::{Begin, DIGEST_EVERY_TICKS, Digest, Maker, Recording, ReplayOutcome, TickInputs};
pub(crate) use server::town::inside as inside_footprint;
pub use server::{
    BenchWatch, Blackout, BlastWatch, BreakdownWatch, BrigadeWatch, BucketWatch, BurstMain,
<<<<<<< HEAD
    CabStop, ChargingWatch, CompanyWatch, ConflictWatch, CraftWatch, CrossingWatch, DamageWatch,
    DigWatch, EquipmentWatch, FishingWatch, Flood, GasWatch, GetIntoTrouble, GolfWatch,
    HOST_FUNCTIONS, HaulWatch, HauloutWatch, HorseWatch, HouseWatch, HydrantWatch, Ignite,
    KerbWatch, LandmarkWatch, LapWatch, LawWatch, LeakGas, LiftWatch, MOD_CALLED, MOD_FUNCTIONS,
    MedicsWatch, ModLookedOver, ModWatch, NoiseWatch, PetWatch, PlacedCourt, PlacedTelescope,
    PlayConfig, PlayServer, PowerWatch, QuakeWatch, RefreshWatch, RescueWatch, RiderWatch,
    RunWatch, ScooterWatch, Seek, Shake, SlideWatch, Slip, SnakeWatch, SportWatch, Stable,
    StreetWatch, StrikeWatch, SurfWatch, SurgeWatch, TakeIll, TelescopeWatch, ThicketWatch,
    TimeRules, TrafficWatch, TrainWatch, TramWatch, TsunamiWave, VolleyWatch, VoyageWatch,
    WheelWatch, WildlifeWatch, WindowCleanerWatch, WorksWatch, look_over_mod, permission_for,
=======
    CabStop, ChargingWatch, CompanyWatch, ConflictWatch, CraftWatch, CrossingWatch, DailyWatch,
    DamageWatch, DigWatch, EquipmentWatch, FishingWatch, Flood, GasWatch, GetIntoTrouble,
    GolfWatch, HOST_FUNCTIONS, HaulWatch, HauloutWatch, HorseWatch, HouseWatch, HydrantWatch,
    Ignite, KerbWatch, LandmarkWatch, LapWatch, LawWatch, LeakGas, LiftWatch, MedicsWatch,
    NoiseWatch, PetWatch, PlacedCourt, PlacedTelescope, PlayConfig, PlayServer, PowerWatch,
    QuakeWatch, RefreshWatch, RescueWatch, RiderWatch, RunWatch, ScooterWatch, Seek, Shake,
    SlideWatch, Slip, SnakeWatch, SportWatch, Stable, StreetWatch, StrikeWatch, SurfWatch,
    SurgeWatch, TakeIll, TelescopeWatch, ThicketWatch, TimeRules, TrafficWatch, TrainWatch,
    TramWatch, TsunamiWave, VolleyWatch, VoyageWatch, WheelWatch, WildlifeWatch,
    WindowCleanerWatch, WorksWatch,
>>>>>>> pr/33
};
pub(crate) use server::{CAR_COLOR, STREET_COLORS};
pub use sound::{Hearing, Volumes, WorldSound};
pub use voice::{VoiceChat, VoiceMode};
