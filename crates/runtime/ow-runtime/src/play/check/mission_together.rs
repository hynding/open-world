//! The headless check of a mission that two friends do together.
//!
//! Ada takes a mission on, and Bo, her friend, is on it with her. He finds the bag that is
//! sought and gives the answers; whoever they fetched it for goes along with him, and both are
//! paid. Then Ada gives one up halfway, and Bo goes on with it alone.

use super::Coast;
use super::expect;
use super::missions::on_the_coast;
use super::sharing::{ADA, BO, Two};
use crate::play::{MissionState, MissionWatch};
use ow_port_physics::PhysicsPort;
use ow_scenario::Scenario;

/// Where whoever offers the mission stands, where the bag lies and where her friend waits, in
/// metres east and north of the start.
const VERA_M: (f64, f64) = (-9.0, 8.0);
const BAG_M: (f64, f64) = (-16.0, 20.0);
const FINN_M: (f64, f64) = (-24.0, 6.0);
/// How near somebody a player goes to talk to them, in metres.
const TALKS_WITHIN_M: f64 = 1.8;
/// What each is paid, in cents.
const PAID_CENTS: i64 = 2_000;

/// The mission: `{A}`, `{B}` and `{C}` stand for its places.
const BAG: &str = "scenario bag\ntitle The blue bag\n\
    cast vera {A} 180 | Vera Fennimore\n\
    cast finn {C} 90 later | Finn Tranter\n\
    thing bag {B} | the blue bag\n\
    step talk vera | Talk to Vera.\n\
    say Would you fetch my bag?\nanswer I will.\n\
    stage search\nstep take bag | Find the blue bag.\n\
    stage found\nstep talk vera | Take the bag back to Vera.\n\
    say That is the one! Will you walk me to Finn?\n\
    answer Come along.\ndo come finn\ndo follow vera\n\
    stage walk\nstep arrive vera {C} 4 | Walk Vera to Finn.\n\
    step talk finn | Talk to Finn.\n\
    say Thank you for bringing her.\nanswer You are welcome.\nthen paid\n\
    end paid | Finn is glad of you.\ndo pay 2000\n";

/// What the check of a mission done together measured.
#[derive(Debug, Clone, PartialEq)]
pub struct MissionTogetherReport {
    /// What each of the two was paid for it, in cents.
    pub paid_cents: [i64; 2],
    /// What both were told at its end.
    pub ending: String,
    /// How many frames the sessions took.
    pub frames: u32,
}

fn stands(two: &Two) -> MissionState {
    let watch = two.table.server.world().resource::<MissionWatch>();
    let first = watch.and_then(|watch| watch.missions.first().cloned());
    first.unwrap_or_default()
}

fn has(two: &mut Two, seat: usize, words: &str) -> Result<(), String> {
    two.until(words, seat, 6.0, |told| told.scenario_text.contains(words))?;
    Ok(())
}

/// Two friends, one of whom has taken the mission on.
fn begun(mission: &Scenario, physics: Box<dyn PhysicsPort>) -> Result<Two, String> {
    let mut two = Two::friends(&Coast::new()?, physics, |config| {
        config.missions = vec![mission.clone()];
    })?;
    two.walk(ADA, VERA_M, TALKS_WITHIN_M)?;
    two.uses(ADA, "Press E to talk to Vera Fennimore")?;
    expect(stands(&two).friends == 0, || {
        "Bo is on a mission nobody has taken on".to_owned()
    })?;
    two.says(ADA, "I will")?;
    has(&mut two, ADA, "Find the blue bag.")?;
    has(&mut two, BO, "Find the blue bag.")?;
    Ok(two)
}

/// Goes through a mission with two friends on the adapter `physics` makes. Reports how it went,
/// or says what went wrong.
pub fn check_mission_together(
    physics: impl Fn() -> Box<dyn PhysicsPort>,
) -> Result<MissionTogetherReport, String> {
    let mission = on_the_coast(BAG, &[VERA_M, BAG_M, FINN_M])?;
    let (paid_cents, ending, first) = to_the_end(&mission, physics())?;
    let second = given_up_halfway(&mission, physics())?;
    Ok(MissionTogetherReport {
        paid_cents,
        ending,
        frames: first + second,
    })
}

fn to_the_end(
    mission: &Scenario,
    physics: Box<dyn PhysicsPort>,
) -> Result<([i64; 2], String, u32), String> {
    let mut two = begun(mission, physics)?;
    // Whoever is on it with her finds what she is asked for.
    two.walk(BO, BAG_M, 1.0)?;
    two.uses(BO, "Press E to pick up the blue bag")?;
    has(&mut two, ADA, "Take the bag back to Vera.")?;
    // Both listen, and one answers.
    two.walk(BO, VERA_M, TALKS_WITHIN_M)?;
    let had = [two.status(ADA).money_cents, two.status(BO).money_cents];
    two.uses(ADA, "Press E to talk to Vera Fennimore")?;
    two.uses(BO, "Press E to talk to Vera Fennimore")?;
    let hears = two.status(ADA).panel;
    expect(hears == two.status(BO).panel && hears.len() == 4, || {
        format!("the two do not hear the same: {hears:?}")
    })?;
    two.says(BO, "Come along")?;
    let still = two.status(ADA).panel;
    expect(still.is_empty(), || {
        format!("Ada is still asked what Bo has answered: {still:?}")
    })?;
    has(&mut two, ADA, "Walk Vera to Finn.")?;
    // She goes along with whoever asked her to.
    two.walk(BO, FINN_M, TALKS_WITHIN_M)?;
    two.uses(BO, "Press E to talk to Finn Tranter")?;
    two.says(BO, "You are welcome")?;
    for seat in [ADA, BO] {
        has(&mut two, seat, "Finn is glad of you.")?;
    }
    let paid = [ADA, BO].map(|seat| two.status(seat).money_cents - had[seat]);
    expect(paid == [PAID_CENTS; 2], || {
        format!("the two were paid {paid:?} cents")
    })?;
    let ending = two.status(ADA).scenario_text;
    Ok((paid, ending, two.table.frames))
}

fn given_up_halfway(mission: &Scenario, physics: Box<dyn PhysicsPort>) -> Result<u32, String> {
    let mut two = begun(mission, physics)?;
    two.set(ADA, |input| input.phone_presses += 1);
    two.says(ADA, "Jobs")?;
    two.says(ADA, "Give it up")?;
    two.run(2.0);
    let ada = two.status(ADA).scenario_text;
    let state = stands(&two);
    expect(
        !ada.contains("blue bag") && state.is_on && state.friends == 0,
        || format!("Ada gave it up and is told {ada:?}, and it stands so: {state:?}"),
    )?;
    two.walk(BO, BAG_M, 1.0)?;
    two.uses(BO, "Press E to pick up the blue bag")?;
    has(&mut two, BO, "Take the bag back to Vera.")?;
    Ok(two.table.frames)
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_null::NullPhysics;

    #[test]
    fn two_friends_do_a_mission_together() {
        let report = check_mission_together(|| Box::new(NullPhysics::new())).unwrap();
        assert_eq!(report.paid_cents, [PAID_CENTS; 2]);
    }
}
