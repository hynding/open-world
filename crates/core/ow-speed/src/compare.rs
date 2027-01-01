//! Holding the runs of one version against those of another.

use crate::{SpeedRecord, Summary};
use std::collections::BTreeMap;
use std::fmt::Write;

/// Reads one share of how a value was spread.
type Share = fn(&Summary) -> f64;

/// How much worse something may be before it is called so.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Margins {
    /// For times, as a share: 0.1 lets them be a tenth longer.
    pub time: f64,
    /// Times that differ by less than this are the same, in milliseconds.
    pub least_ms: f64,
    /// For what is counted, such as memory and tiles, as a share.
    pub held: f64,
}

impl Default for Margins {
    fn default() -> Self {
        Self {
            time: 0.10,
            least_ms: 0.15,
            held: 0.05,
        }
    }
}

/// What came of holding one value against another.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Verdict {
    /// No worse and no better than chance and the margin let it be.
    Same,
    /// Better by more than the margin, in every run.
    Better,
    /// Worse by more than the margin, in every run.
    Worse,
    /// The runs of one version differ among themselves by more than the margin and the two
    /// versions overlap: another try on a quiet machine is wanted.
    Unsure,
}

impl Verdict {
    fn words(self) -> &'static str {
        match self {
            Self::Same => "same",
            Self::Better => "better",
            Self::Worse => "WORSE",
            Self::Unsure => "unsure",
        }
    }
}

/// One value on one way, before and after.
#[derive(Debug, Clone, PartialEq)]
pub struct Comparison {
    /// The way that was gone.
    pub run: String,
    /// What was measured, and which share of it.
    pub what: String,
    /// The middle of the earlier version's runs.
    pub before: f64,
    /// The middle of the later version's runs.
    pub after: f64,
    /// What came of it.
    pub verdict: Verdict,
    /// Whether the version fails by it. The rest is there to say where a difference comes from.
    pub counts: bool,
}

impl Comparison {
    /// Whether the later version is not to go out like this.
    pub fn fails(&self) -> bool {
        self.counts && self.verdict == Verdict::Worse
    }

    /// The comparison as a line of a table.
    pub fn line(&self) -> String {
        let change = (self.after / self.before.max(1e-9) - 1.0) * 100.0;
        let mut line = String::new();
        let _ = write!(
            line,
            "{:<18}{:<34}{:>10.2}{:>10.2}{:>+8.1}%  {}{}",
            self.run,
            self.what,
            self.before,
            self.after,
            change,
            self.verdict.words(),
            if self.counts {
                ""
            } else {
                " (for information)"
            }
        );
        line
    }
}

/// The value in the middle, and the least and the most.
fn middle(values: &mut [f64]) -> Option<(f64, f64, f64)> {
    values.sort_by(f64::total_cmp);
    let (least, most) = (*values.first()?, *values.last()?);
    let half = values.len() / 2;
    let middle = if values.len().is_multiple_of(2) {
        (values.get(half - 1)? + values.get(half)?) / 2.0
    } else {
        *values.get(half)?
    };
    Some((least, middle, most))
}

fn judge(
    before: &mut [f64],
    after: &mut [f64],
    share: f64,
    least: f64,
) -> Option<(f64, f64, Verdict)> {
    let (before_least, before_half, before_most) = middle(before)?;
    let (after_least, after_half, after_most) = middle(after)?;
    let room = (before_half * share).max(least);
    let verdict = if after_half > before_half + room {
        // A machine that was busy for a while makes some runs slow, and hardly all of them.
        if after_least > before_most {
            Verdict::Worse
        } else {
            Verdict::Unsure
        }
    } else if after_half < before_half - room && after_most < before_least {
        Verdict::Better
    } else {
        Verdict::Same
    };
    Some((before_half, after_half, verdict))
}

/// The values of one kind in all the runs of one way.
fn values(runs: &[&SpeedRecord], read: impl Fn(&SpeedRecord) -> Option<f64>) -> Vec<f64> {
    runs.iter().filter_map(|run| read(run)).collect()
}

fn by_run(records: &[SpeedRecord]) -> BTreeMap<&str, Vec<&SpeedRecord>> {
    let mut runs: BTreeMap<&str, Vec<&SpeedRecord>> = BTreeMap::new();
    for record in records {
        runs.entry(&record.run).or_default().push(record);
    }
    runs
}

