//! A mission that is being made in the game: people, things and vehicles put
//! down where its maker stands, scenes one after the other with ways off to
//! others, endings, and what goes on meanwhile.
//!
//! The draft is a [`Scenario`] that may not be finished yet, and the ways to
//! change it that keep it in one piece: whatever leads to a scene goes on
//! leading there when others are put in, moved or thrown away, and nobody goes
//! whom a scene is about. It knows nothing of keys or screens.

mod amounts;
mod side_by_side;
mod targets;
mod trace;

pub use trace::{Trace, TraceSample};

use crate::draft::id_of;
use crate::sharing::{
    MAX_ALL_EFFECTS, MAX_ANSWERS, MAX_CAST, MAX_ENDINGS, MAX_MISSION_STEPS, MAX_MISSION_VEHICLES,
    MAX_NEEDS, MAX_SHARED_BYTES, MAX_THINGS, MAX_TITLE_CHARS, MAX_WAYS, MAX_WHENS,
};
use crate::{
    Answer, Effect, Ending, Failure, Goal, Line, MAX_TALK_CHARS, MAX_TALK_LINES, Member, Need,
    Next, Prop, PropKind, Scenario, Start, Step, StuntKind, Subject, Talk, Thing, Way, When,
};

/// How many digits a latitude and a longitude are kept with: to the decimetre.
const PLACE_DIGITS: f64 = 1e6;
/// The most lines and answers one talk has in all, of which some are only there by what came
/// before.
const MOST_LINES: usize = 12;
/// How near counts as having come somewhere, in metres, unless its maker says otherwise.
pub const NEAR_M: f64 = 5.0;

/// Where something of a mission is put down: where its maker stands.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Spot {
    /// Latitude in degrees.
    pub latitude_deg: f64,
    /// Longitude in degrees.
    pub longitude_deg: f64,
    /// The compass direction they face, in degrees clockwise from north.
    pub heading_deg: f64,
    /// How high they stand, in metres above the ellipsoid, if that is known.
    pub height_m: Option<f64>,
}

impl Spot {
    /// The same place as a mission keeps it: to the decimetre or so.
    pub fn rounded(self) -> Self {
        let round = |value: f64, digits: f64| (value * digits).round() / digits;
        Self {
            latitude_deg: round(self.latitude_deg, PLACE_DIGITS),
            longitude_deg: round(self.longitude_deg, PLACE_DIGITS),
            heading_deg: round(self.heading_deg.rem_euclid(360.0), 1.0),
            height_m: self.height_m.map(|height_m| round(height_m, 100.0)),
        }
    }

    /// Where a player begins who begins there.
    pub fn start(self) -> Start {
        let at = self.rounded();
        Start {
            latitude_deg: at.latitude_deg,
            longitude_deg: at.longitude_deg,
            heading_deg: at.heading_deg,
            aloft_m: None,
            deck_m: at.height_m,
        }
    }

    /// A place to come to there. `on_foot` is whether it is only reached on foot.
    pub fn reach(self, on_foot: bool) -> Goal {
        let at = self.rounded();
        Goal::Reach {
            latitude_deg: at.latitude_deg,
            longitude_deg: at.longitude_deg,
            within_m: NEAR_M,
            on_foot,
        }
    }
}

/// Something of a mission that does things as it comes about, or asks for something first.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Part {
    /// A line of what is said in a scene's talk.
    Line(usize, usize),
    /// A scene, as what it asks is done.
    Scene(usize),
    /// An answer in a scene's talk.
    Answer(usize, usize),
    /// Another way on from a scene.
    Way(usize, usize),
    /// One of the tasks of a scene that has several side by side.
    Task(usize, usize),
    /// Something that goes on meanwhile.
    When(usize),
    /// An ending.
    Ending(usize),
}

/// A mission that is being made.
#[derive(Debug, Clone, PartialEq)]
pub struct MissionDraft {
    it: Scenario,
}

/// Why something cannot be done to a draft, in words for whoever makes it.
pub type Refused = &'static str;

const GONE: Refused = "That is not there any more";

/// Where something goes on once the one of a number is gone.
fn without(gone: usize) -> impl Fn(usize) -> Option<usize> {
    move |index| match index.cmp(&gone) {
        std::cmp::Ordering::Less => Some(index),
        std::cmp::Ordering::Equal => None,
        std::cmp::Ordering::Greater => Some(index - 1),
    }
}

/// A goal with whom it is about given another number. `None` if they are gone.
fn goal_of_member(goal: Goal, to: &dyn Fn(usize) -> Option<usize>) -> Option<Goal> {
    let mut goal = goal;
    match &mut goal {
        Goal::Talk(member)
        | Goal::Harm(member)
        | Goal::Arrive { member, .. }
        | Goal::Escort { member, .. }
        | Goal::Disheartened(member)
        | Goal::Near { member, .. }
        | Goal::Far { member, .. }
        | Goal::Seen { member, .. }
        | Goal::Photo(Subject::Member(member)) => *member = to(*member)?,
        _ => {}
    }
    Some(goal)
}

fn goal_of_thing(goal: Goal, to: &dyn Fn(usize) -> Option<usize>) -> Option<Goal> {
    match goal {
        Goal::Take(thing) => to(thing).map(Goal::Take),
        other => Some(other),
    }
}

/// Whom something that is done is about.
fn member_of(effect: &mut Effect) -> Option<&mut usize> {
    match effect {
        Effect::Follow(member)
        | Effect::Stay(member)
        | Effect::Send(member, ..)
        | Effect::Come(member)
        | Effect::Pose(member, _)
        | Effect::Go(member)
        | Effect::Thank(member)
        | Effect::Message(member, _)
        | Effect::Raid(member, _)
        | Effect::Menace(member, _)
        | Effect::Wrong(member) => Some(member),
        _ => None,
    }
}

/// A line as it can stand in a mission: without what would end it, and no longer than `most`
/// characters.
fn one_line(text: &str, most: usize) -> String {
    let plain = text.trim().chars().filter(|letter| !letter.is_control());
    plain.take(most).collect::<String>().trim().to_owned()
}

/// A word for something of a name that none of `taken` has.
fn free_id<'a>(name: &str, taken: impl Iterator<Item = &'a str> + Clone) -> String {
    let id = id_of(name);
    if !taken.clone().any(|other| other == id) {
        return id;
    }
    (2..)
        .map(|number| format!("{id}-{number}"))
        .find(|id| !taken.clone().any(|other| other == id))
        .unwrap_or(id)
}

