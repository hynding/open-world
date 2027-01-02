//! An automatic player that goes through a mission to one of its endings.
//!
//! It proves that a mission written for a real place can be finished there in
//! every way it says it can. It knows the shortest way through the mission to
//! the ending it is asked for, and does what each step on that way takes: it
//! goes up to people and gives the answer that leads on, picks things up,
//! keeps near whoever it follows, takes people along, and leaves or harms
//! somebody where that is the way. How it gets about is what the automatic
//! player of [`super::attempt_scenario`] does.

use super::attempt::{ARRIVES_WITHIN_S, Autopilot, towards};
use super::{RATE_HZ, Scripted, Shared, lock};
use crate::earth::flat_distance_m;
use crate::play::{
    AskStreets, MissionState, MissionWatch, PlayConfig, PlayServer, Recording, Streets,
};
use crate::{ClientPorts, ServerPorts, Simulation};
use ow_entity::World;
use ow_geo::Geodetic;
use ow_math::wrap_angle;
use ow_props::Prop;
use ow_scenario::{Goal, Leaves, Scenario, Step, Subject, Way};
use ow_session::{PlayerActivity, PlayerInput, PlayerStatus};
use std::sync::{Arc, Mutex};

/// How near somebody it talks to it goes, in metres.
const TALKS_AT_M: f64 = 1.6;
/// How near somebody it is to get out of what it drives to go up to them, in
/// metres.
const GETS_OUT_WITHIN_M: f64 = 14.0;
/// How far behind somebody it goes whom it is only to keep in sight, in
/// metres.
const TAILS_AT_M: f64 = 28.0;
/// How far behind somebody it goes who must not see it, in metres, and how near it goes to
/// somebody to be seen.
const UNSEEN_AT_M: f64 = 50.0;
const SEEN_AT_M: f64 = 3.0;
/// How far from something it takes a picture, in sizes of it; each time it has stood there so
/// many frames in vain it goes nearer by this share.
const PICTURE_SIZES: f64 = 10.0;
const NEARER: f64 = 0.6;
const NEARER_FRAMES: u32 = 150;
/// How high its eyes are, in metres, and how much of the height its phone shows at the most, in
/// radians: it draws what is small nearer.
const EYES_M: f64 = 1.6;
const LENS_RAD: f64 = 0.96;
/// How much it shows at the least, in radians, and how many times as high as what it is of a
/// picture is.
const LENS_LEAST_RAD: f64 = 0.25;
const LENS_SIZES: f64 = 5.0;
/// How near the middle of a junction it stands to direct the traffic, in metres, and how long
/// it lets one street go, in frames.
const DIRECTS_AT_M: f64 = 0.6;
const DIRECTS_FRAMES: u32 = 900;
/// The compass direction it looks first, in radians: neither along most streets nor halfway
/// between two.
const DIRECTS_FROM_RAD: f64 = 0.4;
/// The line of the phone by which it goes over to the other team.
const OTHER_TEAM: &str = "Go over to the other team";
/// How near somebody it is to harm them, in metres.
const PUSHES_AT_M: f64 = 1.0;
/// How near what it guards somebody has to come for it to go at them, in metres.
const GUARDS_WITHIN_M: f64 = 12.0;
/// How far behind somebody may fall whom it brings along before it goes back for them, in metres.
const WAITS_AT_M: f64 = 10.0;
/// How far off the place is that it heads for to leave somebody behind, in
/// metres.
const AWAY_M: f64 = 600.0;
/// How long it stays by a talk before it chooses, in frames.
const LISTENS_FRAMES: u32 = 20;
/// How long it goes on after the ending, in seconds, for what was told to be
/// seen.
const AFTER_S: f64 = 1.0;
/// By how much it has to come nearer than ever to go straight on, in metres, and after how long
/// without that it goes round what is in its way, in seconds.
const NEARER_BY_M: f64 = 2.0;
const HELD_UP_FOR_S: f64 = 12.0;
/// How long it goes round on one side before it tries the other, in seconds.
const ROUNDS_FOR_S: f64 = 75.0;
/// Slower than this something stops it, in metres per second. How fast it then turns off from
/// that, and back to where it goes, in radians per second.
const STOPPED_BELOW_M_S: f64 = 1.5;
const TURNS_OFF_RAD_S: f64 = 2.5;
const TURNS_BACK_RAD_S: f64 = 0.8;
/// Over how long it judges how fast it gets on, in seconds. It goes by the places it was at: who
/// runs in the corner of a doorway has a speed and stays where they are.
const GETS_ON_OVER_S: f64 = 0.25;

