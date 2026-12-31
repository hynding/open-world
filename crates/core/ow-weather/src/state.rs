//! The weather of one moment at one place, and what it does to other
//! things.

use crate::{FarRain, LandWind, LowCloud, WeatherKind};

/// The height above the ground at which wind is stated, in metres.
const WIND_REFERENCE_HEIGHT_M: f64 = 10.0;
/// The exponent of the power law that makes wind faster with height over
/// open ground and water.
const WIND_SHEAR_EXPONENT: f64 = 0.14;
/// The height above which wind is taken to stop growing, in metres.
const WIND_SHEAR_CEILING_M: f64 = 1_500.0;
/// The share of grip a soaked road loses.
const WET_GRIP_LOSS: f64 = 0.3;
/// The share of sunlight a full cover of cloud keeps from the ground.
const CLOUD_LIGHT_LOSS: f64 = 0.75;
/// The share of people who stay in when rain reaches
/// [`RAIN_THAT_EMPTIES_STREETS_MM_H`].
const RAIN_KEEPS_IN: f64 = 0.85;
/// The rain rate at which the streets are as empty as rain makes them,
/// in millimetres per hour.
const RAIN_THAT_EMPTIES_STREETS_MM_H: f64 = 6.0;
/// The temperature people find most comfortable outdoors, in degrees
/// Celsius.
const COMFORT_C: f64 = 22.0;
/// How far from [`COMFORT_C`] the temperature is when half the people
/// stay in, in degrees Celsius.
const DISCOMFORT_SPAN_C: f64 = 18.0;
/// The height of the waves the wind raises on a calm day, in metres.
const CALM_WAVE_M: f64 = 0.3;
/// Wave height gained per square of wind speed, in metres per (metre per
/// second) squared.
const WAVE_PER_WIND_SQUARED: f64 = 0.022;
/// The tallest wind wave the model gives, in metres.
const HIGHEST_WAVE_M: f64 = 5.0;

/// The weather of one moment at one place.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Weather {
    /// The kind a person would name.
    pub kind: WeatherKind,
    /// The share of the sky covered by cloud, 0 to 1.
    pub cloud_cover: f64,
    /// How fast rain is falling, in millimetres per hour.
    pub rain_mm_h: f64,
    /// How far a person can see, in metres.
    pub visibility_m: f64,
    /// The eastward speed of the air 10 m above the ground, gusts
    /// included, in metres per second.
    pub wind_east_m_s: f64,
    /// The northward speed of the air 10 m above the ground, gusts
    /// included, in metres per second.
    pub wind_north_m_s: f64,
    /// The speed the strongest gusts reach, in metres per second.
    pub gust_m_s: f64,
    /// The air temperature, in degrees Celsius.
    pub temperature_c: f64,
    /// The relative humidity, 0 to 1.
    pub humidity: f64,
    /// How wet the ground is, from 0, dry, to 1, soaked. It lingers
    /// after rain stops.
    pub wetness: f64,
    /// How many lightning strikes fall within sight in a minute.
    pub lightning_per_min: f64,
    /// The temperature of the sea surface, in degrees Celsius.
    pub sea_c: f64,
    /// The low cloud off the sea over the whole region. What it does at this
    /// place is in the other numbers already.
    pub low_cloud: LowCloud,
    /// What the land here does to the wind. The numbers above are those over open land.
    pub land: LandWind,
    /// The rain some way off, where it is not known already by the numbers above. Only what
    /// a player is told has it.
    pub far_rain: FarRain,
}

impl Default for Weather {
    fn default() -> Self {
        Self::fair()
    }
}

impl Weather {
    /// A still, clear, mild moment: what a world with no weather model
    /// has.
    pub fn fair() -> Self {
        Self {
            kind: WeatherKind::Clear,
            cloud_cover: 0.0,
            rain_mm_h: 0.0,
            visibility_m: 40_000.0,
            wind_east_m_s: 0.0,
            wind_north_m_s: 0.0,
            gust_m_s: 0.0,
            temperature_c: 20.0,
            humidity: 0.5,
            wetness: 0.0,
            lightning_per_min: 0.0,
            sea_c: 17.0,
            low_cloud: LowCloud::NONE,
            land: LandWind::NONE,
            far_rain: FarRain::NONE,
        }
    }

    /// The wind speed 10 m above the ground, in metres per second.
    pub fn wind_speed_m_s(&self) -> f64 {
        self.wind_east_m_s.hypot(self.wind_north_m_s)
    }

    /// The compass bearing the wind blows from, in radians clockwise from
    /// north, 0 up to a full turn. Still air gives 0.
    pub fn wind_from_rad(&self) -> f64 {
        if self.wind_speed_m_s() < 1e-9 {
            return 0.0;
        }
        (-self.wind_east_m_s)
            .atan2(-self.wind_north_m_s)
            .rem_euclid(std::f64::consts::TAU)
    }

