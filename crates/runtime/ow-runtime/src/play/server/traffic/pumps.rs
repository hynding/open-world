//! Drivers in traffic who fill up at a gas station.
//!
//! For each station it is worked out once how a car gets from the lanes that go by to a place
//! beside a pump, and from there back onto a lane, clear of the pumps, the posts of the roof
//! and all else that stands there. A driver who is low on fuel takes one of those ways, gets
//! out, holds the hose until the tank is full, pays, and waits for a gap to drive on. Only
//! one car at a time is under way on a forecourt, and all face the same way at the pumps, so
//! that nobody is ever shut in.

use super::super::PlayServer;
use super::super::charging::hang_cable;
use super::buses::beside;
use super::emergency::LaneKey;
use super::junctions::before_corner_m_s;
use super::parking::Near;
use super::{InTheWay, Lane, Ride, Traffic, TrafficCar};
use crate::ServerContext;
use crate::play::GroundTiles;
use crate::spawn_replicated;
use ow_built::Forecourt;
use ow_entity::World;
use ow_geo::{Geodetic, LocalFrame, TileId};
use ow_math::{DVec3, SeededRng, Vec3, hypot};
use ow_port_physics::PhysicsPort;
use ow_port_telemetry::Severity;
use ow_session::{Appearance, StandIn};
use ow_traffic::{Curve, Pose, RefuelRules, RoadClass};
use ow_vehicles::FuelRules;
use std::collections::{BTreeMap, BTreeSet};

/// Lanes that pass farther than this from the middle of a station do not lead to it, in metres.
const LANES_WITHIN_M: f64 = 45.0;
/// How much farther away than it is long a lane has to begin besides, in metres, for it to be
/// surely not one of them.
const FAR_LANES_M: f64 = 50.0;
/// How far apart the places are along a lane where a car may leave it or join it, and how far
/// from either end of what cars drive of it they are, in metres.
const TRIED_EVERY_M: f64 = 3.0;
const FROM_ENDS_M: f64 = 3.0;
/// How far a car goes on straight at the ends of a way, as a share of the distance between.
pub(super) const SWEEPS: [f64; 4] = [0.42, 0.3, 0.55, 0.7];
/// The tightest a car turns, in metres, how wide a turn is as good as any wider one, and how
/// long a way may be, in metres.
pub(super) const TIGHTEST_M: f64 = 4.8;
pub(super) const WIDE_ENOUGH_M: f64 = 9.0;
const LONGEST_M: f64 = 60.0;
/// How much shorter a way has to be to make up for a turn one metre tighter, in metres.
const TURNS_WEIGH_M: f64 = 6.0;
/// Of the ways between a lane and a pump, how many are looked at for what stands in them.
const LOOKED_AT: usize = 24;
/// A car as three discs along it: how far before and behind its middle they are and how far
/// each reaches with some room to spare, in metres.
const DISCS_AT_M: [f64; 3] = [-1.6, 0.0, 1.6];
const DISC_M: f64 = 1.12;
/// How far apart the places on a way are that are looked at, in metres.
const LOOK_EVERY_M: f64 = 1.2;
/// How far beyond its edge a way keeps off a road it does not lead from or to, in metres.
const OFF_ROADS_M: f64 = 1.3;
/// How far ahead of where they turn off drivers make up their mind, in metres, and how much
/// more than they need to slow down.
const DECIDES_WITHIN_M: f64 = 90.0;
const DECIDES_BEFORE_M: f64 = 6.0;
/// How far out of the middle of the lane a car may be that turns off, in metres.
const ASIDE_M: f64 = 0.3;
/// How often drivers look for a pump, in ticks.
const LOOK_EVERY_TICKS: u64 = 15;
/// How fast a car picks up and slows down on a forecourt, in metres per second squared.
const EASES_M_S2: f64 = 1.2;
const BRAKES_M_S2: f64 = 3.0;
/// How many times as fast as drivers go on a forecourt one may come and still turn in.
const TOO_FAST: f64 = 1.6;
/// How long a car that came in waits for its way to a pump before those who stand there may
/// leave all the same, in seconds.
const LETS_OUT_S: f64 = 2.0;
/// The room a driver keeps before what is ahead on a forecourt and to its sides, in metres.
const KEEPS_AHEAD_M: f64 = 1.6;
const KEEPS_ASIDE_M: f64 = 0.35;
/// How far somebody on foot reaches, in metres.
const PERSON_M: f64 = 0.35;
/// The clear road a driver wants behind where they join a lane and beyond it, in metres, and
/// how many seconds of whatever comes along it.
const JOINS_ROOM_M: (f64, f64) = (9.0, 7.5);
const JOINS_GAP_S: f64 = 5.0;
/// How long after they have stopped a driver is out, and how long after they have got in
/// again they set off, in seconds.
const GETS_OUT_S: f64 = 2.0;
const GETS_IN_S: f64 = 1.5;
/// Where a driver stands who fills up, and where the hose goes in: how far ahead of the middle
/// of the car, as a share of half its length, and how far out from its side, in metres.
const DRIVER_AT: (f64, f64) = (-0.25, 0.42);
const SOCKET_AT: f64 = -0.62;
const SOCKET_UP_M: f64 = 0.82;
/// How high on a pump the hose hangs, in metres.
const HOSE_UP_M: f64 = 1.25;
/// Mixed into the number of a car for what its driver looks like.
const DRIVER_SALT: u64 = 0x6472_6976_6572;

/// How filling up goes, kept as a resource of the server's world for checks and tools to read.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct RefuelWatch {
    /// How many stations there are near by, and how many ways lead to pumps there.
    pub stations: usize,
    /// See [`RefuelWatch::stations`].
    pub ways: usize,
    /// Where the cars are that are on a forecourt, and whether each stands at a pump.
    pub at_pumps: Vec<(Geodetic, bool)>,
    /// How many times a driver has turned in, and how many have filled up and are back on the
    /// road.
    pub turned_in: u32,
    /// See [`RefuelWatch::turned_in`].
    pub filled: u32,
    /// The longest a car has waited on a forecourt for its way to be clear, in seconds.
    pub longest_wait_s: f64,
    /// How many cars that drivers left at the kerb are being charged there, and how many
    /// times one was plugged in.
    pub charging: usize,
    /// See [`RefuelWatch::charging`].
    pub plugged_in: u32,
}

