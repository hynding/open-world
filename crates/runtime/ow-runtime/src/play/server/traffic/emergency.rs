//! Ambulances, fire engines and police cars in traffic: a car that has a place to get to, takes the
//! shortest way there along the lanes, and hurries with its siren on; and the
//! drivers who pull over for it.

use super::{
    JOIN_WITHIN_M, LEVELS_APART_M, Lane, Ride, SHORTEST_LANE_M, Shapes, Traffic, TrafficCar,
    moved_aside,
};
use ow_entity::World;
use ow_geo::{Geodetic, LocalFrame, TileId};
use ow_math::{DVec3, Vec3, wrap_angle};
use ow_port_physics::PhysicsPort;
use ow_session::{Appearance, StandIn};
use ow_traffic::RoadClass;
use std::cmp::Reverse;
use std::collections::{BTreeMap, BinaryHeap};

/// The size of an ambulance: width, height and length, in metres.
const AMBULANCE_SIZE_M: Vec3 = Vec3::new(2.3, 2.75, 6.2);
/// The size of a fire engine: width, height and length, in metres, and its paint.
const FIRE_ENGINE_SIZE_M: Vec3 = Vec3::new(2.5, 3.1, 9.2);
pub(super) const FIRE_ENGINE_PAINT: [f32; 4] = [0.5, 0.018, 0.014, 1.0];
/// What an ambulance is painted.
pub(super) const AMBULANCE_PAINT: [f32; 4] = [0.9, 0.9, 0.91, 1.0];
/// What a police car is painted under its pale doors.
pub(super) const POLICE_PAINT: [f32; 4] = [0.02, 0.022, 0.028, 1.0];
/// How many times as heavy as a car an ambulance is.
pub(super) const AMBULANCE_WEIGHS: f64 = 3.0;
/// How far short of where someone lies it stops, in metres.
const STOPS_SHORT_M: f64 = 7.0;
/// How far from its place it counts as there, once it stands, in metres.
const THERE_M: f64 = 8.0;
/// How far past where it backs in from one that goes back to its bay drives round once more, in
/// metres.
const PAST_HOME_M: f64 = 3.0;
/// The slowest speed that counts as moving, in metres per second.
const STANDS_BELOW_M_S: f64 = 0.3;
/// One that stops within so many metres pulls up already.
const PULLS_UP_IN_M: f64 = 20.0;
/// How hard a police car that comes past somebody brakes, in metres per second squared.
const PULLS_UP_M_S2: f64 = 4.0;
/// How far from the middle of a road someone may lie for an ambulance to come
/// to them along it, in metres.
pub(in crate::play::server) const BESIDE_ROAD_M: f64 = 16.0;
/// How many lanes beside someone are looked at, nearest first, for one that
/// leads there from far enough away.
const LANES_TRIED: usize = 4;
/// The farthest along the roads it may have to come, in metres.
const LONGEST_WAY_M: f64 = 1_500.0;
/// Each end of the lane it sets out on is at least this far from it, in
/// metres.
const FROM_LANE_ENDS_M: f64 = 8.0;
/// The room it needs round it where it is put out, in metres.
const ROOM_M: f64 = 14.0;
/// How far drivers move to the right to let it pass, in metres, and how fast
/// they go while they do, in metres per second.
pub(super) const PULLS_OVER_M: f64 = 1.2;
pub(super) const PULLS_OVER_M_S: f64 = 3.0;
/// How far behind a siren somebody still waits for it, in metres.
const PAST_BY_M: f64 = 6.0;

/// How far from the middle of a road the station beside it is at most, in metres, and how
/// far along the roads one is from where it is wanted at least.
const BESIDE_STATION_M: f64 = 45.0;
pub(super) const LEAST_FROM_STATION_M: f64 = 60.0;
/// The least way for one that stands in a bay, in metres: from where it comes onto the road to
/// where it stops.
pub(super) const LEAST_FROM_BAY_M: f64 = 12.0;
/// More than any station is away, in metres.
const TOO_FAR_M: f64 = 1.0e6;

/// A lane: its tile and its number there.
pub(super) type LaneKey = (TileId, usize);

/// Who is sent out.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(in crate::play::server) enum Service {
    Ambulance,
    Police,
    Fire,
    /// A cab: it drives as everybody else does, without a siren.
    Cab,
}

