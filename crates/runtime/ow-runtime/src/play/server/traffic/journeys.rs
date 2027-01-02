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
/// Room for what measuring may be out by, in metres.
const ROOM_M: f64 = 1.0;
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
    /// The number of the first lane of each tile: those of one tile come one after the other.
    firsts: HashMap<TileId, u32>,
    /// The lanes that begin in each cube. Only looked up, or gone through to forget some, so what
    /// order it is in makes no difference.
    begin: HashMap<[i64; 3], Vec<LaneKey>>,
    /// How long turning round took by the rules when the ways on were found, in seconds.
    turning_s: Option<f64>,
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

/// The net as it was before lanes came or went.
struct Before {
    firsts: HashMap<TileId, u32>,
    keys: Vec<LaneKey>,
    after: Vec<Vec<LaneKey>>,
    onward: Vec<Vec<Onward>>,
    /// Whether the rules it was made by are those of now.
    is_of_use: bool,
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

/// Whether a place is in a box, given as two corners of it across from each other.
fn is_in(at: DVec3, (least, most): &(DVec3, DVec3)) -> bool {
    at == at.max(*least) && at == at.min(*most)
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
        let number = *self.firsts.get(&key.0)? + key.1 as u32;
        (self.keys.get(number as usize) == Some(&key)).then_some(number)
    }

    /// The lanes that begin where another ends, in order.
    pub(super) fn after(&self, key: LaneKey) -> &[LaneKey] {
        self.number(key)
            .and_then(|number| self.after.get(number as usize))
            .map_or(&[], Vec::as_slice)
    }

