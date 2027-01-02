use super::*;
use crate::{Activity, Happening, Leaves, Runner, ScenarioEvent};
use ow_weather::WeatherKind;

fn spot(north_m: f64) -> Spot {
    Spot {
        latitude_deg: 34.01 + north_m / 111_195.0,
        longitude_deg: -118.5,
        heading_deg: 0.0,
        height_m: Some(12.0),
    }
}

/// Ann asks for a parcel that lies up the road.
fn parcel() -> MissionDraft {
    let mut draft = MissionDraft::new("The parcel", "Cy", spot(0.0).start());
    let ann = draft.add_person("Ann Ray", spot(5.0)).unwrap();
    let parcel = draft
        .add_thing("the parcel", Some("parcel"), spot(90.0))
        .unwrap();
    draft.add_scene(Goal::Talk(ann), "").unwrap();
    draft.add_scene(Goal::Take(parcel), "").unwrap();
    draft.add_scene(Goal::Talk(ann), "").unwrap();
    draft
}

fn check(draft: &MissionDraft) {
    assert_eq!(draft.problem(), None);
    let scenario = draft.scenario();
    let read = Scenario::from_player(&scenario.to_text()).unwrap();
    assert_eq!(read, scenario);
    assert_eq!(MissionDraft::of(&read).unwrap().scenario(), scenario);
}

#[test]
fn people_things_and_scenes_make_a_mission_a_server_takes() {
    let mut draft = MissionDraft::new("  ", "Cy", spot(0.0).start());
    draft.rename("The parcel");
    assert!(
        draft
            .problem()
            .unwrap()
            .starts_with("There is no scene yet")
    );
    // What is not finished is kept all the same.
    let kept = draft.scenario().to_text();
    assert_eq!(
        MissionDraft::read(&kept).unwrap().scenario(),
        draft.scenario()
    );
    let draft = parcel();
    check(&draft);
    let texts: Vec<&str> = draft.scenes().iter().map(|it| it.text.as_str()).collect();
    assert_eq!(
        texts,
        [
            "Talk to Ann Ray.",
            "Pick up the parcel.",
            "Talk to Ann Ray."
        ]
    );
    // The last scene leads to the end, and the first may be turned down.
    let routes = draft.scenario().routes();
    let way = [
        (0, Leaves::Answer(0)),
        (1, Leaves::Done),
        (2, Leaves::Answer(0)),
    ];
    assert_eq!(routes[&0], way);
}

#[test]
fn a_scene_put_in_after_the_last_comes_before_the_end() {
    let text = parcel().scenario().to_text();
    let mut draft = MissionDraft::read(&text).unwrap();
    draft.add_scene(spot(200.0).reach(true), "").unwrap();
    check(&draft);
    assert_eq!(draft.scenario().routes()[&0].len(), 4);
}

#[test]
fn what_leads_to_a_scene_follows_it_about() {
    let mut draft = parcel();
    let wait = draft.add_scene(Goal::Wait(10.0), "").unwrap();
    let late = draft.add_failure("Too late.").unwrap();
    draft.lead(Part::Answer(0, 0), Some(Next::Step(2)));
    let way = draft.add_way(0, Goal::Wait(60.0), "").unwrap();
    assert_eq!(draft.next(Part::Way(0, way)), Some(Next::Fail(late)));
    let first = draft.add_when(Goal::Wait(5.0), "", Effect::Tell("Hm.".to_owned()));
    draft.lead(Part::When(first.unwrap()), Some(Next::Step(wait)));
    assert_eq!(draft.move_scene(2, false), 1);
    assert_eq!(draft.next(Part::Answer(0, 0)), Some(Next::Step(1)));
    draft.drop_scene(1);
    assert_eq!(draft.next(Part::Answer(0, 0)), None, "on to the next");
    assert_eq!(draft.next(Part::When(0)), Some(Next::Step(2)));
    check(&draft);
    draft.drop_failure(late);
    assert!(draft.scenes()[0].ways.is_empty());
    let other = draft.add_ending("You gave up.").unwrap();
    assert_eq!(
        draft.problem().as_deref(),
        Some("Nothing leads to ending 2")
    );
    let way = draft.add_way(1, Goal::Wait(60.0), "").unwrap();
    draft.lead(Part::Way(1, way), Some(Next::End(other)));
    check(&draft);
    draft.drop_ending(0).unwrap();
    assert_eq!(draft.next(Part::Way(1, way)), Some(Next::End(0)));
    assert!(draft.drop_ending(0).is_err());
}

#[test]
fn nobody_goes_whom_a_scene_is_about() {
    let mut draft = parcel();
    let bo = draft.add_person("Bo", spot(40.0)).unwrap();
    let ann = draft.add_person("Ann Ray", spot(45.0)).unwrap();
    assert_eq!(draft.people()[ann].id, "ann-ray-2");
    draft
        .add_effect(Part::Answer(0, 0), Effect::Come(bo))
        .unwrap();
    draft
        .add_effect(Part::Answer(0, 0), Effect::Follow(ann))
        .unwrap();
    draft.add_way(1, Goal::Harm(bo), "").unwrap();
    assert!(draft.drop_person(0).is_err() && draft.drop_thing(0).is_err());
    assert!(draft.toggle_later(0).is_err());
    draft.toggle_later(bo).unwrap();
    draft.drop_person(bo).unwrap();
    assert_eq!(draft.effects(Part::Answer(0, 0)), [Effect::Follow(1)]);
    assert!(draft.scenes()[1].ways.is_empty());
    draft.rename_person(0, "Ada");
    assert_eq!(draft.scenes()[2].text, "Talk to Ada.");
    draft.say_scene(2, "Bring it back.");
    draft.rename_person(0, "Eve");
    assert_eq!(draft.scenes()[2].text, "Bring it back.");
    check(&draft);
}

