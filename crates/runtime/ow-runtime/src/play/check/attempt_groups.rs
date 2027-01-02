//! Automatic players who go through a mission in groups: one group whose players share its
//! things to do, or several that are each on the mission by themselves, at the same time.

use super::attempt_mission::{MissionAttempt, MissionPilot};
use super::sharing::comes_to;
use super::together::{Table, table_of};
use super::{RATE_HZ, lock};
use crate::ServerPorts;
use crate::play::{MissionState, MissionWatch, PlayConfig};
use ow_geo::{Geodetic, LocalFrame};
use ow_port_net::PeerId;
use ow_scenario::Scenario;
use ow_session::PlayerActivity;
use std::collections::BTreeSet;
use std::ops::Range;

/// The longest the world may take to be there for another player, in seconds.
const ARRIVES_S: f64 = 60.0;

/// How an attempt of several friends at an ending of a mission went.
#[derive(Debug, Clone, PartialEq)]
pub struct MissionTogether {
    /// How it went for all of them. Where the first of them was is where it was last seen.
    pub attempt: MissionAttempt,
    /// The most different things they had to do at one time.
    pub tasks: usize,
    /// The points of each team, as they stood last.
    pub scores: Vec<i64>,
    /// What each of them was told last.
    pub told: Vec<String>,
}

/// How an attempt of several groups, all at the same time, at an ending of a mission went.
#[derive(Debug, Clone, PartialEq)]
pub struct MissionByGroups {
    /// How it went for each group.
    pub groups: Vec<MissionTogether>,
    /// The most of them that were on it at one time.
    pub at_once: usize,
    /// What a step of the server took on average and at the longest, in seconds, by the clock
    /// that was given.
    pub step_s: Option<(f64, f64)>,
    /// What each player was sent on average, in bytes per second.
    pub bytes_per_second: f64,
}

/// Has groups of friends go through the mission of `config` to the ending known by a word, each
/// by itself and all at the same time, on a set of server adapters, for at most `most_s` seconds
/// of play. `groups` and `players` are how many groups there are and how many are in each. They
/// begin side by side. `clock` gives seconds that only go up, for the steps of the server to be
/// timed by.
pub fn attempt_mission_by_groups(
    server_ports: ServerPorts,
    mut config: PlayConfig,
    ending: &str,
    (groups, players): (usize, usize),
    most_s: f64,
    clock: Option<Box<dyn FnMut() -> f64>>,
) -> Result<MissionByGroups, String> {
    let mission = config.scenario.clone();
    let number = mission.plot.endings.iter().position(|it| it.id == ending);
    if let Some(route) = number.and_then(|number| mission.routes().remove(&number)) {
        // What came before went as this way needs it to have gone.
        config.scenario.plot.supposing = mission.supposed_on(&route);
    }
    let all = (groups * players) as f64;
    for rule in ["session.max_players", "missions.groups_most"] {
        if config.rules.get(rule).is_some_and(|most| most < all) {
            let _ = config.rules.set(rule, all);
        }
    }
    let start = mission.start.ok_or("the mission has no start of its own")?;
    let at = Geodetic::from_degrees(start.latitude_deg, start.longitude_deg, 0.0);
    let mut table = table_of(server_ports, config, LocalFrame::at(at));
    sit_together(&mut table, groups, players)?;
    let carried = |table: &Table| -> u64 {
        let seats = table.seats.iter();
        seats.map(|seat| table.hub.carried_bytes(seat.peer)).sum()
    };
    let (before, began) = (carried(&table), table.frames);
    table.clock = clock;
    let mut at_once = 0;
    let groups = goes_through_while(&mut table, &mission, ending, groups, most_s, |table| {
        let watch = table.server.world().resource::<MissionWatch>();
        at_once = at_once.max(watch.map_or(0, |watch| watch.runs.len()));
    })?;
    let took_s = f64::from((table.frames - began).max(1)) / RATE_HZ;
    let (sum_s, longest_s, steps) = table.ticked;
    Ok(MissionByGroups {
        groups,
        at_once,
        step_s: (steps > 0).then(|| (sum_s / f64::from(steps), longest_s)),
        bytes_per_second: (carried(&table) - before) as f64 / took_s / all.max(1.0),
    })
}

