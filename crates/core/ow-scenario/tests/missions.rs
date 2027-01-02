#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
//! Missions: read from text, looked over and followed to their endings.

use ow_scenario::{
    Activity, Checkpoint, Effect, Goal, Known, KnownMember, Leaves, Need, Observation, Past,
    Runner, Scenario, ScenarioEvent,
};

const RING: &str = "scenario ring\ntitle The ring\n\
    cast rosa 34 -118 90 | Rosa Delgado\n\
    cast vern 34.001 -118 0 later on 12.5 | Vern Maddock\n\
    thing ring 34.002 -118 | the ring\n\
    hail Excuse me!\n\
    step talk rosa | Talk to Rosa.\n\
    say I lost my ring. Would you look for it?\n\
    answer I will find it.\ndo come vern\ndo mark kind\n\
    answer What is it worth to you?\ndo mark greedy\n\
    answer Not today.\nthen leave\n\
    stage search\nstep take ring | Look for the ring.\nway late wait 60\n\
    stage found\nstep talk rosa | Take the ring back to Rosa.\n\
    say You found it!\n\
    answer Here you are.\nneed no greedy\ndo thank rosa\nthen returned\n\
    answer Forty dollars.\nneed mark greedy\nthen paid\n\
    answer I will think about it.\nthen found\n\
    way sold near vern 5 2\ndo wrong rosa\n\
    fail late | The tide took it.\n\
    end returned | Rosa has her ring.\ndo pay 1000\n\
    end paid | A deal is a deal.\ndo pay 4000\n\
    end sold | Vern has it now.\ndo pay 9000\ndo dance vern\n";

fn ring() -> Scenario {
    Scenario::parse(RING).unwrap()
}

fn tick(latitude_deg: f64) -> Observation {
    Observation {
        dt_seconds: 0.5,
        activity: Activity::OnFoot,
        latitude_deg,
        longitude_deg: -118.0,
        ..Observation::default()
    }
}

fn known(vern: Option<(f64, f64)>) -> Known {
    let rosa = KnownMember {
        at: Some((34.0, -118.0)),
        ..KnownMember::default()
    };
    Known {
        cast: vec![
            rosa,
            KnownMember {
                at: vern,
                ..KnownMember::default()
            },
        ],
        ..Known::default()
    }
}

#[test]
fn a_mission_written_out_reads_back_the_same() {
    let ring = ring();
    assert!(ring.is_mission());
    assert_eq!(ring.offered_by(), Some(0));
    assert_eq!(Scenario::parse(&ring.to_text()).unwrap(), ring);
    let vern = &ring.plot.cast[1];
    assert!(vern.later && vern.deck_m == Some(12.5));
}

#[test]
fn each_ending_has_a_way_to_it_that_heeds_what_was_said() {
    let ring = ring();
    let routes = ring.routes();
    assert_eq!(routes.len(), 3);
    assert_eq!(
        routes[&0],
        [
            (0, Leaves::Answer(0)),
            (1, Leaves::Done),
            (2, Leaves::Answer(0))
        ]
    );
    assert_eq!(
        routes[&1],
        [
            (0, Leaves::Answer(1)),
            (1, Leaves::Done),
            (2, Leaves::Answer(1))
        ]
    );
    assert_eq!(routes[&2][2], (2, Leaves::Way(0)));
}

#[test]
fn what_was_answered_decides_what_can_be_answered_later() {
    let mut runner = Runner::new(ring());
    runner.know(known(None));
    let events = runner.answer(1);
    assert_eq!(events[0], ScenarioEvent::StepDone(0));
    assert_eq!(
        events[1],
        ScenarioEvent::Does(Effect::Mark("greedy".into()))
    );
    assert_eq!(runner.thing(0), (false, true));
    runner.pick_up(0, 0);
    assert_eq!(runner.observe(&tick(34.002)), [ScenarioEvent::StepDone(1)]);
    let spoken = runner.talk().unwrap();
    assert_eq!((spoken.member, spoken.answers), (0, vec![1, 2]));
    assert_eq!(spoken.says, ["You found it!"]);
    assert!(runner.answer(0).is_empty(), "it needs what was not said");
    let events = runner.answer(1);
    assert_eq!(
        events[1..],
        [
            ScenarioEvent::Does(Effect::Pay(4000)),
            ScenarioEvent::Ended(1)
        ]
    );
    assert!(runner.is_finished());
    assert_eq!(runner.told(34.0, -118.0), "A deal is a deal.");
}

