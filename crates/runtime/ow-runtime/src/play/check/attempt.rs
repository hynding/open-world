//! An automatic player that attempts a scenario.
//!
//! It proves that a scenario written for a real place can be finished
//! there, and says how long each step took, which is what the medals are
//! set by. It plays as a plain player would who follows the marker: it
//! heads straight for the next place on foot, in the water, in or on any
//! vehicle and in the air, gets into the vehicle the scenario put out and
//! out again when told to, flies a helicopter high over the roofs and sets it
//! down at the last place before it is told to get out, and buys the first thing on the list at a
//! counter. It knows nothing of walls, so the scenario's own places must
//! lead it round them.

use super::{RATE_HZ, Scripted, Shared, lock};
use crate::play::{PlayConfig, PlayServer};
use crate::{ClientPorts, ServerPorts, Simulation};
use ow_flight::HelicopterRules;
use ow_geo::{Geodetic, LocalFrame};
use ow_scenario::{Goal, Scenario};
use ow_session::{PlayerActivity, PlayerInput, PlayerStatus};
use std::f64::consts::PI;
use std::sync::{Arc, Mutex};

/// The longest a player waits for the world to arrive, in seconds.
pub(super) const ARRIVES_WITHIN_S: f64 = 60.0;
/// How often a control that is pressed again and again is pressed, in
/// frames.
const PRESS_EVERY_FRAMES: u32 = 45;
/// Slower than this, a vehicle that is meant to move is taken to be stuck,
/// in metres per second.
const STUCK_BELOW_M_S: f64 = 0.4;
/// How long anyone is stuck before they try another way, and how long
/// they go that way, in seconds.
const STUCK_FOR_S: f64 = 2.0;
/// How long another way is tried for, in seconds.
const ANOTHER_WAY_FOR_S: f64 = 1.5;
/// Stuck again within this of where it last was, it goes another way for
/// longer than the time before, in metres.
const SAME_PLACE_M: f64 = 12.0;
/// The most times longer it does.
const LONGER_AT_MOST: f64 = 4.0;
/// The fastest the automatic player drives anything, in metres per second.
const DRIVES_AT_MOST_M_S: f64 = 12.0;
/// How hard it brakes for a place it is to turn at, in metres per second
/// squared.
const SLOWS_BY_M_S2: f64 = 2.5;
/// How fast it takes a sharp corner, in metres per second.
const CORNERS_AT_M_S: f64 = 4.5;
/// A turn of this much is a sharp corner, in radians. A lesser one is
/// taken faster in proportion.
const SHARP_RAD: f64 = 1.0;
/// How far behind a car ahead it stays: metres, and seconds of its speed.
const FOLLOWS_AT_M: f64 = 7.0;
/// The seconds of its speed it stays behind a car ahead.
const FOLLOWS_AT_S: f64 = 1.2;
/// How far to the right of the line from place to place it drives a car, in metres.
const KEEPS_RIGHT_M: f64 = 0.4;
/// How far to the side a car is still in the way, in metres.
const LANE_HALF_M: f64 = 2.2;
/// How far from someone ahead it brakes: metres, and seconds of its speed.
const BRAKES_FOR_PEOPLE_AT_M: f64 = 5.0;
/// The seconds of its speed it leaves to someone ahead.
const BRAKES_FOR_PEOPLE_AT_S: f64 = 1.0;
/// How far to the side someone is still in the way, in metres.
const PERSON_HALF_M: f64 = 1.5;
/// Behind somebody who walks along the road it goes no faster than this, in metres per
/// second. After so many seconds of that it goes round them on the left: so far left of the
/// line, in metres, no faster than so many metres per second, for so many seconds.
const BEHIND_SOMEONE_M_S: f64 = 3.0;
const BEHIND_SOMEONE_FOR_S: f64 = 1.5;
const ROUND_SOMEONE_M: f64 = 3.0;
/// The same on a bicycle or motorcycle, which is narrower and keeps to its path, in metres.
const ROUND_ON_TWO_WHEELS_M: f64 = 2.0;
/// How far ahead it looks for the side that is free, in metres.
const LOOKS_ROUND_M: f64 = 25.0;
const ROUND_SOMEONE_M_S: f64 = 5.0;
const ROUND_SOMEONE_FOR_S: f64 = 8.0;
/// How far along its line it steers for: metres.
const LOOKS_AHEAD_M: f64 = 8.0;
/// And as many seconds of its speed.
const LOOKS_AHEAD_S: f64 = 0.8;
/// Slow enough to get out, in metres per second.
const STANDS_BELOW_M_S: f64 = 0.8;
/// How high above the ground the parachute is opened, in metres.
const OPENS_AT_M: f64 = 260.0;
/// The share of what is newly seen in how fast the way is turning.
const SMOOTHS_BY: f64 = 0.1;
/// The fastest a wingsuit is turned, in radians per second.
const TURNS_AT_MOST_RAD_S: f64 = 0.15;
/// How near its place the player opens the parachute however high they
/// still are, in metres.
const OPENS_WITHIN_M: f64 = 100.0;
/// The metres down for each metre along above which the suit's nose is pushed
/// down: somewhat more than it glides at by itself. With the wind behind it
/// the suit would else come over its place with height to spare, and a
/// parachute takes long to lose it.
const DIVES_ABOVE: f64 = 0.5;
/// How nearly the suit flies at its place before it dives, in radians: a
/// turn costs height of its own.
const DIVES_WITHIN_RAD: f64 = 0.4;

