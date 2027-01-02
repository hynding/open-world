//! The headless play check.
//!
//! One scripted session on a made-up stretch of coast: stand, walk to the
//! car, get in, drive, stop, get out, run down the beach, swim, come back
//! and walk into the wall of a house. It runs the whole path (controls over the network port, the play
//! session on the server, status and snapshots back) and is the same for
//! every physics adapter, so an adapter's own tests can call it.

use crate::play::KerbWatch;
use crate::play::{PlayConfig, PlayServer};
use crate::{ClientContext, ClientModule, ClientPorts, ServerPorts, Simulation};
use ow_built::{
    Barrier, BarrierKind, Building, BuiltTile, FittingKind, GeoPoint, Hall, PavedArea, PavedKind,
    Place, Pole, PoleKind, Road, RoadKind, RoadPoint, Roof, Standing, Trains, Tree, TreeSpecies,
};
use ow_destruction::DamageBook;
use ow_economy::ShopKind;
use ow_geo::{Geodetic, LocalFrame, TileId};
use ow_null::NullGeodata;
use ow_port_geodata::TileAddress;
use ow_port_physics::PhysicsPort;
use ow_session::{Appearance, PlayerActivity, PlayerInput, PlayerStatus, StandIn};
use ow_sound::Noise;
use ow_terrain::{Basin, BasinCorner, BasinKind, Formation, TerrainTile};
use ow_world::TilesetIndex;
use std::sync::{Arc, Mutex, MutexGuard};

mod along;
mod animals;
mod apart;
mod asking;
mod astray;
mod attempt;
mod attempt_mission;
#[cfg(test)]
mod bells;
mod bench;
mod berth;
mod blackout;
mod blast;
mod boat_deck;
mod boat_tow;
mod body_lead;
mod breach;
mod breakdown;
mod bridge;
mod brigade;
mod broken_bridge;
mod bucket;
mod built;
mod bus;
mod buskers;
mod busy_world;
mod cab;
mod calls;
mod calming;
mod camp;
mod car_fire;
mod car_ramps;
mod carousel;
mod carpentry;
mod cave;
mod challenge;
mod changes;
mod charging;
#[cfg(test)]
mod chess;
mod chosen;
mod climb;
mod collapse;
mod collection;
mod collide;
mod company;
mod concert;
mod course;
mod craft_fire;
mod craft_lead;
mod crossing;
mod crowd;
mod cycle;
mod daily;
mod damage;
mod day;
mod deck;
mod detector;
mod dig;
mod diving;
mod dock;
mod drains;
mod drive_lead;
mod drop;
mod equipment;
mod escalator;
mod exercise;
mod far_rescue;
mod fares;
mod fence;
mod fetch;
mod film;
mod finds_together;
mod fire;
mod fishing;
mod fitting;
mod fixtures;
mod flats;
mod flats_together;
mod flowers;
mod followed_in;
mod friends;
mod friends_share;
mod garage;
mod gas;
mod golf;
mod goods;
mod ground_below;
mod groups;
mod growing;
#[cfg(test)]
mod habits;
mod halls;
mod handover;
mod haul;
mod haulout;
mod heavy_helicopter;
mod held;
mod helicopter;
mod hillside;
mod hitch;
mod home;
mod horse;
mod hurt;
mod hydrant;
mod ice_cream;
mod indoors;
mod inspect;
mod jet;
mod jet_ski;
mod jobs;
mod junctions;
mod kerb;
mod kinds;
mod knock;
mod ladder;
mod ladder_rescue;
mod lamp;
mod landmark;
mod laps;
mod large_things;
mod lasting;
mod law;
mod left_at_work;
mod lift;
mod lifters;
#[cfg(test)]
mod light_player;
mod lines;
mod look_through;
#[cfg(test)]
mod looks;
mod low;
mod machines;
mod made_mission;
mod mail;
mod manners;
mod market;
mod medics;
mod meters;
mod mission_deeds;
mod mission_escort;
mod mission_for_eight;
mod mission_together;
mod missions;
mod mods;
mod nature;
mod newest_together;
mod occasions;
mod off_road;
mod on_engines;
mod onlookers;
mod orchard;
mod order;
mod paddleboard;
mod parking;
mod parts;
mod pass;
mod passengers;
mod pet;
mod pets;
mod phone;
#[cfg(test)]
mod pier;
mod pile;
mod playground;
mod pool;
mod poor_lines;
mod practice;
mod pursuit;
mod quake;
mod quarters;
mod race;
mod ragdoll;
mod railway;
mod rebuilding;
mod refresh;
mod refuel;
mod rejoin;
mod replay;
mod rescue;
mod rescues_together;
mod rewind;
mod riders;
mod rides_together;
#[cfg(test)]
mod rings;
mod rip;
mod roadside;
mod rough_street;
mod round;
mod roundabout;
mod sail;
mod sandcastle;
mod scenes;
mod scooter;
mod seaplane;
mod search;
mod session;
mod shared;
mod sharing;
mod shove;
mod shutters;
mod skateboard;
mod skunks;
#[cfg(test)]
mod sleep;
mod slide;
mod snakes;
mod solid;
mod sound;
mod sport;
mod stands;
mod station_bays;
mod story_shops_together;
mod street_life;
mod street_race;
mod street_trouble;
mod strike;
mod stuck;
mod stunts;
mod sub;
mod surf;
mod surge;
mod surprises;
mod swim_lead;
#[cfg(test)]
mod telescopes;
mod theft;
mod thicket;
mod tide;
mod together;
mod tow;
mod town;
mod train;
mod tram;
mod traversal;
mod treetops;
mod truck;
mod tunnel;
mod turnover;
mod visits;
mod voice;
mod volley;
#[cfg(test)]
mod voyages;
mod walls;
mod warmth;
mod washing;
mod water_main;
mod waterspouts;
mod waves;
mod wheel;
mod whirls;
#[cfg(test)]
mod window_cleaners;
mod windsurfer;
mod wishes;
mod works;
mod yard_sale;
mod yards;

pub use along::{AlongReport, check_along};
pub use animals::{AnimalsReport, check_animals};
pub use apart::{ApartReport, check_apart};
pub use asking::{AskingReport, check_asking};
pub use astray::{AstrayReport, check_astray};
pub use attempt::{Attempt, attempt_scenario};
pub use attempt_mission::{MissionAttempt, attempt_mission};
pub use bench::{BenchReport, check_bench};
pub use berth::{BerthReport, check_berth};
pub use blackout::{BlackoutReport, check_blackout};
pub use blast::{BlastReport, check_blast};
pub use boat_deck::{BoatDeckReport, check_boat_deck};
pub use boat_tow::{BoatTowReport, check_boat_tow};
pub use body_lead::{BodyLeadReport, check_body_lead};
pub use breach::{BreachReport, check_breach};
pub use breakdown::{BreakdownReport, check_breakdown};
pub use bridge::{BridgeReport, check_bridge};
pub use brigade::{BrigadeReport, check_brigade};
pub use broken_bridge::{BrokenBridgeReport, check_broken_bridge};
pub use bucket::{BucketReport, check_bucket};
pub use built::{BuiltReport, check_built, check_built_together, check_map_changed};
pub use bus::{BusLineReport, BusReport, check_bus, check_bus_line};
pub use buskers::{BuskerReport, check_buskers};
pub use busy_world::{BusyWorldReport, check_busy_world};
pub use cab::{CabReport, check_cab};
pub use calls::{CallsReport, check_calls};
pub use calming::{CalmReport, check_calming};
pub use camp::{CampReport, check_camp};
pub use car_fire::{CarFireReport, check_car_fire};
pub use car_ramps::{CarRampsReport, check_car_ramps};
pub use carousel::{CarouselReport, check_carousel};
pub use carpentry::{CarpentryReport, check_carpentry};
pub use cave::{CaveReport, check_caves};
pub use challenge::{ChallengeReport, KEEPER_RUN, check_challenge, check_keeper};
pub use changes::{ChangeReport, check_changes};
pub use charging::{ChargingReport, check_charging};
pub use chosen::{ChosenReport, PassedOnReport, check_chosen, check_passed_on};
pub use climb::{ClimbReport, check_climb};
pub use collapse::{
    CollapseReport, LargeCollapseReport, check_collapse, check_large_collapse,
    check_struck_neighbour,
};
pub use collection::{CollectionReport, check_collection};
pub use collide::{CollideReport, check_collide};
pub use company::{CompanyReport, check_company};
pub use concert::{ConcertReport, check_concert};
pub use course::{CourseReport, check_course};
pub use craft_fire::{CraftFireReport, check_craft_fire};
pub use craft_lead::{CraftLeadReport, LedLeg, check_craft_lead};
pub use crossing::{CrossingReport, check_crossing};
pub use crowd::{CROWD, CrowdReport, check_crowd, check_crowd_timed};
pub use cycle::{CycleReport, check_cycle};
pub use daily::{DailyReport, check_daily};
pub use damage::{CrashReport, DamageReport, check_crash, check_damage};
pub use day::{DayReport, DaySeen, HourSeen, check_day, observe_day};
pub use deck::{DeckReport, check_deck};
pub use detector::{DetectorReport, check_detector};
pub use dig::{DigReport, check_dig};
pub use diving::{DivingReport, check_diving};
pub use dock::{DockReport, check_dock};
pub use drains::{DrainReport, SewerReport, check_drains, check_sewers};
pub use drive_lead::{DriveLeadReport, check_drive_lead};
pub use drop::{DropReport, check_drop_tower};
pub use equipment::{EquipmentReport, check_equipment};
pub use escalator::{EscalatorReport, check_escalator};
pub use exercise::{ExerciseReport, check_exercise};
pub use far_rescue::{
    FarRescueReport, check_far_rescue, check_rescuers, check_rope_crew, check_stations,
};
pub use fares::{FaresReport, check_fares};
pub use fence::{
    FenceReport, GardenWallReport, check_fence, check_fence_by_hand, check_garden_wall,
    check_power_pole,
};
pub use fetch::{FetchReport, check_fetch};
pub use film::{FilmReport, check_film};
pub use finds_together::{FindsTogetherReport, check_finds_together};
pub use fire::{FireReport, check_fire};
pub use fishing::{FishingReport, check_fishing};
pub use fitting::{FittingReport, check_fitting};
pub use fixtures::{FixturesReport, check_fixtures};
pub use flats::{FlatsReport, check_flats};
pub use flats_together::{FlatsTogetherReport, check_flats_together};
pub use flowers::{FlowerReport, check_flowers};
pub use followed_in::{FollowedInReport, check_followed_in};
pub use friends::{FriendsReport, check_friends};
pub use friends_share::{FriendsShareReport, check_friends_share};
pub use garage::{GarageReport, SpikesReport, check_garage, check_spikes, check_spikes_in_traffic};
pub use gas::{GasReport, check_gas};
pub use golf::{GolfReport, check_golf};
pub use goods::{GoodsReport, check_goods};
pub use ground_below::{GroundBelowReport, check_ground_below};
pub use groups::{GroupReport, check_groups};
pub use growing::{GrowingReport, check_growing};
pub use halls::{HallReport, check_halls};
pub use handover::{HandoverReport, check_handover};
pub use haul::{HaulReport, check_haul};
pub use haulout::{HauloutReport, check_haulout};
pub use heavy_helicopter::{HeavyHelicopterReport, check_heavy_helicopter};
pub use held::{HeldReport, check_held};
pub use helicopter::{HelicopterReport, check_helicopter};
pub use hillside::{HillsideReport, check_hillside};
pub use hitch::{HitchReport, check_hitch};
pub use home::{HomeReport, check_home};
pub use horse::{HorseReport, check_horse};
pub use hurt::{DeathReport, HurtReport, check_death, check_hurt, check_tape, check_ways_on};
pub use hydrant::{HydrantReport, check_hydrant};
pub use ice_cream::{IceCreamReport, check_ice_cream};
pub use indoors::{IndoorsReport, check_indoors};
pub use inspect::{InspectReport, check_inspect};
pub use jet::{JetReport, check_jet};
pub use jet_ski::{JetSkiReport, check_jet_ski};
pub use jobs::{JobsReport, check_jobs};
pub use junctions::{JunctionReport, check_junctions, check_left_lanes};
pub use kerb::{KerbReport, check_kerb};
pub use kinds::{KindDrive, KindsReport, check_car_kinds};
pub use knock::{KnockReport, check_knock};
pub use ladder::{LadderReport, check_ladder};
pub use ladder_rescue::{LadderRescueReport, check_ladder_rescue};
pub use lamp::{LampReport, check_lamp, check_lamp_shot, check_street_things, check_window_shot};
pub use landmark::{BrokenLandmarkReport, LandmarkReport, check_broken_landmark, check_landmark};
pub use laps::{LapReport, check_laps};
pub use large_things::{LargeThingsReport, check_large_things};
pub use lasting::{LastingReport, check_lasting};
pub use law::{LawReport, check_law};
pub use left_at_work::{LeftAtWorkReport, check_left_at_work};
pub use lift::{LiftReport, check_lift, check_lift_beside_a_flat, check_stuck_lift};
pub use lifters::{LiftersReport, check_lifters};
pub use lines::{FellingReport, LinesReport, check_felling, check_lines};
pub use look_through::{LookThroughReport, check_look_through};
pub use low::{LowReport, check_low};
pub use machines::{MachinesReport, WorkersReport, check_machine_workers, check_machines};
pub use made_mission::{
    MadeMissionReport, MadeTogetherReport, check_made_mission, check_made_together,
};
pub use mail::{MailReport, check_mail};
pub use manners::{MannersReport, check_manners};
pub use market::{MarketReport, check_market};
pub use medics::{MedicsReport, check_medics};
pub use meters::{MeterReport, check_meters};
pub use mission_deeds::{MISSION_DEEDS, check_mission_deeds};
pub use mission_escort::{MISSION_ESCORT, check_mission_escort};
pub use mission_for_eight::{
    MissionForEightReport, MissionTogether, attempt_mission_together, check_mission_for_eight,
};
pub use mission_together::{MissionTogetherReport, check_mission_together};
pub use missions::{MissionReport, check_missions};
pub use mods::{ModsReport, check_mods};
pub use nature::{AfloatReport, NatureReport, check_nature};
pub use newest_together::{NewestTogetherReport, check_newest_together};
pub use occasions::{OccasionReport, check_occasions};
pub use off_road::{Drive, OffRoadReport, check_off_road};
pub use on_engines::Engine;
pub use onlookers::{OnlookersReport, check_onlookers};
pub use orchard::{OrchardReport, check_orchard};
pub use order::{OrderReport, check_order};
pub use paddleboard::{PaddleboardReport, check_paddleboard};
pub use parking::{ParkingReport, check_parking};
pub use parts::{PartsReport, check_parts};
pub use pass::{PassReport, check_pass};
pub use passengers::{PassengersReport, check_passengers};
pub use pet::{PetReport, check_pet};
pub use pets::{PetsReport, check_pets};
pub use phone::{PhoneReport, check_phone};
pub use pile::{PileReport, check_pile};
pub use playground::{PlaygroundReport, check_playground};
pub use pool::{PoolReport, check_pool};
pub use poor_lines::{PoorLineReport, check_poor_lines};
pub use practice::{PracticeReport, check_practice};
pub use pursuit::{
    BlockReport, PatrolReport, PursuitReport, check_block, check_patrol, check_pursuit,
};
pub use quake::{QuakeReport, check_quake};
pub use quarters::{QuartersReport, check_quarters};
pub use race::{RaceReport, check_race};
pub use ragdoll::{RagdollReport, check_ragdoll};
pub use railway::{RailwayReport, check_railway};
pub use rebuilding::{RebuildingReport, check_rebuilding};
pub use refresh::{RefreshReport, check_refresh};
pub use refuel::{RefuelReport, check_refuel};
pub use rejoin::{RejoinReport, check_rejoin};
pub use replay::{ReplayReport, STORM_RUN, check_replay, check_replay_of};
pub use rescue::{RescueReport, check_rescue};
pub use rescues_together::{RescuesTogetherReport, check_rescues_together};
pub use rewind::{RewindReport, check_rewind};
pub use riders::{RidersReport, check_riders};
pub use rides_together::{RidesTogetherReport, check_rides_together};
pub use rip::{RipReport, check_rip};
pub use roadside::{RoadsideReport, TowInReport, check_roadside, check_tow_in};
pub use rough_street::{RoughStreetReport, check_rough_street};
pub use round::{RoundReport, check_round};
pub use roundabout::{RoundaboutReport, check_roundabout};
pub use sail::{SailReport, check_sail};
pub use sandcastle::{SandcastleReport, check_sandcastle};
pub use scenes::{SceneReport, check_scenes};
pub use scooter::{ScooterReport, check_scooter};
pub use seaplane::{SeaplaneReport, check_seaplane};
pub use search::{SearchReport, check_search};
pub use session::{SessionReport, check_session};
pub use shared::{SharedReport, check_shared};
pub use shove::{ShoveReport, check_shove};
pub use shutters::{ShuttersReport, check_shutters};
pub use skateboard::{SkateboardReport, check_skateboard};
pub use skunks::{SkunkReport, check_skunks};
pub use slide::{SlideReport, check_slide};
pub use snakes::{SnakeReport, check_snakes};
pub use solid::{SolidReport, check_solid};
pub use sound::{SoundReport, check_sound};
pub use sport::{SportReport, check_sport};
pub use stands::{StandsReport, check_stands};
pub use station_bays::{StationBaysReport, check_station_bays};
pub use story_shops_together::{StoryShopsTogetherReport, check_story_shops_together};
pub use street_life::{StreetLifeReport, check_street_life};
pub use street_race::{StreetRaceReport, check_street_race};
pub use street_trouble::{StreetTroubleReport, check_street_trouble};
pub use strike::{StrikeReport, check_strike};
pub use stuck::{StuckReport, check_stuck};
pub use stunts::{StuntReport, check_stunts};
pub use sub::{SubReport, check_sub};
pub use surf::{SurfReport, check_surf};
pub use surge::{SurgeReport, check_surge};
pub use surprises::{SurpriseReport, check_surprises};
pub use swim_lead::{SwimLeadReport, check_swim_lead};
pub use theft::{TheftReport, check_theft};
pub use thicket::{ThicketReport, check_thicket};
pub use tide::{TideReport, check_tide};
pub use together::{TogetherReport, check_together};
pub use tow::{TowReport, check_tow};
pub use town::{TownReport, check_town};
pub use train::{TrainReport, check_train};
pub use tram::{TramReport, check_tram, check_tram_driver, check_tram_riders};
pub use traversal::{GearReport, JumpReport, check_gear, check_jump};
pub use treetops::{TreetopReport, check_treetops};
pub use truck::{TruckReport, check_truck};
pub use tunnel::{TunnelReport, check_tunnel};
pub use turnover::{TurnoverReport, check_turnover};
pub use visits::{VisitsReport, check_visits};
pub use voice::{VoiceAcrossReport, VoiceReport, check_voice, check_voice_across};
pub use volley::{VolleyReport, check_volley};
pub use walls::{WallsReport, check_walls};
pub use warmth::{WarmthReport, check_warmth};
pub use washing::{WashReport, check_car_wash};
pub use water_main::{WaterMainReport, check_water_main};
pub use waterspouts::{
    SpoutFlightReport, WaterspoutReport, check_waterspout_helicopter, check_waterspouts,
};
pub use waves::{WavesReport, check_waves};
pub use wheel::{WheelReport, check_wheel};
pub use whirls::{WhirlReport, check_whirls};
pub use windsurfer::{WindsurferReport, check_windsurfer};
pub use wishes::{WishReport, check_wishes};
pub use works::{WorksReport, check_works};
pub use yard_sale::{YardSaleReport, check_yard_sale};
pub use yards::{YardReport, check_yards};

