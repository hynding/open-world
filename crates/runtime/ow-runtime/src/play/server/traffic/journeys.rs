//! Journeys: where drivers go, and how they find the way there.
//!
//! The lanes around the players are a net. Some of their ends are where roads lead on out of
//! what there is, and those are where most drivers are going; others go to a street near by.
//! For every such place the time from each lane is known, with what stands in line before the
//! junctions in it, and a driver who comes to the end of a lane takes the way with the least.
//! Streets that are shut are no way at all. The times are worked out again one place after
//! another, so that no tick has more than one of them to do.

use super::emergency::LaneKey;
use super::junctions::Stop;
use super::{JOIN_RING_M, JOIN_WITHIN_M, LEVELS_APART_M, Lane, Ride, Traffic, TrafficCar, Way};
use super::{tile_seed, works};
use ow_geo::{LocalFrame, TileId};
use ow_math::{DVec3, SeededRng};
use ow_traffic::{JourneyRules, NO_WAY, RoadClass, RoadNet, Step};
use std::collections::{BTreeMap, HashMap, VecDeque};

/// The edge of the cubes that the beginnings of lanes are sorted into, in metres.
const CUBE_M: f64 = 25.0;
/// Journeys go to so many places at the most in each square of the map with sides of so many
/// metres: where roads lead on out of it, and streets in it.
const AREA_M: f64 = 2_000.0;
const WAYS_OUT: usize = 14;
const STREETS: usize = 8;
/// Two places to go to are at least so far apart, in metres.
const APART_M: f64 = 50.0;
/// No way that takes longer than this is looked for, in milliseconds: on a server with players far
/// apart there are many streets, and nobody drives from one end of them to the other.
const FARTHEST_MS: u32 = 600_000;
/// How near a place is for a journey to there not to be worth it, in metres.
const TOO_NEAR_M: f64 = 120.0;
/// How much longer it takes than driving on to turn left across those who come the other way,
/// to turn left anywhere else, and to turn right, in milliseconds.
const ACROSS_MS: u32 = 9_000;
const LEFT_MS: u32 = 4_000;
/// The same where they have a lane and a green arrow for it.
const BY_ARROW_MS: u32 = 6_000;
const RIGHT_MS: u32 = 2_000;
/// How long it takes to get over into the lane beside, in milliseconds.
const LANE_OVER_MS: u32 = 4_000;
/// How long drivers wait on average where there are lights, and where they stop or give way, in
/// milliseconds.
const LIGHTS_MS: f64 = 12_000.0;
const SIGN_MS: f64 = 5_000.0;
/// The share of its usual speed that a street is driven at.
const DRIVEN_AT: f64 = 0.85;
/// How long each who stands in line in a lane takes those behind, in milliseconds, and how many
/// stand there without it being a jam: they wait for a light.
const EACH_IN_LINE_MS: f64 = 4_500.0;
const LINES_USUAL: f64 = 3.0;
/// Slower than this, a car stands in line, in metres per second.
const IN_LINE_M_S: f64 = 1.5;
/// How much of what was known of a line is replaced each time it is looked at.
const LEARNS: f64 = 0.5;
/// How much better the lane beside has to be for a driver to move over, in milliseconds.
const WORTH_IT_MS: u32 = 1_000;
/// How far from the end of their lane drivers get into the right one for where they go, in
/// metres.
const GETS_OVER_M: std::ops::Range<f64> = 30.0..220.0;
/// The fewest lanes driven after which a guess counts for half.
const GUESSES_FOR: f64 = 4.0;

/// The times from lanes to one place, in milliseconds, for those from where there is a way.
type Times = Vec<(u32, u32)>;

fn time_from(times: &Times, lane: u32) -> Option<u32> {
    let at = times.binary_search_by_key(&lane, |(number, _)| *number);
    times.get(at.ok()?).map(|(_, ms)| *ms)
}

/// A lane that may be taken from the end of another, and which way a driver turns for it.
#[derive(Debug, Clone, Copy)]
struct Onward {
    to: u32,
    way: Way,
    takes_ms: u32,
}