/// A way from a lane to a pump and back onto a lane, in the metres of the station.
#[derive(Debug, Clone, PartialEq)]
struct Way {
    bay: usize,
    /// The lane it leads from and how far along that a car leaves it, in metres.
    from: LaneKey,
    leaves_m: f64,
    way_in: Curve,
    way_out: Curve,
    /// How far along the way out a car waits for a gap, with its nose off the road.
    holds_m: f64,
    /// The lane it leads onto and how far along that.
    onto: LaneKey,
    joins_m: f64,
}

/// How a car gets away from a place at a pump.
#[derive(Debug, Clone, PartialEq)]
struct Out {
    curve: Curve,
    holds_m: f64,
    onto: LaneKey,
    joins_m: f64,
}

/// A gas station with the ways to its pumps, as far as they have been worked out.
struct Station {
    tile: TileId,
    court: Forecourt,
    frame: LocalFrame,
    /// The lanes that pass it, once they have been looked for.
    near: Option<Vec<LaneKey>>,
    /// The best way away from each of its places, for each of the two ways a car may face
    /// there: the first two are those of the first place.
    outs: Vec<Option<Out>>,
    /// How many lanes have been looked at for the next of them, with the best so far and what
    /// it is worth.
    next_out: (usize, Option<(f64, Out)>),
    /// The ways there are, each with the way a car faces, and how many lanes and places have
    /// been looked at for them.
    ways: Vec<(usize, LaneKey, Way)>,
    looked_at: usize,
}

/// The gas stations around the players.
#[derive(Default)]
pub(super) struct Stations {
    list: Vec<Station>,
    since_looked: u64,
}

/// How far a driver is with filling up.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Stage {
    /// On the way to where they turn off.
    Comes,
    /// On the way in, so many metres along it.
    In(f64),
    /// At the pump for so many seconds, of so many.
    Stands(f64, f64),
    /// On the way out, so many metres along it.
    Out(f64),
}

/// A car's visit to a gas station.
pub(super) struct Visit {
    frame: LocalFrame,
    pump_m: (f64, f64),
    way: Way,
    stage: Stage,
    speed_m_s: f64,
    /// How long it has waited for its way to be clear, in seconds.
    waited_s: f64,
}

impl Visit {
    /// What its driver does at the station, for whoever looks at it closely.
    pub(super) fn told(&self) -> String {
        match self.stage {
            Stage::Comes => "is on the way to a gas station".to_owned(),
            Stage::In(_) => "drives up to a pump".to_owned(),
            Stage::Stands(for_s, of_s) => {
                format!("stands at a pump, {for_s:.0} of {of_s:.0} s")
            }
            Stage::Out(_) => "drives off from a pump".to_owned(),
        }
    }
}

/// Where a place is in the metres of a frame, east and north.
pub(super) fn plan(frame: &LocalFrame, at: DVec3) -> (f64, f64) {
    let local = frame.to_local(at);
    (local.x, -local.z)
}

/// The middles of the discs that make up a car in a pose.
fn discs(pose: Pose) -> [(f64, f64); 3] {
    let (sin, cos) = pose.heading_rad.sin_cos();
    DISCS_AT_M.map(|on_m| (pose.at_m.0 + sin * on_m, pose.at_m.1 + cos * on_m))
}

/// The best few ways first: short ones without tight turns. `None` for one no car can drive.
fn worth(curve: &Curve) -> Option<f64> {
    let (tightest_m, long_m) = (curve.tightest_m(), curve.length_m());
    (tightest_m >= TIGHTEST_M && long_m <= LONGEST_M)
        .then(|| long_m - TURNS_WEIGH_M * tightest_m.min(WIDE_ENOUGH_M))
}

impl Lane {
    /// The pose of a car so far from the start of the lane, in the metres of a frame.
    pub(super) fn pose_at(&self, gone_m: f64, frame: &LocalFrame) -> Option<Pose> {
        let along_m = self.along_of(gone_m);
        let (at, heading_rad) = self.place(along_m, 0.0)?;
        Some(Pose {
            at_m: plan(frame, at.to_ecef()),
            heading_rad,
        })
    }

    /// How far along the line of the road a place so far from the start of the lane is, in
    /// metres.
    pub(super) fn along_of(&self, gone_m: f64) -> f64 {
        if self.forward {
            gone_m
        } else {
            self.length_m - gone_m
        }
    }

    /// The places where a car may leave the lane or join it, in metres from its start.
    fn tried(&self) -> impl Iterator<Item = f64> {
        let first_m = self.start_back_m + FROM_ENDS_M;
        let last_m = self.length_m - self.end_back_m - FROM_ENDS_M;
        let steps = ((last_m - first_m) / TRIED_EVERY_M).floor();
        let steps = if steps >= 0.0 { steps as u32 + 1 } else { 0 };
        (0..steps).map(move |step| first_m + f64::from(step) * TRIED_EVERY_M)
    }

    /// Whether cars that fill up come from it and go on along it: the lane by the edge of a
    /// road where nobody parks at the kerb.
    fn leads_to_pumps(&self) -> bool {
        matches!(self.class, RoadClass::Major | RoadClass::Minor) && self.index + 1 == self.of
    }
}

impl Station {
    fn new(tile: TileId, court: &Forecourt) -> Self {
        Self {
            tile,
            frame: LocalFrame::at(court.middle),
            court: court.clone(),
            near: None,
            outs: Vec::new(),
            next_out: (0, None),
            ways: Vec::new(),
            looked_at: 0,
        }
    }

    /// Has everything worked out again.
    fn forgets(&mut self) {
        (self.near, self.looked_at, self.next_out) = (None, 0, (0, None));
        self.outs.clear();
        self.ways.clear();
    }

