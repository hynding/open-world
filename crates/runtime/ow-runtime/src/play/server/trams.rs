//! Trams: they run on the tracks the map marks as theirs, stand at each stop
//! and go back from the end of the line on the other track.
//!
//! They come in where the tracks around the players begin and leave where
//! those end, out of sight. Cars wait for them at crossings and they do not
//! wait for cars, but they brake for whoever is on the track.

use super::PlayServer;
use super::railway::{Controls, DRIVEN_FASTER, ROLLS_M_S2, TRACK_ENDS, limit_words};
use super::struck::Oncoming;
use super::traffic::{Cab, car_body, car_transform, tile_seed};
use crate::play::GroundTiles;
use crate::{ServerContext, spawn_replicated};
use ow_built::{BuiltTile, FittingKind, RoadKind, Trains};
use ow_entity::{Entity, World};
use ow_geo::{Geodetic, LocalFrame, TileId};
use ow_math::{DVec3, SeededRng, Transform, Vec3};
use ow_port_net::PeerId;
use ow_port_physics::{BodyId, PhysicsPort};
use ow_port_telemetry::Severity;
use ow_session::{Appearance, StandIn};
use ow_sound::NoiseKind;
use ow_traffic::{Consist, Leg, PieceId, Rails, TrackLine, TramRules};
use std::collections::{BTreeMap, BTreeSet};

/// The size of each half of a car, which bends in its middle: width, height
/// and length, in metres.
const HALF_CAR_M: Vec3 = Vec3::new(2.65, 3.6, 13.3);
/// How many cars there are to a tram.
const CARS: usize = 2;
/// The room between the two halves of a car, and between two cars, in metres.
const BETWEEN_M: (f64, f64) = (0.3, 0.7);
/// How far apart the places are at which each half rests on the track, as a
/// share of its length.
const RESTS_SHARE: f64 = 0.7;
/// How far the rails are above the middle of the track, in metres.
const RAIL_UP_M: f64 = 0.1;
/// What trams are painted.
const PAINT: [f32; 4] = [0.62, 0.64, 0.66, 1.0];
/// How near to a player a tram may come in or go, in metres.
const OUT_OF_SIGHT_M: f64 = 170.0;
/// How often it is asked whether a tram is due, in ticks.
const DUE_EVERY_TICKS: u64 = 30;
/// How far ahead a driver looks, in metres.
const LOOKS_M: f64 = 260.0;
/// How far a tram has gone from a stop before its driver minds the next, in
/// metres.
const STOPS_APART_M: f64 = 40.0;
/// How near a stop a tram that stands counts as at it, in metres.
const AT_STOP_M: f64 = 1.5;
/// Whoever stands so near where trams stop, as high as their floors to within so much, and as
/// near a track, waits on the platform, in metres.
const ON_PLATFORM_M: f64 = 60.0;
const FLOOR_WITHIN_M: f64 = 0.8;
const BY_TRACK_M: f64 = 7.0;
/// How far along the track a tram is looked for that comes to a platform, in metres.
const FORESEEN_M: f64 = 8_000.0;
/// The slowest speed that counts as moving, in metres per second.
const STANDS_BELOW_M_S: f64 = 0.15;
/// The end of the track is the end of the line if there is a stop no farther
/// from it than this, in metres.
const TERMINUS_WITHIN_M: f64 = 120.0;
/// The gap a tram leaves to another, in metres.
const TRAMS_APART_M: f64 = 15.0;
/// The clear track a tram waits for before it goes back from the end of the
/// line against the way others come, in metres.
const CLEAR_TO_CROSS_M: f64 = 380.0;
/// How far ahead of a tram the track is as good as taken, in metres.
const TAKEN_AHEAD_M: f64 = 12.0;
/// The longest way back from the end of the line to the track for that way,
/// in metres.
const COMES_BACK_WITHIN_M: f64 = 900.0;
/// How far from the middle of the track someone is in a tram's way, and how
/// far above or below it, in metres.
const IN_THE_WAY_M: (f64, f64) = (1.75, 2.5);
/// The gap a tram leaves to someone on the track, in metres.
const SHORT_OF_SOMEONE_M: f64 = 4.0;
/// How far apart the places are at which a tram and its way are looked at,
/// in metres: no car slips between two of them.
const LOOK_STEP_M: f64 = 2.5;
/// Where the doors of each half are, as a share of its length ahead of its
/// middle.
const DOORS: [f64; 2] = [-0.2, 0.2];
/// Where the driver sits, in the same way.
const CAB_AHEAD: f64 = 0.42;
/// How long before a tram or a train sets off its doors begin to shut, in seconds.
const DOORS_SHUT_BEFORE_S: f64 = 3.0;
/// How far the floor of a tram is above the rails, in metres. Platforms are
/// as high.
const FLOOR_M: f64 = 1.0;
/// How far from the side of a tram someone getting off is put, in metres.
const OFF_ASIDE_M: f64 = 0.9;

/// How far from the side of a tram people wait for it, in metres.
const WAITS_ASIDE_M: f64 = 1.5;
/// How near the middle of a track something is on it, and how far from it
/// someone is clear of the trams on it, in metres. Both are measured in
/// space, from someone on a platform too.
const ON_TRACK_M: f64 = 3.0;
const CLEAR_OF_TRACK_M: f64 = 2.2;
/// How far from the door of a tram the path someone walks on along may be,
/// in metres: platforms are away from the pavement.
const PATH_WITHIN_M: f64 = 22.0;
/// The most stops someone rides: they are farther apart than those of buses.
const RIDES_MOST: u64 = 2;

/// What the trams have done in a session, kept as a resource of the server's
/// world for checks and tools to read.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct TramWatch {
    /// How many are out.
    pub trams: usize,
    /// How many stand at a stop.
    pub at_stops: usize,
    /// How many times one has stood at a stop.
    pub stops: u32,
    /// How many times one has turned back at the end of the line.
    pub turned_back: u32,
    /// How many of them go against the way of the track they are on.
    pub against: usize,
    /// How many times a player has got on, and off.
    pub got_on: u32,
    /// See [`TramWatch::got_on`].
    pub got_off: u32,
    /// How many times one has gone into a car of the traffic.
    pub met_cars: u32,
    /// How fast the first of them goes, in metres per second.
    pub first_speed_m_s: f64,
    /// The farthest one has moved in a tick, in metres.
    pub largest_step_m: f64,
    /// Where the nose of the first of them is.
    pub first: Option<Geodetic>,
}

