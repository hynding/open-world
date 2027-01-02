//! Help with driving, for whoever wants it.
//!
//! While the player does not steer, the car is kept in its lane and taken along the way
//! that is shown to a place that was asked for. It is braked before a bend it would not
//! hold, before the end of a road, at a red light, at a stop sign, where it stands a moment,
//! and before whoever is in its lane. Who may go first there is for the player to see. All of
//! it is done with the player's own controls: the server sees somebody who drives with care.

use super::guide::flat_distance_m;
use ow_built::{Road, RoadKind};
use ow_geo::{Geodetic, LocalFrame};
use ow_session::PlayerInput;
use ow_traffic::Lamp;
use ow_vehicles::CarRules;

/// A player who steers more than this steers for themselves.
const STEERS_FROM: f32 = 0.05;
/// How long the player is left alone after they have steered, in seconds.
const LEFT_ALONE_S: f64 = 0.7;
/// Slower than this the handbrake holds the car, in metres per second.
const CREEPS_M_S: f64 = 1.1;
/// How far ahead the car is steered for, in seconds of its way, and at least, in metres.
const STEERS_FOR_S: f64 = 0.75;
const STEERS_FOR_LEAST_M: f64 = 6.0;
/// How far ahead the road is looked at, in metres.
pub(super) const LOOKS_M: f64 = 90.0;
/// How far apart the places on the way ahead are, in metres.
const STEP_M: f64 = 2.0;
/// How gently the car is braked for what is seen in time, in metres per second squared.
const BRAKES_M_S2: f64 = 4.0;
/// What brakes at their hardest do, in metres per second squared.
const BRAKES_MOST_M_S2: f64 = 9.0;
/// How hard bends may be taken, in metres per second squared.
const BENDS_M_S2: f64 = 3.0;
/// How fast the car may be where a road ends, in metres per second.
const AT_END_M_S: f64 = 3.0;
/// How far before somebody the car stops, from middle to middle, in metres.
const STOPS_BEFORE_M: f64 = 7.0;
/// How far beside the way somebody still is in it, in metres.
const IN_THE_WAY_M: f64 = 1.9;
/// How far before a traffic light the middle of the car stops, in metres: the light stands
/// a metre past the line, and the car has a front.
const STOPS_BEFORE_LIGHT_M: f64 = 4.0;
/// How far past that place the car still waits, in metres. Further on it is over the line.
const OVER_LINE_M: f64 = 2.5;
/// How far right of the way the light for it stands at the most, in metres.
const LIGHT_BESIDE_M: f64 = 14.0;
/// How far that is at the least for a car in the lane for turning left, in metres.
const LEFT_LANE_FROM_M: f64 = 4.2;
/// How near the place to stop at a sign the car stands to have stopped for it, in metres, and
/// how long it stands there, in seconds.
const AT_SIGN_M: f64 = 5.0;
const STANDS_S: f64 = 1.0;
/// A sign further away than this is behind the car, or yet to come, in metres.
const SIGN_PASSED_M: f64 = 30.0;
/// How squarely a light faces who it is for, as a cosine.
const LIGHT_FACES_LEAST: f64 = 0.7;
/// How far beside a road the car may be to be put back on it, in metres.
const OFF_ROAD_M: f64 = 3.0;
/// The most a road may point another way than the car to be its road, as a cosine.
const ALONG_LEAST: f64 = 0.6;
/// How near the ends of two roads are that are one road, in metres.
const JOINS_M: f64 = 1.5;
/// How far above or below another a road is that does not join it, in metres.
const LEVELS_M: f64 = 4.0;
/// How far along a road it is looked whether it goes the way shown, in metres.
const TRIES_M: f64 = 14.0;
/// The most roads that are followed one after the other.
const ROADS_MOST: usize = 24;

/// Where somebody is who has the right of way over whoever comes to a give way sign: how far past
/// the sign, and how far to the left of it, at least and at most, in metres.
const COMES_PAST_M: std::ops::Range<f64> = 1.0..22.0;
const COMES_LEFT_M: std::ops::Range<f64> = -2.0..24.0;

/// A place over the ground, in metres east and north of the car.
type Flat = (f64, f64);

fn apart_m(a: Flat, b: Flat) -> f64 {
    (a.0 - b.0).hypot(a.1 - b.1)
}

