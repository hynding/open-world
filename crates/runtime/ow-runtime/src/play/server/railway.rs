//! Trains: passenger trains and freight trains on the main lines the map
//! marks as theirs.
//!
//! They come in where the lines around the players begin, keep to the track
//! on the right where there are two, and leave where the lines end, out of
//! sight. Passenger trains stand at the stations and go back from those
//! where the track ends; freight trains also stand in yards for a while.
//! None sets out on a way that another comes along towards it, and each
//! takes the track before it for itself, so that no two meet. Whoever sits in
//! the cab has the throttle, the brakes and the points, and is held to the
//! same limits.

mod cab;
mod crossings;
mod makeup;

pub(super) use cab::{
    Controls, DRIVEN_FASTER, Hands, ROLLS_M_S2, TRACK_ENDS, distance_words, limit_words,
};

use super::PlayServer;
use super::struck::Oncoming;
use super::town::apart_within;
use super::traffic::{Cab, Carrier, OpenBus, car_body};
use super::trams::{doors_shut_at_s, moved, off_line, rest_on, stops_within_m_s};
use crate::play::GroundTiles;
use crate::{ServerContext, spawn_replicated};
use crossings::Crossings;
use makeup::{COUPLING_M, Load, Vehicle};
use ow_built::{BuiltTile, FittingKind, RoadKind};
use ow_entity::{Entity, World};
use ow_geo::{Geodetic, LocalFrame, TileId};
use ow_math::{DVec3, SeededRng, Transform, Vec3};
use ow_port_net::PeerId;
use ow_port_physics::{BodyId, PhysicsPort};
use ow_port_telemetry::Severity;
use ow_session::Appearance;
use ow_sound::NoiseKind;
use ow_traffic::{Consist, Leg, PieceId, Rails, RailwayRules, Route, TrackLine};
use std::collections::{BTreeMap, BTreeSet};

/// How far the rails are above the middle of the track, in metres.
const RAIL_UP_M: f64 = 0.1;
/// How near to a player a train may come in or go, in metres.
const OUT_OF_SIGHT_M: f64 = 450.0;
/// How far from every player the first car of a train is that may go out of
/// the ground that is held, in metres.
const LEAVES_FROM_M: f64 = 350.0;
/// How near to a player a train may be found standing in a yard, in metres:
/// near enough to walk to, and far enough not to be seen to appear.
const YARD_WITHIN_M: (f64, f64) = (220.0, 1_100.0);
/// The shortest siding that a train stands on, in metres.
const SIDING_M: f64 = 130.0;
/// How often it is asked whether a train is due, in ticks.
const DUE_EVERY_TICKS: u64 = 30;
/// How often a yard is looked over for a siding, in ticks.
const YARDS_EVERY_TICKS: u64 = 120;
/// How often the limits in the bends ahead and the crossings are worked out
/// anew, in ticks.
const LIMITS_EVERY_TICKS: u64 = 15;
const CROSSINGS_EVERY_TICKS: u64 = 6;
/// How often a train that has no way asks for one, in ticks.
const ASKS_EVERY_TICKS: u64 = 60;
/// How far ahead a driver looks, in metres.
const LOOKS_M: f64 = 700.0;
/// How far a train has gone from a stop before its driver minds the next, in
/// metres.
const STOPS_APART_M: f64 = 400.0;
/// How near a stop a train that stands counts as at it, in metres.
const AT_STOP_M: f64 = 2.0;
/// The slowest speed that counts as moving, in metres per second.
const STANDS_BELOW_M_S: f64 = 0.15;
/// The end of the track is that of a station if there is a stop no farther
/// from it than this, in metres.
const TERMINUS_WITHIN_M: f64 = 160.0;
/// What a train leaves between itself and another, and at least before points
/// that are taken, in metres.
const TRAINS_APART_M: f64 = 25.0;
const SHORT_OF_POINTS_M: f64 = 12.0;
/// How far before the place where it would have to wait for it a train takes a
/// piece of track, beyond what it needs to stop, in metres.
const TAKES_BEFORE_M: f64 = 60.0;
/// How far short of the end of the track a train stops, in metres.
const SHORT_OF_END_M: f64 = 3.0;
/// How far beyond the end of a track it is asked whether there is a tile, in
/// metres.
const BEYOND_END_M: f64 = 8.0;
/// How far from the middle of the track someone is in a train's way, and how
/// far above or below it, in metres.
const IN_THE_WAY_M: (f64, f64) = (1.95, 2.5);
/// The gap a train leaves to someone on the track, in metres.
const SHORT_OF_SOMEONE_M: f64 = 5.0;
/// How far apart the places are at which a train and its way are looked at,
/// in metres.
const LOOK_STEP_M: f64 = 2.5;
/// The same for the bends and for the crossings.
const BEND_STEP_M: f64 = 20.0;
const CROSSING_STEP_M: f64 = 5.0;
/// How near a crossing the track is at it, in metres.
const AT_CROSSING_M: f64 = 4.0;
/// How far ahead of a train the track is as good as taken, and how far ahead
/// of one that moves slowly the crossings close, in metres.
const TAKEN_AHEAD_M: f64 = 12.0;
const CLOSES_AT_LEAST_M: f64 = 110.0;
/// How long before a crossing the horn sounds, in seconds.
const HORN_BEFORE_S: f64 = 13.0;
/// How long it is until the horn sounds again for somebody on the track, in
/// seconds.
const HORN_AGAIN_S: f64 = 7.0;
/// Where the doors of a car are, as a share of its length ahead of its
/// middle.
const DOORS: [f64; 2] = [-0.33, 0.33];
/// How far a platform is above the rails, and the floor of the cab, in metres.
const PLATFORM_M: f64 = 0.5;
const CAB_M: f64 = 1.7;
/// How far from the side of a train someone getting off is put, in metres.
const OFF_ASIDE_M: f64 = 0.9;
/// How far from the side of a train people wait for it, in metres.
const WAITS_ASIDE_M: f64 = 1.6;
/// How near the middle of a track something is on it, and how far from it
/// someone is clear of the trains, in metres.
const ON_TRACK_M: f64 = 3.0;
const CLEAR_OF_TRACK_M: f64 = 2.4;
/// How far from the door of a train the path someone walks on along may be,
/// in metres.
const PATH_WITHIN_M: f64 = 40.0;
/// The most stations townspeople ride.
const RIDES_MOST: u64 = 1;
/// Whoever is quick gets on and off a freight train that goes no faster than
/// this, in metres per second.
const JUMPS_ON_M_S: f64 = 2.0;
/// How dear a metre of track is to go along, next to one of a main line on
/// the right hand: one on the left hand, one of a siding, and for a train
/// with people one that has none.
const LEFT_HAND_PRICE: f64 = 1.8;
const SIDING_PRICE: f64 = 6.0;
const FREIGHT_LINE_PRICE: f64 = 2.5;
/// The dearest way through that a train takes, a metre.
const PRICE_MOST: f64 = 2.4;
/// The same for the way to a station where the track ends, which leads over
/// many points and tracks that have no name.
const TO_STATION_PRICE_MOST: f64 = 6.0;
/// How often a passenger train goes to a station where the track ends, if
/// there is one.
const ENDS_AT_STATION: f64 = 0.55;
/// The same when a player is by a station, and how many times rarer freight
/// trains are then.
const ENDS_WHERE_WAITED_FOR: f64 = 0.9;
const LESS_FREIGHT: f64 = 3.0;
/// How near to where trains are waited for a player is by a station, in
/// metres.
const BY_STATION_M: f64 = 150.0;
/// The way that a train someone drives is thought to take, in metres.
const DRIVEN_WAY_M: f64 = 1_500.0;
/// How near to a place a train is among those around it, in metres.
const AROUND_M: f64 = 3_000.0;
/// How many times as long as that one waits that nobody sees before it is taken
/// away.
const GIVES_UP_AFTER: f64 = 4.0;
/// How many times as long a train waits before it goes back when what holds it
/// up goes the same way.
const FOLLOWS_FOR: f64 = 3.0;
/// How long the first train is in coming, in seconds.
const FIRST_DUE_S: f64 = 6.0;
/// How long it is until it is tried again to bring one in, in seconds.
const TRY_AGAIN_S: f64 = 3.0;
/// How far ahead the station that a train comes to next is, at least, in
/// metres.
const AT_STATION_M: f64 = 160.0;
/// What the numbers of trains have that those of cars, buses and trams do
/// not.
const TRAIN_IDS: u64 = 0x7261_696c_0000_0000;