    /// How a car stands in a place, for the number of the place and the way it faces.
    fn stands(&self, number: usize) -> Option<Pose> {
        let bay = self.court.bays.get(number / 2)?;
        let turned = (number % 2) as f64 * std::f64::consts::PI;
        Some(Pose {
            at_m: bay.at_m,
            heading_rad: bay.heading_rad + turned,
        })
    }

    fn is_planned(&self) -> bool {
        let places = self.court.bays.len() * 2;
        (self.near.as_ref())
            .is_some_and(|near| self.outs.len() == places && self.looked_at >= near.len() * places)
    }

    /// Of the two ways round, the one that has more ways to and from the pumps.
    fn faces(&self) -> usize {
        let count = |way: usize| self.ways.iter().filter(|(faces, ..)| *faces == way).count();
        usize::from(count(1) > count(0))
    }

    /// The ways from a lane, once all are known.
    fn ways_from(&self, lane: LaneKey) -> impl Iterator<Item = &Way> {
        let faces = self.is_planned().then(|| self.faces());
        let ways = self.ways.iter();
        ways.filter(move |(way, from, _)| Some(*way) == faces && *from == lane)
            .map(|(.., way)| way)
    }

    /// Whether a car can drive a way without running into anything that stands there, or over
    /// a road it has nothing to do with.
    fn is_clear(&self, curve: &Curve, others: &[&Lane]) -> bool {
        let stands_clear = |at: (f64, f64)| self.court.room_m(at) > DISC_M;
        let off_roads = |pose: Pose| {
            let at = self
                .frame
                .to_world(DVec3::new(pose.at_m.0, 0.0, -pose.at_m.1));
            others.iter().all(|lane| {
                lane.beside(at).is_none_or(|(_, right_m)| {
                    right_m.abs() > lane.edge_m() + OFF_ROADS_M || lane.edge_m() <= 0.0
                })
            })
        };
        // Most ways run into something, which takes less to find out than where the roads are.
        let mut poses = curve.poses(LOOK_EVERY_M);
        poses.all(|pose| discs(pose).into_iter().all(stands_clear))
            && curve.poses(LOOK_EVERY_M).all(off_roads)
    }

    /// The lanes that pass near enough, of the tiles that are asked for.
    fn passing(
        &self,
        lanes: &BTreeMap<TileId, Vec<Lane>>,
        is_asked_for: impl Fn(&TileId) -> bool,
    ) -> Vec<LaneKey> {
        let middle = self.frame.origin;
        let passes = |lane: &Lane| {
            if lane.start.distance(middle) > lane.length_m + LANES_WITHIN_M + FAR_LANES_M {
                return false;
            }
            let to = plan(&lane.frame, middle);
            let away_m = |at: &(f64, f64)| hypot(at.0 - to.0, at.1 - to.1);
            let nearest_m = lane.line.iter().map(away_m).fold(f64::INFINITY, f64::min);
            let beside = lane.beside(middle);
            nearest_m < LANES_WITHIN_M
                || beside.is_some_and(|(_, right_m)| right_m.abs() < LANES_WITHIN_M)
        };
        let tiles = lanes.iter().filter(|(tile, _)| is_asked_for(tile));
        let all = tiles.flat_map(|(tile, list)| {
            let list = list.iter().enumerate();
            list.map(move |(number, lane)| ((*tile, number), lane))
        });
        let by_the_edge = all.filter(|(_, lane)| lane.index + 1 == lane.of && passes(lane));
        by_the_edge.map(|(key, _)| key).collect()
    }

    /// Works out a little more of the ways: how to get from one place to one lane, or from one
    /// lane to one place.
    fn find_more(&mut self, lanes: &BTreeMap<TileId, Vec<Lane>>) {
        let Some(near) = &self.near else {
            self.near = Some(self.passing(lanes, |_| true));
            return;
        };
        let of = |key: LaneKey| Some((key, lanes.get(&key.0)?.get(key.1)?));
        let roads: Vec<(LaneKey, &Lane)> = near.iter().filter_map(|key| of(*key)).collect();
        // Roads other than the one a way leads from or to.
        let besides = |(own, own_lane): (LaneKey, &Lane)| -> Vec<&Lane> {
            let others = roads.iter();
            let others =
                others.filter(|(key, other)| key.0 != own.0 || other.road != own_lane.road);
            others.map(|(_, other)| *other).collect()
        };
        let places = self.court.bays.len() * 2;
        if self.outs.len() < places {
            let stands = self.stands(self.outs.len());
            while self.next_out.0 < near.len() {
                let onto = near.get(self.next_out.0).and_then(|key| of(*key));
                self.next_out.0 += 1;
                let (Some((key, lane)), Some(stands)) = (onto, stands) else {
                    continue;
                };
                if !lane.leads_to_pumps() {
                    continue;
                }
                let best = self.best(lane, stands, false, &besides((key, lane)));
                let found =
                    best.and_then(|(joins_m, curve)| Some((worth(&curve)?, joins_m, curve)));
                let before = self.next_out.1.as_ref().map(|(worth, _)| *worth);
                if let Some((worth, joins_m, curve)) = found
                    && before.is_none_or(|before| worth < before)
                {
                    let out = Out {
                        holds_m: self.holds_m(&curve, lane),
                        curve,
                        onto: key,
                        joins_m,
                    };
                    self.next_out.1 = Some((worth, out));
                }
                return;
            }
            let (_, best) = std::mem::take(&mut self.next_out);
            self.outs.push(best.map(|(_, out)| out));
            return;
        }
        // Whatever cannot lead anywhere is passed over at once.
        while self.looked_at < near.len() * places {
            let (lane, place) = (self.looked_at / places, self.looked_at % places);
            self.looked_at += 1;
            let from = near.get(lane).and_then(|key| of(*key));
            let out = self.outs.get(place).and_then(Option::as_ref);
            let (Some((key, lane)), Some(out), Some(stands)) = (from, out, self.stands(place))
            else {
                continue;
            };
            if !lane.leads_to_pumps() {
                continue;
            }
            if let Some((leaves_m, way_in)) = self.best(lane, stands, true, &besides((key, lane))) {
                let way = Way {
                    bay: place / 2,
                    from: key,
                    leaves_m,
                    way_in,
                    way_out: out.curve.clone(),
                    holds_m: out.holds_m,
                    onto: out.onto,
                    joins_m: out.joins_m,
                };
                self.ways.push((place % 2, key, way));
            }
            return;
        }
    }

