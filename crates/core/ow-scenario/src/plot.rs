//! What makes a scenario a mission: a cast, talks with answers to choose
//! from, stages that lead to one another in more ways than one, and several
//! endings.
//!
//! ```text
//! scenario lost-ring
//! title The ring
//! cast rosa 34.0101 -118.4960 180 | Rosa Delgado
//! thing ring 34.0089 -118.4977 | the ring
//! hail Excuse me! Have you got a minute?
//! step talk rosa | Talk to Rosa.
//! say I lost my ring on the sand. Would you look for it?
//! answer I will find it.
//! answer Not today.
//! then leave
//! stage search
//! step take ring | Look for the ring by the water.
//! way kept far rosa 400
//! step talk rosa | Take the ring back to Rosa.
//! say You found it!
//! answer Here you are.
//! do thank rosa
//! then returned
//! end returned | Rosa has her ring back.
//! do pay 4000
//! end kept | You kept the ring.
//! ```
//!
//! `then`, `do` and `need` belong to the `step`, `answer`, `way`, `when` or
//! `end` before them. Whatever has no `then` goes on to the next step.
//!
//! What goes on around the steps stands in `when` lines, after the cast and
//! the things: each comes about once, whatever step the player is at, as soon
//! as its goal is reached and what it needs was noted. `when wait 90` is a
//! minute and a half after the mission was taken on, so that a run of them is
//! a timeline of weather and events. One with a `then` leads somewhere.
//!
//! ```text
//! when wait 1
//! do weather overcast
//! when wait 90
//! do weather a storm
//! do event quake 6.2
//! do tell The ground! Get away from the walls.
//! when harm rosa
//! then sorry
//! ```
//!
//! A mission may also have sights to take pictures of, objects to mend or to
//! keep whole, and teams that score. A `step tasks` has several things to do
//! side by side, each in a `task` line after it, so that friends can share
//! them out:
//!
//! ```text
//! sight arch 34.0101 -118.4960 9 6 | the old arch
//! object pump water-pump 34.0103 -118.4961 90 broken needs wrench | the pump
//! team red | Red
//! team blue | Blue
//! step tasks | See to the square.
//! task photo arch | Take a picture of the arch.
//! do score 1
//! task repair pump | Mend the pump.
//! do score 2
//! step wait 1 | Time to count.
//! then level
//! way red-wins leads red
//! way blue-wins leads blue
//! ```
//!
//! Somebody can be under the players' protection on their way somewhere. Those who are sent
//! after them with `do menace` frighten them from close by until they are knocked down or held,
//! and a crash frightens whoever rides along. With no heart left they go no farther:
//!
//! ```text
//! answer Come along. I will see you there.
//! do follow rosa
//! do menace vin rosa
//! step escort rosa 34.0089 -118.4977 6 | Bring Rosa to the pier safely.
//! then there
//! way turned-back disheartened rosa
//! ```

use crate::{Goal, Scenario, Step};
use ow_weather::WeatherKind;
use std::collections::{BTreeMap, BTreeSet, VecDeque};

/// The word that ends a mission with nothing decided: it is offered again.
pub(crate) const LEAVE: &str = "leave";
/// The most a mission's ways are followed when it is looked over, in states of
/// where a player is and what they have done.
const MAX_STATES: usize = 20_000;
/// The most lines a talk takes on the screen: what is said and what can be
/// answered. With who it is and the way out of it there are ten.
pub const MAX_TALK_LINES: usize = 8;
/// The longest line of a talk, in characters. A telephone held sideways has no
/// room for more.
pub const MAX_TALK_CHARS: usize = 64;

/// Somebody who has a part in a mission.
#[derive(Debug, Clone, PartialEq)]
pub struct Member {
    /// The word the mission knows them by.
    pub id: String,
    /// What they are called. All of a cast is invented.
    pub name: String,
    /// Latitude in degrees.
    pub latitude_deg: f64,
    /// Longitude in degrees.
    pub longitude_deg: f64,
    /// The compass direction they face, in degrees clockwise from north.
    pub heading_deg: f64,
    /// About how high what they stand on is, such as the deck of a pier, in
    /// metres above the ellipsoid; `None` for the ground.
    pub deck_m: Option<f64>,
    /// Whether they are there only once the mission has them come.
    pub later: bool,
}

