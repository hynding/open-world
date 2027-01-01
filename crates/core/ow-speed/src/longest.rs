//! The longest frames of a run, and what took them.

use std::fmt;

/// How many of them are kept.
const MOST_KEPT: usize = 12;
/// How many parts are told of each. The rest are small beside them.
const MOST_PARTS: usize = 6;

/// A frame that took long, and the parts that took most of it.
#[derive(Debug, Clone, PartialEq)]
pub struct LongFrame {
    /// When it ended, in seconds since measuring began.
    pub at_s: f64,
    /// How long all its spans took together, in milliseconds.
    pub milliseconds: f64,
    /// What each part took without what lies within it, the longest first.
    pub parts: Vec<(String, f64)>,
}

impl fmt::Display for LongFrame {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:.1} ms at {:.2} s:", self.milliseconds, self.at_s)?;
        for (name, milliseconds) in &self.parts {
            write!(f, " {name} {milliseconds:.1};")?;
        }
        Ok(())
    }
}

/// The longest frames of a run. A mean and its percentiles say how often a game stops for a
/// moment, and these say why.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct LongestFrames(Vec<LongFrame>);

impl LongestFrames {
    /// Whether a frame of so many milliseconds is among the longest so far.
    pub(crate) fn would_keep(&self, milliseconds: f64) -> bool {
        let shortest = self.0.last().map_or(0.0, |frame| frame.milliseconds);
        milliseconds > 0.0 && (self.0.len() < MOST_KEPT || milliseconds > shortest)
    }

    /// Takes in a frame.
    pub(crate) fn add(&mut self, mut frame: LongFrame) {
        frame.parts.sort_by(|a, b| b.1.total_cmp(&a.1));
        frame.parts.truncate(MOST_PARTS);
        let at = self
            .0
            .partition_point(|known| known.milliseconds >= frame.milliseconds);
        self.0.insert(at, frame);
        self.0.truncate(MOST_KEPT);
    }

    /// The frames, the longest first.
    pub fn iter(&self) -> impl Iterator<Item = &LongFrame> {
        self.0.iter()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_longest_are_kept_and_the_longest_comes_first() {
        let mut longest = LongestFrames::default();
        for milliseconds in (1..=100).map(|n| f64::from(n * 37 % 101)) {
            if longest.would_keep(milliseconds) {
                let part = |n: u8| (format!("part {n}"), f64::from(n));
                longest.add(LongFrame {
                    at_s: 1.0,
                    milliseconds,
                    parts: (0..9).map(part).collect(),
                });
            }
        }
        let kept: Vec<f64> = longest.iter().map(|frame| frame.milliseconds).collect();
        let wanted: Vec<f64> = (89..=100).rev().map(f64::from).collect();
        assert_eq!(kept, wanted);
        let first = longest.iter().next().unwrap();
        assert_eq!(first.parts.len(), MOST_PARTS);
        assert!(
            first
                .to_string()
                .starts_with("100.0 ms at 1.00 s: part 8 8.0;")
        );
        assert!(!longest.would_keep(89.0) && !LongestFrames::default().would_keep(0.0));
    }
}
