//! The current the tide itself makes along the coast.
//!
//! The tide comes up this coast from the south: high water is at San Diego before it is at
//! Santa Monica, and at Santa Monica before San Francisco. So the sea off the beaches runs up
//! the coast while it rises and down the coast while it falls. It is slow, about a tenth of a
//! metre a second (moorings of the United States Geological Survey in Santa Monica Bay found
//! 5 cm/s for the largest part of the tide alone, along the shore where it is shallow), but it never
//! stops for long: whoever floats an hour is carried some hundreds of metres.

use crate::TideNow;
use ow_rules::rule_struct;

rule_struct! {
    /// The current of the tide along the coast.
    pub struct StreamRules under "tidal_stream" {
        /// 1 has the tide move the sea along the coast; 0 has it only rise and fall.
        enabled: 1.0,
        /// How fast it runs while the sea rises a metre an hour, in metres per second.
        m_s_per_m_h: 0.25,
        /// The fastest it runs, in metres per second.
        most_m_s: 0.8,
        /// The compass direction it runs in while the sea rises, in degrees clockwise from
        /// north. While it falls it runs the other way.
        floods_toward_deg: 310.0,
        /// Where the sea is shallower than this the ground holds it back, the more the
        /// thinner it is, in metres.
        slower_above_m: 4.0,
    }
}

impl StreamRules {
    /// The direction it runs in while the sea rises, as a unit vector east and north.
    pub fn floods_toward(&self) -> (f64, f64) {
        self.floods_toward_deg.to_radians().sin_cos()
    }

    /// How fast it runs that way where the sea is `depth_m` metres deep, in metres per
    /// second: less than 0 while the tide falls.
    pub fn floods_m_s(&self, tide: &TideNow, depth_m: f64) -> f64 {
        if self.enabled < 0.5 || depth_m.is_nan() || depth_m <= 0.0 || !tide.rises_m_h.is_finite() {
            return 0.0;
        }
        let most_m_s = self.most_m_s.max(0.0);
        let held = (depth_m / self.slower_above_m.max(0.1)).min(1.0);
        (self.m_s_per_m_h * tide.rises_m_h).clamp(-most_m_s, most_m_s) * held
    }

    /// How the open sea runs, in metres per second east and south.
    pub fn runs(&self, tide: &TideNow) -> (f64, f64) {
        let floods_m_s = self.floods_m_s(tide, f64::INFINITY);
        let (east, north) = self.floods_toward();
        (east * floods_m_s, -north * floods_m_s)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rising(rises_m_h: f64) -> TideNow {
        TideNow {
            over_mean_m: 0.0,
            rises_m_h,
        }
    }

    #[test]
    fn it_turns_with_the_tide_and_is_slow() {
        let rules = StreamRules::default();
        let flood = rules.floods_m_s(&rising(0.4), 12.0);
        assert!((0.05..0.15).contains(&flood), "{flood}");
        assert_eq!(rules.floods_m_s(&rising(-0.4), 12.0), -flood);
        assert_eq!(rules.floods_m_s(&rising(0.0), 12.0), 0.0);
        assert!(rules.floods_m_s(&rising(0.4), 1.0) < 0.3 * flood);
        assert_eq!(rules.floods_m_s(&rising(0.4), -1.0), 0.0);
        assert_eq!(rules.floods_m_s(&rising(f64::NAN), 12.0), 0.0);
        assert_eq!(rules.floods_m_s(&rising(90.0), 12.0), rules.most_m_s);
        // Up the coast is north-west here.
        let (east, north) = rules.floods_toward();
        assert!(east < 0.0 && north > 0.0);
    }
}