#[test]
fn a_mission_dropped_says_so() {
    let mut runner = Runner::new(ring());
    assert_eq!(runner.answer(2)[1], ScenarioEvent::Left);
}

#[test]
fn what_goes_wrong_goes_on_from_the_checkpoint() {
    let mut runner = Runner::new(ring());
    runner.know(known(None));
    runner.answer(0);
    let events: Vec<_> = (0..120).flat_map(|_| runner.observe(&tick(34.0))).collect();
    let late = ScenarioEvent::Failed("The tide took it.".into());
    assert_eq!(events, [ScenarioEvent::StepDone(1), late]);
    assert_eq!(runner.current_step(), Some(1));
    assert!(
        runner
            .told(34.0, -118.0)
            .starts_with("The tide took it. Look")
    );
    // Another minute is there.
    assert!(runner.observe(&tick(34.0)).is_empty());
    runner.pick_up(0, 0);
    runner.observe(&tick(34.0));
    let mut harmed = known(None);
    harmed.cast[0].harmed = true;
    runner.know(harmed);
    let hurt = ScenarioEvent::Failed("You hurt Rosa Delgado.".into());
    assert_eq!(runner.observe(&tick(34.0)), [hurt]);
    assert_eq!(runner.current_step(), Some(2));
    assert_eq!(runner.observe(&tick(34.0)), []);
    let kept = runner.checkpoint().clone();
    assert!(kept.marks.contains("kind") && kept.taken.contains(&0));
    let mut another_day = Runner::new(ring());
    another_day.go_on_from(kept);
    assert_eq!(another_day.current_step(), Some(2));
    another_day.go_on_from(Checkpoint {
        step: 90,
        ..Checkpoint::default()
    });
    assert_eq!(another_day.current_step(), Some(0));
}

#[test]
fn a_way_is_taken_by_what_the_player_does() {
    let mut runner = Runner::new(ring());
    runner.answer(0);
    runner.pick_up(0, 0);
    runner.know(known(Some((34.001, -118.0))));
    runner.observe(&tick(34.0));
    for _ in 0..3 {
        assert!(runner.observe(&tick(34.001)).is_empty());
    }
    // Whoever walks off has to stand there anew.
    assert!(runner.observe(&tick(34.0)).is_empty());
    let events: Vec<_> = (0..4).flat_map(|_| runner.observe(&tick(34.001))).collect();
    assert_eq!(events.last(), Some(&ScenarioEvent::Ended(2)));
    assert!(events.contains(&ScenarioEvent::Does(Effect::Wrong(0))));
}

#[test]
fn somebody_who_is_followed_is_not_given_away() {
    let text = "scenario tail\ncast gil 34 -118 0 | Gil\nstep talk gil | Talk.\nsay Bye.\n\
                answer Bye.\ndo send gil 34.01 -118\nstep arrive gil 34.01 -118 5 | Follow him.\n\
                way seen near gil 6 1\nway lost far gil 80\nfail seen | He saw you.\n\
                fail lost | You lost him.\nend there | So that is where he goes.\n";
    // The last step has nowhere to go on to.
    let error = Scenario::parse(text).unwrap_err();
    assert!(error.reason.contains("leads nowhere"), "{error}");
    let text = text.replace("way seen", "then there\nway seen");
    let mut runner = Runner::new(Scenario::parse(&text).unwrap());
    runner.answer(0);
    let gil = |latitude_deg, goes| Known {
        cast: vec![KnownMember {
            at: Some((latitude_deg, -118.0)),
            goes,
            ..KnownMember::default()
        }],
        ..Known::default()
    };
    runner.know(gil(34.0002, true));
    assert!(runner.observe(&tick(34.0)).is_empty());
    // Among others in a street nobody knows who it is but for the marker.
    assert_eq!(runner.marker(), Some((34.0002, -118.0)));
    assert_eq!(runner.told(34.0, -118.0), "Follow him. (22 m north)");
    runner.know(gil(34.0008, true));
    let lost = ScenarioEvent::Failed("You lost him.".into());
    assert_eq!(runner.observe(&tick(34.0)).last(), Some(&lost));
    runner.know(gil(34.01, false));
    let events = runner.observe(&tick(34.0095));
    assert_eq!(events.last(), Some(&ScenarioEvent::Ended(0)));
}

