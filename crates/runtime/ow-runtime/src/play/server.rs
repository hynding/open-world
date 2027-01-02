//! The server side of play.

use super::{GroundPorts, GroundTiles, MakeTiles};
use crate::car_loads::{is_bare, is_loaded_alike};
use crate::sea::sea_map;
use crate::{PlayerInputs, ServerContext, ServerModule, renumber, spawn_replicated};
use lasting::PUT_OUT_WITHIN_M;
use ow_built::{Building, Roof};
use ow_character::{
    Blocked, Character, CharacterRules, Gait, Ground, Intent, LooksOut, Mode, Surroundings,
};
use ow_entity::{Entity, World};
use ow_geo::{Geodetic, LocalFrame};
use ow_math::{DQuat, DVec3, Transform, Vec3, hypot};
use ow_ocean::Ocean;
use ow_port_net::{Delivery, PeerId};
use ow_port_physics::{BodyDesc, BodyId, BodyKind, ColliderDesc, PhysicsPort, Shape};
use ow_port_script::ScriptValue;
use ow_port_telemetry::Severity;
use ow_props::Prop as Model;
use ow_rules::RuleSet;
use ow_scenario::{Activity, Observation, Runner, Scenario, ScenarioEvent};
use ow_session::{
    Appearance, CarLook, Neighbour, NetId, PlayerActivity, PlayerStatus, PrimitiveShape, SaveGame,
    ServerArea, StandIn,
};
use ow_vehicles::{Car, CarControls, CarKind, CarRules, CarView, WHEELS, WheelContact};
use std::collections::{BTreeMap, BTreeSet};

mod aboard;
mod adrift;
mod alarms;
mod balls;
mod beast;
mod behind_walls;
mod bells;
mod bench;
mod berths;
mod blast;
mod boat_tow;
mod boots;
mod breach;
mod bridges;
mod brigade;
mod bucket;
mod cabs;
mod car_fires;
mod car_park_arms;
mod challenges;
mod chess;
mod collapse;
mod cordon;
mod course;
pub(crate) mod craft;
mod damage;
mod decks;
mod diving;
mod drains;
mod eclipses;
mod equipment;
mod escalators;
mod exercise;
mod far_rescue;
mod fetch;
mod fire;
mod fishing;
mod flowers;
mod footing;
mod forget;
mod friends;
mod fun_run;
mod gala;
mod garage;
mod grunion;
mod guessing;
mod handover;
mod haul;
mod haulout;
mod heard_of;
mod hitch;
mod hurt;
mod hydrants;
mod inspect;
mod kept;
mod kerb;
mod ladders;
mod land_wind;
mod landmarks;
mod lasting;
pub(crate) mod laws;
mod lifters;
mod lifts;
mod lines;
mod looks;
mod machines;
mod map_changes;
mod medics;
mod mending;
mod meters;
mod mods;
mod noise;
mod pet;
mod phone;
mod pier;
mod places;
mod playground;
mod power;
mod practice;
mod quake;
mod ragdoll;
mod refresh;
mod replay;
mod rescue;
mod rides;
mod rings;
mod scenes;
mod script;
mod shows;
mod stage;
mod stands;
mod street_race;
mod struck;
mod stuck;
mod stunts;
mod supply;
mod surf;
mod surge;
mod surprises;
mod swell;
mod takings;
mod thicket;
pub(crate) mod town;
pub(crate) use surf::rider_on;
pub(crate) use surge::lies_open;
pub(crate) use town::KEEPER_COLOR;
mod traffic;
mod treetops;
mod trial;
pub(in crate::play) use damage::{Afloat, Post, posts_afloat, posts_beside, posts_of};
pub(in crate::play) use town::mail_on_foot;
mod atop;
mod charging;
mod horses;
mod on_the_ground;
mod open_ground;
mod pads;
mod parts;
mod passengers;
mod railway;
mod safety;
mod scooters;
mod skateboard;
mod skunks;
mod slide;
mod sling;
mod snakes;
mod trains;
mod trams;
mod turns;
mod watching;
pub(crate) use stage::is_marker;
pub(crate) use streets::{AskStreets, Streets};
pub(crate) use traffic::{road_marks, round_of_tile};
mod carpentry;
mod detector;
mod dig;
mod garden;
mod gas;
mod golf;
mod growing;
mod laps;
mod occasions;
mod offered;
mod orchard;
mod sandcastle;
mod set_down;
mod sport;
mod stations;
mod streets;
mod telescopes;
mod trail;
mod underfoot;
mod uses;
mod volley;
mod voyages;
mod warmth;
mod warnings;
mod washing;
mod water_mains;
mod waterspouts;
pub(crate) mod weather;
mod weigh;
mod whats_on;
mod whirls;
mod wildlife;
mod window_cleaners;
mod wishes;
mod workings;
mod yards;

pub use adrift::AdriftWatch;
pub use bench::BenchWatch;
pub use blast::{BlastWatch, GoOff};
pub use brigade::BrigadeWatch;
pub use bucket::BucketWatch;
pub use car_fires::{BurnCar, CarFireWatch};
pub use car_park_arms::ArmWatch;
pub use carpentry::CarpentryWatch;
pub use charging::ChargingWatch;
pub use chess::{ChessWatch, PlacedChessTable};
pub use collapse::CollapseWatch;
pub use cordon::CordonWatch;
pub use craft::CraftWatch;
use craft::{Air, CraftUnit, GearRules};
pub use damage::DamageWatch;
pub use detector::DetectorWatch;
pub use dig::DigWatch;
pub use equipment::EquipmentWatch;
pub use fire::Ignite;
pub use fishing::FishingWatch;
pub use fun_run::FunRunWatch;
pub use gala::GalaWatch;
pub use gas::{GasWatch, LeakGas};
pub use golf::GolfWatch;
pub use haul::HaulWatch;
pub use haulout::HauloutWatch;
pub use hitch::HitchWatch;
pub use horses::{HorseWatch, Stable};
pub use hurt::{HurtWatch, Refuge};
pub use hydrants::HydrantWatch;
pub use kerb::KerbWatch;
pub use landmarks::LandmarkWatch;
pub use laps::LapWatch;
pub use lasting::Lasting;
pub use lifters::LifterWatch;
pub use lifts::LiftWatch;
pub(crate) use looks::{is_own_color, look_of, own_color};
pub use pier::PierWatch;
pub use places::PlaceWatch;
pub use scenes::{ReportScene, SceneKind, SceneWatch};
pub use stunts::StuntWatch;
pub use washing::WashWatch;
pub use yards::{Yard, YardKind, YardWatch};
/// The colours of the tops of uniforms that are not dark: of fire crews, lifeguards and
/// whoever comes down from a rescue helicopter.
pub(crate) const UNIFORM_COLORS: [[f32; 4]; 3] = [
    brigade::CREW_COLOR,
    rescue::GUARD_COLOR,
    far_rescue::crew::WINCHMAN_COLOR,
];
pub use bells::{BellKind, BellWatch};
pub use bridges::{BreakBridge, BridgeWatch, MendBridges};
pub use diving::DivingWatch;
pub use drains::{BlockSewer, DrainWatch};
pub use exercise::ExerciseWatch;
pub use far_rescue::{FarRescueWatch, GetStuck, RescueStations};
pub use flowers::FlowerWatch;
pub use garden::GardenWatch;
pub use growing::GrowingWatch;
pub use machines::MachineWatch;
pub use medics::{MedicsWatch, TakeIll};
pub use mending::MendingWatch;
pub use meters::MeterWatch;
pub use mods::{
    CALLED as MOD_CALLED, HAPPENINGS, MOD_FUNCTIONS, ModLookedOver, ModWatch, OF_SCENARIOS,
    look_over as look_over_mod, permission_for,
};
pub use noise::NoiseWatch;
pub use occasions::OccasionWatch;
pub use orchard::OrchardWatch;
use ow_economy::EconomyRules;
use ow_inventory::Inventory;
use ow_sky::WorldTime;
use ow_weather::{Climate, Weather, WeatherKind, WeatherModel, WeatherRules};
pub use pet::{PetSeen, PetWatch, PetsWatch};
pub use phone::CabStop;
pub use playground::PlaygroundWatch;
pub use power::{Blackout, PowerWatch};
pub use quake::{QuakeWatch, Shake};
pub use railway::RailwayWatch;
pub use refresh::RefreshWatch;
pub use rescue::{GetIntoTrouble, RescueWatch};
pub use rides::WheelWatch;
pub use rings::{PlacedRings, RingsWatch};
pub use sandcastle::SandcastleWatch;
pub use scooters::ScooterWatch;
pub use script::HOST_FUNCTIONS;
pub use skunks::SkunkWatch;
pub use slide::{SlideWatch, Slip};
pub use sling::SlingWatch;
pub use snakes::SnakeWatch;
pub use sport::SportWatch;
pub use street_race::{StreetCourse, StreetRaceWatch};
pub use supply::{FailSupply, SupplyWatch};
pub use surf::SurfWatch;
pub use surge::{Flood, SurgeWatch, TsunamiWave};
pub use surprises::{Surprise, SurpriseWatch};
pub use telescopes::{PlacedTelescope, TelescopeWatch};
pub use thicket::ThicketWatch;
/// The colours of the tops of whoever works on a building site.
pub(crate) use town::BUILDER_COLORS;
pub use town::CampWatch;
pub(crate) use town::STREET_COLORS;
pub use town::calming::CalmWatch;
pub use town::{
    AskingWatch, BayWatch, CompanyWatch, ConflictWatch, CrossingWatch, DailyWatch, DeliveryWatch,
    FareWatch, FixtureWatch, FlatsWatch, GoodsWatch, GroupWatch, HallWatch, HouseWatch, LawWatch,
    LookFrom, MissionState, MissionWatch, NightWatch, OpenFlats, QuarrelWatch, RiderWatch,
    RoundWatch, RunWatch, Seek, SeenFrom, ShutterWatch, SiteWatch, SleepWatch, StreetWatch,
    StrikeWatch, TheftWatch, TillWatch, TurnoverWatch, VisitWatch, VisitedHome,
};
pub(crate) use town::{InTalk, OWN_WORDS, SaidInTalk, WHEEL_HEADING};
use town::{Panel, Town};
pub use traffic::{BreakdownWatch, RefuelWatch, TrafficWatch, WorksWatch};
pub use trains::TrainWatch;
pub use trams::TramWatch;
pub use treetops::TreetopWatch;
pub(in crate::play) use trial::TrialRows;
pub use uses::UseWatch;
pub use volley::{COURT_KEPT_CLEAR_M, PlacedCourt, VolleyWatch};
pub use voyages::VoyageWatch;
pub use water_mains::BurstMain;
pub use waterspouts::{RaiseSpout, SpoutWatch};
use weather::DEFAULT_START;
pub use weather::TimeRules;
pub use whirls::{RaiseWhirl, WhirlWatch};
pub use wildlife::WildlifeWatch;
pub use window_cleaners::WindowCleanerWatch;
pub use wishes::WishWatch;

/// Whether two places are on one storey: nobody reaches through a deck to what stands under it.
fn is_on_a_level(here: DVec3, there: DVec3) -> bool {
    (here - there).dot(here.normalize_or(DVec3::Y)).abs() <= REACH_UP_M
}

/// The layer holding terrain tiles.
const TERRAIN_LAYER: &str = "terrain";
/// The layer holding buildings and roads.
const BUILT_LAYER: &str = "built";
/// The radius used to turn angles on the globe into metres for the sea's map.
const EARTH_RADIUS_M: f64 = 6_378_137.0;
/// How near a player must be to a car to get in, in metres.
const CAR_REACH_M: f64 = 3.5;
/// How far above or below a player what they get into on land may stand, in metres: less than
/// there is between a deck and what is parked under it, and more than a steep street makes.
const REACH_UP_M: f64 = 2.4;
/// How deep under water the middle of a car is when nobody can drive it, in metres.
const SUNK_M: f64 = 0.7;
/// The fastest a car may be moving for its driver to get out, in metres per second.
const EXIT_SPEED_M_S: f32 = 2.5;
/// Where the driver stands after getting out, to the side of the balance point, in metres.
const EXIT_SIDE_M: f32 = 1.9;
/// How far over the balance point the middle of whoever gets out has to have room, in metres,
/// and half the height of the room they need there, without the round ends.
const EXIT_ABOVE_M: f32 = 0.6;
const EXIT_HALF_M: f32 = 0.2;
/// How far they stay from the car and from what is beside it, in metres.
const EXIT_CLEAR_M: f64 = 0.03;
/// How many players stand abreast in each row behind the start.
const JOINING_ROW: usize = 4;
/// The gap between players abreast at the start, in metres.
const JOINING_ABREAST_M: f64 = 1.5;
/// The gap between rows of players at the start, in metres.
const JOINING_ROWS_APART_M: f64 = 1.6;
/// How near somebody may be to where a player who joins is put, in metres.
const JOINING_CLEAR_M: f64 = 1.0;
/// How far ahead and to the right of the player the car is parked, in metres.
const CAR_PARKED_AT_M: (f64, f64) = (7.0, 3.5);
/// How far from the walls of buildings its middle is, in metres.
const CAR_ROOM_M: f64 = 2.6;
/// How far from the side of the sleepers of a track whatever is put out for a new player
/// stands, besides the room it takes, in metres: trains and trams are wider than their track.
const TRACK_ROOM_M: f64 = 0.8;
/// How far under the middle of a car the ground beside it is at most for whoever gets out to
/// step onto it, in metres. From higher up they fall.
const STEPS_DOWN_M: f64 = 1.8;
/// How far along the way the player looks a place for it is looked for when all those round
/// about are taken, and in what steps, in metres.
const ALONG_WITHIN_M: f64 = 40.0;
const ALONG_STEP_M: f64 = 2.0;
/// Where the middle of the crates and balls is, as for the car, and how far
/// from the walls of buildings that is, in metres.
const LOOSE_AT_M: (f64, f64) = (4.5, -1.5);
const LOOSE_ROOM_M: f64 = 2.2;
/// How far from the front of a stand on a pier whoever plays there and whoever waits are, in
/// metres.
const AT_A_STAND_M: f32 = 1.5;
/// How many ways round a place, and at which shares of the room it needs, a pool is looked for.
const POOL_WAYS: u32 = 16;
const POOL_REACHES: [f64; 3] = [0.0, 0.5, 1.0];
/// Ground that rises by more than this over so far is too steep to park a car on, both in
/// metres: 17 degrees, which is steeper than any street here.
const STEEP_RISE_M: f64 = 1.2;
const STEEP_OVER_M: f64 = 4.0;
/// How far from the side of a car a loose object is put at least, in metres.
const LOOSE_FROM_CAR_M: f64 = 0.3;
/// How far from the lines of a volleyball court both are, in metres, and how
/// far off and in what steps a place clear of the courts is looked for.
const COURT_ROOM_M: f64 = 3.0;
const COURT_STEP_M: f64 = 2.0;
const COURT_TRIES: u32 = 110;
/// How far over the level of the sea waves reach, in metres.
const SEA_REACHES_M: f64 = 0.9;
/// Buildings that start farther north or south than this from where something
/// is put out are not in its way, in degrees: some 550 m.
const NEAR_BUILDING_DEG: f64 = 0.005;
/// How near a player must be to a loose object to kick it, in metres.
const KICK_REACH_M: f64 = 2.2;
/// The speed a kick gives an object, in metres per second.
const KICK_SPEED_M_S: f32 = 5.0;
/// How far off the ground a player lying down is drawn, in metres.
const LYING_LIFT_M: f64 = 0.2;
/// How far to the left of a car the player who saved at its wheel wakes,
/// in metres.
const WAKE_BESIDE_CAR_M: f64 = 2.5;
/// How often it is looked at what is short in the shops and who owns one, in ticks.
const TURNOVER_EVERY_TICKS: u64 = 30;
/// The distance the physics origin may lag behind the players, in metres.
const ORIGIN_LAG_M: f64 = 1_500.0;
/// The distance over which the slope of the terrain is measured, in metres.
const SLOPE_SPAN_M: f64 = 1.0;
/// The lowest a wheel ray may point, as the cosine of its angle from straight down.
const MIN_WHEEL_DOWN: f64 = 0.2;
/// How fast a player who starts aloft is already falling, in metres per second.
const FREEFALL_START_M_S: f64 = 12.0;
/// How far above the terrain a first footing looks for something to stand
/// on, and for a roof overhead, in metres.
const FOOTING_REACH_M: f64 = 400.0;
/// How high a floor may stand above the terrain and still be where
/// someone starting under a roof is put, in metres. The roof is looked for
/// from this far above that floor.
const FOOTING_STEP_M: f64 = 1.0;
/// What stands no higher than this on the floor under a roof, and higher than that, in metres, is
/// stood on by someone starting there.
const LOW_TOP_M: f64 = 1.5;
const LOW_TOP_LEAST_M: f64 = 0.1;
/// A roof nearer than this above the place it is looked for from is the
/// inside of something solid, not a room, in metres.
const FOOTING_INSIDE_M: f64 = 0.01;
/// Between how much and how little room there is under a deck that hangs too low to stand
/// under, in metres: less is under a car, and more is a room.
const LOW_DECK_M: (f64, f64) = (0.6, 2.0);
/// The most a deck is thick, in metres.
const DECK_THICK_M: f64 = 2.0;
/// How many ticks someone who should stand on a deck waits for it to be
/// there once all the buildings around have arrived, before they are put on whatever is. An adapter may not show a
/// deck before its first step.
const DECK_WAIT_TICKS: u32 = 5;
/// The same for someone in a house of a player's, whose floors are there once its door has been
/// opened.
const FLOOR_WAIT_TICKS: u32 = 90;
/// A person's colour: a blue jacket.
const PERSON_COLOR: [f32; 4] = [0.12, 0.3, 0.62, 1.0];
/// The car's colour: red.
pub(crate) const CAR_COLOR: [f32; 4] = [0.62, 0.08, 0.07, 1.0];
/// The colours of what stands ready for players and never drives by itself.
pub(crate) const OWN_COLORS: [[f32; 4]; 3] = [CAR_COLOR, craft::BIKE_COLOR, craft::BICYCLE_COLOR];

/// How far the origin is from a wall that goes from one place to another, all
/// in metres east and north.
fn origin_from_wall_m(from: (f64, f64), to: (f64, f64)) -> f64 {
    let way = (to.0 - from.0, to.1 - from.1);
    let along = -(from.0 * way.0 + from.1 * way.1);
    let share = (along / (way.0 * way.0 + way.1 * way.1).max(1e-9)).clamp(0.0, 1.0);
    hypot(from.0 + way.0 * share, from.1 + way.1 * share)
}

/// Whether a place is inside the outline of a building or this near it, in
/// metres.
fn is_within(place: Geodetic, building: &Building, near_m: f64) -> bool {
    let is_far = building.footprint.first().is_none_or(|corner| {
        let away_deg = corner.latitude_deg - place.latitude_rad.to_degrees();
        away_deg.abs() >= NEAR_BUILDING_DEG
    });
    if is_far {
        return false;
    }
    let frame = LocalFrame::at(place);
    let corners: Vec<(f64, f64)> = building
        .footprint
        .iter()
        .map(|corner| {
            let at = frame.to_local(
                Geodetic::from_degrees(corner.latitude_deg, corner.longitude_deg, place.height_m)
                    .to_ecef(),
            );
            (at.x, -at.z)
        })
        .collect();
    let mut walls = corners.iter().zip(corners.iter().cycle().skip(1));
    town::inside(&corners, (0.0, 0.0))
        || walls.any(|(from, to)| origin_from_wall_m(*from, *to) < near_m)
}

/// How far from a start within a building a place outside it is looked for and in what steps,
/// in metres, how many ways round, and how far it is from any wall, in metres.
const OUTDOORS_WITHIN_M: f64 = 150.0;
const OUTDOORS_STEP_M: f64 = 2.0;
const OUTDOORS_WAYS: u32 = 16;
const OUTDOORS_ROOM_M: f64 = 1.5;
/// How far in from its door somebody can be in a shop, in metres.
const SHOP_REACHES_M: f64 = 8.0;

/// How a play session starts.
#[derive(Debug, Clone, PartialEq)]
pub struct PlayConfig {
    /// Where players start: latitude and longitude. The height is found
    /// from the ground.
    pub start: Geodetic,
    /// The compass direction players face at the start, in radians.
    pub heading_rad: f64,
    /// The world state to stand on.
    pub state: String,
    /// The scenario each player follows.
    pub scenario: Scenario,
    /// What tells this build of the application from another, kept in
    /// recordings: a version, a revision and a processor, say.
    pub build: String,
    /// Rules laid over the presets, under the scenario's own.
    pub rules: RuleSet,
    /// Start from the arcade presets rather than the realistic ones.
    pub arcade: bool,
    /// The sea.
    pub ocean: Ocean,
    /// Start players this far above the ground, in metres, already
    /// falling, rather than standing on it.
    pub aloft_m: Option<f64>,
    /// About how high the thing the start stands on is, in metres above
    /// the ellipsoid, when it is not the ground: the deck of a pier, or a
    /// bridge. `None` starts on the ground, on a roof with nothing under
    /// it, or on the floor indoors.
    pub deck_m: Option<f64>,
    /// The moment the session starts at. The sun, the shops' hours, how
    /// many people are out and the weather all follow the clock from here.
    pub start_time: WorldTime,
    /// The climate the weather is drawn from.
    pub climate: Climate,
    /// What guides, teachers and books tell of the world.
    pub lore: ow_agents::Lore,
    /// What players start with besides the usual: items, by what the
    /// catalogue calls them, and how many of each. What can be held or worn
    /// is in the hand or on them, the last named where two would be.
    pub carries: Vec<(String, u32)>,
    /// The seed of the weather. Equal seeds give equal weather.
    pub weather_seed: u64,
    /// Wait each tick for the map tiles asked for so far, so that the
    /// ground arrives on the same tick every time the session is run. A
    /// session that is recorded or played back needs it.
    pub lockstep: bool,
    /// Keep a recording of the session as a resource of the server's
    /// world. Recording turns `lockstep` on.
    pub record: bool,
    /// A saved game to carry on from: its place, moment, belongings and
    /// damage take the place of the start. A session carried on from a
    /// save is not recorded.
    pub load: Option<SaveGame>,
    /// Whether the player whose save it is comes into it at another place than where it left
    /// them, where a car is put out for them as at first.
    pub arrives: bool,
    /// For whom the world is kept from one run to the next.
    pub lasting: Lasting,
    /// The part of the map this server looks after, when several share
    /// it. `None` for a server that has the whole map.
    pub area: Option<ServerArea>,
    /// The other servers of the map, to hand players to.
    pub neighbours: Vec<Neighbour>,
    /// The big wheels of the world, for players to ride.
    pub wheels: Vec<crate::PlacedWheel>,
    /// The landmarks of the world, for players to come up against.
    pub landmarks: Vec<crate::PlacedLandmark>,
    /// The volleyball courts of the world, for people to play on.
    pub courts: Vec<PlacedCourt>,
    /// The missions people on the streets offer.
    pub missions: Vec<Scenario>,
    /// The place to practise in that players may ask to be taken to, if there is one.
    pub practice: Option<Scenario>,
    /// Where cabs that are called go.
    pub cab_stops: Vec<CabStop>,
    /// The hospitals of the world, and where whoever leaves one stands.
    pub hospitals: Vec<Refuge>,
    /// The police stations of the world, in the same way.
    pub police_stations: Vec<Refuge>,
    /// The halls guests are driven to on evenings of the awards season: where the door of each
    /// is, and the way out of it.
    pub halls: Vec<Refuge>,
    /// Where the lifeguards of the world keep watch, and the way the sea is from there.
    pub lifeguard_posts: Vec<Refuge>,
    /// The bus lines there are. Without any, buses go where there are stops.
    pub bus_lines: Vec<ow_traffic::BusLine>,
    /// The streets that are closed some mornings for a large race.
    pub street_courses: Vec<StreetCourse>,
    /// What the stops of the trams are called, and where they are.
    pub tram_stations: Vec<(String, Geodetic)>,
    /// What the stations of the trains are called, and where they are.
    pub train_stations: Vec<(String, Geodetic)>,
    /// Where fire engines, ambulances, rescue helicopters and rescue boats set out from.
    pub stations: RescueStations,
    /// The stables of the world, where horses wait to be ridden.
    pub stables: Vec<Stable>,
    /// The yards of the world, where dirt bikes, kayaks and golf carts wait.
    pub yards: Vec<Yard>,
    /// The ways boats take over the sea.
    pub sea_routes: Vec<crate::SeaRoute>,
    /// The coin telescopes of the world.
    pub telescopes: Vec<PlacedTelescope>,
    /// The chess tables of the world.
    pub chess_tables: Vec<PlacedChessTable>,
    /// The rows of rings of the world.
    pub rings: Vec<PlacedRings>,
    /// The mods laid over it, in the order they were chosen.
    pub mods: Vec<ow_mods::Mod>,
}

impl PlayConfig {
    /// The blocks of the map that wheels and landmarks stand in place of.
    fn cleared(&self) -> Vec<crate::Cleared> {
        crate::landmarks::cleared_by(&self.wheels, &self.landmarks)
    }

    /// Free play at a place, with realistic rules and a calm sea.
    pub fn free_play(start: Geodetic, heading_rad: f64) -> Self {
        Self {
            start,
            heading_rad,
            state: "base".to_owned(),
            build: String::new(),
            scenario: Scenario {
                id: "free-play".to_owned(),
                title: "Free play".to_owned(),
                ..Scenario::default()
            },
            rules: RuleSet::new(),
            arcade: false,
            // The weather raises its waves, by the "sea" rules.
            ocean: Ocean::calm(0.0),
            aloft_m: None,
            deck_m: None,
            start_time: DEFAULT_START,
            climate: Climate::sample(),
            lore: ow_agents::Lore::sample(),
            carries: Vec::new(),
            weather_seed: 0,
            lockstep: false,
            record: false,
            load: None,
            arrives: false,
            lasting: Lasting::Briefly,
            area: None,
            neighbours: Vec::new(),
            wheels: Vec::new(),
            landmarks: Vec::new(),
            courts: Vec::new(),
            missions: Vec::new(),
            practice: None,
            cab_stops: Vec::new(),
            hospitals: Vec::new(),
            police_stations: Vec::new(),
            halls: Vec::new(),
            lifeguard_posts: Vec::new(),
            bus_lines: Vec::new(),
            street_courses: Vec::new(),
            tram_stations: Vec::new(),
            train_stations: Vec::new(),
            stations: RescueStations::default(),
            stables: Vec::new(),
            yards: Vec::new(),
            sea_routes: Vec::new(),
            telescopes: Vec::new(),
            chess_tables: Vec::new(),
            rings: Vec::new(),
            mods: Vec::new(),
        }
    }

    /// Moves the start to an hour of the local solar day, 0 to 24, on the
    /// start's own date.
    pub fn set_local_hour(&mut self, hour: f64) {
        let offset_h = self.climate.longitude_deg / 15.0;
        let local = self.start_time.unix_seconds + offset_h * 3_600.0;
        let midnight = (local / 86_400.0).floor() * 86_400.0;
        self.start_time = WorldTime::from_unix_seconds(
            midnight + hour.rem_euclid(24.0) * 3_600.0 - offset_h * 3_600.0,
        );
    }
}

/// What a session is about that is about nothing else.
fn free_play() -> Scenario {
    Scenario {
        id: "free-play".to_owned(),
        title: "Free play".to_owned(),
        ..Scenario::default()
    }
}