/// How long a tram or a train that stands for so long at a stop has stood there when its doors
/// begin to shut, in seconds.
pub(super) fn doors_shut_at_s(stands_s: f64) -> f64 {
    (stands_s - DOORS_SHUT_BEFORE_S).max(stands_s * 0.5)
}

/// Half a car of a tram, as it is shown.
struct Half {
    entity: Entity,
    body: Option<BodyId>,
    place: Geodetic,
    heading_rad: f64,
}

struct Tram {
    id: u64,
    consist: Consist<TileId>,
    halves: Vec<Half>,
    speed_m_s: f64,
    /// How long it has stood at the stop it is at, in seconds.
    stood_s: Option<f64>,
    /// Whether it has still to go back from the end of the line.
    turns: bool,
    /// How far it has gone from the stop it was at last, in metres.
    from_stop_m: f64,
    /// Who drives it and what they do.
    driver: Option<(PeerId, Controls)>,
    /// The fastest it may go now, in metres per second.
    allowed_m_s: f64,
    /// Whether it stands at the end of the line and there is room to go back.
    may_turn: bool,
}

/// The trams and their tracks.
pub(super) struct Trams {
    pub(super) rules: TramRules,
    rails: Rails<TileId>,
    settled: BTreeSet<TileId>,
    trams: Vec<Tram>,
    /// How long until a tram is due where tracks begin, in seconds.
    due: BTreeMap<Leg<TileId>, f64>,
    ticks: u64,
    made: u64,
    /// The cars that trams are in now.
    met: BTreeSet<u64>,
    /// The lines of the tracks of each tile, and where trams stop on them.
    laid: BTreeMap<TileId, (Vec<TrackLine>, Vec<DVec3>)>,
    /// Where people may wait for trams, on each side of the track.
    waits: Vec<Geodetic>,
    /// What the players who drive do, by the numbers of the trams.
    pub(super) controls: BTreeMap<u64, (PeerId, Controls)>,
    /// Where bells and horns have sounded since this was last asked.
    horns: Vec<DVec3>,
    /// What else has been heard of them since, and where.
    heard: Vec<(NoiseKind, DVec3)>,
    pub(super) watch: TramWatch,
}

/// How long a tram is, in metres.
fn length_m() -> f64 {
    let half_m = f64::from(HALF_CAR_M.z);
    CARS as f64 * (half_m * 2.0 + BETWEEN_M.0) + (CARS - 1) as f64 * BETWEEN_M.1
}

/// How far behind the nose the middle of each half is, in metres.
fn middles_m() -> impl Iterator<Item = f64> {
    let half_m = f64::from(HALF_CAR_M.z);
    let car_m = half_m * 2.0 + BETWEEN_M.0 + BETWEEN_M.1;
    (0..CARS).flat_map(move |car| {
        [half_m * 0.5, half_m * 1.5 + BETWEEN_M.0].map(|at_m| car as f64 * car_m + at_m)
    })
}

/// How far a place is from the straight line between two others, in metres.
pub(super) fn off_line(at: DVec3, a: DVec3, b: DVec3) -> f64 {
    let way = b - a;
    let share = (at - a).dot(way) / way.dot(way).max(1e-9);
    at.distance(a + way * share.clamp(0.0, 1.0))
}

fn geodetic(at: DVec3) -> Geodetic {
    Geodetic::from_ecef(at)
}

/// The tracks of a tile that trams run on or cross over by, and where trams
/// stop on them.
fn tracks_of(tile: &BuiltTile) -> (Vec<TrackLine>, Vec<DVec3>) {
    let at = |longitude_deg: f64, latitude_deg: f64, height_m: f32| {
        Geodetic::from_degrees(latitude_deg, longitude_deg, f64::from(height_m) + RAIL_UP_M)
            .to_ecef()
    };
    let lines = tile
        .roads
        .iter()
        .filter(|road| road.kind == RoadKind::Rail && road.trains == Trains::None)
        .map(|road| TrackLine {
            points: road
                .points
                .iter()
                .map(|p| at(p.point.longitude_deg, p.point.latitude_deg, p.height_m))
                .collect(),
            one_way: road.one_way,
            main: false,
        })
        .collect();
    let stops = tile
        .standing
        .iter()
        .filter(|thing| thing.kind == FittingKind::TramStop)
        .map(|thing| {
            at(
                thing.point.longitude_deg,
                thing.point.latitude_deg,
                thing.base_m,
            )
        })
        .collect();
    (lines, stops)
}

