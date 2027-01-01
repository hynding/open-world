//! What players have told of other players, as a list that can be kept in a file.
//!
//! The text has one report to a line, its parts set apart by tabs: its number, `open` or
//! `settled`, when it was made, the device number and the name of whoever made it, the same of
//! whom it is about, latitude and longitude in degrees, the reason, and the last things they
//! said. Empty lines and lines beginning with `#` are left out.

use crate::lobby::{clean_chat, clean_name};
use std::fmt;

const HEADING: &str = "# Reports of players: number, open or settled, second since 1970, who \
                       told (device and name), of whom (device and name), latitude, longitude, \
                       reason, last words; set apart by tabs.\n";
const OPEN: &str = "open";
const SETTLED: &str = "settled";
/// How many parts a line has before the words that were said.
const PARTS: usize = 10;
/// The most reports kept. Of more, those settled the longest ago go first.
const KEPT_MOST: usize = 500;
/// How many of the last things somebody said go with a report of them.
pub const WORDS_KEPT: usize = 5;

/// A player as a report names them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Named {
    /// The private number of their device, or 0 when it is not known.
    pub token: u64,
    /// The name they went by.
    pub name: String,
}

/// What one player told of another.
#[derive(Debug, Clone, PartialEq)]
pub struct Report {
    /// Its number, by which it is settled.
    pub number: u64,
    /// Whether somebody has dealt with it.
    pub is_settled: bool,
    /// When it was made, in seconds since the start of 1970, or 0 when that is not known.
    pub at_unix_s: u64,
    /// Who told.
    pub by: Named,
    /// Of whom.
    pub of: Named,
    /// Where they were, as latitude and longitude in degrees; zeros when that is not known.
    pub at_deg: (f64, f64),
    /// What they are said to have done.
    pub reason: String,
    /// The last things they said that whoever told could hear, oldest first.
    pub words: Vec<String>,
}

/// Every report there is.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ReportList {
    reports: Vec<Report>,
}

/// A line of a list of reports that does not read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReportError {
    /// The line's number, from 1.
    pub line: usize,
}

impl fmt::Display for ReportError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "line {} is not a report of a player", self.line)
    }
}

impl std::error::Error for ReportError {}

fn read(line: &str) -> Option<Report> {
    let parts: Vec<&str> = line.split('\t').collect();
    let (head, words) = parts.split_at_checked(PARTS)?;
    let [
        number,
        state,
        at,
        by,
        by_name,
        of,
        of_name,
        north,
        east,
        reason,
    ] = head
    else {
        return None;
    };
    let named = |token: &str, name: &str| {
        Some(Named {
            token: u64::from_str_radix(token, 16).ok()?,
            name: clean_name(name)?,
        })
    };
    let degrees = |text: &str| text.parse::<f64>().ok().filter(|at| at.is_finite());
    Some(Report {
        number: number.parse().ok()?,
        is_settled: match *state {
            OPEN => false,
            SETTLED => true,
            _ => return None,
        },
        at_unix_s: at.parse().ok()?,
        by: named(by, by_name)?,
        of: named(of, of_name)?,
        at_deg: (degrees(north)?, degrees(east)?),
        reason: clean_chat(reason).unwrap_or_default(),
        words: words.iter().filter_map(|said| clean_chat(said)).collect(),
    })
}

impl Report {
    fn line(&self) -> String {
        let named = |who: &Named| format!("{:016x}\t{}", who.token, who.name);
        let mut line = format!(
            "{}\t{}\t{}\t{}\t{}\t{:.6}\t{:.6}\t{}",
            self.number,
            if self.is_settled { SETTLED } else { OPEN },
            self.at_unix_s,
            named(&self.by),
            named(&self.of),
            self.at_deg.0,
            self.at_deg.1,
            self.reason,
        );
        for said in &self.words {
            line.push('\t');
            line.push_str(said);
        }
        line
    }
}

/// In words, for whoever deals with it.
impl fmt::Display for Report {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{}: {} reports {}",
            self.number, self.by.name, self.of.name
        )?;
        if !self.reason.is_empty() {
            write!(f, " for {:?}", self.reason)?;
        }
        if self.at_deg != (0.0, 0.0) {
            write!(f, " at {:.5}, {:.5}", self.at_deg.0, self.at_deg.1)?;
        }
        if !self.words.is_empty() {
            write!(f, ". They last said: {}", self.words.join(" / "))?;
        }
        Ok(())
    }
}

