//! Cars that lose fuel and burn.
//!
//! Real cars seldom blow up. A hard blow tears a tank open or a hot engine lights what
//! drips on it; for some seconds there is only smoke, then the engine burns, then all of
//! the car, and once its tank gives way the flames stand higher for a moment.

use ow_rules::rule_struct;

rule_struct! {
    /// What comes of blows that open the tank of a car or light its engine.
    pub struct CarFireRules under "car_fire" {
        /// 1 has cars lose fuel and burn; 0 has none do.
        enabled: 1.0,
        /// How many cars near the players catch fire a day without a crash.
        a_day: 0.2,
        /// How likely an engine that steams in a breakdown catches fire, 0 to 1.
        breakdown_lights: 0.06,
        /// The share of a car's strength one blow on its back has to take to open the
        /// tank, 0 to 1.
        opens_from: 0.2,
        /// How much harder a blow on any other side has to be for that, as a multiple.
        elsewhere: 2.0,
        /// How long a full tank takes to run out through a hole, in seconds.
        runs_out_s: 150.0,
        /// A car with less of its strength left than this may catch fire when it is
        /// struck, as a share.
        lights_below: 0.35,
        /// How likely such a blow lights it, 0 to 1.
        lights_a_blow: 0.35,
        /// How likely a car that loses fuel catches fire in a minute, 0 to 1.
        lights_a_minute: 0.12,
        /// How long there is only smoke, in seconds.
        smokes_s: 12.0,
        /// How long it takes from the first flame until all of the car burns, in seconds.
        grows_s: 30.0,
        /// How long a car burns until nothing is left that could, in seconds.
        burns_s: 240.0,
        /// How many times longer an electric car burns.
        electric_longer: 2.0,
        /// How long after the first flame its tank gives way, in seconds.
        tank_goes_after_s: 45.0,
        /// How high the flames of a car that burns all over stand, in metres.
        flame_m: 3.6,
        /// How near the side of a burning car hurts someone, in metres.
        harm_within_m: 1.2,
        /// How much health that takes in a second; inside the car it is as much.
        harm_per_second: 7.0,
        /// How near the next car has to stand to catch fire from it, in metres.
        spreads_within_m: 1.2,
        /// How likely that is in a minute, 0 to 1.
        spreads_a_minute: 0.3,
        /// 1 has motorcycles, boats and aircraft burn as cars do; 0 has none of them do.
        crafts: 1.0,
        /// How likely a hard blow lights an aircraft that has little of its strength left,
        /// 0 to 1.
        aircraft_lights_a_blow: 0.6,
        /// How long a boat that is burnt out takes to go down, in seconds.
        sinks_s: 20.0,
        /// How long a crew holds its water on a car until it is out, in seconds.
        douses_s: 18.0,
        /// How far people run from it when its tank gives way, in metres.
        frightens_m: 30.0,
    }
}

/// Where the flames of a kind of vehicle are, how high they get, and what it is called.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Flaming {
    /// What it is called in a log.
    pub called: &'static str,
    /// Which way one gets off it: out or off.
    pub off: &'static str,
    /// How far its engine is towards its front, as a share of half its length, and how much
    /// higher over the ground than a car's, in metres.
    pub engine: (f64, f64),
    /// How much higher its flames stand than those of a car, as a multiple.
    pub high: f64,
    /// Whether it flies.
    pub flies: bool,
}

impl Flaming {
    /// A car.
    pub const CAR: Self = Self::of("a car", "out", (0.55, 0.0), 1.0, false);
    /// A motorcycle, whose engine sits low between its wheels.
    pub const MOTORCYCLE: Self = Self::of("a motorcycle", "off", (0.1, -0.45), 0.45, false);
    /// A speedboat, with its engine at the stern.
    pub const BOAT: Self = Self::of("a boat", "off", (-0.6, 0.1), 0.9, false);
    /// A jet ski.
    pub const JET_SKI: Self = Self::of("a jet ski", "off", (-0.1, -0.3), 0.5, false);
    /// A light aeroplane, with its engine in the nose.
    pub const AEROPLANE: Self = Self::of("an aeroplane", "out", (0.7, 0.3), 1.0, true);
    /// A jet, with its engines beside the tail.
    pub const JET: Self = Self::of("a jet", "out", (-0.5, 1.0), 1.5, true);
    /// A light helicopter, with its engine behind the cabin.
    pub const HELICOPTER: Self = Self::of("a helicopter", "out", (0.0, 0.9), 1.0, true);
    /// A heavy helicopter.
    pub const HEAVY_HELICOPTER: Self = Self::of("a heavy helicopter", "out", (0.0, 2.0), 1.5, true);