/// Holds the runs of a later version against those of an earlier one, way by way. The span
/// `whole` is the one the version passes or fails by, with the gauges in `held`; every other
/// span is there to say where a difference comes from, and only those that changed are given.
/// A way that only one of them went is left out.
pub fn compare(
    before: &[SpeedRecord],
    after: &[SpeedRecord],
    whole: &str,
    held: &[&str],
    margins: &Margins,
) -> Vec<Comparison> {
    let (before, after) = (by_run(before), by_run(after));
    let mut found = Vec::new();
    for (run, earlier) in &before {
        let Some(later) = after.get(run) else {
            continue;
        };
        let mut add = |what: String,
                       read: &dyn Fn(&SpeedRecord) -> Option<f64>,
                       counts,
                       limits: (f64, f64)| {
            let (mut old, mut new) = (values(earlier, read), values(later, read));
            let Some((before, after, verdict)) = judge(&mut old, &mut new, limits.0, limits.1)
            else {
                return;
            };
            if counts || matches!(verdict, Verdict::Better | Verdict::Worse) {
                found.push(Comparison {
                    run: (*run).to_owned(),
                    what,
                    before,
                    after,
                    verdict,
                    counts,
                });
            }
        };
        let times = (margins.time, margins.least_ms);
        let shares: [(&str, Share); 2] = [("half", |sum| sum.half), ("95%", |sum| sum.p95)];
        for (share, of) in shares {
            add(
                format!("{whole} ms, {share}"),
                &|record| record.spans.get(whole).map(of),
                true,
                times,
            );
        }
        for name in held {
            add(
                format!("{name}, most"),
                &|record| record.gauges.get(*name).map(|sum| sum.most),
                true,
                (margins.held, 0.5),
            );
        }
        let names = earlier.first().map(|record| record.spans.keys());
        for name in names.into_iter().flatten().filter(|name| *name != whole) {
            add(
                format!("{name} ms, mean"),
                &|record| record.spans.get(name).map(|sum| sum.mean),
                false,
                times,
            );
        }
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(run: &str, half: f64, memory: f64) -> SpeedRecord {
        let of = |value: f64| Summary {
            count: 600,
            mean: value,
            half: value,
            p95: value * 2.0,
            p99: value * 3.0,
            most: value * 4.0,
        };
        SpeedRecord {
            run: run.to_owned(),
            spans: [
                ("game.frame".to_owned(), of(half)),
                ("town".to_owned(), of(half / 2.0)),
            ]
            .into(),
            gauges: [("memory".to_owned(), of(memory))].into(),
            ..SpeedRecord::default()
        }
    }

    fn held_against(before: [f64; 3], after: [f64; 3], memory: (f64, f64)) -> Vec<Comparison> {
        let runs = |times: [f64; 3], memory| times.map(|time| run("flight", time, memory));
        compare(
            &runs(before, memory.0),
            &runs(after, memory.1),
            "game.frame",
            &["memory"],
            &Margins::default(),
        )
    }

    #[test]
    fn a_version_that_is_slower_in_every_run_fails() {
        let found = held_against([4.0, 4.1, 4.2], [5.0, 5.2, 5.1], (50.0, 50.0));
        let failed: Vec<&str> = found
            .iter()
            .filter(|one| one.fails())
            .map(|one| one.what.as_str())
            .collect();
        assert_eq!(failed, ["game.frame ms, half", "game.frame ms, 95%"]);
        // And it says where that comes from.
        let town = found
            .iter()
            .find(|one| one.what.starts_with("town"))
            .unwrap();
        assert!(!town.fails() && town.verdict == Verdict::Worse);
        assert!(town.line().contains("for information"));
    }

    #[test]
    fn a_busy_machine_is_no_reason_to_fail() {
        let found = held_against([4.0, 4.1, 5.5], [4.1, 5.2, 5.1], (50.0, 50.0));
        assert!(found.iter().all(|one| !one.fails()));
        assert_eq!(found[0].verdict, Verdict::Unsure);
        let found = held_against([4.0, 4.1, 4.2], [4.2, 4.3, 4.3], (50.0, 50.0));
        assert!(found.iter().all(|one| one.verdict == Verdict::Same));
    }

    #[test]
    fn memory_counts_and_a_faster_version_is_told() {
        let found = held_against([4.0, 4.1, 4.2], [3.0, 3.1, 3.2], (50.0, 54.0));
        assert_eq!(found[0].verdict, Verdict::Better);
        let failed: Vec<_> = found.iter().filter(|one| one.fails()).collect();
        assert_eq!(failed.len(), 1);
        assert_eq!(failed[0].what, "memory, most");
    }

    #[test]
    fn a_way_that_only_one_version_went_is_left_out() {
        let found = compare(
            &[run("old", 1.0, 1.0)],
            &[run("new", 9.0, 9.0)],
            "game.frame",
            &["memory"],
            &Margins::default(),
        );
        assert_eq!(found, []);
    }
}