#[test]
fn mistakes_in_a_mission_are_told() {
    let but = |from: &str, to: &str| {
        assert!(RING.contains(from), "{from}");
        let error = Scenario::parse(&RING.replacen(from, to, 1)).unwrap_err();
        (error.line, error.reason)
    };
    let line = |from: &str, to: &str| but(from, to).0;
    assert_eq!(line("step talk rosa", "step talk rose"), 7);
    assert_eq!(line("step take ring", "step take rings"), 17);
    assert_eq!(line("then leave", "then away"), 15);
    assert_eq!(line("do mark kind", "do march kind"), 11);
    assert_eq!(line("need no greedy", "need not greedy"), 23);
    assert_eq!(line("cast vern", "cast rosa"), 4);
    assert_eq!(line("way late wait 60", "way late talk rosa"), 18);
    assert_eq!(line("hail Excuse me!", "say Excuse me!"), 6);
    let reason = |from: &str, to: &str| but(from, to).1;
    assert!(reason("then paid", "then returned").contains("nothing leads to \"paid\""));
    assert!(reason("way late wait 60\n", "").contains("\"late\""));
    assert!(reason("90 | Rosa", "90 later | Rosa").contains("from the start"));
    assert!(reason("hail", "limit 30\nhail").contains("no limit"));
    assert!(reason("stage found\n", "stage search\n").contains("two stages"));
    let never = reason("need no greedy", "need mark nothing");
    assert!(never.contains("\"returned\""), "{never}");
    let plain = "scenario a\ncast rosa 34 -118 90 | Rosa\nstep wait 1 | Wait.";
    assert!(Scenario::parse(plain).unwrap_err().reason.contains("`end`"));
    assert!(Scenario::from_player(RING).unwrap_err().contains("begins"));
    assert_eq!(ring().steps[1].goal, Goal::Take(0));
}

#[test]
fn a_step_that_the_time_ends_tells_how_long_there_is() {
    let mut runner = Runner::new(ring());
    runner.know(known(None));
    assert_eq!(runner.left_s(), None);
    runner.resume(Some(1), 0.0, 0.0);
    assert!(runner.told(34.0, -118.0).ends_with("1:00 left"));
    for _ in 0..21 {
        runner.observe(&tick(34.0));
    }
    assert_eq!(runner.left_s(), Some(49.5));
    assert!(runner.told(34.0, -118.0).ends_with("0:50 left"));
}

#[test]
fn a_thing_may_look_like_an_item() {
    let text = RING.replace("34.002 -118 |", "34.002 -118 like first-aid-kit on 12.5 |");
    let scenario = Scenario::parse(&text).unwrap();
    let thing = &scenario.plot.things[0];
    assert_eq!(thing.like.as_deref(), Some("first-aid-kit"));
    assert_eq!(thing.deck_m, Some(12.5));
    assert!(scenario.items_named().contains("first-aid-kit"));
    assert_eq!(Scenario::parse(&scenario.to_text()).unwrap(), scenario);
    assert!(Scenario::parse(&RING.replace("34.002 -118 |", "34.002 -118 like |")).is_err());
}

