//! Reading an experiment from text.

use super::{
    Counted, Doing, Experiment, Gauge, Knob, Look, MAX_TRIALS, MAX_WATCHED, Place, Tally, Varied,
    What,
};
use crate::parse::{at_end, deck, number, positive, start};
use crate::plot_text::happening;
use ow_rules::RuleSet;
use std::fmt;
use std::str::SplitWhitespace;

/// The names that the tables have columns of already.
const TAKEN: [&str; 5] = ["setting", "run", "seed", "from_s", "to_s"];
/// How long the town settles and how many times a setting is lived through, if it is not said.
const SETTLES_S: f64 = 60.0;
const RUNS: u32 = 8;
/// The most rows a run may have.
const MAX_ROWS: f64 = 10_000.0;

/// Why an experiment could not be read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExperimentError {
    /// The line the problem is on, counted from 1; 0 for the whole text.
    pub line: usize,
    /// What is wrong.
    pub reason: String,
}

impl fmt::Display for ExperimentError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.line {
            0 => write!(f, "{}", self.reason),
            line => write!(f, "line {line}: {}", self.reason),
        }
    }
}

impl std::error::Error for ExperimentError {}

/// A name that can head a column.
fn name(word: Option<&str>) -> Result<String, String> {
    let word = word.ok_or("the name is missing")?;
    let is_fine = word.starts_with(|first: char| first.is_ascii_lowercase())
        && word
            .chars()
            .all(|it| it.is_ascii_lowercase() || it.is_ascii_digit() || it == '_');
    if is_fine {
        Ok(word.to_owned())
    } else {
        Err(format!(
            "{word:?} is no name: small letters, digits and underscores, a letter first"
        ))
    }
}

fn whole(word: Option<&str>, what: &str, most: u32) -> Result<u32, String> {
    let word = word.ok_or_else(|| format!("{what} is missing"))?;
    word.parse()
        .ok()
        .filter(|value| (1..=most).contains(value))
        .ok_or_else(|| format!("{what} is a whole number from 1 to {most}, not {word:?}"))
}

fn place(words: &mut SplitWhitespace<'_>) -> Result<Place, String> {
    let latitude_deg = number(words.next(), "the latitude")?;
    let longitude_deg = number(words.next(), "the longitude")?;
    if latitude_deg.abs() > 90.0 || longitude_deg.abs() > 180.0 {
        return Err("the place is not on the Earth".to_owned());
    }
    Ok((latitude_deg, longitude_deg))
}

fn hour(value: f64) -> Result<f64, String> {
    if (0.0..24.0).contains(&value) {
        Ok(value)
    } else {
        Err(format!("an hour is from 0 to below 24, not {value}"))
    }
}

fn counted(word: Option<&str>) -> Result<Counted, String> {
    let all = Counted::ALL;
    let known = all.into_iter().find(|kind| Some(kind.word()) == word);
    known.ok_or_else(|| {
        format!(
            "what is counted is vehicles, bicycles or people, not {:?}",
            word.unwrap_or_default()
        )
    })
}

fn doing(rest: &str) -> Result<Doing, String> {
    let mut words = rest.split_whitespace();
    let name = name(words.next())?;
    // The size of what happens may be left out, so what it is ends where `from` begins.
    let (what, when) = rest
        .split_once(" from ")
        .ok_or("it does not say `from` which second")?;
    let mut when = when.split_whitespace();
    let from_s = number(when.next(), "the second it begins")?;
    let until_s = match when.next() {
        None => None,
        Some("until") => Some(number(when.next(), "the second it ends")?),
        Some(word) => return Err(format!("{word:?} is one word too many")),
    };
    at_end(&mut when)?;
    let mut words = what.split_whitespace();
    words.next();
    let what = if words.clone().next() == Some("shut") {
        words.next();
        What::Shut {
            at: place(&mut words)?,
            within_m: positive(words.next(), "how near in metres")?,
        }
    } else {
        What::Happen(happening(&mut words)?)
    };
    at_end(&mut words)?;
    if until_s.is_some() && !matches!(what, What::Shut { .. }) {
        return Err("only what is shut ends at a second".to_owned());
    }
    if until_s.is_some_and(|until_s| until_s <= from_s) {
        return Err("it ends before it begins".to_owned());
    }
    Ok(Doing {
        name,
        what,
        from_s,
        until_s,
    })
}

