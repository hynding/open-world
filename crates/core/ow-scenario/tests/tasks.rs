//! Missions in which friends do things side by side, take pictures, mend, keep things whole,
//! follow somebody unseen, direct traffic and score for their teams.

#![allow(clippy::unwrap_used)]

use ow_scenario::{
    Checkpoint, Effect, Goal, Known, KnownMember, MissionDraft, Observation, Part, Runner,
    Scenario, ScenarioEvent, Spot, Subject,
};

const SQUARE: &str = "scenario square
title The square
start 34.01 -118.5 0
cast rosa 34.0101 -118.5 180 | Rosa Delgado
cast vin 34.012 -118.5 180 later | Vin Marsh
sight arch 34.011 -118.5 9 6 | the old arch
object pump water-pump 34.0112 -118.5 90 broken needs wrench | the pump
object booth info-booth 34.0114 -118.5 0 | the booth
team red | Red
team blue | Blue
step tasks | See to the square.
task photo arch | Take a picture of the arch.
do score 1
task repair pump | Mend the pump.
do score 2
do mark mended
task reach 34.013 -118.5 5 | Open the gate.
need mark mended
do give key 1
step defend booth 20 | Keep the booth whole.
way lost ruined booth
step direct 34.0116 -118.5 10 | Direct the traffic.
stage after-rosa
step arrive rosa 34.02 -118.5 10 | Follow Rosa.
way noticed seen rosa 3
step wait 2 | Time to count.
then level
way red-wins leads red
way blue-wins leads blue
fail noticed | Rosa saw you.
end lost | The booth is gone.
end red-wins | Red wins.
end blue-wins | Blue wins.
end level | Level.
";

fn tick(latitude_deg: f64) -> Observation {
    Observation {
        dt_seconds: 1.0,
        latitude_deg,
        longitude_deg: -118.5,
        ..Observation::default()
    }
}

fn square() -> Runner {
    let mut runner = Runner::new(Scenario::parse(SQUARE).unwrap());
    // The friend is on the other side, by the pump.
    runner.see_friends(vec![tick(34.0112)], vec![0, 1]);
    runner
}

/// Takes the square to a step, with the tasks done by one each.
fn with_tasks_done() -> Runner {
    let mut runner = square();
    runner.picture(Subject::Sight(0), 0);
    runner.mend(0, 1.0, 1);
    runner.observe(&tick(34.01));
    runner.observe(&tick(34.013));
    assert_eq!(runner.current_step(), Some(1));
    runner
}

#[test]
fn it_is_written_as_it_is_read() {
    let scenario = Scenario::parse(SQUARE).unwrap();
    assert_eq!(Scenario::parse(&scenario.to_text()).unwrap(), scenario);
    let named: Vec<&str> = scenario.items_named().into_iter().collect();
    assert_eq!(named, ["key", "wrench"]);
    assert_eq!(scenario.routes().len(), 4);
    Scenario::from_player(SQUARE).unwrap();
}

#[test]
fn what_makes_no_sense_is_refused() {
    let but = |from: &str, to: &str| {
        assert!(SQUARE.contains(from), "{from}");
        Scenario::parse(&SQUARE.replace(from, to))
            .unwrap_err()
            .reason
    };
    assert!(but("team blue | Blue\n", "").contains("blue"));
    assert!(but("step tasks |", "step tasks 4 |").contains("fewer tasks"));
    assert!(but("step tasks |", "step wait 5 |").contains("no `step tasks`"));
    assert!(but("repair pump", "repair fence").contains("object fence"));
    assert!(but("object booth", "object pump").contains("two called"));
    assert!(but("task photo arch", "task talk rosa").contains("cannot be a talk"));
    let far = SQUARE.replace("sight arch 34.011", "sight arch 36.011");
    assert!(Scenario::from_player(&far).unwrap_err().contains("too far"));
}