/// The place on the line from `a` to `b` nearest to `at`, as a share of it.
fn share_along(a: Flat, b: Flat, at: Flat) -> f64 {
    let (east, north) = (b.0 - a.0, b.1 - a.1);
    let square = east * east + north * north;
    if square <= f64::EPSILON {
        return 0.0;
    }
    (((at.0 - a.0) * east + (at.1 - a.1) * north) / square).clamp(0.0, 1.0)
}

fn between(a: Flat, b: Flat, share: f64) -> Flat {
    (a.0 + (b.0 - a.0) * share, a.1 + (b.1 - a.1) * share)
}

/// The unit vector from `a` to `b`, if they are apart.
fn toward(a: Flat, b: Flat) -> Option<Flat> {
    let length = apart_m(a, b);
    (length > 1e-6).then(|| ((b.0 - a.0) / length, (b.1 - a.1) / length))
}

/// How far a place is from a line, in metres.
fn from_line_m(line: &[Flat], at: Flat) -> f64 {
    line.windows(2)
        .filter_map(|pair| {
            let (a, b) = (pair.first()?, pair.get(1)?);
            Some(apart_m(at, between(*a, *b, share_along(*a, *b, at))))
        })
        .fold(f64::INFINITY, f64::min)
}

/// One road near the car.
struct Lane {
    line: Vec<Flat>,
    /// The width of a lane, and how many there are each way.
    wide_m: f64,
    lanes: usize,
    one_way: bool,
}

impl Lane {
    /// How far right of the centre line the middle of the lane is that is nearest to a
    /// place `beside_m` right of it, in metres, for a car that goes along.
    fn middle_m(&self, beside_m: f64) -> f64 {
        let lanes = self.lanes.max(1);
        let from_m = if self.one_way {
            -self.wide_m * lanes as f64 * 0.5
        } else {
            0.0
        };
        let number = ((beside_m - from_m) / self.wide_m)
            .floor()
            .clamp(0.0, lanes as f64 - 1.0);
        from_m + (number + 0.5) * self.wide_m
    }
}

/// The car as it is now.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Now {
    /// Where it is.
    pub place: Geodetic,
    /// The compass direction it points in, in radians.
    pub heading_rad: f64,
    /// How fast it goes forward, in metres per second.
    pub speed_m_s: f64,
}

/// A traffic light near the car.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Signal {
    /// Where it stands.
    pub place: Geodetic,
    /// The compass direction it faces, toward those it is for, in radians.
    pub faces_rad: f64,
    /// What it shows.
    pub lamp: Lamp,
    /// What its arrow shows those who turn left from the middle of the street, if it has one.
    pub arrow: Option<Lamp>,
}

/// Whether one of `others` comes round from the left to a give way sign that faces `faces_rad`,
/// so that whoever it is for has to wait.
pub(super) fn somebody_comes(sign: Geodetic, faces_rad: f64, others: &[Geodetic]) -> bool {
    let frame = LocalFrame::at(sign);
    let (sin, cos) = faces_rad.sin_cos();
    others.iter().any(|other| {
        let local = frame.to_local(other.to_ecef());
        let (east, north) = (local.x, -local.z);
        local.y.abs() < LEVELS_M
            && COMES_PAST_M.contains(&-(east * sin + north * cos))
            && COMES_LEFT_M.contains(&(east * cos - north * sin))
    })
}

/// How far along the path the car has to stop for a light, in metres, if it does.
fn stop_at_m(path: &[Flat], signals: &[(Flat, Signal)], speed_m_s: f64) -> Option<f64> {
    signals
        .iter()
        .filter_map(|(at, signal)| {
            let (index, pair) = path.windows(2).enumerate().min_by(|a, b| {
                let off =
                    |pair: &[Flat]| pair.first().map_or(f64::MAX, |place| apart_m(*place, *at));
                off(a.1).total_cmp(&off(b.1))
            })?;
            let from = *pair.first()?;
            let along = toward(from, *pair.get(1)?)?;
            let (east, north) = (at.0 - from.0, at.1 - from.1);
            let on_m = east * along.0 + north * along.1;
            let right_m = east * along.1 - north * along.0;
            let (sin, cos) = signal.faces_rad.sin_cos();
            let is_for_us = -(sin * along.0 + cos * along.1) > LIGHT_FACES_LEAST
                && (0.0..LIGHT_BESIDE_M).contains(&right_m)
                && on_m.abs() < 2.0 * STEP_M;
            let stop_m = index as f64 * STEP_M + on_m - STOPS_BEFORE_LIGHT_M;
            let arrow = signal.arrow.filter(|_| right_m > LEFT_LANE_FROM_M);
            let stops = match arrow.map_or(signal.lamp, |arrow| arrow.max(signal.lamp)) {
                Lamp::Green => false,
                Lamp::Red => stop_m > -OVER_LINE_M,
                Lamp::Yellow => stop_m > speed_m_s * speed_m_s / (2.0 * BRAKES_M_S2),
            };
            (is_for_us && stops).then_some(stop_m)
        })
        .min_by(f64::total_cmp)
}

