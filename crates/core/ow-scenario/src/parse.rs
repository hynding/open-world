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

fn goal(words: &str) -> Result<Goal, String> {
    let mut words = words.split_whitespace();
    let kind = words.next().ok_or("the step has no goal")?;
    let goal = match kind {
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
    Ok(goal)
}

impl Scenario {
    /// Reads a scenario from text.
    ///
    /// Each line starts with a word: `scenario ID`, `title TEXT`,
    /// `start LATITUDE LONGITUDE HEADING` in degrees, `rule NAME VALUE`, or
    /// `step GOAL | TEXT`. Goals are `travel M`, `sprint S`, `jump N`,
    /// `look DEGREES`, `swim M`, `enter`, `drive M`, `speed KM/H`, `exit`,
    /// `wait S` and `reach LATITUDE LONGITUDE M`. Blank lines and lines
    /// starting with `#` are ignored.
    pub fn parse(text: &str) -> Result<Self, ScenarioError> {
        let mut id = None;
        let mut title = None;
        let mut start = None;
        let mut rules = RuleSet::new();
        let mut steps = Vec::new();
        for (index, raw) in text.lines().enumerate() {
            let line = raw.trim();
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
                    steps.push(Step {
                        text: text.to_owned(),
                        goal: goal(goal_words).map_err(fail)?,
                    });
                }
                other => return Err(fail(format!("unknown line kind {other:?}"))),
            }
        }
        let id = id.ok_or(ScenarioError {
            line: 0,
            reason: "there is no `scenario ID` line".to_owned(),
        })?;
        Ok(Self {
            title: title.unwrap_or_else(|| id.clone()),
            id,
            start,
            rules,
            steps,
        })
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
    }
}
