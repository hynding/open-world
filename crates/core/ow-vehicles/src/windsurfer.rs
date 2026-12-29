//! A windsurfing board: a sail held up in the hands of whoever stands on the
//! board, who hangs from it against the wind. It is slow until there is wind
//! enough to lift the board onto the top of the water, and quick from then on.

use crate::sail::{Dinghy, DinghyControls, DinghyRules, boom_rad};
use ow_math::DVec3;
use ow_rules::rule_struct;

rule_struct! {
    /// One windsurfing board. The defaults are a board for a breeze, with a large sail and
    /// one person on it.
    pub struct WindsurferRules under "windsurfer" {
        /// Mass with whoever stands on it and the sail, in kilograms.
        mass_kg: 95.0,
        /// Overall length in metres.
        length_m: 2.45,
        /// Overall width in metres.
        width_m: 0.64,
        /// Height from its underside to where one stands, in metres.
        height_m: 0.12,
        /// How deep it sits in the water, in metres.
        draught_m: 0.05,
        /// The area of the sail, in square metres.
        sail_m2: 8.0,
        /// The height of the mast, in metres.
        mast_m: 4.5,
        /// The water's resistance to the board while it lies in the water, in
        /// newtons per (metre per second) squared.
        hull_drag_n_s2_per_m2: 22.0,
        /// The same once it skims over the water.
        skimming_drag_n_s2_per_m2: 2.4,
        /// The speed at which it is half way out of the water, in metres per
        /// second.
        skims_from_m_s: 2.8,
        /// How hard the fin holds against sliding sideways, in newtons per
        /// (metre per second) squared, the one speed being that ahead and the
        /// other sideways.
        fin_n_s2_per_m2: 700.0,
        /// How far the middle of the sail is over the board, in metres.
        sail_up_m: 1.7,
        /// The most somebody who hangs from the sail can hold against, in
        /// newton metres. The sail is eased beyond it.
        holds_nm: 760.0,
        /// How far the board tips when they hold as hard as they can, in
        /// radians.
        tips_most_rad: 0.07,
        /// How fast it turns at speed, in radians per second.
        turn_rate_rad_s: 1.0,
        /// How fast it is turned by leaning the sail when it lies still, in
        /// radians per second.
        still_turn_rad_s: 0.45,
        /// Whether there is one beside the boat: 1 for yes, 0 for no.
        present: 1.0,
    }
}

impl WindsurferRules {
    /// A board with a large sail, in real units.
    pub fn realistic() -> Self {
        Self::default()
    }

    /// Quicker to skim, and easier to hold and to turn.
    pub fn arcade() -> Self {
        Self {
            hull_drag_n_s2_per_m2: 9.0,
            holds_nm: 1_500.0,
            turn_rate_rad_s: 1.6,
            still_turn_rad_s: 0.9,
            ..Self::default()
        }
    }

    /// The board as the rules of a dinghy that goes at `speed_m_s`.
    fn sailed_at(&self, speed_m_s: f64) -> DinghyRules {
        let fast = speed_m_s.max(0.0) / self.skims_from_m_s.max(0.1);
        // The bow wave holds it back until it is over it.
        let in_water = 1.0 / (1.0 + fast.powi(4));
        let skims = self.skimming_drag_n_s2_per_m2;
        DinghyRules {
            mass_kg: self.mass_kg,
            length_m: self.length_m,
            width_m: self.width_m,
            height_m: self.height_m,
            draught_m: self.draught_m,
            sail_m2: self.sail_m2,
            mast_m: self.mast_m,
            hull_drag_n_s2_per_m2: skims + (self.hull_drag_n_s2_per_m2 - skims) * in_water,
            board_n_s2_per_m2: self.fin_n_s2_per_m2,
            heeling_arm_m: self.sail_up_m,
            righting_nm: self.holds_nm,
            heel_rad: self.tips_most_rad,
            turn_rate_rad_s: self.turn_rate_rad_s,
            sculled_rad_s: self.still_turn_rad_s,
            present: self.present,
        }
    }
}

/// A windsurfing board on the water. Its frame is that of a
/// [`Boat`](crate::Boat).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Windsurfer {
    /// The board, which goes by its sail as a dinghy does.
    pub board: Dinghy,
    /// How far the boom is let out, in radians, to starboard positive.
    pub boom_rad: f64,
}