/// What helps somebody drive.
#[derive(Debug, Clone, PartialEq, Default)]
pub(super) struct DriveHelp {
    /// How to hold the wheel, -1 to 1, while there is a road to follow.
    steer: Option<f32>,
    /// How hard to brake, 0 to 1.
    brake: f32,
    is_moving: bool,
    /// How long ago the player steered, in seconds.
    let_go_s: f64,
    /// The stop sign the car is before, and how long it has stood there, in seconds.
    at_sign: Option<Geodetic>,
    stood_s: f64,
    /// The stop sign it has stopped for and may pass.
    stopped_for: Option<Geodetic>,
}

impl DriveHelp {
    /// Looks at the road ahead. `way` is the line to a place that was asked for and
    /// `others` are whoever else is about, `signals` the traffic lights, and `signs` the stop
    /// signs, each of which shows red.
    pub fn look<'a>(
        &mut self,
        now: &Now,
        roads: impl Iterator<Item = &'a Road>,
        way: &[Geodetic],
        others: &[Geodetic],
        signals: &[Signal],
        signs: &[Signal],
    ) {
        let frame = LocalFrame::at(now.place);
        let flat = |at: Geodetic| {
            let local = frame.to_local(at.to_ecef());
            (local.x, -local.z)
        };
        let lanes: Vec<Lane> = roads
            .filter_map(|road| {
                let drives = !matches!(
                    road.kind,
                    RoadKind::Path | RoadKind::Rail | RoadKind::Runway
                );
                let line: Vec<Flat> = road
                    .points
                    .iter()
                    .map(|point| {
                        let height_m = f64::from(point.height_m);
                        let (latitude, longitude) =
                            (point.point.latitude_deg, point.point.longitude_deg);
                        (
                            flat(Geodetic::from_degrees(latitude, longitude, height_m)),
                            height_m,
                        )
                    })
                    .filter(|(at, height_m)| {
                        apart_m(*at, (0.0, 0.0)) > LOOKS_M * 0.5
                            || (height_m - now.place.height_m).abs() < LEVELS_M
                    })
                    .map(|(at, _)| at)
                    .collect();
                let one_way = road.goes_one_way();
                let lanes = road.lanes_each_way();
                let sides = if one_way { 1.0 } else { 2.0 };
                (drives && line.len() > 1).then(|| Lane {
                    line,
                    wide_m: f64::from(road.width_m).max(2.0) / (lanes as f64 * sides),
                    lanes,
                    one_way,
                })
            })
            .collect();
        let way: Vec<Flat> = way.iter().map(|at| flat(*at)).collect();
        let others: Vec<Flat> = others
            .iter()
            .filter(|at| {
                (at.height_m - now.place.height_m).abs() < LEVELS_M
                    && flat_distance_m(**at, now.place) < LOOKS_M
            })
            .map(|at| flat(*at))
            .collect();
        let ahead = path(now.heading_rad, &lanes, &way);
        self.is_moving = now.speed_m_s > CREEPS_M_S;
        self.steer = ahead
            .as_ref()
            .and_then(|(path, _)| steer(path, now.heading_rad, now.speed_m_s));
        let straight = || -> Vec<Flat> {
            let (sin, cos) = now.heading_rad.sin_cos();
            (0..(LOOKS_M / STEP_M) as usize)
                .map(|step| (sin * STEP_M * step as f64, cos * STEP_M * step as f64))
                .collect()
        };
        let (path, ends) = ahead.unwrap_or_else(|| (straight(), false));
        let signals: Vec<(Flat, Signal)> = signals
            .iter()
            .filter(|signal| flat_distance_m(signal.place, now.place) < LOOKS_M)
            .map(|signal| (flat(signal.place), *signal))
            .collect();
        self.stopped_for = self
            .stopped_for
            .filter(|sign| flat_distance_m(*sign, now.place) < SIGN_PASSED_M);
        let sign = signs
            .iter()
            .filter(|sign| {
                flat_distance_m(sign.place, now.place) < LOOKS_M
                    && Some(sign.place) != self.stopped_for
            })
            .filter_map(|sign| {
                let stop_m = stop_at_m(&path, &[(flat(sign.place), *sign)], now.speed_m_s)?;
                Some((stop_m, sign.place))
            })
            .min_by(|a, b| a.0.total_cmp(&b.0));
        self.at_sign = sign.filter(|(stop_m, _)| *stop_m < AT_SIGN_M).map(|s| s.1);
        let stop_m = stop_at_m(&path, &signals, now.speed_m_s)
            .into_iter()
            .chain(sign.map(|(stop_m, _)| stop_m))
            .min_by(f64::total_cmp);
        self.brake = brake(&path, ends, &others, stop_m, now.speed_m_s);
    }

    /// Forgets the road: nobody drives.
    pub fn rest(&mut self) {
        *self = Self::default();
    }

    /// Drives with the player: takes the wheel while they leave it alone, and brakes.
    pub fn drive(&mut self, input: &mut PlayerInput, elapsed_s: f64) {
        self.stood_s = match self.at_sign {
            Some(_) if !self.is_moving => self.stood_s + elapsed_s.max(0.0),
            _ => 0.0,
        };
        if self.stood_s >= STANDS_S {
            self.stopped_for = self.at_sign.take();
        }
        if input.right.abs() > STEERS_FROM {
            self.let_go_s = 0.0;
        } else {
            self.let_go_s += elapsed_s.max(0.0);
            if let Some(steer) = self.steer
                && self.is_moving
                && input.forward >= 0.0
                && self.let_go_s >= LEFT_ALONE_S
            {
                input.right = steer;
            }
        }
        if self.brake > 0.0 && input.forward > -self.brake {
            if self.is_moving {
                input.forward = -self.brake;
            } else {
                // The brake pedal would have it go backwards from a stand.
                input.forward = 0.0;
                input.jump = true;
            }
        }
    }
}