struct Player {
    entity: Entity,
    net_id: NetId,
    character: Character,
    /// Where the feet are: latitude, longitude and height.
    place: Geodetic,
    /// The weather there.
    weather: Weather,
    /// The weather on the ground under them.
    below: Weather,
    /// What the land there does to the wind now, and what it is on the way to.
    land_wind: (ow_weather::LandWind, ow_weather::LandWind),
    /// The rain on its way there, as it was when it was last looked for.
    horizon: Option<ow_weather::Horizon>,
    body: Option<BodyId>,
    /// How far up from their feet that body reaches, in metres.
    body_m: f64,
    /// The index of the car being driven.
    driving: Option<usize>,
    /// The index of the aeroplane, boat or motorcycle being ridden.
    riding: Option<usize>,
    /// The place they have in what a friend drives or rides.
    along: Option<passengers::Along>,
    /// The friend whose orders they help to bring.
    helps: Option<PeerId>,
    /// The private number of the friend they were handed over beside, and the second of play
    /// until which they wait for them.
    awaits_friend: Option<(u64, f64)>,
    /// How the player is in the air, when it is more than a jump.
    air: Option<Air>,
    gear_presses: u32,
    grapple_presses: u32,
    choice_presses: u32,
    bag_presses: u32,
    wheel_presses: u32,
    push_presses: u32,
    phone_presses: u32,
    phone: phone::Phone,
    /// Whether they get on, and what is done if they do not.
    stuck: stuck::Stuck,
    /// The stunts they do and the best they did.
    stunts: stunts::Stunts,
    strike_presses: u32,
    picture_presses: u32,
    /// The second of play from which their spade is out of the ground again.
    digs_from_s: f64,
    /// When they can use something that stands about again, in seconds of simulation.
    uses_from_s: f64,
    /// What their lumber goes up as, and the second of play from which they can put up the
    /// next panel.
    builds: ow_carpentry::PieceKind,
    builds_from_s: f64,
    /// What hurts, and the player's blows and guard.
    fighter: town::Fighter,
    /// Which way they look, in radians clockwise from north.
    looks_rad: f64,
    /// How far up they look, in radians.
    looks_up_rad: f64,
    /// Whom they have hold of, by the number the town knows them by.
    holds: Option<u64>,
    /// Whether they still ask to keep hold of them.
    keeps_hold: bool,
    /// The loose thing they carry in both arms.
    lifts: Option<haul::Load>,
    /// Their work as a driver, while they do it.
    shift: Option<town::Shift>,
    /// The errand they are on.
    errand: Option<town::Errand>,
    /// The orders they take round and the shops they own.
    work: town::Work,
    /// Their missions.
    jobs: town::Jobs,
    /// What people think of them.
    regard: ow_agents::Regard,
    /// The houses they own.
    homes: Vec<ow_session::KeptHome>,
    /// Whoever they had along where they came from, until they are put out
    /// beside them here.
    brings: Vec<ow_session::KeptCompanion>,
    /// How they asked to look.
    guise: Option<ow_session::Guise>,
    /// The number of the person whom they go on as since they died, or 0 for themselves.
    somebody: u64,
    /// Whether they have asked to look some way since they came.
    has_asked_look: bool,
    /// What they try on, or have just bought.
    fitting: Option<town::fitting::Fitting>,
    /// Whether their life has ended for good.
    is_over: bool,
    /// Paint on them: its colour, and the second of play it comes off.
    painted: Option<([f32; 4], f64)>,
    /// How they lie there with no health left, while they do.
    hurt: Option<hurt::Hurt>,
    /// How they sleep, while they do.
    asleep: Option<town::Asleep>,
    /// What they did since they last slept, for what they dream of.
    lived: town::Lived,
    /// The attention of the law the player has drawn.
    attention: ow_agents::Attention,
    /// What the player carries, and their money.
    inventory: Inventory,
    /// What the player has open in front of them.
    panel: Panel,
    /// Where the player was put when steps came before a door where they stood, at which its
    /// list stays open although the door is farther off than it opens from.
    put_by_steps: Option<Geodetic>,
    /// Fuel in the jetpack's tank, in kilograms.
    tank_kg: f64,
    /// Height above the ground or the sea, in metres.
    above_m: f32,
    /// Speed upward, in metres per second.
    climb_m_s: f32,
    /// Speed over the ground, in metres per second.
    speed_m_s: f32,
    runner: Runner,
    /// The challenge they began themselves, if the runner's is one.
    chosen: Option<challenges::Chosen>,
    /// What is theirs, put aside while they practise where nothing counts.
    practice: Option<Box<practice::Practice>>,
    /// How far above the ground they are put when they are put somewhere, in metres, where
    /// what they follow begins in the sky.
    aloft_m: Option<f64>,
    /// The second of play from which they may ask about challenges again.
    asks_from_s: f64,
    use_presses: u32,
    /// Whether anything has come from them: how often they had pressed each key by then is
    /// what is counted on from, as they may have come from another server.
    is_heard: bool,
    footsteps: u32,
    landings: u32,
    splashes: u32,
    world_known: bool,
    /// About how high the deck or the floor they are to be put on is, in
    /// metres above the ellipsoid, if that is known.
    deck_m: Option<f64>,
    /// How many ticks they have waited for that deck.
    deck_waited: u32,
    /// True from when they are handed over in or on a vehicle until it
    /// is put under them.
    awaits_vehicle: bool,
    /// What has happened in the scenario and has not been told yet.
    news: Vec<ScenarioEvent>,
    /// What the scenario's script keeps for this player, by name.
    kept: BTreeMap<String, ScriptValue>,
    /// Whether the scenario's script says the step in progress is done.
    script_done: bool,
    /// The step the script was last told about; it starts at the first.
    script_step: Option<usize>,
    /// Something the script said, and the second of play it is shown until.
    said: Option<(String, f64)>,
    /// Where a rip current took hold of them, and when it last carried them out, in seconds of
    /// play, until they are told that they are out of it.
    pulled: Option<(Geodetic, f64)>,
    /// The wave the player is riding, if they are on one.
    surf: Option<ow_ocean::Ride>,
    /// The car of a big wheel they are in, if they are in one.
    seat: Option<rides::Seat>,
    /// The place on a train they are in, if they are in one.
    berth: Option<trains::Berth>,
    /// The share of their speed that the weight of their bag leaves them.
    bag_pace: f64,
    /// The bench they sit on, if they do.
    sits: Option<bench::Sits>,
    /// The telescope they look through.
    looks: Option<telescopes::Looks>,
    /// The seat at a chess table they sit on: which table, and 0 for white and 1 for black.
    at_chess: Option<(usize, usize)>,
    /// The game of a pier they play, and what they do there.
    at_pier: Option<pier::AtPier>,
    /// The number of the shop the box of goods is for that they carry.
    brings_goods_to: Option<u64>,
    /// What they have from the shelves of shops and have not paid for.
    unpaid: town::goods::Unpaid,
    /// How they hang from a row of rings.
    on_rings: Option<rings::OnRings>,
    /// The swing, slide, seesaw or branch they are on.
    at_play: Option<playground::AtPlay>,
    /// The bus they ride, if they ride one.
    bus: Option<traffic::BusSeat>,
    /// The lift they ride, if they ride one.
    hoist: Option<lifts::LiftRide>,
    /// The rescue crew that has them, if one does.
    fetched: Option<far_rescue::Fetched>,
    /// The film they are or were in last.
    extra: Option<town::Extra>,
    /// The race they are in, or the last they were in.
    race: Option<town::Entrant>,
    /// The number of the last wave they caught: nobody catches the same
    /// wave twice.
    surfed: Option<i64>,
    sprinting: bool,
    /// How warm and how wet they are.
    warmth: ow_character::Warmth,
    /// The cars and craft near them that a wall keeps them from.
    behind_walls: behind_walls::BehindWalls,
    /// What they stand on that is not the ground.
    stands: stands::Stands,
    /// Whether the player is on their feet or knocked down.
    composure: ow_agents::Composure,
    /// A fall that has not begun yet.
    fall: Option<ragdoll::Fall>,
    /// Their parts while they lie limp or get up from it.
    ragdoll: Option<ragdoll::Ragdoll>,
}

impl Player {
    /// Whether they are on their feet, on nothing and in nothing, and nobody carries them.
    fn is_on_own_feet(&self) -> bool {
        self.driving.is_none()
            && self.riding.is_none()
            && self.air.is_none()
            && self.seat.is_none()
            && self.berth.is_none()
            && self.surf.is_none()
            && !self.is_carried()
            && !self.composure.is_down()
    }

    /// Takes every press there has been so far as answered.
    fn count_from(&mut self, input: &ow_session::PlayerInput) {
        self.use_presses = input.use_presses;
        self.gear_presses = input.gear_presses;
        self.grapple_presses = input.grapple_presses;
        self.choice_presses = input.choice_presses;
        self.bag_presses = input.bag_presses;
        self.wheel_presses = input.wheel_presses;
        self.push_presses = input.push_presses;
        self.phone_presses = input.phone_presses;
        self.strike_presses = input.strike_presses;
        self.picture_presses = input.picture_presses;
    }

    /// The share of their usual speed they can move at, 0 to 1: taking
    /// someone along slows a player as a raised guard does, and so do a load
    /// and a heavy bag.
    fn pace(&self, strike: &ow_bodies::StrikeRules) -> f64 {
        let grip = if self.holds.is_some() {
            strike.guard_pace.clamp(0.0, 1.0)
        } else {
            1.0
        };
        let load = self.lifts.as_ref().map_or(1.0, |load| load.pace);
        self.fighter.pace(strike) * grip * load * self.bag_pace
    }
}

struct CarUnit {
    car: Car,
    /// What kind of car it is, and the rules it goes by as it was made.
    kind: CarKind,
    made: CarRules,
    body: BodyId,
    entity: Entity,
    net_id: NetId,
    driver: Option<PeerId>,
    place: Geodetic,
    /// The compass direction the car faces, in radians.
    heading_rad: f64,
    /// The share of its strength the car has left, 0 to 1.
    health: f64,
    /// How much of its strength blows on its front, back, left and right have taken,
    /// each 0 or more.
    blows: [f64; 4],
    /// What holds its parts, and which of them hang loose or are gone.
    fixings: ow_vehicles::Fixings,
    /// What colour it is.
    look: CarLook,
    /// Whether it is electric.
    electric: bool,
    /// What it stands on.
    ground: ow_terrain::Ground,
    /// How full its tank or its battery is, 0 to 1.
    fuel: f64,
    /// The charging that is under way.
    charging: Option<charging::Charging>,
    /// How dirty it is, 0 to 1.
    dirt: f64,
    /// The washing that is under way.
    washing: Option<washing::Washing>,
    /// How far its engine, brakes and tyres have been made better.
    stages: ow_vehicles::TuneStages,
    /// What lies in its boot.
    boot: ow_inventory::Inventory,
    /// True while a mending that has been paid for is under way.
    mending: bool,
    /// The second of play at which somebody last got in, if anyone has.
    used_s: Option<f64>,
    /// Whether it is the one that a session puts out by its start.
    is_first: bool,
    /// How full of water it is, and how much of it is under water, both 0 to 1.
    full: f64,
    under: f64,
    /// The crowns and the holes of the streets about it.
    underfoot: underfoot::Underfoot,
    /// True once the car has been driven off to a neighbouring server, or written down.
    /// Its place in the list is kept, so that the numbers other cars are
    /// known by stay good, and the next car to arrive takes it.
    gone: bool,
}

/// The solids of a car: a floor and a cabin, or the bed and the boards of a trailer.
fn car_solids(kind: CarKind, rules: &CarRules) -> Vec<CarSolid> {
    let (wide, long) = (rules.width_m as f32, rules.length_m as f32);
    let balance_m = rules.balance_height_m as f32;
    // From as far over the road as its wheels let it go to a little over the balance point.
    let foot_m = CAR_CLEAR_M * (rules.wheel_radius_m / CarRules::default().wheel_radius_m) as f32;
    let floor_half_m = ((balance_m + FLOOR_OVER_M - foot_m) * 0.5).max(0.1);
    let floor_y = FLOOR_OVER_M - floor_half_m;
    // The edges of a roof are lower than its middle; a box has none.
    let (roof_m, cabin_long) = if kind.is_large() {
        (0.05, 0.48)
    } else {
        (0.2, 0.3)
    };
    let top_m = (rules.height_m as f32 - balance_m - roof_m).max(FLOOR_OVER_M + 0.3);
    let cabin_low_m = FLOOR_OVER_M + 0.02;
    let sized = |half: Vec3, y: f32| CarSolid {
        half_m: half,
        middle_m: Vec3::new(0.0, y, 0.0),
        mass_share: 0.0,
    };
    let floor = Vec3::new(wide * 0.5, floor_half_m, long * 0.5);
    let cabin_half = Vec3::new(wide * 0.45, (top_m - cabin_low_m) * 0.5, long * cabin_long);
    let mut solids = vec![
        sized(floor, floor_y),
        sized(cabin_half, (top_m + cabin_low_m) * 0.5),
    ];
    if kind == CarKind::Trailer {
        // A bed that takes a load, between boards.
        let bed_m = rules.height_m as f32 * ow_vehicles::TRAILER_BED_UP - balance_m;
        let half_wide = wide * ow_vehicles::TRAILER_BED_WIDE * 0.5;
        let board_half_m = ((rules.height_m as f32 - balance_m - bed_m) * 0.5).max(0.05);
        let boards_y = bed_m + board_half_m;
        let bed_half_m = BED_THICK_M * 0.5;
        let board = |half: Vec3, middle: Vec3| CarSolid {
            half_m: half,
            middle_m: middle,
            mass_share: 0.0,
        };
        let long_side = Vec3::new(BOARD_THICK_M * 0.5, board_half_m, long * 0.5);
        let short_side = Vec3::new(half_wide, board_half_m, BOARD_THICK_M * 0.5);
        solids = vec![sized(
            Vec3::new(wide * 0.5, bed_half_m, long * 0.5),
            bed_m - bed_half_m,
        )];
        for side in [-1.0, 1.0] {
            let beside = Vec3::new(side * half_wide, boards_y, 0.0);
            let across = Vec3::new(0.0, boards_y, side * (long - BOARD_THICK_M) * 0.5);
            solids.extend([board(long_side, beside), board(short_side, across)]);
        }
    }
    if kind == CarKind::CarCarrier {
        // A cab in front, and a flat bed behind it.
        let half_m = long * 0.5;
        let bed_from_m = half_m * (ow_vehicles::CARRIER_BED_FROM * 2.0 - 1.0);
        let bed_m = ow_vehicles::CARRIER_BED_UP_M - balance_m;
        let bed_low_m = foot_m - balance_m;
        let bed = Vec3::new(wide * 0.5, (bed_m - bed_low_m) * 0.5, half_m);
        let cab_half_m = (bed_from_m + half_m) * 0.5 - BOARD_THICK_M;
        let cab_up = ((top_m - bed_m) * 0.5).max(0.1);
        let (bed_y, cab_y) = ((bed_m + bed_low_m) * 0.5, bed_m + cab_up);
        let cab_z = cab_half_m - half_m;
        // What the cab weighs is balanced by the bed below it, and by as much at the back.
        let cab_share = (-bed_y / (cab_y - bed_y).max(1e-3)).clamp(0.0, 0.4);
        let tail = Vec3::new(wide * 0.45, (bed_m - bed_low_m) * 0.4, cab_half_m);
        return vec![
            CarSolid {
                mass_share: 1.0 - 2.0 * cab_share,
                ..sized(bed, bed_y)
            },
            CarSolid {
                half_m: Vec3::new(wide * 0.45, cab_up, cab_half_m),
                middle_m: Vec3::new(0.0, cab_y, cab_z),
                mass_share: cab_share,
            },
            CarSolid {
                half_m: tail,
                middle_m: Vec3::new(0.0, bed_y, -cab_z),
                mass_share: cab_share,
            },
        ];
    }
    // The floor times its drop equals what is over it times its lift, so that the body
    // balances at its origin.
    let over = solids.get(1).map_or(0.0, |solid| solid.middle_m.y);
    let under = solids.first().map_or(0.0, |solid| -solid.middle_m.y);
    let above = under / (over + under).max(1e-3);
    let others = (solids.len() - 1).max(1) as f32;
    for (index, solid) in solids.iter_mut().enumerate() {
        solid.mass_share = if index == 0 {
            1.0 - above
        } else {
            above / others
        };
    }
    solids
}

/// One solid of a car: half its size and where its middle is from the balance point, in
/// metres, and its share of what the car weighs.
struct CarSolid {
    half_m: Vec3,
    middle_m: Vec3,
    mass_share: f32,
}

/// How little of the pedals leaves a car carrier standing while its winch turns.
const STANDS_BELOW: f32 = 0.05;

/// How thick the bed of a trailer and the boards around it are, in metres.
const BED_THICK_M: f32 = 0.2;
const BOARD_THICK_M: f32 = 0.06;

/// How far over the road the floor of a car is, and how far over its balance point that floor
/// reaches, in metres.
const CAR_CLEAR_M: f32 = 0.27;
const FLOOR_OVER_M: f32 = 0.05;

struct Prop {
    body: BodyId,
    entity: Entity,
    mass_kg: f32,
    /// How wide, high and long it is, in metres.
    size_m: Vec3,
    /// How it sits in the water.
    loose: Option<ow_nature::Loose>,
    /// Whether it was in the water when it was last moved there.
    is_wet: bool,
    /// Whether it bursts under a vehicle.
    bursts: bool,
}

/// What is kept of a player who left, for when they come back.
struct Parked {
    place: Geodetic,
    /// How high they stood, in metres above the ellipsoid, if they did.
    deck_m: Option<f64>,
    facing_rad: f64,
    health: f64,
    /// What hurt. A player from a neighbouring server arrives sound.
    injuries: ow_bodies::Injuries,
    /// The number of the person whom they went on as, and whether their life has ended.
    fate: (u64, bool),
    /// How much attention of the law they had drawn.
    heat: f64,
    /// The best stunts they did.
    stunts: ow_games::StuntBests,
    inventory: Inventory,
    /// The errand they were on.
    errand: Option<town::Errand>,
    /// The orders they took round and the shops they own.
    work: town::Work,
    /// What people think of them.
    regard: ow_agents::Regard,
    /// The houses they own.
    homes: Vec<ow_session::KeptHome>,
    /// Whoever they had along where they came from, until they are put out
    /// beside them here.
    brings: Vec<ow_session::KeptCompanion>,
    /// The missions they have been through and the one they are on.
    missions: ow_session::KeptMissions,
    /// The car they were driving, to be put back at its wheel.
    car: Option<usize>,
    /// The car a neighbouring server handed over with them, to be put
    /// down under them.
    brought: Option<ow_session::HandedCar>,
    /// What a neighbouring server handed over with them that they were
    /// riding, to be put under them.
    rode: Option<ow_session::HandedRide>,
    /// The private number of the friend they rode along with as a neighbouring server
    /// handed them over; 0 for nobody.
    rides_with: u64,
    /// The second of play at which they left.
    left_s: f64,
    /// The moment of the world's clock when they were last here, in seconds since 1970 UTC.
    last_here_s: f64,
    /// The second of play after which it is kept no longer; without end where the world
    /// lasts.
    until_s: f64,
    /// Whether a neighbouring server handed them over.
    handed: bool,
}

/// A loose thing to put down: metres ahead, metres right, its solid shape,
/// its drawn size in metres, its colour, its drawn shape and its density in
/// kilograms per cubic metre.
type LooseThing = (f64, f64, Shape, Vec3, [f32; 4], PrimitiveShape, f32);

/// What a character or a wheel can find out about the world.
struct Around<'a> {
    frame: LocalFrame,
    ground: &'a GroundTiles,
    physics: &'a dyn PhysicsPort,
    ocean: &'a Ocean,
    /// How the water runs while the sea rises or falls.
    inflow: &'a surge::Inflow,
    seconds: f64,
    ignore: Option<BodyId>,
    rules: &'a CharacterRules,
    /// Where the people who stand in a walker's way are, in
    /// Earth-centred metres.
    people: &'a [DVec3],
    /// The ladders that are about.
    ladders: &'a [ow_built::Ladder],
    /// The trunks of trees that are about.
    stems: &'a [ladders::Stem],
    /// The escalators that are about, and how fast they go along the slope, in metres
    /// per second.
    escalators: (&'a [ow_built::Escalator], f64),
    /// How what they stand on has moved, in metres per second in the frame.
    carried_m_s: DVec3,
    /// The bodies of the cars in traffic and of trams, which come up to people of themselves.
    traffic: &'a [BodyId],
    /// The bodies of the players, behind whom nobody hides and whom nobody rises through.
    others: &'a [BodyId],
}

/// What is nearer than this to where a look begins has that in it, in metres.
const INSIDE_M: f64 = 1e-3;

impl Around<'_> {
    /// How far above a height over the frame's middle the underside of a
    /// roof or a ceiling is, in metres, if there is one within reach.
    /// Nothing is reported from inside something solid.
    fn roof_above_m(&self, height_m: f64, reach_m: f64) -> Option<f64> {
        if !self.physics.capabilities().collisions {
            return None;
        }
        let from = self.frame.to_world(DVec3::new(0.0, height_m, 0.0));
        let hit = self
            .physics
            .raycast(from, self.frame.up.as_vec3(), reach_m, self.ignore)?;
        (hit.distance_m > FOOTING_INSIDE_M).then_some(hit.distance_m)
    }

    /// The height at which the player stands who is the first thing under `below_m` over the
    /// frame's middle, in metres, if it is a player.
    fn stands_by_m(&self, below_m: f64) -> Option<f64> {
        if !self.physics.capabilities().collisions {
            return None;
        }
        let from = self.frame.to_world(DVec3::new(0.0, below_m, 0.0));
        let down = (self.frame.up * -1.0).as_vec3();
        let hit = (self.physics).raycast(from, down, FOOTING_REACH_M, self.ignore)?;
        (self.others.contains(&hit.body)).then_some(below_m - hit.distance_m - self.rules.height_m)
    }

    /// What the physics adapter has in the way of a move.
    fn sweep_solid(&self, feet: DVec3, motion: DVec3) -> Option<Blocked> {
        self.sweep_body(feet, motion).map(|(blocked, _)| blocked)
    }

    /// What the physics adapter has in the way of a move, and which
    /// body it is.
    fn sweep_body(&self, feet: DVec3, motion: DVec3) -> Option<(Blocked, BodyId)> {
        self.sweep_tall(feet, motion, self.rules.height_m)
    }

    /// The same for a body that reaches `height_m` up from its feet.
    fn sweep_tall(&self, feet: DVec3, motion: DVec3, height_m: f64) -> Option<(Blocked, BodyId)> {
        // The body from step height up, so kerbs and low steps do not block.
        let radius = self.rules.radius_m;
        let lift = self.rules.step_height_m;
        let half = ((height_m - lift) * 0.5 - radius).max(0.01);
        let middle = feet + DVec3::new(0.0, lift + half + radius, 0.0);
        let body = Shape::Capsule {
            half_height_m: half as f32,
            radius_m: radius as f32,
        };
        self.sweep_shape(&body, middle, self.frame.orientation(), motion)
    }

    /// What the physics adapter has in the way of a shape that is moved
    /// from `middle` in the frame, turned as `rotation` in the world says.
    fn sweep_shape(
        &self,
        shape: &Shape,
        middle: DVec3,
        rotation: DQuat,
        motion: DVec3,
    ) -> Option<(Blocked, BodyId)> {
        if !self.physics.capabilities().shape_casts {
            return None;
        }
        let distance = motion.length();
        if distance <= f64::EPSILON {
            return None;
        }
        let from = Transform::from_translation(self.frame.to_world(middle))
            .with_rotation(rotation.as_quat());
        let direction = self.frame.direction_to_world(motion).as_vec3();
        let hit = self
            .physics
            .cast_shape(shape, from, direction, distance, self.ignore)?;
        Some((
            Blocked {
                distance_m: hit.distance_m,
                normal: self
                    .frame
                    .direction_to_local(hit.normal.as_dvec3())
                    .as_vec3(),
            },
            hit.body,
        ))
    }

    fn geodetic(&self, east_m: f64, south_m: f64) -> Geodetic {
        Geodetic::from_ecef(self.frame.to_world(DVec3::new(east_m, 0.0, south_m)))
    }
}

/// The figure of somebody who keeps low on their feet.
fn crouches_as(character: &Character) -> StandIn {
    match character.looks_out() {
        Some(LooksOut::Left) => StandIn::LookingLeft,
        Some(LooksOut::Right) => StandIn::LookingRight,
        Some(LooksOut::Over) => StandIn::LookingOver,
        None if character.is_in_cover() => StandIn::InCover,
        None => StandIn::Crouching,
    }
}

/// The height of what stands above the terrain under a place, in metres
/// above the ellipsoid, for something that is to stand about `deck_m`
/// high. `None` when nothing there is near that height.
fn deck_under(physics: &dyn PhysicsPort, at: Geodetic, deck_m: f64, terrain_m: f64) -> Option<f64> {
    let from_m = deck_m + FOOTING_STEP_M;
    if from_m <= terrain_m || !physics.capabilities().collisions {
        return None;
    }
    let from = Geodetic::new(at.latitude_rad, at.longitude_rad, from_m);
    let down = LocalFrame::at(from).up * -1.0;
    let reach_m = (from_m - terrain_m).min(2.0 * FOOTING_STEP_M);
    let hit = physics.raycast(from.to_ecef(), down.as_vec3(), reach_m, None)?;
    Some(from_m - hit.distance_m)
}

/// The height of the top of something solid that hangs so low over the ground at a place that
/// nobody could stand under it, in metres above the ellipsoid: a road near the end of its
/// bridge. `ignore` is the body of whoever asks. `None` where there is no such thing, and under
/// what does not belong to the town, as a car.
fn low_deck_over(
    (physics, ground): (&dyn PhysicsPort, &GroundTiles),
    at: Geodetic,
    terrain_m: f64,
    ignore: Option<BodyId>,
) -> Option<f64> {
    if !physics.capabilities().collisions {
        return None;
    }
    let ray = |height_m: f64, sign: f64, reach_m: f64| {
        let from = Geodetic::new(at.latitude_rad, at.longitude_rad, height_m);
        let way = LocalFrame::at(from).up * sign;
        physics
            .raycast(from.to_ecef(), way.as_vec3(), reach_m, ignore)
            .filter(|hit| ground.is_town(hit.body))
            .map(|hit| hit.distance_m)
    };
    let from_m = terrain_m + LOW_DECK_M.0;
    let room_m = ray(from_m, 1.0, LOW_DECK_M.1 - LOW_DECK_M.0)?;
    let above_m = from_m + room_m + DECK_THICK_M;
    Some(above_m - ray(above_m, -1.0, DECK_THICK_M)?)
}

/// The height of the top of something solid that stands on the floor at a place and is no higher
/// than [`LOW_TOP_M`], such as the platform of a tram stop, in metres above the ellipsoid.
/// `ignore` is the body of whoever asks.
fn low_top_over(
    (physics, ground): (&dyn PhysicsPort, &GroundTiles),
    at: Geodetic,
    floor_m: f64,
    ignore: Option<BodyId>,
) -> Option<f64> {
    if !physics.capabilities().collisions {
        return None;
    }
    let from_m = floor_m + LOW_TOP_M;
    let from = Geodetic::new(at.latitude_rad, at.longitude_rad, from_m);
    let down = LocalFrame::at(from).up * -1.0;
    let hit = physics.raycast(from.to_ecef(), down.as_vec3(), LOW_TOP_M, ignore)?;
    let top_m = from_m - hit.distance_m;
    (ground.is_town(hit.body) && hit.distance_m > 0.0 && top_m > floor_m + LOW_TOP_LEAST_M)
        .then_some(top_m)
}

/// Whether a car at a place lies so deep in the water that nobody drives it, with the sea
/// at `sea_m`.
fn is_sunk(ground: &GroundTiles, sea_m: f64, place: Geodetic) -> bool {
    let (latitude, longitude) = (place.latitude_rad, place.longitude_rad);
    let is_under = |level_m: f64| level_m - place.height_m > SUNK_M;
    let basin_m = ground
        .basin_at(latitude, longitude)
        .and_then(|footing| footing.water_m);
    let floor_m = ground.floor_m(latitude, longitude, place.height_m);
    basin_m.is_some_and(is_under)
        || (floor_m.is_some_and(|floor_m| floor_m < sea_m) && is_under(sea_m))
}

/// The terrain's height and unit normal (east, up, south) at a place, or those of the
/// roadway of a tunnel that the place is in.
fn terrain_at(ground: &GroundTiles, at: Geodetic) -> Option<(f64, Vec3)> {
    let height = ground.floor_m(at.latitude_rad, at.longitude_rad, at.height_m)?;
    if ground.cave_floor_m(at).is_some() {
        // The floor of a cave is as level, and may lie over the ground before its mouth.
        return Some((height, Vec3::Y));
    }
    if ground.has_tunnel(at.latitude_rad, at.longitude_rad)
        && height < ground.undug_m(at.latitude_rad, at.longitude_rad)?
    {
        // A roadway is all but level.
        return Some((height, Vec3::Y));
    }
    if ground.basin_at(at.latitude_rad, at.longitude_rad).is_some() {
        // The floor and the rim of a pool are level.
        return Some((height, Vec3::Y));
    }
    let d_lat = SLOPE_SPAN_M / EARTH_RADIUS_M;
    let d_lon = d_lat / at.latitude_rad.cos().max(0.01);
    let north = ground
        .height_m(at.latitude_rad + d_lat, at.longitude_rad)
        .unwrap_or(height);
    let east = ground
        .height_m(at.latitude_rad, at.longitude_rad + d_lon)
        .unwrap_or(height);
    // The surface rises by (east - height) going east and (north - height)
    // going north, which is -Z.
    let normal = Vec3::new(
        -((east - height) / SLOPE_SPAN_M) as f32,
        1.0,
        ((north - height) / SLOPE_SPAN_M) as f32,
    )
    .normalize_or(Vec3::Y);
    Some((height, normal))
}

