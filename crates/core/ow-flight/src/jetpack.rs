//! A jetpack.

use crate::air::{ahead, control, right_of, substeps};
use ow_math::DVec3;
use ow_nature::Aloft;
use ow_rules::rule_struct;

rule_struct! {
    /// A jetpack and its pilot. The defaults are a small turbine pack.
    pub struct JetpackRules under "jetpack" {
        /// Mass of the pilot and the empty pack, in kilograms.
        dry_mass_kg: 125.0,
        /// Fuel carried when full, in kilograms.
        fuel_kg: 30.0,
        /// The greatest thrust, in newtons.
        thrust_n: 2_300.0,
        /// Fuel burnt for each newton of thrust each second, in kilograms.
        burn_kg_per_n_s: 0.000_045,
        /// How far the thrust can lean from straight up, in radians.
        max_tilt_rad: 0.42,
        /// The climb or descent the pilot can ask for, in metres per second.
        climb_speed_m_s: 6.0,
        /// How strongly the pack holds the height it is asked for, per second.
        hold_per_s: 2.5,
        /// Drag area of pilot and pack, in square metres.
        drag_area_m2: 0.7,
    }
}

impl JetpackRules {
    /// A small turbine pack, in real units: a few minutes of flight.
    pub fn realistic() -> Self {
        Self::default()
    }

    /// Stronger, and it barely sips fuel.
    pub fn arcade() -> Self {
        Self {
            thrust_n: 4_500.0,
            burn_kg_per_n_s: 0.000_002,
            max_tilt_rad: 0.7,
            climb_speed_m_s: 14.0,
            ..Self::default()
        }
    }
}

/// What the pilot asks for.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct JetpackControls {
    /// Lean forward (positive) or back along the heading, -1 to 1.
    pub forward: f64,
    /// Lean right (positive) or left of the heading, -1 to 1.
    pub right: f64,
    /// The compass direction "forward" means, in radians clockwise from north.
    pub heading_rad: f64,
    /// Climb (positive) or descend, -1 to 1. Zero holds the height.
    pub climb: f64,
}

/// A pilot flying a jetpack.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Jetpack {
    /// Where the pilot is, in metres.
    pub position: DVec3,
    /// How they are moving, in metres per second.
    pub velocity: DVec3,
    /// Fuel left, in kilograms.
    pub fuel_kg: f64,
    /// The thrust during the last step, in newtons.
    pub thrust_n: f64,
}

impl Jetpack {
    /// A pilot at a place, moving as given, with a full tank.
    pub fn new(position: DVec3, velocity: DVec3, rules: &JetpackRules) -> Self {
        Self {
            position,
            velocity,
            fuel_kg: rules.fuel_kg.max(0.0),
            thrust_n: 0.0,
        }
    }

    /// True while there is fuel to burn.
    pub fn has_fuel(&self) -> bool {
        self.fuel_kg > 0.0
    }

