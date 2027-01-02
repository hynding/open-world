//! Reading a scenario from text.

use crate::plot_goals::{mission_goal, mission_goal_words};
use crate::plot_text::PlotReader;
use crate::{Goal, Medal, Plot, Prop, PropKind, Scenario, Start, Step, Talk, Timing};
use ow_games::StuntKind;
use ow_rules::RuleSet;
use std::borrow::Cow;
use std::fmt;

/// Why a scenario could not be read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScenarioError {
    /// The line the problem is on, counted from 1; 0 for the whole text.
    pub line: usize,
    /// What is wrong.
    pub reason: String,
}

impl fmt::Display for ScenarioError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "scenario line {}: {}", self.line, self.reason)
    }
}

impl std::error::Error for ScenarioError {}

pub(crate) fn number(word: Option<&str>, what: &str) -> Result<f64, String> {
    let word = word.ok_or_else(|| format!("{what} is missing"))?;
    match word.parse::<f64>() {
        Ok(value) if value.is_finite() => Ok(value),
        _ => Err(format!("{what} is not a number: {word:?}")),
    }
}

pub(crate) fn positive(word: Option<&str>, what: &str) -> Result<f64, String> {
    let value = number(word, what)?;
    if value > 0.0 {
        Ok(value)
    } else {
        Err(format!("{what} must be above zero"))
    }
}

/// True for a name a script function can have: a letter or underscore,
/// then letters, digits and underscores.
fn is_function_name(word: &str) -> bool {
    let mut letters = word.chars();
    letters
        .next()
        .is_some_and(|first| first.is_ascii_alphabetic() || first == '_')
        && letters.all(|letter| letter.is_ascii_alphanumeric() || letter == '_')
}

pub(crate) fn goal(words: &str, plot: &Plot) -> Result<(Goal, String), String> {
    let mut words = words.split_whitespace();
    let kind = words.next().ok_or("the step has no goal")?;
    let mut function = String::new();
    let goal = match kind {
        "script" => {
            let name = words.next().ok_or("the script function is missing")?;
            if !is_function_name(name) {
                return Err(format!("{name:?} is not a function name"));
            }
            function = name.to_owned();
            Goal::Script
        }
        "travel" => Goal::Travel(positive(words.next(), "the distance in metres")?),
        "sprint" => Goal::Sprint(positive(words.next(), "the time in seconds")?),
        "jump" => Goal::Jump(positive(words.next(), "the number of jumps")?),
        "look" => Goal::Look(positive(words.next(), "the angle in degrees")?.to_radians()),
        "swim" => Goal::Swim(positive(words.next(), "the distance in metres")?),
        "enter" => Goal::Enter,
        "drive" => Goal::Drive(positive(words.next(), "the distance in metres")?),
        "speed" => Goal::Speed(positive(words.next(), "the speed in km/h")? / 3.6),
        "stunt" => {
            let word = words.next().ok_or("the kind of stunt is missing")?;
            let kind = StuntKind::of_word(word).ok_or(format!("unknown stunt {word:?}"))?;
            Goal::Stunt(kind, positive(words.next(), "how large it is")?)
        }
        "ride" => {
            let word = words.next().ok_or("the vehicle is missing")?;
            let kind = PropKind::from_word(word).ok_or(format!("unknown vehicle {word:?}"))?;
            Goal::Ride(kind, positive(words.next(), "the distance in metres")?)
        }
        "try" => {
            let item = words.next().ok_or("the item is missing")?;
            item.clone_into(&mut function);
            Goal::Try
        }
        "exit" => Goal::Exit,
        "wait" => Goal::Wait(positive(words.next(), "the time in seconds")?),
        "reach" | "stand" => Goal::Reach {
            latitude_deg: number(words.next(), "the latitude in degrees")?,
            longitude_deg: number(words.next(), "the longitude in degrees")?,
            within_m: positive(words.next(), "the distance in metres")?,
            on_foot: kind == "stand",
        },
        other => match mission_goal(other, &mut words, plot)? {
            Some((goal, item)) => {
                function = item;
                goal
            }
            None => return Err(format!("unknown goal {other:?}")),
        },
    };
    if words.next().is_some() {
        return Err(format!("too many words for goal {kind:?}"));
    }
    Ok((goal, function))
}