impl Surroundings for Around<'_> {
    fn ground(&self, east_m: f64, south_m: f64, below_m: f64) -> Option<Ground> {
        let mut at = self.geodetic(east_m, south_m);
        at.height_m = below_m;
        let (terrain, normal) = terrain_at(self.ground, at)?;
        let mut best = Ground {
            height_m: terrain,
            normal,
        };
        // Roofs, decks and anything else solid above the terrain.
        let drop = below_m - terrain;
        if drop > 0.0 && self.physics.capabilities().collisions {
            let from = self.frame.to_world(DVec3::new(east_m, below_m, south_m));
            let down = (self.frame.up * -1.0).as_vec3();
            if let Some(hit) = self.physics.raycast(from, down, drop, self.ignore) {
                // Whoever a car in traffic has come over is not to rise through it, and two
                // people in one place are not to climb each other into the sky.
                let gives_way = self.traffic.contains(&hit.body) || self.others.contains(&hit.body);
                let is_inside = hit.distance_m < INSIDE_M && gives_way;
                let height_m = if is_inside {
                    below_m - self.rules.step_height_m
                } else {
                    below_m - hit.distance_m
                };
                if height_m > best.height_m {
                    best = Ground {
                        height_m,
                        normal: self
                            .frame
                            .direction_to_local(hit.normal.as_dvec3())
                            .as_vec3(),
                    };
                }
            }
        }
        // The steps of an escalator are as good as a slope to whoever is on them.
        if let Some((_, over_m)) = escalators::under(self, DVec3::new(east_m, below_m, south_m))
            && over_m <= 0.0
            && over_m > -escalators::WITHIN_M
            && best.height_m - (below_m + over_m) < escalators::STEP_M
        {
            best.height_m = below_m + over_m;
        }
        Some(best)
    }

    fn floor_m_s(&self, feet: DVec3) -> DVec3 {
        escalators::under(self, feet)
            .filter(|(_, over_m)| over_m.abs() < escalators::STEP_M)
            .map_or(self.carried_m_s, |(escalator, _)| {
                self.frame
                    .direction_to_local(escalator.moves_m_s(self.escalators.1))
            })
    }

    fn water_m(&self, east_m: f64, south_m: f64) -> Option<f64> {
        let at = self.geodetic(east_m, south_m);
        let terrain = self.ground.height_m(at.latitude_rad, at.longitude_rad)?;
        let basin = self.ground.basin_at(at.latitude_rad, at.longitude_rad);
        if let Some(level_m) = basin.and_then(|footing| footing.water_m)
            && level_m > self.ocean.level_m()
        {
            return Some(level_m);
        }
        // Water stands wherever the ground is below the sea's own level.
        let depth_m = self.ocean.level_m() - terrain;
        if depth_m <= 0.02 {
            return None;
        }
        let (east, north) = sea_map(at);
        Some(self.ocean.height_over_m(east, north, self.seconds, depth_m))
    }

    fn current_m_s(&self, east_m: f64, south_m: f64) -> DVec3 {
        let at = self.geodetic(east_m, south_m);
        self.inflow.at(at, self.ground, self.ocean.level_m())
    }

    fn ladder(&self, at: DVec3) -> Option<ow_character::Ladder> {
        ladders::nearest(self.ladders, &self.frame, at)
            .or_else(|| ladders::nearest_stem(self.stems, &self.frame, at))
    }

    fn sweep(&self, feet: DVec3, motion: DVec3) -> Option<Blocked> {
        self.sweep_low(feet, motion, self.rules.height_m)
    }

    fn has_room(&self, feet: DVec3, from_m: f64, to_m: f64) -> bool {
        // A ball a little narrower than the body goes up from where its top is.
        let radius = self.rules.radius_m * 0.9;
        let middle = feet + DVec3::new(0.0, from_m - radius, 0.0);
        let ball = Shape::Sphere {
            radius_m: radius as f32,
        };
        let up = DVec3::new(0.0, (to_m - from_m).max(0.0), 0.0);
        self.sweep_shape(&ball, middle, self.frame.orientation(), up)
            .is_none()
    }

    fn shelter(&self, feet: DVec3, motion: DVec3, height_m: f64) -> Option<Blocked> {
        self.sweep_tall(feet, motion, height_m)
            .filter(|(_, body)| !self.traffic.contains(body) && !self.others.contains(body))
            .map(|(blocked, _)| blocked)
    }

    fn sweep_low(&self, feet: DVec3, motion: DVec3, height_m: f64) -> Option<Blocked> {
        let solid = self
            .sweep_tall(feet, motion, height_m)
            .map(|(blocked, _)| blocked);
        // Someone standing in the way: both are as wide as the rules say.
        let apart_m = self.rules.radius_m * 2.0;
        let person = self
            .people
            .iter()
            .filter_map(|at| {
                let middle = self.frame.to_local(*at);
                if (middle.y - feet.y).abs() > self.rules.height_m {
                    return None;
                }
                Blocked::by_disc(
                    (feet.x, feet.z),
                    (motion.x, motion.z),
                    (middle.x, middle.z),
                    apart_m,
                )
            })
            .min_by(|a, b| a.distance_m.total_cmp(&b.distance_m));
        match (solid, person) {
            (Some(solid), Some(person)) => Some(if person.distance_m < solid.distance_m {
                person
            } else {
                solid
            }),
            (solid, person) => solid.or(person),
        }
    }
}

/// The simulation of play, as a server module.
pub struct PlayServer {
    config: PlayConfig,
    ground: GroundTiles,
    /// The rules of people, cars and all other gear as they come to in this world.
    character_rules: CharacterRules,
    car_rules: CarRules,
    laws: laws::Laws,
    /// How players asked to look who have not been given it yet.
    guises: BTreeMap<PeerId, Option<ow_session::Guise>>,
    players: BTreeMap<PeerId, Player>,
    friends: friends::Friends,
    inspect: inspect::Inspect,
    cars: Vec<CarUnit>,
    crafts: Vec<CraftUnit>,
    /// Whether the aeroplane, the motorcycle, the boat, the submersible, the
    /// bicycle and the helicopter have been dealt with: put out, or found to have nowhere to go.
    craft_spawned: [bool; 6],
    gear: GearRules,
    /// How loose things float and sink.
    afloat: ow_nature::AfloatRules,
    town: Town,
    traffic: traffic::Traffic,
    trams: trams::Trams,
    railway: railway::Railway,
    pads: pads::Pads,
    car_park_arms: car_park_arms::Arms,
    fun_runs: fun_run::FunRuns,
    street_race: street_race::StreetRaces,
    calming: town::calming::Calming,
    gala: gala::Gala,
    ladders: ladders::Ladders,
    lift_rules: ow_assembly::LiftRules,
    escalator_rules: ow_assembly::EscalatorRules,
    lift_watch: LiftWatch,
    scooters: scooters::Scooters,
    horses: horses::Horses,
    kerb: kerb::Kerb,
    /// The alarms of the cars there.
    alarms: alarms::Alarms,
    wildlife: wildlife::Wildlife,
    damage: damage::Damage,
    noise: noise::Hearsay,
    quakes: quake::Quakes,
    slides: slide::Slides,
    works: traffic::Works,
    breakdowns: traffic::Breakdowns,
    brigade: brigade::Brigade,
    hydrants: hydrants::Hydrants,
    /// The buckets that hang under helicopters.
    buckets: bucket::Buckets,
    /// What hangs on lines under helicopters.
    slings: sling::Slings,
    /// The boats that are towed behind others.
    boat_tows: Vec<boat_tow::BoatTow>,
    machines: machines::Machines,
    /// The water mains under the roads.
    water_mains: water_mains::WaterMains,
    gas: gas::GasMains,
    car_fires: car_fires::CarFires,
    cordons: cordon::Cordons,
    scenes: scenes::Scenes,
    blasts: blast::Blasts,
    collapses: collapse::Collapses,
    bridges: bridges::Bridges,
    holes: dig::Holes,
    castles: sandcastle::Castles,
    orchard: orchard::Orchard,
    takings: takings::Takings,
    growth: growing::Growth,
    gardens: garden::Gardens,
    wishes: wishes::Wishes,
    /// The parking meters, and the cars left at them.
    meters: meters::Meters,
    carpentry: carpentry::Carpentry,
    detectors: detector::Detectors,
    medics: medics::Medics,
    /// The number of the life of the player whose game it is, or 0 for one that is not kept yet.
    life_number: u32,
    /// What has come of players who were badly hurt.
    hurt_watch: hurt::HurtWatch,
    sleep_watch: SleepWatch,
    haulouts: haulout::Haulouts,
    /// The boats out at sea that are solid.
    hulls: voyages::Hulls,
    telescopes: telescopes::Telescopes,
    lines: lines::Lines,
    felling: ow_destruction::FellingRules,
    chess: chess::Tables,
    pier: pier::Pier,
    rings: rings::Rows,
    playgrounds: playground::Playgrounds,
    diving: diving::Diving,
    exercise: exercise::Exercise,
    stunt_counts: ow_games::StuntCounts,
    treetops: treetops::Treetops,
    underground: drains::Underground,
    camp: town::Camp,
    /// The dust devils near players.
    whirls: whirls::Whirls,
    /// The waterspouts over the sea.
    waterspouts: waterspouts::Waterspouts,
    /// What hangs on things by balloons and is pushed by thrusters.
    lifters: lifters::Lifters,
    flowers: flowers::Flowers,
    window_cleaners: window_cleaners::WindowCleaners,
    snakes: snakes::Snakes,
    skunks: skunks::Skunks,
    rescues: rescue::Rescues,
    far: far_rescue::FarRescues,
    pets: pet::Pets,
    fishing: fishing::Fishing,
    equipment: equipment::Equipment,
    garage: garage::Garage,
    cab_rules: ow_economy::CabRules,
    /// How many cabs have come along the roads.
    cabs_sent: u64,
    signal_rules: ow_assembly::SignalRules,
    /// When phones warn of the weather.
    warning_rules: ow_weather::WarningRules,
    air_rules: ow_weather::AirRules,
    houses: town::Houses,
    households: town::Households,
    /// The doors, taps and beds in those that stand open.
    fixtures: town::Fixtures,
    /// The buildings of flats whose street doors stand open.
    blocks: town::Blocks,
    missions: town::Missions,
    haul: haul::Haul,
    hitches: hitch::Hitches,
    yards: yards::Yards,
    station_yards: stations::StationYards,
    surf: surf::Surfing,
    rides: rides::Rides,
    landmarks: landmarks::Landmarks,
    mods: mods::Mods,
    places: places::Places,
    /// How many times people of mods and places have said something.
    places_talked: u32,
    trains: trains::Trains,
    courts: volley::Courts,
    sports: sport::Sports,
    golf: golf::Courses,
    laps: laps::Laps,
    occasions: occasions::Occasions,
    surprises: surprises::Surprises,
    /// The boats on the berths of harbours.
    berths: berths::Berths,
    power: power::Power,
    /// The power, the water and the telephone of each quarter.
    supplies: supply::Supplies,
    /// The burglar and fire alarms of buildings.
    bells: bells::Bells,
    surges: surge::Surges,
    /// The sea's waves and what raises them.
    swell: swell::Swell,
    /// When the grunion come ashore.
    /// The eclipse there is over the start now, if any.
    eclipse: Option<eclipses::Eclipse>,
    runs: grunion::Runs,
    /// When fireworks are let off.
    shows: ow_agents::ShowRules,
    /// How bodies fall limp.
    /// How sitting down does someone good.
    rest_rules: ow_character::RestRules,
    refresh_rules: ow_character::RefreshRules,
    /// How cars and people take turns when many play.
    crowd_rules: turns::CrowdRules,
    /// Where nobody can be harmed.
    safety: safety::Safety,
    refresh_watch: refresh::RefreshWatch,
    use_watch: uses::UseWatch,
    warmth_rules: ow_character::WarmthRules,
    ragdoll_rules: ow_bodies::RagdollRules,
    /// What clients across a network are sent, and how often.
    view_rules: ow_session::ViewRules,
    /// Who may join and how long a place is kept for someone who left.
    lobby_rules: crate::LobbyRules,
    /// How far voices carry.
    voice_rules: crate::VoiceRules,
    /// Players who left a short while ago, by the private number of
    /// their device: where they were and what they had.
    parked: BTreeMap<u64, Parked>,
    /// Players a neighbour handed over at the wheel, and the car each
    /// is waiting to be given.
    arriving: BTreeMap<PeerId, ow_session::HandedCar>,
    /// The players handed over riding who have not been given what
    /// they rode yet.
    arriving_rides: BTreeMap<PeerId, ow_session::HandedRide>,
    /// Clients told to move to a neighbour, and when, in seconds of
    /// play.
    moved: BTreeMap<PeerId, f64>,
    /// What the neighbouring servers show of theirs near the edge, by
    /// the neighbour's name and its own identifier for the thing.
    across: BTreeMap<(String, u64), handover::HeldAcross>,
    /// How many of those are players and their vehicles, and how many
    /// townspeople and cars in traffic, when it was last said.
    across_told: (usize, usize),
    /// Where the neighbours' players who can see over the edge are.
    viewers: Vec<Geodetic>,
    /// What an experiment does to the town, and what it looks at.
    trial: Option<Box<trial::Underway>>,
    /// The areas of the neighbours heard from of late: they put out the
    /// townspeople and the traffic there, and this server does not.
    ceded: Vec<ow_session::ServerArea>,
    /// Clients sent here whose handover has yet to arrive, and since
    /// when, in seconds of play.
    waiting: BTreeMap<PeerId, f64>,
    script: script::ScenarioScript,
    /// What the scenario has put into the world.
    stage: stage::Stage,
    /// What is kept about the challenges players begin themselves.
    challenges: challenges::Challenges,
    /// What tells this scenario by these rules from any other.
    course: u32,
    playback: Option<replay::Playback>,
    /// The configuration as it was given, for a recording's first lines.
    config_at_start: PlayConfig,
    /// The mission that the session was started for, as text, which a
    /// recording of it keeps for its scenario.
    given_mission: Option<String>,
    /// That mission where nobody in it offers it: the first player begins it at once.
    given_at_once: Option<Scenario>,
    time_rules: TimeRules,
    /// World seconds this server's clock has been put forward to keep
    /// time with its neighbours.
    clock_lead_s: f64,
    weather_model: WeatherModel,
    /// The land through the year, and the wild plants near the players.
    year: ow_ecology::YearModel,
    thicket: thicket::Thicket,
    /// The weather of this tick where the first player is.
    weather: Weather,
    /// The kind of weather last written to the log.
    weather_told: Option<WeatherKind>,
    props: Vec<Prop>,
    /// How the motorcycle and the other vehicles have gone.
    craft_watch: CraftWatch,
    world_spawned: bool,
    /// The cars of the save the session was carried on from, besides the
    /// first, that wait for the ground they stand on.
    cars_due: Vec<ow_session::SavedCar>,
    /// What there is to ride in the save that is not put out yet.
    crafts_due: Vec<ow_session::KeptCraft>,
    /// The player whose own world it is: the first to come into one that is not a server's.
    host: Option<PeerId>,
    mending: mending::Mending,
    /// How many ticks the car has waited for the deck it is to stand on.
    spawn_waited: u32,
    origin: Option<DVec3>,
    rule_problem: Option<String>,
    /// Something about the save the session was carried on from that the
    /// player should be told.
    load_problem: Option<String>,
}

/// A colour of red, green and blue as one that nothing shows through.
fn opaque([red, green, blue]: [f32; 3]) -> [f32; 4] {
    [red, green, blue, 1.0]
}

/// Where somebody is who gets out of a car to a place beside its middle, and whether they fall
/// from there: a car may hang from balloons, or stand on a floor of a garage that the map does
/// not know as ground.
fn steps_down(ground: &GroundTiles, beside: DVec3) -> (Geodetic, bool) {
    let place = Geodetic::from_ecef(beside);
    let ground_m = ground.surface_m(place.latitude_rad, place.longitude_rad, place.height_m);
    let height_m = ground_m.filter(|ground_m| place.height_m - ground_m < STEPS_DOWN_M);
    let falls = height_m.is_none() && ground_m.is_some();
    let height_m = height_m.unwrap_or(place.height_m);
    (Geodetic { height_m, ..place }, falls)
}

