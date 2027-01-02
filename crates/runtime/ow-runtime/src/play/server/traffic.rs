//! Cars on the roads around the players.
//!
//! Every road that carries traffic in the built tiles around the players
//! is split into lanes, one for each direction, and each lane has places
//! along it where a car may appear. The hour says how many of those are
//! filled. A car is a driver following its lane: it keeps a safe distance
//! behind whatever is ahead, stops for a player in the road, and at the
//! end of a lane takes a road that leads on from there. Cars appear and
//! vanish out of the players' way, so the same streets are busy wherever
//! the players go without the whole city being driven.

mod alight;
mod astray;
mod bays;
mod block;
mod breakdowns;
mod buses;
mod cabs;
mod collection;
mod cordoned;
mod director;
mod emergency;
mod facing;
mod galas;
mod gaps;
mod ice_cream;
mod inspected;
mod journeys;
mod junctions;
mod left_lanes;
mod lefts;
mod lines;
mod near;
mod parking;
mod passing;
mod patrol;
mod pumps;
mod queues;
mod renewed;
mod riders;
pub(super) mod runaway;
mod schools;
mod shut;
mod signals;
mod standing;
mod surface;
mod sweeping;
mod timing;
mod towing;
mod turning_back;
mod works;

use super::PlayServer;
use super::parts::{Shed, fixings_of};
use super::struck::Oncoming;
use super::turns::Turns;
use super::weather::Skies;
use crate::car_mesh::drawn_size;
use crate::dates::clock_text;
use crate::play::GroundTiles;
use crate::play::ground::BuiltWork;
use crate::{ServerContext, spawn_replicated};
pub(super) use bays::{BayKey, Obstacles};
pub(super) use block::placed;
pub use breakdowns::BreakdownWatch;
pub(super) use breakdowns::{Breakdowns, TowedCar};
use buses::{BUS_LOOKS_M, BUS_WEIGHS, BusRun};
pub(super) use buses::{BusSeat, Cab, Carrier, OpenBus, PATH_WITHIN_M};
pub(crate) use collection::round_of_tile;
use director::Directed;
pub(super) use emergency::{BESIDE_ROAD_M, Responder, Service};
use emergency::{Errand, PULLS_OVER_M, PULLS_OVER_M_S};
use facing::{BackingRoom, is_nose_to_nose, leaves_m};
pub(super) use inspected::speed_text;
pub(crate) use junctions::road_marks;
pub(super) use junctions::{Dark, Stop, stops_of};
use junctions::{
    GOES_ON_RAD, Junctions, Light, Order, Ring, Turn, before_corner_m_s, class_of, is_corner,
    is_first, is_left, light_for, order,
};
use lines::{Serves, Service as LineService};
use near::Sorted;
use ow_built::{BuiltTile, LeftLane, Pocket};
use ow_entity::{Entity, World};
use ow_geo::{Geodetic, LocalFrame, TileId};
use ow_inventory::money_text;
use ow_math::{DQuat, DVec3, Quat, SeededRng, Transform, Vec3, hypot};
use ow_port_net::PeerId;
use ow_port_physics::{BodyDesc, BodyId, BodyKind, ColliderDesc, PhysicsPort, Shape};
use ow_port_telemetry::Severity;
use ow_session::{Appearance, Dents, ServerArea, StandIn};
use ow_sound::NoiseKind;
use ow_traffic::{
    Ahead, BusLine, CollectionRules, Driver, DriversDay, EmergencyRules, IceCreamRules, Lamp,
    Manner, Movement, RefuelRules, RoadClass, SchoolRules, Signals, TrafficRules, height_on,
    length_of, place_on, share_on_road, weather_speed_factor,
};
use ow_vehicles::{
    BOX_TRUCK_PAINTS, Build, CAR_CARRIER_PAINTS, CarKind, FuelRules, Held, Parts, SPORTS_PAINTS,
    TOW_TRUCK_PAINTS, VAN_PAINTS,
};
use parking::Parks;
use passing::{PULLS_IN_AFTER_M, SAME_THING_M, Seen, Slow};
pub use pumps::RefuelWatch;
pub(super) use riders::Shapes;
pub(super) use riders::shape_of;
use riders::{Ride, Rider};
pub(super) use standing::Spot;
use std::cell::Cell;
use std::collections::{BTreeMap, BTreeSet};
pub(super) use timing::LightsNow;
pub use works::WorksWatch;
pub(super) use works::{LaneEdge, Works};

/// How near a player a car's place on a lane must be for the car to be
/// put out, in metres.
const APPEAR_WITHIN_M: f64 = 230.0;
/// How near a player a car is never put out, in metres, so that none
/// appears in front of someone's eyes or on top of them.
const NOT_WITHIN_M: f64 = 45.0;
/// How far from every player a car must be to be taken away, in metres.
const VANISH_BEYOND_M: f64 = 300.0;
/// How far from every player a car must be to leave the road when the
/// hour calls for fewer, in metres.
const PARK_BEYOND_M: f64 = 90.0;
/// How often the roads are looked over for cars to put out and take
/// away, in ticks.
const FILL_EVERY_TICKS: u64 = 30;
/// Only so many fills after the last roads have arrived does an ice cream truck come out: about
/// two seconds. Of two streets it is then always the same that has one, whichever arrived
/// first.
const ICE_CREAM_AFTER_FILLS: u32 = 4;
/// The shortest lane cars are put on, in metres.
const SHORTEST_LANE_M: f64 = 40.0;
/// The shortest one-way lane cars are put on, in metres. The map has the
/// sides of a divided road in many pieces.
const SHORTEST_ONE_WAY_M: f64 = 6.0;
/// How far above or below the line of the road ahead something is that is
/// on another road, in metres, and how much more for each metre away.
const LEVELS_APART_M: f64 = 3.0;
const LEVELS_APART_SHARE: f64 = 0.06;
/// How far along their lane a driver on a motorway looks, in metres.
const LOOK_ALONG_M: f64 = 170.0;
/// How near the end of a lane of a motorway cars that lead into the same
/// one settle who goes first, in metres.
const MERGES_AT_SPEED_M: f64 = 150.0;
/// The narrowest road that has a lane in each direction, in metres.
const TWO_WAY_FROM_M: f64 = 5.0;
/// How near the start of another lane a lane's end must be for a car to
/// carry on along it, in metres.
const JOIN_WITHIN_M: f64 = 12.0;
/// The same for the ends of the middles of two roads where one goes round a roundabout, in
/// metres.
const JOIN_RING_M: f64 = 1.0;
/// How far past the middle of the lane they come from or go to cars drive onto and off a
/// roundabout, in metres, and the most of a stretch of it that takes, as a share.
const RING_CORNER_M: f64 = 3.0;
const RING_CORNER_SHARE: f64 = 0.45;
/// The shortest stretch of a roundabout that cars drive along, in metres.
const SHORTEST_OF_RING_M: f64 = 0.5;
/// How near its end of a lane a driver knows where they go next, in
/// metres.
const NEXT_WITHIN_M: f64 = 60.0;
/// The gap between the end of one lane and the start of the next past
/// which a car drives across rather than stepping over it, in metres.
const ACROSS_FROM_M: f64 = 0.5;
/// How far to the side of a car's line something may be and still be in
/// its way, in metres.
const IN_THE_WAY_M: f64 = 1.7;
/// How near two cars' sides must be to count as touching, in metres:
/// a little before the bodies meet.
const TOUCH_MARGIN_M: f64 = 0.25;
/// How far above or below a player's car a car in traffic may be and
/// still be run into, in metres.
const TOUCH_UP_DOWN_M: f32 = 2.5;
/// The most of a lane that the room before its stop line may take up.
const LINE_BACK_SHARE: f64 = 0.4;
/// How dark a wreck is painted, as a share of its colour.
const WRECK_SHADE: f32 = 0.35;
/// How long a driver is told they ran into a car, in seconds.
const TOLD_FOR_S: f64 = 5.0;

/// How the cars in traffic have fared, kept as a resource of the
/// server's world for checks and tools to read.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct TrafficWatch {
    /// How many cars are out.
    pub cars: usize,
    /// How many fire engines and ambulances stand before their stations.
    pub standing: usize,
    /// How many times one has driven out from there.
    pub drove_out: u32,
    /// How many of those that stand do so inside, in a bay.
    pub inside: usize,
    /// How many times one has come back and backed into its bay.
    pub backed_in: u32,
    /// How many are on the way back to their bays now.
    pub homing: usize,
    /// How many times a player's car has run into one of them.
    pub struck: u32,
    /// How many are stopped after being run into, wrecks not counted.
    pub halted: usize,
    /// How fast the fastest of those with flat tyres goes, in metres per
    /// second.
    pub flat_m_s: f64,
    /// How many are wrecks standing in the road.
    pub wrecks: usize,
    /// How many wrecks have been towed away.
    pub towed: u32,
    /// The closing speed of the last crash, in metres per second.
    pub last_closing_m_s: f64,
    /// Where the car last run into is, if it is still out.
    pub last_struck: Option<Geodetic>,
    /// How many times a driver has pulled out round something standing
    /// in the lane and is back in the lane beyond it.
    pub rounded: u32,
    /// The longest two drivers who face each other have kept each other from going on, in
    /// seconds.
    pub longest_faced_s: f64,
    /// How many cars are out of the middle of their lanes now, going
    /// round something.
    pub rounding: usize,
    /// The nearest a car that comes the other way has been to one going
    /// round something in its path, middle to middle along the road, in
    /// metres. None when none has been in reach of one.
    pub nearest_facing_m: Option<f64>,
    /// How many times a driver has steered to keep the wheels out of a hole in the road.
    pub kept_off_holes: u32,
    /// How many times a car in traffic has run through one.
    pub through_holes: u32,
    /// How many times a driver has stood and waited behind something
    /// standing in the lane until they pulled out round it.
    pub waited: u32,
    /// How many traffic lights are up.
    pub lights: usize,
    /// How many cars are held at a stop line now.
    pub at_line: usize,
    /// How many times a car has gone across a junction.
    pub crossed: u32,
    /// How many of those had stopped at a sign or a red light and been let go.
    pub let_go: u32,
    /// How many of those had stood before a traffic light.
    pub queued_through: u32,
    /// For how long lights were green to lanes in which somebody had stood before them, in
    /// seconds of one lane. [`TrafficWatch::queued_through`] over this is what a lane lets
    /// through while it has green.
    pub green_to_queues_s: f64,
    /// How many of those turned right at a red light.
    pub right_on_red: u32,
    /// How many of those turned left from a lane of their own, and how many of these had a
    /// green arrow as they set off over the line.
    pub from_left_lane: u32,
    /// See [`TrafficWatch::from_left_lane`].
    pub by_arrow: u32,
    /// For how many ticks somebody on a bicycle has ridden past others who waited in their
    /// lane.
    pub rode_past: u32,
    /// The longest anyone has stood first in line at a sign, in seconds.
    pub longest_wait_s: f64,
    /// The farthest a car has moved in one tick, in metres.
    pub largest_step_m: f64,
    /// How many cars are crossing a junction now.
    pub crossing: usize,
    /// How many buses are in traffic, how many of them stand at a stop, and
    /// how many times one has set off from a stop.
    pub buses: usize,
    /// See [`TrafficWatch::buses`].
    pub at_bus_stops: usize,
    /// See [`TrafficWatch::buses`].
    pub bus_stops: u32,
    /// How many garbage trucks are in traffic, and how many times one has set off from
    /// before a house.
    pub garbage_trucks: usize,
    /// See [`TrafficWatch::garbage_trucks`].
    pub houses_emptied: u32,
    /// How many street sweepers are out, and how far they have swept, in metres.
    pub sweepers: usize,
    /// See [`TrafficWatch::sweepers`].
    pub swept_m: f64,
    /// How many ice cream trucks are out.
    pub ice_cream_trucks: usize,
    /// How many cars stand before a school now.
    pub at_schools: usize,
    /// How many times one has let somebody out or in there.
    pub school_stops: u32,
    /// How many times a car let guests out before a hall, or took them in.
    pub hall_stops: u32,
    /// How many times one has stood somewhere and gone on.
    pub ice_cream_stops: u32,
    /// How many ice creams were bought.
    pub ice_creams: u32,
    /// How many times a driver has set out for somewhere, and how many times one has got
    /// there.
    pub set_out: u32,
    /// How many have turned round in a street that was shut, so far.
    pub turned_back: u32,
    /// See [`TrafficWatch::set_out`].
    pub arrived: u32,
    /// How many times a player has got on a bus, and off one.
    pub got_on_bus: u32,
    /// See [`TrafficWatch::got_on_bus`].
    pub got_off_bus: u32,
    /// How many times a player has got into a cab, and out of one.
    pub got_in_cab: u32,
    /// See [`TrafficWatch::got_in_cab`].
    pub got_out_of_cab: u32,
    /// Where the door is of a cab that stands for somebody to get in or out.
    pub cab_door: Option<Geodetic>,
    /// How many times a driver has moved over into the lane beside theirs
    /// to get past something slow.
    pub moved_over: u32,
    /// How many times a driver has passed something slow on the other side
    /// of the road and pulled back in, and how many times one has thought
    /// better of it.
    pub passed: u32,
    /// See [`TrafficWatch::passed`].
    pub dropped_back: u32,
    /// How many motorcycles are in traffic, and how many bicycles.
    pub motorcycles: usize,
    /// See [`TrafficWatch::motorcycles`].
    pub bicycles: usize,
    /// How many riders have been thrown off in this session, and how many
    /// are off what they rode now.
    pub riders_thrown: u32,
    /// See [`TrafficWatch::riders_thrown`].
    pub riders_off: usize,
    /// How many drivers are at the side of the road for a siren.
    pub at_the_side: usize,
    /// How many cars are on their way into a place at the kerb or out of one, how many times
    /// a driver has parked, and how many times somebody has driven off from the kerb.
    pub at_the_kerb: usize,
    /// See [`TrafficWatch::at_the_kerb`].
    pub parked: u32,
    /// See [`TrafficWatch::at_the_kerb`].
    pub left_kerb: u32,
}
/// How close beside something somebody on a bicycle rides, how far from the edge of the road
/// their middle is then, both in metres, how near what they ride past is, in metres, and how
/// fast it goes at most, in metres per second.
const RIDES_CLOSE_M: f64 = 0.2;
const AT_THE_EDGE_M: f64 = 0.35;
const RIDES_PAST_WITHIN_M: f64 = 22.0;
const RIDES_PAST_M_S: f64 = 2.5;
/// How much farther from its side they keep while a car goes faster than this, in metres, and
/// that speed, in metres per second. Where there is no room for that they stay behind it.
const FARTHER_FROM_MOVING_M: f64 = 0.3;
const MOVING_FROM_M_S: f64 = 1.0;
/// The room a driver wants beyond a junction besides the length of their car, in metres, and
/// how long they wait for it, in seconds.
const ROOM_BEYOND_M: f64 = 1.5;
const TAKES_ITS_CHANCE_S: f64 = 30.0;
/// How near the end of a lane a car is for those in the lane beside it to
/// let it go first into one lane they both lead to, in metres.
const MERGES_WITHIN_M: f64 = 20.0;
/// How slow what is ahead is, as a share of the speed a driver would go,
/// for them to want to pass it.
const SLOW_SHARE: f64 = 0.8;
/// How nearly something goes the driver's own way to be passed, as the
/// cosine of the angle between the two.
const SAME_WAY: f64 = 0.9;
/// How long a driver is kept back before they move over, in seconds.
const MOVE_OVER_AFTER_S: f64 = 1.5;
/// How near the end of the lane a driver no longer moves over, in metres.
const MOVE_OVER_BEFORE_M: f64 = 45.0;
/// The clear road a driver wants ahead and behind in the lane they move
/// into, in metres, and how many seconds of closing in on top of it.
const MOVE_OVER_ROOM_M: f64 = 5.0;
const MOVE_OVER_LOOK_S: f64 = 3.0;
/// How many seconds behind the next car a driver wants to be once in the
/// other lane, and to have the one behind them be.
const MOVE_OVER_HEADWAY_S: f64 = 0.7;
/// How much further apart the cars in a lane of a motorway are than those on
/// a street, as a multiple.
const MOTORWAY_SPACING: f64 = 1.5;
/// The clear lane ahead and behind that a car put out on a motorway needs, in
/// seconds at the speed there.
const APPEAR_HEADWAY_S: f64 = 2.0;
/// How far ahead a driver looks for something in the way, in metres.
const LOOK_AHEAD_M: f64 = 60.0;
/// Half the length from which on a driver minds the ends of another vehicle that is aslant to
/// them too, in metres: buses and trucks.
const LONG_HALF_M: f64 = 4.0;
/// The cosine of the angle up to which it is alongside and not aslant.
const ALONGSIDE: f64 = 0.97;
/// The room a driver leaves before the middle of a track, in metres: half a
/// tram's width and some to spare.
const ROOM_FOR_TRAMS_M: f64 = 3.0;
/// How near the middle of a track the front of a car is when it is on the
/// track, in metres.
const ON_TRACK_M: f64 = 1.9;
/// The room a driver leaves around a person or a thing that is not a
/// car in a lane, in metres.
const ROOM_FOR_OTHERS_M: f64 = 1.0;
/// How slow a car is that counts as standing, in metres per second.
const STANDING_M_S: f64 = 0.3;
/// How long something stands within a junction before its driver works their way out past the
/// others that stand there across it, in seconds: each of them may wait for the next in a
/// ring, and then none would ever go.
const WORKS_OUT_FROM_S: f64 = 15.0;
/// How near something standing ahead must be for a driver to count as
/// held up by it, in metres of clear road.
const HELD_WITHIN_M: f64 = 3.0;
/// How long a driver waits behind something that is standing in the
/// lane before pulling out round it, in seconds.
const PATIENCE_S: f64 = 6.0;
/// How far to the side of the middle of what it goes round a car's own
/// middle passes, in metres, when that is no wider than a person; it is
/// more by as much as the thing reaches further across the road.
const ROUND_ROOM_M: f64 = 2.8;
/// How much room a driver leaves beside a car left standing beyond what
/// would touch it, in metres.
const CLEARS_BY_M: f64 = 0.1;
/// How far to each side of its middle a person, or anything whose size
/// is not known, is taken to reach, in metres.
const NARROW_REACH_M: f64 = 0.8;
/// How near the line a car pulls out along something else may be, to
/// the side, for that side to count as not clear, in metres: half a
/// car's length, for one standing across the road, half a car's width
/// and a little to spare.
const ROUND_CLEAR_M: f64 = 3.4;
/// The same for an ambulance with its siren on, whose driver goes close by
/// cars that have pulled over.
const HURRY_CLEAR_M: f64 = 2.4;
/// How far before a junction it slows down for it, in metres.
const ACROSS_BEFORE_M: f64 = 25.0;
/// How far short of the line it means to pass along a car may be and
/// drive on past what it is going round, in metres.
const ROUND_SHORT_M: f64 = 0.15;
/// The furthest from the middle of its lane a car pulls out, in metres.
const ROUND_MOST_M: f64 = 5.5;
/// How far ahead a driver looks for what to go round, in metres: they
/// pull out this far before something parked in the lane, and once out
/// stay out for whatever stands this near.
const ROUND_AHEAD_M: f64 = 35.0;
/// How long going round something is taken to last, in seconds. A driver
/// does not pull out before a car that comes the other way and would be
/// there by then.
const ROUND_TAKES_S: f64 = 6.0;
/// How far past what it went round a car's tail is before the car
/// pulls back in, in metres.
const ROUND_PAST_M: f64 = 1.5;
/// How fast a car moves across the road when pulling out and back in,
/// in metres per second.
const ACROSS_M_S: f64 = 1.2;
/// How much faster it does so where the lane bends aside for one to turn left from.
const BENDS_OVER: f64 = 1.8;
/// How far a car is turned from the line of the road while it moves
/// across it, at most, in radians.
const ACROSS_LEAN_RAD: f64 = 0.3;
/// How far to each side of their middle people reach, in metres, when a car is
/// about to move sideways towards them.
const PERSON_REACH_M: f64 = 0.4;
/// How far over the middle of the street those at least go who wait in the lane there to turn
/// left, beyond half the width of their car, in metres.
const FROM_MIDDLE_LEAST_M: f64 = 0.3;
/// How far from the side of a car somebody's middle is, at least, for them to be
/// beside it and not in its way, in metres.
const SIDE_FROM_M: f64 = 0.2;
/// How fast a driver bends the way across a junction aside from whoever directs the traffic
/// there, in metres per second.
const GIVES_ROOM_M_S: f64 = 2.5;
/// How near its side something may be for a car not to move that way, in metres.
const BESIDE_M: f64 = 0.2;
/// For how long ahead at its speed a car does not move in line with what it would then run
/// into, in seconds.
const LOOKS_BEFORE_IT_MOVES_S: f64 = 2.0;
/// How far apart the two points are that a car's slope is measured
/// between, in metres.
const SLOPE_SPAN_M: f64 = 3.0;
/// The colours traffic is painted.
const COLORS: [[f32; 4]; 8] = [
    [0.75, 0.75, 0.76, 1.0],
    [0.08, 0.08, 0.09, 1.0],
    [0.9, 0.9, 0.9, 1.0],
    [0.12, 0.2, 0.42, 1.0],
    [0.35, 0.36, 0.38, 1.0],
    [0.45, 0.07, 0.07, 1.0],
    [0.14, 0.3, 0.2, 1.0],
    [0.62, 0.55, 0.4, 1.0],
];