/// How high above the ground a helicopter is flown, which clears all but the
/// tallest towers of a city's middle, and how high it is before it goes
/// anywhere, in metres.
const CRUISES_AT_M: (f64, f64) = (150.0, 120.0);
/// The fastest a helicopter is flown, in metres per second.
const FLIES_AT_MOST_M_S: f64 = 45.0;
/// How hard a helicopter is slowed for its place, in metres per second
/// squared.
const HOVERS_BY_M_S2: f64 = 1.2;
/// How near its place a helicopter goes down, in metres, and how fast it may
/// be going as it starts to, in metres per second.
const LANDS_WITHIN: (f64, f64) = (1.5, 1.0);
/// A helicopter that sinks more slowly than this while it is asked to go down
/// has landed, in metres per second.
const LANDED_BELOW_M_S: f64 = 0.05;
/// How long it stands like that before the pilot gets out, in seconds.
const LANDED_FOR_S: f64 = 2.0;

/// How an attempt at a scenario went.
#[derive(Debug, Clone, PartialEq)]
pub struct Attempt {
    /// When each step was finished, in seconds since the player stood in
    /// the world, with its text.
    pub steps: Vec<(f64, String)>,
    /// What the player was told at the end: for a timed scenario the
    /// medal and the time. `None` when the end was not reached.
    pub finished: Option<String>,
    /// The seconds from the end of the first step to the end of the last,
    /// which is what a timed scenario counts.
    pub seconds: Option<f64>,
    /// What the player was told each time an attempt failed.
    pub failures: Vec<String>,
    /// Where the player was last: latitude and longitude in degrees and
    /// what they were doing.
    pub last_seen: (f64, f64, PlayerActivity),
}

/// How long it tries to get to the middle of a vehicle before it gets in from where it is, in
/// seconds.
const BY_IT_FOR_S: f64 = 3.0;

/// The automatic player.
pub(super) struct Autopilot {
    pub(super) scenario: Scenario,
    /// The way it last moved, in radians clockwise from north.
    track_rad: f64,
    /// How fast that way turns, in radians per second, smoothed.
    turning_rad_s: f64,
    before: Option<Geodetic>,
    /// How long it has not got anywhere, and how long it still tries
    /// another way, in seconds.
    stuck_s: f64,
    another_way_s: f64,
    /// How long it has crept along behind somebody, and how long it still goes round them, in
    /// seconds.
    behind_someone_s: f64,
    round_someone_s: f64,
    /// How far to the right of its line it goes round them on two wheels, in metres.
    round_right_m: f64,
    /// Where it was last stuck, and how many times over there it has been.
    stuck_at: Option<(Geodetic, f64)>,
    /// Which side it tries next.
    side: f32,
    /// How long a helicopter has stood where it was to land, in seconds.
    landed_s: f64,
    /// Whether a helicopter is on its way down to its place.
    goes_down: bool,
    /// How long it has stood by the vehicle it is to get into, in seconds.
    by_it_s: f64,
    frames: u32,
}