/// How many houses stand behind the first where there are many, and how far apart their
/// middles are, in metres.
const MANY_HOUSES: u32 = 14;
const HOUSES_APART_M: f64 = 34.0;
/// The simulation and frame rate of the check, in hertz.
const RATE_HZ: f64 = 60.0;
/// The tile level of the made-up coast; tiles are about 300 m across.
const LEVEL: u8 = 16;
/// Heights along one side of a tile, so samples are under 5 m apart.
const SAMPLES: u16 = 65;
/// How many tiles the coast reaches from the start in each direction.
const RINGS: u32 = 3;
/// How many steps the stair of the made-up station has, half its width, and how long its
/// platform is, in metres.
const STAIR_STEPS: u32 = 20;
const STAIR_HALF_M: f64 = 1.1;
const PLATFORM_LONG_M: f64 = 12.0;
/// The height of the flat ground the session starts on, in metres.
const LAND_M: f64 = 10.0;
/// How much the land rises for each metre north of the start.
const LAND_RISE: f64 = 0.03;
/// The beach begins this many metres south of the start.
const BEACH_STARTS_M: f64 = 20.0;
/// The beach ends this many metres south of the start, at the sea floor.
const BEACH_ENDS_M: f64 = 100.0;
/// The height of the sea floor, in metres: 6 m under a sea at zero.
const SEA_FLOOR_M: f64 = -6.0;
/// The middle of the made-up house, in metres east of the start.
const HOUSE_EAST_M: f64 = -30.0;
/// The middle of the made-up house, in metres north of the start.
const HOUSE_NORTH_M: f64 = 25.0;
/// The aeroplane's distance east of the start, in metres.
const HANGAR_EAST_M: f64 = 30.0;
/// Half the width of the house from west to east, in metres.
const HOUSE_HALF_WIDTH_M: f64 = 6.0;
/// Half the depth of the house from south to north, in metres.
const HOUSE_HALF_DEPTH_M: f64 = 5.0;
/// The same of the large building, and how high that is.
const LARGE_HALF_M: (f64, f64) = (24.0, 14.0);
const LARGE_HIGH_M: f32 = 26.0;
/// The height of the house's walls, in metres.
const HOUSE_HEIGHT_M: f32 = 6.0;
/// The height of the block that stands in the sea, in metres from the
/// bottom.
const MOLE_HEIGHT_M: f32 = 9.0;
/// How far north of the start the row of helipads is, in metres.
const HELIPADS_NORTH_M: f64 = 15.0;
/// Where the apron begins and ends to the east and to the north of the start, in metres.
const APRON_M: ((f64, f64), (f64, f64)) = ((70.0, 145.0), (40.0, 90.0));
/// The height of the top of the made-up deck, in metres.
const DECK_M: f64 = 16.0;
/// The height of the top of a pier on piles, and how thick its deck is, in
/// metres.
const PIER_DECK_M: f32 = 7.0;
const PIER_THICK_M: f32 = 1.0;
/// Half the length of each side of the made-up deck, in metres.
const DECK_HALF_M: f64 = 20.0;
/// Half the made-up garage from west to east and from south to north, in metres.
const GARAGE_HALF_M: (f64, f64) = (32.0, 20.0);
/// How many floors it has over the ground, how far apart they are and how thick, in metres.
const GARAGE_FLOORS: u32 = 2;
const GARAGE_FLOOR_M: (f32, f32) = (3.1, 0.35);
/// The height of the made-up cabin's walls, in metres.
const CABIN_HEIGHT_M: f32 = 4.0;
/// The middle of the made-up shop, in metres east of the start.
const SHOP_EAST_M: f64 = 40.0;
/// The middle of the made-up shop, in metres north of the start.
const SHOP_NORTH_M: f64 = 30.0;
/// The made-up street runs east and west this many metres north of the start.
const STREET_NORTH_M: f64 = 14.0;
/// Half the width of the made-up tower, how high it is, and how far before its wall
/// the middle of its street is, in metres.
const TOWER_HALF_M: f64 = 12.0;
const TOWER_HIGH_M: f32 = 40.0;
/// The building that people walk into, as wide as the tower: how high it is and how far over the
/// ground its floor lies, in metres, and which size of rooms it has.
const HALL_HIGH_M: f32 = 8.0;
const HALL_FLOOR_M: f32 = 0.3;
const HALL_SIZE: u8 = 2;
const STREET_BEFORE_TOWER_M: f64 = 8.0;
/// How far north of the start a footpath before the made-up shop runs, and
/// one behind it, far from the street, and their width, in metres.
const FOOTPATH_NORTH_M: f64 = 21.0;
const BACK_PATH_NORTH_M: f64 = 48.0;
const FOOTPATH_WIDTH_M: f32 = 3.0;
/// How far north of the far tram track a path runs by its stop, in metres.
const FAR_PATH_M: f64 = 13.0;
/// How far the made-up street reaches east and west of the start, in metres.
const STREET_REACH_M: f64 = 120.0;
/// The width of the made-up street, in metres.
const STREET_WIDTH_M: f32 = 7.0;
/// How many young trees stand in the row a car is driven at.
const SAPLINGS: u32 = 31;
/// How far apart the young trees stand, in metres: less than a car is wide.
const SAPLING_GAP_M: f64 = 1.4;
/// Where the middle of the row is, in metres east of the start: in front
/// of the parked car.
const SAPLINGS_EAST_M: f64 = 3.5;
/// Where the road with one street light runs, in metres east of the
/// start: its light stands beside it, in front of the parked car.
const LIT_ROAD_EAST_M: f64 = -1.5;
/// Half the length of that road, in metres: room for one light.
const LIT_ROAD_HALF_M: f64 = 27.6;
/// How far to each side of the car's way the fence and the hedge run, and
/// how far behind the fence the hedge is, in metres.
const FENCE_HALF_M: f64 = 8.0;
const HEDGE_BEYOND_M: f64 = 40.0;
/// How far east of the start the furnished road runs, and how far north it
/// begins and ends, in metres. What stands on its pavement is in the car's
/// way.
const FURNISHED_ROAD_M: (f64, f64, f64) = (-4.4, 110.0, 230.0);
/// Where the made-up bridge crosses over the motorway, in metres east and
/// north of the start: in front of the parked car.
const BRIDGE_MIDDLE_M: (f64, f64) = (3.5, 145.0);
/// How high the bridge is above the ground there, in metres.
const BRIDGE_UP_M: f64 = 6.5;
/// Half the length of the level part of the bridge, in metres.
const BRIDGE_LEVEL_HALF_M: f64 = 25.0;
/// Where the bridge begins and ends, in metres north of the start.
const BRIDGE_BEGINS_M: f64 = 60.0;
const BRIDGE_ENDS_M: f64 = 230.0;
/// How far west and east of the start the motorway goes, in metres.
const MOTORWAY_REACH_M: f64 = 260.0;
/// How tall the young trees are, in metres.
const SAPLING_HEIGHT_M: f32 = 5.0;
/// How tall the palm is that somebody climbs, in metres.
const PALM_M: f32 = 12.0;
/// How tall the tree is that one can sit in, in metres.
const SPREADING_TREE_M: f32 = 11.0;
/// How tall the orange tree is that somebody picks from, in metres.
const ORANGE_TREE_M: f32 = 3.2;
/// How many trees the grove has along each side.
const GROVE_SIDE: u32 = 7;
/// How far apart the grove's trees stand, in metres.
const GROVE_GAP_M: f64 = 6.0;
/// How tall the grove's trees are, in metres.
const GROVE_TREE_HEIGHT_M: f32 = 8.0;
/// The radius of their crowns, in metres.
const GROVE_CROWN_M: f32 = 2.5;
/// How far east of the grove's middle the tree that stands apart is, in
/// metres: further than fire can pass in any wind the check uses.
const GROVE_APART_EAST_M: f64 = 160.0;
/// Where the tree beside the start is, in metres east and north of it.
const GROVE_BESIDE_START_M: (f64, f64) = (-2.5, 1.0);
/// How far inside the south wall a walker may be found, in metres, before
/// the check says they walked through it.
const WALL_SLACK_M: f64 = 0.1;
/// How far a person's feet may be under the ground, in metres, before the
/// check says they fell through.
const FEET_SLACK_M: f64 = 0.35;
/// How far a car's balance point may be under the ground, in metres.
const CAR_SLACK_M: f64 = 0.05;

/// Where the road with bus stops runs: how far east of the start, how far
/// north its ends are and how wide it is, in metres.
const BUS_ROAD_EAST_M: f64 = -20.0;
const BUS_ROAD_ENDS_M: (f64, f64) = (-10.0, 220.0);
const BUS_ROAD_WIDTH_M: f32 = 14.0;
/// Where the paved way for the first car runs: how far east of the start, how far
/// north its ends are and how wide it is, in metres.
const DRIVEWAY_EAST_M: f64 = 3.0;
const DRIVEWAY_NORTH_M: [f64; 2] = [-5.0, 70.0];
const DRIVEWAY_WIDTH_M: f32 = 8.0;
/// How far from the edge of that road the steep bank of some checks begins, how
/// wide it is, in metres, and how much it rises for each.
const BANK_FROM_ROAD_M: f64 = 1.0;
const BANK_WIDE_M: f64 = 25.0;
const BANK_STEEP: f64 = 0.9;
/// How far north of the start its bus stops are, in metres.
const BUS_STOPS_NORTH_M: [f64; 2] = [10.0, 130.0];

/// Where the tracks of the trams are, in metres from the start: how far north
/// the one trams come by and the one they leave by are, how far east each
/// begins and ends, where the crossover leaves the one and joins the other,
/// and where trams stop on each.
const TRACKS_NORTH_M: (f64, f64) = (40.0, 44.0);
const TRACKS_EAST_M: (f64, f64) = (-500.0, 90.0);
const CROSSOVER_EAST_M: (f64, f64) = (-60.0, -95.0);
const TRAM_STOPS_EAST_M: [f64; 2] = [40.0, -250.0];
/// Where the stations of the made-up railway are, and where the way from its
/// southern track to the northern one begins and ends, in metres east of where
/// the tile after the start's begins.
const RAILWAY_STOPS_EAST_M: [f64; 2] = [45.0, 520.0];
const RAILWAY_POINTS_EAST_M: [f64; 2] = [640.0, 680.0];
/// How far from the outer tracks the gates of its crossing stand, in metres.
const GATES_FROM_TRACK_M: f64 = 6.0;

/// What the scripted session measured.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PlayReport {
    /// How far the person walked to the car, in metres.
    pub walked_m: f64,
    /// How far the car was driven, in metres.
    pub drove_m: f64,
    /// The fastest the car went, in metres per second.
    pub top_speed_m_s: f64,
    /// How far the person swam, in metres.
    pub swam_m: f64,
    /// The lowest the followed person or car was against the ground under
    /// them at any moment, in metres. Negative is below the ground.
    pub lowest_clearance_m: f64,
    /// How far short of the house's south wall the walker's middle was
    /// stopped, in metres. `None` on an adapter without shape casts, where
    /// nothing but the ground is solid.
    pub wall_gap_m: Option<f64>,
    /// How many frames the session took.
    pub frames: u32,
}

/// The height of the made-up coast, in metres, at a distance north of the
/// start in metres.
fn coast_height_m(north_m: f64) -> f64 {
    if north_m >= -BEACH_STARTS_M {
        LAND_M + LAND_RISE * north_m.clamp(0.0, 400.0)
    } else if north_m > -BEACH_ENDS_M {
        let along = (-north_m - BEACH_STARTS_M) / (BEACH_ENDS_M - BEACH_STARTS_M);
        LAND_M + (SEA_FLOOR_M - LAND_M) * along
    } else {
        SEA_FLOOR_M
    }
}

