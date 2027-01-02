//! A paddleboard: a long board somebody stands on and moves with a paddle.

use crate::boat::{Boat, BoatControls, BoatRules};
use ow_math::DVec3;
use ow_rules::rule_struct;

/// How much of a stroke the blade is in the water.
const IN_WATER_SHARE: f64 = 0.55;
/// How quickly the board tips after a sideways push and back, per second.
const TIPS_PER_S: f64 = 3.0;

/// The speed at which its wave holds it back as much as the water along its hull, in metres
/// per second.
const WAVE_SHARE_M_S: f64 = 0.4;

rule_struct! {
    /// One paddleboard. The defaults are a touring board with one person on it.
    pub struct PaddleboardRules under "paddleboard" {
        /// Mass with whoever stands on it, in kilograms.
        mass_kg: 92.0,
        /// Overall length in metres.
        length_m: 3.4,
        /// Overall width in metres.
        width_m: 0.8,
        /// Height from its underside to where one stands, in metres.
        height_m: 0.15,
        /// How deep it sits in the water, in metres.
        draught_m: 0.07,
        /// The mean push of steady strokes, in newtons.
        push_n: 51.0,
        /// The share of that push there is going backwards.
        astern_share: 0.6,
        /// How many strokes are made in a second.
        strokes_per_s: 0.8,
        /// The water's resistance going ahead, in newtons per (metre per
        /// second) squared.
        hull_drag_n_s2_per_m2: 14.0,
        /// How quickly sideways drift dies away, per second.
        keel_grip_per_s: 1.6,
        /// How fast wide strokes on one side turn it, in radians per second.
        turn_rate_rad_s: 0.7,
        /// How far it tips in the tightest turn, in radians.
        tips_most_rad: 0.09,
        /// Whether there is one beside the boat: 1 for yes, 0 for no.
        present: 1.0,
    }
}

impl PaddleboardRules {
    /// A touring board, in real units.
    pub fn realistic() -> Self {
        Self::default()
    }

    /// Faster, for less work.
    pub fn arcade() -> Self {
        Self {
            push_n: 170.0,
            turn_rate_rad_s: 1.2,
            ..Self::default()
        }
    }

    /// The board as a boat's rules. Strokes turn it, and not a rudder.
    fn hull(&self) -> BoatRules {
        BoatRules {
            mass_kg: self.mass_kg,
            length_m: self.length_m,
            width_m: self.width_m,
            height_m: self.height_m,
            draught_m: self.draught_m,
            thrust_n: 1.0,
            astern_share: 1.0,
            hull_drag_n_s2_per_m2: self.hull_drag_n_s2_per_m2,
            keel_grip_per_s: self.keel_grip_per_s,
            turn_rate_rad_s: 0.0,
            // Narrow as it is, it pushes next to no wave.
            wave_drag_n_s_per_m: self.hull_drag_n_s2_per_m2 * WAVE_SHARE_M_S,
            leans_rad: 0.0,
            ..BoatRules::default()
        }
    }
}

/// A paddleboard on the water.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Paddleboard {
    /// The board, which floats and glides as a boat's hull does.
    pub hull: Boat,
    /// How far through a stroke whoever is on it is, from 0 to 1. The blade
    /// goes in at 0.
    pub stroke: f64,
    /// How far it tips to starboard, in radians.
    pub tips_rad: f64,
}

impl Paddleboard {
    /// One lying still at a place, in metres in the frame of a [`Boat`],
    /// with its nose at a compass heading in radians.
    pub fn new(position: DVec3, heading_rad: f64) -> Self {
        Self {
            hull: Boat::new(position, heading_rad),
            stroke: 0.0,
            tips_rad: 0.0,
        }
    }

    /// How hard the blade pulls now, as a multiple of its mean over a stroke.
    fn pull(&self) -> f64 {
        let through = self.stroke / IN_WATER_SHARE;
        if through >= 1.0 {
            return 0.0;
        }
        let wave = (through * std::f64::consts::PI).sin();
        // The mean of that square is a half, for as long as the blade is in.
        wave * wave * 2.0 / IN_WATER_SHARE
    }