impl Tram {
    /// The doors of its halves, as they are heard.
    fn doors_heard(&self) -> impl Iterator<Item = (NoiseKind, DVec3)> + '_ {
        let halves = self.halves.iter();
        halves.map(|half| (NoiseKind::TrainDoors, half.place.to_ecef()))
    }

    /// Where someone stands who gets off by one of its doors.
    fn doors(&self) -> impl Iterator<Item = Geodetic> + '_ {
        self.halves.iter().flat_map(|half| {
            DOORS.into_iter().flat_map(move |ahead| {
                [-1.0, 1.0].map(move |side| {
                    let aside_m = f64::from(HALF_CAR_M.x) * 0.5 + OFF_ASIDE_M;
                    moved(
                        on_the_floor(half.place),
                        half.heading_rad,
                        ahead * f64::from(HALF_CAR_M.z),
                        side * aside_m,
                    )
                })
            })
        })
    }

    /// Places along its length and along the way it goes for so many metres,
    /// with how far ahead of its nose each is and which way the track goes.
    fn along(&self, rails: &Rails<TileId>, ahead_m: f64) -> Vec<(f64, (DVec3, DVec3))> {
        let mut found = Vec::new();
        let mut behind_m = 0.0;
        while behind_m <= length_m() {
            found.extend(self.consist.at(rails, behind_m).map(|at| (-behind_m, at)));
            behind_m += LOOK_STEP_M;
        }
        let (legs, end_m) = self.consist.ahead(rails, ahead_m);
        let end_m = end_m.unwrap_or(f64::MAX).min(ahead_m);
        for (leg, start_m) in legs {
            let mut at_m = start_m.max(0.0);
            let until_m = (start_m + rails.length_m(leg.piece)).min(end_m);
            while at_m < until_m {
                found.extend(rails.at(leg, at_m - start_m).map(|at| (at_m, at)));
                at_m += LOOK_STEP_M;
            }
        }
        found
    }

    /// The track it needs to come back from the end of the line, against the
    /// way of the others, until it is on its own side. Empty for one that is
    /// not near the end. With it, how far from the end it is, in metres,
    /// which is less than nothing for one that is on the way back: who is
    /// nearer goes first.
    fn needs_to_come_back(&self, rails: &Rails<TileId>) -> (f64, Vec<PieceId<TileId>>) {
        let mut back = self.consist.clone();
        let mut from_end_m = -1.0;
        if back.is_on_its_side(rails) {
            let Some(end_m) = back.ahead(rails, LOOKS_M).1 else {
                return (f64::INFINITY, Vec::new());
            };
            from_end_m = end_m;
            back.advance(rails, (end_m - 1.0).max(0.0));
            back.turn_back(rails);
        }
        let (legs, _) = back.ahead(rails, COMES_BACK_WITHIN_M);
        let needed = legs
            .into_iter()
            .take_while(|(leg, _)| !rails.runs(*leg))
            .map(|(leg, _)| leg.piece)
            .collect();
        (from_end_m, needed)
    }

    /// Where it is driven from.
    fn cab(&self) -> Option<Cab> {
        let front = self.halves.first()?;
        let floor = on_the_floor(front.place);
        let ahead_m = CAB_AHEAD * f64::from(HALF_CAR_M.z);
        let aside_m = f64::from(HALF_CAR_M.x) * 0.5 + OFF_ASIDE_M;
        Some(Cab {
            place: moved(floor, front.heading_rad, ahead_m, 0.0),
            doors: [-1.0, 1.0].map(|side| moved(floor, front.heading_rad, ahead_m, side * aside_m)),
            is_free: self.speed_m_s < STANDS_BELOW_M_S && self.driver.is_none(),
        })
    }

    fn is_at_stop(&self) -> bool {
        self.stood_s.is_some()
    }
}

/// The floor of a tram that is at a place.
fn on_the_floor(place: Geodetic) -> Geodetic {
    let height_m = place.height_m + FLOOR_M;
    Geodetic { height_m, ..place }
}

/// A place so many metres ahead of and to the right of another, as someone
/// there who faces a compass direction has it.
pub(super) fn moved(place: Geodetic, heading_rad: f64, ahead_m: f64, right_m: f64) -> Geodetic {
    let (sin, cos) = heading_rad.sin_cos();
    let (east, north) = (sin * ahead_m + cos * right_m, cos * ahead_m - sin * right_m);
    let at = geodetic(LocalFrame::at(place).to_world(DVec3::new(east, 0.0, -north)));
    Geodetic::new(at.latitude_rad, at.longitude_rad, place.height_m)
}

/// The speed from which something can stop within a gap, in metres per
/// second.
pub(super) fn stops_within_m_s(gap_m: f64, braking_m_s2: f64) -> f64 {
    (2.0 * braking_m_s2.max(0.1) * gap_m.max(0.0)).sqrt()
}

impl Trams {
    pub(super) fn new(rules: TramRules) -> Self {
        Self {
            rules,
            rails: Rails::default(),
            settled: BTreeSet::new(),
            trams: Vec::new(),
            due: BTreeMap::new(),
            ticks: 0,
            made: 0,
            met: BTreeSet::new(),
            laid: BTreeMap::new(),
            waits: Vec::new(),
            controls: BTreeMap::new(),
            horns: Vec::new(),
            heard: Vec::new(),
            watch: TramWatch::default(),
        }
    }

    /// The bodies of the trams.
    pub(super) fn bodies(&self) -> impl Iterator<Item = BodyId> {
        self.trams
            .iter()
            .flat_map(|tram| tram.halves.iter().filter_map(|half| half.body))
    }

    /// Lays the track of tiles that have arrived and lifts that of tiles that
    /// have gone.
    fn settle(&mut self, ground: &GroundTiles) {
        let here: BTreeSet<TileId> = ground.built_tiles().map(|tile| tile.id).collect();
        if here == self.settled {
            return;
        }
        let gone: Vec<TileId> = self.settled.difference(&here).copied().collect();
        for tile in gone {
            self.rails.lift(tile);
            self.laid.remove(&tile);
        }
        for tile in ground.built_tiles() {
            if !self.settled.contains(&tile.id) {
                let (lines, stops) = tracks_of(tile);
                if !lines.is_empty() {
                    self.rails.lay(tile.id, &lines, &stops);
                    self.laid.insert(tile.id, (lines, stops));
                }
            }
        }
        self.settled = here;
        self.waits = self.beside_the_stops();
        let entries: BTreeSet<Leg<TileId>> = self.rails.entries().into_iter().collect();
        self.due.retain(|leg, _| entries.contains(leg));
        for leg in entries {
            // The first is some way off, but not always the same way.
            let seed = tile_seed(leg.piece.0) ^ leg.piece.1 as u64;
            let share = SeededRng::new(seed).next_f64();
            self.due
                .entry(leg)
                .or_insert(share * self.rules.every_s.max(1.0));
        }
    }

    /// The places on both sides of the track at each stop where someone can
    /// stand: not those between two tracks that are close.
    fn beside_the_stops(&self) -> Vec<Geodetic> {
        let mut places = Vec::new();
        for stop in self.laid.values().flat_map(|(_, stops)| stops) {
            let nearest = self
                .pieces()
                .map(|(a, b)| (off_line(*stop, a, b), b - a))
                .min_by(|(one, _), (other, _)| one.total_cmp(other));
            let Some((_, way)) = nearest.filter(|(off_m, _)| *off_m < ON_TRACK_M) else {
                continue;
            };
            let place = geodetic(*stop);
            let way = LocalFrame::at(place).direction_to_local(way);
            let heading_rad = way.x.atan2(-way.z);
            let aside_m = f64::from(HALF_CAR_M.x) * 0.5 + WAITS_ASIDE_M;
            for side in [-1.0, 1.0] {
                let at = moved(on_the_floor(place), heading_rad, 0.0, side * aside_m);
                if !self.is_on_track(at) {
                    places.push(at);
                }
            }
        }
        places
    }

