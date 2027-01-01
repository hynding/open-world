//! Reading and writing the lines of a mission.

use crate::parse::{at_end, deck, deck_words, goal, goal_words, number, positive, spot};
use crate::plot::LEAVE;
use crate::{
    Answer, Effect, Ending, Failure, Happening, Member, Need, Next, Plot, Pose, Scenario, Step,
    Talk, Thing, Way, When,
};
use ow_weather::WeatherKind;

/// What `then`, `do` and `need` lines belong to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Last {
    Step(usize),
    Answer(usize, usize),
    Way(usize, usize),
    When(usize),
    End(usize),
}

/// The lines of a mission as they are read.
#[derive(Debug, Default)]
pub(crate) struct PlotReader {
    plot: Plot,
    last: Option<Last>,
    /// The stage the next step begins, and its line.
    stage: Option<(String, usize)>,
    /// Where things lead, by name, and the line that says so.
    leads: Vec<(Last, String, usize)>,
    /// The stage the mission is taken up at, and the line that says so.
    taken_up: Option<(String, usize)>,
}

/// A name in a mission: small letters, digits and dashes.
fn name(word: Option<&str>, what: &str) -> Result<String, String> {
    let word = word.ok_or_else(|| format!("{what} is missing"))?;
    let is_plain = |letter: char| {
        letter.is_ascii_lowercase() || letter.is_ascii_digit() || letter == '-' || letter == '_'
    };
    if word.chars().all(is_plain) {
        Ok(word.to_owned())
    } else {
        Err(format!("{word:?} is not small letters, digits and dashes"))
    }
}

/// The two halves of a line with a bar in it.
fn halves(rest: &str) -> Result<(&str, String), String> {
    let (words, text) = rest.split_once('|').ok_or("the line needs `... | text`")?;
    let text = text.trim();
    if text.is_empty() {
        return Err("the line has no text after the bar".to_owned());
    }
    Ok((words, text.to_owned()))
}

/// How many of something, 1 if it does not say.
fn count(word: Option<&str>) -> Result<u32, String> {
    match word {
        None => Ok(1),
        Some(word) => match word.parse::<u32>() {
            Ok(count) if count > 0 => Ok(count),
            _ => Err(format!("{word:?} is not how many")),
        },
    }
}

fn cents(word: Option<&str>) -> Result<i64, String> {
    let word = word.ok_or("the amount in cents is missing")?;
    word.parse::<i64>()
        .map_err(|_| format!("{word:?} is not an amount in cents"))
}

/// The place in the cast of whoever goes by a word.
pub(crate) fn member(plot: &Plot, word: Option<&str>) -> Result<usize, String> {
    let word = word.ok_or("who it is about is missing")?;
    (plot.cast.iter().position(|member| member.id == word))
        .ok_or_else(|| format!("there is no `cast {word}` line before this"))
}

/// The place among the things of the one that goes by a word.
pub(crate) fn thing(plot: &Plot, word: Option<&str>) -> Result<usize, String> {
    let word = word.ok_or("what it is about is missing")?;
    (plot.things.iter().position(|thing| thing.id == word))
        .ok_or_else(|| format!("there is no `thing {word}` line before this"))
}

/// The word for weather that is what it would be without the mission.
const ANY_WEATHER: &str = "any";

/// What is done that takes the whole of its line, if it is that.
fn whole_line_effect(rest: &str) -> Result<Option<Effect>, String> {
    let (kind, rest) = rest.split_once(char::is_whitespace).unwrap_or((rest, ""));
    let rest = rest.trim();
    Ok(Some(match kind {
        "tell" if rest.is_empty() => return Err("it does not say what is told".to_owned()),
        "tell" => Effect::Tell(rest.to_owned()),
        "weather" if rest == ANY_WEATHER => Effect::Weather(None),
        "weather" => Effect::Weather(Some(
            WeatherKind::from_words(rest)
                .ok_or_else(|| format!("there is no weather called {rest:?}"))?,
        )),
        _ => return Ok(None),
    }))
}