/// What the trains have done in a session, kept as a resource of the server's
/// world for checks and tools to read.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct RailwayWatch {
    /// How many trains there are.
    pub trains: usize,
    /// How many of them have people in them.
    pub passengers: usize,
    /// How many of them stand in a yard.
    pub in_yards: usize,
    /// How many stand at a station.
    pub at_stations: usize,
    /// How many have come in along a line.
    pub came_in: u32,
    /// How many have gone out of sight along one.
    pub left: u32,
    /// How many times one has stood at a station.
    pub stops: u32,
    /// How many times one has gone back from where a track ends.
    pub turned_back: u32,
    /// How many times one has gone back for another that came towards it.
    pub gave_way: u32,
    /// How many times a player has got on, and off.
    pub got_on: u32,
    /// See [`RailwayWatch::got_on`].
    pub got_off: u32,
    /// How many times a player has taken the controls.
    pub took_controls: u32,
    /// How many level crossings have gates, and how many of the gates are closed.
    pub gates: (usize, usize),
    /// How many times one has gone into a car of the traffic.
    pub met_cars: u32,
    /// How many times two trains have touched.
    pub met_trains: u32,
    /// The farthest one has moved in a tick, in metres.
    pub largest_step_m: f64,
    /// How fast the first of them that is under way goes, in metres per
    /// second.
    pub first_speed_m_s: f64,
    /// Where the front of that one is.
    pub first: Option<Geodetic>,
    /// Where the front of the first that stands in a yard is.
    pub first_in_yard: Option<Geodetic>,
}

/// A car of a train, as it is shown.
struct Car {
    vehicle: Vehicle,
    entity: Entity,
    body: Option<BodyId>,
    place: Geodetic,
    heading_rad: f64,
    transform: Transform,
}

struct Train {
    id: u64,
    load: Load,
    consist: Consist<TileId>,
    /// Its cars from the nose to the tail.
    cars: Vec<Car>,
    speed_m_s: f64,
    /// How long it has stood at the station it is at, in seconds.
    stood_s: Option<f64>,
    /// Whether it has still to go back from where the track ends.
    turns: bool,
    /// How long it goes on standing in a yard, in seconds.
    rests_s: Option<f64>,
    /// How long it has stood for want of a way, in seconds.
    waits_s: f64,
    /// How far it has gone from the station it was at last, in metres.
    from_stop_m: f64,
    /// How far it has gone in all, in metres.
    gone_m: f64,
    /// How fast it may go in the bends and over the points, in metres per
    /// second, by how far it has then gone.
    limits: Vec<(f64, f64)>,
    /// How far ahead the track is that another has taken, in metres.
    held_m: Option<f64>,
    /// Who drives it and what they do.
    driver: Option<(PeerId, Controls)>,
    /// The crossings ahead that the horn has sounded for, and how long ago it last did, in
    /// seconds.
    hooted: (Vec<DVec3>, f64),
    /// The fastest it may go now, in metres per second.
    allowed_m_s: f64,
    /// Whether the track ends before its nose.
    at_the_end: bool,
}

/// The tracks and stations of a tile.
struct Laid {
    lines: Vec<TrackLine>,
    /// Whether each of them is for trains with people.
    for_people: Vec<bool>,
    stops: Vec<DVec3>,
}

/// The trains and their tracks.
pub(super) struct Railway {
    pub(super) rules: RailwayRules,
    rails: Rails<TileId>,
    settled: BTreeSet<TileId>,
    laid: BTreeMap<TileId, Laid>,
    /// The pieces of track that trains with people run on.
    for_people: BTreeSet<PieceId<TileId>>,
    trains: Vec<Train>,
    crossings: Crossings,
    /// The pieces of track that a train has taken for itself, and its number.
    taken: BTreeMap<PieceId<TileId>, u64>,
    /// How long until the next train is due, in seconds.
    due_s: f64,
    ticks: u64,
    made: u64,
    waits: Vec<Geodetic>,
    /// Whether a player is by a station.
    is_waited_for: bool,
    /// The cars that trams are in now, and the pairs of trains that touch.
    met: BTreeSet<(u64, u64)>,
    /// Where horns have sounded since this was last asked.
    horns: Vec<DVec3>,
    /// Where the doors of cars have opened or shut since.
    doors: Vec<DVec3>,
    /// What the players who drive do, by the numbers of the trains.
    pub(super) controls: BTreeMap<u64, (PeerId, Controls)>,
    pub(super) watch: RailwayWatch,
}

/// The tracks that trains run on in a tile, and where they stop. Those of the
/// trams, which are one way, are not among them.
fn tracks_of(tile: &BuiltTile) -> Laid {
    let at = |longitude_deg: f64, latitude_deg: f64, height_m: f32| {
        Geodetic::from_degrees(latitude_deg, longitude_deg, f64::from(height_m) + RAIL_UP_M)
            .to_ecef()
    };
    let roads = || {
        let rails = tile.roads.iter();
        rails.filter(|road| road.kind == RoadKind::Rail && !road.one_way)
    };
    let lines = roads()
        .map(|road| TrackLine {
            points: road
                .points
                .iter()
                .map(|p| at(p.point.longitude_deg, p.point.latitude_deg, p.height_m))
                .collect(),
            one_way: false,
            main: road.trains != ow_built::Trains::None,
        })
        .collect();
    let for_people = roads()
        .map(|road| road.trains == ow_built::Trains::Passengers)
        .collect();
    let stops = tile
        .standing
        .iter()
        .filter(|thing| thing.kind == FittingKind::TrainStop)
        .map(|thing| {
            at(
                thing.point.longitude_deg,
                thing.point.latitude_deg,
                thing.base_m,
            )
        })
        .collect();
    Laid {
        lines,
        for_people,
        stops,
    }
}

/// A place so many metres higher.
fn raised(place: Geodetic, up_m: f64) -> Geodetic {
    Geodetic {
        height_m: place.height_m + up_m,
        ..place
    }
}

/// The speed from which something can slow down to `to_m_s` within a gap, in
/// metres per second.
fn slows_within_m_s(gap_m: f64, to_m_s: f64, braking_m_s2: f64) -> f64 {
    stops_within_m_s(gap_m, braking_m_s2).hypot(to_m_s)
}

impl Car {
    /// How far from its middle its side is, in metres.
    fn half_wide_m(&self) -> f64 {
        f64::from(self.vehicle.size.x) * 0.5
    }

    /// Where someone stands by it who has just got off, so far ahead of its
    /// middle as a share of its length, on either side.
    fn beside(&self, ahead: f64) -> [Geodetic; 2] {
        let aside_m = self.half_wide_m() + OFF_ASIDE_M;
        [-1.0, 1.0].map(|side| {
            moved(
                raised(self.place, PLATFORM_M),
                self.heading_rad,
                ahead * self.vehicle.length_m(),
                side * aside_m,
            )
        })
    }
}

impl Train {
    /// How far behind the nose the middle of each car is, in metres.
    fn middles_m(&self) -> Vec<f64> {
        let mut at_m = 0.0;
        self.cars
            .iter()
            .map(|car| {
                let long_m = car.vehicle.length_m();
                let middle_m = at_m + long_m * 0.5;
                at_m += long_m + COUPLING_M;
                middle_m
            })
            .collect()
    }

    fn is_driven(&self) -> bool {
        self.driver.is_some()
    }

    fn stands(&self) -> bool {
        self.speed_m_s < STANDS_BELOW_M_S
    }

    /// Whether it is on its way or about to be, and not laid by.
    fn is_under_way(&self) -> bool {
        self.rests_s.is_none()
    }

    /// How hard it brakes and picks up speed, in metres per second squared,
    /// and how fast it goes on an open track, in metres per second.
    fn runs(&self, rules: &RailwayRules) -> (f64, f64, f64) {
        match self.load {
            Load::Passengers => (
                rules.passengers_slower_m_s2.max(0.1),
                rules.passengers_faster_m_s2.max(0.0),
                rules.passengers_m_s.max(0.0),
            ),
            Load::Freight => (
                rules.freight_slower_m_s2.max(0.1),
                rules.freight_faster_m_s2.max(0.0),
                rules.freight_m_s.max(0.0),
            ),
        }
    }

    /// The legs that are its own to go along: those it lies on and those it
    /// is to go to.
    fn legs(&self, rails: &Rails<TileId>) -> BTreeSet<Leg<TileId>> {
        let on = self.consist.lies_on();
        if self.is_driven() {
            let (ahead, _) = self.consist.ahead(rails, DRIVEN_WAY_M);
            return on.chain(ahead.into_iter().map(|(leg, _)| leg)).collect();
        }
        on.chain(self.consist.way()).collect()
    }

    /// Places along the way it goes for so many metres, with how far ahead
    /// of its nose each is and which way the track goes.
    fn ahead(&self, rails: &Rails<TileId>, for_m: f64, step_m: f64) -> Vec<(f64, (DVec3, DVec3))> {
        let mut found = Vec::new();
        let (legs, end_m) = self.consist.ahead(rails, for_m);
        let end_m = end_m.unwrap_or(f64::MAX).min(for_m);
        for (leg, start_m) in legs {
            let mut at_m = start_m.max(0.0);
            let until_m = (start_m + rails.length_m(leg.piece)).min(end_m);
            while at_m < until_m {
                found.extend(rails.at(leg, at_m - start_m).map(|at| (at_m, at)));
                at_m += step_m;
            }
        }
        found
    }

    /// Whether every part of it is out of sight of the players.
    fn is_unseen(&self, watchers: &[DVec3]) -> bool {
        self.cars.iter().all(|car| {
            let at = car.transform.translation;
            watchers
                .iter()
                .all(|eye| eye.distance(at) >= OUT_OF_SIGHT_M)
        })
    }