/// Metres east and north from one place to another.
pub(super) fn towards(from: Geodetic, (latitude_deg, longitude_deg): (f64, f64)) -> (f64, f64) {
    let to = Geodetic::from_degrees(latitude_deg, longitude_deg, from.height_m);
    let local = LocalFrame::at(from).to_local(to.to_ecef());
    (local.x, -local.z)
}

/// An angle brought to between minus and plus half a turn.
fn wrapped(angle_rad: f64) -> f64 {
    (angle_rad + PI).rem_euclid(2.0 * PI) - PI
}

impl Autopilot {
    /// A player who has not moved yet and faces a heading in radians.
    pub(super) fn new(scenario: Scenario, heading_rad: f64) -> Self {
        Self {
            scenario,
            track_rad: heading_rad,
            turning_rad_s: 0.0,
            before: None,
            stuck_s: 0.0,
            another_way_s: 0.0,
            behind_someone_s: 0.0,
            round_someone_s: 0.0,
            round_right_m: 0.0,
            stuck_at: None,
            side: -1.0,
            landed_s: 0.0,
            goes_down: false,
            by_it_s: 0.0,
            frames: 0,
        }
    }

    /// The place to head for on a step: its own, or that of the next step
    /// that has one.
    fn heads_for(&self, step: usize, from: Geodetic) -> Option<(f64, f64)> {
        if self.scenario.steps.get(step).map(|step| step.goal) == Some(Goal::Enter) {
            return self
                .scenario
                .props
                .iter()
                .map(|prop| (prop.latitude_deg, prop.longitude_deg))
                .min_by(|a, b| {
                    let away = |at: (f64, f64)| {
                        let (east, north) = towards(from, at);
                        east.hypot(north)
                    };
                    away(*a).total_cmp(&away(*b))
                });
        }
        self.scenario
            .steps
            .iter()
            .skip(step)
            .find_map(|step| match step.goal {
                Goal::Reach {
                    latitude_deg,
                    longitude_deg,
                    ..
                } => Some((latitude_deg, longitude_deg)),
                _ => None,
            })
    }

    /// How sharp the turn at a step's place is, in radians: that between
    /// the way there and the way to the next. It stops where there is none.
    fn corner_after(&self, step: usize, at: Geodetic) -> f64 {
        let here = self.heads_for(step, at).map(|place| towards(at, place));
        let next = self.heads_for(step + 1, at).map(|place| towards(at, place));
        let (Some(here), Some(next)) = (here, next) else {
            return PI;
        };
        let from = here.0.atan2(here.1);
        let onward = (next.0 - here.0).atan2(next.1 - here.1);
        wrapped(onward - from)
    }

    /// The way to steer to keep to the line from the place of the step
    /// before to the one headed for, or straight there where there is no
    /// step before that has a place. It keeps `right_m` metres to the right of the line.
    fn along_the_line(
        &self,
        step: usize,
        at: Geodetic,
        (speed, right_m): (f64, f64),
    ) -> Option<f64> {
        let place = |step: usize| match self.scenario.steps.get(step)?.goal {
            Goal::Reach {
                latitude_deg,
                longitude_deg,
                ..
            } => Some(towards(at, (latitude_deg, longitude_deg))),
            _ => None,
        };
        let (from, to) = (place(step.checked_sub(1)?)?, place(step)?);
        let (east, north) = (to.0 - from.0, to.1 - from.1);
        let long = east.hypot(north).max(1.0);
        let done = (-from.0 * east - from.1 * north) / long;
        let aim = (done + LOOKS_AHEAD_M + speed * LOOKS_AHEAD_S).min(long) / long;
        let (right_east, right_north) = (north / long * right_m, -east / long * right_m);
        Some((from.0 + east * aim + right_east).atan2(from.1 + north * aim + right_north))
    }

    /// True on this frame if a control that is pressed over and over is
    /// to be pressed.
    pub(super) fn presses(&self) -> bool {
        self.frames.is_multiple_of(PRESS_EVERY_FRAMES)
    }

