//! A kayak: a narrow hull somebody sits in and moves with a paddle that has two blades.

use crate::PaddleboardRules;
use ow_rules::rule_struct;

rule_struct! {
    /// One kayak. The defaults are a touring kayak for the sea with one person in it.
    pub struct KayakRules under "kayak" {
        /// Mass with whoever sits in it, in kilograms.
        mass_kg: 105.0,
        /// Overall length in metres.
        length_m: 4.4,
        /// Overall width in metres.
        width_m: 0.62,
        /// Height from its keel to its deck, in metres.
        height_m: 0.34,
        /// How deep it sits in the water, in metres.
        draught_m: 0.13,
        /// The mean push of steady strokes, in newtons.
        push_n: 60.0,
        /// The share of that push there is going backwards.
        astern_share: 0.6,
        /// How many strokes are made in a second, left and right counted apart.
        strokes_per_s: 1.2,
        /// The water's resistance going ahead, in newtons per (metre per
        /// second) squared.
        hull_drag_n_s2_per_m2: 8.0,
        /// How quickly sideways drift dies away, per second.
        keel_grip_per_s: 2.4,
        /// How fast wide strokes on one side turn it, in radians per second.
        turn_rate_rad_s: 0.8,
        /// How far it is leaned in the tightest turn, in radians.
        tips_most_rad: 0.12,
        /// Whether there is one by the boat: 1 for yes, 0 for no.
        present: 1.0,
    }
}

impl KayakRules {
    /// A touring kayak, in real units.
    pub fn realistic() -> Self {
        Self::default()
    }

    /// Faster, for less work.
    pub fn arcade() -> Self {
        Self {
            push_n: 200.0,
            turn_rate_rad_s: 1.3,
            ..Self::default()
        }
    }

    /// The kayak as something a [`crate::Paddleboard`] can move: both are paddled hulls.
    pub fn moving(&self) -> PaddleboardRules {
        PaddleboardRules {
            mass_kg: self.mass_kg,
            length_m: self.length_m,
            width_m: self.width_m,
            height_m: self.height_m,
            draught_m: self.draught_m,
            push_n: self.push_n,
            astern_share: self.astern_share,
            strokes_per_s: self.strokes_per_s,
            hull_drag_n_s2_per_m2: self.hull_drag_n_s2_per_m2,
            keel_grip_per_s: self.keel_grip_per_s,
            turn_rate_rad_s: self.turn_rate_rad_s,
            tips_most_rad: self.tips_most_rad,
            present: self.present,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{BoatControls, Paddleboard};
    use ow_math::DVec3;

    fn goes(rules: &PaddleboardRules) -> f64 {
        let mut hull = Paddleboard::new(DVec3::ZERO, 0.0);
        let ahead = BoatControls {
            throttle: 1.0,
            helm: 0.0,
            trim: 0.0,
        };
        for _ in 0..1_200 {
            hull.step(1.0 / 60.0, rules, &ahead, 0.0, 10.0);
        }
        hull.hull.speed_m_s
    }

    #[test]
    fn a_kayak_is_faster_than_a_paddleboard() {
        let kayak = goes(&KayakRules::realistic().moving());
        assert!((2.3..2.8).contains(&kayak), "{kayak}");
        assert!(kayak > goes(&PaddleboardRules::realistic()) + 0.5);
        assert!(goes(&KayakRules::arcade().moving()) > kayak + 1.0);
    }
}