/// Where drivers go, and what they know of the ways.
#[derive(Default)]
pub(in crate::play::server) struct Journeys {
    pub(in crate::play::server) rules: JourneyRules,
    /// Every lane there is, in order, and the number of each.
    keys: Vec<LaneKey>,
    /// The lanes that begin where each one ends, whichever way they lead, in order.
    after: Vec<Vec<LaneKey>>,
    /// Those of them that may be taken from it, by where it lies beside others.
    onward: Vec<Vec<Onward>>,
    net: RoadNet,
    /// How long each lane takes with nobody in it, and how many stand in line there, as far as
    /// is known.
    empty_ms: Vec<u32>,
    lines: Vec<f64>,
    /// How long each takes now.
    takes_ms: Vec<u32>,
    /// The places to go to, with how often they are gone to, and the times to each once they are
    /// worked out. There is no way to one in a street that is shut.
    goals: BTreeMap<LaneKey, (f64, Option<Times>)>,
    /// Those whose times are still to be worked out.
    due: VecDeque<LaneKey>,
    since_s: f64,
}

/// A driver's journey.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(in crate::play::server) struct Journey {
    /// The lane they go to.
    pub(super) goal: LaneKey,
    /// How many lanes they had driven when they set out for it.
    since: u64,
}

fn cube(at: DVec3) -> [i64; 3] {
    [at.x, at.y, at.z].map(|along| (along / CUBE_M).floor() as i64)
}

/// The cubes that anything within `reach_m` of a place is in.
fn cubes_by(at: DVec3, reach_m: f64) -> impl Iterator<Item = [i64; 3]> {
    let (least, most) = (
        cube(at - DVec3::ONE * reach_m),
        cube(at + DVec3::ONE * reach_m),
    );
    (least[0]..=most[0]).flat_map(move |x| {
        (least[1]..=most[1]).flat_map(move |y| (least[2]..=most[2]).map(move |z| [x, y, z]))
    })
}

/// How long it takes to drive along a lane with nobody in it, in milliseconds.
fn empty_ms(lane: &Lane) -> u32 {
    let waits_ms = match lane.stop {
        None => 0.0,
        Some(stop) if stop.goes_first() => 0.0,
        Some(stop) if stop.has_lights() => LIGHTS_MS,
        Some(_) => SIGN_MS,
    };
    (lane.length_m / (lane.class.speed_m_s() * DRIVEN_AT) * 1e3 + waits_ms) as u32
}

/// How long a turn takes more than driving on, in milliseconds.
fn turn_ms(way: Way, stop: Option<Stop>) -> u32 {
    match way {
        Way::On => 0,
        Way::Right => RIGHT_MS,
        Way::Left if stop.is_some_and(|stop| stop.lit.has_arrow) => BY_ARROW_MS,
        Way::Left if stop.is_some() => ACROSS_MS,
        Way::Left => LEFT_MS,
    }
}

impl Journeys {
    fn number(&self, key: LaneKey) -> Option<u32> {
        self.keys.binary_search(&key).ok().map(|at| at as u32)
    }

    /// The lanes that begin where another ends, in order.
    pub(super) fn after(&self, key: LaneKey) -> &[LaneKey] {
        self.number(key)
            .and_then(|number| self.after.get(number as usize))
            .map_or(&[], Vec::as_slice)
    }