    /// The best way between a lane and a place at a pump, and how far along the lane it begins
    /// or ends.
    fn best(&self, lane: &Lane, stands: Pose, is_in: bool, off: &[&Lane]) -> Option<(f64, Curve)> {
        if !lane.leads_to_pumps() {
            return None;
        }
        // On the other side of the road there would be others to cross.
        let at = self
            .frame
            .to_world(DVec3::new(stands.at_m.0, 0.0, -stands.at_m.1));
        let is_across = lane
            .beside(at)
            .is_some_and(|(_, right_m)| right_m < lane.edge_m());
        if is_across {
            return None;
        }
        let mut tried: Vec<(f64, f64, Curve)> = lane
            .tried()
            .filter_map(|gone_m| Some((gone_m, lane.pose_at(gone_m, &self.frame)?)))
            .filter(|(_, pose)| {
                let away = hypot(pose.at_m.0 - stands.at_m.0, pose.at_m.1 - stands.at_m.1);
                away < LONGEST_M
            })
            .flat_map(|(gone_m, pose)| {
                let (from, to) = if is_in {
                    (pose, stands)
                } else {
                    (stands, pose)
                };
                SWEEPS.map(|sweep| (gone_m, Curve::between(from, to, sweep)))
            })
            .filter_map(|(gone_m, curve)| Some((worth(&curve)?, gone_m, curve)))
            .collect();
        tried.sort_by(|a, b| a.0.total_cmp(&b.0));
        tried
            .into_iter()
            .take(LOOKED_AT)
            .find(|(_, _, curve)| self.is_clear(curve, off))
            .map(|(_, gone_m, curve)| (gone_m, curve))
    }

    /// How far along the way out a car's nose comes to the edge of the road, in metres.
    fn holds_m(&self, way: &Curve, lane: &Lane) -> f64 {
        let mut on_m = 0.0;
        while on_m < way.length_m() {
            let [_, _, nose] = discs(way.pose(on_m));
            let at = self.frame.to_world(DVec3::new(nose.0, 0.0, -nose.1));
            let is_on_road = lane
                .beside(at)
                .is_some_and(|(_, right_m)| right_m < lane.edge_m() + DISC_M);
            if is_on_road {
                break;
            }
            on_m += 0.25;
        }
        (on_m - 0.25).max(0.0)
    }
}

impl Visit {
    fn pose(&self) -> Pose {
        match self.stage {
            Stage::Comes => self.way.way_in.pose(0.0),
            Stage::In(gone_m) => self.way.way_in.pose(gone_m),
            Stage::Stands(..) => self.way.way_in.pose(self.way.way_in.length_m()),
            Stage::Out(gone_m) => self.way.way_out.pose(gone_m),
        }
    }

    /// Where the car is and which way it faces, if it is off its lane.
    pub(super) fn place(&self) -> Option<(Geodetic, f64)> {
        (self.stage != Stage::Comes).then(|| {
            let pose = self.pose();
            let at = self
                .frame
                .to_world(DVec3::new(pose.at_m.0, 0.0, -pose.at_m.1));
            (Geodetic::from_ecef(at), pose.heading_rad)
        })
    }

    /// Whether somebody who drives all along a way would run into this car as it stands.
    fn is_in(&self, way: &Curve) -> bool {
        let own = discs(self.pose());
        way.poses(LOOK_EVERY_M).any(|pose| {
            discs(pose).into_iter().any(|disc| {
                own.iter()
                    .any(|other| hypot(other.0 - disc.0, other.1 - disc.1) < DISC_M * 2.0 - 0.3)
            })
        })
    }
}

impl TrafficCar {
    /// Whether it is on the forecourt of a gas station, and does not follow its lane.
    pub(super) fn is_at_the_pumps(&self) -> bool {
        self.fills
            .as_ref()
            .is_some_and(|visit| visit.stage != Stage::Comes)
    }

    /// Whether it stands at a pump.
    pub(super) fn stands_at_a_pump(&self) -> bool {
        let visit = self.fills.as_ref();
        visit.is_some_and(|visit| matches!(visit.stage, Stage::Stands(..)))
    }

    /// How far it is on `lane`, which it is on, to where a way to a pump begins, in metres: on
    /// that lane, or on the next. `None` if it does not come by there.
    fn to_turn_off_m(&self, lane: &Lane, way: &Way) -> Option<f64> {
        if (self.tile, self.lane) == way.from {
            let round_m = self.turn.map_or(0.0, |turn| turn.length_m() - turn.at_m);
            return Some(way.leaves_m - lane.gone_m(self.driver.along_m) + round_m);
        }
        (self.next == Some(way.from) && self.turn.is_none())
            .then(|| lane.left_m(self.driver.along_m) + way.leaves_m)
    }

    /// How fast its driver goes at most who is about to turn off to a pump, in metres per
    /// second.
    pub(super) fn to_a_pump_m_s(
        &self,
        lane: &Lane,
        rules: &RefuelRules,
        of: &ow_traffic::TrafficRules,
    ) -> f64 {
        match self.fills.as_ref().filter(|v| v.stage == Stage::Comes) {
            Some(visit) => {
                let left_m = self.to_turn_off_m(lane, &visit.way).unwrap_or(f64::MAX);
                before_corner_m_s(left_m, rules.goes_m_s.max(0.5), of)
            }
            None => f64::MAX,
        }
    }