/// Something that happens around the player, and how strong it is where it can be told.
pub(crate) fn happening(words: &mut std::str::SplitWhitespace<'_>) -> Result<Happening, String> {
    let word = words.next().ok_or("it does not say what happens")?;
    let kind = Happening::ALL
        .into_iter()
        .find(|kind| kind.word() == word)
        .ok_or_else(|| format!("nothing is known of a {word:?} that happens"))?;
    if kind.size().is_none() {
        return Ok(kind);
    }
    let Some(size) = words.next() else {
        return Ok(kind);
    };
    let size = positive(Some(size), "how strong it is")?;
    let (least, most, _) = kind.sizes();
    if (least..=most).contains(&size) {
        Ok(kind.of_size(size))
    } else {
        Err(format!("a {word} is from {least} to {most}"))
    }
}

fn effect(plot: &Plot, rest: &str) -> Result<Effect, String> {
    if let Some(effect) = whole_line_effect(rest)? {
        return Ok(effect);
    }
    let mut words = rest.split_whitespace();
    let kind = words.next().ok_or("it does not say what is done")?;
    let effect = match kind {
        "pay" => Effect::Pay(cents(words.next())?),
        "give" | "take" => {
            let item = words.next().ok_or("the item is missing")?.to_owned();
            let count = count(words.next())?;
            if kind == "give" {
                Effect::Give(item, count)
            } else {
                Effect::Take(item, count)
            }
        }
        "follow" => Effect::Follow(member(plot, words.next())?),
        "stay" => Effect::Stay(member(plot, words.next())?),
        "send" => Effect::Send(
            member(plot, words.next())?,
            number(words.next(), "the latitude in degrees")?,
            number(words.next(), "the longitude in degrees")?,
        ),
        "come" => Effect::Come(member(plot, words.next())?),
        "dance" => Effect::Pose(member(plot, words.next())?, Pose::Dances),
        "go" => Effect::Go(member(plot, words.next())?),
        "thank" => Effect::Thank(member(plot, words.next())?),
        "wrong" => Effect::Wrong(member(plot, words.next())?),
        "mark" => Effect::Mark(name(words.next(), "the word to note it under")?),
        "hour" => {
            let hour = number(words.next(), "the hour of the day")?;
            if !(0.0..24.0).contains(&hour) {
                return Err("an hour is from 0 to 24".to_owned());
            }
            Effect::Hour(hour)
        }
        "event" => Effect::Happen(happening(&mut words)?),
        other => return Err(format!("nothing is known of doing {other:?}")),
    };
    at_end(&mut words)?;
    Ok(effect)
}

fn need(rest: &str) -> Result<Need, String> {
    let mut words = rest.split_whitespace();
    let need = match words.next().ok_or("it does not say what is needed")? {
        "money" => Need::Money(cents(words.next())?),
        "item" => {
            let item = words.next().ok_or("the item is missing")?.to_owned();
            Need::Item(item, count(words.next())?)
        }
        "mark" => Need::Mark(name(words.next(), "the word it was noted under")?),
        "no" => Need::NoMark(name(words.next(), "the word it was noted under")?),
        other => return Err(format!("nothing is known of needing {other:?}")),
    };
    at_end(&mut words)?;
    Ok(need)
}

impl PlotReader {
    /// What has been read of the plot.
    pub(crate) fn plot(&self) -> &Plot {
        &self.plot
    }

    /// Takes a step that was read, as the next.
    pub(crate) fn step(&mut self, steps: &mut Vec<Step>, mut step: Step) {
        step.stage = self.stage.take().map(|(stage, _)| stage);
        self.last = Some(Last::Step(steps.len()));
        steps.push(step);
    }