/// Seats groups of so many, who stand in the world.
pub(super) fn sit_together(table: &mut Table, groups: usize, players: usize) -> Result<(), String> {
    for number in table.seats.len()..groups * players {
        let name = friend_name(number);
        table.sit_as(&name, 31 + number as u64);
        table.until("another player standing", ARRIVES_S, |table| {
            let seat = table.seats.get(number);
            seat.is_some_and(|seat| seat.activity() == Some(PlayerActivity::OnFoot))
        })?;
        let lead = number - number % players;
        if number > lead {
            comes_to(table, (lead, &friend_name(lead)), (number, &name))?;
        }
    }
    Ok(())
}

/// What one of them is called. The first of a group is who asks the others into it.
pub(super) fn friend_name(number: usize) -> String {
    const NAMES: [&str; 8] = ["Ada", "Bo", "Cy", "Dee", "Eli", "Fay", "Gus", "Hal"];
    let name = NAMES.get(number).copied();
    name.map_or_else(|| format!("Friend {number}"), str::to_owned)
}

/// What a player is told of the mission they are on.
pub(super) fn told(table: &Table, seat: usize) -> String {
    let shared = table.seats.get(seat).map(|seat| lock(&seat.shared));
    let status = shared.and_then(|shared| shared.status.clone());
    status.map_or_else(String::new, |status| status.scenario_text)
}

/// Has so many groups of friends who sit at a table already, the first of whom takes it on for
/// each, go through a mission to one of its endings, for at most `most_s` seconds of play.
pub(super) fn goes_through(
    table: &mut Table,
    mission: &Scenario,
    ending: &str,
    groups: usize,
    most_s: f64,
) -> Result<Vec<MissionTogether>, String> {
    goes_through_while(table, mission, ending, groups, most_s, |_| {})
}

fn goes_through_while(
    table: &mut Table,
    mission: &Scenario,
    ending: &str,
    groups: usize,
    most_s: f64,
    mut look: impl FnMut(&Table),
) -> Result<Vec<MissionTogether>, String> {
    let players = table.seats.len() / groups.max(1);
    let parties = (0..groups).map(|group| {
        let seats = group * players..(group + 1) * players;
        Party::new(mission, ending, seats)
    });
    let mut parties = parties.collect::<Result<Vec<Party>, String>>()?;
    for frame in 0..(most_s * RATE_HZ) as u32 {
        let time_s = f64::from(frame) / RATE_HZ;
        for party in &mut parties {
            party.goes_on(table, mission, time_s);
        }
        if parties.iter().all(|it| it.seen.attempt.ended.is_some()) {
            break;
        }
        table.step();
        look(table);
        for party in &mut parties {
            if party.seen.attempt.ended.is_none() {
                party.seen.told = party.seats.clone().map(|seat| told(table, seat)).collect();
            }
        }
    }
    Ok(parties.into_iter().map(|party| party.seen).collect())
}

/// One group of automatic players on its way through a mission.
struct Party {
    /// Where at the table they sit. The first takes the mission on.
    seats: Range<usize>,
    pilots: Vec<MissionPilot>,
    seen: MissionTogether,
    all_on: bool,
    last_step: Option<usize>,
}

impl Party {
    fn new(mission: &Scenario, ending: &str, seats: Range<usize>) -> Result<Self, String> {
        let number = (mission.plot.endings.iter().position(|it| it.id == ending))
            .ok_or_else(|| format!("the mission has no ending called {ending:?}"))?;
        let route = mission.routes().remove(&number);
        let route = route.ok_or("nothing leads to that ending")?;
        let heading_rad = mission.start.map_or(0.0, |it| it.heading_deg.to_radians());
        let pilots = (0..seats.len())
            .map(|who| MissionPilot::new(mission.clone(), who, route.clone(), heading_rad))
            .collect();
        Ok(Self {
            seats,
            pilots,
            seen: MissionTogether {
                attempt: MissionAttempt {
                    steps: Vec::new(),
                    ended: None,
                    failures: Vec::new(),
                    last_seen: (0.0, 0.0, PlayerActivity::Waiting),
                    last_prompt: String::new(),
                },
                tasks: 0,
                scores: Vec::new(),
                told: Vec::new(),
            },
            all_on: false,
            last_step: None,
        })
    }