/// From how far away it drives along the streets and not straight to a place, in metres.
const BY_STREET_FROM_M: f64 = 150.0;
/// How near a corner it has passed it, in metres, and how far beside one that it cut.
const CORNER_WITHIN_M: f64 = 7.0;
const CUTS_WITHIN_M: f64 = 20.0;
/// Corners nearer to one another than this are one, in metres.
const CORNERS_APART_M: f64 = 9.0;
/// After how long without a way it asks for one again, in frames.
const ASKS_AGAIN_FRAMES: u32 = 120;

/// How an attempt at an ending of a mission went.
#[derive(Debug, Clone, PartialEq)]
pub struct MissionAttempt {
    /// When each step was come to, and each thing of several to be done side
    /// by side, in seconds since the player stood in the world, with its text.
    pub steps: Vec<(f64, String)>,
    /// The ending that was come to, by its word, and when; `None` when the
    /// time ran out.
    pub ended: Option<(f64, String)>,
    /// What the player was told each time it went wrong.
    pub failures: Vec<String>,
    /// Where the player was last: latitude and longitude in degrees and what
    /// they were doing.
    pub last_seen: (f64, f64, PlayerActivity),
    /// What the player could do there, as the screen said last.
    pub last_prompt: String,
}

/// The way round something large that stands between the automatic player and where it goes, such
/// as a house and its fences: along it, with it always on the same side.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
struct WayRound {
    /// The goal it is on its way to.
    to: Option<Goal>,
    /// The nearest it came to that, in metres, and how long ago, in seconds.
    nearest_m: f64,
    since_s: f64,
    /// How far from straight on it goes, in radians: to the right above 0. 0 while it goes
    /// straight.
    aside_rad: f64,
    /// How long it has gone round on this side, in seconds.
    rounds_s: f64,
    /// Whether it goes round on the left.
    on_left: bool,
}

impl WayRound {
    /// How far from straight on to go for a goal that is so far off, for somebody on foot at a
    /// speed in metres per second, in radians; `None` to go as usual.
    fn aside(&mut self, goal: Goal, away_m: f64, speed_m_s: f64, dt: f64) -> Option<f64> {
        if self.to != Some(goal) || away_m < self.nearest_m - NEARER_BY_M {
            *self = Self {
                to: Some(goal),
                nearest_m: away_m,
                on_left: self.on_left,
                ..Self::default()
            };
            return None;
        }
        self.since_s += dt;
        if self.since_s < HELD_UP_FOR_S {
            return None;
        }
        self.rounds_s += dt;
        if self.rounds_s > ROUNDS_FOR_S {
            (self.rounds_s, self.aside_rad) = (0.0, 0.0);
            self.on_left = !self.on_left;
        }
        // It turns off from what stops it, and back to it where it is free.
        let turns = if speed_m_s < STOPPED_BELOW_M_S {
            TURNS_OFF_RAD_S
        } else {
            -TURNS_BACK_RAD_S
        };
        self.aside_rad = (self.aside_rad + turns * dt).clamp(0.0, std::f64::consts::PI);
        Some(if self.on_left {
            -self.aside_rad
        } else {
            self.aside_rad
        })
    }
}

/// A drive along the streets to a place that is not straight ahead.
#[derive(Debug, Clone, PartialEq, Default)]
struct Drive {
    /// Where it leads: latitude and longitude in degrees.
    to: (f64, f64),
    /// Whether the way there is to be asked for, and how long ago it was, in frames.
    asks: bool,
    asked: u32,
    /// The corners that are still ahead, with the last one that was passed before them.
    corners: Vec<Geodetic>,
}

impl Drive {
    /// The corner it comes from, the one it goes to and the one after, or nothing where it is to
    /// go straight on. Asks for the way again now and then, as more of it is known farther on.
    fn steps(&mut self, at: Geodetic, to: (f64, f64)) -> Vec<Step> {
        if self.to != to {
            *self = Self {
                to,
                asks: true,
                ..Self::default()
            };
        }
        self.asked += 1;
        if self.corners.len() < 2 && self.asked.is_multiple_of(ASKS_AGAIN_FRAMES) {
            self.asks = true;
        }
        let away_m = |place: Geodetic| flat_distance_m(at, place);
        while let [last, next, ..] = self.corners.as_slice() {
            let long_m = flat_distance_m(*last, *next);
            let is_there = away_m(*next) < CORNER_WITHIN_M;
            // One that was cut lies behind.
            let is_past = away_m(*last) > long_m && away_m(*next) < CUTS_WITHIN_M;
            if !is_there && !is_past {
                break;
            }
            self.corners.remove(0);
        }
        if self.corners.len() < 2 {
            return Vec::new();
        }
        let corner = |place: &Geodetic| {
            reach(
                (place.latitude_deg(), place.longitude_deg()),
                CORNER_WITHIN_M,
            )
        };
        self.corners.iter().take(3).map(corner).collect()
    }
}