fn varied(rest: &str, doings: &[Doing]) -> Result<Varied, String> {
    let mut words = rest.split_whitespace();
    let (knob, called) = match words.next() {
        Some("hour") => (Knob::Hour, "hour".to_owned()),
        Some("rule") => {
            let name = words.next().ok_or("the rule is missing")?.to_owned();
            (Knob::Rule(name.clone()), name)
        }
        Some("do") => {
            let name = words.next().ok_or("what is done is missing")?;
            let number = doings.iter().position(|doing| doing.name == name);
            let number = number.ok_or_else(|| format!("no `do` line above is called {name:?}"))?;
            (Knob::Doing(number), name.to_owned())
        }
        other => {
            return Err(format!(
                "what is varied is a rule, the hour or a do, not {:?}",
                other.unwrap_or_default()
            ));
        }
    };
    let mut values: Vec<(String, f64)> = Vec::new();
    for word in words {
        let (shown, value) = match (&knob, word) {
            (Knob::Doing(_), "off") => (word, 0.0),
            (Knob::Doing(doing), _) => {
                let sized = doings.get(*doing).and_then(Doing::sized);
                let value = match (word, sized) {
                    ("on", Some((size, ..))) => size,
                    ("on", None) => 1.0,
                    (_, Some((_, least, most))) => {
                        let size = number(Some(word), "how strong it is")?;
                        if !(least..=most).contains(&size) {
                            return Err(format!("it is from {least} to {most}, not {word}"));
                        }
                        size
                    }
                    (_, None) => {
                        return Err(format!("it is done `on` or `off`, not {word:?}"));
                    }
                };
                (word, value)
            }
            _ => {
                let (shown, value) = word.split_once('=').unwrap_or((word, word));
                (shown, number(Some(value), "the value")?)
            }
        };
        if knob == Knob::Hour {
            hour(value)?;
        }
        if shown.is_empty() || values.iter().any(|(known, _)| known == shown) {
            return Err(format!("{shown:?} is there twice, or has no name"));
        }
        values.push((shown.to_owned(), value));
    }
    if values.is_empty() {
        return Err("it has no values".to_owned());
    }
    Ok(Varied {
        knob,
        name: called,
        values,
    })
}

/// Reads what a `line`, an `area`, a `trip` or a `tally` measures.
fn gauge(kind: &str, rest: &str, known: &[Gauge]) -> Result<Gauge, String> {
    let mut words = rest.split_whitespace();
    if kind == "tally" {
        let word = words.next().ok_or("what is counted is missing")?;
        at_end(&mut words)?;
        let all = Tally::ALL;
        let tally = all.into_iter().find(|tally| tally.word() == word);
        let tally = tally.ok_or_else(|| {
            let words: Vec<&str> = all.iter().map(|tally| tally.word()).collect();
            format!("nobody counts {word:?}; there is {}", words.join(", "))
        })?;
        return Ok(Gauge {
            name: word.to_owned(),
            look: Look::Tally(tally),
        });
    }
    let name = name(words.next())?;
    let look = match kind {
        "line" => {
            let counted = counted(words.next())?;
            let between = (place(&mut words)?, place(&mut words)?);
            if between.0 == between.1 {
                return Err("the line begins where it ends".to_owned());
            }
            Look::Line {
                counted,
                between,
                height_m: deck(&mut words)?,
            }
        }
        "area" => Look::Area {
            counted: counted(words.next())?,
            at: place(&mut words)?,
            within_m: positive(words.next(), "how far it goes in metres")?,
            height_m: deck(&mut words)?,
        },
        _ => {
            let mut line = || {
                let word = words.next().ok_or("a trip goes from one line to another")?;
                let number = known.iter().position(|gauge| gauge.name == word);
                let number = number.ok_or_else(|| format!("no line above is called {word:?}"))?;
                match known.get(number).map(|gauge| &gauge.look) {
                    Some(Look::Line { counted, .. }) => Ok((number, *counted)),
                    _ => Err(format!("{word:?} is not a line")),
                }
            };
            let ((first, of_first), (last, of_last)) = (line()?, line()?);
            at_end(&mut words)?;
            if first == last || of_first != of_last {
                return Err("a trip goes between two lines that count the same".to_owned());
            }
            Look::Trip(first, last)
        }
    };
    Ok(Gauge { name, look })
}

/// A line of the text that is there once and has one number on it.
#[derive(Default)]
struct Times {
    settles_s: Option<f64>,
    lasts_s: Option<f64>,
    every_s: Option<f64>,
}

impl Experiment {
    /// Reads an experiment from text, as [`crate::experiment`] says it is written.
    pub fn parse(text: &str) -> Result<Self, ExperimentError> {
        let whole_text = |reason: &str| ExperimentError {
            line: 0,
            reason: reason.to_owned(),
        };
        let mut id = None;
        let mut title = None;
        let mut begins = None;
        let mut times = Times::default();
        let mut read = Self {
            id: String::new(),
            title: String::new(),
            about: Vec::new(),
            start: crate::Start {
                latitude_deg: 0.0,
                longitude_deg: 0.0,
                heading_deg: 0.0,
                aloft_m: None,
                deck_m: None,
            },
            watched: Vec::new(),
            date: None,
            hour: None,
            rules: RuleSet::new(),
            settles_s: SETTLES_S,
            lasts_s: 0.0,
            every_s: 0.0,
            runs: RUNS,
            seed: 1,
            doings: Vec::new(),
            varied: Vec::new(),
            gauges: Vec::new(),
        };
        for (index, raw) in text.lines().enumerate() {
            let line = raw.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let (word, rest) = line.split_once(char::is_whitespace).unwrap_or((line, ""));
            let rest = rest.trim();
            let done = match word {
                "experiment" if rest.is_empty() || rest.contains(char::is_whitespace) => {
                    Err("the id must be one word".to_owned())
                }
                "experiment" => {
                    id = Some(rest.to_owned());
                    Ok(())
                }
                "title" => {
                    title = Some(rest.to_owned());
                    Ok(())
                }
                "start" => start(rest).map(|at| begins = Some(at)),
                _ => read.line(word, rest, &mut times),
            };
            done.map_err(|reason| ExperimentError {
                line: index + 1,
                reason,
            })?;
        }
        read.id = id.ok_or_else(|| whole_text("there is no `experiment ID` line"))?;
        read.title = title.unwrap_or_else(|| read.id.clone());
        read.start = begins.ok_or_else(|| whole_text("there is no `start` line"))?;
        read.lasts_s = (times.lasts_s).ok_or_else(|| whole_text("there is no `lasts` line"))?;
        read.every_s = times.every_s.unwrap_or(read.lasts_s);
        read.settles_s = times.settles_s.unwrap_or(SETTLES_S);
        match read.problem() {
            Some(reason) => Err(whole_text(&reason)),
            None => Ok(read),
        }
    }

