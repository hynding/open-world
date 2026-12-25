//! The water in the soil, and what grows on it, day by day.

use crate::food::Numbers;
use ow_math::smoothstep;
use ow_rules::rule_struct;
use ow_sky::WorldTime;
use ow_weather::{DayWeather, WeatherModel};
use std::f64::consts::TAU;

/// How much water the top of the soil holds, in millimetres: what grass
/// and seedlings drink.
const TOPSOIL_MM: f64 = 40.0;
/// How much water the soil below holds, in millimetres: what shrubs and
/// trees drink.
const SUBSOIL_MM: f64 = 160.0;
/// The share of the day's evaporation taken from full topsoil.
const TOPSOIL_LOSS: f64 = 0.9;
/// The share of the day's evaporation taken from full subsoil.
const SUBSOIL_LOSS: f64 = 0.35;
/// How many days before a start the account is opened, so that what it
/// opened with no longer matters.
const RUN_UP_DAYS: i64 = 730;
/// How long grass takes to turn most of the way green after rain, in days.
const GRASS_GREENS_DAYS: f64 = 12.0;
/// How long grass takes to turn most of the way to straw, in days.
const GRASS_BROWNS_DAYS: f64 = 16.0;
/// How long scrub takes to put on or drop most of its leaf, in days.
const SCRUB_TURNS_DAYS: f64 = 30.0;
/// The topsoil's share of water at which grass starts to grow, and at which
/// it is as green as it gets.
const GRASS_DRINKS: (f64, f64) = (0.12, 0.42);
/// The same for the leaves of scrub, of the soil as a whole.
const SCRUB_DRINKS: (f64, f64) = (0.08, 0.4);
/// The days in a year.
const YEAR_DAYS: f64 = 365.25;
/// The day of the year with the most sun, north of the equator.
const MIDSUMMER_DAY: f64 = 172.0;
/// The strength of sunlight above the air at latitude 34 north, as the
/// water it could evaporate in a day in millimetres: its average over the
/// year, and how far midsummer is above that.
const SUN_MM: (f64, f64) = (12.5, 4.6);
/// The factor and the offset, in degrees Celsius, of Hargreaves' formula
/// for evaporation from the day's temperatures.
const HARGREAVES: (f64, f64) = (0.0023, 17.8);

rule_struct! {
    /// How living things follow the weather.
    pub struct EcologyRules under "ecology" {
        /// How many wild plants there are, against what is usual; 0 for
        /// none.
        plants: 1.0,
        /// 1 has plants follow the season and the rain; 0 keeps them as
        /// they are in a green spring.
        seasons: 1.0,
        /// The water the soil loses in a day is multiplied by this: above
        /// 1 is a drought, whatever the rain does.
        drying: 1.0,
        /// 1 has the number of animals follow what there is to eat; 0
        /// keeps it as usual.
        food_web: 1.0,
    }
}

/// How the land stands on a day. Every number is a share, 0 to 1.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Growth {
    /// The water in the top of the soil.
    pub topsoil: f64,
    /// The water in the soil below.
    pub subsoil: f64,
    /// How green the grass is: 0 is straw.
    pub grass: f64,
    /// How much of its leaf the scrub carries.
    pub scrub: f64,
}

impl Default for Growth {
    fn default() -> Self {
        Self::SPRING
    }
}

impl Growth {
    /// A green spring after good rain.
    pub const SPRING: Growth = Growth {
        topsoil: 0.6,
        subsoil: 0.8,
        grass: 1.0,
        scrub: 1.0,
    };

    /// The land as four bytes, to be sent to others.
    pub fn to_bytes(self) -> [u8; 4] {
        [self.topsoil, self.subsoil, self.grass, self.scrub]
            .map(|share| (share.clamp(0.0, 1.0) * 255.0).round() as u8)
    }

    /// The land from its four bytes.
    pub fn from_bytes(bytes: [u8; 4]) -> Self {
        let [topsoil, subsoil, grass, scrub] = bytes.map(|byte| f64::from(byte) / 255.0);
        Self {
            topsoil,
            subsoil,
            grass,
            scrub,
        }
    }

