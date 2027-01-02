//! The weather of any moment, made from a climate, a seed and the clock.
//!
//! Each local day is given a plan: a few spans, each of one kind of
//! weather. The plan is drawn from the month's averages with a generator
//! seeded by the day's number, so the plan for a day never depends on
//! which days were asked about before it. The weather of a moment is the
//! span it falls in, eased in from the span before over
//! [`TRANSITION_HOURS`], or [`RAIN_HOURS`] where it begins or ends to rain, with the daily cycle of temperature and sea
//! breeze and a gust laid on top.

use ow_math::SeededRng;
use ow_rules::rule_struct;
use ow_sky::WorldTime;

use crate::calendar::{civil_date, days_in_month};
use crate::state::blown_dust;
use crate::{Climate, Horizon, LandWind, LowCloud, Month, Weather, WeatherKind};

/// The number of seconds in an hour.
const SECONDS_PER_HOUR: f64 = 3_600.0;
/// The number of seconds in a day.
const SECONDS_PER_DAY: f64 = 86_400.0;
/// The degrees of longitude the sun crosses in an hour.
const DEGREES_PER_HOUR: f64 = 15.0;
/// How long one kind of weather takes to give way to the next, in hours.
const TRANSITION_HOURS: f64 = 1.5;
/// The same where rain begins, whose edge is seen coming, and where it ends, in hours.
const RAIN_HOURS: (f64, f64) = (0.4, 0.8);
/// Rain comes in spells: the number of days in one spell.
const SPELL_DAYS: i64 = 3;
/// The chance that a day inside a wet spell has rain.
const RAIN_IN_SPELL: f64 = 0.7;
/// The local hour at which the afternoon is warmest and the sea breeze
/// strongest.
const WARMEST_HOUR: f64 = 15.0;
/// The width of the afternoon sea breeze, in hours.
const BREEZE_WIDTH_HOURS: f64 = 3.5;
/// The share of the sea breeze that still blows at night.
const NIGHT_BREEZE_SHARE: f64 = 0.2;
/// The share of the daily temperature swing a full cover of cloud takes
/// away.
const CLOUD_DAMPING: f64 = 0.5;
/// How much colder the air is for each metre climbed, in degrees Celsius
/// per metre.
const LAPSE_C_PER_M: f64 = 0.0065;
/// How much cooler a night is for each kilometre inland, in degrees
/// Celsius per kilometre.
const INLAND_NIGHT_COOLING_C_PER_KM: f64 = 0.15;
/// How much drier the air is for each kilometre inland, as a share of
/// relative humidity per kilometre.
const INLAND_DRYING_PER_KM: f64 = 0.01;
/// The relative humidity at the coast on a fair night.
const COAST_NIGHT_HUMIDITY: f64 = 0.74;
/// How much of that humidity a fair afternoon takes away.
const AFTERNOON_DRYING: f64 = 0.14;
/// The rain rate that soaks the ground at once, in millimetres per hour.
const SOAKING_RAIN_MM_H: f64 = 1.5;
/// How long wet ground takes to lose about two thirds of its water, in
/// hours.
const DRYING_HOURS: f64 = 2.0;
/// How far back rain still matters to the ground, as ages in hours.
const WETNESS_AGES_HOURS: [f64; 8] = [0.0, 0.25, 0.5, 1.0, 2.0, 3.0, 4.5, 6.0];
/// The length of the slow swell of a gust, in seconds.
const GUST_SLOW_SECONDS: f64 = 9.0;
/// The length of the quick flutter of a gust, in seconds.
const GUST_QUICK_SECONDS: f64 = 2.3;
/// How far inland low cloud off the sea lies at its farthest, and where its
/// edge is when the coast is clear of it, in metres.
const LOW_CLOUD_REACH_M: f64 = 14_000.0;
const LOW_CLOUD_AT_SEA_M: f64 = -5_000.0;
/// How long it takes between the two, in hours, and how much of that is
/// left once the hour has come that the day's plan has the coast clear or
/// covered.
const LOW_CLOUD_MOVES_HOURS: f64 = 4.5;
const LOW_CLOUD_LATE_HOURS: f64 = 1.2;
/// How high its top is on average, by how much that varies, and how long
/// it takes to become another, in metres and hours.
const LOW_CLOUD_TOP_M: f64 = 340.0;
const LOW_CLOUD_TOP_VARIES_M: f64 = 90.0;
const LOW_CLOUD_TOP_HOURS: f64 = 9.0;
/// How high its underside is as a share of the top, where it is not fog.
const LOW_CLOUD_BASE_SHARE: f64 = 0.45;
/// The top of fog that lies on the ground, as a share of the same.
const FOG_TOP_SHARE: f64 = 0.45;
/// How far one sees within low cloud and under it, in metres.
const WITHIN_CLOUD_M: f64 = 220.0;
const UNDER_CLOUD_M: f64 = 8_000.0;
/// How far one sees through as much dust as the wind can carry, in metres.
const WITHIN_DUST_M: f64 = 2_500.0;
/// How much warmer the air is over the deck than under it, in degrees
/// Celsius, how much cooler low cloud keeps the ground, and how much more
/// humid it makes the air as a share.
const ABOVE_CLOUD_WARMER_C: f64 = 5.0;
const LOW_CLOUD_COOLER_C: f64 = 2.0;
const LOW_CLOUD_HUMID: f64 = 0.2;
/// The most that a change of the weather is early or late at a place, in
/// hours.
const FRONT_LATEST_HOURS: f64 = 3.0;
/// Rain below this rate is drizzle, in millimetres per hour.
const DRIZZLE_BELOW_MM_H: f64 = 1.5;
/// Rain at or above this rate is a storm, in millimetres per hour.
const STORM_FROM_MM_H: f64 = 7.0;

rule_struct! {
    /// How the weather may be bent away from the climate.
    pub struct WeatherRules under "weather" {
        /// A kind's number (see `WeatherKind::number`) to hold that
        /// weather all the time, or -1 to let the weather change.
        fixed: -1.0,
        /// Every wind speed is multiplied by this.
        wind_scale: 1.0,
        /// Every rain rate is multiplied by this.
        rain_scale: 1.0,
        /// The chance of a rainy day is multiplied by this.
        rain_frequency: 1.0,
        /// The chance of low cloud off the sea is multiplied by this.
        marine_layer_frequency: 1.0,
        /// The chance of a hot dry wind off the land is multiplied by
        /// this.
        offshore_frequency: 1.0,
        /// The chance of a heat wave is multiplied by this.
        heat_wave_frequency: 1.0,
        /// How much the weather differs from place to place: 1 as the
        /// real coast has it, 0 the same everywhere.
        place_scale: 1.0,
        /// How much hills, bluffs and buildings bend the wind near them: 1 as the
        /// real ones do, 0 not at all.
        land_wind: 1.0,
        /// The chance that a stroke of lightning near the players puts the
        /// power out for a while.
        strike_cuts_power: 0.08,
    }
}