/// The ring with a sky of its own: clouds at once, a storm and a shock after half a minute, and
/// the police if anybody hurts Rosa.
fn stormy() -> Scenario {
    let whens = "start 34 -118 90\nwhen wait 1\ndo weather overcast\ndo hour 18.5\n\
                 when wait 30\nneed mark kind\ndo weather a storm\ndo event quake 6.5\n\
                 do tell The ground is shaking!\ndo mark shaken\n\
                 when harm rosa\nthen caught\nhail";
    let text = RING.replacen("hail", whens, 1);
    let text = text.replacen("fail late", "fail caught | They saw you.\nfail late", 1);
    Scenario::parse(&text).unwrap()
}

#[test]
fn what_goes_on_meanwhile_reads_back_as_it_was_written() {
    let stormy = stormy();
    assert_eq!(stormy.plot.whens.len(), 3);
    assert_eq!(Scenario::parse(&stormy.to_text()).unwrap(), stormy);
    for (from, to) in [
        ("do weather a storm", "do weather frogs"),
        ("do event quake 6.5", "do event quake 11"),
        ("do hour 18.5", "do hour 24"),
        ("do event quake 6.5", "do event circus"),
        ("when wait 30", "when talk rosa"),
        ("need mark kind", "need money 5"),
        ("do weather overcast\ndo hour 18.5\n", ""),
    ] {
        let text = stormy.to_text();
        assert!(text.contains(from), "{from}");
        assert!(
            Scenario::parse(&text.replacen(from, to, 1)).is_err(),
            "{to}"
        );
    }
}

#[test]
fn things_come_about_by_the_clock_and_once() {
    let mut runner = Runner::new(stormy());
    runner.know(known(None));
    let does = |events: &[ScenarioEvent]| -> usize {
        let does = events.iter();
        does.filter(|event| matches!(event, ScenarioEvent::Does(_)))
            .count()
    };
    assert_eq!(does(&runner.observe(&tick(34.0))), 0);
    assert_eq!(does(&runner.observe(&tick(34.0))), 2);
    assert_eq!(does(&runner.observe(&tick(34.0))), 0);
    // Whoever is kind is come to by the storm, and what it notes goes for later answers.
    runner.answer(0);
    let kept = runner.checkpoint().clone();
    assert!((kept.on_for_s - 1.5).abs() < 1e-9 && kept.come_about.len() == 1);
    let words = kept.kept_words();
    assert_eq!(words, ["kind", "when:0", "for:1.5"]);
    assert_eq!(
        Checkpoint::from_kept(kept.step, words, kept.taken.clone()),
        kept
    );
    let count: usize = (0..58).map(|_| does(&runner.observe(&tick(34.0)))).sum();
    assert_eq!(count, 4);
    assert!(runner.now().marks.contains("shaken"));
    // What went wrong turns the clock back, and the storm comes again.
    let mut harmed = known(None);
    harmed.cast[0].harmed = true;
    runner.know(harmed);
    let events = runner.observe(&tick(34.0));
    assert_eq!(
        events.last(),
        Some(&ScenarioEvent::Failed("They saw you.".to_owned()))
    );
    assert!((runner.clock_s() - 1.5).abs() < 1e-9);
    runner.know(known(None));
    let count: usize = (0..58).map(|_| does(&runner.observe(&tick(34.0)))).sum();
    assert_eq!(count, 4);
}

#[test]
fn a_mission_is_taken_up_at_a_later_stage() {
    let text = ring()
        .to_text()
        .replacen("hail", "start 34 -118 90\nfrom found\nhail", 1);
    let mut runner = Runner::new(Scenario::parse(&text).unwrap());
    assert_eq!(runner.current_step(), Some(2));
    // The shortest way there is the kind one, and the ring was found on it.
    assert!(runner.now().marks.contains("kind") && runner.thing(0).0);
    assert!(runner.caught_up().contains(&Effect::Come(1)));
    runner.know(known(None));
    assert_eq!(runner.answer(0).last(), Some(&ScenarioEvent::Ended(0)));
}

#[test]
fn a_server_leaves_out_what_is_everybodys() {
    let mut mission = stormy();
    assert_eq!(mission.clone().leave_out(true, true), (false, false));
    assert_eq!(mission.leave_out(false, false), (true, true));
    assert_eq!(
        mission.plot.whens.len(),
        2,
        "the clouds are gone altogether"
    );
    let text = mission.to_text();
    assert!(!text.contains("do pay") && !text.contains("do event") && text.contains("do tell"));
    Scenario::from_player(&text).unwrap();
}

