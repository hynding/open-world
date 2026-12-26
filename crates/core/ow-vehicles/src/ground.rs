//! How the ground under a car holds its tyres, and holds it back.

use ow_rules::rule_struct;
use ow_terrain::Ground;

rule_struct! {
    /// What a car's tyres find off the road.
    pub struct GroundRules under "ground" {
        /// The share of a dry road's grip there is on dry earth, 0 to 1.
        earth_grip: 0.7,
        /// What earth adds to the rolling resistance, as a share of the weight on a
        /// wheel.
        earth_drags: 0.04,
        /// The share of the grip of dry earth that is left once it is soaked, 0 to
        /// 1.
        mud_grip: 0.6,
        /// What being soaked adds to that, as a share of the weight on a wheel.
        mud_drags: 0.05,
        /// The share of a dry road's grip there is on sand, 0 to 1.
        sand_grip: 0.5,
        /// What sand adds to the rolling resistance, as a share of the weight on a
        /// wheel. Wet sand is firmer, and adds half as much.
        sand_drags: 0.14,
    }
}

/// What the ground does for a car.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Footing {
    /// The share of a dry road's grip there is, 0 to 1.
    pub grip: f32,
    /// What is added to the rolling resistance, as a share of the weight on a
    /// wheel.
    pub drags: f32,
}

impl Default for Footing {
    fn default() -> Self {
        Self {
            grip: 1.0,
            drags: 0.0,
        }
    }
}

impl GroundRules {
    /// What `ground` that is wet by so much, 0 to 1, does for a car. `road_grip` is
    /// the share of a dry road's grip that a road has now, 0 to 1.
    pub fn footing(&self, ground: Ground, wetness: f64, road_grip: f64) -> Footing {
        let wet = if wetness.is_finite() {
            wetness.clamp(0.0, 1.0)
        } else {
            0.0
        };
        let (grip, drags) = match ground {
            Ground::Paved => (road_grip, 0.0),
            Ground::Earth => (
                self.earth_grip * (1.0 - wet * (1.0 - self.mud_grip)),
                self.earth_drags + wet * self.mud_drags,
            ),
            Ground::Sand => (self.sand_grip, self.sand_drags * (1.0 - 0.5 * wet)),
        };
        Footing {
            grip: grip.clamp(0.0, 1.0) as f32,
            drags: drags.max(0.0) as f32,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_road_holds_best_and_sand_holds_back_most() {
        let rules = GroundRules::default();
        let on = |ground, wetness| rules.footing(ground, wetness, 1.0 - 0.3 * wetness);
        assert_eq!(on(Ground::Paved, 0.0), Footing::default());
        assert!((on(Ground::Paved, 1.0).grip - 0.7).abs() < 1e-6);
        let (earth, mud, sand) = (
            on(Ground::Earth, 0.0),
            on(Ground::Earth, 1.0),
            on(Ground::Sand, 0.0),
        );
        assert!(mud.grip < earth.grip && mud.drags > earth.drags);
        assert!(sand.grip < earth.grip && sand.drags > mud.drags);
        assert!(on(Ground::Sand, 1.0).drags < sand.drags);
        assert_eq!(on(Ground::Earth, f64::NAN), earth);
    }
}