    /// Works out the net again after lanes have come or gone. `salt` is what chance is mixed
    /// with.
    pub(super) fn learn(&mut self, lanes: &BTreeMap<TileId, Vec<Lane>>, salt: u64) {
        let all = || {
            lanes.iter().flat_map(|(tile, list)| {
                let list = list.iter().enumerate();
                list.map(move |(number, lane)| ((*tile, number), lane))
            })
        };
        let known: BTreeMap<LaneKey, f64> = self
            .keys
            .iter()
            .zip(&self.lines)
            .filter(|(_, line)| **line > 0.0)
            .map(|(key, line)| (*key, *line))
            .collect();
        self.keys = all().map(|(key, _)| key).collect();
        let list: Vec<&Lane> = all().map(|(_, lane)| lane).collect();
        // Only looked up, never gone through, so what order it is in makes no difference.
        let mut begin: HashMap<[i64; 3], Vec<u32>> = HashMap::with_capacity(list.len());
        let heights_m: Vec<(f64, f64)> = list
            .iter()
            .map(|lane| (lane.entry_height_m(), lane.exit_height_m()))
            .collect();
        let height_m = |number: usize| heights_m.get(number).copied().unwrap_or_default();
        for (number, lane) in list.iter().enumerate() {
            let (one, other) = (cube(lane.start), cube(lane.begins));
            begin.entry(one).or_default().push(number as u32);
            if other != one {
                begin.entry(other).or_default().push(number as u32);
            }
        }
        self.after.clear();
        self.onward.clear();
        let mut near: Vec<u32> = Vec::new();
        for (number, lane) in list.iter().enumerate() {
            let exit_m = height_m(number).1;
            let around = cubes_by(lane.end, JOIN_WITHIN_M)
                .chain(cubes_by(lane.ends, JOIN_RING_M))
                .filter_map(|cube| begin.get(&cube));
            near.clear();
            near.extend(around.flatten().filter(|other| **other as usize != number));
            near.sort_unstable();
            near.dedup();
            near.retain(|other| {
                let entry_m = height_m(*other as usize).0;
                (entry_m - exit_m).abs() <= LEVELS_APART_M
                    && (list.get(*other as usize)).is_some_and(|other| lane.leads_to(other))
            });
            self.onward.push(self.ways_on(lane, &near, &list));
            let keys = near
                .iter()
                .filter_map(|other| self.keys.get(*other as usize));
            self.after.push(keys.copied().collect());
        }
        // Whoever is in one of several lanes may take what those beside it lead to, a little
        // later.
        let steps: Vec<Vec<Step>> = self
            .keys
            .iter()
            .zip(&list)
            .map(|(key, lane)| {
                let beside = (0..lane.of).filter_map(|index| {
                    let over = index.abs_diff(lane.index) as u32;
                    let other = (key.0, (key.1 + index).checked_sub(lane.index)?);
                    Some((over, self.onward.get(self.number(other)? as usize)?))
                });
                let steps = beside.flat_map(|(over, onward)| {
                    onward.iter().map(move |step| Step {
                        to: step.to,
                        takes_ms: step.takes_ms + over * LANE_OVER_MS,
                    })
                });
                steps.collect()
            })
            .collect();
        self.net = RoadNet::of(&steps);
        self.empty_ms = list.iter().map(|lane| empty_ms(lane)).collect();
        let line = |key| known.get(key).copied().unwrap_or(0.0);
        self.lines = self.keys.iter().map(line).collect();
        self.choose_goals(&list, salt);
    }

    /// The lanes of `near` that a driver may take from the end of a lane: only from the one by
    /// the middle of the road to the left, and only from the one by its edge to the right. Where
    /// none leads on, they turn round.
    fn ways_on(&self, lane: &Lane, near: &[u32], list: &[&Lane]) -> Vec<Onward> {
        let Some(ahead) = lane.end_direction() else {
            return Vec::new();
        };
        let right = ahead
            .cross(LocalFrame::at_ecef(lane.end).up)
            .normalize_or(DVec3::ZERO);
        let (mut onward, mut back) = (Vec::new(), Vec::new());
        for number in near {
            let Some(other) = list.get(*number as usize) else {
                continue;
            };
            let along = other.start_direction.dot(ahead);
            let goes_round = lane.ring.is_none() && other.ring.is_some();
            if goes_round || along > -0.5 {
                let way = Way::of(other.start_direction.dot(right).atan2(along));
                onward.push(Onward {
                    to: *number,
                    way,
                    takes_ms: turn_ms(way, lane.stop),
                });
            } else {
                back.push(Onward {
                    to: *number,
                    way: Way::Left,
                    takes_ms: (self.rules.turning_round_s.max(0.0) * 1e3) as u32,
                });
            }
        }
        if onward.is_empty() {
            return back;
        }
        if onward.iter().any(|step| lane.may_turn(step.way)) {
            onward.retain(|step| lane.may_turn(step.way));
        }
        onward
    }