    /// Reads one line but for those that there has to be one of.
    fn line(&mut self, word: &str, rest: &str, times: &mut Times) -> Result<(), String> {
        let mut words = rest.split_whitespace();
        match word {
            "about" => self.about.push(rest.to_owned()),
            "watch" => {
                let at = place(&mut words)?;
                at_end(&mut words)?;
                if self.watched.len() == MAX_WATCHED {
                    return Err(format!("no more than {MAX_WATCHED} places are watched"));
                }
                self.watched.push(at);
            }
            "date" => {
                let year = whole(words.next(), "the year", 9_999)?;
                let month = whole(words.next(), "the month", 12)?;
                let day = whole(words.next(), "the day", 31)?;
                at_end(&mut words)?;
                self.date = Some((i32::try_from(year).unwrap_or(0), month, day));
            }
            "hour" => {
                self.hour = Some(hour(number(words.next(), "the hour")?)?);
                at_end(&mut words)?;
            }
            "rule" => {
                let name = words.next().ok_or("the rule has no name")?;
                let value = number(words.next(), "the rule's value")?;
                at_end(&mut words)?;
                let set = self.rules.set(name, value);
                set.map_err(|error| error.to_string())?;
            }
            "settles" | "lasts" | "every" => {
                let seconds = number(words.next(), "the time in seconds")?;
                at_end(&mut words)?;
                if seconds < 0.0 || (seconds == 0.0 && word != "settles") {
                    return Err("the time must be above zero".to_owned());
                }
                match word {
                    "settles" => times.settles_s = Some(seconds),
                    "lasts" => times.lasts_s = Some(seconds),
                    _ => times.every_s = Some(seconds),
                }
            }
            "runs" => {
                self.runs = whole(words.next(), "how many runs", 10_000)?;
                at_end(&mut words)?;
            }
            "seed" => {
                self.seed = whole(words.next(), "the seed", u32::MAX / 2)?;
                at_end(&mut words)?;
            }
            "do" => {
                let read = doing(rest)?;
                if self.doings.iter().any(|known| known.name == read.name) {
                    return Err(format!("{} is there twice", read.name));
                }
                self.doings.push(read);
            }
            "vary" => {
                let read = varied(rest, &self.doings)?;
                if self.varied.iter().any(|known| known.name == read.name) {
                    return Err(format!("{} is varied twice", read.name));
                }
                self.varied.push(read);
            }
            "line" | "area" | "trip" | "tally" => {
                let read = gauge(word, rest, &self.gauges)?;
                self.gauges.push(read);
            }
            other => return Err(format!("unknown line kind {other:?}")),
        }
        Ok(())
    }

    /// What is wrong with it as a whole, if anything.
    pub fn problem(&self) -> Option<String> {
        let rows = self.lasts_s / self.every_s;
        if (rows - rows.round()).abs() > 1e-9 || !(1.0..=MAX_ROWS).contains(&rows.round()) {
            return Some(format!(
                "{} s cannot be told in rows of {} s",
                self.lasts_s, self.every_s
            ));
        }
        if self.gauges.is_empty() {
            return Some("nothing is measured: give a line, an area or a tally".to_owned());
        }
        let trials = self.settings().saturating_mul(self.runs as usize);
        if trials > MAX_TRIALS {
            return Some(format!("{trials} runs in all are more than {MAX_TRIALS}"));
        }
        let early = self.doings.iter().find(|it| it.from_s < -self.settles_s);
        if let Some(doing) = early {
            return Some(format!("{} begins before the run does", doing.name));
        }
        let late = self.doings.iter().find(|it| it.from_s >= self.lasts_s);
        if let Some(doing) = late {
            return Some(format!("{} begins after the run has ended", doing.name));
        }
        let mut names: Vec<String> = TAKEN.map(str::to_owned).to_vec();
        names.extend(self.varied.iter().map(|varied| varied.name.clone()));
        names.extend(self.columns().into_iter().map(|column| column.name));
        names.sort_unstable();
        let twice = names.windows(2).find(|pair| pair[0] == pair[1])?;
        Some(format!("two columns would be called {}", twice[0]))
    }
}
