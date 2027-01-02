//! The headless check of a mission for eight.
//!
//! Eight friends are on one mission, in which the ground has shaken and there is more to see to
//! than one can do at once. Each is told of something else to do and does it, in two teams,
//! and all of them are paid. When the one who took it on goes, the others go on with what each of
//! them had been told to do.

use super::attempt_mission::{MissionAttempt, MissionPilot};
use super::missions::on_the_coast;
use super::sharing::{ADA, Two};
use super::together::{Table, table_of};
use super::{Coast, RATE_HZ, expect, lock};
use crate::ServerPorts;
use crate::play::{MissionState, MissionWatch, PlayConfig};
use ow_geo::{Geodetic, LocalFrame};
use ow_port_physics::PhysicsPort;
use ow_scenario::Scenario;
use ow_session::PlayerActivity;
use std::collections::BTreeSet;

/// How many are on it.
const ALL: usize = 8;
/// The longest the world may take to be there for another player, in seconds.
const ARRIVES_S: f64 = 60.0;
/// The places of the mission, in metres east and north of the start.
const PLACES_M: [(f64, f64); 9] = [
    (-6.0, 8.0),
    (30.0, 20.0),
    (-30.0, 20.0),
    (45.0, 45.0),
    (-45.0, 45.0),
    (0.0, 60.0),
    (20.0, 80.0),
    (-20.0, 80.0),
    (60.0, 20.0),
];
/// The longest it may take, in seconds: one alone walks for longer.
const MOST_S: f64 = 90.0;
/// What each is paid, in cents.
const PAID_CENTS: i64 = 1_500;

/// The mission: `{A}`, `{B}` and so on stand for its places.
const SHAKEN: &str = "scenario shaken\ntitle After the shaking\n\
    cast vera {A} 180 | Vera Fennimore\n\
    cast finn {C} 90 | Finn Tranter\n\
    cast moe {D} 90 | Moe Tranter\n\
    thing bag {E} | the first aid bag\n\
    sight crack {F} 1.5 3 | the crack in the road\n\
    object pump pool-pump {B} 90 broken | the pump\n\
    object light light-tower {G} 90 broken | the light\n\
    team red | Red\nteam blue | Blue\n\
    step talk vera | Talk to Vera.\n\
    say There is a lot to see to.\nanswer We will.\n\
    stage all\nstep tasks | See to all of it.\nthen seen-to\n\
    task repair pump | Mend the pump.\ndo score 1\n\
    task repair light | Mend the light.\ndo score 1\n\
    task near finn 5 5 | Stay with Finn.\ndo score 1\n\
    task near moe 5 5 | Stay with Moe.\ndo score 1\n\
    task take bag | Fetch the first aid bag.\ndo score 1\n\
    task photo crack | Take a picture of the crack.\ndo score 1\n\
    task reach {H} 4 | Look at the hall.\ndo score 1\n\
    task reach {I} 4 | Look at the school.\ndo score 1\n\
    end seen-to | Everybody is well.\ndo pay 1500\n";

/// What the check of a mission for eight measured.
#[derive(Debug, Clone, PartialEq)]
pub struct MissionForEightReport {
    /// How long it took them, in seconds.
    pub took_s: f64,
    /// The most different things they had to do at one time.
    pub tasks: usize,
    /// The points of the two teams at the end.
    pub scores: Vec<i64>,
    /// How many frames the session took.
    pub frames: u32,
}

fn stands(table: &Table, id: &str) -> MissionState {
    let watch = table.server.world().resource::<MissionWatch>();
    let state = watch.and_then(|watch| watch.missions.iter().find(|it| it.id == id));
    state.cloned().unwrap_or_default()
}

fn told(table: &Table, seat: usize) -> String {
    let shared = table.seats.get(seat).map(|seat| lock(&seat.shared));
    let status = shared.and_then(|shared| shared.status.clone());
    status.map_or_else(String::new, |status| status.scenario_text)
}

