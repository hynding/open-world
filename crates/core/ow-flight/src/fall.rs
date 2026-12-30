//! A body falling through the air.

use crate::air::{ahead, control, right_of, substeps};
use ow_math::DVec3;
use ow_nature::Aloft;
use ow_rules::rule_struct;

rule_struct! {
    /// A person in freefall. The defaults are an adult in a jumpsuit.
    pub struct FreefallRules under "freefall" {
        /// Mass with clothing and gear, in kilograms.
        mass_kg: 85.0,
        /// Drag area falling belly to earth, in square metres: the area
        /// shown to the air times its drag coefficient.
        belly_drag_area_m2: 0.47,
        /// Drag area in a head-down dive, in square metres.
        dive_drag_area_m2: 0.2,
        /// The fastest a tracking body moves sideways through the air at
        /// belly-to-earth terminal speed, in metres per second.
        track_speed_m_s: 18.0,
        /// How quickly sideways speed changes, in metres per second squared.
        track_acceleration_m_s2: 4.0,
    }
}

impl FreefallRules {
    /// An adult in a jumpsuit, in real units.
    pub fn realistic() -> Self {
        Self::default()
    }

    /// Easier to steer across the sky.
    pub fn arcade() -> Self {
        Self {
            track_speed_m_s: 40.0,
            track_acceleration_m_s2: 12.0,
            ..Self::default()
        }
    }

    /// The speed a belly-to-earth fall settles at in this air, in metres per
    /// second.
    pub fn terminal_speed_m_s(&self, air: &Aloft) -> f64 {
        (2.0 * self.mass_kg * air.gravity_m_s2
            / (air.density_kg_m3.max(1e-6) * self.belly_drag_area_m2.max(1e-6)))
        .sqrt()
    }
}

/// What a falling person asks for.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct FreefallControls {
    /// Track forward (positive) or back along the heading, -1 to 1.
    pub forward: f64,
    /// Track right (positive) or left of the heading, -1 to 1.
    pub right: f64,
    /// The compass direction "forward" means, in radians clockwise from north.
    pub heading_rad: f64,
    /// Go head down to fall faster.
    pub dive: bool,
}

/// A falling body.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Freefall {
    /// Where the body is, in metres.
    pub position: DVec3,
    /// How it is moving, in metres per second.
    pub velocity: DVec3,
}

impl Freefall {
    /// A body at a place, moving as given.
    pub fn new(position: DVec3, velocity: DVec3) -> Self {
        Self { position, velocity }
    }