    /// Sets the controls for the next frame.
    pub(super) fn decide(
        &mut self,
        status: &PlayerStatus,
        (at, facing_rad): (Geodetic, f64),
        (traffic, people): (&[Geodetic], &[Geodetic]),
        input: &mut PlayerInput,
    ) {
        self.frames = self.frames.wrapping_add(1);
        let dt = 1.0 / RATE_HZ;
        let speed = f64::from(status.speed_m_s);
        if let Some(before) = self.before {
            let (east, north) = towards(
                before,
                (at.latitude_rad.to_degrees(), at.longitude_rad.to_degrees()),
            );
            if east.hypot(north) > 0.02 {
                let track_rad = east.atan2(north);
                let turning = wrapped(track_rad - self.track_rad) / dt;
                self.turning_rad_s += (turning - self.turning_rad_s) * SMOOTHS_BY;
                self.track_rad = track_rad;
            }
        }
        self.before = Some(at);
        input.forward = 0.0;
        input.right = 0.0;
        input.jump = false;
        input.crouch = false;
        input.sprint = false;
        let Some(step) = (status.scenario_step.0 as usize).checked_sub(1) else {
            return;
        };
        let goal = self.scenario.steps.get(step).map(|step| step.goal);
        let activity = status.activity;
        let there = self.heads_for(step, at).map(|place| towards(at, place));
        let away_m = there.map_or(f64::INFINITY, |(east, north)| east.hypot(north));
        let bearing = there.map_or(self.track_rad, |(east, north)| east.atan2(north));

        // Standing at a counter, and whatever else a script waits for.
        if goal == Some(Goal::Script) && activity == PlayerActivity::OnFoot {
            if self.presses() {
                if status.panel.is_empty() {
                    input.use_presses += u32::from(!status.prompt.is_empty());
                } else {
                    input.choice = 1;
                    input.choice_presses += 1;
                }
            }
            return;
        }
        if matches!(goal, Some(Goal::Wait(_))) {
            return;
        }
        if activity.airborne() {
            self.fly(status, away_m, bearing, input);
            return;
        }
        if activity == PlayerActivity::Helicopter {
            self.fly_helicopter(status, step, at, facing_rad, input);
            return;
        }
        self.goes_down = false;
        let in_vehicle = activity.in_vehicle();
        if goal == Some(Goal::Exit) && in_vehicle {
            input.jump = true;
            input.use_presses += u32::from(speed < STANDS_BELOW_M_S && self.presses());
            return;
        }
        // Whoever comes up to a car from its end stands farther from its middle, and would push
        // it along.
        let is_by_it = goal == Some(Goal::Enter) && !in_vehicle && away_m < 3.5;
        self.by_it_s = if is_by_it { self.by_it_s + dt } else { 0.0 };
        let gives_up = self.by_it_s > BY_IT_FOR_S && status.prompt.contains(" drive");
        let is_at_its_end = is_by_it && (self.stuck_s > 0.3 || gives_up);
        let is_there = away_m < 2.0 || is_at_its_end;
        if goal == Some(Goal::Enter) && !in_vehicle && is_there && self.presses() {
            input.use_presses += 1;
        }
        let mut blocked = false;
        if in_vehicle {
            // The places of a drive are on the middle of the road, where others come the
            // other way.
            let rounds = self.round_someone_s > 0.0;
            self.round_someone_s -= if rounds { dt } else { 0.0 };
            let on_two_wheels = activity == PlayerActivity::Riding;
            let right_m = if rounds && on_two_wheels {
                self.round_right_m
            } else if rounds {
                -ROUND_SOMEONE_M
            } else if activity == PlayerActivity::Driving {
                KEEPS_RIGHT_M
            } else {
                0.0
            };
            let bearing = self
                .along_the_line(step, at, (speed, right_m))
                .unwrap_or(bearing);
            self.drive(speed, away_m, bearing, self.corner_after(step, at), input);
            // Hold back behind whoever is on the road ahead.
            blocked = speed.abs() < STUCK_BELOW_M_S;
            let following = FOLLOWS_AT_M + speed * FOLLOWS_AT_S;
            // Going round somebody it comes nearer to them.
            let (from_m, half_m) = if rounds {
                (BRAKES_FOR_PEOPLE_AT_M * 0.5, PERSON_HALF_M * 0.8)
            } else {
                (BRAKES_FOR_PEOPLE_AT_M, PERSON_HALF_M)
            };
            let giving_way = from_m + speed * BRAKES_FOR_PEOPLE_AT_S;
            let someone = self.sees_ahead(at, people, (giving_way, half_m));
            if someone && on_two_wheels && !rounds {
                // There is room beside them on a path, so nobody waits behind them.
                self.behind_someone_s = 2.0 * BEHIND_SOMEONE_FOR_S;
                // On the left, unless others are there and none on the right.
                let is_free = |right_m| {
                    !self.sees_beside(at, people, (LOOKS_ROUND_M, PERSON_HALF_M), right_m)
                };
                let on_right = !is_free(-ROUND_ON_TWO_WHEELS_M) && is_free(ROUND_ON_TWO_WHEELS_M);
                self.round_right_m = if on_right {
                    ROUND_ON_TWO_WHEELS_M
                } else {
                    -ROUND_ON_TWO_WHEELS_M
                };
            } else if someone && speed < BEHIND_SOMEONE_M_S && activity == PlayerActivity::Driving {
                self.behind_someone_s += dt;
            } else if speed > BEHIND_SOMEONE_M_S {
                self.behind_someone_s = 0.0;
            }
            if self.behind_someone_s > BEHIND_SOMEONE_FOR_S {
                (self.behind_someone_s, self.round_someone_s) = (0.0, ROUND_SOMEONE_FOR_S);
            }
            if rounds && speed > ROUND_SOMEONE_M_S {
                input.forward = 0.0;
            }
            if someone || self.sees_ahead(at, traffic, (following, LANE_HALF_M)) {
                input.forward = if speed > STUCK_BELOW_M_S { -1.0 } else { 0.0 };
            }
        } else {
            input.heading_rad = bearing as f32;
            input.sprint = true;
            input.forward = if goal == Some(Goal::Enter) && away_m < 1.0 {
                0.0
            } else {
                1.0
            };
        }

        // Where something is in the way, back off and go round it.
        let held_up = blocked || input.forward > 0.0 && speed < STUCK_BELOW_M_S;
        if held_up && self.another_way_s <= 0.0 {
            self.stuck_s += dt;
        } else {
            self.stuck_s = 0.0;
        }
        if self.stuck_s > STUCK_FOR_S {
            self.stuck_s = 0.0;
            let before = self.stuck_at.filter(|(place, _)| {
                let (east, north) = towards(
                    *place,
                    (at.latitude_rad.to_degrees(), at.longitude_rad.to_degrees()),
                );
                east.hypot(north) < SAME_PLACE_M
            });
            let times = before.map_or(1.0, |(_, times)| (times + 1.0).min(LONGER_AT_MOST));
            self.stuck_at = Some((at, times));
            self.another_way_s = ANOTHER_WAY_FOR_S * times;
            self.side = -self.side;
        }
        if self.another_way_s > 0.0 {
            self.another_way_s -= dt;
            input.right = self.side;
            if in_vehicle {
                input.forward = -1.0;
                input.jump = false;
            } else {
                input.jump = self.frames.is_multiple_of(20);
            }
        }
    }

