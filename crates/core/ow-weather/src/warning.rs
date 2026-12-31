//! Weather that people are warned of before it comes.

use crate::{Site, Weather, WeatherModel};
use ow_rules::rule_struct;
use ow_sky::WorldTime;

/// The number of seconds in an hour.
const SECONDS_PER_HOUR: f64 = 3_600.0;
/// In what steps the hours to come are looked through, in hours.
const STEP_HOURS: f64 = 0.5;

rule_struct! {
    /// When people are warned of the weather.
    pub struct WarningRules under "warnings" {
        /// 1 has phones tell of bad weather before it comes; 0 has them keep quiet.
        enabled: 1.0,
        /// How long before it comes, in hours.
        hours_ahead: 3.0,
        /// How far ahead its end is looked for, in hours: beyond that nobody says when.
        end_within_hours: 18.0,
        /// Lightning is told of from this many strikes a minute on.
        lightning_per_min: 0.3,
        /// Heavy rain is, from this rate on, in millimetres per hour.
        rain_mm_h: 4.5,
        /// Strong wind is, from gusts of this speed on, in metres per second.
        gust_m_s: 15.0,
        /// Fog is, when no more than this can be seen, in metres.
        visibility_m: 400.0,
        /// Great heat is, from this air temperature on, in degrees Celsius.
        heat_c: 33.0,
        /// High surf is, for whoever is near the sea, from waves of this height on, trough to
        /// crest, in metres.
        surf_m: 1.4,
        /// How far from the shore people are still told of it, in metres.
        surf_within_m: 1500.0,
    }
}

/// Weather that can hurt somebody.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Danger {
    /// Lightning, with the rain that comes with it.
    Lightning,
    /// Rain that fills creeks and streets.
    HeavyRain,
    /// Wind that takes hold of boats, kites and whoever flies.
    StrongWind,
    /// Fog in which nobody sees far.
    DenseFog,
    /// Heat that wears people out.
    GreatHeat,
    /// Waves that throw down whoever bathes or stands on the rocks.
    HighSurf,
}

impl Danger {
    /// Every danger, the worst first.
    pub const ALL: [Self; 6] = [
        Self::Lightning,
        Self::HeavyRain,
        Self::StrongWind,
        Self::HighSurf,
        Self::DenseFog,
        Self::GreatHeat,
    ];

    /// What it is called.
    pub fn words(self) -> &'static str {
        match self {
            Self::Lightning => "lightning",
            Self::HeavyRain => "heavy rain",
            Self::StrongWind => "strong wind",
            Self::DenseFog => "dense fog",
            Self::GreatHeat => "great heat",
            Self::HighSurf => "high surf",
        }
    }

    /// What somebody had better do about it.
    pub fn advice(self) -> &'static str {
        match self {
            Self::Lightning => "Get out of the water and off open ground.",
            Self::HeavyRain => "Keep out of creeks and canyons.",
            Self::StrongWind => "Leave boats, wings and kites alone.",
            Self::DenseFog => "Drive slowly.",
            Self::GreatHeat => "Drink enough and keep to the shade.",
            Self::HighSurf => "Stay out of the sea and off the rocks.",
        }
    }
}

/// A danger to come, or that is there.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Warning {
    /// What it is.
    pub danger: Danger,
    /// When it comes, or nothing if it is there already.
    pub from: Option<WorldTime>,
    /// When it is over, as far as anybody can say.
    pub until: Option<WorldTime>,
}

impl WarningRules {
    /// Whether this weather is dangerous in that way, where the sea is not looked at: high surf
    /// is a matter of the waves, see [`Self::is_high_surf`].
    pub fn is_danger(&self, danger: Danger, weather: &Weather) -> bool {
        match danger {
            Danger::Lightning => weather.lightning_per_min >= self.lightning_per_min.max(0.01),
            // Whoever is told of lightning is not told of its rain as well.
            Danger::HeavyRain => {
                weather.rain_mm_h >= self.rain_mm_h.max(0.1)
                    && !self.is_danger(Danger::Lightning, weather)
            }
            Danger::StrongWind => weather.gust_m_s >= self.gust_m_s.max(1.0),
            Danger::DenseFog => weather.visibility_m <= self.visibility_m,
            Danger::GreatHeat => weather.temperature_c >= self.heat_c,
            Danger::HighSurf => false,
        }
    }

    /// Whether waves of this height, in metres, are a danger to somebody at `site`.
    pub fn is_high_surf(&self, waves_m: f64, site: Site) -> bool {
        site.coast_m <= self.surf_within_m && waves_m >= self.surf_m.max(0.1)
    }

