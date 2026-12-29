use super::*;
use ow_null::MemoryStorage;
use ow_session::Finish;

/// Somebody who makes challenges, and where they are.
struct Player {
    workshop: Workshop,
    store: MemoryStorage,
    here: Here,
    shared: Vec<SharedChallenge>,
    attempt: Option<AttemptStatus>,
    is_shared: bool,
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

impl Player {
    fn new() -> Self {
        Self {
            workshop: Workshop::default(),
            store: MemoryStorage::new(),
            here: on_foot(0.0),
            shared: Vec::new(),
            attempt: None,
            is_shared: false,
        }
    }

    /// Does something with the workshop and what is around the player.
    fn with<T>(&mut self, work: impl FnOnce(&mut Workshop, &Around<'_>, Store<'_>) -> T) -> T {
        let around = Around {
            here: Some(self.here),
            is_shared: self.is_shared,
            has_files: true,
            shared: &self.shared,
            attempt: self.attempt.as_ref(),
            name: "Ann",
        };
        work(&mut self.workshop, &around, Some(&mut self.store))
    }

    fn walk_to(&mut self, north_m: f64) {
        let from_m = (self.here.place.latitude_deg - 34.01) * M_PER_DEG;
        for step in 1..=20 {
            self.here = on_foot(from_m + (north_m - from_m) * f64::from(step) / 20.0);
            self.with(|workshop, around, store| workshop.follow(around, store));
        }
    }

    fn lines(&mut self) -> Vec<String> {
        let lines = self.with(|workshop, around, _| workshop.lines(around));
        assert!(lines.len() <= 10, "too many for a phone: {lines:?}");
        lines
    }

    /// Chooses the line that says this.
    fn choose(&mut self, words: &str) -> Vec<Deed> {
        let lines = self.lines();
        let line = lines.iter().find(|line| line.contains(words));
        let line = line.unwrap_or_else(|| panic!("no {words:?} in {lines:?}"));
        let number = line.chars().next().unwrap();
        let key = crate::play::key_of(number).unwrap();
        self.with(|workshop, around, store| workshop.press(key, around, store))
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
    player.with(|workshop, _, store| workshop.named("pier dash", store));
    player.choose("Vehicle, size");
    player.choose("Time for gold");
    player.choose("More time");
    let times = player.lines()[1].clone();
    assert!(times.starts_with("gold 0:26, silver"), "{times}");
    player.with(|workshop, around, store| workshop.press(Key::Digit0, around, store));
    player.with(|workshop, around, store| workshop.press(Key::Digit0, around, store));
    let told = player.choose("stop making it");
    assert_eq!(
        told,
        vec![Deed::Tell("Pier dash is with your challenges".to_owned())]
    );

    player.workshop = Workshop::default();
    player.walk_to(0.0);
    player.workshop.open();
    player.choose("Your challenges: 1");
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
    player.choose("Your challenges");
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
    player.choose("Your challenges");
    player.choose("Pier dash");
    player.choose("Throw it away");
    player.choose("Yes");
    assert!(
        !player
            .lines()
            .iter()
            .any(|line| line.contains("Your challenges"))
    );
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
    assert_eq!(
        take(&mut player, &other),
        "My challenge 2 is with your challenges"
    );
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
    player.choose("Your challenges: 2");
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
