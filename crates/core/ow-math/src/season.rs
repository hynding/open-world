//! What comes round once a year: spells of flowering, and leaf that turns and falls.
//!
//! Days are counted from the turn of the year and may have a fraction.

use crate::smoothstep;

/// How long a year is, in days.
pub const YEAR_DAYS: f64 = 365.25;
/// How long buds take to open, in days.
const OPENING_DAYS: f64 = 35.0;

/// How far through a yearly spell a day is, 0 outside it and 1 in the middle, for a spell that
/// starts and ends on the days given. One that ends before it starts runs over the new year.
pub fn during(day_of_year: f64, starts: f64, ends: f64) -> f64 {
    let length = (ends - starts).rem_euclid(YEAR_DAYS);
    let into = (day_of_year - starts).rem_euclid(YEAR_DAYS);
    if length <= 0.0 || into > length {
        return 0.0;
    }
    let edge = (length * 0.3).max(1.0);
    smoothstep(0.0, edge, into) * smoothstep(0.0, edge, length - into)
}

/// How the leaf of what sheds it once a year stands on a day: how much of it has turned and how
/// much of it hangs, both 0 to 1. It starts to turn on the day `turns`, the last is down on the
/// day `bare`, and it is back in full on the day `back`.
pub fn shedding(day_of_year: f64, turns: f64, bare: f64, back: f64) -> (f64, f64) {
    let into = (day_of_year - turns).rem_euclid(YEAR_DAYS);
    let falls_for = (bare - turns).rem_euclid(YEAR_DAYS);
    let until_back = (back - turns).rem_euclid(YEAR_DAYS);
    if into < falls_for {
        let share = into / falls_for;
        ((share * 2.0).min(1.0), 1.0 - (share * 2.0 - 1.0).max(0.0))
    } else if into < until_back {
        (0.0, 1.0 - ((until_back - into) / OPENING_DAYS).min(1.0))
    } else {
        (0.0, 1.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_spell_may_run_over_the_new_year() {
        assert!(during(1.0, 300.0, 60.0) > 0.9);
        assert_eq!(during(180.0, 300.0, 60.0), 0.0);
        assert_eq!(during(100.0, 100.0, 100.0), 0.0);
    }

    #[test]
    fn leaf_turns_falls_and_comes_back() {
        let on = |day: f64| shedding(day, 300.0, 355.0, 90.0);
        assert_eq!(on(200.0), (0.0, 1.0));
        assert_eq!(on(330.0).0, 1.0);
        assert!((0.1..0.9).contains(&on(345.0).1));
        assert_eq!(on(20.0), (0.0, 0.0));
        assert!((0.1..0.9).contains(&on(75.0).1));
        assert_eq!(on(91.0), (0.0, 1.0));
    }
}