impl PlayServer {
    /// A play session that has not started yet.
    pub fn new(mut config: PlayConfig) -> Self {
        let bus_lines = config.bus_lines.clone();
        // A mission is offered on the street, and nothing a session is about.
        let mut given_mission = None;
        let mut given_id = None;
        let mut given_at_once = None;
        let mut offers_missions = false;
        if !config.scenario.is_mission() && !config.scenario.steps.is_empty() {
            // Nobody calls out to a player who has something else to do.
            config.missions.clear();
        } else {
            offers_missions = true;
        }
        if config.scenario.practice.is_some() {
            // Whoever is first is taken there at once, and may ask for it again.
            let given = std::mem::replace(&mut config.scenario, free_play());
            config.practice = Some(given.clone());
            given_at_once = Some(given);
        }
        if config.scenario.is_mission() {
            given_mission = Some(config.scenario.to_text());
            // One given in a file stands for the one of its name that ships. What it comes after
            // is taken to have been.
            let mut given = std::mem::replace(&mut config.scenario, free_play());
            given.suppose_what_it_follows(&ow_scenario::Past::default());
            given_id = Some(given.id.clone());
            match config.missions.iter_mut().find(|it| it.id == given.id) {
                _ if given.offered_by().is_none() && given.start.is_some() => {
                    given_at_once = Some(given);
                }
                Some(shipped) => *shipped = given,
                None => config.missions.push(given),
            }
        }
        let mut load_problem = None;
        // A server's own save says nothing of where its players start.
        let is_a_servers = config.load.as_ref().is_some_and(|save| save.is_a_servers);
        if let Some(save) = config.load.as_ref().filter(|_| is_a_servers) {
            config.start_time = WorldTime::from_unix_seconds(save.world_seconds);
            config.weather_seed = save.weather_seed;
            config.state = save.state.clone();
        }
        if let Some(save) = config.load.as_ref().filter(|_| !is_a_servers) {
            config.start = Geodetic::new(save.latitude_rad, save.longitude_rad, 0.0);
            // Whoever saved at the wheel wakes standing beside the car.
            if let Some(car) = &save.car {
                let car_at = Geodetic::new(car.latitude_rad, car.longitude_rad, 0.0);
                let frame = LocalFrame::at(car_at);
                let apart = frame.to_local(config.start.to_ecef());
                if hypot(apart.x, apart.z) < WAKE_BESIDE_CAR_M {
                    let ahead = ow_character::heading_vector(car.heading_rad);
                    let left = DVec3::new(ahead.z, 0.0, -ahead.x);
                    let mut beside = Geodetic::from_ecef(frame.to_world(left * WAKE_BESIDE_CAR_M));
                    beside.height_m = 0.0;
                    config.start = beside;
                }
            }
            config.heading_rad = save.facing_rad;
            config.start_time = WorldTime::from_unix_seconds(save.world_seconds);
            config.weather_seed = save.weather_seed;
            config.state = save.state.clone();
            config.aloft_m = None;
            config.deck_m = save.height_m;
        }
        if config.load.is_some() && config.record {
            config.record = false;
            load_problem = Some("a session carried on from a save is not recorded".to_owned());
        }
        let book = config
            .load
            .as_ref()
            .map(|save| save.damage.clone())
            .unwrap_or_default();
        let kept_pets = config
            .load
            .as_ref()
            .map(|save| save.pets.clone())
            .unwrap_or_default();
        let kept_garden = config
            .load
            .as_ref()
            .map_or_else(Default::default, |save| save.garden.clone());
        let kept_bridges = config
            .load
            .as_mut()
            .map(|save| std::mem::take(&mut save.bridges))
            .unwrap_or_default();
        let kept_marks = config
            .load
            .as_mut()
            .map(|save| std::mem::take(&mut save.marks))
            .unwrap_or_default();
        let kept_taken = config
            .load
            .as_mut()
            .map(|save| std::mem::take(&mut save.taken))
            .unwrap_or_default();
        let kept_faults = config
            .load
            .as_mut()
            .map(|save| std::mem::take(&mut save.faults))
            .unwrap_or_default();
        let weather_seed = config.weather_seed;
        let mut made = laws::Models::preset(config.arcade);
        let mut cars_due = config
            .load
            .as_ref()
            .map(|save| save.other_cars.clone())
            .unwrap_or_default();
        // The first car waits like the others where it was left far from where play starts.
        let start = config.start.to_ecef();
        if let Some(save) = &mut config.load
            && let Some(car) = &save.car
            && Geodetic::new(car.latitude_rad, car.longitude_rad, config.start.height_m)
                .to_ecef()
                .distance(start)
                > PUT_OUT_WITHIN_M
        {
            cars_due.push(car.clone());
            save.car = None;
        }
        let crafts_due = config
            .load
            .as_ref()
            .map(|save| save.crafts.clone())
            .unwrap_or_default();
        let mut afloat = ow_nature::AfloatRules::default();
        let mut economy = EconomyRules::default();
        let mut work_rules = ow_economy::WorkRules::default();
        let mut hire_rules = ow_economy::HireRules::default();
        let mut fare_rules = ow_economy::FareRules::default();
        let mut round_rules = ow_economy::RoundRules::default();
        let mut till_rules = ow_economy::TillRules::default();
        let mut tenancy_rules = ow_economy::TenancyRules::default();
        let mut rebuild_rules = ow_economy::RebuildRules::default();
        let mut festival_rules = ow_agents::FestivalRules::default();
        let mut supply_rules = ow_economy::SupplyRules::default();
        let mut trade_rules = ow_economy::TradeRules::default();
        let mut mission_rules = ow_scenario::MissionRules::default();
        let mut theft_rules = ow_agents::TheftRules::default();
        let mut alarms = alarms::Alarms::default();
        let mut meters = meters::Meters::default();
        let mut regard_rules = ow_agents::RegardRules::default();
        let mut street_rules = ow_agents::StreetRules::default();
        let mut chance = ow_rules::ChanceRules::default();
        let mut run_rules = ow_agents::RunRules::default();
        let mut daily_rules = ow_agents::DailyRules::default();
        let mut group_rules = ow_agents::GroupRules::default();
        let mut night_rules = ow_agents::NightRules::default();
        let mut quarrel_rules = ow_agents::QuarrelRules::default();
        let mut delivery_rules = ow_economy::DeliveryRules::default();
        let mut goods_rules = ow_economy::GoodsRules::default();
        let mut life_rules = ow_agents::LifeRules::default();
        let mut show_rules = ow_agents::ShowRules::default();
        let mut holiday_rules = ow_agents::HolidayRules::default();
        let mut beach_rules = ow_agents::BeachRules::default();
        let mut find_rules = ow_agents::FindRules::default();
        let mut march_rules = ow_agents::MarchRules::default();
        let mut calm_rules = ow_agents::CalmRules::default();
        let mut street_race_rules = ow_agents::StreetRaceRules::default();
        let mut surprise_rules = surprises::Rules::default();
        let mut whirl_rules = whirls::WhirlRules::default();
        let mut spout_rules = ow_weather::SpoutRules::default();
        let mut lifter_rules = ow_character::LifterRules::default();
        let mut time_rules = TimeRules::default();
        let mut inspect_rules = ow_inspect::InspectRules::default();
        let mut traffic_rules = ow_traffic::TrafficRules::default();
        let mut journey_rules = ow_traffic::JourneyRules::default();
        let mut collection_rules = ow_traffic::CollectionRules::default();
        let mut ice_cream_rules = ow_traffic::IceCreamRules::default();
        let mut school_rules = ow_traffic::SchoolRules::default();
        let mut tram_rules = ow_traffic::TramRules::default();
        let mut railway_rules = ow_traffic::RailwayRules::default();
        let mut wildlife_rules = ow_wildlife::WildlifeRules::default();
        let mut territory_rules = ow_wildlife::TerritoryRules::default();
        let mut weather_rules = WeatherRules::default();
        let mut ecology_rules = ow_ecology::EcologyRules::default();
        let mut destruction_rules = ow_destruction::DestructionRules::default();
        let mut brigade_rules = ow_destruction::BrigadeRules::default();
        let mut bucket_rules = ow_flight::BucketRules::default();
        let mut sling_rules = ow_flight::SlingRules::default();
        let mut hydrant_rules = ow_destruction::HydrantRules::default();
        let mut gas_rules = ow_destruction::GasRules::default();
        let mut cordon_rules = ow_destruction::CordonRules::default();
        let mut scene_rules = ow_destruction::SceneRules::default();
        let mut car_fire_rules = ow_destruction::CarFireRules::default();
        let mut bridge_rules = ow_destruction::BridgeRules::default();
        let mut structure_rules = ow_destruction::StructureRules::default();
        let mut mending_rules = ow_destruction::MendingRules::default();
        let mut blast_rules = ow_destruction::BlastRules::default();
        let mut growth_rules = ow_ecology::GrowthRules::default();
        let mut dig_rules = ow_destruction::DigRules::default();
        let mut castle_rules = ow_destruction::SandcastleRules::default();
        let mut carpentry_rules = ow_carpentry::CarpentryRules::default();
        let built_due = config
            .load
            .as_ref()
            .map(|save| save.built.clone())
            .unwrap_or_default();
        let mut buried_rules = ow_destruction::BuriedRules::default();
        let mut main_rules = ow_destruction::MainRules::default();
        let mut fire_rules = ow_destruction::FireRules::default();
        let mut conflict_rules = ow_agents::ConflictRules::default();
        let mut law_rules = ow_agents::LawRules::default();
        let mut quake_rules = ow_destruction::QuakeRules::default();
        let mut slide_rules = ow_destruction::SlideRules::default();
        let mut works_rules = ow_traffic::WorksRules::default();
        let mut refuel_rules = ow_traffic::RefuelRules::default();
        let mut breakdown_rules = ow_traffic::BreakdownRules::default();
        let mut emergency_rules = ow_traffic::EmergencyRules::default();
        let mut haulout_rules = ow_wildlife::HauloutRules::default();
        let mut snake_rules = ow_wildlife::SnakeRules::default();
        let mut skunk_rules = ow_wildlife::SkunkRules::default();
        let mut rescue_rules = ow_ocean::RescueRules::default();
        let mut far_rescue_rules = ow_traffic::FarRescueRules::default();
        let mut dog_rules = ow_wildlife::DogRules::default();
        let mut pet_rules = ow_wildlife::PetRules::default();
        let mut fishing_rules = ow_wildlife::FishingRules::default();
        let mut shot_rules = ow_flight::ShotRules::default();
        let mut garage = garage::Garage::default();
        let mut cab_rules = ow_economy::CabRules::default();
        let mut hall_rules = ow_economy::HallRules::default();
        let mut lift_rules = ow_assembly::LiftRules::default();
        let mut escalator_rules = ow_assembly::EscalatorRules::default();
        let mut property_rules = ow_economy::PropertyRules::default();
        let mut visit_rules = ow_agents::VisitRules::default();
        let mut rest_rules = ow_character::RestRules::default();
        let mut refresh_rules = ow_character::RefreshRules::default();
        let mut crowd_rules = turns::CrowdRules::default();
        let mut warmth_rules = ow_character::WarmthRules::default();
        let mut hitch_rules = ow_vehicles::HitchRules::default();
        let mut handling_rules = ow_character::HandlingRules::default();
        let mut line_rules = ow_character::LineRules::default();
        let mut felling_rules = ow_destruction::FellingRules::default();
        let mut surf_rules = ow_ocean::SurfRules::default();
        let mut wheel_rules = ow_assembly::WheelRules::default();
        let mut train_rules = ow_assembly::TrainRules::default();
        let mut volley_rules = ow_games::VolleyballRules::default();
        let mut chess_rules = ow_games::ChessRules::default();
        let mut pier_rules = ow_games::PierRules::default();
        let mut exercise_rules = ow_games::ExerciseRules::default();
        let mut playground_rules = ow_games::PlaygroundRules::default();
        let mut diving_rules = ow_games::DivingRules::default();
        let mut drain_rules = ow_assembly::DrainRules::default();
        let mut sewer_rules = ow_assembly::SewerRules::default();
        let mut stunt_counts = ow_games::StuntCounts::default();
        let mut rings_rules = ow_games::RingsRules::default();
        let mut tennis_rules = ow_games::TennisRules::default();
        let mut golf_rules = ow_games::GolfRules::default();
        let mut arm_rules = car_park_arms::ArmRules::default();
        let mut gala_rules = ow_agents::GalaRules::default();
        let mut lap_rules = ow_games::LapRules::default();
        let mut basketball_rules = ow_games::BasketballRules::default();
        let mut soccer_rules = ow_games::SoccerRules::default();
        let mut baseball_rules = ow_games::BaseballRules::default();
        let mut football_rules = ow_games::FootballRules::default();
        let mut catch_rules = ow_games::CatchRules::default();
        let mut power_rules = ow_assembly::PowerRules::default();
        let mut bell_rules = ow_assembly::BellRules::default();
        let mut surge_rules = ow_ocean::SurgeRules::default();
        let mut tsunami_rules = ow_ocean::TsunamiRules::default();
        let mut current_rules = ow_ocean::CurrentRules::default();
        let mut rip_rules = ow_ocean::RipRules::default();
        let mut stream_rules = ow_ocean::StreamRules::default();
        let mut signal_rules = ow_assembly::SignalRules::default();
        let mut utility_rules = ow_assembly::UtilityRules::default();
        let mut warning_rules = ow_weather::WarningRules::default();
        let mut air_rules = ow_weather::AirRules::default();
        let mut sea_rules = ow_ocean::SeaRules::default();
        let mut grunion_rules = ow_wildlife::GrunionRules::default();
        let mut tide_rules = ow_ocean::TideRules::default();
        let mut glow_rules = ow_ocean::GlowRules::default();
        let mut view_rules = ow_session::ViewRules::default();
        let mut lobby_rules = crate::LobbyRules::default();
        let mut voice_rules = crate::VoiceRules::default();
        let mut strike_rules = ow_bodies::StrikeRules::default();
        let mut ragdoll_rules = ow_bodies::RagdollRules::default();
        let (mods, mut rules, mod_problems) =
            mods::ready(std::mem::take(&mut config.mods), config.arcade);
        config.mods = mods;
        if offers_missions {
            mods::lay_missions(&config.mods, &mut config.missions, given_id.as_deref());
        }
        let of_mods = rules.clone();
        // Whoever runs the world has the last word, and a scenario is played
        // by its own rules.
        rules.overlay(&config.rules);
        rules.overlay(&config.scenario.rules);
        let rule_problem = made
            .apply(&rules)
            .and_then(|()| afloat.apply(&rules))
            .and_then(|()| economy.apply(&rules))
            .and_then(|()| work_rules.apply(&rules))
            .and_then(|()| hire_rules.apply(&rules))
            .and_then(|()| fare_rules.apply(&rules))
            .and_then(|()| round_rules.apply(&rules))
            .and_then(|()| till_rules.apply(&rules))
            .and_then(|()| trade_rules.apply(&rules))
            .and_then(|()| tenancy_rules.apply(&rules))
            .and_then(|()| rebuild_rules.apply(&rules))
            .and_then(|()| supply_rules.apply(&rules))
            .and_then(|()| festival_rules.apply(&rules))
            .and_then(|()| mission_rules.apply(&rules))
            .and_then(|()| theft_rules.apply(&rules))
            .and_then(|()| alarms.rules.apply(&rules))
            .and_then(|()| meters.rules.apply(&rules))
            .and_then(|()| regard_rules.apply(&rules))
            .and_then(|()| street_rules.apply(&rules))
            .and_then(|()| chance.apply(&rules))
            .and_then(|()| run_rules.apply(&rules))
            .and_then(|()| daily_rules.apply(&rules))
            .and_then(|()| group_rules.apply(&rules))
            .and_then(|()| night_rules.apply(&rules))
            .and_then(|()| quarrel_rules.apply(&rules))
            .and_then(|()| delivery_rules.apply(&rules))
            .and_then(|()| goods_rules.apply(&rules))
            .and_then(|()| life_rules.apply(&rules))
            .and_then(|()| show_rules.apply(&rules))
            .and_then(|()| holiday_rules.apply(&rules))
            .and_then(|()| beach_rules.apply(&rules))
            .and_then(|()| find_rules.apply(&rules))
            .and_then(|()| march_rules.apply(&rules))
            .and_then(|()| street_race_rules.apply(&rules))
            .and_then(|()| calm_rules.apply(&rules))
            .and_then(|()| surprise_rules.hiker.apply(&rules))
            .and_then(|()| surprise_rules.bees.apply(&rules))
            .and_then(|()| surprise_rules.landing.apply(&rules))
            .and_then(|()| surprise_rules.sinkhole.apply(&rules))
            .and_then(|()| whirl_rules.apply(&rules))
            .and_then(|()| spout_rules.apply(&rules))
            .and_then(|()| lifter_rules.apply(&rules))
            .and_then(|()| surprise_rules.wrong_way.apply(&rules))
            .and_then(|()| surprise_rules.windfall.apply(&rules))
            .and_then(|()| surprise_rules.signals.apply(&rules))
            .and_then(|()| surprise_rules.getaway.apply(&rules))
            .and_then(|()| surprise_rules.air_show.apply(&rules))
            .and_then(|()| time_rules.apply(&rules))
            .and_then(|()| inspect_rules.apply(&rules))
            .and_then(|()| traffic_rules.apply(&rules))
            .and_then(|()| journey_rules.apply(&rules))
            .and_then(|()| collection_rules.apply(&rules))
            .and_then(|()| ice_cream_rules.apply(&rules))
            .and_then(|()| school_rules.apply(&rules))
            .and_then(|()| tram_rules.apply(&rules))
            .and_then(|()| railway_rules.apply(&rules))
            .and_then(|()| wildlife_rules.apply(&rules))
            .and_then(|()| territory_rules.apply(&rules))
            .and_then(|()| weather_rules.apply(&rules))
            .and_then(|()| ecology_rules.apply(&rules))
            .and_then(|()| destruction_rules.apply(&rules))
            .and_then(|()| fire_rules.apply(&rules))
            .and_then(|()| conflict_rules.apply(&rules))
            .and_then(|()| law_rules.apply(&rules))
            .and_then(|()| quake_rules.apply(&rules))
            .and_then(|()| slide_rules.apply(&rules))
            .and_then(|()| works_rules.apply(&rules))
            .and_then(|()| breakdown_rules.apply(&rules))
            .and_then(|()| refuel_rules.apply(&rules))
            .and_then(|()| emergency_rules.apply(&rules))
            .and_then(|()| brigade_rules.apply(&rules))
            .and_then(|()| lift_rules.apply(&rules))
            .and_then(|()| hall_rules.apply(&rules))
            .and_then(|()| escalator_rules.apply(&rules))
            .and_then(|()| hydrant_rules.apply(&rules))
            .and_then(|()| bucket_rules.apply(&rules))
            .and_then(|()| sling_rules.apply(&rules))
            .and_then(|()| main_rules.apply(&rules))
            .and_then(|()| gas_rules.apply(&rules))
            .and_then(|()| car_fire_rules.apply(&rules))
            .and_then(|()| cordon_rules.apply(&rules))
            .and_then(|()| scene_rules.apply(&rules))
            .and_then(|()| blast_rules.apply(&rules))
            .and_then(|()| structure_rules.apply(&rules))
            .and_then(|()| bridge_rules.apply(&rules))
            .and_then(|()| mending_rules.apply(&rules))
            .and_then(|()| dig_rules.apply(&rules))
            .and_then(|()| growth_rules.apply(&rules))
            .and_then(|()| castle_rules.apply(&rules))
            .and_then(|()| carpentry_rules.apply(&rules))
            .and_then(|()| buried_rules.apply(&rules))
            .and_then(|()| haulout_rules.apply(&rules))
            .and_then(|()| snake_rules.apply(&rules))
            .and_then(|()| skunk_rules.apply(&rules))
            .and_then(|()| rescue_rules.apply(&rules))
            .and_then(|()| far_rescue_rules.apply(&rules))
            .and_then(|()| dog_rules.apply(&rules))
            .and_then(|()| pet_rules.apply(&rules))
            .and_then(|()| fishing_rules.apply(&rules))
            .and_then(|()| shot_rules.apply(&rules))
            .and_then(|()| garage.fuel.apply(&rules))
            .and_then(|()| garage.electric.apply(&rules))
            .and_then(|()| garage.dirt.apply(&rules))
            .and_then(|()| garage.tune.apply(&rules))
            .and_then(|()| garage.boot.apply(&rules))
            .and_then(|()| garage.ground.apply(&rules))
            .and_then(|()| cab_rules.apply(&rules))
            .and_then(|()| property_rules.apply(&rules))
            .and_then(|()| visit_rules.apply(&rules))
            .and_then(|()| rest_rules.apply(&rules))
            .and_then(|()| refresh_rules.apply(&rules))
            .and_then(|()| crowd_rules.apply(&rules))
            .and_then(|()| warmth_rules.apply(&rules))
            .and_then(|()| handling_rules.apply(&rules))
            .and_then(|()| line_rules.apply(&rules))
            .and_then(|()| felling_rules.apply(&rules))
            .and_then(|()| hitch_rules.apply(&rules))
            .and_then(|()| surf_rules.apply(&rules))
            .and_then(|()| wheel_rules.apply(&rules))
            .and_then(|()| train_rules.apply(&rules))
            .and_then(|()| volley_rules.apply(&rules))
            .and_then(|()| chess_rules.apply(&rules))
            .and_then(|()| pier_rules.apply(&rules))
            .and_then(|()| rings_rules.apply(&rules))
            .and_then(|()| playground_rules.apply(&rules))
            .and_then(|()| diving_rules.apply(&rules))
            .and_then(|()| exercise_rules.apply(&rules))
            .and_then(|()| drain_rules.apply(&rules))
            .and_then(|()| sewer_rules.apply(&rules))
            .and_then(|()| stunt_counts.apply(&rules))
            .and_then(|()| tennis_rules.apply(&rules))
            .and_then(|()| golf_rules.apply(&rules))
            .and_then(|()| arm_rules.apply(&rules))
            .and_then(|()| gala_rules.apply(&rules))
            .and_then(|()| lap_rules.apply(&rules))
            .and_then(|()| basketball_rules.apply(&rules))
            .and_then(|()| soccer_rules.apply(&rules))
            .and_then(|()| baseball_rules.apply(&rules))
            .and_then(|()| football_rules.apply(&rules))
            .and_then(|()| catch_rules.apply(&rules))
            .and_then(|()| power_rules.apply(&rules))
            .and_then(|()| bell_rules.apply(&rules))
            .and_then(|()| surge_rules.apply(&rules))
            .and_then(|()| current_rules.apply(&rules))
            .and_then(|()| rip_rules.apply(&rules))
            .and_then(|()| stream_rules.apply(&rules))
            .and_then(|()| tsunami_rules.apply(&rules))
            .and_then(|()| signal_rules.apply(&rules))
            .and_then(|()| utility_rules.apply(&rules))
            .and_then(|()| warning_rules.apply(&rules))
            .and_then(|()| air_rules.apply(&rules))
            .and_then(|()| sea_rules.apply(&rules))
            .and_then(|()| tide_rules.apply(&rules))
            .and_then(|()| grunion_rules.apply(&rules))
            .and_then(|()| glow_rules.apply(&rules))
            .and_then(|()| view_rules.apply(&rules))
            .and_then(|()| lobby_rules.apply(&rules))
            .and_then(|()| voice_rules.apply(&rules))
            .and_then(|()| ragdoll_rules.apply(&rules))
            .and_then(|()| strike_rules.apply(&rules))
            .err()
            .map(|error| error.to_string());
        let laws = laws::Laws::new(made, config.arcade, of_mods, config.rules.clone());
        let here = made.in_world();
        let weather_model =
            WeatherModel::new(config.climate.clone(), config.weather_seed, weather_rules);
        let config_at_start = config.clone();
        let pier = pier::Pier::new(pier_rules, &config.landmarks);
        let rides = rides::Rides::new(wheel_rules, &config.wheels);
        let landmarks =
            landmarks::Landmarks::new(&config.landmarks, mods::Mods::added(&config.mods));
        let places = places::Places::new(&config.mods);
        let mods = mods::Mods::new(&config.mods, mod_problems, config.weather_seed);
        let trains = trains::Trains::new(train_rules, &config.landmarks);
        let sports = sport::Sports::new(
            tennis_rules,
            (basketball_rules, soccer_rules, baseball_rules),
            (football_rules, catch_rules),
            volley_rules,
            config.weather_seed,
        );
        let laps = laps::Laps::new(lap_rules, config.weather_seed);
        let street_race =
            street_race::StreetRaces::new(street_race_rules, config.street_courses.clone());
        let occasions = occasions::Occasions::new(
            (holiday_rules, beach_rules, find_rules, march_rules),
            config.weather_seed,
        );
        let supplies = supply::Supplies::new(utility_rules, weather_seed, &kept_faults);
        let surprises = surprises::Surprises::new(surprise_rules, config.weather_seed);
        let courts = volley::Courts::new(volley_rules, &config.courts, config.weather_seed);
        Self {
            ground: {
                let mut ground = GroundTiles::new(TERRAIN_LAYER, BUILT_LAYER, &config.state);
                ground.leave_out(&config.cleared());
                ground.change(map_changes::changes_of(config.mods.iter()));
                ground
            },
            life_number: config.load.as_ref().map_or(0, |save| save.life),
            config,
            character_rules: here.character,
            car_rules: here.car,
            laws,
            players: BTreeMap::new(),
            friends: friends::Friends::default(),
            inspect: inspect::Inspect::new(inspect_rules),
            cars: Vec::new(),
            crafts: Vec::new(),
            craft_spawned: [false; 6],
            gear: here.gear,
            afloat,
            town: Town::new(
                mods::catalogue_with(&config_at_start.mods),
                economy,
                (work_rules, hire_rules, fare_rules, regard_rules),
                (round_rules, till_rules, trade_rules),
                (
                    street_rules,
                    run_rules,
                    daily_rules,
                    group_rules,
                    life_rules,
                    theft_rules,
                ),
                (
                    conflict_rules,
                    law_rules,
                    // With conflict off nobody strikes anyone either.
                    ow_bodies::StrikeRules {
                        enabled: strike_rules.enabled * conflict_rules.enabled,
                        ..strike_rules
                    },
                ),
            )
            .with_chance(chance)
            .with_halls(hall_rules)
            .with_street_life(night_rules, delivery_rules, quarrel_rules)
            .with_goods(goods_rules)
            .with_turnover((tenancy_rules, rebuild_rules, supply_rules), festival_rules),
            traffic: {
                let mut traffic = traffic::Traffic::new(
                    traffic_rules,
                    emergency_rules,
                    collection_rules,
                    ice_cream_rules,
                    school_rules,
                    refuel_rules,
                    bus_lines,
                );
                traffic.journeys.rules = journey_rules;
                traffic.draw_of(chance);
                traffic.know_halls(config_at_start.halls.clone(), gala_rules);
                let stations = config_at_start.stations.fire.iter();
                traffic.set_stations(stations.map(|it| (it.name.clone(), it.place)));
                traffic
            },
            brigade: brigade::Brigade::new(brigade_rules),
            hydrants: hydrants::Hydrants::new(hydrant_rules),
            buckets: bucket::Buckets::new(bucket_rules),
            slings: sling::Slings::new(sling_rules),
            boat_tows: Vec::new(),
            machines: machines::Machines::default(),
            water_mains: water_mains::WaterMains::new(main_rules),
            gas: gas::GasMains::new(gas_rules),
            car_fires: car_fires::CarFires::new(car_fire_rules),
            cordons: cordon::Cordons::new(cordon_rules),
            scenes: scenes::Scenes::new(scene_rules),
            blasts: blast::Blasts::new(blast_rules),
            collapses: collapse::Collapses::new(structure_rules),
            bridges: bridges::Bridges::new(bridge_rules, kept_bridges),
            mending: mending::Mending::new(mending_rules, &book, &kept_marks),
            host: None,
            holes: dig::Holes::new(dig_rules, config_at_start.weather_seed),
            castles: sandcastle::Castles::new(castle_rules),
            orchard: orchard::Orchard::default(),
            takings: takings::Takings::of(kept_taken),
            growth: growing::Growth::new(growth_rules, &kept_garden, config_at_start.weather_seed),
            gardens: garden::Gardens::new(&kept_garden),
            wishes: wishes::Wishes::default(),
            carpentry: carpentry::Carpentry::new(carpentry_rules, built_due),
            detectors: detector::Detectors::new(buried_rules, config_at_start.weather_seed),
            medics: medics::Medics::new(emergency_rules),
            hurt_watch: hurt::HurtWatch::default(),
            sleep_watch: SleepWatch::default(),
            haulouts: haulout::Haulouts::new(haulout_rules),
            hulls: voyages::Hulls::default(),
            telescopes: telescopes::Telescopes::default(),
            guises: BTreeMap::new(),
            chess: chess::Tables::new(chess_rules),
            pier,
            rings: rings::Rows::new(rings_rules),
            playgrounds: playground::Playgrounds::new(playground_rules),
            diving: diving::Diving::new(diving_rules),
            exercise: exercise::Exercise::new(exercise_rules),
            stunt_counts,
            treetops: treetops::Treetops::default(),
            underground: drains::Underground::new(drain_rules, sewer_rules),
            camp: town::Camp::default(),
            whirls: whirls::Whirls::new(whirl_rules),
            waterspouts: waterspouts::Waterspouts::new(spout_rules),
            lifters: lifters::Lifters::new(lifter_rules),
            flowers: flowers::Flowers::default(),
            window_cleaners: window_cleaners::WindowCleaners::default(),
            snakes: snakes::Snakes::new(snake_rules),
            skunks: skunks::Skunks::new(skunk_rules),
            rescues: rescue::Rescues::new(rescue_rules),
            far: far_rescue::FarRescues::new(far_rescue_rules),
            trams: trams::Trams::new(tram_rules),
            railway: railway::Railway::new(railway_rules),
            pads: pads::Pads::default(),
            car_park_arms: car_park_arms::Arms::new(arm_rules),
            fun_runs: fun_run::FunRuns::default(),
            street_race,
            calming: town::calming::Calming::new(calm_rules),
            gala: gala::Gala::new(gala_rules),
            ladders: ladders::Ladders::default(),
            lift_rules,
            escalator_rules,
            lift_watch: LiftWatch::default(),
            scooters: scooters::Scooters::default(),
            horses: horses::Horses::default(),
            kerb: kerb::Kerb::default(),
            alarms,
            meters,
            wildlife: wildlife::Wildlife::new(wildlife_rules, territory_rules),
            damage: damage::Damage::new(destruction_rules, fire_rules, book),
            noise: noise::Hearsay::default(),
            quakes: quake::Quakes::new(quake_rules),
            works: traffic::Works::new(works_rules),
            breakdowns: traffic::Breakdowns::new(breakdown_rules),
            slides: slide::Slides::new(slide_rules, config_at_start.weather_seed),
            pets: pet::Pets::new((dog_rules, pet_rules), kept_pets),
            fishing: fishing::Fishing::new(fishing_rules),
            equipment: equipment::Equipment::new(shot_rules),
            garage,
            cab_rules,
            cabs_sent: 0,
            signal_rules,
            warning_rules,
            air_rules,
            houses: town::Houses::new(property_rules),
            households: town::Households::new(visit_rules),
            fixtures: town::Fixtures::default(),
            blocks: town::Blocks::default(),
            missions: town::Missions::new(mission_rules, &config_at_start, given_id.as_deref()),
            haul: haul::Haul::new(handling_rules),
            lines: lines::Lines::new(line_rules),
            felling: felling_rules,
            hitches: hitch::Hitches::new(hitch_rules),
            yards: yards::Yards::default(),
            station_yards: stations::StationYards::default(),
            surf: surf::Surfing::new(surf_rules),
            rides,
            landmarks,
            places,
            places_talked: 0,
            mods,
            trains,
            courts,
            sports,
            golf: golf::Courses::new(golf_rules),
            laps,
            occasions,
            surprises,
            berths: berths::Berths::default(),
            power: power::Power::new(power_rules),
            supplies,
            bells: bells::Bells::new(bell_rules),
            surges: surge::Surges::new(
                surge_rules,
                tsunami_rules,
                current_rules,
                (rip_rules, stream_rules),
                surf_rules,
            ),
            eclipse: None,
            runs: grunion::Runs::new(grunion_rules),
            shows: show_rules,
            swell: swell::Swell::new(sea_rules, glow_rules, tide_rules),
            rest_rules,
            refresh_rules,
            crowd_rules,
            safety: safety::Safety::default(),
            refresh_watch: refresh::RefreshWatch::default(),
            use_watch: uses::UseWatch::default(),
            warmth_rules,
            ragdoll_rules,
            view_rules,
            lobby_rules,
            voice_rules,
            parked: BTreeMap::new(),
            arriving: BTreeMap::new(),
            arriving_rides: BTreeMap::new(),
            moved: BTreeMap::new(),
            across: BTreeMap::new(),
            across_told: (0, 0),
            viewers: Vec::new(),
            trial: None,
            ceded: Vec::new(),
            waiting: BTreeMap::new(),
            script: script::ScenarioScript::default(),
            stage: stage::Stage::new(&config_at_start.scenario.props),
            challenges: challenges::Challenges::default(),
            course: stage::course_of(&config_at_start),
            playback: None,
            config_at_start,
            given_mission,
            given_at_once,
            time_rules,
            clock_lead_s: 0.0,
            weather_model,
            year: ow_ecology::YearModel::new(ecology_rules),
            thicket: thicket::Thicket::default(),
            weather: Weather::fair(),
            weather_told: None,
            props: Vec::new(),
            craft_watch: CraftWatch::default(),
            world_spawned: false,
            cars_due,
            crafts_due,
            spawn_waited: 0,
            origin: None,
            rule_problem,
            load_problem,
        }
    }

    /// What is wrong with the rules the session was given, if anything: then it goes by the
    /// presets.
    pub(in crate::play) fn rule_problem(&self) -> Option<&str> {
        self.rule_problem.as_deref()
    }

    /// Every rule this session reads, with the value in force: the
    /// presets with the scenario's and the session's rules laid over
    /// them. Written out with `RuleSet::to_text`, it is a rule file that
    /// names everything that can be changed.
    pub fn rules_in_force(&self) -> RuleSet {
        let mut rules = self.laws.made.rule_set();
        for part in [
            self.afloat.rule_set(),
            self.town.economy.rule_set(),
            self.town.chance.rule_set(),
            self.town.street.rule_set(),
            self.town.running.rule_set(),
            self.town.daily.rule_set(),
            self.town.groups.rule_set(),
            self.town.life.rule_set(),
            self.town.regard.rule_set(),
            self.town.rounds.rule_set(),
            self.town.till.rule_set(),
            self.town.trade.rule_set(),
            self.town.work.rule_set(),
            self.town.hire.rule_set(),
            self.town.fares.rule_set(),
            self.theft_rules(),
            self.alarms.rules.rule_set(),
            self.meters.rules.rule_set(),
            self.missions.rules.rule_set(),
            self.inspect.rules.rule_set(),
            self.time_rules.rule_set(),
            self.weather_model.rules().rule_set(),
            self.year.rules().rule_set(),
            self.traffic.rules.rule_set(),
            self.traffic.journeys.rules.rule_set(),
            self.trams.rules.rule_set(),
            self.railway.rules.rule_set(),
            self.wildlife.rules.rule_set(),
            self.damage.rules.rule_set(),
            self.damage.fire_rules.rule_set(),
            self.town.conflict.rule_set(),
            self.town.law.rule_set(),
            self.quakes.rules.rule_set(),
            self.slides.rules.rule_set(),
            self.works.rules.rule_set(),
            self.breakdowns.rules.rule_set(),
            self.traffic.refuel.rule_set(),
            self.brigade.rules.rule_set(),
            self.lift_rules.rule_set(),
            self.town.hall_rules().rule_set(),
            self.escalator_rules.rule_set(),
            self.hydrants.rules.rule_set(),
            self.buckets.rules.rule_set(),
            self.slings.rules.rule_set(),
            self.water_mains.rules.rule_set(),
            self.gas.rules.rule_set(),
            self.car_fires.rules.rule_set(),
            self.cordons.rules.rule_set(),
            self.scenes.rules.rule_set(),
            self.collapses.rules().rule_set(),
            self.mending.rules().rule_set(),
            self.holes.rules.rule_set(),
            self.growth.rules.rule_set(),
            self.castles.rules.rule_set(),
            self.detectors.rules.rule_set(),
            self.medics.rules.rule_set(),
            self.haulouts.rules.rule_set(),
            self.snakes.rules.rule_set(),
            self.chess.rules.rule_set(),
            self.pier.rules.rule_set(),
            self.rings.rules.rule_set(),
            self.playgrounds.rules.rule_set(),
            self.diving.rule_set(),
            self.skunks.rules.rule_set(),
            self.rescues.rules.rule_set(),
            self.pets.dog_rules.rule_set(),
            self.far.rules.rule_set(),
            self.pets.rules.rule_set(),
            self.fishing.rules.rule_set(),
            self.equipment.rules.rule_set(),
            self.garage.dirt.rule_set(),
            self.garage.fuel.rule_set(),
            self.garage.tune.rule_set(),
            self.garage.boot.rule_set(),
            self.cab_rules.rule_set(),
            self.houses.rules.rule_set(),
            self.households.rules.rule_set(),
            self.haul.rules.rule_set(),
            self.lines.rules.rule_set(),
            self.felling.rule_set(),
            self.hitches.rules.rule_set(),
            self.surf.rules.rule_set(),
            self.rides.rules.rule_set(),
            self.trains.rules.rule_set(),
            self.courts.rules.rule_set(),
            self.sports.tennis.rule_set(),
            self.sports.basketball.rule_set(),
            self.sports.soccer.rule_set(),
            self.sports.baseball.rule_set(),
            self.golf.rules.rule_set(),
            self.laps.rules.rule_set(),
            self.occasions.holiday.rule_set(),
            self.occasions.beach.rule_set(),
            self.occasions.finds.rule_set(),
            self.occasions.march.rule_set(),
            self.surprises.rules.hiker.rule_set(),
            self.surprises.rules.bees.rule_set(),
            self.surprises.rules.landing.rule_set(),
            self.surprises.rules.sinkhole.rule_set(),
            self.surprises.rules.wrong_way.rule_set(),
            self.whirls.rules.rule_set(),
            self.surprises.rules.windfall.rule_set(),
            self.surprises.rules.signals.rule_set(),
            self.surprises.rules.getaway.rule_set(),
            self.stunt_counts.rule_set(),
            self.surprises.rules.air_show.rule_set(),
            self.power.rules.rule_set(),
            self.surges.rules.rule_set(),
            self.surges.tsunami_rules.rule_set(),
            self.surges.inflow.rules.rule_set(),
            self.waterspouts.rules.rule_set(),
            self.lifters.rules.rule_set(),
            self.surges.inflow.rips.rule_set(),
            self.surges.inflow.stream.rule_set(),
            self.warmth_rules.rule_set(),
            self.signal_rules.rule_set(),
            self.supplies.rules.rule_set(),
            self.warning_rules.rule_set(),
            self.air_rules.rule_set(),
            self.swell.rules.rule_set(),
            self.swell.tide.rule_set(),
            self.runs.rules.rule_set(),
            self.view_rules.rule_set(),
            self.lobby_rules.rule_set(),
            self.voice_rules.rule_set(),
            self.ragdoll_rules.rule_set(),
            self.town.strike.rule_set(),
        ]
        .into_iter()
        .chain(self.town.turnover_rules())
        .chain(self.town.street_life_rules())
        {
            rules.overlay(&part);
        }
        rules
    }

    /// How many players are in the session.
    pub fn player_count(&self) -> usize {
        self.players.len()
    }

