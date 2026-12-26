//! Earthquakes: how hard the ground moves, for how long, and what gives.
//!
//! An earthquake is a magnitude and a place underground. How fast the
//! ground moves at the surface falls off with distance
//! ([`peak_velocity_m_s`]); the shaking swells and dies away over a time
//! that grows with the magnitude ([`Quake::strength`]). What a building
//! makes of it is a chance: the share of wall sections of a kind of
//! wall that give way at a ground speed ([`share_failing`]).
//!
//! The numbers are of the right size, not a hazard model: the
//! attenuation is of the usual form with constants chosen so that a
//! magnitude 6.7 at 10 km moves the ground at about half a metre a
//! second and a magnitude 5 at about three centimetres a second, and
//! the fragility is a single curve per kind of wall.

use ow_rules::rule_struct;

rule_struct! {
    /// What an earthquake does.
    pub struct QuakeRules under "quake" {
        /// 1 lets earthquakes happen; 0 has the ground never move.
        enabled: 1.0,
        /// The ground speed at which half the sections of a masonry
        /// wall give way, in metres per second.
        masonry_half_m_s: 2.5,
        /// The ground speed at which half the sections of a timber
        /// wall give way, in metres per second. A light timber frame
        /// rides an earthquake out better than brick.
        timber_half_m_s: 4.0,
        /// The ground speed at which half the windows of shops break, in
        /// metres per second. Wide panes go long before the walls do.
        glass_half_m_s: 0.7,
        /// How widely walls of one kind differ: the spread of the
        /// logarithm of the ground speed at which a section gives way.
        spread: 0.6,
        /// Ground moving faster than this throws people off their
        /// feet, in metres per second.
        throws_people_m_s: 0.8,
        /// Ground moving faster than this sets people running, in
        /// metres per second.
        frightens_m_s: 0.1,
        /// How deep under the surface an earthquake starts when
        /// nothing else is said, in kilometres.
        depth_km: 10.0,
    }
}

/// How the ground speed grows with magnitude: the multiplier of the
/// magnitude in the logarithm of the speed.
const PER_MAGNITUDE: f64 = 0.75;
/// How the ground speed falls with distance: the multiplier of the
/// logarithm of the distance.
const PER_LOG_DISTANCE: f64 = 1.3;
/// Added to the distance so the speed stays finite over the source, in
/// kilometres.
const NEAR_KM: f64 = 5.0;
/// The constant of the attenuation, for a speed in metres per second.
const ATTENUATION_CONSTANT: f64 = -3.8;
/// The smallest and largest magnitudes taken.
const MAGNITUDES: (f64, f64) = (3.0, 8.5);
/// The share of the shaking's time spent swelling to its strongest.
const SWELL_SHARE: f64 = 0.25;

/// The fastest the ground moves, in metres per second, `distance_km`
/// from where an earthquake of `magnitude` started (through the rock,
/// not over the ground).
pub fn peak_velocity_m_s(magnitude: f64, distance_km: f64) -> f64 {
    if !magnitude.is_finite() || !distance_km.is_finite() {
        return 0.0;
    }
    let magnitude = magnitude.clamp(MAGNITUDES.0, MAGNITUDES.1);
    let log_speed = PER_MAGNITUDE * magnitude
        - PER_LOG_DISTANCE * (distance_km.max(0.0) + NEAR_KM).log10()
        + ATTENUATION_CONSTANT;
    10f64.powf(log_speed)
}

/// How long the strong shaking of an earthquake of `magnitude` lasts,
/// in seconds: about 5 s at magnitude 5 and 16 s at 6.7.
pub fn shaking_seconds(magnitude: f64) -> f64 {
    if !magnitude.is_finite() {
        return 0.0;
    }
    10f64.powf(0.3 * magnitude.clamp(MAGNITUDES.0, MAGNITUDES.1) - 0.8)
}

/// The share of wall sections that give way, 0 to 1, when the ground
/// moves at `ground_m_s` and half of them give way at `half_m_s`, with
/// `spread` the spread of the logarithm.
pub fn share_failing(ground_m_s: f64, half_m_s: f64, spread: f64) -> f64 {
    if ground_m_s.is_nan() || half_m_s.is_nan() || ground_m_s <= 0.0 || half_m_s <= 0.0 {
        return 0.0;
    }
    let z = (ground_m_s / half_m_s).ln() / spread.max(1e-3);
    normal_below(z)
}

/// The share of a normal distribution below `z` standard deviations.
fn normal_below(z: f64) -> f64 {
    // Abramowitz and Stegun 7.1.26, good to 1.5e-7.
    let x = z.abs() / std::f64::consts::SQRT_2;
    let t = 1.0 / (1.0 + 0.327_591_1 * x);
    let poly = t
        * (0.254_829_592
            + t * (-0.284_496_736
                + t * (1.421_413_741 + t * (-1.453_152_027 + t * 1.061_405_429))));
    let erf = 1.0 - poly * (-x * x).exp();
    if z >= 0.0 {
        0.5 * (1.0 + erf)
    } else {
        0.5 * (1.0 - erf)
    }
}