    /// Has it go back the way it came.
    fn turn_back(&mut self, rails: &Rails<TileId>) {
        self.consist.turn_back(rails);
        self.cars.reverse();
        for car in &mut self.cars {
            car.vehicle.faces_back = !car.vehicle.faces_back;
            car.heading_rad += std::f64::consts::PI;
        }
        self.speed_m_s = 0.0;
        self.limits.clear();
        self.held_m = None;
        self.waits_s = 0.0;
        self.from_stop_m = STOPS_APART_M;
    }

    /// Works out how fast it may go in the bends ahead and over the sidings.
    fn note_limits(&mut self, rails: &Rails<TileId>, rules: &RailwayRules) {
        let gone_m = self.gone_m;
        let tail_m = gone_m - self.consist.length_m();
        self.limits
            .retain(|(at_m, _)| (tail_m..=gone_m).contains(at_m));
        let ahead = self.ahead(rails, LOOKS_M, BEND_STEP_M);
        for three in ahead.windows(3) {
            let [(_, (a, _)), (at_m, (b, _)), (_, (c, _))] = three else {
                continue;
            };
            let (before, after) = ((*b - *a).normalize_or(DVec3::X), (*c - *b));
            let turn_rad = {
                let after = after.normalize_or(before);
                before.cross(after).length().atan2(before.dot(after))
            };
            // A bend is as sharp as the turn between two chords is for the
            // way from the middle of the one to that of the other.
            let sideways = turn_rad / BEND_STEP_M;
            let most_m_s = (rules.bends_m_s2.max(0.05) / sideways.max(1e-6)).sqrt();
            self.limits
                .push((gone_m + at_m, most_m_s.max(rules.sidings_m_s)));
        }
        let (legs, _) = self.consist.ahead(rails, LOOKS_M);
        for (leg, start_m) in legs {
            if !rails.is_main(leg.piece) {
                let long_m = rails.length_m(leg.piece);
                for at_m in [start_m.max(0.0), (start_m + long_m).max(0.0)] {
                    self.limits
                        .push((gone_m + at_m, rules.sidings_m_s.max(0.5)));
                }
            }
        }
    }
}

impl Railway {
    pub(super) fn new(rules: RailwayRules) -> Self {
        Self {
            rules,
            rails: Rails::default(),
            settled: BTreeSet::new(),
            laid: BTreeMap::new(),
            for_people: BTreeSet::new(),
            trains: Vec::new(),
            crossings: Crossings::default(),
            taken: BTreeMap::new(),
            due_s: FIRST_DUE_S,
            ticks: 0,
            made: 0,
            waits: Vec::new(),
            is_waited_for: false,
            met: BTreeSet::new(),
            horns: Vec::new(),
            doors: Vec::new(),
            controls: BTreeMap::new(),
            watch: RailwayWatch::default(),
        }
    }

    /// The bodies of the trains.
    pub(super) fn bodies(&self) -> impl Iterator<Item = BodyId> {
        self.trains
            .iter()
            .flat_map(|train| train.cars.iter().filter_map(|car| car.body))
    }

    /// Lays the track of tiles that have arrived and lifts that of tiles that
    /// have gone.
    fn settle(&mut self, ground: &GroundTiles, world: &mut World, physics: &mut dyn PhysicsPort) {
        let here: BTreeSet<TileId> = ground.built_tiles().map(|tile| tile.id).collect();
        if here == self.settled {
            return;
        }
        let gone: Vec<TileId> = self.settled.difference(&here).copied().collect();
        let mut changed = false;
        for tile in gone {
            if self.laid.remove(&tile).is_some() {
                self.rails.lift(tile);
                self.crossings.lift(tile, world, physics);
                changed = true;
            }
        }
        for tile in ground.built_tiles() {
            if self.settled.contains(&tile.id) {
                continue;
            }
            let laid = tracks_of(tile);
            if laid.lines.is_empty() {
                continue;
            }
            self.rails.lay(tile.id, &laid.lines, &laid.stops);
            let tracks: Vec<Vec<DVec3>> =
                laid.lines.iter().map(|line| line.points.clone()).collect();
            self.crossings.lay(tile, &tracks);
            self.laid.insert(tile.id, laid);
            changed = true;
        }
        self.settled = here;
        if changed {
            self.rails.sort_out();
            self.for_people = self.pieces_for_people();
            self.waits = self.beside_the_stops();
        }
    }

    /// The pieces that belong to lines with passenger trains.
    fn pieces_for_people(&self) -> BTreeSet<PieceId<TileId>> {
        self.rails
            .pieces()
            .filter(|piece| {
                let leg = Leg {
                    piece: *piece,
                    forward: true,
                };
                let middle_m = self.rails.length_m(*piece) * 0.5;
                let Some(((at, _), laid)) =
                    self.rails.at(leg, middle_m).zip(self.laid.get(&piece.0))
                else {
                    return false;
                };
                let nearest = laid.lines.iter().zip(&laid.for_people).min_by(|a, b| {
                    let off = |line: &TrackLine| {
                        straights(line)
                            .map(|(from, to)| off_line(at, from, to))
                            .fold(f64::MAX, f64::min)
                    };
                    off(a.0).total_cmp(&off(b.0))
                });
                nearest.is_some_and(|(_, for_people)| *for_people)
            })
            .collect()
    }

    /// The places on both sides of the track at each stop where someone can
    /// stand.
    fn beside_the_stops(&self) -> Vec<Geodetic> {
        let mut places = Vec::new();
        for stop in self.laid.values().flat_map(|laid| &laid.stops) {
            let nearest = self
                .straights()
                .map(|(a, b)| (off_line(*stop, a, b), b - a))
                .min_by(|(one, _), (other, _)| one.total_cmp(other));
            let Some((_, way)) = nearest.filter(|(off_m, _)| *off_m < ON_TRACK_M) else {
                continue;
            };
            let place = Geodetic::from_ecef(*stop);
            let way = LocalFrame::at(place).direction_to_local(way);
            let heading_rad = way.x.atan2(-way.z);
            let aside_m = 1.55 + WAITS_ASIDE_M;
            for side in [-1.0, 1.0] {
                let at = moved(raised(place, PLATFORM_M), heading_rad, 0.0, side * aside_m);
                if !self.is_on_track(at) {
                    places.push(at);
                }
            }
        }
        places
    }