/// How long the gangway of a dock is, and how high its deck floats over the sea, in metres.
const GANGWAY_M: f64 = 14.0;
/// How wide a running track is, in metres.
const OVAL_WIDE_M: f64 = 5.0;
const DOCK_DECK_M: f32 = 0.5;

/// A ground for a game or a dock: which, where its middle is in metres east and north of the start, and
/// how far it reaches east and north, in metres.
type GroundLaid = (PavedKind, (f64, f64), (f64, f64));

/// The made-up coast.
pub(super) struct Coast {
    pub(in crate::play) start: Geodetic,
    tiles: Vec<TerrainTile>,
    /// Whether the coast has a shop and a street with people on it.
    town: bool,
    /// How far north of the start a footpath runs along the street, in
    /// metres.
    footpath_north_m: Option<f64>,
    /// How wide it is, in metres.
    footpath_width_m: f32,
    /// A row of trees across the way north: how many metres north of the
    /// start it stands, how tall its trees are in metres, and how far
    /// apart they stand in metres.
    saplings: Option<(f64, f32, f64)>,
    /// A square grove of trees with its middle this many metres north of
    /// the start, one tree standing well apart from it to the east, and
    /// one beside the start.
    grove_north_m: Option<f64>,
    /// A timber cabin, the size of the house with a pitched roof, across
    /// the way north with its middle this many metres north of the start.
    cabin_north_m: Option<f64>,
    /// A large building of several storeys in the same place, in the same way.
    large_north_m: Option<f64>,
    /// A building like the house straight ahead of the aeroplane, with its
    /// middle this many metres north of the start.
    hangar_north_m: Option<f64>,
    /// A block that stands in the sea and out of it, with its middle this
    /// many metres north of the start: less than none, for the sea is south.
    mole_north_m: Option<f64>,
    /// A short road with one street light, which stands in the way of a
    /// car going north this many metres north of the start.
    lit_road_north_m: Option<f64>,
    /// How far north of the start a power pole stands in the car's way, in
    /// metres.
    pole_north_m: Option<f64>,
    /// What stands about to bring a quarter its power, water and telephone, each so many
    /// metres east and north of the start.
    supplied_at_m: Vec<(ow_built::OutdoorKind, (f64, f64))>,
    /// How far north of the start a fence runs across the car's way, in
    /// metres, with a hedge behind it.
    fence_north_m: Option<f64>,
    /// What the first barrier across the way is, and the one beyond it.
    barrier_kinds: (BarrierKind, BarrierKind),
    /// Whether a main road runs north with what stands on its pavement in
    /// the car's way.
    furnished_road: bool,
    /// Whether trams run past the start, across the road with bus stops.
    tram_tracks: bool,
    /// Whether a railway line for passenger trains runs there instead.
    railway: bool,
    /// Where a bicycle stand is, in metres east and north of the start.
    bicycle_stand_at_m: Option<(f64, f64)>,
    /// How many helipads lie in a row east of the start, with an apron north of them if there
    /// are any.
    helipads: u32,
    /// The grounds for games that are laid out: which, where the middle is in metres east and
    /// north of the start, and how long and wide it is in metres.
    grounds: Vec<GroundLaid>,
    /// Whether a main road with two bus stops on it runs north, west of the
    /// start.
    bus_road: bool,
    /// Whether houses stand along a street north of the start.
    homes: bool,
    /// What the house is built for.
    house_purpose: ow_built::Purpose,
    /// Whether they are the buildings of a school instead.
    school: bool,
    /// How far north of the start the middle of a tall building of offices is, in metres.
    offices_north_m: Option<f64>,
    /// Whether the ground where the first car stands is paved, and north of it.
    driveway: bool,
    /// Where a bench stands, in metres east and north of the start, if one
    /// does.
    bench_at_m: Option<(f64, f64)>,
    /// The outdoor things of the map that stand there, each in metres east and north of the
    /// start.
    outdoors: Vec<(ow_built::OutdoorKind, (f64, f64))>,
    /// A building that is being built, by the street it stands at.
    site: Option<(Building, Road)>,
    /// Where a drinking fountain and a machine that sells drinks stand, in metres east and
    /// north of the start, if they do.
    drinks_at_m: Option<((f64, f64), (f64, f64))>,
    /// Where a fire hydrant stands, in metres east and north of the start.
    hydrant_at_m: Option<(f64, f64)>,
    /// Where a parking meter stands, in metres east and north of the start.
    meter_at_m: Option<(f64, f64)>,
    /// Where the pumps of a gas station stand, in metres east and north of the start.
    pumps_at_m: Vec<(f64, f64)>,
    /// Where the arch of a car wash stands that is driven through to the north, if there is
    /// one, in metres east and north of the start.
    wash_at_m: Option<(f64, f64)>,
    /// How far north of the start the middle of a tower stands, in metres, with a
    /// street before it.
    tower_north_m: Option<f64>,
    /// Whether that tower is a block of flats.
    tower_is_flats: bool,
    /// How high it is, in metres.
    tower_high_m: f32,
    /// How far north of the start the middle of a building that people walk into stands, in
    /// metres, and what it is.
    hall_north_m: Option<(f64, Hall)>,
    /// What the shop deals in.
    shop_kind: ShopKind,
    /// Whether a street goes over a motorway on a bridge, across the way
    /// north.
    bridge: bool,
    /// How high the walls of the house are, in metres.
    house_height_m: f32,
    /// Whether so many houses stand behind the first that it is town there.
    has_many_houses: bool,
    /// Whether flowers grow before the houses in June.
    has_gardens: bool,
    /// Whether four roads with junctions of every kind lie to the north.
    crossroads: bool,
    /// Whether two streets wide enough for a lane to turn left from cross north of the start.
    left_lanes: bool,
    /// How far from its middle the road round the roundabout to the north runs, in metres, if
    /// there is one, with a street to each side of it.
    roundabout_m: Option<f64>,
    /// Whether the street has a crown and a hole in it.
    is_rough: bool,
    /// What kind of street it is then.
    rough_kind: RoadKind,
    /// A wide deck, like a pier's, with room below it and its middle this
    /// many metres north of the start.
    deck_north_m: Option<f64>,
    /// A garage on several floors: how far east and north of the start its middle is, in metres.
    garage_at_m: Option<(f64, f64)>,
    /// A tree one can sit in: how far east and north of the start it stands, in metres.
    spreading_tree_m: Option<(f64, f64)>,
    /// A tall palm: how far east and north of the start it stands, in metres.
    palm_m: Option<(f64, f64)>,
    /// How far east and north of the start an orange tree stands, in metres.
    orange_tree_m: Option<(f64, f64)>,
    /// The middle of a pier as wide, which stands on piles in the sea.
    pier_north_m: Option<f64>,
    /// The height of the top of that deck, in metres above the ellipsoid.
    deck_top_m: f64,
    /// How thick that deck is, in metres, if it is open below.
    deck_thick_m: Option<f64>,
    /// A stair of a raised station, tall enough to move, that begins this many metres
    /// north of the start and climbs north to its platform.
    stair_north_m: Option<f64>,
}

/// Whether a hole in the made-up street is in the lane of whoever goes west from its middle, and
/// far enough on for them to be under way.
fn is_in_the_way_west(hole: &ow_built::Pothole) -> bool {
    const ON_M: std::ops::Range<f64> = 40.0..80.0;
    hole.left_m > 1.0 && ON_M.contains(&(STREET_REACH_M - hole.along_m))
}

/// A straight road: its kind, its width in metres, and where it begins and ends, in metres east
/// and north of the start.
type Straight = (RoadKind, f32, (f64, f64), (f64, f64));

impl Coast {
    fn new() -> Result<Self, String> {
        Self::reaching(RINGS)
    }

    /// The same with a geologic map that has one formation everywhere.
    fn over(mut self, formation: Formation) -> Result<Self, String> {
        let tiles = std::mem::take(&mut self.tiles).into_iter();
        let mapped = tiles.map(|tile| tile.with_formations(vec![formation; 4]));
        let mapped: Result<_, _> = mapped.collect();
        self.tiles = mapped.map_err(|error| error.to_string())?;
        Ok(self)
    }

    /// The coast with a steep bank along the east side of the road that buses
    /// take.
    fn with_bank() -> Result<Self, String> {
        let foot_m = BUS_ROAD_EAST_M + f64::from(BUS_ROAD_WIDTH_M) * 0.5 + BANK_FROM_ROAD_M;
        let mut coast = Self::shaped(RINGS, |east_m, north_m| {
            coast_height_m(north_m) + (east_m - foot_m).clamp(0.0, BANK_WIDE_M) * BANK_STEEP
        })?;
        coast.bus_road = true;
        Ok(coast)
    }

    /// The coast out to `rings` tiles from the start in each direction.
    fn reaching(rings: u32) -> Result<Self, String> {
        Self::shaped(rings, |_, north_m| coast_height_m(north_m))
    }

    /// The same with the height of the ground at each place, in metres east and
    /// north of the start.
    fn shaped(rings: u32, height_m: impl Fn(f64, f64) -> f64) -> Result<Self, String> {
        let start = Geodetic::from_degrees(34.0086, -118.4986, 0.0);
        let frame = LocalFrame::at(start);
        let at = TileId::containing(LEVEL, start.latitude_rad, start.longitude_rad);
        let side = usize::from(SAMPLES) + 2;
        let mut tiles = Vec::new();
        for y in at.y.saturating_sub(rings)..=at.y + rings {
            for x in at.x.saturating_sub(rings)..=at.x + rings {
                let id = TileId::new(LEVEL, x, y).ok_or("the coast runs off the globe")?;
                let bounds = id.bounds();
                let step = 1.0 / f64::from(SAMPLES - 1);
                let mut heights = Vec::with_capacity(side * side);
                for row in 0..side {
                    for column in 0..side {
                        // The stored grid has a ring of one sample outside the tile.
                        let v = (row as f64 - 1.0) * step;
                        let u = (column as f64 - 1.0) * step;
                        let place = Geodetic::new(
                            bounds.south_rad + v * bounds.height_rad(),
                            bounds.west_rad + u * bounds.width_rad(),
                            0.0,
                        );
                        let local = frame.to_local(place.to_ecef());
                        heights.push(height_m(local.x, -local.z) as f32);
                    }
                }
                tiles.push(
                    TerrainTile::new(id, SAMPLES, heights, Vec::new())
                        .map_err(|error| error.to_string())?,
                );
            }
        }
        Ok(Self {
            start,
            tiles,
            town: false,
            footpath_north_m: None,
            footpath_width_m: FOOTPATH_WIDTH_M,
            saplings: None,
            grove_north_m: None,
            cabin_north_m: None,
            large_north_m: None,
            hangar_north_m: None,
            mole_north_m: None,
            crossroads: false,
            left_lanes: false,
            roundabout_m: None,
            is_rough: false,
            rough_kind: RoadKind::Residential,
            bridge: false,
            lit_road_north_m: None,
            pole_north_m: None,
            supplied_at_m: Vec::new(),
            fence_north_m: None,
            barrier_kinds: (BarrierKind::Fence, BarrierKind::Hedge),
            furnished_road: false,
            tram_tracks: false,
            railway: false,
            bicycle_stand_at_m: None,
            helipads: 0,
            grounds: Vec::new(),
            bus_road: false,
            homes: false,
            house_purpose: ow_built::Purpose::Other,
            school: false,
            offices_north_m: None,
            driveway: false,
            bench_at_m: None,
            outdoors: Vec::new(),
            site: None,
            drinks_at_m: None,
            hydrant_at_m: None,
            meter_at_m: None,
            pumps_at_m: Vec::new(),
            wash_at_m: None,
            tower_north_m: None,
            tower_is_flats: false,
            tower_high_m: TOWER_HIGH_M,
            hall_north_m: None,
            shop_kind: ShopKind::Grocery,
            deck_north_m: None,
            garage_at_m: None,
            spreading_tree_m: None,
            palm_m: None,
            orange_tree_m: None,
            pier_north_m: None,
            deck_top_m: DECK_M,
            deck_thick_m: None,
            stair_north_m: None,
            house_height_m: HOUSE_HEIGHT_M,
            has_many_houses: false,
            has_gardens: false,
        })
    }

    /// Digs a swimming pool, `size_m` metres from west to east and from south to north,
    /// whose near side is `north_m` metres north of the start.
    fn dig_pool(&mut self, north_m: f64, size_m: (f64, f64), depth_m: f64) {
        self.dig_basin(BasinKind::Pool, north_m, size_m, depth_m);
    }

    /// Digs a basin of some sort in the same way.
    fn dig_basin(&mut self, kind: BasinKind, north_m: f64, size_m: (f64, f64), depth_m: f64) {
        let (half, far_m) = (size_m.0 * 0.5, north_m + size_m.1);
        let places = [
            (-half, north_m),
            (half, north_m),
            (half, far_m),
            (-half, far_m),
        ]
        .map(|(east_m, north_m)| (self.place(east_m, north_m), coast_height_m(north_m)));
        for tile in &mut self.tiles {
            let bounds = tile.id().bounds();
            let corners = places.map(|(at, ground_m)| BasinCorner {
                u: (at.longitude_rad - bounds.west_rad) / bounds.width_rad(),
                v: (at.latitude_rad - bounds.south_rad) / bounds.height_rad(),
                ground_m,
            });
            let basin = Basin {
                kind,
                corners: corners.to_vec(),
                level_m: pool_level_m(north_m, far_m),
                depth_m,
            };
            *tile = tile.clone().with_basins(vec![basin]);
        }
    }

    /// The place a distance east and north of the start, in metres.
    pub(super) fn place(&self, east_m: f64, north_m: f64) -> Geodetic {
        let frame = LocalFrame::at(self.start);
        Geodetic::from_ecef(frame.to_world(ow_math::DVec3::new(east_m, 0.0, -north_m)))
    }

    /// The coast with a shop on it and a street with people.
    pub(super) fn with_town() -> Result<Self, String> {
        let mut coast = Self::new()?;
        coast.town = true;
        Ok(coast)
    }

    /// The coast with a town of many houses on it, in two rows behind the first.
    fn with_many_houses() -> Result<Self, String> {
        let mut coast = Self::with_town()?;
        coast.has_many_houses = true;
        Ok(coast)
    }

    /// The coast with a town on it whose house, `height_m` metres high, stands with its back in a
    /// hillside: the ground climbs `steep` metres a metre from its front wall on.
    fn with_hillside(height_m: f32, steep: f64) -> Result<Self, String> {
        let front_m = HOUSE_NORTH_M - HOUSE_HALF_DEPTH_M;
        let mut coast = Self::shaped(RINGS, |east_m, north_m| {
            let aside_m = (east_m - HOUSE_EAST_M).abs() - HOUSE_HALF_WIDTH_M;
            let climbs_m = (north_m - front_m).clamp(0.0, 2.0 * HOUSE_HALF_DEPTH_M) * steep;
            coast_height_m(north_m) + climbs_m * (1.0 - aside_m.clamp(0.0, 8.0) / 8.0)
        })?;
        coast.town = true;
        coast.house_height_m = height_m;
        Ok(coast)
    }

    /// The tile of the house as it is read, with all that is built on it: the house is its first
    /// building.
    pub(super) fn house_tile(&self) -> Result<BuiltTile, String> {
        let at = self.place(HOUSE_EAST_M, HOUSE_NORTH_M);
        let id = TileId::containing(LEVEL, at.latitude_rad, at.longitude_rad);
        BuiltTile::decode(&self.built_on(id).encode()).map_err(|error| error.to_string())
    }

    /// The made-up house: four walls and a flat roof on the high ground.
    fn house(&self) -> Building {
        Building {
            height_m: self.house_height_m,
            purpose: self.house_purpose,
            ..self.block(HOUSE_EAST_M, HOUSE_NORTH_M)
        }
    }