#[test]
fn friends_share_the_tasks_out_and_score_for_their_teams() {
    let mut runner = square();
    assert!(runner.observe(&tick(34.01)).is_empty());
    // Everybody is told of another.
    assert_eq!(
        runner.told_to(0, 34.01, -118.5),
        "See to the square. 0 of 3 done. Take a picture of the arch. (110 m north)  Red: 0  \
         Blue: 0"
    );
    assert!(
        runner
            .told_to(1, 34.0112, -118.5)
            .contains("Mend the pump.")
    );
    assert_eq!(runner.marker_for(1), Some((34.0112, -118.5)));
    // The gate is not there to open yet.
    assert!(
        !runner
            .asked()
            .iter()
            .any(|it| matches!(it, Goal::Reach { .. }))
    );
    assert!(runner.observe(&tick(34.013)).is_empty());
    runner.mend(0, 0.5, 1);
    assert!(runner.observe(&tick(34.01)).is_empty());
    runner.mend(0, 0.6, 1);
    let events = runner.observe(&tick(34.01));
    let scored = ScenarioEvent::Does(Effect::Score(2));
    let noted = ScenarioEvent::Does(Effect::Mark("mended".to_owned()));
    assert_eq!(
        events,
        [ScenarioEvent::By(1), scored, noted, ScenarioEvent::By(0)]
    );
    assert_eq!(runner.scores(), [0, 2]);
    assert!((runner.progress() - 1.0 / 3.0).abs() < 1e-9);
    // What was done stays done when something goes wrong.
    runner.fail("Once more.");
    assert_eq!(runner.scores(), [0, 2]);
    assert!((runner.whole(0) - 1.0).abs() < 1e-9);
    runner.picture(Subject::Sight(0), 0);
    runner.observe(&tick(34.01));
    assert_eq!(runner.scores(), [1, 2]);
    assert_eq!(runner.tasks().iter().filter(|(_, done)| *done).count(), 2);
    let events = runner.observe(&tick(34.013));
    assert!(events.contains(&ScenarioEvent::StepDone(0)), "{events:?}");
}

#[test]
fn each_keeps_their_task_when_somebody_goes_or_comes() {
    let mut runner = square();
    runner.see_friends(vec![tick(34.0112), tick(34.013)], vec![0, 1, 0]);
    runner.observe(&tick(34.01));
    runner.take_another_task(2);
    let told = |runner: &Runner, who| runner.told_to(who, 34.01, -118.5);
    assert!(told(&runner, 0).contains("Take a picture"));
    assert!(told(&runner, 1).contains("Mend the pump"));
    // Whoever began it leaves, so that the one who mends is counted first, and another comes.
    runner.count_anew(&[Some(1), None]);
    runner.see_friends(vec![tick(34.012)], vec![1, 0]);
    runner.observe(&tick(34.0112));
    assert!(told(&runner, 0).contains("Mend the pump"));
    assert!(told(&runner, 1).contains("Take a picture"));
}

#[test]
fn a_picture_counts_only_as_it_is_taken() {
    let mut runner = square();
    runner.picture(Subject::Object(1), 0);
    runner.observe(&tick(34.01));
    assert_eq!(runner.tasks().iter().filter(|(_, done)| *done).count(), 0);
}

#[test]
fn an_object_is_kept_whole_for_a_time_or_until_those_after_it_give_up() {
    let mut runner = with_tasks_done();
    runner.damage(1, 0.4);
    runner.observe(&tick(34.01));
    assert!(runner.told(34.01, -118.5).contains("60% whole"));
    for _ in 0..19 {
        runner.observe(&tick(34.01));
    }
    assert_eq!(runner.current_step(), Some(2));
    // It is broken: the step says what comes of it.
    let mut runner = with_tasks_done();
    runner.damage(1, 1.0);
    assert!(
        runner
            .observe(&tick(34.01))
            .contains(&ScenarioEvent::Ended(0))
    );
    // Without that, it goes wrong.
    let text = SQUARE
        .replace("way lost ruined booth\n", "")
        .replace("end lost | The booth is gone.\n", "");
    let text = text.replace("do give key 1\n", "do give key 1\ndo raid vin booth\n");
    let mut runner = Runner::new(Scenario::parse(&text).unwrap());
    runner.picture(Subject::Sight(0), 0);
    runner.mend(0, 1.0, 0);
    runner.observe(&tick(34.01));
    runner.observe(&tick(34.013));
    assert_eq!(runner.raids(1), Some(1));
    runner.damage(1, 1.0);
    let wrong = ScenarioEvent::Failed("It is broken: the booth.".to_owned());
    assert_eq!(runner.observe(&tick(34.01)), [wrong]);
    assert!((runner.whole(1) - 1.0).abs() < 1e-9);
    runner.rout(1);
    assert_eq!(runner.raids(1), None);
    runner.observe(&tick(34.01));
    assert_eq!(runner.current_step(), Some(2));
}

