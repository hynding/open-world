//! A jet ski: a small planing hull driven and steered by a jet of water.

use crate::boat::{Boat, BoatControls, BoatRules};
use ow_math::DVec3;
use ow_rules::rule_struct;

/// The acceleration of gravity, in metres per second squared.
const GRAVITY_M_S2: f64 = 9.81;
/// How quickly it leans over and back up, per second.
const LEANS_PER_S: f64 = 4.0;

/// The share of its hardest turn that the hull alone is good for, with the jet off.
const HULL_TURNS: f64 = 0.4;

rule_struct! {
    /// One jet ski. The defaults are a three seat runabout.
    pub struct JetSkiRules under "jet_ski" {
        /// Mass with a rider and fuel, in kilograms.
        mass_kg: 450.0,
        /// Overall length in metres.
        length_m: 3.3,
        /// Overall width in metres.
        width_m: 1.2,
        /// Height from keel to the saddle, in metres.
        height_m: 0.95,
        /// How deep the hull sits in the water, in metres.
        draught_m: 0.3,
        /// The jet's greatest push, in newtons.
        thrust_n: 3_600.0,
        /// The share of that push there is astern.
        astern_share: 0.25,
        /// The water's resistance going ahead, in newtons per (metre per
        /// second) squared.
        hull_drag_n_s2_per_m2: 5.2,
        /// How quickly sideways drift dies away, per second.
        keel_grip_per_s: 2.2,
        /// How fast full bars turn it with the jet full on, in radians per
        /// second.
        turn_rate_rad_s: 1.3,
        /// How much of that is left with the jet off, when only the hull
        /// turns it.
        coasting_share: 0.2,
        /// How hard its hull holds it in a turn, in times its weight.
        turns_g: 1.05,
        /// How quickly it takes up a turn and comes out of it, per second.
        turns_in_per_s: 5.0,
        /// What the wave it pushes before it holds it back with until it planes, in newtons per
        /// metre per second.
        wave_drag_n_s_per_m: 65.0,
        /// How far it leans into the tightest turn, in radians.
        lean_most_rad: 0.45,
        /// Whether there is one beside the boat: 1 for yes, 0 for no.
        present: 1.0,
    }
}

impl JetSkiRules {
    /// A three seat runabout, in real units.
    pub fn realistic() -> Self {
        Self::default()
    }

    /// Quicker off the mark and round the bends.
    pub fn arcade() -> Self {
        Self {
            thrust_n: 6_000.0,
            turn_rate_rad_s: 1.9,
            coasting_share: 0.4,
            ..Self::default()
        }
    }

    /// The hull as a boat's rules.
    fn hull(&self) -> BoatRules {
        BoatRules {
            mass_kg: self.mass_kg,
            length_m: self.length_m,
            width_m: self.width_m,
            height_m: self.height_m,
            draught_m: self.draught_m,
            thrust_n: self.thrust_n,
            astern_share: self.astern_share,
            hull_drag_n_s2_per_m2: self.hull_drag_n_s2_per_m2,
            keel_grip_per_s: self.keel_grip_per_s,
            turn_rate_rad_s: self.turn_rate_rad_s,
            turns_g: self.turns_g,
            turns_in_per_s: self.turns_in_per_s,
            wave_drag_n_s_per_m: self.wave_drag_n_s_per_m,
            // Its rider leans it over, and that is reckoned here.
            leans_rad: 0.0,
            ..BoatRules::default()
        }
    }
}

/// A jet ski on the water.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct JetSki {
    /// Its hull, which floats and slides as a boat's does.
    pub hull: Boat,
    /// How far it leans to starboard, in radians.
    pub lean_rad: f64,
}

impl JetSki {
    /// One lying still at a place, in metres in the frame of a [`Boat`],
    /// with its bow at a compass heading in radians.
    pub fn new(position: DVec3, heading_rad: f64) -> Self {
        Self {
            hull: Boat::new(position, heading_rad),
            lean_rad: 0.0,
        }
    }