    /// The made-up shop: a building like the house, with a door in the
    /// middle of its south wall.
    fn shop(&self, building: u32) -> (Building, Place) {
        let block = self.block(SHOP_EAST_M, SHOP_NORTH_M);
        let place = Place {
            building,
            edge: 0,
            along: 0.5,
            // Over the ground, which climbs towards the back of its room.
            floor_m: block.base_m + 0.3,
            kind: self.shop_kind.index(),
            seed: 41,
            letting: Default::default(),
        };
        (block, place)
    }

    /// The coast with roads that meet: a main road, with a road across it
    /// and a street off it, and streets that cross each other behind.
    pub(super) fn with_crossroads() -> Result<Self, String> {
        let mut coast = Self::new()?;
        coast.crossroads = true;
        Ok(coast)
    }

    /// The coast with two streets that cross at lights and have a lane for turning left there.
    fn with_left_lanes() -> Result<Self, String> {
        let mut coast = Self::new()?;
        coast.left_lanes = true;
        Ok(coast)
    }

    /// The coast with a roundabout whose road runs `radius_m` metres from its middle, and four
    /// streets that lead to it.
    fn with_roundabout(radius_m: f64) -> Result<Self, String> {
        let mut coast = Self::new()?;
        coast.roundabout_m = Some(radius_m);
        Ok(coast)
    }

    /// The middle of the roundabout, in metres east and north of the start.
    const ROUNDABOUT_AT_M: (f64, f64) = (-20.0, 110.0);

    /// The roundabout, cut where its streets meet it, and those.
    fn roundabout(&self, radius_m: f64) -> Vec<Road> {
        let (east, north) = Self::ROUNDABOUT_AT_M;
        let line = |points: &[(f64, f64)]| -> Vec<RoadPoint> {
            points
                .iter()
                .map(|(east_m, north_m)| {
                    let at = self.place(east + east_m, north + north_m);
                    let (longitude, latitude) = (at.longitude_rad, at.latitude_rad);
                    RoadPoint {
                        point: GeoPoint::new(longitude.to_degrees(), latitude.to_degrees()),
                        height_m: coast_height_m(north + north_m) as f32,
                    }
                })
                .collect()
        };
        const PIECES: u32 = 6;
        let mut roads = Vec::new();
        for (quarter, reach_m) in [(0_u32, 200.0), (1, 110.0), (2, 180.0), (3, 105.0)] {
            let on = |piece: u32| {
                let turned = f64::from(quarter) + f64::from(piece) / f64::from(PIECES);
                let (sine, cosine) = (turned * std::f64::consts::FRAC_PI_2).sin_cos();
                (cosine, sine)
            };
            let round: Vec<(f64, f64)> = (0..=PIECES)
                .map(on)
                .map(|(east, north)| (east * radius_m, north * radius_m))
                .collect();
            let middle = self.place(east, north);
            let (longitude, latitude) = (middle.longitude_rad, middle.latitude_rad);
            roads.push(Road {
                points: line(&round),
                width_m: 6.0,
                kind: RoadKind::Minor,
                one_way: true,
                round: Some(ow_built::Round {
                    center: GeoPoint::new(longitude.to_degrees(), latitude.to_degrees()),
                    radius_m: radius_m as f32,
                }),
                ..Road::default()
            });
            let out = on(0);
            roads.push(Road {
                points: line(&[
                    (out.0 * reach_m, out.1 * reach_m),
                    (out.0 * radius_m, out.1 * radius_m),
                ]),
                width_m: 9.0,
                kind: RoadKind::Minor,
                ..Road::default()
            });
        }
        roads
    }

    /// The roads that meet, cut where they do, as the map's are.
    fn crossing_roads(&self) -> Vec<Road> {
        use RoadKind::{Major, Minor, Residential};
        // Metres east and north of the start.
        let (side, lit) = ((-80.0, 60.0), (40.0, 60.0));
        let (middle, back) = ((-80.0, 140.0), (40.0, 140.0));
        self.straight_roads(&[
            (Major, 14.0, (-200.0, 60.0), side),
            (Major, 14.0, side, lit),
            (Major, 14.0, lit, (200.0, 60.0)),
            (Minor, 10.0, (40.0, 5.0), lit),
            (Minor, 10.0, lit, back),
            (Minor, 10.0, back, (40.0, 220.0)),
            (Residential, 7.0, side, middle),
            (Residential, 7.0, middle, (-80.0, 220.0)),
            (Residential, 7.0, (-160.0, 140.0), middle),
            (Residential, 7.0, middle, back),
        ])
    }

    /// The two streets with lanes for turning left, cut where they cross.
    fn wide_streets(&self) -> Vec<Road> {
        use RoadKind::Minor;
        // Metres east and north of the start.
        let lit = (20.0, 110.0);
        self.straight_roads(&[
            (Minor, 10.5, (-190.0, 110.0), lit),
            (Minor, 10.5, lit, (210.0, 110.0)),
            (Minor, 9.0, (20.0, 5.0), lit),
            (Minor, 9.0, lit, (20.0, 215.0)),
        ])
    }

    /// Roads that run straight from one place to another, in metres east and north of the
    /// start, each with its kind and its width in metres.
    fn straight_roads(&self, roads: &[Straight]) -> Vec<Road> {
        roads
            .iter()
            .map(|&(kind, width_m, from, to)| Road {
                points: [from, to]
                    .into_iter()
                    .map(|(east_m, north_m)| {
                        let at = self.place(east_m, north_m);
                        RoadPoint {
                            point: GeoPoint::new(
                                at.longitude_rad.to_degrees(),
                                at.latitude_rad.to_degrees(),
                            ),
                            height_m: coast_height_m(north_m) as f32,
                        }
                    })
                    .collect(),
                width_m,
                kind,
                ..Road::default()
            })
            .collect()
    }

    /// A road running north just west of the car's way, short enough to
    /// have one street light, a distance north of the start.
    fn lit_road(&self, north_m: f64) -> Road {
        let end = |north_m: f64| {
            let at = self.place(LIT_ROAD_EAST_M, north_m);
            RoadPoint {
                point: GeoPoint::new(at.longitude_rad.to_degrees(), at.latitude_rad.to_degrees()),
                height_m: coast_height_m(north_m) as f32,
            }
        };
        Road {
            points: vec![
                end(north_m - LIT_ROAD_HALF_M),
                end(north_m + LIT_ROAD_HALF_M),
            ],
            width_m: STREET_WIDTH_M,
            kind: RoadKind::Residential,
            ..Road::default()
        }
    }

    /// The street that goes over a bridge, and the one-way motorway that
    /// runs east under it.
    fn bridged_roads(&self) -> [Road; 2] {
        let point = |east_m: f64, north_m: f64, up_m: f64| {
            let at = self.place(east_m, north_m);
            RoadPoint {
                point: GeoPoint::new(at.longitude_rad.to_degrees(), at.latitude_rad.to_degrees()),
                height_m: (coast_height_m(north_m) + up_m) as f32,
            }
        };
        let (east_m, middle_m) = BRIDGE_MIDDLE_M;
        let level_m = coast_height_m(middle_m) + BRIDGE_UP_M;
        let deck = |north_m: f64| point(east_m, north_m, level_m - coast_height_m(north_m));
        let street = Road {
            points: vec![
                point(east_m, 5.0, 0.0),
                point(east_m, BRIDGE_BEGINS_M, 0.0),
                deck(middle_m - BRIDGE_LEVEL_HALF_M),
                deck(middle_m + BRIDGE_LEVEL_HALF_M),
                point(east_m, BRIDGE_ENDS_M, 0.0),
                point(east_m, BRIDGE_ENDS_M + 20.0, 0.0),
            ],
            width_m: 10.0,
            kind: RoadKind::Minor,
            bridges: vec![(1, 4)],
            ..Road::default()
        };
        let motorway = Road {
            points: vec![
                point(-MOTORWAY_REACH_M, middle_m, 0.0),
                point(MOTORWAY_REACH_M, middle_m, 0.0),
            ],
            width_m: 14.0,
            kind: RoadKind::Motorway,
            one_way: true,
            ..Road::default()
        };
        [street, motorway]
    }

    /// A main road running north, west of the start, and the bus stops on
    /// the side of it towards the start.
    fn bus_road(&self) -> (Road, [Standing; 2]) {
        let point = |east_m: f64, north_m: f64| {
            let at = self.place(east_m, north_m);
            GeoPoint::new(at.longitude_rad.to_degrees(), at.latitude_rad.to_degrees())
        };
        let end = |north_m: f64| RoadPoint {
            point: point(BUS_ROAD_EAST_M, north_m),
            height_m: coast_height_m(north_m) as f32,
        };
        let road = Road {
            points: vec![end(BUS_ROAD_ENDS_M.0), end(BUS_ROAD_ENDS_M.1)],
            width_m: BUS_ROAD_WIDTH_M,
            kind: RoadKind::Major,
            ..Road::default()
        };
        let beside_m = BUS_ROAD_EAST_M + f64::from(BUS_ROAD_WIDTH_M) * 0.5 + 0.6;
        let stops = BUS_STOPS_NORTH_M.map(|north_m| Standing {
            kind: FittingKind::BusStop,
            point: point(beside_m, north_m),
            base_m: coast_height_m(north_m) as f32,
            heading_rad: None,
        });
        (road, stops)
    }

    /// Two tracks that come from the west to the end of the line, the
    /// crossover before it, and a stop on each.
    fn tram_tracks(&self) -> (Vec<Road>, [Standing; 2]) {
        let point = |(east_m, north_m): (f64, f64)| {
            let at = self.place(east_m, north_m);
            GeoPoint::new(at.longitude_rad.to_degrees(), at.latitude_rad.to_degrees())
        };
        let track = |points: &[(f64, f64)], one_way: bool| Road {
            points: points
                .iter()
                .map(|at| RoadPoint {
                    point: point(*at),
                    height_m: coast_height_m(TRACKS_NORTH_M.0) as f32,
                })
                .collect(),
            width_m: 3.0,
            kind: RoadKind::Rail,
            one_way,
            ..Road::default()
        };
        let (south, north) = TRACKS_NORTH_M;
        let (from, to) = TRACKS_EAST_M;
        let (crosses, across) = CROSSOVER_EAST_M;
        let tracks = vec![
            track(&[(from, south), (crosses, south)], true),
            track(&[(crosses, south), (to, south)], true),
            track(&[(to, north), (across, north)], true),
            track(&[(across, north), (from, north)], true),
            track(&[(crosses, south), (across, north)], false),
        ];
        let stops =
            [(TRAM_STOPS_EAST_M[0], south), (TRAM_STOPS_EAST_M[1], north)].map(|at| Standing {
                kind: FittingKind::TramStop,
                point: point(at),
                base_m: coast_height_m(south) as f32,
                heading_rad: None,
            });
        (tracks, stops)
    }

    /// Where a place is, in metres east and north of the start.
    fn local(&self, at: Geodetic) -> (f64, f64) {
        let local = LocalFrame::at(self.start).to_local(at.to_ecef());
        (local.x, -local.z)
    }

    /// How far east of the start the tile after the one with the start begins,
    /// in metres.
    fn next_tile_east_m(&self) -> f64 {
        let id = TileId::containing(LEVEL, self.start.latitude_rad, self.start.longitude_rad);
        let edge = Geodetic::new(self.start.latitude_rad, id.bounds().east_rad, 0.0);
        LocalFrame::at(self.start).to_local(edge.to_ecef()).x
    }

    /// The part of a double railway line that lies in a tile, with what stands
    /// beside it: it runs from one end of the made-up ground to the other and
    /// has two stations and, after the second, points to the other track. A
    /// road with gates crosses it.
    fn railway_in(&self, id: TileId) -> (Vec<Road>, Vec<Standing>) {
        let (south, north) = TRACKS_NORTH_M;
        let bounds = id.bounds();
        if !bounds.contains(
            self.place(0.0, south).latitude_rad,
            (bounds.west_rad + bounds.east_rad) * 0.5,
        ) {
            return (Vec::new(), Vec::new());
        }
        let height_m = coast_height_m(south) as f32;
        let deg = |rad: f64| rad.to_degrees();
        let point = |longitude_rad: f64, north_m: f64| {
            GeoPoint::new(
                deg(longitude_rad),
                deg(self.place(0.0, north_m).latitude_rad),
            )
        };
        let along = |east_m: f64| self.place(east_m, south).longitude_rad;
        let track = |ends: [(f64, f64); 2]| Road {
            points: ends
                .iter()
                .map(|(longitude_rad, north_m)| RoadPoint {
                    point: point(*longitude_rad, *north_m),
                    height_m,
                })
                .collect(),
            width_m: 3.0,
            kind: RoadKind::Rail,
            trains: Trains::Passengers,
            ..Road::default()
        };
        let from_m = self.next_tile_east_m();
        let inside =
            |longitude_rad: f64| (bounds.west_rad..bounds.east_rad).contains(&longitude_rad);
        let points = RAILWAY_POINTS_EAST_M.map(|east_m| along(from_m + east_m));
        let mut tracks = Vec::new();
        for (north_m, at) in [(south, points[0]), (north, points[1])] {
            // The points are where a track ends and another begins.
            if inside(at) {
                tracks.push(track([(bounds.west_rad, north_m), (at, north_m)]));
                tracks.push(track([(at, north_m), (bounds.east_rad, north_m)]));
            } else {
                tracks.push(track([
                    (bounds.west_rad, north_m),
                    (bounds.east_rad, north_m),
                ]));
            }
        }
        if inside(points[0]) {
            tracks.push(track([(points[0], south), (points[1], north)]));
        }
        let mut standing = Vec::new();
        for east_m in RAILWAY_STOPS_EAST_M {
            let at = along(from_m + east_m);
            if inside(at) {
                standing.extend([south, north].map(|north_m| Standing {
                    kind: FittingKind::TrainStop,
                    point: point(at, north_m),
                    base_m: height_m,
                    heading_rad: None,
                }));
            }
        }
        let aside_m = f64::from(BUS_ROAD_WIDTH_M) * 0.5 + 1.0;
        for (east_m, north_m) in [
            (BUS_ROAD_EAST_M + aside_m, south - GATES_FROM_TRACK_M),
            (BUS_ROAD_EAST_M - aside_m, north + GATES_FROM_TRACK_M),
        ] {
            if inside(along(east_m)) {
                standing.push(Standing {
                    kind: FittingKind::CrossingGate,
                    point: point(along(east_m), north_m),
                    base_m: height_m,
                    heading_rad: None,
                });
            }
        }
        (tracks, standing)
    }

    /// The helipad so many along the row, 20 m from the last.
    fn helipad(&self, number: u32) -> Standing {
        let at = self.place(60.0 + 20.0 * f64::from(number), HELIPADS_NORTH_M);
        Standing {
            kind: FittingKind::Helipad,
            point: GeoPoint::new(at.longitude_rad.to_degrees(), at.latitude_rad.to_degrees()),
            base_m: coast_height_m(HELIPADS_NORTH_M) as f32,
            heading_rad: None,
        }
    }

    /// An apron with room for ten aeroplanes.
    fn apron(&self) -> PavedArea {
        self.paved(PavedKind::Apron, APRON_M)
    }

    fn ground(&self, (kind, at, size): GroundLaid) -> PavedArea {
        let ends = |middle: f64, long: f64| (middle - long * 0.5, middle + long * 0.5);
        if kind == PavedKind::Track {
            return self.oval(at, size);
        }
        if kind == PavedKind::Dock {
            return self.dock(ends(at.0, size.0), ends(at.1, size.1));
        }
        self.paved(kind, (ends(at.0, size.0), ends(at.1, size.1)))
    }

