//! Currents the breaking waves make along a beach.
//!
//! Waves carry water over the bars onto the beach. It drifts along the shore to where
//! the way out is easiest, and there runs back out to sea in a narrow stream: a rip
//! current. Nobody outswims a strong one, but it is only some 20 m wide, and beyond the
//! breakers it is over.

use ow_math::SeededRng;
use ow_rules::rule_struct;

/// The least height of waves that make a current worth reckoning with, in metres.
const LEAST_WAVES_M: f64 = 0.15;
/// The share of a stretch of beach, at each end, that a rip keeps away from.
const KEEPS_OFF_ENDS: f64 = 0.2;

rule_struct! {
    /// The currents along the beaches.
    pub struct RipRules under "rip" {
        /// 1 has currents along the shore and out from it; 0 has none.
        enabled: 1.0,
        /// The length of beach that has one rip current at most, in metres.
        stretch_m: 380.0,
        /// The share of such stretches that have one.
        share: 0.7,
        /// How wide one is, in metres.
        wide_m: 22.0,
        /// How fast one runs out for each metre of the height of the waves, in metres
        /// per second.
        out_m_s_per_m: 1.1,
        /// The fastest one runs, in metres per second.
        most_m_s: 1.8,
        /// How fast the water drifts along the shore for each metre of the height of the
        /// waves, in metres per second.
        along_m_s_per_m: 0.2,
        /// The depth from which the currents are at their strongest, in metres.
        from_depth_m: 1.2,
        /// The depth at which they have died away, in metres.
        to_depth_m: 5.0,
        /// How long a rip takes to swell and slacken again, in seconds.
        pulse_s: 180.0,
        /// How fast one must carry a swimmer for them to be told, in metres per second.
        tells_from_m_s: 0.35,
    }
}

/// How the water runs at a place by a beach, in metres per second.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Drift {
    /// Out to sea.
    pub out_m_s: f64,
    /// Along the shore, to the right of someone who faces the land.
    pub along_m_s: f64,
}

impl RipRules {
    /// Where the middle of the rip current of a stretch of beach is, in metres along the
    /// shore, if it has one. Stretches are numbered along the shore.
    fn middle_m(&self, stretch: i64) -> Option<f64> {
        let mut rng = SeededRng::new((stretch as u64).wrapping_mul(0x9e37_79b9) ^ 0x7269_7073);
        let has_one = rng.next_f64() < self.share;
        let within = KEEPS_OFF_ENDS + (1.0 - 2.0 * KEEPS_OFF_ENDS) * rng.next_f64();
        has_one.then(|| (stretch as f64 + within) * self.stretch_m.max(1.0))
    }

    /// The middle of the rip current nearest to a place `along_m` along the shore, in
    /// metres, if there is one in its stretch of the beach or in the next ones.
    pub fn nearest_m(&self, along_m: f64) -> Option<f64> {
        if self.enabled < 0.5 || !along_m.is_finite() {
            return None;
        }
        let here = (along_m / self.stretch_m.max(1.0)).floor() as i64;
        (here - 1..=here + 1)
            .filter_map(|stretch| self.middle_m(stretch))
            .min_by(|a, b| (a - along_m).abs().total_cmp(&(b - along_m).abs()))
    }

    /// How the water runs `along_m` along the shore where it is `depth_m` metres deep,
    /// under waves `waves_m` metres high from trough to crest, after `seconds`.
    pub fn drift(&self, along_m: f64, depth_m: f64, waves_m: f64, seconds: f64) -> Drift {
        let runs = self.enabled >= 0.5 && depth_m > 0.0 && waves_m >= LEAST_WAVES_M;
        if !runs || depth_m >= self.to_depth_m {
            return Drift::default();
        }
        // Thin water is held back by the ground, and past the breakers it spreads out.
        let thin = (depth_m / self.from_depth_m.max(0.1)).min(1.0).powi(2);
        let fades = (self.to_depth_m - depth_m) / (self.to_depth_m - self.from_depth_m).max(0.1);
        let share = thin * fades.min(1.0);
        let along_m_s = self.along_m_s_per_m * waves_m * share;
        let Some(middle_m) = self.nearest_m(along_m) else {
            return Drift {
                out_m_s: 0.0,
                along_m_s,
            };
        };
        let off = (along_m - middle_m) / (self.wide_m.max(1.0) / 2.0);
        // Strong over most of its width, and gone soon beside it.
        let within = (-off.powi(4)).exp();
        let turn = seconds / self.pulse_s.max(1.0) + middle_m;
        let pulse = 0.8 + 0.2 * (turn * std::f64::consts::TAU).sin();
        let out_m_s = (self.out_m_s_per_m * waves_m).min(self.most_m_s) * share * within * pulse;
        Drift {
            out_m_s,
            along_m_s: along_m_s * (1.0 - within),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_rip_runs_out_in_a_narrow_stream_and_ends_past_the_breakers() {
        let rules = RipRules {
            share: 1.0,
            ..RipRules::default()
        };
        let middle_m = rules.nearest_m(1_000.0).unwrap();
        assert!((middle_m - 1_000.0).abs() < rules.stretch_m * 2.0);
        let out = |beside_m: f64, depth_m: f64, waves_m: f64| {
            rules
                .drift(middle_m + beside_m, depth_m, waves_m, 40.0)
                .out_m_s
        };
        // Faster than most people swim, and nothing twenty metres to the side.
        assert!(out(0.0, 1.5, 1.2) > 0.7);
        assert!(out(20.0, 1.5, 1.2) < 0.01);
        assert_eq!(out(0.0, 6.0, 1.2), 0.0);
        assert!(out(0.0, 0.4, 1.2) < 0.25, "someone wading keeps their feet");
        assert_eq!(out(0.0, 1.5, 0.05), 0.0);
        assert!(out(0.0, 1.5, 30.0) <= rules.most_m_s);
        // Beside it the water drifts along the shore.
        let beside = rules.drift(middle_m + 60.0, 1.5, 1.2, 40.0);
        assert!(beside.along_m_s > 0.1 && beside.out_m_s < 1e-6);
    }

    #[test]
    fn as_many_stretches_have_one_as_the_rules_say() {
        let rules = RipRules::default();
        let with = (0..1_000).filter(|n| rules.middle_m(*n).is_some()).count();
        assert!((640..760).contains(&with), "{with}");
        let none = RipRules {
            enabled: 0.0,
            ..rules
        };
        assert_eq!(none.nearest_m(0.0), None);
        assert_eq!(none.drift(0.0, 1.5, 2.0, 0.0), Drift::default());
    }
}