impl Service {
    pub(super) fn ride(self) -> Ride {
        match self {
            Self::Ambulance => Ride::Ambulance,
            Self::Police => Ride::PoliceCar,
            Self::Fire => Ride::FireEngine,
            Self::Cab => Ride::Cab,
        }
    }

    /// How large its cars are: width, height and length, in metres.
    pub(super) fn size_m(self, car: Vec3) -> Vec3 {
        match self {
            Self::Ambulance => AMBULANCE_SIZE_M,
            Self::Police | Self::Cab => car,
            Self::Fire => FIRE_ENGINE_SIZE_M,
        }
    }
}

/// Where an ambulance or a police car is to go and what it does there.
pub(super) struct Errand {
    /// How far it is from the start of each lane to where it is wanted, in
    /// metres, for those that lead there.
    ways: BTreeMap<LaneKey, f64>,
    /// The lane it is wanted on, and how far along that, in metres.
    goal: (LaneKey, f64),
    stage: Stage,
    /// How long it has stood still on its way, in seconds.
    stood_s: f64,
}

impl Errand {
    /// What it does about where it is wanted, for whoever looks at it closely.
    pub(super) fn told(&self) -> &'static str {
        match self.stage {
            Stage::Coming => "is on its way to where it is wanted",
            Stage::There => "stands where it was wanted",
            Stage::Leaving => "is done and drives off",
            Stage::Homing => "is done and drives back to its station",
        }
    }
}

/// The errand of one that stands where it is wanted: on a lane, with its front so many metres
/// along it.
pub(super) fn standing_at(lane: LaneKey, gone_m: f64) -> Errand {
    Errand {
        ways: BTreeMap::from([(lane, gone_m)]),
        goal: (lane, gone_m),
        stage: Stage::There,
        stood_s: 0.0,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Stage {
    /// On its way, with its siren on.
    Coming,
    /// Standing where it was wanted.
    There,
    /// Done: it drives off like anyone else.
    Leaving,
    /// Done: on its way back to its bay, without a siren.
    Homing,
}

/// Where an ambulance or a police car is, for those who sent for it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(in crate::play::server) struct Responder {
    pub(in crate::play::server) place: Geodetic,
    pub(in crate::play::server) heading_rad: f64,
    /// Whether it stands where it was wanted.
    pub(in crate::play::server) is_there: bool,
    /// How long it has stood still on its way, in seconds.
    pub(in crate::play::server) stood_s: f64,
    /// Half its width and half its length, in metres.
    pub(in crate::play::server) half_m: (f64, f64),
}

/// A siren that drivers hear.
pub(super) struct Siren {
    pub(super) at: DVec3,
    pub(super) heading_rad: f64,
}

impl TrafficCar {
    /// Whether its siren is on.
    pub(super) fn hurries(&self) -> bool {
        self.ride != Ride::Cab
            && self.wreck_s.is_none()
            && self
                .errand
                .as_ref()
                .is_some_and(|errand| errand.stage == Stage::Coming)
    }

    /// Whether it is on an errand, there or on the way.
    pub(super) fn is_wanted(&self) -> bool {
        self.wreck_s.is_none()
            && self
                .errand
                .as_ref()
                .is_some_and(|errand| matches!(errand.stage, Stage::Coming | Stage::There))
    }

    /// Whether it is on its way back to its bay.
    pub(super) fn is_homing(&self) -> bool {
        self.wreck_s.is_none()
            && self
                .errand
                .as_ref()
                .is_some_and(|errand| errand.stage == Stage::Homing)
    }

    /// Has it be on its way back from now on.
    pub(super) fn goes_home(&mut self) {
        if let Some(errand) = &mut self.errand {
            errand.stage = Stage::Homing;
        }
    }

    /// Has it drive off like anyone else instead of going back to its bay.
    pub(super) fn gives_up_going_home(&mut self) {
        self.bay = None;
        if let Some(errand) = &mut self.errand {
            errand.stage = Stage::Leaving;
        }
    }

    /// Whether it stands where it was wanted.
    pub(super) fn is_at_errand(&self) -> bool {
        self.errand
            .as_ref()
            .is_some_and(|errand| errand.stage == Stage::There)
    }

    /// How far its front has to go to where it is wanted, in metres, if that is
    /// along the road it is on. `lane` is the one it is in, and `goal` the one
    /// it is wanted on.
    pub(super) fn errand_ahead_m(&self, lane: &Lane, goal: Option<&Lane>) -> Option<f64> {
        let errand = self
            .errand
            .as_ref()
            .filter(|errand| errand.stage != Stage::Leaving)?;
        let ((tile, number), gone_m) = errand.goal;
        let is_here = tile == self.tile
            && (number == self.lane || goal.is_some_and(|goal| goal.is_beside(lane)));
        let ahead_m = gone_m - lane.gone_m(self.driver.along_m) - self.half_m.1;
        // Who goes back drives round once more after passing the place.
        let is_past = errand.stage == Stage::Homing && ahead_m < -PAST_HOME_M;
        (is_here && !is_past).then_some(ahead_m)
    }

    /// How far it is from the start of a lane to where it is wanted, in metres.
    pub(super) fn errand_way_m(&self, lane: LaneKey) -> Option<f64> {
        self.errand.as_ref()?.ways.get(&lane).copied()
    }

    /// The lane it is wanted on.
    pub(super) fn errand_lane(&self) -> Option<LaneKey> {
        self.errand.as_ref().map(|errand| errand.goal.0)
    }

    /// Notes that it has come to where it is wanted, once it stands there with
    /// `ahead_m` metres to go.
    pub(super) fn arrive(&mut self, ahead_m: f64) {
        let stands = self.driver.speed_m_s < STANDS_BELOW_M_S;
        if let Some(errand) = self.errand.as_mut()
            && errand.stage == Stage::Coming
            && stands
            && ahead_m < THERE_M
        {
            errand.stage = Stage::There;
        }
    }

    /// Whether it stands at the side of the road for a siren.
    pub(super) fn waits_aside(&self) -> bool {
        self.makes_way_s > 0.0 && self.driver.speed_m_s < STANDS_BELOW_M_S
    }

    /// Notes for how long it has been held up, for `dt` more seconds.
    pub(super) fn count_held(&mut self, dt: f64) {
        let stands = self.driver.speed_m_s < STANDS_BELOW_M_S;
        if let Some(errand) = self.errand.as_mut() {
            errand.stood_s = if stands { errand.stood_s + dt } else { 0.0 };
        }
    }

    /// Which of these lanes is the shortest way to where it is wanted, if it is
    /// on its way there.
    pub(super) fn way_there(&self, lanes: impl Iterator<Item = LaneKey>) -> Option<LaneKey> {
        let errand = self
            .errand
            .as_ref()
            .filter(|errand| matches!(errand.stage, Stage::Coming | Stage::Homing))?;
        lanes
            .filter_map(|lane| Some((lane, *errand.ways.get(&lane)?)))
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(lane, _)| lane)
    }

    /// Whether its driver makes way for one of `sirens`: it is near, and has
    /// not gone past.
    pub(super) fn makes_way(&self, sirens: &[Siren], within_m: f64) -> bool {
        !self.is_wanted()
            && self.turn.is_none()
            && sirens.iter().any(|siren| {
                let local = LocalFrame::at_ecef(siren.at).to_local(self.place.to_ecef());
                let (sin, cos) = siren.heading_rad.sin_cos();
                let ahead_m = local.x * sin - local.z * cos;
                local.length() < within_m && ahead_m > -PAST_BY_M
            })
    }
}