    /// Whether they signal to the right on their way off the road, or to the left on their way
    /// back onto it.
    pub(super) fn signals_at_pumps(&self, lane: &Lane, within_m: f64) -> Option<bool> {
        let visit = self.fills.as_ref()?;
        match visit.stage {
            Stage::Comes => {
                let is_here = (self.tile, self.lane) == visit.way.from;
                let left_m = self.to_turn_off_m(lane, &visit.way).filter(|_| is_here)?;
                (left_m < within_m).then_some(true)
            }
            Stage::In(gone_m) => (gone_m < visit.way.way_in.length_m() * 0.5).then_some(true),
            Stage::Stands(..) => None,
            Stage::Out(gone_m) => (gone_m >= visit.way.holds_m - within_m * 0.3).then_some(false),
        }
    }

    /// Whether nothing keeps it from its way along its lane.
    fn is_as_usual(&self) -> bool {
        self.parks.is_none()
            && self.wreck_s.is_none()
            && self.halted_s <= 0.0
            && !self.is_broken
            && !self.is_flat
            && self.errand.is_none()
            && self.turn.is_none()
            && self.passing.is_none()
            && !self.rounding
    }

    /// Whether this is a car whose driver may turn off to fill up.
    fn may_fill_up(&self, rules: &RefuelRules) -> bool {
        self.ride == Ride::Car
            && !self.kind.is_electric()
            && !self.kind.is_large()
            && self.fills.is_none()
            && rules.is_low(self.energy)
            && self.is_as_usual()
    }
}

impl Traffic {
    /// Notes the stations of the tiles that are here. Where the tiles have changed the lanes
    /// may have too, and where those that pass are others the ways are worked out again. `before`
    /// are the tiles that were here when this was last asked.
    pub(super) fn see_stations(&mut self, ground: &GroundTiles, before: &BTreeSet<TileId>) {
        let mut list = std::mem::take(&mut self.pumps.list);
        for (tile, worked) in ground.built_worked() {
            for court in &worked.forecourts {
                let known = list
                    .iter()
                    .position(|station| station.tile == tile.id && station.court == *court);
                let mut station = match known {
                    Some(at) => list.swap_remove(at),
                    None => Station::new(tile.id, court),
                };
                // Keys of lanes stay the same as long as their tile is here.
                let is_as_known = station.near.as_ref().is_some_and(|near| {
                    near.iter().all(|(tile, _)| self.lanes.contains_key(tile))
                        && (station.passing(&self.lanes, |tile| !before.contains(tile))).is_empty()
                });
                if !is_as_known {
                    station.forgets();
                }
                self.pumps.list.push(station);
            }
        }
        self.pumps
            .list
            .sort_by_key(|station| (station.tile, station.court.bays.first().map(|bay| bay.pump)));
    }

    /// Works out some more of the ways to the pumps, a little each tick.
    fn find_ways(&mut self) {
        let lanes = &self.lanes;
        let mut stations = self.pumps.list.iter_mut();
        if let Some(station) = stations.find(|station| !station.is_planned()) {
            station.find_more(lanes);
        }
    }

    /// Whether whoever comes along a lane gets to a pump.
    pub(super) fn has_pumps(&self, lane: LaneKey) -> bool {
        let mut stations = self.pumps.list.iter();
        stations.any(|station| station.ways_from(lane).next().is_some())
    }

    /// Whether a pump is free, nobody is under way at the station, and nobody stands in a way.
    fn is_open(&self, frame: &LocalFrame, own: u64, ways: [&Curve; 2], bay: Option<usize>) -> bool {
        self.cars
            .iter()
            .filter(|car| car.id != own)
            .filter_map(|car| car.fills.as_ref())
            .filter(|visit| visit.frame.origin == frame.origin)
            .all(|visit| {
                let is_free = bay != Some(visit.way.bay);
                is_free
                    && match visit.stage {
                        // Whoever has made up their mind to come goes first.
                        Stage::Comes => bay.is_none(),
                        // Whoever waits behind a long vehicle at a pump lets it out first.
                        Stage::In(_) if visit.waited_s > LETS_OUT_S => {
                            ways.iter().all(|way| !visit.is_in(way))
                        }
                        Stage::In(_) | Stage::Out(_) => false,
                        Stage::Stands(..) => ways.iter().all(|way| !visit.is_in(way)),
                    }
            })
    }

    /// Has drivers who are low make up their mind to turn off at a station ahead.
    fn look_for_pumps(&mut self) {
        let (rules, of) = (self.refuel, self.rules);
        for index in 0..self.cars.len() {
            let Some(car) = self.cars.get(index).filter(|car| car.may_fill_up(&rules)) else {
                continue;
            };
            let key = (car.tile, car.lane);
            let Some(lane) = self.lanes.get(&key.0).and_then(|list| list.get(key.1)) else {
                continue;
            };
            let goes_m_s = rules.goes_m_s.max(0.5);
            let braking_m_s2 = of.braking_m_s2.max(0.1) * 0.6;
            let slows_in_m = (car.driver.speed_m_s.powi(2) - goes_m_s.powi(2)).max(0.0)
                / (2.0 * braking_m_s2)
                + DECIDES_BEFORE_M;
            // Nothing comes out of the pumps without power.
            let grid = &self.dark.grid;
            let lit = self.pumps.list.iter();
            let mut lit = lit.filter(|it| grid.is_on_at(Geodetic::from_ecef(it.frame.origin)));
            let found = lit.find_map(|station| {
                let next = car
                    .next
                    .into_iter()
                    .flat_map(|next| station.ways_from(next));
                let way = station
                    .ways_from(key)
                    .chain(next)
                    .filter(|way| {
                        let left_m = car.to_turn_off_m(lane, way).unwrap_or(-1.0);
                        (slows_in_m..DECIDES_WITHIN_M).contains(&left_m)
                            && self.lanes.contains_key(&way.onto.0)
                    })
                    .find(|way| {
                        let both = [&way.way_in, &way.way_in];
                        self.is_open(&station.frame, car.id, both, Some(way.bay))
                    })?;
                let bay = station.court.bays.get(way.bay)?;
                Some(Visit {
                    frame: station.frame,
                    pump_m: bay.pump_m,
                    way: way.clone(),
                    stage: Stage::Comes,
                    speed_m_s: 0.0,
                    waited_s: 0.0,
                })
            });
            if let Some(car) = self.cars.get_mut(index) {
                car.fills = found.map(Box::new);
            }
        }
    }

