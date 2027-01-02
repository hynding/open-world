use super::*;
use crate::settings::Language;
use ow_null::MemoryStorage;
use ow_session::Finish;

/// Somebody who makes challenges, and where they are.
struct Player {
    workshop: Workshop,
    store: MemoryStorage,
    here: Here,
    shared: Vec<SharedChallenge>,
    courses: Vec<Scenario>,
    attempt: Option<AttemptStatus>,
    is_shared: bool,
    at_s: f64,
}

fn on_foot(north_m: f64) -> Here {
    Here {
        place: DraftPlace {
            latitude_deg: 34.01 + north_m / M_PER_DEG,
            longitude_deg: -118.5,
            heading_deg: 45.0,
            height_m: Some(7.0),
            activity: Activity::OnFoot,
        },
        vehicle: None,
        above_m: 0.0,
    }
}

/// Every line of the maker is in both books, but for what a player typed.
fn known(line: &str) {
    const TYPED: [&str; 11] = [
        "",
        "Ann",
        "Dash",
        "Pier dash",
        "The parcel",
        "You kept it",
        "No, sorry",
        "Can you fetch my parcel?",
        "Will you fetch my parcel?",
        "kayak",
        "You were so kind",
    ];
    let words = line.trim_start_matches(|c: char| c.is_ascii_digit() || c == ' ');
    // What was typed may have its distance after it, which reads the same everywhere.
    let words = match words.rsplit_once(": ") {
        Some((typed, far)) if far.ends_with(" km") => typed,
        _ => words,
    };
    for language in [Language::Spanish, Language::Arabic] {
        let said = language.line(line);
        assert!(
            said != line || TYPED.contains(&words),
            "{language:?}: {line}"
        );
    }
}

impl Player {
    fn new() -> Self {
        Self {
            workshop: Workshop::default(),
            store: MemoryStorage::new(),
            here: on_foot(0.0),
            shared: Vec::new(),
            courses: Vec::new(),
            attempt: None,
            is_shared: false,
            at_s: 0.0,
        }
    }

    /// Does something with the workshop and what is around the player.
    fn with<T>(&mut self, work: impl FnOnce(&mut Workshop, &Around<'_>, Store<'_>) -> T) -> T {
        let around = Around {
            here: Some(self.here),
            seen: Some(Seen {
                at_s: self.at_s,
                weather: WeatherKind::Clear,
                hour: 17.0,
                power_on: true,
                shaking_m_s: 0.0,
                sea_m: 0.0,
                talks_to: None,
            }),
            is_shared: self.is_shared,
            has_files: true,
            shared: &self.shared,
            courses: &self.courses,
            attempt: self.attempt.as_ref(),
            name: "Ann",
        };
        work(&mut self.workshop, &around, Some(&mut self.store))
    }

    fn walk_to(&mut self, north_m: f64) {
        let from_m = (self.here.place.latitude_deg - 34.01) * M_PER_DEG;
        for step in 1..=20 {
            self.here = on_foot(from_m + (north_m - from_m) * f64::from(step) / 20.0);
            self.at_s += 1.0;
            self.with(|workshop, around, store| workshop.follow(around, store));
        }
    }

    fn lines(&mut self) -> Vec<String> {
        let lines = self.with(|workshop, around, _| workshop.lines(around));
        assert!(lines.len() <= 10, "too many for a phone: {lines:?}");
        for line in &lines {
            known(line);
        }
        lines
    }

    /// Chooses the line that says this.
    fn choose(&mut self, words: &str) -> Vec<Deed> {
        let lines = self.lines();
        let line = lines.iter().skip(2).find(|line| line.contains(words));
        let line = line.unwrap_or_else(|| panic!("no {words:?} in {lines:?}"));
        let number = line.chars().next().unwrap();
        let key = crate::play::key_of(number).unwrap();
        let deeds = self.with(|workshop, around, store| workshop.press(key, around, store));
        for deed in &deeds {
            if let Deed::Tell(told) = deed {
                known(told);
            }
        }
        deeds
    }

