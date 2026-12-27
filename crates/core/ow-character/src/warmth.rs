//! How warm someone's body is: cold in the sea, hot when running in the heat.

use ow_rules::rule_struct;

/// The temperature of a body at ease, in degrees Celsius.
pub const AT_EASE_C: f64 = 37.0;

rule_struct! {
    /// How the body takes heat and cold.
    pub struct WarmthRules under "warmth" {
        /// 1 lets the body cool down and heat up; 0 keeps it at ease.
        enabled: 1.0,
        /// The water in which a swimmer stays warm however long they are in
        /// it, in degrees Celsius.
        mild_water_c: 25.0,
        /// How far the body goes down for each degree the water is colder
        /// than that, in degrees Celsius.
        per_water_degree: 0.45,
        /// The air below which someone standing still cools down, in degrees
        /// Celsius.
        cool_air_c: 5.0,
        /// The air above which someone heats up, in degrees Celsius.
        hot_air_c: 30.0,
        /// How far the body goes up or down for each degree beyond those, in
        /// degrees Celsius.
        per_air_degree: 0.08,
        /// How much colder the air feels to someone soaked, in degrees
        /// Celsius.
        soaked_feels_c: 9.0,
        /// How far sprinting without a stop heats the body, in degrees
        /// Celsius.
        effort_c: 1.2,
        /// How long someone soaked takes to be nearly dry, in seconds.
        dries_in_s: 240.0,
        /// The time in which the body goes most of the way to where water
        /// takes it, in seconds.
        in_water_s: 600.0,
        /// The same in the air, in seconds.
        in_air_s: 150.0,
        /// The temperature under which someone is cold, in degrees Celsius.
        cold_c: 35.5,
        /// The temperature over which someone is overheated, in degrees
        /// Celsius.
        overheated_c: 38.6,
        /// How far beyond either the body is at its worst, in degrees
        /// Celsius.
        worst_after_c: 1.5,
        /// The share of its usual pace at which stamina comes back then.
        worst_breath_share: 0.3,
    }
}

/// What is around someone and what they are doing.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Exposure {
    /// Out of the weather, as in a car or a house.
    Sheltered,
    /// In the air.
    Air {
        /// How warm it is, in degrees Celsius.
        air_c: f64,
        /// True in the rain.
        in_rain: bool,
        /// True when sprinting.
        sprints: bool,
    },
    /// In the water.
    Water {
        /// How warm it is, in degrees Celsius.
        water_c: f64,
    },
}

/// Whether a body is cold or hot enough to say so.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Feels {
    /// Too cold.
    Cold,
    /// At ease.
    Well,
    /// Too hot.
    Overheated,
}

/// How warm and how wet someone is.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Warmth {
    /// The temperature of the body, in degrees Celsius.
    pub body_c: f64,
    /// How wet they are, from 0, dry, to 1, soaked.
    pub soaked: f64,
}

impl Default for Warmth {
    fn default() -> Self {
        Self {
            body_c: AT_EASE_C,
            soaked: 0.0,
        }
    }
}

/// The share of the way gone in `dt_s` by what goes most of it in `most_s`.
fn share(dt_s: f64, most_s: f64) -> f64 {
    1.0 - (-dt_s.max(0.0) / most_s.max(0.001)).exp()
}