    /// Reads the line `line`, which begins with `word`, if it is one of a
    /// mission's. Says whether it was.
    pub(crate) fn read(
        &mut self,
        (word, rest): (&str, &str),
        line: usize,
        steps: &mut [Step],
    ) -> Result<bool, String> {
        match word {
            "cast" => {
                let (words, text) = halves(rest)?;
                let mut words = words.split_whitespace();
                let id = name(words.next(), "the word they go by")?;
                if self.plot.cast.iter().any(|member| member.id == id) {
                    return Err(format!("there are two called {id:?}"));
                }
                let (latitude_deg, longitude_deg, heading_deg) = spot(&mut words)?;
                let mut ahead = words.clone();
                let later = ahead.next() == Some("later");
                if later {
                    words = ahead;
                }
                self.plot.cast.push(Member {
                    id,
                    name: text,
                    latitude_deg,
                    longitude_deg,
                    heading_deg,
                    deck_m: deck(&mut words)?,
                    later,
                });
            }
            "thing" => {
                let (words, text) = halves(rest)?;
                let mut words = words.split_whitespace();
                let id = name(words.next(), "the word it goes by")?;
                if self.plot.things.iter().any(|thing| thing.id == id) {
                    return Err(format!("there are two called {id:?}"));
                }
                let latitude_deg = number(words.next(), "the latitude in degrees")?;
                let longitude_deg = number(words.next(), "the longitude in degrees")?;
                let mut ahead = words.clone();
                let like = if ahead.next() == Some("like") {
                    words = ahead;
                    let item = words.next().ok_or("the item it looks like is missing")?;
                    Some(item.to_owned())
                } else {
                    None
                };
                self.plot.things.push(Thing {
                    id,
                    name: text,
                    latitude_deg,
                    longitude_deg,
                    deck_m: deck(&mut words)?,
                    like,
                });
            }
            "hail" => rest.clone_into(&mut self.plot.hail),
            "from" => {
                let mut words = rest.split_whitespace();
                let stage = name(words.next(), "the stage it is taken up at")?;
                at_end(&mut words)?;
                self.taken_up = Some((stage, line));
            }
            "stage" => {
                if self.stage.is_some() {
                    return Err("two stages begin at one step".to_owned());
                }
                let mut words = rest.split_whitespace();
                let stage = name(words.next(), "the name of the stage")?;
                at_end(&mut words)?;
                self.stage = Some((stage, line));
            }
            "say" => {
                let step = self.step_before(steps)?;
                let talk = step.talk.get_or_insert_with(Talk::default);
                if !talk.answers.is_empty() || rest.is_empty() {
                    return Err("a talk says something before its answers, not after".to_owned());
                }
                talk.says.push(rest.to_owned());
            }
            "answer" => {
                let index = steps.len().wrapping_sub(1);
                let step = self.step_before(steps)?;
                let talk = step.talk.as_mut().ok_or("nothing has been said yet")?;
                if rest.is_empty() {
                    return Err("the answer has no words".to_owned());
                }
                talk.answers.push(Answer {
                    text: rest.to_owned(),
                    next: None,
                    needs: Vec::new(),
                    effects: Vec::new(),
                });
                self.last = Some(Last::Answer(index, talk.answers.len() - 1));
            }
            "way" => {
                let index = steps.len().wrapping_sub(1);
                let (to, words) = rest
                    .split_once(char::is_whitespace)
                    .ok_or("a way needs where it leads and what has to happen")?;
                let to = name(Some(to), "where it leads")?;
                let (goal, function) = goal(words, &self.plot)?;
                if matches!(goal, crate::Goal::Talk(_)) {
                    return Err("a way cannot be a talk; an answer can lead there".to_owned());
                }
                let step = self.step_before(steps)?;
                step.ways.push(Way {
                    goal,
                    function,
                    // Until all the names are known.
                    next: Next::Leave,
                    effects: Vec::new(),
                });
                let last = Last::Way(index, step.ways.len() - 1);
                self.leads.push((last, to, line));
                self.last = Some(last);
            }
            "when" => {
                if !steps.is_empty() {
                    return Err("a `when` stands before the first step".to_owned());
                }
                let (goal, function) = goal(rest, &self.plot)?;
                if matches!(goal, crate::Goal::Talk(_) | crate::Goal::Script) {
                    return Err("a `when` cannot be a talk or ask a script".to_owned());
                }
                self.last = Some(Last::When(self.plot.whens.len()));
                self.plot.whens.push(When {
                    goal,
                    function,
                    needs: Vec::new(),
                    effects: Vec::new(),
                    next: None,
                });
            }
            "then" => {
                let mut words = rest.split_whitespace();
                let to = name(words.next(), "where it leads")?;
                at_end(&mut words)?;
                match self.last {
                    Some(last @ (Last::Step(_) | Last::Answer(..) | Last::When(_)))
                        if !self.leads.iter().any(|(other, ..)| *other == last) =>
                    {
                        self.leads.push((last, to, line));
                    }
                    _ => return Err("there is nothing before this that leads on".to_owned()),
                }
            }
            "do" => {
                let effect = effect(&self.plot, rest)?;
                let effects = match self.last {
                    Some(Last::Step(step)) => steps.get_mut(step).map(|step| &mut step.effects),
                    Some(Last::Answer(step, answer)) => steps
                        .get_mut(step)
                        .and_then(|step| step.talk.as_mut()?.answers.get_mut(answer))
                        .map(|answer| &mut answer.effects),
                    Some(Last::Way(step, way)) => steps
                        .get_mut(step)
                        .and_then(|step| step.ways.get_mut(way))
                        .map(|way| &mut way.effects),
                    Some(Last::When(when)) => {
                        (self.plot.whens.get_mut(when)).map(|when| &mut when.effects)
                    }
                    Some(Last::End(ending)) => {
                        (self.plot.endings.get_mut(ending)).map(|ending| &mut ending.effects)
                    }
                    None => None,
                };
                effects
                    .ok_or("there is nothing before this that does anything")?
                    .push(effect);
            }
            "need" => {
                let need = need(rest)?;
                let needs = match self.last {
                    Some(Last::Answer(step, answer)) => steps
                        .get_mut(step)
                        .and_then(|step| step.talk.as_mut()?.answers.get_mut(answer))
                        .map(|answer| &mut answer.needs),
                    Some(Last::When(when)) => {
                        (self.plot.whens.get_mut(when)).map(|when| &mut when.needs)
                    }
                    _ => None,
                };
                needs
                    .ok_or("only an answer or a `when` needs something")?
                    .push(need);
            }
            "end" | "fail" => {
                let (words, text) = halves(rest)?;
                let mut words = words.split_whitespace();
                let id = name(words.next(), "the word it goes by")?;
                at_end(&mut words)?;
                if word == "end" {
                    self.last = Some(Last::End(self.plot.endings.len()));
                    self.plot.endings.push(Ending {
                        id,
                        text,
                        effects: Vec::new(),
                    });
                } else {
                    self.last = None;
                    self.plot.failures.push(Failure { id, text });
                }
            }
            _ => return Ok(false),
        }
        Ok(true)
    }