    /// A running track right round a field, from its east side the way people run.
    fn oval(&self, (east_m, north_m): (f64, f64), (long_m, wide_m): (f64, f64)) -> PavedArea {
        let ring = |inward_m: f64| {
            (0..=24).map(move |step| {
                let turn = f64::from(step) / 24.0 * std::f64::consts::TAU;
                (
                    east_m + (long_m * 0.5 - inward_m) * turn.cos(),
                    north_m + (wide_m * 0.5 - inward_m) * turn.sin(),
                )
            })
        };
        let corners = ring(0.0).chain(ring(OVAL_WIDE_M).rev());
        PavedArea {
            kind: PavedKind::Track,
            outline: corners
                .map(|(east_m, north_m)| {
                    let at = self.place(east_m, north_m);
                    let (east, north) = (at.longitude_rad, at.latitude_rad);
                    RoadPoint {
                        point: GeoPoint::new(east.to_degrees(), north.to_degrees()),
                        height_m: coast_height_m(north_m) as f32,
                    }
                })
                .collect(),
        }
    }

    /// A dock out to sea from its north end on the shore, where its gangway begins.
    fn dock(&self, (west, east): (f64, f64), (south, north): (f64, f64)) -> PavedArea {
        let ashore_m = coast_height_m(north) as f32 + 0.05;
        let side = [
            (north, ashore_m),
            (north - GANGWAY_M, DOCK_DECK_M),
            (south, DOCK_DECK_M),
        ];
        let corner = |east_m: f64, (north_m, height_m): (f64, f32)| {
            let at = self.place(east_m, north_m);
            RoadPoint {
                point: GeoPoint::new(at.longitude_rad.to_degrees(), at.latitude_rad.to_degrees()),
                height_m,
            }
        };
        let back = side.iter().rev().map(|at| corner(west, *at));
        PavedArea {
            kind: PavedKind::Dock,
            outline: side
                .iter()
                .map(|at| corner(east, *at))
                .chain(back)
                .collect(),
        }
    }

    /// Paved ground between two places east and two places north of the start, in metres.
    fn paved(
        &self,
        kind: PavedKind,
        ((west, east), (south, north)): ((f64, f64), (f64, f64)),
    ) -> PavedArea {
        let corners = [(west, south), (east, south), (east, north), (west, north)];
        let outline = corners.map(|(east_m, north_m)| {
            let at = self.place(east_m, north_m);
            RoadPoint {
                point: GeoPoint::new(at.longitude_rad.to_degrees(), at.latitude_rad.to_degrees()),
                height_m: coast_height_m(north_m) as f32,
            }
        });
        PavedArea {
            kind,
            outline: outline.to_vec(),
        }
    }

    /// A wall, a fence, a hedge or a guard rail across the car's way.
    fn barrier(&self, kind: BarrierKind, north_m: f64) -> Barrier {
        let end = |east_m: f64| {
            let at = self.place(SAPLINGS_EAST_M + east_m, north_m);
            RoadPoint {
                point: GeoPoint::new(at.longitude_rad.to_degrees(), at.latitude_rad.to_degrees()),
                height_m: coast_height_m(north_m) as f32,
            }
        };
        Barrier {
            kind,
            points: vec![end(-FENCE_HALF_M), end(FENCE_HALF_M)],
            height_m: kind.usual_height_m() as f32,
        }
    }

    /// A main road running north beside the car's way.
    fn furnished_road(&self) -> Road {
        let end = |north_m: f64| {
            let at = self.place(FURNISHED_ROAD_M.0, north_m);
            RoadPoint {
                point: GeoPoint::new(at.longitude_rad.to_degrees(), at.latitude_rad.to_degrees()),
                height_m: coast_height_m(north_m) as f32,
            }
        };
        Road {
            points: vec![end(FURNISHED_ROAD_M.1), end(FURNISHED_ROAD_M.2)],
            width_m: 12.0,
            kind: RoadKind::Major,
            ..Road::default()
        }
    }

    /// The made-up street: straight, east to west, north of the start.
    fn street(&self) -> Road {
        self.street_like((0.0, STREET_NORTH_M), STREET_WIDTH_M, RoadKind::Residential)
    }

    /// The same with a crown, moved along until it has a hole in the lane that goes west.
    fn rough_street(&self, id: TileId) -> Road {
        const TRIES: u32 = 200;
        let mut road = self.street();
        for shift in 0..TRIES {
            let at = (f64::from(shift) * 0.25, STREET_NORTH_M);
            road = self.street_like(at, STREET_WIDTH_M, self.rough_kind);
            road.crowns = vec![0.02; road.points.len()];
            let mut tile = BuiltTile::empty(id);
            tile.roads.push(road);
            // As it is once it has been sent, for that is what holes are made from.
            let sent = BuiltTile::decode(&tile.encode()).unwrap_or_else(|_| BuiltTile::empty(id));
            let has_one = ow_built::potholes(&sent).iter().any(is_in_the_way_west);
            road = tile.roads.pop().unwrap_or_default();
            if has_one {
                break;
            }
        }
        road
    }

    /// A paved way north from where the first car stands.
    fn driveway(&self) -> Road {
        let point = |north_m: f64| {
            let at = self.place(DRIVEWAY_EAST_M, north_m);
            RoadPoint {
                point: GeoPoint::new(at.longitude_rad.to_degrees(), at.latitude_rad.to_degrees()),
                height_m: coast_height_m(north_m) as f32,
            }
        };
        Road {
            points: DRIVEWAY_NORTH_M.map(point).to_vec(),
            width_m: DRIVEWAY_WIDTH_M,
            kind: RoadKind::Service,
            ..Road::default()
        }
    }

    /// A road from east to west whose middle is so far east and north of the
    /// start.
    fn street_like(&self, (middle_m, north_m): (f64, f64), width_m: f32, kind: RoadKind) -> Road {
        let points = [-STREET_REACH_M, 0.0, STREET_REACH_M]
            .into_iter()
            .map(|east_m| {
                let at = self.place(middle_m + east_m, north_m);
                RoadPoint {
                    point: GeoPoint::new(
                        at.longitude_rad.to_degrees(),
                        at.latitude_rad.to_degrees(),
                    ),
                    height_m: coast_height_m(north_m) as f32,
                }
            })
            .collect();
        Road {
            points,
            width_m,
            kind,
            ..Road::default()
        }
    }

    /// Four walls and a flat roof on the high ground, the size of the
    /// house, with its middle a distance east and north of the start.
    fn block(&self, middle_east_m: f64, middle_north_m: f64) -> Building {
        let corner = |east_m: f64, north_m: f64| {
            let at = self.place(middle_east_m + east_m, middle_north_m + north_m);
            GeoPoint::new(at.longitude_rad.to_degrees(), at.latitude_rad.to_degrees())
        };
        Building {
            footprint: vec![
                corner(-HOUSE_HALF_WIDTH_M, -HOUSE_HALF_DEPTH_M),
                corner(HOUSE_HALF_WIDTH_M, -HOUSE_HALF_DEPTH_M),
                corner(HOUSE_HALF_WIDTH_M, HOUSE_HALF_DEPTH_M),
                corner(-HOUSE_HALF_WIDTH_M, HOUSE_HALF_DEPTH_M),
            ],
            base_m: coast_height_m(middle_north_m - HOUSE_HALF_DEPTH_M) as f32,
            height_m: HOUSE_HEIGHT_M,
            roof: Roof::Flat,
            roof_height_m: 0.0,
            wall_color: [200, 190, 170],
            roof_color: [120, 70, 60],
            purpose: ow_built::Purpose::Other,
            style: ow_built::Style::Plain,
            ground_m: Vec::new(),
            courts: Vec::new(),
            stilts: None,
        }
    }

    /// The made-up coast with its deck, whose middle is a distance north of the start.
    #[cfg(test)]
    pub(super) fn with_a_deck(middle_north_m: f64) -> Result<Self, String> {
        let mut coast = Self::new()?;
        coast.deck_north_m = Some(middle_north_m);
        Ok(coast)
    }

    /// The made-up deck: wide and flat, with its middle a distance north
    /// of the start.
    fn wide_deck(&self, middle_north_m: f64) -> Building {
        let corner = |east_m: f64, north_m: f64| {
            let at = self.place(east_m, middle_north_m + north_m);
            GeoPoint::new(at.longitude_rad.to_degrees(), at.latitude_rad.to_degrees())
        };
        let whole_m = self.deck_top_m - coast_height_m(middle_north_m - DECK_HALF_M);
        let thick_m = self.deck_thick_m.unwrap_or(whole_m);
        Building {
            footprint: vec![
                corner(-DECK_HALF_M, -DECK_HALF_M),
                corner(DECK_HALF_M, -DECK_HALF_M),
                corner(DECK_HALF_M, DECK_HALF_M),
                corner(-DECK_HALF_M, DECK_HALF_M),
            ],
            base_m: (self.deck_top_m - thick_m) as f32,
            height_m: thick_m as f32,
            roof: Roof::Deck,
            ..self.block(0.0, 0.0)
        }
    }

