//! The tide on the coast of Santa Monica Bay.
//!
//! A tide is the sum of a few dozen steady swings, each as long as some turn of
//! the Earth, the moon or the sun makes it. How far each goes and how far behind
//! the moon it runs is measured at a place and does not change. Those used here
//! are the figures of the United States' National Ocean Service for its gauge on
//! Santa Monica Pier (station 9410840), so that high and low water come within
//! some minutes of when they really do.

use ow_rules::rule_struct;

rule_struct! {
    /// How the tide goes.
    pub struct TideRules under "tide" {
        /// 1 has the sea rise and fall with the tide; 0 keeps it at its level.
        enabled: 1.0,
        /// How large the tide is beside the real one, as a multiple.
        scale: 1.0,
        /// The height of the sea between the tides over the zero of the ground's
        /// heights, in metres. On this coast the zero is close to the usual low
        /// water.
        mean_m: 0.79,
    }
}

/// The moment tides are counted from, noon of 1 January 2000, as a Julian day.
const NOON_2000_JULIAN_DAY: f64 = 2_451_545.0;

/// Which slow swing of the moon's path a part of the tide goes along with.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Node {
    /// Those the sun makes, which the moon's path does not change.
    None,
    /// The moon's twice a day.
    M2,
    /// Those the moon's and the sun's declination make.
    K1,
    K2,
    /// The moon's once a day.
    O1,
}

/// One steady swing.
struct Part {
    /// How far the sea goes up and down for it, in metres.
    height_m: f64,
    /// How far it runs behind what makes it at Greenwich, in degrees.
    behind_deg: f64,
    /// How many times it goes round for each round of the sun's hour angle, the
    /// moon, the sun and the moon's perigee.
    rounds: [f64; 4],
    /// What is added to that, in degrees.
    plus_deg: f64,
    node: Node,
}

const fn part(height_m: f64, behind_deg: f64, rounds: [f64; 4], plus_deg: f64, node: Node) -> Part {
    Part {
        height_m,
        behind_deg,
        rounds,
        plus_deg,
        node,
    }
}

/// The parts that make more than a centimetre, by their usual names: M2, S2, N2,
/// K1, O1, P1, K2, Q1, NU2, MU2, 2N2, J1, OO1, SA and SSA.
const PARTS: [Part; 15] = [
    part(0.508, 146.8, [2.0, -2.0, 2.0, 0.0], 0.0, Node::M2),
    part(0.202, 143.1, [2.0, 0.0, 0.0, 0.0], 0.0, Node::None),
    part(0.120, 125.3, [2.0, -3.0, 2.0, 1.0], 0.0, Node::M2),
    part(0.342, 208.9, [1.0, 0.0, 1.0, 0.0], -90.0, Node::K1),
    part(0.218, 193.5, [1.0, -2.0, 1.0, 0.0], 90.0, Node::O1),
    part(0.107, 205.3, [1.0, 0.0, -1.0, 0.0], 90.0, Node::None),
    part(0.057, 135.3, [2.0, 0.0, 2.0, 0.0], 0.0, Node::K2),
    part(0.039, 185.6, [1.0, -3.0, 1.0, 1.0], 90.0, Node::O1),
    part(0.023, 132.2, [2.0, -3.0, 4.0, -1.0], 0.0, Node::M2),
    part(0.017, 88.9, [2.0, -4.0, 4.0, 0.0], 0.0, Node::M2),
    part(0.015, 97.9, [2.0, -4.0, 2.0, 2.0], 0.0, Node::M2),
    part(0.020, 221.3, [1.0, 1.0, 1.0, -1.0], -90.0, Node::K1),
    part(0.011, 236.6, [1.0, 2.0, 1.0, 0.0], -90.0, Node::K1),
    part(0.075, 177.9, [0.0, 0.0, 1.0, 0.0], 0.0, Node::None),
    part(0.012, 265.5, [0.0, 0.0, 2.0, 0.0], 0.0, Node::None),
];

/// How high the sea stands over its mean at a moment, in metres, for the tide
/// alone. `days` counts days of universal time from noon on 1 January 2000.
pub fn tide_m(days: f64) -> f64 {
    // The mean longitudes of the moon, the sun, the moon's perigee and the node
    // of its path, in degrees.
    let moon = 218.316_5 + 13.176_396_5 * days;
    let sun = 280.466_1 + 0.985_647_36 * days;
    let perigee = 83.353_2 + 0.111_403_53 * days;
    let node = (125.044_5 - 0.052_953_77 * days).to_radians();
    // The hour angle of the sun at Greenwich: 0 at noon there.
    let hour = 360.0 * days.rem_euclid(1.0);
    let (node_sin, node_cos) = (node.sin(), node.cos());
    PARTS
        .iter()
        .map(|part| {
            let [hours, moons, suns, perigees] = part.rounds;
            // How much more or less it is for the tilt of the moon's path, and
            // how far ahead, in degrees.
            let (times, ahead) = match part.node {
                Node::None => (1.0, 0.0),
                Node::M2 => (1.0 - 0.037 * node_cos, -2.1 * node_sin),
                Node::K1 => (1.006 + 0.115 * node_cos, -8.9 * node_sin),
                Node::K2 => (1.024 + 0.286 * node_cos, -17.7 * node_sin),
                Node::O1 => (1.009 + 0.187 * node_cos, 10.8 * node_sin),
            };
            let angle = hours * hour
                + moons * moon
                + suns * sun
                + perigees * perigee
                + part.plus_deg
                + ahead
                - part.behind_deg;
            part.height_m * times * angle.to_radians().cos()
        })
        .sum()
}