impl MissionDraft {
    /// A mission with nobody in it that begins where its maker is.
    pub fn new(title: &str, author: &str, start: Start) -> Self {
        let mut draft = Self {
            it: Scenario {
                author: one_line(author, MAX_TITLE_CHARS),
                start: Some(start),
                ..Scenario::default()
            },
        };
        draft.it.plot.endings.push(Ending {
            id: String::new(),
            text: "That is done.".to_owned(),
            effects: Vec::new(),
        });
        draft.rename(title);
        draft
    }

    /// The draft of a mission that was written out from one, or by hand. `None` for a scenario
    /// that is no mission.
    pub fn of(scenario: &Scenario) -> Option<Self> {
        if !scenario.is_mission() || scenario.start.is_none() {
            return None;
        }
        let mut it = scenario.clone();
        it.plot.taken_up = None;
        // What leads from the last scene to the first ending does so because nothing else is
        // said, and would to a scene put in after it.
        if let Some(last) = it.steps.last_mut() {
            let first = Some(Next::End(0));
            let answers = last.talk.iter_mut().flat_map(|talk| &mut talk.answers);
            for next in answers
                .map(|answer| &mut answer.next)
                .chain(std::iter::once(&mut last.next))
            {
                if *next == first {
                    *next = None;
                }
            }
        }
        Some(Self { it })
    }

    /// Reads a draft that was written out, finished or not.
    pub fn read(text: &str) -> Option<Self> {
        Self::of(&Scenario::unfinished(text).ok()?)
    }

    /// The mission as it is now, to be kept, looked at or played. It may not be finished:
    /// [`MissionDraft::problem`] says what is missing.
    pub fn scenario(&self) -> Scenario {
        let mut it = self.it.clone();
        let steps = it.steps.len();
        for (index, step) in it.steps.iter_mut().enumerate() {
            step.stage = Some(format!("s{}", index + 1));
            if index + 1 < steps {
                continue;
            }
            match &mut step.talk {
                Some(talk) => {
                    for answer in &mut talk.answers {
                        answer.next = answer.next.or(Some(Next::End(0)));
                    }
                }
                None => step.next = step.next.or(Some(Next::End(0))),
            }
        }
        for (index, ending) in it.plot.endings.iter_mut().enumerate() {
            ending.id = format!("e{}", index + 1);
        }
        for (index, failure) in it.plot.failures.iter_mut().enumerate() {
            failure.id = format!("f{}", index + 1);
        }
        it
    }

    /// The mission as it is tried from a scene on by whoever makes it, from where they are.
    pub fn from_scene(&self, scene: usize, start: Start) -> Scenario {
        let mut it = self.scenario();
        it.start = Some(start);
        it.plot.taken_up = (scene > 0 && scene < it.steps.len()).then_some(scene);
        it
    }

    /// What is still missing or wrong before it can be played, in words for its maker.
    pub fn problem(&self) -> Option<String> {
        if self.it.steps.is_empty() {
            return Some("There is no scene yet: add what there is to do first".to_owned());
        }
        let it = self.scenario();
        let reached = it.reached();
        let missing = |all: &[bool]| all.iter().position(|is_reached| !is_reached);
        if let Some(scene) = missing(&reached.steps) {
            return Some(format!("Nothing leads to scene {}", scene + 1));
        }
        if let Some(ending) = missing(&reached.endings) {
            return Some(format!("Nothing leads to ending {}", ending + 1));
        }
        if let Some(failure) = missing(&reached.failures) {
            return Some(format!("Nothing leads to going wrong {}", failure + 1));
        }
        if it.to_text().len() > MAX_SHARED_BYTES {
            return Some("There is more in it than a mission can hold".to_owned());
        }
        Scenario::from_player(&it.to_text()).err()
    }

    /// The short name the mission goes by.
    pub fn id(&self) -> &str {
        &self.it.id
    }

    /// What it is called.
    pub fn title(&self) -> &str {
        &self.it.title
    }

    /// Calls it something else. An empty name leaves it as it is called.
    pub fn rename(&mut self, title: &str) {
        let title = one_line(title, MAX_TITLE_CHARS);
        if !title.is_empty() {
            self.it.id = id_of(&title);
            self.it.title = title;
        }
    }

    /// How long its maker took to come to an ending, in seconds, once they have as it is now.
    pub fn tried_s(&self) -> Option<f64> {
        self.it.tried_s
    }

    /// Notes that its maker came to an ending after so many seconds.
    pub fn tried(&mut self, seconds: f64) {
        if seconds.is_finite() && seconds > 0.0 {
            self.it.tried_s = Some((seconds * 10.0).round() / 10.0);
        }
    }

    fn changed(&mut self) {
        self.it.tried_s = None;
    }

    /// Where a player begins it.
    pub fn start(&self) -> Option<Start> {
        self.it.start
    }

    /// Has players begin it somewhere else.
    pub fn begin_at(&mut self, start: Start) {
        self.it.start = Some(start);
        self.changed();
    }

    /// Who is in it.
    pub fn people(&self) -> &[Member] {
        &self.it.plot.cast
    }

    /// What there is to find in it.
    pub fn things(&self) -> &[Thing] {
        &self.it.plot.things
    }

    /// What stands ready for the player to get into.
    pub fn vehicles(&self) -> &[Prop] {
        &self.it.props
    }

    /// Its scenes, in order.
    pub fn scenes(&self) -> &[Step] {
        &self.it.steps
    }

    /// How it can end.
    pub fn endings(&self) -> &[Ending] {
        &self.it.plot.endings
    }

    /// How it can go wrong.
    pub fn failures(&self) -> &[Failure] {
        &self.it.plot.failures
    }

    /// What goes on meanwhile.
    pub fn whens(&self) -> &[When] {
        &self.it.plot.whens
    }

    /// Everything that is noted somewhere in it, each once.
    pub fn marks(&self) -> Vec<String> {
        let mut marks: Vec<String> = Vec::new();
        for part in self.parts() {
            for effect in self.effects(part) {
                if let Effect::Mark(word) = effect
                    && !marks.contains(word)
                {
                    marks.push(word.clone());
                }
            }
        }
        marks
    }