/// Something that lies somewhere to be found.
#[derive(Debug, Clone, PartialEq)]
pub struct Thing {
    /// The word the mission knows it by.
    pub id: String,
    /// What it is called, with its article, such as "the ring".
    pub name: String,
    /// Latitude in degrees.
    pub latitude_deg: f64,
    /// Longitude in degrees.
    pub longitude_deg: f64,
    /// About how high what it lies on is, in metres above the ellipsoid;
    /// `None` for the ground.
    pub deck_m: Option<f64>,
    /// The item it looks like as it lies there; `None` for something small that glitters.
    pub like: Option<String>,
}

/// Something to take a picture of that is there without the mission.
#[derive(Debug, Clone, PartialEq)]
pub struct Sight {
    /// The word the mission knows it by.
    pub id: String,
    /// What it is called, with its article, such as "the arch".
    pub name: String,
    /// Latitude in degrees.
    pub latitude_deg: f64,
    /// Longitude in degrees.
    pub longitude_deg: f64,
    /// How high its middle is above the ground, in metres.
    pub up_m: f64,
    /// How large it is, in metres from side to side or from top to bottom, whichever is less.
    pub size_m: f64,
}

/// Something that a mission puts up, which can be mended and broken.
#[derive(Debug, Clone, PartialEq)]
pub struct Object {
    /// The word the mission knows it by.
    pub id: String,
    /// What it is called, with its article, such as "the pump".
    pub name: String,
    /// Which model it is, by its name in the model library.
    pub model: String,
    /// Latitude in degrees.
    pub latitude_deg: f64,
    /// Longitude in degrees.
    pub longitude_deg: f64,
    /// The compass direction it faces, in degrees clockwise from north.
    pub heading_deg: f64,
    /// About how high what it stands on is, in metres above the ellipsoid; `None` for the
    /// ground.
    pub deck_m: Option<f64>,
    /// Whether it is broken from the start.
    pub broken: bool,
    /// The item it takes to mend it, if it takes any. It is not used up.
    pub needs: Option<String>,
}

/// One of the sides of a mission that keeps a score.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Team {
    /// The word the mission knows it by.
    pub id: String,
    /// What it is called.
    pub name: String,
}

/// One of the things to do side by side in a step.
#[derive(Debug, Clone, PartialEq)]
pub struct Task {
    /// What the player is told.
    pub text: String,
    /// When it is done.
    pub goal: Goal,
    /// The item the goal names, if it names one.
    pub function: String,
    /// What has to have been noted, or not, for it to be there to do.
    pub needs: Vec<Need>,
    /// What it does.
    pub effects: Vec<Effect>,
}

/// Where a mission goes on.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Next {
    /// At this step, counted from 0.
    Step(usize),
    /// It is over, with this of its endings.
    End(usize),
    /// It has gone wrong in this of the ways it can, and goes on from the last
    /// checkpoint.
    Fail(usize),
    /// It is dropped, and can be taken on again.
    Leave,
}

/// How somebody in a mission is while they are where it has them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Pose {
    /// Standing.
    #[default]
    Stands,
    /// Dancing.
    Dances,
}

/// Something a mission has happen in the world around the player.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Happening {
    /// An earthquake of this magnitude.
    Quake(f64),
    /// A storm surge that rises so many metres.
    Surge(f64),
    /// A tsunami that comes up so many metres, with its warning before.
    Tsunami(f64),
    /// The power goes for so many seconds.
    PowerCut(f64),
    /// A steep bank by a road comes down.
    Landslide,
    /// A water main bursts under the road.
    WaterMain,
    /// A gas main leaks.
    GasLeak,
    /// Somebody is missing in the hills.
    LostHiker,
    /// Bees hang in a tree.
    Bees,
    /// An aeroplane comes down on a beach.
    Landing,
    /// An aeroplane comes down in the water.
    Ditching,
    /// A road falls in.
    Sinkhole,
    /// A driver comes along a street the wrong way.
    WrongWay,
    /// A waterspout comes down over the sea.
    Waterspout,
}