/// Where a weather reading is taken.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Site {
    /// The distance inland from the coast, in metres; 0 at the shore and
    /// over the sea.
    pub coast_m: f64,
    /// The height of the ground above sea level, in metres.
    pub height_m: f64,
    /// How much later than elsewhere changes of the weather come here, in
    /// seconds; less than 0 is earlier.
    pub late_s: f64,
}

/// One span of a day's plan.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Span {
    /// The local hour the span starts at, 0 up to 24.
    start_hour: f64,
    /// The kind of weather.
    kind: WeatherKind,
    /// The rain rate, in millimetres per hour; 0 for dry kinds.
    rain_mm_h: f64,
    /// How strong this span is for its kind, around 1.
    strength: f64,
}

/// What a span of weather sets, before the daily cycle and the place are
/// laid on. Every field blends linearly from one span to the next.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Conditions {
    /// The share of the sky covered by all but the low cloud off the sea,
    /// 0 to 1.
    cloud: f64,
    /// How much of the low cloud there may be lies on the ground, 0 to 1.
    fogged: f64,
    /// The rain rate, in millimetres per hour.
    rain_mm_h: f64,
    /// The sight distance, in metres.
    visibility_m: f64,
    /// The eastward speed of the large-scale wind, in metres per second.
    wind_east_m_s: f64,
    /// The northward speed of the large-scale wind, in metres per second.
    wind_north_m_s: f64,
    /// The share of the sea breeze that blows, 0 to 1.
    breeze_share: f64,
    /// How far gusts swing the wind speed, as a share of it.
    gustiness: f64,
    /// Degrees Celsius added to the season's temperature.
    warmer_c: f64,
    /// Relative humidity added to the season's.
    more_humid: f64,
    /// Lightning strikes within sight in a minute.
    lightning_per_min: f64,
}

impl Conditions {
    fn blend(self, to: Conditions, t: f64) -> Conditions {
        let mix = |a: f64, b: f64| a + (b - a) * t;
        Conditions {
            cloud: mix(self.cloud, to.cloud),
            fogged: mix(self.fogged, to.fogged),
            rain_mm_h: mix(self.rain_mm_h, to.rain_mm_h),
            // Sight distance spans three orders of magnitude, so it is
            // blended by its logarithm: fog thickens evenly.
            visibility_m: mix(self.visibility_m.ln(), to.visibility_m.ln()).exp(),
            wind_east_m_s: mix(self.wind_east_m_s, to.wind_east_m_s),
            wind_north_m_s: mix(self.wind_north_m_s, to.wind_north_m_s),
            breeze_share: mix(self.breeze_share, to.breeze_share),
            gustiness: mix(self.gustiness, to.gustiness),
            warmer_c: mix(self.warmer_c, to.warmer_c),
            more_humid: mix(self.more_humid, to.more_humid),
            lightning_per_min: mix(self.lightning_per_min, to.lightning_per_min),
        }
    }
}

/// A whole local day's weather on the coast, for what follows it slowly.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DayWeather {
    /// The day of the year, from 0 on 1 January.
    pub day_of_year: f64,
    /// The day's rain, in millimetres.
    pub rain_mm: f64,
    /// The day's highest temperature, in degrees Celsius.
    pub high_c: f64,
    /// The day's lowest temperature, in degrees Celsius.
    pub low_c: f64,
}

/// A region's weather for all time.
#[derive(Debug, Clone, PartialEq)]
pub struct WeatherModel {
    climate: Climate,
    rules: WeatherRules,
    seed: u64,
}

impl WeatherModel {
    /// The weather of a climate. Equal seeds give equal weather.
    pub fn new(climate: Climate, seed: u64, rules: WeatherRules) -> Self {
        Self {
            climate,
            rules,
            seed,
        }
    }

    /// The climate the weather is drawn from.
    pub fn climate(&self) -> &Climate {
        &self.climate
    }

    /// The rules in force.
    pub fn rules(&self) -> &WeatherRules {
        &self.rules
    }

    /// Holds one kind of weather from now on, or with `None` lets the
    /// weather follow the climate again.
    pub fn hold(&mut self, kind: Option<WeatherKind>) {
        self.rules.fixed = kind.map_or(-1.0, |kind| f64::from(kind.number()));
    }

    /// Has the wind blow this many times as hard as the climate says from now on.
    pub fn set_wind_scale(&mut self, scale: f64) {
        self.rules.wind_scale = scale;
    }

    /// The local solar time of a moment, as seconds since 1 January 1970
    /// at the region's longitude.
    fn local_seconds(&self, time: WorldTime) -> f64 {
        time.unix_seconds + self.climate.longitude_deg / DEGREES_PER_HOUR * SECONDS_PER_HOUR
    }

    /// The hour of the local solar day at a moment, 0 up to 24.
    pub fn local_hour(&self, time: WorldTime) -> f64 {
        self.local_seconds(time).rem_euclid(SECONDS_PER_DAY) / SECONDS_PER_HOUR
    }

    /// The number of the local solar day a moment is in, counted from
    /// 1 January 1970.
    pub fn local_day(&self, time: WorldTime) -> i64 {
        (self.local_seconds(time) / SECONDS_PER_DAY).floor() as i64
    }

    /// The weather of a whole local day, by its number. With `held`, a kind
    /// of weather the rules hold lasts all of it; without, the day has the
    /// weather the climate gave it.
    pub fn day(&self, day: i64, held: bool) -> DayWeather {
        let month = self.averages(day);
        let spans = match self.held_span().filter(|_| held) {
            Some(span) => vec![span],
            None => self.plan(day),
        };
        let (mut rain_mm, mut warmer_c) = (0.0, 0.0);
        for (index, span) in spans.iter().enumerate() {
            let ends = spans.get(index + 1).map_or(24.0, |next| next.start_hour);
            let hours = (ends.min(24.0) - span.start_hour).max(0.0);
            rain_mm += span.rain_mm_h * hours;
            warmer_c += self.conditions(*span).warmer_c * hours / 24.0;
        }
        let date = civil_date(day);
        let months: u32 = (1..date.month)
            .map(|month| days_in_month(date.year, month))
            .sum();
        DayWeather {
            day_of_year: f64::from(months + date.day - 1),
            rain_mm: rain_mm * self.rules.rain_scale.max(0.0),
            high_c: month.high_c + warmer_c,
            low_c: month.low_c + warmer_c,
        }
    }

