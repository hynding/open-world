//! A small submersible.
//!
//! Two people in a pressure hull with electric thrusters: slow, steady,
//! and able to hang at any depth down to the one its hull is rated for.
//! It trims with ballast, so going down and coming up are gentle, and it
//! cannot be driven into the sea floor or below its rated depth.

use ow_math::DVec3;
use ow_rules::rule_struct;

/// The speed at which the rudder has its full effect, in metres per second.
const RUDDER_SPEED_M_S: f64 = 1.0;
/// How far under its floating height it still counts as at the surface,
/// in metres.
const SURFACED_WITHIN_M: f64 = 0.05;
/// How much of the turn rate the thrusters give at a standstill.
const THRUST_STEER_SHARE: f64 = 0.6;

rule_struct! {
    /// One submersible. The defaults are a two-seat tourist and survey craft.
    pub struct SubRules under "submersible" {
        /// Mass ready to dive, in kilograms.
        mass_kg: 2_800.0,
        /// Overall length in metres.
        length_m: 4.2,
        /// Overall width in metres.
        width_m: 2.2,
        /// Overall height in metres.
        height_m: 2.0,
        /// The thrusters' greatest push ahead, in newtons.
        thrust_n: 1_800.0,
        /// The share of that push available astern.
        astern_share: 0.7,
        /// The water's resistance going ahead, in newtons per (metre per
        /// second) squared.
        hull_drag_n_s2_per_m2: 620.0,
        /// How fast full helm turns it, in radians per second.
        turn_rate_rad_s: 0.35,
        /// The fastest it goes down or comes up, in metres per second.
        dive_m_s: 0.8,
        /// How quickly it takes up a new rate of going down or up, per second.
        trim_per_s: 0.7,
        /// How much of the hull stands out of the water at the surface,
        /// in metres.
        freeboard_m: 0.4,
        /// The depth the hull is rated for, in metres, measured to the
        /// middle of the hull. It goes no deeper.
        rated_depth_m: 300.0,
        /// How far above the sea floor the skids keep the hull, in metres.
        floor_clearance_m: 0.3,
    }
}

impl SubRules {
    /// A two-seat submersible, in real units.
    pub fn realistic() -> Self {
        Self::default()
    }

    /// Quicker in every direction.
    pub fn arcade() -> Self {
        Self {
            thrust_n: 9_000.0,
            turn_rate_rad_s: 0.9,
            dive_m_s: 3.0,
            trim_per_s: 2.0,
            ..Self::default()
        }
    }

    /// The speed it settles at with the thrusters full ahead, in metres
    /// per second.
    pub fn top_speed_m_s(&self) -> f64 {
        (self.thrust_n.max(0.0) / self.hull_drag_n_s2_per_m2.max(1e-6)).sqrt()
    }

    /// How deep the middle of the hull is when it floats at the surface,
    /// in metres.
    pub fn surfaced_depth_m(&self) -> f64 {
        (self.height_m * 0.5 - self.freeboard_m).max(0.0)
    }
}

/// What the pilot asks for.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct SubControls {
    /// Ahead (positive) or astern, -1 to 1.
    pub throttle: f64,
    /// Helm to starboard (positive, turning right) or port, -1 to 1.
    pub helm: f64,
    /// Down (positive) or up, -1 to 1.
    pub dive: f64,
}

/// A submersible in the water.
///
/// The frame is local, in metres: X east, Y up, Z south, so a heading of
/// zero points north along -Z.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Sub {
    /// Where the middle of the hull is, in metres.
    pub position: DVec3,
    /// The compass direction the bow points, in radians clockwise from north.
    pub heading_rad: f64,
    /// Speed ahead through the water, in metres per second; negative astern.
    pub speed_m_s: f64,
    /// Speed upward, in metres per second; negative going down.
    pub climb_m_s: f64,
    /// True when the skids are on the sea floor.
    pub on_bottom: bool,
    /// True when it floats at the surface, where its hatch can be opened.
    pub surfaced: bool,
}

impl Sub {
    /// A submersible lying still at a place.
    pub fn new(position: DVec3, heading_rad: f64) -> Self {
        Self {
            position,
            heading_rad,
            speed_m_s: 0.0,
            climb_m_s: 0.0,
            on_bottom: false,
            surfaced: true,
        }
    }