/// The automatic player on its way through a mission.
pub(super) struct MissionPilot {
    mission: Scenario,
    /// Which of those on the mission it is, whoever took it on first.
    who: usize,
    /// The steps it goes through and how it leaves each.
    route: Vec<(usize, Leaves)>,
    /// Where on that way it is.
    at: usize,
    walker: Autopilot,
    round: WayRound,
    /// Where it was in the frame before, and how fast it gets on, in metres per second.
    was_at: Option<Geodetic>,
    gets_on_m_s: f64,
    /// How long the open talk has been listened to, in frames.
    heard: u32,
    /// The way along the streets to where it drives.
    streets: Drive,
    /// How long it has stood at what it is to take a picture of, or in the middle of a
    /// junction, in frames.
    stood: u32,
}

/// A step of nothing but a goal.
fn plain(goal: Goal) -> Step {
    Step::new(String::new(), goal, String::new())
}

fn reach((latitude_deg, longitude_deg): (f64, f64), within_m: f64) -> Step {
    plain(Goal::Reach {
        latitude_deg,
        longitude_deg,
        within_m,
        on_foot: false,
    })
}

impl MissionPilot {
    /// An automatic player who comes to an ending of a mission by this way, and is this one of
    /// those who are on it.
    pub(super) fn new(
        mission: Scenario,
        who: usize,
        route: Vec<(usize, Leaves)>,
        heading_rad: f64,
    ) -> Self {
        Self {
            walker: Autopilot::new(mission.clone(), heading_rad),
            mission,
            who,
            route,
            at: 0,
            round: WayRound::default(),
            was_at: None,
            gets_on_m_s: 0.0,
            heard: 0,
            streets: Drive::default(),
            stood: 0,
        }
    }

    /// Asks a server for the way along the streets if it wants one, and takes in what it is told.
    pub(super) fn looks_at_map(&mut self, at: Geodetic, world: &mut World) {
        if let Some(Streets(line)) = world.remove_resource::<Streets>() {
            let mut corners = vec![at];
            for place in line {
                let last = corners.last().copied().unwrap_or(at);
                if flat_distance_m(last, place) > CORNERS_APART_M {
                    corners.push(place);
                }
            }
            self.streets.corners = corners;
        }
        if std::mem::take(&mut self.streets.asks) {
            let to = Geodetic::from_degrees(self.streets.to.0, self.streets.to.1, 0.0);
            let from = Geodetic::new(at.latitude_rad, at.longitude_rad, 0.0);
            world.insert_resource(AskStreets(from, to));
        }
    }

    /// What it does now: what its way takes, or a task of its own where the step has several.
    fn does(&self, state: &MissionState) -> Option<Goal> {
        let goal = self.goal_at(self.at)?;
        let own = state.tasks.get(self.who).copied().flatten();
        // One directs the traffic. Whoever else came for that would only stand in its way.
        let before = state.tasks.iter().take(self.who);
        let is_taken = before.flatten().any(|other| Some(*other) == own);
        if is_taken && matches!(own, Some(Goal::Direct { .. })) {
            return Some(Goal::Wait(0.0));
        }
        match goal {
            // Points come of what there is to do.
            Goal::Tasks(_) | Goal::Score(_) | Goal::Leads(_) => {
                own.filter(|own| *own != goal).or(Some(Goal::Wait(0.0)))
            }
            _ => Some(goal),
        }
    }

    /// The team it has to be in for its way, if that matters.
    fn side(&self) -> Option<usize> {
        let mut goals = (0..self.route.len()).filter_map(|at| self.goal_at(at));
        goals.find_map(|goal| match goal {
            Goal::Leads(team) => Some(team),
            _ => None,
        })
    }