    /// Everything in it that does things as it comes about.
    fn parts(&self) -> Vec<Part> {
        let mut parts = Vec::new();
        for (scene, step) in self.it.steps.iter().enumerate() {
            parts.push(Part::Scene(scene));
            let answers = step.talk.as_ref().map_or(0, |talk| talk.answers.len());
            parts.extend((0..answers).map(|answer| Part::Answer(scene, answer)));
            parts.extend((0..step.ways.len()).map(|way| Part::Way(scene, way)));
            parts.extend((0..step.tasks.len()).map(|task| Part::Task(scene, task)));
        }
        parts.extend((0..self.it.plot.whens.len()).map(Part::When));
        parts.extend((0..self.it.plot.endings.len()).map(Part::Ending));
        parts
    }

    fn answer(&self, scene: usize, answer: usize) -> Option<&Answer> {
        let talk = self.it.steps.get(scene)?.talk.as_ref()?;
        talk.answers.get(answer)
    }

    fn answer_mut(&mut self, scene: usize, answer: usize) -> Option<&mut Answer> {
        let talk = self.it.steps.get_mut(scene)?.talk.as_mut()?;
        talk.answers.get_mut(answer)
    }

    fn line_mut(&mut self, scene: usize, line: usize) -> Option<&mut Line> {
        let talk = self.it.steps.get_mut(scene)?.talk.as_mut()?;
        talk.says.get_mut(line)
    }

    fn way_mut(&mut self, scene: usize, way: usize) -> Option<&mut Way> {
        self.it.steps.get_mut(scene)?.ways.get_mut(way)
    }

    /// What a part of it does.
    pub fn effects(&self, part: Part) -> &[Effect] {
        let plot = &self.it.plot;
        let effects = match part {
            Part::Scene(scene) => self.it.steps.get(scene).map(|step| &step.effects),
            Part::Answer(scene, answer) => self.answer(scene, answer).map(|it| &it.effects),
            Part::Way(scene, way) => {
                let step = self.it.steps.get(scene);
                step.and_then(|step| step.ways.get(way))
                    .map(|it| &it.effects)
            }
            Part::Task(scene, task) => self.task(scene, task).map(|it| &it.effects),
            Part::Line(..) => None,
            Part::When(when) => plot.whens.get(when).map(|it| &it.effects),
            Part::Ending(ending) => plot.endings.get(ending).map(|it| &it.effects),
        };
        effects.map_or(&[], Vec::as_slice)
    }

    fn effects_mut(&mut self, part: Part) -> Option<&mut Vec<Effect>> {
        match part {
            Part::Line(..) => None,
            Part::Scene(scene) => self.it.steps.get_mut(scene).map(|it| &mut it.effects),
            Part::Answer(scene, answer) => self.answer_mut(scene, answer).map(|it| &mut it.effects),
            Part::Way(scene, way) => self.way_mut(scene, way).map(|it| &mut it.effects),
            Part::Task(scene, task) => self.task_mut(scene, task).map(|it| &mut it.effects),
            Part::When(when) => self.it.plot.whens.get_mut(when).map(|it| &mut it.effects),
            Part::Ending(ending) => {
                (self.it.plot.endings.get_mut(ending)).map(|it| &mut it.effects)
            }
        }
    }

    /// Has a part of it do one thing more. Returns its number among what that does.
    pub fn add_effect(&mut self, part: Part, effect: Effect) -> Result<usize, Refused> {
        let effects = self.effects_mut(part).ok_or(GONE)?;
        if effects.len() >= MAX_ALL_EFFECTS {
            return Err("That is as much as can happen at once");
        }
        let effect = match effect {
            Effect::Tell(line) => Effect::Tell(one_line(&line, MAX_TALK_CHARS)),
            Effect::Message(person, line) => {
                Effect::Message(person, one_line(&line, MAX_TALK_CHARS))
            }
            other => other,
        };
        effects.push(effect);
        let number = effects.len() - 1;
        self.changed();
        Ok(number)
    }

    /// Has one of the things a part does be no longer done.
    pub fn drop_effect(&mut self, part: Part, number: usize) {
        if let Some(effects) = self.effects_mut(part)
            && number < effects.len()
        {
            effects.remove(number);
            self.changed();
        }
    }

    /// Makes one of the things a part does a step more, or less. Returns whether it can be.
    pub fn step_effect(&mut self, part: Part, number: usize, more: bool) -> bool {
        let effect = self.effects_mut(part).and_then(|it| it.get_mut(number));
        let is_changed = effect.is_some_and(|effect| amounts::step_effect(effect, more));
        if is_changed {
            self.changed();
        }
        is_changed
    }

    /// What a part of it asks for.
    pub fn needs(&self, part: Part) -> &[Need] {
        match part {
            Part::Answer(scene, answer) => self.answer(scene, answer).map(|it| it.needs.as_slice()),
            Part::Line(scene, line) => (self.it.steps.get(scene))
                .and_then(|it| it.talk.as_ref()?.says.get(line))
                .map(|it| it.needs.as_slice()),
            Part::Way(scene, way) => (self.it.steps.get(scene))
                .and_then(|it| it.ways.get(way))
                .map(|it| it.needs.as_slice()),
            Part::When(when) => self.it.plot.whens.get(when).map(|it| it.needs.as_slice()),
            Part::Task(scene, task) => self.task(scene, task).map(|it| it.needs.as_slice()),
            _ => None,
        }
        .unwrap_or_default()
    }

    /// Has an answer or something that goes on meanwhile ask for one thing more.
    pub fn add_need(&mut self, part: Part, need: Need) -> Result<(), Refused> {
        if self.needs(part).len() >= MAX_NEEDS {
            return Err("That is as much as can be asked for");
        }
        let needs = match part {
            Part::Answer(scene, answer) => {
                let talk = self.it.steps.get(scene).and_then(|it| it.talk.as_ref());
                let mut others = talk.iter().flat_map(|talk| talk.answers.iter().enumerate());
                if !others.any(|(number, it)| number != answer && it.needs.is_empty()) {
                    return Err("A talk needs an answer that anybody can give: add one first");
                }
                self.answer_mut(scene, answer).map(|it| &mut it.needs)
            }
            Part::When(_) | Part::Task(..) | Part::Way(..) | Part::Line(..) if !need.is_noted() => {
                return Err("Only what is remembered can be asked for here");
            }
            Part::Line(scene, line) => {
                let talk = self.it.steps.get(scene).and_then(|it| it.talk.as_ref());
                let mut others = talk.iter().flat_map(|talk| talk.says.iter().enumerate());
                if !others.any(|(number, it)| number != line && it.needs.is_empty()) {
                    return Err("A talk needs a line that is always said: add one first");
                }
                self.line_mut(scene, line).map(|it| &mut it.needs)
            }
            Part::Way(scene, way) => self.way_mut(scene, way).map(|it| &mut it.needs),
            Part::When(when) => self.it.plot.whens.get_mut(when).map(|it| &mut it.needs),
            Part::Task(scene, task) => self.task_mut(scene, task).map(|it| &mut it.needs),
            _ => None,
        };
        needs.ok_or(GONE)?.push(need);
        self.changed();
        Ok(())
    }