/// Has friends who sit at a table already, the first of whom takes it on, go through a mission
/// to one of its endings, for at most `most_s` seconds of play.
fn goes_through(
    table: &mut Table,
    mission: &Scenario,
    ending: &str,
    most_s: f64,
) -> Result<MissionTogether, String> {
    let number = (mission.plot.endings.iter().position(|it| it.id == ending))
        .ok_or_else(|| format!("the mission has no ending called {ending:?}"))?;
    let route = mission.routes().remove(&number);
    let route = route.ok_or("nothing leads to that ending")?;
    let heading_rad = mission.start.map_or(0.0, |it| it.heading_deg.to_radians());
    let players = table.seats.len();
    let mut pilots: Vec<MissionPilot> = (0..players)
        .map(|who| MissionPilot::new(mission.clone(), who, route.clone(), heading_rad))
        .collect();
    let mut seen = MissionTogether {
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
    };
    let mut all_on = false;
    let mut last_step = None;
    for frame in 0..(most_s * RATE_HZ) as u32 {
        let time_s = f64::from(frame) / RATE_HZ;
        let state = stands(table, &mission.id);
        seen.attempt.failures.clone_from(&state.failures);
        if state.step != last_step
            && let Some(step) = state.step.and_then(|step| mission.steps.get(step))
        {
            seen.attempt.steps.push((time_s, step.text.clone()));
        }
        last_step = state.step.or(last_step);
        if let Some(ended) = state.ended {
            let ended = mission.plot.endings.get(ended);
            seen.attempt.ended = ended.map(|ended| (time_s, ended.id.clone()));
            return Ok(seen);
        }
        let asked: BTreeSet<String> = (state.tasks.iter().flatten())
            .map(|goal| format!("{goal:?}"))
            .collect();
        seen.tasks = seen.tasks.max(asked.len());
        if !state.scores.is_empty() {
            seen.scores.clone_from(&state.scores);
        }
        all_on |= state.friends + 1 == players;
        let mut leads_at = None;
        for (who, (seat, pilot)) in table.seats.iter().zip(&mut pilots).enumerate() {
            let mut shared = lock(&seat.shared);
            let (Some(status), Some(at)) = (shared.status.clone(), shared.followed) else {
                continue;
            };
            if who == 0 {
                let at_deg = (at.latitude_deg(), at.longitude_deg());
                seen.attempt.last_seen = (at_deg.0, at_deg.1, status.activity);
                seen.attempt.last_prompt.clone_from(&status.prompt);
            }
            // The others wait until they are on it: one alone takes it on.
            if who > 0 && !all_on {
                continue;
            }
            let traffic = std::mem::take(&mut shared.traffic);
            let people = std::mem::take(&mut shared.people);
            let at = (at, shared.facing_rad);
            pilot.decide(&state, &status, at, (&traffic, &people), &mut shared.input);
            if who == 0 {
                leads_at = Some(at.0);
            }
        }
        // Whoever took it on drives, and knows the way.
        if let (Some(at), Some(pilot)) = (leads_at, pilots.first_mut()) {
            pilot.looks_at_map(at, table.server.world_mut());
        }
        table.step();
        seen.told = (0..players).map(|seat| told(table, seat)).collect();
    }
    Ok(seen)
}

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

/// Has so many friends go through the mission of `config` to the ending known by a word, on a
/// set of server adapters, for at most `most_s` seconds of play. They begin side by side.
pub fn attempt_mission_together(
    server_ports: ServerPorts,
    mut config: PlayConfig,
    ending: &str,
    players: usize,
    most_s: f64,
) -> Result<MissionTogether, String> {
    let mission = config.scenario.clone();
    let number = mission.plot.endings.iter().position(|it| it.id == ending);
    if let Some(route) = number.and_then(|number| mission.routes().remove(&number)) {
        // What came before went as this way needs it to have gone.
        config.scenario.plot.supposing = mission.supposed_on(&route);
    }
    let start = mission.start.ok_or("the mission has no start of its own")?;
    let at = Geodetic::from_degrees(start.latitude_deg, start.longitude_deg, 0.0);
    let mut two = Two {
        table: table_of(server_ports, config, LocalFrame::at(at)),
    };
    sit_together(&mut two, players)?;
    goes_through(&mut two.table, &mission, ending, most_s)
}