    fn put(&mut self, words: &str) -> String {
        self.workshop.open();
        match self.choose(words).as_slice() {
            [Deed::Tell(told)] => told.clone(),
            other => panic!("{other:?}"),
        }
    }

    /// Has the attempt at a challenge go on and end after so many seconds.
    fn finish(&mut self, id: &str, seconds: f32) -> Option<String> {
        let mut told = None;
        for finish in [
            None,
            Some(Finish {
                seconds,
                medal: None,
            }),
        ] {
            self.attempt = Some(AttemptStatus {
                id: id.to_owned(),
                course: 1,
                chosen: true,
                clock_s: seconds,
                finish,
            });
            told = self.with(|workshop, around, store| workshop.follow(around, store));
        }
        told
    }

    /// Lays out a run of 100 m.
    fn lay_out(&mut self) {
        self.workshop.open();
        assert!(self.choose("Make a challenge").is_empty());
        self.walk_to(30.0);
        assert!(self.put("Put the start line").starts_with("The start line"));
        self.walk_to(130.0);
        assert_eq!(
            self.put("next place"),
            "Place 1 is here, 100 m from the last"
        );
        self.workshop.open();
    }
}

#[test]
fn a_run_is_laid_out_tried_and_shared() {
    let mut player = Player::new();
    player.lay_out();
    assert_eq!(player.workshop.shown().len(), 2);
    let lines = player.lines();
    assert_eq!(lines[0], "My challenge");
    assert_eq!(lines[1], "1 place, 100 m. Not tried yet");

    // Nobody shares what they have not finished themselves.
    player.is_shared = true;
    player.choose("Share it");
    assert_eq!(player.lines().len(), 3, "{:?}", player.lines());
    assert!(player.lines()[1].starts_with("Finish it once yourself"));
    player.with(|workshop, around, store| workshop.press(Key::Escape, around, store));

    let deeds = player.choose("Try it");
    let [Deed::Ask(ChallengeAsk::Begin(text))] = deeds.as_slice() else {
        panic!("{deeds:?}");
    };
    let begun = Scenario::from_player(text).unwrap();
    // They begin on the way they came by, facing the start line.
    let start = begun.start.unwrap();
    let behind_m = (begun.steps.len(), start.heading_deg.round());
    assert_eq!(behind_m, (2, 0.0));
    assert!(start.latitude_deg < 34.01 + 20.0 / M_PER_DEG);
    assert_eq!(start.deck_m, Some(7.0));
    assert!(!player.workshop.is_open() && player.workshop.shown().is_empty());

    let told = player.finish("my-challenge", 20.0).unwrap();
    assert_eq!(told, "You can share it now. Gold is for 0:21 or less");
    player.workshop.open();
    assert!(player.lines()[1].contains("Your best: 20.0 s"));
    assert!(player.lines()[4].ends_with("Try it"), "again");
    player.choose("Share it");
    let shared = player.choose("With everybody");
    let [Deed::Ask(ChallengeAsk::Share(text))] = shared.as_slice() else {
        panic!("{shared:?}");
    };
    assert_eq!(Scenario::from_player(text).unwrap().tried_s, Some(20.0));

    // Another course is another challenge, not finished yet.
    player.workshop.open();
    player.choose("Take back");
    player.choose("Take back");
    player.choose("Take back");
    assert!(player.lines()[1].starts_with("There is none"));
}