/// The road that goes on from the end of what has been followed: which one, from which of
/// its points, and whether along its line or against it.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Onward {
    road: usize,
    point: usize,
    forward: bool,
}

impl Onward {
    fn next(self, line: &[Flat]) -> Option<usize> {
        if self.forward {
            (self.point + 1 < line.len()).then_some(self.point + 1)
        } else {
            self.point.checked_sub(1)
        }
    }

    /// The place so many metres on along the road from the point it is at, or the road's
    /// end.
    fn on(mut self, line: &[Flat], mut metres: f64) -> Option<Flat> {
        let mut at = *line.get(self.point)?;
        while let Some(next) = self.next(line) {
            let to = *line.get(next)?;
            let length = apart_m(at, to);
            if length >= metres {
                return Some(between(at, to, metres / length.max(1e-6)));
            }
            metres -= length;
            at = to;
            self.point = next;
        }
        Some(at)
    }
}

/// Where the car should go: places `STEP_M` apart, and whether the road ends after them.
/// `None` when the car is on no road that goes its way.
fn path(heading_rad: f64, roads: &[Lane], way: &[Flat]) -> Option<(Vec<Flat>, bool)> {
    let ahead = (heading_rad.sin(), heading_rad.cos());
    let here = (0.0, 0.0);
    // The road the car is on.
    let (mut on, mut at, along, _) = roads
        .iter()
        .enumerate()
        .flat_map(|(road, lane)| {
            lane.line
                .windows(2)
                .enumerate()
                .map(move |(index, pair)| (road, lane, index, pair))
        })
        .filter_map(|(road, lane, index, pair)| {
            let (a, b) = (*pair.first()?, *pair.get(1)?);
            let nearest = between(a, b, share_along(a, b, here));
            let off_m = apart_m(nearest, here);
            let along = toward(a, b)?;
            let cos = along.0 * ahead.0 + along.1 * ahead.1;
            let forward = cos > 0.0;
            let half_m = lane.wide_m * lane.lanes as f64 * if lane.one_way { 0.5 } else { 1.0 };
            let goes = cos.abs() > ALONG_LEAST && (forward || !lane.one_way);
            (goes && off_m < half_m + OFF_ROAD_M).then(|| {
                let on = Onward {
                    road,
                    point: if forward { index } else { index + 1 },
                    forward,
                };
                let along = if forward { along } else { (-along.0, -along.1) };
                (on, nearest, along, off_m + 8.0 * (1.0 - cos.abs()))
            })
        })
        .min_by(|a, b| a.3.total_cmp(&b.3))?;
    // How far right of the centre line the car is.
    let beside_m = -at.0 * along.1 + at.1 * along.0;
    let mut right_m = roads.get(on.road)?.middle_m(beside_m);
    let mut path = Vec::new();
    let mut left_m = LOOKS_M;
    let mut over_m = 0.0;
    let mut followed = 1;
    loop {
        let line = &roads.get(on.road)?.line;
        let Some(next) = on.next(line) else {
            return Some((path, true));
        };
        let to = *line.get(next)?;
        if let Some(along) = toward(at, to) {
            let length = apart_m(at, to);
            let mut gone = over_m;
            while gone < length {
                let middle = (at.0 + along.0 * gone, at.1 + along.1 * gone);
                path.push((middle.0 + along.1 * right_m, middle.1 - along.0 * right_m));
                gone += STEP_M;
                left_m -= STEP_M;
                if left_m <= 0.0 {
                    return Some((path, false));
                }
            }
            over_m = gone - length;
            on.point = next;
            at = to;
            let turned = onward(on, along, roads, way);
            match turned {
                Some(turned) if turned != on => {
                    followed += 1;
                    if followed > ROADS_MOST {
                        return Some((path, true));
                    }
                    if turned.road != on.road {
                        right_m = roads.get(turned.road)?.middle_m(right_m);
                    }
                    on = turned;
                }
                Some(_) => {}
                None => return Some((path, true)),
            }
        } else {
            on.point = next;
        }
    }
}

