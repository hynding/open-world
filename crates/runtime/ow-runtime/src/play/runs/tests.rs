use super::*;
use crate::Steering;
use ow_math::{DVec3, Transform, Vec3};
use ow_null::MemoryStorage;
use ow_port_platform::InputEvent;
use ow_session::{Appearance, Dents, Finish, NetId, PlayerActivity, ReplicatedEntity, StandIn};

/// How often a test's server says how things are, in seconds.
const EVERY_S: f32 = 0.05;

/// A player who walks east in a challenge of three steps.
struct Walk {
    runs: Runs,
    store: MemoryStorage,
    settings: Settings,
}

fn walker_at(east_m: f64) -> Snapshot {
    Snapshot {
        tick: 0,
        entities: vec![ReplicatedEntity {
            id: NetId(9),
            transform: Transform::from_translation(DVec3::new(6.4e6, east_m, 0.0)),
            appearance: Appearance::Figure {
                kind: StandIn::Person,
                size: Vec3::new(0.5, 1.8, 0.3),
                color: [0.3, 0.3, 0.3, 1.0],
                ground_drop: 0.0,
                dents: Dents::NONE,
            },
            guise: None,
        }],
    }
}

fn status(id: &str, clock_s: f32, step: u16, finish: Option<Finish>) -> PlayerStatus {
    PlayerStatus {
        activity: PlayerActivity::OnFoot,
        follow: Some(NetId(9)),
        scenario_step: (step, 3),
        attempt: Some(AttemptStatus {
            chosen: false,
            id: id.to_owned(),
            course: 7,
            clock_s,
            finish,
        }),
        ..PlayerStatus::default()
    }
}

impl Walk {
    fn new(store: MemoryStorage) -> Self {
        Self {
            runs: Runs::default(),
            store,
            settings: Settings::default(),
        }
    }

    fn see(&mut self, status: &PlayerStatus, east_m: f64) {
        let race = self.settings.race;
        let snapshot = walker_at(east_m);
        self.runs
            .follow(status, &snapshot, 0.0, race, Some(&mut self.store));
    }

    /// Walks the whole of it in some seconds. Returns what was said at the middle and at the end.
    fn walk(&mut self, takes_s: f32) -> (Option<String>, String) {
        self.see(&status("walk", 0.0, 1, None), 0.0);
        let mut middle = None;
        for tick in 1.. {
            let clock_s = tick as f32 * EVERY_S;
            if clock_s >= takes_s {
                break;
            }
            let step = if clock_s < takes_s * 0.5 { 2 } else { 3 };
            let east_m = f64::from(clock_s / takes_s) * 100.0;
            self.see(&status("walk", clock_s, step, None), east_m);
            middle = middle.or(self.runs.take_said().map(|said| said.words));
        }
        let finish = Finish {
            seconds: takes_s,
            medal: Some(Medal::Gold),
        };
        for _ in 0..3 {
            self.see(&status("walk", takes_s, 0, Some(finish)), 100.0);
        }
        let end = self.runs.take_said().unwrap();
        assert!(end.finished);
        (middle, end.words)
    }

    fn press(&mut self, keys: &[Key]) {
        for key in keys {
            self.runs.press(*key, &mut self.settings);
        }
    }
}

#[test]
fn the_best_and_the_last_run_are_kept_and_found_again() {
    let mut walk = Walk::new(MemoryStorage::new());
    assert_eq!(
        walk.walk(10.0),
        (None, "It is your first time here.".to_owned())
    );
    assert_eq!(
        walk.walk(8.0),
        (
            Some("1.0 s ahead of your best run".to_owned()),
            "A new best, by 2.0 seconds.".to_owned()
        )
    );
    assert_eq!(
        walk.walk(9.0),
        (
            Some("0.5 s behind your best run".to_owned()),
            "Your best is 8.0 seconds.".to_owned()
        )
    );
    // Another day.
    let mut again = Walk::new(walk.store);
    again.see(&status("walk", 0.0, 1, None), 0.0);
    let seconds = |run: &Option<Arc<Run>>| run.as_ref().map(|run| run.seconds);
    assert_eq!(seconds(&again.runs.best), Some(8.0));
    assert_eq!(seconds(&again.runs.last), Some(9.0));
    // They are of that challenge and of no other.
    again.see(&status("../other", 0.0, 1, None), 0.0);
    assert!(again.runs.best.is_none() && again.runs.last.is_none());
    again.walk(5.0);
    assert_eq!(again.runs.take_problem(), None);
}

#[test]
fn the_ghost_waits_at_the_start_and_is_where_the_run_was_by_then() {
    let mut walk = Walk::new(MemoryStorage::new());
    walk.walk(10.0);
    let east_m = |walk: &Walk, race| {
        let ghost = walk.runs.ghost(race, 0.0)?;
        Some(ghost.followed()?.transform.translation.y)
    };
    // The result is being shown.
    assert_eq!(east_m(&walk, Race::Best), None);
    walk.see(&status("walk", 0.0, 1, None), 0.0);
    assert!(east_m(&walk, Race::Best).unwrap() < 1.0);
    assert_eq!(east_m(&walk, Race::Nobody), None);
    walk.see(&status("walk", 4.0, 2, None), 0.0);
    assert!((east_m(&walk, Race::Best).unwrap() - 40.0).abs() < 1.0);
}