    /// True when one of `others` is in the way: nearer ahead than so many
    /// metres, and no farther to either side than so many.
    fn sees_ahead(&self, at: Geodetic, others: &[Geodetic], reach: (f64, f64)) -> bool {
        self.sees_beside(at, others, reach, 0.0)
    }

    /// The same so many metres to the right of straight ahead.
    fn sees_beside(
        &self,
        at: Geodetic,
        others: &[Geodetic],
        (within_m, half_m): (f64, f64),
        right_m: f64,
    ) -> bool {
        let (sin, cos) = self.track_rad.sin_cos();
        others.iter().any(|car| {
            let (east, north) = towards(
                at,
                (
                    car.latitude_rad.to_degrees(),
                    car.longitude_rad.to_degrees(),
                ),
            );
            let ahead = east * sin + north * cos;
            let aside = east * cos - north * sin;
            // Nearer than a car's length is the car driven.
            (2.0..within_m).contains(&ahead) && (aside - right_m).abs() < half_m
        })
    }

    /// Steers a vehicle by the way it is going, as a driver does by eye, and
    /// slows down for the turn at the end of its line, `corner_rad`.
    fn drive(
        &self,
        speed: f64,
        away_m: f64,
        bearing: f64,
        corner_rad: f64,
        input: &mut PlayerInput,
    ) {
        input.heading_rad = bearing as f32;
        let off = wrapped(bearing - self.track_rad);
        input.right = (off * 1.5).clamp(-1.0, 1.0) as f32;
        let sharp = (corner_rad.abs() / SHARP_RAD).min(1.0);
        let through = DRIVES_AT_MOST_M_S + (CORNERS_AT_M_S - DRIVES_AT_MOST_M_S) * sharp;
        let corner = (through * through + 2.0 * SLOWS_BY_M_S2 * away_m).sqrt();
        let turning = if off.abs() > 0.5 {
            CORNERS_AT_M_S
        } else {
            DRIVES_AT_MOST_M_S
        };
        let wanted = corner.min(turning);
        input.forward = if speed < wanted {
            1.0
        } else if speed > wanted * 1.25 {
            -1.0
        } else {
            0.0
        };
    }