#[test]
fn what_was_made_is_there_another_day() {
    let mut player = Player::new();
    player.lay_out();
    player.choose("Vehicle, size");
    assert_eq!(player.choose("Name:"), vec![Deed::Name]);
    player.with(|workshop, _, store| workshop.named("pier dash", None, store));
    player.choose("Vehicle, size");
    player.choose("Time for gold");
    player.choose("More time");
    let times = player.lines()[1].clone();
    assert!(times.starts_with("gold 0:26, silver"), "{times}");
    player.with(|workshop, around, store| workshop.press(Key::Digit0, around, store));
    player.with(|workshop, around, store| workshop.press(Key::Digit0, around, store));
    let told = player.choose("stop making it");
    assert_eq!(told, vec![Deed::Tell("Pier dash is with yours".to_owned())]);

    player.workshop = Workshop::default();
    player.walk_to(0.0);
    player.workshop.open();
    player.choose("Yours: 1");
    player.choose("Pier dash");
    assert_eq!(player.lines()[1], "1 place, 100 m, on foot");
    let play = player.choose("Play it");
    assert!(matches!(
        play.as_slice(),
        [Deed::Ask(ChallengeAsk::Begin(_))]
    ));
    assert!(player.workshop.can_begin_again());
    // Their time goes with it, and the medals stay as they were.
    assert_eq!(player.finish("pier-dash", 19.0), None);
    player.workshop.open();
    player.choose("Yours: ");
    player.choose("Pier dash");
    player.choose("Change it");
    assert!(player.lines()[1].contains("Your best: 19.0 s"));
    player.choose("Vehicle, size");
    assert!(
        player
            .lines()
            .iter()
            .any(|line| line.ends_with("gold: 0:26"))
    );
    player.with(|workshop, around, store| workshop.press(Key::Digit0, around, store));
    player.choose("stop making it");

    player.workshop.open();
    player.choose("Yours: ");
    player.choose("Pier dash");
    player.choose("Throw it away");
    player.choose("Yes");
    assert!(!player.lines().iter().any(|line| line.contains("Yours: ")));
    player.workshop = Workshop::default();
    player.walk_to(30.0);
    assert!(player.workshop.shelf.as_ref().unwrap().scenarios.is_empty());
}

#[test]
fn files_of_others_are_taken_in_once() {
    let mut player = Player::new();
    player.lay_out();
    let text = {
        let scenario = player.workshop.draft.as_ref().unwrap().scenario();
        scenario.unwrap().to_text()
    };
    let take = |player: &mut Player, text: &str| {
        let texts = [text.to_owned()];
        player.with(|workshop, _, store| workshop.take_in(&texts, store))
    };
    assert_eq!(take(&mut player, &text), "You have it already");
    // Another of the same name goes beside it.
    let other = text.replace("limit ", "limit 1");
    assert_eq!(take(&mut player, &other), "My challenge 2 is with yours");
    assert_eq!(
        take(&mut player, "scenario a\n"),
        "The challenge has no time limit, or one of over two hours"
    );
    assert_eq!(
        player.with(|workshop, _, store| workshop.take_in(&[], store)),
        "There was no challenge"
    );
    player.workshop.open();
    player.choose("stop making it");
    player.workshop.open();
    player.choose("Yours: 2");
    player.choose("My challenge 2");
    player.choose("Share it");
    // Whoever made it has not finished it, and neither has this player.
    assert_eq!(player.lines().len(), 3);
}

#[test]
fn a_file_is_given_by_the_challenges_short_name() {
    let mut player = Player::new();
    player.lay_out();
    player.choose("Try it");
    player.finish("my-challenge", 20.0);
    player.workshop.open();
    player.choose("Share it");
    let given = player.choose("As a file");
    assert!(
        matches!(given.as_slice(), [Deed::Give(name, _)] if name == "my-challenge.scenario"),
        "{given:?}"
    );
}

#[test]
fn what_others_share_is_found_page_by_page() {
    let mut player = Player::new();
    player.is_shared = true;
    player.shared = (1..=9)
        .map(|number| SharedChallenge {
            number,
            title: format!("Dash {number}"),
            by: "Bo".to_owned(),
            own: number == 9,
            places: 3,
            people: 0,
            endings: 0,
            length_m: 240.0,
            vehicle: Some(PropKind::Car),
            best: (number == 1).then(|| (31.5, "Cy".to_owned())),
        })
        .collect();
    player.workshop.open();
    player.choose("Shared on this server: 9");
    let lines = player.lines();
    assert_eq!(lines[2], "1 Dash 1, by Bo: 0:31 by Cy");
    assert_eq!(lines.len(), 10);
    player.choose("More");
    player.choose("Dash 9");
    assert_eq!(player.lines()[1], "3 places, 240 m, car");
    assert_eq!(
        player.choose("Stop sharing"),
        vec![Deed::Ask(ChallengeAsk::TakeDown(9))]
    );
    player.workshop.open();
    player.choose("Shared on this server");
    player.choose("Dash 1");
    assert!(
        !player
            .lines()
            .iter()
            .any(|line| line.contains("Stop sharing"))
    );
    let played = player.choose("Play it");
    assert_eq!(played, vec![Deed::Ask(ChallengeAsk::BeginShared(1))]);
    assert_eq!(player.workshop.begin_again(), played);
}

