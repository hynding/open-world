//! Glowing tides: nights when tiny animals in the water light up blue wherever
//! it is stirred, in the surf, behind a boat and round a swimmer.
//!
//! They bloom for a week or so at a time in the warm half of the year. Whether
//! one does follows from the date alone, so that everyone sees the same.

use ow_math::SeededRng;
use ow_rules::rule_struct;

rule_struct! {
    /// How often the sea glows at night.
    pub struct GlowRules under "glow" {
        /// The share of the weeks in the best part of the year that have a
        /// bloom: 0 for never, and from 1 on every night of the year.
        share: 0.3,
        /// How bright it is against the usual, 0 to 1.
        strength: 1.0,
        /// How far the sun must be below the horizon for it to begin to show,
        /// in degrees. It is at its brightest twice as far down.
        sun_below_deg: 6.0,
    }
}

const SECONDS_PER_DAY: f64 = 86_400.0;
const YEAR_DAYS: f64 = 365.2425;
/// How long a bloom lasts, in days.
const BLOOM_DAYS: f64 = 7.0;
/// The day of the year that blooms are likeliest around, and how many days
/// before and after it there are any.
const BEST_DAY: f64 = 160.0;
const WITHIN_DAYS: f64 = 110.0;
/// The least and the most of its brightness that one bloom has.
const FAINTEST: f64 = 0.45;
/// Mixed into the number of a week.
const SALT: u64 = 0x676c_6f77;

/// How brightly the sea glows where it is stirred, 0 for not at all to 1, at a
/// moment in seconds since the start of 1970 with the sun so far above the
/// horizon, in radians.
pub fn sea_glow(unix_seconds: f64, sun_rad: f64, rules: &GlowRules) -> f64 {
    let begins = rules.sun_below_deg.max(0.1).to_radians();
    let dark = ((-sun_rad - begins) / begins).clamp(0.0, 1.0);
    if dark <= 0.0 || rules.share <= 0.0 || !unix_seconds.is_finite() {
        return 0.0;
    }
    let strength = rules.strength.clamp(0.0, 1.0) * dark;
    if rules.share >= 1.0 {
        return strength;
    }
    let day = unix_seconds / SECONDS_PER_DAY;
    let week = (day / BLOOM_DAYS).floor();
    let mut rng = SeededRng::new(SALT ^ (week as i64 as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15));
    let from_best = (day.rem_euclid(YEAR_DAYS) - BEST_DAY).abs();
    let season = 1.0 - (from_best / WITHIN_DAYS).min(1.0).powi(2);
    if rng.next_f64() >= rules.share * season {
        return 0.0;
    }
    // It grows and fades over its days.
    let into = (day / BLOOM_DAYS).fract();
    let grown = (into * (1.0 - into) * 4.0).sqrt();
    let bright = FAINTEST + (1.0 - FAINTEST) * rng.next_f64();
    strength * bright * grown
}

#[cfg(test)]
mod tests {
    use super::*;

    const NIGHT: f64 = -0.6;

    fn nights(rules: &GlowRules, days: std::ops::Range<u32>) -> usize {
        days.filter(|day| {
            // 2024 began at this second.
            let at = 1_704_067_200.0 + f64::from(*day) * SECONDS_PER_DAY + 30_000.0;
            sea_glow(at, NIGHT, rules) > 0.05
        })
        .count()
    }

    #[test]
    fn some_nights_of_the_warm_half_of_the_year_glow_and_no_days_do() {
        let rules = GlowRules::default();
        let years = |from: u32, until: u32| -> usize {
            (0..12)
                .map(|year| nights(&rules, year * 365 + from..year * 365 + until))
                .sum()
        };
        let (summer, winter) = (years(130, 190), years(330, 365));
        assert!((90..350).contains(&summer), "{summer} of 720");
        assert_eq!(winter, 0);
        for second in 0..400 {
            let at = 1_717_200_000.0 + f64::from(second) * SECONDS_PER_DAY;
            assert_eq!(sea_glow(at, 0.3, &rules), 0.0);
        }
    }

    #[test]
    fn a_rule_has_it_glow_every_night_or_never() {
        let every = GlowRules {
            share: 1.0,
            ..GlowRules::default()
        };
        assert_eq!(nights(&every, 0..365), 365);
        let never = GlowRules {
            share: 0.0,
            ..every
        };
        assert_eq!(nights(&never, 0..365), 0);
        // It comes up as the light goes.
        let dusk = sea_glow(0.0, -9.0_f64.to_radians(), &every);
        assert!((dusk - 0.5).abs() < 0.01, "{dusk}");
    }
}