impl Lane {
    /// The compass direction cars go in where they leave it, as a unit vector
    /// in the Earth-centred frame.
    pub(super) fn end_direction(&self) -> Option<DVec3> {
        let along_m = if self.forward { self.length_m } else { 0.0 };
        let (_, heading) = self.place(along_m, 0.0)?;
        let (sin, cos) = heading.sin_cos();
        Some(self.frame.direction_to_world(DVec3::new(sin, 0.0, -cos)))
    }
}

/// Where along a lane's road whoever has gone so many metres along the lane is.
pub(super) fn along_m_of(lane: &Lane, gone_m: f64) -> f64 {
    if lane.forward {
        gone_m
    } else {
        lane.length_m - gone_m
    }
}

/// Whether a way on from the end of a lane is among `ways`.
pub(super) fn ways_from(
    ways: &BTreeMap<LaneKey, f64>,
    lanes: &BTreeMap<TileId, Vec<Lane>>,
    from: LaneKey,
) -> bool {
    let Some(lane) = lanes.get(&from.0).and_then(|list| list.get(from.1)) else {
        return false;
    };
    ways.keys().filter(|key| **key != from).any(|key| {
        let next = lanes.get(&key.0).and_then(|list| list.get(key.1));
        next.is_some_and(|next| lane.end.distance(next.start) <= JOIN_WITHIN_M)
    })
}

