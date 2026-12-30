//! What the world itself is like.
//!
//! Gravity, the air, the water, and how well things grip and bounce are the
//! same for everything in a world, so they are one rule set, `world.*`, and
//! every model that needs one of them is handed it. The defaults are the
//! real ones at sea level in Santa Monica. [`Globe`] has those of other
//! places.

mod afloat;

pub use afloat::{Afloat, AfloatRules, Loose, Moves, Water};

use ow_math::DVec3;
use ow_rules::rule_struct;

/// The pull of gravity on Earth in metres per second squared, the standard value.
pub const EARTH_GRAVITY_M_S2: f64 = 9.806_65;
/// The density of air at sea level on Earth in kilograms per cubic metre, at 15 degrees
/// Celsius.
pub const EARTH_AIR_KG_M3: f64 = 1.225;
/// The density of sea water in kilograms per cubic metre.
pub const SEA_WATER_KG_M3: f64 = 1_025.0;
/// The height over which the air thins by a factor of e, in metres.
const SCALE_HEIGHT_M: f64 = 8_500.0;
/// The heights the thinning is worked out between, in metres.
const HEIGHTS_M: (f64, f64) = (-500.0, 40_000.0);

rule_struct! {
    /// What the world itself is like. The defaults are the real world's.
    pub struct NatureRules under "world" {
        /// The pull of gravity in metres per second squared.
        gravity_m_s2: EARTH_GRAVITY_M_S2 => (0.2, 40.0),
        /// The density of the air at sea level in kilograms per cubic metre.
        air_density_kg_m3: EARTH_AIR_KG_M3 => (0.0, 20.0),
        /// The density of the sea's water in kilograms per cubic metre.
        water_density_kg_m3: SEA_WATER_KG_M3 => (300.0, 5_000.0),
        /// The share of their usual hold on the ground that tyres and loose things have.
        /// Little of it is a world of ice.
        grip: 1.0 => (0.02, 1.0),
        /// How far loose things are on the way from what they are made of to a ball that
        /// comes back as fast as it hit: 0 for the real ones.
        bounce: 0.0 => (0.0, 0.95),
    }
}

/// A place whose gravity and air are known.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Globe {
    /// Earth, at sea level.
    #[default]
    Earth,
    /// The Moon, which has no air to speak of.
    Moon,
    /// Mars, whose air is a sixtieth as thick as Earth's.
    Mars,
    /// Titan, a moon of Saturn with little gravity and thick air.
    Titan,
    /// Jupiter, as high up as its air presses as Earth's does on the ground.
    Jupiter,
}

impl Globe {
    /// All of them.
    pub const ALL: [Self; 5] = [
        Self::Earth,
        Self::Moon,
        Self::Mars,
        Self::Titan,
        Self::Jupiter,
    ];

    /// The pull of gravity there in metres per second squared, and the density of the air
    /// in kilograms per cubic metre, from NASA's planetary fact sheets.
    pub fn pull_and_air(self) -> (f64, f64) {
        match self {
            Self::Earth => (EARTH_GRAVITY_M_S2, EARTH_AIR_KG_M3),
            Self::Moon => (1.62, 0.0),
            Self::Mars => (3.71, 0.02),
            Self::Titan => (1.35, 5.3),
            Self::Jupiter => (24.79, 0.16),
        }
    }
}

impl NatureRules {
    /// The pull of gravity as a share of Earth's.
    pub fn pull_share(&self) -> f64 {
        self.gravity_m_s2 / EARTH_GRAVITY_M_S2
    }

    /// How thick the air is as a share of Earth's.
    pub fn air_share(&self) -> f64 {
        self.air_density_kg_m3 / EARTH_AIR_KG_M3
    }

    /// The density of the air at a height above sea level, in kilograms per cubic metre.
    /// It thins by about a tenth for each kilometre climbed.
    pub fn air_at_kg_m3(&self, height_m: f64) -> f64 {
        let height = if height_m.is_finite() {
            height_m.clamp(HEIGHTS_M.0, HEIGHTS_M.1)
        } else {
            0.0
        };
        self.air_density_kg_m3 * (-height / SCALE_HEIGHT_M).exp()
    }

    /// The air at a height above sea level that moves at `wind`, in metres per second,
    /// for something that flies in it.
    pub fn aloft(&self, wind: DVec3, height_m: f64) -> Aloft {
        Aloft {
            wind,
            density_kg_m3: self.air_at_kg_m3(height_m),
            gravity_m_s2: self.gravity_m_s2,
        }
    }

    /// The share of the speed it hits with that something keeps as it bounces, which would
    /// be `usual` in the real world.
    pub fn bounces(&self, usual: f64) -> f64 {
        usual + (1.0 - usual) * self.bounce
    }
}

/// What something in the air has around it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Aloft {
    /// How the air moves, in metres per second.
    pub wind: DVec3,
    /// How thick the air is there, in kilograms per cubic metre.
    pub density_kg_m3: f64,
    /// The pull of gravity in metres per second squared.
    pub gravity_m_s2: f64,
}

impl Aloft {
    /// Air on Earth that moves at `wind`, in metres per second, and is `density_kg_m3`
    /// thick, in kilograms per cubic metre.
    pub fn on_earth(wind: DVec3, density_kg_m3: f64) -> Self {
        Self {
            wind,
            density_kg_m3,
            gravity_m_s2: EARTH_GRAVITY_M_S2,
        }
    }

    /// The same air without its wind.
    #[must_use]
    pub fn calm(self) -> Self {
        Self {
            wind: DVec3::ZERO,
            ..self
        }
    }

    /// The pull of gravity as an acceleration, in metres per second squared.
    pub fn pull(&self) -> DVec3 {
        DVec3::new(0.0, -self.gravity_m_s2, 0.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_rules::{RuleError, RuleSet};

    #[test]
    fn the_air_thins_with_height() {
        let earth = NatureRules::default();
        assert!((earth.air_at_kg_m3(0.0) - 1.225).abs() < 1e-9);
        let at_3_km = earth.air_at_kg_m3(3_000.0);
        assert!((0.8..0.9).contains(&at_3_km), "{at_3_km}");
        assert!(earth.air_at_kg_m3(f64::NAN) > 1.0);
        let (gravity_m_s2, air_density_kg_m3) = Globe::Moon.pull_and_air();
        let moon = NatureRules {
            gravity_m_s2,
            air_density_kg_m3,
            ..earth
        };
        assert_eq!(moon.air_at_kg_m3(0.0), 0.0);
        assert!((moon.pull_share() - 0.165).abs() < 0.001);
    }

    #[test]
    fn a_ball_bounces_as_it_would_or_nearly_for_ever() {
        let mut world = NatureRules::default();
        assert_eq!(world.bounces(0.6), 0.6);
        world.bounce = 0.95;
        assert!((world.bounces(0.1) - 0.955).abs() < 1e-12);
    }

    #[test]
    fn every_globe_is_within_what_a_world_may_be() {
        for globe in Globe::ALL {
            let (gravity, air) = globe.pull_and_air();
            let text = format!("world.gravity_m_s2 {gravity}\nworld.air_density_kg_m3 {air}");
            let mut world = NatureRules::default();
            world.apply(&RuleSet::parse(&text).unwrap()).unwrap();
        }
        let flung = RuleSet::parse("world.gravity_m_s2 -9").unwrap();
        let refused = NatureRules::default().apply(&flung);
        assert!(matches!(refused, Err(RuleError::OutOfRange { .. })));
    }
}