#[test]
fn a_talk_always_has_an_answer_for_everybody() {
    let mut draft = parcel();
    let part = Part::Answer(2, 0);
    assert!(draft.add_need(part, Need::Money(500)).is_err());
    assert!(draft.drop_answer(2, 0).is_err());
    let more = draft.add_answer(2, "Here, and keep the change.").unwrap();
    draft
        .add_need(Part::Answer(2, more), Need::Money(500))
        .unwrap();
    assert!(draft.drop_answer(2, 0).is_err());
    draft
        .add_effect(Part::Answer(2, more), Effect::Pay(-500))
        .unwrap();
    assert!(draft.step_effect(Part::Answer(2, more), 0, true));
    assert_eq!(draft.effects(Part::Answer(2, more)), [Effect::Pay(-1_000)]);
    for line in 0..9 {
        let is_full = draft.talk(2).unwrap().says.len() == 6;
        assert_eq!(draft.add_line(2, &format!("Line {line}")).is_err(), is_full);
    }
    draft.set_line(2, 5, "");
    assert_eq!(draft.talk(2).unwrap().says.len(), 5);
    check(&draft);
}

#[test]
fn how_much_goes_up_and_down_between_its_ends() {
    let mut draft = parcel();
    let when = draft
        .add_when(Goal::Wait(60.0), "", Effect::Happen(Happening::Quake(6.0)))
        .unwrap();
    assert!(draft.step_goal(Part::When(when), true));
    assert_eq!(draft.goal(Part::When(when)), Some((Goal::Wait(75.0), "")));
    for _ in 0..20 {
        draft.step_effect(Part::When(when), 0, true);
    }
    assert_eq!(
        draft.effects(Part::When(when)),
        [Effect::Happen(Happening::Quake(8.0))]
    );
    let first = draft
        .add_when(Goal::Wait(1.0), "", Effect::Hour(23.5))
        .unwrap();
    draft.step_effect(Part::When(first), 0, true);
    assert_eq!(draft.effects(Part::When(first)), [Effect::Hour(0.5)]);
    assert_eq!(draft.timeline(), [first, when]);
    assert!(!draft.step_goal(Part::Scene(1), true));
    check(&draft);
}

#[test]
fn it_is_tried_from_a_scene_on() {
    let draft = parcel();
    let scenario = draft.from_scene(2, spot(50.0).start());
    let read = Scenario::from_player(&scenario.to_text()).unwrap();
    let mut runner = Runner::new(read);
    assert_eq!(runner.current_step(), Some(2));
    assert_eq!(runner.answer(0).last(), Some(&ScenarioEvent::Ended(0)));
}

/// A player who walks, drives and talks, a second at a time.
struct Walk {
    trace: Trace,
    at_s: f64,
    north_m: f64,
    vehicle: Option<PropKind>,
    weather: WeatherKind,
    power_on: bool,
    sea_m: f64,
}

impl Walk {
    fn go(&mut self, to_m: f64, seconds: u32, talks_to: Option<&str>) {
        let from_m = self.north_m;
        for second in 1..=seconds {
            self.at_s += 1.0;
            self.north_m = from_m + (to_m - from_m) * f64::from(second) / f64::from(seconds);
            self.trace.see(&TraceSample {
                at_s: self.at_s,
                spot: spot(self.north_m),
                activity: self.vehicle.map_or(Activity::OnFoot, |_| Activity::Driving),
                vehicle: self.vehicle,
                weather: self.weather,
                hour: 17.0,
                power_on: self.power_on,
                shaking_m_s: 0.0,
                sea_m: self.sea_m,
                talks_to,
            });
        }
    }
}

#[test]
fn free_play_becomes_a_mission() {
    let mut walk = Walk {
        trace: Trace::new(),
        at_s: 0.0,
        north_m: 0.0,
        vehicle: None,
        weather: WeatherKind::Clear,
        power_on: true,
        sea_m: 0.0,
    };
    assert!(walk.trace.draft("x", "Cy").is_err());
    walk.go(0.0, 5, None);
    assert!(walk.trace.draft("x", "Cy").is_err(), "nothing was done");
    walk.go(60.0, 30, None);
    walk.go(60.0, 12, None);
    walk.go(62.0, 3, Some("Ann Ray"));
    walk.vehicle = Some(PropKind::Car);
    walk.weather = WeatherKind::Rain;
    walk.go(1_200.0, 80, None);
    walk.power_on = false;
    walk.sea_m = 2.0;
    walk.go(1_210.0, 20, None);
    (walk.power_on, walk.sea_m) = (true, 0.0);
    walk.vehicle = None;
    walk.go(1_300.0, 50, None);
    let draft = walk.trace.draft("My afternoon", "Cy").unwrap();
    check(&draft);
    let words: Vec<&str> = draft.scenes().iter().map(|it| it.text.as_str()).collect();
    let expected = [
        "Go where the marker is.",
        "Talk to Ann Ray.",
        "Get in the car.",
        "Go where the marker is.",
        "Go where the marker is.",
        "Get out.",
        "Go where the marker is.",
    ];
    assert_eq!(words, expected);
    assert_eq!(draft.vehicles().len(), 1);
    let sky: Vec<Effect> = (draft.timeline().into_iter())
        .flat_map(|when| draft.effects(Part::When(when)).to_vec())
        .collect();
    assert_eq!(
        sky,
        [
            Effect::Hour(17.0),
            Effect::Weather(Some(WeatherKind::Clear)),
            Effect::Weather(Some(WeatherKind::Rain)),
            Effect::Happen(Happening::Surge(2.0)),
            Effect::Happen(Happening::PowerCut(20.0)),
        ]
    );
}
