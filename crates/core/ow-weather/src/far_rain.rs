//! Rain that falls some way off, before it comes and after it has gone by.

use crate::{Site, WeatherModel};
use ow_sky::WorldTime;

/// How far off the rain is looked at, in metres toward where the weather comes from; less than
/// 0 is where it goes to. Rain farther off than this is lost in the haze.
pub const FAR_RAIN_M: [f64; 6] = [-26_000.0, -16_000.0, -9_000.0, 9_000.0, 16_000.0, 26_000.0];

/// How hard it rains some way off, which is seen as grey curtains under the cloud.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct FarRain {
    /// Where the weather comes from, in radians clockwise from north.
    pub from_rad: f64,
    /// The rain at each of [`FAR_RAIN_M`], in millimetres per hour.
    pub mm_h: [f64; FAR_RAIN_M.len()],
}

impl FarRain {
    /// None anywhere.
    pub const NONE: Self = Self {
        from_rad: 0.0,
        mm_h: [0.0; FAR_RAIN_M.len()],
    };
}

impl WeatherModel {
    /// The rain some way off from a place: the front that crosses the region is earlier toward
    /// where it comes from.
    pub fn far_rain(&self, time: WorldTime, site: Site) -> FarRain {
        let climate = self.climate();
        let scale = self.rules().place_scale.clamp(0.0, 1.0);
        let per_m = scale / climate.fronts_m_s.max(1.0);
        let mm_h = FAR_RAIN_M.map(|away_m| self.rain_mm_h(time, site.late_s - away_m * per_m));
        if mm_h.iter().all(|rain| *rain <= 0.0) {
            return FarRain::NONE;
        }
        FarRain {
            from_rad: climate.fronts_from_rad,
            mm_h,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Climate, WeatherRules};

    #[test]
    fn rain_is_seen_on_the_side_it_comes_from_and_then_where_it_goes() {
        let model = WeatherModel::new(Climate::santa_monica(), 2024, WeatherRules::default());
        let site = model.site(34.01_f64.to_radians(), -118.5_f64.to_radians(), 5.0);
        let (mut comes, mut goes) = (0, 0);
        for quarter in 0..24 * 4 * 60 {
            let time =
                WorldTime::from_utc(2024, 1, 5, 0, 0, 0.0).plus_seconds(f64::from(quarter) * 900.0);
            let here = model.at(time, site).rain_mm_h;
            let far = model.far_rain(time, site);
            let [.., west] = far.mm_h;
            let [east, ..] = far.mm_h;
            if here == 0.0 && west > 0.5 && east == 0.0 {
                comes += 1;
                // It rains here before long.
                let later = model.at(time.plus_seconds(3_600.0), site).rain_mm_h;
                assert!(later > 0.0, "the rain never came");
            }
            goes += u32::from(here == 0.0 && east > 0.5 && west == 0.0);
        }
        assert!(comes > 0 && goes > 0, "{comes} came, {goes} went");
    }

    #[test]
    fn the_same_weather_everywhere_has_nothing_to_see_far_off() {
        let rules = WeatherRules {
            place_scale: 0.0,
            ..WeatherRules::default()
        };
        let model = WeatherModel::new(Climate::santa_monica(), 2024, rules);
        let site = model.site(34.01_f64.to_radians(), -118.5_f64.to_radians(), 5.0);
        for hour in 0..24 * 40 {
            let time =
                WorldTime::from_utc(2024, 1, 5, 0, 0, 0.0).plus_seconds(f64::from(hour) * 3_600.0);
            let here = model.at(time, site).rain_mm_h;
            assert_eq!(model.far_rain(time, site).mm_h, [here; 6]);
        }
    }
}