/// Of so many cars, how many are sports cars, delivery vans, and
/// trucks of each kind.
const KIND_LOTS: u64 = 60;
const SPORTS_LOTS: u64 = 4;
const VAN_LOTS: u64 = 5;
const BOX_TRUCK_LOTS: u64 = 2;
const TOW_TRUCK_LOTS: u64 = 1;
const CAR_CARRIER_LOTS: u64 = 1;
const TRUCK_LOTS: u64 = BOX_TRUCK_LOTS + TOW_TRUCK_LOTS;

/// How much more red and more blue there is in the paint of some cars.
const TINTS: [[f32; 2]; 5] = [
    [1.0, 1.0],
    [1.07, 0.93],
    [0.93, 1.06],
    [1.03, 0.88],
    [0.96, 1.1],
];

/// A place on a lane where a car may appear.
struct Slot {
    /// The number the car is made from.
    id: u64,
    /// How far along the lane's line the car starts, in metres.
    along_m: f64,
    /// Where that is, in Earth-centred metres.
    home: DVec3,
    /// The car is out when the share of cars on the road is above this.
    off_below: f64,
    /// Whether the car is out now.
    out: bool,
    /// What it is.
    ride: Ride,
}

/// One direction of a road.
struct Lane {
    /// The frame the line is measured in.
    frame: LocalFrame,
    /// The road's centre line, in metres east and north.
    line: Vec<(f64, f64)>,
    /// The line's length, in metres.
    length_m: f64,
    /// How far right of the centre line the lane's middle is, in metres.
    side_m: f64,
    /// Half the lane's width, in metres.
    half_wide_m: f64,
    /// The road's number in its tile.
    road: usize,
    /// Which of the road's lanes that go this way it is, counted from the
    /// middle of the road, and how many there are.
    index: usize,
    of: usize,
    /// The height of the road at each point of its line, in metres.
    heights: Vec<f64>,
    class: RoadClass,
    /// True when the lane runs from the line's start to its end.
    forward: bool,
    /// Where the lane starts and ends in its direction of travel, in
    /// Earth-centred metres, and the direction it starts in as a unit
    /// vector.
    start: DVec3,
    end: DVec3,
    start_direction: DVec3,
    /// How the lane's end is run, if roads meet there.
    stop: Option<Stop>,
    /// How far in from each end of its line, in its direction of travel,
    /// cars come onto the lane and leave it, in metres.
    start_back_m: f64,
    end_back_m: f64,
    slots: Vec<Slot>,
    /// Where buses stop on it, as how far from where it starts, in metres.
    bus_stops: Vec<f64>,
    /// The bus lines it is part of.
    serves: Vec<Serves>,
    /// Where the front of a garbage truck stands for the bins beside it, in the same way.
    bins_m: Vec<f64>,
    /// Where the front of an ice cream truck comes to when it stops there of itself, in
    /// metres from the start of the lane.
    ice_cream_m: Vec<f64>,
    /// Where cars stop before a school, and whether there is one near.
    school: Option<schools::SchoolStop>,
    is_near_school: bool,
    /// Where guests get out before a hall.
    gala: Option<galas::GalaStop>,
    /// Where the middle of its road begins and ends in its direction of travel, in
    /// Earth-centred metres at sea level.
    begins: DVec3,
    ends: DVec3,
    /// The roundabout it is part of, if it is.
    ring: Option<Ring>,
    /// The lane for turning left in the middle of the street at its end, and the one at its
    /// beginning for those who come the other way.
    pocket_ahead: Option<Pocket>,
    pocket_behind: Option<Pocket>,
    /// Whether it is for turning left alone.
    is_for_lefts: bool,
    /// How it leans, and its holes.
    surface: surface::Surface,
}

impl Lane {
    /// Whether what leaves this lane comes to where another begins.
    fn leads_to(&self, other: &Self) -> bool {
        if self.ring.is_some() || other.ring.is_some() {
            // The other roads of a small roundabout are near too.
            self.ends.distance(other.begins) < JOIN_RING_M
        } else {
            other.start.distance(self.end) <= JOIN_WITHIN_M
        }
    }

    /// How far before its end cars leave it for `next`, in metres: from a roundabout they
    /// turn off before they are level with the middle of the road they take.
    fn leaves_early_m(&self, next: Option<&Self>) -> f64 {
        match next {
            Some(next) if self.ring.is_some() && next.ring.is_none() => {
                (next.side_m + RING_CORNER_M).min(self.length_m * RING_CORNER_SHARE)
            }
            _ => 0.0,
        }
    }

    /// How far along its line cars come onto it from `from`, in metres.
    fn entry_from_m(&self, from: Option<&Self>) -> f64 {
        let in_m = match from {
            Some(from) if self.ring.is_some() && from.ring.is_none() => {
                (from.side_m + RING_CORNER_M).min(self.length_m * RING_CORNER_SHARE)
            }
            _ => 0.0,
        };
        self.entry_m() + if self.forward { in_m } else { -in_m }
    }

    /// How high the road is a distance along its line, in metres.
    fn height_m(&self, along_m: f64) -> f64 {
        height_on(&self.line, &self.heights, along_m).unwrap_or(0.0)
    }

    /// How high the road is where cars leave the lane, and where they come
    /// onto it, in metres.
    fn exit_height_m(&self) -> f64 {
        self.height_m(if self.forward { self.length_m } else { 0.0 })
    }

    fn entry_height_m(&self) -> f64 {
        self.height_m(if self.forward { 0.0 } else { self.length_m })
    }

    /// How far a car has come from where the lane starts, in metres.
    fn gone_m(&self, along_m: f64) -> f64 {
        if self.forward {
            along_m
        } else {
            self.length_m - along_m
        }
    }

    /// Whether another lane of the same tile is beside this one: of the
    /// same road and the same way.
    fn is_beside(&self, other: &Self) -> bool {
        self.road == other.road && self.forward == other.forward && self.index != other.index
    }

    /// Whether this is a lane of the same road that leads the other way.
    fn leads_back_from(&self, other: &Self) -> bool {
        self.road == other.road && self.forward != other.forward
    }

    /// How far along the line a car entering the lane starts.
    fn entry_m(&self) -> f64 {
        if self.forward {
            self.start_back_m
        } else {
            self.length_m - self.start_back_m
        }
    }

    /// How far a car has left to go to where it leaves the lane, which is
    /// the stop line if there is one, in metres.
    fn left_m(&self, along_m: f64) -> f64 {
        let to_end = if self.forward {
            self.length_m - along_m
        } else {
            along_m
        };
        to_end - self.end_back_m
    }

    /// The place on the lane a distance along its line, and the compass
    /// direction of travel there.
    fn place(&self, along_m: f64, height_m: f64) -> Option<(Geodetic, f64)> {
        let ((east, north), heading) = place_on(&self.line, along_m, self.forward, self.side_m)?;
        let at = Geodetic::from_ecef(self.frame.to_world(DVec3::new(east, 0.0, -north)));
        Some((
            Geodetic::new(at.latitude_rad, at.longitude_rad, height_m),
            heading,
        ))
    }
}

/// Which way a driver goes on from the end of a lane.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Way {
    Left,
    On,
    Right,
}

impl Way {
    /// The way that turns a car by an angle in radians, right being more.
    fn of(turned_rad: f64) -> Self {
        if is_left(0.0, turned_rad) {
            Self::Left
        } else if is_corner(0.0, turned_rad) {
            Self::Right
        } else {
            Self::On
        }
    }
}

/// Whether something in the road is track that cars keep off now.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Track {
    /// It is not track.
    None,
    /// A tram is there.
    Taken,
    /// A tram will be there soon: who is on it already drives on.
    Closed,
}

/// Something in the road that is not a car in traffic.
struct InTheWay {
    /// Half its width and half its length, in metres, if it is not a saloon.
    half_m: Option<(f64, f64)>,
    place: Geodetic,
    /// Whether it is track that a tram is on or soon will be.
    track: Track,
    /// Whether it is left standing with nobody in it.
    parked: bool,
    /// Whether someone is driving or riding it. It is given the room a
    /// person is, as it always was.
    driven: bool,
    /// Whether it is under way. A driver behind something that moves
    /// waits for it; behind one that has stopped they wait a while and
    /// then pull out, as for anyone standing in the road.
    moving: bool,
    /// How fast it goes, in metres per second, if someone drives it.
    speed_m_s: f64,
    /// The compass direction a car faces, in radians; none for what is
    /// no wider one way than another.
    heading_rad: Option<f64>,
}

/// A car about to go on into another lane, or on the way into one.
struct Merging {
    id: u64,
    from: (TileId, usize),
    to: (TileId, usize),
    /// How far it has left on the lane it comes from, in metres.
    left_m: f64,
    /// Whether it turns back at the end of the road.
    turns_back: bool,
}

impl Merging {
    /// Whether it goes before `car`, which comes from the lane beside with
    /// `left_m` metres left to go: into the same lane, or round at the end of
    /// the road, where the ways of two that turn `back` side by side cross.
    fn goes_before(&self, car: &TrafficCar, left_m: f64, back: bool) -> bool {
        self.id != car.id
            && (car.next == Some(self.to) || (back && self.turns_back))
            && (self.left_m < left_m || (self.left_m == left_m && self.id < car.id))
    }
}

/// Where a car is, for the drivers near it.
struct Placed {
    at: DVec3,
    heading_rad: f64,
    speed_m_s: f64,
    /// Whether it is going nowhere: a wreck, stopped after a crash, or a bus
    /// at a stop.
    stays: bool,
    /// Whether its driver signals to the right.
    to_right: bool,
    /// Whether its driver signals to the left.
    to_left: bool,
    /// Its number, whether it goes round something on the other side of the road, and whether
    /// it lets somebody by who does.
    id: u64,
    is_over: bool,
    lets_by: bool,
    /// Whether it backs up for them.
    backs: bool,
    /// Half its width and half its length, in metres.
    half_m: (f64, f64),
    /// The room whoever comes behind leaves beyond the usual, in metres.
    room_m: f64,
}

impl Placed {
    /// The middles of its front and of its back, each half its width from the end, if it is long
    /// and near a place. What is shorter is where its middle is.
    fn ends_near(&self, at: DVec3) -> Option<[DVec3; 2]> {
        let (half_wide_m, half_long_m) = self.half_m;
        let is_near = self.at.distance(at) < LOOK_AHEAD_M;
        (half_long_m > LONG_HALF_M && is_near).then(|| {
            let way = ow_character::heading_vector(self.heading_rad) * (half_long_m - half_wide_m);
            let way = LocalFrame::at_ecef(self.at).direction_to_world(way);
            [self.at + way, self.at - way]
        })
    }
}

/// Where a car is in the line of cars along its lane.
struct LinedUp {
    id: u64,
    lane: (TileId, usize),
    next: Option<(TileId, usize)>,
    /// Whether it is still on its way to the start of the lane.
    turning: bool,
    /// How far it has come along the lane and how far it has left, in
    /// metres.
    gone_m: f64,
    left_m: f64,
    speed_m_s: f64,
    /// Whether it is going nowhere.
    stays: bool,
    /// Half its length, in metres.
    half_length_m: f64,
}

/// One car in traffic.
struct TrafficCar {
    id: u64,
    /// For how long it has waited for its turn to move on, in seconds.
    owed_s: f64,
    /// What kind of car it is, if it is one.
    kind: CarKind,
    /// The lane the car is on: a tile and the lane's number in it.
    tile: TileId,
    lane: usize,
    /// The place the car was put out at, to free when it is taken away.
    home: (TileId, usize, usize),
    driver: Driver,
    place: Geodetic,
    heading_rad: f64,
    /// How many lanes the car has driven to the end of.
    lanes_driven: u64,
    /// The lane it takes next, once its driver knows.
    next: Option<(TileId, usize)>,
    /// The lane it was on before this one.
    from: Option<(TileId, usize)>,
    /// How long its driver has been kept from their speed by the car ahead,
    /// in seconds.
    slowed_s: f64,
    /// The way it is taking to the start of the lane it is on, until it
    /// gets there.
    turn: Option<Turn>,
    /// How the lane it came to that way by ends, if at a junction.
    came_by: Option<Stop>,
    /// How long it has stood first in line at a sign, in seconds.
    waited_s: f64,
    /// Whether it has stopped at the sign ahead and may go.
    let_go: bool,
    /// Whether it has stood in its lane on the way to the lights at its end.
    has_queued: bool,
    /// Whether there is no room for it beyond the junction before it.
    has_no_room: bool,
    /// How it goes through the junction that it crosses.
    goes: Option<Movement>,
    /// How far along its way to the left across a junction it waits for those who come the
    /// other way, in metres.
    waits_at_m: Option<f64>,
    /// How long it has stood in a street that is shut, in seconds.
    shut_in_s: f64,
    entity: Entity,
    body: Option<BodyId>,
    /// Half its width and half its length, in metres.
    half_m: (f64, f64),
    /// How far over the road its balance point is, in metres.
    ground_drop: f32,
    ride: Ride,
    /// What it is doing at its stops, if it is a bus.
    bus: Option<BusRun>,
    /// The line it runs on, if it is a bus of one.
    line: Option<LineService>,
    /// The place at the kerb it goes to or comes from.
    parks: Option<Parks>,
    /// Its visit to a gas station, on the way there and at the pump.
    fills: Option<Box<pumps::Visit>>,
    /// The bay it belongs in, if it is of a station that has one for it, and its way out of
    /// there or back in.
    bay: Option<BayKey>,
    yard: Option<Box<bays::Yard>>,
    /// What is left in its tank or battery, as a share of a full one.
    energy: f64,
    /// What stands beside it: its driver, the hose they fill it with.
    beside: Vec<Entity>,
    /// How many lanes it had driven when its driver last looked for one.
    looked_on: Option<u64>,
    /// Where it is wanted, if it is an ambulance.
    errand: Option<Errand>,
    /// How long its driver has made way for a siren, in seconds: 0 when there
    /// is none.
    makes_way_s: f64,
    /// Whoever sits on it in the open.
    rider: Option<Rider>,
    /// The share of its strength the car has left, 0 to 1.
    health: f64,
    /// How much of it blows on its front, back, left and right have taken, each 0 or
    /// more.
    blows: [f64; 4],
    /// What holds its parts, once it has been struck.
    fixings: Option<ow_vehicles::Fixings>,
    /// Where its driver goes, if they go anywhere.
    journey: Option<journeys::Journey>,
    /// How long it has stood within a junction, or before one that it has been let go into, in
    /// seconds.
    stuck_s: f64,
    /// How much longer its driver stays stopped after a crash, in seconds.
    halted_s: f64,
    /// Whether its tyres are flat.
    is_flat: bool,
    /// Whether it has broken down: it pulls over and stands there.
    is_broken: bool,
    /// How long it has stood as a wreck, in seconds, if it is one.
    wreck_s: Option<f64>,
    /// How long its driver has waited behind something standing in the
    /// lane, in seconds.
    held_s: f64,
    /// Whether its driver is going round something standing in the lane.
    rounding: bool,
    /// Whether they let somebody by who does so and comes the other way, and how long they have
    /// stood nose to nose with one, in seconds.
    lets_by: bool,
    faced_s: f64,
    /// Whether they back up for them.
    backs: bool,
    /// How far ahead the slow thing is that they are passing on the other
    /// side of the road, in metres, if they are.
    passing: Option<f64>,
    /// The side they go round it on: 1 to the right, -1 to the left.
    round_side: f64,
    /// How far right of the middle of its lane the car is, in metres.
    aside_m: f64,
    /// How far the car is turned to the right of the line of the road,
    /// in radians.
    lean_rad: f64,
    /// How steeply the road rises ahead of it, in radians.
    slope_rad: f64,
    /// How far it leans to the right and backwards, in radians, on a flat tyre or a jack.
    leans_rad: (f64, f64),
    /// Whether its driver steers to keep the wheels out of a hole.
    keeps_off: bool,
    /// How far the road has it lean to the right, in radians.
    roll_rad: f64,
    /// How far it leans to the right and backwards for the surface of the road, in radians, and
    /// how far that lets it down, in metres.
    lies: ((f64, f64), f64),
    /// How far it stands turned across its lane, in radians, if it blocks the road.
    across_rad: f64,
}

/// The traffic.
pub(super) struct Traffic {
    pub(super) rules: TrafficRules,
    lanes: BTreeMap<TileId, Vec<Lane>>,
    cars: Vec<TrafficCar>,
    lights: BTreeMap<TileId, Vec<Light>>,
    /// How they are timed now.
    signals: Signals,
    /// Whether the lights are out for want of power.
    dark: Dark,
    /// Where somebody on foot directs the traffic.
    directed: Vec<Directed>,
    /// Whose turn it is to drive on in this tick.
    turns: Turns,
    settled: BTreeSet<TileId>,
    /// The bus lines there are, and the buses somebody waits for.
    bus_lines: Vec<BusLine>,
    called: lines::Called,
    /// How drivers fill up, the gas stations near by and how it goes.
    pub(super) refuel: RefuelRules,
    pumps: pumps::Stations,
    pump_watch: RefuelWatch,
    /// Where drivers go and the ways there.
    pub(super) journeys: journeys::Journeys,
    /// The stretches that road works close.
    closed: Vec<works::Closure>,
    /// The lanes nobody may drive into, and the places they are shut by: each in Earth-centred
    /// metres at sea level, and how far from it, in metres.
    shut: BTreeSet<(TileId, usize)>,
    shut_by: Vec<(DVec3, f64)>,
    /// What crews have closed off, each under its number.
    cordons: BTreeMap<u64, cordoned::Cordoned>,
    /// The places where a road is gone, or something large lies on it: each in Earth-centred
    /// metres at sea level, how high it is and how far from it, in metres.
    gaps: Vec<(DVec3, f64, f64)>,
    /// What the seeds of a tile are mixed with, for who drives there.
    salt: u64,
    /// How fast everybody goes for the grip there is in this world, as a share of usual.
    pub(super) pace: f64,
    /// The share of the cars that are police on patrol, 0 to 1.
    pub(super) patrol_share: f64,
    /// How drivers make way for a siren.
    emergency: EmergencyRules,
    /// Where ambulances and fire engines have their stations: what each is called, and its
    /// place, Earth-centred.
    stations: Vec<(String, DVec3)>,
    /// Those that stand before one.
    standing: Vec<standing::Standing>,
    /// Where crews were since they were last asked after as they drove out of their station, in
    /// Earth-centred metres.
    called_out: Vec<DVec3>,
    /// The bays of the stations near players, and how far open the door of each stands, 0 to 1.
    bays: Vec<bays::Bay>,
    bay_doors: BTreeMap<BayKey, f64>,
    /// When garbage trucks come, and the tiles they come to now.
    collection: CollectionRules,
    collecting: BTreeSet<TileId>,
    /// The tiles whose streets are swept now.
    sweeping: BTreeSet<TileId>,
    /// When ice cream trucks come, whether they are out now, and where players on foot
    /// are, in Earth-centred metres, each with whether they stand still.
    ice_cream: IceCreamRules,
    sells_ice_cream: bool,
    /// Whether it is Saturday or Sunday.
    is_weekend: bool,
    /// Evenings on which guests are driven to a hall.
    galas: galas::Galas,
    /// How schools are come to, and whether it is the hour for that.
    schools: SchoolRules,
    school_run: bool,
    /// The hour of the day when it was last looked whether the bells of schools ring.
    school_hour: Option<f64>,
    /// How many times cars were put out since roads last arrived.
    fills_since_roads: u32,
    waiting: Vec<(DVec3, bool)>,
    /// Where people from the street stand or are to stand who buy from one, in Earth-centred
    /// metres.
    buying: Vec<DVec3>,
    /// Where streets with different names cross, for the names of stops.
    corners: BTreeMap<TileId, Vec<lines::Corner>>,
    since_filled: u64,
    /// The ticks since drivers last looked for places at the kerb, how long until somebody
    /// gets into a car there, in seconds, and how many cars have left it.
    since_parked: u64,
    set_off_in_s: f64,
    left: u64,
    /// The player's cars and the cars in traffic that are touching: the
    /// number of the one and the id of the other.
    touching: BTreeSet<(usize, u64)>,
    watch: TrafficWatch,
    /// The id of the car last run into.
    last_struck: Option<u64>,
}

/// What a car in traffic looks like and how big it is.
#[derive(Debug, Clone, Copy)]
pub(super) struct CarShape {
    /// Width, height and length, in metres.
    pub(super) size: Vec3,
    /// How far below the car's origin its wheels reach, in metres.
    pub(super) ground_drop: f32,
}