    /// The straight parts of the tracks.
    fn pieces(&self) -> impl Iterator<Item = (DVec3, DVec3)> + '_ {
        self.laid
            .values()
            .flat_map(|(lines, _)| lines)
            .flat_map(|line| line.points.windows(2))
            .filter_map(|pair| match pair {
                [a, b] => Some((*a, *b)),
                _ => None,
            })
    }

    /// Whether a tram that goes by would touch someone at a place.
    pub(super) fn is_on_track(&self, at: Geodetic) -> bool {
        let at = at.to_ecef();
        self.pieces()
            .any(|(a, b)| off_line(at, a, b) < CLEAR_OF_TRACK_M)
    }

    /// Where people may wait for trams.
    pub(super) fn waiting_places(&self) -> &[Geodetic] {
        &self.waits
    }

    /// How long until a tram stops at the platform somebody stands on or at another beside it,
    /// in seconds, nothing for one that is in, and whether it is at another. `None` away from
    /// the stops, and `Some(None)` when none is known to come.
    pub(super) fn comes_in_s(&self, here: Geodetic) -> Option<Option<(f64, bool)>> {
        if self.rules.running <= 0.0 {
            return None;
        }
        let at = here.to_ecef();
        let is_near = |place: DVec3| place.distance(at) < ON_PLATFORM_M;
        let is_on_platform = self.waits.iter().any(|place| {
            (place.height_m - here.height_m).abs() < FLOOR_WITHIN_M && is_near(place.to_ecef())
        });
        let is_by_track = || {
            let mut pieces = self.pieces();
            pieces.any(|(a, b)| off_line(at, a, b) < BY_TRACK_M)
        };
        if !is_on_platform || !is_by_track() {
            return None;
        }
        // The track before the other platforms is farther to the side.
        let is_beside = |(place, way): (DVec3, DVec3)| {
            let reach = way * ON_PLATFORM_M;
            off_line(at, place - reach, place + reach) < BY_TRACK_M
        };
        let stops_at = |stop: (DVec3, DVec3)| is_near(stop.0).then(|| !is_beside(stop));
        let on_the_way = self
            .trams
            .iter()
            .filter(|tram| tram.driver.is_none())
            .filter_map(|tram| {
                let middle = tram.consist.at(&self.rails, length_m() * 0.5);
                let is_in = middle.filter(|_| tram.is_at_stop()).and_then(stops_at);
                is_in.map(|elsewhere| (0.0, elsewhere)).or_else(|| {
                    let (in_s, elsewhere) = self.reaches_in_s(&tram.consist, &stops_at)?;
                    Some((in_s.max(1.0), elsewhere))
                })
            });
        let to_come = self.due.iter().filter_map(|(leg, due_s)| {
            let consist = Consist::new(*leg, 0.5, length_m());
            let (way_s, elsewhere) = self.reaches_in_s(&consist, &stops_at)?;
            Some((due_s.max(0.0) + way_s, elsewhere))
        });
        Some(on_the_way.chain(to_come).min_by(|a, b| a.0.total_cmp(&b.0)))
    }

    /// How long a tram takes to the first stop that `stops_at` has something to say of, in
    /// seconds, with that, if its track leads there.
    fn reaches_in_s(
        &self,
        consist: &Consist<TileId>,
        stops_at: &dyn Fn((DVec3, DVec3)) -> Option<bool>,
    ) -> Option<(f64, bool)> {
        let rules = &self.rules;
        let pace_m_s = rules.speed_m_s.max(1.0);
        // What a stop on the way costs: to stand there, to slow down and to get going.
        let stop_s = rules.stands_s
            + pace_m_s * 0.5 / rules.braking_m_s2.max(0.1)
            + pace_m_s * 0.5 / rules.acceleration_m_s2.max(0.1);
        let half_m = length_m() * 0.5;
        let mut stops = 0.0;
        for (leg, start_m) in consist.ahead(&self.rails, FORESEEN_M).0 {
            for along_m in self.rails.stops(leg) {
                // One that stands at a stop has it under its middle.
                let ahead_m = start_m + along_m + half_m;
                if ahead_m < -AT_STOP_M * 2.0 {
                    continue;
                }
                if let Some(elsewhere) = stops_at(self.rails.at(leg, along_m)?) {
                    return Some((ahead_m.max(0.0) / pace_m_s + stops * stop_s, elsewhere));
                }
                stops += 1.0;
            }
        }
        None
    }

    /// The doors of the trams that stand at a stop now.
    pub(super) fn open_doors(&self) -> impl Iterator<Item = super::traffic::OpenBus> + '_ {
        self.trams
            .iter()
            .filter(|tram| tram.is_at_stop())
            .flat_map(|tram| {
                tram.doors().map(|door| super::traffic::OpenBus {
                    id: tram.id,
                    door,
                    path_within_m: PATH_WITHIN_M,
                    rides_most: RIDES_MOST,
                })
            })
    }

    /// Whether a tram is still out.
    pub(super) fn is_running(&self, id: u64) -> bool {
        self.trams.iter().any(|tram| tram.id == id)
    }

    /// Brings in the trams that are due.
    fn bring_in(
        &mut self,
        dt: f64,
        watchers: &[DVec3],
        world: &mut World,
        physics: &mut dyn PhysicsPort,
    ) {
        for (leg, due_s) in &mut self.due {
            *due_s -= dt;
            if *due_s > 0.0 {
                continue;
            }
            let consist = Consist::new(*leg, 0.5, length_m());
            let Some((at, _)) = consist.at(&self.rails, 0.0) else {
                continue;
            };
            let is_seen = watchers.iter().any(|eye| {
                let tail = consist.at(&self.rails, length_m());
                eye.distance(at) < OUT_OF_SIGHT_M
                    || tail.is_some_and(|(tail, _)| eye.distance(tail) < OUT_OF_SIGHT_M)
            });
            let is_taken = self.trams.iter().any(|tram| {
                middles_m()
                    .chain([0.0, length_m()])
                    .filter_map(|behind_m| tram.consist.at(&self.rails, behind_m))
                    .any(|(other, _)| other.distance(at) < length_m() * 2.0)
            });
            if is_seen || is_taken {
                continue;
            }
            self.made += 1;
            let id = TRAM_IDS | self.made;
            *due_s = self.rules.every_s.max(1.0) * SeededRng::new(id).range(0.8, 1.2);
            let mut halves = Vec::new();
            let with_bodies = physics.capabilities().collisions;
            for (number, behind_m) in middles_m().enumerate() {
                let Some((place, heading_rad, transform)) =
                    rest(&consist, &self.rails, behind_m, number)
                else {
                    continue;
                };
                let body = if with_bodies {
                    car_body(physics, transform, HALF_CAR_M, 0.0)
                } else {
                    None
                };
                let (entity, _) = spawn_replicated(
                    world,
                    transform,
                    Appearance::Figure {
                        kind: StandIn::Tram,
                        size: HALF_CAR_M,
                        color: PAINT,
                        ground_drop: 0.0,
                        dents: ow_session::Dents::NONE,
                    },
                );
                halves.push(Half {
                    entity,
                    body,
                    place,
                    heading_rad,
                });
            }
            self.trams.push(Tram {
                id,
                consist,
                halves,
                speed_m_s: self.rules.speed_m_s * 0.8,
                stood_s: None,
                turns: false,
                from_stop_m: STOPS_APART_M,
                driver: None,
                allowed_m_s: 0.0,
                may_turn: false,
            });
        }
    }

    fn remove(tram: &Tram, world: &mut World, physics: &mut dyn PhysicsPort) {
        for half in &tram.halves {
            world.despawn(half.entity);
            if let Some(body) = half.body {
                let _ = physics.remove_body(body);
            }
        }
    }

    /// Drives every tram for `dt` seconds. `people` are the places of whoever
    /// a tram brakes for.
    fn drive(
        &mut self,
        dt: f64,
        watchers: &[DVec3],
        people: &[DVec3],
        world: &mut World,
        physics: &mut dyn PhysicsPort,
    ) {
        let rules = self.rules;
        let mut leaving = Vec::new();
        let needed: Vec<(f64, Vec<PieceId<TileId>>)> = self
            .trams
            .iter()
            .map(|tram| tram.needs_to_come_back(&self.rails))
            .collect();
        for index in 0..self.trams.len() {
            let Some(tram) = self.trams.get(index) else {
                continue;
            };
            let rails = &self.rails;
            let consist = &tram.consist;
            let mut limit_m_s = rules.speed_m_s.max(0.0);
            let mut hold = |gap_m: f64, braking_m_s2: f64| {
                limit_m_s = limit_m_s.min(stops_within_m_s(gap_m, braking_m_s2));
            };
            let (legs, end_m) = consist.ahead(rails, LOOKS_M);
            // The middle of the tram stops at the stop, unless the track ends
            // first.
            let half_m = length_m() * 0.5;
            let track_m = end_m.map_or(f64::MAX, |end_m| (end_m - 1.0).max(0.0));
            let stop_m = consist
                .stop_ahead_m(rails, -half_m, LOOKS_M)
                .map(|at_m| (at_m + half_m).min(track_m))
                .filter(|_| tram.from_stop_m >= STOPS_APART_M);
            let is_driven = tram.driver.is_some();
            if let Some(gap_m) = stop_m.filter(|_| !is_driven) {
                hold(gap_m, rules.braking_m_s2);
            }
            if end_m.is_some() {
                hold(track_m, rules.braking_m_s2);
            }
            // The track that others need to come back is not gone on to.
            let own_m = needed.get(index).map_or(f64::INFINITY, |(own_m, _)| *own_m);
            for (other, (its_m, pieces)) in needed.iter().enumerate() {
                if other == index || (*its_m, other) > (own_m, index) {
                    continue;
                }
                let shared = legs
                    .iter()
                    .find(|(leg, start_m)| *start_m > 0.0 && pieces.contains(&leg.piece));
                if let Some((_, start_m)) = shared {
                    hold(start_m - TRAMS_APART_M, rules.braking_m_s2);
                }
            }
            let others = || {
                self.trams
                    .iter()
                    .enumerate()
                    .filter(|(other, _)| *other != index)
                    .map(|(_, other)| other)
            };
            for other in others() {
                if let Some(gap_m) = consist.gap_to(rails, &other.consist, LOOKS_M) {
                    // One that comes back over the track across has to have
                    // room to.
                    let gap_m = if other.consist.is_on_its_side(rails) {
                        gap_m - TRAMS_APART_M
                    } else {
                        0.0
                    };
                    hold(gap_m, rules.braking_m_s2);
                }
            }
            let across = legs.iter().any(|(leg, start_m)| {
                !rails.runs(*leg)
                    && *start_m
                        < tram.speed_m_s * tram.speed_m_s * 0.5 / rules.braking_m_s2.max(0.1)
            });
            // Whoever is on the track within the way it would take to stop.
            let brakes_m =
                tram.speed_m_s * tram.speed_m_s * 0.5 / rules.braking_m_s2.max(0.1) + 12.0;
            // Someone who drives looks out for themselves.
            let along = if is_driven {
                Vec::new()
            } else {
                tram.along(rails, brakes_m)
            };
            for (at_m, (at, way)) in along {
                let up = at.normalize_or(DVec3::Y);
                let someone = at_m >= 0.0
                    && people.iter().any(|person| {
                        let offset = *person - at;
                        let above_m = offset.dot(up);
                        let ahead_m = offset.dot(way);
                        let aside_m = (offset - up * above_m - way * ahead_m).length();
                        ahead_m.abs() <= LOOK_STEP_M * 0.5
                            && above_m.abs() < IN_THE_WAY_M.1
                            && aside_m < IN_THE_WAY_M.0
                    });
                if someone {
                    hold(at_m - SHORT_OF_SOMEONE_M, rules.hardest_braking_m_s2);
                    break;
                }
            }
            if across {
                limit_m_s = limit_m_s.min(rules.across_m_s.max(0.5));
            }
            // At the end of the line, and with room to go back.
            let is_terminus = end_m.is_some_and(|end_m| {
                let stops = legs.iter().flat_map(|(leg, start_m)| {
                    let stops = rails.stops(*leg);
                    stops.into_iter().map(move |at_m| start_m + at_m)
                });
                stops
                    .into_iter()
                    .any(|at_m| end_m - at_m < TERMINUS_WITHIN_M)
            });
            // One that goes back waits for whoever else is about to stand or
            // be gone, and nobody sets off while it is on the way.
            let place = |tram: &Tram| tram.halves.first().map(|half| half.place.to_ecef());
            let near = |other: &Tram| match (place(tram), place(other)) {
                (Some(here), Some(there)) => here.distance(there) < CLEAR_TO_CROSS_M,
                _ => false,
            };
            let nobody_comes_back = others()
                .filter(|other| near(other))
                .all(|other| other.consist.is_on_its_side(rails));
            let may_go_back = nobody_comes_back && {
                let mut back = consist.clone();
                back.turn_back(rails);
                others().all(|other| {
                    let stands = !near(other) || other.speed_m_s < STANDS_BELOW_M_S;
                    stands
                        && back
                            .gap_to(rails, &other.consist, CLEAR_TO_CROSS_M)
                            .is_none()
                })
            };
            let may_go = if tram.turns {
                may_go_back
            } else {
                nobody_comes_back
            };
            let at_the_end = end_m.is_some_and(|end_m| end_m < AT_STOP_M);
            let unseen = tram.halves.iter().all(|half| {
                let at = half.place.to_ecef();
                watchers
                    .iter()
                    .all(|eye| eye.distance(at) >= OUT_OF_SIGHT_M)
            });
            let at_stop = stop_m.is_some_and(|gap_m| gap_m < AT_STOP_M);
            let Some(tram) = self.trams.get_mut(index) else {
                continue;
            };
            if !tram.consist.stays_on(&self.rails) || (at_the_end && !is_terminus && unseen) {
                leaving.push(index);
                continue;
            }
            tram.may_turn = is_terminus
                && may_go_back
                && tram.speed_m_s < STANDS_BELOW_M_S
                && end_m.is_some_and(|end_m| end_m < TERMINUS_WITHIN_M);
            tram.allowed_m_s = limit_m_s;
            if let Some((_, controls)) = tram.driver {
                tram.stood_s = None;
                if tram.speed_m_s < STANDS_BELOW_M_S && !nobody_comes_back {
                    limit_m_s = 0.0;
                }
                let wanted = controls.throttle;
                let change_m_s2 = if wanted >= 0.0 {
                    wanted * rules.acceleration_m_s2.max(0.0) * DRIVEN_FASTER - ROLLS_M_S2
                } else {
                    wanted * rules.hardest_braking_m_s2.max(0.1)
                };
                let slowest = tram.speed_m_s - rules.hardest_braking_m_s2.max(0.1) * dt;
                tram.speed_m_s = (tram.speed_m_s + change_m_s2 * dt)
                    .min(limit_m_s)
                    .max(slowest)
                    .max(0.0);
            } else if let Some(stood_before_s) = tram.stood_s {
                let stood_s = stood_before_s + dt;
                tram.stood_s = Some(stood_s);
                let stands_s = if tram.turns {
                    rules.turns_round_s
                } else {
                    rules.stands_s
                };
                let shuts_at_s = doors_shut_at_s(stands_s);
                if (stood_before_s..stood_s).contains(&shuts_at_s) {
                    self.heard.extend(tram.doors_heard());
                }
                if stood_s < stands_s || !may_go {
                    continue;
                }
                let front = tram.halves.first();
                self.heard
                    .extend(front.map(|half| (NoiseKind::TramBell, half.place.to_ecef())));
                tram.stood_s = None;
                tram.from_stop_m = 0.0;
                if std::mem::take(&mut tram.turns) {
                    tram.consist.turn_back(&self.rails);
                    tram.halves.reverse();
                    self.watch.turned_back += 1;
                }
                continue;
            } else {
                let faster_m_s = tram.speed_m_s + rules.acceleration_m_s2.max(0.0) * dt;
                let slower_m_s = tram.speed_m_s - rules.hardest_braking_m_s2.max(0.1) * dt;
                tram.speed_m_s = faster_m_s.min(limit_m_s).max(slower_m_s).max(0.0);
                if tram.speed_m_s < STANDS_BELOW_M_S && at_stop {
                    tram.speed_m_s = 0.0;
                    tram.stood_s = Some(0.0);
                    tram.turns = is_terminus;
                    self.watch.stops += 1;
                    self.heard.extend(tram.doors_heard());
                    continue;
                }
            }
            let moved_m = tram.speed_m_s * dt;
            tram.from_stop_m += moved_m;
            tram.consist.advance(&self.rails, moved_m);
            for (number, (behind_m, half)) in middles_m().zip(&mut tram.halves).enumerate() {
                let Some((place, heading_rad, transform)) =
                    rest(&tram.consist, &self.rails, behind_m, number)
                else {
                    continue;
                };
                let step_m = place.to_ecef().distance(half.place.to_ecef());
                self.watch.largest_step_m = self.watch.largest_step_m.max(step_m);
                (half.place, half.heading_rad) = (place, heading_rad);
                if let Some(shown) = world.get_mut::<Transform>(half.entity) {
                    *shown = transform;
                }
                if let Some(body) = half.body {
                    let _ = physics.set_body_transform(body, transform);
                }
            }
        }
        for index in leaving.into_iter().rev() {
            let tram = self.trams.remove(index);
            Self::remove(&tram, world, physics);
        }
    }

    /// Where cars must not go: where the trams are, and where they will be
    /// before a car that comes now is across. With each, whether a tram is
    /// there or all but there.
    pub(super) fn closed(&self) -> impl Iterator<Item = (Geodetic, bool)> + '_ {
        self.trams.iter().flat_map(|tram| {
            let ahead_m = tram.speed_m_s * self.rules.crossings_close_s.max(0.0);
            tram.along(&self.rails, ahead_m)
                .into_iter()
                .map(|(ahead_m, (at, _))| (geodetic(at), ahead_m <= TAKEN_AHEAD_M))
        })
    }

    /// The trams under way, as whoever is in their way meets them, with
    /// `reach_m` past the sides and ends of each half, in metres.
    pub(super) fn oncoming(&self, reach_m: f32) -> impl Iterator<Item = Oncoming> + '_ {
        self.trams.iter().flat_map(move |tram| {
            tram.halves.iter().map(move |half| {
                let transform = car_transform(half.place, half.heading_rad, 0.0);
                Oncoming {
                    by: tram.driver.map(|(peer, _)| peer),
                    name: "a tram",
                    in_traffic: true,
                    middle: transform.translation,
                    rotation: transform.rotation,
                    velocity: transform.rotation * Vec3::new(0.0, 0.0, -(tram.speed_m_s as f32)),
                    half_m: (HALF_CAR_M.x * 0.5 + reach_m, HALF_CAR_M.z * 0.5 + reach_m),
                }
            })
        })
    }

    /// The trams as whoever rides one has them.
    pub(super) fn carriers(&self) -> impl Iterator<Item = super::traffic::Carrier> + '_ {
        self.trams.iter().filter_map(|tram| {
            // Whoever rides is in the front of the second car, where there
            // is one, so that the tram is around them.
            let half = tram.halves.get(tram.halves.len() / 2)?;
            Some(super::traffic::Carrier {
                id: tram.id,
                name: "tram",
                place: on_the_floor(half.place),
                // In a bend its front faces another way than its middle.
                heading_rad: match tram.halves.first() {
                    Some(front) if tram.driver.is_some() => front.heading_rad,
                    _ => half.heading_rad,
                },
                speed_m_s: tram.speed_m_s,
                doors: tram.doors().collect(),
                is_open: tram.is_at_stop()
                    || tram.driver.is_some() && tram.speed_m_s < STANDS_BELOW_M_S,
                runs: true,
                fare: self.rules.fare,
                called_by: None,
                cab: tram.cab(),
            })
        })
    }

    /// The name of the station a tram comes to next, of `stations`: the nearest before it, or
    /// at the end of the line the nearest behind it.
    pub(super) fn next_station(&self, id: u64, stations: &[(String, Geodetic)]) -> Option<String> {
        let tram = self.trams.iter().find(|tram| tram.id == id)?;
        let half = tram.halves.first()?;
        let frame = LocalFrame::at(half.place);
        let (sin, cos) = half.heading_rad.sin_cos();
        let nearest = |way: f64| {
            stations
                .iter()
                .map(|(name, at)| {
                    let local = frame.to_local(at.to_ecef());
                    ((local.x * sin - local.z * cos) * way, name)
                })
                // The one it stands at is not the next.
                .filter(|(ahead_m, _)| *ahead_m > AT_STATION_M)
                .min_by(|a, b| a.0.total_cmp(&b.0))
                .map(|(_, name)| name.clone())
        };
        nearest(1.0).or_else(|| nearest(-1.0))
    }

    /// Has the players who drive be in the cabs of their trams.
    fn sit_in_cabs(&mut self) {
        for tram in &mut self.trams {
            let driver = self.controls.get(&tram.id).copied();
            if tram.driver.is_none() && driver.is_some() {
                tram.stood_s = None;
                tram.turns = false;
            } else if tram.driver.is_some() && driver.is_none() {
                tram.from_stop_m = STOPS_APART_M;
            }
            tram.driver = driver;
        }
    }

    /// Has a driver go back from the end of the line. Returns whether they
    /// drive a tram.
    pub(super) fn change_ends(&mut self, peer: PeerId) -> bool {
        let is_theirs = |tram: &&mut Tram| tram.driver.is_some_and(|(driver, _)| driver == peer);
        let Some(tram) = self.trams.iter_mut().find(is_theirs) else {
            return false;
        };
        if std::mem::take(&mut tram.may_turn) {
            tram.consist.turn_back(&self.rails);
            tram.halves.reverse();
            tram.speed_m_s = 0.0;
            self.watch.turned_back += 1;
        }
        true
    }

    /// Sounds the horn of a driver's tram.
    pub(super) fn hoot(&mut self, peer: PeerId) {
        let mut trams = self.trams.iter();
        let theirs = trams.find(|tram| tram.driver.is_some_and(|(driver, _)| driver == peer));
        let front = theirs.and_then(|tram| tram.halves.first());
        self.horns.extend(front.map(|half| half.place.to_ecef()));
    }

    /// What the driver of a tram reads.
    pub(super) fn cab_words(&self, id: u64) -> Option<String> {
        let tram = self.trams.iter().find(|tram| tram.id == id)?;
        let limit = if tram.may_turn && tram.allowed_m_s < STANDS_BELOW_M_S {
            TRACK_ENDS.to_owned()
        } else {
            limit_words(tram.allowed_m_s)
        };
        Some(if tram.may_turn {
            format!("{limit}. Press Q to drive from the other end")
        } else {
            limit
        })
    }

    fn note(&mut self) {
        self.watch.trams = self.trams.len();
        self.watch.at_stops = self.trams.iter().filter(|tram| tram.is_at_stop()).count();
        self.watch.against = self
            .trams
            .iter()
            .filter(|tram| !tram.consist.is_on_its_side(&self.rails))
            .count();
        self.watch.first_speed_m_s = self.trams.first().map_or(0.0, |tram| tram.speed_m_s);
        self.watch.first = self
            .trams
            .first()
            .and_then(|tram| tram.halves.first())
            .map(|half| half.place);
    }
}