    /// Builds a garage as the map's are: the paved ground below, and a slab for each floor.
    fn build_garage(&self, tile: &mut BuiltTile, (east_m, north_m): (f64, f64)) {
        let (half_wide_m, half_deep_m) = GARAGE_HALF_M;
        let outline = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)].map(|(east, north)| {
            let to_north_m = north_m + north * half_deep_m;
            let at = self.place(east_m + east * half_wide_m, to_north_m);
            RoadPoint {
                point: GeoPoint::new(at.longitude_rad.to_degrees(), at.latitude_rad.to_degrees()),
                height_m: coast_height_m(to_north_m) as f32,
            }
        });
        let ground_m = coast_height_m(north_m + half_deep_m) as f32;
        let (floor_m, thick_m) = GARAGE_FLOOR_M;
        for floor in 1..=GARAGE_FLOORS {
            tile.buildings.push(Building {
                footprint: outline.iter().map(|corner| corner.point).collect(),
                base_m: ground_m + floor as f32 * floor_m - thick_m,
                height_m: thick_m,
                roof: Roof::Deck,
                roof_height_m: floor_m - thick_m,
                ..self.block(east_m, north_m)
            });
        }
        tile.areas.push(ow_built::PavedArea {
            kind: ow_built::PavedKind::Garage,
            outline: outline.to_vec(),
        });
    }

    /// The made-up stair to a platform, one step to a piece, and the platform.
    fn station_stair(&self, foot_north_m: f64) -> Vec<Building> {
        let (deep_m, rise_m) = ow_built::ESCALATOR_STEP_M;
        let foot_m = coast_height_m(foot_north_m);
        let slab = |(from_m, to_m): (f64, f64), top_m: f64| {
            let corner = |east_m: f64, north_m: f64| {
                let at = self.place(east_m, foot_north_m + north_m);
                GeoPoint::new(at.longitude_rad.to_degrees(), at.latitude_rad.to_degrees())
            };
            Building {
                footprint: vec![
                    corner(-STAIR_HALF_M, from_m),
                    corner(STAIR_HALF_M, from_m),
                    corner(STAIR_HALF_M, to_m),
                    corner(-STAIR_HALF_M, to_m),
                ],
                base_m: (foot_m - rise_m) as f32,
                height_m: (top_m + rise_m) as f32,
                roof: Roof::Deck,
                ..self.block(0.0, 0.0)
            }
        };
        let end = |step: u32| f64::from(step) * deep_m;
        let mut made: Vec<Building> = (0..STAIR_STEPS)
            .map(|step| slab((end(step), end(step + 1)), f64::from(step + 1) * rise_m))
            .collect();
        let top_m = end(STAIR_STEPS);
        made.push(slab(
            (top_m, top_m + PLATFORM_LONG_M),
            f64::from(STAIR_STEPS + 1) * rise_m,
        ));
        made
    }

    /// The made-up tower: square, with a flat roof high up.
    fn tower(&self, north_m: f64) -> Building {
        let corner = |east_m: f64, north_side_m: f64| {
            let at = self.place(east_m, north_m + north_side_m);
            GeoPoint::new(at.longitude_rad.to_degrees(), at.latitude_rad.to_degrees())
        };
        Building {
            footprint: vec![
                corner(-TOWER_HALF_M, -TOWER_HALF_M),
                corner(TOWER_HALF_M, -TOWER_HALF_M),
                corner(TOWER_HALF_M, TOWER_HALF_M),
                corner(-TOWER_HALF_M, TOWER_HALF_M),
            ],
            base_m: coast_height_m(north_m - TOWER_HALF_M) as f32,
            height_m: self.tower_high_m,
            ..self.block(0.0, 0.0)
        }
    }

    /// The made-up cabin: low, with a pitched roof, across the way north.
    fn cabin(&self, north_m: f64) -> Building {
        let mut cabin = self.block(SAPLINGS_EAST_M, north_m);
        cabin.height_m = CABIN_HEIGHT_M;
        cabin.roof = Roof::Gabled;
        cabin.roof_height_m = 1.5;
        cabin
    }

    /// The large building, which stands in place of the cabin.
    fn large(&self, north_m: f64) -> Building {
        let (half_wide_m, half_deep_m) = LARGE_HALF_M;
        let corner = |east_m: f64, off_m: f64| {
            let at = self.place(SAPLINGS_EAST_M + east_m, north_m + off_m);
            GeoPoint::new(at.longitude_rad.to_degrees(), at.latitude_rad.to_degrees())
        };
        Building {
            footprint: vec![
                corner(-half_wide_m, -half_deep_m),
                corner(half_wide_m, -half_deep_m),
                corner(half_wide_m, half_deep_m),
                corner(-half_wide_m, half_deep_m),
            ],
            base_m: coast_height_m(north_m - half_deep_m) as f32,
            height_m: LARGE_HIGH_M,
            ..self.block(SAPLINGS_EAST_M, north_m)
        }
    }

    /// A row of young trees from west to east, close enough together
    /// that a car going north must strike one.
    fn saplings(&self, north_m: f64, height_m: f32, gap_m: f64) -> Vec<Tree> {
        (0..SAPLINGS)
            .map(|index| {
                let east_m =
                    (f64::from(index) - f64::from(SAPLINGS - 1) * 0.5) * gap_m + SAPLINGS_EAST_M;
                let at = self.place(east_m, north_m);
                Tree {
                    point: GeoPoint::new(
                        at.longitude_rad.to_degrees(),
                        at.latitude_rad.to_degrees(),
                    ),
                    base_m: coast_height_m(north_m) as f32,
                    height_m,
                    crown_radius_m: 1.2,
                    species: TreeSpecies::Broadleaf,
                }
            })
            .collect()
    }

    /// A tree of the grove's kind a distance east and north of the start.
    fn grove_tree(&self, east_m: f64, north_m: f64) -> Tree {
        let at = self.place(east_m, north_m);
        Tree {
            point: GeoPoint::new(at.longitude_rad.to_degrees(), at.latitude_rad.to_degrees()),
            base_m: coast_height_m(north_m) as f32,
            height_m: GROVE_TREE_HEIGHT_M,
            crown_radius_m: GROVE_CROWN_M,
            species: TreeSpecies::Broadleaf,
        }
    }

    /// The grove: a square of trees with their crowns nearly touching,
    /// then the tree that stands apart, then the tree beside the start.
    fn grove(&self, north_m: f64) -> Vec<Tree> {
        let half = f64::from(GROVE_SIDE - 1) * 0.5;
        let mut trees: Vec<Tree> = (0..GROVE_SIDE * GROVE_SIDE)
            .map(|index| {
                let (row, column) = (index / GROVE_SIDE, index % GROVE_SIDE);
                self.grove_tree(
                    (f64::from(column) - half) * GROVE_GAP_M,
                    north_m + (f64::from(row) - half) * GROVE_GAP_M,
                )
            })
            .collect();
        trees.push(self.grove_tree(GROVE_APART_EAST_M, north_m));
        trees.push(self.grove_tree(GROVE_BESIDE_START_M.0, GROVE_BESIDE_START_M.1));
        trees
    }

    /// What is built on a tile.
    /// Has the houses of a tile stand a little aside of where they do, each where flowers grow
    /// before it in June: which house has some hangs on its place.
    fn plant_gardens(&self, things: &mut BuiltTile) {
        const JUNE: f64 = 161.0;
        /// How far each step aside is, in degrees, and how many there are at most.
        const STEP_DEG: f64 = 1e-6;
        const STEPS: u32 = 60;
        let here = self.start.to_ecef();
        for index in 0..things.buildings.len() {
            for _ in 0..STEPS {
                // As it is read again: its places are rounded on the way.
                let Ok(read) = BuiltTile::decode(&things.encode()) else {
                    return;
                };
                let grows = ow_built::blossoms(&read, JUNE, here, 1_000.0);
                if grows.iter().any(|it| it.building as usize == index) {
                    break;
                }
                for corner in &mut things.buildings[index].footprint {
                    corner.longitude_deg += STEP_DEG;
                }
            }
        }
    }

    fn built_on(&self, id: TileId) -> BuiltTile {
        let house_at = self.place(HOUSE_EAST_M, HOUSE_NORTH_M);
        let house_tile = TileId::containing(LEVEL, house_at.latitude_rad, house_at.longitude_rad);
        let mut things = BuiltTile::empty(id);
        if id == house_tile {
            things.buildings.push(self.house());
            for index in (0..MANY_HOUSES).filter(|_| self.has_many_houses) {
                let east_m = f64::from(index / 2) * HOUSES_APART_M - HOUSES_APART_M * 3.0;
                let north_m = HOUSE_NORTH_M + f64::from(1 + index % 2) * HOUSES_APART_M;
                things.buildings.push(self.block(east_m, north_m));
            }
        }
        if let Some((building, road)) = &self.site
            && building.footprint.first().is_some_and(|at| {
                let (latitude_rad, longitude_rad) =
                    (at.latitude_deg.to_radians(), at.longitude_deg.to_radians());
                id == TileId::containing(LEVEL, latitude_rad, longitude_rad)
            })
        {
            things.buildings.push(building.clone());
            things.roads.push(road.clone());
        }
        if let Some(north_m) = self.pier_north_m {
            let at = self.place(0.0, north_m);
            if id == TileId::containing(LEVEL, at.latitude_rad, at.longitude_rad) {
                let deck = self.wide_deck(north_m);
                let under_m = PIER_DECK_M - PIER_THICK_M;
                things.buildings.push(Building {
                    base_m: under_m,
                    height_m: PIER_THICK_M,
                    roof_height_m: under_m - deck.base_m,
                    ..deck
                });
            }
        }
        if let Some((east_m, north_m)) = self.orange_tree_m {
            let at = self.place(east_m, north_m);
            if id == TileId::containing(LEVEL, at.latitude_rad, at.longitude_rad) {
                things.trees.push(Tree {
                    height_m: ORANGE_TREE_M,
                    species: TreeSpecies::Citrus,
                    ..self.grove_tree(east_m, north_m)
                });
            }
        }
        if let Some((east_m, north_m)) = self.spreading_tree_m {
            let at = self.place(east_m, north_m);
            if id == TileId::containing(LEVEL, at.latitude_rad, at.longitude_rad) {
                things.trees.push(Tree {
                    height_m: SPREADING_TREE_M,
                    ..self.grove_tree(east_m, north_m)
                });
            }
        }
        if let Some((east_m, north_m)) = self.palm_m {
            let at = self.place(east_m, north_m);
            if id == TileId::containing(LEVEL, at.latitude_rad, at.longitude_rad) {
                things.trees.push(Tree {
                    height_m: PALM_M,
                    species: TreeSpecies::Palm,
                    ..self.grove_tree(east_m, north_m)
                });
            }
        }
        if let Some((east_m, north_m)) = self.garage_at_m {
            let at = self.place(east_m, north_m);
            if id == TileId::containing(LEVEL, at.latitude_rad, at.longitude_rad) {
                self.build_garage(&mut things, (east_m, north_m));
            }
        }
        if let Some(north_m) = self.deck_north_m {
            let at = self.place(0.0, north_m);
            if id == TileId::containing(LEVEL, at.latitude_rad, at.longitude_rad) {
                things.buildings.push(self.wide_deck(north_m));
            }
        }
        if let Some(north_m) = self.stair_north_m {
            let at = self.place(0.0, north_m);
            if id == TileId::containing(LEVEL, at.latitude_rad, at.longitude_rad) {
                things.buildings.extend(self.station_stair(north_m));
            }
        }
        if let Some(north_m) = self.hangar_north_m {
            let at = self.place(HANGAR_EAST_M, north_m);
            if id == TileId::containing(LEVEL, at.latitude_rad, at.longitude_rad) {
                things.buildings.push(self.block(HANGAR_EAST_M, north_m));
            }
        }
        if let Some(north_m) = self.mole_north_m {
            let at = self.place(0.0, north_m);
            if id == TileId::containing(LEVEL, at.latitude_rad, at.longitude_rad) {
                things.buildings.push(Building {
                    height_m: MOLE_HEIGHT_M,
                    ..self.block(0.0, north_m)
                });
            }
        }
        if let Some((north_m, hall)) = self.hall_north_m {
            let at = self.place(0.0, north_m);
            if id == TileId::containing(LEVEL, at.latitude_rad, at.longitude_rad) {
                let block = Building {
                    height_m: HALL_HIGH_M,
                    ..self.tower(north_m)
                };
                things.places.push(Place {
                    building: things.buildings.len() as u32,
                    edge: 0,
                    along: 0.5,
                    floor_m: block.base_m + HALL_FLOOR_M,
                    kind: hall.kind(HALL_SIZE),
                    seed: 41,
                    letting: Default::default(),
                });
                things.buildings.push(block);
            }
        }
        if let Some(north_m) = self.tower_north_m {
            let at = self.place(0.0, north_m);
            if id == TileId::containing(LEVEL, at.latitude_rad, at.longitude_rad) {
                let mut tower = self.tower(north_m);
                if self.tower_is_flats {
                    tower.purpose = ow_built::Purpose::Flats;
                }
                things.buildings.push(tower);
                let street = (0.0, north_m - TOWER_HALF_M - STREET_BEFORE_TOWER_M);
                // Where roads meet it stands by one of those.
                if !self.crossroads {
                    things
                        .roads
                        .push(self.street_like(street, 6.0, RoadKind::Residential));
                }
            }
        }
        if let Some(north_m) = self.cabin_north_m {
            let at = self.place(SAPLINGS_EAST_M, north_m);
            if id == TileId::containing(LEVEL, at.latitude_rad, at.longitude_rad) {
                things.buildings.push(self.cabin(north_m));
            }
        }
        if let Some(north_m) = self.large_north_m {
            let at = self.place(SAPLINGS_EAST_M, north_m);
            if id == TileId::containing(LEVEL, at.latitude_rad, at.longitude_rad) {
                things.buildings.push(self.large(north_m));
            }
        }
        if let Some((north_m, height_m, gap_m)) = self.saplings {
            things
                .trees
                .extend(
                    self.saplings(north_m, height_m, gap_m)
                        .into_iter()
                        .filter(|tree| {
                            id.bounds().contains(
                                tree.point.latitude_deg.to_radians(),
                                tree.point.longitude_deg.to_radians(),
                            )
                        }),
                );
        }
        if let Some(north_m) = self.grove_north_m {
            things
                .trees
                .extend(self.grove(north_m).into_iter().filter(|tree| {
                    id.bounds().contains(
                        tree.point.latitude_deg.to_radians(),
                        tree.point.longitude_deg.to_radians(),
                    )
                }));
        }
        if self.furnished_road {
            let at = self.place(FURNISHED_ROAD_M.0, FURNISHED_ROAD_M.1);
            if id == TileId::containing(LEVEL, at.latitude_rad, at.longitude_rad) {
                things.roads.push(self.furnished_road());
            }
        }
        if let Some(north_m) = self.pole_north_m {
            let at = self.place(SAPLINGS_EAST_M, north_m);
            if id == TileId::containing(LEVEL, at.latitude_rad, at.longitude_rad) {
                things.poles.push(Pole {
                    kind: PoleKind::Timber,
                    point: GeoPoint::new(
                        at.longitude_rad.to_degrees(),
                        at.latitude_rad.to_degrees(),
                    ),
                    base_m: coast_height_m(north_m) as f32,
                    height_m: PoleKind::Timber.usual_height_m() as f32,
                });
            }
        }
        for (kind, (east_m, north_m)) in self.supplied_at_m.iter().copied() {
            let at = self.place(east_m, north_m);
            if id == TileId::containing(LEVEL, at.latitude_rad, at.longitude_rad) {
                things.standing.push(Standing {
                    kind: FittingKind::Outdoor(kind),
                    point: GeoPoint::new(
                        at.longitude_rad.to_degrees(),
                        at.latitude_rad.to_degrees(),
                    ),
                    base_m: coast_height_m(north_m) as f32,
                    heading_rad: Some(0.0),
                });
            }
        }
        if let Some(north_m) = self.fence_north_m {
            let at = self.place(SAPLINGS_EAST_M, north_m);
            if id == TileId::containing(LEVEL, at.latitude_rad, at.longitude_rad) {
                things.barriers.extend([
                    self.barrier(self.barrier_kinds.0, north_m),
                    self.barrier(self.barrier_kinds.1, north_m + HEDGE_BEYOND_M),
                ]);
            }
        }
        if let Some(north_m) = self.lit_road_north_m {
            let at = self.place(LIT_ROAD_EAST_M, north_m);
            if id == TileId::containing(LEVEL, at.latitude_rad, at.longitude_rad) {
                things.roads.push(self.lit_road(north_m));
            }
        }
        if self.crossroads
            && id == TileId::containing(LEVEL, self.start.latitude_rad, self.start.longitude_rad)
        {
            things.roads.extend(self.crossing_roads());
        }
        if self.left_lanes
            && id == TileId::containing(LEVEL, self.start.latitude_rad, self.start.longitude_rad)
        {
            things.roads.extend(self.wide_streets());
        }
        if let Some(radius_m) = self.roundabout_m
            && id == TileId::containing(LEVEL, self.start.latitude_rad, self.start.longitude_rad)
        {
            things.roads.extend(self.roundabout(radius_m));
        }
        if let Some((east_m, north_m)) = self.wash_at_m {
            let at = self.place(east_m, north_m);
            if id == TileId::containing(LEVEL, at.latitude_rad, at.longitude_rad) {
                things.standing.push(Standing {
                    kind: FittingKind::Outdoor(ow_built::OutdoorKind::CarWashArch),
                    point: GeoPoint::new(at.longitude_deg(), at.latitude_deg()),
                    base_m: coast_height_m(north_m) as f32,
                    heading_rad: Some(0.0),
                });
            }
        }
        for (kind, at_m) in [
            (FittingKind::Bench, self.bench_at_m),
            (FittingKind::Fountain, self.drinks_at_m.map(|at| at.0)),
            (FittingKind::VendingMachine, self.drinks_at_m.map(|at| at.1)),
            (FittingKind::Hydrant, self.hydrant_at_m),
            (FittingKind::Meter, self.meter_at_m),
            (FittingKind::BicycleStand, self.bicycle_stand_at_m),
        ]
        .into_iter()
        .chain((self.pumps_at_m.iter()).map(|at| (FittingKind::Pump, Some(*at))))
        .chain((self.outdoors.iter()).map(|(kind, at)| (FittingKind::Outdoor(*kind), Some(*at))))
        {
            let Some((east_m, north_m)) = at_m else {
                continue;
            };
            let at = self.place(east_m, north_m);
            if id == TileId::containing(LEVEL, at.latitude_rad, at.longitude_rad) {
                things.standing.push(Standing {
                    kind,
                    point: GeoPoint::new(
                        at.longitude_rad.to_degrees(),
                        at.latitude_rad.to_degrees(),
                    ),
                    base_m: coast_height_m(north_m) as f32,
                    heading_rad: None,
                });
            }
        }
        if self.bus_road
            && id == TileId::containing(LEVEL, self.start.latitude_rad, self.start.longitude_rad)
        {
            let (road, stops) = self.bus_road();
            things.roads.push(road);
            things.standing.extend(stops);
        }
        if id == TileId::containing(LEVEL, self.start.latitude_rad, self.start.longitude_rad) {
            things
                .standing
                .extend((1..=self.helipads).map(|number| self.helipad(number)));
            things
                .areas
                .extend((self.helipads > 0).then(|| self.apron()));
            things
                .areas
                .extend(self.grounds.iter().map(|laid| self.ground(*laid)));
        }
        if self.tram_tracks
            && id == TileId::containing(LEVEL, self.start.latitude_rad, self.start.longitude_rad)
        {
            let (tracks, stops) = self.tram_tracks();
            things.roads.extend(tracks);
            things.standing.extend(stops);
        }
        if self.railway {
            let (tracks, standing) = self.railway_in(id);
            things.roads.extend(tracks);
            things.standing.extend(standing);
        }
        if self.bridge
            && id == TileId::containing(LEVEL, self.start.latitude_rad, self.start.longitude_rad)
        {
            things.roads.extend(self.bridged_roads());
        }
        if self.homes
            && id == TileId::containing(LEVEL, self.start.latitude_rad, self.start.longitude_rad)
        {
            things.roads.push(self.street());
            let homes = collection::HOMES_EAST_M
                .map(|east_m| self.block(east_m, collection::HOMES_NORTH_M))
                .map(|home| Building {
                    purpose: if self.school {
                        ow_built::Purpose::School
                    } else {
                        home.purpose
                    },
                    ..home
                });
            things.buildings.extend(homes);
        }
        if let Some(north_m) = self.offices_north_m
            && id == TileId::containing(LEVEL, self.start.latitude_rad, self.start.longitude_rad)
        {
            things.buildings.push(Building {
                height_m: TOWER_HIGH_M,
                purpose: ow_built::Purpose::Office,
                ..self.block(0.0, north_m)
            });
        }
        if self.town {
            let shop_at = self.place(SHOP_EAST_M, SHOP_NORTH_M);
            if id == TileId::containing(LEVEL, shop_at.latitude_rad, shop_at.longitude_rad) {
                let (block, place) = self.shop(things.buildings.len() as u32);
                things.buildings.push(block);
                things.places.push(place);
            }
            if id == TileId::containing(LEVEL, self.start.latitude_rad, self.start.longitude_rad) {
                things.roads.push(if self.is_rough {
                    self.rough_street(id)
                } else {
                    self.street()
                });
                if self.driveway {
                    things.roads.push(self.driveway());
                }
            }
        }
        if let Some(north_m) = self.footpath_north_m
            && id == TileId::containing(LEVEL, self.start.latitude_rad, self.start.longitude_rad)
        {
            let mut middles = vec![(0.0, north_m)];
            if self.tram_tracks {
                // And one by the stop on the other track.
                middles.push((TRAM_STOPS_EAST_M[1], TRACKS_NORTH_M.1 + FAR_PATH_M));
            }
            things.roads.extend(
                middles
                    .into_iter()
                    .map(|at| self.street_like(at, self.footpath_width_m, RoadKind::Path)),
            );
        }
        if self.has_gardens {
            self.plant_gardens(&mut things);
        }
        things
    }

    pub(super) fn geodata(&self) -> NullGeodata {
        let mut index = TilesetIndex::new("terrain", "base", SAMPLES, "made up for a check");
        let mut built = TilesetIndex::new("built", "base", SAMPLES, "made up for a check");
        let mut geodata = NullGeodata::new();
        for tile in &self.tiles {
            let id = tile.id();
            index.add_range(LEVEL, id.x, id.y, id.x, id.y);
            built.add_range(LEVEL, id.x, id.y, id.x, id.y);
            geodata.insert_tile(
                TileAddress {
                    layer: "built".to_owned(),
                    state: "base".to_owned(),
                    level: LEVEL,
                    x: id.x,
                    y: id.y,
                },
                self.built_on(id).encode(),
            );
            geodata.insert_tile(
                TileAddress {
                    layer: "terrain".to_owned(),
                    state: "base".to_owned(),
                    level: LEVEL,
                    x: id.x,
                    y: id.y,
                },
                tile.encode(),
            );
        }
        geodata.insert_index("terrain", "base", index.to_text().into_bytes());
        geodata.insert_index("built", "base", built.to_text().into_bytes());
        geodata
    }

    /// The height of the ground at a place, as the tiles give it.
    fn height_m(&self, at: Geodetic) -> Option<f64> {
        let tile = self.tiles.iter().find(|tile| {
            tile.id()
                .bounds()
                .contains(at.latitude_rad, at.longitude_rad)
        })?;
        let bounds = tile.id().bounds();
        let u = (at.longitude_rad - bounds.west_rad) / bounds.width_rad();
        let v = (at.latitude_rad - bounds.south_rad) / bounds.height_rad();
        let basin = tile.basin_at(u, v).map(|footing| footing.floor_m);
        Some(basin.unwrap_or_else(|| tile.height_under_m(u, v, at.height_m)))
    }
}