impl Warmth {
    /// Moves on by `dt_s` seconds.
    pub fn step(&mut self, dt_s: f64, around: Exposure, rules: &WarmthRules) {
        if rules.enabled < 0.5 {
            *self = Self::default();
            return;
        }
        let dries = share(dt_s, rules.dries_in_s);
        let (toward_c, takes_s) = match around {
            Exposure::Sheltered => {
                self.soaked -= self.soaked * dries;
                (AT_EASE_C, rules.in_air_s)
            }
            Exposure::Water { water_c } => {
                self.soaked = 1.0;
                let colder = (rules.mild_water_c - water_c).max(0.0);
                (
                    AT_EASE_C - colder * rules.per_water_degree,
                    rules.in_water_s,
                )
            }
            Exposure::Air {
                air_c,
                in_rain,
                sprints,
            } => {
                let wet = if in_rain { 1.0 } else { 0.0 };
                self.soaked += (wet - self.soaked) * dries;
                let feels_c = air_c - self.soaked * rules.soaked_feels_c;
                let beyond =
                    (feels_c - rules.hot_air_c).max(0.0) - (rules.cool_air_c - feels_c).max(0.0);
                let effort_c = if sprints { rules.effort_c } else { 0.0 };
                (
                    AT_EASE_C + beyond * rules.per_air_degree + effort_c,
                    rules.in_air_s,
                )
            }
        };
        self.body_c += (toward_c - self.body_c) * share(dt_s, takes_s);
    }

    /// Whether they are cold or overheated.
    pub fn feels(&self, rules: &WarmthRules) -> Feels {
        if self.body_c < rules.cold_c {
            Feels::Cold
        } else if self.body_c > rules.overheated_c {
            Feels::Overheated
        } else {
            Feels::Well
        }
    }

    /// The share of its usual pace at which stamina comes back, from
    /// [`WarmthRules::worst_breath_share`] to 1.
    pub fn breath_share(&self, rules: &WarmthRules) -> f64 {
        let beyond_c = (rules.cold_c - self.body_c)
            .max(self.body_c - rules.overheated_c)
            .max(0.0);
        let bad = (beyond_c / rules.worst_after_c.max(0.001)).min(1.0);
        1.0 - bad * (1.0 - rules.worst_breath_share.clamp(0.0, 1.0))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn after(mut warmth: Warmth, seconds: u32, around: Exposure) -> Warmth {
        for _ in 0..seconds {
            warmth.step(1.0, around, &WarmthRules::default());
        }
        warmth
    }

    fn air(air_c: f64, sprints: bool) -> Exposure {
        Exposure::Air {
            air_c,
            in_rain: false,
            sprints,
        }
    }

    #[test]
    fn a_long_swim_in_the_sea_leaves_someone_cold_until_they_have_been_ashore() {
        let rules = WarmthRules::default();
        let sea = Exposure::Water { water_c: 17.0 };
        let dip = after(Warmth::default(), 120, sea);
        assert_eq!(dip.feels(&rules), Feels::Well);
        assert_eq!(dip.breath_share(&rules), 1.0);
        let swim = after(dip, 600, sea);
        assert_eq!(swim.feels(&rules), Feels::Cold);
        assert!(swim.breath_share(&rules) < 1.0);
        assert_eq!(swim.soaked, 1.0);
        let ashore = after(swim, 300, air(20.0, false));
        assert_eq!(ashore.feels(&rules), Feels::Well);
        assert!(ashore.soaked < 0.4);
        // Not in a heated pool.
        let pool = after(Warmth::default(), 3_600, Exposure::Water { water_c: 26.0 });
        assert_eq!(pool.feels(&rules), Feels::Well);
    }

    #[test]
    fn running_in_a_heat_wave_overheats_and_on_a_mild_day_does_not() {
        let rules = WarmthRules::default();
        let mild = after(Warmth::default(), 1_800, air(22.0, true));
        assert_eq!(mild.feels(&rules), Feels::Well);
        let hot = after(Warmth::default(), 600, air(38.0, true));
        assert_eq!(hot.feels(&rules), Feels::Overheated);
        let rested = after(hot, 300, air(38.0, false));
        assert_eq!(rested.feels(&rules), Feels::Well);
        let inside = after(hot, 200, Exposure::Sheltered);
        assert!(inside.body_c < rested.body_c + 0.5);
    }

    #[test]
    fn the_body_stays_at_ease_when_the_rules_say_so() {
        let rules = WarmthRules {
            enabled: 0.0,
            ..WarmthRules::default()
        };
        let mut warmth = Warmth::default();
        warmth.step(9_000.0, Exposure::Water { water_c: 5.0 }, &rules);
        assert_eq!(warmth, Warmth::default());
    }
}
