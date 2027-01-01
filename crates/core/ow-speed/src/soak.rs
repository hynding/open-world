//! What a run of hours was like, and whether anything in it grew that should not.

use crate::RecordError;
use std::collections::BTreeMap;
use std::fmt::Write;

/// The first word of a log, with the number of its format.
const HEAD: &str = "ow-soak 1";
/// The fewest minutes from which growth is read.
const FEWEST_MINUTES: usize = 8;
/// The share of the growth over half the run that has to fall into its last quarter for it to
/// be called growth. What is never let go puts half of it there; a world that changed once,
/// such as by the hour or by where somebody is, puts nothing there.
const STILL_GROWING: f64 = 0.25;

/// What one minute of the world was like.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct SoakMinute {
    /// How many minutes of the world had passed at its end.
    pub minute: u32,
    /// Everything that was seen of it, by name: memory, the time of a frame, how much there was
    /// of what.
    pub values: BTreeMap<String, f64>,
}

/// A run of hours, minute by minute.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct SoakLog {
    /// The minutes, in order.
    pub minutes: Vec<SoakMinute>,
}

/// How far a value may grow over a run.
#[derive(Debug, Clone, PartialEq)]
pub struct SoakLimits {
    /// The share by which its lowest values may grow from the second quarter of the run to
    /// the last.
    pub share: f64,
    /// For each value that is watched, how much growth is none, in its own unit.
    pub watched: Vec<(String, f64)>,
}

/// A value that grew.
#[derive(Debug, Clone, PartialEq)]
pub struct Growth {
    /// What it was.
    pub name: String,
    /// The lowest it was in the second quarter.
    pub from: f64,
    /// The lowest it was in the last quarter.
    pub to: f64,
    /// Whether that is more than it may.
    pub is_too_much: bool,
}

impl SoakMinute {
    /// The minute as a line of text.
    pub fn line(&self) -> String {
        let mut line = self.minute.to_string();
        for (name, value) in &self.values {
            let name: String = name.split_whitespace().collect::<Vec<_>>().join("_");
            let _ = write!(line, " {name}={value:.3}");
        }
        line.push('\n');
        line
    }
}

impl SoakLog {
    /// What a log begins with.
    pub const HEAD_LINE: &'static str = "ow-soak 1\n";

    /// Reads a log. The last line is left out if the run was cut short in the middle of it.
    pub fn read(text: &str) -> Result<Self, RecordError> {
        let wrong = |line: usize, what: &str| RecordError {
            line,
            what: what.to_owned(),
        };
        let mut lines = text.split_inclusive('\n').enumerate();
        if lines.next().map(|(_, line)| line.trim_end()) != Some(HEAD) {
            return Err(wrong(1, "a log begins with \"ow-soak 1\""));
        }
        let mut minutes = Vec::new();
        for (at, line) in lines {
            if !line.ends_with('\n') {
                break;
            }
            let mut parts = line.split_whitespace();
            let minute = parts.next().and_then(|word| word.parse().ok());
            let minute = minute.ok_or_else(|| wrong(at + 1, "a line begins with its minute"))?;
            let values = parts.map(|part| {
                let (name, value) = part.split_once('=')?;
                Some((name.to_owned(), value.parse().ok()?))
            });
            let values = values.collect::<Option<_>>();
            let values = values.ok_or_else(|| wrong(at + 1, "name=number is wanted"))?;
            minutes.push(SoakMinute { minute, values });
        }
        Ok(Self { minutes })
    }

    /// The lowest a value was in a quarter of the run, from 0 to 3.
    fn low(&self, name: &str, quarter: usize) -> Option<f64> {
        let count = self.minutes.len();
        let part = self
            .minutes
            .get(count * quarter / 4..count * (quarter + 1) / 4)?;
        let values = part.iter().filter_map(|minute| minute.values.get(name));
        values.copied().min_by(f64::total_cmp)
    }

    /// How each watched value grew. What is low is compared, as what is held rises and falls
    /// with where somebody is, and only what is never let go raises the lows. The first
    /// quarter is left out, in which everything fills, and what rose once and then stayed does
    /// not count. A value that is no number is too much.
    /// `None` for a run that is too short to say.
    pub fn growth(&self, limits: &SoakLimits) -> Option<Vec<Growth>> {
        if self.minutes.len() < FEWEST_MINUTES {
            return None;
        }
        let grown = limits.watched.iter().filter_map(|(name, room)| {
            let (from, to) = (self.low(name, 1)?, self.low(name, 3)?);
            let between = self.low(name, 2)?;
            let most = from + (from.abs() * limits.share).max(*room);
            Some(Growth {
                name: name.clone(),
                from,
                to,
                is_too_much: !to.is_finite()
                    || (to > most && to - between >= (to - from) * STILL_GROWING),
            })
        });
        Some(grown.collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A run of so many minutes, with memory that swings with the place and leaks so much a minute.
    fn run(minutes: u32, leak: f64) -> SoakLog {
        SoakLog {
            minutes: (1..=minutes)
                .map(|minute| {
                    let fills = (f64::from(minute) * 40.0).min(300.0);
                    let swings = f64::from(minute % 7) * 20.0;
                    SoakMinute {
                        minute,
                        values: [
                            (
                                "memory_mb".to_owned(),
                                500.0 + fills + swings + leak * f64::from(minute),
                            ),
                            ("frame_ms".to_owned(), 4.0 + swings / 100.0),
                        ]
                        .into(),
                    }
                })
                .collect(),
        }
    }

    fn limits() -> SoakLimits {
        SoakLimits {
            share: 0.05,
            watched: vec![("memory_mb".to_owned(), 10.0), ("frame_ms".to_owned(), 0.3)],
        }
    }

    #[test]
    fn a_leak_is_seen_through_what_comes_and_goes() {
        let growth = run(240, 0.0).growth(&limits()).unwrap();
        assert!(growth.iter().all(|one| !one.is_too_much), "{growth:?}");
        let growth = run(240, 1.0).growth(&limits()).unwrap();
        assert!(
            growth[0].is_too_much && !growth[1].is_too_much,
            "{growth:?}"
        );
        assert_eq!(run(5, 1.0).growth(&limits()), None);
    }

    #[test]
    fn what_rose_once_and_stayed_is_no_growth() {
        let mut log = run(240, 0.0);
        for minute in log.minutes.iter_mut().skip(110) {
            for value in minute.values.values_mut() {
                *value *= 1.5;
            }
        }
        let growth = log.growth(&limits()).unwrap();
        assert!(growth[0].to > growth[0].from * 1.4);
        assert!(growth.iter().all(|one| !one.is_too_much), "{growth:?}");
    }

    #[test]
    fn a_log_comes_back_from_its_text_even_when_it_was_cut_short() {
        let log = run(12, 0.5);
        let mut text = SoakLog::HEAD_LINE.to_owned();
        for minute in &log.minutes {
            text.push_str(&minute.line());
        }
        assert_eq!(SoakLog::read(&text), Ok(log.clone()));
        let cut = SoakLog::read(&format!("{text}13 memory_mb=9")).unwrap();
        assert_eq!(cut, log);
        assert_eq!(SoakLog::read("no").unwrap_err().line, 1);
        assert_eq!(SoakLog::read("ow-soak 1\n1 a\n").unwrap_err().line, 2);
    }
}