    /// Whether a car that joins a lane where it is meant to finds a gap there.
    fn has_gap(&self, visit: &Visit, own: usize, things: &[Near]) -> bool {
        let way = &visit.way;
        let Some(lane) = self
            .lanes
            .get(&way.onto.0)
            .and_then(|list| list.get(way.onto.1))
        else {
            return false;
        };
        let Some((at, heading_rad)) = lane.place(lane.along_of(way.joins_m), visit.frame_m())
        else {
            return false;
        };
        let frame = LocalFrame::at(at);
        let half_wide_m = lane.half_wide_m;
        things.iter().enumerate().all(|(index, thing)| {
            if index == own {
                return true;
            }
            let ((along_m, aside_m), its_half_m) = thing.from(&frame, heading_rad);
            let behind_m = JOINS_ROOM_M.0 + thing.speed_m_s * JOINS_GAP_S;
            along_m < -(behind_m + its_half_m.1)
                || along_m > JOINS_ROOM_M.1 + its_half_m.1
                || aside_m.abs() > half_wide_m + its_half_m.0
        })
    }

    /// Has those who fill up go on with it for `dt` seconds. `people` are those on foot near
    /// by, in Earth-centred metres.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn step_pumps(
        &mut self,
        dt: f64,
        others: &[(DVec3, &InTheWay)],
        people: &dyn Fn() -> Vec<DVec3>,
        (fuel, person_m): (&FuelRules, Vec3),
        ground: &GroundTiles,
        world: &mut World,
        physics: &mut dyn PhysicsPort,
    ) {
        if self.refuel.enabled < 0.5 && self.cars.iter().all(|car| car.fills.is_none()) {
            return;
        }
        self.find_ways();
        self.pumps.since_looked += 1;
        if self.pumps.since_looked >= LOOK_EVERY_TICKS {
            self.pumps.since_looked = 0;
            self.look_for_pumps();
        }
        if self.cars.iter().all(|car| car.fills.is_none()) {
            return;
        }
        let mut things: Vec<Near> = self.cars.iter().map(Near::of).collect();
        things.extend(others.iter().map(|(at, thing)| Near::other(*at, thing)));
        things.extend(people().into_iter().map(|at| Near {
            at,
            heading_rad: None,
            half_m: (PERSON_M, PERSON_M),
            speed_m_s: 0.0,
        }));
        let mut lost = Vec::new();
        for index in 0..self.cars.len() {
            let Some(mut visit) = self.cars.get_mut(index).and_then(|car| car.fills.take()) else {
                continue;
            };
            let keeps = self.go_on(index, &mut visit, &things, dt, (fuel, person_m), world);
            let Some(car) = self.cars.get_mut(index) else {
                continue;
            };
            if !keeps {
                continue;
            }
            if let Stage::Out(gone_m) = visit.stage
                && gone_m >= visit.way.way_out.length_m()
            {
                let (tile, number) = visit.way.onto;
                let Some(lane) = self.lanes.get(&tile).and_then(|list| list.get(number)) else {
                    lost.push(index);
                    continue;
                };
                car.joins((tile, number), lane, visit.way.joins_m, visit.speed_m_s);
                self.pump_watch.filled += 1;
                let moved_m = Self::show(car, lane, ground, world, physics);
                self.watch.largest_step_m = self.watch.largest_step_m.max(moved_m);
                continue;
            }
            let is_off = visit.stage != Stage::Comes;
            car.fills = Some(visit);
            if !is_off {
                continue;
            }
            if let Some(lane) = self
                .lanes
                .get(&car.tile)
                .and_then(|list| list.get(car.lane))
            {
                let moved_m = Self::show(car, lane, ground, world, physics);
                self.watch.largest_step_m = self.watch.largest_step_m.max(moved_m);
            }
        }
        let longest_s = self
            .cars
            .iter()
            .filter_map(|car| car.fills.as_ref())
            .map(|visit| visit.waited_s);
        self.pump_watch.longest_wait_s = longest_s.fold(self.pump_watch.longest_wait_s, f64::max);
        for index in lost.into_iter().rev() {
            let mut car = self.cars.remove(index);
            Self::remove(&mut car, world, physics);
            self.frees_place_of(&car);
        }
    }

    /// Goes on with one visit. Returns whether it is still one.
    fn go_on(
        &mut self,
        index: usize,
        visit: &mut Visit,
        things: &[Near],
        dt: f64,
        (fuel, person_m): (&FuelRules, Vec3),
        world: &mut World,
    ) -> bool {
        let rules = self.refuel;
        let Some(car) = self.cars.get(index) else {
            return false;
        };
        let (id, half_m) = (car.id, car.half_m);
        if visit.stage == Stage::Comes {
            let Some(lane) = self
                .lanes
                .get(&car.tile)
                .and_then(|list| list.get(car.lane))
            else {
                return false;
            };
            let is_out = car.is_broken || car.wreck_s.is_some() || car.halted_s > 0.0;
            let Some(left_m) = car.to_turn_off_m(lane, &visit.way).filter(|_| !is_out) else {
                return false;
            };
            let over_m = -left_m;
            if over_m < 0.0 {
                return true;
            }
            // They drive on if they come too fast after all or somebody is in the way.
            let speed_m_s = car.driver.speed_m_s;
            let is_open = self.is_open(&visit.frame, id, [&visit.way.way_in; 2], None);
            if over_m > 1.0
                || car.aside_m.abs() > ASIDE_M
                || !car.is_as_usual()
                || speed_m_s > rules.goes_m_s.max(0.5) * TOO_FAST
                || !is_open
                || self.ahead_m(index, visit, 0.0, things).is_some()
            {
                return false;
            }
            visit.stage = Stage::In(over_m);
            visit.speed_m_s = speed_m_s;
            if let Some(car) = self.cars.get_mut(index) {
                (car.next, car.slowed_s, car.held_s) = (None, 0.0, 0.0);
                (car.waited_s, car.let_go) = (0.0, false);
            }
            self.pump_watch.turned_in += 1;
            return true;
        }
        if car.wreck_s.is_some() || car.halted_s > 0.0 {
            visit.speed_m_s = 0.0;
            return true;
        }
        match visit.stage {
            Stage::Comes => {}
            Stage::In(gone_m) => {
                let long_m = visit.way.way_in.length_m();
                let gone_m = self.drives(index, visit, (gone_m, long_m), 0.05, things, dt);
                visit.stage = if gone_m >= long_m - 0.03 {
                    let share = self.cars.get(index).map_or(1.0, |car| car.energy);
                    Stage::Stands(0.0, rules.stands_s(share, fuel.tank()))
                } else {
                    Stage::In(gone_m)
                };
            }
            Stage::Stands(for_s, of_s) => {
                visit.speed_m_s = 0.0;
                let now_s = for_s + dt;
                let crosses = |at_s: f64| for_s < at_s && now_s >= at_s;
                let Some(car) = self.cars.get_mut(index) else {
                    return false;
                };
                if crosses(GETS_OUT_S) {
                    car.fills_up_beside(visit, half_m, person_m, world);
                }
                if car.beside.is_empty() {
                    // Not out yet, or in again.
                } else if car.energy < rules.fills_to {
                    car.energy += rules.pump_l_s.max(0.05) * dt / fuel.tank();
                }
                if crosses(of_s) {
                    car.energy = car.energy.max(rules.fills_to).min(1.0);
                    for entity in car.beside.drain(..) {
                        world.despawn(entity);
                    }
                }
                visit.stage = Stage::Stands(now_s, of_s);
                let is_open = now_s >= of_s + GETS_IN_S
                    && self.is_open(&visit.frame, id, [&visit.way.way_out; 2], None);
                if is_open {
                    visit.stage = Stage::Out(0.0);
                    visit.waited_s = 0.0;
                } else if now_s >= of_s + GETS_IN_S {
                    visit.waited_s += dt;
                }
            }
            Stage::Out(gone_m) => {
                let (long_m, holds_m) = (visit.way.way_out.length_m(), visit.way.holds_m);
                let may_go = gone_m > holds_m || self.has_gap(visit, index, things);
                let to_m = if may_go { long_m } else { holds_m };
                // Onto the road without stopping, but for the gap.
                let ends_m_s = if may_go { rules.goes_m_s } else { 0.0 };
                let gone_m = self.drives(index, visit, (gone_m, to_m), ends_m_s, things, dt);
                visit.stage = Stage::Out(gone_m);
            }
        }
        if let Some(car) = self.cars.get_mut(index) {
            car.driver.speed_m_s = visit.speed_m_s;
        }
        true
    }

    /// Drives on along the way a car is on for `dt` seconds, from `gone_m` to at most `to_m`,
    /// where it is to be no faster than `ends_m_s`. Returns how far along it is then.
    fn drives(
        &self,
        index: usize,
        visit: &mut Visit,
        (gone_m, to_m): (f64, f64),
        ends_m_s: f64,
        things: &[Near],
        dt: f64,
    ) -> f64 {
        let ahead_m = self.ahead_m(index, visit, gone_m, things);
        let left_m = ahead_m.map_or(to_m - gone_m, |ahead_m| (to_m - gone_m).min(ahead_m));
        let end_m_s = if ahead_m.is_some() { 0.0 } else { ends_m_s };
        let most_m_s = (end_m_s * end_m_s + 2.0 * EASES_M_S2 * left_m.max(0.0)).sqrt();
        let goes_m_s = self.refuel.goes_m_s.max(0.5).min(most_m_s);
        let faster_m_s = visit.speed_m_s + EASES_M_S2 * dt;
        // Whoever comes in a little fast slows down on the way.
        let slower_m_s = visit.speed_m_s - BRAKES_M_S2 * dt;
        visit.speed_m_s = faster_m_s.min(goes_m_s).max(slower_m_s);
        let step_m = (visit.speed_m_s * dt).min(left_m.max(0.0));
        if step_m <= 1e-4 {
            visit.speed_m_s = 0.0;
            visit.waited_s += dt;
        } else {
            visit.waited_s = 0.0;
        }
        gone_m + step_m
    }

    /// How far a car may go on along the way it is on before it comes near something, in
    /// metres, if there is anything in the next few.
    fn ahead_m(&self, index: usize, visit: &Visit, gone_m: f64, things: &[Near]) -> Option<f64> {
        let car = self.cars.get(index)?;
        let way = match visit.stage {
            Stage::Out(_) => &visit.way.way_out,
            _ => &visit.way.way_in,
        };
        let brakes_in_m = visit.speed_m_s.powi(2) / (2.0 * EASES_M_S2);
        let looks_m = brakes_in_m + KEEPS_AHEAD_M;
        let near: Vec<((f64, f64), &Near)> = things
            .iter()
            .enumerate()
            .filter(|(other, _)| *other != index)
            .map(|(_, thing)| (plan(&visit.frame, thing.at), thing))
            .filter(|((east_m, north_m), thing)| {
                let at_m = visit.pose().at_m;
                hypot(east_m - at_m.0, north_m - at_m.1)
                    < looks_m + car.half_m.1 + thing.half_m.1 + 1.0
            })
            .collect();
        if near.is_empty() {
            return None;
        }
        let (half_wide_m, half_long_m) = (car.half_m.0 + KEEPS_ASIDE_M, car.half_m.1);
        let steps = (looks_m / 0.4).ceil() as u32;
        (0..=steps)
            .map(|step| f64::from(step) * 0.4)
            .take_while(|on_m| gone_m + on_m <= way.length_m())
            .find(|on_m| {
                let pose = way.pose(gone_m + on_m);
                let (sin, cos) = pose.heading_rad.sin_cos();
                near.iter().any(|((east_m, north_m), thing)| {
                    let off = (east_m - pose.at_m.0, north_m - pose.at_m.1);
                    let along_m = off.0 * sin + off.1 * cos;
                    let aside_m = off.0 * cos - off.1 * sin;
                    let its_m = thing.reaches(pose.heading_rad);
                    // What is beside it or behind it already is not run into by going on.
                    let is_ahead = along_m > half_long_m * 0.5;
                    is_ahead
                        && along_m < half_long_m + its_m.1 + 0.6
                        && aside_m.abs() < half_wide_m + its_m.0
                })
            })
            .map(|on_m| (on_m - 0.4).max(0.0))
    }

    /// Where the cars stand that petrol runs into, in Earth-centred metres.
    pub(in crate::play::server) fn filling_up(&self) -> impl Iterator<Item = DVec3> {
        let cars = self.cars.iter().filter(|car| car.is_filling_up());
        cars.map(|car| car.place.to_ecef())
    }

    /// Notes that a driver has plugged a car in at the kerb.
    pub(in crate::play::server) fn plugged_in(&mut self) {
        self.pump_watch.plugged_in += 1;
    }

    /// Notes how many stations and ways there are and who is there.
    pub(super) fn refuel_watch(&self) -> RefuelWatch {
        let list = &self.pumps.list;
        let ways = list.iter().map(|station| {
            let faces = station.faces();
            let ways = station.ways.iter();
            ways.filter(|(way, ..)| *way == faces).count()
        });
        let at_pumps = self.cars.iter().filter(|car| car.is_at_the_pumps());
        RefuelWatch {
            stations: list.len(),
            ways: ways.sum(),
            at_pumps: at_pumps
                .map(|car| (car.place, car.stands_at_a_pump()))
                .collect(),
            ..self.pump_watch.clone()
        }
    }
}