/// The square a place is in, for finding what is near it.
fn cell(at: DVec3) -> [i64; 3] {
    [at.x, at.y, at.z].map(|metres| (metres / JOIN_WITHIN_M).floor() as i64)
}

impl Traffic {
    /// How far it is from the start of each lane to a place `gone_m` metres
    /// along the lane `goal`, in metres, for lanes that lead there.
    pub(super) fn ways_to(&self, goal: LaneKey, gone_m: f64) -> BTreeMap<LaneKey, f64> {
        let all = || {
            self.lanes.iter().flat_map(|(tile, list)| {
                let lanes = list.iter().enumerate();
                lanes.map(move |(number, lane)| ((*tile, number), lane))
            })
        };
        // Which lanes end near each place.
        let mut ends: BTreeMap<[i64; 3], Vec<LaneKey>> = BTreeMap::new();
        for (key, lane) in all() {
            ends.entry(cell(lane.end)).or_default().push(key);
        }
        let mut ways = BTreeMap::from([(goal, gone_m)]);
        let mut open = BinaryHeap::from([Reverse(((gone_m * 1e3) as u64, goal))]);
        while let Some(Reverse((_, to))) = open.pop() {
            let (Some(next), Some(left_m)) = (
                self.lanes.get(&to.0).and_then(|list| list.get(to.1)),
                ways.get(&to).copied(),
            ) else {
                continue;
            };
            if left_m > LONGEST_WAY_M {
                continue;
            }
            let [x, y, z] = cell(next.start);
            for by in 0..27_i64 {
                let near = [x + by % 3 - 1, y + by / 3 % 3 - 1, z + by / 9 - 1];
                for key in ends.get(&near).into_iter().flatten() {
                    let Some(lane) = self.lanes.get(&key.0).and_then(|list| list.get(key.1)) else {
                        continue;
                    };
                    let leads = lane.end.distance(next.start) <= JOIN_WITHIN_M
                        && (lane.exit_height_m() - next.entry_height_m()).abs() <= LEVELS_APART_M
                        && lane
                            .end_direction()
                            .is_some_and(|way| way.dot(next.start_direction) > -0.5);
                    let from_m = left_m + lane.length_m;
                    if leads && ways.get(key).is_none_or(|known| from_m < *known) {
                        ways.insert(*key, from_m);
                        open.push(Reverse(((from_m * 1e3) as u64, *key)));
                    }
                }
            }
        }
        ways
    }

    /// The lane an ambulance would come to `to` along, at most `beside_m` metres
    /// from the middle of it, how far along it that is,
    /// in metres, and the ways to there. It is the nearest lane whose ways
    /// `will_do`.
    fn lane_beside(
        &self,
        (to, beside_m): (DVec3, f64),
        mut will_do: impl FnMut(LaneKey, &BTreeMap<LaneKey, f64>) -> bool,
    ) -> Option<(LaneKey, f64, BTreeMap<LaneKey, f64>)> {
        let mut beside: Vec<(f64, LaneKey, f64)> = self
            .lanes
            .iter()
            .flat_map(|(tile, list)| {
                let lanes = list.iter().enumerate();
                lanes.map(move |(number, lane)| ((*tile, number), lane))
            })
            .filter(|(_, lane)| lane.class != RoadClass::Motorway && lane.index + 1 == lane.of)
            .filter_map(|(key, lane)| {
                let (gone_m, right_m) = lane.beside(to)?;
                let off_m = (right_m - lane.side_m).abs();
                (off_m < beside_m).then_some((off_m, key, gone_m))
            })
            .collect();
        beside.sort_by(|a, b| a.0.total_cmp(&b.0));
        beside
            .into_iter()
            .take(LANES_TRIED)
            .find_map(|(_, key, gone_m)| {
                let gone_m = (gone_m - STOPS_SHORT_M).max(AMBULANCE_SIZE_M.z.into());
                let ways = self.ways_to(key, gone_m);
                will_do(key, &ways).then_some((key, gone_m, ways))
            })
    }

    /// The same for one who sets out: it can be reached from far enough away.
    fn lane_from_afar(
        &self,
        (to, beside_m): (DVec3, f64),
    ) -> Option<(LaneKey, f64, BTreeMap<LaneKey, f64>)> {
        let least_m = self.emergency.comes_from_m;
        self.lane_beside((to, beside_m), |goal, ways| {
            ways.iter()
                .any(|(from, from_m)| *from != goal && *from_m >= least_m)
        })
    }