/// How high the water of a pool stands that lies between two places north of the start, in
/// metres: half way between the ground at either side.
fn pool_level_m(north_m: f64, far_m: f64) -> f64 {
    (coast_height_m(north_m) + coast_height_m(far_m)) * 0.5
}

/// What the script and the client share.
#[derive(Default)]
struct Shared {
    input: PlayerInput,
    /// What the server said about challenges, the newest last.
    challenge_news: Vec<ow_session::ChallengeNews>,
    inspect_news: Vec<ow_session::Inspection>,
    status: Option<PlayerStatus>,
    followed: Option<Geodetic>,
    /// The way the followed entity faces, in radians clockwise from north.
    facing_rad: f64,
    /// The shape the followed entity is drawn as, when it is a figure.
    figure: Option<StandIn>,
    /// Where everyone else drawn as a person is.
    people: Vec<Geodetic>,
    /// Where everyone who sits or swings is, and the middle of every seat of a swing with its
    /// chains, in Earth-centred metres.
    on_swings: Vec<ow_math::DVec3>,
    /// Where everything loose is that is a model of the library.
    things: Vec<Geodetic>,
    swing_seats: Vec<ow_math::DVec3>,
    /// Where every car in traffic is: every car but the player's own.
    traffic: Vec<Geodetic>,
    /// Where the motorcycles and bicycles among them are.
    on_two_wheels: Vec<Geodetic>,
    /// The cars that signal a turn: whether to the right, and how each stands.
    signalling: std::collections::BTreeMap<ow_session::NetId, (bool, ow_math::Transform)>,
    /// The lowest point of every car and bus drawn, right under its middle.
    wheels: Vec<Geodetic>,
    /// How many birds and how many dolphins are drawn.
    animals: (usize, usize),
    /// How many helicopters with a still rotor are drawn.
    helicopters: usize,
    /// How many balloons that lift things are drawn.
    lift_balloons: usize,
    /// How many pieces of bridges are drawn.
    bridge_pieces: usize,
    /// How many aeroplanes on wheels are drawn.
    planes: usize,
    /// How many people are drawn at the bars, the helm or the tiller.
    riders: usize,
    /// Where every dog drawn is.
    dogs: Vec<Geodetic>,
    /// Where everyone who plays the guitar is.
    guitars: Vec<Geodetic>,
    /// Where every stall of a market is.
    stalls: Vec<Geodetic>,
    /// Where every stage of a band is.
    stages: Vec<Geodetic>,
    /// How many people moved to music.
    dancers: usize,
    /// The trunks and heads drawn by themselves, of people lying limp.
    parts: Vec<(StandIn, Geodetic)>,
    /// How many of the people are shopkeepers at their counters.
    keepers: usize,
    /// What the server has said is not as built.
    damage: DamageBook,
    /// Where it has said there is no power or water.
    supply: ow_session::SupplyNews,
    /// Every noise the server has told of, in order.
    noises: Vec<Noise>,
    /// What the server has said of its mods.
    mods: crate::ModsHere,
    /// What the server has said about places.
    place_news: Vec<String>,
    /// The sounds their scripts have had played.
    mod_sounds: Vec<crate::ModSound>,
}

fn lock(shared: &Mutex<Shared>) -> MutexGuard<'_, Shared> {
    // A poisoned lock still holds the last state written, which is all the
    // check reads.
    shared
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

/// The client: sends the scripted controls and notes what comes back.
struct Scripted(Arc<Mutex<Shared>>);

impl ClientModule for Scripted {
    fn name(&self) -> &str {
        "scripted_player"
    }

    fn frame(&mut self, context: &mut ClientContext<'_>) {
        let mut shared = lock(&self.0);
        shared.input.sequence = shared.input.sequence.wrapping_add(1);
        let input = shared.input;
        context.send_input(&input);
        shared.status = context.status.cloned();
        if shared.supply != context.session.supply {
            shared.supply = context.session.supply.clone();
        }
        if shared.damage != *context.damage.0 {
            shared.damage = context.damage.0.clone();
        }
        shared.noises.extend(context.noises);
        let news = context.challenge_news.iter().cloned();
        shared.challenge_news.extend(news);
        let news = context.inspect_news.iter().cloned();
        shared.inspect_news.extend(news);
        shared.mod_sounds.extend(context.mod_sounds);
        shared.place_news.extend(context.place_news.iter().cloned());
        if shared.mods != context.session.mods {
            shared.mods = context.session.mods.clone();
        }
        let followed = context
            .status
            .and_then(|status| status.follow)
            .and_then(|id| {
                context
                    .snapshot
                    .entities
                    .iter()
                    .find(|entity| entity.id == id)
            });
        shared.followed = followed.map(|entity| Geodetic::from_ecef(entity.transform.translation));
        if let (Some(entity), Some(at)) = (followed, shared.followed) {
            let nose = entity
                .transform
                .rotation
                .rotate(-ow_math::Vec3::Z)
                .as_dvec3();
            let local = LocalFrame::at(at).direction_to_local(nose);
            shared.facing_rad = local.x.atan2(-local.z);
        }
        shared.figure = followed.and_then(|entity| match entity.appearance {
            Appearance::Figure { kind, .. } => Some(kind),
            _ => None,
        });
        let me = followed.map(|entity| entity.id);
        shared.on_swings.clear();
        shared.swing_seats.clear();
        for entity in &context.snapshot.entities {
            match entity.appearance {
                Appearance::Figure {
                    kind: StandIn::Sitting | StandIn::SwingingOut | StandIn::SwingingBack,
                    ..
                } => shared.on_swings.push(entity.transform.translation),
                Appearance::Primitive {
                    shape: ow_session::PrimitiveShape::Prop(ow_props::Prop::SwingSeat),
                    ..
                } => shared.swing_seats.push(entity.transform.translation),
                _ => {}
            }
        }
        shared.things = (context.snapshot.entities.iter())
            .filter(|entity| {
                let shape = match entity.appearance {
                    Appearance::Primitive { shape, .. } => shape,
                    _ => return false,
                };
                matches!(shape, ow_session::PrimitiveShape::Prop(_))
            })
            .map(|entity| Geodetic::from_ecef(entity.transform.translation))
            .collect();
        shared.people = context
            .snapshot
            .entities
            .iter()
            .filter(|entity| {
                Some(entity.id) != me
                    && matches!(
                        entity.appearance,
                        // Someone lying limp is where their trunk is.
                        Appearance::Figure {
                            kind: StandIn::Person
                                | StandIn::Striking
                                | StandIn::Guarding
                                | StandIn::Sitting
                                | StandIn::Kneeling
                                | StandIn::Crouching
                                | StandIn::InCover
                                | StandIn::LookingLeft
                                | StandIn::LookingRight
                                | StandIn::LookingOver
                                | StandIn::Hosing
                                | StandIn::Riding
                                | StandIn::Strumming
                                | StandIn::Dancing
                                | StandIn::Filming
                                | StandIn::Directing
                                | StandIn::Drumming
                                | StandIn::BearingFlag
                                | StandIn::Placard
                                | StandIn::Beekeeper
                                | StandIn::Gowned
                                | StandIn::Ghost
                                | StandIn::Witch
                                | StandIn::Swimming
                                | StandIn::Torso,
                            ..
                        }
                    )
            })
            .map(|entity| Geodetic::from_ecef(entity.transform.translation))
            .collect();
        shared.keepers = context
            .snapshot
            .entities
            .iter()
            .filter(|entity| {
                matches!(
                    entity.appearance,
                    Appearance::Figure {
                        kind: StandIn::Person,
                        color,
                        ..
                    } if color == super::server::KEEPER_COLOR
                )
            })
            .count();
        let drawn_as = |wanted: StandIn| {
            context
                .snapshot
                .entities
                .iter()
                .filter(|entity| {
                    matches!(entity.appearance, Appearance::Figure { kind, .. } if kind == wanted)
                })
                .count()
        };
        shared.helicopters = drawn_as(StandIn::Helicopter);
        shared.lift_balloons = drawn_as(StandIn::LiftBalloon);
        shared.bridge_pieces = drawn_as(StandIn::BridgePiece) + drawn_as(StandIn::FootbridgePiece);
        shared.planes = drawn_as(StandIn::Plane);
        shared.riders = drawn_as(StandIn::Riding);
        shared.animals = (drawn_as(StandIn::Bird), drawn_as(StandIn::Dolphin));
        shared.dogs = context
            .snapshot
            .entities
            .iter()
            .filter(|entity| {
                matches!(
                    entity.appearance,
                    Appearance::Figure {
                        kind: StandIn::Dog,
                        ..
                    }
                )
            })
            .map(|entity| Geodetic::from_ecef(entity.transform.translation))
            .collect();
        shared.guitars = context
            .snapshot
            .entities
            .iter()
            .filter(|entity| {
                matches!(
                    entity.appearance,
                    Appearance::Figure {
                        kind: StandIn::Strumming,
                        ..
                    }
                )
            })
            .map(|entity| Geodetic::from_ecef(entity.transform.translation))
            .collect();
        let figures = |wanted: StandIn| {
            context
                .snapshot
                .entities
                .iter()
                .filter(move |entity| {
                    matches!(entity.appearance, Appearance::Figure { kind, .. } if kind == wanted)
                })
                .map(|entity| Geodetic::from_ecef(entity.transform.translation))
        };
        shared.stages = figures(StandIn::Stage).collect();
        shared.dancers = figures(StandIn::Dancing).count();
        shared.stalls = figures(StandIn::Stall).collect();
        shared.parts = context
            .snapshot
            .entities
            .iter()
            .filter_map(|entity| match entity.appearance {
                Appearance::Figure {
                    kind: kind @ (StandIn::Torso | StandIn::Head),
                    ..
                } => Some((kind, Geodetic::from_ecef(entity.transform.translation))),
                _ => None,
            })
            .collect();
        shared.wheels = context
            .snapshot
            .entities
            .iter()
            .filter_map(|entity| match entity.appearance {
                Appearance::Figure {
                    kind: StandIn::Car | StandIn::Bus,
                    ground_drop,
                    ..
                } => {
                    let below =
                        entity.transform.rotation * ow_math::Vec3::new(0.0, -ground_drop, 0.0);
                    let at = entity.transform.translation + below.as_dvec3();
                    Some(Geodetic::from_ecef(at))
                }
                _ => None,
            })
            .collect();
        shared.signalling = context
            .status
            .iter()
            .flat_map(|status| &status.signals)
            .filter_map(|signal| {
                let mut entities = context.snapshot.entities.iter();
                let car = entities.find(|entity| entity.id == signal.id)?;
                Some((signal.id, (signal.to_right, car.transform)))
            })
            .collect();
        shared.traffic = context
            .snapshot
            .entities
            .iter()
            .filter(|entity| {
                Some(entity.id) != me
                    && matches!(
                        entity.appearance,
                        Appearance::Figure {
                            kind: StandIn::Car | StandIn::Bus | StandIn::Bike,
                            color,
                            ..
                        } if !super::server::OWN_COLORS.contains(&color)
                    )
            })
            .map(|entity| Geodetic::from_ecef(entity.transform.translation))
            .collect();
        let entities = context.snapshot.entities.iter();
        shared.on_two_wheels = entities
            .filter(|entity| {
                matches!(
                    entity.appearance,
                    Appearance::Figure {
                        kind: StandIn::Bike,
                        ..
                    }
                )
            })
            .map(|entity| Geodetic::from_ecef(entity.transform.translation))
            .collect();
    }
}

/// Where the cars parked at the kerb and in car parks stand, in Earth-centred metres.
fn parked_cars(simulation: &Simulation) -> Vec<ow_math::DVec3> {
    simulation
        .server()
        .and_then(|server| server.world().resource::<KerbWatch>())
        .map(|kerb| kerb.out.iter().map(|(at, _)| at.to_ecef()).collect())
        .unwrap_or_default()
}

/// Whether a car at `place` is one of those `parked`.
fn is_one_of(parked: &[ow_math::DVec3], place: &Geodetic) -> bool {
    let place = place.to_ecef();
    parked.iter().any(|at| at.distance(place) < 0.5)
}

/// The running session.
struct Session {
    simulation: Simulation,
    shared: Arc<Mutex<Shared>>,
    coast: Coast,
    frame: LocalFrame,
    frames: u32,
    /// How deep holes in the ground may be that opened since it was made, in metres.
    dug_m: f64,
    lowest_clearance_m: f64,
    top_speed_m_s: f64,
    /// Where the player was the frame before: metres east and north.
    before: Option<(f64, f64)>,
}

/// One moment of the session, as the client saw it.
#[derive(Debug, Clone, Copy)]
struct Moment {
    activity: PlayerActivity,
    speed_m_s: f64,
    /// Metres east of the start.
    east_m: f64,
    /// Metres north of the start.
    north_m: f64,
    /// Metres above the ellipsoid.
    height_m: f64,
    /// Metres above the ground.
    clearance_m: f64,
    /// Metres above the ground or the sea, as the server tells it.
    above_m: f64,
    /// Speed upward in metres per second.
    climb_m_s: f64,
    /// Health left, 0 to 1.
    health: f64,
    /// Fuel left, 0 to 1, or negative with no tank.
    fuel: f64,
    /// Breath left, 0 to 1.
    air: f64,
    /// The compass direction of travel since the frame before, in radians,
    /// when it moved enough to tell.
    course_rad: Option<f64>,
    /// The shape the player, or what they ride, is drawn as.
    figure: Option<StandIn>,
}

impl Moment {
    fn distance_m(&self, other: &Moment) -> f64 {
        (self.east_m - other.east_m).hypot(self.north_m - other.north_m)
    }
}