#[test]
fn whoever_falls_begins_in_the_sky() {
    let mut player = Player::new();
    player.workshop.open();
    player.choose("Make a challenge");
    player.here.place.activity = Activity::Airborne;
    player.here.place.height_m = None;
    player.here.above_m = 900.0;
    player.put("Put the start line");
    player.here = on_foot(200.0);
    player.put("next place");
    player.workshop.open();
    let deeds = player.choose("Try it");
    let [Deed::Ask(ChallengeAsk::Begin(text))] = deeds.as_slice() else {
        panic!("{deeds:?}");
    };
    let start = Scenario::from_player(text).unwrap().start.unwrap();
    assert_eq!((start.aloft_m, start.deck_m), (Some(900.0), None));
}

impl Player {
    /// Chooses one line after another.
    fn choose_all(&mut self, lines: &[&str]) {
        for words in lines {
            let deeds = self.choose(words);
            assert!(deeds.is_empty(), "{words}: {deeds:?}");
        }
    }

    fn back(&mut self, times: usize) {
        for _ in 0..times {
            self.with(|workshop, around, store| workshop.press(Key::Digit0, around, store));
        }
    }

    /// Goes back to the sheet that a mission opens with.
    fn show_first_sheet(&mut self) {
        while !(self.lines().iter()).any(|line| line.contains("Keep it and stop")) {
            self.back(1);
        }
    }

    /// Chooses a line after which something is typed, and types it.
    fn write(&mut self, choice: &str, text: &str) {
        let deeds = self.choose(choice);
        assert!(matches!(deeds[..], [Deed::Write | Deed::Name]), "{deeds:?}");
        assert!(!self.workshop.is_open());
        let question = self.workshop.question();
        for language in [Language::Spanish, Language::Arabic] {
            for asked in ["Type it and press Enter", "Zzz_"] {
                let line = format!("{question} {asked}");
                let said = language.line(&line);
                assert!(!said.contains("What") && !said.contains("How"), "{said}");
                assert!(!said.contains("Type it"), "{said}");
            }
        }
        self.with(|workshop, around, store| workshop.named(text, around.here.as_ref(), store));
    }

    /// Tries what is being made, and comes to an ending of it or not.
    fn tries(&mut self, has_ended: bool) -> (Scenario, Option<String>) {
        let deeds = self.choose("Try it");
        let [Deed::Ask(ChallengeAsk::Begin(text))] = deeds.as_slice() else {
            panic!("{deeds:?} {:?}", self.lines());
        };
        let scenario = Scenario::from_player(text).unwrap();
        self.workshop.is_on(Some(&scenario.id));
        let told = self.with(|workshop, _, store| workshop.mission_over(has_ended, 40.0, store));
        self.workshop.open();
        (scenario, told)
    }
}