    /// Works out the net again after lanes have come or gone. `salt` is what chance is mixed
    /// with. What leads on from a lane is looked for only where a tile came or went by its end.
    pub(super) fn learn(&mut self, lanes: &BTreeMap<TileId, Vec<Lane>>, salt: u64) {
        let old = self.number_anew(lanes);
        let list: Vec<&Lane> = lanes.values().flatten().collect();
        let came = self.sort_beginnings(lanes, &old);
        self.find_ways(&list, &old, &came);
        // Whoever is in one of several lanes may take what those beside it lead to, a little
        // later.
        let steps: Vec<Vec<Step>> = self
            .keys
            .iter()
            .zip(&list)
            .enumerate()
            .map(|(number, (key, lane))| {
                let beside = (0..lane.of).filter_map(|index| {
                    let over = index.abs_diff(lane.index) as u32;
                    let other = (number + index).checked_sub(lane.index)?;
                    let is_of_tile = self.keys.get(other).is_some_and(|it| it.0 == key.0);
                    Some((over, self.onward.get(other).filter(|_| is_of_tile)?))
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
        self.choose_goals(&list, salt);
    }

    /// Gives every lane its number, in the order of their keys, and keeps what was known of the
    /// lines in them. Returns what the net was before.
    fn number_anew(&mut self, lanes: &BTreeMap<TileId, Vec<Lane>>) -> Before {
        let turning_s = self.rules.turning_round_s;
        let old = Before {
            firsts: std::mem::take(&mut self.firsts),
            keys: std::mem::take(&mut self.keys),
            after: std::mem::take(&mut self.after),
            onward: std::mem::take(&mut self.onward),
            is_of_use: self.turning_s == Some(turning_s),
        };
        self.turning_s = Some(turning_s);
        let lines = std::mem::take(&mut self.lines);
        for (tile, list) in lanes {
            let first = self.keys.len();
            self.firsts.insert(*tile, first as u32);
            self.keys
                .extend((0..list.len()).map(|number| (*tile, number)));
            let known = (old.firsts.get(tile)).and_then(|at| lines.get(*at as usize..));
            let known = known.unwrap_or_default().iter().take(list.len()).copied();
            self.lines.extend(known);
            self.lines.resize(self.keys.len(), 0.0);
        }
        old
    }

    /// Sorts where the lanes begin that have come, and forgets those that have gone. Returns
    /// the tiles that have come, each as two corners across from each other of the box that
    /// its lanes begin in, in Earth-centred metres.
    fn sort_beginnings(
        &mut self,
        lanes: &BTreeMap<TileId, Vec<Lane>>,
        old: &Before,
    ) -> Vec<(DVec3, DVec3)> {
        if old.firsts.keys().any(|tile| !lanes.contains_key(tile)) {
            self.begin.retain(|_, there| {
                there.retain(|(tile, _)| lanes.contains_key(tile));
                !there.is_empty()
            });
        }
        let mut came = Vec::new();
        for (tile, list) in lanes {
            if old.firsts.contains_key(tile) {
                continue;
            }
            let mut within = (DVec3::ONE * f64::MAX, DVec3::ONE * f64::MIN);
            for (number, lane) in list.iter().enumerate() {
                let (one, other) = (cube(lane.start), cube(lane.begins));
                self.begin.entry(one).or_default().push((*tile, number));
                if other != one {
                    self.begin.entry(other).or_default().push((*tile, number));
                }
                for at in [lane.start, lane.begins] {
                    within = (within.0.min(at), within.1.max(at));
                }
            }
            let reach = DVec3::ONE * (JOIN_WITHIN_M.max(JOIN_RING_M) + ROOM_M);
            came.push((within.0 - reach, within.1 + reach));
        }
        came
    }

    /// Finds the lanes that begin where each one ends, and those of them that may be taken. What
    /// was found before holds wherever no lane in `came` begins and none has gone.
    fn find_ways(&mut self, list: &[&Lane], old: &Before, came: &[(DVec3, DVec3)]) {
        // The number that each lane has now that had one before.
        let now: Vec<Option<u32>> = old.keys.iter().map(|key| self.number(*key)).collect();
        let now = |number: u32| now.get(number as usize).copied().flatten();
        let mut after: Vec<Vec<LaneKey>> = Vec::with_capacity(list.len());
        let mut onward: Vec<Vec<Onward>> = Vec::with_capacity(list.len());
        for (lane, key) in list.iter().zip(&self.keys) {
            let is_by_new = || {
                let mut came = came.iter();
                came.any(|within| is_in(lane.end, within) || is_in(lane.ends, within))
            };
            let known = || {
                let before = *old.firsts.get(&key.0).filter(|_| old.is_of_use)? as usize + key.1;
                let after = old.after.get(before)?;
                let mut tiles = after.iter().map(|(tile, _)| tile);
                let stands = tiles.all(|tile| self.firsts.contains_key(tile)) && !is_by_new();
                let onward = old.onward.get(before).filter(|_| stands)?;
                let onward = onward.iter().map(|step| {
                    let to = now(step.to)?;
                    Some(Onward { to, ..*step })
                });
                Some((after.clone(), onward.collect::<Option<Vec<Onward>>>()?))
            };
            let (keys, ways) = known().unwrap_or_else(|| {
                let near = self.beginning_by(lane, *key, list);
                let keys = near.iter().filter_map(|at| self.keys.get(*at as usize));
                (keys.copied().collect(), self.ways_on(lane, &near, list))
            });
            after.push(keys);
            onward.push(ways);
        }
        self.after = after;
        self.onward = onward;
    }

    /// The numbers of the lanes that begin where another ends, in order.
    fn beginning_by(&self, lane: &Lane, key: LaneKey, list: &[&Lane]) -> Vec<u32> {
        let exit_m = lane.exit_height_m();
        let around = cubes_by(lane.end, JOIN_WITHIN_M)
            .chain(cubes_by(lane.ends, JOIN_RING_M))
            .filter_map(|cube| self.begin.get(&cube));
        let others = around.flatten().filter(|other| **other != key);
        let mut near: Vec<u32> = others.filter_map(|other| self.number(*other)).collect();
        near.sort_unstable();
        near.dedup();
        near.retain(|other| {
            (list.get(*other as usize)).is_some_and(|other| {
                (other.entry_height_m() - exit_m).abs() <= LEVELS_APART_M && lane.leads_to(other)
            })
        });
        near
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

#[cfg(test)]
mod tests {
    use super::*;
    use ow_geo::Geodetic;

    /// A street on a grid of 60 m by the middle of the map: from one crossing to the next.
    fn lane(number: usize, rng: &mut SeededRng, tile: TileId) -> Lane {
        let frame = LocalFrame::at(Geodetic::from_degrees(34.0, -118.5, 0.0));
        let of_tile = f64::from(tile.x % 4) * 300.0;
        let from = (
            of_tile + (rng.next_f64() * 6.0).floor() * 60.0,
            (rng.next_f64() * 6.0).floor() * 60.0,
        );
        let to = if rng.next_f64() < 0.5 {
            (from.0 + 60.0, from.1)
        } else {
            (from.0, from.1 - 60.0)
        };
        let world = |(east, north): (f64, f64), by: f64| {
            frame.to_world(DVec3::new(east + by, 0.0, by - north))
        };
        let (start, end) = (world(from, 1.5), world(to, 1.5));
        let up_m = if rng.next_f64() < 0.2 { 9.0 } else { 0.0 };
        Lane {
            frame,
            line: vec![from, to],
            length_m: 60.0,
            side_m: 1.5,
            half_wide_m: 1.5,
            road: number,
            index: 0,
            of: 1,
            heights: vec![up_m; 2],
            class: RoadClass::Minor,
            forward: true,
            start,
            end,
            start_direction: (end - start).normalize_or(DVec3::X),
            end_direction: Some((end - start).normalize_or(DVec3::X)),
            entry_height_m: up_m,
            exit_height_m: up_m,
            stop: None,
            start_back_m: 0.0,
            end_back_m: 0.0,
            slots: Vec::new(),
            bus_stops: Vec::new(),
            serves: Vec::new(),
            bins_m: Vec::new(),
            ice_cream_m: Vec::new(),
            school: None,
            is_near_school: false,
            gala: None,
            begins: world(from, 0.0),
            ends: world(to, 0.0),
            ring: None,
            pocket_ahead: None,
            pocket_behind: None,
            is_for_lefts: false,
            surface: super::super::surface::Surface::default(),
        }
    }

    #[test]
    fn a_net_learnt_tile_by_tile_is_that_learnt_at_once() {
        let mut rng = SeededRng::new(7);
        let mut lanes: BTreeMap<TileId, Vec<Lane>> = BTreeMap::new();
        let mut journeys = Journeys::default();
        let mut joined = 0;
        for round in 0..60 {
            // One or two come or go, as when somebody drives through a town.
            for _ in 0..=round % 2 {
                let tile = TileId {
                    level: 12,
                    x: (rng.next_f64() * 4.0) as u32,
                    y: (rng.next_f64() * 2.0) as u32,
                };
                if lanes.remove(&tile).is_none() {
                    let list = (0..25).map(|number| lane(number, &mut rng, tile));
                    lanes.insert(tile, list.collect());
                }
            }
            if round == 40 {
                journeys.rules.turning_round_s += 10.0;
            }
            journeys.learn(&lanes, 3);
            let mut fresh = Journeys {
                rules: journeys.rules,
                ..Journeys::default()
            };
            fresh.learn(&lanes, 3);
            assert_eq!(journeys.keys, fresh.keys);
            assert_eq!(journeys.after, fresh.after);
            let told = |it: &Journeys| format!("{:?} {:?}", it.onward, it.goals);
            assert_eq!(told(&journeys), told(&fresh));
            assert_eq!(journeys.empty_ms, fresh.empty_ms);
            assert_eq!(journeys.due, fresh.due);
            assert_eq!(journeys.lines.len(), journeys.keys.len());
            let between = journeys.keys.iter().zip(&journeys.after);
            joined += between
                .filter(|(key, after)| after.iter().any(|other| other.0 != key.0))
                .count();
        }
        assert!(joined > 100, "tiles are not joined: {joined}");
    }

    #[test]
    fn what_is_known_of_a_line_stays_with_its_lane() {
        let mut rng = SeededRng::new(8);
        let tile = |x| TileId { level: 12, x, y: 0 };
        let mut list = |of| -> Vec<Lane> { (0..5).map(|at| lane(at, &mut rng, of)).collect() };
        let mut lanes = BTreeMap::from([(tile(1), list(tile(1)))]);
        let mut journeys = Journeys::default();
        journeys.learn(&lanes, 3);
        journeys.lines[2] = 4.0;
        lanes.insert(tile(0), list(tile(0)));
        journeys.learn(&lanes, 3);
        assert_eq!(journeys.number((tile(1), 2)), Some(7));
        assert_eq!(journeys.lines[7], 4.0);
        lanes.remove(&tile(1));
        journeys.learn(&lanes, 3);
        assert_eq!(journeys.number((tile(1), 2)), None);
        assert!(journeys.lines.iter().all(|line| *line == 0.0));
    }
}