    /// The straight parts of the tracks.
    fn straights(&self) -> impl Iterator<Item = (DVec3, DVec3)> + '_ {
        self.laid
            .values()
            .flat_map(|laid| &laid.lines)
            .flat_map(straights)
    }

    /// Whether a train that goes by would touch someone at a place.
    pub(super) fn is_on_track(&self, at: Geodetic) -> bool {
        let at = at.to_ecef();
        self.straights()
            .any(|(a, b)| off_line(at, a, b) < CLEAR_OF_TRACK_M)
    }

    /// Where people may wait for trains.
    pub(super) fn waiting_places(&self) -> &[Geodetic] {
        &self.waits
    }

    /// The doors of the passenger trains that stand at a station now.
    pub(super) fn open_doors(&self) -> impl Iterator<Item = OpenBus> + '_ {
        self.trains
            .iter()
            .filter(|train| train.load == Load::Passengers && train.stood_s.is_some())
            .flat_map(|train| {
                train.passenger_doors().map(|door| OpenBus {
                    id: train.id,
                    door,
                    path_within_m: PATH_WITHIN_M,
                    rides_most: RIDES_MOST,
                })
            })
    }

    /// Whether a train is still there.
    pub(super) fn is_running(&self, id: u64) -> bool {
        self.trains.iter().any(|train| train.id == id)
    }

    /// Whether the track leads on from the end of a leg to ground that has
    /// not arrived, and does not just end there.
    fn leads_away(&self, leg: Leg<TileId>) -> bool {
        let long_m = self.rails.length_m(leg.piece);
        self.rails.at(leg, long_m).is_some_and(|(at, way)| {
            let beyond = Geodetic::from_ecef(at + way * BEYOND_END_M);
            let tile =
                TileId::containing(leg.piece.0.level, beyond.latitude_rad, beyond.longitude_rad);
            !self.settled.contains(&tile)
        })
    }

    /// Whether a leg leads to a station at which the track ends.
    fn ends_at_station(&self, legs: &[Leg<TileId>]) -> bool {
        let mut left_m = TERMINUS_WITHIN_M;
        for leg in legs.iter().rev() {
            let long_m = self.rails.length_m(leg.piece);
            let stops = self.rails.stops(*leg);
            if stops.iter().any(|at_m| long_m - at_m < left_m) {
                return true;
            }
            left_m -= long_m;
            if left_m <= 0.0 {
                break;
            }
        }
        false
    }

    /// A way for a train from the leg `from`, which its nose is on: the legs
    /// after that one. None if there is none that no other train comes along
    /// or stands on. `id` is the train's own number.
    fn plan(&self, id: u64, from: Leg<TileId>, load: Load, seed: u64) -> Option<Vec<Leg<TileId>>> {
        let mut barred = BTreeSet::new();
        for train in self.trains.iter().filter(|train| train.id != id) {
            for leg in train.legs(&self.rails) {
                barred.insert(leg.back());
                if !train.is_under_way() || train.turns {
                    barred.insert(leg);
                    // Nor across the track it stands on.
                    for piece in self.rails.crossed_by(leg.piece) {
                        barred.extend([true, false].map(|forward| Leg {
                            piece: *piece,
                            forward,
                        }));
                    }
                }
            }
        }
        let price = |leg: Leg<TileId>| {
            if barred.contains(&leg) {
                return None;
            }
            if !self.rails.is_main(leg.piece) {
                return Some(SIDING_PRICE);
            }
            let hand = if self.rails.is_left_hand(leg) {
                LEFT_HAND_PRICE
            } else {
                1.0
            };
            let line = if load == Load::Passengers && !self.for_people.contains(&leg.piece) {
                FREIGHT_LINE_PRICE
            } else {
                1.0
            };
            Some(hand * line)
        };
        let routes = self.rails.routes(from, price);
        let own_m = self.rails.length_m(from.piece);
        let mut rng = SeededRng::new(seed);
        let (mut through, mut ending) = (Vec::new(), Vec::new());
        for route in &routes {
            let Some(last) = route.legs.last() else {
                continue;
            };
            let each = route.price / (route.length_m - own_m).max(1.0);
            if self.leads_away(*last) {
                through.push((route, each));
            } else if load == Load::Passengers && self.ends_at_station(&route.legs) {
                ending.push((route, each));
            }
        }
        let cheap =
            |among: &[(&Route<TileId>, f64)], most| among.iter().any(|(_, each)| *each <= most);
        let share = if self.is_waited_for {
            ENDS_WHERE_WAITED_FOR
        } else {
            ENDS_AT_STATION
        };
        let to_station = cheap(&ending, TO_STATION_PRICE_MOST)
            && (!cheap(&through, PRICE_MOST) || rng.next_f64() < share);
        let among = if to_station { &ending } else { &through };
        // The cheaper a way is a metre, the likelier it is taken. One that
        // begins in a yard is dear, but has to be left somehow.
        let weigh = |(route, each): &(&Route<TileId>, f64)| {
            let long = (route.length_m / 1_500.0).min(1.0);
            long.max(0.05) / each.max(1.0).powi(4)
        };
        let all: f64 = among.iter().map(weigh).sum();
        let mut left = rng.next_f64() * all;
        let chosen = among.iter().find(|route| {
            left -= weigh(route);
            left <= 0.0
        });
        let (route, _) = chosen.or(among.last())?;
        Some(route.legs.iter().skip(1).copied().collect())
    }

    /// Whether a train would be too near another at a place.
    fn is_crowded(&self, at: DVec3) -> bool {
        self.trains
            .iter()
            .flat_map(|train| &train.cars)
            .any(|car| car.transform.translation.distance(at) < OUT_OF_SIGHT_M / 3.0)
    }

    /// Couples a train together on the track, and says which it is.
    fn put_out(
        &mut self,
        (load, vehicles): (Load, Vec<Vehicle>),
        consist: Consist<TileId>,
        world: &mut World,
        physics: &mut dyn PhysicsPort,
    ) -> Option<&mut Train> {
        self.made += 1;
        let id = TRAIN_IDS | self.made;
        let mut cars = Vec::new();
        let with_bodies = physics.capabilities().collisions;
        let mut at_m = 0.0;
        for vehicle in vehicles {
            let long_m = vehicle.length_m();
            let behind_m = at_m + long_m * 0.5;
            at_m += long_m + COUPLING_M;
            let (place, heading_rad, transform) =
                rest_on(&consist, &self.rails, behind_m, long_m, vehicle.faces_back)?;
            let body = if with_bodies {
                car_body(physics, transform, vehicle.size, 0.0)
            } else {
                None
            };
            let (entity, _) = spawn_replicated(
                world,
                transform,
                Appearance::Figure {
                    kind: vehicle.kind,
                    size: vehicle.size,
                    color: vehicle.color,
                    ground_drop: 0.0,
                    dents: ow_session::Dents::NONE,
                },
            );
            cars.push(Car {
                vehicle,
                entity,
                body,
                place,
                heading_rad,
                transform,
            });
        }
        self.trains.push(Train {
            id,
            load,
            consist,
            cars,
            speed_m_s: 0.0,
            stood_s: None,
            turns: false,
            rests_s: None,
            waits_s: 0.0,
            from_stop_m: STOPS_APART_M,
            gone_m: 0.0,
            limits: Vec::new(),
            held_m: None,
            driver: None,
            hooted: (Vec::new(), 0.0),
            allowed_m_s: 0.0,
            at_the_end: false,
        });
        self.trains.last_mut()
    }

    /// Brings in a train where a line begins, if one is due.
    fn bring_in(
        &mut self,
        dt: f64,
        watchers: &[DVec3],
        world: &mut World,
        physics: &mut dyn PhysicsPort,
    ) {
        self.due_s -= dt;
        if self.due_s > 0.0 {
            return;
        }
        self.due_s = TRY_AGAIN_S;
        self.is_waited_for = self.waits.iter().any(|place| {
            let at = place.to_ecef();
            watchers.iter().any(|eye| eye.distance(at) < BY_STATION_M)
        });
        self.made += 1;
        let mut rng = SeededRng::new(self.made ^ 0x7472_6169_6e73);
        let most = self.rules.most.max(0.0) as usize;
        let mut starts: Vec<(Leg<TileId>, DVec3)> = Vec::new();
        for leg in self.rails.starts() {
            if !self.rails.is_main(leg.piece)
                || self.rails.is_left_hand(leg)
                || !self.leads_away(leg.back())
            {
                continue;
            }
            let Some((at, _)) = self.rails.at(leg, 0.0) else {
                continue;
            };
            let around = self.trains.iter().filter(|train| {
                train.is_under_way()
                    && train
                        .cars
                        .first()
                        .is_some_and(|car| car.transform.translation.distance(at) < AROUND_M)
            });
            let is_seen = watchers.iter().any(|eye| eye.distance(at) < OUT_OF_SIGHT_M);
            if !is_seen && around.count() < most && !self.is_crowded(at) {
                starts.push((leg, at));
            }
        }
        if starts.is_empty() {
            return;
        }
        let chosen = (rng.next_f64() * starts.len() as f64) as usize;
        let freight_share = if self.is_waited_for {
            self.rules.freight_share / LESS_FREIGHT
        } else {
            self.rules.freight_share
        };
        let wants_people = rng.next_f64() >= freight_share;
        let seed = rng.next_u64();
        // Where a player waits, one comes that calls there, from wherever the
        // track leads there.
        let mut to_station = None;
        if self.is_waited_for && wants_people {
            let from_chosen = starts.iter().cycle().skip(chosen).take(starts.len());
            to_station = from_chosen
                .map(|(leg, _)| *leg)
                .filter(|leg| self.for_people.contains(&leg.piece))
                .find_map(|leg| {
                    let way = self.plan(0, leg, Load::Passengers, seed)?;
                    let calls = way.iter().any(|leg| !self.rails.stops(*leg).is_empty());
                    calls.then_some((leg, way))
                });
        }
        let (leg, load, way) = if let Some((leg, way)) = to_station {
            (leg, Load::Passengers, way)
        } else {
            let Some((leg, _)) = starts.get(chosen).copied() else {
                return;
            };
            let load = if wants_people && self.for_people.contains(&leg.piece) {
                Load::Passengers
            } else {
                Load::Freight
            };
            let Some(way) = self.plan(0, leg, load, seed) else {
                return;
            };
            (leg, load, way)
        };
        let cars = match load {
            Load::Passengers => self.rules.passenger_cars.max(1.0),
            Load::Freight => self.rules.freight_cars.max(1.0) * rng.range(0.6, 1.0),
        };
        let vehicles = makeup::made_up(load, cars as usize, seed);
        let mut consist = Consist::new(leg, 0.5, makeup::length_m(&vehicles));
        consist.go_by(way, true);
        let rules = self.rules;
        if let Some(train) = self.put_out((load, vehicles), consist, world, physics) {
            let (_, _, open_m_s) = train.runs(&rules);
            train.speed_m_s = open_m_s * 0.7;
            self.watch.came_in += 1;
            // Where there is much track there are more of them.
            let grounds = (self.settled.len() as f64 / 9.0).max(1.0);
            self.due_s = rules.every_s.max(1.0) * rng.range(0.7, 1.3) / grounds;
        }
    }

    /// Has a freight train stand in a yard near a player, if there are too
    /// few.
    fn fill_yards(&mut self, watchers: &[DVec3], world: &mut World, physics: &mut dyn PhysicsPort) {
        let resting = self.trains.iter().filter(|train| !train.is_under_way());
        if resting.count() >= self.rules.in_yards.max(0.0) as usize {
            return;
        }
        let sidings: Vec<(Leg<TileId>, f64)> = self
            .rails
            .pieces()
            .filter(|piece| !self.rails.is_main(*piece) && self.rails.crossed_by(*piece).is_empty())
            .filter_map(|piece| {
                let long_m = self.rails.length_m(piece);
                let leg = Leg {
                    piece,
                    forward: piece.1.is_multiple_of(2),
                };
                let places = [0.0, 0.5, 1.0].map(|share| self.rails.at(leg, long_m * share));
                let away_m = places
                    .iter()
                    .flatten()
                    .flat_map(|(at, _)| watchers.iter().map(move |eye| eye.distance(*at)))
                    .fold(f64::MAX, f64::min);
                let is_free = places.iter().flatten().all(|(at, _)| !self.is_crowded(*at));
                let is_there = (YARD_WITHIN_M.0..YARD_WITHIN_M.1).contains(&away_m);
                (long_m >= SIDING_M && is_there && is_free).then_some((leg, long_m))
            })
            .collect();
        self.made += 1;
        let mut rng = SeededRng::new(self.made ^ 0x7961_7264);
        let Some((leg, long_m)) = sidings
            .get((rng.next_f64() * sidings.len() as f64) as usize)
            .copied()
        else {
            return;
        };
        // One that leads nowhere is a tram's or a museum's.
        let leads_on = [leg, leg.back()]
            .into_iter()
            .any(|leg| self.plan(0, leg, Load::Freight, self.made).is_some());
        let most = (self.rules.freight_cars.max(1.0) as usize).min(12);
        // Clear of whatever goes by on the tracks it comes together with.
        let ends = [leg, leg.back()].map(|leg| self.rails.clear_after_m(leg));
        let ends_m = 2.0 * ends.into_iter().fold(SHORT_OF_END_M, f64::max);
        let cars = makeup::freight_cars_within(long_m - ends_m).min(most);
        if !leads_on || cars == 0 {
            return;
        }
        let vehicles = makeup::made_up(Load::Freight, cars, rng.next_u64());
        let train_m = makeup::length_m(&vehicles);
        let nose_m = train_m + (long_m - train_m) * 0.5;
        let consist = Consist::new(leg, nose_m, train_m);
        let rests_s = self.rules.yard_stands_s.max(1.0) * rng.range(0.7, 1.4);
        if let Some(train) = self.put_out((Load::Freight, vehicles), consist, world, physics) {
            train.rests_s = Some(rests_s);
        }
    }

    fn remove(train: &Train, world: &mut World, physics: &mut dyn PhysicsPort) {
        for car in &train.cars {
            Self::take_away(car, world, physics);
        }
    }

    fn take_away(car: &Car, world: &mut World, physics: &mut dyn PhysicsPort) {
        world.despawn(car.entity);
        if let Some(body) = car.body {
            let _ = physics.remove_body(body);
        }
    }

    /// Has every train take the track it lies on and that before it as far
    /// as it could stop, and notes where one has to wait for another.
    fn take_track(&mut self) {
        let rails = &self.rails;
        let rules = &self.rules;
        let on: Vec<BTreeSet<PieceId<TileId>>> = self
            .trains
            .iter()
            .map(|train| {
                let over = train.consist.over(rails);
                over.into_iter().map(|(piece, ..)| piece).collect()
            })
            .collect();
        let ahead: Vec<Vec<(Leg<TileId>, f64)>> = self
            .trains
            .iter()
            .map(|train| {
                let is_laid_by =
                    !train.is_driven() && (train.stood_s.is_some() || !train.is_under_way());
                if is_laid_by {
                    return Vec::new();
                }
                let (braking_m_s2, ..) = train.runs(rules);
                let stops_m = train.speed_m_s * train.speed_m_s * 0.5 / braking_m_s2;
                let (legs, _) = train.consist.ahead(rails, LOOKS_M);
                let waits_at = legs.windows(2).filter_map(|pair| {
                    let [(before, _), (leg, start_m)] = pair else {
                        return None;
                    };
                    let clear_m = rails.clear_after_m(before.back());
                    Some((*leg, start_m - clear_m.max(SHORT_OF_POINTS_M)))
                });
                let reach_m = stops_m + TAKES_BEFORE_M;
                waits_at.take_while(|(_, at_m)| *at_m < reach_m).collect()
            })
            .collect();
        let number = |id: u64| self.trains.iter().position(|train| train.id == id);
        let mut taken: BTreeMap<PieceId<TileId>, usize> = BTreeMap::new();
        for (index, pieces) in on.iter().enumerate() {
            for piece in pieces {
                taken.entry(*piece).or_insert(index);
            }
        }
        let left: Vec<BTreeSet<PieceId<TileId>>> = self
            .trains
            .iter()
            .map(|train| train.consist.just_left(rails))
            .collect();
        for (index, pieces) in left.iter().enumerate() {
            for piece in pieces {
                taken.entry(*piece).or_insert(index);
            }
        }
        // Who had it before keeps it.
        for (piece, id) in &self.taken {
            if let Some(index) = number(*id)
                && ahead
                    .get(index)
                    .is_some_and(|pieces| pieces.iter().any(|(ahead, _)| ahead.piece == *piece))
            {
                taken.entry(*piece).or_insert(index);
            }
        }
        let mut held = vec![None; self.trains.len()];
        for (index, pieces) in ahead.iter().enumerate() {
            let legs = self.trains.get(index).map(|train| &train.consist);
            for (leg, waits_at_m) in pieces {
                let piece = &leg.piece;
                let is_under = |other: usize, piece: &PieceId<TileId>| {
                    let has = |of: &[BTreeSet<PieceId<TileId>>]| {
                        of.get(other).is_some_and(|its| its.contains(piece))
                    };
                    has(&on) || has(&left)
                };
                // One that is on it already is seen ahead by itself, unless it
                // is still coming in from another track.
                let owner = taken.get(piece).filter(|other| **other != index);
                let is_waited_for = owner.is_some_and(|other| {
                    let comes_in = rails.onward(leg.back()).iter().any(|from| {
                        let is_own = legs.is_some_and(|own| {
                            own.lies_on()
                                .chain(own.way())
                                .any(|own| own.piece == from.piece)
                        });
                        !is_own && is_under(*other, &from.piece)
                    });
                    comes_in || !on.get(*other).is_some_and(|on| on.contains(piece))
                });
                let is_crossed = rails
                    .crossed_by(*piece)
                    .iter()
                    .any(|other| taken.get(other).is_some_and(|other| *other != index));
                if is_waited_for || is_crossed {
                    if let Some(held) = held.get_mut(index) {
                        *held = Some(*waits_at_m);
                    }
                    break;
                }
                taken.entry(*piece).or_insert(index);
            }
        }
        self.taken = taken
            .into_iter()
            .filter_map(|(piece, index)| Some((piece, self.trains.get(index)?.id)))
            .collect();
        for (train, held_m) in self.trains.iter_mut().zip(held) {
            train.held_m = held_m;
        }
    }

    /// Whether another train stands in the way of one and will not be gone
    /// before it: because it comes towards it, or is laid by.
    fn is_opposed(&self, train: &Train) -> bool {
        let (legs, _) = train.consist.ahead(&self.rails, LOOKS_M);
        self.trains
            .iter()
            .filter(|other| other.id != train.id)
            .any(|other| {
                let is_laid_by = !other.is_under_way() || other.turns;
                let its = other.legs(&self.rails);
                legs.iter()
                    .any(|(leg, _)| its.contains(&leg.back()) || is_laid_by && its.contains(leg))
            })
    }

    /// Drives every train for `dt` seconds. `people` are the places of whoever
    /// a train brakes for, and `aboard` the trains that players are on.
    fn drive(
        &mut self,
        dt: f64,
        watchers: &[DVec3],
        (people, aboard): (&[DVec3], &BTreeSet<u64>),
        world: &mut World,
        physics: &mut dyn PhysicsPort,
    ) {
        self.take_track();
        let rules = self.rules;
        let hardest_m_s2 = rules.hardest_braking_m_s2.max(0.1);
        let mut leaving = Vec::new();
        for index in 0..self.trains.len() {
            let staggered = self.ticks + index as u64;
            if staggered.is_multiple_of(LIMITS_EVERY_TICKS)
                && let Some(train) = self.trains.get_mut(index)
            {
                train.note_limits(&self.rails, &rules);
            }
            let asks = staggered.is_multiple_of(ASKS_EVERY_TICKS);
            if asks {
                self.lead_on(index);
            }
            let Some(train) = self.trains.get(index) else {
                continue;
            };
            let rails = &self.rails;
            let consist = &train.consist;
            let (braking_m_s2, faster_m_s2, open_m_s) = train.runs(&rules);
            let mut limit_m_s = open_m_s;
            let mut hold = |gap_m: f64, braking_m_s2: f64| {
                limit_m_s = limit_m_s.min(stops_within_m_s(gap_m, braking_m_s2));
            };
            let (legs, end_m) = consist.ahead(rails, LOOKS_M);
            let last = legs.last().map(|(leg, _)| *leg);
            let is_open_end = last.is_some_and(|leg| self.leads_away(leg));
            let is_unseen = train.is_unseen(watchers);
            let track_m = end_m.map_or(f64::MAX, |end_m| (end_m - SHORT_OF_END_M).max(0.0));
            // Where the ground that is held ends its cars leave one by one, if
            // that is far from everybody.
            let runs_out = is_open_end
                && !train.is_driven()
                && !aboard.contains(&train.id)
                && train.cars.first().is_some_and(|car| {
                    let at = car.transform.translation;
                    watchers.iter().all(|eye| eye.distance(at) >= LEAVES_FROM_M)
                });
            if end_m.is_some() && !runs_out {
                hold(track_m, braking_m_s2);
            }
            // The middle of the train stops at the stop, unless the track ends
            // first.
            let half_m = consist.length_m() * 0.5;
            let minds_stops = train.load == Load::Passengers;
            // Not the one it has just been at.
            let beyond_m = (STOPS_APART_M - train.from_stop_m).max(0.0) - half_m;
            let stop_m = consist
                .stop_ahead_m(rails, beyond_m, LOOKS_M)
                .map(|at_m| (at_m + half_m).min(track_m))
                .filter(|_| minds_stops);
            if let Some(gap_m) = stop_m
                && !train.is_driven()
            {
                hold(gap_m, braking_m_s2);
            }
            let mut waits_for_train = false;
            if let Some(gap_m) = train.held_m {
                hold(gap_m, braking_m_s2);
                waits_for_train = true;
            }
            for (_, other) in self
                .trains
                .iter()
                .enumerate()
                .filter(|(other, _)| *other != index)
            {
                let Some(gap_m) = consist.gap_to(rails, &other.consist, LOOKS_M) else {
                    continue;
                };
                // Each of two that come towards each other has half the way.
                let comes = other
                    .consist
                    .lies_on()
                    .any(|on| legs.iter().any(|(leg, _)| leg.back() == on));
                let share = if comes { 0.5 } else { 1.0 };
                hold((gap_m - TRAINS_APART_M) * share, braking_m_s2);
                waits_for_train = true;
            }
            for (at_m, most_m_s) in &train.limits {
                let gap_m = at_m - train.gone_m;
                limit_m_s = limit_m_s.min(slows_within_m_s(gap_m, *most_m_s, braking_m_s2));
            }
            let allowed_m_s = limit_m_s;
            // Whoever is on the track within the way it would take to stop.
            // Someone who drives looks out for themselves.
            let mut is_someone_there = false;
            if !train.is_driven() && train.rests_s.is_none() && train.stood_s.is_none() {
                let brakes_m = train.speed_m_s * train.speed_m_s * 0.5 / hardest_m_s2 + 15.0;
                for (at_m, (at, way)) in train.ahead(rails, brakes_m, LOOK_STEP_M) {
                    if is_on_the_way(people, at, way) {
                        let gap_m = at_m - SHORT_OF_SOMEONE_M;
                        limit_m_s = limit_m_s.min(stops_within_m_s(gap_m, hardest_m_s2));
                        is_someone_there = true;
                        break;
                    }
                }
            }
            let is_opposed = train.waits_s > 0.0 && self.is_opposed(train);
            let is_terminus = end_m.is_some_and(|end_m| {
                !is_open_end
                    && legs.iter().any(|(leg, start_m)| {
                        let stops = rails.stops(*leg);
                        stops
                            .iter()
                            .any(|at_m| end_m - (start_m + at_m) < TERMINUS_WITHIN_M)
                    })
            });
            let at_the_end = end_m.is_some_and(|end_m| end_m < SHORT_OF_END_M + AT_STOP_M);
            let at_stop = stop_m.is_some_and(|gap_m| gap_m < AT_STOP_M);
            let leaves_now = runs_out && end_m.is_some_and(|end_m| end_m < 1.0);
            let Some(train) = self.trains.get_mut(index) else {
                continue;
            };
            train.allowed_m_s = allowed_m_s;
            train.at_the_end = at_the_end;
            let gives_up = train.waits_s > rules.gives_way_after_s.max(1.0) * GIVES_UP_AFTER;
            if !train.consist.stays_on(&self.rails) || (is_unseen && gives_up) {
                leaving.push(index);
                continue;
            }
            if leaves_now {
                let car = train.cars.remove(0);
                train
                    .consist
                    .shorten(&self.rails, car.vehicle.length_m() + COUPLING_M);
                Self::take_away(&car, world, physics);
                if train.cars.is_empty() {
                    leaving.push(index);
                }
                continue;
            }
            if let Some((_, controls)) = train.driver {
                let stood = train.stood_s.is_some();
                train.stood_s = (at_stop && train.stands()).then_some(0.0);
                if stood != train.stood_s.is_some() {
                    self.doors.extend(train.doors_heard());
                }
                let wanted = controls.throttle;
                let change_m_s2 = if wanted >= 0.0 {
                    // Left alone it slows down very little.
                    wanted * faster_m_s2 * cab::DRIVEN_FASTER - cab::ROLLS_M_S2
                } else {
                    wanted * hardest_m_s2
                };
                let slowest = train.speed_m_s - hardest_m_s2 * dt;
                train.speed_m_s = (train.speed_m_s + change_m_s2 * dt)
                    .min(limit_m_s)
                    .max(slowest)
                    .max(0.0);
            } else {
                if let Some(rests_s) = train.rests_s.as_mut() {
                    *rests_s -= dt;
                    train.speed_m_s = 0.0;
                    if *rests_s <= 0.0 && asks {
                        self.set_out(index);
                    }
                    continue;
                }
                if let Some(before_s) = train.stood_s {
                    let stood_s = before_s + dt;
                    train.stood_s = Some(stood_s);
                    let stands_s = if train.turns {
                        rules.turns_round_s
                    } else {
                        rules.stands_s
                    };
                    let is_ready = stood_s >= stands_s;
                    if (before_s..stood_s).contains(&doors_shut_at_s(stands_s)) {
                        self.doors.extend(train.doors_heard());
                    }
                    if is_ready && train.turns && asks {
                        self.go_back(index);
                    } else if is_ready && !train.turns {
                        train.stood_s = None;
                        train.from_stop_m = 0.0;
                    }
                    continue;
                }
                let faster_m_s = train.speed_m_s + faster_m_s2 * dt;
                let slower_m_s = train.speed_m_s - hardest_m_s2 * dt;
                train.speed_m_s = faster_m_s.min(limit_m_s).max(slower_m_s).max(0.0);
                if train.stands() && at_stop {
                    train.speed_m_s = 0.0;
                    train.stood_s = Some(0.0);
                    train.turns = is_terminus;
                    train.waits_s = 0.0;
                    self.watch.stops += 1;
                    self.doors.extend(train.doors_heard());
                    continue;
                }
                train.hooted.1 += dt;
                if is_someone_there && train.hooted.1 > HORN_AGAIN_S {
                    train.hooted.1 = 0.0;
                    self.horns
                        .extend(train.cars.first().map(|car| car.transform.translation));
                }
                if train.stands() && !is_someone_there {
                    train.waits_s += dt;
                    // One that goes the same way will be gone in a while.
                    let patience = if is_opposed { 1.0 } else { FOLLOWS_FOR };
                    let has_waited = train.waits_s > rules.gives_way_after_s.max(1.0) * patience;
                    if has_waited && (waits_for_train || at_the_end) && asks {
                        let waited_s = train.waits_s;
                        self.go_back(index);
                        self.watch.gave_way += 1;
                        if let Some(train) = self.trains.get_mut(index) {
                            // It has another while to wait the other way round.
                            train.waits_s = if waited_s > rules.gives_way_after_s * 2.0 {
                                waited_s
                            } else {
                                0.0
                            };
                        }
                        continue;
                    }
                } else {
                    train.waits_s = 0.0;
                }
            }
            let moved_m = train.speed_m_s * dt;
            if moved_m <= 0.0 {
                continue;
            }
            train.from_stop_m += moved_m;
            train.gone_m += moved_m;
            train.consist.advance(&self.rails, moved_m);
            let middles_m = train.middles_m();
            for (behind_m, car) in middles_m.into_iter().zip(&mut train.cars) {
                let Some((place, heading_rad, transform)) = rest_on(
                    &train.consist,
                    &self.rails,
                    behind_m,
                    car.vehicle.length_m(),
                    car.vehicle.faces_back,
                ) else {
                    continue;
                };
                let step_m = transform.translation.distance(car.transform.translation);
                self.watch.largest_step_m = self.watch.largest_step_m.max(step_m);
                (car.place, car.heading_rad, car.transform) = (place, heading_rad, transform);
                if let Some(shown) = world.get_mut::<Transform>(car.entity) {
                    *shown = transform;
                }
                if let Some(body) = car.body {
                    let _ = physics.set_body_transform(body, transform);
                }
            }
        }
        for index in leaving.into_iter().rev() {
            let train = self.trains.remove(index);
            Self::remove(&train, world, physics);
            self.watch.left += 1;
        }
    }

    /// Gives a train that comes to the end of its way more of it, where more
    /// ground has arrived.
    fn lead_on(&mut self, index: usize) {
        let Some(train) = self.trains.get(index) else {
            return;
        };
        if train.is_driven() || !train.is_under_way() || train.turns {
            return;
        }
        let way: Vec<Leg<TileId>> = train.consist.way().collect();
        let Some(last) = way
            .last()
            .copied()
            .or(train.consist.nose().map(|(leg, _)| leg))
        else {
            return;
        };
        let ends = self.rails.starts().contains(&last.back());
        if ends {
            return;
        }
        let seed = train.id ^ train.gone_m as u64;
        if let Some(more) = self.plan(train.id, last, train.load, seed)
            && let Some(train) = self.trains.get_mut(index)
        {
            train.consist.go_by(way.into_iter().chain(more), true);
        }
    }

    /// Has a train that stood in a yard set out, one way or the other.
    fn set_out(&mut self, index: usize) {
        let Some(train) = self.trains.get(index) else {
            return;
        };
        let (id, load) = (train.id, train.load);
        let Some((nose, _)) = train.consist.nose() else {
            return;
        };
        let mut back = train.consist.clone();
        back.turn_back(&self.rails);
        let other = back.nose().map(|(leg, _)| leg);
        let seed = id ^ self.ticks;
        let way = self.plan(id, nose, load, seed);
        let (way, turns) = match way {
            Some(way) => (Some(way), false),
            None => (
                other.and_then(|other| self.plan(id, other, load, seed)),
                true,
            ),
        };
        let Some(train) = self.trains.get_mut(index) else {
            return;
        };
        match way {
            Some(way) => {
                if turns {
                    train.turn_back(&self.rails);
                }
                train.consist.go_by(way, true);
                train.rests_s = None;
                train.waits_s = 0.0;
            }
            None => train.rests_s = Some(TRY_AGAIN_S * 4.0),
        }
    }

    /// Has a train go back the way it came, if there is a way for it.
    fn go_back(&mut self, index: usize) {
        let Some(train) = self.trains.get(index) else {
            return;
        };
        let mut back = train.consist.clone();
        back.turn_back(&self.rails);
        let Some((nose, _)) = back.nose() else {
            return;
        };
        let was_at_station = train.turns;
        let way = self.plan(train.id, nose, train.load, train.id ^ self.ticks);
        if was_at_station && way.is_none() {
            // It stands well where it is until there is one.
            return;
        }
        let Some(train) = self.trains.get_mut(index) else {
            return;
        };
        train.turn_back(&self.rails);
        train.consist.go_by(way.unwrap_or_default(), true);
        if was_at_station {
            train.turns = false;
            train.stood_s = None;
            train.from_stop_m = 0.0;
            self.watch.turned_back += 1;
        }
    }

    /// Closes the crossings that trains come to, and has their horns sound
    /// before them.
    fn close_crossings(&mut self) {
        let mut near: Vec<(DVec3, bool)> = Vec::new();
        for train in &mut self.trains {
            let is_laid_by =
                !train.is_driven() && (!train.is_under_way() || train.turns && train.stands());
            let ahead_m = if is_laid_by {
                0.0
            } else {
                (train.speed_m_s * self.rules.crossings_close_s.max(0.0)).max(CLOSES_AT_LEAST_M)
            };
            let mut behind_m = 0.0;
            while behind_m <= train.consist.length_m() {
                near.extend(
                    train
                        .consist
                        .at(&self.rails, behind_m)
                        .map(|(at, _)| (at, true)),
                );
                behind_m += CROSSING_STEP_M;
            }
            let ahead = train.ahead(&self.rails, ahead_m, CROSSING_STEP_M);
            let hoots_m = train.speed_m_s * HORN_BEFORE_S;
            if !train.is_driven() && !train.stands() {
                // Those that lie close together are hooted for once, and each of them again only
                // when the train comes back.
                let is_ahead = |place: DVec3, within_m: f64| {
                    (ahead.iter()).any(|(at_m, (at, _))| {
                        *at_m < within_m && at.distance(place) < AT_CROSSING_M
                    })
                };
                train
                    .hooted
                    .0
                    .retain(|place| is_ahead(*place, f64::INFINITY));
                let known = train.hooted.0.len();
                let coming = (self.crossings.places())
                    .filter(|place| !train.hooted.0.contains(place) && is_ahead(*place, hoots_m));
                let coming: Vec<DVec3> = coming.collect();
                let is_alone = coming.iter().any(|place| {
                    let mut hooted = train.hooted.0.iter().take(known);
                    hooted.all(|before| before.distance(*place) > OUT_OF_SIGHT_M * 0.3)
                });
                train.hooted.0.extend(coming);
                if is_alone {
                    train.hooted.1 = 0.0;
                    self.horns
                        .extend(train.cars.first().map(|car| car.transform.translation));
                }
            }
            near.extend(
                ahead
                    .into_iter()
                    .map(|(at_m, (at, _))| (at, at_m <= TAKEN_AHEAD_M)),
            );
        }
        self.crossings.close(|place| {
            near.iter()
                .filter(|(at, _)| at.distance(place) < AT_CROSSING_M)
                .map(|(_, taken)| *taken)
                .reduce(|one, other| one || other)
        });
    }

    /// Where cars must not go, and whether a train is there.
    pub(super) fn closed(&self) -> impl Iterator<Item = (Geodetic, bool)> + '_ {
        self.crossings.closed()
    }

    /// The trains under way, as whoever is in their way meets them, with
    /// `reach_m` past the sides and ends of each car, in metres.
    pub(super) fn oncoming(&self, reach_m: f32) -> impl Iterator<Item = Oncoming> + '_ {
        let moving = self.trains.iter().filter(|train| !train.stands());
        moving.flat_map(move |train| {
            train.cars.iter().map(move |car| {
                let rotation = car.transform.rotation;
                let ahead = if car.vehicle.faces_back { 1.0 } else { -1.0 };
                let speed_m_s = train.speed_m_s as f32;
                Oncoming {
                    by: train.driver.map(|(peer, _)| peer),
                    name: "a train",
                    in_traffic: true,
                    middle: car.transform.translation,
                    rotation,
                    velocity: rotation * Vec3::new(0.0, 0.0, ahead * speed_m_s),
                    half_m: (
                        car.vehicle.size.x * 0.5 + reach_m,
                        car.vehicle.size.z * 0.5 + reach_m,
                    ),
                }
            })
        })
    }

    /// The trains as whoever rides one has them.
    pub(super) fn carriers(&self) -> impl Iterator<Item = Carrier> + '_ {
        self.trains.iter().filter_map(|train| {
            let is_freight = train.load == Load::Freight;
            // In the middle of the second car, or between two cars of goods.
            let car = train.cars.get(1)?;
            let place = if is_freight {
                let ahead_m = car.vehicle.length_m() * 0.5 + COUPLING_M * 0.5;
                moved(raised(car.place, 1.2), car.heading_rad, -ahead_m, 0.0)
            } else {
                raised(car.place, CAB_M)
            };
            let front = train.cars.first()?;
            let ahead = 0.36;
            let cab_m = front.vehicle.length_m() * ahead;
            let cab = Cab {
                place: moved(raised(front.place, CAB_M), front.heading_rad, cab_m, 0.0),
                doors: front.beside(ahead),
                is_free: train.stands() && !train.is_driven(),
            };
            let doors: Vec<Geodetic> = if is_freight {
                train
                    .cars
                    .iter()
                    .skip(1)
                    .flat_map(|car| car.beside(-0.5))
                    .collect()
            } else {
                train.passenger_doors().collect()
            };
            let is_open = if is_freight {
                train.speed_m_s < JUMPS_ON_M_S
            } else {
                train.stands() && (train.stood_s.is_some() || train.is_driven())
            };
            Some(Carrier {
                id: train.id,
                name: if is_freight { "freight train" } else { "train" },
                place,
                heading_rad: if is_freight || train.is_driven() {
                    front.heading_rad
                } else {
                    car.heading_rad
                },
                speed_m_s: train.speed_m_s,
                doors,
                is_open,
                runs: true,
                fare: if is_freight { 0.0 } else { self.rules.fare },
                called_by: None,
                cab: Some(cab),
            })
        })
    }

    /// The name of the station a train comes to next, of `stations`, and how
    /// far off that is, in metres.
    pub(super) fn next_station(
        &self,
        id: u64,
        stations: &[(String, Geodetic)],
    ) -> Option<(String, f64)> {
        let train = self.trains.iter().find(|train| train.id == id)?;
        if train.load == Load::Freight {
            return None;
        }
        let front = train.cars.first()?;
        let frame = LocalFrame::at(front.place);
        let (sin, cos) = front.heading_rad.sin_cos();
        let nearest = |way: f64| {
            stations
                .iter()
                .map(|(name, at)| {
                    let local = frame.to_local(at.to_ecef());
                    let ahead_m = (local.x * sin - local.z * cos) * way;
                    (ahead_m, local.x.hypot(local.z), name)
                })
                .filter(|(ahead_m, away_m, _)| {
                    // The one it stands at is not the next, and one far to a
                    // side is on another line.
                    *ahead_m > AT_STATION_M && *ahead_m > away_m * 0.7
                })
                .min_by(|a, b| a.1.total_cmp(&b.1))
                .map(|(_, away_m, name)| (name.clone(), away_m))
        };
        nearest(1.0).or_else(|| nearest(-1.0))
    }

    /// Whether the driver of a train has to brake by now to stand `away_m` metres farther on.
    pub(super) fn has_to_brake(&self, id: u64, away_m: f64) -> bool {
        let hardest_m_s2 = self.rules.hardest_braking_m_s2.max(0.1);
        self.trains.iter().any(|train| {
            let stops_m = train.speed_m_s * train.speed_m_s * 0.5 / hardest_m_s2;
            train.id == id && stops_m * cab::BRAKES_EARLY + cab::BRAKES_BEFORE_M > away_m
        })
    }

    fn note(&mut self) {
        let watch = &mut self.watch;
        let count = |which: &dyn Fn(&&Train) -> bool| self.trains.iter().filter(which).count();
        watch.trains = self.trains.len();
        watch.passengers = count(&|train| train.load == Load::Passengers);
        watch.in_yards = count(&|train| !train.is_under_way());
        watch.at_stations = count(&|train| train.stood_s.is_some());
        watch.gates = self.crossings.count();
        let first = self.trains.iter().find(|train| train.is_under_way());
        watch.first_speed_m_s = first.map_or(0.0, |train| train.speed_m_s);
        let front = |train: &Train| train.cars.first().map(|car| car.place);
        watch.first = first.and_then(front);
        let resting = self.trains.iter().find(|train| !train.is_under_way());
        watch.first_in_yard = resting.and_then(front);
    }

    /// Counts the trains that touch each other.
    fn touching(&self) -> BTreeSet<(u64, u64)> {
        let mut met = BTreeSet::new();
        for (index, one) in self.trains.iter().enumerate() {
            for other in self.trains.iter().skip(index + 1) {
                let touch = one.cars.iter().any(|car| {
                    let back = car.transform.rotation.inverse();
                    other.cars.iter().any(|its| {
                        let offset = its.transform.translation - car.transform.translation;
                        let offset = back * offset.as_vec3();
                        let long_m = (car.vehicle.size.z + its.vehicle.size.z) * 0.5;
                        // Their middles are over each other's track.
                        offset.x.abs() < 1.2 && offset.y.abs() < 3.0 && offset.z.abs() < long_m
                    })
                });
                if touch {
                    met.insert((one.id, other.id));
                }
            }
        }
        met
    }
}