    /// The nearest of the eight compass points to where the wind blows from,
    /// in words.
    pub fn wind_from(&self) -> &'static str {
        compass(self.wind_from_rad())
    }

    /// The velocity of the air at a height above the ground, as metres
    /// per second east and north. Wind is slower near the ground and
    /// faster aloft, and as the land here bends it.
    pub fn wind_at_height_m_s(&self, height_m: f64) -> (f64, f64) {
        let height = height_m.clamp(1.0, WIND_SHEAR_CEILING_M);
        let factor = (height / WIND_REFERENCE_HEIGHT_M).powf(WIND_SHEAR_EXPONENT);
        let factor = factor * self.land.at_height(height_m).0;
        (self.wind_east_m_s * factor, self.wind_north_m_s * factor)
    }

    /// How fast the air rises at a height above the ground, in metres per second: up a slope
    /// that the wind blows against. Less than 0 where it comes down.
    pub fn updraft_m_s(&self, height_m: f64) -> f64 {
        self.wind_speed_m_s() * self.land.at_height(height_m).1
    }

    /// The share of a dry road's grip that tyres and shoes keep, 0 to 1.
    pub fn grip(&self) -> f64 {
        1.0 - WET_GRIP_LOSS * self.wetness.clamp(0.0, 1.0)
    }

    /// The share of the sun's light that reaches the ground through the
    /// cloud, 0 to 1.
    pub fn sunlight(&self) -> f64 {
        1.0 - CLOUD_LIGHT_LOSS * self.cloud_cover.clamp(0.0, 1.0).powf(1.5)
    }

    /// The share of the people who would be outdoors in fair weather that
    /// still are, 0 to 1: rain, great heat and cold keep people in.
    pub fn outdoor_share(&self) -> f64 {
        let rain = (self.rain_mm_h / RAIN_THAT_EMPTIES_STREETS_MM_H).clamp(0.0, 1.0);
        let off_comfort = ((self.temperature_c - COMFORT_C).abs() / DISCOMFORT_SPAN_C).min(1.0);
        ((1.0 - RAIN_KEEPS_IN * rain) * (1.0 - 0.5 * off_comfort * off_comfort)).clamp(0.0, 1.0)
    }

    /// The height of the waves this wind raises on open water, trough to
    /// crest, in metres.
    pub fn wave_height_m(&self) -> f64 {
        let speed = self.wind_speed_m_s();
        (CALM_WAVE_M + WAVE_PER_WIND_SQUARED * speed * speed).min(HIGHEST_WAVE_M)
    }

    /// The weather in a short line for a display or a person's remark,
    /// such as "rain, 14 °C, wind 9 m/s from the south".
    pub fn words(&self) -> String {
        let speed = self.wind_speed_m_s();
        if speed < 0.5 {
            format!(
                "{}, {:.0} °C, still air",
                self.kind.words(),
                self.temperature_c
            )
        } else {
            format!(
                "{}, {:.0} °C, wind {:.0} m/s from the {}",
                self.kind.words(),
                self.temperature_c,
                speed,
                compass(self.wind_from_rad())
            )
        }
    }
}

/// The nearest of the eight compass points to a bearing in radians
/// clockwise from north.
fn compass(bearing_rad: f64) -> &'static str {
    const POINTS: [&str; 8] = [
        "north",
        "north-east",
        "east",
        "south-east",
        "south",
        "south-west",
        "west",
        "north-west",
    ];
    let turn = bearing_rad.rem_euclid(std::f64::consts::TAU) / std::f64::consts::TAU;
    POINTS[((turn * 8.0).round() as usize) % 8]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wind_from_the_west_blows_east() {
        let weather = Weather {
            wind_east_m_s: 6.0,
            ..Weather::fair()
        };
        assert!((weather.wind_from_rad() - 270.0_f64.to_radians()).abs() < 1e-9);
        assert!(
            weather.words().contains("from the west"),
            "{}",
            weather.words()
        );
    }

    #[test]
    fn wind_is_faster_aloft() {
        let weather = Weather {
            wind_north_m_s: 5.0,
            ..Weather::fair()
        };
        let low = weather.wind_at_height_m_s(2.0).1;
        let high = weather.wind_at_height_m_s(500.0).1;
        assert!(low < 5.0 && high > 8.0, "{low} {high}");
    }

    #[test]
    fn rain_empties_streets_and_wet_roads_lose_grip() {
        let fair = Weather::fair();
        let rain = Weather {
            kind: WeatherKind::Rain,
            rain_mm_h: 5.0,
            wetness: 1.0,
            cloud_cover: 1.0,
            ..Weather::fair()
        };
        assert!(rain.outdoor_share() < 0.4 * fair.outdoor_share());
        assert!((rain.grip() - 0.7).abs() < 1e-9);
        assert!(rain.sunlight() < 0.3);
        assert_eq!(fair.grip(), 1.0);
    }

    #[test]
    fn a_gale_raises_the_sea() {
        let gale = Weather {
            wind_east_m_s: 12.0,
            ..Weather::fair()
        };
        assert!(gale.wave_height_m() > 3.0);
        assert!(Weather::fair().wave_height_m() < 0.5);
    }
}
