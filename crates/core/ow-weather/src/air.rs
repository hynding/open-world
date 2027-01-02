//! How clean the air is to breathe.
//!
//! Fumes of traffic gather where no wind carries them off, the sun makes ozone of them on hot
//! days, gales bring dust, fires smoke, and rain washes the air. It is told as the index that
//! forecasts use, in which 50 is still good and more than 100 is bad for some people.

use crate::Weather;
use ow_rules::rule_struct;

rule_struct! {
    /// What makes the air bad.
    pub struct AirRules under "air" {
        /// 1 has phones tell how clean the air is; 0 has them leave it out.
        enabled: 1.0,
        /// The index of air that nothing has been added to.
        cleanest: 14.0,
        /// What the fumes of the busiest hour add to it where there is no wind.
        fumes: 60.0,
        /// What the ozone of a hot, sunny and still day adds to it.
        ozone: 95.0,
        /// What as much dust adds to it as the wind can carry.
        dust: 130.0,
        /// What the smoke of one burning tree adds to it a hundred metres away.
        smoke: 9.0,
        /// The wind that leaves half of it where it was made, in metres per second.
        cleared_m_s: 3.0,
        /// The rain that washes half of it out, in millimetres per hour.
        washed_mm_h: 2.0,
    }
}

/// From what temperature on the sun makes ozone, and from which it makes the most, in degrees
/// Celsius.
const OZONE_C: (f64, f64) = (18.0, 36.0);
/// The sine of how high the sun stands from which on it makes the most.
const OZONE_SUN: f64 = 0.8;
/// The index goes no higher than this.
const WORST: f64 = 500.0;
/// How near to a fire its smoke gets no thicker, and how far it is smelt, in metres.
const SMOKE_NEAREST_M: f64 = 40.0;
const SMOKE_REACHES_M: f64 = 3_000.0;
/// How much of its smoke a fire sends against the wind, as a share of what goes with it.
const SMOKE_UPWIND: f64 = 0.15;
const PER_HUNDRED_M: f64 = 100.0;

/// How good air of some index is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum AirGrade {
    /// Nobody needs to think about it.
    Good,
    /// Few people feel it.
    Fair,
    /// Bad for children, old people and those with asthma.
    BadForSome,
    /// Bad for everybody.
    Bad,
}

impl AirGrade {
    /// The grade of an index.
    pub fn of(index: f64) -> Self {
        match index {
            index if index <= 50.0 => Self::Good,
            index if index <= 100.0 => Self::Fair,
            index if index <= 150.0 => Self::BadForSome,
            _ => Self::Bad,
        }
    }

    /// What a forecast calls it.
    pub fn words(self) -> &'static str {
        match self {
            Self::Good => "good",
            Self::Fair => "fair",
            Self::BadForSome => "bad for some people",
            Self::Bad => "bad for everybody",
        }
    }
}

impl AirRules {
    /// The index of the air, 0 to 500, in some weather. `on_road` is the share of the cars that
    /// can be out which are, 0 to 1; `sun_rad` how far up the sun is, in radians; and `smoke`
    /// the sum of [`AirRules::smoke_of`] over the fires about.
    pub fn index(&self, weather: &Weather, on_road: f64, sun_rad: f64, smoke: f64) -> f64 {
        let half_at = |value: f64, half: f64| 1.0 / (1.0 + value.max(0.0) / half.max(0.01));
        let still = half_at(weather.wind_speed_m_s(), self.cleared_m_s);
        let washed = half_at(weather.rain_mm_h, self.washed_mm_h);
        let warm = (weather.temperature_c - OZONE_C.0) / (OZONE_C.1 - OZONE_C.0);
        let sunny = (sun_rad.sin() / OZONE_SUN).clamp(0.0, 1.0)
            * (1.0 - weather.cloud_cover.clamp(0.0, 1.0));
        let added = self.fumes * on_road.clamp(0.0, 1.0) * still
            + self.ozone * warm.clamp(0.0, 1.0) * sunny * still
            + self.dust * weather.dust()
            + smoke.max(0.0);
        (self.cleanest + added * washed).clamp(0.0, WORST)
    }

    /// What one burning tree adds to the index of a place that lies so many metres east and
    /// north of it.
    pub fn smoke_of(&self, weather: &Weather, east_m: f64, north_m: f64) -> f64 {
        let away_m = east_m.hypot(north_m);
        if away_m > SMOKE_REACHES_M {
            return 0.0;
        }
        let wind_m_s = weather.wind_speed_m_s();
        let along = if away_m > 0.1 && wind_m_s > 0.5 {
            (east_m * weather.wind_east_m_s + north_m * weather.wind_north_m_s)
                / (away_m * wind_m_s)
        } else {
            1.0
        };
        let share = SMOKE_UPWIND + (1.0 - SMOKE_UPWIND) * along.max(0.0);
        self.smoke * share * PER_HUNDRED_M / away_m.max(SMOKE_NEAREST_M)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const NOON_RAD: f64 = 1.1;

    fn still(temperature_c: f64) -> Weather {
        Weather {
            temperature_c,
            wind_east_m_s: 0.3,
            wind_north_m_s: 0.0,
            gust_m_s: 0.5,
            cloud_cover: 0.0,
            rain_mm_h: 0.0,
            ..Weather::fair()
        }
    }

    #[test]
    fn a_breeze_off_the_sea_keeps_it_clean_and_a_hot_still_day_does_not() {
        let rules = AirRules::default();
        let breeze = Weather {
            wind_east_m_s: 6.0,
            ..still(20.0)
        };
        let fresh = rules.index(&breeze, 0.6, NOON_RAD, 0.0);
        assert_eq!(AirGrade::of(fresh), AirGrade::Good, "{fresh}");
        let hot = rules.index(&still(36.0), 0.6, NOON_RAD, 0.0);
        assert!(AirGrade::of(hot) >= AirGrade::BadForSome, "{hot}");
        assert!(rules.index(&still(36.0), 0.1, -0.5, 0.0) < hot * 0.5);
        assert!(
            rules.index(&still(20.0), 0.9, 0.2, 0.0) > rules.index(&still(20.0), 0.1, 0.2, 0.0)
        );
    }

    #[test]
    fn rain_washes_it_and_dust_and_smoke_spoil_it() {
        let rules = AirRules::default();
        let dry = rules.index(&still(20.0), 0.8, 0.5, 0.0);
        let rain = Weather {
            rain_mm_h: 5.0,
            ..still(20.0)
        };
        assert!(rules.index(&rain, 0.8, 0.5, 0.0) < dry);
        let gale = Weather {
            wind_east_m_s: 16.0,
            gust_m_s: 26.0,
            wetness: 0.0,
            humidity: 0.1,
            ..still(25.0)
        };
        assert!(gale.dust() > 0.5);
        assert!(AirGrade::of(rules.index(&gale, 0.3, 0.5, 0.0)) >= AirGrade::Fair);
        let west = Weather {
            wind_east_m_s: 5.0,
            ..still(20.0)
        };
        let (lee, luff) = (
            rules.smoke_of(&west, 200.0, 0.0),
            rules.smoke_of(&west, -200.0, 0.0),
        );
        assert!(lee > luff * 3.0, "{lee} {luff}");
        assert!(rules.smoke_of(&west, 1_000.0, 0.0) < lee);
        assert_eq!(rules.smoke_of(&west, 9_000.0, 0.0), 0.0);
        let burning = rules.index(&west, 0.3, 0.5, lee * 40.0);
        assert!(AirGrade::of(burning) >= AirGrade::BadForSome, "{burning}");
    }
}