/// How far ahead the station that a tram comes to next is, at least, in metres.
const AT_STATION_M: f64 = 120.0;

/// What the numbers of trams have that those of cars and buses do not.
const TRAM_IDS: u64 = 0x7472_616d_0000_0000;

/// Where half a car whose middle is so far behind the nose rests on the
/// track. The second half of each car faces back.
fn rest(
    consist: &Consist<TileId>,
    rails: &Rails<TileId>,
    behind_m: f64,
    number: usize,
) -> Option<(Geodetic, f64, Transform)> {
    let faces_back = !number.is_multiple_of(2);
    rest_on(
        consist,
        rails,
        behind_m,
        f64::from(HALF_CAR_M.z),
        faces_back,
    )
}

/// Where a car `long_m` metres long whose middle is so far behind the nose
/// rests on the track, the compass direction it goes in and how it is turned.
pub(super) fn rest_on(
    consist: &Consist<TileId>,
    rails: &Rails<TileId>,
    behind_m: f64,
    long_m: f64,
    faces_back: bool,
) -> Option<(Geodetic, f64, Transform)> {
    let reach_m = long_m * RESTS_SHARE * 0.5;
    let (front, _) = consist.at(rails, behind_m - reach_m)?;
    let (back, _) = consist.at(rails, behind_m + reach_m)?;
    let place = geodetic((front + back) * 0.5);
    let way = LocalFrame::at(place).direction_to_local(front - back);
    let flat_m = way.x.hypot(way.z);
    let (heading_rad, pitch_rad) = (way.x.atan2(-way.z), way.y.atan2(flat_m));
    let transform = if faces_back {
        car_transform(place, heading_rad + std::f64::consts::PI, -pitch_rad)
    } else {
        car_transform(place, heading_rad, pitch_rad)
    };
    Some((place, heading_rad, transform))
}

