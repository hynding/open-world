//! A player's own runs of a challenge: the best and the last are kept, one of them can
//! be raced as a ghost, and either can be watched.
//!
//! All of it belongs to the player and is done by the client. The server says how an
//! attempt stands ([`AttemptStatus`]) and never hears of a ghost, so nobody else sees one
//! and nothing of it can get in anybody's way.

mod recorder;
mod run;
mod watch;

pub use run::{Run, RunMoment};
pub(crate) use watch::{Asked, Watch};

use crate::settings::{Settings, read_now};
use ow_port_platform::Key;
use ow_port_storage::StoragePort;
use ow_scenario::Medal;
use ow_session::{AttemptStatus, NetId, PlayerActivity, PlayerStatus, Snapshot};
use recorder::Recorder;
use std::sync::Arc;

/// The folder the runs are kept in.
const FOLDER: &str = "runs";
/// The longest name of a challenge that goes into the name of a file, in characters.
const LONGEST_NAME: usize = 64;
/// An attempt first seen when its clock shows more than this, in seconds, is not noted
/// down: how it began is not known.
const BEGINS_WITHIN_S: f32 = 1.0;
/// How far the moment drawn may be from the last the server told of, in seconds.
const DRAWN_WITHIN_S: f64 = 0.5;
/// A gap smaller than this is none, in seconds.
const LEVEL_S: f64 = 0.05;

/// What a player races.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Race {
    /// Their best run.
    #[default]
    Best,
    /// The last run they finished.
    Last,
    /// Nobody.
    Nobody,
}

impl Race {
    /// Every choice, in the order they are offered and kept in.
    pub const ALL: [Self; 3] = [Self::Best, Self::Last, Self::Nobody];

    /// The choice in a few words.
    pub fn words(self) -> &'static str {
        match self {
            Self::Best => "your best run",
            Self::Last => "your last run",
            Self::Nobody => "nobody",
        }
    }

    /// The choice as settings keep it.
    pub(crate) fn word(self) -> &'static str {
        match self {
            Self::Best => "best",
            Self::Last => "last",
            Self::Nobody => "nobody",
        }
    }

    /// The choice a word stands for.
    pub(crate) fn from_word(word: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|race| race.word() == word)
    }

    /// The choice after this one, going round.
    pub(crate) fn next(self) -> Self {
        match self {
            Self::Best => Self::Last,
            Self::Last => Self::Nobody,
            Self::Nobody => Self::Best,
        }
    }
}

/// What a key did in the list of runs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Chosen {
    Race,
    Watch(Race),
    Ask(RunsAsk),
}

/// What is asked for in the list of runs that is about the challenge itself.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum RunsAsk {
    /// To begin it again from its start.
    Again,
    /// To leave it.
    Leave,
    /// To see the player's other challenges.
    Others,
}

/// Something to say to the player of their attempt.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Said {
    pub(crate) words: String,
    /// Whether they have just finished, and there is a run to watch.
    pub(crate) finished: bool,
}

/// The runs of the challenge a player is in.
#[derive(Debug, Default)]
pub(crate) struct Runs {
    /// Which challenge they are of: its name, and the digest of it and its rules.
    of: Option<(String, u32)>,
    best: Option<Arc<Run>>,
    last: Option<Arc<Run>>,
    recorder: Option<Recorder>,
    /// How the attempt stood in the last frame.
    was: Option<AttemptStatus>,
    /// Who the player is, once they have been seen on foot.
    player: Option<NetId>,
    /// The step the player was on then, counted from 1.
    was_step: u16,
    /// What there is to say of the attempt beside what the server says, once.
    said: Option<Said>,
    /// Whether the list of them is open.
    is_open: bool,
    /// What there is to say in the list.
    hint: String,
    /// What was asked for in it, until that is taken.
    asked: Option<RunsAsk>,
    /// Whether the player began the challenge themselves, and whether it can begin again.
    chosen: (bool, bool),
    pub(crate) watch: Option<Watch>,
    /// What there is to tell the log.
    news: Vec<String>,
    /// Why a run could not be kept.
    problem: Option<String>,
}

