//! When a part of a bridge comes down, and how it gets there.
//!
//! The deck of a bridge lies on what the bridge stands on. A part of it from one support to the
//! next falls when the ground shakes hard enough or something large goes off by it. Short
//! parts that stay caught at one end become a ramp ([`FallsAs::Ramp`]), those that break in
//! the middle two ramps that meet on the ground, and all others lie flat in pieces.

use ow_rules::rule_struct;

/// The seconds of a day.
const DAY_S: f64 = 86_400.0;
/// How much faster the free end of a bar that is held at the other falls than it would alone.
const HELD_FALLS_FASTER: f64 = 1.5;
/// How much of how high the part is over the ground at most a free end has to fall for the part
/// to count as down, 0 to 1.
const FALLS_SHARE: f64 = 0.55;

rule_struct! {
    /// How bridges come down. Days are those of the world's own clock.
    pub struct BridgeRules under "bridge" {
        /// 1 lets parts of bridges fall; 0 has them stand whatever happens.
        enabled: 1.0,
        /// The ground speed at which half the parts fall in an earthquake, in metres per second.
        quake_half_m_s: 3.0,
        /// The pressure of a blast that brings a part down, in kilopascals.
        blast_kpa: 250.0,
        /// A part lower than this over what is under it holds, in metres.
        least_up_m: 1.8,
        /// How long one that is about to fall can be heard before it does, in seconds.
        gives_way_after_s: 1.6,
        /// Up to this long a part falls whole or in two, in metres. A longer one breaks into
        /// more pieces.
        whole_up_to_m: 32.0,
        /// How steep a part that stays caught at one end lies at the most, in radians.
        steepest_rad: 0.55,
        /// After how many days a part that is down has been put back. Negative for never.
        mended_days: 3.0,
        /// How far everyone must be from it for that, in metres.
        mended_beyond_m: 250.0,
    }
}

/// How a part of a bridge comes to lie.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FallsAs {
    /// In one piece that stays caught at one end, the first of its line or the other.
    Ramp {
        /// Whether it is the first that it stays caught at.
        first_holds: bool,
    },
    /// In two pieces, each caught at its own end of the part.
    Two,
    /// In so many pieces that fall all the way.
    Flat(u32),
}

impl BridgeRules {
    /// How long a part that is down stays so, in seconds of the world's clock, or `None` when
    /// it does for ever.
    pub fn lasts_s(&self) -> Option<f64> {
        (self.mended_days >= 0.0).then_some(self.mended_days * DAY_S)
    }

    /// How a part that is so long falls, in metres, when its deck is so high over what is under
    /// it at its first end, in the middle and at its last end. `lot` is a number from 0 to 1
    /// that settles at which end it is caught. `None` where it is too low to fall.
    pub fn falls_as(
        &self,
        long_m: f64,
        (first_m, middle_m, last_m): (f64, f64, f64),
        is_straight: bool,
        lot: f64,
    ) -> Option<FallsAs> {
        let most_m = first_m.max(middle_m).max(last_m);
        if self.enabled < 0.5 || long_m <= 0.0 || most_m.is_nan() || most_m < self.least_up_m {
            return None;
        }
        let lies_at = |drop_m: f64, over_m: f64| (drop_m / over_m).clamp(-1.0, 1.0).asin();
        let is_low_enough = |drop_m: f64, over_m: f64| {
            drop_m >= most_m * FALLS_SHARE && lies_at(drop_m, over_m) <= self.steepest_rad
        };
        let whole = is_straight && long_m <= self.whole_up_to_m;
        if whole {
            for first_holds in [lot < 0.5, lot >= 0.5] {
                let drop_m = if first_holds { last_m } else { first_m };
                if is_low_enough(drop_m, long_m) {
                    return Some(FallsAs::Ramp { first_holds });
                }
            }
        }
        if long_m <= self.whole_up_to_m && is_low_enough(middle_m, long_m * 0.5) {
            return Some(FallsAs::Two);
        }
        let piece_m = (self.whole_up_to_m * 0.5).max(4.0);
        Some(FallsAs::Flat(
            (long_m / piece_m).ceil().clamp(1.0, 64.0) as u32
        ))
    }
}

/// How far an end of a piece has come down after so many seconds when it can come down
/// `fall_m` metres, under a gravity in metres per second squared. One whose other end is held
/// swings down and is a little faster.
pub fn fallen_m(fall_m: f64, after_s: f64, gravity_m_s2: f64, is_held: bool) -> f64 {
    let faster = if is_held { HELD_FALLS_FASTER } else { 1.0 };
    let free_m = 0.5 * gravity_m_s2.max(0.1) * faster * after_s.max(0.0).powi(2);
    free_m.min(fall_m.max(0.0))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_part_falls_as_what_is_under_it_lets_it() {
        let rules = BridgeRules::default();
        let falls = |long_m, up, lot| rules.falls_as(long_m, up, true, lot);
        // Over level ground it is caught at either end.
        assert_eq!(
            falls(24.0, (6.0, 6.0, 6.0), 0.2),
            Some(FallsAs::Ramp { first_holds: true })
        );
        assert_eq!(
            falls(24.0, (6.0, 6.0, 6.0), 0.8),
            Some(FallsAs::Ramp { first_holds: false })
        );
        // From one bank of a cutting to the other it breaks in the middle.
        assert_eq!(falls(24.0, (0.5, 5.5, 0.4), 0.2), Some(FallsAs::Two));
        // Beside one bank the other end falls.
        assert_eq!(
            falls(24.0, (0.3, 4.0, 6.0), 0.8),
            Some(FallsAs::Ramp { first_holds: true })
        );
        // Too high for a ramp that could be walked up, and too long for one piece.
        assert_eq!(falls(24.0, (20.0, 20.0, 20.0), 0.2), Some(FallsAs::Flat(2)));
        assert_eq!(falls(60.0, (6.0, 6.0, 6.0), 0.2), Some(FallsAs::Flat(4)));
        assert_eq!(falls(24.0, (1.0, 1.2, 1.0), 0.2), None);
        let off = BridgeRules {
            enabled: 0.0,
            ..rules
        };
        assert_eq!(off.falls_as(24.0, (6.0, 6.0, 6.0), true, 0.2), None);
    }

    #[test]
    fn it_falls_faster_and_faster_and_no_farther_than_the_ground() {
        let at = |after_s| fallen_m(6.0, after_s, 9.81, false);
        assert_eq!(at(0.0), 0.0);
        assert!(at(0.5) - at(0.25) > at(0.25) * 2.0);
        assert!(fallen_m(6.0, 0.5, 9.81, true) > at(0.5));
        assert_eq!(at(3.0), 6.0);
        assert_eq!(fallen_m(-1.0, 3.0, 9.81, false), 0.0);
    }
}