impl PlayServer {
    /// Runs the trams for a tick.
    pub(super) fn step_trams(&mut self, dt: f64, context: &mut ServerContext<'_>) {
        self.trams.settle(&self.ground);
        let world = &mut *context.world;
        let physics = context.ports.physics.as_mut();
        if self.trams.rules.running <= 0.0 || self.trams.rails.is_empty() {
            for tram in std::mem::take(&mut self.trams.trams) {
                Trams::remove(&tram, world, physics);
            }
            self.trams.note();
            world.insert_resource(self.trams.watch);
            return;
        }
        let watchers = self.watchers();
        let before = self.trams.trams.len();
        self.trams.ticks += 1;
        if self.trams.ticks.is_multiple_of(DUE_EVERY_TICKS) {
            let since_s = dt * DUE_EVERY_TICKS as f64;
            self.trams.bring_in(since_s, &watchers, world, physics);
        }
        let noses = self.trams.trams.iter();
        let noses = noses.filter_map(|tram| tram.halves.first());
        let noses: Vec<Geodetic> = noses.map(|half| half.place).collect();
        let people = self.on_the_tracks(&noses);
        self.trams.sit_in_cabs();
        self.trams.drive(dt, &watchers, &people, world, physics);
        for at in std::mem::take(&mut self.trams.horns) {
            self.noise.make(NoiseKind::BusHorn, at, 0.0);
        }
        for (kind, at) in std::mem::take(&mut self.trams.heard) {
            self.noise.make(kind, at, 0.0);
        }
        // One that another server's ground has begun under is that server's.
        if !self.ceded.is_empty() {
            let ceded = &self.ceded;
            self.trams.trams.retain(|tram| {
                let stays = tram
                    .halves
                    .iter()
                    .any(|half| !Self::is_ceded(ceded, half.place.to_ecef()));
                if !stays {
                    Trams::remove(tram, world, physics);
                }
                stays
            });
        }
        if before == 0 && !self.trams.trams.is_empty() {
            context
                .ports
                .telemetry
                .log(Severity::Info, "play", "a tram is on its way");
        }
        self.note_met_cars();
        self.trams.note();
        context.world.insert_resource(self.trams.watch);
    }