    /// Sends the responder of a number on to somewhere else, if a road leads
    /// there from where it is. Returns whether it does.
    pub(in crate::play::server) fn redirect(&mut self, id: u64, to: Geodetic) -> bool {
        self.redirect_near(id, to, BESIDE_ROAD_M)
    }

    /// The same for a place at most `beside_m` metres from the road.
    pub(in crate::play::server) fn redirect_near(
        &mut self,
        id: u64,
        to: Geodetic,
        beside_m: f64,
    ) -> bool {
        let Some(from) = self.cars.iter().find(|car| car.id == id).map(|car| {
            let here = (car.tile, car.lane);
            car.turn.as_ref().and(car.next).unwrap_or(here)
        }) else {
            return false;
        };
        let hurries = |car: &TrafficCar| car.id == id && car.ride != Ride::Cab;
        let found = if let Some(car) = self.cars.iter().find(|car| hurries(car)) {
            self.soonest_beside(car, from, (to.to_ecef(), beside_m))
        } else {
            self.lane_beside((to.to_ecef(), beside_m), |_, ways| ways.contains_key(&from))
        };
        let Some((goal, gone_m, ways)) = found else {
            return false;
        };
        self.set_goal(id, (goal, gone_m), &ways);
        true
    }

    /// The same as [`Self::lane_beside`] for one that hurries there from the lane `from`: on
    /// whichever side of the road it is there the soonest, and never behind it.
    fn soonest_beside(
        &self,
        car: &TrafficCar,
        from: LaneKey,
        (to, beside_m): (DVec3, f64),
    ) -> Option<(LaneKey, f64, BTreeMap<LaneKey, f64>)> {
        let front_m = self
            .lanes
            .get(&from.0)
            .and_then(|list| list.get(from.1))
            .filter(|_| (car.tile, car.lane) == from && car.turn.is_none())
            .map_or(0.0, |lane| lane.gone_m(car.driver.along_m) + car.half_m.1);
        let is_beside = |goal: LaneKey| {
            let lane = |number: usize| self.lanes.get(&from.0)?.get(number);
            goal.0 == from.0
                && lane(goal.1)
                    .zip(lane(from.1))
                    .is_some_and(|(goal, from)| goal.is_beside(from))
        };
        let mut soonest: Option<(f64, LaneKey, f64)> = None;
        self.lane_beside((to, beside_m), |goal, ways| {
            // Every one is looked at, and none taken yet.
            let gone_m = ways.get(&goal).copied().unwrap_or(0.0);
            // It gets over from a lane beside that one, but does not back up.
            let is_same_way = goal == from || is_beside(goal);
            let is_behind = is_same_way && gone_m < front_m;
            if let Some(way_m) = ways.get(&from).filter(|_| !is_behind)
                && soonest.is_none_or(|(least_m, ..)| *way_m < least_m)
            {
                soonest = Some((*way_m, goal, gone_m));
            }
            false
        });
        let (_, goal, gone_m) = soonest?;
        Some((goal, gone_m, self.ways_to(goal, gone_m)))
    }

    /// Has the responder of a number pull up where it is, on its way past somebody.
    pub(in crate::play::server) fn pull_up(&mut self, id: u64) {
        let Some(car) = self
            .cars
            .iter()
            .find(|car| car.id == id && car.turn.is_none())
        else {
            return;
        };
        let here = (car.tile, car.lane);
        let Some(lane) = self.lanes.get(&here.0).and_then(|list| list.get(here.1)) else {
            return;
        };
        let front_m = lane.gone_m(car.driver.along_m) + car.half_m.1;
        let pulls_up = car.errand.as_ref().is_some_and(|errand| {
            errand.goal.0 == here && (errand.goal.1 - front_m).abs() < PULLS_UP_IN_M
        });
        if pulls_up {
            return;
        }
        let speed_m_s = car.driver.speed_m_s;
        let stops_in_m = speed_m_s * speed_m_s / (2.0 * PULLS_UP_M_S2) + 1.0;
        let gone_m = front_m + stops_in_m;
        let ways = self.ways_to(here, gone_m);
        self.set_goal(id, (here, gone_m), &ways);
    }