    fn after(mut self, day: DayWeather, drying: f64) -> Self {
        let sun_mm =
            SUN_MM.0 + SUN_MM.1 * (TAU * (day.day_of_year - MIDSUMMER_DAY) / YEAR_DAYS).cos();
        let middle_c = (day.high_c + day.low_c) / 2.0;
        let swing_c = (day.high_c - day.low_c).max(1.0);
        let dries_mm = (HARGREAVES.0 * sun_mm * (middle_c + HARGREAVES.1) * swing_c.sqrt())
            .max(0.0)
            * drying.max(0.0);

        let mut top_mm = self.topsoil * TOPSOIL_MM;
        let mut sub_mm = self.subsoil * SUBSOIL_MM;
        top_mm = (top_mm - dries_mm * TOPSOIL_LOSS * self.topsoil).max(0.0) + day.rain_mm.max(0.0);
        sub_mm = (sub_mm - dries_mm * SUBSOIL_LOSS * self.subsoil).max(0.0);
        // What the top cannot hold sinks in, and what the soil below
        // cannot hold runs off.
        sub_mm = (sub_mm + (top_mm - TOPSOIL_MM).max(0.0)).min(SUBSOIL_MM);
        self.topsoil = top_mm.min(TOPSOIL_MM) / TOPSOIL_MM;
        self.subsoil = sub_mm / SUBSOIL_MM;

        let toward =
            |now: f64, wanted: f64, days: f64| now + (wanted - now) * (1.0 - (-1.0 / days).exp());
        let grass = smoothstep(GRASS_DRINKS.0, GRASS_DRINKS.1, self.topsoil);
        let turns = if grass > self.grass {
            GRASS_GREENS_DAYS
        } else {
            GRASS_BROWNS_DAYS
        };
        self.grass = toward(self.grass, grass, turns);
        let drinks = 0.3 * self.topsoil + 0.7 * self.subsoil;
        let scrub = smoothstep(SCRUB_DRINKS.0, SCRUB_DRINKS.1, drinks);
        self.scrub = toward(self.scrub, scrub, SCRUB_TURNS_DAYS);
        self
    }
}

/// What a plant's looks follow: the time of year and how the land stands.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Season {
    /// The day of the year, from 0 on 1 January.
    pub day_of_year: f64,
    /// How the land stands.
    pub growth: Growth,
}

impl Season {
    /// The middle of a green April.
    pub const SPRING: Season = Season {
        day_of_year: 100.0,
        growth: Growth::SPRING,
    };

    /// How far through a yearly spell the day is, 0 outside it and 1 in the
    /// middle, for a spell that starts and ends on the days given. One that
    /// ends before it starts runs over the new year.
    pub fn during(&self, starts: f64, ends: f64) -> f64 {
        let length = (ends - starts).rem_euclid(YEAR_DAYS);
        let into = (self.day_of_year - starts).rem_euclid(YEAR_DAYS);
        if length <= 0.0 || into > length {
            return 0.0;
        }
        let edge = (length * 0.3).max(1.0);
        smoothstep(0.0, edge, into) * smoothstep(0.0, edge, length - into)
    }
}

/// The account of the land, kept from day to day.
///
/// How the land stands on a day follows from the weather of the two years
/// before it, which the weather model knows for every day. So it is worked
/// out, not saved, and is the same on every machine.
#[derive(Debug, Clone, PartialEq)]
pub struct YearModel {
    rules: EcologyRules,
    /// The first day whose weather the rules may hold to one kind. Before
    /// it the climate's own weather counts.
    starts: Option<i64>,
    /// The last day taken in.
    day: Option<i64>,
    growth: Growth,
    numbers: Numbers,
}

impl YearModel {
    /// An account not yet opened.
    pub fn new(rules: EcologyRules) -> Self {
        Self {
            rules,
            starts: None,
            day: None,
            growth: Growth::SPRING,
            numbers: Numbers::usual(),
        }
    }

    /// The rules in force.
    pub fn rules(&self) -> &EcologyRules {
        &self.rules
    }

    /// Brings the account up to the day a moment is in. Returns whether it
    /// changed. The first call, and one for an earlier day, open it afresh.
    pub fn advance(&mut self, weather: &WeatherModel, time: WorldTime) -> bool {
        let today = weather.local_day(time);
        if self.day == Some(today) {
            return false;
        }
        let starts = *self.starts.get_or_insert(today);
        let last = match self.day {
            Some(day) if day < today && today - day <= RUN_UP_DAYS => day,
            _ => {
                self.growth = Growth::SPRING;
                self.numbers = Numbers::usual();
                today - RUN_UP_DAYS
            }
        };
        // The land as it stands this morning is what the days before left.
        for day in last..today {
            let day = weather.day(day, day >= starts);
            self.growth = self.growth.after(day, self.rules.drying);
            self.numbers = self.numbers.after(day.day_of_year, &self.growth);
        }
        self.day = Some(today);
        true
    }

    /// How the land stands.
    pub fn growth(&self) -> Growth {
        if self.rules.seasons > 0.0 {
            self.growth
        } else {
            Growth::SPRING
        }
    }