/// The paint of the car made from a number.
///
/// The paint says what kind of car it is. Sports cars, vans and trucks have paints of their own.
pub(super) fn car_paint(id: u64) -> [f32; 4] {
    let mixes = (COLORS.len() * TINTS.len()) as u64;
    let lot = id / mixes % KIND_LOTS;
    let paints: &[[f32; 3]] = if lot < SPORTS_LOTS {
        &SPORTS_PAINTS
    } else if lot < SPORTS_LOTS + VAN_LOTS {
        &VAN_PAINTS
    } else if lot < SPORTS_LOTS + VAN_LOTS + BOX_TRUCK_LOTS {
        &BOX_TRUCK_PAINTS
    } else if lot < SPORTS_LOTS + VAN_LOTS + TRUCK_LOTS {
        &TOW_TRUCK_PAINTS
    } else if lot < SPORTS_LOTS + VAN_LOTS + TRUCK_LOTS + CAR_CARRIER_LOTS {
        &CAR_CARRIER_PAINTS
    } else {
        return plain_paint(id);
    };
    let pick = (id % paints.len() as u64) as usize;
    paints
        .get(pick)
        .map_or_else(|| plain_paint(id), |[r, g, b]| [*r, *g, *b, 1.0])
}

/// Whether the car made from a number is a van or a box truck that stands in a yard at the
/// weekend: two of three of them do.
fn rests_at_weekends(id: u64) -> bool {
    let mixes = (COLORS.len() * TINTS.len()) as u64;
    let lot = id / mixes % KIND_LOTS;
    let works = (SPORTS_LOTS..SPORTS_LOTS + VAN_LOTS + BOX_TRUCK_LOTS).contains(&lot);
    works && !(id / mixes / KIND_LOTS).is_multiple_of(3)
}

/// The paint of an ordinary car, or of a motorcycle or a bicycle, made from a number.
pub(super) fn plain_paint(id: u64) -> [f32; 4] {
    let [r, g, b, a] = COLORS[(id % COLORS.len() as u64) as usize];
    // No two makers mix the same grey.
    let [warm, cool] = TINTS[(id / COLORS.len() as u64 % TINTS.len() as u64) as usize];
    [(r * warm).min(1.0), g, (b * cool).min(1.0), a]
}

/// Where the wheels of what drives are, as shares of half its width to the
/// right and of half its length ahead.
const WHEELS_AT: [(f64, f64); 4] = [(0.8, 0.6), (-0.8, 0.6), (0.8, -0.6), (-0.8, -0.6)];

/// The solid body of a car in traffic of the given size in metres: moved
/// from place to place, and stopped by nothing.
pub(super) fn car_body(
    physics: &mut dyn PhysicsPort,
    transform: Transform,
    size: Vec3,
    ground_drop: f32,
) -> Option<BodyId> {
    let body = physics
        .create_body(BodyDesc::new(BodyKind::Kinematic, transform))
        .ok()?;
    let mut collider = ColliderDesc::new(Shape::Cuboid {
        half_extents_m: size * 0.5,
    });
    collider.offset_m = Vec3::new(0.0, size.y * 0.5 - ground_drop, 0.0);
    let _ = physics.add_collider(body, collider);
    Some(body)
}

/// Where the balance point of what stands on the road at `place` is, which is
/// `ground_drop` metres up.
pub(super) fn stood_on(place: Geodetic, ground_drop: f32) -> Geodetic {
    Geodetic {
        height_m: place.height_m + f64::from(ground_drop),
        ..place
    }
}

pub(super) fn car_transform(place: Geodetic, heading_rad: f64, pitch_rad: f64) -> Transform {
    let frame = LocalFrame::at(place);
    let rotation = frame.orientation()
        * DQuat::from_rotation_y(-heading_rad)
        * DQuat::from_rotation_x(pitch_rad);
    Transform::from_translation(frame.origin).with_rotation(rotation.as_quat())
}

/// A place so many metres to the right of another for someone who faces a
/// compass direction, in radians. Its height is the same.
fn moved_aside(place: Geodetic, heading_rad: f64, right_m: f64) -> Geodetic {
    if right_m == 0.0 {
        return place;
    }
    let (east, north) = (heading_rad.cos(), -heading_rad.sin());
    let moved = LocalFrame::at(place).to_world(DVec3::new(east * right_m, 0.0, -north * right_m));
    let moved = Geodetic::from_ecef(moved);
    Geodetic::new(moved.latitude_rad, moved.longitude_rad, place.height_m)
}

/// Where a car passes something that is `in_lane_m` to the right of the middle
/// of its lane and reaches `reach_m` to each side, going by on the given side
/// of it, 1 for the right and -1 for the left: how far right of the middle
/// of the lane, in metres.
fn way_past_m(in_lane_m: f64, side: f64, reach_m: f64) -> f64 {
    (in_lane_m + side * (ROUND_ROOM_M - NARROW_REACH_M + reach_m))
        .clamp(-ROUND_MOST_M, ROUND_MOST_M)
}

/// What a driver has been held up for, in seconds, who sets out from `aside_m` metres right of
/// the middle of the lane to `wanted_m`: it is less than nothing for as long as the way there
/// takes, so that they are there before their patience is tried.
fn held_from_s(aside_m: f64, wanted_m: f64) -> f64 {
    -(wanted_m - aside_m).abs() / ACROSS_M_S
}

/// How far a car left standing is taken to reach to each side, in metres, so
/// that a car `half_wide_m` to each side of its middle that finds it out of its
/// way does not touch it.
fn kept_clear_of_m(reach_m: f64, half_wide_m: f64) -> f64 {
    let touches_m = half_wide_m + reach_m + TOUCH_MARGIN_M;
    reach_m.max(touches_m + CLEARS_BY_M - IN_THE_WAY_M + NARROW_REACH_M)
}

/// How far something reaches across and along a car's way, in metres: `half_m` is
/// half its width and half its length, and it is turned by an angle from the
/// car's own heading that has this sine and cosine.
fn turned_by(half_m: (f64, f64), (sine, cosine): (f64, f64)) -> (f64, f64) {
    let (sine, cosine) = (sine.abs(), cosine.abs());
    (
        half_m.0 * cosine + half_m.1 * sine,
        half_m.0 * sine + half_m.1 * cosine,
    )
}

/// Whether somebody `along_m` metres ahead of the middle of a car and `aside_m` to
/// its right is at its side and not before it. `half_m` is half its width and half
/// its length, in metres.
fn is_at_its_side((along_m, aside_m): (f64, f64), half_m: (f64, f64)) -> bool {
    along_m.abs() < half_m.1 - PERSON_REACH_M && aside_m.abs() > half_m.0 + SIDE_FROM_M
}

/// What stands or goes right beside a car, so that it cannot move that way.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
struct Beside {
    left: bool,
    right: bool,
}

impl Beside {
    /// Takes note of something `along_m` metres ahead of the middle of a car
    /// and `aside_m` to its right. `half_m` is half the width and half the
    /// length of the car, `its_half_m` how far the thing reaches across the
    /// car's way and along it, in metres. What is up to `ahead_m` metres farther on counts
    /// too, if the car goes just past it as it is.
    fn note(
        &mut self,
        (along_m, aside_m): (f64, f64),
        half_m: (f64, f64),
        its_half_m: (f64, f64),
        ahead_m: f64,
    ) {
        let touches_m = (half_m.0 + its_half_m.0, half_m.1 + its_half_m.1);
        let is_beside = along_m.abs() < touches_m.1;
        let goes_past =
            along_m > 0.0 && along_m < touches_m.1 + ahead_m && aside_m.abs() >= touches_m.0;
        if (is_beside || goes_past) && aside_m.abs() < touches_m.0 + BESIDE_M {
            self.left |= aside_m < 0.0;
            self.right |= aside_m >= 0.0;
        }
    }

    /// How far a car goes sideways, in metres to the right, that wants to go
    /// `wanted_m`.
    fn lets_go_m(self, wanted_m: f64) -> f64 {
        let is_taken = if wanted_m > 0.0 {
            self.right
        } else {
            self.left
        };
        if is_taken { 0.0 } else { wanted_m }
    }
}

impl InTheWay {
    /// The middle, the front and the back of it, in Earth-centred metres, when its
    /// middle is `at`: a car that stands across the road is in the way with its nose.
    /// `of_a_car_m` is half the width and half the length of a saloon, in metres.
    fn ends(&self, at: DVec3, of_a_car_m: (f64, f64)) -> [DVec3; 3] {
        let half_m = self.half_m.unwrap_or(of_a_car_m).1;
        let facing = self.heading_rad.map_or(DVec3::ZERO, |heading| {
            DVec3::new(heading.sin(), 0.0, -heading.cos()) * half_m
        });
        let frame = LocalFrame::at(self.place);
        [at, frame.to_world(facing), frame.to_world(-facing)]
    }
}

/// What a driver who may have to go round something sees of the road.
struct Standing {
    /// The nearest standing thing in the lane: how far off it is, how far
    /// right of the middle of the lane, and how far it reaches to each side,
    /// in metres.
    round: Option<(f64, f64, f64)>,
    /// Everything near the road ahead, as how far ahead it is and how far
    /// right of the middle of the lane, in metres.
    around: Vec<(f64, f64)>,
    /// Cars that come the other way, as how far right of the middle of the
    /// lane each is, in metres.
    coming: Vec<f64>,
    /// Whether something parked is among what stands in the lane.
    parked_ahead: bool,
    /// How near its line something else may be, to the side, for that side to
    /// count as not clear, in metres.
    clear_m: f64,
    /// What is right beside the car.
    beside: Beside,
}

impl TrafficCar {
    /// Whether it is off the road, at a pump or between its bay and the road, and does not
    /// follow its lane.
    fn is_off_the_lanes(&self) -> bool {
        self.is_at_the_pumps() || self.is_in_a_yard()
    }

    /// Moves for `dt` seconds across the road towards where it is `wanted_m`
    /// metres right of the middle of its lane. It waits while somebody or
    /// something is right beside it on that side.
    fn move_across(&mut self, wanted_m: f64, beside: Beside, dt: f64) {
        let left_m = wanted_m - self.aside_m;
        let step_m = left_m.clamp(-ACROSS_M_S * dt, ACROSS_M_S * dt);
        self.aside_m += beside.lets_go_m(step_m);
        let still_m = beside.lets_go_m(wanted_m - self.aside_m);
        self.lean_rad = still_m.clamp(-1.0, 1.0) * ACROSS_LEAN_RAD;
    }

    /// Pulls out round what stands in the lane, or back in beyond it.
    ///
    /// A driver pulls out round something parked as they come up to it. One
    /// held up by anything else that is standing, such as a person, waits a
    /// while first. Both pull back in beyond it.
    fn go_round(&mut self, seen: &Standing, keeps_m: f64, dt: f64, watch: &mut TrafficWatch) {
        // Where the driver goes to pass it on a side.
        let to = |side: f64| {
            seen.round.map_or(keeps_m, |(_, in_lane, reach)| {
                way_past_m(in_lane, side, reach)
            })
        };
        if (self.held_s >= PATIENCE_S || seen.parked_ahead)
            && !self.rounding
            && self.passing.is_none()
        {
            // Away from the side the thing is on, or on the other side if
            // something else is in the way there. With both sides taken the
            // driver waits for one to clear.
            let side = seen.round.and_then(|(_, in_lane, reach)| {
                let away = if in_lane >= 0.0 { -1.0 } else { 1.0 };
                let clear = |side: f64| {
                    let wanted = way_past_m(in_lane, side, reach);
                    !seen.around.iter().any(|(_, beside)| {
                        (beside - in_lane).abs() >= IN_THE_WAY_M
                            && (beside - wanted).abs() < seen.clear_m
                    }) && !seen
                        .coming
                        .iter()
                        .any(|other| (other - wanted).abs() < seen.clear_m)
                };
                [away, -away].into_iter().find(|side| clear(*side))
            });
            if let Some(side) = side {
                self.rounding = true;
                self.round_side = side;
                watch.waited += u32::from(self.held_s >= PATIENCE_S);
                self.held_s = held_from_s(self.aside_m, to(side));
            }
        }
        if self.rounding && self.held_s >= PATIENCE_S {
            // Held up again on the way round: the other side is tried.
            self.round_side = -self.round_side;
            self.held_s = held_from_s(self.aside_m, to(self.round_side));
        }
        if self.rounding {
            let wanted = to(self.round_side);
            self.move_across(wanted, seen.beside, dt);
            if seen.round.is_none() && self.aside_m == keeps_m {
                self.rounding = false;
                self.held_s = 0.0;
                watch.rounded += 1;
            }
        }
    }
}

/// A seed for what is made up in a tile: the same for everyone.
pub(super) fn tile_seed(tile: TileId) -> u64 {
    (u64::from(tile.level) << 56)
        ^ (u64::from(tile.x) << 28)
        ^ u64::from(tile.y)
        ^ 0x0074_7261_6666_6963
}

/// What is to be put out on a lane.
struct PutOut {
    id: u64,
    /// The place on a lane it is from: a tile, a lane and a slot.
    home: (TileId, usize, usize),
    ride: Ride,
    shape: CarShape,
    /// The size of whoever rides it, in metres.
    person_m: Vec3,
}

/// What something that drives looks like.
fn look_of(ride: Ride, id: u64, shape: CarShape) -> Appearance {
    Appearance::Figure {
        kind: match ride {
            Ride::Car | Ride::Cab => StandIn::Car,
            Ride::Bus => StandIn::Bus,
            Ride::GarbageTruck => StandIn::GarbageTruck,
            Ride::Sweeper => StandIn::Sweeper,
            Ride::IceCreamTruck => StandIn::IceCreamTruck,
            Ride::Motorcycle | Ride::Bicycle => StandIn::Bike,
            Ride::Ambulance => StandIn::Ambulance,
            Ride::PoliceCar => StandIn::PoliceCar,
            Ride::FireEngine => StandIn::FireEngine,
        },
        size: if ride == Ride::Cab {
            drawn_size(shape.size, ride.paint(id))
        } else {
            shape.size
        },
        color: ride.paint(id),
        ground_drop: shape.ground_drop,
        dents: ow_session::Dents::NONE,
    }
}

/// Puts a car or whatever else drives out on `lane`: so far along its line, in
/// metres, at a place and with a heading, in radians. One that `stands` somewhere already is
/// not put into the world again.
fn put_out(
    what: PutOut,
    lane: &Lane,
    (along_m, at, heading_rad): (f64, Geodetic, f64),
    rules: &TrafficRules,
    stands: Option<(Entity, Option<BodyId>)>,
    world: &mut World,
    physics: &mut dyn PhysicsPort,
) -> TrafficCar {
    let PutOut {
        id,
        home,
        ride,
        shape,
        person_m,
    } = what;
    let keeps_m = ride.keeps_m(lane);
    let at = moved_aside(at, heading_rad, keeps_m);
    let transform = car_transform(stood_on(at, shape.ground_drop), heading_rad, 0.0);
    let (stands, body) = stands.map_or((None, None), |(entity, body)| (Some(entity), body));
    let body = match body {
        None if physics.capabilities().collisions => {
            car_body(physics, transform, shape.size, shape.ground_drop)
        }
        body => body,
    };
    let entity =
        stands.unwrap_or_else(|| spawn_replicated(world, transform, look_of(ride, id, shape)).0);
    let rider = Rider::on(ride, id, shape, person_m, &transform, world);
    let mut rng = SeededRng::new(id);
    TrafficCar {
        owed_s: 0.0,
        id,
        kind: ride.car_kind(id),
        tile: home.0,
        lane: home.1,
        home,
        driver: Driver {
            along_m,
            forward: lane.forward,
            // Already under way, as a car met on the road is.
            speed_m_s: (lane.class.speed_m_s() * 0.7).min(ride.fastest_m_s(rules)),
            manner: Manner::draw(&mut rng, rules),
        },
        place: at,
        heading_rad,
        lanes_driven: 0,
        next: None,
        from: None,
        slowed_s: 0.0,
        turn: None,
        came_by: None,
        waited_s: 0.0,
        let_go: false,
        has_queued: false,
        has_no_room: false,
        goes: None,
        waits_at_m: None,
        shut_in_s: 0.0,
        entity,
        body,
        half_m: (f64::from(shape.size.x) * 0.5, f64::from(shape.size.z) * 0.5),
        ground_drop: shape.ground_drop,
        ride,
        bus: (ride.has_stops() || ride == Ride::Car).then(BusRun::default),
        line: None,
        parks: None,
        fills: None,
        bay: None,
        yard: None,
        energy: 1.0,
        beside: Vec::new(),
        looked_on: None,
        errand: None,
        makes_way_s: 0.0,
        rider,
        health: 1.0,
        blows: [0.0; 4],
        fixings: None,
        journey: None,
        stuck_s: 0.0,
        halted_s: 0.0,
        is_flat: false,
        is_broken: false,
        wreck_s: None,
        held_s: 0.0,
        rounding: false,
        lets_by: false,
        faced_s: 0.0,
        backs: false,
        passing: None,
        round_side: 1.0,
        aside_m: keeps_m,
        lean_rad: 0.0,
        slope_rad: 0.0,
        leans_rad: (0.0, 0.0),
        roll_rad: 0.0,
        keeps_off: false,
        lies: ((0.0, 0.0), 0.0),
        across_rad: 0.0,
    }
}