    const fn of(
        called: &'static str,
        off: &'static str,
        engine: (f64, f64),
        high: f64,
        flies: bool,
    ) -> Self {
        Self {
            called,
            off,
            engine,
            high,
            flies,
        }
    }

    /// What it is called without an article.
    pub fn name(&self) -> &'static str {
        self.called.split_once(' ').map_or(self.called, |it| it.1)
    }
}

/// How far a car's fire has come.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Blaze {
    /// How high its flames stand, in metres: 0 while there is only smoke.
    pub flame_m: f64,
    /// How much of the car burns, 0 to 1.
    pub spread: f64,
}

/// How much longer the flames stand higher once a tank has given way, in seconds, and how
/// much higher, as a share.
const FLARES_S: f64 = 9.0;
const FLARES: f64 = 0.6;
/// How low flames are at first, as a share of how high they get.
const FIRST: f64 = 0.3;
/// The last share of its time in which a fire dies down.
const DIES_IN: f64 = 0.3;

impl CarFireRules {
    /// The chance that something which happens with `a_minute` in a minute happens in so
    /// many seconds, 0 to 1.
    pub fn chance_in(a_minute: f64, seconds: f64) -> f64 {
        1.0 - (1.0 - a_minute.clamp(0.0, 1.0)).powf(seconds.max(0.0) / 60.0)
    }

    /// Whether a blow that takes `share` of a car's strength opens its tank. `from_behind`
    /// is how much of it came from behind, 0 to 1.
    pub fn opens_tank(&self, share: f64, from_behind: f64) -> bool {
        let harder = self.elsewhere.max(1.0);
        let needed = self.opens_from.max(0.0) * (harder + (1.0 - harder) * from_behind);
        share > 0.0 && share >= needed
    }

    /// How long a car burns from the first smoke on, in seconds.
    pub fn lasts_s(&self, is_electric: bool) -> f64 {
        let times = if is_electric {
            self.electric_longer.max(0.0)
        } else {
            1.0
        };
        self.smokes_s.max(0.0) + self.burns_s.max(0.0) * times
    }

    /// How a car burns so many seconds after the first smoke. `has_fuel` says whether there
    /// was any in its tank to give way.
    pub fn blaze_at(&self, since_s: f64, is_electric: bool, has_fuel: bool) -> Blaze {
        let flames_s = since_s - self.smokes_s.max(0.0);
        let left_s = self.lasts_s(is_electric) - since_s;
        if flames_s <= 0.0 || left_s <= 0.0 {
            return Blaze {
                flame_m: 0.0,
                spread: 0.0,
            };
        }
        let spread = (flames_s / self.grows_s.max(1e-3)).min(1.0);
        let dies_s = (self.burns_s * DIES_IN).max(1e-3);
        let dies = (left_s / dies_s).min(1.0);
        let gone_s = flames_s - self.tank_goes_after_s;
        let flares = if has_fuel && (0.0..FLARES_S).contains(&gone_s) {
            FLARES * (1.0 - gone_s / FLARES_S)
        } else {
            0.0
        };
        let high = (FIRST + (1.0 - FIRST) * spread) * (FIRST + (1.0 - FIRST) * dies);
        Blaze {
            flame_m: self.flame_m.max(0.0) * (high + flares),
            spread,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_tank_opens_sooner_from_behind() {
        let rules = CarFireRules::default();
        assert!(rules.opens_tank(0.25, 1.0));
        assert!(!rules.opens_tank(0.25, 0.0));
        assert!(rules.opens_tank(0.45, 0.0));
        assert!(!rules.opens_tank(0.0, 1.0));
    }

    #[test]
    fn it_smokes_then_burns_flares_up_and_dies_down() {
        let rules = CarFireRules::default();
        let at = |since_s: f64| rules.blaze_at(since_s, false, true).flame_m;
        assert_eq!(at(5.0), 0.0);
        let (first, grown) = (at(13.0), at(50.0));
        assert!(first > 0.5 && grown > first * 2.0, "{first} {grown}");
        let flares = at(rules.smokes_s + rules.tank_goes_after_s + 0.5);
        assert!(flares > grown * 1.3, "{flares}");
        let late = at(rules.lasts_s(false) - 2.0);
        assert!(late < grown * 0.5 && late > 0.0, "{late}");
        assert_eq!(at(rules.lasts_s(false) + 1.0), 0.0);
        assert!(rules.lasts_s(true) > rules.lasts_s(false));
        // A battery has no tank to give way.
        let battery = rules.blaze_at(57.5, true, false);
        assert!(battery.flame_m <= rules.flame_m && battery.spread == 1.0);
    }

    #[test]
    fn small_steps_come_to_the_same_chance_as_a_minute() {
        let stays = (1.0 - CarFireRules::chance_in(0.3, 0.5)).powi(120);
        assert!((1.0 - stays - 0.3).abs() < 1e-9);
    }
}
