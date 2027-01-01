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
use crate::play::{MissionState, MissionWatch, PlayConfig, PlayServer, Recording};
use crate::{ClientPorts, ServerPorts, Simulation};
use ow_geo::Geodetic;
use ow_scenario::{Goal, Leaves, Scenario, Step};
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
/// How near somebody it is to harm them, in metres.
const PUSHES_AT_M: f64 = 1.0;
/// How far off the place is that it heads for to leave somebody behind, in
/// metres.
const AWAY_M: f64 = 600.0;
/// How long it stays by a talk before it chooses, in frames.
const LISTENS_FRAMES: u32 = 20;
/// How long it goes on after the ending, in seconds, for what was told to be
/// seen.
const AFTER_S: f64 = 1.0;

/// How an attempt at an ending of a mission went.
#[derive(Debug, Clone, PartialEq)]
pub struct MissionAttempt {
    /// When each step was come to, in seconds since the player stood in the
    /// world, with its text.
    pub steps: Vec<(f64, String)>,
    /// The ending that was come to, by its word, and when; `None` when the
    /// time ran out.
    pub ended: Option<(f64, String)>,
    /// What the player was told each time it went wrong.
    pub failures: Vec<String>,
    /// Where the player was last: latitude and longitude in degrees and what
    /// they were doing.
    pub last_seen: (f64, f64, PlayerActivity),
}

/// The automatic player on its way through a mission.
struct MissionPilot {
    mission: Scenario,
    /// The steps it goes through and how it leaves each.
    route: Vec<(usize, Leaves)>,
    /// Where on that way it is.
    at: usize,
    walker: Autopilot,
    /// How long the open talk has been listened to, in frames.
    heard: u32,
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
    fn decide(
        &mut self,
        state: &MissionState,
        status: &PlayerStatus,
        (at, facing_rad): (Geodetic, f64),
        others: (&[Geodetic], &[Geodetic]),
        input: &mut PlayerInput,
    ) {
        if let Some(step) = state.step {
            self.follow(step);
        }
        let Some(goal) = self.goal_at(self.at) else {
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
                    vec![reach(place(member), TAILS_AT_M)]
                }
            }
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
            other => vec![plain(other)],
        };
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
        // The place before, to keep to the line from there, and the next.
        let before = self
            .at
            .checked_sub(1)
            .and_then(|before| self.goal_at(before));
        let mut number = 1;
        if let (Goal::Reach { .. }, Some(before @ Goal::Reach { .. })) = (goal, before) {
            steps.insert(0, plain(before));
            number = 2;
        }
        steps.extend(self.place_after(self.at));
        self.walker.scenario.steps = steps;
        let mut told = status.clone();
        told.scenario_step = (number, self.walker.scenario.steps.len() as u16);
        self.walker.decide(&told, (at, facing_rad), others, input);
        if stands {
            (input.forward, input.right, input.jump) = (0.0, 0.0, false);
        }
        let now = self.walker.presses();
        input.use_presses += u32::from(presses_use && now);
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
    let mut pilot = MissionPilot {
        walker: Autopilot::new(mission.clone(), config.heading_rad),
        mission,
        route,
        at: 0,
        heard: 0,
    };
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
    };
    let (mut waited, mut played) = (0_u32, 0_u32);
    let mut last_step = None;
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
        if state.step != last_step
            && let Some(step) = state.step.and_then(|step| pilot.mission.steps.get(step))
        {
            seen.steps.push((time_s, step.text.clone()));
        }
        last_step = state.step.or(last_step);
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
