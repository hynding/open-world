//! How dirty a car gets on its way, and how it gets clean again.

use ow_rules::rule_struct;
use ow_terrain::Ground;

rule_struct! {
    /// The dirt on cars, and washing it off.
    pub struct DirtRules under "dirt" {
        /// 1 has cars get dirty; 0 keeps them clean.
        enabled: 1.0,
        /// How far a clean car goes along a dry road until no more dirt stays on it, in metres.
        road_m: 40_000.0,
        /// The same on earth and on sand, in metres.
        earth_m: 2_500.0,
        /// How many times faster it gets dirty where everything is soaked.
        wet_times: 2.5,
        /// How long heavy rain takes to wash a car that stands in it, in seconds.
        rain_s: 900.0,
        /// How much rain is heavy, in millimetres an hour.
        heavy_mm_h: 10.0,
        /// The dirt that no rain takes off, 0 to 1.
        rain_leaves: 0.3,
        /// How long a car wash takes, in seconds.
        wash_s: 7.0,
        /// What it costs, in dollars.
        wash_price: 9.0,
    }
}

/// In how many steps a car is seen to be dirtier, so that it is not drawn anew all the time.
const SHOWN_STEPS: f64 = 5.0;
/// How much of its paint's strength stands for all the dirt there can be on it.
const DIRT_IN_PAINT: f32 = 0.5;
/// A car this clean need not be washed, by its dirt from 0 to 1.
const CLEAN_BELOW: f64 = 0.02;

impl DirtRules {
    /// What a car takes on in `moved_m` metres on `ground` that is wet by so much, 0 to 1.
    pub fn gathers(&self, ground: Ground, wetness: f64, moved_m: f64) -> f64 {
        if self.enabled < 0.5 || !moved_m.is_finite() {
            return 0.0;
        }
        let until_m = match ground {
            Ground::Paved => self.road_m,
            Ground::Earth | Ground::Sand => self.earth_m,
        };
        let wet = if wetness.is_finite() {
            wetness.clamp(0.0, 1.0)
        } else {
            0.0
        };
        moved_m.max(0.0) / until_m.max(1.0) * (1.0 + wet * (self.wet_times - 1.0).max(0.0))
    }

    /// How dirty a car is after `dt` seconds in the rain, in millimetres an hour, that was
    /// `dirt` dirty before, both 0 to 1.
    pub fn rained_on(&self, dirt: f64, rain_mm_h: f64, dt: f64) -> f64 {
        let least = self.rain_leaves.clamp(0.0, 1.0).min(dirt);
        let share = (rain_mm_h / self.heavy_mm_h.max(0.1)).clamp(0.0, 1.0);
        if share > 0.0 {
            (dirt - share * dt / self.rain_s.max(1.0)).max(least)
        } else {
            dirt
        }
    }
}

/// Whether there is anything on a car to wash off, by how dirty it is from 0 to 1.
pub fn is_dirty(dirt: f64) -> bool {
    dirt > CLEAN_BELOW
}

/// The strength of a car's paint, as its colour is sent, by which those who draw it know how
/// dirty it is: 1 for a clean one. `dirt` is 0 to 1.
pub fn paint_strength(dirt: f64) -> f32 {
    let steps = if dirt.is_finite() {
        (dirt.clamp(0.0, 1.0) * SHOWN_STEPS).round()
    } else {
        0.0
    };
    1.0 - (steps / SHOWN_STEPS) as f32 * DIRT_IN_PAINT
}

/// How dirty a car is whose paint has this strength, 0 to 1.
pub fn dirt_of_paint(strength: f32) -> f32 {
    if strength.is_finite() {
        ((1.0 - strength) / DIRT_IN_PAINT).clamp(0.0, 1.0)
    } else {
        0.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn earth_and_wet_make_a_car_dirty_sooner() {
        let rules = DirtRules::default();
        let road = rules.gathers(Ground::Paved, 0.0, 1_000.0);
        let wet = rules.gathers(Ground::Paved, 1.0, 1_000.0);
        let earth = rules.gathers(Ground::Earth, 0.0, 1_000.0);
        assert!(0.0 < road && road < wet && wet < earth);
        assert!(earth < 1.0 && rules.gathers(Ground::Earth, 1.0, 1_000.0) > earth);
        assert_eq!(rules.gathers(Ground::Earth, f64::NAN, 1_000.0), earth);
        let off = DirtRules {
            enabled: 0.0,
            ..rules
        };
        assert_eq!(off.gathers(Ground::Earth, 1.0, 1_000.0), 0.0);
    }

    #[test]
    fn rain_takes_some_of_it_off_and_never_puts_any_on() {
        let rules = DirtRules::default();
        assert_eq!(rules.rained_on(0.8, 0.0, 60.0), 0.8);
        let after = rules.rained_on(0.8, rules.heavy_mm_h, 60.0);
        assert!(after < 0.8 && after > 0.7);
        assert_eq!(rules.rained_on(0.8, 50.0, 1e6), rules.rain_leaves);
        assert_eq!(rules.rained_on(0.1, 50.0, 1e6), 0.1);
    }

    #[test]
    fn those_who_draw_a_car_are_told_how_dirty_it_is() {
        assert_eq!(paint_strength(0.0), 1.0);
        assert_eq!(dirt_of_paint(1.0), 0.0);
        for step in 0..=5_u8 {
            let dirt = f64::from(step) / SHOWN_STEPS;
            assert!((dirt_of_paint(paint_strength(dirt)) - dirt as f32).abs() < 1e-5);
        }
        assert_eq!(paint_strength(0.43), paint_strength(0.38));
        assert!(!is_dirty(0.0) && is_dirty(0.1));
    }
}