    /// Chooses the places that journeys go to, and has the times to all of them worked out
    /// again.
    fn choose_goals(&mut self, list: &[&Lane], salt: u64) {
        struct Place {
            number: usize,
            score: f64,
            leads_out: bool,
            at: DVec3,
        }
        let mut places: Vec<Place> = Vec::new();
        for (number, lane) in list.iter().enumerate() {
            if lane.index + 1 != lane.of || lane.ring.is_some() {
                continue;
            }
            let Some(key) = self.keys.get(number) else {
                continue;
            };
            let onward = self.onward.get(number).map_or(&[][..], Vec::as_slice);
            let after = self.after.get(number).map_or(&[][..], Vec::as_slice);
            // Where there is only the way back, a road ends or leaves what is known.
            let leads_out = match lane.class {
                RoadClass::Street => false,
                _ => onward.is_empty() || is_back_only(lane, after, list, &self.keys),
            };
            let is_street =
                matches!(lane.class, RoadClass::Street | RoadClass::Minor) && !leads_out;
            if !leads_out && !(is_street && lane.length_m > super::SHORTEST_LANE_M) {
                continue;
            }
            let chance = SeededRng::new(tile_seed(key.0) ^ salt)
                .fork(0x10_0000 + key.1 as u64)
                .next_f64();
            let counts = match lane.class {
                RoadClass::Motorway => 4.0,
                RoadClass::Major => 3.0,
                RoadClass::Minor | RoadClass::Street => 1.0,
            };
            places.push(Place {
                number,
                score: counts + chance,
                leads_out,
                at: lane.end,
            });
        }
        places.sort_by(|a, b| b.score.total_cmp(&a.score).then(a.number.cmp(&b.number)));
        let mut goals: BTreeMap<LaneKey, (f64, Option<Times>)> = BTreeMap::new();
        let mut taken: BTreeMap<([i64; 3], bool), Vec<DVec3>> = BTreeMap::new();
        for place in places {
            let area = [place.at.x, place.at.y, place.at.z].map(|m| (m / AREA_M).floor() as i64);
            let there = taken.entry((area, place.leads_out)).or_default();
            let most = if place.leads_out { WAYS_OUT } else { STREETS };
            if there.len() >= most || there.iter().any(|at| at.distance(place.at) < APART_M) {
                continue;
            }
            there.push(place.at);
            let local = self.rules.local_share.clamp(0.0, 1.0);
            let counts = if place.leads_out {
                place.score.floor() * (1.0 - local) / WAYS_OUT as f64
            } else {
                local / STREETS as f64
            };
            if let Some(key) = self.keys.get(place.number) {
                goals.insert(*key, (counts, None));
            }
        }
        self.goals = goals;
        self.look_at_lines(list.len());
        self.due = self.goals.keys().copied().collect();
    }

    /// Sets how long each of `lanes` lanes takes by how many stand in line there.
    fn look_at_lines(&mut self, lanes: usize) {
        let minds = self.rules.minds_jams.max(0.0);
        self.takes_ms.clear();
        self.takes_ms.extend((0..lanes).map(|number| {
            let line = self.lines.get(number).copied().unwrap_or(0.0);
            let empty_ms = self.empty_ms.get(number).copied().unwrap_or(0);
            let more_ms = (line - LINES_USUAL).max(0.0) * EACH_IN_LINE_MS * minds;
            empty_ms.saturating_add(more_ms as u32).min(NO_WAY - 1)
        }));
    }

    /// How long it is to a place from the end of a lane, in milliseconds, if its driver stays in
    /// that lane.
    fn left_from_end_ms(&self, times: &Times, key: LaneKey) -> Option<u32> {
        let onward = self.onward.get(self.number(key)? as usize)?;
        let ways = onward.iter().filter_map(|step| {
            let left_ms = time_from(times, step.to)?;
            Some(left_ms.saturating_add(step.takes_ms))
        });
        ways.min()
    }
}

/// Whether all that begins at the end of a lane leads back the way it came.
fn is_back_only(lane: &Lane, after: &[LaneKey], list: &[&Lane], keys: &[LaneKey]) -> bool {
    let Some(ahead) = lane.end_direction() else {
        return false;
    };
    after.iter().all(|key| {
        let number = keys.binary_search(key).ok();
        let other = number.and_then(|number| list.get(number));
        other.is_some_and(|other| other.ring.is_none() && other.start_direction.dot(ahead) <= -0.5)
    })
}

impl Lane {
    /// Whether a driver in this lane may turn that way at its end, where there are others
    /// beside it.
    pub(super) fn may_turn(&self, way: Way) -> bool {
        match way {
            Way::On => !self.is_for_lefts,
            Way::Left => self.index == 0,
            Way::Right => self.index + 1 == self.of,
        }
    }
}

impl TrafficCar {
    /// Whether its driver goes from somewhere to somewhere, of those of whom `share` do.
    fn travels(&self, share: f64) -> bool {
        matches!(self.ride, Ride::Car | Ride::Motorcycle)
            && self.errand.is_none()
            && (share >= 1.0 || SeededRng::new(self.id).fork(0x7a).next_f64() < share)
    }
}