impl Happening {
    /// One of each kind, as strong as it is offered.
    pub const ALL: [Self; 14] = [
        Self::Quake(6.0),
        Self::Surge(2.0),
        Self::Tsunami(3.0),
        Self::PowerCut(60.0),
        Self::Landslide,
        Self::WaterMain,
        Self::GasLeak,
        Self::LostHiker,
        Self::Bees,
        Self::Landing,
        Self::Ditching,
        Self::Sinkhole,
        Self::WrongWay,
        Self::Waterspout,
    ];

    /// The kind as a scenario file writes it.
    pub fn word(self) -> &'static str {
        match self {
            Self::Quake(_) => "quake",
            Self::Surge(_) => "surge",
            Self::Tsunami(_) => "tsunami",
            Self::PowerCut(_) => "power-cut",
            Self::Landslide => "landslide",
            Self::WaterMain => "water-main",
            Self::GasLeak => "gas-leak",
            Self::LostHiker => "lost-hiker",
            Self::Bees => "bees",
            Self::Landing => "landing",
            Self::Ditching => "ditching",
            Self::Sinkhole => "sinkhole",
            Self::WrongWay => "wrong-way",
            Self::Waterspout => "waterspout",
        }
    }

    /// How strong it is, where it can be more or less: a magnitude, metres or seconds.
    pub fn size(self) -> Option<f64> {
        match self {
            Self::Quake(size) | Self::Surge(size) | Self::Tsunami(size) | Self::PowerCut(size) => {
                Some(size)
            }
            _ => None,
        }
    }

    /// The least and the most of it that a mission may ask for, and the step between two
    /// sizes that are offered.
    pub fn sizes(self) -> (f64, f64, f64) {
        match self {
            Self::Quake(_) => (4.0, 8.0, 0.5),
            Self::Surge(_) => (0.5, 5.0, 0.5),
            Self::Tsunami(_) => (1.0, 10.0, 1.0),
            Self::PowerCut(_) => (10.0, 600.0, 10.0),
            _ => (0.0, 0.0, 0.0),
        }
    }

    /// The same of another size, kept within what there may be.
    #[must_use]
    pub fn of_size(self, size: f64) -> Self {
        let (least, most, _) = self.sizes();
        let size = size.clamp(least, most);
        match self {
            Self::Quake(_) => Self::Quake(size),
            Self::Surge(_) => Self::Surge(size),
            Self::Tsunami(_) => Self::Tsunami(size),
            Self::PowerCut(_) => Self::PowerCut(size),
            other => other,
        }
    }
}

/// What a mission does to its world as something in it is done.
#[derive(Debug, Clone, PartialEq)]
pub enum Effect {
    /// The player is paid so many cents; below 0 they pay.
    Pay(i64),
    /// The player is given so many of an item.
    Give(String, u32),
    /// So many of an item are taken from the player.
    Take(String, u32),
    /// A member of the cast goes along with the player.
    Follow(usize),
    /// A member of the cast stands where they are.
    Stay(usize),
    /// A member of the cast walks straight to a latitude and a longitude in
    /// degrees, once they have been to wherever they were sent before.
    Send(usize, f64, f64),
    /// A member of the cast comes, to where their line puts them.
    Come(usize),
    /// A member of the cast is like this from now on wherever the mission has
    /// them stand, until it has them do something else.
    Pose(usize, Pose),
    /// A member of the cast goes back to their own day.
    Go(usize),
    /// A member of the cast thinks well of the player from now on.
    Thank(usize),
    /// A member of the cast thinks ill of the player from now on.
    Wrong(usize),
    /// It is noted under a word that this was done, for later answers.
    Mark(String),
    /// The player is told a line for a few seconds.
    Tell(String),
    /// The weather is of this kind until the mission is over, or with `None` what it would be.
    Weather(Option<WeatherKind>),
    /// The clock goes forward to this hour of the local day, 0 to 24.
    Hour(f64),
    /// Something happens around the player.
    Happen(Happening),
    /// The team of whoever did it scores so many points; below 0 they lose them.
    Score(i64),
    /// A member of the cast goes for an object and breaks it if nobody stops them.
    Raid(usize, usize),
    /// An object is broken from now on.
    Break(usize),
    /// A member of the cast goes for another of them and frightens them if nobody stops them.
    Menace(usize, usize),
}