impl Visit {
    /// The height the station's middle is at, in metres.
    fn frame_m(&self) -> f64 {
        Geodetic::from_ecef(self.frame.origin).height_m
    }
}

impl TrafficCar {
    /// Puts the car on a lane, so far from its start, as one that comes round a corner is.
    pub(super) fn joins(&mut self, key: LaneKey, lane: &Lane, gone_m: f64, speed_m_s: f64) {
        self.from = Some((self.tile, self.lane));
        (self.tile, self.lane) = key;
        self.lanes_driven += 1;
        self.next = None;
        self.came_by = None;
        self.passing = None;
        (self.aside_m, self.lean_rad, self.rounding) = (0.0, 0.0, false);
        (self.slowed_s, self.waited_s, self.held_s) = (0.0, 0.0, 0.0);
        self.let_go = false;
        self.driver.along_m = lane.along_of(gone_m);
        self.driver.forward = lane.forward;
        self.driver.speed_m_s = speed_m_s;
    }

    /// Whether petrol runs into its tank.
    fn is_filling_up(&self) -> bool {
        self.stands_at_a_pump() && !self.beside.is_empty()
    }

    /// Has the driver stand by the car with the hose in it.
    fn fills_up_beside(
        &mut self,
        visit: &Visit,
        half_m: (f64, f64),
        person_m: Vec3,
        world: &mut World,
    ) {
        let pose = visit.pose();
        let to_pump = (visit.pump_m.0 - pose.at_m.0, visit.pump_m.1 - pose.at_m.1);
        let (sin, cos) = pose.heading_rad.sin_cos();
        let side = if to_pump.0 * cos - to_pump.1 * sin > 0.0 {
            1.0
        } else {
            -1.0
        };
        let stands = beside(
            self.place,
            self.heading_rad,
            half_m.1 * DRIVER_AT.0,
            (half_m.0 + DRIVER_AT.1) * side,
        );
        let stands = Geodetic {
            height_m: self.place.height_m,
            ..stands
        };
        let mut rng = SeededRng::new(self.id ^ DRIVER_SALT);
        let mut shade = || rng.range(0.05, 0.5) as f32;
        let driver = Appearance::Figure {
            kind: StandIn::Person,
            size: person_m,
            color: [shade(), shade(), shade(), 1.0],
            ground_drop: 0.0,
            dents: ow_session::Dents::NONE,
        };
        // They look at where the hose goes in, which is behind them along the car.
        let faces_rad = self.heading_rad - side * std::f64::consts::FRAC_PI_2 * 1.4;
        let at = PlayServer::person_transform(stands, faces_rad);
        self.beside.push(spawn_replicated(world, at, driver).0);
        let up = LocalFrame::at(self.place).up;
        let socket = beside(
            self.place,
            self.heading_rad,
            half_m.1 * SOCKET_AT,
            half_m.0 * side,
        );
        let on_ground = |place: Geodetic| {
            Geodetic {
                height_m: self.place.height_m,
                ..place
            }
            .to_ecef()
        };
        let pump = visit
            .frame
            .to_world(DVec3::new(visit.pump_m.0, 0.0, -visit.pump_m.1));
        let from = on_ground(Geodetic::from_ecef(pump)) + up * HOSE_UP_M;
        let to = on_ground(socket) + up * SOCKET_UP_M;
        self.beside.extend(hang_cable(from, to, up, world));
    }
}

impl PlayServer {
    /// Tells the log who has come to the pumps, and whoever looks how filling up goes.
    pub(super) fn tell_of_pumps(&mut self, before: u32, context: &mut ServerContext<'_>) {
        let mut watch = self.traffic.refuel_watch();
        watch.charging = self.kerb.charging();
        if watch.turned_in > before
            && let Some((at, _)) = watch.at_pumps.iter().find(|(_, stands)| !stands)
        {
            let line = format!(
                "a driver turns in to fill up at {:.6}, {:.6}",
                at.latitude_deg(),
                at.longitude_deg()
            );
            context.ports.telemetry.log(Severity::Info, "play", &line);
        }
        context.world.insert_resource(watch);
    }
}