impl Traffic {
    /// The cars within sight of any of `viewers`, given in Earth-centred
    /// metres.
    pub(super) fn entities_near<'a>(
        &'a self,
        viewers: &'a [DVec3],
    ) -> impl Iterator<Item = Entity> + 'a {
        self.cars
            .iter()
            .filter(|car| {
                let at = car.place.to_ecef();
                viewers
                    .iter()
                    .any(|eye| eye.distance(at) <= VANISH_BEYOND_M)
            })
            .flat_map(|car| {
                let rider = car.rider.iter().flat_map(Rider::entities);
                let beside = car.beside.iter().copied();
                std::iter::once(car.entity).chain(rider).chain(beside)
            })
            .chain(self.standing_near(viewers, VANISH_BEYOND_M))
    }

    pub(super) fn new(
        rules: TrafficRules,
        emergency: EmergencyRules,
        collection: CollectionRules,
        ice_cream: IceCreamRules,
        schools: SchoolRules,
        refuel: RefuelRules,
        bus_lines: Vec<BusLine>,
    ) -> Self {
        Self {
            rules,
            bus_lines,
            called: lines::Called::default(),
            corners: BTreeMap::new(),
            refuel,
            pumps: pumps::Stations::default(),
            pump_watch: RefuelWatch::default(),
            collection,
            collecting: BTreeSet::new(),
            sweeping: BTreeSet::new(),
            ice_cream,
            sells_ice_cream: false,
            is_weekend: false,
            schools,
            school_run: false,
            galas: galas::Galas::default(),
            school_hour: None,
            fills_since_roads: 0,
            waiting: Vec::new(),
            buying: Vec::new(),
            emergency,
            called_out: Vec::new(),
            stations: Vec::new(),
            standing: Vec::new(),
            bays: Vec::new(),
            bay_doors: BTreeMap::new(),
            lanes: BTreeMap::new(),
            cars: Vec::new(),
            lights: BTreeMap::new(),
            signals: Signals::default(),
            dark: Dark::default(),
            directed: Vec::new(),
            turns: Turns::default(),
            settled: BTreeSet::new(),
            pace: 1.0,
            patrol_share: 0.0,
            journeys: journeys::Journeys::default(),
            closed: Vec::new(),
            shut: BTreeSet::new(),
            shut_by: Vec::new(),
            cordons: BTreeMap::new(),
            gaps: Vec::new(),
            salt: 0,
            since_filled: FILL_EVERY_TICKS,
            since_parked: 0,
            set_off_in_s: 0.0,
            left: 0,
            touching: BTreeSet::new(),
            watch: TrafficWatch::default(),
            last_struck: None,
        }
    }

    /// The bodies of its cars, for those near enough to have one.
    /// Where the middle of every car is, which way it faces, in radians from
    /// north, and half its length, in metres.
    pub(super) fn places(&self) -> impl Iterator<Item = (u64, Geodetic, f64, f64)> + '_ {
        self.cars
            .iter()
            .map(|car| (car.id, car.place, car.heading_rad, car.half_m.1))
    }

    pub(super) fn bodies(&self) -> impl Iterator<Item = BodyId> {
        self.cars.iter().filter_map(|car| car.body)
    }

    /// What its drivers may be heard by.
    pub(super) fn heard(&self) -> impl Iterator<Item = super::noise::HeardCar> {
        // Nobody honks from a bicycle.
        let heard = self.cars.iter().filter(|car| car.ride != Ride::Bicycle);
        heard.map(|car| super::noise::HeardCar {
            id: car.id,
            place: car.place,
            is_bus: car.ride.has_stops(),
            at_stop: car.at_stop(),
            held_s: car.held_s,
        })
    }

    /// How many cars are out.
    /// Lets down the tyres of everything `is_over` says a wheel of is over
    /// spikes, given where the wheel touches the road, in Earth-centred
    /// metres, and how fast it goes. Returns where they were.
    pub(super) fn let_tyres_down(&mut self, is_over: impl Fn(DVec3, f64) -> bool) -> Vec<DVec3> {
        let mut over = Vec::new();
        // The police know where theirs lie.
        let minds = |car: &&mut TrafficCar| !car.is_flat && car.ride != Ride::PoliceCar;
        for car in self.cars.iter_mut().filter(minds) {
            let frame = LocalFrame::at(car.place);
            let (sin, cos) = car.heading_rad.sin_cos();
            // Half way out to the sides and to the ends or beyond, where
            // wheels are.
            let is_hit = WHEELS_AT.iter().any(|(right, on)| {
                let (right_m, on_m) = (right * car.half_m.0, on * car.half_m.1);
                let (east, north) = (cos * right_m + sin * on_m, cos * on_m - sin * right_m);
                let wheel = frame.to_world(DVec3::new(east, 0.0, -north));
                is_over(wheel, car.driver.speed_m_s)
            });
            if is_hit {
                car.is_flat = true;
                over.push(frame.origin);
            }
        }
        over
    }

    pub(super) fn count(&self) -> usize {
        self.cars.len()
    }

    /// Where each car is, how it is headed in radians and how fast it is
    /// going in metres per second.
    pub(super) fn cars(&self) -> Vec<(Geodetic, f64, f64)> {
        self.cars
            .iter()
            .map(|car| (car.place, car.heading_rad, car.driver.speed_m_s))
            .collect()
    }

    /// Splits the roads of a tile that has just arrived into lanes.
    fn roads_arrive(&mut self, tile: &BuiltTile, worked: &BuiltWork) {
        let tile_seed = tile_seed(tile.id) ^ self.salt;
        let every = self.rules.car_every_m.max(10.0);
        let mut lanes = Vec::new();
        let mut lights = Vec::new();
        let stops = stops_of(tile);
        let has_left_lanes = self.rules.left_lanes > 0.5;
        for (number, road) in tile.roads.iter().enumerate() {
            let Some(class) = class_of(road.kind) else {
                continue;
            };
            let Some(first) = road.points.first() else {
                continue;
            };
            let frame = LocalFrame::at(Geodetic::from_degrees(
                first.point.latitude_deg,
                first.point.longitude_deg,
                0.0,
            ));
            let line: Vec<(f64, f64)> = road
                .points
                .iter()
                .map(|point| {
                    let local = frame.to_local(
                        Geodetic::from_degrees(
                            point.point.latitude_deg,
                            point.point.longitude_deg,
                            0.0,
                        )
                        .to_ecef(),
                    );
                    (local.x, -local.z)
                })
                .collect();
            let length_m = length_of(&line);
            let width = f64::from(road.width_m);
            let two_way = width >= TWO_WAY_FROM_M && !road.goes_one_way();
            for forward in [true, false] {
                if (forward || two_way)
                    && let Some(stop) = stops.get(&(number, forward))
                {
                    lights.extend(light_for(stop, &frame, &line, length_m, forward, width));
                }
            }
            let shortest_m = if road.round.is_some() {
                SHORTEST_OF_RING_M
            } else if road.goes_one_way() {
                SHORTEST_ONE_WAY_M
            } else {
                SHORTEST_LANE_M
            };
            if length_m < shortest_m {
                continue;
            }
            let of = if two_way || road.goes_one_way() {
                road.lanes_each_way()
            } else {
                1
            };
            let heights: Vec<f64> = road
                .points
                .iter()
                .map(|point| f64::from(point.height_m))
                .collect();
            let directions: &[bool] = if two_way { &[true, false] } else { &[true] };
            let ways = directions.iter().enumerate();
            for ((way, &forward), index) in ways.flat_map(|way| (0..of).map(move |i| (way, i))) {
                let side_m = if two_way {
                    width * 0.5 * (index as f64 + 0.5) / of as f64
                } else {
                    // The lanes of a one-way road are counted from its left.
                    width * ((index as f64 + 0.5) / of as f64 - 0.5)
                };
                let half_wide_m = width * if two_way { 0.25 } else { 0.5 } / of as f64;
                let world = |along: f64| {
                    place_on(&line, along, forward, side_m)
                        .map(|((east, north), _)| frame.to_world(DVec3::new(east, 0.0, -north)))
                };
                let middle = |along: f64| {
                    place_on(&line, along, forward, 0.0)
                        .map(|((east, north), _)| frame.to_world(DVec3::new(east, 0.0, -north)))
                };
                let (entry, exit) = if forward {
                    (0.0, length_m)
                } else {
                    (length_m, 0.0)
                };
                let step = if forward { 1.0 } else { -1.0 };
                let stop = stops.get(&(number, forward)).copied();
                let back_m = |stop: Option<Stop>| {
                    stop.map_or(0.0, |stop| stop.back_m.min(length_m * LINE_BACK_SHARE))
                };
                let behind = stops.get(&(number, !forward)).copied();
                let start_back_m = back_m(behind);
                let left = |stop: Option<Stop>| {
                    (stop.filter(|_| has_left_lanes)).map_or(LeftLane::Shared, |stop| stop.left)
                };
                let pocket = |stop: Option<Stop>| match left(stop) {
                    LeftLane::Middle(pocket) => Some(pocket),
                    _ => None,
                };
                let (Some(start), Some(end), Some(after)) =
                    (world(entry), world(exit), world(entry + step))
                else {
                    continue;
                };
                let mut rng = SeededRng::new(tile_seed).fork((number * 2 + way) as u64 + 1);
                if index > 0 {
                    rng = rng.fork(index as u64);
                }
                // A street has as many cars whether it has one lane or more.
                // A motorway has them in every lane.
                let every = match class {
                    RoadClass::Motorway => every * MOTORWAY_SPACING,
                    _ => every * of as f64,
                };
                let places = (length_m / every).floor() as usize;
                let slots = (0..places)
                    .filter_map(|place| {
                        let id = rng.next_u64();
                        let along_m = (place as f64 + rng.next_f64()) * every;
                        let off_below = rng.next_f64();
                        Some(Slot {
                            id,
                            along_m,
                            home: world(along_m)?,
                            off_below,
                            out: false,
                            ride: Ride::at_place(id, class, &self.rules),
                        })
                    })
                    .collect();
                lanes.push(Lane {
                    frame,
                    line: line.clone(),
                    length_m,
                    side_m,
                    half_wide_m,
                    road: number,
                    index,
                    of,
                    heights: heights.clone(),
                    class,
                    forward,
                    start,
                    end,
                    start_direction: (after - start).normalize_or(DVec3::X),
                    stop,
                    start_back_m,
                    end_back_m: back_m(stop),
                    slots,
                    bus_stops: Vec::new(),
                    serves: lines::served_by(&self.bus_lines, class, start, end),
                    bins_m: Vec::new(),
                    ice_cream_m: Vec::new(),
                    school: None,
                    is_near_school: false,
                    gala: None,
                    begins: middle(entry).unwrap_or(start),
                    ends: middle(exit).unwrap_or(end),
                    ring: road.round.as_ref().map(Ring::of),
                    pocket_ahead: pocket(stop),
                    pocket_behind: pocket(behind),
                    is_for_lefts: index == 0 && left(stop) == LeftLane::First,
                    surface: surface::Surface::of(
                        (number, road),
                        length_m,
                        (forward, side_m, half_wide_m),
                        &worked.potholes,
                    ),
                });
            }
        }
        let stops_per_bus = self.rules.stops_per_bus;
        buses::add_stops(&worked.bus_stops, &mut lanes, stops_per_bus, tile_seed);
        collection::add_bins(&worked.bins, &mut lanes, tile_seed);
        sweeping::add_rounds(&mut lanes, tile_seed);
        ice_cream::add_rounds(&mut lanes, tile_seed);
        schools::add_gates(tile, &mut lanes, &self.schools, tile_seed);
        galas::add_halls(&mut lanes, &self.galas, tile_seed);
        self.lanes.insert(tile.id, lanes);
        self.corners.insert(tile.id, lines::corners_of(tile));
        self.lights.insert(tile.id, lights);
    }

    fn remove(car: &mut TrafficCar, world: &mut World, physics: &mut dyn PhysicsPort) {
        if let Some(rider) = car.rider.take() {
            rider.vanish(physics, world);
        }
        for entity in car.beside.drain(..) {
            world.despawn(entity);
        }
        world.despawn(car.entity);
        if let Some(body) = car.body {
            let _ = physics.remove_body(body);
        }
    }

    /// Takes one car out of the world. Returns whether it was there.
    fn take_out(&mut self, id: u64, world: &mut World, physics: &mut dyn PhysicsPort) -> bool {
        let Some(at) = self.cars.iter().position(|car| car.id == id) else {
            return false;
        };
        let mut car = self.cars.remove(at);
        Self::remove(&mut car, world, physics);
        self.frees_place_of(&car);
        true
    }

    /// Notes the lanes of tiles that have arrived and takes away the cars
    /// of tiles that have gone. Returns whether anything changed.
    fn settle(
        &mut self,
        ground: &GroundTiles,
        world: &mut World,
        physics: &mut dyn PhysicsPort,
    ) -> bool {
        let here: BTreeSet<TileId> = ground.built_tiles().map(|tile| tile.id).collect();
        if here == self.settled {
            return false;
        }
        let gone: Vec<TileId> = self.settled.difference(&here).copied().collect();
        self.cars.retain_mut(|car| {
            let leaves = gone.contains(&car.tile);
            if leaves {
                Self::remove(car, world, physics);
            }
            !leaves
        });
        for tile in &gone {
            self.lanes.remove(tile);
            self.corners.remove(tile);
            self.lights_go(*tile, world, physics);
        }
        self.clear_stations_without_roads(world, physics);
        self.forget_bays_without_roads(world, physics);
        for (tile, worked) in ground.built_worked() {
            if !self.settled.contains(&tile.id) {
                // Lanes go on over what is down: nobody is let onto them.
                self.roads_arrive(&tile.with_bridges_whole(), worked);
                self.fills_since_roads = 0;
            }
        }
        self.see_stations(ground);
        self.journeys.learn(&self.lanes, self.salt);
        self.find_shut_lanes();
        self.since_filled = FILL_EVERY_TICKS;
        self.settled = here;
        true
    }

    /// Puts cars out on the lanes near `players` and takes away those far
    /// from all of them, so that `share` of the places on the busiest
    /// roads are filled.
    fn fill(
        &mut self,
        players: &[DVec3],
        ceded: &[ServerArea],
        share: f64,
        shapes: &Shapes,
        world: &mut World,
        physics: &mut dyn PhysicsPort,
    ) {
        let nearest = |at: DVec3| {
            players
                .iter()
                .map(|player| player.distance(at))
                .fold(f64::MAX, f64::min)
        };
        self.fills_since_roads = self.fills_since_roads.saturating_add(1);
        let has_every_road = self.fills_since_roads > ICE_CREAM_AFTER_FILLS;
        let more_for_schools = (self.more_for_schools(), self.more_for_galas());
        let directed_at = self.directed_at();
        let lanes = &mut self.lanes;
        let collecting = &self.collecting;
        let sweeping = &self.sweeping;
        let sells_ice_cream = self.sells_ice_cream;
        let is_weekend = self.is_weekend;
        let more = more_for_schools;
        self.cars.retain_mut(|car| {
            let away = nearest(car.place.to_ecef());
            let slot = lanes
                .get_mut(&car.home.0)
                .and_then(|list| list.get_mut(car.home.1))
                .map(|lane| {
                    let off_below = lane.slots.get(car.home.2).map(|slot| slot.off_below);
                    let is_out = off_below.is_some_and(|it| {
                        lane.is_out(it, lane.share_near(&directed_at, share), more)
                    });
                    (is_out, lane.slots.get_mut(car.home.2))
                });
            let wanted = slot.as_ref().is_some_and(|(is_out, slot)| {
                slot.as_ref().is_some_and(|slot| match slot.ride {
                    Ride::GarbageTruck => collecting.contains(&car.home.0),
                    Ride::Sweeper => sweeping.contains(&car.home.0),
                    Ride::IceCreamTruck => sells_ice_cream,
                    Ride::Car if is_weekend && rests_at_weekends(slot.id) => false,
                    _ => *is_out,
                })
            });
            let ours = slot
                .as_ref()
                .and_then(|(_, slot)| slot.as_ref())
                .is_none_or(|slot| !PlayServer::is_ceded(ceded, slot.home));
            let stays = ours
                && (car.is_wanted()
                    || ((car.is_sent_for()
                        || car.is_from_the_kerb()
                        || car.is_off_the_lanes()
                        || car.is_homing())
                        && away <= VANISH_BEYOND_M)
                    || (away <= VANISH_BEYOND_M && (wanted || away <= PARK_BEYOND_M)));
            if !stays {
                Self::remove(car, world, physics);
                if let Some((_, Some(slot))) = slot {
                    slot.out = false;
                }
            }
            stays
        });
        if players.is_empty() {
            return;
        }
        // The places cars may appear at are kept at height 0, so where the
        // cars are is set against them there: on high ground the height
        // alone would count as room enough.
        // Each with the lane it is in.
        let mut taken: Vec<(DVec3, (TileId, usize))> = self
            .cars
            .iter()
            .map(|car| {
                let level = Geodetic::new(car.place.latitude_rad, car.place.longitude_rad, 0.0);
                (level.to_ecef(), (car.tile, car.lane))
            })
            .collect();
        let bus = buses::shape(shapes.car.ground_drop);
        let garbage_truck = collection::shape(shapes.car.ground_drop);
        let mut trucks = collection::places(&self.cars);
        let sweeper = sweeping::shape(shapes.car.ground_drop);
        let mut sweepers = sweeping::places(&self.cars);
        let ice_cream_truck = ice_cream::shape(shapes.car.ground_drop);
        let next_truck = (has_every_road && sells_ice_cream)
            .then(|| ice_cream::next_out(&self.ice_cream, &self.cars, lanes, players))
            .flatten();
        let room = f64::from(shapes.car.size.z) * 2.0;
        for (tile, list) in lanes.iter_mut() {
            for (number, lane) in list.iter_mut().enumerate() {
                let near_share = lane.share_near(&directed_at, share);
                let in_lane_m = match lane.class {
                    RoadClass::Motorway => lane.class.speed_m_s() * APPEAR_HEADWAY_S,
                    _ => room,
                };
                for place in 0..lane.slots.len() {
                    let Some(slot) = lane.slots.get(place) else {
                        continue;
                    };
                    let away = nearest(slot.home);
                    let shape = match slot.ride {
                        Ride::Car => shapes.of_car(slot.id),
                        Ride::Bus => bus,
                        Ride::GarbageTruck => garbage_truck,
                        Ride::Sweeper => sweeper,
                        Ride::IceCreamTruck => ice_cream_truck,
                        Ride::Motorcycle => shapes.motorcycle,
                        Ride::Bicycle => shapes.bicycle,
                        // None waits at a place on a lane.
                        Ride::Ambulance | Ride::PoliceCar | Ride::FireEngine | Ride::Cab => {
                            continue;
                        }
                    };
                    let room = room.max(f64::from(shape.size.z) * 1.5);
                    let is_wanted = match slot.ride {
                        Ride::GarbageTruck => {
                            collecting.contains(tile)
                                && Self::has_room_for_truck(&self.collection, &trucks, slot.home)
                        }
                        Ride::Sweeper => {
                            let apart_m = self.collection.sweepers_apart_m;
                            let is_far = |at: &DVec3| at.distance(slot.home) > apart_m;
                            sweeping.contains(tile) && sweepers.iter().all(is_far)
                        }
                        Ride::IceCreamTruck => next_truck == Some((*tile, number, place)),
                        Ride::Car if is_weekend && rests_at_weekends(slot.id) => false,
                        _ => lane.is_out(slot.off_below, near_share, more),
                    };
                    if slot.out
                        || !is_wanted
                        || away > APPEAR_WITHIN_M
                        || away < NOT_WITHIN_M
                        || taken.iter().any(|(other, in_lane)| {
                            let away_m = other.distance(slot.home);
                            away_m < room || (away_m < in_lane_m && *in_lane == (*tile, number))
                        })
                        || PlayServer::is_ceded(ceded, slot.home)
                        || self.shut.contains(&(*tile, number))
                        || Self::is_closed(&self.closed, lane, (*tile, number), slot.along_m)
                    {
                        continue;
                    }
                    let (id, along_m) = (slot.id, slot.along_m);
                    let ride = match slot.ride {
                        Ride::Car if patrol::is_on_patrol(id, self.patrol_share) => Ride::PoliceCar,
                        ride => ride,
                    };
                    let shape = match ride {
                        Ride::PoliceCar => shapes.car,
                        _ => shape,
                    };
                    let home = slot.home;
                    let Some((at, heading_rad)) = lane.place(along_m, lane.height_m(along_m))
                    else {
                        continue;
                    };
                    let mut car = put_out(
                        PutOut {
                            id,
                            home: (*tile, number, place),
                            ride,
                            shape,
                            person_m: shapes.person,
                        },
                        lane,
                        (along_m, at, heading_rad),
                        &self.rules,
                        None,
                        world,
                        physics,
                    );
                    car.energy = self.refuel.begins_with(id);
                    if let Some(slot) = lane.slots.get_mut(place) {
                        slot.out = true;
                    }
                    taken.push((home, (*tile, number)));
                    if ride == Ride::Bus {
                        car.take_line(&lane.serves, &self.bus_lines, world);
                    }
                    if ride == Ride::GarbageTruck {
                        trucks.push(home);
                    }
                    if ride == Ride::Sweeper {
                        sweepers.push(home);
                        let goes_m_s = self.collection.sweeper_m_s.max(0.5);
                        car.driver.speed_m_s = car.driver.speed_m_s.min(goes_m_s);
                    }
                    if ride == Ride::IceCreamTruck {
                        let goes_m_s = self.ice_cream.goes_m_s.max(1.0);
                        car.driver.speed_m_s = car.driver.speed_m_s.min(goes_m_s);
                    }
                    self.cars.push(car);
                }
            }
        }
    }

    /// The lane a car carries on along from the end of the one it is on:
    /// one that starts near there and does not double straight back,
    /// chosen by the car's own number so that it is the same every run.
    /// At a dead end the car turns round onto the same road's other lane.
    ///
    /// Nobody but a crew drives into a street that is shut, unless there is no other way at
    /// all.
    fn next_lane(&self, car: &TrafficCar) -> Option<(TileId, usize)> {
        if car.errand.is_some() {
            return self.next_lane_but(car, &BTreeSet::new());
        }
        self.next_lane_but(car, &self.shut).or_else(|| {
            (!self.shut.is_empty()).then(|| self.next_lane_but(car, &BTreeSet::new()))?
        })
    }

    /// The same, where nobody drives into some lanes.
    fn next_lane_but(
        &self,
        car: &TrafficCar,
        shut: &BTreeSet<(TileId, usize)>,
    ) -> Option<(TileId, usize)> {
        let lane = self.lanes.get(&car.tile)?.get(car.lane)?;
        let facing = {
            let frame = LocalFrame::at(car.place);
            frame.to_world(DVec3::new(
                car.heading_rad.sin(),
                0.0,
                -car.heading_rad.cos(),
            )) - frame.origin
        };
        let right = facing
            .cross(LocalFrame::at(car.place).up)
            .normalize_or(DVec3::ZERO);
        // The roads that lead on, each with its lanes from the middle out
        // and which way a driver turns to take it.
        let mut onward: Vec<(TileId, Vec<usize>, Way)> = Vec::new();
        // Buses and bicycles stay by the edge of the road.
        let keeps_out = car.ride.has_stops() || car.ride == Ride::Bicycle;
        let mut back: Option<(TileId, usize)> = None;
        for (tile, number) in self.journeys.after((car.tile, car.lane)).iter().copied() {
            let Some(list) = self.lanes.get(&tile) else {
                continue;
            };
            let Some(other) = list.get(number) else {
                continue;
            };
            if shut.contains(&(tile, number))
                || (car.ride == Ride::Bicycle && other.class == RoadClass::Motorway)
            {
                continue;
            }
            let goes_round = lane.ring.is_none() && other.ring.is_some();
            if goes_round || other.start_direction.dot(facing) > -0.5 {
                let beside = onward.last_mut().filter(|(at, numbers, _)| {
                    *at == tile
                        && numbers
                            .last()
                            .and_then(|last| list.get(*last))
                            .is_some_and(|last| last.is_beside(other))
                });
                match beside {
                    Some((_, numbers, _)) => numbers.push(number),
                    None => {
                        let turned = other
                            .start_direction
                            .dot(right)
                            .atan2(other.start_direction.dot(facing));
                        onward.push((tile, vec![number], Way::of(turned)));
                    }
                }
            } else if back.is_none() || (keeps_out && other.index + 1 == other.of) {
                // By the edge, where the stops are.
                back = Some((tile, number));
            }
        }
        let leads_on = onward.iter().flat_map(|(tile, numbers, _)| {
            let tile = *tile;
            numbers.iter().map(move |number| (tile, *number))
        });
        if let Some(way) = car.way_there(leads_on.clone()) {
            return Some(way);
        }
        if let Some(way) = self.way_along_line(car, leads_on) {
            return Some(way);
        }
        if onward.is_empty() {
            return back;
        }
        // Where there are lanes to choose from, only the one by the middle
        // of the road turns left and only the one by its edge turns right.
        let outermost = lane.index + 1 == lane.of;
        if onward.iter().any(|(_, _, way)| lane.may_turn(*way)) {
            onward.retain(|(_, _, way)| lane.may_turn(*way));
        }
        // A bus keeps to the roads that have stops, and goes straight on along
        // them where it can.
        if car.ride.has_stops() {
            buses::keep_to_route(car.ride, &mut onward, |tile, number| {
                self.lanes.get(&tile).and_then(|list| list.get(number))
            });
        }
        // A ramp leaves a motorway from the lane by its edge.
        if lane.class == RoadClass::Motorway
            && lane.of > 1
            && !outermost
            && onward.iter().any(|(_, numbers, _)| numbers.len() > 1)
        {
            onward.retain(|(_, numbers, _)| numbers.len() > 1);
        }
        // Whoever brings somebody to school turns to where it is.
        let to_school = onward.iter().find_map(|(tile, numbers, _)| {
            let number = *numbers.last()?;
            let lane = self.lanes.get(tile)?.get(number)?;
            self.leads_to_school(car, lane).then_some((*tile, number))
        });
        if to_school.is_some() {
            return to_school;
        }
        // Somebody is there to let them through.
        if car.ride == Ride::Car {
            let ways = onward.iter().flat_map(|(tile, numbers, _)| {
                let tile = *tile;
                numbers.iter().map(move |number| (tile, *number))
            });
            if let Some(key) = self.to_directed(ways) {
                return Some(key);
            }
        }
        // Whoever is low on fuel turns to where there is some.
        if outermost && car.ride == Ride::Car && self.refuel.is_low(car.energy) {
            let ways = onward.iter().flat_map(|(tile, numbers, _)| {
                let tile = *tile;
                numbers.iter().map(move |number| (tile, *number))
            });
            let mut to_pumps = ways.filter(|key| !car.kind.is_electric() && self.has_pumps(*key));
            if let Some(key) = to_pumps.next() {
                return Some(key);
            }
        }
        let mut rng = SeededRng::new(car.id).fork(car.lanes_driven);
        let roads = onward.iter();
        let roads = roads.map(|(tile, numbers, way)| (*tile, numbers.as_slice(), *way));
        let taken = self
            .way_on_journey(car, roads)
            .unwrap_or_else(|| rng.index(onward.len()));
        let (tile, numbers, way) = onward.get(taken)?;
        let last = numbers.len() - 1;
        let which = match way {
            _ if lane.of == 1 && lane.class == RoadClass::Motorway => last,
            _ if keeps_out => last,
            _ if lane.of == 1 && *way == Way::On => rng.index(numbers.len()),
            Way::Left if lane.of == 1 => 0,
            _ if outermost => last,
            _ => lane.index.min(last),
        };
        numbers.get(which).map(|number| (*tile, *number))
    }

    /// How near the end of a lane its cars and those of another that leads
    /// into the same one settle who goes first, in metres.
    fn merges_within_m(&self, tile: TileId, lane: usize) -> f64 {
        match self.lanes.get(&tile).and_then(|list| list.get(lane)) {
            Some(lane) if lane.class == RoadClass::Motorway => MERGES_AT_SPEED_M,
            _ => MERGES_WITHIN_M,
        }
    }

    /// The cars that are about to go on into another lane or are on the way
    /// into one.
    fn merging(&self) -> Vec<Merging> {
        self.cars
            .iter()
            .filter(|car| car.wreck_s.is_none() && car.halted_s <= 0.0)
            .filter_map(|car| {
                let here = (car.tile, car.lane);
                let (from, to, left_m) = if car.turn.is_some() {
                    (car.from?, here, f64::NEG_INFINITY)
                } else {
                    let lane = self.lanes.get(&car.tile)?.get(car.lane)?;
                    (here, car.next?, lane.left_m(car.driver.along_m))
                };
                (left_m < self.merges_within_m(car.tile, car.lane)).then_some(Merging {
                    id: car.id,
                    from,
                    to,
                    left_m,
                    turns_back: self.turns_back(from, to),
                })
            })
            .collect()
    }

    /// Whether the lane `to` leads back along the road that the lane `from` is of.
    fn turns_back(&self, from: (TileId, usize), to: (TileId, usize)) -> bool {
        let lane = |(tile, number): (TileId, usize)| self.lanes.get(&tile)?.get(number);
        from.0 == to.0
            && lane(from)
                .zip(lane(to))
                .is_some_and(|(from, to)| to.leads_back_from(from))
    }

    /// Drives every car for `dt` seconds. Cars stop for anything in
    /// `in_the_way` and slow for the weather.
    #[allow(clippy::too_many_arguments)]
    fn drive(
        &mut self,
        dt: f64,
        ground: &GroundTiles,
        world: &mut World,
        physics: &mut dyn PhysicsPort,
        in_the_way: &[InTheWay],
        skies: &Skies,
        shape: CarShape,
        seconds: f64,
        people: &dyn Fn() -> Vec<DVec3>,
        (fuel, person_m): (&FuelRules, Vec3),
    ) {
        // What is in the way, and whether it is parked: left standing
        // with nobody in it, which a driver goes round without stopping.
        let others: Vec<(DVec3, &InTheWay)> = in_the_way
            .iter()
            .map(|thing| (thing.place.to_ecef(), thing))
            .collect();
        let of_a_car_m = (f64::from(shape.size.x) * 0.5, f64::from(shape.size.z) * 0.5);
        let places: Vec<Placed> = self
            .cars
            .iter()
            .map(|car| {
                let signals = self.signals_to(car);
                Placed {
                    at: car.place.to_ecef(),
                    heading_rad: car.heading_rad,
                    speed_m_s: car.driver.speed_m_s,
                    stays: car.goes_nowhere() || car.waits_aside(),
                    to_right: signals == Some(Way::Right),
                    to_left: signals == Some(Way::Left),
                    id: car.id,
                    is_over: (self.lanes.get(&car.tile))
                        .and_then(|list| list.get(car.lane))
                        .is_some_and(|lane| car.is_over(lane)),
                    lets_by: car.lets_by,
                    backs: car.backs,
                    half_m: car.half_m,
                    room_m: car.wants_room_m(
                        self.lanes
                            .get(&car.tile)
                            .and_then(|list| list.get(car.lane)),
                    ),
                }
            })
            .collect();
        let sirens = self.sirens();
        // And where it is in the line of cars along its lane.
        let lined_up: Vec<LinedUp> = self
            .cars
            .iter()
            .map(|car| {
                let lane = self.lanes.get(&car.tile).and_then(|l| l.get(car.lane));
                LinedUp {
                    id: car.id,
                    lane: (car.tile, car.lane),
                    next: car.next,
                    turning: car.turn.is_some(),
                    gone_m: lane.map_or(0.0, |lane| lane.gone_m(car.driver.along_m)),
                    left_m: lane.map_or(0.0, |lane| lane.left_m(car.driver.along_m)),
                    speed_m_s: car.driver.speed_m_s,
                    stays: car.goes_nowhere(),
                    half_length_m: car.half_m.1,
                }
            })
            .collect();
        // Which of them are anywhere near each car, and which are on each lane or about to be.
        let sorted = Sorted::of(places.iter().map(|placed| placed.at));
        let cars_near = sorted.near_each(&sorted);
        let others_near = Sorted::of(others.iter().map(|(at, _)| *at)).near_each(&sorted);
        let mut on_lane: BTreeMap<(TileId, usize), Vec<usize>> = BTreeMap::new();
        for (number, held) in lined_up.iter().enumerate() {
            on_lane.entry(held.lane).or_default().push(number);
            if let Some(next) = held.next.filter(|next| *next != held.lane) {
                on_lane.entry(next).or_default().push(number);
            }
        }
        let on_lane = |lane: (TileId, usize)| on_lane.get(&lane).into_iter().flatten().copied();
        let backing = self.ways_in();
        let players: Vec<(DVec3, f64)> = in_the_way
            .iter()
            .filter(|thing| thing.driven)
            .map(|thing| (thing.place.to_ecef(), thing.speed_m_s))
            .collect();
        self.call_arrows(seconds, &players);
        let now = self.lights_at(seconds);
        // Where each car goes next, for those near the end of a lane that
        // do not know yet.
        for index in 0..self.cars.len() {
            let Some(car) = self.cars.get(index) else {
                continue;
            };
            let known = car
                .next
                .is_some_and(|(tile, _)| self.lanes.contains_key(&tile));
            let near = self
                .lanes
                .get(&car.tile)
                .and_then(|list| list.get(car.lane))
                .is_some_and(|lane| lane.left_m(car.driver.along_m) < NEXT_WITHIN_M);
            if known || !near || car.turn.is_some() {
                continue;
            }
            let to_line = self.back_to_line(car);
            if let Some((service, car)) = to_line.zip(self.cars.get_mut(index)) {
                car.line = Some(service);
            }
            self.sets_out_for(index);
            let Some(car) = self.cars.get(index) else {
                continue;
            };
            let next = self.next_lane(car);
            if let Some(car) = self.cars.get_mut(index) {
                car.next = next;
            }
        }
        let merging = self.merging();
        let mut junctions = Junctions::of(&self.cars, &self.lanes, &self.dark);
        junctions.directed.clone_from(&self.directed);
        let (mut at_line, mut let_go) = (0_usize, 0_u32);
        let mut finished: Vec<usize> = Vec::new();
        let mut towed: Vec<usize> = Vec::new();
        let cleared_s = self.rules.wreck_cleared_s.max(0.0);
        let potholes = self.rules.potholes.max(0.0);
        for index in 0..self.cars.len() {
            let turns = &self.turns;
            let place = places.get(index).map_or(DVec3::ZERO, |placed| placed.at);
            let its_turn = self
                .cars
                .get_mut(index)
                .and_then(|car| turns.take(car.id, place, dt, &mut car.owed_s));
            let Some(dt) = its_turn else {
                continue;
            };
            // A wreck stands until it is towed; a driver who has been
            // run into sits a while before driving on.
            if let Some(car) = self.cars.get_mut(index) {
                if let Some(stood) = car.wreck_s.as_mut() {
                    *stood += dt;
                    if *stood >= cleared_s {
                        towed.push(index);
                    }
                    continue;
                }
                if car.halted_s > 0.0 {
                    car.halted_s -= dt;
                    car.driver.speed_m_s = 0.0;
                    continue;
                }
                if car.is_riderless() {
                    car.driver.speed_m_s = 0.0;
                    continue;
                }
                if car.parks.is_some_and(|parks| parks.is_at_the_kerb()) || car.is_off_the_lanes() {
                    continue;
                }
            }
            let Some(car) = self.cars.get(index) else {
                continue;
            };
            let Some(lane) = self.lanes.get(&car.tile).and_then(|l| l.get(car.lane)) else {
                finished.push(index);
                continue;
            };
            let half_length = car.half_m.1;
            // What is ahead: seen from the car, with the car's own
            // direction as "ahead".
            let frame = LocalFrame::at(car.place);
            let facing = (car.heading_rad.sin(), car.heading_rad.cos());
            // How far ahead of the car and how far to its right a place is.
            // What is on a road above or below is nowhere near.
            let rise = car.slope_rad.tan();
            let is_level = |local: DVec3| {
                let ahead = local.x * facing.0 - local.z * facing.1;
                let room_m = LEVELS_APART_M + hypot(local.x, local.z) * LEVELS_APART_SHARE;
                (local.y - ahead * rise).abs() < room_m
            };
            let same_road = |at: DVec3| is_level(frame.to_local(at));
            // The same place is asked for many times one after another, so the last is kept.
            let asked: Cell<Option<(DVec3, (f64, f64))>> = Cell::new(None);
            let from_car = |at: DVec3| {
                if let Some((_, known)) = asked.get().filter(|(last, _)| *last == at) {
                    return known;
                }
                let local = frame.to_local(at);
                let (east, north) = (local.x, -local.z);
                let seen = if is_level(local) {
                    (
                        east * facing.0 + north * facing.1,
                        east * facing.1 - north * facing.0,
                    )
                } else {
                    (f64::MIN, f64::MIN)
                };
                asked.set(Some((at, seen)));
                seen
            };
            let turn = car.turn;
            // On a way that goes straight on, a driver sees what is ahead,
            // and goes round what stands there, as on a lane.
            let bend = turn.filter(|turn| !turn.goes_on());
            // One on a roundabout or on the way onto it minds what is on the road round it,
            // not what is straight ahead.
            let own_at = car.place.to_ecef();
            let next = car
                .next
                .and_then(|(tile, number)| self.lanes.get(&tile)?.get(number));
            let early_m = lane.leaves_early_m(next);
            let goes_round_m = if turn.is_none() && lane.ring.is_some() && early_m > 0.0 {
                // What is past where it turns off is not in its way.
                lane.left_m(car.driver.along_m) - early_m + RING_CORNER_M
            } else {
                f64::MAX
            };
            let round_ahead_m = |at: DVec3, reach_m: f64| {
                let ring = lane.ring.filter(|_| same_road(at))?;
                ring.ahead_m(own_at, at, reach_m)
                    .filter(|on_m| *on_m < goes_round_m)
            };
            // Somebody on a bicycle rides close beside what others would wait behind.
            let is_bicycle = car.ride == Ride::Bicycle;
            let own_half_m = car.half_m.0;
            let in_its_way_m = |its_half_m: f64| {
                if is_bicycle {
                    own_half_m + its_half_m + RIDES_CLOSE_M
                } else {
                    IN_THE_WAY_M
                }
            };
            let seen_off_the_line = |at: DVec3, reach_m: f64| {
                let on_the_way = bend
                    .filter(|_| same_road(at))
                    .and_then(|turn| turn.ahead_m(at));
                let on_the_ring = round_ahead_m(at, reach_m);
                match (on_the_way, on_the_ring) {
                    (Some(one), Some(other)) => Some(one.min(other)),
                    (one, other) => one.or(other),
                }
            };
            let is_off_the_line = bend.is_some() || lane.ring.is_some();
            let seen = |at: DVec3, its_half_m: f64| {
                if is_off_the_line {
                    return seen_off_the_line(at, in_its_way_m(its_half_m));
                }
                let (ahead, aside) = from_car(at);
                (ahead > 0.0 && ahead < LOOK_AHEAD_M && aside.abs() < in_its_way_m(its_half_m))
                    .then_some(ahead)
            };
            // How far to each side of its middle something reaches across
            // this car's lane: a car standing across the road reaches
            // half its length, one along it half its width.
            let own_heading = car.heading_rad;
            let reach = |heading_rad: Option<f64>, (half_width, half_length): (f64, f64)| {
                heading_rad.map_or(NARROW_REACH_M, |heading| {
                    let turned = heading - own_heading;
                    (half_length * turned.sin().abs() + half_width * turned.cos().abs())
                        .max(NARROW_REACH_M)
                })
            };
            // How far to the side of this car's line something of that
            // reach is in its way.
            let way = |reach: f64| IN_THE_WAY_M - NARROW_REACH_M + reach;
            // Something standing in the lane is still in the way of a
            // car going round it until the car is as far out as it means
            // to pass: it may stand across the road, or be long.
            let aside_now = car.aside_m;
            let (going_round, round_side) = (car.rounding, car.round_side);
            let seen_standing = |at: DVec3, reach: f64| {
                if is_off_the_line {
                    return seen_off_the_line(at, way(reach));
                }
                let (ahead, aside) = from_car(at);
                let in_lane = aside + aside_now;
                let room = if going_round && in_lane.abs() < way(reach) {
                    ((way_past_m(in_lane, round_side, reach) - in_lane).abs() - ROUND_SHORT_M)
                        .max(way(reach))
                } else {
                    way(reach)
                };
                (ahead > 0.0 && ahead < LOOK_AHEAD_M && aside.abs() < room).then_some(ahead)
            };
            // The nearest thing ahead, and whether it is standing: not
            // a car that will drive on by itself.
            let mut ahead: Option<(Ahead, bool)> = None;
            // Whoever directs the traffic on its way across, and how far off it is to pass them.
            let mut director: Option<(DVec3, f64)> = None;
            let mut nearer = |found: Ahead, standing: bool| {
                if ahead.is_none_or(|(known, _)| found.gap_m < known.gap_m) {
                    ahead = Some((found, standing));
                }
            };
            // What a driver who has pulled out is going round: the
            // nearest standing thing in the lane, as how far right of
            // the middle of the lane it is. Something that leaves the
            // lane is not followed. With it, how far it reaches.
            let mut round: Option<(f64, f64, f64)> = None;
            // How far before its front that begins, less than 0 once it is beside it.
            let mut round_from_m = 0.0;
            let mut to_round = |at: DVec3, reach: f64, its_half_m: f64| {
                let (along, aside) = from_car(at);
                let in_lane = aside + aside_now;
                // Past it only when all of both is.
                let past_m = half_length + its_half_m - of_a_car_m.1;
                let near = along > -(past_m + ROUND_PAST_M) && along < ROUND_AHEAD_M;
                if near
                    && in_lane.abs() < way(reach)
                    && round.is_none_or(|(known, _, _)| along.abs() < known)
                {
                    round = Some((along.abs(), in_lane, reach));
                    round_from_m = along - half_length - its_half_m;
                }
            };
            // Everything else near the road ahead, as how far ahead it is
            // and how far right of the middle of the lane, for choosing
            // the side to pull out on.
            let mut around: Vec<(f64, f64)> = Vec::new();
            // Cars that come the other way, as how far right of the middle of
            // the lane each is.
            let mut coming: Vec<f64> = Vec::new();
            // For passing something slow: the nearest thing that goes this
            // way in the lane, or the one being passed, and all else there is.
            let bends = lane.bends_to_m(car.driver.along_m, false).is_some();
            let may_overtake = !bends && !(car.ride.has_stops() || car.ride == Ride::Bicycle);
            let hurries = car.hurries();
            let makes_way = car.makes_way(&sirens, self.emergency.pulls_over_within_m);
            let stands_aside =
                car.is_broken || (makes_way && car.makes_way_s < self.emergency.waits_s);
            let keeps_m = if stands_aside {
                car.ride.keeps_m(lane).max(PULLS_OVER_M)
            } else {
                car.ride.keeps_m(lane)
            };
            let passes = !car.is_broken && lane.is_one_each_way() && turn.is_none() && may_overtake;
            let was_m = car.passing;
            let mut slow: Option<Slow> = None;
            let mut may_pass = |found: Slow| {
                let wanted = match was_m {
                    Some(was_m) => (found.along_m - was_m).abs() < SAME_THING_M,
                    None => found.along_m > 0.0 && found.along_m < ROUND_AHEAD_M,
                };
                if passes
                    && wanted
                    && found.in_lane_m.abs() < way(found.reach_m)
                    && slow.is_none_or(|known| found.along_m < known.along_m)
                {
                    slow = Some(found);
                }
            };
            let (mut lets_by, mut is_faced) = (false, false);
            let mut room = BackingRoom::default();
            // The nearest that comes the other way where this one goes round something: how far
            // ahead, and how fast.
            let mut comes: Option<(f64, f64)> = None;
            let works_out = turn.is_some() && car.stuck_s >= WORKS_OUT_FROM_S;
            let mut others_seen: Vec<Seen> = Vec::new();
            let half_m = car.half_m;
            let mut beside_it = Beside::default();
            let own_m_s = car.driver.speed_m_s;
            let looks_m = own_m_s * LOOKS_BEFORE_IT_MOVES_S;
            let mut note = |at: DVec3| {
                let (along, aside) = from_car(at);
                if along > -half_length && along < ROUND_AHEAD_M {
                    around.push((along, aside + aside_now));
                }
            };
            // Where somebody on a bicycle rides past those who wait in the lane, and whether
            // there are any, and none of them about to turn across that way.
            let by_the_edge_m = lane.half_wide_m - AT_THE_EDGE_M;
            let (mut rides_past, mut is_cut_off) = (false, false);
            let own_keeps_m = car.ride.keeps_m(lane);
            // Those who are slow to pick up need longer.
            let takes_s = ROUND_TAKES_S / car.driver.manner.briskness.clamp(0.1, 1.0);
            let started_at = places.get(index).map_or(own_at, |placed| placed.at);
            let near_it = || {
                let numbers = cars_near.to(started_at).iter();
                numbers.filter_map(|number| Some((*number, places.get(*number)?)))
            };
            let others_near_it = || {
                let numbers = others_near.to(started_at).iter();
                numbers.filter_map(|number| others.get(*number))
            };
            for (other, placed) in near_it() {
                if other == index {
                    continue;
                }
                if is_bicycle && bend.is_none() {
                    let (along_m, aside) = from_car(placed.at);
                    let in_lane_m = aside + aside_now;
                    let room_m = by_the_edge_m - in_lane_m;
                    let is_in_lane = in_lane_m.abs() < NARROW_REACH_M;
                    let is_by_it =
                        along_m > -(half_length + placed.half_m.1) && along_m < RIDES_PAST_WITHIN_M;
                    if is_in_lane && is_by_it && (placed.heading_rad - own_heading).cos() > SAME_WAY
                    {
                        let is_slow = placed.speed_m_s < car.driver.speed_m_s.max(RIDES_PAST_M_S);
                        is_cut_off |= placed.to_right
                            || room_m < own_half_m + placed.half_m.0 + RIDES_CLOSE_M;
                        // Out there they stay until it is by.
                        let is_beside = along_m.abs() < half_length + placed.half_m.1;
                        rides_past |= is_slow || (is_beside && aside_now > own_keeps_m);
                    }
                }
                note(placed.at);
                let turned = (placed.heading_rad - own_heading).sin_cos();
                // Behind one that drives on it moves back in, rather than past it on that side.
                let away_m_s = (placed.speed_m_s * turned.1).clamp(0.0, own_m_s.max(0.0));
                beside_it.note(
                    from_car(placed.at),
                    half_m,
                    turned_by(placed.half_m, turned),
                    looks_m - away_m_s * LOOKS_BEFORE_IT_MOVES_S,
                );
                // A car going the same way moves off at its own speed;
                // one that faces this one, or is going nowhere, stands.
                let along = (placed.heading_rad - car.heading_rad).cos();
                if passes {
                    let (along_m, aside) = from_car(placed.at);
                    others_seen.push(Seen {
                        along_m,
                        in_lane_m: aside + aside_now,
                        comes_m_s: -placed.speed_m_s * along,
                    });
                    if !placed.stays && along > SAME_WAY {
                        may_pass(Slow {
                            along_m,
                            in_lane_m: aside + aside_now,
                            reach_m: placed.half_m.0,
                            speed_m_s: placed.speed_m_s,
                            lengths_m: half_length + placed.half_m.1,
                        });
                    }
                }
                room.note(
                    from_car(placed.at),
                    (half_length, placed.half_m.1),
                    placed,
                    along,
                );
                let lets_it_by = along < -0.5 && {
                    let (along_m, aside) = from_car(placed.at);
                    let gap_m = along_m - half_length - placed.half_m.1;
                    is_faced |= along_m > 0.0
                        && own_m_s.max(placed.speed_m_s) < STANDING_M_S
                        && !placed.stays
                        && turn.is_none()
                        && is_nose_to_nose(gap_m, aside);
                    if along_m > 0.0
                        && !placed.lets_by
                        && !placed.stays
                        && aside.abs() < ROUND_CLEAR_M * 0.5
                        && comes.is_none_or(|(known_m, _)| along_m < known_m)
                    {
                        comes = Some((along_m, placed.speed_m_s));
                    }
                    car.lets_by(lane, placed, (along_m, aside + aside_now))
                };
                lets_by |= lets_it_by;
                // One that lets this one by drives on by itself, and so does one that is let by.
                let standing = placed.stays
                    || (along < 0.0
                        && placed.speed_m_s < STANDING_M_S
                        && !placed.lets_by
                        && !lets_it_by);
                if !standing && along < -0.5 {
                    let (ahead_m, aside) = from_car(placed.at);
                    let there_by_m = ROUND_AHEAD_M + placed.speed_m_s * takes_s;
                    if ahead_m > 0.0 && ahead_m < there_by_m {
                        coming.push(aside + aside_now);
                        if (going_round || was_m.is_some()) && aside.abs() < NARROW_REACH_M * 2.0 {
                            let nearest_m = self.watch.nearest_facing_m.unwrap_or(f64::MAX);
                            self.watch.nearest_facing_m = Some(nearest_m.min(ahead_m));
                        }
                    }
                }
                let is_across = along < SAME_WAY && placed.speed_m_s < STANDING_M_S;
                let found = if works_out && is_across && !placed.stays {
                    None
                } else if standing {
                    seen_standing(placed.at, reach(Some(placed.heading_rad), placed.half_m))
                } else {
                    let moves = is_bicycle && placed.speed_m_s > MOVING_FROM_M_S;
                    let farther_m = if moves { FARTHER_FROM_MOVING_M } else { 0.0 };
                    seen(placed.at, placed.half_m.0 + farther_m)
                };
                // At a corner a long one reaches into the way with an end of it, while its
                // middle is still well out of that.
                let found = found.map(|distance| (distance, placed.half_m.1));
                let found = if !standing && along < ALONGSIDE && found.is_none() {
                    placed
                        .ends_near(own_at)
                        .into_iter()
                        .flatten()
                        .filter_map(|end| {
                            seen(end, placed.half_m.0).map(|distance| (distance, placed.half_m.0))
                        })
                        .min_by(|a, b| a.0.total_cmp(&b.0))
                } else {
                    found
                };
                if let Some((distance, its_half_m)) = found {
                    nearer(
                        Ahead {
                            gap_m: distance
                                - half_length
                                - its_half_m
                                - placed.room_m
                                - leaves_m(lets_it_by),
                            speed_m_s: (placed.speed_m_s * along).max(0.0),
                        },
                        standing,
                    );
                }
                if standing {
                    let its_reach = reach(Some(placed.heading_rad), placed.half_m);
                    to_round(placed.at, its_reach, placed.half_m.1);
                }
            }
            if lets_by {
                for (at, ..) in others_near_it() {
                    room.note_behind(from_car(*at), half_length);
                }
            }
            // Before the way of one that backs into its bay a driver waits, or it would wait
            // for them.
            for way in backing.iter().filter(|way| way.car != index) {
                if let Some(gap_m) = way.gap_m(&from_car, half_m) {
                    nearer(
                        Ahead {
                            gap_m,
                            speed_m_s: 0.0,
                        },
                        false,
                    );
                }
            }
            // At speed a driver looks along the lane and into the next one,
            // further than the road is straight.
            if lane.class == RoadClass::Motorway && turn.is_none() {
                let left_m = lane.left_m(car.driver.along_m);
                let mut along: Vec<usize> = on_lane((car.tile, car.lane))
                    .chain(car.next.into_iter().flat_map(&on_lane))
                    .filter(|other| *other != index)
                    .collect();
                along.sort_unstable();
                along.dedup();
                for held in along.iter().filter_map(|other| lined_up.get(*other)) {
                    let along_m = if held.lane == (car.tile, car.lane) && !held.turning {
                        left_m - held.left_m
                    } else if Some(held.lane) == car.next {
                        left_m + held.gone_m
                    } else if held.next.is_some() && held.next == car.next {
                        // From another road into the same lane: whoever is
                        // nearer it goes first, and the other falls in
                        // behind.
                        left_m - held.left_m
                    } else {
                        continue;
                    };
                    let first = along_m > 0.0 || (along_m == 0.0 && held.id < car.id);
                    if first && along_m < LOOK_ALONG_M {
                        nearer(
                            Ahead {
                                gap_m: along_m - half_length - held.half_length_m,
                                speed_m_s: held.speed_m_s,
                            },
                            held.stays,
                        );
                    }
                }
            }
            let mut parked_ahead = false;
            for (at, thing) in others_near_it() {
                let InTheWay {
                    half_m: its_own_m,
                    track,
                    parked,
                    driven,
                    moving,
                    speed_m_s,
                    heading_rad: heading,
                    ..
                } = thing;
                let its_size_m = its_own_m.unwrap_or(of_a_car_m);
                if passes {
                    let (along_m, aside) = from_car(*at);
                    let along = heading.map_or(1.0, |heading| (heading - own_heading).cos());
                    others_seen.push(Seen {
                        along_m,
                        in_lane_m: aside + aside_now,
                        comes_m_s: -speed_m_s * along,
                    });
                    if *driven && *moving && along > SAME_WAY {
                        may_pass(Slow {
                            along_m,
                            in_lane_m: aside + aside_now,
                            reach_m: its_size_m.0,
                            speed_m_s: *speed_m_s,
                            lengths_m: half_length + its_size_m.1,
                        });
                    }
                }
                let is_someone = heading.is_none() && !*driven && *track == Track::None;
                let its_half_m = match heading {
                    Some(heading) => turned_by(its_size_m, (heading - own_heading).sin_cos()),
                    None => (PERSON_REACH_M, PERSON_REACH_M),
                };
                beside_it.note(from_car(*at), half_m, its_half_m, looks_m);
                if is_someone && turn.is_none() && car.goes_past(from_car(*at).1) {
                    continue;
                }
                // Whoever directs the traffic stands close beside the cars that go through.
                if is_someone && self.is_director(*at) {
                    let clear_m = half_m.0 + PERSON_REACH_M;
                    let (ahead_m, aside_m) = from_car(*at);
                    let clears = match turn {
                        Some(turn) => turn.ahead_within_m(*at, clear_m).is_none(),
                        // Past the end of the lane the way bends aside from them.
                        None => {
                            aside_m.abs() > clear_m || ahead_m > lane.left_m(car.driver.along_m)
                        }
                    };
                    if clears {
                        continue;
                    }
                    director = Some((*at, clear_m + BESIDE_M));
                }
                if is_someone && is_at_its_side(from_car(*at), half_m) {
                    // Nothing is run into there by driving on.
                    continue;
                }
                // What someone is driving is given the room it always
                // was: it moves as it likes.
                let reach = if *driven {
                    NARROW_REACH_M
                } else {
                    let reach = reach(*heading, its_size_m);
                    // A car left standing is run into by whoever comes near.
                    match heading {
                        Some(_) => kept_clear_of_m(reach, car.half_m.0),
                        None => reach,
                    }
                };
                let is_on =
                    |distance: f64| *track == Track::Closed && distance < half_length + ON_TRACK_M;
                if let Some(distance) = seen_standing(*at, reach).filter(|at_m| !is_on(*at_m)) {
                    let room_m = if *track == Track::None {
                        ROOM_FOR_OTHERS_M
                    } else {
                        ROOM_FOR_TRAMS_M
                    };
                    nearer(
                        Ahead {
                            gap_m: distance - half_length - room_m,
                            speed_m_s: 0.0,
                        },
                        !*moving,
                    );
                    parked_ahead |=
                        *parked && distance < ROUND_AHEAD_M && from_car(*at).1.abs() < way(reach);
                }
                note(*at);
                if !*moving {
                    // Somebody who has just got in does not make a car any narrower.
                    let reach = heading.map_or(reach, |_| kept_clear_of_m(reach, car.half_m.0));
                    to_round(*at, reach, its_size_m.1);
                }
            }
            // Tape that a crew has put up, which everybody waits before.
            if let Some(stops_m) = self.tape_ahead_m(car) {
                nearer(
                    Ahead {
                        gap_m: stops_m - half_length,
                        speed_m_s: 0.0,
                    },
                    false,
                );
            }
            // The junction at the end of the lane, and the corner there.
            let left_m = lane.left_m(car.driver.along_m) - early_m;
            let front_m = left_m - half_length;
            let entry =
                next.and_then(|next| next.place(next.entry_from_m(Some(lane)), car.place.height_m));
            let onward = entry.map(|(_, heading)| heading);
            // A bus has its stop to come to first, if that is before the line.
            let bus_stop = turn
                .is_none()
                .then(|| self.stop_ahead_of(car, lane))
                .flatten()
                .filter(|(_, gap_m)| *gap_m < BUS_LOOKS_M);
            // And an ambulance its errand, which no red light keeps it from.
            let errand_m = turn
                .is_none()
                .then(|| {
                    let goal = car
                        .errand_lane()
                        .and_then(|(tile, number)| self.lanes.get(&tile)?.get(number));
                    car.errand_ahead_m(lane, goal)
                })
                .flatten();
            let keeps_m = if rides_past && !is_cut_off && lane.index + 1 == lane.of {
                self.watch.rode_past += 1;
                keeps_m.max(by_the_edge_m)
            } else {
                keeps_m
            };
            // Before a junction those who turn left and the others stand side by side.
            let to_left = |number: usize| places.get(number).is_some_and(|placed| placed.to_left);
            let takes_side_m = (keeps_m == 0.0 && turn.is_none())
                .then(|| {
                    let left_m = lane.left_m(car.driver.along_m);
                    let behind_one = || {
                        let stop = lane.stop.map(|stop| stop.run(&self.dark));
                        stop.is_some_and(|stop| junctions.left_waits(&stop, car.heading_rad))
                            || on_lane((car.tile, car.lane)).any(|number| {
                                lined_up.get(number).is_some_and(|other| {
                                    other.lane == (car.tile, car.lane)
                                        && !other.turning
                                        && other.left_m < left_m
                                        && to_left(number)
                                })
                            })
                    };
                    let is_left = to_left(index);
                    car.takes_side_m(lane, is_left, !is_left && behind_one())
                })
                .flatten();
            // Beside a lane for turning left they go by it, or into it.
            let bends_to_m = (bends && turn.is_none() && !stands_aside)
                .then(|| {
                    let is_left = self.way_ahead(car) == Some(Way::Left);
                    car.bends_to_m(lane, is_left, keeps_m)
                })
                .flatten();
            let takes_side_m = bends_to_m.or(takes_side_m);
            let keeps_m = takes_side_m.unwrap_or(keeps_m);
            let keeps_m = if lets_by {
                keeps_m.max(car.by_the_edge_m(lane))
            } else {
                keeps_m
            };
            let falls_back = comes.is_some_and(|comes| car.falls_back(round_from_m, comes));
            let (keeps_off_m, over_holes_m_s) = car.minds_holes(lane, keeps_m, potholes);
            let keeps_off = keeps_off_m != keeps_m;
            let keeps_m = keeps_off_m;
            // Nobody drives into a junction who would have to stand in it.
            let own_length_m = half_length * 2.0;
            let is_full = self.rules.keeps_clear > 0.5
                && turn.is_none()
                && lane.stop.is_some()
                && !hurries
                && !car.let_go
                && car.waited_s < TAKES_ITS_CHANCE_S
                && front_m
                    > car.driver.speed_m_s.powi(2) / (2.0 * self.rules.braking_m_s2.max(0.1))
                && front_m < NEXT_WITHIN_M
                && car.next.is_some_and(|next| {
                    let onto = self.lanes.get(&next.0).and_then(|list| list.get(next.1));
                    let from_m = onto.map_or(0.0, |onto| onto.start_back_m);
                    let mut there = on_lane(next).filter_map(|number| lined_up.get(number));
                    there.any(|other| {
                        let room_m = other.gone_m - other.half_length_m - from_m;
                        other.lane == next
                            && !other.stays
                            && other.speed_m_s < STANDING_M_S
                            && room_m < own_length_m + ROOM_BEYOND_M
                    })
                });
            let mut waits_to_turn = false;
            let goes = Movement {
                from_rad: car.heading_rad,
                to_rad: onward.unwrap_or(car.heading_rad),
            };
            let told = match (lane.stop.map(|stop| stop.run(&self.dark)), turn) {
                (Some(_), None) if hurries => Order::Go,
                (Some(_), None) if bus_stop.is_some() => Order::Go,
                (Some(stop), None) => {
                    let order = order(car, &stop, front_m, goes, &now, &junctions, &players);
                    // On red nobody turns into whoever stands on the way round, such as
                    // somebody who has just crashed there.
                    let turns_into_someone = order == Order::LetGo
                        && stop.has_lights()
                        && entry.is_some_and(|to| {
                            let round = Turn::between(None, (car.place, car.heading_rad), to, 0.0);
                            !round.is_clear(
                                others_near_it()
                                    .flat_map(|(at, thing)| thing.ends(*at, of_a_car_m)),
                            )
                        });
                    let order = if is_full || turns_into_someone {
                        Order::Stop
                    } else {
                        order
                    };
                    if order == Order::LetGo {
                        junctions.let_go(&stop, car.id, Some(goes));
                    }
                    order
                }
                _ => Order::Go,
            };
            if let Some((turn, stop)) = turn.zip(car.came_by).filter(|_| !hurries)
                && let Some(there) =
                    car.waits_to_turn(&turn, &junctions, &now, stop.run(&self.dark))
            {
                waits_to_turn = true;
                nearer(there, false);
            }
            // Of two lanes that go on into one, or round at the end of the road, a car from each
            // in turn.
            let turns_back = (car.next).is_some_and(|to| self.turns_back((car.tile, car.lane), to));
            let gives_way = turn.is_none()
                && lane.of > 1
                && lane.class != RoadClass::Motorway
                && front_m < MERGES_WITHIN_M
                && merging.iter().any(|other| {
                    let from = self.lanes.get(&other.from.0);
                    from.and_then(|list| list.get(other.from.1))
                        .is_some_and(|from| other.from.0 == car.tile && from.is_beside(lane))
                        && other.goes_before(car, left_m, turns_back)
                });
            if told == Order::Stop || gives_way {
                nearer(
                    Ahead {
                        gap_m: front_m.max(0.0),
                        speed_m_s: 0.0,
                    },
                    false,
                );
            }
            if let Some((_, gap_m)) = bus_stop {
                nearer(
                    Ahead {
                        // Drivers leave a gap to a car, but not to a stop.
                        gap_m: (gap_m + self.rules.standstill_gap_m).max(0.0),
                        speed_m_s: 0.0,
                    },
                    false,
                );
            }
            if let Some(gap_m) = car.stops_to_park_m(lane) {
                nearer(
                    Ahead {
                        gap_m: (gap_m + self.rules.standstill_gap_m).max(0.0),
                        speed_m_s: 0.0,
                    },
                    false,
                );
            }
            if let Some(gap_m) = errand_m {
                nearer(
                    Ahead {
                        gap_m: (gap_m + self.rules.standstill_gap_m).max(0.0),
                        speed_m_s: 0.0,
                    },
                    false,
                );
            }
            if stands_aside && (car.aside_m - keeps_m).abs() < ROUND_SHORT_M {
                nearer(
                    Ahead {
                        gap_m: 0.0,
                        speed_m_s: 0.0,
                    },
                    false,
                );
            }
            let corner =
                turn.is_none() && onward.is_some_and(|heading| is_corner(car.heading_rad, heading));
            let held = told != Order::Stop
                && !lets_by
                && !gives_way
                && bend.is_none()
                && car.driver.speed_m_s < STANDING_M_S
                && ahead.is_some_and(|(found, standing)| standing && found.gap_m < HELD_WITHIN_M);
            // The lane beside this one to pass what is ahead in: how far
            // to the right it is, in metres.
            let in_front = ahead;
            let beside = |into: Option<usize>| {
                self.lanes
                    .get(&car.tile)?
                    .iter()
                    .enumerate()
                    .filter(|(_, other)| other.is_beside(lane))
                    .filter(|(number, _)| into.is_none_or(|into| into == *number))
                    .map(|(number, other)| (number, other.side_m - lane.side_m))
                    .find(|(_, over_m)| {
                        let clear = |at: DVec3, speed_m_s: f64, its_half_m: f64| {
                            let its_length_m = half_length + its_half_m;
                            let (along, aside) = from_car(at);
                            let closing_m = (speed_m_s - car.driver.speed_m_s) * MOVE_OVER_LOOK_S;
                            let headway_m =
                                its_length_m + MOVE_OVER_ROOM_M + speed_m_s * MOVE_OVER_HEADWAY_S;
                            let behind_m = headway_m + closing_m.max(0.0);
                            let ahead_m = headway_m + (-closing_m).max(0.0);
                            (aside - (over_m - car.aside_m)).abs() > IN_THE_WAY_M
                                || along < -behind_m
                                || along > ahead_m
                        };
                        near_it()
                            .filter(|(other, _)| *other != index)
                            .all(|(_, placed)| clear(placed.at, placed.speed_m_s, placed.half_m.1))
                            && others_near_it().all(|(at, ..)| clear(*at, 0.0, of_a_car_m.1))
                    })
            };
            let mut ahead = ahead.map(|(found, _)| found);
            let weather = skies.at(car.place.to_ecef());
            let usual = lane.class.speed_m_s()
                * weather_speed_factor(
                    weather.wetness,
                    weather.visibility_m,
                    lane.class.speed_m_s(),
                    self.rules.braking_m_s2,
                )
                * self.pace;
            let usual = if turn.is_some_and(|turn| turn.is_corner()) {
                usual.min(self.rules.corner_m_s)
            } else if corner {
                usual.min(before_corner_m_s(
                    left_m,
                    self.rules.corner_m_s,
                    &self.rules,
                ))
            } else {
                usual
            };
            let usual = match (lane.ring, next.and_then(|next| next.ring)) {
                (Some(ring), _) => usual.min(ring.speed_m_s()),
                (None, Some(ring)) if turn.is_none() => {
                    usual.min(before_corner_m_s(left_m, ring.speed_m_s(), &self.rules))
                }
                _ => usual,
            };
            let usual = usual
                .min(car.ride.fastest_m_s(&self.rules))
                .min(self.round_m_s(car, lane))
                .min(over_holes_m_s)
                .min(self.strolls_m_s(car, lane))
                .min(self.sweeps_m_s(car, lane))
                .min(self.past_school_m_s(lane))
                .min(self.past_works_m_s(car.place.to_ecef()))
                .min(car.to_a_pump_m_s(lane, &self.refuel, &self.rules));
            let usual = if car.is_flat {
                usual.min(self.rules.flat_tyres_m_s.max(0.0))
            } else {
                usual
            };
            let usual = if stands_aside {
                usual.min(PULLS_OVER_M_S)
            } else if hurries && lane.stop.is_some() && front_m < ACROSS_BEFORE_M {
                usual.min(self.emergency.across_m_s.max(1.0))
            } else if hurries {
                usual * self.emergency.hurry.max(0.1)
            } else {
                usual
            };
            let lane_length = lane.length_m;
            // Whether there is room to pass what is slow, and where: the
            // middle of the way past it.
            let past_it = slow.map(|slow| way_past_m(slow.in_lane_m, -1.0, slow.reach_m));
            let manner = car.driver.manner;
            let own_usual_m_s = usual * manner.keenness;
            let picks_up_m_s2 = self.rules.acceleration_m_s2 * manner.briskness;
            let has_room = slow.zip(past_it).is_some_and(|(slow, aside_m)| {
                slow.takes(own_usual_m_s, picks_up_m_s2)
                    .is_some_and(|takes| {
                        slow.has_room(aside_m, takes, &others_seen)
                            && lane.is_in_sight(car.driver.along_m, takes.0)
                    })
            });
            let mut usual = usual;
            if car.passing.is_some()
                && let (Some(slow), Some(aside_m)) = (slow, past_it)
            {
                if slow.is_ahead() && (aside_m - car.aside_m).abs() > ROUND_SHORT_M {
                    // Not past it before the car is out as far as it goes.
                    let follow = slow.to_follow();
                    if ahead.is_none_or(|known| follow.gap_m < known.gap_m) {
                        ahead = Some(follow);
                    }
                } else if slow.speed_m_s > usual * SLOW_SHARE && slow.along_m > 0.0 {
                    // It has picked up: back behind it.
                    usual = slow.speed_m_s * SLOW_SHARE * SLOW_SHARE;
                }
            } else if let Some(slow) = slow.filter(|slow| slow.is_ahead())
                && !car.rounding
                && (car.aside_m - keeps_m).abs() > ROUND_SHORT_M
            {
                // One who has thought better of it slows down before pulling in behind it.
                // One who goes round something does not: whoever waits behind that is
                // passed with it, and stopping beside them would block the other lane.
                let follow = slow.to_follow();
                if ahead.is_none_or(|known| follow.gap_m < known.gap_m) {
                    ahead = Some(follow);
                }
            }
            let slowed = turn.is_none()
                && !car.is_broken
                && may_overtake
                && (lane.of > 1 || passes)
                && left_m > MOVE_OVER_BEFORE_M
                && !car.rounding
                && car.passing.is_none()
                && car.aside_m == keeps_m
                && in_front.is_some_and(|(found, _)| {
                    found.gap_m < ROUND_AHEAD_M && found.speed_m_s < usual * SLOW_SHARE
                });
            let slowed_s = if slowed { car.slowed_s + dt } else { 0.0 };
            let begins_to_pass = passes && slowed_s >= MOVE_OVER_AFTER_S && has_room;
            // Drivers get into the lane they have to be in for where they go, and stay there.
            let (into, stays) = self.lane_for_journey(car, lane);
            let may_move =
                !car.rounding && car.passing.is_none() && !car.is_broken && !car.is_at_errand();
            let moves_over = if let Some(into) = into.filter(|_| may_move) {
                beside(Some(into))
            } else if slowed_s >= MOVE_OVER_AFTER_S && lane.of > 1 && !stays && !car.is_at_errand()
            {
                beside(None)
            } else {
                None
            };
            let stands_s = match car.ride {
                Ride::Bus => self.rules.bus_stands_s,
                Ride::IceCreamTruck => self.ice_cream.stand_s(self.has_customer(car)),
                Ride::Car => self
                    .guests_take_s(car)
                    .or_else(|| self.schools.stops_for_s(car.id))
                    .unwrap_or(0.0),
                _ => self.collection.stands_s,
            };
            let there_m = self
                .hall_line_m(car)
                .unwrap_or_else(|| self.there_within_m(car));
            let lane_has_hall = lane.gala.is_some() && self.is_for_gala(car);
            let Some(car) = self.cars.get_mut(index) else {
                continue;
            };
            self.watch.kept_off_holes += u32::from(keeps_off && !car.keeps_off);
            car.keeps_off = keeps_off;
            car.lets_by = lets_by;
            car.backs = lets_by && turn.is_none() && room.backs(car);
            car.faced_s = if is_faced { car.faced_s + dt } else { 0.0 };
            self.watch.longest_faced_s = self.watch.longest_faced_s.max(car.faced_s);
            if lets_by || falls_back {
                car.held_s = 0.0;
                car.rounding = false;
            }
            car.makes_way_s = if makes_way { car.makes_way_s + dt } else { 0.0 };
            car.count_held(dt);
            car.has_no_room = is_full;
            if let Some(gap_m) = errand_m {
                car.arrive(gap_m);
            }
            if let Some((stop, gap_m)) = bus_stop
                && car.stand_at(stop, (gap_m, there_m), dt, stands_s.max(0.0))
            {
                match car.ride {
                    Ride::Bus => self.watch.bus_stops += 1,
                    Ride::Car if lane_has_hall => self.watch.hall_stops += 1,
                    Ride::Car => self.watch.school_stops += 1,
                    Ride::IceCreamTruck => self.watch.ice_cream_stops += 1,
                    _ => self.watch.houses_emptied += 1,
                }
            }
            if bus_stop.is_none() && car.ride == Ride::Car {
                // It is over, or it was moved on.
                car.stops_standing();
            }
            match told {
                Order::Go => {}
                Order::Stop => {
                    at_line += usize::from(car.driver.speed_m_s < STANDING_M_S);
                    if is_first(car, front_m) {
                        car.waited_s += dt;
                        self.watch.longest_wait_s = self.watch.longest_wait_s.max(car.waited_s);
                    }
                }
                Order::LetGo => {
                    car.let_go = true;
                    let_go += 1;
                    self.watch.right_on_red += u32::from(
                        lane.stop
                            .is_some_and(|stop| stop.run(&self.dark).has_lights()),
                    );
                }
            }
            let standing = Standing {
                round,
                around,
                coming,
                // One with a siren does not wait behind anything.
                parked_ahead: parked_ahead || (hurries && round.is_some()),
                clear_m: if hurries {
                    HURRY_CLEAR_M
                } else {
                    ROUND_CLEAR_M
                },
                beside: beside_it,
            };
            if let Some(mut turn) = car.turn {
                // Across a junction or round a corner.
                if let Some((at, clear_m)) = director {
                    turn.gives_room(at, clear_m, GIVES_ROOM_M_S * dt);
                }
                car.held_s = if held { car.held_s + dt } else { 0.0 };
                if turn.goes_on() {
                    car.go_round(&standing, keeps_m, dt, &mut self.watch);
                }
                let mut driver = Driver {
                    along_m: turn.at_m,
                    forward: true,
                    ..car.driver
                };
                let step = driver.step(dt, &self.rules, usual, ahead, turn.length_m());
                car.driver.speed_m_s = driver.speed_m_s;
                // Whoever works their way out does so until they are across.
                car.stuck_s = if waits_to_turn {
                    0.0
                } else if driver.speed_m_s < STANDING_M_S || works_out {
                    car.stuck_s + dt
                } else {
                    0.0
                };
                turn.at_m = driver.along_m;
                car.turn = (!step.at_end).then_some(turn);
                car.lie_on(lane, dt, potholes);
                let moved_m = Self::show(car, lane, ground, world, physics);
                self.watch.largest_step_m = self.watch.largest_step_m.max(moved_m);
                continue;
            }
            car.slowed_s = slowed_s;
            if let Some((number, over_m)) = moves_over {
                car.lane = number;
                // It stays where it is, also when it had pulled out in its lane.
                car.aside_m -= over_m;
                car.next = None;
                car.slowed_s = 0.0;
                car.waited_s = 0.0;
                car.held_s = 0.0;
                self.watch.moved_over += 1;
                continue;
            }
            car.held_s = if held { car.held_s + dt } else { 0.0 };
            if begins_to_pass {
                car.slowed_s = 0.0;
                car.passing = slow.map(|slow| slow.along_m);
            } else if car.passing.is_some() {
                car.passing = match slow {
                    Some(slow) if slow.is_ahead() && !has_room => {
                        self.watch.dropped_back += 1;
                        None
                    }
                    Some(slow) if slow.along_m > -(slow.lengths_m + PULLS_IN_AFTER_M) => {
                        Some(slow.along_m)
                    }
                    Some(_) => {
                        self.watch.passed += 1;
                        None
                    }
                    // It turned off, or left.
                    None => None,
                };
            }
            car.go_round(&standing, keeps_m, dt, &mut self.watch);
            let aside_m = car.passing.and(past_it).unwrap_or(keeps_m);
            if !car.rounding && car.aside_m != aside_m {
                // Out to pass something slow, or on the way over from the
                // other side of the road or from the lane beside this one.
                let share = match (bends_to_m, takes_side_m) {
                    (Some(_), _) => car.slides() * BENDS_OVER,
                    (None, Some(_)) => car.slides(),
                    (None, None) => 1.0,
                };
                car.move_across(aside_m, beside_it, dt * share);
            }
            if car.backs {
                car.backs_up(lane, dt);
            }
            let step = car.driver.step(dt, &self.rules, usual, ahead, lane_length);
            car.stuck_s = if car.let_go && car.driver.speed_m_s < STANDING_M_S {
                car.stuck_s + dt
            } else {
                0.0
            };
            if step.at_end || lane.left_m(car.driver.along_m) <= early_m {
                finished.push(index);
                continue;
            }
            let was_level = car.lies.1 <= 0.0;
            car.lie_on(lane, dt, potholes);
            self.watch.through_holes += u32::from(was_level && car.lies.1 > 0.0);
            let moved_m = Self::show(car, lane, ground, world, physics);
            self.watch.largest_step_m = self.watch.largest_step_m.max(moved_m);
        }
        self.turn_back(dt, &others);
        self.step_kerb_cars(dt, &others, ground, world, physics);
        self.step_pumps(
            dt,
            &others,
            people,
            (fuel, person_m),
            ground,
            world,
            physics,
        );
        self.step_yards(dt, &others, people, ground, world, physics);
        self.watch.let_go += let_go;
        self.count_queues(dt, seconds);
        self.watch.standing = self.standing.len();
        self.watch.inside = self.standing_inside();
        self.watch.homing = self.cars.iter().filter(|car| car.is_homing()).count();
        self.watch.at_line = at_line;
        self.watch.at_the_side = self.at_the_side();
        self.show_sirens(world);
        self.show_lifts(world);
        self.count_swept(dt);
        self.show_windows(world);

        // Cars at the end of their lanes carry on along another, or go.
        self.watch.towed += towed.len() as u32;
        let mut leaving: Vec<usize> = towed;
        let mut through: Vec<Option<u64>> = Vec::new();
        for index in finished {
            let next = self.cars.get(index).and_then(|car| {
                car.next
                    .filter(|(tile, _)| self.lanes.contains_key(tile))
                    .or_else(|| self.next_lane(car))
            });
            let came_by = self
                .cars
                .get(index)
                .and_then(|car| self.lanes.get(&car.tile)?.get(car.lane)?.stop);
            let junction = came_by.map(|stop| stop.junction);
            let from = self
                .cars
                .get(index)
                .and_then(|car| self.lanes.get(&car.tile)?.get(car.lane));
            let Some(car) = self.cars.get_mut(index) else {
                continue;
            };
            let Some(lane) = next.and_then(|(tile, number)| {
                self.lanes
                    .get(&tile)
                    .and_then(|list| list.get(number))
                    .map(|lane| (tile, number, lane))
            }) else {
                leaving.push(index);
                continue;
            };
            let (tile, number, lane) = lane;
            let keeps_m = car.ride.keeps_m(lane);
            let enters_m = lane.entry_from_m(from);
            let keeps_m = car.enters_to_m(lane, enters_m, keeps_m);
            let on_or_off = from.is_some_and(|from| from.ring.is_some() != lane.ring.is_some());
            let entry = lane.place(enters_m, car.place.height_m);
            // One who is on the way round something where the road goes
            // straight on stays out: it may stand by the end of the lane.
            let stays_out_m = entry
                .filter(|(_, heading)| {
                    car.rounding
                        && ow_math::wrap_angle(heading - car.heading_rad).abs() < GOES_ON_RAD
                })
                .map(|(place, heading)| {
                    let from = LocalFrame::at(place).to_local(car.place.to_ecef());
                    (from.x * heading.cos() + from.z * heading.sin())
                        .clamp(-ROUND_MOST_M, ROUND_MOST_M)
                });
            let aside_m = stays_out_m.unwrap_or(keeps_m);
            car.goes = entry.map(|(_, to_rad)| Movement {
                from_rad: car.heading_rad,
                to_rad,
            });
            let own_m = from.map_or(0.0, |from| from.side_m + car.aside_m);
            // From a lane in the middle of the street they come out over that.
            let is_in_middle = from.is_some_and(|from| from.pocket_ahead.is_some());
            let middle_m = match came_by.filter(|_| is_in_middle) {
                Some(stop) => own_m + stop.faces_m.max(car.half_m.0 + FROM_MIDDLE_LEAST_M),
                None => own_m,
            };
            car.turn = entry
                .map(|(place, heading)| (moved_aside(place, heading, aside_m), heading))
                .filter(|(place, _)| place.to_ecef().distance(car.place.to_ecef()) > ACROSS_FROM_M)
                .map(|to| Turn::between(junction, (car.place, car.heading_rad), to, aside_m))
                .map(|turn| if on_or_off { turn.of_a_ring() } else { turn });
            car.waits_at_m = car
                .turn
                .filter(|_| came_by.is_some_and(|stop| stop.waits_within()))
                .map(|turn| turn.waits_at_m(car.half_m, middle_m));
            self.watch.crossed += u32::from(junction.is_some());
            self.watch.queued_through += u32::from(car.has_queued);
            let turns_left = (car.goes).is_some_and(|goes| is_left(goes.from_rad, goes.to_rad));
            if is_in_middle && turns_left {
                let arrow = came_by.and_then(|stop| stop.run(&self.dark).arrow(&now));
                self.watch.from_left_lane += 1;
                self.watch.by_arrow += u32::from(arrow == Some(Lamp::Green));
            }
            car.has_queued = false;
            through.push(junction);
            // Where the car is already has in it how far out of its lane
            // it was.
            (car.aside_m, car.lean_rad, car.rounding) = (aside_m, 0.0, stays_out_m.is_some());
            car.passing = None;
            car.came_by = came_by;
            car.stuck_s = 0.0;
            car.next = None;
            car.from = Some((car.tile, car.lane));
            car.slowed_s = 0.0;
            car.waited_s = 0.0;
            car.let_go = false;
            car.bus = car.bus.map(|_| BusRun::default());
            car.tile = tile;
            car.lane = number;
            car.lanes_driven += 1;
            car.driver.along_m = enters_m;
            car.driver.forward = lane.forward;
            let moved_m = Self::show(car, lane, ground, world, physics);
            self.watch.largest_step_m = self.watch.largest_step_m.max(moved_m);
        }
        for junction in through {
            self.note_through(junction);
        }
        leaving.sort_unstable();
        for index in leaving.into_iter().rev() {
            if index >= self.cars.len() {
                continue;
            }
            let mut car = self.cars.remove(index);
            Self::remove(&mut car, world, physics);
            self.frees_place_of(&car);
        }
    }

    /// Frees the place a car was put out at that has left the traffic.
    fn frees_place_of(&mut self, car: &TrafficCar) {
        if let Some(slot) = self
            .lanes
            .get_mut(&car.home.0)
            .and_then(|list| list.get_mut(car.home.1))
            .and_then(|lane| lane.slots.get_mut(car.home.2))
        {
            slot.out = false;
        }
    }

    /// Puts a car where its driver is on its lane: on the ground, tilted
    /// to the slope, with its body and its picture in the same place. Returns
    /// how far that is from where it was, in metres.
    fn show(
        car: &mut TrafficCar,
        lane: &Lane,
        ground: &GroundTiles,
        world: &mut World,
        physics: &mut dyn PhysicsPort,
    ) -> f64 {
        let way = if lane.forward { 1.0 } else { -1.0 };
        let on_lane = lane.place(car.driver.along_m, car.place.height_m);
        let at_pumps = car.fills.as_ref().and_then(|visit| visit.place());
        let in_yard = car.yard.as_ref().map(|yard| yard.place());
        let off_lane = in_yard
            .or(at_pumps)
            .or_else(|| car.turn.map(|turn| turn.place()));
        let is_off_lane = off_lane.is_some();
        let Some((mut place, heading_rad)) = off_lane.or(on_lane) else {
            return 0.0;
        };
        // A car on its lane is as high as the road there, near enough to
        // tell a bridge from what is under it.
        let near_m = if is_off_lane {
            car.place.height_m
        } else {
            lane.height_m(car.driver.along_m)
        };
        // The floor of a bay and its ramp lie on the ground, or over it.
        let yard = car.yard.as_ref();
        let on_ground = |at: Geodetic| {
            let ground_m = ground.surface_m(at.latitude_rad, at.longitude_rad, near_m)?;
            let floor_m = yard.and_then(|yard| yard.floor_m(at));
            Some(floor_m.map_or(ground_m, |floor_m| ground_m.max(floor_m)))
        };
        let turning = is_off_lane.then(|| LocalFrame::at(place));
        let height_at = |along_m: f64| {
            let at = match turning {
                Some(frame) => {
                    let on = (along_m - car.driver.along_m) * way;
                    Geodetic::from_ecef(frame.to_world(DVec3::new(
                        heading_rad.sin() * on,
                        0.0,
                        -heading_rad.cos() * on,
                    )))
                }
                None => lane.place(along_m, 0.0)?.0,
            };
            on_ground(at)
        };
        // A way from one lane to the next ends as far aside as the car was to
        // be then, and it may have pulled out since.
        let aside_m = car.aside_m - car.turn.map_or(0.0, |turn| turn.ends_aside_m);
        place = moved_aside(place, heading_rad, aside_m);
        if let Some(height) = on_ground(place) {
            place.height_m = height;
        }
        let half = SLOPE_SPAN_M * 0.5 * way;
        let pitch_rad = match (
            height_at(car.driver.along_m + half),
            height_at(car.driver.along_m - half),
        ) {
            (Some(front), Some(back)) => ((front - back) / SLOPE_SPAN_M).atan(),
            _ => 0.0,
        };
        // Over the ground: a car just put out drops onto the road.
        let step = LocalFrame::at(place).to_local(car.place.to_ecef());
        let step_m = hypot(step.x, step.z);
        car.place = place;
        car.slope_rad = pitch_rad;
        let across_rad = car.turned_across(step_m);
        car.heading_rad = heading_rad + across_rad;
        let mut transform = car_transform(
            stood_on(place, car.ground_drop - car.lies.1 as f32),
            car.heading_rad + car.lean_rad,
            pitch_rad * across_rad.cos(),
        );
        let leans_rad = (
            car.leans_rad.0 + car.lies.0.0,
            car.leans_rad.1 + car.lies.0.1,
        );
        if leans_rad != (0.0, 0.0) {
            let (right, back) = (leans_rad.0 as f32, leans_rad.1 as f32);
            transform.rotation = transform.rotation
                * Quat::from_axis_angle(Vec3::Z, -right)
                * Quat::from_axis_angle(Vec3::X, back);
        }
        if let Some(shown) = world.get_mut::<Transform>(car.entity) {
            *shown = transform;
        }
        if let Some(body) = car.body {
            let _ = physics.set_body_transform(body, transform);
        }
        if let Some(rider) = &car.rider {
            rider.go_with(&transform, world);
        }
        step_m
    }
}