    /// Has a part of it ask for nothing.
    pub fn drop_needs(&mut self, part: Part) {
        let needs = match part {
            Part::Answer(scene, answer) => self.answer_mut(scene, answer).map(|it| &mut it.needs),
            Part::Line(scene, line) => self.line_mut(scene, line).map(|it| &mut it.needs),
            Part::Way(scene, way) => self.way_mut(scene, way).map(|it| &mut it.needs),
            Part::When(when) => self.it.plot.whens.get_mut(when).map(|it| &mut it.needs),
            Part::Task(scene, task) => self.task_mut(scene, task).map(|it| &mut it.needs),
            _ => None,
        };
        if let Some(needs) = needs {
            needs.clear();
            self.changed();
        }
    }

    /// Where a part of it leads, if it says so. What does not goes on to the next scene, or
    /// from the last to the first ending.
    pub fn next(&self, part: Part) -> Option<Next> {
        match part {
            Part::Scene(scene) => self.it.steps.get(scene)?.next,
            Part::Answer(scene, answer) => self.answer(scene, answer)?.next,
            Part::Way(scene, way) => Some(self.it.steps.get(scene)?.ways.get(way)?.next),
            Part::When(when) => self.it.plot.whens.get(when)?.next,
            Part::Task(..) | Part::Ending(_) | Part::Line(..) => None,
        }
    }

    /// Has a part of it lead somewhere.
    pub fn lead(&mut self, part: Part, to: Option<Next>) {
        let slot = match part {
            Part::Scene(scene) => self.it.steps.get_mut(scene).map(|it| &mut it.next),
            Part::Answer(scene, answer) => self.answer_mut(scene, answer).map(|it| &mut it.next),
            Part::When(when) => self.it.plot.whens.get_mut(when).map(|it| &mut it.next),
            Part::Way(scene, way) => {
                if let (Some(way), Some(to)) = (self.way_mut(scene, way), to) {
                    way.next = to;
                }
                None
            }
            Part::Task(..) | Part::Ending(_) | Part::Line(..) => None,
        };
        if let Some(slot) = slot {
            *slot = to;
        }
        self.changed();
    }

    /// What has to happen for a part of it, and the item that names.
    pub fn goal(&self, part: Part) -> Option<(Goal, &str)> {
        match part {
            Part::Scene(scene) => {
                let step = self.it.steps.get(scene)?;
                Some((step.goal, &step.function))
            }
            Part::Way(scene, way) => {
                let way = self.it.steps.get(scene)?.ways.get(way)?;
                Some((way.goal, &way.function))
            }
            Part::Task(scene, task) => {
                let task = self.task(scene, task)?;
                Some((task.goal, &task.function))
            }
            Part::When(when) => {
                let when = self.it.plot.whens.get(when)?;
                Some((when.goal, &when.function))
            }
            Part::Answer(..) | Part::Ending(_) | Part::Line(..) => None,
        }
    }

    /// Has something else have to happen for a part of it. The words of a scene go with what
    /// it asks unless its maker wrote their own.
    pub fn set_goal(&mut self, part: Part, goal: Goal, item: &str) -> Result<(), Refused> {
        let is_talk = matches!(goal, Goal::Talk(_));
        if is_talk && !matches!(part, Part::Scene(_)) {
            return Err("A talk is a scene of its own");
        }
        match part {
            Part::Scene(scene) => {
                let (before, words) = {
                    let step = self.it.steps.get(scene).ok_or(GONE)?;
                    (
                        self.words_for(step.goal, &step.function),
                        self.words_for(goal, item),
                    )
                };
                let is_first = scene == 0;
                let step = self.it.steps.get_mut(scene).ok_or(GONE)?;
                if step.text == before || step.text.is_empty() {
                    step.text = words;
                }
                (step.goal, step.function) = (goal, item.to_owned());
                if !matches!(goal, Goal::Tasks(_)) {
                    step.tasks.clear();
                }
                if is_talk {
                    step.talk.get_or_insert_with(|| first_talk(is_first));
                    // What is said leads on.
                    (step.next, step.effects) = (None, Vec::new());
                } else {
                    step.talk = None;
                }
            }
            Part::Way(scene, way) => {
                let way = self.way_mut(scene, way).ok_or(GONE)?;
                (way.goal, way.function) = (goal, item.to_owned());
            }
            Part::Task(scene, task) => {
                let before = self.task(scene, task).ok_or(GONE)?;
                let keeps = before.text != self.words_for(before.goal, &before.function);
                let words = self.words_for(goal, item);
                let task = self.task_mut(scene, task).ok_or(GONE)?;
                if !keeps {
                    task.text = words;
                }
                (task.goal, task.function) = (goal, item.to_owned());
            }
            Part::When(when) => {
                let when = self.it.plot.whens.get_mut(when).ok_or(GONE)?;
                (when.goal, when.function) = (goal, item.to_owned());
            }
            Part::Answer(..) | Part::Ending(_) | Part::Line(..) => return Err(GONE),
        }
        self.changed();
        Ok(())
    }

    /// Makes what has to happen for a part of it a step more, or less: farther, longer, larger.
    /// Returns whether it can be.
    pub fn step_goal(&mut self, part: Part, more: bool) -> bool {
        let Some((goal, item)) = self.goal(part) else {
            return false;
        };
        let item = item.to_owned();
        let Some(goal) = amounts::step_goal(goal, more) else {
            return false;
        };
        self.set_goal(part, goal, &item).is_ok()
    }