/// Seats so many, who stand in the world and are in one group.
fn sit_together(two: &mut Two, players: usize) -> Result<(), String> {
    for number in two.table.seats.len()..players {
        let name = friend_name(number);
        two.table.sit_as(&name, 31 + number as u64);
        two.table
            .until("another player standing", ARRIVES_S, |table| {
                let seat = table.seats.get(number);
                seat.is_some_and(|seat| seat.activity() == Some(PlayerActivity::OnFoot))
            })?;
        if number > 0 {
            two.comes_into_the_group(number, &name)?;
        }
    }
    Ok(())
}

/// What one of them is called. The first is who asks the others into their group.
fn friend_name(number: usize) -> String {
    const NAMES: [&str; 8] = ["Ada", "Bo", "Cy", "Dee", "Eli", "Fay", "Gus", "Hal"];
    let name = NAMES.get(number).copied();
    name.map_or_else(|| format!("Friend {number}"), str::to_owned)
}

/// Which of the tasks of a mission somebody is told to do, by its words.
fn task_of(mission: &Scenario, told: &str) -> Option<String> {
    let tasks = mission.steps.iter().flat_map(|step| &step.tasks);
    let mut words = tasks.map(|task| task.text.clone());
    words.find(|words| told.contains(words.as_str()))
}

/// Three friends are on a mission, and the one who took it on leaves the game. Returns how many
/// frames that took.
fn the_first_leaves(mission: &Scenario, physics: Box<dyn PhysicsPort>) -> Result<u32, String> {
    let mut two = Two::friends(&Coast::new()?, physics, |config| {
        config.missions = vec![mission.clone()];
    })?;
    sit_together(&mut two, 3)?;
    two.walk(ADA, PLACES_M[0], 1.5)?;
    two.uses(ADA, "Press E to talk to Vera Fennimore")?;
    two.says(ADA, "We will")?;
    two.run(2.0);
    let tasks = |two: &Two| -> Vec<Option<String>> {
        let seats = 0..two.table.seats.len();
        seats
            .map(|seat| task_of(mission, &told(&two.table, seat)))
            .collect()
    };
    let before = tasks(&two);
    expect(before.iter().all(Option::is_some), || {
        format!("not all three are told of something to do: {before:?}")
    })?;
    two.table.leave(ADA);
    two.run(2.0);
    let after = tasks(&two);
    expect(
        after.as_slice() == before.get(1..).unwrap_or_default(),
        || format!("with the first of them gone, {before:?} became {after:?}"),
    )?;
    Ok(two.table.frames)
}

/// Goes through a mission with eight friends on the adapter `physics` makes. Reports how it
/// went, or says what went wrong.
pub fn check_mission_for_eight(
    physics: impl Fn() -> Box<dyn PhysicsPort>,
) -> Result<MissionForEightReport, String> {
    let mission = on_the_coast(SHAKEN, &PLACES_M)?;
    let mut two = Two::friends(&Coast::new()?, physics(), |config| {
        config.missions = vec![mission.clone()];
    })?;
    sit_together(&mut two, ALL)?;
    let had: Vec<i64> = (0..ALL).map(|seat| two.status(seat).money_cents).collect();
    let seen = goes_through(&mut two.table, &mission, "seen-to", MOST_S)?;
    let (took_s, _) =
        (seen.attempt.ended.clone()).ok_or_else(|| format!("it took them too long: {seen:?}"))?;
    two.run(1.0);
    for (seat, had) in had.iter().enumerate() {
        let paid = two.status(seat).money_cents - had;
        expect(paid == PAID_CENTS, || {
            format!("{} was paid {paid} cents", friend_name(seat))
        })?;
    }
    expect(seen.tasks == ALL, || {
        format!("eight had only {} things to do", seen.tasks)
    })?;
    let left = the_first_leaves(&mission, physics())?;
    Ok(MissionForEightReport {
        took_s,
        tasks: seen.tasks,
        scores: seen.scores,
        frames: two.table.frames + left,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_null::NullPhysics;

    #[test]
    fn eight_friends_see_to_all_of_it_at_once() {
        let report = check_mission_for_eight(|| Box::new(NullPhysics::new())).unwrap();
        assert!(report.took_s < MOST_S);
        // The last of it may have come after the last look at the scores.
        assert!(report.scores.iter().sum::<i64>() >= 7, "{report:?}");
        assert!(report.scores.iter().all(|score| *score >= 2), "{report:?}");
    }
}