impl PlayServer {
    /// How many cars are in traffic around the players.
    pub fn traffic_count(&self) -> usize {
        self.traffic.count()
    }

    /// Keeps the traffic in step with the tiles and the hour, and drives
    /// it for `dt` seconds.
    pub(super) fn step_traffic(&mut self, dt: f64, context: &mut ServerContext<'_>) {
        self.traffic.dark.grid = self.grid();
        self.step_collisions(dt, context);
        self.step_fallen_riders(dt, context);
        let seconds = context.clock.simulated_seconds();
        let hour = self.hour(seconds);
        let skies = self.skies();
        let vans = self.traffic.ice_cream();
        let are_out = skies.any(|sky| vans.are_out(hour, sky.temperature_c, sky.rain_mm_h));
        let (waiting, buying) = (self.who_waits(), self.who_buys());
        self.traffic.see_who_waits(are_out, waiting, buying);
        self.traffic.set_school_run(self.is_school_run(seconds));
        let gala = self.gala_phase(seconds);
        self.traffic.set_gala(gala);
        for bell in self.traffic.school_bells(hour) {
            self.noise.make(NoiseKind::SchoolBell, bell, 0.0);
        }
        let shapes = self.traffic_shapes();
        let (waits, watchers) = (self.who_waits_for_buses(), self.watchers());
        let physics = &mut *context.ports.physics;
        let settled = self.traffic.settle(&self.ground, context.world, physics);
        self.traffic.since_filled += 1;
        if self.traffic.since_filled >= FILL_EVERY_TICKS {
            self.traffic.send_buses(
                &waits,
                &watchers,
                &shapes,
                dt * FILL_EVERY_TICKS as f64,
                context.world,
                physics,
            );
            self.traffic.since_filled = 0;
            let players = self.watchers();
            let day = self.drivers_day(seconds);
            self.traffic.is_weekend = day == DriversDay::Weekend;
            let usual = share_on_road(hour, day);
            self.traffic.plan_lights(usual, seconds);
            let share = usual
                * self.traffic.rules.density.max(0.0)
                * self.traffic.galas.rules.traffic(gala);
            let before = self.traffic.count();
            let trucks = self.traffic.trucks();
            self.traffic.begin_rounds(self.local_hours(seconds));
            self.traffic.fill(
                &players,
                &self.ceded,
                share,
                &shapes,
                context.world,
                physics,
            );
            for (id, ride, at) in self.traffic.trucks() {
                if trucks.iter().all(|(other, ..)| *other != id) {
                    let (latitude, longitude) = (at.latitude_rad, at.longitude_rad);
                    let line = format!(
                        "{} is on its round at {:.6}, {:.6}",
                        ride.name(),
                        latitude.to_degrees(),
                        longitude.to_degrees()
                    );
                    context.ports.telemetry.log(Severity::Info, "play", &line);
                }
            }
            if (settled || before == 0) && self.traffic.count() > 0 {
                context.ports.telemetry.log(
                    Severity::Info,
                    "play",
                    &format!(
                        "{} cars are on the roads around the players at {}",
                        self.traffic.count(),
                        clock_text(hour)
                    ),
                );
            }
        }
        let mut in_the_way: Vec<InTheWay> = self
            .players
            .values()
            .filter(|player| player.bus.is_none() && !player.is_below())
            .map(|player| InTheWay {
                half_m: None,
                place: player.place,
                track: Track::None,
                parked: false,
                driven: false,
                moving: false,
                speed_m_s: 0.0,
                heading_rad: None,
            })
            .collect();
        in_the_way.extend(
            self.cars
                .iter()
                .filter(|unit| !unit.gone)
                .map(|unit| InTheWay {
                    half_m: Some((unit.made.width_m * 0.5, unit.made.length_m * 0.5)),
                    place: unit.place,
                    track: Track::None,
                    parked: unit.driver.is_none(),
                    driven: unit.driver.is_some(),
                    moving: unit.driver.is_some()
                        && f64::from(unit.car.speed_m_s).abs() >= STANDING_M_S,
                    speed_m_s: f64::from(unit.car.speed_m_s).abs(),
                    heading_rad: Some(unit.heading_rad),
                }),
        );
        in_the_way.extend(self.crafts.iter().map(|unit| InTheWay {
            half_m: None,
            place: unit.place,
            track: Track::None,
            parked: unit.rider.is_none(),
            driven: unit.rider.is_some(),
            moving: unit.rider.is_some() && unit.craft.velocity().length() >= STANDING_M_S,
            speed_m_s: unit.craft.velocity().length(),
            heading_rad: None,
        }));
        // Drivers stop for a pet and go round it, as for anyone.
        in_the_way.extend(self.pets.at_large().map(|place| InTheWay {
            half_m: None,
            place,
            track: Track::None,
            parked: false,
            driven: false,
            moving: false,
            speed_m_s: 0.0,
            heading_rad: None,
        }));
        in_the_way.extend(self.astray().map(|astray| InTheWay {
            half_m: Some(astray.half_m),
            place: astray.place,
            track: Track::None,
            parked: false,
            driven: false,
            moving: astray.speed_m_s > 0.1,
            speed_m_s: 0.0,
            heading_rad: Some(astray.heading_rad),
        }));
        let trucks = self.town.goods_trucks();
        in_the_way.extend(trucks.map(|(place, heading_rad, half_m)| InTheWay {
            half_m: Some(half_m),
            place,
            track: Track::None,
            parked: true,
            driven: false,
            moving: false,
            speed_m_s: 0.0,
            heading_rad: Some(heading_rad),
        }));
        in_the_way.extend(self.traffic.riders_in_the_way());
        in_the_way.extend(self.works.in_the_way());
        // Earth and stones that have come down in the road, and water and gas that come up.
        let lies = self.slides.in_the_way().into_iter();
        in_the_way.extend(
            lies.chain(self.hydrants.in_roads())
                .chain(self.lies_over_roads())
                .chain(self.gas.leaks().map(|(_, place)| place))
                .chain(self.blasts.craters())
                .map(|place| InTheWay {
                    half_m: None,
                    place,
                    track: Track::None,
                    parked: true,
                    driven: false,
                    moving: false,
                    speed_m_s: 0.0,
                    heading_rad: None,
                }),
        );
        // A hole takes up the lane it is in for all its length.
        in_the_way.extend(self.fallen_in().map(|(place, across_m)| InTheWay {
            half_m: Some((across_m * 0.4, across_m * 0.55)),
            place,
            track: Track::None,
            parked: true,
            driven: false,
            moving: false,
            speed_m_s: 0.0,
            heading_rad: None,
        }));
        // Nor does anybody go round a gap in the road.
        in_the_way.extend(self.bridges.kept_off().map(|place| InTheWay {
            half_m: None,
            place,
            track: Track::None,
            parked: false,
            driven: false,
            moving: true,
            speed_m_s: 0.0,
            heading_rad: None,
        }));
        // Whoever is crossing the road, where they are and where they are
        // about to be.
        in_the_way.extend(
            self.town
                .people_crossing()
                .into_iter()
                .map(|place| InTheWay {
                    half_m: None,
                    place,
                    track: Track::None,
                    parked: false,
                    driven: false,
                    moving: true,
                    speed_m_s: 0.0,
                    heading_rad: None,
                }),
        );
        // Where trams and trains are and are about to be, which is how the crossings
        // before one close.
        in_the_way.extend(self.trams.closed().chain(self.railway.closed()).map(
            |(place, taken)| InTheWay {
                half_m: None,
                place,
                track: if taken { Track::Taken } else { Track::Closed },
                parked: false,
                driven: false,
                moving: true,
                speed_m_s: 0.0,
                heading_rad: None,
            },
        ));
        // And what the neighbours show near the edge.
        in_the_way.extend(self.across_in_the_way().map(|held| {
            let place = Geodetic::from_ecef(held.transform.translation);
            let ahead = LocalFrame::at(place)
                .direction_to_local(held.transform.rotation.rotate(-Vec3::Z).as_dvec3());
            InTheWay {
                half_m: None,
                place,
                track: Track::None,
                parked: false,
                driven: held.is_car(),
                moving: held.is_car() && held.speed_m_s >= STANDING_M_S,
                speed_m_s: held.speed_m_s,
                heading_rad: held.is_car().then(|| ahead.x.atan2(-ahead.z)),
            }
        }));
        let town = &self.town;
        let people = || town.people_at().collect::<Vec<DVec3>>();
        let turned_in = self.traffic.pump_watch.turned_in;
        self.traffic.turns = self.turns(context.clock.tick().0);
        self.traffic.step_journeys(dt);
        self.traffic.pace = super::laws::traffic_pace(&self.gear.nature);
        self.traffic
            .burn(dt, &self.garage.fuel, &self.garage.electric);
        self.traffic.drive(
            dt,
            &self.ground,
            context.world,
            physics,
            &in_the_way,
            &skies,
            shapes.car,
            seconds,
            &people,
            (&self.garage.fuel, shapes.person),
        );
        self.tell_of_pumps(turned_in, context);
        self.step_parking(dt, context);
        let watchers = self.watchers();
        self.traffic.step_lights(
            &watchers,
            seconds,
            &self.ground,
            context.world,
            &mut *context.ports.physics,
        );
    }
}