    /// The month's averages on a local day.
    fn averages(&self, day: i64) -> Month {
        let date = civil_date(day);
        let length = f64::from(days_in_month(date.year, date.month));
        self.climate
            .averages(date.month, (f64::from(date.day) - 0.5) / length)
    }

    /// The plan of a local day: its spans in order, the first starting at
    /// hour 0.
    fn plan(&self, day: i64) -> Vec<Span> {
        let month = self.averages(day);
        let date = civil_date(day);
        let base = SeededRng::new(self.seed);
        let mut rng = base.fork(day as u64);
        let dry = |start_hour: f64, kind: WeatherKind, strength: f64| Span {
            start_hour,
            kind,
            rain_mm_h: 0.0,
            strength,
        };
        let strength = rng.range(0.7, 1.3);

        if rng.chance((month.offshore * self.rules.offshore_frequency).clamp(0.0, 1.0)) {
            return vec![dry(0.0, WeatherKind::SantaAna, strength)];
        }

        // Rain comes in spells of a few days, as storms do, while the
        // number of rainy days in a month still averages to the table's.
        let per_day = (month.rain_days / f64::from(days_in_month(date.year, date.month))
            * self.rules.rain_frequency)
            .clamp(0.0, 1.0);
        let mut spell = base.fork(0x5EA5_0000 ^ day.div_euclid(SPELL_DAYS) as u64);
        let in_spell = spell.chance((per_day / RAIN_IN_SPELL).min(1.0));
        if in_spell && rng.chance(RAIN_IN_SPELL.max(per_day)) {
            let start = rng.range(0.0, 15.0);
            let hours = rng.range(3.0, 9.0);
            // The day's rain is spread around the month's average for a
            // rainy day, so a year's total comes out near the table's.
            let total_mm = month.rain_mm / month.rain_days.max(0.2) * rng.range(0.2, 1.8);
            let rate = total_mm / hours;
            let kind = if rate < DRIZZLE_BELOW_MM_H {
                WeatherKind::Drizzle
            } else if rate < STORM_FROM_MM_H {
                WeatherKind::Rain
            } else {
                WeatherKind::Storm
            };
            let wet = |start_hour: f64, kind: WeatherKind, rain_mm_h: f64| Span {
                start_hour,
                kind,
                rain_mm_h,
                strength,
            };
            let mut spans = vec![dry(0.0, WeatherKind::Overcast, strength)];
            if kind == WeatherKind::Storm {
                // A storm builds from rain, peaks and tails off; the three
                // parts together still hold the day's total.
                let third = hours / 3.0;
                spans.push(wet(start, WeatherKind::Rain, rate * 0.6));
                spans.push(wet(start + third, WeatherKind::Storm, rate * 1.8));
                spans.push(wet(start + 2.0 * third, WeatherKind::Rain, rate * 0.6));
            } else {
                spans.push(wet(start, kind, rate));
            }
            spans.push(dry(start + hours, WeatherKind::PartlyCloudy, strength));
            return spans;
        }

        if rng.chance((month.marine_layer * self.rules.marine_layer_frequency).clamp(0.0, 1.0)) {
            let morning = if rng.chance(0.3) {
                WeatherKind::Fog
            } else {
                WeatherKind::MarineLayer
            };
            let burn_off = rng.range(10.0, 14.0);
            let back = rng.range(19.5, 22.5);
            return vec![
                dry(0.0, morning, strength),
                dry(burn_off, WeatherKind::PartlyCloudy, strength),
                dry(burn_off + 2.0, WeatherKind::Clear, strength),
                dry(back, WeatherKind::MarineLayer, strength),
            ];
        }

        if rng.chance((month.heat_wave * self.rules.heat_wave_frequency).clamp(0.0, 1.0)) {
            return vec![dry(0.0, WeatherKind::HeatWave, strength)];
        }

        let draw = rng.next_f64();
        if draw < 0.55 {
            vec![dry(0.0, WeatherKind::Clear, strength)]
        } else if draw < 0.75 {
            vec![
                dry(0.0, WeatherKind::Clear, strength),
                dry(rng.range(11.0, 15.0), WeatherKind::PartlyCloudy, strength),
            ]
        } else if draw < 0.9 {
            vec![dry(0.0, WeatherKind::PartlyCloudy, strength)]
        } else {
            vec![dry(0.0, WeatherKind::Overcast, strength)]
        }
    }

    /// What a span sets.
    fn conditions(&self, span: Span) -> Conditions {
        let s = span.strength;
        let from = |bearing_rad: f64, speed_m_s: f64| {
            (
                -bearing_rad.sin() * speed_m_s,
                -bearing_rad.cos() * speed_m_s,
            )
        };
        let calm = Conditions {
            cloud: 0.05,
            fogged: 0.0,
            rain_mm_h: 0.0,
            visibility_m: 40_000.0,
            wind_east_m_s: 0.0,
            wind_north_m_s: 0.0,
            breeze_share: 1.0,
            gustiness: 0.15,
            warmer_c: 0.0,
            more_humid: 0.0,
            lightning_per_min: 0.0,
        };
        let storm_wind = |speed_m_s: f64| from(self.climate.storm_from_rad, speed_m_s * s);
        match span.kind {
            WeatherKind::Clear => calm,
            WeatherKind::PartlyCloudy => Conditions {
                cloud: 0.4,
                visibility_m: 30_000.0,
                ..calm
            },
            WeatherKind::Overcast => Conditions {
                cloud: 0.9,
                visibility_m: 20_000.0,
                warmer_c: -1.5,
                more_humid: 0.05,
                breeze_share: 0.8,
                ..calm
            },
            WeatherKind::MarineLayer => Conditions {
                // The deck itself is worked out by place.
                visibility_m: 40_000.0,
                breeze_share: 0.5,
                ..calm
            },
            WeatherKind::Fog => Conditions {
                fogged: 1.0,
                visibility_m: 40_000.0,
                breeze_share: 0.3,
                gustiness: 0.05,
                ..calm
            },
            WeatherKind::Drizzle => {
                let (east, north) = storm_wind(3.0);
                Conditions {
                    cloud: 1.0,
                    rain_mm_h: span.rain_mm_h,
                    visibility_m: 6_000.0,
                    wind_east_m_s: east,
                    wind_north_m_s: north,
                    breeze_share: 0.4,
                    gustiness: 0.2,
                    warmer_c: -2.0,
                    more_humid: 0.2,
                    ..calm
                }
            }
            WeatherKind::Rain => {
                let (east, north) = storm_wind(6.5);
                Conditions {
                    cloud: 1.0,
                    rain_mm_h: span.rain_mm_h,
                    visibility_m: 4_000.0,
                    wind_east_m_s: east,
                    wind_north_m_s: north,
                    breeze_share: 0.2,
                    gustiness: 0.35,
                    warmer_c: -2.5,
                    more_humid: 0.25,
                    ..calm
                }
            }
            WeatherKind::Storm => {
                let (east, north) = storm_wind(12.0);
                Conditions {
                    cloud: 1.0,
                    rain_mm_h: span.rain_mm_h,
                    visibility_m: 1_500.0,
                    wind_east_m_s: east,
                    wind_north_m_s: north,
                    breeze_share: 0.0,
                    gustiness: 0.5,
                    fogged: 0.0,
                    warmer_c: -3.0,
                    more_humid: 0.3,
                    lightning_per_min: 1.5 * s,
                }
            }
            WeatherKind::HeatWave => Conditions {
                cloud: 0.03,
                visibility_m: 25_000.0,
                warmer_c: 7.0 * s,
                more_humid: -0.2,
                breeze_share: 0.5,
                ..calm
            },
            WeatherKind::SantaAna => {
                let (east, north) = from(self.climate.offshore_from_rad, 11.0 * s);
                Conditions {
                    cloud: 0.0,
                    visibility_m: 60_000.0,
                    wind_east_m_s: east,
                    wind_north_m_s: north,
                    breeze_share: 0.0,
                    gustiness: 0.6,
                    warmer_c: 6.0 * s,
                    more_humid: -0.45,
                    ..calm
                }
            }
        }
    }