impl Train {
    /// Where the doors of its cars for people are heard, in Earth-centred metres.
    fn doors_heard(&self) -> impl Iterator<Item = DVec3> + '_ {
        use ow_session::StandIn::{CabCar, PassengerCar};
        let cars = self.cars.iter();
        cars.filter(|car| matches!(car.vehicle.kind, CabCar | PassengerCar))
            .map(|car| car.transform.translation)
    }

    /// Where someone stands who gets off by one of the doors of its cars for
    /// people.
    fn passenger_doors(&self) -> impl Iterator<Item = Geodetic> + '_ {
        use ow_session::StandIn::{CabCar, PassengerCar};
        let cars = self.cars.iter().enumerate();
        cars.filter(|(_, car)| matches!(car.vehicle.kind, CabCar | PassengerCar))
            .flat_map(|(number, car)| {
                // The front door of the first car is the driver's.
                let doors = DOORS.into_iter();
                doors
                    .filter(move |ahead| number > 0 || *ahead < 0.0)
                    .flat_map(|ahead| car.beside(ahead))
            })
    }
}

fn straights(line: &TrackLine) -> impl Iterator<Item = (DVec3, DVec3)> + '_ {
    line.points.windows(2).filter_map(|pair| match pair {
        [a, b] => Some((*a, *b)),
        _ => None,
    })
}