    /// Flies a helicopter up over the roofs, to the place of a step and, when
    /// the step is to get out, down onto the last place before it and out.
    fn fly_helicopter(
        &mut self,
        status: &PlayerStatus,
        step: usize,
        at: Geodetic,
        facing_rad: f64,
        input: &mut PlayerInput,
    ) {
        let steps = &self.scenario.steps;
        let lands = steps.get(step).map(|step| step.goal) == Some(Goal::Exit);
        let place = if lands {
            steps
                .iter()
                .take(step)
                .rev()
                .find_map(|step| match step.goal {
                    Goal::Reach {
                        latitude_deg,
                        longitude_deg,
                        ..
                    } => Some((latitude_deg, longitude_deg)),
                    _ => None,
                })
        } else {
            self.heads_for(step, at)
        };
        let Some((east, north)) = place.map(|place| towards(at, place)) else {
            return;
        };
        let away_m = east.hypot(north);
        let (speed, above) = (f64::from(status.speed_m_s), f64::from(status.above_m));
        let (within_m, below_m_s) = LANDS_WITHIN;
        self.goes_down = lands && (self.goes_down || away_m < within_m && speed < below_m_s);
        if self.goes_down {
            input.crouch = true;
            let stands = f64::from(status.climb_m_s).abs() < LANDED_BELOW_M_S;
            self.landed_s = if stands {
                self.landed_s + 1.0 / RATE_HZ
            } else {
                0.0
            };
            input.use_presses += u32::from(self.landed_s > LANDED_FOR_S && self.presses());
            return;
        }
        self.landed_s = 0.0;
        let (cruises_m, clear_m) = CRUISES_AT_M;
        input.jump = above < cruises_m;
        if above < clear_m && speed < below_m_s && away_m > within_m {
            return;
        }
        // Near the place it goes ahead or back; from further off it turns
        // there first.
        let off = wrapped(east.atan2(north) - facing_rad);
        let ahead_m = away_m * off.cos();
        let wanted = (2.0 * HOVERS_BY_M_S2 * ahead_m.abs())
            .sqrt()
            .min(ahead_m.abs() * 0.5)
            .min(FLIES_AT_MOST_M_S);
        input.right = if away_m > within_m {
            (off * 1.5).clamp(-1.0, 1.0) as f32
        } else {
            0.0
        };
        let rules = HelicopterRules::realistic();
        let faces = off.abs() < 0.5 || away_m < within_m;
        input.forward = if faces && ahead_m > 0.0 {
            (wanted / rules.cruise_speed_m_s) as f32
        } else if faces || ahead_m < 0.0 && away_m < LOOKS_AHEAD_M {
            -(wanted / rules.back_speed_m_s).min(1.0) as f32
        } else {
            0.0
        };
    }

    /// Glides towards the place while it is far and comes down on it under
    /// the parachute.
    fn fly(&self, status: &PlayerStatus, away_m: f64, bearing: f64, input: &mut PlayerInput) {
        let above = f64::from(status.above_m);
        input.heading_rad = bearing as f32;
        let off = wrapped(bearing - self.track_rad);
        input.right = match status.activity {
            // The suit banks for as long as it is steered, so it is steered
            // by how fast it already turns.
            PlayerActivity::Wingsuit => {
                let wanted = (off * 0.3).clamp(-TURNS_AT_MOST_RAD_S, TURNS_AT_MOST_RAD_S);
                ((wanted - self.turning_rad_s) * 3.0).clamp(-1.0, 1.0) as f32
            }
            PlayerActivity::Parachute => off.clamp(-1.0, 1.0) as f32,
            _ => 0.0,
        };
        if status.activity == PlayerActivity::Wingsuit
            && off.abs() < DIVES_WITHIN_RAD
            && above - OPENS_AT_M > away_m * DIVES_ABOVE
        {
            input.forward = 1.0;
        }
        let open_now = match status.activity {
            // The first press opens the wingsuit.
            PlayerActivity::Freefall => true,
            PlayerActivity::Wingsuit => above < OPENS_AT_M || away_m < OPENS_WITHIN_M,
            _ => false,
        };
        input.gear_presses += u32::from(open_now && self.presses());
    }
}