    /// How it is moving, in metres per second.
    pub fn velocity(&self) -> DVec3 {
        let (sin, cos) = self.heading_rad.sin_cos();
        DVec3::new(sin * self.speed_m_s, self.climb_m_s, -cos * self.speed_m_s)
    }

    /// Slows it to the part of its speed that does not run into something
    /// with this level unit normal: its thrusters push only ahead and
    /// astern.
    pub fn stop_against(&mut self, normal: DVec3) {
        let (sin, cos) = self.heading_rad.sin_cos();
        let into = (DVec3::new(sin, 0.0, -cos) * self.speed_m_s).dot(normal);
        if into < 0.0 {
            let square_on = DVec3::new(sin, 0.0, -cos).dot(normal);
            self.speed_m_s *= 1.0 - square_on * square_on;
        }
    }

    /// How deep the middle of the hull is under a surface at `surface_m`,
    /// in metres.
    pub fn depth_m(&self, surface_m: f64) -> f64 {
        surface_m - self.position.y
    }

    /// Advances it by `dt_seconds`.
    ///
    /// `surface_m` is the height of the water above it and `floor_m` the
    /// height of the sea floor under it, both in metres. It comes no
    /// higher than floating, and goes no lower than its skids on the
    /// floor or its rated depth. Where the water is too shallow to float
    /// in, it sits on the bottom.
    pub fn step(
        &mut self,
        dt_seconds: f64,
        rules: &SubRules,
        controls: &SubControls,
        surface_m: f64,
        floor_m: f64,
    ) {
        if !dt_seconds.is_finite() || dt_seconds <= 0.0 {
            return;
        }
        let clean = |v: f64| {
            if v.is_finite() {
                v.clamp(-1.0, 1.0)
            } else {
                0.0
            }
        };
        let (throttle, helm, dive) = (
            clean(controls.throttle),
            clean(controls.helm),
            clean(controls.dive),
        );
        let mass = rules.mass_kg.max(1.0);
        let highest = surface_m - rules.surfaced_depth_m();
        let lowest_by_floor = floor_m + rules.floor_clearance_m.max(0.0) + rules.height_m * 0.5;
        let lowest_by_hull = surface_m - rules.rated_depth_m.max(0.0);
        // Where the floor is higher than floating, it sits on the floor.
        let lowest = lowest_by_floor.max(lowest_by_hull);
        let highest = highest.max(lowest);
        let count = (dt_seconds * 60.0).ceil().clamp(1.0, 120.0);
        let dt = dt_seconds / count;
        for _ in 0..count as u32 {
            let push = if throttle >= 0.0 {
                throttle * rules.thrust_n
            } else {
                throttle * rules.thrust_n * rules.astern_share
            };
            let drag = rules.hull_drag_n_s2_per_m2 * self.speed_m_s * self.speed_m_s.abs();
            self.speed_m_s += (push - drag) / mass * dt;
            if self.on_bottom {
                // The skids drag on the floor.
                self.speed_m_s -= self.speed_m_s * (2.0 * dt).min(1.0);
            }

            let rudder = (self.speed_m_s / RUDDER_SPEED_M_S).clamp(-1.0, 1.0);
            let turn =
                helm * rules.turn_rate_rad_s * (rudder + THRUST_STEER_SHARE * (1.0 - rudder.abs()));
            self.heading_rad = ow_math::wrap_angle(self.heading_rad + turn * dt);

            let wanted = -dive * rules.dive_m_s.max(0.0);
            self.climb_m_s += (wanted - self.climb_m_s) * (rules.trim_per_s.max(0.0) * dt).min(1.0);

            let (sin, cos) = self.heading_rad.sin_cos();
            self.position.x += sin * self.speed_m_s * dt;
            self.position.z -= cos * self.speed_m_s * dt;
            self.position.y += self.climb_m_s * dt;
            if self.position.y >= highest {
                self.position.y = highest;
                self.climb_m_s = self.climb_m_s.min(0.0);
            }
            self.surfaced = self.position.y >= highest - SURFACED_WITHIN_M;
            self.on_bottom = false;
            if self.position.y <= lowest {
                self.position.y = lowest;
                self.climb_m_s = self.climb_m_s.max(0.0);
                self.on_bottom = lowest_by_floor >= lowest_by_hull;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DT: f64 = 1.0 / 60.0;

    fn run(sub: &mut Sub, rules: &SubRules, seconds: f64, controls: SubControls, floor_m: f64) {
        for _ in 0..(seconds / DT) as u32 {
            sub.step(DT, rules, &controls, 0.0, floor_m);
        }
    }

    #[test]
    fn it_floats_with_its_hatch_clear_and_dives_when_asked() {
        let rules = SubRules::realistic();
        let mut sub = Sub::new(DVec3::ZERO, 0.0);
        run(&mut sub, &rules, 5.0, SubControls::default(), -50.0);
        assert!(sub.surfaced);
        assert!((sub.depth_m(0.0) - 0.6).abs() < 1e-6, "{sub:?}");
        let down = SubControls {
            dive: 1.0,
            ..SubControls::default()
        };
        run(&mut sub, &rules, 20.0, down, -50.0);
        assert!(!sub.surfaced);
        // Twenty seconds at up to 0.8 m/s, with a moment to get going.
        assert!(
            sub.depth_m(0.0) > 13.0 && sub.depth_m(0.0) < 16.7,
            "{sub:?}"
        );
        // Hands off, it stops going down and hangs there.
        run(&mut sub, &rules, 10.0, SubControls::default(), -50.0);
        let hung = sub.depth_m(0.0);
        run(&mut sub, &rules, 10.0, SubControls::default(), -50.0);
        assert!((sub.depth_m(0.0) - hung).abs() < 0.01, "{sub:?}");
    }

    #[test]
    fn it_settles_on_the_floor_and_comes_up_again() {
        let rules = SubRules::realistic();
        let mut sub = Sub::new(DVec3::ZERO, 0.0);
        let down = SubControls {
            dive: 1.0,
            ..SubControls::default()
        };
        run(&mut sub, &rules, 30.0, down, -12.0);
        assert!(sub.on_bottom);
        // Its middle is a clearance and half its height above the floor.
        assert!(
            (sub.position.y - (-12.0 + 0.3 + 1.0)).abs() < 1e-9,
            "{sub:?}"
        );
        let up = SubControls {
            dive: -1.0,
            ..SubControls::default()
        };
        run(&mut sub, &rules, 30.0, up, -12.0);
        assert!(sub.surfaced && !sub.on_bottom, "{sub:?}");
    }

    #[test]
    fn it_goes_no_deeper_than_its_hull_is_rated_for() {
        let rules = SubRules {
            rated_depth_m: 20.0,
            ..SubRules::realistic()
        };
        let mut sub = Sub::new(DVec3::ZERO, 0.0);
        let down = SubControls {
            dive: 1.0,
            ..SubControls::default()
        };
        run(&mut sub, &rules, 60.0, down, -500.0);
        assert!((sub.depth_m(0.0) - 20.0).abs() < 1e-9, "{sub:?}");
        assert!(!sub.on_bottom, "it is hanging, not sitting");
    }

    #[test]
    fn it_is_slow_and_turns_on_the_spot() {
        let rules = SubRules::realistic();
        let top = rules.top_speed_m_s();
        assert!((1.5..2.0).contains(&top), "{top}");
        let mut sub = Sub::new(DVec3::ZERO, 0.0);
        let ahead = SubControls {
            throttle: 1.0,
            ..SubControls::default()
        };
        run(&mut sub, &rules, 30.0, ahead, -50.0);
        assert!((sub.speed_m_s - top).abs() < 0.05, "{sub:?}");
        assert!(
            sub.position.z < -35.0 && sub.position.x.abs() < 1e-6,
            "{sub:?}"
        );
        let mut still = Sub::new(DVec3::ZERO, 0.0);
        let turn = SubControls {
            helm: 1.0,
            ..SubControls::default()
        };
        run(&mut still, &rules, 5.0, turn, -50.0);
        assert!(still.heading_rad > 0.8, "{still:?}");
        assert!(still.position.length() < 0.7, "{still:?}");
    }

    #[test]
    fn in_water_too_shallow_to_float_it_sits_on_the_bottom() {
        let rules = SubRules::realistic();
        let mut sub = Sub::new(DVec3::ZERO, 0.0);
        run(&mut sub, &rules, 1.0, SubControls::default(), -0.5);
        assert!(sub.on_bottom);
        assert!((sub.position.y - 0.8).abs() < 1e-9, "{sub:?}");
    }
}