    /// What there is to warn somebody at `site` of now, the worst first. `waves_m` says how
    /// high the waves of the sea are, in metres, under a wind of so many metres per second.
    pub fn warnings(
        &self,
        model: &WeatherModel,
        now: WorldTime,
        site: Site,
        waves_m: &dyn Fn(f64) -> f64,
    ) -> Vec<Warning> {
        if self.enabled < 0.5 {
            return Vec::new();
        }
        let steps = |hours: f64| (hours.clamp(0.0, 48.0) / STEP_HOURS).ceil() as usize;
        let ahead = steps(self.hours_ahead);
        let at = |step: usize| now.plus_seconds(step as f64 * STEP_HOURS * SECONDS_PER_HOUR);
        let is_danger = |danger: Danger, weather: &Weather| {
            self.is_danger(danger, weather)
                || (danger == Danger::HighSurf
                    && self.is_high_surf(waves_m(weather.wind_speed_m_s()), site))
        };
        let to_come: Vec<Weather> = (0..=ahead).map(|step| model.at(at(step), site)).collect();
        Danger::ALL
            .into_iter()
            .filter_map(|danger| {
                let begins = to_come
                    .iter()
                    .position(|weather| is_danger(danger, weather))?;
                let last = begins + steps(self.end_within_hours);
                let ends =
                    (begins + 1..=last).find(|step| !is_danger(danger, &model.at(at(*step), site)));
                Some(Warning {
                    danger,
                    from: (begins > 0).then(|| at(begins)),
                    until: ends.map(at),
                })
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Climate, WeatherKind, WeatherRules};

    fn model() -> WeatherModel {
        WeatherModel::new(Climate::santa_monica(), 7, WeatherRules::default())
    }

    /// A sea that no wind raises.
    fn calm(_wind_m_s: f64) -> f64 {
        0.0
    }

    #[test]
    fn whoever_is_near_the_sea_is_told_of_high_surf_and_nobody_else() {
        let (mut model, rules) = (model(), WarningRules::default());
        let now = WorldTime::from_unix_seconds(1_726_948_440.0);
        model.hold(Some(WeatherKind::Clear));
        let shore = pier(&model);
        let inland = Site {
            coast_m: rules.surf_within_m + 1.0,
            ..shore
        };
        let told = |site, waves_m: f64| -> Vec<Danger> {
            let warnings = rules.warnings(&model, now, site, &|_| waves_m);
            warnings.iter().map(|warning| warning.danger).collect()
        };
        assert_eq!(told(shore, rules.surf_m + 0.1), [Danger::HighSurf]);
        assert_eq!(told(shore, rules.surf_m - 0.1), []);
        assert_eq!(told(inland, rules.surf_m + 0.1), []);
    }

    fn pier(model: &WeatherModel) -> Site {
        model.site(34.0085_f64.to_radians(), -118.4986_f64.to_radians(), 2.0)
    }

    #[test]
    fn a_strong_wind_is_told_of_before_it_comes_and_with_its_end() {
        let (model, rules) = (model(), WarningRules::default());
        let site = pier(&model);
        let start = WorldTime::from_unix_seconds(1_704_067_200.0);
        let blows = |at| rules.is_danger(Danger::StrongWind, &model.at(at, site));
        let comes = (0..24 * 365)
            .map(|hour| start.plus_seconds(f64::from(hour) * SECONDS_PER_HOUR))
            .find(|at| blows(*at) && !blows(at.plus_seconds(-2.0 * SECONDS_PER_HOUR)))
            .expect("a year without wind");
        let before = comes.plus_seconds(-2.0 * SECONDS_PER_HOUR);
        let warned = rules.warnings(&model, before, site, &calm);
        let wind = warned
            .iter()
            .find(|warning| warning.danger == Danger::StrongWind)
            .expect("nobody was warned");
        let from = wind.from.expect("it is not there yet");
        assert!((from.unix_seconds - comes.unix_seconds).abs() <= SECONDS_PER_HOUR);
        // Once it is there, it is told of as that.
        let there = rules.warnings(&model, comes, site, &calm);
        assert_eq!(there[0].danger, Danger::StrongWind);
        assert_eq!(there[0].from, None);
        // It blows for a day: its end is told once that is near.
        let late = comes.plus_seconds(16.0 * SECONDS_PER_HOUR);
        let until = rules.warnings(&model, late, site, &calm)[0].until;
        let until = until.expect("nobody says when it is over");
        assert!(!blows(until) && until.unix_seconds > late.unix_seconds);
        let quiet = WarningRules {
            enabled: 0.0,
            ..rules
        };
        assert!(quiet.warnings(&model, comes, site, &calm).is_empty());
    }

    #[test]
    fn fair_weather_is_no_danger_and_a_storm_is_told_of_once() {
        let mut model = model();
        let rules = WarningRules::default();
        let site = pier(&model);
        let now = WorldTime::from_unix_seconds(1_726_948_440.0);
        model.hold(Some(WeatherKind::Clear));
        assert_eq!(rules.warnings(&model, now, site, &calm), []);
        model.hold(Some(WeatherKind::Storm));
        let told: Vec<Danger> = rules
            .warnings(&model, now, site, &calm)
            .iter()
            .inspect(|warning| assert_eq!((warning.from, warning.until), (None, None)))
            .map(|warning| warning.danger)
            .collect();
        assert!(told.contains(&Danger::Lightning), "{told:?}");
        assert!(!told.contains(&Danger::HeavyRain), "{told:?}");
        model.hold(Some(WeatherKind::Fog));
        let told = rules.warnings(&model, now, site, &calm);
        assert!(told.iter().any(|it| it.danger == Danger::DenseFog));
    }
}
