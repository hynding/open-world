//! Road works: which roads have a lane closed this week, and when the crew is
//! at work.

use ow_math::SeededRng;
use ow_rules::rule_struct;

rule_struct! {
    /// Works in the road that close a lane.
    pub struct WorksRules under "works" {
        /// 1 has works in the roads; 0 has none.
        enabled: 1.0,
        /// The share of the main roads with a lane to spare that have works in
        /// a week, 0 to 1.
        share: 0.06,
        /// How long the closed stretch is behind its first cones, in metres.
        long_m: 24.0,
        /// How many are in a crew.
        crew: 3.0,
        /// The hour of the day the crew comes.
        from_hour: 7.0,
        /// The hour of the day it goes home.
        until_hour: 16.0,
        /// How many days a week it works, from Monday.
        days_a_week: 5.0,
        /// How fast drivers go beside works, in metres per second.
        past_m_s: 9.0,
        /// For how many weeks the asphalt that works have laid is seen to be newer than the
        /// rest of the road; 0 leaves no trace of them.
        new_weeks: 10.0,
    }
}

/// How many hours a week has.
const WEEK_HOURS: f64 = 168.0;
/// How many hours after midnight of 1 January 1970, a Thursday, the first
/// Monday began.
const MONDAY_HOURS: f64 = 96.0;

impl WorksRules {
    /// Which week it is, counted from long ago. Works stay for one.
    /// `local_hours` counts the hours of local time from 1 January 1970.
    pub fn week(&self, local_hours: f64) -> i64 {
        ((local_hours - MONDAY_HOURS) / WEEK_HOURS).floor() as i64
    }

    /// Whether the crew is at work at a moment of local time, given as in
    /// [`Self::week`].
    pub fn at_work(&self, local_hours: f64) -> bool {
        let day = ((local_hours - MONDAY_HOURS) / 24.0)
            .floor()
            .rem_euclid(7.0);
        day < self.days_a_week
            && (self.from_hour..self.until_hour).contains(&local_hours.rem_euclid(24.0))
    }

    /// Whether the road of a number has works in a week, and if so where along
    /// what there is room for, 0 to 1.
    pub fn has_works(&self, road: u64, week: i64) -> Option<f64> {
        let mut rng = SeededRng::new(road).fork(week as u64);
        let has = rng.next_f64() < self.share && self.enabled >= 0.5;
        has.then(|| rng.next_f64())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn works_move_every_week_and_the_crew_rests_at_weekends() {
        let rules = WorksRules::default();
        // Monday 5 January 1970, ten in the morning, and the Saturday after.
        let monday = 4.0 * 24.0 + 10.0;
        assert!(rules.at_work(monday));
        assert!(!rules.at_work(monday + 10.0));
        assert!(!rules.at_work(monday + 5.0 * 24.0));
        assert_eq!(rules.week(monday), 0);
        assert_eq!(rules.week(monday + 6.5 * 24.0), 0);
        assert_eq!(rules.week(monday + 7.0 * 24.0), 1);
        let of = |week: i64| (0..10_000).filter(move |road| rules.has_works(*road, week).is_some());
        let (now, next): (Vec<u64>, Vec<u64>) = (of(3).collect(), of(4).collect());
        assert!((450..750).contains(&now.len()), "{}", now.len());
        assert_ne!(now, next);
        let off = WorksRules {
            enabled: 0.0,
            share: 1.0,
            ..rules
        };
        assert_eq!(off.has_works(1, 1), None);
    }
}