/// Where the way goes on at a point: along the way shown, where there is one, and
/// otherwise straight on.
fn onward(on: Onward, along: Flat, roads: &[Lane], way: &[Flat]) -> Option<Onward> {
    let at = *roads.get(on.road)?.line.get(on.point)?;
    let mut best: Option<(Onward, f64)> = None;
    for (road, lane) in roads.iter().enumerate() {
        for (point, place) in lane.line.iter().enumerate() {
            if apart_m(*place, at) > JOINS_M {
                continue;
            }
            for forward in [true, false] {
                let branch = Onward {
                    road,
                    point,
                    forward,
                };
                if (!forward && lane.one_way) || branch.next(&lane.line).is_none() {
                    continue;
                }
                let Some(probe) = branch.on(&lane.line, TRIES_M) else {
                    continue;
                };
                let Some(goes) = toward(at, probe) else {
                    continue;
                };
                let cos = goes.0 * along.0 + goes.1 * along.1;
                let is_same = road == on.road && forward == on.forward;
                let cost = if way.len() > 1 {
                    // No turning round, and rather straight on where it is all one.
                    if cos < -0.7 {
                        continue;
                    }
                    from_line_m(way, probe) + (1.0 - cos)
                } else {
                    if cos < ALONG_LEAST && !is_same {
                        continue;
                    }
                    1.0 - cos - if is_same { 0.3 } else { 0.0 }
                };
                if best.is_none_or(|(_, least)| cost < least) {
                    best = Some((branch, cost));
                }
            }
        }
    }
    best.map(|(branch, _)| branch)
}

/// How to hold the wheel to get on to the path, -1 to 1.
fn steer(path: &[Flat], heading_rad: f64, speed_m_s: f64) -> Option<f32> {
    let rules = CarRules::default();
    let reach_m = (speed_m_s * STEERS_FOR_S).max(STEERS_FOR_LEAST_M);
    let target = path
        .iter()
        .find(|at| apart_m(**at, (0.0, 0.0)) >= reach_m)
        .or(path.last())?;
    let far_m = apart_m(*target, (0.0, 0.0));
    if far_m < 1.0 {
        return None;
    }
    let off_rad = ow_math::wrap_angle(target.0.atan2(target.1) - heading_rad);
    // The circle through the car and the target that the car is now on a tangent of.
    let wheels_rad = (2.0 * rules.wheelbase_m * off_rad.sin() / far_m).atan();
    let narrowing = 1.0 / (1.0 + speed_m_s.abs() / rules.steer_narrowing_speed_m_s.max(0.1));
    Some((wheels_rad / (rules.max_steer_rad * narrowing)).clamp(-1.0, 1.0) as f32)
}