/// A latitude, a longitude and a heading, in degrees.
pub(crate) fn spot(words: &mut std::str::SplitWhitespace<'_>) -> Result<(f64, f64, f64), String> {
    let latitude_deg = number(words.next(), "the latitude")?;
    let longitude_deg = number(words.next(), "the longitude")?;
    let heading_deg = number(words.next(), "the heading")?;
    if latitude_deg.abs() > 90.0 || longitude_deg.abs() > 180.0 {
        return Err("the place is not on the Earth".to_owned());
    }
    Ok((latitude_deg, longitude_deg, heading_deg))
}

/// Fails when anything is left of a line that should have ended.
pub(crate) fn at_end(words: &mut std::str::SplitWhitespace<'_>) -> Result<(), String> {
    match words.next() {
        None => Ok(()),
        Some(word) => Err(format!("{word:?} is one word too many")),
    }
}

/// The end of a line that may say `on HEIGHT`: how high what something stands on is, in
/// metres above the ellipsoid.
pub(crate) fn deck(words: &mut std::str::SplitWhitespace<'_>) -> Result<Option<f64>, String> {
    let deck_m = match words.next() {
        None => return Ok(None),
        Some("on") => number(words.next(), "the height of the deck in metres")?,
        Some(word) => return Err(format!("{word:?} is one word too many")),
    };
    at_end(words)?;
    Ok(Some(deck_m))
}

/// A deck as [`deck`] reads it.
pub(crate) fn deck_words(deck_m: Option<f64>) -> String {
    deck_m.map_or(String::new(), |deck_m| format!(" on {deck_m}"))
}

/// Reads the rest of a `start` line.
pub(crate) fn start(rest: &str) -> Result<Start, String> {
    let mut words = rest.split_whitespace();
    let (latitude_deg, longitude_deg, heading_deg) = spot(&mut words)?;
    let mut ahead = words.clone();
    let aloft_m = match ahead.next() {
        None | Some("on") => None,
        word => {
            words = ahead;
            Some(positive(word, "the height above the ground in metres")?)
        }
    };
    let deck_m = deck(&mut words)?;
    Ok(Start {
        latitude_deg,
        longitude_deg,
        heading_deg,
        aloft_m,
        deck_m,
    })
}

/// Reads the rest of a `place` line.
fn prop(rest: &str) -> Result<Prop, String> {
    let mut words = rest.split_whitespace();
    let word = words.next().ok_or("the vehicle is missing")?;
    let kind = PropKind::from_word(word)
        .ok_or_else(|| format!("{word:?} is not a vehicle a scenario can put out"))?;
    let (latitude_deg, longitude_deg, heading_deg) = spot(&mut words)?;
    let state = words.clone().next();
    let (lies_low, is_towed) = (state == Some("low"), state == Some("tow"));
    if lies_low && kind != PropKind::Boat {
        return Err(format!("only a boat can lie low, not a {word}"));
    }
    if is_towed && !matches!(kind, PropKind::Boat | PropKind::Dinghy) {
        return Err(format!("only a boat or a dinghy is towed, not a {word}"));
    }
    if lies_low || is_towed {
        words.next();
    }
    let deck_m = deck(&mut words)?;
    Ok(Prop {
        kind,
        latitude_deg,
        longitude_deg,
        heading_deg,
        deck_m,
        lies_low,
        is_towed,
    })
}

/// Reads the rest of a `medal` line into the timing.
fn medal(rest: &str, timing: &mut Timing) -> Result<(), String> {
    let mut words = rest.split_whitespace();
    let word = words.next().ok_or("the medal is missing")?;
    let medal = Medal::from_word(word)
        .ok_or_else(|| format!("a medal is gold, silver or bronze, not {word:?}"))?;
    let seconds = positive(words.next(), "the time in seconds")?;
    at_end(&mut words)?;
    for (held, slot) in Medal::ALL.into_iter().zip(&mut timing.medals_s) {
        if held == medal {
            *slot = Some(seconds);
        }
    }
    Ok(())
}