/// Has the automatic player attempt the scenario of `config` on a set of
/// server adapters, for at most `most_s` seconds of play. The session is
/// recorded when the configuration says so, and what was recorded is
/// returned with how it went.
pub fn attempt_scenario(
    server_ports: ServerPorts,
    mut config: PlayConfig,
    most_s: f64,
) -> Result<(Attempt, Option<crate::play::Recording>), String> {
    if config.scenario.steps.is_empty() {
        return Err("the scenario has no steps to attempt".to_owned());
    }
    config.lockstep = true;
    let mut pilot = Autopilot::new(config.scenario.clone(), config.heading_rad);
    let mut simulation = Simulation::single_player(server_ports, ClientPorts::null(), RATE_HZ);
    let shared = Arc::new(Mutex::new(Shared::default()));
    simulation
        .server_mut()
        .ok_or("no server half")?
        .add_module(Box::new(PlayServer::new(config)));
    simulation
        .client_mut()
        .ok_or("no client half")?
        .add_module(Box::new(Scripted(shared.clone())));

    let mut seen = Attempt {
        steps: Vec::new(),
        finished: None,
        seconds: None,
        failures: Vec::new(),
        last_seen: (0.0, 0.0, PlayerActivity::Waiting),
    };
    let mut waited = 0;
    let mut played = 0_u32;
    let mut step = 1;
    while f64::from(played) < most_s * RATE_HZ {
        simulation.advance(1.0 / RATE_HZ);
        let mut shared = lock(&shared);
        let (Some(status), Some(at)) = (shared.status.clone(), shared.followed) else {
            waited += 1;
            if f64::from(waited) > ARRIVES_WITHIN_S * RATE_HZ {
                return Err("the world never arrived".to_owned());
            }
            continue;
        };
        if status.activity == PlayerActivity::Waiting {
            waited += 1;
            if f64::from(waited) > ARRIVES_WITHIN_S * RATE_HZ {
                return Err("the ground at the start never arrived".to_owned());
            }
            continue;
        }
        played += 1;
        seen.last_seen = (
            at.latitude_rad.to_degrees(),
            at.longitude_rad.to_degrees(),
            status.activity,
        );
        let now = u32::from(status.scenario_step.0);
        let time = f64::from(played) / RATE_HZ;
        if now == 0 || now > step {
            let last = if now == 0 {
                pilot.scenario.steps.len()
            } else {
                now as usize - 1
            };
            for done in step as usize - 1..last {
                let text = pilot.scenario.steps.get(done).map(|step| step.text.clone());
                seen.steps.push((time, text.unwrap_or_default()));
            }
            step = now;
        } else if now < step {
            seen.failures.push(status.scenario_text.clone());
            seen.steps.clear();
            step = now;
        }
        if now == 0 {
            seen.finished = Some(status.scenario_text.clone());
            seen.seconds = seen.steps.first().map(|(first, _)| time - first);
            break;
        }
        let traffic = std::mem::take(&mut shared.traffic);
        let people = std::mem::take(&mut shared.people);
        let facing_rad = shared.facing_rad;
        pilot.decide(
            &status,
            (at, facing_rad),
            (&traffic, &people),
            &mut shared.input,
        );
    }
    let recording = simulation
        .server()
        .and_then(|server| server.world().resource::<crate::play::Recording>())
        .cloned();
    Ok((seen, recording))
}

#[cfg(test)]
mod tests {
    use super::super::Coast;
    use super::*;
    use ow_null::NullPhysics;