    /// Where each car that is still on this server stands.
    fn car_spots(&self) -> impl Iterator<Item = Geodetic> + '_ {
        self.cars
            .iter()
            .filter(|unit| !unit.gone)
            .map(|unit| unit.place)
    }

    /// The height of the terrain under a place, once it has arrived.
    pub fn ground_height_m(&self, latitude_rad: f64, longitude_rad: f64) -> Option<f64> {
        self.ground.height_m(latitude_rad, longitude_rad)
    }

    /// The index of the step of the scenario a player is on, counted from 0,
    /// and whether the scenario is finished.
    pub fn scenario_progress(&self, peer: PeerId) -> Option<(Option<usize>, bool)> {
        self.players
            .get(&peer)
            .map(|player| (player.runner.current_step(), player.runner.is_finished()))
    }

    fn activity(&self, player: &Player) -> PlayerActivity {
        if let Some(activity) = self.special_activity(player) {
            activity
        } else if player.driving.is_some() && player.asleep.is_some() {
            PlayerActivity::Sleeping
        } else if player.driving.is_some() {
            PlayerActivity::Driving
        } else if player.along.is_some() {
            PlayerActivity::Passenger
        } else if !player.world_known || player.awaits_vehicle {
            PlayerActivity::Waiting
        } else if player.composure.is_down() {
            PlayerActivity::Down
        } else if player.asleep.is_some() {
            PlayerActivity::Sleeping
        } else if player.at_pier.is_some() {
            PlayerActivity::AtGame
        } else if player.seat.is_some() {
            PlayerActivity::OnWheel
        } else if player.on_rings.is_some() {
            PlayerActivity::OnRings
        } else if let Some(play) = &player.at_play {
            play.activity()
        } else if let Some(berth) = player.berth {
            if self.trains.is_carousel(berth) {
                PlayerActivity::OnCarousel
            } else {
                PlayerActivity::OnTrain
            }
        } else if player.hoist.is_some() {
            PlayerActivity::OnLift
        } else if player.fetched.is_some() {
            PlayerActivity::Rescued
        } else if player.bus.is_some_and(|seat| seat.drives.is_some()) {
            PlayerActivity::DrivingTrain
        } else if player.bus.is_some() {
            PlayerActivity::OnBus
        } else if player.surf.is_some() {
            PlayerActivity::Surfing
        } else {
            match player.character.mode {
                Mode::OnFoot => PlayerActivity::OnFoot,
                Mode::Falling => PlayerActivity::Falling,
                Mode::Climbing => PlayerActivity::Climbing,
                Mode::Swimming if player.character.head_under => PlayerActivity::Diving,
                Mode::Swimming => PlayerActivity::Swimming,
            }
        }
    }

    fn person_appearance(&self) -> Appearance {
        Appearance::Figure {
            kind: StandIn::Person,
            size: Vec3::new(
                (self.character_rules.radius_m * 1.7) as f32,
                self.character_rules.height_m as f32,
                (self.character_rules.radius_m * 0.9) as f32,
            ),
            color: PERSON_COLOR,
            ground_drop: 0.0,
            dents: ow_session::Dents::NONE,
        }
    }

    fn person_transform(place: Geodetic, facing_rad: f64) -> Transform {
        let frame = LocalFrame::at(place);
        let rotation = frame.orientation() * DQuat::from_rotation_y(-facing_rad);
        Transform::from_translation(frame.origin).with_rotation(rotation.as_quat())
    }

    /// The capsule other things collide with where a person stands.
    /// It reaches `height_m` up from their feet.
    fn person_body(
        &self,
        physics: &mut dyn PhysicsPort,
        place: Geodetic,
        height_m: f64,
    ) -> Option<BodyId> {
        if !physics.capabilities().collisions {
            return None;
        }
        let frame = LocalFrame::at(place);
        let body = physics
            .create_body(BodyDesc::new(
                BodyKind::Kinematic,
                Transform::from_translation(frame.origin)
                    .with_rotation(frame.orientation().as_quat()),
            ))
            .ok()?;
        let radius = self.character_rules.radius_m as f32;
        let half = (height_m as f32 * 0.5 - radius).max(0.01);
        let mut collider = ColliderDesc::new(Shape::Capsule {
            half_height_m: half,
            radius_m: radius,
        });
        collider.offset_m = Vec3::new(0.0, half + radius, 0.0);
        let _ = physics.add_collider(body, collider);
        Some(body)
    }

    /// Where the player who joins when `already` are here stands: metres
    /// behind the start and to its right. The first stands on the start
    /// and the rest in rows behind it, clear of what is parked ahead and
    /// to the left.
    fn joining_spot(already: usize) -> (f64, f64) {
        if already == 0 {
            return (0.0, 0.0);
        }
        let slot = already - 1;
        let row = (slot / JOINING_ROW) as f64 + 1.0;
        let column = (slot % JOINING_ROW) as f64;
        (row * JOINING_ROWS_APART_M, column * JOINING_ABREAST_M)
    }

    /// The same for one who joins when others stand at `taken`, given in the same way: they may
    /// have walked or been knocked to where the next would stand.
    fn free_joining_spot(taken: &[(f64, f64)]) -> (f64, f64) {
        let first = Self::joining_spot(taken.len());
        // One player is near two spots at most, so of these one is free.
        (taken.len()..=taken.len() * 3)
            .map(Self::joining_spot)
            .find(|spot| {
                taken
                    .iter()
                    .all(|at| hypot(at.0 - spot.0, at.1 - spot.1) >= JOINING_CLEAR_M)
            })
            .unwrap_or(first)
    }

    fn join(&mut self, peer: PeerId, context: &mut ServerContext<'_>) {
        // Later players start in rows behind the first.
        let frame = LocalFrame::at(Geodetic::new(
            self.config.start.latitude_rad,
            self.config.start.longitude_rad,
            0.0,
        ));
        let ahead = ow_character::heading_vector(self.config.heading_rad);
        let right = DVec3::new(-ahead.z, 0.0, ahead.x);
        let taken: Vec<(f64, f64)> = self
            .players
            .values()
            .map(|player| {
                let at = frame.to_local(player.place.to_ecef());
                let (east, south) = (at.x, at.z);
                (
                    -(east * ahead.x + south * ahead.z),
                    east * right.x + south * right.z,
                )
            })
            .collect();
        let (back_m, right_m) = Self::free_joining_spot(&taken);
        let mut place = Geodetic::from_ecef(frame.to_world(right * right_m - ahead * back_m));
        place.height_m = 0.0;
        let mut character =
            Character::new(DVec3::ZERO, self.config.heading_rad, &self.character_rules);
        let mut inventory = self.starting_inventory();
        let mut errand = None;
        let mut work = town::Work::default();
        let mut heat = 0.0;
        let mut bests = ow_games::StuntBests::default();
        let mut missions = ow_session::KeptMissions::default();
        let mut regard = ow_agents::Regard::default();
        let mut homes = Vec::new();
        let mut brings = Vec::new();
        let seconds = context.clock.simulated_seconds();
        // The first player of a session carried on from a save is the
        // one who saved it.
        let is_the_hosts = self.config.lasting != Lasting::ForAll && self.players.is_empty();
        if is_the_hosts {
            self.host = Some(peer);
        }
        let own = self.config.load.as_ref().filter(|save| !save.is_a_servers);
        let mut fighter = town::Fighter::default();
        let mut fate = (0, false);
        if let Some(save) = own.filter(|_| is_the_hosts) {
            fighter.injuries = lasting::injuries_of(&save.bearing);
            fate = (save.bearing.somebody, save.bearing.is_over);
            heat = save.bearing.heat.into();
            bests = ow_games::StuntBests(save.stunts);
            character.health = f64::from(save.health) * self.character_rules.health;
            // It may be more than there is room for until whoever helps carry
            // it is there. Nothing of it is lost for that.
            let room_kg = inventory.capacity_kg;
            inventory = Inventory::new(save.money_cents, f64::INFINITY);
            let belongings = save.belongings.iter();
            let unknown = inventory.bring(
                belongings.map(|(item, count)| (item.as_str(), *count)),
                &self.town.catalogue,
            );
            if unknown > 0 {
                context.ports.telemetry.log(
                    Severity::Warning,
                    "play",
                    &format!(
                        "{unknown} kinds of things carried are not known here, perhaps from a \
                         mod that is not in use: they are kept and saved again"
                    ),
                );
            }
            inventory.capacity_kg = room_kg;
            for (item, count) in &save.stolen {
                inventory.mark_stolen(item, *count);
            }
            homes = save.homes.clone();
            brings = save.company.clone();
            regard = ow_agents::Regard::kept(
                save.regard
                    .iter()
                    .map(|(id, thinks)| (*id, f64::from(*thinks))),
            );
            inventory.take_up(save.in_use.iter().map(String::as_str), &self.town.catalogue);
            missions = save.missions.clone();
            work = town::Work::taken_up(save.work.clone(), seconds);
            errand = save
                .errand
                .clone()
                .map(|kept| town::Errand::taken_up(kept, seconds));
        }
        // Someone who left a short while ago is put back where they
        // were, with what they had.
        self.parked.retain(|_, parked| parked.until_s >= seconds);
        let token = context
            .world
            .resource::<crate::Members>()
            .and_then(|members| members.of(peer))
            .map_or(0, |member| member.token);
        let mut back = false;
        let mut handed = false;
        let mut deck_m = self.config.deck_m;
        let mut wheel = None;
        let mut brought = None;
        let mut rode = None;
        let mut rides_with = 0;
        if let Some(parked) = self.parked.remove(&token) {
            brought = parked.brought;
            rode = parked.rode;
            rides_with = parked.rides_with;
            // Somebody may have it by now, or have left it elsewhere.
            let rejoin_s = self.lobby_rules.rejoin_seconds;
            wheel = parked.car.filter(|_| seconds - parked.left_s <= rejoin_s);
            place = parked.place;
            place.height_m = 0.0;
            deck_m = parked.deck_m;
            character.facing_rad = parked.facing_rad;
            character.health = parked.health;
            fighter.injuries = parked.injuries;
            fate = parked.fate;
            heat = parked.heat;
            bests = parked.stunts;
            inventory = parked.inventory;
            errand = parked.errand;
            work = parked.work;
            missions = parked.missions;
            regard = parked.regard;
            homes = parked.homes;
            brings = parked.brings;
            handed = parked.handed;
            back = true;
        }
        let (entity, net_id) = spawn_replicated(
            context.world,
            Self::person_transform(place, character.facing_rad),
            Appearance::Hidden,
        );
        if !self.players.is_empty() || back {
            context.ports.telemetry.log(
                Severity::Info,
                "play",
                &format!(
                    "a player {}; {} in the session",
                    if handed {
                        "was handed over from another server"
                    } else if back {
                        "came back to where they were"
                    } else {
                        "joined"
                    },
                    self.players.len() + 1
                ),
            );
        }
        self.players.insert(
            peer,
            Player {
                entity,
                net_id,
                character,
                place,
                land_wind: Default::default(),
                horizon: None,
                weather: Weather::fair(),
                below: Weather::fair(),
                body: None,
                body_m: 0.0,
                driving: None,
                riding: None,
                air: None,
                gear_presses: 0,
                grapple_presses: 0,
                choice_presses: 0,
                bag_presses: 0,
                wheel_presses: 0,
                push_presses: 0,
                phone_presses: 0,
                phone: phone::Phone::default(),
                stuck: stuck::Stuck::default(),
                stunts: stunts::Stunts::new(bests),
                strike_presses: 0,
                picture_presses: 0,
                digs_from_s: 0.0,
                uses_from_s: 0.0,
                builds: ow_carpentry::PieceKind::Floor,
                builds_from_s: 0.0,
                fighter,
                looks_rad: self.config.heading_rad,
                looks_up_rad: 0.0,
                holds: None,
                keeps_hold: false,
                lifts: None,
                errand,
                work,
                jobs: town::Jobs::kept(&missions.done),
                regard,
                homes,
                brings,
                guise: None,
                somebody: fate.0,
                has_asked_look: false,
                fitting: None,
                is_over: fate.1,
                painted: None,
                attention: lasting::attention_of(heat, &self.town.law),
                hurt: None,
                asleep: None,
                lived: town::Lived::default(),
                inventory,
                panel: Panel::Closed,
                put_by_steps: None,
                tank_kg: self.gear.jetpack.fuel_kg.max(0.0),
                above_m: 0.0,
                climb_m_s: 0.0,
                speed_m_s: 0.0,
                runner: Runner::new(self.config.scenario.clone()),
                chosen: None,
                practice: None,
                aloft_m: self.config.aloft_m,
                asks_from_s: 0.0,
                use_presses: 0,
                is_heard: false,
                footsteps: 0,
                landings: 0,
                splashes: 0,
                world_known: false,
                deck_m,
                deck_waited: 0,
                awaits_vehicle: rides_with != 0,
                along: None,
                helps: None,
                awaits_friend: (rides_with != 0)
                    .then_some((rides_with, seconds + passengers::WAITS_FOR_DRIVER_S)),
                news: Vec::new(),
                kept: BTreeMap::new(),
                script_done: false,
                script_step: (!self.config.scenario.steps.is_empty()).then_some(0),
                said: None,
                pulled: None,
                surf: None,
                seat: None,
                berth: None,
                bag_pace: 1.0,
                sits: None,
                looks: None,
                at_chess: None,
                at_pier: None,
                brings_goods_to: None,
                unpaid: town::goods::Unpaid::default(),
                on_rings: None,
                at_play: None,
                bus: None,
                shift: None,
                hoist: None,
                fetched: None,
                extra: None,
                race: None,
                surfed: None,
                composure: ow_agents::Composure::Calm,
                fall: None,
                ragdoll: None,
                sprinting: false,
                warmth: ow_character::Warmth::default(),
                behind_walls: behind_walls::BehindWalls::default(),
                stands: stands::Stands::default(),
            },
        );
        if let Some(on) = missions.on {
            self.go_on_with(peer, on, context);
        }
        let friend = context
            .world
            .resource_mut::<crate::Groups>()
            .and_then(|groups| groups.take_beside(peer));
        if let Some(friend) = friend.filter(|_| !back) {
            self.start_beside(peer, friend, context);
        }
        // Someone who left at the wheel is back at it, if nobody has
        // taken the car since.
        if let Some(index) = wheel {
            self.enter_car(peer, index, context);
        }
        // Someone handed over at the wheel is given their car as soon
        // as there is ground to stand it on.
        if let Some(car) = brought.clone() {
            self.arriving.insert(peer, car);
        }
        if let Some(ride) = rode {
            self.arriving_rides.insert(peer, ride);
        }
        // Until it is under them they are told to wait, not that they
        // stand or fall where it was.
        if (brought.is_some() || rode.is_some())
            && let Some(player) = self.players.get_mut(&peer)
        {
            player.awaits_vehicle = true;
        }
    }

    fn leave(&mut self, peer: PeerId, context: &mut ServerContext<'_>) {
        self.forget_moved(peer);
        self.take_out(peer, context, true);
    }

    /// Takes a player out of the world. Their place is kept for a
    /// while when `keep` is set and they have a private number.
    fn take_out(&mut self, peer: PeerId, context: &mut ServerContext<'_>, keep: bool) {
        let missions = (self.players.get(&peer))
            .map(|player| self.kept_missions(player, true))
            .unwrap_or_default();
        self.give_back_lent(peer);
        // Whoever goes over to a neighbouring server takes it along.
        if keep {
            self.leave_mission(peer, context);
        } else {
            self.free_mission(peer, context);
        }
        // It counts where they were before they practised.
        let was_at = self.ends_practice(peer);
        let Some(mut player) = self.players.remove(&peer) else {
            return;
        };
        if let Some(ragdoll) = player.ragdoll.take() {
            ragdoll.end(context.ports.physics.as_mut(), context.world);
        }
        self.forget(peer);
        self.leave_props(peer);
        self.leaves_goods(&mut player, context.world);
        self.leaves_unpaid(&mut player);
        let place = was_at.map_or_else(|| self.kept_place(&player), |(place, _)| place);
        if let Some((_, facing_rad)) = was_at {
            player.character.facing_rad = facing_rad;
        }
        context.world.despawn(player.entity);
        if let Some(eyes) = context.world.resource_mut::<crate::Eyes>() {
            eyes.forget(peer);
        }
        // Their place is kept for a while, unless they were put out.
        let token = context
            .world
            .resource::<crate::Members>()
            .and_then(|members| {
                members
                    .left()
                    .iter()
                    .find(|(left, _)| *left == peer)
                    .map(|(_, member)| member)
                    // Or they only watch from now on.
                    .or(members.of(peer))
                    .map(|member| member.token)
            })
            .unwrap_or(0);
        let is_lasting = self.is_lasting();
        let last_here_s = self
            .world_time(context.clock.simulated_seconds())
            .unix_seconds;
        if keep && token != 0 && (is_lasting || self.lobby_rules.rejoin_seconds > 0.0) {
            self.parked.insert(
                token,
                Parked {
                    place,
                    deck_m: player.world_known.then_some(place.height_m),
                    facing_rad: player.character.facing_rad,
                    health: player.character.health,
                    injuries: player.fighter.injuries,
                    fate: (player.somebody, player.is_over),
                    heat: player.attention.heat(),
                    stunts: player.stunts.bests,
                    left_s: context.clock.simulated_seconds(),
                    last_here_s,
                    inventory: player.inventory.clone(),
                    errand: player.errand.clone(),
                    work: player.work.clone(),
                    missions,
                    regard: player.regard.clone(),
                    homes: player.homes.clone(),
                    brings: Vec::new(),
                    car: player.driving.filter(|_| was_at.is_none()),
                    brought: None,
                    rode: None,
                    rides_with: 0,
                    until_s: if is_lasting {
                        f64::INFINITY
                    } else {
                        context.clock.simulated_seconds() + self.lobby_rules.rejoin_seconds
                    },
                    handed: false,
                },
            );
            self.forget_the_longest_away();
        }
        if let Some(body) = player.body {
            let _ = context.ports.physics.remove_body(body);
        }
        if let Some(unit) = player.driving.and_then(|index| self.cars.get_mut(index)) {
            unit.driver = None;
        }
        if let Some(index) = player.riding {
            self.release_craft(index);
        }
    }

    /// The normal of the ground under something that faces a compass direction in radians and is
    /// so wide and so long, in metres, by the ground under its corners: east, up and south.
    /// Straight up where some of that has not arrived.
    fn slope_under(&self, at: Geodetic, heading_rad: f64, size_m: (f64, f64)) -> DVec3 {
        let frame = LocalFrame::at(at);
        let ahead = ow_character::heading_vector(heading_rad);
        let right = ow_character::heading_vector(heading_rad + std::f64::consts::FRAC_PI_2);
        let ground = |right_m: f64, ahead_m: f64| {
            let to = right * right_m + ahead * ahead_m;
            let place = Geodetic::from_ecef(frame.to_world(to));
            self.ground
                .height_m(place.latitude_rad, place.longitude_rad)
        };
        let (half_w, half_l) = (size_m.0 * 0.5, size_m.1 * 0.35);
        let corners = [(-1.0, 1.0), (1.0, 1.0), (-1.0, -1.0), (1.0, -1.0)];
        let mut rises = (0.0, 0.0);
        for (side, end) in corners {
            let Some(height_m) = ground(side * half_w, end * half_l) else {
                return DVec3::Y;
            };
            rises.0 += side * height_m / (4.0 * half_w);
            rises.1 += end * height_m / (4.0 * half_l);
        }
        (DVec3::Y - right * rises.0 - ahead * rises.1).normalize_or(DVec3::Y)
    }

    /// Stands a car on the ground at a place, facing a compass direction
    /// in radians, with a share of its strength from 0 to 1, painted
    /// `color`. It stands on
    /// the terrain, or on the deck `deck_m` says is there. Gives the
    /// number the car is known by, or `None` while there is no ground
    /// there or the physics will not have it.
    fn put_car(
        &mut self,
        at: Geodetic,
        deck_m: Option<f64>,
        heading_rad: f64,
        health: f64,
        color: [f32; 4],
        context: &mut ServerContext<'_>,
    ) -> Option<usize> {
        let terrain = self.ground.height_m(at.latitude_rad, at.longitude_rad)?;
        let physics = context.ports.physics.as_mut();
        let height = deck_m
            .and_then(|deck_m| deck_under(physics, at, deck_m, terrain))
            .or_else(|| low_deck_over((physics, &self.ground), at, terrain, None))
            .unwrap_or(terrain);
        let kind = CarKind::of_paint([color[0], color[1], color[2]]);
        let electric = kind.is_electric();
        let rules = kind.rules(&self.car_rules);
        let mut car = Car::new(rules);
        car.electric = electric;
        let foot = LocalFrame::at(Geodetic::new(at.latitude_rad, at.longitude_rad, height));
        let up = if height > terrain {
            DVec3::Y
        } else {
            self.slope_under(at, heading_rad, (rules.width_m, rules.length_m))
        };
        let turn = DQuat::leaning_to(up) * DQuat::from_rotation_y(-heading_rad);
        let over_m = f64::from(car.rest_height_m()) + 0.05;
        let transform = Transform::from_translation(foot.to_world(up * over_m))
            .with_rotation((foot.orientation() * turn).as_quat());
        let place = Geodetic::from_ecef(transform.translation);
        let mut desc = BodyDesc::new(BodyKind::Dynamic, transform);
        desc.continuous_collision = true;
        desc.angular_damping = 0.3;
        let body = physics.create_body(desc).ok()?;
        // A heavy floor and a light cabin, sized so the body balances
        // at its origin and weighs what the rules say.
        let (w, l) = (rules.width_m as f32, rules.length_m as f32);
        for solid in car_solids(kind, &rules) {
            let half = solid.half_m;
            let volume_m3 = 8.0 * half.x * half.y * half.z;
            let mut collider = ColliderDesc::new(Shape::Cuboid {
                half_extents_m: half,
            });
            collider.offset_m = solid.middle_m;
            collider.density_kg_m3 = rules.mass_kg as f32 * solid.mass_share / volume_m3;
            collider.friction = 0.4;
            let _ = physics.add_collider(body, collider);
        }
        let size_m = Vec3::new(w, rules.height_m as f32, l);
        let (entity, net_id) = spawn_replicated(
            context.world,
            transform,
            Appearance::Figure {
                kind: StandIn::Car,
                size: size_m,
                color,
                ground_drop: car.rest_height_m(),
                dents: ow_session::Dents::of(1.0 - health, [0.0; 4]),
            },
        );
        // Nobody has a kayak on the roof of a car they have just bought.
        let net_id = renumber(context.world, entity, |id| is_bare(id, size_m)).unwrap_or(net_id);
        let unit = CarUnit {
            car,
            kind,
            made: rules,
            body,
            entity,
            net_id,
            driver: None,
            place,
            heading_rad,
            health,
            blows: [0.0; 4],
            fixings: if kind.comes_apart() {
                let whole = ow_vehicles::Parts::WHOLE;
                ow_vehicles::Fixings::new(ow_vehicles::Build::Car, net_id.0, whole)
            } else {
                ow_vehicles::Fixings::one_piece(ow_vehicles::Build::Car)
            },
            look: CarLook::as_made([color[0], color[1], color[2]]),
            electric,
            ground: ow_terrain::Ground::default(),
            fuel: 1.0,
            charging: None,
            dirt: 0.0,
            washing: None,
            stages: [0; ow_vehicles::TUNED_PARTS],
            boot: self.empty_boot(kind),
            mending: false,
            used_s: None,
            is_first: false,
            full: 0.0,
            under: 0.0,
            underfoot: underfoot::Underfoot::default(),
            gone: false,
        };
        // A car takes the place of one that was driven off, if any.
        match self.cars.iter().position(|unit| unit.gone) {
            Some(index) => {
                if let Some(slot) = self.cars.get_mut(index) {
                    *slot = unit;
                }
                Some(index)
            }
            None => {
                self.cars.push(unit);
                Some(self.cars.len() - 1)
            }
        }
    }

    /// Has a car that was just put where another stood carry what that one did, which is known by
    /// `was`, so that nobody sees its load go, or come from nowhere.
    fn car_keeps_load(&mut self, index: usize, was: Option<NetId>, world: &mut World) {
        let Some((unit, was)) = self.cars.get_mut(index).zip(was) else {
            return;
        };
        let made = unit.made;
        let size_m = DVec3::new(made.width_m, made.height_m, made.length_m).as_vec3();
        let is_alike = |id| is_loaded_alike(was, id, size_m);
        if let Some(id) = renumber(world, unit.entity, is_alike) {
            unit.net_id = id;
        }
    }

    /// Where to put something out that would go `at` metres ahead and to the
    /// right of the start: there, or behind the start or on its other side when
    /// a building or a railway is in the way within `room_m` metres, or water is there. On a
    /// platform between two tracks it stands on the platform. `spot` says where such a place
    /// is on the map.
    fn clear_of_buildings(
        &self,
        spot: &dyn Fn(f64, f64) -> Geodetic,
        at: (f64, f64),
        room_m: f64,
    ) -> (f64, f64) {
        let is_clear = |(ahead_m, right_m): (f64, f64)| {
            let place = spot(ahead_m, right_m);
            self.is_dry(place)
                && !self.is_by_a_pool(place, room_m)
                && !self.is_by_a_track(place, room_m + TRACK_ROOM_M)
                && !self.is_in_a_landmark(place, room_m)
                && !self
                    .ground
                    .built_tiles()
                    .flat_map(|tile| &tile.buildings)
                    .filter(|building| building.roof != Roof::Deck)
                    .any(|building| is_within(place, building, room_m))
        };
        let (ahead_m, right_m) = at;
        let round_about = [
            at,
            (-ahead_m, right_m),
            (-ahead_m, -right_m),
            (ahead_m, -right_m),
        ];
        let steps = (ALONG_WITHIN_M / ALONG_STEP_M) as u32;
        let along = (1..=steps).flat_map(|step| {
            let far_m = ahead_m.abs() + f64::from(step) * ALONG_STEP_M;
            [(far_m, 0.0), (-far_m, 0.0)]
        });
        if let Some(place) = round_about.into_iter().find(|place| is_clear(*place)) {
            return place;
        }
        // Whoever starts within a house finds it there; only a track or a stand on a pier has
        // to be kept free.
        let wanted = spot(ahead_m, right_m);
        let has_to_go = self.is_by_a_track(wanted, room_m + TRACK_ROOM_M)
            || self.is_in_a_landmark(wanted, room_m);
        has_to_go
            .then(|| along.into_iter().find(|place| is_clear(*place)))
            .flatten()
            .unwrap_or(at)
    }

    /// Whether the track of a train or a tram runs within `room_m` metres of a place, over or
    /// under it too.
    fn is_by_a_track(&self, place: Geodetic, room_m: f64) -> bool {
        let frame = LocalFrame::at(place);
        let flat = |point: &ow_built::RoadPoint| {
            let point = point.point;
            let at = Geodetic::from_degrees(point.latitude_deg, point.longitude_deg, 0.0);
            let at = frame.to_local(at.to_ecef());
            (at.x, -at.z)
        };
        let tracks = self
            .ground
            .built_tiles()
            .flat_map(|tile| &tile.roads)
            .filter(|road| road.kind == ow_built::RoadKind::Rail);
        tracks.into_iter().any(|road| {
            let reach_m = room_m + f64::from(road.width_m) / 2.0;
            let nearby = ow_built::Nearby::new(place, reach_m);
            road.points.windows(2).any(|ends| match ends {
                [from, to] => {
                    nearby.may_meet([&from.point, &to.point])
                        && origin_from_wall_m(flat(from), flat(to)) < reach_m
                }
                _ => false,
            })
        })
    }

    /// Whether a place on the map is within `room_m` metres of a hall of a landmark, or of
    /// where somebody plays at one of its stands.
    fn is_in_a_landmark(&self, place: Geodetic, room_m: f64) -> bool {
        self.config.landmarks.iter().any(|landmark| {
            let at = Geodetic {
                height_m: landmark.foot.height_m,
                ..place
            };
            let at = landmark.local(at.to_ecef());
            let (x, z, room_m) = (at.x, at.z, room_m as f32);
            let in_hall = landmark.model.rooms.iter().any(|room| {
                (room.low.x - room_m..room.high.x + room_m).contains(&x)
                    && (room.low.z - room_m..room.high.z + room_m).contains(&z)
            });
            let stands = &landmark.model.games;
            in_hall
                || stands
                    .iter()
                    .any(|spot| (spot.at.x - x).hypot(spot.at.z - z) < room_m + AT_A_STAND_M)
        })
    }

    /// Whether a place on the ground is neither in a pool nor within reach of the sea, as far
    /// as is known.
    fn is_dry(&self, place: Geodetic) -> bool {
        let (latitude_rad, longitude_rad) = (place.latitude_rad, place.longitude_rad);
        let dry_m = self.config.ocean.level_m() + SEA_REACHES_M;
        let ground_m = self.ground.height_m(latitude_rad, longitude_rad);
        ground_m.is_none_or(|ground_m| ground_m > dry_m)
            && self.ground.basin_at(latitude_rad, longitude_rad).is_none()
    }

    /// Whether the ground at a place falls away so much that a parked car would not stay, as far
    /// as is known.
    fn is_steep(&self, place: Geodetic) -> bool {
        let frame = LocalFrame::at(place);
        let ground_m = |east: f64, north: f64| {
            let at = Geodetic::from_ecef(frame.to_world(DVec3::new(east, 0.0, -north)));
            self.ground.height_m(at.latitude_rad, at.longitude_rad)
        };
        let half_m = STEEP_OVER_M / 2.0;
        let rises_m = |one: Option<f64>, other: Option<f64>| Some(one? - other?);
        let eastward = rises_m(ground_m(half_m, 0.0), ground_m(-half_m, 0.0));
        let northward = rises_m(ground_m(0.0, half_m), ground_m(0.0, -half_m));
        eastward
            .zip(northward)
            .is_some_and(|(east_m, north_m)| ow_math::hypot(east_m, north_m) > STEEP_RISE_M)
    }

    /// Whether a pool, a pond or a fountain reaches within `room_m` metres of a place.
    fn is_by_a_pool(&self, place: Geodetic, room_m: f64) -> bool {
        let frame = LocalFrame::at(place);
        (0..POOL_WAYS)
            .flat_map(|way| {
                let angle = f64::from(way) / f64::from(POOL_WAYS) * std::f64::consts::TAU;
                POOL_REACHES.map(|share| (angle, room_m * share))
            })
            .any(|(angle, off_m)| {
                let to = DVec3::new(off_m * angle.sin(), 0.0, off_m * angle.cos());
                let at = Geodetic::from_ecef(frame.to_world(to));
                self.ground
                    .basin_at(at.latitude_rad, at.longitude_rad)
                    .is_some()
            })
    }

    /// How far ahead and to the right the car and the loose objects are moved
    /// together, in metres, to lie on nobody's volleyball court, in no class on a lawn and out
    /// of reach of the sea.
    fn clear_of_courts_and_sea(
        &self,
        spot: &impl Fn(f64, f64) -> Geodetic,
        now_s: f64,
    ) -> (f64, f64) {
        let is_clear = |(ahead_m, right_m): (f64, f64)| {
            [CAR_PARKED_AT_M, LOOSE_AT_M].into_iter().all(|at| {
                let place = spot(at.0 + ahead_m, at.1 + right_m);
                self.is_dry(place)
                    && !self.courts.is_on_one(place, COURT_ROOM_M)
                    && !self.is_met_on(place, COURT_ROOM_M, now_s)
            })
        };
        (0..COURT_TRIES)
            .flat_map(|ring| {
                let far_m = f64::from(ring) * COURT_STEP_M;
                [(0.0, far_m), (0.0, -far_m), (far_m, 0.0), (-far_m, 0.0)]
            })
            .find(|shift| is_clear(*shift))
            .unwrap_or_default()
    }

    /// Moves a start that is within the walls of a building to the nearest place outside
    /// them, with whoever has not yet been put there. Nobody gets out of a building with no
    /// open door; shops have one. A start that says how high it is, or was saved, is where it is on purpose.
    fn start_outdoors(&mut self, context: &mut ServerContext<'_>) {
        let start = self.config.start;
        let is_meant = self.config.load.is_some()
            || self.config.deck_m.is_some()
            || self.config.aloft_m.is_some();
        if is_meant
            || !self
                .ground
                .is_ready_at(start.latitude_rad, start.longitude_rad)
        {
            return;
        }
        let is_walled = |place: Geodetic, near_m: f64| {
            self.ground
                .built_tiles()
                .flat_map(|tile| &tile.buildings)
                .filter(|building| building.roof != Roof::Deck)
                .any(|building| is_within(place, building, near_m))
        };
        let is_in_shop = self.ground.built_tiles().any(|tile| {
            let doors = tile
                .places
                .iter()
                .filter_map(|place| ow_built::door_of(tile, place));
            doors.into_iter().any(|door| {
                let at = door.point;
                let at = Geodetic::from_degrees(at.latitude_deg, at.longitude_deg, 0.0);
                town::apart(at, start).0 < SHOP_REACHES_M
            })
        });
        if is_in_shop || !is_walled(start, 0.0) {
            return;
        }
        let frame = LocalFrame::at(Geodetic::new(start.latitude_rad, start.longitude_rad, 0.0));
        let moved = |place: Geodetic, by: DVec3| {
            let mut at = Geodetic::from_ecef(place.to_ecef() + frame.direction_to_world(by));
            at.height_m = place.height_m;
            at
        };
        let steps = (1..=(OUTDOORS_WITHIN_M / OUTDOORS_STEP_M) as u32).flat_map(|ring| {
            (0..OUTDOORS_WAYS).map(move |way| {
                let around = std::f64::consts::TAU * f64::from(way) / f64::from(OUTDOORS_WAYS);
                ow_character::heading_vector(around) * (f64::from(ring) * OUTDOORS_STEP_M)
            })
        });
        let dry_m = self.config.ocean.level_m() + SEA_REACHES_M;
        let is_free = |by: &DVec3| {
            let place = moved(start, *by);
            let ground_m = self
                .ground
                .height_m(place.latitude_rad, place.longitude_rad);
            ground_m.is_some_and(|ground_m| ground_m > dry_m) && !is_walled(place, OUTDOORS_ROOM_M)
        };
        let Some(by) = steps.into_iter().find(is_free) else {
            return;
        };
        self.config.start = moved(start, by);
        for player in self.players.values_mut().filter(|p| !p.world_known) {
            player.place = moved(player.place, by);
        }
        context.ports.telemetry.log(
            Severity::Info,
            "play",
            &format!(
                "the start was in a building; play starts {:.0} m from there, outside",
                by.length()
            ),
        );
    }

    /// Parks the car and sets out the loose objects, once the ground under
    /// the start has arrived.
    fn spawn_world(&mut self, context: &mut ServerContext<'_>) {
        if self.scenario_brings_its_own() {
            self.world_spawned = true;
            return;
        }
        let start = self.config.start;
        let frame = LocalFrame::at(Geodetic::new(start.latitude_rad, start.longitude_rad, 0.0));
        let ahead = ow_character::heading_vector(self.config.heading_rad);
        let right = DVec3::new(-ahead.z, 0.0, ahead.x);
        let spot = |forward_m: f64, right_m: f64| {
            let mut at = Geodetic::from_ecef(frame.to_world(ahead * forward_m + right * right_m));
            at.height_m = 0.0;
            at
        };
        self.settle_lawns();
        let shift = self.clear_of_courts_and_sea(&spot, context.clock.simulated_seconds());
        let spot = |forward_m: f64, right_m: f64| spot(forward_m + shift.0, right_m + shift.1);
        // The car of a session carried on from a save stands where it was
        // left, as it was left.
        let kept = self.config.load.as_ref().and_then(|save| save.car.clone());
        let car_at = kept.as_ref().map_or_else(
            || {
                let at = self.clear_of_buildings(&spot, CAR_PARKED_AT_M, CAR_ROOM_M);
                spot(at.0, at.1)
            },
            |car| Geodetic::new(car.latitude_rad, car.longitude_rad, 0.0),
        );
        let car_heading_rad = kept
            .as_ref()
            .map_or(self.config.heading_rad, |car| car.heading_rad);
        let car_health = kept.as_ref().map_or(1.0, |car| f64::from(car.health));
        if !self
            .ground
            .is_ready_at(car_at.latitude_rad, car_at.longitude_rad)
        {
            return;
        }
        let Some(terrain) = self
            .ground
            .height_m(car_at.latitude_rad, car_at.longitude_rad)
        else {
            return;
        };
        // Out at sea there is nowhere to put them, and from a steep hillside they would roll.
        let is_unfit = !self.is_dry(car_at) || self.is_steep(car_at);
        let is_unfit = is_unfit && self.config.deck_m.is_none();
        // Nor is there room for them in a hall, or where somebody plays.
        let is_unfit = is_unfit || self.is_in_a_landmark(car_at, 0.0);
        if kept.is_none() && is_unfit {
            self.world_spawned = true;
            return;
        }
        let car_deck_m = kept.as_ref().map_or(self.config.deck_m, |car| car.height_m);
        let (latitude_rad, longitude_rad) = (car_at.latitude_rad, car_at.longitude_rad);
        let is_on_its_way = !self.ground.has_town_around(latitude_rad, longitude_rad);
        if let Some(deck_m) = car_deck_m
            && (is_on_its_way || self.spawn_waited < DECK_WAIT_TICKS)
            && deck_under(context.ports.physics.as_ref(), car_at, deck_m, terrain).is_none()
        {
            self.spawn_waited += u32::from(!is_on_its_way);
            return;
        }
        self.world_spawned = true;
        let look = kept.as_ref().and_then(|car| car.look);
        let index = if kept.is_none() && self.has_a_car_already(car_at) {
            None
        } else {
            let color = look.map_or(CAR_COLOR, |look| opaque(look.made_rgb));
            self.put_car(
                car_at,
                car_deck_m,
                car_heading_rad,
                car_health,
                color,
                context,
            )
        };
        if let Some(unit) = index.and_then(|index| self.cars.get_mut(index)) {
            unit.is_first = true;
        }
        if let (Some(index), Some(look)) = (index, look) {
            self.paint_car(index, look.now_rgb, context);
        }
        if let (Some(index), Some(car)) = (index, kept) {
            self.fit_car(index, car.fit);
            self.fill_boot(index, &car.boot);
        }
        let starts_at_home = self.starts_at_home();
        // They go to one side of the start or another together.
        let pile = self.clear_of_buildings(&spot, LOOSE_AT_M, LOOSE_ROOM_M);
        let side = (pile.0 / LOOSE_AT_M.0, pile.1 / LOOSE_AT_M.1);
        let physics = context.ports.physics.as_mut();

        // Loose objects need something to rest on, and do not lie about
        // where people live.
        if !physics.capabilities().collisions || starts_at_home {
            return;
        }
        let crate_color = [0.55, 0.38, 0.2, 1.0];
        let ball_color = [0.9, 0.85, 0.2, 1.0];
        let loose: [LooseThing; 5] = [
            (
                5.0,
                -2.5,
                Shape::Cuboid {
                    half_extents_m: Vec3::splat(0.3),
                },
                Vec3::splat(0.6),
                crate_color,
                PrimitiveShape::Prop(Model::Crate),
                180.0,
            ),
            (
                5.7,
                -2.6,
                Shape::Cuboid {
                    half_extents_m: Vec3::splat(0.3),
                },
                Vec3::splat(0.6),
                crate_color,
                PrimitiveShape::Prop(Model::Crate),
                180.0,
            ),
            (
                5.35,
                -2.55,
                Shape::Cuboid {
                    half_extents_m: Vec3::splat(0.3),
                },
                Vec3::splat(0.6),
                crate_color,
                PrimitiveShape::Prop(Model::Crate),
                180.0,
            ),
            (
                3.0,
                -1.2,
                Shape::Sphere { radius_m: 0.22 },
                Vec3::splat(0.44),
                ball_color,
                PrimitiveShape::Prop(Model::BeachBall),
                90.0,
            ),
            (
                4.0,
                1.0,
                Shape::Sphere { radius_m: 0.22 },
                Vec3::splat(0.44),
                ball_color,
                PrimitiveShape::Prop(Model::BeachBall),
                90.0,
            ),
        ];
        for (index, (forward_m, right_m, shape, size, color, look, density)) in
            loose.into_iter().enumerate()
        {
            let at = spot(forward_m * side.0, right_m * side.1);
            // A car that was left there in a game that goes on stays as it stands.
            let room_m = f64::from(size.x.max(size.z)) * 0.5 + LOOSE_FROM_CAR_M;
            let made = |unit: &CarUnit| unit.kind.rules(&self.car_rules);
            let is_under = |unit: &CarUnit| {
                let off = LocalFrame::at(unit.place).to_local(at.to_ecef());
                let (sin, cos) = unit.heading_rad.sin_cos();
                let (ahead_m, right_m) = (off.x * sin - off.z * cos, off.x * cos + off.z * sin);
                ahead_m.abs() < made(unit).length_m * 0.5 + room_m
                    && right_m.abs() < made(unit).width_m * 0.5 + room_m
            };
            if self.cars.iter().any(is_under) {
                continue;
            }
            let Some(terrain) = self.ground.height_m(at.latitude_rad, at.longitude_rad) else {
                continue;
            };
            let ground = self
                .config
                .deck_m
                .and_then(|deck_m| deck_under(physics, at, deck_m, terrain))
                .or_else(|| low_deck_over((physics, &self.ground), at, terrain, None))
                .unwrap_or(terrain);
            // The third crate is stacked on the first two.
            let lift = if index == 2 { 0.95 } else { 0.35 };
            let prop_frame = LocalFrame::at(Geodetic::new(
                at.latitude_rad,
                at.longitude_rad,
                ground + lift,
            ));
            let transform = Transform::from_translation(prop_frame.origin)
                .with_rotation(prop_frame.orientation().as_quat());
            let Ok(body) = physics.create_body(BodyDesc::new(BodyKind::Dynamic, transform)) else {
                continue;
            };
            let mut collider = ColliderDesc::new(shape.clone());
            collider.density_kg_m3 = density;
            collider.restitution = if look == PrimitiveShape::Prop(Model::BeachBall) {
                0.6
            } else {
                0.1
            };
            let _ = physics.add_collider(body, collider);
            let mass_kg = physics.body_mass(body).map_or(1.0, |mass| mass.mass_kg);
            let (entity, _) = spawn_replicated(
                context.world,
                transform,
                Appearance::Primitive {
                    shape: look,
                    size,
                    color,
                },
            );
            self.props.push(Prop {
                body,
                entity,
                mass_kg,
                size_m: size,
                loose: adrift::sits_as(&shape, body, physics),
                is_wet: false,
                bursts: look == PrimitiveShape::Prop(Model::BeachBall),
            });
        }
    }

    /// Where a wheel's ray meets the world.
    fn wheel_contact(
        ground: &GroundTiles,
        physics: &dyn PhysicsPort,
        body: BodyId,
        mount: DVec3,
        down: Vec3,
        reach: f32,
    ) -> Option<WheelContact> {
        let mut best: Option<WheelContact> = physics
            .raycast(mount, down, f64::from(reach), Some(body))
            .map(|hit| WheelContact {
                distance_m: hit.distance_m as f32,
                normal: hit.normal,
            });
        // The terrain itself, from its data, so a wheel is held up even
        // where no collider has arrived or the adapter has none.
        let at = Geodetic::from_ecef(mount);
        let frame = LocalFrame::at(at);
        if let Some((terrain, normal)) = terrain_at(ground, at) {
            let straight = down.as_dvec3().dot(frame.up * -1.0);
            if straight > MIN_WHEEL_DOWN {
                let distance = ((at.height_m - terrain) / straight).max(0.0) as f32;
                if distance < reach && best.is_none_or(|held| distance < held.distance_m) {
                    best = Some(WheelContact {
                        distance_m: distance,
                        normal: frame.direction_to_world(normal.as_dvec3()).as_vec3(),
                    });
                }
            }
        }
        best
    }

    fn drive(&mut self, inputs: &PlayerInputs, dt: f32, context: &mut ServerContext<'_>) {
        let (aboard, winching) = (self.cars_aboard(), self.winching());
        let mut towed: Vec<(BodyId, CarControls)> = self.hitched_cars().collect();
        towed.extend(self.towed_cars(context.ports.physics.as_ref()));
        towed.extend(self.lifters.moved_cars());
        let gravity_m_s2 = self.nature().gravity_m_s2;
        let skies = self.skies();
        let potholes = self.traffic.rules.potholes.max(0.0);
        let physics = context.ports.physics.as_mut();
        for unit in &mut self.cars {
            if unit.gone {
                continue;
            }
            let (Ok(state), Ok(mass)) =
                (physics.body_state(unit.body), physics.body_mass(unit.body))
            else {
                continue;
            };
            let center = mass.center_of_mass;
            let rotation = state.transform.rotation;
            // A body the physics has lost its numbers for is put back where it was.
            if !(center.is_finite()
                && state.linear_velocity.is_finite()
                && state.angular_velocity.is_finite())
            {
                let frame = LocalFrame::at(unit.place);
                let turned = frame.orientation() * DQuat::from_rotation_y(-unit.heading_rad);
                let back =
                    Transform::from_translation(frame.origin).with_rotation(turned.as_quat());
                let _ = physics.set_body_transform(unit.body, back);
                let _ = physics.set_body_velocity(unit.body, Vec3::ZERO, Vec3::ZERO);
                context.ports.telemetry.log(
                    Severity::Warning,
                    "play",
                    "a car that was at no place at all was put back where it was",
                );
                continue;
            }
            let frame = LocalFrame::at_ecef(center);
            let down = rotation.rotate(-Vec3::Y);

            let input = unit.driver.and_then(|peer| inputs.of(peer)).copied();
            let forward_speed = state.linear_velocity.dot(rotation.rotate(-Vec3::Z));
            let controls = match input {
                None => towed.iter().find(|(body, _)| *body == unit.body).map_or(
                    CarControls {
                        handbrake: true,
                        ..CarControls::default()
                    },
                    |(_, controls)| *controls,
                ),
                Some(input) => {
                    // A damaged car limps. A wrecked one does not go, nor
                    // does one with an empty tank.
                    let power = if unit.has_fuel(&self.garage.fuel) && !unit.is_drowned() {
                        ow_destruction::power_left(unit.health, &self.damage.rules) as f32
                    } else {
                        0.0
                    };
                    let mut controls =
                        crate::play::lead::car_controls(&input, forward_speed, power);
                    // A carrier stands still for its winch until it is driven on.
                    let is_left_alone = input.forward.abs() < STANDS_BELOW;
                    controls.handbrake |= is_left_alone && winching.contains(&unit.body);
                    controls
                }
            };

            let reach = unit.car.reach_m();
            let mounts = unit.car.mounts();
            let moves = unit.driver.is_some() || forward_speed.abs() > underfoot::MOVES_FROM_M_S;
            unit.underfoot
                .look(center, moves, || self.ground.built_worked());
            let mut deepest_m = 0.0_f64;
            let contacts: [Option<WheelContact>; WHEELS] = std::array::from_fn(|i| {
                let mount = center + rotation.rotate(mounts[i]).as_dvec3();
                // A little farther than it reaches, for what lies higher than the ground there.
                let looks = reach + underfoot::HIGHEST_M;
                let contact =
                    Self::wheel_contact(&self.ground, physics, unit.body, mount, down, looks)?;
                let (contact, hole_m) = unit.underfoot.lies(contact, mount, down, potholes);
                deepest_m = deepest_m.max(hole_m);
                (contact.distance_m < reach).then_some(contact)
            });
            if let Some(energy_j) = unit.underfoot.knocks_j(deepest_m, forward_speed) {
                self.noise.make(underfoot::KNOCKS_AS, center, energy_j);
                if skies.at(center).wetness > underfoot::FULL_FROM {
                    self.noise.make(ow_sound::NoiseKind::Puddle, center, 0.0);
                }
            }
            let view = CarView {
                rotation,
                linear_velocity: state.linear_velocity,
                angular_velocity: state.angular_velocity,
                gravity: (frame.up * -gravity_m_s2).as_vec3(),
            };
            let contacts = if aboard.contains(&unit.body) {
                [None; WHEELS]
            } else {
                contacts
            };
            for force in unit.car.step(dt, &controls, &view, &contacts) {
                let _ = physics.apply_force_at_point(
                    unit.body,
                    force.force,
                    center + force.offset_m.as_dvec3(),
                );
            }

            if unit.driver.is_some() {
                unit.burn(f64::from(dt), &self.garage);
            }
            if moves {
                let moved_m = f64::from(forward_speed.abs() * dt);
                unit.gets_dirty(&self.garage.dirt, skies.at(center).wetness, moved_m);
            }

            // A car must never end up under the ground it was driving on.
            let mut at = Geodetic::from_ecef(center);
            if let Some(terrain) =
                self.ground
                    .floor_m(at.latitude_rad, at.longitude_rad, at.height_m)
                && at.height_m < terrain + 0.15
            {
                at.height_m = terrain + f64::from(unit.car.rest_height_m());
                let lifted = Transform::from_translation(
                    state.transform.translation + (at.to_ecef() - center),
                )
                .with_rotation(rotation);
                let _ = physics.set_body_transform(unit.body, lifted);
                let up = frame.up.as_vec3();
                let sinking = state.linear_velocity.dot(up).min(0.0);
                let _ = physics.set_body_velocity(
                    unit.body,
                    state.linear_velocity - up * sinking,
                    state.angular_velocity,
                );
            }
            unit.place = at;
            let facing = frame.direction_to_local((rotation * -Vec3::Z).as_dvec3());
            unit.heading_rad = facing.x.atan2(-facing.z);
            if let Some(transform) = context.world.get_mut::<Transform>(unit.entity) {
                // The figure is drawn about the balance point.
                *transform = Transform::from_translation(center).with_rotation(rotation);
            }
        }
    }

    /// Acts on a press of the use control: into or out of a car, or a kick.
    fn use_pressed(&mut self, peer: PeerId, context: &mut ServerContext<'_>) {
        let is_over = self.players.get(&peer).is_some_and(|player| player.is_over);
        if is_over || self.is_hurt(peer) {
            self.gives_up(peer, context);
            return;
        }
        if self.leave_friend(peer, context) {
            return;
        }
        if self.wakes(peer) {
            return;
        }
        let in_a_car = self
            .players
            .get(&peer)
            .is_some_and(|player| player.driving.is_some());
        let car_in_reach = self
            .players
            .get(&peer)
            .is_some_and(|player| self.has_car_near(player));
        let panel_open = self
            .players
            .get(&peer)
            .is_some_and(|player| player.panel != Panel::Closed);
        if !in_a_car && !panel_open && self.use_calm(peer, context) {
            return;
        }
        if !in_a_car && !panel_open && self.use_lift(peer) {
            return;
        }
        let seconds = context.clock.simulated_seconds();
        // Whoever hails a player comes before what happens to stand about.
        if !in_a_car && !panel_open && (self.use_mission(peer) || self.use_offer(peer)) {
            return;
        }
        if !in_a_car && !panel_open && self.use_film_set(peer, seconds) {
            return;
        }
        if !in_a_car
            && !panel_open
            && (self.use_race(peer, seconds)
                || self.use_street_race(peer, seconds)
                || self.use_cup(peer))
        {
            return;
        }
        if self.use_bus(peer, context) {
            return;
        }
        if self
            .players
            .get(&peer)
            .is_some_and(|player| player.sits.is_some())
        {
            self.use_bench(peer);
            return;
        }
        if self
            .players
            .get(&peer)
            .is_some_and(|player| player.on_rings.is_some())
        {
            self.use_rings(peer, context);
            return;
        }
        if (self.players.get(&peer)).is_some_and(Player::is_below) {
            self.use_drain(peer, context);
            return;
        }
        if (self.players.get(&peer)).is_some_and(|player| player.at_play.is_some()) {
            if self.use_mat(peer, context) || self.use_board(peer, context) {
                return;
            }
            self.use_playground(peer, context);
            return;
        }
        if self.sit_on_branch(peer, context) {
            return;
        }
        if self
            .players
            .get(&peer)
            .is_some_and(|player| player.at_chess.is_some())
        {
            self.use_chess(peer, context);
            return;
        }
        if self
            .players
            .get(&peer)
            .is_some_and(|player| player.at_pier.is_some())
        {
            self.use_pier(peer, context);
            return;
        }
        if self
            .players
            .get(&peer)
            .is_some_and(|player| player.looks.is_some())
        {
            self.use_telescope(peer, context);
            return;
        }
        if self.is_aboard(peer) {
            self.use_ride(peer);
            return;
        }
        if self.leave_train(peer) {
            return;
        }
        if self.leave_court(peer, context) || self.leave_sport(peer, context) {
            return;
        }
        if !in_a_car
            && !panel_open
            && (self.use_swimmer(peer, context) || self.use_far(peer, context))
        {
            return;
        }
        // Someone taken ill, or hurt and with a kit at hand, comes before whatever stands beside them.
        if !panel_open && (self.give_aid(peer, context) || self.treat(peer, context)) {
            return;
        }
        if !in_a_car && !panel_open && self.get_in_with_friend(peer, context) {
            return;
        }
        // Whoever stands at the meter of their own car means the meter.
        if !in_a_car && !panel_open && self.use_meter(peer, context) {
            return;
        }
        if !in_a_car && !panel_open && self.use_fixture(peer, context) {
            return;
        }
        if !in_a_car && self.use_craft(peer, context) {
            return;
        }
        if !in_a_car && !panel_open && self.use_hitch(peer, context) {
            return;
        }
        if !in_a_car
            && !car_in_reach
            && !panel_open
            && (self.use_ride(peer) || self.board_train(peer))
        {
            return;
        }
        if !in_a_car && !car_in_reach && !panel_open && self.help_driver(peer, context) {
            return;
        }
        if !in_a_car && !car_in_reach && !panel_open && self.use_occasion(peer, context) {
            return;
        }
        if !in_a_car && !car_in_reach && !panel_open && self.use_surprise(peer, context) {
            return;
        }
        if !in_a_car && !car_in_reach && !panel_open && self.use_supply(peer, context) {
            return;
        }
        // What lies at their feet comes before who stands about.
        if !in_a_car && !car_in_reach && !panel_open && self.pick_up(peer, context) {
            return;
        }
        if !in_a_car && !car_in_reach && !panel_open && self.use_mod_place(peer, context) {
            return;
        }
        if !in_a_car && !car_in_reach && !panel_open && self.talk_to_placed_person(peer, seconds) {
            return;
        }
        // At the window of an ice cream truck there are always others in line.
        if !in_a_car && !panel_open && self.use_ice_cream(peer, context) {
            return;
        }
        // At the booths of a festival there is a crowd as well.
        let at_booth = self
            .players
            .get(&peer)
            .is_some_and(|it| self.is_at_booth(it));
        if !in_a_car && !panel_open && at_booth && self.use_pier(peer, context) {
            return;
        }
        if !in_a_car && !car_in_reach && !panel_open && self.use_officer(peer, context) {
            return;
        }
        // A car within reach comes before a passer-by, as the prompt
        // says it does: whoever stands by a car door means the car. An
        // open panel is closed first all the same.
        if !in_a_car && (panel_open || !car_in_reach) && self.use_town(peer, context) {
            return;
        }
        // A pet, when no car is nearer to hand.
        if !in_a_car && !car_in_reach && self.use_pet(peer, context) {
            return;
        }
        if !in_a_car
            && !car_in_reach
            && (self.join_court(peer, context)
                || self.join_sport(peer, context)
                || self.leave_golf(peer, context)
                || self.join_golf(peer, context))
        {
            return;
        }
        if !in_a_car && !car_in_reach && self.use_telescope(peer, context) {
            return;
        }
        if !in_a_car && !car_in_reach && self.use_chess(peer, context) {
            return;
        }
        if !in_a_car && !car_in_reach && !panel_open && self.use_pier(peer, context) {
            return;
        }
        if !in_a_car && !car_in_reach && self.use_rings(peer, context) {
            return;
        }
        if !in_a_car && !car_in_reach && self.use_playground(peer, context) {
            return;
        }
        if !in_a_car && !car_in_reach && self.use_board(peer, context) {
            return;
        }
        if !in_a_car && !car_in_reach && self.use_mat(peer, context) {
            return;
        }
        if !in_a_car && !car_in_reach && self.use_drain(peer, context) {
            return;
        }
        if !in_a_car && !car_in_reach && self.use_tent(peer, false, context) {
            return;
        }
        if !in_a_car && !car_in_reach && self.use_fishing(peer, context) {
            return;
        }
        if !in_a_car && !car_in_reach && self.use_drink(peer, context) {
            return;
        }
        if !in_a_car && !car_in_reach && self.use_thing(peer, uses::Before::Meant, context) {
            return;
        }
        if !in_a_car && !car_in_reach && self.use_bench(peer) {
            return;
        }
        if !in_a_car && !car_in_reach && self.toss_coin(peer, context) {
            return;
        }
        if !in_a_car && !car_in_reach && self.pick_fruit(peer, context) {
            return;
        }
        if !in_a_car && !car_in_reach && self.pick_bed(peer, context) {
            return;
        }
        if !in_a_car && !car_in_reach && self.pick_flower(peer, context) {
            return;
        }
        if !in_a_car && !car_in_reach && self.use_thing(peer, uses::Before::Near, context) {
            return;
        }
        if !in_a_car && !car_in_reach && self.use_friend(peer) {
            return;
        }
        if !in_a_car && !car_in_reach && self.let_go_along(peer, context) {
            return;
        }
        // Somebody else's car comes last: there is one outside most doors.
        if !in_a_car && !car_in_reach && self.use_kerb(peer, context) {
            return;
        }
        if !in_a_car && !car_in_reach && self.untie_near(peer, context) {
            return;
        }
        let driven = self.players.get(&peer).and_then(|player| player.driving);
        if let Some(index) = driven {
            self.leave_car(peer, index, context);
            return;
        }
        let Some(player) = self.players.get_mut(&peer) else {
            return;
        };
        let physics = context.ports.physics.as_mut();
        if !player.character.is_alive() {
            return;
        }
        let here = player.place.to_ecef();
        let (ground, sea_m) = (&self.ground, self.config.ocean.level_m());
        let nearest_car = self
            .cars
            .iter()
            .enumerate()
            .filter(|(_, unit)| {
                !unit.gone
                    && unit.driver.is_none()
                    && !player.behind_walls.has(unit.net_id)
                    && !is_sunk(ground, sea_m, unit.place)
            })
            .map(|(index, unit)| (index, unit.away_m(here)))
            .min_by(|a, b| a.1.total_cmp(&b.1));
        if let Some((index, distance)) = nearest_car
            && distance <= CAR_REACH_M
        {
            // A sound car is got into. A damaged one, or one by a filling
            // station with room in its tank, is looked over first.
            if self.is_looked_over(index) {
                if let Some(player) = self.players.get_mut(&peer) {
                    player.panel = Panel::Car { car: index };
                }
            } else {
                self.enter_car(peer, index, context);
            }
            return;
        }
        // Otherwise kick the nearest loose thing.
        let frame = LocalFrame::at(player.place);
        let nearest = self
            .props
            .iter()
            .filter_map(|prop| {
                let at = physics.body_state(prop.body).ok()?.transform.translation;
                Some((prop, at.distance(here)))
            })
            .min_by(|a, b| a.1.total_cmp(&b.1));
        if let Some((prop, distance)) = nearest
            && distance <= KICK_REACH_M
        {
            let ahead = ow_character::heading_vector(player.character.facing_rad);
            let kick = frame.direction_to_world(ahead + DVec3::new(0.0, 0.35, 0.0));
            let _ =
                physics.apply_impulse(prop.body, kick.as_vec3() * (KICK_SPEED_M_S * prop.mass_kg));
            return;
        }
        if self.takes_trunk(peer) {
            return;
        }
        // Their own pets are always about, so whatever else is to hand comes before them.
        self.use_own_pet(peer);
    }

    /// Where somebody stands who gets out of a car, in the Earth's frame in metres: on its left
    /// or its right as asked for, or on the other side when something is close by there.
    /// Nothing while it goes too fast; how fast it goes up, under balloons, holds nobody in it.
    fn way_out_of(&self, car: BodyId, by_left: bool, physics: &dyn PhysicsPort) -> Option<DVec3> {
        let state = physics.body_state(car).ok()?;
        let up = state.transform.translation.normalize_or(DVec3::Y).as_vec3();
        let rises_m_s = state.linear_velocity.dot(up).max(0.0);
        if (state.linear_velocity - up * rises_m_s).length() > EXIT_SPEED_M_S {
            return None;
        }
        let left = state.transform.rotation.rotate(-Vec3::X);
        let side = if by_left { left } else { -left };
        // How far out there is room to stand one way, in metres, up to what is asked.
        let radius_m = self.character_rules.radius_m;
        let room_m = |out: Vec3, reach_m: f64| {
            let standing = Shape::Capsule {
                half_height_m: EXIT_HALF_M,
                radius_m: radius_m as f32,
            };
            let mut from = state.transform;
            from.translation += (from.rotation.rotate(Vec3::Y) * EXIT_ABOVE_M).as_dvec3();
            let hit = physics.cast_shape(&standing, from, out, reach_m, Some(car));
            // Not the body of whoever sits in it.
            let sits = |body: BodyId| {
                let mut players = self.players.values();
                players.any(|player| player.is_in_car() && player.body == Some(body))
            };
            hit.filter(|hit| !sits(hit.body))
                .map_or(reach_m, |hit| hit.distance_m)
        };
        let full_m = f64::from(EXIT_SIDE_M);
        let (near_m, far_m) = (room_m(side, full_m), room_m(-side, full_m));
        let (width_m, length_m) = self
            .cars
            .iter()
            .find(|unit| unit.body == car)
            .map(|unit| (unit.car.rules.width_m, unit.car.rules.length_m))?;
        let squeezes_m = width_m * 0.5 + radius_m + EXIT_CLEAR_M;
        let back = state.transform.rotation.rotate(Vec3::Z);
        let behind_m = length_m * 0.5 + radius_m + EXIT_CLEAR_M;
        // Between two walls they squeeze out beside it, or climb out behind.
        let (out, out_m) = if near_m >= full_m {
            (side, full_m)
        } else if far_m >= full_m {
            (-side, full_m)
        } else if near_m.max(far_m) >= squeezes_m {
            let way = if near_m >= far_m { side } else { -side };
            (way, near_m.max(far_m) - EXIT_CLEAR_M)
        } else if room_m(back, behind_m) >= behind_m {
            (back, behind_m)
        } else {
            (side, full_m)
        };
        Some(state.transform.translation + out.as_dvec3() * out_m)
    }

    /// Has a player get out of the car they drive, if it goes slowly enough.
    fn leave_car(&mut self, peer: PeerId, index: usize, context: &mut ServerContext<'_>) {
        let Some(body) = self.cars.get(index).map(|unit| unit.body) else {
            if let Some(player) = self.players.get_mut(&peer) {
                player.driving = None;
            }
            return;
        };
        let Some(beside) = self.way_out_of(body, true, context.ports.physics.as_ref()) else {
            return;
        };
        let (Some(player), Some(unit)) = (self.players.get_mut(&peer), self.cars.get_mut(index))
        else {
            return;
        };
        let (place, falls) = steps_down(&self.ground, beside);
        let facing = player.character.facing_rad;
        let (health, stamina_s) = (player.character.health, player.character.stamina_s);
        player.character = Character::new(DVec3::ZERO, facing, &self.character_rules);
        player.character.health = health;
        player.character.stamina_s = stamina_s;
        if falls {
            player.character.mode = Mode::Falling;
        }
        player.place = place;
        player.driving = None;
        unit.driver = None;
        if let Some(appearance) = context.world.get_mut::<Appearance>(player.entity) {
            *appearance = Appearance::Hidden;
        }
    }

    /// Puts a player on foot into a car nobody is driving.
    fn enter_car(&mut self, peer: PeerId, index: usize, context: &mut ServerContext<'_>) {
        // Nobody drives a trailer, nor a car that hangs on a hook.
        if (self.cars.get(index))
            .is_some_and(|unit| !unit.kind.is_driven() || self.is_hitched_behind(unit))
        {
            return;
        }
        let (Some(player), Some(unit)) = (self.players.get_mut(&peer), self.cars.get_mut(index))
        else {
            return;
        };
        if unit.gone || unit.driver.is_some() || player.driving.is_some() {
            return;
        }
        player.driving = Some(index);
        player.phone.drove = Some(unit.net_id);
        player.panel = Panel::Closed;
        unit.driver = Some(peer);
        unit.used_s = Some(context.clock.simulated_seconds());
        // Work on a car stops when it is driven off.
        unit.mending = false;
        if let Some(body) = player.body.take() {
            let _ = context.ports.physics.remove_body(body);
        }
        if let Some(appearance) = context.world.get_mut::<Appearance>(player.entity) {
            *appearance = Appearance::Hidden;
        }
        self.settle_ticket(peer, index, context.clock.simulated_seconds());
    }

    /// Whether a player swims in a rip current.
    fn is_pulled_out(&self, player: &Player) -> bool {
        let level_m = self.config.ocean.level_m();
        player.character.mode == Mode::Swimming
            && player.riding.is_none()
            && player.surf.is_none()
            && self
                .surges
                .inflow
                .pulls_out(player.place, &self.ground, level_m)
    }

    /// Whether a car is looked over before it is driven: it is damaged, or can be filled up where
    /// it stands.
    fn is_looked_over(&self, index: usize) -> bool {
        let is_damaged = |unit: &CarUnit| unit.health < 1.0;
        self.cars.get(index).is_some_and(is_damaged) || self.can_fill_up(index)
    }

    /// Whether a car that nobody drives stands within a player's reach.
    fn has_car_near(&self, player: &Player) -> bool {
        self.free_car_m(player) <= CAR_REACH_M
    }

    /// How far it is to the nearest car with nobody at its wheel, in metres, or infinity
    /// where there is none.
    fn free_car_m(&self, player: &Player) -> f64 {
        let here = player.place.to_ecef();
        self.cars
            .iter()
            .filter(|unit| !unit.gone && unit.driver.is_none())
            .filter(|unit| !player.behind_walls.has(unit.net_id))
            .map(|unit| unit.away_m(here))
            .fold(f64::INFINITY, f64::min)
    }

    fn prompt(
        &self,
        physics: &dyn PhysicsPort,
        peer: PeerId,
        player: &Player,
        hour: f64,
        seconds: f64,
    ) -> String {
        if let Some(prompt) = hurt::prompt(player, hurt::Death::of(self.medics.rules.death)) {
            return prompt;
        }
        if let Some(prompt) = town::sleep_prompt(player, self.rest_rules.falls_asleep_s) {
            return prompt;
        }
        if let Some(unit) = player.driving.and_then(|index| self.cars.get(index)) {
            if let Some(prompt) = self.lifter_seat_prompt(peer) {
                return prompt.to_owned();
            }
            // Only offered while it can be done: nobody gets out at speed.
            if let Some(words) = unit.water_words() {
                return words.to_owned();
            }
            let flat = ow_vehicles::has_flat_tyres(unit.stages);
            let hitch = (player.driving).and_then(|index| self.hitch_prompt_seated(index));
            let wash = self.wash_prompt(player);
            return match unit.car.speed_m_s.abs() <= EXIT_SPEED_M_S {
                true if unit.electric && unit.fuel < self.garage.electric.low_below => {
                    self.low_battery_words(unit)
                }
                true if !unit.has_fuel(&self.garage.fuel) => {
                    "The tank is empty. Press E to get out".to_owned()
                }
                true if flat => "The tyres are flat. Press E to get out".to_owned(),
                true if wash.is_some() => wash.unwrap_or_default(),
                true if hitch.is_some() => hitch.unwrap_or_default().to_owned(),
                true => match self.way_besides(peer, player, seconds) {
                    Some(fare) => format!("{fare}. Press E to get out"),
                    None => self
                        .car_bed_prompt(player, hour)
                        .unwrap_or("Press E to get out")
                        .to_owned(),
                },
                false if flat => "The tyres are flat".to_owned(),
                false => self.way_besides(peer, player, seconds).unwrap_or_default(),
            };
        }
        if player.along.is_some() {
            if let Some(prompt) = self.lifter_seat_prompt(peer) {
                return prompt.to_owned();
            }
            let prompt = self.along_prompt(peer, player);
            return prompt
                .filter(|prompt| !prompt.is_empty())
                .or_else(|| self.way_besides(peer, player, seconds))
                .unwrap_or_default();
        }
        // With full hands E sets the load down, whatever else is near.
        if let Some(prompt) = Self::load_prompt(player) {
            return prompt;
        }
        if let Some(prompt) = self.bench_prompt(player).filter(|_| player.sits.is_some()) {
            return prompt;
        }
        if let Some(prompt) = self
            .telescope_prompt(player)
            .filter(|_| player.looks.is_some())
        {
            return prompt;
        }
        if let Some(prompt) = self
            .rings_prompt(player)
            .filter(|_| player.on_rings.is_some())
        {
            return prompt;
        }
        if player.is_below() {
            return self.drain_prompt(player).unwrap_or_default();
        }
        if player.at_play.is_some() {
            return (self.exercise_prompt(player))
                .or_else(|| self.playground_prompt(player))
                .or_else(|| self.board_prompt(player))
                .unwrap_or_default();
        }
        if let Some(prompt) = self.branch_prompt(player, seconds) {
            return prompt;
        }
        if let Some(prompt) = self
            .chess_prompt(player)
            .filter(|_| player.at_chess.is_some())
        {
            return prompt;
        }
        if player.at_pier.is_some() {
            return self.pier_prompt(player, hour).unwrap_or_default();
        }
        // Nobody on a wave gets into the boat it carries them past.
        if let Some(prompt) = self.surf_prompt(peer).filter(|_| player.surf.is_some()) {
            return prompt;
        }
        if player.character.is_hanging() {
            return "Press Space to climb up, or C to drop".to_owned();
        }
        if let Some(prompt) = self.rescue_prompt(peer, player) {
            return prompt;
        }
        if let Some(prompt) = self.friend_line_prompt(peer, player, physics) {
            return prompt;
        }
        if let Some(prompt) = self.calm_prompt(peer, player, seconds) {
            return prompt;
        }
        if let Some(prompt) = self.far_prompt(peer, player) {
            return prompt;
        }
        if let Some(prompt) = self.lift_prompt(player) {
            return prompt;
        }
        if let Some(prompt) =
            (self.mission_prompt(player)).or_else(|| self.offer_prompt(peer, player))
        {
            return prompt;
        }
        if let Some(prompt) = self.film_prompt(player, seconds) {
            return prompt;
        }
        let race = (self.race_prompt(player, seconds))
            .or_else(|| self.street_race_prompt(peer, player, seconds));
        if let Some(prompt) = race.or_else(|| self.cup_prompt(player)) {
            return prompt;
        }
        if let Some(prompt) = self.bus_prompt(player, peer) {
            return prompt;
        }
        let plays = self.game_prompt(peer).or_else(|| self.sport_prompt(peer));
        let aid = self
            .aid_prompt(player)
            .or_else(|| self.treat_prompt(player));
        if let Some(prompt) = aid.filter(|_| plays.is_none()) {
            return prompt;
        }
        // The use key leaves a game before it takes a bicycle that lies beside the field.
        if plays.is_some() && player.riding.is_none() {
            return plays.unwrap_or_default();
        }
        if let Some(prompt) = self.along_prompt(peer, player) {
            return prompt;
        }
        if let Some(prompt) = self.meter_prompt(peer, player, seconds) {
            return prompt;
        }
        if let Some(prompt) = self.fixture_prompt(player, hour) {
            return prompt;
        }
        if let Some(prompt) = self.craft_prompt(physics, player) {
            // Whoever rides with orders is told the way when there is nothing else to say.
            let rides = player.riding.is_some();
            return match self.way_besides(peer, player, seconds).filter(|_| rides) {
                Some(way) if prompt.is_empty() => way,
                Some(way) if prompt.starts_with("Press E to ") => format!("{way}. {prompt}"),
                _ => prompt,
            };
        }
        if let Some(prompt) = self.hitch_prompt(player) {
            return prompt.to_owned();
        }
        if let Some(prompt) = self.surf_prompt(peer) {
            return prompt;
        }
        if player.seat.is_some() {
            return self.ride_prompt(peer).unwrap_or_default();
        }
        if player.berth.is_some() {
            return self.train_prompt(player, seconds).unwrap_or_default();
        }
        if let Some(prompt) = plays {
            return prompt;
        }
        // While a list is open, as in a talk, E chooses from it and gets into nothing.
        if player.panel != Panel::Closed {
            return String::new();
        }
        let here = player.place.to_ecef();
        let (ground, sea_m) = (&self.ground, self.config.ocean.level_m());
        let reached = self.cars.iter().enumerate().filter(|(_, unit)| {
            !unit.gone
                && unit.driver.is_none()
                && !player.behind_walls.has(unit.net_id)
                && !is_sunk(ground, sea_m, unit.place)
        });
        let nearest = reached
            .map(|(index, unit)| (index, unit.away_m(here)))
            .filter(|(_, away_m)| *away_m <= CAR_REACH_M)
            .min_by(|a, b| a.1.total_cmp(&b.1));
        if let Some((index, _)) = nearest {
            if self.car_tow_near(player).is_some() {
                "Press E to drive, or C with E to untie the rope".to_owned()
            } else if self.can_stop_alarm(player) {
                "Press E to drive, or C with E to stop its alarm".to_owned()
            } else if self.is_looked_over(index) {
                "Press E to look over the car and drive".to_owned()
            } else {
                "Press E to drive".to_owned()
            }
        } else {
            self.ride_prompt(peer)
                .or_else(|| self.breakdown_prompt(peer, player))
                .or_else(|| self.occasion_prompt(peer, player))
                .or_else(|| self.surprise_prompt(player))
                .or_else(|| self.supply_prompt(peer, player))
                .or_else(|| self.lying_prompt(player))
                .or_else(|| self.mod_prompt(player))
                .or_else(|| self.placed_person_prompt(player))
                .or_else(|| self.train_prompt(player, seconds))
                .or_else(|| self.ice_cream_prompt(player))
                .or_else(|| {
                    let at_booth = player.panel == Panel::Closed && self.is_at_booth(player);
                    at_booth.then(|| self.pier_prompt(player, hour)).flatten()
                })
                .or_else(|| self.officer_prompt(peer, player))
                .or_else(|| self.town_prompt(peer, player, (hour, seconds)))
                .or_else(|| self.pet_prompt(player, peer))
                .or_else(|| self.court_prompt(player))
                .or_else(|| self.sport_offer(player))
                .or_else(|| self.golf_prompt(player, peer))
                .or_else(|| self.golf_offer(player))
                .or_else(|| self.telescope_prompt(player))
                .or_else(|| self.pier_prompt(player, hour))
                .or_else(|| self.chess_prompt(player))
                .or_else(|| self.rings_prompt(player))
                .or_else(|| self.playground_prompt(player))
                .or_else(|| self.board_prompt(player))
                .or_else(|| self.exercise_prompt(player))
                .or_else(|| self.drain_prompt(player))
                .or_else(|| self.tent_prompt(peer, player))
                .or_else(|| self.detector_prompt(peer))
                .or_else(|| self.fishing_prompt(physics, peer))
                .or_else(|| self.ice_cream_call(player))
                .or_else(|| self.drink_prompt(player))
                .or_else(|| self.usable_prompt(player, uses::Before::Meant))
                .or_else(|| self.bench_prompt(player))
                .or_else(|| self.wish_prompt(player))
                .or_else(|| self.fruit_prompt(player, seconds))
                .or_else(|| self.bed_prompt(peer, player))
                .or_else(|| self.flower_prompt(peer, player))
                .or_else(|| self.usable_prompt(player, uses::Before::Near))
                .or_else(|| self.friend_prompt(peer, player))
                .or_else(|| self.company_prompt(peer, player))
                .or_else(|| self.kerb_prompt(player))
                .or_else(|| self.loose_prompt(physics, player))
                .or_else(|| self.own_pet_prompt(player, peer, true))
                .or_else(|| self.hand_prompt(peer, player))
                .or_else(|| self.bed_state(peer, player))
                .or_else(|| self.theft_prompt(peer, player))
                .or_else(|| self.smell_prompt(peer))
                .or_else(|| self.way_besides(peer, player, seconds))
                .or_else(|| self.goods_way_prompt(player))
                .or_else(|| Self::errand_prompt(player))
                .or_else(|| self.supply_way(player))
                .or_else(|| self.bus_stop_prompt(player))
                .or_else(|| self.climbing_hint(player))
                .or_else(|| self.fallen_tree_words(player))
                .or_else(|| self.own_pet_prompt(player, peer, false))
                .unwrap_or_default()
        }
    }

    fn walk(&mut self, inputs: &PlayerInputs, dt: f64, context: &mut ServerContext<'_>) {
        let seconds = context.clock.simulated_seconds();
        let tick = context.clock.tick().0;
        let physics = context.ports.physics.as_mut();
        let peers: Vec<PeerId> = self.players.keys().copied().collect();
        let traffic: Vec<BodyId> = self
            .traffic
            .bodies()
            .chain(self.trams.bodies())
            .chain(self.railway.bodies())
            .collect();
        let mut others_bodies: Vec<BodyId> = self.players.values().filter_map(|p| p.body).collect();
        let nudging = self.nudging();
        let stems: Vec<ladders::Stem> = self.damage.stems().collect();
        let grid = self.grid();
        let conflict = self.town.conflict;
        let strike = self.town.strike;
        let people_in_the_way = self.town.people_standing();
        let surf_rules = self.surf.rules;
        let surf_map = self.surf_map();
        let hulls = self.empty_hulls();
        let sea_level = self.config.ocean.level_m();
        let mut rides_ended: Vec<(PeerId, f64, bool)> = Vec::new();
        let players_at: Vec<(PeerId, DVec3)> = self
            .players
            .iter()
            .map(|(peer, player)| (*peer, player.place.to_ecef()))
            .collect();
        for peer in peers {
            let input = inputs.of(peer).copied().unwrap_or_default();
            let is_new = self
                .players
                .get(&peer)
                .is_some_and(|player| !player.world_known);
            if is_new {
                // Whoever came in before them this tick has a body since.
                others_bodies = self.players.values().filter_map(|p| p.body).collect();
            }
            let deck_wait_ticks = if is_new
                && (self.is_in_a_home(peer)
                    || self.is_in_open_flats(peer)
                    || self.opens_halls_for(peer))
            {
                FLOOR_WAIT_TICKS
            } else {
                DECK_WAIT_TICKS
            };
            let Some(player) = self.players.get_mut(&peer) else {
                continue;
            };
            let limp = player
                .ragdoll
                .as_ref()
                .is_some_and(ragdoll::Ragdoll::is_limp);
            if player.riding.is_some() || player.air.is_some() || limp {
                // Moved already, with the vehicles and the flying gear, or
                // by the physics while they lie limp.
                continue;
            }
            let before = player.place;
            let was_known = player.world_known;
            let was_falling = player.character.mode == Mode::Falling;
            let mut jumped = false;
            let mut knocked_by_fall: Option<f64> = None;
            let mut speed = 0.0;
            if let Some(unit) = player.driving.and_then(|index| self.cars.get(index)) {
                player.place = unit.place;
                player.world_known = true;
                speed = f64::from(unit.car.speed_m_s.abs());
                player.character.exert(dt, false, &self.character_rules);
            } else if player.is_carried() {
                // Carried by the wheel or the bus already.
                player.world_known = true;
                speed = f64::from(player.speed_m_s);
            } else {
                let frame = LocalFrame::at(Geodetic::new(
                    player.place.latitude_rad,
                    player.place.longitude_rad,
                    0.0,
                ));
                // Breathing gear that is carried makes a breath last longer.
                // and sore legs or a raised guard slow them.
                let pace = player.pace(&strike) * self.thicket.pace_at(player.place);
                let mut rules = self.character_rules.at_pace(pace);
                rules.breath_s += player.inventory.extra_air_s(&self.town.catalogue);
                // The cold and the heat keep the breath from coming back.
                rules.stamina_recovery *= player.warmth.breath_share(&self.warmth_rules);
                // Someone with a board paddles faster than they swim.
                if player
                    .inventory
                    .has_gear(ow_inventory::GearKind::Board, &self.town.catalogue)
                {
                    let times = surf_rules.paddle_times.max(1.0);
                    rules.swim_speed_m_s *= times;
                    rules.swim_sprint_speed_m_s *= times;
                }
                // Nobody climbs with their hands full, nor up somebody else.
                let here = player.place.to_ecef();
                let others = || {
                    let players = players_at.iter().filter(|(who, _)| *who != peer);
                    let people = people_in_the_way.iter().copied();
                    people.chain(players.map(|(_, at)| *at))
                };
                let is_by_someone = others()
                    .any(|at| at.distance(here) < rules.radius_m * 2.0 + rules.climb_reach_m);
                if player.holds.is_some() || player.lifts.is_some() || is_by_someone {
                    rules.climb_reach_m = 0.0;
                }
                if player.holds.is_some() || player.lifts.is_some() {
                    rules.cover_reach_m = 0.0;
                }
                if player.stands.is_new_at(tick) {
                    player.character.forget_floor();
                }
                let carried = player.stands.moved(player.place.to_ecef(), &*physics) / dt.max(1e-6);
                let feet = (&frame, player.place.height_m);
                let off_m_s = (player.character.mode == Mode::OnFoot)
                    .then(|| {
                        let facing_rad = player.character.facing_rad;
                        atop::slides_off(feet, others(), rules.height_m, facing_rad)
                    })
                    .flatten()
                    .unwrap_or(DVec3::ZERO);
                let escalators_m_s = self.escalator_rules.goes_m_s(grid.is_on_at(player.place));
                let around = Around {
                    frame,
                    ground: &self.ground,
                    physics: &*physics,
                    ocean: &self.config.ocean,
                    inflow: &self.surges.inflow,
                    seconds,
                    ignore: player.body,
                    rules: &rules,
                    people: &people_in_the_way,
                    ladders: self.ladders.all(),
                    stems: &stems,
                    escalators: (self.ladders.escalators(), escalators_m_s),
                    carried_m_s: frame.direction_to_local(carried) + off_m_s,
                    traffic: &traffic,
                    others: &others_bodies,
                };
                // Nobody moves until everything solid around them is there.
                let mut ready = self
                    .ground
                    .is_ready_at(player.place.latitude_rad, player.place.longitude_rad);
                // Whoever is to stand on a deck is put on it, though there
                // may be room under it.
                let mut on_deck = None;
                if ready
                    && !player.world_known
                    && let Some(deck_m) = player.deck_m
                    && let Some((terrain, _)) = terrain_at(&self.ground, player.place)
                    && deck_m > terrain + FOOTING_STEP_M
                {
                    on_deck = deck_under(physics, player.place, deck_m, terrain);
                    let is_on_its_way = !self
                        .ground
                        .has_town_around(player.place.latitude_rad, player.place.longitude_rad);
                    if on_deck.is_none() && (is_on_its_way || player.deck_waited < deck_wait_ticks)
                    {
                        player.deck_waited += u32::from(!is_on_its_way);
                        ready = false;
                    }
                }
                if let Some(deck_m) = on_deck {
                    player.place.height_m = deck_m;
                } else if ready && !player.world_known {
                    // First footing: on whatever is highest here, unless
                    // that is a roof with room under it. Then the start is
                    // indoors, on the floor. An adapter may or may not
                    // show a building's walls before its first step, and
                    // this must come out the same either way.
                    if let Some(ground) = around.ground(0.0, 0.0, f64::MAX / 4.0) {
                        let terrain = ground.height_m;
                        let floor = around
                            .ground(0.0, 0.0, terrain + FOOTING_STEP_M)
                            .map_or(terrain, |g| g.height_m);
                        let top = if let Some(deck_m) =
                            low_deck_over((physics, &self.ground), player.place, floor, player.body)
                        {
                            deck_m
                        } else if around
                            .roof_above_m(floor + FOOTING_STEP_M, FOOTING_REACH_M)
                            .is_some()
                        {
                            // On a platform or a counter under that roof, not in it.
                            low_top_over((physics, &self.ground), player.place, floor, player.body)
                                .unwrap_or(floor)
                        } else {
                            // Beside somebody, not on their head.
                            around
                                .stands_by_m(terrain + FOOTING_REACH_M)
                                .map(|by_m| by_m.max(floor))
                                .or_else(|| {
                                    let highest =
                                        around.ground(0.0, 0.0, terrain + FOOTING_REACH_M)?;
                                    Some(highest.height_m)
                                })
                                .unwrap_or(terrain)
                        };
                        // Out at sea that is the water, and not the ground under it.
                        player.place.height_m = top.max(sea_level - rules.swim_depth_m);
                        if let Some(aloft) = player.aloft_m.filter(|aloft| *aloft > 0.0) {
                            player.place.height_m = top + aloft;
                            player.character.mode = Mode::Falling;
                            player.character.velocity.y = -(FREEFALL_START_M_S);
                        }
                    }
                }
                // A deck that hangs too low to stand under may be there only once the
                // physics has moved on after the first footing.
                if ready
                    && player.world_known
                    && player.deck_waited < DECK_WAIT_TICKS
                    && player.character.mode == Mode::OnFoot
                {
                    player.deck_waited += 1;
                    if let Some(deck_m) = low_deck_over(
                        (physics, &self.ground),
                        player.place,
                        player.place.height_m,
                        player.body,
                    ) {
                        player.place.height_m = deck_m;
                    }
                }
                player.character.position = DVec3::new(0.0, player.place.height_m, 0.0);
                if ready {
                    // Someone knocked down lies where they are until
                    // they are up again.
                    player.composure.pass(dt, &conflict);
                    if !player.composure.is_down() {
                        player.composure = ow_agents::Composure::Calm;
                    }
                    let down = player.composure.is_down();
                    player.looks_rad = f64::from(input.heading_rad);
                    player.looks_up_rad = f64::from(input.pitch_rad);
                    let intent = Intent {
                        forward: if down { 0.0 } else { input.forward },
                        right: if down { 0.0 } else { input.right },
                        heading_rad: if down {
                            player.character.facing_rad as f32
                        } else {
                            input.heading_rad
                        },
                        sprint: input.sprint && !down,
                        jump: input.jump && !down,
                        dive: input.crouch && !down,
                    };
                    if let Some(mut ride) = player.surf.take() {
                        // On a wave: carried with its crest, trimming
                        // along its face.
                        let ((east, north), heading) =
                            ride.step(dt, f64::from(intent.right), seconds, &surf_rules);
                        let to = surf_map.place(east, north);
                        let depth = self
                            .ground
                            .height_m(to.latitude_rad, to.longitude_rad)
                            .map(|floor| sea_level - floor);
                        // Running into a boat ends it too. One they were
                        // beside as the wave came is left behind.
                        let struck = hulls
                            .iter()
                            .any(|hull| hull.is_met_at(to) && !hull.is_met_at(player.place));
                        let came_off = intent.dive || intent.forward < -0.5 || down || struck;
                        match depth {
                            Some(depth)
                                if depth > surf_rules.end_depth_m
                                    && !came_off
                                    && player.character.is_alive() =>
                            {
                                // Before the crest and low on its face.
                                let face_m = surf_rules.face_m(depth);
                                let (ahead_m, up_m) = surf::rider_on(face_m);
                                let (toward_east, toward_north) = surf_rules.toward();
                                let at = surf_map.place(
                                    east + toward_east * ahead_m,
                                    north + toward_north * ahead_m,
                                );
                                let local = frame.to_local(at.to_ecef());
                                let was = player.character.position;
                                let height = sea_level + up_m;
                                player.character.position = DVec3::new(local.x, height, local.z);
                                player.character.velocity =
                                    (player.character.position - was) / dt.max(1e-6);
                                player.character.velocity.y = 0.0;
                                player.character.facing_rad = heading;
                                player.character.mode = Mode::Swimming;
                                player.surf = Some(ride);
                            }
                            _ => rides_ended.push((peer, ride.ridden_m, came_off)),
                        }
                        player.world_known = true;
                        player.sprinting = false;
                    } else {
                        let report = player.character.step(dt, &intent, &rules, &around);
                        around.nudge(&mut player.character.position, &nudging, others(), dt);
                        // A hard landing on the ground that is survived
                        // knocks the player down.
                        // A roll takes some of it.
                        let jolt_m_s = report.landed_m_s.map(|speed| speed - report.softened_m_s);
                        if let Some(landed_m_s) = jolt_m_s
                            && landed_m_s >= conflict.fall_knock_m_s
                            && player.character.mode == Mode::OnFoot
                            && player.character.health > 0.0
                            && player.composure.knock(landed_m_s, &conflict)
                        {
                            knocked_by_fall = Some(landed_m_s);
                            // It is the legs that take it.
                            let sore = (landed_m_s / conflict.fall_knock_m_s.max(0.1) - 0.5)
                                .clamp(0.0, 1.0);
                            player.fighter.injuries.harm(ow_bodies::Region::Legs, sore);
                            player.fall =
                                Some(town::stumble(&frame, player.character.facing_rad, 0));
                        }
                        player.world_known = report.world_known;
                        player.footsteps += u32::from(report.footstep);
                        player.splashes += u32::from(report.splashed);
                        player.landings +=
                            u32::from(report.landed_m_s.is_some_and(|speed| speed > 1.0));
                        player.sprinting = report.gait == Gait::Sprint;
                        jumped = !was_falling && report.gait == Gait::Jump;
                    }
                    let moved = Geodetic::from_ecef(frame.to_world(player.character.position));
                    player.place = Geodetic::new(
                        moved.latitude_rad,
                        moved.longitude_rad,
                        player.character.position.y,
                    );
                    let on_foot = player.character.mode == Mode::OnFoot;
                    player.stands = around.stands_on(player.character.position, on_foot, tick);
                    let v = player.character.velocity;
                    speed = (v.x * v.x + v.z * v.z).sqrt();
                    let floor = around.ground(0.0, 0.0, player.place.height_m + 1.0).map_or(
                        player.place.height_m,
                        |ground| {
                            around
                                .water_m(0.0, 0.0)
                                .map_or(ground.height_m, |water| water.max(ground.height_m))
                        },
                    );
                    let above = player.place.height_m - floor;
                    player.above_m = above.max(0.0) as f32;
                    player.climb_m_s = v.y as f32;
                    Self::begin_freefall(player, above);
                } else {
                    player.world_known = false;
                }
            }

            player.speed_m_s = speed as f32;
            if let Some(landed_m_s) = knocked_by_fall {
                context.ports.telemetry.log(
                    Severity::Info,
                    "play",
                    &format!("a player who landed at {landed_m_s:.0} m/s was knocked down"),
                );
            }
            // The body others collide with, and the figure clients see.
            let standing = player.driving.is_none()
                && player.along.is_none()
                && player.bus.is_none()
                && player.hoist.is_none()
                && player.fetched.is_none()
                && player.world_known
                && player.air.is_none();
            // Whoever keeps low has a lower one.
            let height_m = player.character.body_height_m(&self.character_rules);
            // Whoever a crew carries off pushes nobody who stands in the way.
            if (player.body_m != height_m || player.fetched.is_some())
                && let Some(body) = player.body.take()
            {
                let _ = physics.remove_body(body);
            }
            if standing && player.body.is_none() {
                player.body_m = height_m;
                let place = player.place;
                let body = {
                    let this = &*self;
                    this.person_body(physics, place, height_m)
                };
                if let Some(player) = self.players.get_mut(&peer) {
                    player.body = body;
                }
            }
            let surfing = self
                .players
                .get(&peer)
                .is_some_and(|player| player.surf.is_some());
            let look = if surfing {
                Self::surfer_appearance()
            } else {
                let mut look = self.person_appearance();
                if let (Appearance::Figure { kind, color, .. }, Some(player)) =
                    (&mut look, self.players.get(&peer))
                {
                    *kind = if player.on_rings.is_some() {
                        StandIn::OnRings
                    } else if let Some(play) = &player.at_play {
                        play.figure
                    } else if let Some(berth) = player.berth {
                        self.trains.pose(berth)
                    } else if player.sits.is_some()
                        || player.seat.is_some()
                        || player.at_chess.is_some()
                    {
                        StandIn::Sitting
                    } else if player.character.mode == Mode::Swimming {
                        StandIn::Swimming
                    } else if player.character.mode == Mode::Climbing {
                        if player.character.is_on_ladder() {
                            StandIn::OnLadder
                        } else if player.character.is_leaping() {
                            StandIn::Leaping
                        } else if player.character.is_hanging() {
                            StandIn::Hanging
                        } else if player.character.is_vaulting() {
                            StandIn::Vaulting
                        } else {
                            StandIn::Climbing
                        }
                    } else if player.holds.is_some() || player.lifts.is_some() {
                        StandIn::Guarding
                    } else if player.character.is_sliding() {
                        StandIn::Sliding
                    } else if player.character.is_rolling() {
                        StandIn::Rolling
                    } else if player.character.is_crouched()
                        && player.fighter.figure(&strike) == StandIn::Person
                    {
                        crouches_as(&player.character)
                    } else {
                        if self.golf.is_striking(peer) {
                            StandIn::Striking
                        } else {
                            let at_work = Self::figure_at_work(player);
                            at_work.unwrap_or_else(|| player.fighter.figure(&strike))
                        }
                    };
                    *color = self.color_of(player, seconds);
                }
                look
            };
            let Some(player) = self.players.get_mut(&peer) else {
                continue;
            };
            let mut transform = Self::person_transform(player.place, player.character.facing_rad);
            // Getting up from where they lay, limb by limb.
            if let Some(ragdoll) = player.ragdoll.take() {
                match player.composure.risen_share(&conflict) {
                    Some(share) => {
                        ragdoll.show_rising(share, &transform, context.world);
                        player.ragdoll = Some(ragdoll);
                    }
                    None => ragdoll.end(physics, context.world),
                }
            }
            if let Some(on) = player.on_rings {
                transform = on.hangs;
            }
            if let Some(play) = &player.at_play {
                transform = play.shown;
            }
            let bed = player.asleep.map_or(town::Bed::None, |asleep| asleep.bed());
            let lies = match bed {
                town::Bed::Seen(feet, heading_rad) => Some((feet, heading_rad)),
                _ => (player.composure.is_flat())
                    .then_some((player.place, player.character.facing_rad)),
            };
            if let Some((mut lying, heading_rad)) = lies {
                // Flat on their back, half a body's depth off the ground.
                lying.height_m += LYING_LIFT_M;
                let upright = Self::person_transform(lying, heading_rad);
                let back = DQuat::from_rotation_x(std::f64::consts::FRAC_PI_2).as_quat();
                transform = upright.with_rotation(upright.rotation * back);
            }
            if let Some(body) = player.body {
                let upright = Transform::from_translation(transform.translation)
                    .with_rotation(LocalFrame::at(player.place).orientation().as_quat());
                let _ = physics.set_body_transform(body, upright);
            }
            // Whoever is seen on what a friend rides is put there already, and so is whoever
            // drives what is open to view.
            let car = player.driving.and_then(|index| self.cars.get(index));
            let is_placed = player.ragdoll.is_some()
                || player.along.is_some_and(|it| it.is_shown)
                || car.is_some_and(|unit| unit.kind.is_open());
            if !is_placed && let Some(held) = context.world.get_mut::<Transform>(player.entity) {
                *held = transform;
            }
            if !is_placed
                && let Some(appearance) = context.world.get_mut::<Appearance>(player.entity)
            {
                let is_seen = standing && bed != town::Bed::OutOfSight;
                let wanted = if is_seen { look } else { Appearance::Hidden };
                if *appearance != wanted {
                    *appearance = wanted;
                }
            }

            let moved_m = before.to_ecef().distance(player.place.to_ecef());
            let in_vehicle = player.driving.is_some() || player.along.is_some();
            let activity = match (in_vehicle, player.character.mode) {
                (true, _) => Activity::Driving,
                (false, Mode::Swimming) => Activity::Swimming,
                (false, _) => Activity::OnFoot,
            };
            player.did(&Observation {
                dt_seconds: dt,
                activity,
                // A jump in place is not travel; a teleport is not either,
                // nor is being put on the ground when it arrives.
                moved_m: if was_known && moved_m < 50.0 {
                    moved_m
                } else {
                    0.0
                },
                speed_m_s: speed,
                sprinting: player.sprinting,
                jumped,
                looked_rad: f64::from(input.looked_rad),
                latitude_deg: player.place.latitude_rad.to_degrees(),
                longitude_deg: player.place.longitude_rad.to_degrees(),
                script_done: player.script_done,
                stunt: None,
                vehicle: player.driving.map(|_| ow_scenario::PropKind::Car),
            });
        }
        for (peer, ridden_m, came_off) in rides_ended {
            self.end_ride(peer, ridden_m, came_off, context);
        }
    }

    fn tell(&self, tick: u64, context: &mut ServerContext<'_>) {
        let seconds = context.clock.simulated_seconds();
        let hour = self.hour(seconds);
        if let Some(eyes) = context.world.resource_mut::<crate::Eyes>() {
            for (peer, player) in &self.players {
                eyes.set(*peer, player.place.to_ecef(), Some(player.net_id));
                let doing = self.activity(player);
                let is_there = doing != PlayerActivity::Waiting;
                eyes.set_doing(*peer, is_there.then_some(doing));
            }
        }
        // Across a network, a player is told how they are as often as
        // they are told of the world.
        let tick_hz = 1.0 / context.clock.step_seconds();
        if context.ports.net.capabilities().remote
            && !tick.is_multiple_of(self.view_rules.send_every_ticks(tick_hz))
        {
            return;
        }
        let looks: BTreeMap<PeerId, (f64, f64)> = context
            .world
            .resource::<PlayerInputs>()
            .map(|inputs| {
                let look = |peer| {
                    let input = inputs.of(peer)?;
                    let looks_rad = (f64::from(input.heading_rad), f64::from(input.pitch_rad));
                    Some((peer, looks_rad))
                };
                inputs.peers().filter_map(look).collect()
            })
            .unwrap_or_default();
        let heard: Vec<(PeerId, u32)> = context
            .world
            .resource::<PlayerInputs>()
            .map(|inputs| {
                inputs
                    .peers()
                    .filter_map(|peer| Some((peer, inputs.of(peer)?.sequence)))
                    .collect()
            })
            .unwrap_or_default();
        let watched: BTreeSet<PeerId> = context
            .world
            .resource::<crate::Watchers>()
            .map(|watchers| watchers.iter().filter_map(|(_, whom)| whom).collect())
            .unwrap_or_default();
        let mut told = BTreeMap::new();
        let every = self.view_rules.send_every_ticks(tick_hz).max(1);
        for (peer, player) in &self.players {
            if !self.is_told_now(*peer, tick / every) {
                continue;
            }
            // Whose line is slow is told less often of both.
            if context
                .world
                .resource::<crate::Lines>()
                .is_some_and(|lines| !lines.is_due(*peer, context.clock.tick()))
            {
                continue;
            }
            let breath_s =
                self.character_rules.breath_s + player.inventory.extra_air_s(&self.town.catalogue);
            let unit = player.driving.and_then(|index| self.cars.get(index));
            let work = self.work_told(*peer, player, seconds);
            let task = player.task(self.on_mission(player), work, seconds);
            let task = task.or_board(|| self.board_for(*peer));
            let craft = self.ridden(player);
            let along = player.along.map(|along| along.vehicle);
            let dressed_for = self.dressed_for(seconds);
            let physics = context.ports.physics.as_ref();
            let prompt = self.prompt(physics, *peer, player, hour, seconds);
            let about = (&*context.world, physics);
            let offered = self.offered(about, (*peer, player), (hour, seconds), &prompt);
            let fireworks = self.fireworks_of(context.clock.simulated_seconds(), &player.below);
            let status = PlayerStatus {
                tick,
                follow: along.or(Some(craft.map_or_else(
                    || unit.map_or(player.net_id, |unit| unit.net_id),
                    |craft| craft.net_id,
                ))),
                activity: self.activity(player),
                speed_m_s: unit.map_or(player.speed_m_s, |unit| unit.car.speed_m_s),
                health: (player.character.health / self.character_rules.health.max(1.0)) as f32,
                stamina: (player.character.stamina_s / self.character_rules.stamina_s.max(1.0))
                    as f32,
                gear: unit.map_or(0, |unit| unit.car.gear),
                engine_rpm: unit.map_or(0.0, |unit| unit.car.engine_rpm),
                above_m: player.above_m,
                climb_m_s: player.climb_m_s,
                fuel: self.fuel(player),
                vehicle_damage: unit.map_or(0.0, |unit| (1.0 - unit.health) as f32),
                ground: craft
                    .map(|craft| craft.ground)
                    .or(unit.map(|unit| unit.ground))
                    .unwrap_or_default(),
                air: (player.character.air_s / breath_s.max(1.0)) as f32,
                warmth: warmth::told(player, &self.warmth_rules),
                footsteps: player.footsteps,
                landings: player.landings,
                splashes: player.splashes,
                prompt: {
                    // Something just said is shown before what the use
                    // control would do; it gives way after a few seconds.
                    // The marks of a throw that is being timed are not hidden by it.
                    let is_timing = self.times_a_throw(player) || self.times_a_swing(*peer);
                    match &player.said {
                        // Who can step in between two who shout, or talk down whoever comes at
                        // them, is told so all the while.
                        Some((said, until))
                            if seconds < *until
                                && !is_timing
                                && (prompt == town::QUARREL_PROMPT
                                    || town::calming::is_talking_down(&prompt)) =>
                        {
                            format!("{said} {prompt}")
                        }
                        Some((said, until)) if seconds < *until && !is_timing => said.clone(),
                        _ if self.is_pulled_out(player) => {
                            "A rip current pulls you out. Swim along the shore to leave it"
                                .to_owned()
                        }
                        _ => prompt,
                    }
                },
                scenario_title: task.title,
                scenario_text: task.text,
                scenario_progress: task.progress,
                scenario_step: task.step,
                money_cents: player.inventory.money_cents,
                panel: self.panel_lines(*peer, player, context.clock.simulated_seconds()),
                world_seconds: self
                    .world_time(context.clock.simulated_seconds())
                    .unix_seconds,
                shaking_m_s: {
                    let at = player.place.to_ecef();
                    let blast_m_s = self.blasts.shaking_m_s(at, seconds);
                    self.quakes.shaking_m_s().max(blast_m_s) as f32
                },
                weather: player.weather,
                wheels: self.rides.states_for(player.place),
                wave_height_m: self.wave_height_m() as f32,
                sea_level_m: self.config.ocean.level_m() as f32,
                grunion: self.grunion() as f32,
                sea_glow: self.sea_glow(player.place, context.clock.simulated_seconds()) as f32,
                power_on: self.has_power_at(player.place),
                bins_out: self
                    .traffic
                    .collection()
                    .bins_out(self.local_hours(seconds)),
                holiday: dressed_for.0,
                dressed_share: dressed_for.1,
                looks_through: player.looks.is_some(),
                close_up: self.close_up(player),
                rigging: craft.and_then(|unit| craft::rigging::told(&unit.craft)),
                watches: String::new(),
                has_fireworks: fireworks.is_some(),
                fireworks_of: fireworks.unwrap_or_default(),
                has_air_show: self.has_air_show(seconds, &player.below),
                line: Self::line(player),
                spouts: self.waterspouts.now.clone(),
                injuries: player.fighter.injuries.to_bytes(),
                police: self.police_status(*peer, player),
                slowed: (1.0 - player.pace(&self.town.strike) * self.thicket.pace_at(player.place))
                    as f32,
                stages: player
                    .driving
                    .and_then(|index| self.cars.get(index))
                    .map_or([0; ow_vehicles::TUNED_PARTS], |unit| unit.stages),
                growth: self.year.growth(),
                signals: self.with_alarms(
                    player.place,
                    self.traffic.signals_near(player.place, context.world),
                ),
                throws: self.throws(player),
                planned: looks
                    .get(peer)
                    .and_then(|looks_rad| self.planned(*peer, *looks_rad)),
                attempt: self.attempt(player),
                plants: self.year.rules().plants.clamp(0.0, 1.0) as f32,
                input_sequence: heard
                    .iter()
                    .find(|(from, _)| from == peer)
                    .map_or(0, |(_, sequence)| *sequence),
                offered,
                somebody: player.somebody,
                fitting: player.fitted(),
            };
            // A status that is lost is replaced by the next.
            let _ = context
                .ports
                .net
                .send(*peer, Delivery::Unreliable, status.encode());
            if watched.contains(peer) {
                told.insert(*peer, status);
            }
        }
        Self::tell_watchers(&told, tick, context);
    }
}