#[test]
fn cars_through_the_junction_count_and_who_is_followed_notices_after_a_while() {
    let mut runner = with_tasks_done();
    for _ in 0..20 {
        runner.observe(&tick(34.01));
    }
    runner.directed((34.03, -118.5), 50, 0);
    runner.observe(&tick(34.01));
    runner.directed((34.0117, -118.5), 9, 0);
    runner.observe(&tick(34.01));
    assert!(runner.told(34.01, -118.5).contains("9 of 10 cars"));
    runner.directed((34.0117, -118.5), 1, 0);
    runner.observe(&tick(34.01));
    assert_eq!(runner.current_step(), Some(3));
    let know = |sees: bool| {
        let rosa = KnownMember {
            at: Some((34.0101, -118.5)),
            goes: true,
            sees,
            ..KnownMember::default()
        };
        Known {
            cast: vec![rosa, KnownMember::default()],
            ..Known::default()
        }
    };
    runner.know(know(true));
    runner.observe(&tick(34.01));
    runner.observe(&tick(34.01));
    assert!(
        (runner.told(34.01, -118.5)).contains("Careful: Rosa Delgado is looking your way."),
        "{}",
        runner.told(34.01, -118.5)
    );
    runner.know(know(false));
    for _ in 0..3 {
        runner.observe(&tick(34.01));
    }
    runner.know(know(true));
    let mut events = Vec::new();
    for _ in 0..3 {
        events.extend(runner.observe(&tick(34.01)));
    }
    assert!(events.contains(&ScenarioEvent::Failed("Rosa saw you.".to_owned())));
    runner.know(know(false));
    let mut there = know(false);
    there.cast[0].at = Some((34.02, -118.5));
    runner.know(there);
    runner.observe(&tick(34.01));
    // Blue scored two, and red one.
    assert!(
        runner
            .observe(&tick(34.01))
            .contains(&ScenarioEvent::Ended(2))
    );
}

#[test]
fn what_was_done_is_kept_in_words() {
    let mut runner = square();
    runner.mend(0, 1.0, 1);
    runner.observe(&tick(34.01));
    let now = runner.now();
    assert!(!now.tasks.is_empty());
    let kept = Checkpoint::from_kept(now.step, now.kept_words(), now.taken.clone());
    assert_eq!(kept, now);
    let mut again = square();
    again.go_on_from(kept);
    assert_eq!(again.scores(), [0, 2]);
    assert!((again.whole(0) - 1.0).abs() < 1e-9);
}

#[test]
fn a_draft_has_sights_objects_tasks_and_teams() {
    let at = |latitude_deg: f64| Spot {
        latitude_deg,
        longitude_deg: -118.5,
        heading_deg: 0.0,
        height_m: None,
    };
    let mut draft = MissionDraft::new("The square", "Ann", at(34.0).start());
    let vin = draft.add_person("Vin", at(34.0005)).unwrap();
    let first = draft.add_sight("the arch", at(34.001)).unwrap();
    let sight = draft.add_sight("the fountain", at(34.0012)).unwrap();
    let pump = draft
        .add_object("the pump", "water-pump", at(34.002))
        .unwrap();
    draft.toggle_broken(pump);
    draft.mend_with(pump, Some("wrench"));
    draft.toggle_teams().unwrap();
    let scene = draft.add_scene(Goal::Tasks(0.0), "").unwrap();
    assert!(draft.problem().is_some(), "it has no tasks yet");
    let photo = Goal::Photo(Subject::Sight(sight));
    let task = draft.add_task(scene, photo, "").unwrap();
    draft.add_task(scene, Goal::Repair(pump), "").unwrap();
    assert_eq!(
        draft.tasks(scene)[task].text,
        "Take a picture of the fountain."
    );
    draft
        .add_effect(Part::Task(scene, task), Effect::Score(1))
        .unwrap();
    draft
        .add_effect(Part::Task(scene, 1), Effect::Raid(vin, pump))
        .unwrap();
    assert_eq!(draft.problem(), None);
    // What is about one that is gone goes on being about the same.
    draft.drop_sight(first).unwrap();
    assert_eq!(
        draft.goal(Part::Task(scene, task)).unwrap().0,
        Goal::Photo(Subject::Sight(0))
    );
    assert!(draft.drop_sight(0).is_err());
    assert!(draft.drop_object(pump).is_err());
    draft.rename_sight(0, "the well");
    assert_eq!(draft.tasks(scene)[task].text, "Take a picture of the well.");
    let read = MissionDraft::read(&draft.scenario().to_text()).unwrap();
    assert_eq!(read.scenario(), draft.scenario());
    draft.drop_task(scene, 1);
    draft.drop_object(pump).unwrap();
    draft.toggle_teams().unwrap();
    assert!(draft.effects(Part::Task(scene, task)).is_empty());
    assert_eq!(draft.problem(), None);
}