/// Where a run is kept.
fn path_of((id, course): &(String, u32), which: Race) -> String {
    let name: String = id
        .chars()
        .take(LONGEST_NAME)
        .map(|letter| {
            if letter.is_ascii_alphanumeric() || letter == '-' {
                letter
            } else {
                '_'
            }
        })
        .collect();
    let which = if which == Race::Last { "last" } else { "best" };
    format!("{FOLDER}/{name}-{course:08x}-{which}.run")
}

/// A run in a few words: its time and its medal.
fn in_words(run: &Run) -> String {
    let medal = run.medal.map_or("no medal", Medal::word);
    format!("{:.1} seconds, {medal}", run.seconds)
}

impl Runs {
    /// The kept run a choice stands for.
    fn run(&self, which: Race) -> Option<&Arc<Run>> {
        match which {
            Race::Best => self.best.as_ref(),
            Race::Last => self.last.as_ref(),
            Race::Nobody => None,
        }
    }

    /// Whether the player is in a challenge.
    pub(crate) fn has_challenge(&self) -> bool {
        self.of.is_some()
    }

    /// Whether the player is in the middle of an attempt.
    fn is_under_way(&self) -> bool {
        let was = self.was.as_ref();
        was.is_some_and(|was| was.clock_s > 0.0 && was.finish.is_none())
    }

    /// What there is to tell the log since this was last asked.
    pub(crate) fn take_news(&mut self) -> Vec<String> {
        std::mem::take(&mut self.news)
    }

    /// Why a run could not be kept, once.
    pub(crate) fn take_problem(&mut self) -> Option<String> {
        self.problem.take()
    }

