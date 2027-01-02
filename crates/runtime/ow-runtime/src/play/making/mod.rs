//! Making challenges and missions in the game: laying one out, trying it, keeping it and
//! passing it on. What is special to a mission is in [`mission`].
//!
//! Whoever makes one goes where it is to lead and puts places down. All of it is the
//! client's: the server hears of a challenge as it is begun or shared, as a scenario file
//! like any other. What there is to choose stands in a list; what a choice asks of others
//! comes out of it as [`Deed`]s.

mod mission;
mod shelf;

use crate::play::digit;
use mission::{Desk, Wants, earlier_of};
pub(crate) use mission::{Mark, MarkKind};
use ow_port_platform::Key;
use ow_port_storage::StoragePort;
use ow_scenario::{
    Activity, Draft, DraftPlace, MAX_TITLE_CHARS, Medal, MissionDraft, PropKind, Scenario, Spot,
    Start, Trace, TraceSample, distance_m, minutes,
};
use ow_session::{AttemptStatus, ChallengeAsk, SharedChallenge};
use ow_weather::WeatherKind;
use shelf::Shelf;
use std::collections::VecDeque;

/// What a file with a challenge in it ends with.
pub(crate) const FILE_ENDING: &str = ".scenario";
/// How many lines of a longer list are shown at once.
///
/// With what is before and after them that makes ten, which fit the window of a phone.
const A_PAGE: usize = 6;
/// How far behind the start line players begin at least, in metres: outside of it, so that
/// they are there and looking before the clock runs.
const BEGINS_BEHIND_M: f64 = 11.0;
/// How far back the way somebody came is known, in places and in metres between two.
const TRAIL: (usize, f64) = (60, 1.0);
/// A move of more than this between two frames is none that was gone, in metres.
const JUMP_M: f64 = 50.0;
/// Whoever is in the air higher than this begins there and does not stand, in metres.
const ALOFT_FROM_M: f64 = 20.0;
/// The least metres of longitude in a degree that are divided by, near the poles.
const LEAST_M_PER_DEG: f64 = 1.0;
/// How many metres a degree of latitude has, near enough for a compass direction.
const M_PER_DEG: f64 = 111_195.0;

/// Where a player is and in what, as they lay a challenge out.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Here {
    pub(crate) place: DraftPlace,
    /// The vehicle they are in, if a challenge can put one like it out.
    pub(crate) vehicle: Option<PropKind>,
    /// How high they are above what is under them, in metres.
    pub(crate) above_m: f64,
}

/// How the world is around a player at a moment, for a mission that is made out of what they
/// do in it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Seen<'a> {
    /// The seconds of play.
    pub(crate) at_s: f64,
    pub(crate) weather: WeatherKind,
    /// The hour of the local day, 0 to 24.
    pub(crate) hour: f64,
    pub(crate) power_on: bool,
    /// How fast the ground is moving, in metres per second.
    pub(crate) shaking_m_s: f64,
    /// How high the sea stands, in metres.
    pub(crate) sea_m: f64,
    /// Whom they are talking to.
    pub(crate) talks_to: Option<&'a str>,
}

/// What a player's choices depend on, beside what is kept here.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Around<'a> {
    pub(crate) here: Option<Here>,
    pub(crate) seen: Option<Seen<'a>>,
    /// Whether the server is another machine, where others play.
    pub(crate) is_shared: bool,
    /// Whether files can be passed on and taken in.
    pub(crate) has_files: bool,
    /// What others share on the server.
    pub(crate) shared: &'a [SharedChallenge],
    /// The challenges the world has of its own, in any order.
    pub(crate) courses: &'a [Scenario],
    /// How the player's attempt at a challenge stands, if they are in one.
    pub(crate) attempt: Option<&'a AttemptStatus>,
    /// What the player goes by.
    pub(crate) name: &'a str,
}

/// Something that is done for a choice by others than the list.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Deed {
    /// Ask the server.
    Ask(ChallengeAsk),
    /// Give the player a file: its name, and what is in it.
    Give(String, String),
    /// Ask the player for files.
    TakeFiles,
    /// Have the player type a name.
    Name,
    /// Have the player write a line in their own language.
    Write,
    /// Tell the player something.
    Tell(String),
}

/// What is chosen from.
#[derive(Debug, Clone, PartialEq, Default)]
enum Page {
    #[default]
    Main,
    Making,
    /// The mission that is being made, which has sheets of its own.
    Mission,
    /// How the challenge that is being made is played, and what it is called.
    Details,
    Times,
    /// The player's own, from a number on.
    Mine(usize),
    One(String),
    ThrowAway(String),
    Share(String),
    /// What others share here, from a number on.
    Shared(usize),
    OneShared(u32),
    /// Those the world has of its own, from a number on, and one of them.
    Courses(usize),
    Course(String),
}

/// What a line of the list does.
#[derive(Debug, Clone, PartialEq)]
enum Act {
    Go(Page),
    New,
    NewMission,
    /// Follows what the player does, for a mission to be made of it.
    Follow,
    OfWhatTheyDid,
    StopFollowing,
    Again,
    Place,
    TakeBack,
    Vehicle,
    Size,
    Gold(bool),
    OwnTime,
    Name,
    Try,
    Leave,
    Finish,
    Play(String),
    Change(String),
    ThrowAway(String),
    ShareHere(String),
    ShareFile(String),
    BeginShared(u32),
    BeginCourse(String),
    Copy(u32),
    TakeDown(u32),
    TakeFiles,
}

