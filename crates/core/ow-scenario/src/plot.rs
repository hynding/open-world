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
//! `then`, `do` and `need` belong to the `step`, `answer`, `way` or `end`
//! before them. Whatever has no `then` goes on to the next step.

use crate::{Goal, Scenario, Step};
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
    /// How it can end.
    pub endings: Vec<Ending>,
    /// How it can go wrong.
    pub failures: Vec<Failure>,
    /// What whoever offers it calls out to a player who comes near; empty
    /// for nothing.
    pub hail: String,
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
    fn exits(&self, index: usize) -> Vec<(Leaves, Next, &[Need], &[Effect])> {
        let Some(step) = self.steps.get(index) else {
            return Vec::new();
        };
        let mut exits: Vec<(Leaves, Next, &[Need], &[Effect])> = Vec::new();
        match &step.talk {
            Some(talk) => exits.extend(talk.answers.iter().enumerate().map(|(number, answer)| {
                (
                    Leaves::Answer(number),
                    answer.next.unwrap_or(self.after(index)),
                    answer.needs.as_slice(),
                    answer.effects.as_slice(),
                )
            })),
            None => exits.push((
                Leaves::Done,
                step.next.unwrap_or(self.after(index)),
                &[],
                step.effects.as_slice(),
            )),
        }
        exits.extend(step.ways.iter().enumerate().map(|(number, way)| {
            let none: &[Need] = &[];
            (Leaves::Way(number), way.next, none, way.effects.as_slice())
        }));
        exits
    }

    /// The shortest way through the mission to each of its endings that can be
    /// reached: which steps it goes through and how it leaves each. Money is
    /// taken to be there. Of things the mission is to have given the player
    /// what it takes, unless the ending cannot be come to in that way.
    pub fn routes(&self) -> BTreeMap<usize, Vec<(usize, Leaves)>> {
        let mut routes = self.walked(false).0;
        for (ending, route) in self.walked(true).0 {
            routes.entry(ending).or_insert(route);
        }
        routes
    }

    /// The routes to the endings, and the steps and the failures that can be
    /// come to at all, by a player who has `brought` along what a mission may
    /// ask for, or by one with empty hands.
    #[allow(clippy::type_complexity)]
    fn walked(
        &self,
        brought: bool,
    ) -> (
        BTreeMap<usize, Vec<(usize, Leaves)>>,
        BTreeSet<usize>,
        BTreeSet<usize>,
    ) {
        // The marks are kept as they are, and things with this before them.
        const HAS: &str = "item ";
        type State = (usize, BTreeSet<String>);
        let mut routes = BTreeMap::new();
        let (mut steps, mut failures) = (BTreeSet::new(), BTreeSet::new());
        if self.steps.is_empty() {
            return (routes, steps, failures);
        }
        let begin: State = (0, BTreeSet::new());
        let mut seen: BTreeSet<State> = BTreeSet::from([begin.clone()]);
        let mut open: VecDeque<(State, Vec<(usize, Leaves)>)> = VecDeque::from([(begin, vec![])]);
        while let Some(((index, marks), route)) = open.pop_front() {
            steps.insert(index);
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
                        routes.entry(ending).or_insert(route);
                    }
                    Next::Fail(failure) => {
                        failures.insert(failure);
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
        (routes, steps, failures)
    }

    /// What is wrong with the scenario as a mission, if anything.
    pub(crate) fn plot_problem(&self) -> Option<String> {
        let has_plot = |step: &Step| {
            step.talk.is_some()
                || !step.ways.is_empty()
                || !step.effects.is_empty()
                || step.next.is_some()
                || step.stage.is_some()
        };
        if !self.is_mission() {
            let plot = &self.plot;
            let is_plain = plot.cast.is_empty()
                && plot.things.is_empty()
                && plot.failures.is_empty()
                && plot.hail.is_empty()
                && !self.steps.iter().any(has_plot);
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
        if offers.is_none_or(|member| member.later) {
            return Some(
                "the first step of a mission is a talk with somebody who is there from the start"
                    .to_owned(),
            );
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
        let (routes, steps, failures) = self.walked(true);
        if let Some(step) = (0..self.steps.len()).find(|step| !steps.contains(step)) {
            let text = self.steps.get(step).map_or("", |step| &step.text);
            return Some(format!("nothing leads to the step {text:?}"));
        }
        let ending = (self.plot.endings.iter().enumerate())
            .find(|(index, _)| !routes.contains_key(index))
            .map(|(_, ending)| &ending.id);
        let failure = (self.plot.failures.iter().enumerate())
            .find(|(index, _)| !failures.contains(index))
            .map(|(_, failure)| &failure.id);
        ending
            .or(failure)
            .map(|id| format!("nothing leads to {id:?}"))
    }

    /// The items the mission asks about, gives, takes or has something look like, each once.
    pub fn items_named(&self) -> BTreeSet<&str> {
        let mut named = BTreeSet::new();
        named.extend(self.plot.things.iter().filter_map(|it| it.like.as_deref()));
        let mut effects: Vec<&[Effect]> = Vec::new();
        for step in &self.steps {
            effects.push(&step.effects);
            if matches!(step.goal, Goal::Have(_)) {
                named.insert(step.function.as_str());
            }
            for way in &step.ways {
                effects.push(&way.effects);
                if matches!(way.goal, Goal::Have(_)) {
                    named.insert(way.function.as_str());
                }
            }
            for answer in step.talk.iter().flat_map(|talk| &talk.answers) {
                effects.push(&answer.effects);
                named.extend(answer.needs.iter().filter_map(|need| match need {
                    Need::Item(item, _) => Some(item.as_str()),
                    _ => None,
                }));
            }
        }
        effects.extend(self.plot.endings.iter().map(|end| end.effects.as_slice()));
        named.extend(
            effects
                .into_iter()
                .flatten()
                .filter_map(|effect| match effect {
                    Effect::Give(item, _) | Effect::Take(item, _) => Some(item.as_str()),
                    _ => None,
                }),
        );
        named
    }
}
