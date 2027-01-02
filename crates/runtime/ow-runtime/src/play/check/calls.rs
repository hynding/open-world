//! The headless check of missions that follow from each other, and of people who ring up.
//!
//! The player finds a bag for somebody and keeps what was in it, or does not. After a while their
//! phone rings. They let it ring and are told that they missed a call; it rings again, and now
//! they answer: what is said depends on what they did with the bag, and so does what they can
//! answer. She writes where she is, and there she is, the same woman as before. In the middle of
//! it somebody else rings. The phone lists what came of both missions, and the save keeps it. In
//! a second session, where the bag was given back whole, other words lead to another end; there
//! both missions are those of a mod.

use super::sound::heard_in;
use super::strike::resource;
use super::town::{choice_for, choose};
use super::traversal::walk_to;
use super::{Coast, Session, expect, lock};
use crate::play::{MissionState, MissionWatch};
use ow_mods::Mod;
use ow_port_physics::PhysicsPort;
use ow_scenario::{Scenario, story_problems};
use ow_session::{PlayerActivity, PlayerStatus, SaveGame};
use ow_sound::NoiseKind;

/// Where she stands first, and where she waits after she has rung, in metres east and north of
/// the start.
const ADA_M: (f64, f64) = (-9.0, 8.0);
const TREE_M: (f64, f64) = (-12.0, 18.0);
const TALKS_WITHIN_M: f64 = 1.8;
const WALKS_S: f64 = 60.0;
/// How long the player is left alone before the phone rings, how long it rings, and how long it
/// is before it rings again, in seconds.
const RINGS_AFTER_S: f64 = 3.0;
const RINGS_FOR_S: f64 = 4.0;
const RINGS_AGAIN_S: f64 = 5.0;

const BAG: &str = "scenario bag\ntitle The blue bag\nstart {A} 0\nstory ada\n\
    cast ada {A} 180 | Ada Fennimore\n\
    step talk ada | Talk to Ada.\n\
    say My bag! Was there nothing in it?\n\
    answer It was empty.\ndo mark lied\nthen kept\n\
    answer Two hundred dollars.\nthen whole\n\
    end kept | You keep the money.\ndo pay 20000\n\
    end whole | She counts it twice.\n";
const TREE: &str = "scenario tree\ntitle By the tree\nstart {B} 0\nstory ada\n\
    after bag\n\
    cast ada {B} 180 | Ada Fennimore\n\
    cast bo {B} 0 later | Bo Tranter\n\
    step call ada | Answer your phone.\n\
    say It is Ada.\n\
    say There was money in that bag.\nneed done bag/lied\n\
    say You were so kind about my bag.\nneed not-done bag/lied\n\
    answer What can I do?\ndo message ada I am by the tree. Come quickly!\n\
    answer Leave me alone.\nthen leave\n\
    stage there\nstep near ada 3 1 | Go to the tree.\n\
    step call bo | Answer your phone.\n\
    say Bo here. Is she with you?\n\
    answer She is.\n\
    answer She wants her money.\nneed done bag/kept\nthen owed\n\
    step talk ada | Talk to Ada.\n\
    say Was that Bo?\n\
    answer It was.\nthen glad\n\
    end glad | Ada is glad you came.\n\
    end owed | Bo laughs, and rings off.\n";

/// What the check of calls measured.
#[derive(Debug, Clone, PartialEq)]
pub struct CallsReport {
    /// How long the phone first took to ring, in seconds.
    pub rang_after_s: f64,
    /// What was told at the end of the second mission in each session.
    pub endings: [String; 2],
    /// How many frames the sessions took.
    pub frames: u32,
}

/// A mod that holds nothing but missions.
fn mod_of(missions: &[Scenario]) -> Result<Mod, String> {
    let mut text = "mod ada\ntitle Ada\nversion 1\nfor 1\nmay players\n".to_owned();
    for mission in missions {
        let lines = mission.to_text().replacen("scenario ", "mission ", 1);
        text.push_str(&format!("{lines}\nend mission\n"));
    }
    Mod::parse(&text).map_err(|error| error.to_string())
}