/// Ann asks for a parcel up the road, in the rain.
fn a_parcel_to_fetch(player: &mut Player) {
    player.workshop.open();
    player.choose_all(&["Make a mission from here", "Scenes: 0", "Add a scene"]);
    player.choose("Talk to somebody");
    player.write("Put somebody new", "ann");
    assert_eq!(player.lines()[0], "Scene 1 of 1");
    assert_eq!(player.lines()[1], "Talk to Ann.");
    player.choose("What is said");
    player.write("Add a line", "can you fetch my parcel?");
    player.choose("2 Can you fetch");
    player.write("Say it otherwise", "will you fetch my parcel?");
    player.back(2);
    player.choose("Answers: 2");
    player.write("Add an answer", "no, sorry");
    player.choose_all(&["Then comes", "They walk away from it"]);
    player.back(3);
    player.walk_to(60.0);
    player.choose_all(&[
        "Add a scene",
        "Pick something up",
        "Put something new",
        "Parcel",
    ]);
    assert_eq!(player.lines()[1], "Pick up the parcel.");
    player.choose_all(&["What happens then: 0", "Something else happens", "Money"]);
    player.choose_all(&["They get some", "Some more"]);
    assert_eq!(player.lines()[0], "They get $40.00");
    player.back(4);
    player.choose_all(&["Weather and events: 0", "Something more happens"]);
    player.choose_all(&[
        "The weather or the hour",
        "The weather changes",
        "More",
        "rain",
    ]);
    player.choose_all(&["When: After 1:00", "Some less"]);
    player.back(2);
    assert!(player.lines()[2].starts_with("1 After 0:45: The weather: rain"));
    player.back(1);
}

#[test]
fn a_mission_is_made_tried_and_shared() {
    let mut player = Player::new();
    player.is_shared = true;
    a_parcel_to_fetch(&mut player);
    assert_eq!(player.lines()[1], "It hangs together. Try it");
    let kinds: Vec<MarkKind> = player.workshop.shown().iter().map(|it| it.kind).collect();
    assert_eq!(kinds, [MarkKind::Start, MarkKind::Person, MarkKind::Thing]);

    // Whoever breaks it off has not shown that it can be done.
    assert_eq!(player.tries(false).1, None);
    player.choose_all(&["Name, start", "Share it"]);
    assert_eq!(player.lines().len(), 3);
    player.back(1);
    player.back(1);
    let (scenario, told) = player.tries(true);
    assert!(told.unwrap().contains("You can share it"));
    assert_eq!((scenario.steps.len(), scenario.plot.whens.len()), (2, 1));
    assert_eq!(scenario.plot.cast[0].name, "Ann");

    player.choose_all(&["Name, start"]);
    player.write("Name:", "the parcel");
    player.choose("Share it");
    let shared = player.choose("With everybody");
    let [Deed::Ask(ChallengeAsk::Share(text))] = shared.as_slice() else {
        panic!("{shared:?}");
    };
    let shared = Scenario::from_player(text).unwrap();
    assert_eq!(
        (shared.title.as_str(), shared.tried_s),
        ("The parcel", Some(40.0))
    );

    // What is changed has to be tried again.
    player.workshop.open();
    player.back(1);
    player.choose("How it ends: 1");
    player.write("Add an ending", "you kept it");
    player.back(1);
    assert!(player.lines()[1].starts_with("Nothing leads to ending 2"));
    assert!(
        player.choose("Try it").is_empty(),
        "nobody comes to that end"
    );
    player.choose("Keep it and stop");

    // Another day it is there as it was left, and is no more played than tried.
    player.workshop = Workshop::default();
    player.walk_to(0.0);
    player.workshop.open();
    player.choose_all(&["Yours: 1", "The parcel"]);
    assert_eq!(player.lines()[1], "A mission. Scenes: 2, people: 1");
    assert!(player.lines()[2].ends_with("Change it"));
    player.choose_all(&["Change it", "How it ends: 2", "You kept it", "Take it out"]);
    player.back(1);
    assert_eq!(player.lines()[1], "It hangs together. Try it");
}