    /// The conditions and the named kind at a local time.
    fn conditions_at(&self, local_seconds: f64) -> (Conditions, WeatherKind) {
        if let Some(span) = self.held_span() {
            return (self.conditions(span), span.kind);
        }
        let day = (local_seconds / SECONDS_PER_DAY).floor() as i64;
        let hour = local_seconds.rem_euclid(SECONDS_PER_DAY) / SECONDS_PER_HOUR;
        let plan = self.plan(day);
        let index = plan
            .iter()
            .rposition(|span| span.start_hour <= hour)
            .unwrap_or(0);
        let Some(&now) = plan.get(index) else {
            return (self.conditions_of_nothing(), WeatherKind::Clear);
        };
        let before = if index > 0 {
            plan.get(index - 1).copied()
        } else {
            self.plan(day - 1).last().copied()
        };
        let into = hour - now.start_hour;
        let takes = |before: Span| {
            if now.kind.is_wet() {
                RAIN_HOURS.0
            } else if before.kind.is_wet() {
                RAIN_HOURS.1
            } else {
                TRANSITION_HOURS
            }
        };
        match before {
            Some(before) if into < takes(before) => {
                let t = into / takes(before);
                let eased = t * t * (3.0 - 2.0 * t);
                let kind = if eased < 0.5 { before.kind } else { now.kind };
                (
                    self.conditions(before).blend(self.conditions(now), eased),
                    kind,
                )
            }
            _ => (self.conditions(now), now.kind),
        }
    }

    /// Fair conditions, for a plan with no spans (which `plan` never
    /// gives).
    fn conditions_of_nothing(&self) -> Conditions {
        self.conditions(Span {
            start_hour: 0.0,
            kind: WeatherKind::Clear,
            rain_mm_h: 0.0,
            strength: 1.0,
        })
    }

    /// The weather the rules hold, if they hold any, as a span of a plan.
    fn held_span(&self) -> Option<Span> {
        let kind = self.fixed_kind()?;
        let rain_mm_h = match kind {
            WeatherKind::Drizzle => 0.8,
            WeatherKind::Rain => 4.0,
            WeatherKind::Storm => 14.0,
            _ => 0.0,
        };
        Some(Span {
            start_hour: 0.0,
            kind,
            rain_mm_h,
            strength: 1.0,
        })
    }

    /// The kind the rules hold the weather to, if they do.
    fn fixed_kind(&self) -> Option<WeatherKind> {
        if self.rules.fixed < 0.0 {
            return None;
        }
        WeatherKind::from_number(self.rules.fixed.round().clamp(0.0, 255.0) as u8)
    }

    /// The kind of weather at a moment.
    pub fn kind(&self, time: WorldTime) -> WeatherKind {
        self.conditions_at(self.local_seconds(time)).1
    }

    /// What the weather needs to know of a place: its latitude and longitude
    /// in radians and its height above the sea in metres.
    pub fn site(&self, latitude_rad: f64, longitude_rad: f64, height_m: f64) -> Site {
        let scale = self.rules.place_scale.clamp(0.0, 1.0);
        let climate = &self.climate;
        // A front from the west is in the east later.
        let away_m = -climate
            .coast
            .toward_m(latitude_rad, longitude_rad, climate.fronts_from_rad);
        let latest_s = FRONT_LATEST_HOURS * SECONDS_PER_HOUR;
        let late_s = away_m / climate.fronts_m_s.max(1.0);
        Site {
            coast_m: climate.coast.inland_m(latitude_rad, longitude_rad) * scale,
            height_m,
            late_s: late_s.clamp(-latest_s, latest_s) * scale,
        }
    }

    /// The low cloud off the sea over the region at a local time.
    fn low_cloud(&self, local_seconds: f64, fogged: f64) -> LowCloud {
        let reach_m = match self.fixed_kind() {
            Some(WeatherKind::MarineLayer | WeatherKind::Fog) => Some(LOW_CLOUD_REACH_M),
            Some(_) => None,
            None => self.low_cloud_reach_m(local_seconds),
        };
        let Some(reach_m) = reach_m else {
            return LowCloud::NONE;
        };
        let varies = self.noise(local_seconds / SECONDS_PER_HOUR / LOW_CLOUD_TOP_HOURS, 3);
        let top_m = LOW_CLOUD_TOP_M + LOW_CLOUD_TOP_VARIES_M * varies;
        LowCloud {
            reach_m,
            base_m: top_m * LOW_CLOUD_BASE_SHARE * (1.0 - fogged),
            top_m: top_m * (1.0 + (FOG_TOP_SHARE - 1.0) * fogged),
        }
    }