    /// Has the car of a number go to a place on a lane, so many metres along it, by `ways`.
    pub(super) fn set_goal(
        &mut self,
        id: u64,
        goal: (LaneKey, f64),
        ways: &BTreeMap<LaneKey, f64>,
    ) {
        for car in self.cars.iter_mut().filter(|car| car.id == id) {
            let stood_s = car.errand.as_ref().map_or(0.0, |errand| errand.stood_s);
            // What it chose at the next junction may not be the way any more.
            if car.turn.is_none() {
                car.next = None;
            }
            car.errand = Some(Errand {
                ways: ways.clone(),
                goal,
                stage: Stage::Coming,
                stood_s,
            });
        }
    }

    /// Whether an ambulance can come to somebody at a place.
    pub(in crate::play::server) fn can_reach(&self, to: Geodetic) -> bool {
        self.can_come_near(to, BESIDE_ROAD_M)
    }

    /// Whether one can come to within `beside_m` metres of a place, from far enough
    /// away.
    pub(in crate::play::server) fn can_come_near(&self, to: Geodetic, beside_m: f64) -> bool {
        self.lane_from_afar((to.to_ecef(), beside_m)).is_some()
    }

    /// Where a fire engine or an ambulance would stand that came to within `beside_m` metres of
    /// a place: its middle, on the road.
    pub(in crate::play::server) fn stops_near(
        &self,
        to: Geodetic,
        beside_m: f64,
    ) -> Option<Geodetic> {
        if !self.is_beside_lane(to, beside_m) {
            return None;
        }
        let (key, gone_m, _) = self.lane_from_afar((to.to_ecef(), beside_m))?;
        let lane = self.lanes.get(&key.0)?.get(key.1)?;
        let middle_m = (gone_m - f64::from(FIRE_ENGINE_SIZE_M.z) * 0.5).max(0.0);
        let along_m = along_m_of(lane, middle_m);
        Some(lane.place(along_m, lane.height_m(along_m))?.0)
    }

    /// Whether a place lies in a lane or within `beside_m` metres of the middle of one, also
    /// where the lane ends at a junction.
    pub(in crate::play::server) fn is_beside_lane(&self, place: Geodetic, beside_m: f64) -> bool {
        let at = place.to_ecef();
        self.lanes.values().flatten().any(|lane| {
            let local = lane.frame.to_local(at);
            let reach_m = beside_m + lane.side_m.abs();
            lane.line.windows(2).any(|pair| {
                let &[a, b] = pair else { return false };
                let way = (b.0 - a.0, b.1 - a.1);
                let from = (local.x - a.0, -local.z - a.1);
                let long = way.0 * way.0 + way.1 * way.1;
                let share = (from.0 * way.0 + from.1 * way.1) / long.max(f64::MIN_POSITIVE);
                let share = share.clamp(0.0, 1.0);
                (from.0 - way.0 * share).hypot(from.1 - way.1 * share) < reach_m
            })
        })
    }

    /// Gives ambulances and fire engines their stations.
    pub(in crate::play::server) fn set_stations(
        &mut self,
        stations: impl Iterator<Item = (String, Geodetic)>,
    ) {
        self.stations = stations.map(|(name, at)| (name, at.to_ecef())).collect();
    }

    /// Whether fire engines and ambulances stand before their stations.
    pub(in crate::play::server) fn has_standing_crews(&self) -> bool {
        self.emergency.stands >= 0.5
    }

    /// How far from every player anything may appear in the road, in metres.
    pub(in crate::play::server) fn out_of_sight_m(&self) -> f64 {
        self.emergency.out_of_sight_m
    }

    /// Whether the roads near the players are there.
    pub(in crate::play::server) fn has_roads(&self) -> bool {
        !self.lanes.is_empty()
    }

    /// The station of ambulances and fire engines that is nearest to a place: what it is
    /// called and where it is, Earth-centred.
    pub(in crate::play::server) fn station_for(&self, to: Geodetic) -> Option<(&str, DVec3)> {
        let to = to.to_ecef();
        self.stations
            .iter()
            .min_by(|a, b| a.1.distance(to).total_cmp(&b.1.distance(to)))
            .map(|(name, at)| (name.as_str(), *at))
    }