    /// What a player is told to do for a goal, unless its maker says it better.
    pub fn words_for(&self, goal: Goal, item: &str) -> String {
        let who = |member: usize| {
            let member = self.it.plot.cast.get(member);
            member.map_or("them", |member| member.name.as_str())
        };
        let what = |object: usize| {
            let object = self.it.plot.objects.get(object);
            object.map_or("it", |object| object.name.as_str())
        };
        match goal {
            Goal::Travel(_) => "Walk on.".to_owned(),
            Goal::Sprint(_) => "Run.".to_owned(),
            Goal::Jump(_) => "Jump.".to_owned(),
            Goal::Look(_) => "Look around.".to_owned(),
            Goal::Swim(_) => "Swim.".to_owned(),
            Goal::Enter => match self.it.props.as_slice() {
                [only] => crate::draft::getting_in(only.kind).to_owned(),
                _ => "Get into something that drives.".to_owned(),
            },
            Goal::Drive(_) | Goal::Ride(..) => "Drive on.".to_owned(),
            Goal::Try => "Try it.".to_owned(),
            Goal::Speed(_) => "Go faster.".to_owned(),
            Goal::Exit => "Get out.".to_owned(),
            Goal::Reach { .. } => "Go where the marker is.".to_owned(),
            Goal::Wait(_) => "Wait.".to_owned(),
            Goal::Stunt(kind, _) => match kind {
                StuntKind::Wheelie => "Ride on the back wheel.",
                StuntKind::Stoppie => "Ride on the front wheel.",
                StuntKind::Jump => "Jump through the air on wheels.",
                StuntKind::Flips => "Turn over in the air on wheels.",
                StuntKind::Drift => "Drift.",
                StuntKind::BaseJump => "Jump off something high and land under a canopy.",
                StuntKind::Skim => "Fly low over the ground in a wingsuit.",
            }
            .to_owned(),
            Goal::Script => String::new(),
            Goal::Talk(member) => format!("Talk to {}.", who(member)),
            Goal::Arrive { member, .. } => format!("Bring {} where the marker is.", who(member)),
            Goal::Escort { member, .. } => {
                format!("Bring {} where the marker is, safely.", who(member))
            }
            Goal::Disheartened(member) => format!("Let it be too much for {}.", who(member)),
            Goal::Near { member, .. } => format!("Stay near {}.", who(member)),
            Goal::Far { member, .. } => format!("Get away from {}.", who(member)),
            Goal::Harm(member) => format!("Push {} over.", who(member)),
            Goal::Take(thing) => {
                let thing = self.it.plot.things.get(thing);
                format!(
                    "Pick up {}.",
                    thing.map_or("it", |thing| thing.name.as_str())
                )
            }
            Goal::Have(_) => format!("Get hold of this: {}.", item.replace('-', " ")),
            Goal::Seen { member, .. } => format!("Be seen by {}.", who(member)),
            Goal::Photo(subject) => {
                let what = match subject {
                    Subject::Member(member) => who(member),
                    Subject::Sight(sight) => {
                        let sight = self.it.plot.sights.get(sight);
                        sight.map_or("it", |sight| sight.name.as_str())
                    }
                    Subject::Object(object) => what(object),
                };
                format!("Take a picture of {what}.")
            }
            Goal::Repair(object) => format!("Mend {}.", what(object)),
            Goal::Defend { object, .. } => format!("Keep {} whole.", what(object)),
            Goal::Ruined(object) => format!("Let {} be broken.", what(object)),
            Goal::Direct { .. } => "Direct the traffic in the middle of the junction.".to_owned(),
            Goal::Score(_) => "Score for your team.".to_owned(),
            Goal::Leads(_) => "Be ahead.".to_owned(),
            Goal::Tasks(_) => "Do all of this, in any order.".to_owned(),
        }
    }

    /// Puts somebody new where its maker stands. Returns their number.
    pub fn add_person(&mut self, name: &str, at: Spot) -> Result<usize, Refused> {
        if self.it.plot.cast.len() >= MAX_CAST {
            return Err("That is as many people as a mission has");
        }
        let name = one_line(name, MAX_TITLE_CHARS);
        if name.is_empty() {
            return Err("Give them a name first");
        }
        let at = at.rounded();
        let cast = &mut self.it.plot.cast;
        let id = free_id(&name, cast.iter().map(|it| it.id.as_str()));
        cast.push(Member {
            id,
            name,
            latitude_deg: at.latitude_deg,
            longitude_deg: at.longitude_deg,
            heading_deg: at.heading_deg,
            deck_m: at.height_m,
            later: false,
        });
        self.changed();
        Ok(self.it.plot.cast.len() - 1)
    }

    /// Calls somebody something else, also where scenes still use the words they came with.
    pub fn rename_person(&mut self, person: usize, name: &str) {
        let name = one_line(name, MAX_TITLE_CHARS);
        if name.is_empty() {
            return;
        }
        self.keep_words(|it| {
            if let Some(person) = it.plot.cast.get_mut(person) {
                person.name = name;
            }
        });
        self.changed();
    }

    /// Changes what things are called, and the words of every scene that still has those that
    /// came with what it asks.
    fn keep_words(&mut self, change: impl FnOnce(&mut Scenario)) {
        let words = |draft: &Self| -> Vec<String> {
            let steps = draft.it.steps.iter();
            steps
                .flat_map(|step| {
                    let tasks = step.tasks.iter().map(|it| (it.goal, &it.function));
                    std::iter::once((step.goal, &step.function)).chain(tasks)
                })
                .map(|(goal, item)| draft.words_for(goal, item))
                .collect()
        };
        let before = words(self);
        change(&mut self.it);
        let after = words(self);
        let texts = self.it.steps.iter_mut().flat_map(|step| {
            let tasks = step.tasks.iter_mut().map(|it| &mut it.text);
            std::iter::once(&mut step.text).chain(tasks)
        });
        for ((text, before), after) in texts.zip(before).zip(after) {
            if *text == before {
                *text = after;
            }
        }
    }

    /// Has somebody stand where its maker stands.
    pub fn move_person(&mut self, person: usize, at: Spot) {
        let at = at.rounded();
        if let Some(person) = self.it.plot.cast.get_mut(person) {
            (person.latitude_deg, person.longitude_deg) = (at.latitude_deg, at.longitude_deg);
            (person.heading_deg, person.deck_m) = (at.heading_deg, at.height_m);
            self.changed();
        }
    }

    /// Has somebody be there from the start, or only once something has them come.
    pub fn toggle_later(&mut self, person: usize) -> Result<(), Refused> {
        if self.it.offered_by() == Some(person) {
            return Err("The first scene is a talk with them: they have to be there");
        }
        let person = self.it.plot.cast.get_mut(person).ok_or(GONE)?;
        person.later = !person.later;
        self.changed();
        Ok(())
    }