    /// The step the lines after it belong to.
    fn step_before<'a>(&self, steps: &'a mut [Step]) -> Result<&'a mut Step, String> {
        let is_ended = matches!(self.last, None | Some(Last::End(_)));
        match steps.last_mut() {
            Some(step) if !is_ended => Ok(step),
            _ => Err("there is no step before this that it belongs to".to_owned()),
        }
    }

    /// Finds what every name leads to, now that all are known. Fails with the
    /// line and the reason.
    pub(crate) fn finish(mut self, steps: &mut [Step]) -> Result<Plot, (usize, String)> {
        if let Some((stage, line)) = self.stage.take() {
            return Err((line, format!("no step begins the stage {stage:?}")));
        }
        let mut names: Vec<(&str, Next)> = vec![(LEAVE, Next::Leave)];
        let stages: Vec<(usize, String)> = steps
            .iter()
            .enumerate()
            .filter_map(|(index, step)| Some((index, step.stage.clone()?)))
            .collect();
        names.extend(
            stages
                .iter()
                .map(|(index, stage)| (stage.as_str(), Next::Step(*index))),
        );
        let endings = self.plot.endings.iter().enumerate();
        names.extend(endings.map(|(index, ending)| (ending.id.as_str(), Next::End(index))));
        let failures = self.plot.failures.iter().enumerate();
        names.extend(failures.map(|(index, failure)| (failure.id.as_str(), Next::Fail(index))));
        for (index, (name, _)) in names.iter().enumerate() {
            if names.iter().take(index).any(|(other, _)| other == name) {
                return Err((0, format!("two stages or endings are called {name:?}")));
            }
        }
        let taken_up = match &self.taken_up {
            Some((stage, line)) => match names.iter().find(|(name, _)| name == stage) {
                Some((_, Next::Step(step))) => Some(*step),
                _ => return Err((*line, format!("no stage is called {stage:?}"))),
            },
            None => None,
        };
        let mut led: Vec<(usize, Next)> = Vec::new();
        for (last, to, line) in &self.leads {
            let next = names.iter().find(|(name, _)| name == to);
            let Some((_, next)) = next.copied() else {
                return Err((*line, format!("no stage and no ending is called {to:?}")));
            };
            match *last {
                Last::Step(step) => {
                    if let Some(step) = steps.get_mut(step) {
                        step.next = Some(next);
                    }
                }
                Last::Answer(step, answer) => {
                    let answer = steps
                        .get_mut(step)
                        .and_then(|step| step.talk.as_mut()?.answers.get_mut(answer));
                    if let Some(answer) = answer {
                        answer.next = Some(next);
                    }
                }
                Last::Way(step, way) => {
                    if let Some(way) = steps.get_mut(step).and_then(|step| step.ways.get_mut(way)) {
                        way.next = next;
                    }
                }
                Last::When(when) => led.push((when, next)),
                Last::End(_) => {}
            }
        }
        self.plot.taken_up = taken_up;
        for (when, next) in led {
            if let Some(when) = self.plot.whens.get_mut(when) {
                when.next = Some(next);
            }
        }
        Ok(self.plot)
    }
}