/// The goal of a talk that is a call as the same talk face to face, and whether it was one.
fn by_phone(words: &str) -> (Cow<'_, str>, bool) {
    match words.trim_start().strip_prefix("call ") {
        Some(whom) => (Cow::Owned(format!("talk {whom}")), true),
        None => (Cow::Borrowed(words), false),
    }
}

/// A goal as the words [`Scenario::parse`] reads.
pub(crate) fn goal_words(goal: Goal, function: &str, plot: &Plot) -> String {
    match goal {
        Goal::Travel(m) => format!("travel {m}"),
        Goal::Sprint(s) => format!("sprint {s}"),
        Goal::Jump(n) => format!("jump {n}"),
        Goal::Look(rad) => format!("look {}", rad.to_degrees()),
        Goal::Swim(m) => format!("swim {m}"),
        Goal::Enter => "enter".to_owned(),
        Goal::Drive(m) => format!("drive {m}"),
        Goal::Speed(m_s) => format!("speed {}", m_s * 3.6),
        Goal::Stunt(kind, amount) => format!("stunt {} {amount}", kind.word()),
        Goal::Ride(kind, m) => format!("ride {} {m}", kind.word()),
        Goal::Try => format!("try {function}"),
        Goal::Exit => "exit".to_owned(),
        Goal::Reach {
            latitude_deg,
            longitude_deg,
            within_m,
            on_foot,
        } => {
            let word = if on_foot { "stand" } else { "reach" };
            format!("{word} {latitude_deg} {longitude_deg} {within_m}")
        }
        Goal::Wait(s) => format!("wait {s}"),
        Goal::Script => format!("script {function}"),
        _ => mission_goal_words(goal, function, plot).unwrap_or_default(),
    }
}

impl Scenario {
    /// Reads a scenario from text.
    ///
    /// Each line starts with a word: `scenario ID`, `title TEXT`,
    /// `author NAME`, `start LATITUDE LONGITUDE HEADING` in degrees, which may
    /// end with a height above the ground in metres, `rule NAME VALUE`,
    /// `limit SECONDS`, `medal gold|silver|bronze SECONDS`, `tried SECONDS` for
    /// the best time of whoever made it,
    /// `place VEHICLE LATITUDE LONGITUDE HEADING` or
    /// `step GOAL | TEXT`. Goals are `travel M`, `sprint S`, `jump N`,
    /// `look DEGREES`, `swim M`, `enter`, `drive M`, `ride VEHICLE M`, `speed KM/H`, `exit`,
    /// `try ITEM`, which has it used while it is in the hand,
    /// `wait S`, `reach LATITUDE LONGITUDE M`, `stand LATITUDE LONGITUDE M`,
    /// which is reached only on foot, and `script FUNCTION`. A `start` or a
    /// `place` line may end with `on HEIGHT`: about how high the deck it
    /// is on is, in metres above the ellipsoid. Blank
    /// lines and lines starting with `#` are ignored. Everything between a
    /// `script` line and an `end script` line is the scenario's script,
    /// kept as it is written.
    ///
    /// The lines of a mission are told of at [`Plot`], those of a place to practise in at
    /// [`Practice`](crate::Practice).
    pub fn parse(text: &str) -> Result<Self, ScenarioError> {
        let scenario = Self::unfinished(text)?;
        match scenario.problem() {
            Some(reason) => Err(ScenarioError { line: 0, reason }),
            None => Ok(scenario),
        }
    }

    /// What is wrong with the scenario as a whole, if anything.
    fn problem(&self) -> Option<String> {
        if let Some(problem) = self.timing.problem() {
            return Some(problem);
        }
        if self.timing.is_timed() && self.steps.len() < 2 {
            return Some(
                "a timed scenario needs a step that brings the player to the start \
                 and at least one after it"
                    .to_owned(),
            );
        }
        self.practice_problem().or_else(|| self.plot_problem())
    }