impl Session {
    /// What the server keeps count of in a `T`, or an empty one when it keeps none.
    fn watched<T: Clone + Default + Send + Sync + 'static>(&self) -> T {
        let server = self.simulation.server();
        server
            .and_then(|server| server.world().resource::<T>())
            .cloned()
            .unwrap_or_default()
    }

    /// The save the session keeps.
    fn saved(&self) -> Result<ow_session::SaveGame, String> {
        let server = self.simulation.server();
        server
            .and_then(|server| server.world().resource::<ow_session::SaveGame>())
            .cloned()
            .ok_or_else(|| "the session keeps no save".to_owned())
    }

    /// Begins free play at the coast's start on `physics`, with everything
    /// else a null adapter. `adjust` may change how the session starts.
    fn start(
        physics: Box<dyn PhysicsPort>,
        coast: Coast,
        adjust: impl FnOnce(&mut PlayConfig),
    ) -> Result<Self, String> {
        let mut server_ports = ServerPorts::null();
        server_ports.physics = physics;
        Self::start_on(server_ports, coast, adjust)
    }

    /// Begins free play at the coast's start on a set of server adapters;
    /// the tiles come from the coast whatever the set holds.
    fn start_on(
        mut server_ports: ServerPorts,
        coast: Coast,
        adjust: impl FnOnce(&mut PlayConfig),
    ) -> Result<Self, String> {
        server_ports.geodata = Box::new(coast.geodata());
        let mut simulation = Simulation::single_player(server_ports, ClientPorts::null(), RATE_HZ);
        let mut config = PlayConfig::free_play(coast.start, 0.0);
        // A flat sea, so heights in the water can be checked to the centimetre.
        let _ = config.rules.set("sea.waves", 0.0);
        // The made-up coast is laid out from a sea that stays at 0.
        let _ = config.rules.set("tide.enabled", 0.0);
        adjust(&mut config);
        let shared = Arc::new(Mutex::new(Shared::default()));
        simulation
            .server_mut()
            .ok_or("no server half")?
            .add_module(Box::new(PlayServer::new(config)));
        simulation
            .client_mut()
            .ok_or("no client half")?
            .add_module(Box::new(Scripted(shared.clone())));
        Ok(Self {
            simulation,
            shared,
            frame: LocalFrame::at(coast.start),
            coast,
            frames: 0,
            dug_m: 0.0,
            lowest_clearance_m: f64::INFINITY,
            top_speed_m_s: 0.0,
            before: None,
        })
    }

    fn set(&self, change: impl FnOnce(&mut PlayerInput)) {
        change(&mut lock(&self.shared).input);
    }

    /// What the server last told the player.
    fn status(&self) -> PlayerStatus {
        lock(&self.shared).status.clone().unwrap_or_default()
    }

    /// Where everyone else drawn as a person is, in metres east and north
    /// of the start.
    fn people(&self) -> Vec<(f64, f64)> {
        lock(&self.shared)
            .people
            .iter()
            .map(|place| {
                let local = self.frame.to_local(place.to_ecef());
                (local.x, -local.z)
            })
            .collect()
    }

    /// How many people are out on the streets: everyone drawn as a person
    /// but the player and the shopkeepers at their counters.
    fn people_out(&self) -> usize {
        let shared = lock(&self.shared);
        shared.people.len().saturating_sub(shared.keepers)
    }

    /// Where every dog the client is shown is, in metres east and north
    /// of the start.
    fn dogs(&self) -> Vec<(f64, f64)> {
        lock(&self.shared)
            .dogs
            .iter()
            .map(|place| {
                let local = self.frame.to_local(place.to_ecef());
                (local.x, -local.z)
            })
            .collect()
    }

    /// Where every stall of a market is, in metres east and north
    /// of the start.
    fn stalls(&self) -> Vec<(f64, f64)> {
        self.around(&lock(&self.shared).stalls)
    }

    /// The same for the stages of bands.
    fn stages(&self) -> Vec<(f64, f64)> {
        self.around(&lock(&self.shared).stages)
    }

    /// How many people who move to music the client drew last.
    fn dancers(&self) -> usize {
        lock(&self.shared).dancers
    }

    /// Places as metres east and north of the start.
    fn around(&self, places: &[Geodetic]) -> Vec<(f64, f64)> {
        places
            .iter()
            .map(|place| {
                let local = self.frame.to_local(place.to_ecef());
                (local.x, -local.z)
            })
            .collect()
    }

    /// The way whatever the player is or sits in faces, in radians clockwise
    /// from north.
    fn facing_rad(&self) -> f64 {
        lock(&self.shared).facing_rad
    }

    /// How many people the client drew at the bars, the helm or the tiller.
    fn riders(&self) -> usize {
        lock(&self.shared).riders
    }

    /// How many helicopters with a still rotor the client drew last.
    fn helicopters(&self) -> usize {
        lock(&self.shared).helicopters
    }

    /// How many aeroplanes on wheels the client drew last.
    fn planes(&self) -> usize {
        lock(&self.shared).planes
    }

    /// How many birds and how many dolphins the client is shown.
    fn animals(&self) -> (usize, usize) {
        lock(&self.shared).animals
    }

    /// Where every car in traffic is, in metres east and north of the
    /// start. Cars parked at the kerb are not in traffic.
    fn traffic(&self) -> Vec<(f64, f64)> {
        let parked = parked_cars(&self.simulation);
        lock(&self.shared)
            .traffic
            .iter()
            .filter(|place| !is_one_of(&parked, place))
            .map(|place| {
                let local = self.frame.to_local(place.to_ecef());
                (local.x, -local.z)
            })
            .collect()
    }

    /// Where every motorcycle and bicycle is, in the same way.
    fn on_two_wheels(&self) -> Vec<(f64, f64)> {
        let shared = lock(&self.shared);
        let places = shared.on_two_wheels.iter();
        places
            .map(|place| {
                let local = self.frame.to_local(place.to_ecef());
                (local.x, -local.z)
            })
            .collect()
    }

    /// How far over the ground, in metres, the wheels of the car or the bus furthest
    /// from standing on it are, or nothing when there are none.
    fn furthest_off_the_road_m(&self) -> Option<f64> {
        lock(&self.shared)
            .wheels
            .iter()
            .filter_map(|at| Some(at.height_m - self.coast.height_m(*at)?))
            .max_by(|a, b| a.abs().total_cmp(&b.abs()))
    }

    /// Runs one frame and returns what the client then knows, once it
    /// follows something.
    fn step(&mut self) -> Result<Option<Moment>, String> {
        self.simulation.advance(1.0 / RATE_HZ);
        self.frames += 1;
        let shared = lock(&self.shared);
        let (Some(status), Some(place)) = (&shared.status, shared.followed) else {
            return Ok(None);
        };
        let ground = self
            .coast
            .height_m(place)
            .ok_or_else(|| format!("the player left the made-up coast at {place:?}"))?;
        let local = self.frame.to_local(place.to_ecef());
        let course_rad = self.before.and_then(|(east, north)| {
            let (d_east, d_north) = (local.x - east, -local.z - north);
            (d_east.hypot(d_north) > 0.01).then(|| d_east.atan2(d_north))
        });
        let moment = Moment {
            activity: status.activity,
            speed_m_s: f64::from(status.speed_m_s),
            east_m: local.x,
            north_m: -local.z,
            height_m: place.height_m,
            clearance_m: place.height_m - ground,
            above_m: f64::from(status.above_m),
            climb_m_s: f64::from(status.climb_m_s),
            health: f64::from(status.health),
            fuel: f64::from(status.fuel),
            air: f64::from(status.air),
            course_rad,
            figure: shared.figure,
        };
        drop(shared);
        self.before = Some((moment.east_m, moment.north_m));
        if moment.activity != PlayerActivity::Waiting {
            self.lowest_clearance_m = self.lowest_clearance_m.min(moment.clearance_m);
            let slack = if moment.activity == PlayerActivity::Driving {
                self.top_speed_m_s = self.top_speed_m_s.max(moment.speed_m_s);
                CAR_SLACK_M
            } else {
                FEET_SLACK_M
            };
            // Whoever is in a storm drain is meant to be under the street.
            let is_below = moment.activity.is_under_street();
            if moment.clearance_m < -slack - self.dug_m && !is_below {
                return Err(format!(
                    "fell through the ground on frame {}: {moment:?}",
                    self.frames
                ));
            }
        }
        Ok(Some(moment))
    }

    /// Runs frames until `done` says so, for at most `seconds`.
    fn until(
        &mut self,
        what: &str,
        seconds: f64,
        mut done: impl FnMut(&Moment) -> bool,
    ) -> Result<Moment, String> {
        let mut last = None;
        for _ in 0..(seconds * RATE_HZ) as u32 {
            if let Some(moment) = self.step()? {
                if done(&moment) {
                    return Ok(moment);
                }
                last = Some(moment);
            }
        }
        Err(format!(
            "{what} did not happen within {seconds} s; last seen {last:?}"
        ))
    }

    /// Runs frames for `seconds` and returns the last moment.
    fn run(&mut self, what: &str, seconds: f64) -> Result<Moment, String> {
        let mut frames = (seconds * RATE_HZ) as u32;
        self.until(what, seconds + 1.0, |_| {
            frames = frames.saturating_sub(1);
            frames == 0
        })
    }
}

fn expect(condition: bool, message: impl FnOnce() -> String) -> Result<(), String> {
    if condition { Ok(()) } else { Err(message()) }
}

/// Plays the scripted session on `physics` and reports what happened, or
/// says what went wrong.
///
/// Everything else is a null adapter. An adapter without collisions is
/// carried by the terrain data alone, so the same session passes on the
/// null adapter and on a real one.
pub fn check_play(physics: Box<dyn PhysicsPort>) -> Result<PlayReport, String> {
    use PlayerActivity::{Driving, OnFoot, Swimming};
    let solid_walls = physics.capabilities().shape_casts;
    let mut session = Session::start(physics, Coast::new()?, |_| {})?;

    // Stand.
    session.until("standing on the ground", 20.0, |m| m.activity == OnFoot)?;
    let stood = session.run("standing still", 1.0)?;
    expect(
        stood.clearance_m.abs() < 0.15
            && stood.distance_m(&Moment {
                east_m: 0.0,
                north_m: 0.0,
                ..stood
            }) < 0.5,
        || format!("the person does not stand where they started: {stood:?}"),
    )?;

    // Walk towards the car, which is parked ahead and to the right.
    let towards_car = (3.5_f64).atan2(7.0) as f32;
    session.set(|input| {
        input.forward = 1.0;
        input.heading_rad = towards_car;
    });
    let near_car = session.until("walking 5 m", 8.0, |m| m.distance_m(&stood) >= 5.0)?;
    let walked_m = near_car.distance_m(&stood);
    expect(near_car.north_m > 3.5 && near_car.east_m > 1.5, || {
        format!("walking did not go where the camera looked: {near_car:?}")
    })?;
    session.set(|input| input.forward = 0.0);
    session.run("stopping", 0.5)?;

    // Get in and drive north.
    session.set(|input| {
        input.use_presses += 1;
        input.heading_rad = 0.0;
    });
    let seated = session.until("getting into the car", 1.0, |m| m.activity == Driving)?;
    session.run("sitting in the car", 1.0)?;
    session.set(|input| input.forward = 1.0);
    session.run("driving north", 4.0)?;
    session.set(|input| input.right = 0.35);
    session.run("steering right", 1.5)?;
    session.set(|input| input.right = 0.0);
    let fast = session.run("driving on", 3.0)?;
    let top_speed_m_s = session.top_speed_m_s;
    expect(top_speed_m_s > 8.0, || {
        format!("the car only reached {top_speed_m_s:.1} m/s")
    })?;
    expect(fast.east_m - seated.east_m > 2.0, || {
        format!("steering right did not take the car east: {seated:?} to {fast:?}")
    })?;

    // Stop with the handbrake and get out.
    session.set(|input| {
        input.forward = 0.0;
        input.jump = true;
    });
    let parked = session.until("stopping the car", 20.0, |m| m.speed_m_s < 0.3)?;
    let drove_m = parked.distance_m(&seated);
    expect(drove_m > 30.0, || {
        format!("the car only went {drove_m:.1} m")
    })?;
    expect((0.1..1.6).contains(&parked.clearance_m), || {
        format!("the car does not rest on its wheels: {parked:?}")
    })?;
    session.set(|input| {
        input.jump = false;
        input.use_presses += 1;
    });
    let out = session.until("getting out of the car", 1.0, |m| m.activity == OnFoot)?;
    expect(out.distance_m(&parked) < 4.0, || {
        format!("the driver got out far from the car: {parked:?} then {out:?}")
    })?;

    // Run down the beach into the sea, heading for the water west of where
    // the session started so the car is not in the way.
    let to_sea = (-out.east_m - 30.0).atan2(-out.north_m - 110.0) as f32;
    session.set(|input| {
        input.forward = 1.0;
        input.sprint = true;
        input.heading_rad = to_sea;
    });
    let afloat = session.until("reaching the sea", 240.0, |m| m.activity == Swimming)?;
    expect(afloat.north_m < -65.0, || {
        format!("swimming began on dry land: {afloat:?}")
    })?;
    session.set(|input| {
        input.sprint = false;
        input.heading_rad = std::f32::consts::PI;
    });
    let swum = session.run("swimming out", 10.0)?;
    let swam_m = swum.distance_m(&afloat);
    expect(swum.activity == Swimming && swam_m > 3.0, || {
        format!("the swimmer did not get anywhere: {afloat:?} to {swum:?}")
    })?;
    expect((-2.2..0.3).contains(&swum.height_m), || {
        format!("the swimmer is not at the surface: {swum:?}")
    })?;

    // And back out.
    session.set(|input| input.heading_rad = 0.0);
    let ashore = session.until("walking back up the beach", 120.0, |m| {
        m.activity == OnFoot && m.north_m > -60.0
    })?;
    expect(ashore.clearance_m.abs() < 0.3, || {
        format!("the person is not on the beach: {ashore:?}")
    })?;

    // Walk at the middle of the house's south wall. With an engine that
    // sweeps shapes the wall stops the walker; without one only the ground
    // is solid, and the walker ends up indoors.
    let wall_north_m = HOUSE_NORTH_M - HOUSE_HALF_DEPTH_M;
    let to_house = (HOUSE_EAST_M - ashore.east_m).atan2(wall_north_m - ashore.north_m) as f32;
    session.set(|input| {
        input.sprint = true;
        input.heading_rad = to_house;
    });
    session.until("walking up to the house", 120.0, |m| {
        m.north_m > wall_north_m - 3.0
    })?;
    session.set(|input| {
        input.sprint = false;
        input.heading_rad = 0.0;
    });
    let at_wall = session.run("pushing at the wall", 8.0)?;
    let wall_gap_m = if solid_walls {
        let gap_m = wall_north_m - at_wall.north_m;
        expect(gap_m > -WALL_SLACK_M, || {
            format!("the walker went through the wall of the house: {at_wall:?}")
        })?;
        expect(gap_m < 1.5, || {
            format!("the walker never reached the wall of the house: {at_wall:?}")
        })?;
        Some(gap_m)
    } else {
        None
    };
    expect(at_wall.clearance_m.abs() < 0.3, || {
        format!("the walker left the ground at the house: {at_wall:?}")
    })?;

    Ok(PlayReport {
        walked_m,
        drove_m,
        top_speed_m_s,
        swam_m,
        wall_gap_m,
        lowest_clearance_m: session.lowest_clearance_m,
        frames: session.frames,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_null::NullPhysics;

    #[test]
    fn the_coast_slopes_from_land_to_a_sea_floor() {
        assert_eq!(coast_height_m(0.0), 10.0);
        assert!((coast_height_m(100.0) - 13.0).abs() < 1e-9);
        assert!((coast_height_m(-60.0) - 2.0).abs() < 1e-9);
        assert_eq!(coast_height_m(-500.0), -6.0);
        let coast = Coast::new().unwrap();
        let height = coast.height_m(coast.start).unwrap();
        assert!((height - 10.0).abs() < 0.05, "{height}");
    }

    #[test]
    fn a_player_walks_drives_and_swims_on_the_null_adapter() {
        let report = check_play(Box::new(NullPhysics::new())).unwrap();
        assert!(report.lowest_clearance_m > -FEET_SLACK_M, "{report:?}");
        assert!(report.swam_m > 3.0, "{report:?}");
        assert_eq!(report.wall_gap_m, None, "the null adapter has no walls");
    }
}