fn begin(
    physics: Box<dyn PhysicsPort>,
    missions: &[Scenario],
    mods: Vec<Mod>,
) -> Result<Session, String> {
    let mut session = Session::start(physics, Coast::new()?, |config| {
        config.missions = missions.to_vec();
        config.mods = mods;
        for (rule, value) in [
            ("ecology.plants", 0.0),
            ("missions.rings_after_s", RINGS_AFTER_S),
            ("missions.rings_for_s", RINGS_FOR_S),
            ("missions.rings_again_s", RINGS_AGAIN_S),
        ] {
            let _ = config.rules.set(rule, value);
        }
    })?;
    session.until("standing on the ground", 20.0, |m| {
        m.activity == PlayerActivity::OnFoot
    })?;
    Ok(session)
}

fn state(session: &Session, id: &str) -> MissionState {
    let watch = resource::<MissionWatch>(session);
    let mut missions = watch.missions.into_iter();
    missions.find(|it| it.id == id).unwrap_or_default()
}

/// Waits until the player is told something, for so many seconds at most. Returns how long that
/// took.
fn told(session: &mut Session, words: &str, most_s: f64) -> Result<f64, String> {
    for frame in 0..(most_s * super::RATE_HZ) as u32 {
        if session.status().prompt.contains(words) {
            return Ok(f64::from(frame) / super::RATE_HZ);
        }
        session.step()?;
    }
    Err(format!(
        "the player is not told {words:?} but {:?} at frame {}",
        session.status(),
        session.frames
    ))
}

fn takes_phone(session: &mut Session) -> Result<PlayerStatus, String> {
    session.set(|input| input.phone_presses += 1);
    session.run("taking the phone out", 0.3)?;
    Ok(session.status())
}

fn says(session: &mut Session, answer: &str) -> Result<PlayerStatus, String> {
    let line = choice_for(&session.status(), answer)?;
    choose(session, line)
}

/// Talks to Ada, who stands at a place.
fn talks(session: &mut Session, at: (f64, f64)) -> Result<PlayerStatus, String> {
    walk_to(session, "walking to Ada", at, TALKS_WITHIN_M, WALKS_S)?;
    told(session, "Press E to talk to Ada Fennimore", 8.0)?;
    session.set(|input| input.use_presses += 1);
    session.run("talking to her", 0.3)?;
    Ok(session.status())
}

/// Gives the first mission an end, and waits to be rung up about the second.
fn is_rung(session: &mut Session, answer: &str) -> Result<f64, String> {
    talks(session, ADA_M)?;
    says(session, answer)?;
    told(
        session,
        "Ada Fennimore is calling. Press N to answer.",
        20.0,
    )
}

fn lines(status: &PlayerStatus, wanted: &[&str]) -> Result<(), String> {
    expect(status.panel == wanted, || {
        format!("the lines are {:?}", status.panel)
    })
}