/// How hard to brake for what is on the path, 0 to 1. `stop_m` is how far along it a red
/// light stops the car, in metres.
fn brake(path: &[Flat], ends: bool, others: &[Flat], stop_m: Option<f64>, speed_m_s: f64) -> f32 {
    /// How many places of the path a bend is measured over.
    const SPAN: usize = 3;
    // For each thing to brake for: how far off it is, and how fast to be there.
    let mut needs_m_s2: f64 = 0.0;
    let mut is_there = false;
    let mut need = |far_m: f64, may_m_s: f64| {
        let over = speed_m_s * speed_m_s - may_m_s * may_m_s;
        if over > 0.0 {
            needs_m_s2 = needs_m_s2.max(over / (2.0 * far_m.max(0.5)));
        }
    };
    for (index, at) in path.iter().enumerate() {
        let far_m = index as f64 * STEP_M;
        if others.iter().any(|other| {
            apart_m(*other, *at) < IN_THE_WAY_M
                && apart_m(*other, (0.0, 0.0)) > STOPS_BEFORE_M * 0.4
        }) {
            need(far_m - STOPS_BEFORE_M, 0.0);
            is_there |= far_m <= STOPS_BEFORE_M + STEP_M;
        }
        let before = index.checked_sub(SPAN).and_then(|before| path.get(before));
        if let (Some(before), Some(after)) = (before, path.get(index + SPAN))
            && let (Some(from), Some(to)) = (toward(*before, *at), toward(*at, *after))
        {
            let turn_rad = (from.0 * to.0 + from.1 * to.1).clamp(-1.0, 1.0).acos();
            let bend_per_m = turn_rad / (SPAN as f64 * STEP_M);
            if bend_per_m > 1e-4 {
                need(far_m, (BENDS_M_S2 / bend_per_m).sqrt());
            }
        }
    }
    if ends {
        need(path.len() as f64 * STEP_M - STEERS_FOR_LEAST_M, AT_END_M_S);
    }
    if let Some(stop_m) = stop_m {
        need(stop_m, 0.0);
        is_there |= stop_m <= STEP_M;
    }
    if is_there {
        // The car stays where it has stopped.
        needs_m_s2 = needs_m_s2.max(BRAKES_M_S2);
    }
    if needs_m_s2 < BRAKES_M_S2 * 0.8 {
        return 0.0;
    }
    (needs_m_s2 / BRAKES_MOST_M_S2).clamp(0.0, 1.0) as f32
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_built::GeoPoint;
    use ow_built::RoadPoint;
    use ow_math::DVec3;

    fn start() -> Geodetic {
        Geodetic::from_degrees(34.02, -118.5, 10.0)
    }

    fn place(east_m: f64, north_m: f64) -> Geodetic {
        Geodetic::from_ecef(LocalFrame::at(start()).to_world(DVec3::new(east_m, 0.0, -north_m)))
    }

    fn road(points: &[Flat]) -> Road {
        Road {
            points: points
                .iter()
                .map(|(east_m, north_m)| {
                    let at = place(*east_m, *north_m);
                    RoadPoint {
                        point: GeoPoint {
                            latitude_deg: at.latitude_rad.to_degrees(),
                            longitude_deg: at.longitude_rad.to_degrees(),
                        },
                        height_m: 10.0,
                    }
                })
                .collect(),
            width_m: 7.0,
            kind: RoadKind::Residential,
            ..Road::default()
        }
    }

    /// Drives a car that rolls where its front wheels point, with the accelerator held
    /// down. Returns where it went and how fast it was at each place.
    fn drives(
        roads: &[Road],
        way: &[Geodetic],
        others: &[Geodetic],
        seconds: f64,
    ) -> Vec<(Flat, f64)> {
        drives_by(roads, way, others, seconds, |_| Vec::new())
    }

    /// The same with traffic lights, which may change as time goes by.
    fn drives_by(
        roads: &[Road],
        way: &[Geodetic],
        others: &[Geodetic],
        seconds: f64,
        signals: impl Fn(f64) -> Vec<Signal>,
    ) -> Vec<(Flat, f64)> {
        drives_past(roads, way, others, seconds, (signals, &[]))
    }

    /// The same with stop signs too.
    fn drives_past(
        roads: &[Road],
        way: &[Geodetic],
        others: &[Geodetic],
        seconds: f64,
        (signals, signs): (impl Fn(f64) -> Vec<Signal>, &[Signal]),
    ) -> Vec<(Flat, f64)> {
        const DT: f64 = 1.0 / 30.0;
        let rules = CarRules::default();
        let (mut at, mut heading_rad, mut speed_m_s) = ((1.0, 0.0), 0.0_f64, 0.0_f64);
        let mut help = DriveHelp::default();
        let mut went = Vec::new();
        for _ in 0..(seconds / DT) as u32 {
            let now = Now {
                place: place(at.0, at.1),
                heading_rad,
                speed_m_s,
            };
            help.look(
                &now,
                roads.iter(),
                way,
                others,
                &signals(went.len() as f64 * DT),
                signs,
            );
            let mut input = PlayerInput {
                forward: if speed_m_s < 14.0 { 0.6 } else { 0.0 },
                ..PlayerInput::default()
            };
            help.drive(&mut input, DT);
            let pull = f64::from(input.forward);
            speed_m_s = (speed_m_s + pull * if pull < 0.0 { 9.0 } else { 4.0 } * DT).max(0.0);
            if input.jump {
                speed_m_s = 0.0;
            }
            let narrowing = 1.0 / (1.0 + speed_m_s / rules.steer_narrowing_speed_m_s);
            let wheels_rad = f64::from(input.right) * rules.max_steer_rad * narrowing;
            heading_rad += speed_m_s * wheels_rad.tan() / rules.wheelbase_m * DT;
            at.0 += heading_rad.sin() * speed_m_s * DT;
            at.1 += heading_rad.cos() * speed_m_s * DT;
            went.push((at, speed_m_s));
        }
        went
    }

    #[test]
    fn a_car_keeps_to_its_lane_round_a_bend_nobody_steers_it_through() {
        // North, round a bend of 40 m, and east, mapped in two pieces.
        let mut points = vec![(0.0, -20.0), (0.0, 100.0)];
        points.extend((1..=9).map(|step| {
            let angle = f64::from(step) * 10.0_f64.to_radians();
            (40.0 - 40.0 * angle.cos(), 100.0 + 40.0 * angle.sin())
        }));
        let roads = [road(&points), road(&[(40.0, 140.0), (400.0, 140.0)])];
        let went = drives(&roads, &[], &[], 30.0);
        let (last, _) = went.last().copied().unwrap();
        assert!(last.0 > 100.0, "it got to {last:?}");
        let line: Vec<Flat> = points.iter().copied().chain([(400.0, 140.0)]).collect();
        for (at, _) in went.iter().skip(90) {
            let off_m = from_line_m(&line, *at);
            assert!((0.5..3.2).contains(&off_m), "{off_m} m off at {at:?}");
        }
        assert!((last.1 - 138.25).abs() < 0.4, "its lane is on the right");
    }

    #[test]
    fn it_turns_where_the_way_turns_and_stops_for_someone_in_the_lane() {
        let roads = [
            road(&[(0.0, -20.0), (0.0, 80.0), (0.0, 300.0)]),
            road(&[(-200.0, 80.0), (0.0, 80.0), (200.0, 80.0)]),
        ];
        let way = [place(0.0, 0.0), place(0.0, 80.0), place(150.0, 80.0)];
        let blocker = place(100.0, 78.25);
        let went = drives(&roads, &way, &[blocker], 40.0);
        let (last, speed_m_s) = went.last().copied().unwrap();
        assert!((last.1 - 78.25).abs() < 0.6, "not in the lane: {last:?}");
        assert!(speed_m_s < 0.7, "still going at {speed_m_s} m/s");
        assert!((88.0..97.0).contains(&last.0), "stopped at {last:?}");
        // With no way shown it goes straight on.
        let went = drives(&roads, &[], &[], 30.0);
        assert!(went.last().unwrap().0.1 > 200.0);
    }

    #[test]
    fn it_waits_at_a_red_light_until_it_is_green() {
        let roads = [
            road(&[(0.0, -20.0), (0.0, 80.0), (0.0, 400.0)]),
            road(&[(-200.0, 80.0), (0.0, 80.0), (200.0, 80.0)]),
        ];
        let light = |east_m: f64, north_m: f64, faces_rad: f64, lamp: Lamp| Signal {
            place: place(east_m, north_m),
            faces_rad,
            lamp,
            arrow: None,
        };
        let south = std::f64::consts::PI;
        let turning = |seconds: f64| {
            let (ours, across) = if seconds < 25.0 {
                (Lamp::Red, Lamp::Green)
            } else {
                (Lamp::Green, Lamp::Red)
            };
            vec![
                light(4.3, 73.0, south, ours),
                // The light of those who come the other way, and one of the road across.
                light(-4.3, 87.0, 0.0, Lamp::Red),
                light(7.0, 84.3, std::f64::consts::FRAC_PI_2, across),
            ]
        };
        let went = drives_by(&roads, &[], &[], 45.0, turning);
        let (at, speed_m_s) = went[24 * 30];
        assert!(speed_m_s < 0.7, "goes at {speed_m_s} m/s");
        assert!((65.0..69.5).contains(&at.1), "waits at {at:?}");
        assert!(went.last().unwrap().0.1 > 200.0, "it goes on with green");
        // Yellow stops who can still stop, and nobody else.
        let path: Vec<Flat> = (0..40)
            .map(|step| (1.75, f64::from(step) * STEP_M))
            .collect();
        let yellow = [((4.3, 30.0), light(4.3, 30.0, south, Lamp::Yellow))];
        assert!(stop_at_m(&path, &yellow, 10.0).is_some_and(|stop_m| (stop_m - 26.0).abs() < 0.1));
        assert_eq!(stop_at_m(&path, &yellow, 20.0), None);
    }

    #[test]
    fn it_stands_a_moment_at_a_stop_sign_and_goes_on() {
        let roads = [
            road(&[(0.0, -20.0), (0.0, 80.0), (0.0, 400.0)]),
            road(&[(-200.0, 80.0), (0.0, 80.0), (200.0, 80.0)]),
        ];
        let sign = |east_m: f64, north_m: f64, faces_rad: f64| Signal {
            place: place(east_m, north_m),
            faces_rad,
            lamp: Lamp::Red,
            arrow: None,
        };
        // Ours, and that of those who come the other way.
        let signs = [sign(4.8, 72.0, std::f64::consts::PI), sign(-4.8, 88.0, 0.0)];
        let went = drives_past(&roads, &[], &[], 40.0, (|_| Vec::new(), &signs));
        let stood: Vec<f64> = went
            .iter()
            .filter(|(_, speed_m_s)| *speed_m_s < 0.1)
            .map(|(at, _)| at.1)
            .filter(|north_m| *north_m > 10.0)
            .collect();
        let seconds = stood.len() as f64 / 30.0;
        assert!((0.9..2.5).contains(&seconds), "stood for {seconds} s");
        assert!(stood.iter().all(|m| (62.0..69.0).contains(m)), "{stood:?}");
        assert!(went.last().unwrap().0.1 > 200.0, "it goes on");
    }

    #[test]
    fn a_give_way_sign_is_for_whoever_comes_from_the_left() {
        // Whoever goes north has the sign to their right, and it faces south.
        let comes = |east_m: f64, north_m: f64| {
            let faces_rad = std::f64::consts::PI;
            somebody_comes(place(5.0, 30.0), faces_rad, &[place(east_m, north_m)])
        };
        assert!(comes(-10.0, 40.0));
        // One behind it, one that has gone by to the right, and one far off.
        assert!(!comes(0.0, 20.0));
        assert!(!comes(16.0, 40.0));
        assert!(!comes(-10.0, 80.0));
    }

    #[test]
    fn a_player_who_steers_is_left_to_it() {
        let mut help = DriveHelp {
            steer: Some(0.4),
            is_moving: true,
            let_go_s: 5.0,
            ..DriveHelp::default()
        };
        let mut input = PlayerInput {
            right: -0.8,
            forward: 1.0,
            ..PlayerInput::default()
        };
        help.drive(&mut input, 0.1);
        assert_eq!((input.right, input.forward), (-0.8, 1.0));
        input.right = 0.0;
        help.drive(&mut input, 0.1);
        assert_eq!(input.right, 0.0, "not at once after they let go");
        help.drive(&mut input, 1.0);
        assert_eq!(input.right, 0.4);
    }
}
