//! The clock of a challenge: how long it may take and what a time is worth.

use std::fmt;

/// What a good time earns.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Medal {
    /// The best.
    Gold,
    /// The second best.
    Silver,
    /// The third best.
    Bronze,
}

impl Medal {
    /// Every medal, best first.
    pub const ALL: [Self; 3] = [Self::Gold, Self::Silver, Self::Bronze];

    /// The medal's name as a scenario file writes it.
    pub fn word(self) -> &'static str {
        match self {
            Self::Gold => "gold",
            Self::Silver => "silver",
            Self::Bronze => "bronze",
        }
    }

    /// The medal a scenario file's word names.
    pub fn from_word(word: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|medal| medal.word() == word)
    }
}

impl fmt::Display for Medal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.word())
    }
}

/// How a scenario is timed. The clock starts as the first step is done,
/// which is how a player comes to the start line, and stops with the last.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Timing {
    /// The longest an attempt may take, in seconds. An attempt that takes
    /// longer has failed and begins again at the first step.
    pub limit_s: Option<f64>,
    /// The longest time that earns each medal, in seconds, in the order
    /// of [`Medal::ALL`].
    pub medals_s: [Option<f64>; 3],
}

impl Timing {
    /// Whether the scenario is timed at all.
    pub fn is_timed(&self) -> bool {
        self.limit_s.is_some() || self.medals_s.iter().any(Option::is_some)
    }

    /// The longest time that earns a medal, in seconds, if it is offered.
    pub fn medal_s(&self, medal: Medal) -> Option<f64> {
        Medal::ALL
            .iter()
            .position(|held| *held == medal)
            .and_then(|index| self.medals_s[index])
    }

    /// The best medal a time in seconds earns.
    pub fn earned(&self, seconds: f64) -> Option<Medal> {
        Medal::ALL
            .into_iter()
            .find(|medal| self.medal_s(*medal).is_some_and(|most| seconds <= most))
    }

    /// What is wrong with the times, if anything: a better medal must ask
    /// for a shorter time, and every medal must fit within the limit.
    pub(crate) fn problem(&self) -> Option<String> {
        let mut least: Option<(&str, f64)> = None;
        let limit = self.limit_s.map(|limit| ("limit", limit));
        let medals = Medal::ALL
            .into_iter()
            .filter_map(|medal| Some((medal.word(), self.medal_s(medal)?)));
        for (name, seconds) in medals.chain(limit) {
            if let Some((better, shorter)) = least
                && seconds < shorter
            {
                return Some(format!(
                    "{name} at {seconds} s is shorter than {better} at {shorter} s"
                ));
            }
            least = Some((name, seconds));
        }
        None
    }
}

/// How an attempt at a timed scenario went.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Outcome {
    /// How long it took, in seconds.
    pub seconds: f64,
    /// The medal it earned.
    pub medal: Option<Medal>,
    /// The shortest any finished attempt has taken, in seconds, this one
    /// included.
    pub best_s: f64,
}

/// A time as minutes and seconds, such as `1:05`.
pub(crate) fn minutes(seconds: f64) -> String {
    let whole = seconds.max(0.0).floor() as u64;
    format!("{}:{:02}", whole / 60, whole % 60)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_time_earns_the_best_medal_it_is_short_enough_for() {
        let timing = Timing {
            limit_s: Some(90.0),
            medals_s: [Some(30.0), None, Some(60.0)],
        };
        assert!(timing.is_timed());
        assert_eq!(timing.earned(29.0), Some(Medal::Gold));
        assert_eq!(timing.earned(30.5), Some(Medal::Bronze));
        assert_eq!(timing.earned(61.0), None);
        assert_eq!(timing.problem(), None);
        assert!(!Timing::default().is_timed());
    }

    #[test]
    fn medals_out_of_order_are_a_problem() {
        let timing = Timing {
            limit_s: None,
            medals_s: [Some(30.0), Some(20.0), None],
        };
        assert!(timing.problem().is_some());
        let timing = Timing {
            limit_s: Some(50.0),
            medals_s: [None, None, Some(60.0)],
        };
        assert!(timing.problem().is_some());
    }

    #[test]
    fn times_read_as_minutes_and_seconds() {
        assert_eq!(minutes(65.9), "1:05");
        assert_eq!(minutes(-1.0), "0:00");
    }
}