    /// Goes over to the team it has to be in, by the list on its phone. Returns whether it is
    /// at that.
    fn changes_sides(
        &mut self,
        state: &MissionState,
        status: &PlayerStatus,
        input: &mut PlayerInput,
    ) -> bool {
        let Some(own) = state.sides.get(self.who).filter(|_| state.step.is_some()) else {
            return false;
        };
        if matches!(self.goal_at(self.at), Some(Goal::Talk(_))) {
            return false;
        }
        let is_phone = |words: &str| status.panel.iter().position(|line| line.contains(words));
        let other = is_phone(OTHER_TEAM);
        let is_there = self.side().is_none_or(|side| side == *own);
        if is_there && other.is_none() {
            return false;
        }
        (input.forward, input.right) = (0.0, 0.0);
        self.heard += 1;
        if !self.heard.is_multiple_of(LISTENS_FRAMES) {
            return true;
        }
        if status.panel.is_empty() {
            input.phone_presses += 1;
            return true;
        }
        let line = if is_there {
            None
        } else {
            other.or(is_phone("Jobs"))
        };
        let number = line.and_then(|line| status.panel.get(line)?.chars().next()?.to_digit(10));
        input.choice = number.unwrap_or(0) as u8;
        input.choice_presses += 1;
        true
    }

    /// What it does to leave a step by its way.
    fn goal_at(&self, at: usize) -> Option<Goal> {
        let (step, leaves) = *self.route.get(at)?;
        let step = self.mission.steps.get(step)?;
        match leaves {
            Leaves::Done | Leaves::Answer(_) => Some(step.goal),
            Leaves::Way(way) => step.ways.get(way).map(|way| way.goal),
            Leaves::When(when) => self.mission.plot.whens.get(when).map(|when| when.goal),
        }
    }

    /// Whether its way goes on once it has answered its phone.
    fn awaits_call(&self) -> bool {
        let Some((step, Leaves::Answer(_))) = self.route.get(self.at) else {
            return false;
        };
        let talk = self.mission.steps.get(*step).map(|step| &step.talk);
        talk.and_then(Option::as_ref).is_some_and(|it| it.by_phone)
    }

    /// Finds where on its way it is. A step it went back to is behind it.
    fn follow(&mut self, step: usize) {
        let is_it = |at: usize| self.route.get(at).is_some_and(|(it, _)| *it == step);
        if is_it(self.at) {
            return;
        }
        let ahead = (self.at + 1..self.route.len()).find(|at| is_it(*at));
        let behind = (0..self.at).rev().find(|at| is_it(*at));
        if let Some(at) = ahead.or(behind) {
            self.at = at;
            self.heard = 0;
        }
    }

    /// The place of what comes after a step on its way, to take the turn there
    /// for what it is.
    fn place_after(&self, at: usize) -> Option<Step> {
        match self.goal_at(at + 1)? {
            goal @ Goal::Reach { .. } => Some(plain(goal)),
            _ => None,
        }
    }