    /// Advances the flight by `dt_seconds` in the `air` around it.
    /// With the tank empty the pilot simply falls.
    pub fn step(
        &mut self,
        dt_seconds: f64,
        rules: &JetpackRules,
        controls: &JetpackControls,
        air: &Aloft,
    ) {
        let (count, dt) = substeps(dt_seconds);
        let heading = control(controls.heading_rad, -1e6, 1e6);
        let lean = ahead(heading) * control(controls.forward, -1.0, 1.0)
            + right_of(heading) * control(controls.right, -1.0, 1.0);
        let amount = lean.length().min(1.0);
        let tilt = rules.max_tilt_rad.clamp(0.0, 1.4) * amount;
        let toward = lean.normalize_or(DVec3::ZERO);
        let direction = DVec3::Y * tilt.cos() + toward * tilt.sin();
        let wanted_climb = control(controls.climb, -1.0, 1.0) * rules.climb_speed_m_s;
        for _ in 0..count {
            let mass = rules.dry_mass_kg.max(1.0) + self.fuel_kg;
            let through_air = self.velocity - air.wind;
            let drag = through_air
                * (-0.5 * air.density_kg_m3 * rules.drag_area_m2 * through_air.length() / mass);
            // Enough thrust to carry the weight and close the gap to the
            // climb asked for, as far as the engine allows.
            let up =
                air.gravity_m_s2 + (wanted_climb - self.velocity.y) * rules.hold_per_s - drag.y;
            let wanted = mass * up / direction.y.max(0.2);
            self.thrust_n = if self.has_fuel() {
                wanted.clamp(0.0, rules.thrust_n.max(0.0))
            } else {
                0.0
            };
            self.fuel_kg = (self.fuel_kg - self.thrust_n * rules.burn_kg_per_n_s * dt).max(0.0);
            let thrust = direction * (self.thrust_n / mass);
            self.velocity += (thrust + drag + air.pull()) * dt;
            self.position += self.velocity * dt;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fly(seconds: f64, controls: JetpackControls, rules: &JetpackRules) -> Jetpack {
        let mut pack = Jetpack::new(DVec3::new(0.0, 100.0, 0.0), DVec3::ZERO, rules);
        for _ in 0..(seconds * 60.0) as u32 {
            pack.step(
                1.0 / 60.0,
                rules,
                &controls,
                &Aloft::on_earth(DVec3::ZERO, 1.2),
            );
        }
        pack
    }

    #[test]
    fn hands_off_it_hovers() {
        let pack = fly(10.0, JetpackControls::default(), &JetpackRules::realistic());
        assert!(
            (pack.position.y - 100.0).abs() < 0.05,
            "{:?}",
            pack.position
        );
        assert!(pack.velocity.length() < 0.01, "{:?}", pack.velocity);
        assert!(pack.fuel_kg < 30.0);
    }

    #[test]
    fn it_climbs_and_descends_at_the_speed_asked_for() {
        let rules = JetpackRules::realistic();
        let up = fly(
            8.0,
            JetpackControls {
                climb: 1.0,
                ..JetpackControls::default()
            },
            &rules,
        );
        assert!((up.velocity.y - 6.0).abs() < 0.7, "{:?}", up.velocity);
        let down = fly(
            8.0,
            JetpackControls {
                climb: -1.0,
                ..JetpackControls::default()
            },
            &rules,
        );
        assert!((down.velocity.y + 6.0).abs() < 0.7, "{:?}", down.velocity);
    }

    #[test]
    fn leaning_east_flies_east_without_sinking() {
        let pack = fly(
            15.0,
            JetpackControls {
                forward: 1.0,
                heading_rad: std::f64::consts::FRAC_PI_2,
                ..JetpackControls::default()
            },
            &JetpackRules::realistic(),
        );
        assert!(pack.velocity.x > 15.0, "{:?}", pack.velocity);
        assert!(pack.velocity.z.abs() < 1e-6);
        assert!((pack.position.y - 100.0).abs() < 1.0, "{:?}", pack.position);
    }

    #[test]
    fn the_tank_lasts_minutes_and_then_the_pilot_falls() {
        let rules = JetpackRules::realistic();
        let mut pack = Jetpack::new(DVec3::new(0.0, 100.0, 0.0), DVec3::ZERO, &rules);
        let mut seconds = 0.0;
        while pack.has_fuel() && seconds < 3_600.0 {
            pack.step(
                0.1,
                &rules,
                &JetpackControls::default(),
                &Aloft::on_earth(DVec3::ZERO, 1.2),
            );
            seconds += 0.1;
        }
        assert!((240.0..900.0).contains(&seconds), "{seconds}");
        for _ in 0..30 {
            pack.step(
                0.1,
                &rules,
                &JetpackControls::default(),
                &Aloft::on_earth(DVec3::ZERO, 1.2),
            );
        }
        assert!(pack.velocity.y < -20.0, "{:?}", pack.velocity);
        assert_eq!(pack.thrust_n, 0.0);
    }
}