    /// How many animals there are, against what is usual.
    pub fn numbers(&self) -> Numbers {
        if self.rules.food_web > 0.0 {
            self.numbers
        } else {
            Numbers::usual()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Creature;
    use ow_weather::{Climate, WeatherKind, WeatherRules};

    fn weather(rules: WeatherRules) -> WeatherModel {
        WeatherModel::new(Climate::santa_monica(), 2024, rules)
    }

    fn noon(year: i32, month: u32, day: u32) -> WorldTime {
        WorldTime::from_utc(year, month, day, 20, 0, 0.0)
    }

    fn on(weather: &WeatherModel, time: WorldTime) -> YearModel {
        let mut model = YearModel::new(EcologyRules::default());
        assert!(model.advance(weather, time));
        model
    }

    /// The average of something on the same date over twelve years.
    fn usually(month: u32, of: impl Fn(&YearModel) -> f64) -> f64 {
        let weather = weather(WeatherRules::default());
        (2010..2022)
            .map(|year| of(&on(&weather, noon(year, month, 15))))
            .sum::<f64>()
            / 12.0
    }

    #[test]
    fn hills_are_green_after_winter_and_straw_by_late_summer() {
        let grass = |month| usually(month, |model| model.growth().grass);
        let (march, september) = (grass(3), grass(9));
        assert!(march > 0.6, "March {march}");
        assert!(september < 0.1, "September {september}");
        // Scrub, with deeper roots, holds its leaf for longer.
        let scrub = |month| usually(month, |model| model.growth().scrub);
        assert!(scrub(6) > grass(6) + 0.1, "{} {}", scrub(6), grass(6));
        assert!(scrub(10) < scrub(3) - 0.2, "{} {}", scrub(10), scrub(3));
    }

    #[test]
    fn a_drought_leaves_the_land_bare_and_feeds_fewer() {
        let dry = weather(WeatherRules {
            rain_scale: 0.15,
            ..WeatherRules::default()
        });
        let usual = weather(WeatherRules::default());
        let spring = noon(2024, 4, 1);
        let (dry, usual) = (on(&dry, spring), on(&usual, spring));
        assert!(dry.growth().grass < 0.3 * usual.growth().grass);
        assert!(dry.growth().scrub < 0.5 * usual.growth().scrub);
        for creature in [Creature::Rabbit, Creature::Deer, Creature::Coyote] {
            let (few, many) = (dry.numbers().of(creature), usual.numbers().of(creature));
            assert!(few < 0.9 * many, "{creature:?}: {few} against {many}");
        }
    }

    #[test]
    fn going_a_day_at_a_time_or_all_at_once_is_the_same() {
        let weather = weather(WeatherRules::default());
        let mut slow = on(&weather, noon(2024, 1, 1));
        for day in 0..60 {
            slow.advance(
                &weather,
                noon(2024, 1, 1).plus_seconds(f64::from(day) * 86_400.0),
            );
        }
        let mut quick = on(&weather, noon(2024, 1, 1));
        quick.advance(&weather, noon(2024, 1, 1).plus_seconds(59.0 * 86_400.0));
        assert_eq!(slow, quick);
        assert!(!quick.advance(&weather, noon(2024, 2, 29)));
    }

    #[test]
    fn weather_held_by_the_rules_counts_only_from_the_start() {
        let mut held = weather(WeatherRules::default());
        let free = on(&held, noon(2024, 9, 21));
        held.hold(Some(WeatherKind::Storm));
        let mut stormy = on(&held, noon(2024, 9, 21));
        assert_eq!(stormy.growth(), free.growth());
        // Three weeks of storm turn the hills green.
        stormy.advance(&held, noon(2024, 10, 12));
        assert!(stormy.growth().grass > free.growth().grass + 0.5);
    }

    #[test]
    fn the_rules_can_keep_it_spring_and_the_animals_as_usual() {
        let weather = weather(WeatherRules::default());
        let mut model = YearModel::new(EcologyRules {
            seasons: 0.0,
            food_web: 0.0,
            ..EcologyRules::default()
        });
        model.advance(&weather, noon(2024, 9, 21));
        assert_eq!(model.growth(), Growth::SPRING);
        assert_eq!(model.numbers(), Numbers::usual());
    }

    #[test]
    fn growth_survives_being_sent() {
        let growth = Growth {
            topsoil: 0.2,
            subsoil: 0.4,
            grass: 0.6,
            scrub: 1.0,
        };
        assert_eq!(Growth::from_bytes(growth.to_bytes()), growth);
    }

    #[test]
    fn a_spell_may_run_over_the_new_year() {
        let on = |day_of_year| Season {
            day_of_year,
            growth: Growth::SPRING,
        };
        assert_eq!(on(180.0).during(330.0, 40.0), 0.0);
        assert!(on(2.0).during(330.0, 40.0) > 0.9);
        assert!(on(331.0).during(330.0, 40.0) < 0.1);
    }
}