    /// Takes somebody out of the mission, with what they do and what happens by them. Nobody
    /// goes whom a scene is about.
    pub fn drop_person(&mut self, person: usize) -> Result<(), Refused> {
        let to = without(person);
        if self.is_asked_about(&|goal| goal_of_member(goal, &to)) {
            return Err("A scene is about them: change that first");
        }
        if person >= self.it.plot.cast.len() {
            return Err(GONE);
        }
        self.it.plot.cast.remove(person);
        self.renumber_goals(&|goal| goal_of_member(goal, &to));
        for part in self.parts() {
            if let Some(effects) = self.effects_mut(part) {
                effects.retain_mut(|effect| {
                    // Nobody is after somebody who is not there.
                    let Effect::Menace(_, whom) = effect else {
                        return true;
                    };
                    to(*whom).is_some_and(|now| {
                        *whom = now;
                        true
                    })
                });
                effects.retain_mut(|effect| match member_of(effect) {
                    Some(member) => match to(*member) {
                        Some(now) => {
                            *member = now;
                            true
                        }
                        None => false,
                    },
                    None => true,
                });
            }
        }
        self.drop_idle_whens();
        self.changed();
        Ok(())
    }

    /// Whether a scene or one of its tasks is about something that `to` has no number for.
    fn is_asked_about(&self, to: &dyn Fn(Goal) -> Option<Goal>) -> bool {
        let goals = self.it.steps.iter().flat_map(|step| {
            let tasks = step.tasks.iter().map(|task| task.goal);
            std::iter::once(step.goal).chain(tasks)
        });
        goals.into_iter().any(|goal| to(goal).is_none())
    }

    /// Gives what goals are about other numbers, and leaves out what is about somebody or
    /// something that is gone.
    fn renumber_goals(&mut self, to: &dyn Fn(Goal) -> Option<Goal>) {
        for step in &mut self.it.steps {
            step.goal = to(step.goal).unwrap_or(step.goal);
            for task in &mut step.tasks {
                task.goal = to(task.goal).unwrap_or(task.goal);
            }
            step.ways.retain_mut(|way| match to(way.goal) {
                Some(goal) => {
                    way.goal = goal;
                    true
                }
                None => false,
            });
        }
        self.it.plot.whens.retain_mut(|when| match to(when.goal) {
            Some(goal) => {
                when.goal = goal;
                true
            }
            None => false,
        });
    }

    /// Leaves out what goes on meanwhile and would do nothing any more.
    fn drop_idle_whens(&mut self) {
        let whens = &mut self.it.plot.whens;
        whens.retain(|when| !when.effects.is_empty() || when.next.is_some());
    }

    /// Puts something to find where its maker stands. `like` is the item it looks like.
    /// Returns its number.
    pub fn add_thing(
        &mut self,
        name: &str,
        like: Option<&str>,
        at: Spot,
    ) -> Result<usize, Refused> {
        if self.it.plot.things.len() >= MAX_THINGS {
            return Err("That is as many things as a mission has");
        }
        let name = one_line(name, MAX_TITLE_CHARS);
        if name.is_empty() {
            return Err("Give it a name first");
        }
        let at = at.rounded();
        let things = &mut self.it.plot.things;
        let id = free_id(&name, things.iter().map(|it| it.id.as_str()));
        things.push(Thing {
            id,
            name,
            latitude_deg: at.latitude_deg,
            longitude_deg: at.longitude_deg,
            deck_m: at.height_m,
            like: like.map(str::to_owned),
        });
        self.changed();
        Ok(self.it.plot.things.len() - 1)
    }

    /// Calls a thing something else.
    pub fn rename_thing(&mut self, thing: usize, name: &str) {
        let name = one_line(name, MAX_TITLE_CHARS);
        if name.is_empty() {
            return;
        }
        self.keep_words(|it| {
            if let Some(thing) = it.plot.things.get_mut(thing) {
                thing.name = name;
            }
        });
        self.changed();
    }

    /// Has a thing lie where its maker stands.
    pub fn move_thing(&mut self, thing: usize, at: Spot) {
        let at = at.rounded();
        if let Some(thing) = self.it.plot.things.get_mut(thing) {
            (thing.latitude_deg, thing.longitude_deg) = (at.latitude_deg, at.longitude_deg);
            thing.deck_m = at.height_m;
            self.changed();
        }
    }

    /// Takes a thing out of the mission. None goes that a scene is about.
    pub fn drop_thing(&mut self, thing: usize) -> Result<(), Refused> {
        let to = without(thing);
        if self.is_asked_about(&|goal| goal_of_thing(goal, &to)) {
            return Err("A scene is about it: change that first");
        }
        if thing >= self.it.plot.things.len() {
            return Err(GONE);
        }
        self.it.plot.things.remove(thing);
        self.renumber_goals(&|goal| goal_of_thing(goal, &to));
        self.changed();
        Ok(())
    }

    /// Puts a vehicle where its maker stands. Returns its number.
    pub fn add_vehicle(&mut self, kind: PropKind, at: Spot) -> Result<usize, Refused> {
        if self.it.props.len() >= MAX_MISSION_VEHICLES {
            return Err("That is as many vehicles as a mission has");
        }
        let at = at.rounded();
        self.keep_words(|it| {
            it.props.push(Prop {
                kind,
                latitude_deg: at.latitude_deg,
                longitude_deg: at.longitude_deg,
                heading_deg: at.heading_deg,
                deck_m: at.height_m,
            });
        });
        self.changed();
        Ok(self.it.props.len() - 1)
    }

    /// Has a vehicle stand where its maker stands.
    pub fn move_vehicle(&mut self, vehicle: usize, at: Spot) {
        let at = at.rounded();
        if let Some(vehicle) = self.it.props.get_mut(vehicle) {
            (vehicle.latitude_deg, vehicle.longitude_deg) = (at.latitude_deg, at.longitude_deg);
            (vehicle.heading_deg, vehicle.deck_m) = (at.heading_deg, at.height_m);
            self.changed();
        }
    }

    /// Takes a vehicle out of the mission.
    pub fn drop_vehicle(&mut self, vehicle: usize) {
        if vehicle < self.it.props.len() {
            self.keep_words(|it| {
                it.props.remove(vehicle);
            });
            self.changed();
        }
    }

    /// Adds a scene after the last. Returns its number.
    pub fn add_scene(&mut self, goal: Goal, item: &str) -> Result<usize, Refused> {
        if self.it.steps.len() >= MAX_MISSION_STEPS {
            return Err("That is as many scenes as a mission has");
        }
        let scene = self.it.steps.len();
        if let Goal::Talk(member) = goal
            && scene == 0
            && let Some(member) = self.it.plot.cast.get_mut(member)
        {
            member.later = false;
        }
        let mut step = Step::new(self.words_for(goal, item), goal, item.to_owned());
        if matches!(goal, Goal::Talk(_)) {
            step.talk = Some(first_talk(scene == 0));
        }
        self.it.steps.push(step);
        self.changed();
        Ok(scene)
    }