    /// Sets the controls for the next frame.
    pub(super) fn decide(
        &mut self,
        state: &MissionState,
        status: &PlayerStatus,
        (at, facing_rad): (Geodetic, f64),
        others: (&[Geodetic], &[Geodetic]),
        input: &mut PlayerInput,
    ) {
        let went_m = self.was_at.replace(at).map_or(0.0, |was| {
            let (east, north) = towards(was, (at.latitude_deg(), at.longitude_deg()));
            east.hypot(north)
        });
        let share = 1.0 / RATE_HZ / GETS_ON_OVER_S;
        self.gets_on_m_s += (went_m * RATE_HZ - self.gets_on_m_s) * share;
        if let Some(step) = state.step {
            self.follow(step);
        }
        if self.changes_sides(state, status, input) {
            return;
        }
        let Some(goal) = self.does(state) else {
            return;
        };
        let name = |member: usize| {
            self.mission
                .plot
                .cast
                .get(member)
                .map(|it| it.name.as_str())
        };
        if !status.panel.is_empty() {
            (input.forward, input.right) = (0.0, 0.0);
            self.heard += 1;
            // Whoever else stopped the player is walked away from.
            let speaks = status.panel.first().map(String::as_str);
            if !matches!(goal, Goal::Talk(member) if name(member) == speaks) {
                if self.heard.is_multiple_of(LISTENS_FRAMES) {
                    input.choice = 0;
                    input.choice_presses += 1;
                }
                return;
            }
            let answer = match self.route.get(self.at) {
                Some((_, Leaves::Answer(answer))) => *answer,
                _ => return,
            };
            let line = state.answers.iter().position(|open| *open == answer);
            if let Some(line) = line.filter(|_| self.heard.is_multiple_of(LISTENS_FRAMES)) {
                input.choice = line as u8 + 1;
                input.choice_presses += 1;
            }
            return;
        }
        self.heard = 0;
        if self.awaits_call() {
            // Whoever rings is nowhere to go to.
            (input.forward, input.right) = (0.0, 0.0);
            let is_first = self.stood.is_multiple_of(LISTENS_FRAMES);
            self.stood = if state.rings { self.stood + 1 } else { 1 };
            input.phone_presses += u32::from(state.rings && is_first);
            return;
        }
        let place = |member: usize| {
            let place = state.cast.get(member).copied().flatten();
            let home = self.mission.plot.cast.get(member);
            place
                .map(|at| (at.latitude_deg(), at.longitude_deg()))
                .or_else(|| home.map(|it| (it.latitude_deg, it.longitude_deg)))
                .unwrap_or_default()
        };
        let away_m = |to: (f64, f64)| {
            let (east, north) = towards(at, to);
            east.hypot(north)
        };
        let in_vehicle = status.activity.in_vehicle();
        // Where to go for it, how near, and whether it is to be done there.
        let mut presses_use = false;
        let mut pushes = false;
        let mut looks: Option<(f64, f64)> = None;
        let mut lens_rad = LENS_RAD;
        let mut mends = false;
        let object = |object: usize| {
            let it = self.mission.plot.objects.get(object);
            let size = it
                .and_then(|it| Prop::from_word(&it.model))
                .map(Prop::size_m);
            let size = size.map_or((1.0, 1.0), |size| {
                let round_m = f64::from(size.x.max(size.z));
                (round_m, f64::from(size.y))
            });
            let at = it.map(|it| (it.latitude_deg, it.longitude_deg));
            (at.unwrap_or_default(), size)
        };
        // Those who are after something, the nearest first. It does not run after those who
        // are still far from what it guards.
        let guards = match goal {
            Goal::Defend { object: it, .. } => object(it).0,
            _ => (0.0, 0.0),
        };
        let guards = Geodetic::from_degrees(guards.0, guards.1, 0.0);
        let raider = (0..state.raids.len())
            .filter(|member| state.raids.get(*member) == Some(&true))
            .map(place)
            .filter(|raider| {
                let (east, north) = towards(guards, *raider);
                east.hypot(north) < GUARDS_WITHIN_M
            })
            .min_by(|one, other| away_m(*one).total_cmp(&away_m(*other)));
        let mut steps = match goal {
            Goal::Talk(member) => {
                let to = place(member);
                if in_vehicle && away_m(to) < GETS_OUT_WITHIN_M {
                    vec![plain(Goal::Exit)]
                } else {
                    let words = status.prompt.strip_prefix("Press E to talk to ");
                    presses_use = words.is_some() && words == name(member);
                    vec![reach(to, TALKS_AT_M)]
                }
            }
            Goal::Take(thing) => {
                presses_use = status.prompt.starts_with("Press E to pick up");
                let thing = self.mission.plot.things.get(thing);
                let to = thing.map(|it| (it.latitude_deg, it.longitude_deg));
                vec![reach(to.unwrap_or_default(), 1.0)]
            }
            Goal::Arrive {
                member,
                latitude_deg,
                longitude_deg,
                within_m,
            } => {
                if state.along.get(member) == Some(&true) {
                    vec![reach((latitude_deg, longitude_deg), within_m * 0.5)]
                } else {
                    let unseen = (self.route.get(self.at))
                        .and_then(|(step, _)| self.mission.steps.get(*step))
                        .is_some_and(|step| {
                            let seen = |way: &Way| matches!(way.goal, Goal::Seen { .. });
                            step.ways.iter().any(seen)
                        });
                    let behind_m = if unseen { UNSEEN_AT_M } else { TAILS_AT_M };
                    vec![reach(place(member), behind_m)]
                }
            }
            Goal::Escort {
                member,
                latitude_deg,
                longitude_deg,
                within_m,
            } => {
                let whom = place(member);
                let whom_at = Geodetic::from_degrees(whom.0, whom.1, 0.0);
                let after = (0..state.menaces.len())
                    .filter(|other| state.menaces.get(*other) == Some(&Some(member)))
                    .map(place)
                    .filter(|other| {
                        let (east, north) = towards(whom_at, *other);
                        east.hypot(north) < GUARDS_WITHIN_M
                    })
                    .min_by(|one, other| away_m(*one).total_cmp(&away_m(*other)));
                match after.filter(|_| !in_vehicle) {
                    Some(after) => {
                        pushes = away_m(after) < PUSHES_AT_M;
                        vec![reach(after, PUSHES_AT_M * 0.8)]
                    }
                    // Somebody who goes along is waited for, and whoever goes by themselves is
                    // kept near.
                    None if state.along.get(member) != Some(&true) || away_m(whom) > WAITS_AT_M => {
                        vec![reach(whom, WAITS_AT_M * 0.4)]
                    }
                    None => vec![reach((latitude_deg, longitude_deg), within_m * 0.5)],
                }
            }
            // It is lost by those who are after them.
            Goal::Disheartened(_) => vec![plain(Goal::Wait(0.0))],
            Goal::Near {
                member, within_m, ..
            } => vec![reach(place(member), within_m * 0.5)],
            Goal::Far { member, .. } => {
                let (east, north) = towards(at, place(member));
                let far_m = east.hypot(north).max(1.0);
                let frame = ow_geo::LocalFrame::at(at);
                let to = ow_math::DVec3::new(-east / far_m * AWAY_M, 0.0, north / far_m * AWAY_M);
                let to = Geodetic::from_ecef(frame.to_world(to));
                vec![reach((to.latitude_deg(), to.longitude_deg()), 1.0)]
            }
            Goal::Harm(member) => {
                pushes = away_m(place(member)) < PUSHES_AT_M;
                vec![reach(place(member), PUSHES_AT_M * 0.8)]
            }
            Goal::Seen { member, .. } => vec![reach(place(member), SEEN_AT_M)],
            Goal::Photo(subject) => {
                let (to, size_m, up_m) = match subject {
                    Subject::Member(member) => (place(member), 1.7, 1.0),
                    Subject::Sight(sight) => {
                        let sight = self.mission.plot.sights.get(sight);
                        sight.map_or(((0.0, 0.0), 1.0, 1.0), |it| {
                            ((it.latitude_deg, it.longitude_deg), it.size_m, it.up_m)
                        })
                    }
                    Subject::Object(it) => {
                        let (at, (wide_m, high_m)) = object(it);
                        (at, wide_m.max(high_m), high_m * 0.5)
                    }
                };
                // Where something is in the way, it goes nearer.
                let nearer = NEARER.powi((self.stood / NEARER_FRAMES) as i32);
                let within_m = (size_m * PICTURE_SIZES + 4.0) * nearer + size_m * 0.5;
                let (east, north) = towards(at, to);
                let far_m = east.hypot(north);
                if far_m <= within_m + 1.0 {
                    looks = Some((east.atan2(north), (up_m - EYES_M).atan2(far_m.max(0.5))));
                    lens_rad =
                        (LENS_SIZES * size_m / far_m.max(0.5)).clamp(LENS_LEAST_RAD, LENS_RAD);
                }
                vec![reach(to, within_m)]
            }
            Goal::Repair(it) => {
                mends = status.prompt.starts_with("Press E to mend");
                let (at, (round_m, _)) = object(it);
                vec![reach(at, round_m * 0.5 + 1.0)]
            }
            Goal::Defend { object: it, .. } => match raider {
                Some(raider) => {
                    pushes = away_m(raider) < PUSHES_AT_M;
                    vec![reach(raider, PUSHES_AT_M * 0.8)]
                }
                None => {
                    let (at, (round_m, _)) = object(it);
                    vec![reach(at, round_m * 0.5 + 2.5)]
                }
            },
            Goal::Ruined(_) => vec![plain(Goal::Wait(0.0))],
            Goal::Direct {
                latitude_deg,
                longitude_deg,
                ..
            } => {
                // It lets one street go, and then the other.
                let turns = self.stood / DIRECTS_FRAMES % 2;
                if away_m((latitude_deg, longitude_deg)) <= DIRECTS_AT_M {
                    let turned_rad = f64::from(turns) * std::f64::consts::FRAC_PI_2;
                    looks = Some((DIRECTS_FROM_RAD + turned_rad, 0.0));
                }
                vec![reach((latitude_deg, longitude_deg), DIRECTS_AT_M)]
            }
            other => vec![plain(other)],
        };
        let is_photo = matches!(goal, Goal::Photo(_));
        let is_place = matches!(
            goal,
            Goal::Reach { .. } | Goal::Enter | Goal::Exit | Goal::Wait(_)
        );
        let stands = !is_place
            && steps.first().is_some_and(|step| match step.goal {
                Goal::Reach {
                    latitude_deg,
                    longitude_deg,
                    within_m,
                    ..
                } => !in_vehicle && away_m((latitude_deg, longitude_deg)) <= within_m,
                _ => false,
            });
        // The place before, to keep to the line from there or to come down on, and the next.
        let before = self
            .at
            .checked_sub(1)
            .and_then(|before| self.goal_at(before))
            .filter(|_| self.goal_at(self.at) == Some(goal));
        let mut number = 1;
        if let (Goal::Reach { .. } | Goal::Exit, Some(before @ Goal::Reach { .. })) = (goal, before)
        {
            steps.insert(0, plain(before));
            number = 2;
        }
        // To a place far off it drives along the streets, unless the mission says which way.
        let far = steps.first().and_then(|step| match step.goal {
            Goal::Reach {
                latitude_deg,
                longitude_deg,
                ..
            } => Some((latitude_deg, longitude_deg)),
            _ => None,
        });
        let drives = status.activity == PlayerActivity::Driving && number == 1;
        let is_on_it = |to: (f64, f64)| self.streets.to == to && self.streets.corners.len() > 1;
        let goes = |to: &(f64, f64)| away_m(*to) > BY_STREET_FROM_M || is_on_it(*to);
        if let Some(to) = far.filter(|to| drives && goes(to)) {
            let corners = self.streets.steps(at, to);
            if !corners.is_empty() {
                steps = corners;
                number = 2;
            }
        }
        let away = steps.first().and_then(|step| match step.goal {
            Goal::Reach {
                latitude_deg,
                longitude_deg,
                ..
            } => Some(away_m((latitude_deg, longitude_deg))),
            _ => None,
        });
        if steps.len() < 3 {
            steps.extend(self.place_after(self.at));
        }
        self.walker.scenario.steps = steps;
        let mut told = status.clone();
        told.scenario_step = (number, self.walker.scenario.steps.len() as u16);
        self.walker.decide(&told, (at, facing_rad), others, input);
        let walks = !stands && matches!(status.activity, PlayerActivity::OnFoot);
        if let Some(away_m) = away.filter(|_| walks) {
            let aside = (self.round).aside(goal, away_m, self.gets_on_m_s, 1.0 / RATE_HZ);
            if let Some(aside_rad) = aside {
                input.heading_rad = wrap_angle(f64::from(input.heading_rad) + aside_rad) as f32;
                (input.forward, input.right) = (1.0, 0.0);
            }
        }
        if stands {
            (input.forward, input.right, input.jump) = (0.0, 0.0, false);
        }
        let now = self.walker.presses();
        input.use_presses += u32::from((presses_use || mends) && now);
        self.stood = if looks.is_some() { self.stood + 1 } else { 0 };
        if let Some((heading_rad, pitch_rad)) = looks {
            (input.heading_rad, input.pitch_rad) = (heading_rad as f32, pitch_rad as f32);
            if is_photo && now {
                input.lens_rad = lens_rad as f32;
                input.picture_presses += 1;
            }
        }
        input.push_presses += u32::from(pushes && now);
    }
}

