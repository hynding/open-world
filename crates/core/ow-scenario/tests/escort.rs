//! Missions in which somebody is brought somewhere under the players' protection.

#![allow(clippy::unwrap_used)]

use ow_scenario::{
    Checkpoint, Effect, Goal, Known, KnownMember, MissionDraft, Observation, Part, Runner,
    Scenario, ScenarioEvent, Spot,
};

const WALK: &str = "scenario walk
title The walk home
start 34.01 -118.5 0
cast rosa 34.0101 -118.5 180 | Rosa Delgado
cast vin 34.0105 -118.5 180 | Vin Marsh
step talk rosa | Talk to Rosa.
say Would you walk me home?
answer Come along.
do follow rosa
do menace vin rosa
stage way
step escort rosa 34.02 -118.5 10 | Bring Rosa home safely.
way turned-back disheartened rosa
stage there
step wait 1 | Wait.
then home
end home | Rosa is home.
end turned-back | Rosa went back.
";

fn tick() -> Observation {
    Observation {
        dt_seconds: 0.5,
        latitude_deg: 34.01,
        longitude_deg: -118.5,
        ..Observation::default()
    }
}

fn rosa_at(latitude_deg: f64) -> Known {
    let one = |latitude_deg: f64| KnownMember {
        at: Some((latitude_deg, -118.5)),
        ..KnownMember::default()
    };
    Known {
        cast: vec![one(latitude_deg), one(34.0105)],
        ..Known::default()
    }
}

/// On the way with Rosa.
fn on_the_way(text: &str) -> Runner {
    let mut runner = Runner::new(Scenario::parse(text).unwrap());
    runner.know(rosa_at(34.0101));
    runner.answer(0);
    assert_eq!(runner.current_step(), Some(1));
    runner
}

#[test]
fn it_is_written_as_it_is_read_and_nobody_is_after_themselves() {
    let scenario = Scenario::parse(WALK).unwrap();
    assert_eq!(Scenario::parse(&scenario.to_text()).unwrap(), scenario);
    assert!(scenario.has_escorts());
    assert_eq!(scenario.routes().len(), 2);
    let own = WALK.replace("menace vin rosa", "menace rosa rosa");
    assert!(Scenario::parse(&own).is_err());
}

#[test]
fn whoever_is_brought_there_is_safe_and_those_after_them_give_up() {
    let mut runner = on_the_way(WALK);
    assert_eq!(runner.menaces(1), Some(0));
    assert_eq!(runner.escorted(), [0]);
    runner.frighten(0, 0.5);
    assert!(
        runner.told(34.01, -118.5).contains("Heart left: 50%"),
        "{}",
        runner.told(34.01, -118.5)
    );
    assert!(runner.observe(&tick()).is_empty());
    runner.know(rosa_at(34.02));
    runner.observe(&tick());
    assert_eq!(runner.current_step(), Some(2));
    assert_eq!((runner.menaces(1), runner.heart(0)), (None, 1.0));
}

#[test]
fn without_heart_they_go_no_farther() {
    let mut runner = on_the_way(WALK);
    runner.frighten(0, 0.7);
    runner.calm(0, 0.1);
    assert!((runner.heart(0) - 0.4).abs() < 1e-9);
    runner.frighten(0, 0.7);
    // It is not had back from nothing.
    runner.calm(0, 0.5);
    runner.know(rosa_at(34.02));
    assert!(runner.observe(&tick()).contains(&ScenarioEvent::Ended(1)));
    // Where the step does not say what comes of it, it goes wrong, and goes on with more heart
    // than they had.
    let text = WALK
        .replace("way turned-back disheartened rosa\n", "")
        .replace("end turned-back | Rosa went back.\n", "");
    let mut runner = on_the_way(&text);
    runner.frighten(0, 1.0);
    let wrong = ScenarioEvent::Failed("It was too much for Rosa Delgado.".to_owned());
    assert_eq!(runner.observe(&tick()), [wrong]);
    assert_eq!((runner.heart(0), runner.menaces(1)), (1.0, Some(0)));
}

#[test]
fn who_is_after_whom_is_kept_in_words() {
    let mut runner = on_the_way(WALK);
    runner.frighten(0, 0.75);
    runner.rout(1);
    let now = runner.now();
    let kept = Checkpoint::from_kept(now.step, now.kept_words(), now.taken.clone());
    assert_eq!(kept, now);
    let mut again = Runner::new(Scenario::parse(WALK).unwrap());
    again.go_on_from(kept);
    assert_eq!(again.menaces(1), None);
    assert!((again.heart(0) - 0.6).abs() < 1e-9);
}

#[test]
fn a_draft_has_somebody_brought_safely() {
    let at = |latitude_deg: f64| Spot {
        latitude_deg,
        longitude_deg: -118.5,
        heading_deg: 0.0,
        height_m: None,
    };
    let mut draft = MissionDraft::new("The walk", "Maker", at(34.01).start());
    let idle = draft.add_person("Somebody", at(34.0102)).unwrap();
    let rosa = draft.add_person("Rosa", at(34.0101)).unwrap();
    let vin = draft.add_person("Vin", at(34.0105)).unwrap();
    draft.add_scene(Goal::Talk(rosa), "").unwrap();
    let part = Part::Answer(0, 0);
    draft.add_effect(part, Effect::Follow(rosa)).unwrap();
    draft.add_effect(part, Effect::Menace(vin, rosa)).unwrap();
    let goal = Goal::Escort {
        member: rosa,
        latitude_deg: 34.02,
        longitude_deg: -118.5,
        within_m: 5.0,
    };
    let scene = draft.add_scene(goal, "").unwrap();
    assert_eq!(
        draft.scenes()[scene].text,
        "Bring Rosa where the marker is, safely."
    );
    assert!(draft.step_goal(Part::Scene(scene), true));
    assert!(draft.drop_person(rosa).is_err());
    draft.drop_person(idle).unwrap();
    assert_eq!(draft.effects(part)[1], Effect::Menace(1, 0));
    assert_eq!(draft.problem(), None);
    draft.drop_person(1).unwrap();
    assert_eq!(draft.effects(part).len(), 1);
}