impl ServerModule for PlayServer {
    fn name(&self) -> &str {
        "play"
    }

    fn start(&mut self, context: &mut ServerContext<'_>) {
        self.park_everyone(context);
        context.world.insert_resource(self.view_rules);
        context.world.insert_resource(self.lobby_rules);
        context.world.insert_resource(self.voice_rules);
        context.world.insert_resource(crate::Eyes::default());
        context.world.insert_resource(crate::Greeting {
            start: Some(ow_session::StartPlace {
                latitude_rad: self.config.start.latitude_rad,
                longitude_rad: self.config.start.longitude_rad,
                heading_rad: self.config.heading_rad,
            }),
            rules: self.rules_in_force().to_text(),
        });
        let nature = *self.nature();
        context
            .ports
            .physics
            .set_surfaces(ow_port_physics::Surfaces {
                grip: nature.grip as f32,
                bounce: nature.bounce as f32,
            });
        if let Some(problem) = &self.rule_problem {
            context.ports.telemetry.log(
                Severity::Warning,
                "play",
                &format!("rules not applied: {problem}"),
            );
        }
        if let Some(problem) = &self.load_problem {
            context
                .ports
                .telemetry
                .log(Severity::Warning, "play", problem);
        }
        if let Some(save) = &self.config.load {
            context.ports.telemetry.log(
                Severity::Info,
                "play",
                &format!(
                    "carrying on from a save: {} things in the world are not as built",
                    save.damage.len()
                ),
            );
        }
    }