    /// Attempts a scenario on the made-up coast, with `{A}`, `{B}` and so
    /// on in it standing for places.
    fn attempted(text: &str, places: &[(f64, f64)]) -> Attempt {
        let coast = Coast::new().unwrap();
        let mut text = text.to_owned();
        for (name, (east_m, north_m)) in ('A'..).zip(places) {
            let at = coast.place(*east_m, *north_m);
            let degrees = format!(
                "{} {}",
                at.latitude_rad.to_degrees(),
                at.longitude_rad.to_degrees()
            );
            text = text.replace(&format!("{{{name}}}"), &degrees);
        }
        let mut ports = ServerPorts::null();
        ports.physics = Box::new(NullPhysics::new());
        ports.geodata = Box::new(coast.geodata());
        let mut config = PlayConfig::free_play(coast.start, 0.0);
        config.scenario = Scenario::parse(&text).unwrap();
        config.record = true;
        let (seen, recording) = attempt_scenario(ports, config, 120.0).unwrap();
        assert!(recording.is_some());
        seen
    }

    #[test]
    fn it_runs_rides_and_gets_off_to_finish() {
        let seen = attempted(
            "scenario dash\ntitle Dash\nlimit 60\nmedal gold 50\nplace bicycle {A} 0\n\
             step reach {A} 3 | Go to the start.\nstep enter | Get on.\n\
             step reach {B} 5 | Ride north.\nstep exit | Get off.\n\
             step reach {C} 3 | Run to the finish.\n",
            &[(14.0, -8.0), (14.0, 60.0), (30.0, 65.0)],
        );
        assert_eq!(seen.steps.len(), 5, "{seen:?}");
        assert!(seen.failures.is_empty(), "{seen:?}");
        assert!(seen.finished.unwrap().starts_with("Gold!"));
        assert!(seen.seconds.unwrap() > 8.0);
    }

    #[test]
    fn it_flies_a_helicopter_and_sets_it_down_on_its_place() {
        let seen = attempted(
            "scenario hop\ntitle Hop\nlimit 110\nmedal gold 100\nplace helicopter {A} 0\n\
             step reach {A} 4 | Go to the helicopter.\nstep enter | Get in.\n\
             step reach {B} 5 | Fly there.\nstep exit | Land and get out.\n\
             step stand {B} 6 | Stand there.\n",
            &[(14.0, -8.0), (60.0, 300.0)],
        );
        assert_eq!(seen.steps.len(), 5, "{seen:?}");
        assert!(seen.failures.is_empty(), "{seen:?}");
    }

    #[test]
    fn a_scenario_from_the_sky_begins_again_in_the_sky() {
        // Time runs out while the player still falls, again and again.
        let text = "scenario drop\ntitle Drop\nlimit 6\nstep reach {A} 900 | Jump.\n\
                    step reach {B} 3 | Land.\n";
        let coast = Coast::new().unwrap();
        let degrees = |at: Geodetic| {
            format!(
                "{} {}",
                at.latitude_rad.to_degrees(),
                at.longitude_rad.to_degrees()
            )
        };
        let text = text
            .replace("{A}", &degrees(coast.start))
            .replace("{B}", &degrees(coast.place(0.0, 150.0)));
        let mut ports = ServerPorts::null();
        ports.physics = Box::new(NullPhysics::new());
        ports.geodata = Box::new(coast.geodata());
        let mut config = PlayConfig::free_play(coast.start, 0.0);
        config.scenario = Scenario::parse(&text).unwrap();
        config.aloft_m = Some(400.0);
        config.record = true;
        let (seen, recording) = attempt_scenario(ports, config, 20.0).unwrap();
        assert!(seen.last_seen.2.airborne(), "{seen:?}");
        // The next attempt begins at the same height as the first.
        let recording = recording.unwrap();
        let highest = recording
            .marks
            .iter()
            .filter(|mark| mark.tick > 8 * 60)
            .filter_map(|mark| mark.players.first())
            .map(|player| player.place.height_m)
            .fold(0.0, f64::max);
        assert!(highest > 395.0, "{highest}");
    }

    #[test]
    fn it_says_when_a_scenario_cannot_be_finished_in_time() {
        let seen = attempted(
            "scenario far\ntitle Far\nlimit 5\nstep reach {A} 3 | Go to the start.\n\
             step reach {B} 3 | Run.\n",
            &[(0.0, 6.0), (0.0, 90.0)],
        );
        assert!(
            seen.finished.is_none() && seen.failures.len() >= 2,
            "{seen:?}"
        );
        assert!(seen.failures[0].starts_with("Out of time."));
    }
}