/// Has the automatic player go through the mission of `config` to the ending
/// known by a word, on a set of server adapters, for at most `most_s` seconds
/// of play. The session is recorded when the configuration says so, and what
/// was recorded is returned with how it went.
pub fn attempt_mission(
    server_ports: ServerPorts,
    mut config: PlayConfig,
    ending: &str,
    most_s: f64,
) -> Result<(MissionAttempt, Option<Recording>), String> {
    let mission = config.scenario.clone();
    if !mission.is_mission() {
        return Err("the scenario is no mission".to_owned());
    }
    let endings = &mission.plot.endings;
    let number = (endings.iter().position(|it| it.id == ending))
        .ok_or_else(|| format!("the mission has no ending called {ending:?}"))?;
    let route = mission.routes().remove(&number);
    let route = route.ok_or("nothing leads to that ending")?;
    config.lockstep = true;
    // What came before went as this way needs it to have gone.
    let supposed = mission.supposed_on(&route);
    config.scenario.plot.supposing = supposed;
    let mut pilot = MissionPilot::new(mission, 0, route, config.heading_rad);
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
    let mut seen = MissionAttempt {
        steps: Vec::new(),
        ended: None,
        failures: Vec::new(),
        last_seen: (0.0, 0.0, PlayerActivity::Waiting),
        last_prompt: String::new(),
    };
    let (mut waited, mut played) = (0_u32, 0_u32);
    let (mut last_step, mut last_task) = (None, None);
    let mut goes_on_until = most_s;
    while f64::from(played) < goes_on_until * RATE_HZ {
        simulation.advance(1.0 / RATE_HZ);
        let watch = simulation
            .server()
            .and_then(|server| server.world().resource::<MissionWatch>());
        let id = &pilot.mission.id;
        let state = watch.and_then(|watch| watch.missions.iter().find(|it| it.id == *id));
        let state = state.cloned().unwrap_or_default();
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
        let time_s = f64::from(played) / RATE_HZ;
        seen.last_seen = (at.latitude_deg(), at.longitude_deg(), status.activity);
        seen.last_prompt.clone_from(&status.prompt);
        if state.step != last_step
            && let Some(step) = state.step.and_then(|step| pilot.mission.steps.get(step))
        {
            seen.steps.push((time_s, step.text.clone()));
        }
        last_step = state.step.or(last_step);
        let task = state.tasks.first().copied().flatten();
        if task != last_task
            && let Some(step) = state.step.and_then(|step| pilot.mission.steps.get(step))
            && let Some(own) = step.tasks.iter().find(|own| Some(own.goal) == task)
        {
            seen.steps.push((time_s, own.text.clone()));
        }
        last_task = task;
        seen.failures.clone_from(&state.failures);
        if seen.ended.is_some() {
            continue;
        }
        if let Some(ended) = state.ended {
            let ended = pilot.mission.plot.endings.get(ended);
            seen.ended = ended.map(|ended| (time_s, ended.id.clone()));
            (shared.input.forward, shared.input.right) = (0.0, 0.0);
            goes_on_until = time_s + AFTER_S;
            continue;
        }
        let traffic = std::mem::take(&mut shared.traffic);
        let people = std::mem::take(&mut shared.people);
        let facing_rad = shared.facing_rad;
        pilot.decide(
            &state,
            &status,
            (at, facing_rad),
            (&traffic, &people),
            &mut shared.input,
        );
        drop(shared);
        if let Some(server) = simulation.server_mut() {
            pilot.looks_at_map(at, server.world_mut());
        }
    }
    let recording = simulation
        .server()
        .and_then(|server| server.world().resource::<Recording>())
        .cloned();
    Ok((seen, recording))
}

