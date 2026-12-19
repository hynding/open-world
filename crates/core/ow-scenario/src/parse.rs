//! Reading a scenario from text.

use crate::{Goal, Scenario, Start, Step};
use ow_rules::RuleSet;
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

fn number(word: Option<&str>, what: &str) -> Result<f64, String> {
    let word = word.ok_or_else(|| format!("{what} is missing"))?;
    match word.parse::<f64>() {
        Ok(value) if value.is_finite() => Ok(value),
        _ => Err(format!("{what} is not a number: {word:?}")),
    }
}

fn positive(word: Option<&str>, what: &str) -> Result<f64, String> {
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

fn goal(words: &str) -> Result<(Goal, String), String> {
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
        "exit" => Goal::Exit,
        "wait" => Goal::Wait(positive(words.next(), "the time in seconds")?),
        "reach" => Goal::Reach {
            latitude_deg: number(words.next(), "the latitude in degrees")?,
            longitude_deg: number(words.next(), "the longitude in degrees")?,
            within_m: positive(words.next(), "the distance in metres")?,
        },
        other => return Err(format!("unknown goal {other:?}")),
    };
    if words.next().is_some() {
        return Err(format!("too many words for goal {kind:?}"));
    }
    Ok((goal, function))
}

/// A goal as the words [`Scenario::parse`] reads.
fn goal_words(goal: Goal, function: &str) -> String {
    match goal {
        Goal::Travel(m) => format!("travel {m}"),
        Goal::Sprint(s) => format!("sprint {s}"),
        Goal::Jump(n) => format!("jump {n}"),
        Goal::Look(rad) => format!("look {}", rad.to_degrees()),
        Goal::Swim(m) => format!("swim {m}"),
        Goal::Enter => "enter".to_owned(),
        Goal::Drive(m) => format!("drive {m}"),
        Goal::Speed(m_s) => format!("speed {}", m_s * 3.6),
        Goal::Exit => "exit".to_owned(),
        Goal::Reach {
            latitude_deg,
            longitude_deg,
            within_m,
        } => format!("reach {latitude_deg} {longitude_deg} {within_m}"),
        Goal::Wait(s) => format!("wait {s}"),
        Goal::Script => format!("script {function}"),
    }
}

impl Scenario {
    /// Reads a scenario from text.
    ///
    /// Each line starts with a word: `scenario ID`, `title TEXT`,
    /// `start LATITUDE LONGITUDE HEADING` in degrees, `rule NAME VALUE`, or
    /// `step GOAL | TEXT`. Goals are `travel M`, `sprint S`, `jump N`,
    /// `look DEGREES`, `swim M`, `enter`, `drive M`, `speed KM/H`, `exit`,
    /// `wait S`, `reach LATITUDE LONGITUDE M` and `script FUNCTION`. Blank
    /// lines and lines starting with `#` are ignored. Everything between a
    /// `script` line and an `end script` line is the scenario's script,
    /// kept as it is written.
    pub fn parse(text: &str) -> Result<Self, ScenarioError> {
        let mut id = None;
        let mut title = None;
        let mut start = None;
        let mut rules = RuleSet::new();
        let mut steps = Vec::new();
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
                "start" => {
                    let mut words = rest.split_whitespace();
                    let latitude_deg = number(words.next(), "the latitude").map_err(fail)?;
                    let longitude_deg = number(words.next(), "the longitude").map_err(fail)?;
                    let heading_deg = number(words.next(), "the heading").map_err(fail)?;
                    if latitude_deg.abs() > 90.0 || longitude_deg.abs() > 180.0 {
                        return Err(fail("the start is not on the Earth".to_owned()));
                    }
                    start = Some(Start {
                        latitude_deg,
                        longitude_deg,
                        heading_deg,
                    });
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
                    let (goal, function) = goal(goal_words).map_err(fail)?;
                    steps.push(Step {
                        text: text.to_owned(),
                        goal,
                        function,
                    });
                }
                "script" => {
                    if !rest.is_empty() {
                        return Err(fail("`script` stands alone on its line".to_owned()));
                    }
                    if !script.is_empty() {
                        return Err(fail("a scenario has one script".to_owned()));
                    }
                    script_from = Some(index + 1);
                }
                other => return Err(fail(format!("unknown line kind {other:?}"))),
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
            start,
            rules,
            steps,
            script,
        })
    }

    /// The scenario as text that [`Scenario::parse`] reads back to the
    /// same scenario.
    pub fn to_text(&self) -> String {
        let mut text = format!("scenario {}\ntitle {}\n", self.id, self.title);
        if let Some(start) = &self.start {
            text.push_str(&format!(
                "start {} {} {}\n",
                start.latitude_deg, start.longitude_deg, start.heading_deg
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
        for step in &self.steps {
            text.push_str(&format!(
                "step {} | {}\n",
                goal_words(step.goal, &step.function),
                step.text
            ));
        }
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
        let text = "scenario try-me\ntitle Try me\nstart 34.01 -118.49 45\n\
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
        assert_eq!(line("scenario a\nrule x"), 2);
        assert_eq!(line("scenario a\nbogus"), 2);
        assert_eq!(line("scenario a\nscript\nfn f() {}"), 2);
        assert_eq!(line("scenario a\nstep script 9lives | Wait."), 2);
        assert_eq!(line("scenario a\nstep script f | Wait."), 0);
    }
}