    /// How far inland low cloud lies at a local time, in metres, or `None`
    /// where it is not even near the coast. It comes in from the sea for
    /// every span of the plan that has it, and goes back out: what lies
    /// farthest inland is the last to be covered and the first to clear.
    fn low_cloud_reach_m(&self, local_seconds: f64) -> Option<f64> {
        let today = (local_seconds / SECONDS_PER_DAY).floor() as i64;
        let hour = local_seconds.rem_euclid(SECONDS_PER_DAY) / SECONDS_PER_HOUR;
        // The spans that have low cloud, in hours of today, joined where one
        // goes on into the next.
        let mut covered: Vec<(f64, f64)> = Vec::new();
        for day in today - 1..=today + 1 {
            let plan = self.plan(day);
            let midnight = (day - today) as f64 * 24.0;
            for (index, span) in plan.iter().enumerate() {
                if !matches!(span.kind, WeatherKind::MarineLayer | WeatherKind::Fog) {
                    continue;
                }
                let from = midnight + span.start_hour;
                let to = midnight + plan.get(index + 1).map_or(24.0, |next| next.start_hour);
                match covered.last_mut() {
                    Some(last) if from - last.1 < 1e-6 => last.1 = to,
                    _ => covered.push((from, to)),
                }
            }
        }
        let out = covered
            .into_iter()
            .map(|(from, to)| {
                let ends = to + LOW_CLOUD_LATE_HOURS;
                let begins = from - LOW_CLOUD_LATE_HOURS;
                ((hour - begins).min(ends - hour) / LOW_CLOUD_MOVES_HOURS).min(1.0)
            })
            .fold(0.0, f64::max);
        (out > 0.0).then(|| {
            let eased = out * out * (3.0 - 2.0 * out);
            LOW_CLOUD_AT_SEA_M + (LOW_CLOUD_REACH_M - LOW_CLOUD_AT_SEA_M) * eased
        })
    }

    /// The weather at a moment and a place.
    pub fn at(&self, time: WorldTime, site: Site) -> Weather {
        let local = self.local_seconds(time);
        let day = (local / SECONDS_PER_DAY).floor() as i64;
        let hour = local.rem_euclid(SECONDS_PER_DAY) / SECONDS_PER_HOUR;
        let month = self.averages(day);
        let (conditions, kind) = self.conditions_at(local - site.late_s);
        let low_cloud = self.low_cloud(local, conditions.fogged);
        let over_place = low_cloud.cover(site.coast_m);
        let above = low_cloud.above(site.height_m);
        // What there is of the deck overhead, and round whoever is in it.
        let overhead = over_place * (1.0 - above);
        let within = over_place * low_cloud.within(site.height_m);
        let kind = name_with_low_cloud(kind, overhead, within);
        let rain_mm_h = conditions.rain_mm_h * self.rules.rain_scale.max(0.0);

        // Wind: the large-scale wind plus the sea breeze, which peaks in
        // the afternoon, then the gust of this second.
        let afternoon = {
            let x = (hour - WARMEST_HOUR) / BREEZE_WIDTH_HOURS;
            (-x * x).exp()
        };
        let breeze = self.climate.breeze_m_s
            * conditions.breeze_share
            * (NIGHT_BREEZE_SHARE + (1.0 - NIGHT_BREEZE_SHARE) * afternoon);
        let scale = self.rules.wind_scale.max(0.0);
        let steady_east =
            (conditions.wind_east_m_s - self.climate.breeze_from_rad.sin() * breeze) * scale;
        let steady_north =
            (conditions.wind_north_m_s - self.climate.breeze_from_rad.cos() * breeze) * scale;
        let gust = 1.0 + conditions.gustiness * self.gust(time.unix_seconds);
        let steady = steady_east.hypot(steady_north);

        // Temperature: the season's daily swing, damped by cloud, warmer
        // inland by day and cooler by night, colder with height.
        let swing = (std::f64::consts::TAU * (hour - WARMEST_HOUR) / 24.0).cos();
        let middle = (month.high_c + month.low_c) / 2.0;
        let half_range =
            (month.high_c - month.low_c) / 2.0 * (1.0 - CLOUD_DAMPING * conditions.cloud);
        let inland_km = (site.coast_m.max(0.0) / 1_000.0).min(Climate::INLAND_LIMIT_KM);
        let inland = self.climate.inland_warming_c_per_km * inland_km * swing.max(0.0)
            - INLAND_NIGHT_COOLING_C_PER_KM * inland_km * (-swing).max(0.0);
        let temperature_c = middle + half_range * swing + conditions.warmer_c + inland
            - LAPSE_C_PER_M * site.height_m.max(0.0)
            + ABOVE_CLOUD_WARMER_C * over_place * above
            - LOW_CLOUD_COOLER_C * overhead;

        let humidity = if rain_mm_h > 0.1 {
            0.95
        } else {
            (COAST_NIGHT_HUMIDITY
                - AFTERNOON_DRYING * swing.max(0.0)
                - INLAND_DRYING_PER_KM * inland_km
                + conditions.more_humid
                + LOW_CLOUD_HUMID * overhead
                - LOW_CLOUD_HUMID * over_place * above)
                .clamp(0.05, 1.0)
        };

        let gust_m_s = steady * (1.0 + conditions.gustiness);
        let wetness = self.wetness(local - site.late_s);
        let dust = blown_dust(gust_m_s, wetness, humidity);
        Weather {
            kind,
            cloud_cover: 1.0
                - (1.0 - conditions.cloud.clamp(0.0, 1.0))
                    * (1.0 - low_cloud.over(site.coast_m, site.height_m)),
            rain_mm_h,
            visibility_m: {
                // By its logarithm, as from one span to the next.
                let mix = |a: f64, b: f64, t: f64| a + (b - a) * t;
                let open = conditions.visibility_m;
                let under = mix(open.ln(), open.min(UNDER_CLOUD_M).ln(), overhead);
                let covered = mix(under, open.min(WITHIN_CLOUD_M).ln(), within);
                mix(covered, covered.min(WITHIN_DUST_M.ln()), dust).exp()
            },
            swirl: (0.0, 0.0, 0.0),
            wind_east_m_s: steady_east * gust,
            wind_north_m_s: steady_north * gust,
            gust_m_s,
            temperature_c,
            humidity,
            wetness,
            lightning_per_min: conditions.lightning_per_min,
            sea_c: month.sea_c,
            low_cloud,
            land: LandWind::NONE,
            horizon: Horizon::NONE,
        }
    }

    /// The rain on its way to a place at a moment, and that which has passed it. [`Self::at`]
    /// leaves it out, for it takes as long as a dozen of those to work out and changes slowly.
    pub fn horizon(&self, time: WorldTime, site: Site) -> Horizon {
        let here = self.local_seconds(time) - site.late_s;
        let slower = self.rules.place_scale.clamp(0.0, 1.0) / self.climate.fronts_m_s.max(1.0);
        let rain = self.rules.rain_scale.max(0.0);
        Horizon::along(self.climate.fronts_from_rad, |toward_m| {
            let there = self.conditions_at(here + toward_m * slower).0;
            (there.rain_mm_h * rain, there.lightning_per_min)
        })
    }