#[test]
fn every_sheet_of_a_mission_has_room_on_a_phone() {
    let mut player = Player::new();
    a_parcel_to_fetch(&mut player);
    player.choose("Keep it and stop");
    let mission = player.workshop.shelf.as_ref().unwrap().scenarios[0].clone();
    // Every line of every sheet, as far down as new ones come.
    let mut seen = std::collections::BTreeSet::new();
    let mut ways = std::collections::VecDeque::from([Vec::<usize>::new()]);
    while let Some(way) = ways.pop_front() {
        player.workshop = Workshop::default();
        player.with(|workshop, _, _| {
            let draft = MissionDraft::of(&mission).unwrap();
            workshop.work_on(draft, None);
        });
        for number in &way {
            let key = crate::play::key_of(char::from_digit(*number as u32, 10).unwrap()).unwrap();
            player.with(|workshop, around, _| workshop.press(key, around, None));
        }
        if !player.workshop.is_open() {
            continue;
        }
        let lines = player.lines();
        assert!(!lines[0].is_empty(), "{way:?}: {lines:?}");
        if seen.insert(lines.clone()) && way.len() < 5 {
            let choices = 1..=lines.len() - 3;
            ways.extend(choices.map(|number| [&way[..], &[number]].concat()));
        }
    }
    assert!(seen.len() > 150, "{} sheets", seen.len());
}

#[test]
fn what_somebody_did_becomes_a_mission() {
    let mut player = Player::new();
    player.workshop.open();
    let told = player.choose("what you do from now on");
    assert!(matches!(told.as_slice(), [Deed::Tell(_)]));
    assert!(player.workshop.is_following() && !player.workshop.is_open());
    player.walk_to(100.0);
    for _ in 0..12 {
        player.walk_to(100.0);
    }
    player.workshop.open();
    player.choose("Make a mission of what you did");
    assert_eq!(player.lines()[0], "My mission");
    assert!(!player.workshop.is_following());
    player.choose("Scenes: 1");
    player.choose("Scene 1: Go where the marker is.");
}

#[test]
fn a_mission_has_things_to_mend_to_photograph_and_to_do_side_by_side() {
    let mut player = Player::new();
    player.workshop.open();
    player.choose_all(&["Make a mission from here", "People, things and"]);
    player.choose("Two teams that score: no");
    player.choose("Objects to mend or to keep whole: 0");
    player.choose_all(&["Put something new", "Standby generator", "Broken from"]);
    player.choose_all(&["What it takes to mend it: nothing", "More", "More"]);
    player.choose("Repair kit");
    assert_eq!(player.lines()[5], "4 What it takes to mend it: Repair kit");
    player.back(3);

    player.choose_all(&["Scenes: 0", "Add a scene", "Do several things"]);
    assert_eq!(player.lines()[2], "1 Tasks: 0");
    player.choose_all(&["Tasks: 0", "Add a task", "Mend something"]);
    player.choose("the standby generator");
    assert_eq!(player.lines()[0], "Mend the standby generator.");
    player.choose_all(&["What happens then: 0", "Something else happens"]);
    player.choose_all(&["Something happens around", "Their team scores"]);
    assert_eq!(player.lines()[0], "Points for their team: 1");
    player.back(3);
    player.walk_to(40.0);
    player.choose_all(&["Add a task", "Take a picture", "Of a sight"]);
    player.write("Add what is where", "the big wheel");
    assert_eq!(player.lines()[0], "Take a picture of the big wheel.");
    player.back(1);
    player.choose_all(&["Add a task", "Direct the traffic"]);
    assert_eq!(player.lines()[1], "How many: 10");
    player.back(3);

    player.walk_to(90.0);
    player.choose_all(&["Add a scene", "More", "Follow somebody unseen"]);
    player.write("Put somebody new", "ann");
    assert_eq!(player.lines()[1], "Follow Ann without being seen.");
    player.choose("Other ways on: 2");
    let ways = player.lines();
    assert_eq!(
        ways[2],
        "1 If Ann sees them: It goes wrong: They saw that you follow them"
    );
    player.back(3);
    assert_eq!(player.lines()[1], "It hangs together. Try it");
    let (scenario, _) = player.tries(true);
    assert_eq!(scenario.steps[0].tasks.len(), 3);
    assert_eq!(
        (scenario.plot.teams.len(), scenario.plot.sights.len()),
        (2, 1)
    );
    assert_eq!(
        scenario.plot.objects[0].needs.as_deref(),
        Some("repair-kit")
    );
    assert!(scenario.steps[0].effects.len() == 1, "Ann sets out");

    // Nothing that a scene is about is taken out, and no team that has to score.
    player.choose_all(&["People, things and", "Objects to mend", "the standby"]);
    player.choose("Take it out");
    assert_eq!(player.lines()[1], "A scene is about it: change that first");
}