    fn open_books(&mut self, of: (String, u32), store: Option<&mut (dyn StoragePort + 'static)>) {
        *self = Self {
            news: std::mem::take(&mut self.news),
            player: self.player,
            ..Self::default()
        };
        if let Some(store) = store {
            let mut read = |which| {
                let bytes = read_now(store, &path_of(&of, which))?;
                Run::decode(&bytes).ok().map(Arc::new)
            };
            self.best = read(Race::Best);
            self.last = read(Race::Last);
        }
        if let Some(best) = &self.best {
            let words = in_words(best);
            self.news
                .push(format!("the best run of {} so far took {words}", of.0));
        }
        self.of = Some(of);
    }

    /// Takes in how the player's attempt stands and where they are drawn, `since_s` seconds
    /// after the server's last word of it, and keeps a run that was finished.
    pub(crate) fn follow(
        &mut self,
        status: &PlayerStatus,
        snapshot: &Snapshot,
        since_s: f64,
        race: Race,
        mut store: Option<&mut (dyn StoragePort + 'static)>,
    ) {
        let Some(now) = &status.attempt else {
            if self.of.is_some() {
                *self = Self::default();
            }
            return;
        };
        let of = (now.id.clone(), now.course);
        if self.of.as_ref() != Some(&of) {
            self.open_books(of, store.as_deref_mut());
        }
        if let Some(store) = store.as_deref_mut() {
            let failed = store.poll().into_iter().find_map(|a| a.result.err());
            if let Some(error) = failed {
                self.problem = Some(error.to_string());
            }
        }
        if status.activity == PlayerActivity::OnFoot {
            self.player = status.follow;
        }
        let before = self.was.replace(now.clone());
        let before_s = before.as_ref().map(|before| before.clock_s);
        let was_finished = before.is_some_and(|before| before.finish.is_some());
        // The clock went back: the attempt failed, or another begins.
        if before_s.is_some_and(|before_s| now.clock_s < before_s) {
            self.recorder = None;
            self.said = None;
        }
        let step = status.scenario_step.0;
        let stepped = step > self.was_step;
        self.was_step = step;
        let followed = status.follow.and_then(|own| {
            let entities = &snapshot.entities;
            entities.iter().find(|entity| entity.id == own)
        });
        if let Some(finish) = now.finish {
            if let Some(mut recorder) = self.recorder.take()
                && !was_finished
            {
                if let Some(own) = status.follow {
                    let entities = &snapshot.entities;
                    recorder.note(finish.seconds, status.activity, own, entities, true);
                }
                recorder.split(usize::from(status.scenario_step.1), finish.seconds);
                self.keep(recorder.finish(finish), store);
            }
            return;
        }
        if now.clock_s <= 0.0 {
            return;
        }
        let Some(followed) = followed else {
            return;
        };
        let begins = before_s.is_some_and(|before_s| before_s > now.clock_s || before_s <= 0.0);
        if self.recorder.is_none() && begins && now.clock_s < BEGINS_WITHIN_S {
            self.recorder = Some(Recorder::new(&followed.transform));
        }
        let Some(recorder) = &mut self.recorder else {
            return;
        };
        let drawn_s = f64::from(now.clock_s) + since_s.clamp(-DRAWN_WITHIN_S, DRAWN_WITHIN_S);
        recorder.note(
            drawn_s.max(0.0) as f32,
            status.activity,
            followed.id,
            &snapshot.entities,
            false,
        );
        if stepped && step > 1 {
            let done = usize::from(step) - 1;
            recorder.split(done, now.clock_s);
            self.news
                .push(format!("step {done} done after {:.1} seconds", now.clock_s));
            let split_s = self.run(race).and_then(|run| run.splits_s.get(done - 1));
            // The first step is the start line.
            self.said = split_s.filter(|_| done > 1).map(|split_s| Said {
                words: gap_words(f64::from(now.clock_s - split_s), race),
                finished: false,
            });
        }
    }

    /// Keeps a finished run as the last, and as the best if it is.
    fn keep(&mut self, run: Run, store: Option<&mut (dyn StoragePort + 'static)>) {
        let run = Arc::new(run);
        let before_s = self.best.as_ref().map(|best| best.seconds);
        let is_best = before_s.is_none_or(|before_s| run.seconds < before_s);
        let words = match before_s {
            None => "It is your first time here.".to_owned(),
            Some(before_s) if is_best => {
                format!("A new best, by {:.1} seconds.", before_s - run.seconds)
            }
            Some(before_s) => format!("Your best is {before_s:.1} seconds."),
        };
        self.said = Some(Said {
            words,
            finished: true,
        });
        let words = in_words(&run);
        self.last = Some(run.clone());
        if is_best {
            self.best = Some(run.clone());
        }
        let Some(of) = &self.of else {
            return;
        };
        let place = if is_best { "best and last" } else { "last" };
        self.news.push(format!(
            "the run of {} took {words}; kept as the {place}",
            of.0
        ));
        if let Some(store) = store {
            let bytes = run.encode();
            if is_best {
                store.write(&path_of(of, Race::Best), bytes.clone());
            }
            store.write(&path_of(of, Race::Last), bytes);
        }
    }

    /// The ghost to draw now, if one is raced: where the run was as long after its start as the
    /// player is after theirs. It waits at the start until they go.
    pub(crate) fn ghost(&self, race: Race, since_s: f64) -> Option<RunMoment> {
        let was = self.was.as_ref().filter(|was| was.finish.is_none())?;
        if self.watch.is_some() {
            return None;
        }
        let run = self.run(race)?;
        let clock_s = f64::from(was.clock_s);
        let drawn_s = if clock_s > 0.0 {
            clock_s + since_s.clamp(-DRAWN_WITHIN_S, DRAWN_WITHIN_S)
        } else {
            0.0
        };
        Some(as_now(run.at(drawn_s)?, run.player(), self.player))
    }

    /// What there is to say of the attempt after what the server says: how far ahead of the
    /// ghost the player is, or how the run compares. It is said once.
    pub(crate) fn take_said(&mut self) -> Option<Said> {
        self.said.take()
    }

    /// Opens the list of runs. `can_begin_again` is whether the challenge is one the player
    /// began and can begin again. Returns false where there is no challenge.
    pub(crate) fn open(&mut self, can_begin_again: bool) -> bool {
        self.hint.clear();
        let is_chosen = self.was.as_ref().is_some_and(|was| was.chosen);
        self.chosen = (is_chosen, is_chosen && can_begin_again);
        self.is_open = self.has_challenge();
        self.is_open
    }

    /// Whether the list of runs is open.
    pub(crate) fn is_open(&self) -> bool {
        self.is_open
    }

    /// What was asked for in the list that is not about runs, once.
    pub(crate) fn take_asked(&mut self) -> Option<RunsAsk> {
        self.asked.take()
    }

    /// What there is to choose, each with what it does.
    fn offers(&self, race: Race) -> Vec<(String, Chosen)> {
        let mut offers = vec![(format!("Race against: {}", race.words()), Chosen::Race)];
        if let Some(best) = &self.best {
            let words = format!("Watch your best run: {}", in_words(best));
            offers.push((words, Chosen::Watch(Race::Best)));
        }
        if let Some(last) = &self.last {
            let words = format!("Watch your last run: {}", in_words(last));
            offers.push((words, Chosen::Watch(Race::Last)));
        }
        let asks = [
            (self.chosen.1, "Begin again", RunsAsk::Again),
            (self.chosen.0, "Leave this challenge", RunsAsk::Leave),
            (true, "Other challenges", RunsAsk::Others),
        ];
        let asks = asks.into_iter().filter(|(is_there, ..)| *is_there);
        offers.extend(asks.map(|(_, words, ask)| (words.to_owned(), Chosen::Ask(ask))));
        offers
    }

    /// The open list: the challenge, what there is to say, and the choices, each after its number.
    pub(crate) fn lines(&self, title: &str, race: Race) -> Vec<String> {
        let hint = match &self.best {
            _ if !self.hint.is_empty() => self.hint.clone(),
            Some(best) => format!("Your best: {}", in_words(best)),
            None => "You have not finished this challenge yet".to_owned(),
        };
        let mut lines = vec![title.to_owned(), hint];
        let offers = self.offers(race).into_iter().enumerate();
        lines.extend(offers.map(|(place, (words, _))| format!("{} {words}", place + 1)));
        lines.push("0 Back to the game".to_owned());
        lines
    }

    /// Takes a key pressed while the list is open.
    pub(crate) fn press(&mut self, key: Key, settings: &mut Settings) {
        let number = match key {
            Key::Escape | Key::U => 0,
            other => match crate::play::digit(other) {
                Some(number) => usize::from(number),
                None => return,
            },
        };
        let Some(place) = number.checked_sub(1) else {
            self.is_open = false;
            return;
        };
        let chosen = self.offers(settings.race).into_iter().nth(place);
        match chosen.map(|(_, chosen)| chosen) {
            Some(Chosen::Ask(ask)) => {
                self.asked = Some(ask);
                self.is_open = false;
            }
            Some(Chosen::Race) => settings.race = settings.race.next(),
            Some(Chosen::Watch(_)) if self.is_under_way() => {
                "Finish this attempt first".clone_into(&mut self.hint);
            }
            Some(Chosen::Watch(which)) => {
                if let Some(watch) = self
                    .run(which)
                    .and_then(|run| Watch::new(run.clone(), which, self.player))
                {
                    self.watch = Some(watch);
                    self.is_open = false;
                    self.news.push(format!("watching {}", which.words()));
                }
            }
            None => {}
        }
    }
}

/// A moment of a run with whoever was the player in it as they are known now.
fn as_now(moment: RunMoment, was: Option<NetId>, is: Option<NetId>) -> RunMoment {
    match was.zip(is) {
        Some((was, is)) => moment.with(was, is),
        None => moment,
    }
}

/// How a player stands against what they race, `gap_s` seconds behind it.
fn gap_words(gap_s: f64, race: Race) -> String {
    let whom = race.words();
    if gap_s.abs() < LEVEL_S {
        format!("Level with {whom}")
    } else if gap_s < 0.0 {
        format!("{:.1} s ahead of {whom}", -gap_s)
    } else {
        format!("{gap_s:.1} s behind {whom}")
    }
}

#[cfg(test)]
mod tests;