    /// How wet the ground is at a local time, 0 to 1: the rain of the
    /// last hours, less what has dried.
    fn wetness(&self, local_seconds: f64) -> f64 {
        let scale = self.rules.rain_scale.max(0.0);
        WETNESS_AGES_HOURS
            .iter()
            .map(|age| {
                let rain = self
                    .conditions_at(local_seconds - age * SECONDS_PER_HOUR)
                    .0
                    .rain_mm_h
                    * scale;
                (rain / SOAKING_RAIN_MM_H).min(1.0) * (-age / DRYING_HOURS).exp()
            })
            .fold(0.0, f64::max)
    }

    /// The gust of a moment, -1 to 1: a slow swell with a quick flutter
    /// on it, smooth in time and the same for the same seed.
    fn gust(&self, unix_seconds: f64) -> f64 {
        0.7 * self.noise(unix_seconds / GUST_SLOW_SECONDS, 1)
            + 0.3 * self.noise(unix_seconds / GUST_QUICK_SECONDS, 2)
    }

    /// Smooth noise along a line, -1 to 1.
    fn noise(&self, x: f64, stream: u64) -> f64 {
        let cell = x.floor();
        let t = x - cell;
        let eased = t * t * (3.0 - 2.0 * t);
        let knot = |cell: f64| {
            SeededRng::new(self.seed ^ stream.wrapping_mul(0xA24B_AED4_963E_E407))
                .fork(cell as i64 as u64)
                .range(-1.0, 1.0)
        };
        knot(cell) + (knot(cell + 1.0) - knot(cell)) * eased
    }

    /// What is coming: the kind of weather at each step from a moment
    /// on, as hours ahead and the kind. `step_hours` below a quarter of
    /// an hour is taken as a quarter.
    pub fn forecast(
        &self,
        time: WorldTime,
        hours: f64,
        step_hours: f64,
    ) -> Vec<(f64, WeatherKind)> {
        let step = step_hours.max(0.25);
        let mut ahead = 0.0;
        let mut out = Vec::new();
        while ahead <= hours {
            out.push((
                ahead,
                self.kind(time.plus_seconds(ahead * SECONDS_PER_HOUR)),
            ));
            ahead += step;
        }
        out
    }
}

