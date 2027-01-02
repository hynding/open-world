//! The headless check of a mission for eight.
//!
//! Eight friends are on one mission, in which the ground has shaken and there is more to see to
//! than one can do at once. Each is told of something else to do and does it, in two teams,
//! and all of them are paid. When the one who took it on goes, the others go on with what each of
//! them had been told to do.

use super::attempt_groups::{friend_name, goes_through, sit_together, told};
use super::missions::on_the_coast;
use super::sharing::{ADA, Two};
use super::{Coast, expect};
use ow_port_physics::PhysicsPort;
use ow_scenario::Scenario;

/// How many are on it.
const ALL: usize = 8;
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
    sit_together(&mut two.table, 1, 3)?;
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
    sit_together(&mut two.table, 1, ALL)?;
    let had: Vec<i64> = (0..ALL).map(|seat| two.status(seat).money_cents).collect();
    let seen = goes_through(&mut two.table, &mission, "seen-to", 1, MOST_S)?;
    let seen = seen.into_iter().next().ok_or("nobody was on it")?;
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