    /// Changes the words that say what there is to do in a scene.
    pub fn say_scene(&mut self, scene: usize, text: &str) {
        let text = one_line(text, MAX_TITLE_CHARS * 2);
        if let Some(step) = self.it.steps.get_mut(scene).filter(|_| !text.is_empty()) {
            step.text = text;
            self.changed();
        }
    }

    /// Gives everything that leads somewhere another number to lead to. What led to what is
    /// gone goes on as if nothing was said, and another way there is none any more.
    fn renumber_next(&mut self, to: &dyn Fn(Next) -> Option<Next>) {
        for step in &mut self.it.steps {
            step.next = step.next.and_then(to);
            for answer in step.talk.iter_mut().flat_map(|talk| &mut talk.answers) {
                answer.next = answer.next.and_then(to);
            }
            step.ways.retain_mut(|way| match to(way.next) {
                Some(next) => {
                    way.next = next;
                    true
                }
                None => false,
            });
        }
        for when in &mut self.it.plot.whens {
            when.next = when.next.and_then(to);
        }
        self.drop_idle_whens();
    }

    /// Throws a scene away.
    pub fn drop_scene(&mut self, scene: usize) {
        if scene >= self.it.steps.len() {
            return;
        }
        self.it.steps.remove(scene);
        let to = without(scene);
        self.renumber_next(&|next| match next {
            Next::Step(step) => to(step).map(Next::Step),
            other => Some(other),
        });
        self.changed();
    }

    /// Has a scene come before the one before it, or after the one after it. What leads to
    /// either goes on leading there. Returns its number then.
    pub fn move_scene(&mut self, scene: usize, later: bool) -> usize {
        let other = if later {
            scene + 1
        } else {
            scene.saturating_sub(1)
        };
        if scene == other || scene.max(other) >= self.it.steps.len() {
            return scene;
        }
        self.it.steps.swap(scene, other);
        self.renumber_next(&|next| {
            Some(match next {
                Next::Step(step) if step == scene => Next::Step(other),
                Next::Step(step) if step == other => Next::Step(scene),
                next => next,
            })
        });
        self.changed();
        other
    }

    /// What is said in a scene, if it is a talk.
    pub fn talk(&self, scene: usize) -> Option<&Talk> {
        self.it.steps.get(scene)?.talk.as_ref()
    }

    /// Has the talk of a scene be held on the phone, or face to face.
    pub fn by_phone(&mut self, scene: usize, by_phone: bool) {
        let step = self.it.steps.get_mut(scene);
        if let Some(talk) = step.and_then(|step| step.talk.as_mut()) {
            talk.by_phone = by_phone;
            self.changed();
        }
    }

    /// What has to have been done before it, and what is taken to have been as it is tried.
    pub fn after(&self) -> &[Vec<String>] {
        &self.it.plot.after
    }

    /// Has it be the next part of a story after a fact of an earlier mission, whose `story` it
    /// then belongs to, or with `None` stand by itself again. While it is tried that fact is
    /// taken to hold.
    pub fn comes_after(&mut self, fact: Option<&str>, story: &str) {
        let plot = &mut self.it.plot;
        plot.after = fact.map(|fact| vec![fact.to_owned()]).into_iter().collect();
        plot.supposing = fact.map(str::to_owned).into_iter().collect();
        plot.story = if fact.is_some() {
            id_of(story)
        } else {
            String::new()
        };
        self.changed();
    }

    /// The word of the story it is a part of; empty for none.
    pub fn story(&self) -> &str {
        &self.it.plot.story
    }

    fn talk_with_room(&mut self, scene: usize) -> Result<&mut Talk, Refused> {
        let talk = self.it.steps.get_mut(scene).and_then(|it| it.talk.as_mut());
        let talk = talk.ok_or(GONE)?;
        // Lines that are never said together take the room of one. A new one is always said.
        if talk.lines().1 >= MAX_TALK_LINES || talk.says.len() + talk.answers.len() >= MOST_LINES {
            return Err("That is as many lines as a talk has");
        }
        Ok(talk)
    }

    /// Has whoever talks in a scene say one line more.
    pub fn add_line(&mut self, scene: usize, line: &str) -> Result<(), Refused> {
        let line = one_line(line, MAX_TALK_CHARS);
        if line.is_empty() {
            return Ok(());
        }
        self.talk_with_room(scene)?.says.push(Line::always(line));
        self.changed();
        Ok(())
    }

    /// Changes a line of what is said. An empty one takes it out, unless it is the only one.
    pub fn set_line(&mut self, scene: usize, number: usize, line: &str) {
        let line = one_line(line, MAX_TALK_CHARS);
        let talk = self.it.steps.get_mut(scene).and_then(|it| it.talk.as_mut());
        if let Some(talk) = talk
            && let Some(said) = talk.says.get_mut(number)
        {
            if !line.is_empty() {
                said.text = line;
            } else {
                let mut others = talk.says.iter().enumerate();
                if others.any(|(index, it)| index != number && it.needs.is_empty()) {
                    talk.says.remove(number);
                }
            }
            self.changed();
        }
    }

    /// Adds something the player can answer. Returns its number.
    pub fn add_answer(&mut self, scene: usize, text: &str) -> Result<usize, Refused> {
        let text = one_line(text, MAX_TALK_CHARS);
        if text.is_empty() {
            return Err("An answer needs words");
        }
        let talk = self.talk_with_room(scene)?;
        if talk.answers.len() >= MAX_ANSWERS {
            return Err("That is as many answers as a talk has");
        }
        talk.answers.push(answer(&text, None));
        let number = talk.answers.len() - 1;
        self.changed();
        Ok(number)
    }

    /// Changes the words of an answer.
    pub fn set_answer(&mut self, scene: usize, number: usize, text: &str) {
        let text = one_line(text, MAX_TALK_CHARS);
        if let Some(answer) = self.answer_mut(scene, number).filter(|_| !text.is_empty()) {
            answer.text = text;
            self.changed();
        }
    }

    /// Takes an answer out. There is always one that anybody can give.
    pub fn drop_answer(&mut self, scene: usize, number: usize) -> Result<(), Refused> {
        let talk = self.it.steps.get_mut(scene).and_then(|it| it.talk.as_mut());
        let talk = talk.ok_or(GONE)?;
        let mut others = talk.answers.iter().enumerate();
        if !others.any(|(index, it)| index != number && it.needs.is_empty()) {
            return Err("A talk needs an answer that anybody can give");
        }
        if number < talk.answers.len() {
            talk.answers.remove(number);
            self.changed();
        }
        Ok(())
    }