impl Windsurfer {
    /// One lying still at a place, in metres, with its nose at a compass
    /// heading in radians.
    pub fn new(position: DVec3, heading_rad: f64) -> Self {
        Self {
            board: Dinghy::new(position, heading_rad),
            boom_rad: boom_rad(0.0),
        }
    }

    /// Advances it by `dt_seconds` in a `wind`, in metres per second, with
    /// the water's surface and depth in metres as for [`Dinghy::step`].
    pub fn step(
        &mut self,
        dt_seconds: f64,
        rules: &WindsurferRules,
        controls: &DinghyControls,
        wind: DVec3,
        surface_m: f64,
        depth_m: f64,
    ) {
        let sailed = rules.sailed_at(self.board.hull.speed_m_s);
        self.board
            .step(dt_seconds, &sailed, controls, wind, surface_m, depth_m);
        if wind.x.hypot(wind.z) > 1e-3 {
            let from_rad = (-wind.x).atan2(wind.z);
            self.boom_rad = boom_rad(from_rad - self.board.hull.heading_rad);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DT: f64 = 1.0 / 60.0;

    /// Half a minute on a heading, from rest, in a wind from the north.
    fn sailed(rules: &WindsurferRules, heading_deg: f64, wind_m_s: f64, sheet: f64) -> Windsurfer {
        let mut board = Windsurfer::new(DVec3::ZERO, heading_deg.to_radians());
        let controls = DinghyControls { sheet, helm: 0.0 };
        let wind = DVec3::new(0.0, 0.0, wind_m_s);
        for _ in 0..(30.0 / DT) as u32 {
            board.step(DT, rules, &controls, wind, 0.0, 20.0);
        }
        board
    }

    fn speed(heading_deg: f64, wind_m_s: f64) -> f64 {
        let rules = WindsurferRules::realistic();
        sailed(&rules, heading_deg, wind_m_s, 1.0)
            .board
            .hull
            .speed_m_s
    }

    #[test]
    fn it_ploughs_in_a_light_wind_and_skims_in_a_fresh_one() {
        let (light, fresh) = (speed(100.0, 3.5), speed(100.0, 9.0));
        assert!((1.0..2.6).contains(&light), "{light}");
        assert!((6.0..13.0).contains(&fresh), "{fresh}");
        // Faster for the wind there is as well.
        assert!(fresh / 9.0 > light / 3.5 * 1.3, "{light} and {fresh}");
    }

    #[test]
    fn it_makes_no_way_into_the_wind_and_gains_ground_close_to_it() {
        assert!(speed(0.0, 9.0) < 0.0);
        let rules = WindsurferRules::realistic();
        let close = sailed(&rules, 55.0, 9.0, 1.0);
        assert!(close.board.hull.position.z < -30.0, "{close:?}");
        // The wind is on its left, so the boom is out to the right.
        assert!(close.boom_rad > 0.1, "{close:?}");
        assert!(sailed(&rules, 305.0, 9.0, 1.0).boom_rad < -0.1);
    }

    #[test]
    fn it_stays_all_but_flat_and_lies_still_with_the_sail_let_go() {
        let rules = WindsurferRules::realistic();
        let strong = sailed(&rules, 90.0, 14.0, 1.0);
        assert!(strong.board.heel_rad.abs() <= rules.tips_most_rad + 1e-9);
        let loose = sailed(&rules, 90.0, 9.0, 0.0);
        assert!(loose.board.hull.speed_m_s.abs() < 0.8, "{loose:?}");
        assert_eq!(sailed(&rules, 90.0, 0.0, 1.0).boom_rad, boom_rad(0.0));
    }

    #[test]
    fn it_is_easier_with_the_arcade_rules_and_bad_numbers_do_not_break_it() {
        let easy = sailed(&WindsurferRules::arcade(), 100.0, 6.0, 1.0);
        assert!(easy.board.hull.speed_m_s > speed(100.0, 6.0));
        let mut board = Windsurfer::new(DVec3::ZERO, 0.0);
        let controls = DinghyControls {
            sheet: f64::NAN,
            helm: f64::INFINITY,
        };
        let rules = WindsurferRules::realistic();
        board.step(DT, &rules, &controls, DVec3::ZERO, 0.0, 10.0);
        board.step(f64::NAN, &rules, &controls, DVec3::ZERO, 0.0, 10.0);
        assert!(board.board.hull.position.is_finite() && board.boom_rad.is_finite());
    }
}