    /// How the mission stands with them if one of them took it on, and else as it is offered.
    fn stands(&self, table: &Table, id: &str) -> MissionState {
        let seats = table.seats.get(self.seats.clone()).unwrap_or_default();
        let peers: Vec<PeerId> = seats.iter().map(|seat| seat.peer).collect();
        let Some(watch) = table.server.world().resource::<MissionWatch>() else {
            return MissionState::default();
        };
        let is_theirs = |run: &&MissionState| {
            run.id == id && run.lead.is_some_and(|lead| peers.contains(&lead))
        };
        let own = watch.runs.iter().find(is_theirs);
        let own = own.or_else(|| watch.offered.iter().find(|it| it.id == id));
        own.cloned().unwrap_or_default()
    }

    /// The ending they are told of, by its word.
    fn ended(&self, mission: &Scenario) -> Option<String> {
        let told = self.seen.told.first()?;
        let mut endings = mission.plot.endings.iter();
        let ended = endings.find(|ending| told.contains(&ending.text));
        ended.map(|ending| ending.id.clone())
    }

    /// Sets their controls for the next frame, and notes how they get on.
    fn goes_on(&mut self, table: &Table, mission: &Scenario, time_s: f64) {
        let seen = &self.seen.attempt;
        if seen.ended.is_some() {
            return;
        }
        let state = self.stands(table, &mission.id);
        // They were on it and are no more.
        if !state.is_on && self.last_step.is_some() {
            self.seen.attempt.ended = self.ended(mission).map(|ended| (time_s, ended));
            if self.seen.attempt.ended.is_some() {
                let seats = table.seats.get(self.seats.clone()).unwrap_or_default();
                for seat in seats {
                    let input = &mut lock(&seat.shared).input;
                    (input.forward, input.right) = (0.0, 0.0);
                }
                return;
            }
        }
        if state.is_on {
            self.seen.attempt.failures.clone_from(&state.failures);
            let step = state.step.filter(|step| Some(*step) != self.last_step);
            if let Some(step) = step.and_then(|step| mission.steps.get(step)) {
                self.seen.attempt.steps.push((time_s, step.text.clone()));
            }
            self.last_step = state.step.or(self.last_step);
        }
        let asked: BTreeSet<String> = (state.tasks.iter().flatten())
            .map(|goal| format!("{goal:?}"))
            .collect();
        self.seen.tasks = self.seen.tasks.max(asked.len());
        if !state.scores.is_empty() {
            self.seen.scores.clone_from(&state.scores);
        }
        self.all_on |= state.is_on && state.friends + 1 == self.seats.len();
        let seats = table.seats.get(self.seats.clone()).unwrap_or_default();
        for (who, (seat, pilot)) in seats.iter().zip(&mut self.pilots).enumerate() {
            let mut shared = lock(&seat.shared);
            let (Some(status), Some(at)) = (shared.status.clone(), shared.followed) else {
                continue;
            };
            if who == 0 {
                let at_deg = (at.latitude_deg(), at.longitude_deg());
                self.seen.attempt.last_seen = (at_deg.0, at_deg.1, status.activity);
                self.seen.attempt.last_prompt.clone_from(&status.prompt);
            }
            // The others wait until they are on it: one alone takes it on.
            if who > 0 && !self.all_on {
                continue;
            }
            let traffic = std::mem::take(&mut shared.traffic);
            let people = std::mem::take(&mut shared.people);
            let at = (at, shared.facing_rad);
            pilot.decide(&state, &status, at, (&traffic, &people), &mut shared.input);
        }
    }
}