/// How far from the nose of a train or tram somebody is at most whom it may have to brake for, in
/// metres: more than the fastest takes to stop.
const BRAKES_FOR_WITHIN_M: f64 = 1_500.0;

/// Whether anyone is in the way of a train at a place on its track.
fn is_on_the_way(people: &[DVec3], at: DVec3, way: DVec3) -> bool {
    let up = at.normalize_or(DVec3::Y);
    people.iter().any(|person| {
        let offset = *person - at;
        let above_m = offset.dot(up);
        let ahead_m = offset.dot(way);
        let aside_m = (offset - up * above_m - way * ahead_m).length();
        ahead_m.abs() <= LOOK_STEP_M * 0.5
            && above_m.abs() < IN_THE_WAY_M.1
            && aside_m < IN_THE_WAY_M.0
    })
}

impl PlayServer {
    /// Runs the trains for a tick.
    pub(super) fn step_railway(&mut self, dt: f64, context: &mut ServerContext<'_>) {
        let watchers = self.watchers();
        let world = &mut *context.world;
        let physics = context.ports.physics.as_mut();
        self.railway.settle(&self.ground, world, physics);
        if self.railway.rules.running <= 0.0 || self.railway.rails.is_empty() {
            for train in std::mem::take(&mut self.railway.trains) {
                Railway::remove(&train, world, physics);
            }
            self.railway.crossings.close(|_| None);
        } else {
            let noses = self.railway.trains.iter();
            let noses = noses.filter_map(|train| train.cars.first());
            let noses: Vec<Geodetic> = noses.map(|car| car.place).collect();
            let people = self.on_the_tracks(&noses);
            let aboard: BTreeSet<u64> = self
                .players
                .values()
                .filter_map(|player| player.bus.map(|seat| seat.bus))
                .collect();
            let railway = &mut self.railway;
            let before = railway.trains.len();
            railway.ticks += 1;
            if railway.ticks.is_multiple_of(DUE_EVERY_TICKS) {
                let since_s = dt * DUE_EVERY_TICKS as f64;
                railway.bring_in(since_s, &watchers, world, physics);
            }
            if railway.ticks % YARDS_EVERY_TICKS == 1 {
                railway.fill_yards(&watchers, world, physics);
            }
            railway.sit_in_cabs();
            railway.drive(dt, &watchers, (&people, &aboard), world, physics);
            if railway.ticks.is_multiple_of(CROSSINGS_EVERY_TICKS) {
                railway.close_crossings();
            }
            // One that another server's ground has begun under is that server's.
            if !self.ceded.is_empty() {
                let ceded = &self.ceded;
                self.railway.trains.retain(|train| {
                    let stays = train
                        .cars
                        .iter()
                        .any(|car| !Self::is_ceded(ceded, car.place.to_ecef()));
                    if !stays {
                        Railway::remove(train, world, physics);
                    }
                    stays
                });
            }
            if before == 0 && !self.railway.trains.is_empty() {
                context
                    .ports
                    .telemetry
                    .log(Severity::Info, "play", "a train is on its way");
            }
        }
        self.railway
            .crossings
            .step(dt, &watchers, context.world, context.ports.physics.as_mut());
        for at in std::mem::take(&mut self.railway.horns) {
            self.noise.make(NoiseKind::TrainHorn, at, 0.0);
        }
        for at in std::mem::take(&mut self.railway.doors) {
            self.noise.make(NoiseKind::TrainDoors, at, 0.0);
        }
        if self.railway.ticks.is_multiple_of(CROSSINGS_EVERY_TICKS) {
            self.note_met_by_trains();
        }
        self.railway.note();
        context.world.insert_resource(self.railway.watch);
    }