    /// What its engine gives now under these controls, in watts.
    pub fn power_w(&self, controls: &BoatControls, rules: &JetSkiRules) -> f64 {
        self.hull.power_w(controls, &rules.hull())
    }

    /// Advances it by `dt_seconds`, with the water's surface and depth as for
    /// [`Boat::step`]. The jet is all that steers it: with the throttle let
    /// go it goes nearly straight on.
    pub fn step(
        &mut self,
        dt_seconds: f64,
        rules: &JetSkiRules,
        controls: &BoatControls,
        surface_m: f64,
        depth_m: f64,
    ) {
        if !dt_seconds.is_finite() || dt_seconds <= 0.0 {
            return;
        }
        let jet = if controls.throttle.is_finite() {
            controls.throttle.abs().min(1.0)
        } else {
            0.0
        };
        let coasting = rules.coasting_share.clamp(0.0, 1.0);
        let steered = BoatControls {
            helm: controls.helm * (coasting + (1.0 - coasting) * jet),
            ..*controls
        };
        let before = self.hull.heading_rad;
        let hull = BoatRules {
            turns_g: rules.turns_g * (HULL_TURNS + (1.0 - HULL_TURNS) * jet),
            ..rules.hull()
        };
        self.hull
            .step(dt_seconds, &hull, &steered, surface_m, depth_m);
        let turned = ow_math::wrap_angle(self.hull.heading_rad - before) / dt_seconds;
        // As far over as holds a rider in the saddle.
        let most = rules.lean_most_rad.max(0.0);
        let lean = (turned * self.hull.speed_m_s / GRAVITY_M_S2)
            .atan()
            .clamp(-most, most);
        self.lean_rad += (lean - self.lean_rad) * (LEANS_PER_S * dt_seconds).min(1.0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DT: f64 = 1.0 / 60.0;

    fn ride(ski: &mut JetSki, seconds: f64, throttle: f64, helm: f64) {
        let controls = BoatControls {
            throttle,
            helm,
            trim: 0.0,
        };
        for _ in 0..(seconds / DT) as u32 {
            ski.step(DT, &JetSkiRules::realistic(), &controls, 0.0, 10.0);
        }
    }

    #[test]
    fn it_reaches_a_jet_skis_speed_within_seconds() {
        let mut ski = JetSki::new(DVec3::ZERO, 0.0);
        ride(&mut ski, 4.0, 1.0, 0.0);
        assert!(ski.hull.speed_m_s > 18.0, "{ski:?}");
        ride(&mut ski, 20.0, 1.0, 0.0);
        assert!((24.0..29.0).contains(&ski.hull.speed_m_s), "{ski:?}");
    }

    #[test]
    fn it_steers_by_its_jet_and_leans_into_the_turn() {
        let mut ski = JetSki::new(DVec3::ZERO, 0.0);
        ride(&mut ski, 5.0, 1.0, 0.0);
        let mut coasting = ski;
        ride(&mut ski, 1.0, 1.0, 1.0);
        ride(&mut coasting, 1.0, 0.0, 1.0);
        assert!((0.25..0.6).contains(&ski.hull.heading_rad), "{ski:?}");
        assert!(
            coasting.hull.heading_rad < ski.hull.heading_rad * 0.6,
            "{coasting:?}"
        );
        assert!(ski.lean_rad > 0.3 && ski.lean_rad <= 0.45, "{ski:?}");
        ride(&mut ski, 3.0, 0.5, 0.0);
        assert!(ski.lean_rad.abs() < 0.01, "{ski:?}");
    }

    #[test]
    fn bad_numbers_do_not_break_it() {
        let mut ski = JetSki::new(DVec3::ZERO, 0.0);
        let controls = BoatControls {
            throttle: f64::NAN,
            helm: f64::INFINITY,
            trim: 0.0,
        };
        ski.step(DT, &JetSkiRules::realistic(), &controls, 0.0, 10.0);
        ski.step(f64::NAN, &JetSkiRules::realistic(), &controls, 0.0, 10.0);
        assert!(ski.hull.position.is_finite() && ski.lean_rad.is_finite());
    }
}