/// A mission that goes on from [`RING`].
const TAIL: &str = "scenario tail\ntitle The tail\nstory rings\n\
    after ring/returned ring/paid\n\
    supposing ring/greedy\n\
    cast rosa 34 -118 90 | Rosa Delgado\n\
    cast vern 34.001 -118 0 | Vern Maddock\n\
    step call rosa | Answer your phone.\n\
    say It is Rosa. Somebody follows me!\n\
    say You were kind to me.\nneed done ring/kind\nneed not-done ring/greedy\n\
    answer Where are you?\ndo message rosa By the carousel. Hurry!\n\
    answer I will wait for my forty dollars.\nneed done ring/greedy\nthen unpaid\n\
    answer Not now.\nthen leave\n\
    step arrive rosa 34.01 -118 20 | See her home.\nthen home\n\
    way bought near vern 5 2\nneed done ring/greedy\ndo mark bought\n\
    end home | She is home.\ndo mark safe\n\
    end bought | Vern knows what you cost.\n\
    end unpaid | She rings off.\n";

#[test]
fn a_mission_goes_on_from_an_earlier_one() {
    let tail = Scenario::parse(TAIL).unwrap();
    assert_eq!(Scenario::parse(&tail.to_text()).unwrap(), tail);
    assert!(tail.is_offered_by_phone() && !ring().is_offered_by_phone());
    assert_eq!(
        ow_scenario::story_problems(&[ring(), tail.clone()]),
        [""; 0]
    );

    // How the first went is what the second asks about.
    let mut first = Runner::new(ring());
    first.know(known(None));
    first.answer(0);
    assert!(first.went().is_none(), "it is not over");
    first.pick_up(0, 0);
    first.observe(&tick(34.002));
    first.answer(0);
    let mut past = Past::default();
    assert!(!tail.may_follow(&past));
    past.went("ring", first.went().unwrap());
    assert!(past.holds("ring/returned") && past.holds("ring/kind"));
    assert!(tail.may_follow(&past));

    let mut plain = tail.clone();
    plain.plot.supposing.clear();
    let mut second = Runner::new(plain);
    second.remember(past);
    second.know(known(Some((34.0, -118.0))));
    let spoken = second.talk().unwrap();
    assert!(spoken.talk.by_phone);
    assert_eq!(spoken.says[1], "You were kind to me.");
    assert_eq!(spoken.answers, [0, 2]);
    assert!(
        second.target_for(0).is_none(),
        "whoever rings is nowhere to go"
    );
    let told = second.answer(0);
    let line = "By the carousel. Hurry!".to_owned();
    assert_eq!(told[1], ScenarioEvent::Does(Effect::Message(0, line)));
    // Vern stands there for long, and has nothing to offer somebody who was kind.
    for _ in 0..20 {
        assert!(second.observe(&tick(34.0)).is_empty());
    }
}

#[test]
fn what_is_supposed_holds_for_a_mission_that_is_tried() {
    let mut tail = Runner::new(Scenario::parse(TAIL).unwrap());
    let spoken = tail.talk().unwrap();
    assert_eq!((spoken.says.len(), spoken.answers), (1, vec![0, 1, 2]));
    tail.know(known(Some((34.0, -118.0))));
    tail.answer(0);
    let ends = (0..20).flat_map(|_| tail.observe(&tick(34.0))).last();
    assert_eq!(ends, Some(ScenarioEvent::Ended(1)));
    let went = tail.went().unwrap();
    assert!(went.ending == "bought" && went.notes.contains("bought"));
}

#[test]
fn a_way_through_says_what_it_supposes() {
    let mut tail = Scenario::parse(TAIL).unwrap();
    tail.plot.supposing.clear();
    let routes = tail.routes();
    assert_eq!(tail.supposed_on(&routes[&2]), ["ring/greedy"]);
    assert!(tail.supposed_on(&routes[&0]).is_empty());
}

