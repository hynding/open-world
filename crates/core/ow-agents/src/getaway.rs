//! Drivers who run from the police through the streets, and what the police do about it.

use ow_rules::rule_struct;

rule_struct! {
    /// Drivers who run from the police.
    pub struct GetawayRules under "getaway" {
        /// 1 has drivers run from the police; 0 has none.
        enabled: 1.0,
        /// About how many seconds pass between two while somebody is near a road; 0 for never.
        every_s: 1_100.0,
        /// How many seconds of play go by before the first.
        not_before_s: 300.0,
        /// How many police cars go after one.
        cars: 2.0,
        /// How long one runs before they give up once the police are close, in seconds.
        runs_s: 75.0,
        /// How close that is, in metres.
        close_m: 40.0,
        /// How long one who has stood still with the police close has before they are held, in
        /// seconds.
        boxed_in_s: 5.0,
        /// After how long the police let one go whom they have not stopped, in seconds.
        gets_away_s: 240.0,
        /// What a player gets who stopped one, in dollars.
        reward_dollars: 250.0,
    }
}

/// How it stands between somebody who runs and the police.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Run {
    /// How long they have run, in seconds.
    pub run_s: f64,
    /// How long they have stood still, in seconds.
    pub stood_s: f64,
    /// How far the nearest police car is, in metres, if there is one.
    pub police_m: Option<f64>,
    /// Whether their car drives no more.
    pub is_wrecked: bool,
}

/// What comes of it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    /// They drive on.
    Runs,
    /// They have had enough and pull over.
    GivesUp,
    /// Their car stands and cannot get away.
    Stopped,
    /// They are gone.
    GetsAway,
}

impl GetawayRules {
    /// What comes of a run as it stands.
    pub fn outcome(&self, run: Run) -> Outcome {
        let is_close = run.police_m.is_some_and(|away_m| away_m <= self.close_m);
        if run.is_wrecked || is_close && run.stood_s >= self.boxed_in_s {
            Outcome::Stopped
        } else if run.run_s >= self.gets_away_s {
            Outcome::GetsAway
        } else if is_close && run.run_s >= self.runs_s {
            Outcome::GivesUp
        } else {
            Outcome::Runs
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const RUN: Run = Run {
        run_s: 20.0,
        stood_s: 0.0,
        police_m: Some(20.0),
        is_wrecked: false,
    };

    #[test]
    fn one_runs_until_it_is_no_use() {
        let rules = GetawayRules::default();
        assert_eq!(rules.outcome(RUN), Outcome::Runs);
        let long = Run { run_s: 90.0, ..RUN };
        assert_eq!(rules.outcome(long), Outcome::GivesUp);
        let far = Run {
            police_m: Some(200.0),
            ..long
        };
        assert_eq!(rules.outcome(far), Outcome::Runs);
        let gone = Run {
            run_s: 300.0,
            ..far
        };
        assert_eq!(rules.outcome(gone), Outcome::GetsAway);
    }

    #[test]
    fn one_who_is_boxed_in_or_wrecked_is_stopped() {
        let rules = GetawayRules::default();
        let stands = Run {
            stood_s: 6.0,
            ..RUN
        };
        assert_eq!(rules.outcome(stands), Outcome::Stopped);
        let alone = Run {
            police_m: None,
            ..stands
        };
        assert_eq!(rules.outcome(alone), Outcome::Runs);
        let wrecked = Run {
            is_wrecked: true,
            ..alone
        };
        assert_eq!(rules.outcome(wrecked), Outcome::Stopped);
    }
}
