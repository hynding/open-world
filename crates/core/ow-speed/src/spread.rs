//! How values were spread over all the times they were seen.

use crate::LongestFrames;
use std::collections::BTreeMap;

/// Each bucket of a [`Spread`] begins this many times further out than the
/// one before, so a percentile read from it is right to within 2 %.
const BUCKET_RATIO: f64 = 1.02;
/// Everything up to this is counted in the first bucket.
const LEAST: f64 = 1e-4;
/// How many buckets there are: enough to reach past 1e9.
const BUCKETS: usize = 1_520;

/// How a value was spread over all the times it was seen, in little memory
/// however long the session.
#[derive(Debug, Clone, PartialEq)]
pub struct Spread {
    buckets: Vec<u32>,
    count: u64,
    sum: f64,
    most: f64,
    most_at_s: f64,
    last: f64,
}

impl Default for Spread {
    fn default() -> Self {
        Self::new()
    }
}

impl Spread {
    /// A spread of nothing yet.
    pub fn new() -> Self {
        Self {
            buckets: vec![0; BUCKETS],
            count: 0,
            sum: 0.0,
            most: 0.0,
            most_at_s: 0.0,
            last: 0.0,
        }
    }

    /// Takes in a value seen `at_s` seconds after measuring began. What is no number is
    /// left out.
    pub fn add(&mut self, value: f64, at_s: f64) {
        if !value.is_finite() {
            return;
        }
        let steps = (value.max(LEAST) / LEAST).ln() / BUCKET_RATIO.ln();
        let at = (steps as usize).min(BUCKETS - 1);
        if let Some(bucket) = self.buckets.get_mut(at) {
            *bucket = bucket.saturating_add(1);
        }
        self.count += 1;
        self.sum += value;
        self.last = value;
        if value > self.most {
            self.most = value;
            self.most_at_s = at_s;
        }
    }

    /// How many values were seen.
    pub fn count(&self) -> u64 {
        self.count
    }

    /// Their mean, or 0 where there were none.
    pub fn mean(&self) -> f64 {
        self.sum / (self.count.max(1) as f64)
    }

    /// The largest.
    pub fn most(&self) -> f64 {
        self.most
    }

    /// When the largest was seen, in seconds since measuring began.
    pub fn most_at_s(&self) -> f64 {
        self.most_at_s
    }

    /// The last that was seen.
    pub fn last(&self) -> f64 {
        self.last
    }

    /// The value that `share` of all those seen are no larger than, for a share from 0 to 1.
    pub fn at_share(&self, share: f64) -> f64 {
        let wanted = (self.count as f64 * share).ceil() as u64;
        let mut seen = 0;
        for (index, bucket) in self.buckets.iter().enumerate() {
            seen += u64::from(*bucket);
            if seen >= wanted {
                return (LEAST * BUCKET_RATIO.powf(index as f64 + 1.0)).min(self.most);
            }
        }
        self.most
    }
}

/// Everything that was measured of a run.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Measured {
    /// How long each span took, in milliseconds, by its name.
    pub spans: BTreeMap<String, Spread>,
    /// The values of each gauge, by its name.
    pub gauges: BTreeMap<String, Spread>,
    /// The running totals, by their names.
    pub totals: BTreeMap<String, u64>,
    /// The frames that took longest, and what took them.
    pub longest: LongestFrames,
}

fn add_to(spreads: &mut BTreeMap<String, Spread>, name: &str, value: f64, at_s: f64) {
    match spreads.get_mut(name) {
        Some(spread) => spread.add(value, at_s),
        None => {
            let mut spread = Spread::new();
            spread.add(value, at_s);
            spreads.insert(name.to_owned(), spread);
        }
    }
}

impl Measured {
    /// Takes in a span of `milliseconds` that began `at_s` seconds after measuring did.
    pub fn span(&mut self, name: &str, milliseconds: f64, at_s: f64) {
        add_to(&mut self.spans, name, milliseconds, at_s);
    }

    /// Takes in the value of a gauge, `at_s` seconds after measuring began.
    pub fn gauge(&mut self, name: &str, value: f64, at_s: f64) {
        add_to(&mut self.gauges, name, value, at_s);
    }

    /// Adds to a running total.
    pub fn count(&mut self, name: &str, amount: u64) {
        match self.totals.get_mut(name) {
            Some(total) => *total = total.saturating_add(amount),
            None => {
                self.totals.insert(name.to_owned(), amount);
            }
        }
    }

    /// What was measured as a table: for every span and gauge how many times it was seen,
    /// its mean, the values that half, 95 % and 99 % of the times were no larger than, the
    /// largest, and how many seconds after measuring began the largest was seen. Below it stand
    /// the longest frames and what took them.
    pub fn table(&self, title: &str) -> String {
        let mut text = format!(
            "{title:<34}{:>9}{:>10}{:>10}{:>10}{:>10}{:>10}{:>8}\n",
            "times", "mean", "half", "95%", "99%", "most", "at s"
        );
        let spans = self
            .spans
            .iter()
            .map(|(name, spread)| (name, " ms", spread));
        let gauges = self.gauges.iter().map(|(name, spread)| (name, "", spread));
        for (name, unit, spread) in spans.chain(gauges) {
            text.push_str(&format!(
                "{:<34}{:>9}{:>10.3}{:>10.3}{:>10.3}{:>10.3}{:>10.3}{:>8.1}\n",
                format!("  {name}{unit}"),
                spread.count,
                spread.mean(),
                spread.at_share(0.5),
                spread.at_share(0.95),
                spread.at_share(0.99),
                spread.most,
                spread.most_at_s
            ));
        }
        for (name, total) in &self.totals {
            text.push_str(&format!("{:<34}{total:>9}\n", format!("  {name}")));
        }
        for frame in self.longest.iter() {
            text.push_str(&format!("  longest {frame}\n"));
        }
        text
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_spread_gives_its_mean_its_shares_and_its_most() {
        let mut spread = Spread::new();
        for value in 1..=1_000 {
            spread.add(f64::from(value), f64::from(value) * 0.5);
        }
        spread.add(f64::NAN, 0.0);
        assert_eq!(spread.most_at_s(), 500.0);
        assert_eq!((spread.count(), spread.last()), (1_000, 1_000.0));
        assert!((spread.mean() - 500.5).abs() < 1e-9);
        for (share, value) in [(0.5, 500.0), (0.95, 950.0), (0.99, 990.0)] {
            let read = spread.at_share(share);
            assert!((read / value - 1.0).abs() < 0.021, "{share}: {read}");
        }
        assert_eq!(spread.at_share(1.0), 1_000.0);
        assert_eq!(Spread::new().at_share(0.5), 0.0);
    }

    #[test]
    fn spans_gauges_and_totals_end_up_in_the_table() {
        let mut measured = Measured::default();
        measured.span("outer", 2.0, 0.0);
        measured.span("inner", 1.0, 0.0);
        measured.gauge("held", 7.0, 0.1);
        measured.count("fetched", 2);
        measured.count("fetched", 3);
        let table = measured.table("one frame");
        for part in ["one frame", "outer ms", "inner ms", "held", "7.000", "5"] {
            assert!(table.contains(part), "{part} in {table}");
        }
        assert_eq!(table.lines().count(), 5);
    }
}