    /// Reads a scenario like [`Scenario::parse`], but one that need not be finished: every line
    /// reads, and what leads nowhere or is never come to is let be.
    pub fn unfinished(text: &str) -> Result<Self, ScenarioError> {
        let mut id = None;
        let mut title = None;
        let mut author = String::new();
        let mut tried_s = None;
        let mut start_at = None;
        let mut timing = Timing::default();
        let mut props = Vec::new();
        let mut rules = RuleSet::new();
        let mut steps: Vec<Step> = Vec::new();
        let mut plot = PlotReader::default();
        let mut practice: Option<crate::Practice> = None;
        let mut script = String::new();
        let mut script_from = None;
        for (index, raw) in text.lines().enumerate() {
            let line = raw.trim();
            if script_from.is_some() {
                if line == "end script" {
                    script_from = None;
                } else {
                    script.push_str(raw);
                    script.push('\n');
                }
                continue;
            }
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let fail = |reason: String| ScenarioError {
                line: index + 1,
                reason,
            };
            let (word, rest) = line.split_once(char::is_whitespace).unwrap_or((line, ""));
            let rest = rest.trim();
            match word {
                "scenario" => {
                    if rest.is_empty() || rest.contains(char::is_whitespace) {
                        return Err(fail("the id must be one word".to_owned()));
                    }
                    id = Some(rest.to_owned());
                }
                "title" => title = Some(rest.to_owned()),
                "author" => rest.clone_into(&mut author),
                "tried" => {
                    let mut words = rest.split_whitespace();
                    tried_s = Some(positive(words.next(), "the time in seconds").map_err(fail)?);
                    at_end(&mut words).map_err(fail)?;
                }
                "start" => start_at = Some(start(rest).map_err(fail)?),
                "place" => props.push(prop(rest).map_err(fail)?),
                "medal" => medal(rest, &mut timing).map_err(fail)?,
                "limit" => {
                    let mut words = rest.split_whitespace();
                    timing.limit_s =
                        Some(positive(words.next(), "the time in seconds").map_err(fail)?);
                    at_end(&mut words).map_err(fail)?;
                }
                "rule" => {
                    let mut words = rest.split_whitespace();
                    let name = words
                        .next()
                        .ok_or_else(|| fail("the rule has no name".to_owned()))?;
                    let value = number(words.next(), "the rule's value").map_err(fail)?;
                    rules
                        .set(name, value)
                        .map_err(|error| fail(error.to_string()))?;
                }
                "step" => {
                    let (goal_words, text) = rest
                        .split_once('|')
                        .ok_or_else(|| fail("a step needs `goal | text`".to_owned()))?;
                    let text = text.trim();
                    if text.is_empty() {
                        return Err(fail("the step has no text".to_owned()));
                    }
                    let (goal_words, by_phone) = by_phone(goal_words);
                    let (goal, function) = goal(&goal_words, plot.plot()).map_err(fail)?;
                    let mut step = Step::new(text.to_owned(), goal, function);
                    step.talk = by_phone.then(|| Talk {
                        by_phone,
                        ..Talk::default()
                    });
                    plot.step(&mut steps, step);
                }
                "practice" => practice = Some(crate::Practice::read(rest).map_err(fail)?),
                "lend" => practice
                    .as_mut()
                    .ok_or_else(|| "`lend` stands after a `practice` line".to_owned())
                    .and_then(|practice| practice.read_lend(rest))
                    .map_err(fail)?,
                "script" => {
                    if !rest.is_empty() {
                        return Err(fail("`script` stands alone on its line".to_owned()));
                    }
                    if !script.is_empty() {
                        return Err(fail("a scenario has one script".to_owned()));
                    }
                    script_from = Some(index + 1);
                }
                other => {
                    let known = plot.read((other, rest), index + 1, &mut steps);
                    if !known.map_err(fail)? {
                        return Err(fail(format!("unknown line kind {other:?}")));
                    }
                }
            }
        }
        if let Some(line) = script_from {
            return Err(ScenarioError {
                line,
                reason: "the script has no `end script` line".to_owned(),
            });
        }
        let id = id.ok_or(ScenarioError {
            line: 0,
            reason: "there is no `scenario ID` line".to_owned(),
        })?;
        let plot =
            (plot.finish(&mut steps)).map_err(|(line, reason)| ScenarioError { line, reason })?;
        if let Some(step) = steps
            .iter()
            .find(|step| step.goal == Goal::Script && script.is_empty())
        {
            return Err(ScenarioError {
                line: 0,
                reason: format!(
                    "the step {:?} asks the script, and there is no script",
                    step.text
                ),
            });
        }
        Ok(Self {
            title: title.unwrap_or_else(|| id.clone()),
            id,
            author,
            tried_s,
            start: start_at,
            rules,
            steps,
            script,
            timing,
            props,
            plot,
            practice,
        })
    }