/// How the tide is at a moment.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct TideNow {
    /// How far it has the sea over the middle between the tides, in metres: less than 0 at
    /// low water.
    pub over_mean_m: f64,
    /// How fast it rises, in metres an hour of the world's time: less than 0 while it falls.
    pub rises_m_h: f64,
}

impl TideRules {
    /// How the tide is at a Julian day.
    pub fn at_julian_day(&self, julian_day: f64) -> TideNow {
        /// Between which moments its rise is measured, in days.
        const STEP_DAYS: f64 = 1.0 / 144.0;
        if self.enabled < 0.5 {
            return TideNow::default();
        }
        let later_m = self.level_at_julian_day_m(julian_day + STEP_DAYS);
        let before_m = self.level_at_julian_day_m(julian_day - STEP_DAYS);
        TideNow {
            over_mean_m: self.level_at_julian_day_m(julian_day) - self.mean_m,
            rises_m_h: (later_m - before_m) / (2.0 * STEP_DAYS * 24.0),
        }
    }

    /// How high the sea stands at a moment over the zero of the ground's heights,
    /// in metres, without waves. `days` counts days of universal time from noon on
    /// 1 January 2000.
    pub fn level_m(&self, days: f64) -> f64 {
        if self.enabled < 0.5 {
            return 0.0;
        }
        self.mean_m + tide_m(days) * self.scale.max(0.0)
    }

    /// The same at a Julian day, the count of days astronomers use.
    pub fn level_at_julian_day_m(&self, julian_day: f64) -> f64 {
        self.level_m(julian_day - NOON_2000_JULIAN_DAY)
    }

    /// The highest the sea stood in the day before a Julian day, in metres over the zero of
    /// the ground's heights: within a centimetre or two, as it is looked at every half hour.
    pub fn highest_before_m(&self, julian_day: f64) -> f64 {
        self.range_before_m(julian_day).1
    }

    /// The lowest and the highest it stood in that day.
    fn range_before_m(&self, julian_day: f64) -> (f64, f64) {
        self.levels_before_m(julian_day)
            .fold((f64::MAX, f64::MIN), |(low, high), level| {
                (low.min(level), high.max(level))
            })
    }

    /// How far the sea stands above or below everything the tide did in the day before a
    /// Julian day, in metres: 0 within it, more than 0 when a surge or a tsunami has it higher,
    /// and less than 0 when it has drawn back. `level_m` is where it stands now.
    pub fn beyond_m(&self, level_m: f64, julian_day: f64) -> f64 {
        beyond_m(self.range_before_m(julian_day), level_m)
    }

    /// Where the sea stood every half hour of the day before a Julian day, in metres.
    fn levels_before_m(&self, julian_day: f64) -> impl Iterator<Item = f64> + '_ {
        // From one high tide to the same one a day later is 24 hours and 50 minutes.
        const HALF_HOURS: u32 = 50;
        (0..=HALF_HOURS)
            .map(move |before| self.level_at_julian_day_m(julian_day - f64::from(before) / 48.0))
    }
}

/// How far a level lies above or below a range.
fn beyond_m((low, high): (f64, f64), level_m: f64) -> f64 {
    (level_m - high).max(0.0) + (level_m - low).min(0.0)
}

/// How long what the tide did in a day is kept for, in days: a minute.
const KEPT_DAYS: f64 = 1.0 / 1_440.0;

/// What the tide did in the day before, for whoever asks many times a second. It is worked out
/// anew once a minute of the world's time; in between it is right to a few millimetres.
#[derive(Debug, Clone, Copy, Default)]
pub struct TideBefore(Option<(TideRules, f64, (f64, f64))>);

impl TideBefore {
    fn range_m(&mut self, rules: &TideRules, julian_day: f64) -> (f64, f64) {
        let range = match self.0 {
            Some((of, day, range)) if of == *rules && (julian_day - day).abs() < KEPT_DAYS => range,
            _ => {
                let range = rules.range_before_m(julian_day);
                self.0 = Some((*rules, julian_day, range));
                range
            }
        };
        // It may be rising or falling beyond all it did before.
        let now = rules.level_at_julian_day_m(julian_day);
        (range.0.min(now), range.1.max(now))
    }

    /// The same as [`TideRules::highest_before_m`].
    pub fn highest_m(&mut self, rules: &TideRules, julian_day: f64) -> f64 {
        self.range_m(rules, julian_day).1
    }