    /// Adds another way on from a scene than doing what it asks. Returns its number.
    pub fn add_way(&mut self, scene: usize, goal: Goal, item: &str) -> Result<usize, Refused> {
        if matches!(goal, Goal::Talk(_)) {
            return Err("A talk is a scene of its own");
        }
        // Somewhere it can lead to: the way it can go wrong, or else the end.
        let next = if self.it.plot.failures.is_empty() {
            Next::End(0)
        } else {
            Next::Fail(0)
        };
        let step = self.it.steps.get_mut(scene).ok_or(GONE)?;
        if step.ways.len() >= MAX_WAYS {
            return Err("That is as many other ways on as a scene has");
        }
        step.ways.push(Way {
            goal,
            function: item.to_owned(),
            next,
            needs: Vec::new(),
            effects: Vec::new(),
        });
        let number = step.ways.len() - 1;
        self.changed();
        Ok(number)
    }

    /// Takes another way on out of a scene.
    pub fn drop_way(&mut self, scene: usize, number: usize) {
        if let Some(step) = self.it.steps.get_mut(scene)
            && number < step.ways.len()
        {
            step.ways.remove(number);
            self.changed();
        }
    }

    /// Has something happen meanwhile, with what it does. Returns its number.
    pub fn add_when(&mut self, goal: Goal, item: &str, effect: Effect) -> Result<usize, Refused> {
        if matches!(goal, Goal::Talk(_)) {
            return Err("A talk is a scene of its own");
        }
        let whens = &mut self.it.plot.whens;
        if whens.len() >= MAX_WHENS {
            return Err("That is as much as can go on meanwhile");
        }
        whens.push(When {
            goal,
            function: item.to_owned(),
            needs: Vec::new(),
            effects: vec![effect],
            next: None,
        });
        let number = whens.len() - 1;
        self.changed();
        Ok(number)
    }

    /// What goes on meanwhile in the order it is shown: first what the clock brings, the
    /// earliest first, and then what the player brings about.
    pub fn timeline(&self) -> Vec<usize> {
        let whens = &self.it.plot.whens;
        let at = |index: &usize| match whens.get(*index).map(|when| when.goal) {
            Some(Goal::Wait(seconds)) => seconds,
            _ => f64::INFINITY,
        };
        let mut order: Vec<usize> = (0..whens.len()).collect();
        order.sort_by(|a, b| at(a).total_cmp(&at(b)));
        order
    }

    /// Takes out something that goes on meanwhile.
    pub fn drop_when(&mut self, number: usize) {
        if number < self.it.plot.whens.len() {
            self.it.plot.whens.remove(number);
            self.changed();
        }
    }

    /// Adds an ending. Returns its number.
    pub fn add_ending(&mut self, text: &str) -> Result<usize, Refused> {
        let endings = &mut self.it.plot.endings;
        if endings.len() >= MAX_ENDINGS {
            return Err("That is as many endings as a mission has");
        }
        let text = one_line(text, MAX_TITLE_CHARS * 2);
        endings.push(Ending {
            id: String::new(),
            text: if text.is_empty() {
                "That is done.".to_owned()
            } else {
                text
            },
            effects: Vec::new(),
        });
        let number = endings.len() - 1;
        self.changed();
        Ok(number)
    }

    /// Changes what the player is told at an ending.
    pub fn say_ending(&mut self, ending: usize, text: &str) {
        let text = one_line(text, MAX_TITLE_CHARS * 2);
        let ending = self.it.plot.endings.get_mut(ending);
        if let Some(ending) = ending.filter(|_| !text.is_empty()) {
            ending.text = text;
            self.changed();
        }
    }

    /// Takes an ending out. There is always one.
    pub fn drop_ending(&mut self, ending: usize) -> Result<(), Refused> {
        if self.it.plot.endings.len() < 2 {
            return Err("A mission needs an ending");
        }
        if ending < self.it.plot.endings.len() {
            self.it.plot.endings.remove(ending);
            let to = without(ending);
            self.renumber_next(&|next| match next {
                Next::End(ending) => to(ending).map(Next::End),
                other => Some(other),
            });
            self.changed();
        }
        Ok(())
    }

    /// Adds a way the mission can go wrong. Returns its number.
    pub fn add_failure(&mut self, text: &str) -> Result<usize, Refused> {
        let failures = &mut self.it.plot.failures;
        if failures.len() >= MAX_ENDINGS {
            return Err("That is as many ways to go wrong as a mission has");
        }
        let text = one_line(text, MAX_TITLE_CHARS * 2);
        failures.push(Failure {
            id: String::new(),
            text: if text.is_empty() {
                "That went wrong.".to_owned()
            } else {
                text
            },
        });
        let number = failures.len() - 1;
        self.changed();
        Ok(number)
    }

    /// Changes what the player is told when it goes wrong in one of its ways.
    pub fn say_failure(&mut self, failure: usize, text: &str) {
        let text = one_line(text, MAX_TITLE_CHARS * 2);
        let failure = self.it.plot.failures.get_mut(failure);
        if let Some(failure) = failure.filter(|_| !text.is_empty()) {
            failure.text = text;
            self.changed();
        }
    }

    /// Takes out a way it can go wrong, with what led there.
    pub fn drop_failure(&mut self, failure: usize) {
        if failure < self.it.plot.failures.len() {
            self.it.plot.failures.remove(failure);
            let to = without(failure);
            self.renumber_next(&|next| match next {
                Next::Fail(failure) => to(failure).map(Next::Fail),
                other => Some(other),
            });
            self.changed();
        }
    }
}

fn answer(text: &str, next: Option<Next>) -> Answer {
    Answer {
        text: text.to_owned(),
        next,
        needs: Vec::new(),
        effects: Vec::new(),
    }
}

/// What is said in a talk until its maker writes it: in the first scene somebody asks for
/// something, and can be turned down.
fn first_talk(asks: bool) -> Talk {
    let (says, answers) = if asks {
        let answers = vec![
            answer("I will.", None),
            answer("Not today.", Some(Next::Leave)),
        ];
        ("Would you help me?", answers)
    } else {
        ("There you are.", vec![answer("Here I am.", None)])
    };
    Talk {
        by_phone: false,
        says: vec![Line::always(says)],
        answers,
    }
}

#[cfg(test)]
mod tests;