impl Traffic {
    /// Has drivers hear of what has changed in the streets, for `dt` seconds.
    pub(super) fn step_journeys(&mut self, dt: f64) {
        let journeys = &mut self.journeys;
        if journeys.goals.is_empty() {
            return;
        }
        journeys.since_s += dt;
        let hears_s = journeys.rules.hears_within_s.max(1.0);
        if journeys.due.is_empty() && journeys.since_s >= hears_s {
            journeys.since_s = 0.0;
            self.look_at_jams();
        }
        let journeys = &mut self.journeys;
        // All at once after streets have come or been shut, and else little by little.
        let Some(goal) = journeys.due.pop_front() else {
            return;
        };
        if let Some(number) = journeys.number(goal) {
            let mut takes_ms = std::mem::take(&mut journeys.takes_ms);
            let closed = self.shut.iter().filter_map(|key| journeys.number(*key));
            let closed: Vec<(usize, u32)> = closed
                .filter_map(|lane| Some((lane as usize, *takes_ms.get(lane as usize)?)))
                .collect();
            for (lane, _) in &closed {
                takes_ms[*lane] = NO_WAY;
            }
            let left = journeys.net.times_to(number, &takes_ms, FARTHEST_MS);
            for (lane, ms) in closed {
                takes_ms[lane] = ms;
            }
            journeys.takes_ms = takes_ms;
            if let Some((_, times)) = journeys.goals.get_mut(&goal) {
                let times = times.get_or_insert_default();
                times.clear();
                times.extend(
                    (0..)
                        .zip(left)
                        .filter(|(_, ms)| *ms != NO_WAY)
                        .map(|(lane, ms): (u32, u32)| (lane, ms)),
                );
            }
        }
    }

    /// Counts who stands in line in each lane, and has the times worked out anew.
    fn look_at_jams(&mut self) {
        let mut lines = vec![0.0; self.journeys.keys.len()];
        for car in &self.cars {
            if car.driver.speed_m_s >= IN_LINE_M_S || car.is_off_the_lanes() {
                continue;
            }
            if let Some(number) = self.journeys.number((car.tile, car.lane))
                && let Some(line) = lines.get_mut(number as usize)
            {
                *line += 1.0;
            }
        }
        // What road works narrow is as slow as with some more in line.
        for closure in &self.closed {
            if let Some(number) = self.journeys.number(works::lane_of(closure))
                && let Some(line) = lines.get_mut(number as usize)
            {
                *line += LINES_USUAL;
            }
        }
        for (known, line) in self.journeys.lines.iter_mut().zip(&lines) {
            *known += (line - *known) * LEARNS;
        }
        self.journeys.look_at_lines(lines.len());
        self.journeys.due = self.journeys.goals.keys().copied().collect();
    }

    /// Has the times worked out again after streets were shut or opened.
    pub(super) fn ways_changed(&mut self) {
        self.journeys.due = self.journeys.goals.keys().copied().collect();
    }

    /// Gives a driver somewhere to go if they have nowhere, or are there.
    pub(super) fn sets_out_for(&mut self, index: usize) {
        let journeys = &self.journeys;
        let Some(car) = self.cars.get(index) else {
            return;
        };
        if !car.travels(journeys.rules.share) {
            return;
        }
        let here = (car.tile, car.lane);
        let goes_on = car.journey.is_some_and(|journey| {
            let goal = journeys.goals.get(&journey.goal);
            goal.is_some_and(|(_, times)| {
                // Nothing is known of the ways there yet, or there is one.
                journey.goal != here
                    && times
                        .as_ref()
                        .is_none_or(|times| journeys.left_from_end_ms(times, here).is_some())
            })
        });
        if goes_on {
            return;
        }
        let Some(lane) = self
            .lanes
            .get(&car.tile)
            .and_then(|list| list.get(car.lane))
        else {
            return;
        };
        let usual_m_s = RoadClass::Minor.speed_m_s();
        let mut to: Vec<(f64, LaneKey)> = Vec::new();
        for (goal, (counts, times)) in &journeys.goals {
            let Some(at) = self.lanes.get(&goal.0).and_then(|list| list.get(goal.1)) else {
                continue;
            };
            let far_m = at.end.distance(lane.end);
            if *goal == here || far_m < TOO_NEAR_M {
                continue;
            }
            let left_ms = times
                .as_ref()
                .and_then(|times| journeys.left_from_end_ms(times, here));
            let Some(left_ms) = left_ms else {
                continue;
            };
            // Where they are lies on their way: nobody is on the road to where they came from.
            let straight = (far_m / usual_m_s * 1e3 / f64::from(left_ms.max(1))).min(1.0);
            to.push((counts * straight.powi(3), *goal));
        }
        let all: f64 = to.iter().map(|(counts, _)| counts).sum();
        let mut left = SeededRng::new(car.id)
            .fork(0x70_0000 + car.lanes_driven)
            .next_f64()
            * all;
        let goal = to
            .iter()
            .find(|(counts, _)| {
                left -= counts;
                left <= 0.0
            })
            .or(to.last())
            .map(|(_, goal)| *goal);
        let since = car.lanes_driven;
        if let Some(car) = self.cars.get_mut(index) {
            self.watch.set_out += u32::from(goal.is_some());
            self.watch.arrived += u32::from(car.journey.is_some_and(|it| it.goal == here));
            car.journey = goal.map(|goal| Journey { goal, since });
        }
    }