#[cfg(test)]
mod tests {
    use super::super::Coast;
    use super::super::missions::on_the_coast;
    use super::*;
    use ow_null::NullPhysics;

    /// Somebody to follow, somebody to take along, and somebody to leave or
    /// to harm.
    const TAIL: &str = "scenario tail\ntitle Where does he go?\n\
        cast ada {A} 180 | Ada Fennimore\n\
        cast bo {B} 90 | Bo Tranter\n\
        thing note {C} | the note\n\
        step talk ada | Talk to Ada.\n\
        say Where does Bo go every day?\n\
        answer I will find out.\ndo send bo {D}\ndo send bo {E}\n\
        answer Not my business.\nthen leave\n\
        stage tail\nstep arrive bo {E} 5 | See where Bo goes. Stay out of sight.\n\
        way seen near bo 5 2\nway hurt harm bo\nway lost far bo 90\n\
        stage there\nstep take note | He dropped something. Pick it up.\n\
        step talk ada | Go back to Ada.\n\
        say Well?\n\
        answer He feeds the gulls.\nthen told\n\
        answer Ask him yourself.\nneed no asked\ndo mark asked\ndo follow ada\n\
        answer Wait here.\ndo stay ada\nthen away\n\
        step arrive ada {E} 6 | Take Ada to Bo.\nthen met\n\
        stage away\nstep far ada 40 | Go away.\nthen alone\n\
        fail seen | Bo has seen you.\n\
        end lost | Bo is out of sight, and Ada will never know.\n\
        end hurt | Bo knows now that somebody follows him.\n\
        end told | Ada laughs.\nend met | They have a lot to say.\n\
        end alone | You left Ada standing.\n";