    /// The scenario as text that [`Scenario::parse`] reads back to the
    /// same scenario.
    pub fn to_text(&self) -> String {
        let mut text = format!("scenario {}\ntitle {}\n", self.id, self.title);
        if !self.author.is_empty() {
            text.push_str(&format!("author {}\n", self.author));
        }
        if let Some(start) = &self.start {
            text.push_str(&format!(
                "start {} {} {}",
                start.latitude_deg, start.longitude_deg, start.heading_deg
            ));
            if let Some(aloft_m) = start.aloft_m {
                text.push_str(&format!(" {aloft_m}"));
            }
            text.push_str(&deck_words(start.deck_m));
            text.push('\n');
        }
        if let Some(limit_s) = self.timing.limit_s {
            text.push_str(&format!("limit {limit_s}\n"));
        }
        for medal in Medal::ALL {
            if let Some(seconds) = self.timing.medal_s(medal) {
                text.push_str(&format!("medal {medal} {seconds}\n"));
            }
        }
        if let Some(tried_s) = self.tried_s {
            text.push_str(&format!("tried {tried_s}\n"));
        }
        if let Some(practice) = &self.practice {
            text.push_str(&practice.text());
        }
        for prop in &self.props {
            text.push_str(&format!(
                "place {} {} {} {}{}{}\n",
                prop.kind.word(),
                prop.latitude_deg,
                prop.longitude_deg,
                prop.heading_deg,
                match (prop.lies_low, prop.is_towed) {
                    (true, _) => " low",
                    (false, true) => " tow",
                    (false, false) => "",
                },
                deck_words(prop.deck_m)
            ));
        }
        for (name, value) in self.rules.iter() {
            text.push_str(&format!("rule {name} {value}\n"));
        }
        if !self.script.is_empty() {
            text.push_str("script\n");
            text.push_str(&self.script);
            if !self.script.ends_with('\n') {
                text.push('\n');
            }
            text.push_str("end script\n");
        }
        self.plot_text(&mut text);
        for step in &self.steps {
            self.step_text(step, &mut text);
        }
        self.endings_text(&mut text);
        text
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_scenario_is_read_in_full() {
        let text = "# A test\nscenario try-me\ntitle Try me\nstart 34.01 -118.49 45\n\
                    rule character.jump_height_m 0.6\n\
                    step travel 10 | Walk about.\nstep speed 36 | Go faster.\n\
                    step reach 34.02 -118.5 25 | Find the pier.\nstep enter | Get in.\n";
        let scenario = Scenario::parse(text).unwrap();
        assert_eq!(scenario.id, "try-me");
        assert_eq!(scenario.title, "Try me");
        assert_eq!(scenario.start.unwrap().heading_deg, 45.0);
        assert_eq!(scenario.rules.get("character.jump_height_m"), Some(0.6));
        assert_eq!(scenario.steps.len(), 4);
        assert_eq!(scenario.steps[0].goal, Goal::Travel(10.0));
        assert_eq!(scenario.steps[1].goal, Goal::Speed(10.0));
        assert_eq!(scenario.steps[3].text, "Get in.");
    }

    #[test]
    fn a_script_is_kept_as_written_and_names_its_steps() {
        let text = "scenario wet\ntitle Before the rain\nscript\n\
                    fn dry() {\n    # not a comment here\n    weather() != \"rain\"\n}\n\
                    end script\nstep script dry | Get indoors before the rain.\n";
        let scenario = Scenario::parse(text).unwrap();
        assert_eq!(
            scenario.script,
            "fn dry() {\n    # not a comment here\n    weather() != \"rain\"\n}\n"
        );
        assert_eq!(scenario.steps[0].goal, Goal::Script);
        assert_eq!(scenario.steps[0].function, "dry");
    }

    #[test]
    fn a_scenario_written_out_reads_back_the_same() {
        let text = "scenario try-me\ntitle Try me\nauthor Ann Lee\ntried 28.4\n\
                    start 34.01 -118.49 45 900 on -31.5\n\
                    limit 90\nmedal gold 30\nmedal bronze 60.5\n\
                    place boat 34.002 -118.5 270\nplace car 34.003 -118.49 0 on 4\n\
                    rule character.jump_height_m 0.6\nscript\nfn ok() { true }\nend script\n\
                    step travel 10 | Walk about.\nstep speed 36 | Go faster.\n\
                    step look 90 | Look.\nstep reach 34.02 -118.5 25 | Find the pier.\n\
                    step enter | Get in.\nstep script ok | Wait for it.\n";
        let scenario = Scenario::parse(text).unwrap();
        let again = Scenario::parse(&scenario.to_text()).unwrap();
        assert_eq!(again.id, scenario.id);
        assert_eq!(again.start, scenario.start);
        assert_eq!(again.script, scenario.script);
        assert_eq!(again.rules, scenario.rules);
        assert_eq!(again.start.unwrap().aloft_m, Some(900.0));
        assert_eq!(again.start.unwrap().deck_m, Some(-31.5));
        assert_eq!(
            (again.author.as_str(), again.tried_s),
            ("Ann Lee", Some(28.4))
        );
        assert_eq!(again.timing, scenario.timing);
        assert_eq!(again.timing.medal_s(Medal::Bronze), Some(60.5));
        assert_eq!(again.props, scenario.props);
        assert_eq!(again.props[0].kind, PropKind::Boat);
        assert_eq!(again.steps.len(), scenario.steps.len());
        for (a, b) in again.steps.iter().zip(&scenario.steps) {
            assert_eq!(a.text, b.text);
            assert_eq!(a.function, b.function);
            match (a.goal, b.goal) {
                (Goal::Look(x), Goal::Look(y)) | (Goal::Speed(x), Goal::Speed(y)) => {
                    assert!((x - y).abs() < 1e-9);
                }
                (x, y) => assert_eq!(x, y),
            }
        }
    }

    #[test]
    fn mistakes_name_their_line() {
        let line = |text: &str| Scenario::parse(text).unwrap_err().line;
        assert_eq!(line("title No id"), 0);
        assert_eq!(line("scenario a\nstep fly 3 | Fly."), 2);
        assert_eq!(line("scenario a\nstep travel | Walk."), 2);
        assert_eq!(line("scenario a\nstep travel -4 | Walk."), 2);
        assert_eq!(line("scenario a\nstep travel 4"), 2);
        assert_eq!(line("scenario a\nstep travel 4 5 | Walk."), 2);
        assert_eq!(line("scenario a b"), 1);
        assert_eq!(line("scenario a\nstart 95 0 0"), 2);
        assert_eq!(line("scenario a\nstart 1 2 3 0"), 2);
        assert_eq!(line("scenario a\nstart 1 2 3 on"), 2);
        assert_eq!(line("scenario a\nstart 1 2 3 on 4 5"), 2);
        assert_eq!(line("scenario a\nplace car 1 2 3 4"), 2);
        assert_eq!(line("scenario a\nplace whale 1 2 3"), 2);
        assert_eq!(line("scenario a\nplace boat 1 2"), 2);
        assert_eq!(line("scenario a\nmedal tin 20"), 2);
        assert_eq!(line("scenario a\nlimit -1"), 2);
        assert_eq!(line("scenario a\nlimit 20\nstep jump 1 | Jump."), 0);
        assert_eq!(
            line("scenario a\nmedal gold 20\nmedal silver 10\nstep jump 1 | A.\nstep jump 1 | B."),
            0
        );
        assert_eq!(line("scenario a\nrule x"), 2);
        assert_eq!(line("scenario a\nbogus"), 2);
        assert_eq!(line("scenario a\nscript\nfn f() {}"), 2);
        assert_eq!(line("scenario a\nstep script 9lives | Wait."), 2);
        assert_eq!(line("scenario a\nstep script f | Wait."), 0);
    }
}