impl Scenario {
    fn next_words(&self, next: Next) -> &str {
        match next {
            Next::Step(step) => self
                .steps
                .get(step)
                .and_then(|step| step.stage.as_deref())
                .unwrap_or_default(),
            Next::End(ending) => (self.plot.endings.get(ending)).map_or("", |ending| &ending.id),
            Next::Fail(failure) => {
                (self.plot.failures.get(failure)).map_or("", |failure| &failure.id)
            }
            Next::Leave => LEAVE,
        }
    }

    fn effect_words(&self, effect: &Effect) -> String {
        let who = |member: &usize| self.plot.cast.get(*member).map_or("", |member| &member.id);
        match effect {
            Effect::Pay(cents) => format!("pay {cents}"),
            Effect::Give(item, count) => format!("give {item} {count}"),
            Effect::Take(item, count) => format!("take {item} {count}"),
            Effect::Follow(member) => format!("follow {}", who(member)),
            Effect::Stay(member) => format!("stay {}", who(member)),
            Effect::Send(member, latitude, longitude) => {
                format!("send {} {latitude} {longitude}", who(member))
            }
            Effect::Come(member) => format!("come {}", who(member)),
            Effect::Pose(member, Pose::Dances) => format!("dance {}", who(member)),
            // Whoever stays, stands.
            Effect::Pose(member, Pose::Stands) => format!("stay {}", who(member)),
            Effect::Go(member) => format!("go {}", who(member)),
            Effect::Thank(member) => format!("thank {}", who(member)),
            Effect::Wrong(member) => format!("wrong {}", who(member)),
            Effect::Mark(word) => format!("mark {word}"),
            Effect::Tell(line) => format!("tell {line}"),
            Effect::Weather(kind) => {
                format!("weather {}", kind.map_or(ANY_WEATHER, WeatherKind::words))
            }
            Effect::Hour(hour) => format!("hour {hour}"),
            Effect::Happen(happening) => {
                let size = happening.size();
                let size = size.map_or(String::new(), |size| format!(" {size}"));
                format!("event {}{size}", happening.word())
            }
        }
    }

    fn effects_text(&self, effects: &[Effect], text: &mut String) {
        for effect in effects {
            text.push_str(&format!("do {}\n", self.effect_words(effect)));
        }
    }

    /// The lines of the plot that come before the steps.
    pub(crate) fn plot_text(&self, text: &mut String) {
        for member in &self.plot.cast {
            text.push_str(&format!(
                "cast {} {} {} {}{}{} | {}\n",
                member.id,
                member.latitude_deg,
                member.longitude_deg,
                member.heading_deg,
                if member.later { " later" } else { "" },
                deck_words(member.deck_m),
                member.name
            ));
        }
        for thing in &self.plot.things {
            text.push_str(&format!(
                "thing {} {} {}{}{} | {}\n",
                thing.id,
                thing.latitude_deg,
                thing.longitude_deg,
                (thing.like.as_ref()).map_or(String::new(), |item| format!(" like {item}")),
                deck_words(thing.deck_m),
                thing.name
            ));
        }
        if !self.plot.hail.is_empty() {
            text.push_str(&format!("hail {}\n", self.plot.hail));
        }
        if let Some(step) = self.plot.taken_up {
            text.push_str(&format!("from {}\n", self.next_words(Next::Step(step))));
        }
        for when in &self.plot.whens {
            let goal = goal_words(when.goal, &when.function, &self.plot);
            text.push_str(&format!("when {goal}\n"));
            needs_text(&when.needs, text);
            self.effects_text(&when.effects, text);
            if let Some(next) = when.next {
                text.push_str(&format!("then {}\n", self.next_words(next)));
            }
        }
    }