#[test]
fn a_mission_follows_from_another_and_begins_on_the_phone() {
    let mut player = Player::new();
    a_parcel_to_fetch(&mut player);
    player.choose_all(&["Scenes: 2", "Scene 1", "Answers: 3", "1 "]);
    player.choose_all(&[
        "What happens then: 0",
        "Something else happens",
        "It is noted for later",
    ]);
    player.write("A new note", "friendly");
    player.show_first_sheet();
    player.choose("Keep it and stop");

    player.workshop.open();
    player.choose_all(&["Make a mission from here", "Scenes: 0", "Add a scene"]);
    player.choose("Talk to somebody");
    player.write("Put somebody new", "ann");
    player.choose_all(&["What there is to do", "On the phone: no"]);
    assert!(
        (player.lines().iter()).any(|line| line.contains("On the phone: yes")),
        "{:?}",
        player.lines()
    );
    player.back(1);
    player.choose("What is said");
    player.write("Add a line", "you were so kind");
    player.choose_all(&["2 You were so kind", "Only: in any case"]);
    player.choose_all(&["Only if something else", "An earlier mission went so"]);
    player.choose("friendly");
    player.show_first_sheet();
    player.choose_all(&["Name, start", "Comes after: nothing", "friendly"]);
    assert!(
        (player.lines().iter()).any(|line| line.contains("Comes after: My mission: friendly")),
        "{:?}",
        player.lines()
    );
    player.show_first_sheet();

    let (scenario, _) = player.tries(true);
    assert!(scenario.is_offered_by_phone());
    let [first] = scenario.plot.after.as_slice() else {
        panic!("{:?}", scenario.plot.after);
    };
    let [fact] = first.as_slice() else {
        panic!("{first:?}");
    };
    let (first, _) = fact.split_once('/').unwrap();
    assert!(!first.is_empty() && first == scenario.plot.story);
    let says = &scenario.steps[0].talk.as_ref().unwrap().says;
    assert_eq!(says[1].needs, [ow_scenario::Need::Done(fact.clone())]);
}

#[test]
fn the_challenges_of_the_world_are_offered_the_nearest_first() {
    let course = |id: &str, title: &str, latitude_deg: f64| {
        let text = format!(
            "scenario {id}\ntitle {title}\nstart {latitude_deg} -118.5 0\nlimit 300\n\
             medal gold 62\nplace car {latitude_deg} -118.5 0\n\
             step reach {latitude_deg} -118.5 5 | Go.\nstep enter | Get in.\n\
             step reach {} -118.5 8 | Go.\n",
            latitude_deg + 0.001
        );
        Scenario::parse(&text).unwrap()
    };
    let mut player = Player::new();
    player.workshop.open();
    let lines = player.lines();
    assert!(
        lines.iter().all(|line| !line.contains("all over")),
        "{lines:?}"
    );
    player.courses = vec![
        course("far", "The parcel", 34.19),
        course("near", "Dash", 34.02),
    ];
    player
        .courses
        .extend((0..6).map(|n| course("other", "Dash", 34.3 + f64::from(n))));
    player.choose("Against the clock");
    let lines = player.lines();
    assert_eq!(lines[2], "1 Dash: 1.1 km");
    assert_eq!(lines[3], "2 The parcel: 20.0 km");
    player.choose("The parcel");
    let lines = player.lines();
    assert_eq!(lines[0], "The parcel");
    assert!(lines[1].ends_with("Gold: 1:02"), "{lines:?}");
    let text = player.courses[0].to_text();
    let deeds = player.choose("Go there and begin");
    assert_eq!(deeds, [Deed::Ask(ChallengeAsk::Begin(text))]);
    // While they are at it, they are offered to leave it instead.
    let _ = player.finish("far", 60.0);
    player.workshop.open();
    let lines = player.lines();
    assert!(
        lines.iter().all(|line| !line.contains("all over")),
        "{lines:?}"
    );
}