impl Traffic {
    fn count_of(&self, ride: Ride) -> usize {
        self.cars.iter().filter(|car| car.ride == ride).count()
    }

    fn watch(&self) -> TrafficWatch {
        TrafficWatch {
            cars: self.cars.len(),
            halted: self
                .cars
                .iter()
                .filter(|car| car.wreck_s.is_none() && (car.halted_s > 0.0 || car.is_riderless()))
                .count(),
            flat_m_s: self
                .cars
                .iter()
                .filter(|car| car.is_flat)
                .map(|car| car.driver.speed_m_s)
                .fold(0.0, f64::max),
            wrecks: self.cars.iter().filter(|car| car.wreck_s.is_some()).count(),
            rounding: self.cars.iter().filter(|car| car.rounding).count(),
            buses: self.count_of(Ride::Bus),
            garbage_trucks: self.count_of(Ride::GarbageTruck),
            sweepers: self.count_of(Ride::Sweeper),
            ice_cream_trucks: self.count_of(Ride::IceCreamTruck),
            at_schools: self
                .cars
                .iter()
                .filter(|car| car.ride == Ride::Car && car.at_stop())
                .count(),
            motorcycles: self.count_of(Ride::Motorcycle),
            bicycles: self.count_of(Ride::Bicycle),
            riders_off: self.cars.iter().filter(|car| car.is_riderless()).count(),
            at_the_kerb: self
                .cars
                .iter()
                .filter(|car| car.parks.is_some_and(|parks| parks.is_at_the_kerb()))
                .count(),
            at_bus_stops: self
                .cars
                .iter()
                .filter(|car| car.ride == Ride::Bus && car.at_stop())
                .count(),
            crossing: self
                .cars
                .iter()
                .filter(|car| car.turn.is_some_and(|turn| turn.junction.is_some()))
                .count(),
            last_struck: self.last_struck.and_then(|id| {
                self.cars
                    .iter()
                    .find(|car| car.id == id)
                    .map(|car| car.place)
            }),
            ..self.watch
        }
    }
}