/// What an answer asks for before it can be given.
#[derive(Debug, Clone, PartialEq)]
pub enum Need {
    /// So many cents.
    Money(i64),
    /// So many of an item.
    Item(String, u32),
    /// Something that was noted under a word.
    Mark(String),
    /// Nothing that was noted under a word.
    NoMark(String),
}

impl Need {
    /// Whether it asks about what was noted, and nothing that anybody carries.
    pub fn is_noted(&self) -> bool {
        matches!(self, Self::Mark(_) | Self::NoMark(_))
    }
}

/// Another way on from a step than doing what it asks.
#[derive(Debug, Clone, PartialEq)]
pub struct Way {
    /// What has to happen.
    pub goal: Goal,
    /// The item or the script function the goal names, if it names one.
    pub function: String,
    /// Where it leads.
    pub next: Next,
    /// What it does.
    pub effects: Vec<Effect>,
}

/// Something that comes about once while a mission is on, whatever step the player is at.
#[derive(Debug, Clone, PartialEq)]
pub struct When {
    /// What has to happen. A time to wait counts from when the mission was taken on.
    pub goal: Goal,
    /// The item the goal names, if it names one.
    pub function: String,
    /// What has to have been noted, or not, for it to come about.
    pub needs: Vec<Need>,
    /// What it does.
    pub effects: Vec<Effect>,
    /// Where it leads; `None` to go on where the player is.
    pub next: Option<Next>,
}

/// Something a player can say.
#[derive(Debug, Clone, PartialEq)]
pub struct Answer {
    /// The words.
    pub text: String,
    /// Where it leads; `None` for the next step.
    pub next: Option<Next>,
    /// What it asks for. An answer that cannot be given is not shown.
    pub needs: Vec<Need>,
    /// What it does.
    pub effects: Vec<Effect>,
}

/// What somebody says, and what can be answered.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Talk {
    /// What they say, a line on the screen each.
    pub says: Vec<String>,
    /// What can be answered; at least one of them needs nothing.
    pub answers: Vec<Answer>,
}

/// How a mission can end.
#[derive(Debug, Clone, PartialEq)]
pub struct Ending {
    /// The word the mission knows it by.
    pub id: String,
    /// What the player is told.
    pub text: String,
    /// What it does.
    pub effects: Vec<Effect>,
}

/// How a mission can go wrong.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Failure {
    /// The word the mission knows it by.
    pub id: String,
    /// What the player is told.
    pub text: String,
}

/// What a scenario has besides its steps if it is a mission.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Plot {
    /// Who has a part in it. Whoever its first step is a talk with offers it.
    pub cast: Vec<Member>,
    /// What there is to find.
    pub things: Vec<Thing>,
    /// What there is to take pictures of.
    pub sights: Vec<Sight>,
    /// What there is to mend or to keep whole.
    pub objects: Vec<Object>,
    /// The sides that score; none where everybody is on one side.
    pub teams: Vec<Team>,
    /// How it can end.
    pub endings: Vec<Ending>,
    /// How it can go wrong.
    pub failures: Vec<Failure>,
    /// What whoever offers it calls out to a player who comes near; empty
    /// for nothing.
    pub hail: String,
    /// What comes about while it is on, whatever step the player is at.
    pub whens: Vec<When>,
    /// The step whoever makes it takes it up at, to try it from there; `None` for its first.
    pub taken_up: Option<usize>,
}

/// How a step is left on a way through a mission.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Leaves {
    /// By doing what it asks.
    Done,
    /// By this of its other ways.
    Way(usize),
    /// By this answer.
    Answer(usize),
    /// By this of the things that come about whatever the step is.
    When(usize),
}

/// Where somebody can come to in a mission.
#[derive(Debug, Default)]
struct Walked {
    /// The shortest way to each ending.
    routes: BTreeMap<usize, Vec<(usize, Leaves)>>,
    steps: BTreeSet<usize>,
    failures: BTreeSet<usize>,
    /// The way to the step that was sought.
    to_step: Option<Vec<(usize, Leaves)>>,
}

/// A way out of a step: how it is left, where that leads, what it needs and what it does.
type Exit<'a> = (Leaves, Next, &'a [Need], Vec<&'a Effect>);

