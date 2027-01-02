//! Gas mains that leak under the road.

use ow_rules::rule_struct;

rule_struct! {
    /// What comes of gas that leaks out of the road.
    pub struct GasRules under "gas" {
        /// 1 has gas mains leak; 0 has none do.
        enabled: 1.0,
        /// How many leak near the players a day by themselves.
        a_day: 0.1,
        /// How fast an earthquake has to move the ground for one to leak, in metres
        /// per second.
        quake_m_s: 0.5,
        /// How long it leaks if nobody comes, until it is shut off from afar, in seconds.
        runs_s: 900.0,
        /// How long it leaks until somebody has called the fire brigade, in seconds;
        /// flames are reported at once.
        reported_after_s: 15.0,
        /// How near it is smelt, in metres.
        smelt_within_m: 30.0,
        /// How near a fire lights it, in metres.
        lights_within_m: 6.0,
        /// How likely it is to catch fire by itself in a minute, as a share of 1.
        lights_a_minute: 0.02,
        /// How high it burns, in metres.
        flame_m: 3.2,
        /// How near its flame hurts someone, in metres.
        harm_within_m: 2.5,
        /// How much health the flame takes in a second.
        harm_per_second: 6.0,
        /// How near a tree has to be to catch fire from it, in metres.
        spreads_within_m: 4.0,
        /// How long a crew is at it before it is shut off, in seconds.
        shut_off_after_s: 25.0,
    }
}

impl GasRules {
    /// How likely it is to catch fire by itself in so many seconds, 0 to 1.
    pub fn lights_in(&self, seconds: f64) -> f64 {
        let stays = 1.0 - self.lights_a_minute.clamp(0.0, 1.0);
        1.0 - stays.powf(seconds.max(0.0) / 60.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn small_steps_come_to_the_same_chance_as_a_minute() {
        let rules = GasRules {
            lights_a_minute: 0.3,
            ..GasRules::default()
        };
        let stays = (1.0 - rules.lights_in(0.5)).powi(120);
        assert!((1.0 - stays - 0.3).abs() < 1e-9);
        assert_eq!(rules.lights_in(-1.0), 0.0);
    }
}