    fn attempted(ending: &str) -> MissionAttempt {
        let places = [
            (-8.0, 6.0),
            (-20.0, 30.0),
            (-40.0, 32.0),
            (-30.0, 30.0),
            (-44.0, 30.0),
        ];
        let coast = Coast::new().unwrap();
        let mut ports = ServerPorts::null();
        ports.physics = Box::new(NullPhysics::new());
        ports.geodata = Box::new(coast.geodata());
        let mut config = PlayConfig::free_play(coast.start, 0.0);
        config.scenario = on_the_coast(TAIL, &places).unwrap();
        config.record = true;
        let _ = config.rules.set("law.sought_at", 1_000.0);
        let (seen, recording) = attempt_mission(ports, config, ending, 240.0).unwrap();
        let physics = Box::new(NullPhysics::new());
        let script = Box::new(ow_null::NullScript::new());
        let outcome = super::super::replay::replay(&recording.unwrap(), &coast, physics, script);
        assert!(outcome.unwrap().matched());
        seen
    }

    #[test]
    fn it_comes_to_every_ending() {
        for ending in ["told", "met", "alone", "lost", "hurt"] {
            let seen = attempted(ending);
            let ended = seen.ended.as_ref().map(|(_, ended)| ended.as_str());
            assert_eq!(ended, Some(ending), "{seen:?}");
            assert!(seen.failures.is_empty(), "{ending}: {seen:?}");
        }
    }
}