    /// Advances it by `dt_seconds`, with the water's surface and depth as for
    /// [`Boat::step`]. The throttle is strokes ahead or backwards, and the
    /// helm wide strokes that turn it, on the spot as well.
    pub fn step(
        &mut self,
        dt_seconds: f64,
        rules: &PaddleboardRules,
        controls: &BoatControls,
        surface_m: f64,
        depth_m: f64,
    ) {
        if !dt_seconds.is_finite() || dt_seconds <= 0.0 {
            return;
        }
        let clean = |asked: f64| {
            if asked.is_finite() {
                asked.clamp(-1.0, 1.0)
            } else {
                0.0
            }
        };
        let (ahead, aside) = (clean(controls.throttle), clean(controls.helm));
        let effort = ahead.abs().max(aside.abs());
        let pull = if effort > 0.0 { self.pull() } else { 0.0 };
        // A stroke that is begun is finished.
        if effort > 0.0 || self.stroke > 0.0 {
            let on = self.stroke + rules.strokes_per_s.max(0.0) * dt_seconds;
            self.stroke = if effort > 0.0 || on < 1.0 {
                on.rem_euclid(1.0)
            } else {
                0.0
            };
        }
        let astern = if ahead < 0.0 { rules.astern_share } else { 1.0 };
        let hull = BoatRules {
            thrust_n: rules.push_n.max(0.0) * pull * astern,
            ..rules.hull()
        };
        let pushed = BoatControls {
            throttle: ahead,
            helm: 0.0,
            trim: 0.0,
        };
        let turn = aside * rules.turn_rate_rad_s * pull;
        if !self.hull.aground {
            self.hull.heading_rad = ow_math::wrap_angle(self.hull.heading_rad + turn * dt_seconds);
        }
        self.hull
            .step(dt_seconds, &hull, &pushed, surface_m, depth_m);
        let tips = aside * rules.tips_most_rad;
        self.tips_rad += (tips - self.tips_rad) * (TIPS_PER_S * dt_seconds).min(1.0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DT: f64 = 1.0 / 60.0;

    fn paddle(board: &mut Paddleboard, seconds: f64, throttle: f64, helm: f64) {
        let controls = BoatControls {
            throttle,
            helm,
            trim: 0.0,
        };
        for _ in 0..(seconds / DT).round() as u32 {
            board.step(DT, &PaddleboardRules::realistic(), &controls, 0.0, 10.0);
        }
    }

    #[test]
    fn it_goes_at_a_walk_in_surges() {
        let mut board = Paddleboard::new(DVec3::ZERO, 0.0);
        paddle(&mut board, 20.0, 1.0, 0.0);
        let mut speeds = Vec::new();
        for _ in 0..75 {
            paddle(&mut board, DT, 1.0, 0.0);
            speeds.push(board.hull.speed_m_s);
        }
        let most = speeds.iter().copied().fold(f64::MIN, f64::max);
        let least = speeds.iter().copied().fold(f64::MAX, f64::min);
        assert!((1.4..1.7).contains(&least) && (1.7..2.1).contains(&most));
        assert!(most - least > 0.15, "{least} to {most}");
        assert!(board.hull.position.z < -25.0, "{board:?}");
    }

    #[test]
    fn it_turns_on_the_spot_and_glides_on() {
        let mut board = Paddleboard::new(DVec3::ZERO, 0.0);
        paddle(&mut board, 2.5, 0.0, 1.0);
        assert!((board.hull.heading_rad - 1.75).abs() < 0.2, "{board:?}");
        assert!(board.hull.speed_m_s.abs() < 0.01 && board.tips_rad > 0.05);
        paddle(&mut board, 10.0, 1.0, 0.0);
        let speed_m_s = board.hull.speed_m_s;
        paddle(&mut board, 2.0, 0.0, 0.0);
        assert!(board.hull.speed_m_s > speed_m_s * 0.5 && board.hull.speed_m_s < speed_m_s);
        // The last stroke was finished, and no other begun.
        assert_eq!(board.stroke, 0.0);
        paddle(&mut board, 15.0, -1.0, 0.0);
        assert!((-1.7..-1.0).contains(&board.hull.speed_m_s), "{board:?}");
    }

    #[test]
    fn it_runs_aground_and_bad_numbers_do_not_break_it() {
        let mut board = Paddleboard::new(DVec3::ZERO, 0.0);
        paddle(&mut board, 10.0, 1.0, 0.0);
        let rules = PaddleboardRules::realistic();
        let ahead = BoatControls {
            throttle: 1.0,
            helm: 0.0,
            trim: 0.0,
        };
        for _ in 0..60 {
            board.step(DT, &rules, &ahead, 0.0, 0.03);
        }
        assert!(board.hull.aground && board.hull.speed_m_s <= 0.0);
        let bad = BoatControls {
            throttle: f64::NAN,
            helm: f64::INFINITY,
            trim: 0.0,
        };
        board.step(DT, &rules, &bad, 0.0, 10.0);
        board.step(f64::NAN, &rules, &bad, 0.0, 10.0);
        assert!(board.hull.position.is_finite() && board.tips_rad.is_finite());
    }
}
