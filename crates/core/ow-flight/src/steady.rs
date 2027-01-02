//! A steady hand on the stick of an aeroplane, for whoever wants it.
//!
//! Keys press the stick all the way or not at all, and nobody feels in them how the wing takes
//! the air. So with the stick let go the aeroplane is kept in trim: it goes on the way it was
//! going, straight or in a turn, at any speed that its wing bears. A held stick leans it only
//! as far as it can well be turned, and it comes level by itself once the stick is let go. It
//! is kept from stalling, and close over the ground from coming down hard. All of it is done
//! with what its pilot could do themselves: the wing gives no more than it has.

use crate::wing::{Flyer, Wing};
use ow_math::DVec3;
use ow_rules::rule_struct;

rule_struct! {
    /// What the steady hand does.
    pub struct SteadyRules under "steady_hand" {
        /// 1 when whoever flies may have it, 0 when nobody does.
        allowed: 1.0,
        /// The furthest it leans an aeroplane over, in radians.
        banks_rad: 0.95,
        /// The same with the wheels at the ground, in radians.
        banks_low_rad: 0.25,
        /// How high over the ground it leans as far as anywhere, in metres.
        low_m: 30.0,
        /// How quickly the bank comes to what is asked for, per second.
        rolls_per_s: 2.2,
        /// The share of its greatest lift that the wing is kept under.
        lift_share: 0.88,
        /// Until which share of it the wing is trimmed by itself: one that is slower than that
        /// goes down.
        trim_share: 0.78,
        /// How much less lift it is kept under for each part of its greatest that the wing lacks
        /// beyond that share: too slow to fly on, it has to drop its nose in good time.
        slow_drops: 0.5,
        /// How fast an aeroplane comes down at most when its wheels touch the ground with the
        /// stick let go, in metres per second.
        sinks_m_s: 1.3,
        /// How much faster it may for each metre above that, in metres per second.
        sinks_more_per_s: 0.4,
        /// Lower than this, with the engines idling, it is let down and does not float along, in
        /// metres.
        settles_m: 18.0,
        /// How fast it is let down then, unless it is so low that this is too fast, in metres per
        /// second.
        settles_m_s: 2.6,
        /// How strongly it is held to that, in radians of the wing for each metre per second.
        flares_rad: 0.035,
    }
}

/// What the steady hand makes of the stick.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Steadied {
    /// The angle to the air that the nose is brought back to, in radians.
    pub(crate) trim_rad: f64,
    /// How far back the stick may be held, -1 to 1.
    pub(crate) pitch: f64,
    /// How fast it rolls, in radians per second.
    pub(crate) rolls_rad_s: f64,
}

impl SteadyRules {
    /// The angle to the air at which `wing` gives `lift` of its greatest lift coefficient.
    fn angle_at(wing: &Wing, lift: f64) -> f64 {
        (lift - wing.lift_at_zero) / wing.lift_slope_per_rad.max(1e-3)
    }

