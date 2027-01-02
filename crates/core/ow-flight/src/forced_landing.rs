//! An aeroplane whose engine has quit and that comes down where there is room.
//!
//! It glides at a steady angle, is held off just over the ground and rolls or slides until it
//! stands. Where it is follows from the time alone, so nothing can throw it off its way.

use ow_rules::rule_struct;

rule_struct! {
    /// Aeroplanes that have to land where they are.
    pub struct ForcedLandingRules under "forced_landing" {
        /// About how many seconds pass while somebody is near a beach before an aeroplane
        /// has to come down there; 0 for never.
        every_s: 2_700.0,
        /// How long somebody has to have played before the first does, in seconds.
        not_before_s: 420.0,
        /// The share of them that come down in the water close to the beach, 0 to 1.
        ditch_share: 0.35,
        /// How fast it glides, in metres per second.
        glides_m_s: 33.0,
        /// How far it comes down for each metre it glides.
        slope: 0.11,
        /// How far off it is when its engine quits, in metres.
        from_m: 1_150.0,
        /// How far it rolls on sand, in metres.
        rolls_m: 95.0,
        /// How far it slides on water, in metres.
        slides_m: 38.0,
        /// How long it floats before it goes under, in seconds.
        floats_s: 45.0,
        /// The most wind any fly in, in metres per second.
        wind_most_m_s: 13.0,
    }
}

/// How far from where it touches down its nose begins to come up, in metres, and how far up it
/// is then, in radians.
const FLARES_FROM_M: f64 = 85.0;
const FLARED_RAD: f64 = 0.09;
/// How fast it still goes as it touches down, as a share of how fast it glides.
const TOUCHES_SHARE: f64 = 0.8;
/// Over how many metres the nose comes down after that.
const NOSE_DOWN_M: f64 = 30.0;

/// Where an aeroplane is on its way down.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Descent {
    /// How far past where it touches down it is along its way, in metres: less than nothing
    /// before that.
    pub along_m: f64,
    /// How high its wheels are over where it touches down, in metres.
    pub up_m: f64,
    /// How far its nose is up, in radians.
    pub pitch_rad: f64,
    /// How fast it goes, in metres per second.
    pub speed_m_s: f64,
}

impl Descent {
    /// Whether it is on the ground or on the water.
    pub fn is_down(&self) -> bool {
        self.along_m >= 0.0
    }

    /// Whether it stands.
    pub fn is_still(&self) -> bool {
        self.is_down() && self.speed_m_s <= 0.0
    }
}

impl ForcedLandingRules {
    /// How long it takes from where the engine quits to where it touches down, in seconds.
    pub fn glides_for_s(&self) -> f64 {
        let speed = self.glides_m_s.max(1.0);
        let steady_m = (self.from_m - FLARES_FROM_M).max(0.0);
        // It slows down evenly while it is held off.
        let flares_m = self.from_m.min(FLARES_FROM_M);
        steady_m / speed + flares_m / (speed * (1.0 + TOUCHES_SHARE) * 0.5)
    }

    /// Where one is `seconds` after its engine quit that goes `runs_m` metres on after it
    /// touches down.
    pub fn descent(&self, seconds: f64, runs_m: f64) -> Descent {
        let speed = self.glides_m_s.max(1.0);
        let flares_m = self.from_m.min(FLARES_FROM_M);
        let steady_s = (self.from_m - flares_m) / speed;
        let touches_m_s = speed * TOUCHES_SHARE;
        let slope = self.slope.max(0.0);
        if seconds < steady_s {
            let left_m = self.from_m - speed * seconds;
            return Descent {
                along_m: -left_m,
                up_m: slope * (left_m - flares_m * 0.5),
                pitch_rad: -slope.atan(),
                speed_m_s: speed,
            };
        }
        let flares_s = flares_m / ((speed + touches_m_s) * 0.5);
        let since_s = seconds - steady_s;
        if since_s < flares_s {
            let slows_m_s2 = (speed - touches_m_s) / flares_s;
            let left_m = flares_m - speed * since_s + 0.5 * slows_m_s2 * since_s * since_s;
            let left_m = left_m.max(1e-9);
            let through = 1.0 - left_m / flares_m;
            return Descent {
                along_m: -left_m,
                up_m: slope * left_m * left_m / (2.0 * flares_m),
                pitch_rad: -slope.atan() * (1.0 - through) + FLARED_RAD * through,
                speed_m_s: speed - slows_m_s2 * since_s,
            };
        }
        let runs_m = runs_m.max(1.0);
        let brakes_m_s2 = touches_m_s * touches_m_s / (2.0 * runs_m);
        let since_s = (since_s - flares_s).min(touches_m_s / brakes_m_s2);
        let along_m = touches_m_s * since_s - 0.5 * brakes_m_s2 * since_s * since_s;
        let left = (1.0 - along_m / NOSE_DOWN_M.min(runs_m)).max(0.0);
        Descent {
            along_m,
            up_m: 0.0,
            pitch_rad: FLARED_RAD * left,
            speed_m_s: (touches_m_s - brakes_m_s2 * since_s).max(0.0),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_glides_in_without_a_leap_and_stands_where_it_should() {
        let rules = ForcedLandingRules::default();
        let mut was = rules.descent(0.0, 95.0);
        assert!((was.along_m + rules.from_m).abs() < 1e-9);
        assert!((100.0..140.0).contains(&was.up_m), "{was:?}");
        for tick in 1..6_000 {
            let now = rules.descent(f64::from(tick) / 60.0, 95.0);
            let went_m = now.along_m - was.along_m;
            assert!((0.0..0.6).contains(&went_m), "{went_m} at {tick}");
            assert!((was.up_m - now.up_m).abs() < 0.1, "{now:?} after {was:?}");
            assert!((was.pitch_rad - now.pitch_rad).abs() < 0.01, "{now:?}");
            assert!(now.up_m >= 0.0);
            was = now;
        }
        assert!(was.is_still(), "{was:?}");
        assert!((was.along_m - 95.0).abs() < 0.01, "{was:?}");
        let touches_s = rules.glides_for_s();
        assert!(!rules.descent(touches_s - 0.05, 95.0).is_down());
        assert!(rules.descent(touches_s + 0.05, 95.0).is_down());
    }
}