/// What of a mission something leads to, each in the order it stands in there.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Reached {
    /// Its steps.
    pub steps: Vec<bool>,
    /// Its endings.
    pub endings: Vec<bool>,
    /// The ways it can go wrong.
    pub failures: Vec<bool>,
}

impl Scenario {
    /// Whether this is a mission: a scenario with a cast and endings.
    pub fn is_mission(&self) -> bool {
        !self.plot.endings.is_empty()
    }

    /// Who offers the mission, by their place in its cast.
    pub fn offered_by(&self) -> Option<usize> {
        match self.steps.first()?.goal {
            Goal::Talk(member) if self.is_mission() => Some(member),
            _ => None,
        }
    }

    /// Where a step goes on if nothing says so.
    fn after(&self, step: usize) -> Next {
        Next::Step(step + 1)
    }

    /// Every way a step can be left: how, where that leads, what it needs and
    /// what it does.
    fn exits(&self, index: usize) -> Vec<Exit<'_>> {
        let Some(step) = self.steps.get(index) else {
            return Vec::new();
        };
        let mut exits: Vec<Exit<'_>> = Vec::new();
        match &step.talk {
            Some(talk) => exits.extend(talk.answers.iter().enumerate().map(|(number, answer)| {
                (
                    Leaves::Answer(number),
                    answer.next.unwrap_or(self.after(index)),
                    answer.needs.as_slice(),
                    answer.effects.iter().collect(),
                )
            })),
            None => exits.push((
                Leaves::Done,
                step.next.unwrap_or(self.after(index)),
                &[],
                // Every task is taken to have been done by then.
                (step.tasks.iter().flat_map(|task| &task.effects))
                    .chain(&step.effects)
                    .collect(),
            )),
        }
        exits.extend(step.ways.iter().enumerate().map(|(number, way)| {
            let none: &[Need] = &[];
            (
                Leaves::Way(number),
                way.next,
                none,
                way.effects.iter().collect(),
            )
        }));
        exits.extend(self.plot.whens.iter().enumerate().map(|(number, when)| {
            (
                Leaves::When(number),
                when.next.unwrap_or(Next::Step(index)),
                when.needs.as_slice(),
                when.effects.iter().collect(),
            )
        }));
        exits
    }

    /// The shortest way through the mission to each of its endings that can be
    /// reached: which steps it goes through and how it leaves each. Money is
    /// taken to be there. Of things the mission is to have given the player
    /// what it takes, unless the ending cannot be come to in that way.
    pub fn routes(&self) -> BTreeMap<usize, Vec<(usize, Leaves)>> {
        let mut routes = self.walk(false, None).routes;
        for (ending, route) in self.walk(true, None).routes {
            routes.entry(ending).or_insert(route);
        }
        routes
    }

    /// The shortest way through the mission to a step: which steps it goes through and how it
    /// leaves each. `None` if nothing leads there.
    pub fn route_to(&self, step: usize) -> Option<Vec<(usize, Leaves)>> {
        [false, true]
            .into_iter()
            .find_map(|brought| self.walk(brought, Some(step)).to_step)
    }

    /// What is done on a way through the mission, in order.
    pub fn done_on(&self, route: &[(usize, Leaves)]) -> Vec<Effect> {
        let done = route.iter().flat_map(|(step, leaves)| {
            let exits = self.exits(*step);
            let exit = exits.into_iter().find(|(by, ..)| by == leaves);
            let effects = exit.map_or(Vec::new(), |(.., effects)| effects);
            effects.into_iter().cloned().collect::<Vec<Effect>>()
        });
        done.collect()
    }

    /// Where a player can come to who has `brought` along what a mission may ask for, or one
    /// with empty hands. Stops early at the step `sought`.
    fn walk(&self, brought: bool, sought: Option<usize>) -> Walked {
        // The marks are kept as they are, and things with this before them.
        const HAS: &str = "item ";
        type State = (usize, BTreeSet<String>);
        let mut walked = Walked::default();
        if self.steps.is_empty() {
            return walked;
        }
        let begin: State = (0, BTreeSet::new());
        let mut seen: BTreeSet<State> = BTreeSet::from([begin.clone()]);
        let mut open: VecDeque<(State, Vec<(usize, Leaves)>)> = VecDeque::from([(begin, vec![])]);
        while let Some(((index, marks), route)) = open.pop_front() {
            walked.steps.insert(index);
            if sought == Some(index) {
                walked.to_step = Some(route);
                return walked;
            }
            for (leaves, next, needs, effects) in self.exits(index) {
                let may = needs.iter().all(|need| match need {
                    Need::Mark(word) => marks.contains(word),
                    Need::NoMark(word) => !marks.contains(word),
                    Need::Money(_) => true,
                    Need::Item(item, _) => brought || marks.contains(&format!("{HAS}{item}")),
                });
                if !may {
                    continue;
                }
                let mut route = route.clone();
                route.push((index, leaves));
                match next {
                    Next::End(ending) => {
                        walked.routes.entry(ending).or_insert(route);
                    }
                    Next::Fail(failure) => {
                        walked.failures.insert(failure);
                    }
                    Next::Leave => {}
                    Next::Step(to) => {
                        let mut marks = marks.clone();
                        for effect in effects {
                            match effect {
                                Effect::Mark(word) => marks.insert(word.clone()),
                                Effect::Give(item, _) => marks.insert(format!("{HAS}{item}")),
                                Effect::Take(item, _) => marks.remove(&format!("{HAS}{item}")),
                                _ => false,
                            };
                        }
                        let state = (to, marks);
                        if seen.len() < MAX_STATES && seen.insert(state.clone()) {
                            open.push_back((state, route));
                        }
                    }
                }
            }
        }
        walked
    }

    /// Whether anything leads to each step, each ending and each way to go wrong, for a player
    /// who has with them what the mission may ask for.
    pub fn reached(&self) -> Reached {
        let walked = self.walk(true, None);
        Reached {
            steps: (0..self.steps.len())
                .map(|step| walked.steps.contains(&step))
                .collect(),
            endings: (0..self.plot.endings.len())
                .map(|ending| walked.routes.contains_key(&ending))
                .collect(),
            failures: (0..self.plot.failures.len())
                .map(|failure| walked.failures.contains(&failure))
                .collect(),
        }
    }

    /// What is wrong with the scenario as a mission, if anything.
    pub(crate) fn plot_problem(&self) -> Option<String> {
        let has_plot = |step: &Step| {
            step.talk.is_some()
                || !step.ways.is_empty()
                || !step.effects.is_empty()
                || step.next.is_some()
                || step.stage.is_some()
                || !step.tasks.is_empty() && self.practice.is_none()
        };
        if !self.is_mission() {
            let plot = &self.plot;
            let is_plain = plot.cast.is_empty()
                && plot.things.is_empty()
                && plot.sights.is_empty()
                && plot.objects.is_empty()
                && plot.teams.is_empty()
                && plot.failures.is_empty()
                && plot.hail.is_empty()
                && plot.whens.is_empty()
                && plot.taken_up.is_none()
                && !self.steps.iter().any(has_plot);
            if is_plain && self.practice.is_some() {
                return self.goals_problem();
            }
            return (!is_plain).then(|| "a mission needs at least one `end` line".to_owned());
        }
        if self.timing.is_timed() {
            return Some(
                "a mission has no limit and no medals; a `way` with `wait` does that".to_owned(),
            );
        }
        if !self.rules.is_empty() || !self.script.is_empty() {
            return Some("a mission has no rules and no script of its own".to_owned());
        }
        let offers = self.offered_by().and_then(|at| self.plot.cast.get(at));
        if offers.is_some_and(|member| member.later) {
            return Some("whoever offers a mission has to be there from the start".to_owned());
        }
        for when in &self.plot.whens {
            if when.effects.is_empty() && when.next.is_none() {
                return Some("a `when` needs something it does or leads to".to_owned());
            }
            if when.needs.iter().any(|need| !need.is_noted()) {
                return Some("a `when` needs only what was noted".to_owned());
            }
        }
        if let Some(problem) = self.goals_problem() {
            return Some(problem);
        }
        for (index, step) in self.steps.iter().enumerate() {
            let text = &step.text;
            if let Some(talk) = &step.talk {
                if !matches!(step.goal, Goal::Talk(_)) {
                    return Some(format!("the step {text:?} has a `say` and is no talk"));
                }
                if talk.answers.iter().all(|answer| !answer.needs.is_empty()) {
                    return Some(format!(
                        "the talk {text:?} needs an answer that anybody can give"
                    ));
                }
                if talk.says.len() + talk.answers.len() > MAX_TALK_LINES {
                    return Some(format!(
                        "the talk {text:?} has more than {MAX_TALK_LINES} lines"
                    ));
                }
                let mut lines = (talk.says.iter()).chain(talk.answers.iter().map(|it| &it.text));
                if let Some(line) = lines.find(|line| line.chars().count() > MAX_TALK_CHARS) {
                    return Some(format!(
                        "the line {line:?} is longer than {MAX_TALK_CHARS} characters"
                    ));
                }
            } else if matches!(step.goal, Goal::Talk(_)) {
                return Some(format!("nothing is said in the talk {text:?}"));
            }
            let runs_out = self
                .exits(index)
                .iter()
                .any(|(_, next, ..)| *next == Next::Step(self.steps.len()));
            if runs_out {
                return Some(format!("the step {text:?} leads nowhere"));
            }
        }
        let reached = self.reached();
        if let Some(step) = reached.steps.iter().position(|is_reached| !is_reached) {
            let text = self.steps.get(step).map_or("", |step| &step.text);
            return Some(format!("nothing leads to the step {text:?}"));
        }
        let ending = (self.plot.endings.iter().zip(&reached.endings))
            .find(|(_, is_reached)| !**is_reached)
            .map(|(ending, _)| &ending.id);
        let failure = (self.plot.failures.iter().zip(&reached.failures))
            .find(|(_, is_reached)| !**is_reached)
            .map(|(failure, _)| &failure.id);
        ending
            .or(failure)
            .map(|id| format!("nothing leads to {id:?}"))
    }

    /// Every goal of the mission and the item it names: of its steps, their other ways on and
    /// their tasks, and of what comes about whatever step the player is at.
    pub(crate) fn goals(&self) -> impl Iterator<Item = (Goal, &str)> {
        let of_steps = self.steps.iter().flat_map(|step| {
            let ways = step.ways.iter().map(|it| (it.goal, it.function.as_str()));
            let tasks = step.tasks.iter().map(|it| (it.goal, it.function.as_str()));
            std::iter::once((step.goal, step.function.as_str()))
                .chain(ways)
                .chain(tasks)
        });
        let whens = self.plot.whens.iter();
        of_steps.chain(whens.map(|it| (it.goal, it.function.as_str())))
    }

    /// Everything the mission does, wherever it does it.
    pub(crate) fn effects(&self) -> impl Iterator<Item = &Effect> {
        let of_steps = self.steps.iter().flat_map(|step| {
            let answers = step.talk.iter().flat_map(|talk| &talk.answers);
            (step.effects.iter())
                .chain(answers.flat_map(|it| &it.effects))
                .chain(step.ways.iter().flat_map(|it| &it.effects))
                .chain(step.tasks.iter().flat_map(|it| &it.effects))
        });
        of_steps
            .chain(self.plot.whens.iter().flat_map(|it| &it.effects))
            .chain(self.plot.endings.iter().flat_map(|it| &it.effects))
    }

    /// The items the mission asks about, gives, takes or has something look like, each once.
    pub fn items_named(&self) -> BTreeSet<&str> {
        let mut named = BTreeSet::new();
        named.extend(self.plot.things.iter().filter_map(|it| it.like.as_deref()));
        named.extend((self.plot.objects.iter()).filter_map(|it| it.needs.as_deref()));
        let asked = self.goals();
        named
            .extend(asked.filter_map(|(goal, item)| matches!(goal, Goal::Have(_)).then_some(item)));
        for step in &self.steps {
            for answer in step.talk.iter().flat_map(|talk| &talk.answers) {
                named.extend(answer.needs.iter().filter_map(|need| match need {
                    Need::Item(item, _) => Some(item.as_str()),
                    _ => None,
                }));
            }
        }
        named.extend(self.effects().filter_map(|effect| match effect {
            Effect::Give(item, _) | Effect::Take(item, _) => Some(item.as_str()),
            _ => None,
        }));
        named
    }
}