    /// Advances the fall by `dt_seconds` in the `air` around it.
    pub fn step(
        &mut self,
        dt_seconds: f64,
        rules: &FreefallRules,
        controls: &FreefallControls,
        air: &Aloft,
    ) {
        let (count, dt) = substeps(dt_seconds);
        let area = if controls.dive {
            rules.dive_drag_area_m2
        } else {
            rules.belly_drag_area_m2
        };
        let mass = rules.mass_kg.max(1.0);
        let heading = control(controls.heading_rad, -1e6, 1e6);
        let wish = ahead(heading) * control(controls.forward, -1.0, 1.0)
            + right_of(heading) * control(controls.right, -1.0, 1.0);
        let wish = if wish.length() > 1.0 {
            wish / wish.length()
        } else {
            wish
        };
        let terminal = rules.terminal_speed_m_s(air);
        for _ in 0..count {
            let through_air = self.velocity - air.wind;
            let speed = through_air.length();
            let drag = through_air * (-0.5 * air.density_kg_m3 * area * speed / mass);
            // Tracking turns some of the fall into sideways speed, so it
            // only works once the air is rushing past.
            let grip = (speed / terminal.max(1.0)).clamp(0.0, 1.0).powi(2);
            let sideways = DVec3::new(through_air.x, 0.0, through_air.z);
            let gap = wish * (rules.track_speed_m_s * grip) - sideways;
            let most = rules.track_acceleration_m_s2 * grip;
            let steer = if wish.length() < 1e-6 {
                DVec3::ZERO
            } else if gap.length() > most * dt && gap.length() > 1e-9 {
                gap * (most / gap.length())
            } else {
                gap / dt
            };
            self.velocity += (drag + steer + air.pull()) * dt;
            self.position += self.velocity * dt;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fall(seconds: f64, controls: FreefallControls) -> Freefall {
        let rules = FreefallRules::realistic();
        let mut body = Freefall::new(DVec3::new(0.0, 4_000.0, 0.0), DVec3::ZERO);
        for _ in 0..(seconds * 60.0) as u32 {
            body.step(
                1.0 / 60.0,
                &rules,
                &controls,
                &Aloft::on_earth(DVec3::ZERO, 1.1),
            );
        }
        body
    }

    #[test]
    fn a_belly_to_earth_fall_settles_near_200_km_h() {
        let body = fall(20.0, FreefallControls::default());
        let speed = -body.velocity.y;
        let expected =
            FreefallRules::realistic().terminal_speed_m_s(&Aloft::on_earth(DVec3::ZERO, 1.1));
        assert!((speed - expected).abs() < 0.5, "{speed} against {expected}");
        assert!((50.0..60.0).contains(&speed), "{speed}");
    }

    #[test]
    fn a_dive_is_faster() {
        let dive = fall(
            25.0,
            FreefallControls {
                dive: true,
                ..FreefallControls::default()
            },
        );
        assert!(-dive.velocity.y > 75.0, "{:?}", dive.velocity);
    }

    #[test]
    fn tracking_moves_across_the_sky_but_not_from_a_standstill() {
        let east = FreefallControls {
            forward: 1.0,
            heading_rad: std::f64::consts::FRAC_PI_2,
            ..FreefallControls::default()
        };
        let early = fall(0.5, east);
        assert!(early.velocity.x < 0.5, "{:?}", early.velocity);
        let late = fall(20.0, east);
        assert!(
            (15.0..19.0).contains(&late.velocity.x),
            "{:?}",
            late.velocity
        );
        assert!(late.velocity.z.abs() < 1e-6);
    }

    #[test]
    fn wind_carries_the_body_along() {
        let rules = FreefallRules::realistic();
        let mut body = Freefall::new(DVec3::ZERO, DVec3::ZERO);
        let wind = DVec3::new(0.0, 0.0, 8.0);
        for _ in 0..1_800 {
            body.step(
                1.0 / 60.0,
                &rules,
                &FreefallControls::default(),
                &Aloft::on_earth(wind, 1.2),
            );
        }
        assert!((body.velocity.z - 8.0).abs() < 0.2, "{:?}", body.velocity);
    }

    #[test]
    fn a_bad_step_changes_nothing() {
        let rules = FreefallRules::realistic();
        let mut body = Freefall::new(DVec3::ZERO, DVec3::ZERO);
        body.step(
            f64::NAN,
            &rules,
            &FreefallControls::default(),
            &Aloft::on_earth(DVec3::ZERO, 1.2),
        );
        body.step(
            -1.0,
            &rules,
            &FreefallControls::default(),
            &Aloft::on_earth(DVec3::ZERO, 1.2),
        );
        assert_eq!(body.position, DVec3::ZERO);
    }

    #[test]
    fn on_the_moon_a_fall_only_gets_faster() {
        let rules = FreefallRules::realistic();
        let moon = Aloft {
            density_kg_m3: 0.0,
            gravity_m_s2: 1.62,
            wind: DVec3::new(30.0, 0.0, 0.0),
        };
        let ahead = FreefallControls {
            forward: 1.0,
            ..FreefallControls::default()
        };
        let mut body = Freefall::new(DVec3::ZERO, DVec3::ZERO);
        for _ in 0..3_600 {
            body.step(1.0 / 60.0, &rules, &ahead, &moon);
        }
        // A minute at 1.62 m/s2, with no air to hold on to and no wind.
        assert!((body.velocity.y + 97.2).abs() < 1e-6, "{body:?}");
        assert!(
            body.velocity.z.abs() < 0.1 && body.velocity.x < 0.1,
            "{body:?}"
        );
    }
}