#[test]
fn mistakes_about_earlier_missions_are_told() {
    for (from, to, reason) in [
        ("after ring/returned ring/paid", "after", "earlier mission"),
        ("after ring/returned", "after ring/", "is not a mission"),
        ("after ring/returned", "after tail", "how it went itself"),
        (
            "say It is Rosa",
            "need money 5\nsay It is Rosa",
            "needs something",
        ),
        (
            "need done ring/kind",
            "need money 500",
            "only what was noted",
        ),
        ("message rosa By", "message ana By", "ana"),
    ] {
        let error = Scenario::parse(&TAIL.replacen(from, to, 1)).unwrap_err();
        assert!(error.reason.contains(reason), "{to}: {}", error.reason);
    }
    let first = "say It is Rosa. Somebody follows me!\n";
    let unsure = TAIL.replace(first, &format!("{first}need done ring/kind\n"));
    let error = Scenario::parse(&unsure).unwrap_err();
    assert!(error.reason.contains("nothing said"), "{}", error.reason);
    let tail = Scenario::parse(TAIL).unwrap();
    assert!(tail.asked_of_before().contains("ring/greedy"));
    assert!(Need::Done(String::new()).is_noted());
}

/// A drive with somebody who comes along, past a boat that is half under.
const DRIVE: &str = "scenario drive\ntitle A drive\nstart 34 -118 0\n\
    place car 34 -118 0\nplace boat 34.1 -118.1 45 low\nplace dinghy 34.2 -118.1 45 tow\n\
    cast gil 34 -118 0 | Gil\nstep talk gil | Talk to Gil.\nsay Would you drive me?\n\
    answer Yes.\ndo follow gil\nstep enter | Get in the car.\n\
    step exit | Get out.\nstep reach 34.5 -118 5 | Go to the door.\nthen home\n\
    end home | You are there.\n";

#[test]
fn a_drive_begins_once_whoever_comes_along_sits() {
    let mut runner = Runner::new(Scenario::parse(DRIVE).unwrap());
    let gil = |outside| Known {
        cast: vec![KnownMember {
            at: Some((34.0, -118.0)),
            outside,
            ..KnownMember::default()
        }],
        ..Known::default()
    };
    runner.answer(0);
    let drives = Observation {
        activity: Activity::Driving,
        ..tick(34.0)
    };
    runner.know(gil(true));
    assert!(runner.observe(&drives).is_empty());
    runner.know(gil(false));
    assert!(!runner.observe(&drives).is_empty());
    // Who is on foot already, as after a crash on the way, has got out.
    assert!(!runner.observe(&tick(34.0)).is_empty());
    assert_eq!(runner.told(34.5, -118.0), "Go to the door. (0 m north)");
}

#[test]
fn only_a_boat_lies_low() {
    let drive = Scenario::parse(DRIVE).unwrap();
    let low: Vec<bool> = drive.props.iter().map(|prop| prop.lies_low).collect();
    assert_eq!(low, [false, true, false]);
    assert!(drive.props[2].is_towed && !drive.props[1].is_towed);
    assert_eq!(Scenario::parse(&drive.to_text()).unwrap(), drive);
    let car = DRIVE.replace("place car 34 -118 0", "place car 34 -118 0 low");
    let error = Scenario::parse(&car).unwrap_err();
    assert!(error.reason.contains("only a boat"), "{}", error.reason);
    let car = car.replace("0 low", "0 tow");
    assert!(Scenario::parse(&car).is_err());
}

#[test]
fn a_way_through_a_mission_takes_no_shortcut_past_what_can_be_done() {
    let text = DRIVE.replace(
        "| Get in the car.\n",
        "| Get in the car.\nway door reach 34.5 -118 5\n",
    );
    let text = text.replace("step reach 34.5", "stage door\nstep reach 34.5");
    let mission = Scenario::parse(&text).unwrap();
    let route = mission.routes().remove(&0).unwrap();
    let steps: Vec<usize> = route.iter().map(|(step, _)| *step).collect();
    assert_eq!(steps, [0, 1, 2, 3]);
}