    fn tick(&mut self, context: &mut ServerContext<'_>) {
        let dt = context.clock.scaled_step_seconds();
        let (mut inputs, peers, gone) = self.take_inputs(context);
        let peers = self.let_watch(peers, context);
        self.still_the_hurt(&mut inputs);
        self.still_the_sleepers(&mut inputs);
        for peer in gone {
            self.leave(peer, context);
        }
        self.note_friends(context);
        self.take_handovers(context);
        self.keep_time(context);
        self.take_across(context);
        self.step_trial(context);
        self.seat_arrivals(context);
        self.mount_arrivals(context);
        for peer in &peers {
            if !self.players.contains_key(peer) && self.may_join(*peer, context) {
                self.join(*peer, context);
            }
        }
        self.note_safety(context);
        self.step_laws(context);
        self.step_inspect(context);
        self.step_fittings(context);
        self.step_looks(context);
        self.step_challenges(context);
        self.step_weather(context);
        self.step_tide(context.clock.simulated_seconds());
        self.step_grunion(context);
        self.step_eclipses(context);
        self.step_swell(dt, context.clock.simulated_seconds());
        self.step_script(context);
        self.step_mods(context);
        self.step_places(context);
        self.step_power(context);

        // The ground around every player, and around where the car waits.
        let mut places: Vec<Geodetic> = self.players.values().map(|player| player.place).collect();
        places.extend(self.car_spots());
        let (rooted, others): (Vec<_>, Vec<_>) =
            (self.crafts.iter()).partition(|unit| unit.craft.is_rooted());
        places.extend(others.into_iter().map(|unit| unit.place));
        (self.ground).stand_at(rooted.into_iter().map(|unit| unit.place).collect());
        places.extend(self.stage.awaited());
        places.extend(self.golf.awaited());
        // And around the neighbours' players who can see over the edge:
        // what goes about on this side of it is put out for them too.
        places.extend(self.viewers.iter().copied());
        // And where a neighbour's player is about to arrive.
        places.extend(
            self.parked
                .values()
                .filter(|parked| parked.handed)
                .map(|parked| parked.place),
        );
        if places.is_empty() {
            places.push(self.config.start);
        }
        let how = if self.config.lockstep || self.config.record {
            context.ports.geodata.settle();
            MakeTiles::AtOnce
        } else {
            MakeTiles::AsTheyCome
        };
        self.ground.set_sea(self.tide_level_m());
        let has_time_to_look = context.clock.tick().0.is_multiple_of(TURNOVER_EVERY_TICKS);
        self.step_turnover(has_time_to_look, context);
        let step_s = context.clock.step_seconds();
        let finished = context.timed("play.ground", |context| {
            let ports = &mut *context.ports;
            self.ground.update(
                &places,
                how,
                step_s,
                GroundPorts {
                    geodata: ports.geodata.as_mut(),
                    physics: ports.physics.as_mut(),
                    task: ports.task.as_mut(),
                    telemetry: ports.telemetry.as_mut(),
                },
            )
        });

        self.step_growing(context);
        self.settle_renewed(context);
        self.settle_records(context);
        self.step_builders(has_time_to_look, step_s, context);

        // Gravity points at the middle of the Earth from where play is, and
        // the physics origin stays near it.
        let middle = places[0].to_ecef();
        let up = LocalFrame::at(places[0]).up;
        context
            .ports
            .physics
            .set_gravity((up * -self.gear.nature.gravity_m_s2).as_vec3());
        if self
            .origin
            .is_none_or(|origin| origin.distance(middle) > ORIGIN_LAG_M)
        {
            self.origin = Some(middle);
            context.ports.physics.set_origin(middle);
        }

        if !self.world_spawned {
            self.start_outdoors(context);
            self.spawn_world(context);
        } else if !self.cars_due.is_empty() {
            self.stand_cars_due(context);
        }
        if !self.crafts_due.is_empty() {
            self.stand_crafts_due(context);
        }
        if self.craft_spawned.contains(&false) {
            self.spawn_crafts(context);
        }

        for (peer, presses) in inputs
            .peers()
            .filter_map(|peer| Some((peer, inputs.of(peer)?.use_presses)))
            .collect::<Vec<_>>()
        {
            let Some(player) = self.players.get_mut(&peer) else {
                continue;
            };
            if !player.is_heard
                && let Some(input) = inputs.of(peer)
            {
                player.is_heard = true;
                player.count_from(input);
            }
            if presses != player.use_presses {
                player.use_presses = presses;
                let surfs = player.surf.is_some();
                let crouches = inputs.of(peer).is_some_and(|input| input.crouch);
                if !surfs && !self.use_load(peer, crouches, context) {
                    self.use_pressed(peer, context);
                }
            }
            let Some(input) = inputs.of(peer).copied() else {
                continue;
            };
            let Some(player) = self.players.get_mut(&peer) else {
                continue;
            };
            if player.asleep.is_some() {
                player.count_from(&input);
                continue;
            }
            if input.gear_presses != player.gear_presses {
                player.gear_presses = input.gear_presses;
                if !self.bucket_pressed(peer, context)
                    && !self.flaps_pressed(peer)
                    && !self.machine_digs(peer, context)
                {
                    self.gear_pressed(peer, &input);
                }
            }
            let Some(player) = self.players.get_mut(&peer) else {
                continue;
            };
            if input.grapple_presses != player.grapple_presses {
                player.grapple_presses = input.grapple_presses;
                if !self.wheels_pressed(peer, context)
                    && !self.sling_pressed(peer, context)
                    && !self.machine_hooks(peer, context)
                {
                    self.grapple_pressed(peer, &input, context);
                }
            }
            let Some(player) = self.players.get_mut(&peer) else {
                continue;
            };
            if input.bag_presses != player.bag_presses {
                player.bag_presses = input.bag_presses;
                self.bag_pressed(peer);
            }
            let Some(player) = self.players.get_mut(&peer) else {
                continue;
            };
            if input.wheel_presses != player.wheel_presses {
                player.wheel_presses = input.wheel_presses;
                self.wheel_pressed(peer);
            }
            let Some(player) = self.players.get_mut(&peer) else {
                continue;
            };
            if input.phone_presses != player.phone_presses {
                player.phone_presses = input.phone_presses;
                self.phone_pressed(peer);
            }
            let Some(player) = self.players.get_mut(&peer) else {
                continue;
            };
            if input.push_presses != player.push_presses {
                player.push_presses = input.push_presses;
                let guards = player.fighter.bout.is_guarding();
                let free = player.lifts.is_none();
                if free
                    && !self.press_at_pier(peer)
                    && !self.hit_ball(peer)
                    && !self.play_ball(peer)
                    && !self.swing_club(peer)
                    && !self.skip_ride(peer)
                    && !self.change_ends(peer)
                    && !self.change_panel(peer)
                    && !self.lifters_pressed(peer, input.crouch, context)
                    && !self.turn_winches(peer)
                    && !(guards && self.take_hold(peer, input.seen_tick, context))
                {
                    self.push_pressed(peer, input.seen_tick, context);
                }
            }
            let Some(player) = self.players.get_mut(&peer) else {
                continue;
            };
            if input.picture_presses != player.picture_presses {
                player.picture_presses = input.picture_presses;
                self.take_picture(peer, &input, context);
            }
            let Some(player) = self.players.get_mut(&peer) else {
                continue;
            };
            if input.strike_presses != player.strike_presses {
                player.strike_presses = input.strike_presses;
                let heading_rad = f64::from(input.heading_rad);
                if !self.press_at_pier(peer)
                    && !self.pour(peer, context)
                    && !self.throw_load(peer, &input, context)
                    && !self.send_off(peer, &input, context)
                    && !self.garden(peer, heading_rad, context)
                    && !self.dig(peer, heading_rad, context)
                    && !self.mould(peer, heading_rad, context)
                    && !self.build(peer, (heading_rad, f64::from(input.pitch_rad)), context)
                    && !self.shoot_line(peer, &input, context)
                    && !self.raise_binoculars(peer, context)
                    && self.strike_pressed(peer, heading_rad)
                {
                    self.chop(peer, context);
                }
                if let Some(player) = self.players.get_mut(&peer)
                    && let Some(item) = player.inventory.in_hand()
                {
                    player.runner.tried(item);
                }
            }
            let Some(player) = self.players.get_mut(&peer) else {
                continue;
            };
            if input.choice_presses != player.choice_presses {
                player.choice_presses = input.choice_presses;
                self.choose(peer, &input, context);
            }
        }

        context.timed("play.vehicles", |context| {
            self.step_footing(context);
            self.drive(&inputs, dt as f32, context);
            self.step_hitches(dt, context);
            self.step_adrift(dt, context);
            self.step_pads(context);
            self.step_scooters(dt, context);
            self.lay_places_on_the_ground(context);
            self.step_horses(context);
            self.step_yards(context);
            self.step_car_park_arms(dt, context);
            self.step_stations(context);
            self.step_charging(dt, context);
            self.step_washing(dt, context);
            self.step_skateboards(context);
            self.ram_piles(dt, context);
            self.step_boat_tows(dt, context);
            self.tell_streets(context);
            self.step_crafts(&inputs, dt, context);
            self.step_special(&inputs, dt, context);
            self.step_along(&inputs, context);
            self.show_aboard(context.clock.simulated_seconds(), context);
            self.step_surf(&inputs, context);
            self.step_rides(&inputs, dt, context);
            self.step_benches(&inputs, dt, context);
            self.step_telescopes(&inputs, dt, context);
            self.step_chess(&inputs, dt, context);
            self.step_pier(&inputs, dt, context);
            self.step_rings(&inputs, dt, context);
            self.step_playgrounds(&inputs, dt, context);
            self.step_diving(&inputs, dt, context);
            self.step_treetops(&inputs, context);
            self.step_exercise(&inputs, dt, context);
            self.step_drains(&inputs, dt, context);
            self.step_sewers(dt, context);
            self.step_camp(context);
            self.step_whirls(context);
            self.step_flowers(context);
            self.step_window_cleaners(context.clock.simulated_seconds(), context);
            self.watch_drinks(context);
            self.step_warmth(dt, context);
            self.step_behind_walls(context);
            self.step_trains(dt, context);
            self.step_landmarks(how, finished, context);
            self.step_bus_riders(&inputs, context);
            self.step_lifts(dt, &inputs, context);
            self.step_extras(dt, context);
            self.step_races(dt, context);
            self.step_fun_runs(dt, context);
            self.step_street_race(dt, context);
            let now_s = context.clock.simulated_seconds();
            self.step_calming(dt, now_s, context.world);
            self.step_gala(dt, context);
        });
        context.timed("play.walk", |context| {
            self.settle_ladders();
            self.step_limp_players(dt, context);
            self.walk(&inputs, dt, context);
            self.step_stuck(&inputs, dt, context);
            self.step_stunts(dt, context);
        });
        context.timed("play.events", |context| {
            self.step_courts(&inputs, dt, context);
            self.step_sports(&inputs, dt, context);
            self.step_golf(&inputs, dt, context);
            self.step_laps(dt, context);
            self.step_occasions(dt, context);
            self.step_surprises(dt, context);
            self.keep_what_was_told(context.clock.simulated_seconds());
            self.step_berths(context);
            self.step_quake(context);
            self.step_slides(dt, context);
            self.step_holes(context);
            self.step_castles(context);
            self.step_gardens(context);
            self.step_wishes(context);
            self.step_carpentry(context);
            self.step_detectors(context);
            self.step_surge(context);
            self.step_waterspouts(context);
            self.step_brawl(|peer| inputs.of(peer).copied(), dt, context);
        });
        context.timed("play.town", |context| {
            self.step_town(dt, context);
            self.step_missions(dt, context);
        });
        context.timed("play.equipment", |context| {
            self.step_equipment(dt, context);
            self.step_lines(context);
            self.step_haul(&inputs, dt, context);
            self.step_lifters(dt, context);
            self.step_slings(dt, context);
            self.step_machines(dt, context);
        });
        context.timed("play.traffic", |context| {
            self.step_trams(dt, context);
            self.step_railway(dt, context);
            self.step_works(context);
            self.step_brigade(dt, context);
            self.step_water_mains(context);
            self.step_gas(dt, context);
            self.step_car_fires(dt, context);
            self.step_scenes(dt, context);
            self.step_cordons(dt, context);
            self.step_blasts(context);
            self.step_hydrants(dt, context);
            self.step_buckets(dt, context);
            self.undo_harm();
            self.step_hurt(dt, context);
            self.step_medics(dt, context);
            self.step_haulouts(dt, context);
            self.step_voyages(context.clock.simulated_seconds(), context);
            self.step_snakes(dt, context);
            self.step_skunks(dt, context);
            self.step_rips(context);
            self.step_rescues(dt, context);
            self.step_far_rescues(dt, context);
            self.step_phones(dt, context);
            self.step_cabs(dt, context);
            self.step_fetches(dt, context);
            self.step_breakdowns(dt, context);
            self.step_traffic(dt, context);
            self.step_kerb(dt, context);
            self.step_kerb_charging(dt, context);
            self.step_alarms(dt);
            self.step_meters(dt, context);
            self.step_houses(context);
            self.step_flats(dt, context);
            self.step_households(dt, context);
            self.step_fixtures(dt, context);
            self.step_bells(dt, context);
        });
        context.timed("play.animals", |context| {
            self.step_thicket(context);
            self.step_wildlife(dt, context);
            self.step_pets(dt, context);
            self.step_fishing(dt, context);
        });
        context.timed("play.damage", |context| {
            self.step_damage(dt, context);
            self.step_collapses(context);
            self.step_bridges(context);
            self.step_mending(context);
        });
        self.write_down_vehicles(context);
        for player in self.players.values_mut() {
            if let Some(Air::Jetpack(pack)) = &player.air {
                player.tank_kg = pack.fuel_kg.max(0.0);
            }
        }

        self.step_balls(context);
        self.step_crushed(context);
        for prop in &self.props {
            if let (Ok(state), Some(transform)) = (
                context.ports.physics.body_state(prop.body),
                context.world.get_mut::<Transform>(prop.entity),
            ) {
                transform.translation = state.transform.translation;
                transform.rotation = state.transform.rotation;
            }
        }
        self.step_stage(context);
        self.step_practice(context);
        self.step_noise(context);
        self.undo_harm();
        self.hand_over(context);
        self.show_across(context.clock.tick().0, context);
        self.tell(context.clock.tick().0, context);
        self.after_tick(&inputs, &peers, context);
        self.take_census(context);
        self.weigh(context);
    }
}