    /// Counts the cars that trams have gone into.
    fn note_met_cars(&mut self) {
        let mut met = BTreeSet::new();
        for oncoming in self.trams.oncoming(0.0) {
            let back = oncoming.rotation.inverse();
            for (car, place, ..) in self.traffic.places() {
                let offset = back * (place.to_ecef() - oncoming.middle).as_vec3();
                if offset.x.abs() < oncoming.half_m.0
                    && offset.z.abs() < oncoming.half_m.1
                    && offset.y.abs() < HALF_CAR_M.y * 0.5
                {
                    met.insert(car);
                }
            }
        }
        self.trams.watch.met_cars += met.difference(&self.trams.met).count() as u32;
        self.trams.met = met;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// How far apart the two tracks are, how long, and where along the first the stop is, in
    /// metres.
    const TRACKS_M: (f64, f64, f64) = (14.0, 900.0, 600.0);

    /// Two straight tracks with a stop on the first, on the way north, and none on the other,
    /// and somewhere on the platform of the first, as high as the floors of trams.
    fn platform() -> (Trams, Geodetic) {
        let start = Geodetic::from_degrees(34.0, -118.5, 20.0);
        let on = |aside_m: f64, along_m: f64| moved(start, 0.0, along_m, aside_m).to_ecef();
        let line = |from: DVec3, to: DVec3| TrackLine {
            points: vec![from, to],
            one_way: true,
            main: false,
        };
        let (aside_m, length_m, stop_m) = TRACKS_M;
        let lines = vec![
            line(on(0.0, 0.0), on(0.0, length_m)),
            line(on(aside_m, length_m), on(aside_m, 0.0)),
        ];
        let stops = vec![on(0.0, stop_m)];
        let mut trams = Trams::new(TramRules::default());
        let tile = TileId::new(1, 0, 0).unwrap();
        trams.rails.lay(tile, &lines, &stops);
        trams.laid.insert(tile, (lines, stops));
        trams.waits = trams.beside_the_stops();
        (
            trams,
            on_the_floor(moved(start, 0.0, stop_m - 20.0, aside_m * 0.25)),
        )
    }

    #[test]
    fn a_platform_tells_when_the_next_tram_comes() {
        let (mut trams, here) = platform();
        assert_eq!(trams.comes_in_s(here), Some(None), "none is due yet");
        for leg in trams.rails.entries() {
            trams.due.insert(leg, 100.0);
        }
        let (in_s, elsewhere) = trams.comes_in_s(here).flatten().unwrap();
        assert!(!elsewhere, "it stops on this side");
        // It is due in 100 s, and has 600 m to go at its usual speed.
        let way_s = TRACKS_M.2 / trams.rules.speed_m_s;
        assert!((in_s - 100.0 - way_s).abs() < 5.0, "{in_s} s");
        let across = moved(here, 0.0, 0.0, TRACKS_M.0 * 0.75);
        let (_, elsewhere) = trams.comes_in_s(across).flatten().unwrap();
        assert!(elsewhere, "from the other platform it is over there");
    }

    #[test]
    fn only_somebody_on_the_platform_is_told() {
        let (mut trams, here) = platform();
        let below = Geodetic {
            height_m: here.height_m - 5.0,
            ..here
        };
        assert_eq!(trams.comes_in_s(below), None, "in the street below");
        let far = moved(here, 0.0, -200.0, 0.0);
        assert_eq!(trams.comes_in_s(far), None, "farther down the track");
        trams.rules.running = 0.0;
        assert_eq!(trams.comes_in_s(here), None, "when no trams run");
    }
}