impl ReportList {
    /// Reads a list written by [`ReportList::to_text`]. One line that does not read fails the
    /// whole list, so that no report is lost unnoticed.
    pub fn parse(text: &str) -> Result<Self, ReportError> {
        let mut list = Self::default();
        for (index, line) in text.lines().enumerate() {
            if line.trim().is_empty() || line.starts_with('#') {
                continue;
            }
            let report = read(line).ok_or(ReportError { line: index + 1 })?;
            list.reports.push(report);
        }
        Ok(list)
    }

    /// The list as text.
    pub fn to_text(&self) -> String {
        let mut text = HEADING.to_owned();
        for report in &self.reports {
            text.push_str(&report.line());
            text.push('\n');
        }
        text
    }

    /// Adds a report, which is given the next number, and returns that. When the list is full
    /// and all in it are open, the oldest of those goes.
    pub fn add(&mut self, report: Report) -> u64 {
        if self.reports.len() >= KEPT_MOST {
            let settled = self.reports.iter().position(|report| report.is_settled);
            self.reports.remove(settled.unwrap_or(0));
        }
        let last = self.reports.iter().map(|report| report.number).max();
        let number = last.unwrap_or(0) + 1;
        self.reports.push(Report { number, ..report });
        number
    }

    /// Marks one as dealt with. Returns whether there was such a one that was open.
    pub fn settle(&mut self, number: u64) -> bool {
        let found = self
            .reports
            .iter_mut()
            .find(|report| report.number == number && !report.is_settled);
        found.map(|report| report.is_settled = true).is_some()
    }

    /// Those nobody has dealt with, oldest first.
    pub fn open(&self) -> impl Iterator<Item = &Report> {
        self.reports.iter().filter(|report| !report.is_settled)
    }

    /// Every one, oldest first.
    pub fn iter(&self) -> impl Iterator<Item = &Report> {
        self.reports.iter()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn report(of: &str) -> Report {
        Report {
            number: 0,
            is_settled: false,
            at_unix_s: 1_800_000_000,
            by: Named {
                token: 0xADA,
                name: "Ada".to_owned(),
            },
            of: Named {
                token: 0,
                name: of.to_owned(),
            },
            at_deg: (34.01, -118.5),
            reason: "throws stones".to_owned(),
            words: vec!["Catch!".to_owned(), "and another".to_owned()],
        }
    }

    #[test]
    fn reports_are_numbered_settled_and_read_back() {
        let mut list = ReportList::default();
        assert_eq!(list.add(report("Bo the Loud")), 1);
        let silent = Report {
            words: Vec::new(),
            reason: String::new(),
            ..report("Cy")
        };
        assert_eq!(list.add(silent), 2);
        assert!(list.settle(1));
        assert!(!list.settle(1) && !list.settle(9));
        let open: Vec<&str> = list.open().map(|report| report.of.name.as_str()).collect();
        assert_eq!(open, ["Cy"]);
        assert_eq!(ReportList::parse(&list.to_text()), Ok(list));
    }

    #[test]
    fn a_full_list_lets_the_settled_go_first() {
        let mut list = ReportList::default();
        for _ in 0..KEPT_MOST {
            list.add(report("Bo"));
        }
        list.settle(7);
        assert_eq!(list.add(report("Bo")), KEPT_MOST as u64 + 1);
        assert_eq!(list.iter().count(), KEPT_MOST);
        assert!(list.iter().all(|report| report.number != 7));
    }

    #[test]
    fn a_line_that_does_not_read_fails_the_list_with_its_number() {
        let good = report("Bo").line();
        for bad in ["1\topen", &good.replace("open", "shut"), &good[..20]] {
            let text = format!("# note\n{good}\n{bad}\n");
            assert_eq!(ReportList::parse(&text), Err(ReportError { line: 3 }));
        }
    }

    #[test]
    fn a_report_tells_all_of_it_in_words() {
        let said = report("Bo").to_string();
        for part in ["Ada", "Bo", "throws stones", "34.01", "Catch!"] {
            assert!(said.contains(part), "{said}");
        }
    }
}