/// A player's car that ran into a car in traffic.
struct Collision {
    driver: Option<PeerId>,
    closing_m_s: f64,
    health: f64,
    wreck: bool,
    ride: Ride,
    /// Where whoever rode it was, if they fell off.
    threw: Option<Geodetic>,
}

impl Traffic {
    /// The cars on the move, as whoever is in their way meets them, with
    /// `reach_m` past the sides and ends of each, in metres.
    pub(super) fn oncoming(&self, reach_m: f32) -> impl Iterator<Item = Oncoming> + '_ {
        self.cars.iter().map(move |car| {
            let stands = stood_on(car.place, car.ground_drop);
            let transform = car_transform(stands, car.heading_rad, 0.0);
            Oncoming {
                by: None,
                name: car.ride.name(),
                in_traffic: true,
                middle: transform.translation,
                rotation: transform.rotation,
                velocity: transform.rotation * Vec3::new(0.0, 0.0, -(car.driver.speed_m_s as f32)),
                half_m: (car.half_m.0 as f32 + reach_m, car.half_m.1 as f32 + reach_m),
            }
        })
    }
}

impl PlayServer {
    /// Has the players' cars run into the cars in traffic. A car in
    /// traffic is on rails and is not shoved; the two are taken to be
    /// of one mass and to stick, so each loses half the closing speed; a bus
    /// is heavier, so whoever runs into one loses nearly all of it.
    /// The player's car is slowed by that here and its damage follows
    /// from the loss of speed; the car in traffic loses strength by the
    /// same rule, stops, and is a wreck if little of it is left.
    fn step_collisions(&mut self, dt: f64, context: &mut ServerContext<'_>) {
        let rules = self.traffic.rules;
        let mut touching: BTreeSet<(usize, u64)> = BTreeSet::new();
        let mut collisions: Vec<Collision> = Vec::new();
        let mut shed: Vec<Shed> = Vec::new();
        let traffic = self.traffic.cars.iter();
        let middles: Vec<DVec3> = traffic.map(|car| car.place.to_ecef()).collect();
        for (index, unit) in self.cars.iter().enumerate() {
            if unit.gone {
                continue;
            }
            let Ok(state) = context.ports.physics.body_state(unit.body) else {
                continue;
            };
            let (half_wide, half_long) = (unit.made.width_m * 0.5, unit.made.length_m * 0.5);
            let to_car = state.transform.rotation.inverse();
            let velocity = state.linear_velocity.as_dvec3();
            for (car, middle) in self.traffic.cars.iter_mut().zip(middles.iter().copied()) {
                let farthest_m = half_wide
                    + half_long
                    + car.half_m.0 * 2.0
                    + car.half_m.1
                    + TOUCH_MARGIN_M * 2.0
                    + f64::from(TOUCH_UP_DOWN_M);
                let away = middle - state.transform.translation;
                if away.length_squared() > farthest_m * farthest_m {
                    continue;
                }
                let frame = LocalFrame::at(car.place);
                let along = frame.orientation()
                    * DVec3::new(car.heading_rad.sin(), 0.0, -car.heading_rad.cos());
                // The other car as discs along it, near enough to each other to
                // leave no room between them.
                let disc_m = car.half_m.0;
                let ends_m = (car.half_m.1 - disc_m).max(0.0);
                let discs = (ends_m / disc_m.max(0.1)).ceil().max(1.0) as i32;
                let touches = (-discs..=discs).any(|disc| {
                    let end = ends_m * f64::from(disc) / f64::from(discs);
                    let offset =
                        to_car * (middle + along * end - state.transform.translation).as_vec3();
                    f64::from(offset.x.abs()) < half_wide + disc_m + TOUCH_MARGIN_M
                        && f64::from(offset.z.abs()) < half_long + disc_m + TOUCH_MARGIN_M
                        && offset.y.abs() < TOUCH_UP_DOWN_M
                });
                if !touches {
                    continue;
                }
                touching.insert((index, car.id));
                if self.traffic.touching.contains(&(index, car.id)) {
                    continue;
                }
                let toward = (middle - state.transform.translation).normalize_or(DVec3::ZERO);
                let closing = (velocity - along * car.driver.speed_m_s).dot(toward);
                if closing < rules.crash_from_m_s.max(0.0) {
                    continue;
                }
                // The two stick, so the lighter one loses more of its speed.
                let share_of_mass = car.ride.weighs() * car.kind.weighs() / unit.kind.weighs();
                let lost = closing * share_of_mass / (1.0 + share_of_mass);
                let its_loss = closing - lost;
                let _ = context.ports.physics.set_body_velocity(
                    unit.body,
                    (velocity - toward * lost).as_vec3(),
                    state.angular_velocity,
                );
                let (share, _) = ow_destruction::crash(its_loss, dt, &self.damage.rules);
                car.health = (car.health - share).max(0.0);
                // The blow came from where the other car is.
                let ahead = toward.dot(along);
                let up = frame.up;
                let towards = Vec3::new(-toward.dot(along.cross(up)) as f32, 0.0, ahead as f32);
                super::damage::struck(&mut car.blows, towards, share);
                let which = super::car_fires::Which::Traffic(car.id);
                self.car_fires.struck(which, towards, share, car.health);
                if car.fixings.is_none() {
                    car.fixings = fixings_of(context.world, car.entity, car.id);
                }
                let parts = car.fixings.as_mut().map_or(Vec::new(), |fixings| {
                    fixings.struck(towards, share, &self.gear.parts)
                });
                if !parts.is_empty() {
                    shed.push(Shed {
                        entity: car.entity,
                        parts,
                        velocity: (toward * its_loss).as_vec3(),
                    });
                }
                let held = car.fixings.map_or(Parts::WHOLE, |fixings| fixings.parts());
                let threw = car.throw_rider(
                    closing,
                    along * car.driver.speed_m_s + toward * its_loss,
                    &self.town.conflict,
                );
                car.driver.speed_m_s = 0.0;
                car.halted_s = rules.stopped_after_crash_s.max(0.0);
                // Nor does it go on without one of its wheels.
                let lame = car.fixings.is_some_and(|it| it.build() == Build::Car)
                    && held.wheels().contains(&Held::Off);
                let wreck = car.health < rules.wreck_below || lame;
                if wreck && car.wreck_s.is_none() {
                    car.wreck_s = Some(0.0);
                }
                if let Some(Appearance::Figure { color, dents, .. }) =
                    context.world.get_mut::<Appearance>(car.entity)
                {
                    *dents = Dents::of(1.0 - car.health, car.blows).with_parts(held);
                    let shade = if wreck {
                        WRECK_SHADE
                    } else {
                        WRECK_SHADE + (1.0 - WRECK_SHADE) * car.health as f32
                    };
                    let paint = car.ride.paint(car.id);
                    *color = [paint[0] * shade, paint[1] * shade, paint[2] * shade, 1.0];
                }
                self.traffic.watch.struck += 1;
                self.traffic.watch.last_closing_m_s = closing;
                self.traffic.last_struck = Some(car.id);
                self.noise.make(
                    NoiseKind::Broke(ow_destruction::Material::Steel),
                    (middle + state.transform.translation) * 0.5,
                    ow_destruction::impact_energy_j(unit.made.mass_kg, closing),
                );
                collisions.push(Collision {
                    driver: unit.driver,
                    closing_m_s: closing,
                    health: car.health,
                    wreck,
                    ride: car.ride,
                    threw: threw.then_some(car.place),
                });
            }
        }
        self.traffic.touching = touching;
        self.throw_parts(shed, context);
        let until = context.clock.simulated_seconds() + TOLD_FOR_S;
        for collision in collisions {
            let state = if collision.wreck {
                "is a wreck".to_owned()
            } else {
                format!(
                    "has {:.0}% of its strength left and has stopped",
                    collision.health * 100.0
                )
            };
            let name = collision.ride.name();
            let fell = if collision.threw.is_some() {
                "; its rider fell off"
            } else {
                ""
            };
            context.ports.telemetry.log(
                Severity::Info,
                "play",
                &format!(
                    "a car ran into {name} in traffic at {:.0} m/s, which {state}{fell}",
                    collision.closing_m_s
                ),
            );
            if let Some(at) = collision.threw {
                self.traffic.watch.riders_thrown += 1;
                let within_m = self.town.conflict.flee_within_m;
                self.town.frighten(at, within_m);
            }
            let Some(peer) = collision.driver else {
                continue;
            };
            let (offence, fine_cents, did) = if collision.threw.is_some() {
                let fine = self.town.conflict.fine_dollars.max(0.0) * 100.0;
                let did = format!("You ran into {name} and its rider fell off.");
                (ow_agents::Offence::KnockDown, fine.round() as i64, did)
            } else {
                (
                    ow_agents::Offence::Collision,
                    0,
                    format!("You ran into {name}."),
                )
            };
            let law = self.offend(peer, offence, context);
            self.town.fined(fine_cents);
            if let Some(player) = self.players.get_mut(&peer) {
                // A fine is owed whether or not it can be paid.
                player.inventory.money_cents -= fine_cents;
                let fine = if fine_cents > 0 {
                    format!(" Fine: {}.", money_text(fine_cents))
                } else {
                    String::new()
                };
                player.said = Some((format!("{did}{fine}{law}"), until));
            }
        }
        context.world.insert_resource(self.traffic.watch());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_driver_gets_to_one_side_before_the_other_is_tried() {
        // From one side to the other takes longer than anybody's patience lasts.
        let across_s = 2.0 * ROUND_MOST_M / ACROSS_M_S;
        assert!(across_s > PATIENCE_S);
        for (from_m, to_m) in [(-ROUND_MOST_M, ROUND_MOST_M), (ROUND_MOST_M, -ROUND_MOST_M)] {
            let there_s = held_from_s(from_m, to_m) + across_s;
            assert!(there_s.abs() < 1e-9, "{there_s}");
        }
        assert_eq!(held_from_s(1.5, 1.5), 0.0);
    }

    #[test]
    fn a_bus_does_not_move_sideways_onto_whoever_is_beside_it() {
        let bus_m = (1.3, 6.0);
        let person_m = (PERSON_REACH_M, PERSON_REACH_M);
        let beside = |along_m: f64, aside_m: f64| {
            let mut beside = Beside::default();
            beside.note((along_m, aside_m), bus_m, person_m, 0.0);
            beside
        };
        assert_eq!(beside(-4.0, 1.8).lets_go_m(0.1), 0.0);
        assert_eq!(beside(-4.0, 1.8).lets_go_m(-0.1), -0.1);
        assert_eq!(beside(5.0, -1.8).lets_go_m(-0.1), 0.0);
        // Before it, behind it, and out of reach.
        for (along_m, aside_m) in [(7.0, 1.0), (-7.0, 1.0), (0.0, 2.5)] {
            assert_eq!(beside(along_m, aside_m), Beside::default());
        }
        // Nor in line with somebody it is about to go past, but out from behind one it may.
        let ahead = |aside_m: f64| {
            let mut beside = Beside::default();
            beside.note((9.0, aside_m), bus_m, person_m, 8.0);
            beside.lets_go_m(0.1)
        };
        assert_eq!([ahead(1.8), ahead(1.6), ahead(2.5)], [0.0, 0.1, 0.1]);
        assert!(is_at_its_side((4.0, 1.6), bus_m) && !is_at_its_side((4.0, 1.2), bus_m));
        assert!(!is_at_its_side((6.3, 1.6), bus_m));
        // A car across the road reaches further.
        let across_m = turned_by((0.9, 2.2), (1.0, 0.0));
        assert_eq!(across_m, (2.2, 0.9));
    }

    #[test]
    fn a_car_that_is_out_of_the_way_of_another_does_not_touch_it() {
        // Half as wide as a car, and as a bus.
        for half_wide_m in [0.89, 1.25] {
            let reach_m = 0.95;
            let kept_m = kept_clear_of_m(reach_m, half_wide_m);
            let in_the_way_m = IN_THE_WAY_M - NARROW_REACH_M + kept_m;
            assert!(in_the_way_m > half_wide_m + reach_m + TOUCH_MARGIN_M);
            assert!(kept_m >= reach_m);
            // And whoever goes round it goes by further out than that.
            assert!(way_past_m(0.0, 1.0, kept_m) > in_the_way_m);
        }
    }
}