    /// Where on a lane one sets out whose station is at a place, and how good that is, less
    /// for better: at the station itself, or else as near to it as can be. `way_m` is how far
    /// it is from the start of the lane, in metres, and `along_m` where it would set out
    /// without a station.
    fn start_by_station(
        &self,
        lane: &Lane,
        station: DVec3,
        way_m: f64,
        along_m: f64,
    ) -> Option<(f64, f64)> {
        let rules = &self.emergency;
        if let Some((gone_m, right_m)) = lane.beside(station)
            && right_m.abs() < BESIDE_STATION_M
            && (FROM_LANE_ENDS_M..lane.length_m - lane.end_back_m - FROM_LANE_ENDS_M)
                .contains(&gone_m)
            && (LEAST_FROM_STATION_M..=rules.from_station_m).contains(&(way_m - gone_m))
        {
            return Some((
                along_m_of(lane, gone_m),
                way_m - gone_m - rules.from_station_m,
            ));
        }
        if way_m < rules.comes_from_m {
            return None;
        }
        let (place, _) = lane.place(along_m, lane.height_m(along_m))?;
        let is_near_enough = way_m <= rules.comes_from_m + rules.from_station_m * 0.5;
        // Behind every one of the first kind, and before those too far off.
        let far_m = station.distance(place.to_ecef());
        Some((
            along_m,
            if is_near_enough {
                far_m
            } else {
                TOO_FAR_M + way_m
            },
        ))
    }

