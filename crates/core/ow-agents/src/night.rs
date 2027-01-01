//! Nights out: how many people stand before the bars, and how many walk about near them.

use ow_math::SeededRng;
use ow_rules::rule_struct;

rule_struct! {
    /// How busy the streets by the bars are at night.
    pub struct NightRules under "night" {
        /// 1 has people out at the bars in the evening; 0 has nobody.
        bars: 1.0,
        /// The hour of the day from which they come.
        from_hour: 19.0,
        /// The hour at which the last go home, counted on past 24.
        until_hour: 26.0,
        /// They are out while at least this share of those who would be are not kept in by the
        /// weather, from 0 to 1.
        weather: 0.4,
        /// How many stand before a bar at most when it is busiest.
        crowd_most: 8.0,
        /// How busy an evening before a working day is, as a share of a Friday or a Saturday.
        weekday_share: 0.45,
        /// How far from a bar the streets are busier for it, in metres.
        near_within_m: 120.0,
        /// The share of those who would be out at the busiest hour of a day who are out there.
        out_share: 0.5,
        /// The share of those who walk by who stop with those before the bar, from 0 to 1.
        joins_share: 0.25,
        /// The shortest that someone stands there, in seconds.
        stays_least_s: 90.0,
        /// The longest that someone stands there, in seconds.
        stays_most_s: 600.0,
        /// The share of bars with a floor to dance on, from 0 to 1.
        dance_share: 0.6,
        /// How many dance there at most.
        dancers_most: 4.0,
    }
}

/// The hour at which one night's going out ends and the next one's begins.
const NIGHT_ENDS_H: f64 = 12.0;
/// For how many hours the streets fill and empty again.
const FILLS_H: f64 = 2.0;
const EMPTIES_H: f64 = 1.0;
/// Mixed into the numbers of bars for who comes, and for whether people dance in them.
const CROWD_SALT: u64 = 0x6e69_6768;
const DANCE_SALT: u64 = 0x6461_6e63;

impl NightRules {
    /// Which night it is, counted from long ago. `local_hours` counts the hours of local time
    /// from 1 January 1970. What is after midnight still belongs to the evening before.
    pub fn night(&self, local_hours: f64) -> u64 {
        ((local_hours - NIGHT_ENDS_H) / 24.0).floor().max(0.0) as u64
    }

    /// How busy the bars are, from 0 for not at all to 1 for late on a Friday or a Saturday.
    /// `outdoor_share` is how many the weather lets out, 0 to 1.
    pub fn busy(&self, local_hours: f64, outdoor_share: f64) -> f64 {
        if self.bars < 0.5 || outdoor_share < self.weather {
            return 0.0;
        }
        let night = self.night(local_hours);
        let hour = local_hours - night as f64 * 24.0;
        if !(self.from_hour..self.until_hour).contains(&hour) {
            return 0.0;
        }
        let fills = ((hour - self.from_hour) / FILLS_H).clamp(0.25, 1.0);
        let empties = ((self.until_hour - hour) / EMPTIES_H).clamp(0.25, 1.0);
        // The days are counted from a Thursday.
        let is_weekend = matches!(night % 7, 1 | 2);
        let day = if is_weekend {
            1.0
        } else {
            self.weekday_share.clamp(0.0, 1.0)
        };
        fills.min(empties) * day
    }

    /// How many have come to the bar of a number on a night when it is as busy as this.
    pub fn crowd(&self, bar: u64, night: u64, busy: f64) -> usize {
        let mut rng = SeededRng::new(bar ^ CROWD_SALT).fork(night);
        let most = self.crowd_most.max(0.0) * busy.clamp(0.0, 1.0);
        (most * rng.range(0.6, 1.1)).round() as usize
    }

    /// Whether somebody of a number who walks by the bar of another stops with those before it,
    /// and if so for how long, in seconds.
    pub fn joins(&self, who: u64, bar: u64) -> Option<f64> {
        let mut rng = SeededRng::new(who).fork(bar);
        (rng.next_f64() < self.joins_share).then(|| self.stays(&mut rng))
    }

    /// For how long somebody stands before a bar, in seconds.
    pub fn stays(&self, rng: &mut SeededRng) -> f64 {
        let least_s = self.stays_least_s.max(0.0);
        rng.range(least_s, self.stays_most_s.max(least_s + 1.0))
    }

    /// How many dance in the bar of a number while it is as busy as this.
    pub fn dancers(&self, bar: u64, busy: f64) -> usize {
        let mut rng = SeededRng::new(bar ^ DANCE_SALT);
        if busy <= 0.0 || rng.next_f64() >= self.dance_share {
            return 0;
        }
        let most = self.dancers_most.max(0.0) as usize;
        most.min(2 + rng.index(3))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Midnight of a Thursday, in hours since 1 January 1970.
    const THURSDAY_H: f64 = 24.0 * 7.0 * 2_500.0;

    #[test]
    fn friday_night_is_busiest_and_ends_after_midnight() {
        let rules = NightRules::default();
        let friday = THURSDAY_H + 24.0;
        assert_eq!(rules.busy(friday + 22.0, 1.0), 1.0);
        assert!(rules.busy(friday + 25.5, 1.0) > 0.3);
        assert_eq!(rules.night(friday + 22.0), rules.night(friday + 25.5));
        assert_eq!(rules.busy(friday + 26.5, 1.0), 0.0);
        assert_eq!(rules.busy(friday + 12.0, 1.0), 0.0);
        // Thursday's, and that of Sunday.
        assert!(rules.busy(THURSDAY_H + 22.0, 1.0) < 0.6);
        assert!(rules.busy(THURSDAY_H + 72.0 + 22.0, 1.0) < 0.6);
        // A storm keeps them in.
        assert_eq!(rules.busy(friday + 22.0, 0.2), 0.0);
        let none = NightRules { bars: 0.0, ..rules };
        assert_eq!(none.busy(friday + 22.0, 1.0), 0.0);
    }

    #[test]
    fn more_come_the_busier_it_is_and_some_bars_have_dancing() {
        let rules = NightRules::default();
        let come = |busy: f64| (0..200).map(|bar| rules.crowd(bar, 7, busy)).sum::<usize>();
        assert!(come(1.0) > 2 * come(0.4) && come(0.0) == 0);
        assert_eq!(rules.crowd(3, 9, 1.0), rules.crowd(3, 9, 1.0));
        let dance = (0..1_000)
            .filter(|bar| rules.dancers(*bar, 1.0) > 0)
            .count();
        assert!((500..700).contains(&dance), "{dance}");
        assert_eq!(rules.dancers(1, 0.0), 0);
        let stop = (0..1_000)
            .filter(|who| rules.joins(*who, 5).is_some())
            .count();
        assert!((180..320).contains(&stop), "{stop}");
    }
}