    /// Which of these lanes from the end of its own a car takes to where it goes, as their
    /// place in the list: that from which it is the least time, as its driver guesses it.
    pub(super) fn way_on_journey<'a>(
        &self,
        car: &TrafficCar,
        roads: impl Iterator<Item = (TileId, &'a [usize], Way)>,
    ) -> Option<usize> {
        let journey = car.journey?;
        let times = self.journeys.goals.get(&journey.goal)?.1.as_ref()?;
        let stop = self.lanes.get(&car.tile)?.get(car.lane)?.stop;
        let driven = car.lanes_driven.saturating_sub(journey.since) as f64;
        let guess_ms = self.journeys.rules.guesses_within_s.max(0.0) * 1e3 * GUESSES_FOR
            / (GUESSES_FOR + driven);
        let mut best: Option<(f64, usize)> = None;
        for (place, (tile, numbers, way)) in roads.enumerate() {
            let left = numbers.iter().filter_map(|number| {
                let lane = self.journeys.number((tile, *number))?;
                time_from(times, lane)
            });
            let Some(left_ms) = left.min() else {
                continue;
            };
            let road = numbers.first().copied().unwrap_or(0) as u64;
            let guess = SeededRng::new(car.id ^ tile_seed(tile))
                .fork(road)
                .next_f64();
            let takes_ms = f64::from(left_ms) + f64::from(turn_ms(way, stop)) + guess * guess_ms;
            if best.is_none_or(|(least_ms, _)| takes_ms < least_ms) {
                best = Some((takes_ms, place));
            }
        }
        best.map(|(_, place)| place)
    }

    /// The lane beside its own that a driver has to get into for where they go, as its number in
    /// the tile, and whether they are to stay in their own.
    pub(super) fn lane_for_journey(&self, car: &TrafficCar, lane: &Lane) -> (Option<usize>, bool) {
        let left_m = lane.left_m(car.driver.along_m);
        if lane.of < 2 || car.turn.is_some() || !GETS_OVER_M.contains(&left_m) {
            return (None, false);
        }
        let times = car
            .journey
            .and_then(|journey| self.journeys.goals.get(&journey.goal));
        let Some(times) = times.and_then(|(_, times)| times.as_ref()) else {
            return (None, false);
        };
        let from_ms = |index: usize| {
            let number = (car.lane + index).checked_sub(lane.index)?;
            Some((
                self.journeys.left_from_end_ms(times, (car.tile, number))?,
                number,
            ))
        };
        let own_ms = from_ms(lane.index).map_or(NO_WAY, |(ms, _)| ms);
        let mut stays = false;
        let mut best: Option<(u32, usize)> = None;
        for index in (0..lane.of).filter(|index| *index != lane.index) {
            let over_ms = index.abs_diff(lane.index) as u32 * LANE_OVER_MS;
            let Some((ms, _)) = from_ms(index) else {
                stays |= own_ms != NO_WAY;
                continue;
            };
            stays |= ms > own_ms.saturating_add(WORTH_IT_MS);
            let ms = ms.saturating_add(over_ms);
            if ms.saturating_add(WORTH_IT_MS) < own_ms && best.is_none_or(|(least, _)| ms < least) {
                best = Some((ms, index));
            }
        }
        let over = best.and_then(|(_, index)| {
            // One lane at a time.
            let next = if index > lane.index {
                lane.index + 1
            } else {
                lane.index - 1
            };
            (car.lane + next).checked_sub(lane.index)
        });
        (over, stays)
    }
}