    /// Sends an ambulance or a police car to someone at `to`, from out of sight of `players`.
    /// Returns its number, or nothing when no road leads there from far enough
    /// away.
    pub(in crate::play::server) fn send_responder(
        &mut self,
        service: Service,
        (id, to, beside_m): (u64, DVec3, f64),
        players: &[DVec3],
        shapes: &Shapes,
        world: &mut World,
        physics: &mut dyn PhysicsPort,
    ) -> Option<u64> {
        let station_at = matches!(service, Service::Ambulance | Service::Fire)
            .then(|| self.station_for(Geodetic::from_ecef(to)))
            .flatten()
            .map(|(_, at)| at);
        // Where whoever waits at the station can come to goes before what is a little nearer.
        let by_crew = station_at
            .and_then(|at| self.standing_lane(service, at))
            .and_then(|from| {
                self.lane_beside((to, beside_m), |goal, ways| {
                    self.is_way_from(from, goal, ways)
                })
            });
        let (goal, gone_m, ways) = by_crew.or_else(|| self.lane_from_afar((to, beside_m)))?;
        let rules = self.emergency;
        let taken: Vec<DVec3> = self.cars.iter().map(|car| car.place.to_ecef()).collect();
        let station = station_at;
        // One that stands before the station is seen to drive out from there.
        if let Some(mut car) = station.and_then(|at| {
            self.drives_out((id, service, at), (goal, &ways), shapes, world, physics)
        }) {
            car.errand = Some(Errand {
                ways,
                goal: (goal, gone_m),
                stage: Stage::Coming,
                stood_s: 0.0,
            });
            self.cars.push(car);
            return Some(id);
        }
        // The nearest lane that is far enough, and where on it; or that of a station.
        let (key, along_m, place, heading_rad) = ways
            .iter()
            .filter(|(key, from_m)| {
                let least_m = station.map_or(rules.comes_from_m, |_| LEAST_FROM_STATION_M);
                **key != goal && **from_m >= least_m
            })
            .filter_map(|(key, from_m)| {
                let lane = self.lanes.get(&key.0)?.get(key.1)?;
                if lane.length_m < SHORTEST_LANE_M || lane.class == RoadClass::Motorway {
                    return None;
                }
                let in_m = (from_m - rules.comes_from_m)
                    .min(lane.length_m - lane.end_back_m - FROM_LANE_ENDS_M)
                    .max(FROM_LANE_ENDS_M);
                let along_m = along_m_of(lane, in_m);
                let (along_m, ill) = match station {
                    Some(station) => self.start_by_station(lane, station, *from_m, along_m)?,
                    None => (along_m, from_m - in_m),
                };
                let (place, heading) = lane.place(along_m, lane.height_m(along_m))?;
                let at = place.to_ecef();
                let is_free = players
                    .iter()
                    .all(|eye| eye.distance(at) > rules.out_of_sight_m)
                    && taken.iter().all(|car| car.distance(at) > ROOM_M);
                is_free.then_some((ill, *key, along_m, place, heading))
            })
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|(_, key, along_m, place, heading)| (key, along_m, place, heading))?;
        let shape = super::CarShape {
            size: service.size_m(shapes.car.size),
            ground_drop: shapes.car.ground_drop,
        };
        let lane = self.lanes.get(&key.0)?.get(key.1)?;
        let mut car = super::put_out(
            super::PutOut {
                id,
                home: (key.0, key.1, usize::MAX),
                ride: service.ride(),
                shape,
                person_m: shapes.person,
            },
            lane,
            (along_m, moved_aside(place, heading_rad, 0.0), heading_rad),
            &self.rules,
            None,
            world,
            physics,
        );
        car.errand = Some(Errand {
            ways,
            goal: (goal, gone_m),
            stage: Stage::Coming,
            stood_s: 0.0,
        });
        self.cars.push(car);
        Some(id)
    }

    /// The police cars on patrol: the number of each and where it is.
    pub(in crate::play::server) fn patrols(&self) -> impl Iterator<Item = (u64, Geodetic)> {
        self.cars
            .iter()
            .filter(|car| car.ride == Ride::PoliceCar && car.wreck_s.is_none() && !car.is_wanted())
            .map(|car| (car.id, car.place))
    }

    /// Where the responder of a number is, unless it is gone or a wreck.
    pub(in crate::play::server) fn responder(&self, id: u64) -> Option<Responder> {
        let car = self
            .cars
            .iter()
            .find(|car| car.id == id && car.errand.is_some() && car.wreck_s.is_none())?;
        Some(Responder {
            place: car.place,
            heading_rad: car.heading_rad,
            is_there: car.is_at_errand(),
            stood_s: car.errand.as_ref().map_or(0.0, |errand| errand.stood_s),
            half_m: car.half_m,
        })
    }

    /// Where those are who drive by.
    pub(in crate::play::server) fn drivers(&self) -> impl Iterator<Item = Geodetic> {
        let drive = self.cars.iter().filter(|car| car.wreck_s.is_none());
        drive.map(|car| car.place)
    }

    /// Those who have come to help and stand where they are wanted: the number of each and
    /// its place.
    pub(in crate::play::server) fn at_errands(&self) -> impl Iterator<Item = (u64, Geodetic)> {
        self.cars
            .iter()
            .filter(|car| car.ride != Ride::Cab && car.is_at_errand() && car.wreck_s.is_none())
            .map(|car| (car.id, car.place))
    }

    /// Has the responder of a number stay where it is, as near as it can get.
    pub(in crate::play::server) fn halt_responder(&mut self, id: u64) {
        let of_id = self.cars.iter_mut().find(|car| car.id == id);
        if let Some(errand) = of_id.and_then(|car| car.errand.as_mut()) {
            errand.stage = Stage::There;
        }
    }

    /// Lets the responder of a number go: back to its bay, if it has one, or away.
    pub(in crate::play::server) fn dismiss_responder(&mut self, id: u64) {
        let of_id = self.cars.iter_mut().find(|car| car.id == id);
        if let Some(errand) = of_id.and_then(|car| car.errand.as_mut()) {
            errand.stage = Stage::Leaving;
        }
        self.heads_home(id);
    }

    /// The sirens that are on.
    pub(super) fn sirens(&self) -> Vec<Siren> {
        self.cars
            .iter()
            // Whoever runs from the police has none.
            .filter(|car| car.hurries() && car.ride != Ride::Car)
            .map(|car| Siren {
                at: car.place.to_ecef(),
                heading_rad: wrap_angle(car.heading_rad),
            })
            .collect()
    }

    /// Has ambulances and police cars look as they are: with lights and a siren
    /// or without.
    pub(super) fn show_sirens(&self, world: &mut World) {
        for car in &self.cars {
            let [plain, there, hurrying] = match car.ride {
                Ride::Ambulance => [
                    StandIn::Ambulance,
                    StandIn::AmbulanceThere,
                    StandIn::AmbulanceHurrying,
                ],
                Ride::PoliceCar => [
                    StandIn::PoliceCar,
                    StandIn::PoliceCarThere,
                    StandIn::PoliceCarHurrying,
                ],
                Ride::FireEngine => [
                    StandIn::FireEngine,
                    StandIn::FireEngineThere,
                    StandIn::FireEngineHurrying,
                ],
                _ => continue,
            };
            let looks = if car.hurries() {
                hurrying
            } else if car.is_at_errand() {
                there
            } else {
                plain
            };
            if let Some(Appearance::Figure { kind, .. }) = world.get_mut::<Appearance>(car.entity)
                && *kind != looks
            {
                *kind = looks;
            }
        }
    }

    /// How many drivers are at the side of the road for a siren.
    pub(super) fn at_the_side(&self) -> usize {
        let waits = |car: &&TrafficCar| car.makes_way_s > 0.0 && car.aside_m > 0.5;
        self.cars.iter().filter(waits).count()
    }
}