/// One earthquake.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Quake {
    /// Its magnitude.
    pub magnitude: f64,
    /// How deep under the surface it started, in kilometres.
    pub depth_km: f64,
    /// How long its strong shaking lasts, in seconds.
    pub seconds: f64,
}

impl Quake {
    /// An earthquake of `magnitude` at the depth the rules give.
    /// `None` when the rules switch earthquakes off or the magnitude is
    /// not a number.
    pub fn new(magnitude: f64, rules: &QuakeRules) -> Option<Self> {
        if rules.enabled < 0.5 || !magnitude.is_finite() {
            return None;
        }
        let magnitude = magnitude.clamp(MAGNITUDES.0, MAGNITUDES.1);
        Some(Self {
            magnitude,
            depth_km: rules.depth_km.max(0.0),
            seconds: shaking_seconds(magnitude),
        })
    }

    /// The fastest the ground moves `over_ground_km` from the point
    /// above where it started, in metres per second.
    pub fn peak_m_s(&self, over_ground_km: f64) -> f64 {
        peak_velocity_m_s(self.magnitude, over_ground_km.max(0.0).hypot(self.depth_km))
    }

    /// How strong the shaking is `after_s` seconds from its start, as a
    /// share of its strongest, 0 to 1: it swells quickly and dies away.
    pub fn strength(&self, after_s: f64) -> f64 {
        if after_s.is_nan() || after_s < 0.0 || after_s >= self.seconds || self.seconds <= 0.0 {
            return 0.0;
        }
        let swell = self.seconds * SWELL_SHARE;
        if after_s < swell {
            after_s / swell
        } else {
            1.0 - (after_s - swell) / (self.seconds - swell)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_ground_moves_faster_for_a_bigger_and_a_nearer_earthquake() {
        let moderate = peak_velocity_m_s(6.7, 10.0);
        assert!((0.45..0.55).contains(&moderate), "{moderate}");
        let small = peak_velocity_m_s(5.0, 10.0);
        assert!((0.02..0.04).contains(&small), "{small}");
        assert!(peak_velocity_m_s(7.5, 10.0) > 1.5);
        assert!(peak_velocity_m_s(6.7, 100.0) < moderate / 10.0);
        assert!(peak_velocity_m_s(6.7, 0.0).is_finite());
        assert_eq!(peak_velocity_m_s(f64::NAN, 10.0), 0.0);
    }

    #[test]
    fn the_shaking_lasts_longer_for_a_bigger_earthquake_and_dies_away() {
        assert!((4.0..6.0).contains(&shaking_seconds(5.0)));
        assert!((15.0..17.5).contains(&shaking_seconds(6.7)));
        let quake = Quake::new(6.7, &QuakeRules::default()).unwrap();
        assert_eq!(quake.strength(-1.0), 0.0);
        assert!(quake.strength(1.0) > 0.0 && quake.strength(1.0) < 0.5);
        assert!((quake.strength(quake.seconds * 0.25) - 1.0).abs() < 1e-9);
        assert!(quake.strength(quake.seconds * 0.9) < 0.2);
        assert_eq!(quake.strength(quake.seconds), 0.0);
        // Straight above it, 10 km of rock away.
        assert!((quake.peak_m_s(0.0) - peak_velocity_m_s(6.7, 10.0)).abs() < 1e-12);
    }

    #[test]
    fn half_the_walls_give_way_at_their_half_speed_and_few_far_below_it() {
        let rules = QuakeRules::default();
        let half = share_failing(2.5, rules.masonry_half_m_s, rules.spread);
        assert!((half - 0.5).abs() < 1e-6, "{half}");
        let moderate = share_failing(0.5, rules.masonry_half_m_s, rules.spread);
        assert!((0.002..0.006).contains(&moderate), "{moderate}");
        // Timber does better than masonry in the same shaking.
        assert!(share_failing(0.5, rules.timber_half_m_s, rules.spread) < moderate / 5.0);
        assert!(share_failing(20.0, rules.masonry_half_m_s, rules.spread) > 0.99);
        assert_eq!(share_failing(0.0, 2.5, 0.6), 0.0);
    }

    #[test]
    fn with_earthquakes_off_there_is_none() {
        let off = QuakeRules {
            enabled: 0.0,
            ..QuakeRules::default()
        };
        assert!(Quake::new(7.0, &off).is_none());
        assert!(Quake::new(f64::NAN, &QuakeRules::default()).is_none());
        // Out of range is pulled into range.
        assert_eq!(
            Quake::new(12.0, &QuakeRules::default()).unwrap().magnitude,
            8.5
        );
    }
}