#[cfg(test)]
pub(crate) use whats_on::everything_on as whats_on_told;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn joining_players_stand_apart_and_behind_the_start() {
        let spots: Vec<(f64, f64)> = (0..32).map(PlayServer::joining_spot).collect();
        assert_eq!(spots[0], (0.0, 0.0));
        for (index, a) in spots.iter().enumerate() {
            // Nobody stands ahead of the start, where the car is parked.
            assert!(a.0 >= 0.0 && a.1 >= 0.0, "{a:?}");
            for b in &spots[index + 1..] {
                assert!((a.0 - b.0).hypot(a.1 - b.1) >= 1.4, "{a:?} {b:?}");
            }
        }
    }

    #[test]
    fn whoever_joins_is_not_put_on_somebody_who_has_moved() {
        let mut stood: Vec<(f64, f64)> = (0..6).map(PlayServer::joining_spot).collect();
        let next = PlayServer::joining_spot(6);
        assert_eq!(PlayServer::free_joining_spot(&stood), next);
        // The last of them was knocked to where the next would stand, and another walked to
        // the place after it.
        stood[5] = (next.0 + 0.3, next.1 - 0.4);
        stood[2] = PlayServer::joining_spot(7);
        let free = PlayServer::free_joining_spot(&stood);
        assert_eq!(free, PlayServer::joining_spot(8));
        let all: Vec<(f64, f64)> = (20..40).map(PlayServer::joining_spot).collect();
        let free = PlayServer::free_joining_spot(&all);
        assert!(all.iter().all(|at| *at != free));
    }

    #[test]
    fn free_play_has_no_steps_and_no_waves_until_the_weather_raises_them() {
        let config = PlayConfig::free_play(Geodetic::from_degrees(34.0, -118.5, 0.0), 0.0);
        assert!(config.scenario.steps.is_empty());
        assert!(config.ocean.waves.is_empty());
        let server = PlayServer::new(config);
        assert_eq!(server.player_count(), 0);
        assert!(server.rule_problem.is_none());
    }

    #[test]
    fn a_misspelt_rule_is_reported() {
        let mut config = PlayConfig::free_play(Geodetic::from_degrees(34.0, -118.5, 0.0), 0.0);
        config.rules = RuleSet::parse("car.mas_kg 900").unwrap();
        assert!(PlayServer::new(config).rule_problem.is_some());
    }

    #[test]
    fn the_rules_in_force_name_every_model_and_read_back() {
        let mut config = PlayConfig::free_play(Geodetic::from_degrees(34.0, -118.5, 0.0), 0.0);
        config.rules = RuleSet::parse("weather.wind_scale 2\ntraffic.density 0.5\n").unwrap();
        let server = PlayServer::new(config.clone());
        let rules = server.rules_in_force();
        assert_eq!(rules.get("weather.wind_scale"), Some(2.0));
        assert_eq!(rules.get("traffic.density"), Some(0.5));
        for name in [
            "character.jump_height_m",
            "economy.starting_money",
            "time.speed",
            "wildlife.density",
        ] {
            assert!(rules.get(name).is_some(), "{name} is missing");
        }
        assert!(rules.len() > 60, "only {} rules", rules.len());
        // Written out and read back, it starts the same session.
        config.rules = RuleSet::parse(&rules.to_text()).unwrap();
        let again = PlayServer::new(config);
        assert!(again.rule_problem.is_none(), "{:?}", again.rule_problem);
        assert_eq!(again.rules_in_force(), rules);
    }

    #[test]
    fn nobody_reaches_through_a_deck_to_what_stands_under_it() {
        let at = |east_deg: f64, height_m: f64| {
            Geodetic::from_degrees(34.009_2, -118.497_2 + east_deg, height_m).to_ecef()
        };
        // Beside each other, up a steep street, and on a pier over a motorcycle on the sand.
        assert!(is_on_a_level(at(0.0, 7.2), at(0.000_03, 7.2)));
        assert!(is_on_a_level(at(0.0, 7.2), at(0.000_05, 5.9)));
        assert!(!is_on_a_level(at(0.0, 7.2), at(0.000_03, 3.7)));
        assert!(!is_on_a_level(at(0.0, 3.7), at(0.0, 7.2)));
    }

    #[test]
    fn the_person_faces_north_at_heading_zero_and_east_at_a_quarter_turn() {
        let place = Geodetic::from_degrees(34.0, -118.5, 10.0);
        let frame = LocalFrame::at(place);
        let north = PlayServer::person_transform(place, 0.0);
        let faces = north.rotation.rotate(-Vec3::Z).as_dvec3();
        assert!(faces.dot(frame.north) > 0.999, "{faces:?}");
        let east = PlayServer::person_transform(place, std::f64::consts::FRAC_PI_2);
        let faces = east.rotation.rotate(-Vec3::Z).as_dvec3();
        assert!(faces.dot(frame.east) > 0.999, "{faces:?}");
        assert!(north.rotation.rotate(Vec3::Y).as_dvec3().dot(frame.up) > 0.999);
    }
}
