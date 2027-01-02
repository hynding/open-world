//! A region's climate: what the weather averages to, month by month.

use crate::Coast;
use ow_ocean::{SAMPLE_TIDE, TidePart};

/// One month's averages.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Month {
    /// The average of each day's highest temperature at the coast, in
    /// degrees Celsius.
    pub high_c: f64,
    /// The average of each day's lowest temperature at the coast, in
    /// degrees Celsius.
    pub low_c: f64,
    /// The average number of days with rain in the month.
    pub rain_days: f64,
    /// The average rain in the month, in millimetres.
    pub rain_mm: f64,
    /// The chance, 0 to 1, that a dry day starts under low cloud off the
    /// sea.
    pub marine_layer: f64,
    /// The chance, 0 to 1, that a day has a hot dry wind off the land.
    pub offshore: f64,
    /// The chance, 0 to 1, that a dry day is a heat wave.
    pub heat_wave: f64,
    /// The temperature of the sea surface, in degrees Celsius.
    pub sea_c: f64,
}

/// A region's climate.
#[derive(Debug, Clone, PartialEq)]
pub struct Climate {
    /// The region's name.
    pub name: String,
    /// The twelve months, January first.
    pub months: [Month; 12],
    /// The region's longitude, in degrees east. It sets the local solar
    /// time, which is what the daily cycle follows.
    pub longitude_deg: f64,
    /// The compass bearing the daytime sea breeze blows from, in radians
    /// clockwise from north.
    pub breeze_from_rad: f64,
    /// The speed of the sea breeze at its afternoon peak, 10 m above the
    /// ground, in metres per second.
    pub breeze_m_s: f64,
    /// The compass bearing the hot dry wind blows from, in radians
    /// clockwise from north.
    pub offshore_from_rad: f64,
    /// The compass bearing storm winds blow from, in radians clockwise
    /// from north.
    pub storm_from_rad: f64,
    /// How much warmer an afternoon is for each kilometre inland, up to
    /// [`Climate::INLAND_LIMIT_KM`], in degrees Celsius per kilometre.
    pub inland_warming_c_per_km: f64,
    /// Where the land ends.
    pub coast: Coast,
    /// The compass bearing that changes of the weather come from, in
    /// radians clockwise from north.
    pub fronts_from_rad: f64,
    /// How fast changes of the weather cross the region, in metres per
    /// second.
    pub fronts_m_s: f64,
    /// What the tide on the coast is made of, as published for the nearest gauge.
    pub tide: &'static [TidePart],
}

impl Climate {
    /// The distance from the coast beyond which afternoons stop getting
    /// warmer, in kilometres.
    pub const INLAND_LIMIT_KM: f64 = 15.0;

    /// A dry-summer coast that faces south-west at 34 degrees north, for tests, for checks
    /// and for a world that brings no climate of its own: a little rain in winter, low cloud
    /// off the sea in early summer, and now and then a hot wind off the land. A world of a
    /// real place gives its own.
    pub fn sample() -> Self {
        let month =
            |high_c, low_c, rain_days, rain_mm, marine_layer, offshore, heat_wave, sea_c| Month {
                high_c,
                low_c,
                rain_days,
                rain_mm,
                marine_layer,
                offshore,
                heat_wave,
                sea_c,
            };
        Self {
            name: "Sample coast".to_owned(),
            months: [
                month(18.3, 9.8, 6.0, 75.0, 0.15, 0.10, 0.0, 14.5),
                month(18.2, 10.3, 6.2, 85.0, 0.15, 0.08, 0.0, 14.5),
                month(18.3, 11.2, 5.0, 55.0, 0.20, 0.05, 0.0, 15.0),
                month(19.2, 12.4, 2.8, 18.0, 0.35, 0.03, 0.01, 15.5),
                month(19.8, 14.2, 1.2, 6.0, 0.60, 0.01, 0.01, 17.0),
                month(21.2, 16.0, 0.6, 2.0, 0.70, 0.0, 0.02, 18.5),
                month(23.0, 17.6, 0.3, 0.5, 0.55, 0.0, 0.04, 19.5),
                month(23.8, 18.1, 0.3, 1.0, 0.45, 0.0, 0.05, 20.5),
                month(23.9, 17.5, 0.8, 4.0, 0.35, 0.03, 0.07, 20.0),
                month(23.0, 15.4, 1.8, 14.0, 0.25, 0.08, 0.05, 19.0),
                month(21.0, 12.2, 3.0, 25.0, 0.15, 0.10, 0.01, 17.0),
                month(18.6, 9.8, 5.0, 55.0, 0.12, 0.12, 0.0, 15.5),
            ],
            longitude_deg: -118.5,
            breeze_from_rad: 250.0_f64.to_radians(),
            breeze_m_s: 5.5,
            offshore_from_rad: 40.0_f64.to_radians(),
            storm_from_rad: 170.0_f64.to_radians(),
            inland_warming_c_per_km: 0.5,
            coast: Coast::sample(),
            fronts_from_rad: 290.0_f64.to_radians(),
            fronts_m_s: 11.0,
            tide: SAMPLE_TIDE,
        }
    }

    /// The averages at a point in the year, blended between the middles
    /// of the two nearest months so that nothing jumps at a month's end.
    /// `month` runs from 1 to 12 and `part` is how far through the month
    /// the day is, 0 to 1.
    pub fn averages(&self, month: u32, part: f64) -> Month {
        let index = (month.clamp(1, 12) - 1) as usize;
        let part = part.clamp(0.0, 1.0);
        let (from, to, t) = if part < 0.5 {
            ((index + 11) % 12, index, part + 0.5)
        } else {
            (index, (index + 1) % 12, part - 0.5)
        };
        let (a, b) = (self.months[from], self.months[to]);
        let mix = |x: f64, y: f64| x + (y - x) * t;
        Month {
            high_c: mix(a.high_c, b.high_c),
            low_c: mix(a.low_c, b.low_c),
            rain_days: mix(a.rain_days, b.rain_days),
            rain_mm: mix(a.rain_mm, b.rain_mm),
            marine_layer: mix(a.marine_layer, b.marine_layer),
            offshore: mix(a.offshore, b.offshore),
            heat_wave: mix(a.heat_wave, b.heat_wave),
            sea_c: mix(a.sea_c, b.sea_c),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_middle_of_a_month_has_that_months_averages() {
        let climate = Climate::sample();
        assert_eq!(climate.averages(7, 0.5), climate.months[6]);
    }

    #[test]
    fn a_months_end_meets_the_next_months_start() {
        let climate = Climate::sample();
        let end = climate.averages(12, 1.0);
        let start = climate.averages(1, 0.0);
        assert!((end.high_c - start.high_c).abs() < 1e-9);
        assert!((end.rain_mm - start.rain_mm).abs() < 1e-9);
    }
}