#[test]
fn an_attempt_that_failed_or_was_come_upon_is_not_kept() {
    let mut walk = Walk::new(MemoryStorage::new());
    let finish = Some(Finish {
        seconds: 6.0,
        medal: None,
    });
    // The player joined in the middle of it.
    walk.see(&status("walk", 5.0, 2, None), 0.0);
    walk.see(&status("walk", 6.0, 0, finish), 0.0);
    assert!(walk.runs.last.is_none());
    // The time ran out, and the next attempt begins at its own beginning.
    walk.see(&status("walk", 0.0, 1, None), 0.0);
    walk.see(&status("walk", 0.1, 2, None), 70.0);
    walk.see(&status("walk", 3.0, 2, None), 80.0);
    walk.walk(4.0);
    let run = walk.runs.last.clone().unwrap();
    assert_eq!(run.seconds, 4.0);
    assert_eq!(run.player(), Some(NetId(9)));
    let moment = run.at(1.0).unwrap().with(NetId(9), NetId(2));
    assert_eq!(moment.own, NetId(2));
    assert!(moment.followed().is_some());
    let start = run.at(0.0).unwrap();
    let start = start.followed().unwrap().transform.translation.y;
    assert!(start < 5.0, "{start}");
}

#[test]
fn the_list_offers_what_there_is_and_a_run_is_watched_from_it() {
    let mut walk = Walk::new(MemoryStorage::new());
    assert!(!walk.runs.open(false), "there is no challenge");
    walk.see(&status("walk", 0.0, 1, None), 0.0);
    assert!(walk.runs.open(false));
    assert_eq!(
        walk.runs.lines("Walk", Race::Best),
        [
            "Walk",
            "You have not finished this challenge yet",
            "1 Race against: your best run",
            "2 Other challenges",
            "0 Back to the game"
        ]
    );
    walk.press(&[Key::Digit5, Key::Digit1]);
    assert_eq!(walk.settings.race, Race::Last);
    walk.press(&[Key::U]);
    assert!(!walk.runs.is_open());

    walk.walk(10.0);
    walk.walk(12.0);
    walk.runs.open(false);
    let lines = walk.runs.lines("Walk", Race::Last);
    assert_eq!(lines[1], "Your best: 10.0 seconds, gold");
    assert_eq!(lines[4], "3 Watch your last run: 12.0 seconds, gold");
    // Not in the middle of an attempt.
    walk.see(&status("walk", 0.0, 1, None), 0.0);
    walk.see(&status("walk", 0.1, 2, None), 0.0);
    walk.press(&[Key::Digit3]);
    assert!(walk.runs.watch.is_none());
    assert_eq!(
        walk.runs.lines("Walk", Race::Last)[1],
        "Finish this attempt first"
    );
    walk.see(&status("walk", 0.0, 1, None), 0.0);
    walk.press(&[Key::Digit3]);
    assert!(!walk.runs.is_open());
    assert!(walk.runs.watch.is_some());
    assert!(walk.runs.ghost(Race::Best, 0.0).is_none(), "one at a time");
}

#[test]
fn a_run_that_is_watched_stops_goes_back_and_ends() {
    let mut walk = Walk::new(MemoryStorage::new());
    walk.walk(10.0);
    walk.runs.open(false);
    walk.press(&[Key::Digit2]);
    let mut watch = walk.runs.watch.take().unwrap();
    let mut press = |keys: &[Key], seconds: f64| {
        let input: Vec<InputEvent> = keys
            .iter()
            .map(|key| InputEvent::Key {
                key: *key,
                pressed: true,
            })
            .collect();
        let asked = watch.frame(&input, Steering::default(), 0.0);
        for _ in 0..(seconds * 8.0).round() as u32 {
            watch.frame(&[], Steering::default(), 0.125);
        }
        let moment = watch.moment().unwrap();
        let status = status("walk", 0.0, 1, None);
        let told = watch.told(&status, &moment, "hint".to_owned());
        let east_m = moment.followed().unwrap().transform.translation.y;
        (asked, east_m.round(), told)
    };
    let (_, east_m, told) = press(&[], 6.0);
    assert_eq!(east_m, 60.0);
    assert_eq!(told.scenario_text, "Watching your best run: 0:06 of 0:10");
    assert_eq!((told.scenario_step, told.prompt.as_str()), ((3, 3), "hint"));
    assert!((told.speed_m_s - 10.0).abs() < 0.5, "{}", told.speed_m_s);
    // Stopped, it stays; back it goes; on it goes, and over the end it stays there.
    let (_, east_m, told) = press(&[Key::Space], 1.0);
    assert_eq!((east_m, told.speed_m_s), (60.0, 0.0));
    assert_eq!(press(&[Key::Q], 0.0).1, 10.0);
    assert_eq!(press(&[Key::Space, Key::G], 9.0).1, 100.0);
    // From the end it begins again.
    assert_eq!(press(&[Key::Space], 1.0).1, 10.0);
    assert_eq!(press(&[Key::V], 0.0).0, Asked::Nothing);
    assert_eq!(press(&[Key::U], 0.0).0, Asked::Leave);
}