/// A player's challenges, and the one they are making.
#[derive(Debug, Default)]
pub(crate) struct Workshop {
    draft: Option<Draft>,
    /// The short name the draft is kept under, once it is.
    kept_as: Option<String>,
    /// The short name of the draft that is being tried as it is now.
    trying: Option<String>,
    /// What the player asked for last, to begin it again.
    begun: Option<ChallengeAsk>,
    /// The mission that is being made, in place of a challenge.
    desk: Option<Desk>,
    /// What the player has done since they began to be followed, and the second of play of that.
    trace: Option<(Trace, f64)>,
    /// The short name of the mission that a player made and this one is on.
    on_mission: Option<String>,
    /// The player's challenges, once they have been looked for.
    shelf: Option<Shelf>,
    page: Option<Page>,
    hint: String,
    /// The way the player came, the newest last.
    trail: VecDeque<DraftPlace>,
    was_finished: bool,
}

type Store<'a> = Option<&'a mut (dyn StoragePort + 'static)>;

fn at(place: &DraftPlace) -> (f64, f64) {
    (place.latitude_deg, place.longitude_deg)
}

/// The compass direction from one place to another, in degrees from 0 to 360.
fn bearing_deg(from: (f64, f64), to: (f64, f64)) -> f64 {
    let north_m = (to.0 - from.0) * M_PER_DEG;
    let east_m = (to.1 - from.1) * (M_PER_DEG * from.0.to_radians().cos()).max(LEAST_M_PER_DEG);
    east_m.atan2(north_m).to_degrees().rem_euclid(360.0)
}

/// A vehicle in a word, as it stands after "by".
fn by_words(vehicle: Option<PropKind>) -> &'static str {
    vehicle.map_or("on foot", PropKind::word)
}

fn places_words(places: usize) -> String {
    if places == 1 {
        "1 place".to_owned()
    } else {
        format!("{places} places")
    }
}

/// How many places a challenge leads to and how far that is.
fn course_words(scenario: &Scenario) -> String {
    match Draft::of(scenario) {
        Some(draft) => {
            let places = places_words(draft.places().len().saturating_sub(1));
            let by = by_words(draft.vehicle());
            format!("{places}, {:.0} m, {by}", draft.length_m())
        }
        None => mission_words(scenario.steps.len(), scenario.plot.cast.len()),
    }
}

/// The challenges the world has, each with how far off it begins in metres, the nearest first.
fn courses_near<'a>(around: &Around<'a>) -> Vec<(&'a Scenario, f64)> {
    let here = around.here.map(|here| at(&here.place));
    let far_m = |course: &Scenario| {
        let start = course.start?;
        Some(distance_m(here?, (start.latitude_deg, start.longitude_deg)))
    };
    let mut near: Vec<_> = around
        .courses
        .iter()
        .map(|course| (course, far_m(course).unwrap_or_default()))
        .collect();
    near.sort_by(|a, b| a.1.total_cmp(&b.1));
    near
}

/// What there is to say of one of them: its length, and the time that is worth gold.
fn course_hint(course: &Scenario) -> String {
    match course.timing.medal_s(Medal::Gold) {
        Some(gold_s) => format!("{}. Gold: {}", course_words(course), minutes(gold_s)),
        None => course_words(course),
    }
}

/// How long a mission is and how many people it has.
fn mission_words(scenes: usize, people: usize) -> String {
    format!("A mission. Scenes: {scenes}, people: {people}")
}

/// Whether a mission can be played as it is.
fn is_whole(scenario: &Scenario) -> bool {
    MissionDraft::of(scenario).is_none_or(|draft| draft.problem().is_none())
}

fn shared_words(shared: &SharedChallenge) -> String {
    let SharedChallenge { title, by, .. } = shared;
    match &shared.best {
        Some((seconds, name)) => {
            format!(
                "{title}, by {by}: {} by {name}",
                minutes(f64::from(*seconds))
            )
        }
        None => format!("{title}, by {by}"),
    }
}

/// The lines of a longer list from a number on, with one to go on from there.
fn paged<T>(
    all: &[T],
    from: usize,
    offer: impl Fn(&T) -> (String, Act),
    page: impl Fn(usize) -> Page,
) -> Vec<(String, Act)> {
    let mut offers: Vec<_> = all.iter().skip(from).take(A_PAGE).map(offer).collect();
    if all.len() > from + A_PAGE {
        offers.push(("More".to_owned(), Act::Go(page(from + A_PAGE))));
    } else if from > 0 {
        offers.push(("Back to the first".to_owned(), Act::Go(page(0))));
    }
    offers
}

impl Workshop {
    /// Whether a challenge or a mission is being made.
    pub(crate) fn is_making(&self) -> bool {
        self.draft.is_some() || self.desk.is_some()
    }