/// Plays two missions, one of which follows from the other, twice on `physics`. Reports how it
/// went, or says what went wrong.
pub fn check_calls(physics: impl Fn() -> Box<dyn PhysicsPort>) -> Result<CallsReport, String> {
    let places = [ADA_M, TREE_M];
    let missions = [
        super::missions::on_the_coast(BAG, &places)?,
        super::missions::on_the_coast(TREE, &places)?,
    ];
    let problems = story_problems(&missions);
    expect(problems.is_empty(), || problems.join("; "))?;

    let mut session = begin(physics(), &missions, Vec::new())?;
    session.run("nobody ringing", RINGS_AFTER_S * 2.0)?;
    expect(!state(&session, "tree").rings, || {
        "she rings before they have met".to_owned()
    })?;
    let rang_after_s = is_rung(&mut session, "It was empty")?;
    let rings = |session: &Session| {
        let noises = lock(&session.shared).noises.clone();
        noises
            .iter()
            .any(|noise| noise.kind == NoiseKind::PhoneRings)
    };
    expect(rings(&session), || "the phone makes no sound".to_owned())?;
    // Nobody answers, and she tries again.
    told(&mut session, "You missed a call from Ada Fennimore.", 10.0)?;
    told(&mut session, "Ada Fennimore is calling", 15.0)?;
    lines(
        &takes_phone(&mut session)?,
        &[
            "Ada Fennimore",
            "It is Ada.",
            "There was money in that bag.",
            "1 What can I do?",
            "2 Leave me alone.",
            "0 Hang up",
        ],
    )?;
    let begun = says(&mut session, "What can I do")?;
    expect(begun.scenario_text.contains("Go to the tree."), || {
        format!("the mission does not begin: {begun:?}")
    })?;
    told(&mut session, "Ada Fennimore: I am by the tree.", 5.0)?;
    walk_to(&mut session, "walking to the tree", TREE_M, 2.0, WALKS_S)?;
    told(&mut session, "Bo Tranter is calling", 10.0)?;
    let asked = takes_phone(&mut session)?;
    expect(asked.panel.len() == 5, || {
        format!("the answers are {:?}", asked.panel)
    })?;
    let owed = says(&mut session, "She wants her money")?;
    expect(owed.scenario_text.contains("Bo laughs"), || {
        format!("it did not end: {owed:?}")
    })?;
    takes_phone(&mut session)?;
    says(&mut session, "Jobs")?;
    let came = says(&mut session, "What came of the others")?;
    for line in [
        "1 The blue bag: You keep the money.",
        "2 By the tree: Bo laughs, and rings off.",
    ] {
        expect(came.panel.iter().any(|it| it == line), || {
            format!("the phone does not list {line:?}: {:?}", came.panel)
        })?;
    }
    takes_phone(&mut session)?;
    session.run("the game being kept", 3.0)?;
    let save = resource::<SaveGame>(&session);
    let bag = save.missions.done.iter().find(|it| it.id == "bag");
    expect(
        save.missions.done.len() == 2 && bag.is_some_and(|it| it.notes == ["lied"]),
        || format!("the save says {:?}", save.missions),
    )?;
    // She writes as well, which is not how it rings.
    heard_in(
        &session,
        &[
            NoiseKind::PhoneTalk,
            NoiseKind::PhoneAsks,
            NoiseKind::CallEnds,
            NoiseKind::Buzz,
        ],
    )?;
    let frames = session.frames;

    // What she thinks of somebody who was honest is another thing, and so is what can be said.
    let mut session = begin(physics(), &[], vec![mod_of(&missions)?])?;
    is_rung(&mut session, "Two hundred")?;
    let asked = takes_phone(&mut session)?;
    expect(
        asked.panel.get(2).map(String::as_str) == Some("You were so kind about my bag."),
        || format!("she says {:?}", asked.panel),
    )?;
    says(&mut session, "What can I do")?;
    walk_to(&mut session, "walking to the tree", TREE_M, 2.0, WALKS_S)?;
    told(&mut session, "Bo Tranter is calling", 10.0)?;
    let asked = takes_phone(&mut session)?;
    expect(asked.panel.len() == 4, || {
        format!("the answers are {:?}", asked.panel)
    })?;
    says(&mut session, "She is")?;
    // She stands right there, and speaks up by herself.
    session.run("putting the phone away", 1.0)?;
    let glad = says(&mut session, "It was")?;
    expect(glad.scenario_text.contains("glad you came"), || {
        format!("it did not end: {glad:?}")
    })?;
    Ok(CallsReport {
        rang_after_s,
        endings: [owed.scenario_text, glad.scenario_text],
        frames: frames + session.frames,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_null::NullPhysics;

    #[test]
    fn a_mission_follows_from_another_and_is_offered_on_the_phone() {
        let report = check_calls(|| Box::new(NullPhysics::new())).unwrap();
        // The last answer takes the player a moment, which is not counted.
        let waited_s = report.rang_after_s + 0.5;
        assert!(waited_s >= RINGS_AFTER_S, "{report:?}");
        assert_ne!(report.endings[0], report.endings[1], "{report:?}");
    }

    #[test]
    fn a_later_mission_that_a_session_is_for_rings_at_once() {
        let coast = Coast::new().unwrap();
        for ending in ["glad", "owed"] {
            let physics = Box::new(NullPhysics::new());
            let tree = (TREE, &[ADA_M, TREE_M][..]);
            let seen = super::super::mission_deeds::attempted(tree, &coast, ending, physics);
            let ended = seen.unwrap().ended.map(|it| it.1);
            assert_eq!(ended.as_deref(), Some(ending));
        }
    }
}
