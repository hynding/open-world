//! An open parachute.

use crate::air::{GRAVITY_M_S2, ahead, control, substeps};
use ow_math::DVec3;
use ow_rules::rule_struct;

rule_struct! {
    /// A ram-air parachute and the person under it. The defaults are a
    /// docile sport canopy.
    pub struct CanopyRules under "parachute" {
        /// Mass of the person and gear, in kilograms.
        mass_kg: 90.0,
        /// The canopy's area in square metres.
        area_m2: 20.0,
        /// Lift coefficient with the brakes off.
        lift: 0.54,
        /// Drag coefficient with the brakes off, lines and person included.
        drag: 0.19,
        /// Lift coefficient added with the brakes fully on.
        brake_lift: 0.36,
        /// Drag coefficient added with the brakes fully on.
        brake_drag: 0.33,
        /// How fast full steering turns the canopy, in radians per second.
        turn_rate_rad_s: 1.0,
        /// How much faster a canopy sinks in a full turn, as a share.
        turn_sink: 0.6,
        /// How long the canopy takes to settle after opening or a change of
        /// brakes, in seconds.
        settle_s: 1.2,
    }
}

impl CanopyRules {
    /// A docile sport canopy, in real units.
    pub fn realistic() -> Self {
        Self::default()
    }

    /// Bigger, quicker to turn and to settle.
    pub fn arcade() -> Self {
        Self {
            area_m2: 28.0,
            turn_rate_rad_s: 2.2,
            turn_sink: 0.2,
            settle_s: 0.6,
            ..Self::default()
        }
    }

    /// The steady flight the canopy settles to in still air of a density:
    /// speed forward and speed downward, both in metres per second.
    pub fn glide(&self, brake: f64, density_kg_m3: f64) -> (f64, f64) {
        let brake = control(brake, 0.0, 1.0);
        let lift = (self.lift + brake * self.brake_lift).max(1e-3);
        let drag = (self.drag + brake * self.brake_drag).max(1e-3);
        // In a steady glide lift and drag together carry the weight.
        let both = lift.hypot(drag);
        let speed = (2.0 * self.mass_kg * GRAVITY_M_S2
            / (density_kg_m3.max(1e-6) * self.area_m2.max(1e-3) * both))
            .sqrt();
        (speed * lift / both, speed * drag / both)
    }
}

/// What the person under the canopy asks for.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct CanopyControls {
    /// Steer right (positive) or left, -1 to 1.
    pub steer: f64,
    /// Both brakes, 0 for off to 1 for fully on.
    pub brake: f64,
}

/// An open canopy with a person under it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Canopy {
    /// Where the person is, in metres.
    pub position: DVec3,
    /// How they are moving, in metres per second.
    pub velocity: DVec3,
    /// The compass direction the canopy flies, in radians clockwise from north.
    pub heading_rad: f64,
}

impl Canopy {
    /// A canopy opening over a person at a place, moving as they were.
    pub fn open(position: DVec3, velocity: DVec3, heading_rad: f64) -> Self {
        Self {
            position,
            velocity,
            heading_rad,
        }
    }

    /// Advances the flight by `dt_seconds` in air of the given density
    /// (kilograms per cubic metre) moving with `wind` (metres per second).
    pub fn step(
        &mut self,
        dt_seconds: f64,
        rules: &CanopyRules,
        controls: &CanopyControls,
        wind: DVec3,
        density_kg_m3: f64,
    ) {
        let (count, dt) = substeps(dt_seconds);
        let steer = control(controls.steer, -1.0, 1.0);
        let (forward, sink) = rules.glide(controls.brake, density_kg_m3);
        let sink = sink * (1.0 + rules.turn_sink.max(0.0) * steer.abs());
        let settle = rules.settle_s.max(1e-3);
        for _ in 0..count {
            self.heading_rad =
                ow_math::wrap_angle(self.heading_rad + steer * rules.turn_rate_rad_s * dt);
            let steady = ahead(self.heading_rad) * forward + DVec3::new(0.0, -sink, 0.0) + wind;
            self.velocity += (steady - self.velocity) * (1.0 - (-dt / settle).exp());
            self.position += self.velocity * dt;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_sport_canopy_glides_at_about_three_to_one() {
        let (forward, sink) = CanopyRules::realistic().glide(0.0, 1.2);
        assert!((10.0..13.0).contains(&forward), "{forward}");
        assert!((3.2..4.6).contains(&sink), "{sink}");
        let ratio = forward / sink;
        assert!((2.5..3.2).contains(&ratio), "{ratio}");
    }

    #[test]
    fn brakes_slow_the_canopy_down() {
        let rules = CanopyRules::realistic();
        let (forward, _) = rules.glide(0.0, 1.2);
        let (braked, braked_sink) = rules.glide(1.0, 1.2);
        assert!(braked < forward * 0.75, "{braked} against {forward}");
        assert!(braked_sink < 5.0, "{braked_sink}");
    }

    #[test]
    fn opening_takes_the_fall_out_within_seconds() {
        let rules = CanopyRules::realistic();
        let mut canopy = Canopy::open(
            DVec3::new(0.0, 1_000.0, 0.0),
            DVec3::new(0.0, -55.0, 0.0),
            0.0,
        );
        for _ in 0..(6 * 60) {
            canopy.step(
                1.0 / 60.0,
                &rules,
                &CanopyControls::default(),
                DVec3::ZERO,
                1.2,
            );
        }
        assert!(
            (-4.7..-3.2).contains(&canopy.velocity.y),
            "{:?}",
            canopy.velocity
        );
        // Flying north.
        assert!(canopy.velocity.z < -9.0, "{:?}", canopy.velocity);
        assert!(canopy.position.y > 850.0, "{:?}", canopy.position);
    }

    #[test]
    fn steering_right_turns_clockwise_and_sinks_faster() {
        let rules = CanopyRules::realistic();
        let mut canopy = Canopy::open(DVec3::ZERO, DVec3::ZERO, 0.0);
        let right = CanopyControls {
            steer: 1.0,
            brake: 0.0,
        };
        for _ in 0..90 {
            canopy.step(1.0 / 60.0, &rules, &right, DVec3::ZERO, 1.2);
        }
        assert!(
            (canopy.heading_rad - 1.5).abs() < 0.05,
            "{}",
            canopy.heading_rad
        );
        for _ in 0..600 {
            canopy.step(1.0 / 60.0, &rules, &right, DVec3::ZERO, 1.2);
        }
        let (_, straight_sink) = rules.glide(0.0, 1.2);
        assert!(
            -canopy.velocity.y > straight_sink * 1.4,
            "{:?}",
            canopy.velocity
        );
    }

    #[test]
    fn wind_drifts_the_canopy() {
        let rules = CanopyRules::realistic();
        let mut canopy = Canopy::open(DVec3::ZERO, DVec3::ZERO, 0.0);
        let wind = DVec3::new(6.0, 0.0, 0.0);
        for _ in 0..600 {
            canopy.step(1.0 / 60.0, &rules, &CanopyControls::default(), wind, 1.2);
        }
        assert!(
            (canopy.velocity.x - 6.0).abs() < 0.1,
            "{:?}",
            canopy.velocity
        );
    }
}
