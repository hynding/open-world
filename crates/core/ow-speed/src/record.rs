//! What one run was like, as text that is kept and read again.

use crate::{Measured, Spread};
use std::collections::BTreeMap;
use std::fmt::{self, Write};

/// The first word of a record, with the number of its format.
const HEAD: &str = "ow-speed 1";
/// The most runs that are read from one text.
const MOST_RUNS: usize = 1_000;

/// A spread in the few numbers that are kept of it.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Summary {
    /// How many times it was seen.
    pub count: u64,
    /// The mean.
    pub mean: f64,
    /// What half of the times were no larger than.
    pub half: f64,
    /// What 95 of a hundred times were no larger than.
    pub p95: f64,
    /// What 99 of a hundred times were no larger than.
    pub p99: f64,
    /// The largest.
    pub most: f64,
}

impl From<&Spread> for Summary {
    fn from(spread: &Spread) -> Self {
        Self {
            count: spread.count(),
            mean: spread.mean(),
            half: spread.at_share(0.5),
            p95: spread.at_share(0.95),
            p99: spread.at_share(0.99),
            most: spread.most(),
        }
    }
}

/// What one run was like.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct SpeedRecord {
    /// Which version of the program it was.
    pub version: String,
    /// What it ran on and how, in words. Times of two machines say nothing of two versions.
    pub machine: String,
    /// The name of the fixed way that was gone.
    pub run: String,
    /// How long each span took, in milliseconds.
    pub spans: BTreeMap<String, Summary>,
    /// The values of each gauge.
    pub gauges: BTreeMap<String, Summary>,
    /// The longest frames and what took them, in words. They are written for whoever looks into
    /// them, and are not read again.
    pub longest: Vec<String>,
}

/// Why a text is not read as records.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecordError {
    /// The line it is about, from 1.
    pub line: usize,
    /// What is wrong with it.
    pub what: String,
}

impl fmt::Display for RecordError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "line {}: {}", self.line, self.what)
    }
}

impl std::error::Error for RecordError {}

/// A text with no line breaks, as it is written after a word.
fn one_line(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

impl SpeedRecord {
    /// A record of what was measured.
    pub fn new(version: &str, machine: &str, run: &str, measured: &[&Measured]) -> Self {
        let spans = measured.iter().flat_map(|half| &half.spans);
        let gauges = measured.iter().flat_map(|half| &half.gauges);
        let sum = |(name, spread): (&String, &Spread)| (one_line(name), Summary::from(spread));
        Self {
            version: one_line(version),
            machine: one_line(machine),
            run: one_line(run),
            spans: spans.map(sum).collect(),
            gauges: gauges.map(sum).collect(),
            longest: measured
                .iter()
                .flat_map(|half| half.longest.iter().map(ToString::to_string))
                .collect(),
        }
    }

    /// The record as text. Several can follow each other in one file.
    pub fn to_text(&self) -> String {
        let mut text = format!(
            "{HEAD}\nversion {}\nmachine {}\nrun {}\n",
            self.version, self.machine, self.run
        );
        for (kind, values) in [("ms", &self.spans), ("gauge", &self.gauges)] {
            for (name, sum) in values {
                // Numbers first: a name may have spaces in it.
                let _ = writeln!(
                    text,
                    "{kind} {} {:.4} {:.4} {:.4} {:.4} {:.4} {name}",
                    sum.count, sum.mean, sum.half, sum.p95, sum.p99, sum.most
                );
            }
        }
        text.push_str("end\n");
        for frame in &self.longest {
            let _ = writeln!(text, "# longest {frame}");
        }
        text
    }
}

fn summary(text: &str) -> Option<(String, Summary)> {
    let mut parts = text.splitn(7, ' ');
    let count = parts.next()?.parse().ok()?;
    let mut number = || {
        let value: f64 = parts.next()?.parse().ok()?;
        value.is_finite().then_some(value)
    };
    let [mean, half, p95, p99, most] = [number()?, number()?, number()?, number()?, number()?];
    let name = parts.next().filter(|name| !name.is_empty())?;
    Some((
        name.to_owned(),
        Summary {
            count,
            mean,
            half,
            p95,
            p99,
            most,
        },
    ))
}

/// Reads every record in a text. Lines that begin with `#` between them are passed over.
pub fn read_records(text: &str) -> Result<Vec<SpeedRecord>, RecordError> {
    let mut records = Vec::new();
    let mut open: Option<SpeedRecord> = None;
    for (at, line) in text.lines().enumerate() {
        let wrong = |what: &str| RecordError {
            line: at + 1,
            what: what.to_owned(),
        };
        let line = line.trim_end();
        let Some(record) = &mut open else {
            match line {
                _ if line.is_empty() || line.starts_with('#') => continue,
                HEAD if records.len() < MOST_RUNS => open = Some(SpeedRecord::default()),
                HEAD => return Err(wrong("there are too many runs")),
                _ => return Err(wrong("a record begins with \"ow-speed 1\"")),
            }
            continue;
        };
        let (word, rest) = line.split_once(' ').unwrap_or((line, ""));
        let read = || summary(rest).ok_or_else(|| wrong("six numbers and a name are wanted"));
        match word {
            "version" => rest.clone_into(&mut record.version),
            "machine" => rest.clone_into(&mut record.machine),
            "run" => rest.clone_into(&mut record.run),
            "ms" => record.spans.extend([read()?]),
            "gauge" => record.gauges.extend([read()?]),
            "end" => records.extend(open.take()),
            _ => return Err(wrong("this word means nothing")),
        }
    }
    match open {
        Some(_) => Err(RecordError {
            line: text.lines().count(),
            what: "the last record has no end".to_owned(),
        }),
        None => Ok(records),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn records_come_back_from_their_text() {
        let mut measured = Measured::default();
        for value in 1..=100 {
            measured.span("game.frame", f64::from(value) * 0.25, 0.0);
            measured.gauge("gutters run", f64::from(value), 0.0);
        }
        let record = SpeedRecord::new("abc\n123", "4 threads", "pier to hills", &[&measured]);
        assert_eq!(record.version, "abc 123");
        let text = record.to_text().repeat(2);
        let read = read_records(&text).unwrap();
        assert_eq!(read.len(), 2);
        assert_eq!(read[0].to_text(), record.to_text());
        assert_eq!(read[1].spans["game.frame"].count, 100);
        assert_eq!(read[1].gauges["gutters run"].most, 100.0);
    }

    #[test]
    fn what_is_no_record_is_refused_with_its_line() {
        for (text, line) in [
            ("hello", 1),
            ("ow-speed 1\nms 1 2 3\nend", 2),
            ("ow-speed 1\nms 1 2 3 4 5 NaN a\nend", 2),
            ("ow-speed 1\nwhat", 2),
            ("ow-speed 1\nrun a", 2),
        ] {
            assert_eq!(read_records(text).unwrap_err().line, line, "{text}");
        }
        assert_eq!(read_records("\n# words\n"), Ok(Vec::new()));
    }
}