/// What someone at a place calls the weather, whose region has `kind`, with
/// so much low cloud over them and round them, 0 to 1.
fn name_with_low_cloud(kind: WeatherKind, overhead: f64, within: f64) -> WeatherKind {
    match kind {
        _ if kind.is_wet() => kind,
        _ if within > 0.5 => WeatherKind::Fog,
        _ if overhead > 0.5 => WeatherKind::MarineLayer,
        WeatherKind::MarineLayer | WeatherKind::Fog => WeatherKind::Clear,
        _ => kind,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn model(seed: u64) -> WeatherModel {
        WeatherModel::new(Climate::sample(), seed, WeatherRules::default())
    }

    /// Local noon on a date, as a world time (local solar noon is about
    /// 19:54 UTC at this longitude).
    fn local(year: i32, month: u32, day: u32, hour: f64) -> WorldTime {
        WorldTime::from_utc(year, month, day, 0, 0, 0.0)
            .plus_seconds((hour + 118.5 / 15.0) * SECONDS_PER_HOUR)
    }

    #[test]
    fn the_same_seed_gives_the_same_weather_and_another_seed_does_not() {
        let (a, b, c) = (model(7), model(7), model(8));
        let mut differs = false;
        for day in 0..60 {
            let time = local(2024, 1, 1, 9.0).plus_seconds(f64::from(day) * 86_400.0 + 17.0);
            let site = Site::default();
            assert_eq!(a.at(time, site), b.at(time, site));
            differs |= a.at(time, site).kind != c.at(time, site).kind;
        }
        assert!(differs);
    }

    #[test]
    fn a_moment_does_not_depend_on_what_was_asked_before() {
        let a = model(3);
        let time = local(2024, 3, 9, 16.0);
        let first = a.at(time, Site::default());
        for day in 0..30 {
            let _ = a.at(
                time.plus_seconds(-f64::from(day) * 86_400.0),
                Site::default(),
            );
        }
        assert_eq!(a.at(time, Site::default()), first);
    }

    #[test]
    fn local_hour_follows_the_longitude() {
        let a = model(1);
        assert!((a.local_hour(local(2024, 6, 1, 6.5)) - 6.5).abs() < 1e-6);
    }

    #[test]
    fn weather_changes_gradually() {
        let a = model(11);
        let start = local(2024, 1, 1, 0.0);
        let mut last = a.at(start, Site::default());
        for minute in 1..(40 * 24 * 60) {
            let now = a.at(
                start.plus_seconds(f64::from(minute) * 60.0),
                Site::default(),
            );
            assert!(
                (now.cloud_cover - last.cloud_cover).abs() < 0.03,
                "cloud jumped at minute {minute}"
            );
            assert!(
                (now.temperature_c - last.temperature_c).abs() < 0.3,
                "temperature jumped at minute {minute}"
            );
            assert!(
                (now.rain_mm_h - last.rain_mm_h).abs() < 1.2,
                "rain jumped at minute {minute}: {} to {}",
                last.rain_mm_h,
                now.rain_mm_h
            );
            last = now;
        }
    }

    /// Ten years of days: how many had rain, and how much, by month.
    fn rain_by_month(a: &WeatherModel) -> ([f64; 12], [f64; 12]) {
        let mut days = [0.0; 12];
        let mut mm = [0.0; 12];
        let start = local(2015, 1, 1, 0.0);
        for day in 0..3_652 {
            let midnight = start.plus_seconds(f64::from(day) * 86_400.0);
            let local_day = (a.local_seconds(midnight) / 86_400.0).round() as i64;
            let month = (civil_date(local_day).month - 1) as usize;
            let mut total = 0.0;
            for quarter in 0..96 {
                let time = midnight.plus_seconds(f64::from(quarter) * 900.0 + 450.0);
                total += a.at(time, Site::default()).rain_mm_h * 0.25;
            }
            if total > 0.2 {
                days[month] += 0.1;
            }
            mm[month] += total * 0.1;
        }
        (days, mm)
    }

    #[test]
    fn a_decade_of_rain_matches_the_climate() {
        let a = model(2024);
        let (days, mm) = rain_by_month(&a);
        let year_mm: f64 = mm.iter().sum();
        let table_mm: f64 = a.climate().months.iter().map(|m| m.rain_mm).sum();
        assert!(
            (year_mm - table_mm).abs() < 0.3 * table_mm,
            "a year's rain is {year_mm:.0} mm against the table's {table_mm:.0} mm"
        );
        let winter = days[11] + days[0] + days[1];
        let summer = days[5] + days[6] + days[7];
        assert!(
            winter > 10.0 && winter < 25.0,
            "winter rain days {winter:.1}"
        );
        assert!(summer < 3.0, "summer rain days {summer:.1}");
    }

    #[test]
    fn a_whole_day_adds_up_to_its_moments() {
        let a = model(2024);
        let (mut days_mm, mut moments_mm) = (0.0, 0.0);
        for day in 0..90 {
            let midnight = local(2024, 1, 1, 0.0).plus_seconds(f64::from(day) * 86_400.0);
            let whole = a.day(a.local_day(midnight.plus_seconds(60.0)), true);
            assert_eq!(whole.day_of_year, f64::from(day));
            assert!(whole.low_c < whole.high_c);
            days_mm += whole.rain_mm;
            for quarter in 0..96 {
                let time = midnight.plus_seconds(f64::from(quarter) * 900.0 + 450.0);
                moments_mm += a.at(time, Site::default()).rain_mm_h * 0.25;
            }
        }
        assert!(
            (days_mm - moments_mm).abs() < 0.05 * days_mm,
            "{days_mm:.0} mm by days, {moments_mm:.0} mm by moments"
        );
        let stormy = held(WeatherKind::Storm);
        let day = stormy.local_day(local(2024, 7, 1, 12.0));
        assert!(stormy.day(day, true).rain_mm > 300.0);
        assert!(stormy.day(day, false).rain_mm < 50.0);
    }

    #[test]
    fn june_mornings_are_grey_and_afternoons_clear() {
        let a = model(5);
        let (mut grey_mornings, mut grey_afternoons, mut grey_winter) = (0, 0, 0);
        for day in 0..30 {
            let morning = a.at(local(2024, 6, 1 + day, 7.0), Site::default());
            let afternoon = a.at(local(2024, 6, 1 + day, 16.0), Site::default());
            let winter = a.kind(local(2024, 12, 1 + day, 7.0));
            grey_mornings += u32::from(morning.cloud_cover > 0.8);
            grey_afternoons += u32::from(afternoon.cloud_cover > 0.8);
            grey_winter += u32::from(matches!(
                winter,
                WeatherKind::MarineLayer | WeatherKind::Fog
            ));
        }
        assert!(grey_mornings >= 14, "{grey_mornings} grey June mornings");
        assert!(
            grey_afternoons <= 5,
            "{grey_afternoons} grey June afternoons"
        );
        assert!(grey_winter < grey_mornings);
    }

    fn held(kind: WeatherKind) -> WeatherModel {
        let rules = WeatherRules {
            fixed: f64::from(kind.number()),
            ..WeatherRules::default()
        };
        WeatherModel::new(Climate::sample(), 1, rules)
    }

    #[test]
    fn the_rules_can_hold_one_kind_of_weather() {
        let a = held(WeatherKind::Storm);
        for hour in 0..48 {
            let now = a.at(local(2024, 7, 1, f64::from(hour)), Site::default());
            assert_eq!(now.kind, WeatherKind::Storm);
            assert!(now.rain_mm_h > 10.0 && now.lightning_per_min > 0.0);
            assert!((now.wetness - 1.0).abs() < 1e-9);
        }
    }

    #[test]
    fn the_santa_ana_is_hot_dry_and_from_the_north_east() {
        let wind = held(WeatherKind::SantaAna).at(local(2024, 11, 10, 10.0), Site::default());
        let fair = held(WeatherKind::Clear).at(local(2024, 11, 10, 10.0), Site::default());
        assert!(wind.temperature_c > fair.temperature_c + 4.0);
        assert!(wind.humidity < 0.35, "humidity {}", wind.humidity);
        assert!(wind.gust_m_s > 14.0, "gusts {}", wind.gust_m_s);
        let from = wind.wind_from_rad().to_degrees();
        assert!((from - 40.0).abs() < 1.0, "from {from}");
    }

    #[test]
    fn the_sea_breeze_peaks_in_the_afternoon_and_blows_onshore() {
        let a = held(WeatherKind::Clear);
        let mean = |hour: f64| {
            // Average over a minute so that gusts do not decide it.
            let mut sum = (0.0, 0.0);
            for second in 0..60 {
                let w = a.at(
                    local(2024, 8, 1, hour).plus_seconds(f64::from(second)),
                    Site::default(),
                );
                sum = (
                    sum.0 + w.wind_east_m_s / 60.0,
                    sum.1 + w.wind_north_m_s / 60.0,
                );
            }
            sum
        };
        let (night, afternoon) = (mean(4.0), mean(15.0));
        assert!(
            afternoon.0 > 3.5,
            "afternoon breeze blows east at {}",
            afternoon.0
        );
        assert!(afternoon.0.hypot(afternoon.1) > 2.5 * night.0.hypot(night.1));
    }

    #[test]
    fn afternoons_are_warmer_inland_and_colder_up_high() {
        let a = held(WeatherKind::Clear);
        let time = local(2024, 8, 1, 15.0);
        let shore = a.at(time, Site::default());
        let inland = a.at(
            time,
            Site {
                coast_m: 8_000.0,
                height_m: 0.0,
                late_s: 0.0,
            },
        );
        let ridge = a.at(
            time,
            Site {
                coast_m: 0.0,
                height_m: 600.0,
                late_s: 0.0,
            },
        );
        assert!(inland.temperature_c > shore.temperature_c + 3.0);
        assert!(ridge.temperature_c < shore.temperature_c - 3.0);
        assert!(
            (shore.temperature_c - 23.6).abs() < 1.0,
            "{}",
            shore.temperature_c
        );
        let dawn = a.at(local(2024, 8, 1, 3.0), Site::default());
        assert!(
            (dawn.temperature_c - 18.2).abs() < 1.0,
            "{}",
            dawn.temperature_c
        );
    }

    /// Santa Monica Pier, the San Fernando Valley and downtown.
    const PIER: (f64, f64) = (34.010, -118.497);
    const VALLEY: (f64, f64) = (34.18, -118.50);
    const DOWNTOWN: (f64, f64) = (34.0522, -118.2437);

    fn site(a: &WeatherModel, (latitude, longitude): (f64, f64), height_m: f64) -> Site {
        a.site(
            f64::to_radians(latitude),
            f64::to_radians(longitude),
            height_m,
        )
    }

    #[test]
    fn low_cloud_burns_off_from_inland_out_to_sea() {
        let a = model(5);
        let (pier, inland) = (site(&a, PIER, 5.0), site(&a, DOWNTOWN, 5.0));
        let half = Site {
            coast_m: 6_000.0,
            ..pier
        };
        let mut mornings = 0;
        for day in 0..30 {
            let clears = |site: Site| {
                (24..80).find(|quarter| {
                    let hour = f64::from(*quarter) / 4.0;
                    a.at(local(2024, 6, 1 + day, hour), site).cloud_cover < 0.6
                })
            };
            let dawn = a.at(local(2024, 6, 1 + day, 6.0), pier);
            if dawn.low_cloud.is_there() && dawn.cloud_cover > 0.9 {
                mornings += 1;
                assert!(clears(half) < clears(pier), "June {}", day + 1);
                assert!(a.at(local(2024, 6, 1 + day, 6.0), inland).cloud_cover < 0.9);
            }
        }
        assert!(mornings > 10, "{mornings}");
    }

    #[test]
    fn hills_stand_out_of_the_low_cloud_into_warm_sun() {
        let a = held(WeatherKind::MarineLayer);
        let time = local(2024, 6, 10, 9.0);
        let shore = a.at(time, site(&a, PIER, 5.0));
        let deck = shore.low_cloud;
        let within = a.at(time, site(&a, PIER, (deck.base_m + deck.top_m) / 2.0));
        let hill = a.at(time, site(&a, PIER, deck.top_m + 150.0));
        assert_eq!(shore.kind, WeatherKind::MarineLayer);
        assert_eq!(within.kind, WeatherKind::Fog);
        assert_eq!(hill.kind, WeatherKind::Clear);
        assert!(within.visibility_m < 400.0, "{}", within.visibility_m);
        assert!(hill.visibility_m > 30_000.0 && hill.cloud_cover < 0.1);
        assert!(hill.temperature_c > shore.temperature_c + 2.0);
        assert_eq!(hill.low_cloud, deck);
        let fog = held(WeatherKind::Fog).at(time, site(&a, PIER, 5.0));
        assert!(fog.visibility_m < 400.0 && fog.low_cloud.base_m == 0.0);
    }

    #[test]
    fn fronts_cross_from_the_west() {
        let a = model(2024);
        let (west, east) = (site(&a, (34.04, -118.75), 0.0), site(&a, DOWNTOWN, 0.0));
        assert!(east.late_s - west.late_s > 1_800.0);
        let start = local(2024, 1, 1, 0.0);
        let first_rain = |site: Site| {
            (0..60 * 24 * 60).find(|minute| {
                let time = start.plus_seconds(f64::from(*minute) * 60.0);
                a.at(time, site).rain_mm_h > 0.5
            })
        };
        let (in_west, in_east) = (first_rain(west), first_rain(east));
        assert!(in_west.is_some() && in_west < in_east);
        // The rules can have it the same everywhere.
        let even = WeatherModel::new(
            Climate::sample(),
            1,
            WeatherRules {
                place_scale: 0.0,
                ..WeatherRules::default()
            },
        );
        assert_eq!(site(&even, VALLEY, 0.0), Site::default());
    }

    #[test]
    fn rain_is_seen_on_its_way_half_an_hour_before_it_falls() {
        let a = model(11);
        let pier = site(&a, PIER, 2.0);
        let mut seen = 0;
        for minute in 0..(60 * 24 * 60) {
            let now = local(2024, 1, 1, 0.0).plus_seconds(f64::from(minute) * 60.0);
            let later = now.plus_seconds(1_800.0);
            let (falls, will_fall) = (a.at(now, pier), a.at(later, pier));
            if falls.rain_mm_h > 0.0 || will_fall.rain_mm_h < 2.0 {
                continue;
            }
            seen += 1;
            let horizon = a.horizon(now, pier);
            // Half an hour at 11 m/s, toward where fronts come from.
            let away_m = 19_800.0;
            let (sin, cos) = horizon.from_rad.sin_cos();
            let there = horizon.rain_mm_h(sin * away_m, cos * away_m);
            assert!((there - will_fall.rain_mm_h).abs() < 1.5, "{there}");
            assert_eq!(horizon.rain_mm_h(0.0, 0.0), 0.0);
        }
        assert!(seen > 20, "{seen}");
        let same = held(WeatherKind::Storm).horizon(local(2024, 1, 1, 9.0), pier);
        assert!(same.rain_mm_h(30_000.0, 0.0) > 13.0);
        assert!((same.rain_mm_h(30_000.0, 0.0) - same.rain_mm_h(0.0, 0.0)).abs() < 1e-9);
    }

    #[test]
    fn a_strong_santa_ana_fills_the_air_with_dust() {
        let rules = WeatherRules {
            fixed: f64::from(WeatherKind::SantaAna.number()),
            wind_scale: 1.3,
            ..WeatherRules::default()
        };
        let gale = WeatherModel::new(Climate::sample(), 7, rules);
        let now = gale.at(local(2024, 11, 10, 10.0), Site::default());
        assert!(now.dust() > 0.8, "{}", now.dust());
        assert!(now.visibility_m < 5_000.0);
        let breeze = held(WeatherKind::Clear).at(local(2024, 7, 10, 15.0), Site::default());
        assert_eq!(breeze.dust(), 0.0);
    }

    #[test]
    fn the_ground_stays_wet_for_a_while_after_rain() {
        let a = model(2024);
        // Find the end of a spell of rain in a wet winter.
        let start = local(2024, 1, 1, 0.0);
        let mut found = None;
        let mut was_raining = false;
        for quarter in 0..(90 * 96) {
            let time = start.plus_seconds(f64::from(quarter) * 900.0);
            let raining = a.at(time, Site::default()).rain_mm_h > 1.0;
            if was_raining && !raining {
                found = Some(time);
                break;
            }
            was_raining = raining;
        }
        let end = found.expect("a winter has rain");
        let soon = a.at(end.plus_seconds(1_800.0), Site::default());
        let later = a.at(end.plus_seconds(9.0 * 3_600.0), Site::default());
        assert!(soon.wetness > 0.3, "wetness soon after {}", soon.wetness);
        assert!(soon.grip() < 0.95);
        assert!(later.wetness < soon.wetness);
    }

    #[test]
    fn a_forecast_names_what_comes() {
        let a = model(9);
        let time = local(2024, 2, 1, 6.0);
        let forecast = a.forecast(time, 24.0, 3.0);
        assert_eq!(forecast.len(), 9);
        assert_eq!(forecast[0], (0.0, a.kind(time)));
        assert_eq!(forecast[8].1, a.kind(time.plus_seconds(86_400.0)));
    }

    #[test]
    fn a_misspelt_weather_rule_is_refused() {
        let mut rules = WeatherRules::default();
        let set = ow_rules::RuleSet::parse("weather.wind_scale 2\n").expect("parses");
        rules.apply(&set).expect("applies");
        assert_eq!(rules.wind_scale, 2.0);
        let bad = ow_rules::RuleSet::parse("weather.wnd 2\n").expect("parses");
        assert!(rules.apply(&bad).is_err());
    }
}