    /// What the player is asked while they type something for what they make.
    pub(crate) fn question(&self) -> &'static str {
        self.desk
            .as_ref()
            .and_then(Desk::question)
            .unwrap_or("What is it called?")
    }

    /// Whether what the player does is followed, for a mission to be made of it.
    pub(crate) fn is_following(&self) -> bool {
        self.trace.is_some()
    }

    /// Whether the list is open.
    pub(crate) fn is_open(&self) -> bool {
        self.page.is_some()
    }

    /// Opens the list: at the challenge that is being made, if one is.
    pub(crate) fn open(&mut self) {
        self.hint.clear();
        self.page = Some(self.home());
        if let Some(desk) = &mut self.desk {
            desk.open();
        }
    }

    /// The page that the list begins at.
    fn home(&self) -> Page {
        if self.desk.is_some() {
            Page::Mission
        } else if self.draft.is_some() {
            Page::Making
        } else {
            Page::Main
        }
    }

    /// Whether the player's challenge can be begun again from its start.
    pub(crate) fn can_begin_again(&self) -> bool {
        self.begun.is_some()
    }

    /// Asks for the challenge the player began last to begin again.
    pub(crate) fn begin_again(&self) -> Vec<Deed> {
        self.begun.iter().cloned().map(Deed::Ask).collect()
    }

    /// Has the player leave the challenge they began.
    pub(crate) fn leave(&mut self) -> Vec<Deed> {
        self.page = None;
        self.trying = None;
        self.begun = None;
        vec![Deed::Ask(ChallengeAsk::Leave)]
    }

    /// The places of the challenge that is being laid out, for them to be shown, the start
    /// line first, or what there is of a mission. None while it is tried: the server shows
    /// where to go then.
    pub(crate) fn shown(&self) -> Vec<Mark> {
        if let Some(desk) = self.desk.as_ref().filter(|_| self.on_mission.is_none()) {
            return desk.marks();
        }
        let draft = self.draft.as_ref().filter(|_| self.trying.is_none());
        let places = draft.map_or(&[][..], Draft::places);
        let kinds = std::iter::once(MarkKind::Start).chain(std::iter::repeat(MarkKind::Place));
        let marks = places.iter().zip(kinds).map(|(place, kind)| Mark {
            at_deg: at(place),
            height_m: place.height_m,
            heading_deg: place.heading_deg,
            kind,
        });
        marks.collect()
    }

    fn shelf(&mut self, store: Store<'_>) -> &mut Shelf {
        self.shelf.get_or_insert_with(|| Shelf::open(store))
    }

    /// Keeps the draft as it is now, if there is enough of it.
    fn keep_draft(&mut self, mut store: Store<'_>) -> Result<Scenario, &'static str> {
        let scenario = match (&self.desk, &self.draft) {
            (Some(desk), _) => desk.draft.scenario(),
            (None, Some(draft)) => draft.scenario()?,
            (None, None) => return Err("There is nothing to keep"),
        };
        let before = self.kept_as.take();
        let shelf = self.shelf(store.as_deref_mut());
        if let Some(before) = before.filter(|before| *before != scenario.id) {
            shelf.throw_away(&before, store.as_deref_mut());
        }
        if !shelf.put(scenario.clone(), store) {
            return Err("You have as many as can be kept: throw one away first");
        }
        self.kept_as = Some(scenario.id.clone());
        Ok(scenario)
    }

    /// A name for a new challenge that none of the player's has yet.
    fn free_title(&self, wanted: &str) -> String {
        let is_free = |title: &str| {
            let id = Draft::new(title, "").id();
            let shelf = self.shelf.as_ref();
            shelf.is_none_or(|shelf| shelf.get(&id).is_none())
        };
        if is_free(wanted) {
            return wanted.to_owned();
        }
        // Room for the number at its end.
        let short: String = wanted.chars().take(MAX_TITLE_CHARS - 4).collect();
        (2..100)
            .map(|number| format!("{short} {number}"))
            .find(|title| is_free(title))
            .unwrap_or(short)
    }

    /// Takes in where the player is and how their attempt stands. Returns something to tell
    /// them.
    pub(crate) fn follow(&mut self, around: &Around<'_>, mut store: Store<'_>) -> Option<String> {
        self.shelf(store.as_deref_mut());
        self.follow_deeds(around);
        if let Some(here) = around
            .here
            .filter(|here| here.place.activity != Activity::Airborne)
        {
            let far_m = self
                .trail
                .back()
                .map(|last| distance_m(at(last), at(&here.place)));
            if far_m.is_some_and(|far_m| far_m > JUMP_M) {
                self.trail.clear();
            }
            if far_m.is_none_or(|far_m| far_m >= TRAIL.1) {
                self.trail.push_back(here.place);
                if self.trail.len() > TRAIL.0 {
                    self.trail.pop_front();
                }
            }
        }
        let finish = around
            .attempt
            .filter(|attempt| attempt.chosen)
            .and_then(|attempt| Some((attempt.id.clone(), attempt.finish?)));
        let was_finished = std::mem::replace(&mut self.was_finished, finish.is_some());
        let (id, finish) = finish.filter(|_| !was_finished)?;
        self.finished(&id, f64::from(finish.seconds), store)
    }

    /// Takes in what the player is doing, if it is followed.
    fn follow_deeds(&mut self, around: &Around<'_>) {
        /// How often that is looked at, in seconds.
        const EVERY_S: f64 = 0.5;
        let (Some((trace, since_s)), Some(here), Some(seen)) =
            (&mut self.trace, around.here, around.seen)
        else {
            return;
        };
        let at_s = seen.at_s - *since_s;
        if trace.at_s() > 0.0 && at_s - trace.at_s() < EVERY_S {
            return;
        }
        trace.see(&TraceSample {
            at_s,
            spot: Spot {
                latitude_deg: here.place.latitude_deg,
                longitude_deg: here.place.longitude_deg,
                heading_deg: here.place.heading_deg,
                height_m: here.place.height_m,
            },
            activity: here.place.activity,
            vehicle: here.vehicle,
            weather: seen.weather,
            hour: seen.hour,
            power_on: seen.power_on,
            shaking_m_s: seen.shaking_m_s,
            sea_m: seen.sea_m,
            talks_to: seen.talks_to,
        });
    }

    /// Notes that the player is on a mission that a player made, or on none any more.
    pub(crate) fn is_on(&mut self, id: Option<&str>) {
        self.on_mission = id.map(str::to_owned);
    }

    /// Notes that the mission the player was on is over after so many seconds, and whether it
    /// came to an ending. Returns what to tell them.
    pub(crate) fn mission_over(
        &mut self,
        has_ended: bool,
        seconds: f64,
        store: Store<'_>,
    ) -> Option<String> {
        let id = self.on_mission.take()?;
        if !has_ended {
            return None;
        }
        let is_tried = self.trying.take_if(|trying| *trying == id).is_some();
        let Some(desk) = self.desk.as_mut().filter(|_| is_tried) else {
            return self.finished(&id, seconds, store);
        };
        let counts = desk.ended(seconds);
        let _ = self.keep_draft(store);
        counts.then(|| "You came to its end. You can share it now".to_owned())
    }

    /// Notes that the player finished a challenge in so many seconds.
    fn finished(&mut self, id: &str, seconds: f64, mut store: Store<'_>) -> Option<String> {
        if self.trying.as_deref() == Some(id) {
            let draft = self.draft.as_mut()?;
            draft.tried(seconds);
            let gold = minutes(draft.gold_s());
            let _ = self.keep_draft(store);
            return Some(format!("You can share it now. Gold is for {gold} or less"));
        }
        // Only what they began from their own file is theirs to note a time in.
        let Some(ChallengeAsk::Begin(text)) = &self.begun else {
            return None;
        };
        let text = text.clone();
        let shelf = self.shelf(store.as_deref_mut());
        let mut scenario = shelf.get(id).filter(|kept| kept.to_text() == text)?.clone();
        if scenario.tried_s.is_some_and(|tried_s| tried_s <= seconds) {
            return None;
        }
        scenario.tried_s = Some((seconds * 100.0).round() / 100.0);
        self.begun = Some(ChallengeAsk::Begin(scenario.to_text()));
        self.shelf(None).put(scenario, store);
        None
    }

    /// Where players begin a challenge whose start line is here: a little way back along the
    /// way the player came, or in the air they fall through.
    fn begins(&self, here: &Here) -> Start {
        let place = here.place;
        let mut start = Start {
            latitude_deg: place.latitude_deg,
            longitude_deg: place.longitude_deg,
            heading_deg: place.heading_deg,
            aloft_m: None,
            deck_m: place.height_m,
        };
        if place.activity == Activity::Airborne && here.vehicle.is_none() {
            start.aloft_m = Some(here.above_m).filter(|above_m| *above_m > 0.0);
            start.deck_m = None;
            return start;
        }
        let behind = self
            .trail
            .iter()
            .rev()
            .find(|back| distance_m(at(back), at(&place)) >= BEGINS_BEHIND_M)
            // Whoever came less far begins where they came from.
            .or(self.trail.front())
            .filter(|back| distance_m(at(back), at(&place)) >= TRAIL.1);
        if let Some(back) = behind {
            start.latitude_deg = back.latitude_deg;
            start.longitude_deg = back.longitude_deg;
            start.heading_deg = bearing_deg(at(back), at(&place));
            start.deck_m = back.height_m;
        }
        start
    }

    /// Puts the next place down where the player is. Returns what to tell them of it.
    fn put_down(&mut self, around: &Around<'_>) -> Result<String, &'static str> {
        let here = around.here.ok_or("Wait until you are somewhere")?;
        let begins = self.begins(&here);
        let draft = self.draft.as_mut().ok_or("There is nothing to add to")?;
        let before_m = draft.length_m();
        draft.add(here.place, begins, here.vehicle)?;
        let count = draft.places().len() - 1;
        Ok(if count == 0 {
            "The start line is here. Go to where the first place is to be".to_owned()
        } else {
            let far_m = draft.length_m() - before_m;
            format!("Place {count} is here, {far_m:.0} m from the last")
        })
    }

    /// What there is to choose on a page, each with what it does.
    fn offers(&self, page: &Page, around: &Around<'_>) -> Vec<(String, Act)> {
        let mine = self
            .shelf
            .as_ref()
            .map_or(&[][..], |shelf| &shelf.scenarios);
        let is_in_one = around.attempt.is_some_and(|attempt| attempt.chosen);
        let is_on_mission = self.on_mission.is_some();
        let mut offers = Vec::new();
        let mut offer = |words: String, act: Act| offers.push((words, act));
        match page {
            Page::Main => {
                if is_on_mission {
                    if self.begun.is_some() {
                        offer("Begin it again".to_owned(), Act::Again);
                    }
                    offer("Leave this mission".to_owned(), Act::Leave);
                } else if let Some((trace, _)) = &self.trace {
                    offer(
                        format!(
                            "Make a mission of what you did. Noted so far: {}",
                            trace.moves()
                        ),
                        Act::OfWhatTheyDid,
                    );
                    offer("Forget what you did".to_owned(), Act::StopFollowing);
                } else {
                    if !around.courses.is_empty() && !is_in_one {
                        offer(
                            format!("Against the clock, all over: {}", around.courses.len()),
                            Act::Go(Page::Courses(0)),
                        );
                    }
                    offer("Make a challenge from here".to_owned(), Act::New);
                    offer("Make a mission from here".to_owned(), Act::NewMission);
                    offer(
                        "Make a mission of what you do from now on".to_owned(),
                        Act::Follow,
                    );
                }
                if !mine.is_empty() {
                    offer(format!("Yours: {}", mine.len()), Act::Go(Page::Mine(0)));
                }
                if around.is_shared {
                    offer(
                        format!("Shared on this server: {}", around.shared.len()),
                        Act::Go(Page::Shared(0)),
                    );
                }
                if around.has_files {
                    offer(
                        "Take in a challenge or mission from a file".to_owned(),
                        Act::TakeFiles,
                    );
                }
                if is_in_one {
                    offer("Leave this challenge".to_owned(), Act::Leave);
                }
            }
            Page::Mission => {}
            Page::Making => {
                let Some(draft) = &self.draft else {
                    return offers;
                };
                offer(
                    if draft.places().is_empty() {
                        "Put the start line here".to_owned()
                    } else {
                        "Put the next place here".to_owned()
                    },
                    Act::Place,
                );
                offer("Take back the last place".to_owned(), Act::TakeBack);
                let is_going = around
                    .attempt
                    .is_some_and(|attempt| attempt.finish.is_none());
                if is_in_one && is_going && self.trying.is_some() {
                    offer("Leave this challenge".to_owned(), Act::Leave);
                } else {
                    offer("Try it".to_owned(), Act::Try);
                }
                let words = "Vehicle, size, medals and name".to_owned();
                offer(words, Act::Go(Page::Details));
                offer("Share it".to_owned(), Act::Go(Page::Share(draft.id())));
                offer("Keep it and stop making it".to_owned(), Act::Finish);
            }
            Page::Details => {
                let Some(draft) = &self.draft else {
                    return offers;
                };
                offer(
                    match draft.vehicle() {
                        Some(vehicle) => format!("Vehicle: {}", vehicle.name()),
                        None => "Vehicle: none".to_owned(),
                    },
                    Act::Vehicle,
                );
                offer(
                    format!("Reached within: {:.0} m", draft.size_m()),
                    Act::Size,
                );
                offer(
                    format!("Time for gold: {}", minutes(draft.gold_s())),
                    Act::Go(Page::Times),
                );
                offer(format!("Name: {}", draft.title), Act::Name);
            }
            Page::Times => {
                offer("More time".to_owned(), Act::Gold(true));
                offer("Less time".to_owned(), Act::Gold(false));
                offer("By your own best time".to_owned(), Act::OwnTime);
            }
            Page::Mine(from) => {
                let one = |scenario: &Scenario| {
                    let page = Page::One(scenario.id.clone());
                    (scenario.title.clone(), Act::Go(page))
                };
                return paged(mine, *from, one, Page::Mine);
            }
            Page::One(id) => {
                if mine.iter().any(|it| it.id == *id && is_whole(it)) {
                    offer("Play it".to_owned(), Act::Play(id.clone()));
                }
                offer("Change it".to_owned(), Act::Change(id.clone()));
                offer("Share it".to_owned(), Act::Go(Page::Share(id.clone())));
                offer(
                    "Throw it away".to_owned(),
                    Act::Go(Page::ThrowAway(id.clone())),
                );
            }
            Page::ThrowAway(id) => {
                offer("Yes, throw it away".to_owned(), Act::ThrowAway(id.clone()));
            }
            Page::Share(id) => {
                let is_tried = |scenario: &Scenario| scenario.tried_s.is_some();
                let kept = mine.iter().find(|scenario| scenario.id == *id);
                if kept.is_some_and(is_tried) {
                    if around.is_shared {
                        let words = "With everybody on this server".to_owned();
                        offer(words, Act::ShareHere(id.clone()));
                    }
                    if around.has_files {
                        offer("As a file".to_owned(), Act::ShareFile(id.clone()));
                    }
                }
            }
            Page::Shared(from) => {
                let one = |shared: &SharedChallenge| {
                    let page = Page::OneShared(shared.number);
                    (shared_words(shared), Act::Go(page))
                };
                return paged(around.shared, *from, one, Page::Shared);
            }
            Page::Courses(from) => {
                let one = |(course, far_m): &(&Scenario, f64)| {
                    let words = format!("{}: {:.1} km", course.title, far_m / 1_000.0);
                    (words, Act::Go(Page::Course(course.id.clone())))
                };
                return paged(&courses_near(around), *from, one, Page::Courses);
            }
            Page::Course(id) => offer(
                "Go there and begin".to_owned(),
                Act::BeginCourse(id.clone()),
            ),
            Page::OneShared(number) => {
                offer("Play it".to_owned(), Act::BeginShared(*number));
                offer("Keep it with yours".to_owned(), Act::Copy(*number));
                let shared = around.shared.iter().find(|one| one.number == *number);
                if shared.is_some_and(|shared| shared.own) {
                    offer("Stop sharing it".to_owned(), Act::TakeDown(*number));
                }
            }
        }
        offers
    }

    /// What a page is called and what there is to say about it.
    fn heading(&self, page: &Page, around: &Around<'_>) -> (String, String) {
        let kept = |id: &String| self.shelf.as_ref().and_then(|shelf| shelf.get(id));
        let of = |id: &String| {
            let scenario = kept(id);
            let title = scenario.map_or(String::new(), |scenario| scenario.title.clone());
            (title, scenario)
        };
        match page {
            Page::Main => (
                "Challenges and missions".to_owned(),
                if self.is_following() {
                    "Play on: what you do is noted"
                } else {
                    "Lay out a race against the clock, or tell a story"
                }
                .to_owned(),
            ),
            Page::Mission => (String::new(), String::new()),
            Page::Making => {
                let Some(draft) = &self.draft else {
                    return (String::new(), String::new());
                };
                let hint = match draft.places().len() {
                    0 => "Go to where it is to begin".to_owned(),
                    1 => "Go to where the first place is to be".to_owned(),
                    count => {
                        let places = places_words(count - 1);
                        let far_m = draft.length_m();
                        match draft.tried_s() {
                            Some(tried_s) => {
                                format!("{places}, {far_m:.0} m. Your best: {tried_s:.1} s")
                            }
                            None => format!("{places}, {far_m:.0} m. Not tried yet"),
                        }
                    }
                };
                (draft.title.clone(), hint)
            }
            Page::Details => {
                let title = self.draft.as_ref().map(|draft| draft.title.clone());
                let hint = "How it is played, and what it is called";
                (title.unwrap_or_default(), hint.to_owned())
            }
            Page::Times => {
                let timing = self.draft.as_ref().map(Draft::timing).unwrap_or_default();
                let words = Medal::ALL.map(|medal| {
                    let time = timing.medal_s(medal).unwrap_or_default();
                    format!("{} {}", medal.word(), minutes(time))
                });
                ("Times to beat".to_owned(), words.join(", "))
            }
            Page::Mine(_) => (
                "Your challenges and missions".to_owned(),
                "Choose one".to_owned(),
            ),
            Page::One(id) => {
                let (title, scenario) = of(id);
                (title, scenario.map(course_words).unwrap_or_default())
            }
            Page::ThrowAway(id) => {
                let hint = "It cannot be brought back".to_owned();
                (of(id).0, hint)
            }
            Page::Share(id) => {
                let (title, scenario) = of(id);
                let hint = if scenario.is_some_and(|scenario| scenario.tried_s.is_some()) {
                    if around.is_shared || around.has_files {
                        "Who is it for?"
                    } else {
                        "There is nobody here to share it with"
                    }
                } else {
                    "Finish it once yourself, so that others can too"
                };
                (title, hint.to_owned())
            }
            Page::Shared(_) if around.shared.is_empty() => (
                "Shared on this server".to_owned(),
                "Nobody shares one here yet".to_owned(),
            ),
            Page::Shared(_) => (
                "Shared on this server".to_owned(),
                "Choose one, with its best time here".to_owned(),
            ),
            Page::Courses(_) => (
                "Against the clock".to_owned(),
                "The nearest first. You are taken to the start".to_owned(),
            ),
            Page::Course(id) => {
                let course = around.courses.iter().find(|course| course.id == *id);
                course.map_or((String::new(), String::new()), |course| {
                    (course.title.clone(), course_hint(course))
                })
            }
            Page::OneShared(number) => {
                let shared = around.shared.iter().find(|one| one.number == *number);
                shared.map_or((String::new(), String::new()), |shared| {
                    if shared.endings > 0 {
                        let hint = mission_words(shared.places as usize, shared.people as usize);
                        return (shared_words(shared), hint);
                    }
                    let places = places_words(shared.places as usize);
                    let by = by_words(shared.vehicle);
                    let hint = format!("{places}, {:.0} m, {by}", shared.length_m);
                    (shared_words(shared), hint)
                })
            }
        }
    }

    /// The open list: what it is of, what there is to say, and the choices, each after its
    /// number. Empty when it is closed.
    pub(crate) fn lines(&self, around: &Around<'_>) -> Vec<String> {
        let Some(page) = &self.page else {
            return Vec::new();
        };
        if let (Page::Mission, Some(desk)) = (page, &self.desk) {
            return desk.lines(self.on_mission.is_some());
        }
        let (title, hint) = self.heading(page, around);
        let hint = if self.hint.is_empty() {
            hint
        } else {
            self.hint.clone()
        };
        let mut lines = vec![title, hint];
        let offers = self.offers(page, around).into_iter().enumerate();
        lines.extend(offers.map(|(place, (words, _))| format!("{} {words}", place + 1)));
        lines.push(if matches!(page, Page::Main | Page::Making) {
            "0 Back to the game".to_owned()
        } else {
            "0 Back".to_owned()
        });
        lines
    }

    /// The page before another.
    fn before(&self, page: &Page) -> Option<Page> {
        match page {
            Page::Main | Page::Making | Page::Mission => None,
            Page::Details => Some(Page::Making),
            Page::Times => Some(Page::Details),
            Page::Mine(_) | Page::Shared(_) | Page::Courses(_) => Some(Page::Main),
            Page::Course(_) => Some(Page::Courses(0)),
            Page::One(_) => Some(Page::Mine(0)),
            Page::ThrowAway(id) => Some(Page::One(id.clone())),
            Page::Share(_) if self.is_making() => Some(self.home()),
            Page::Share(id) => Some(Page::One(id.clone())),
            Page::OneShared(_) => Some(Page::Shared(0)),
        }
    }

    /// Takes a key pressed while the list is open.
    pub(crate) fn press(&mut self, key: Key, around: &Around<'_>, store: Store<'_>) -> Vec<Deed> {
        let Some(page) = self.page.clone() else {
            return Vec::new();
        };
        let number = match key {
            Key::U => {
                self.page = None;
                return Vec::new();
            }
            Key::Escape => 0,
            other => match digit(other) {
                Some(number) => usize::from(number),
                None => return Vec::new(),
            },
        };
        self.hint.clear();
        if page == Page::Mission {
            return self.press_desk(number, around, store);
        }
        if number == 0 {
            self.page = self.before(&page);
            return Vec::new();
        }
        let act = self
            .offers(&page, around)
            .into_iter()
            .nth(number - 1)
            .map(|(_, act)| act);
        act.map_or(Vec::new(), |act| self.act(act, around, store))
    }

    /// Takes a number on the sheets of the mission that is being made.
    fn press_desk(&mut self, number: usize, around: &Around<'_>, store: Store<'_>) -> Vec<Deed> {
        let Some(desk) = &mut self.desk else {
            self.page = None;
            return Vec::new();
        };
        let id = desk.draft.id();
        let others = self.shelf.iter().flat_map(|shelf| &shelf.scenarios);
        desk.earlier = earlier_of(others.filter(|it| it.id != id));
        let wants = desk.press(number, self.on_mission.is_some(), around.here.as_ref());
        let kept = self.keep_draft(store);
        if let (Err(problem), Some(desk)) = (kept, &mut self.desk) {
            problem.clone_into(&mut desk.hint);
        }
        match wants {
            Wants::Nothing => {}
            Wants::Close => self.page = None,
            Wants::Type { is_name } => {
                self.page = None;
                return vec![if is_name { Deed::Name } else { Deed::Write }];
            }
            Wants::Try(scenario) => {
                self.trying = Some(scenario.id.clone());
                return self.begin(ChallengeAsk::Begin(scenario.to_text()));
            }
            Wants::Leave => return self.leave(),
            Wants::Share => {
                let id = self.desk.as_ref().map(|desk| desk.draft.id().to_owned());
                self.page = id.map(Page::Share);
            }
            Wants::Finish => {
                let title = self.desk.take().map(|desk| desk.draft.title().to_owned());
                self.kept_as = None;
                self.trying = None;
                self.page = None;
                let title = title.unwrap_or_default();
                return vec![Deed::Tell(format!("{title} is with yours"))];
            }
        }
        Vec::new()
    }

    /// Goes on making a mission.
    fn work_on(&mut self, draft: MissionDraft, kept_as: Option<String>) {
        self.desk = Some(Desk::on(draft));
        self.kept_as = kept_as;
        self.trying = None;
        self.page = Some(Page::Mission);
    }

    /// Has the server take the player to the start of a scenario that the world has for them.
    pub(crate) fn take_to(&mut self, scenario: &str) -> Vec<Deed> {
        self.trying = None;
        self.begin(ChallengeAsk::Begin(scenario.to_owned()))
    }

    /// Has the server take the player to the start of a challenge.
    fn begin(&mut self, ask: ChallengeAsk) -> Vec<Deed> {
        self.page = None;
        self.was_finished = false;
        self.begun = Some(ask.clone());
        vec![Deed::Ask(ask)]
    }

    fn act(&mut self, act: Act, around: &Around<'_>, mut store: Store<'_>) -> Vec<Deed> {
        // What has another course is no longer what is being tried.
        if matches!(
            act,
            Act::Place | Act::TakeBack | Act::Vehicle | Act::Size | Act::New | Act::Change(_)
        ) {
            self.trying = None;
        }
        match act {
            Act::Go(page) => {
                if let Page::Share(_) | Page::Mine(_) | Page::Making = page {
                    self.shelf(store.as_deref_mut());
                }
                if let (Page::Share(_), true) = (&page, self.is_making())
                    && let Err(problem) = self.keep_draft(store)
                {
                    problem.clone_into(&mut self.hint);
                    return Vec::new();
                }
                self.page = Some(page);
            }
            Act::New => {
                self.shelf(store);
                self.draft = Some(Draft::new(&self.free_title("My challenge"), around.name));
                self.kept_as = None;
                self.page = Some(Page::Making);
            }
            Act::NewMission => {
                let Some(here) = around.here else {
                    "Wait until you are somewhere".clone_into(&mut self.hint);
                    return Vec::new();
                };
                self.shelf(store.as_deref_mut());
                let title = self.free_title("My mission");
                self.desk = Some(Desk::new(&title, around.name, &here));
                self.kept_as = None;
                self.trying = None;
                self.page = Some(Page::Mission);
                let _ = self.keep_draft(store);
            }
            Act::Follow => {
                let Some(seen) = around.seen else {
                    "Wait until you are somewhere".clone_into(&mut self.hint);
                    return Vec::new();
                };
                self.trace = Some((Trace::new(), seen.at_s));
                self.page = None;
                let words =
                    "What you do from now on is noted. Come back here to make a mission of it";
                return vec![Deed::Tell(words.to_owned())];
            }
            Act::OfWhatTheyDid => {
                self.shelf(store.as_deref_mut());
                let title = self.free_title("My mission");
                let trace = self.trace.as_ref();
                match trace.map(|(trace, _)| trace.draft(&title, around.name)) {
                    Some(Ok(draft)) => {
                        self.trace = None;
                        self.work_on(draft, None);
                        let _ = self.keep_draft(store);
                    }
                    Some(Err(problem)) => problem.clone_into(&mut self.hint),
                    None => {}
                }
            }
            Act::StopFollowing => self.trace = None,
            Act::Again => {
                self.page = None;
                return self.begin_again();
            }
            Act::Place => match self.put_down(around) {
                Ok(words) => {
                    // They go on to the next.
                    self.page = None;
                    let _ = self.keep_draft(store);
                    return vec![Deed::Tell(words)];
                }
                Err(problem) => problem.clone_into(&mut self.hint),
            },
            Act::TakeBack => {
                let had = self.draft.as_mut().is_some_and(Draft::take_back);
                if !had {
                    "There is none to take back".clone_into(&mut self.hint);
                }
                let _ = self.keep_draft(store);
            }
            Act::Vehicle | Act::Size | Act::Gold(_) | Act::OwnTime => {
                if let Some(draft) = &mut self.draft {
                    match act {
                        Act::Vehicle => draft.next_vehicle(),
                        Act::Size => draft.next_size(),
                        Act::Gold(longer) => draft.change_gold(longer),
                        _ if draft.tried_s().is_none() => {
                            "You have not finished it yet".clone_into(&mut self.hint);
                        }
                        _ => draft.forget_gold(),
                    }
                }
                let _ = self.keep_draft(store);
            }
            Act::Name => {
                self.page = None;
                return vec![Deed::Name];
            }
            Act::Try => match self.keep_draft(store) {
                Ok(scenario) => {
                    self.trying = Some(scenario.id.clone());
                    return self.begin(ChallengeAsk::Begin(scenario.to_text()));
                }
                Err(problem) => problem.clone_into(&mut self.hint),
            },
            Act::Leave => return self.leave(),
            Act::Finish => {
                let words = match self.keep_draft(store) {
                    Ok(scenario) => format!("{} is with yours", scenario.title),
                    Err(problem) if self.has_enough() => {
                        problem.clone_into(&mut self.hint);
                        return Vec::new();
                    }
                    Err(_) => "There was nothing to keep".to_owned(),
                };
                self.draft = None;
                self.kept_as = None;
                self.trying = None;
                self.page = None;
                return vec![Deed::Tell(words)];
            }
            Act::Play(id) => {
                let kept = self.shelf(store).get(&id).map(Scenario::to_text);
                if let Some(text) = kept {
                    self.trying = None;
                    return self.begin(ChallengeAsk::Begin(text));
                }
            }
            Act::Change(id) => {
                // What was being made is with the others already.
                let kept = self.shelf(store).get(&id);
                if let Some(mission) = kept.and_then(MissionDraft::of) {
                    self.work_on(mission, Some(id));
                    return Vec::new();
                }
                match kept.and_then(Draft::of) {
                    Some(draft) => {
                        self.draft = Some(draft);
                        self.kept_as = Some(id);
                        self.page = Some(Page::Making);
                    }
                    None => {
                        "It was not made in the game and cannot be changed here"
                            .clone_into(&mut self.hint);
                    }
                }
            }
            Act::ThrowAway(id) => {
                self.shelf(store.as_deref_mut()).throw_away(&id, store);
                if self.kept_as.as_ref() == Some(&id) {
                    self.draft = None;
                    self.desk = None;
                    self.kept_as = None;
                    self.trying = None;
                }
                "It is gone".clone_into(&mut self.hint);
                self.page = Some(Page::Main);
            }
            Act::ShareHere(id) => {
                let kept = self.shelf(store).get(&id).map(Scenario::to_text);
                self.page = None;
                return kept
                    .map(|text| Deed::Ask(ChallengeAsk::Share(text)))
                    .into_iter()
                    .collect();
            }
            Act::ShareFile(id) => {
                let kept = self.shelf(store).get(&id).map(Scenario::to_text);
                self.page = None;
                return kept
                    .map(|text| Deed::Give(format!("{id}{FILE_ENDING}"), text))
                    .into_iter()
                    .collect();
            }
            Act::BeginCourse(id) => {
                let course = around.courses.iter().find(|course| course.id == id);
                if let Some(course) = course {
                    return self.take_to(&course.to_text());
                }
            }
            Act::BeginShared(number) => {
                self.trying = None;
                return self.begin(ChallengeAsk::BeginShared(number));
            }
            Act::Copy(number) => {
                self.page = None;
                return vec![Deed::Ask(ChallengeAsk::Copy(number))];
            }
            Act::TakeDown(number) => {
                self.page = None;
                return vec![Deed::Ask(ChallengeAsk::TakeDown(number))];
            }
            Act::TakeFiles => {
                self.page = None;
                return vec![Deed::TakeFiles];
            }
        }
        Vec::new()
    }

    /// Whether there is enough of the draft that it would be a pity to lose it.
    fn has_enough(&self) -> bool {
        let draft = self.draft.as_ref();
        draft.is_some_and(|draft| draft.places().len() > 1)
    }

    /// Takes what was typed for the mission that is being made.
    fn written(&mut self, text: &str, here: Option<&Here>, store: Store<'_>) {
        let kept_as = self.kept_as.clone();
        let taken = |id: &str| {
            let shelf = self.shelf.as_ref();
            kept_as.as_deref() != Some(id) && shelf.is_some_and(|shelf| shelf.get(id).is_some())
        };
        let Some(desk) = &mut self.desk else {
            return;
        };
        let before = desk.draft.title().to_owned();
        desk.typed(text, here);
        if taken(desk.draft.id()) {
            desk.draft.rename(&before);
            "Another of yours has that name".clone_into(&mut desk.hint);
        }
        if desk.draft.title() != before && self.on_mission.is_some() {
            // What is being tried goes by its old name on the server until it ends.
            self.trying = None;
        }
        let _ = self.keep_draft(store);
    }

    /// Takes the name that was typed for the draft, or what was typed for a mission, by
    /// somebody who is `here`.
    pub(crate) fn named(&mut self, name: &str, here: Option<&Here>, mut store: Store<'_>) {
        self.open();
        if self.desk.is_some() {
            self.written(name, here, store);
            return;
        }
        let title: String = name.trim().chars().take(MAX_TITLE_CHARS).collect();
        let mut letters = title.chars();
        let Some(first) = letters.next() else {
            return;
        };
        let title: String = first.to_uppercase().chain(letters).collect();
        let id = Draft::new(&title, "").id();
        let kept_as = self.kept_as.clone();
        let is_taken = self.shelf(store.as_deref_mut()).get(&id).is_some();
        if is_taken && kept_as.as_ref() != Some(&id) {
            "Another of yours has that name".clone_into(&mut self.hint);
            return;
        }
        if let Some(draft) = &mut self.draft {
            draft.title = title;
        }
        let was_tried = self.trying.is_some();
        if let Ok(scenario) = self.keep_draft(store)
            && was_tried
        {
            // What is being tried goes by its old name on the server until it begins again.
            self.trying = None;
            self.begun = Some(ChallengeAsk::Begin(scenario.to_text()));
        }
    }

    /// Takes in challenges that came from others, each as the text of a file. Returns what to
    /// tell the player.
    pub(crate) fn take_in(&mut self, texts: &[String], mut store: Store<'_>) -> String {
        let mut came = Vec::new();
        let mut problem = None;
        let mut had = 0;
        for text in texts {
            let mut scenario = match Scenario::from_player(text) {
                Ok(scenario) => scenario,
                Err(why) => {
                    problem = Some(why);
                    continue;
                }
            };
            let shelf = self.shelf(store.as_deref_mut());
            // The same one again is no other. What anybody's best is does not matter.
            let is_same = |kept: &Scenario| {
                if scenario.is_mission() {
                    return kept.plot == scenario.plot && kept.steps == scenario.steps;
                }
                let timing = kept.timing == scenario.timing;
                timing && kept.title == scenario.title && kept.course() == scenario.course()
            };
            if shelf.scenarios.iter().any(is_same) {
                had += 1;
                continue;
            }
            if shelf.get(&scenario.id).is_some() {
                scenario.title = self.free_title(&scenario.title);
                scenario.id = Draft::new(&scenario.title, "").id();
            }
            let title = scenario.title.clone();
            if self
                .shelf(store.as_deref_mut())
                .put(scenario, store.as_deref_mut())
            {
                came.push(title);
            } else {
                problem = Some("You have as many as can be kept".to_owned());
            }
        }
        match (came.as_slice(), problem) {
            ([], Some(problem)) => problem,
            ([], None) if had > 0 => "You have it already".to_owned(),
            ([], None) => "There was no challenge".to_owned(),
            ([title], _) => format!("{title} is with yours"),
            (several, _) => format!("{} are with yours", several.len()),
        }
    }
}

/// How high somebody has to be to begin in the air, for whoever says how they are going.
pub(crate) fn is_aloft(above_m: f64) -> bool {
    above_m > ALOFT_FROM_M
}

#[cfg(test)]
mod tests;