    /// Where whoever and whatever trams and trains brake for is, in Earth-centred metres, as far
    /// as it is near one of these places of theirs.
    pub(super) fn on_the_tracks(&self, noses: &[Geodetic]) -> Vec<DVec3> {
        let is_near = |place: &Geodetic| {
            let mut noses = noses.iter();
            noses.any(|nose| apart_within(*place, *nose, BRAKES_FOR_WITHIN_M).is_some())
        };
        let players = self
            .players
            .values()
            .filter(|player| player.world_known && !player.is_carried())
            .map(|player| player.place);
        let cars = self.cars.iter().filter(|unit| !unit.gone);
        let places = players
            .chain(cars.map(|unit| unit.place))
            .chain(self.crafts.iter().map(|unit| unit.place));
        let mut people: Vec<DVec3> = places
            .filter(is_near)
            .map(|place| place.to_ecef())
            .collect();
        // And for cars that stand on the track, by their middles and ends.
        people.extend(
            self.traffic
                .places()
                .filter(|(_, place, ..)| is_near(place))
                .flat_map(|(_, place, heading_rad, half_m)| {
                    [-half_m, 0.0, half_m]
                        .map(|ahead_m| moved(place, heading_rad, ahead_m, 0.0).to_ecef())
                }),
        );
        people
    }

    /// Counts the cars that trains have gone into, and the trains that have
    /// gone into each other.
    fn note_met_by_trains(&mut self) {
        let mut met = self.railway.touching();
        let trains = met.difference(&self.railway.met).count() as u32;
        let mut cars = BTreeSet::new();
        for oncoming in self.railway.oncoming(0.0) {
            let back = oncoming.rotation.inverse();
            for (car, place, ..) in self.traffic.places() {
                let offset = back * (place.to_ecef() - oncoming.middle).as_vec3();
                if offset.x.abs() < oncoming.half_m.0
                    && offset.z.abs() < oncoming.half_m.1
                    && offset.y.abs() < 2.0
                {
                    cars.insert((0, car));
                }
            }
        }
        self.railway.watch.met_trains += trains;
        self.railway.watch.met_cars += cars.difference(&self.railway.met).count() as u32;
        met.extend(cars);
        self.railway.met = met;
    }
}