    /// The same as [`TideRules::beyond_m`].
    pub fn beyond_m(&mut self, rules: &TideRules, level_m: f64, julian_day: f64) -> f64 {
        beyond_m(self.range_m(rules, julian_day), level_m)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Days of universal time from noon on 1 January 2000 to 23 December 2022
    /// at so many hours of Pacific standard time.
    fn king_tide(pacific_hours: f64) -> f64 {
        // 1 January 2000 to 23 December 2022 is 8,392 days.
        8_392.0 - 0.5 + (pacific_hours + 8.0) / 24.0
    }

    /// The hour and the level, in metres, of the highest or lowest water of a
    /// day, found by the minute.
    fn extreme(sign: f64) -> (f64, f64) {
        let rules = TideRules::default();
        (0..1440)
            .map(|minute| f64::from(minute) / 60.0)
            .map(|hour| (hour, rules.level_m(king_tide(hour))))
            .max_by(|a, b| (a.1 * sign).total_cmp(&(b.1 * sign)))
            .unwrap()
    }

    #[test]
    fn the_king_tide_of_december_2022_comes_when_it_did() {
        // Published for Santa Monica: 2.15 m over the mean lower low water at
        // 8:12, and 0.5 m under it at 15:38. That water is 0.057 m under the
        // zero of the ground's heights.
        let (hour, high) = extreme(1.0);
        assert!((hour - 8.2).abs() < 0.3, "high at {hour}");
        assert!((high - 2.10).abs() < 0.08, "high of {high}");
        let (hour, low) = extreme(-1.0);
        assert!((hour - 15.63).abs() < 0.3, "low at {hour}");
        assert!((low + 0.58).abs() < 0.08, "low of {low}");
    }

    #[test]
    fn the_tide_keeps_to_what_the_gauge_has_seen() {
        let mut total = 0.0;
        let hours = 24 * 366;
        for hour in 0..hours {
            let level = tide_m(9_000.0 + f64::from(hour) / 24.0);
            // The highest and the lowest water ever seen at the pier.
            assert!((-1.72..1.75).contains(&level), "{level}");
            total += level;
        }
        assert!((total / f64::from(hours)).abs() < 0.01);
    }

    #[test]
    fn the_rules_still_the_tide() {
        let mut rules = TideRules {
            scale: 0.0,
            ..TideRules::default()
        };
        assert_eq!(rules.level_m(8_000.3), rules.mean_m);
        rules.enabled = 0.0;
        assert_eq!(rules.level_m(8_000.3), 0.0);
    }

    #[test]
    fn what_is_kept_of_a_day_is_as_if_it_were_worked_out_anew() {
        let (rules, mut kept) = (TideRules::default(), TideBefore::default());
        for second in 0..5_000 {
            let day = 2_460_300.25 + f64::from(second) * 7.0 / 86_400.0;
            let apart = kept.highest_m(&rules, day) - rules.highest_before_m(day);
            assert!(apart.abs() < 3.0e-3, "{apart}");
            let level_m = rules.level_at_julian_day_m(day);
            assert_eq!(kept.beyond_m(&rules, level_m, day), 0.0);
            let surge = kept.beyond_m(&rules, 9.0, day) - rules.beyond_m(9.0, day);
            assert!(surge.abs() < 3.0e-3, "{surge}");
        }
        let still = TideRules {
            enabled: 0.0,
            ..rules
        };
        assert_eq!(kept.highest_m(&still, 2_460_300.25), 0.0);
    }

    #[test]
    fn the_last_high_tide_is_over_every_level_of_the_day() {
        let rules = TideRules::default();
        let day = 2_460_300.25;
        let highest = rules.highest_before_m(day);
        assert!((0..24).all(|hour| {
            rules.level_at_julian_day_m(day - f64::from(hour) / 24.0) <= highest + 0.03
        }));
        assert!(highest > rules.mean_m + 0.3);
    }

    #[test]
    fn the_tide_alone_is_never_beyond_itself_and_a_surge_is() {
        let rules = TideRules::default();
        let day = 2_460_300.25;
        let (now, high) = (
            rules.level_at_julian_day_m(day),
            rules.highest_before_m(day),
        );
        assert_eq!(rules.beyond_m(now, day), 0.0);
        assert!((rules.beyond_m(high + 1.5, day) - 1.5).abs() < 1e-9);
        assert!(rules.beyond_m(now - 6.0, day) < -3.0);
    }

    #[test]
    fn the_tide_is_told_with_how_fast_it_rises() {
        let rules = TideRules::default();
        let at = |hour: f64| rules.at_julian_day(NOON_2000_JULIAN_DAY + king_tide(hour));
        let (high, ebb, low) = (at(8.2), at(12.0), at(15.63));
        assert!(high.over_mean_m > 1.2 && high.rises_m_h.abs() < 0.05);
        assert!((-0.7..-0.4).contains(&ebb.rises_m_h), "{ebb:?}");
        assert!(low.over_mean_m < -1.2 && low.rises_m_h.abs() < 0.05);
        let still = TideRules {
            enabled: 0.0,
            ..rules
        };
        assert_eq!(still.at_julian_day(2_460_000.0), TideNow::default());
    }
}