    /// What becomes of `pitch` and `roll`, -1 to 1, in an aeroplane whose wing meets air that
    /// presses on it with `pressure_n`, in newtons for a lift coefficient of 1, and has to
    /// carry `weight_n`. `clear_m` is how high it is over where its wheels touch the ground, and
    /// `idles` says whether its engines do no more than run.
    pub(crate) fn steady(
        &self,
        flyer: &Flyer,
        wing: &Wing,
        (pitch, roll): (f64, f64),
        (pressure_n, weight_n): (f64, f64),
        clear_m: f64,
        idles: bool,
    ) -> Steadied {
        let (_, top, _) = flyer.axes();
        // What holds the way it goes: in a turn the wing carries more than the weight.
        let level = flyer.velocity.normalize_or(DVec3::ZERO).y;
        let carried = (1.0 - level * level).sqrt() / top.y.max(0.5);
        let most = wing.max_lift.max(0.0);
        let needed = weight_n * carried / pressure_n.max(1.0);
        let mut trim_rad = Self::angle_at(wing, needed.min(most * self.trim_share));
        if pitch >= 0.0 {
            let settles = idles && pitch == 0.0 && clear_m < self.settles_m;
            let fastest = self.sinks_m_s + self.sinks_more_per_s * clear_m.max(0.0);
            let slowest = if settles {
                self.settles_m_s.min(fastest)
            } else {
                f64::NEG_INFINITY
            };
            let sinks = -flyer.velocity.y;
            trim_rad += (sinks - sinks.clamp(slowest, fastest)) * self.flares_rad;
        }
        let lacks = (needed / most.max(1e-3) - self.trim_share).clamp(0.0, 1.0);
        let highest = Self::angle_at(wing, most * (self.lift_share - self.slow_drops * lacks));
        trim_rad = trim_rad.min(highest);
        // Pulled back, the nose settles so much further up than where it is trimmed to.
        let per_pull = wing.pitch_rate_rad_s / wing.stability_per_s.max(1e-3);
        let pull = ((highest - trim_rad) / per_pull.max(1e-3)).clamp(0.0, 1.0);
        let share = (clear_m / self.low_m.max(1.0)).clamp(0.0, 1.0);
        let banks = self.banks_low_rad + (self.banks_rad - self.banks_low_rad) * share;
        let most_rad = banks.min(wing.max_bank_rad);
        let rolls = wing.roll_rate_rad_s;
        Steadied {
            trim_rad,
            pitch: pitch.min(pull),
            rolls_rad_s: ((roll * most_rad - flyer.bank_rad) * self.rolls_per_s)
                .clamp(-rolls, rolls),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{FlightControls, PlaneRules};
    use ow_nature::Aloft;

    const DT: f64 = 1.0 / 60.0;

    /// A light aeroplane at `height_m` that goes along at `speed_m_s` and sinks at `sinks_m_s`.
    fn aloft(height_m: f64, speed_m_s: f64, sinks_m_s: f64) -> Flyer {
        Flyer::new(
            DVec3::new(0.0, height_m, 0.0),
            DVec3::new(0.0, -sinks_m_s, -speed_m_s),
            0.0,
        )
    }

    /// Flies it on for so long over ground at a height of 0, and gives how fast its wheels met
    /// that.
    fn fly(flyer: &mut Flyer, controls: FlightControls, seconds: f64) -> Option<f64> {
        let wing = PlaneRules::realistic().wing();
        let air = Aloft::on_earth(DVec3::ZERO, 1.2);
        let mut touched = None;
        for _ in 0..(seconds / DT) as u32 {
            let report = flyer.step(DT, &wing, &controls, &air, Some(0.0));
            touched = touched.or(report.touchdown_m_s);
            assert!(!report.stalled, "{flyer:?}");
        }
        touched
    }

    fn held(pitch: f64, roll: f64, throttle: f64) -> FlightControls {
        FlightControls {
            pitch,
            roll,
            throttle,
            brake: 0.0,
            steady: Some(SteadyRules::default()),
        }
    }

    #[test]
    fn let_go_it_keeps_the_height_it_has() {
        let mut flyer = aloft(300.0, 45.0, 0.0);
        fly(&mut flyer, held(0.0, 0.0, 0.7), 20.0);
        let off_m = flyer.position.y - 300.0;
        assert!(off_m.abs() < 12.0, "{off_m} m");
    }

    #[test]
    fn a_held_stick_banks_it_so_far_and_it_levels_by_itself() {
        let rules = SteadyRules::default();
        let mut flyer = aloft(300.0, 45.0, 0.0);
        fly(&mut flyer, held(0.0, 1.0, 1.0), 6.0);
        assert!((flyer.bank_rad - rules.banks_rad).abs() < 0.05, "{flyer:?}");
        assert!(flyer.heading_rad > 0.5, "{flyer:?}");
        assert!((flyer.position.y - 300.0).abs() < 20.0, "{flyer:?}");
        fly(&mut flyer, held(0.0, 0.0, 1.0), 3.0);
        assert!(flyer.bank_rad.abs() < 0.03, "{flyer:?}");
        let mut low = aloft(5.0, 40.0, 0.0);
        fly(&mut low, held(0.0, 1.0, 1.0), 2.0);
        assert!(low.bank_rad < 0.45, "{low:?}");
    }

    #[test]
    fn a_stick_held_back_never_stalls_it() {
        let mut flyer = aloft(600.0, 40.0, 0.0);
        // The test flies on only while it does not stall.
        fly(&mut flyer, held(1.0, 0.0, 0.0), 25.0);
        assert!(flyer.velocity.length() > 15.0, "{flyer:?}");
    }

    #[test]
    fn with_the_engine_idling_it_is_let_down_softly_and_does_not_float_on() {
        for sinks_m_s in [1.0, 3.0, 5.0] {
            let mut flyer = aloft(25.0, 34.0, sinks_m_s);
            let touched = fly(&mut flyer, held(0.0, 0.0, 0.0), 20.0);
            let touched = touched.unwrap_or(f64::INFINITY);
            assert!((0.2..2.2).contains(&touched), "{touched} m/s");
        }
    }

    #[test]
    fn who_pushes_the_stick_still_dives() {
        let mut flyer = aloft(600.0, 45.0, 0.0);
        fly(&mut flyer, held(-1.0, 0.0, 0.5), 4.0);
        assert!(flyer.velocity.y < -12.0, "{flyer:?}");
    }

    #[test]
    fn near_the_ground_the_wing_carries_more() {
        let drops_m = |height_m| {
            let mut flyer = aloft(height_m, 32.0, 0.0);
            let hands_off = FlightControls {
                steady: None,
                ..held(0.0, 0.0, 0.0)
            };
            fly(&mut flyer, hands_off, 1.5);
            height_m - flyer.position.y
        };
        let (low, high) = (drops_m(3.0), drops_m(80.0));
        assert!(low < 0.9 * high, "{low} m, {high} m");
    }
}