    /// The lines of a step.
    pub(crate) fn step_text(&self, step: &Step, text: &mut String) {
        if let Some(stage) = &step.stage {
            text.push_str(&format!("stage {stage}\n"));
        }
        text.push_str(&format!(
            "step {} | {}\n",
            goal_words(step.goal, &step.function, &self.plot),
            step.text
        ));
        self.effects_text(&step.effects, text);
        if let Some(next) = step.next {
            text.push_str(&format!("then {}\n", self.next_words(next)));
        }
        if let Some(talk) = &step.talk {
            for line in &talk.says {
                text.push_str(&format!("say {line}\n"));
            }
            for answer in &talk.answers {
                text.push_str(&format!("answer {}\n", answer.text));
                needs_text(&answer.needs, text);
                self.effects_text(&answer.effects, text);
                if let Some(next) = answer.next {
                    text.push_str(&format!("then {}\n", self.next_words(next)));
                }
            }
        }
        for way in &step.ways {
            text.push_str(&format!(
                "way {} {}\n",
                self.next_words(way.next),
                goal_words(way.goal, &way.function, &self.plot)
            ));
            self.effects_text(&way.effects, text);
        }
    }

    /// The lines of the plot that come after the steps.
    pub(crate) fn endings_text(&self, text: &mut String) {
        for failure in &self.plot.failures {
            text.push_str(&format!("fail {} | {}\n", failure.id, failure.text));
        }
        for ending in &self.plot.endings {
            text.push_str(&format!("end {} | {}\n", ending.id, ending.text));
            self.effects_text(&ending.effects, text);
        }
    }
}

/// The lines of what something needs.
fn needs_text(needs: &[Need], text: &mut String) {
    for need in needs {
        let words = match need {
            Need::Money(cents) => format!("money {cents}"),
            Need::Item(item, count) => format!("item {item} {count}"),
            Need::Mark(word) => format!("mark {word}"),
            Need::NoMark(word) => format!("no {word}"),
        };
        text.push_str(&format!("need {words}\n"));
    }
}

/// The goals that only a mission has, from the words after the first.
pub(crate) fn mission_goal(
    kind: &str,
    words: &mut std::str::SplitWhitespace<'_>,
    plot: &Plot,
) -> Result<Option<(crate::Goal, String)>, String> {
    use crate::Goal;
    let mut item = String::new();
    let goal = match kind {
        "talk" => Goal::Talk(member(plot, words.next())?),
        "harm" => Goal::Harm(member(plot, words.next())?),
        "take" => Goal::Take(thing(plot, words.next())?),
        "arrive" => Goal::Arrive {
            member: member(plot, words.next())?,
            latitude_deg: number(words.next(), "the latitude in degrees")?,
            longitude_deg: number(words.next(), "the longitude in degrees")?,
            within_m: positive(words.next(), "the distance in metres")?,
        },
        "near" => Goal::Near {
            member: member(plot, words.next())?,
            within_m: positive(words.next(), "the distance in metres")?,
            for_s: positive(words.next(), "the time in seconds")?,
        },
        "far" => Goal::Far {
            member: member(plot, words.next())?,
            beyond_m: positive(words.next(), "the distance in metres")?,
        },
        "have" => {
            words
                .next()
                .ok_or("the item is missing")?
                .clone_into(&mut item);
            Goal::Have(f64::from(count(words.next())?))
        }
        _ => return Ok(None),
    };
    Ok(Some((goal, item)))
}

/// The words of a goal that only a mission has.
pub(crate) fn mission_goal_words(goal: crate::Goal, item: &str, plot: &Plot) -> Option<String> {
    use crate::Goal;
    let who = |member: usize| plot.cast.get(member).map_or("", |member| &member.id);
    Some(match goal {
        Goal::Talk(member) => format!("talk {}", who(member)),
        Goal::Harm(member) => format!("harm {}", who(member)),
        Goal::Take(thing) => {
            let id = plot.things.get(thing).map_or("", |thing| &thing.id);
            format!("take {id}")
        }
        Goal::Arrive {
            member,
            latitude_deg,
            longitude_deg,
            within_m,
        } => format!(
            "arrive {} {latitude_deg} {longitude_deg} {within_m}",
            who(member)
        ),
        Goal::Near {
            member,
            within_m,
            for_s,
        } => format!("near {} {within_m} {for_s}", who(member)),
        Goal::Far { member, beyond_m } => format!("far {} {beyond_m}", who(member)),
        Goal::Have(count) => format!("have {item} {count}"),
        _ => return None,
    })
}
