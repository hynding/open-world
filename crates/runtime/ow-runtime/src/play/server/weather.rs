//! The world's clock and weather on the server.
//!
//! The clock starts at the session's start time and runs at the speed the
//! rules give. The weather is whatever the model says for that moment,
//! so every player sees the same sky and a replay sees it again.

use super::PlayServer;
use crate::ServerContext;
use crate::dates::{clock_text, month_name};
use ow_ecology::Creature;
use ow_geo::Geodetic;
use ow_math::{DVec3, SeededRng};
use ow_port_net::PeerId;
use ow_port_telemetry::Severity;
use ow_rules::rule_struct;
use ow_sky::WorldTime;
use ow_weather::{Weather, civil_date, strikes};
use std::collections::BTreeMap;

/// The moment a session starts at unless told otherwise: local solar noon
/// on 21 September 2024 at the Santa Monica coast.
pub(super) const DEFAULT_START: WorldTime = WorldTime::from_unix_seconds(1_726_948_440.0);
/// The number of seconds in an hour.
const SECONDS_PER_HOUR: f64 = 3_600.0;
/// The number of seconds in a day.
const SECONDS_PER_DAY: f64 = 86_400.0;

/// How near lightning strikes for the lines it hits to be the ones that
/// feed the players' streets, in metres.
const STRIKES_LINES_WITHIN_M: f64 = 1_500.0;
/// How often it is looked what weather is on its way to a player, in ticks.
const HORIZON_EVERY_TICKS: u64 = 60;
/// Whoever is higher than this over the ground has other weather than there is below them, in
/// metres.
const ALOFT_M: f32 = 20.0;
/// Mixed into a stroke's own number to say whether it hits a line.
const LINES_SALT: u64 = 0x706f_6c65;

rule_struct! {
    /// How the world's clock runs.
    pub struct TimeRules under "time" {
        /// World seconds that pass in one second of play: 1 is real time,
        /// 30 gives a 48-minute day, 0 stops the clock.
        speed: 1.0,
        /// An hour of the local day, 0 to 24, to hold the clock at, or -1
        /// to let it run.
        fixed_hour: -1.0,
        /// The hour of the local day, 0 to 24, at which those wake who sleep at
        /// home or in a hotel, or -1 to have sleep pass no time.
        wakes_hour: 8.0,
    }
}

/// The velocity of the air at a height above the ground, in the local
/// frame (east, up, south), in metres per second.
pub(crate) fn wind_of(weather: &Weather, above_ground_m: f64) -> DVec3 {
    let (east, north) = weather.wind_at_height_m_s(above_ground_m);
    DVec3::new(east, weather.updraft_m_s(above_ground_m), -north)
}

/// The part of the air's velocity that whirls round a waterspout, in the local frame (east, up,
/// south), in metres per second.
pub(crate) fn whirl_of(weather: &Weather) -> DVec3 {
    let (east, up, north) = weather.swirl;
    DVec3::new(east, up, -north)
}

/// The weather of one tick on the ground round every player.
pub(super) struct Skies {
    /// Where each player is, in Earth-centred metres, and the weather there.
    each: Vec<(DVec3, Weather)>,
    /// The weather where nobody is.
    otherwise: Weather,
}

impl Skies {
    /// The weather at a place, in Earth-centred metres, as [`PlayServer::weather_near`] it.
    pub(super) fn at(&self, place: DVec3) -> &Weather {
        let away_m = |it: &(DVec3, Weather)| it.0.distance(place);
        (self.each.iter())
            .min_by(|a, b| away_m(a).total_cmp(&away_m(b)))
            .map_or(&self.otherwise, |(_, weather)| weather)
    }

    /// Whether something is so of the weather round anybody.
    pub(super) fn any(&self, is_so: impl Fn(&Weather) -> bool) -> bool {
        self.each.iter().any(|(_, weather)| is_so(weather))
    }
}

impl PlayServer {
    /// The moment in the world after `simulated_seconds` of play.
    pub fn world_time(&self, simulated_seconds: f64) -> WorldTime {
        let offset = self.config.climate.longitude_deg / 15.0 * SECONDS_PER_HOUR;
        if self.time_rules.fixed_hour >= 0.0 {
            let local = self.config.start_time.unix_seconds + offset;
            let midnight = (local / SECONDS_PER_DAY).floor() * SECONDS_PER_DAY;
            return WorldTime::from_unix_seconds(
                midnight + self.time_rules.fixed_hour.rem_euclid(24.0) * SECONDS_PER_HOUR - offset,
            );
        }
        self.config
            .start_time
            .plus_seconds(simulated_seconds * self.time_rules.speed.max(0.0) + self.clock_lead_s)
    }

    /// The hour of the local solar day, 0 to 24.
    pub(super) fn hour(&self, simulated_seconds: f64) -> f64 {
        self.weather_model
            .local_hour(self.world_time(simulated_seconds))
    }

    /// The weather of this tick on the ground where the first player is. What goes on at a
    /// place goes by `weather_near` it.
    pub fn weather(&self) -> Weather {
        self.weather
    }

    /// The velocity of the air at a height above the ground, in the local
    /// frame (east, up, south), in metres per second.
    pub fn wind_at(&self, above_ground_m: f64) -> DVec3 {
        wind_of(&self.weather, above_ground_m)
    }

    /// Writes how the land stands to the log, once a day.
    fn tell_season(&self, context: &mut ServerContext<'_>) {
        let (growth, numbers) = (self.year.growth(), self.year.numbers());
        let percent = |share: f64| (share * 100.0).round();
        context.ports.telemetry.log(
            Severity::Info,
            "play",
            &format!(
                "the land: water in the soil {}%, grass {}% green, scrub {}% in leaf; \
                 against a usual year, rabbits {}%, deer {}%, coyotes {}%",
                percent(0.3 * growth.topsoil + 0.7 * growth.subsoil),
                percent(growth.grass),
                percent(growth.scrub),
                percent(numbers.of(Creature::Rabbit)),
                percent(numbers.of(Creature::Deer)),
                percent(numbers.of(Creature::Coyote)),
            ),
        );
    }

    /// The weather of this tick for whoever rides or drives something: a
    /// player's own, and what there is on the ground for something nobody is
    /// in.
    pub(super) fn weather_of(&self, rider: Option<PeerId>) -> Weather {
        rider
            .and_then(|peer| self.players.get(&peer))
            .map_or(self.weather, |player| player.weather)
    }

    /// The weather of this tick on the ground at a place, in Earth-centred metres, as there is
    /// at whichever player is nearest to it: what goes on there is for their eyes.
    pub(super) fn weather_near(&self, at: DVec3) -> Weather {
        let away_m = |player: &super::Player| player.place.to_ecef().distance(at);
        (self.players.values())
            .min_by(|a, b| away_m(a).total_cmp(&away_m(b)))
            .map_or(self.weather, |player| player.below)
    }

    /// The weather of this tick on the ground round every player, to ask of many places.
    pub(super) fn skies(&self) -> Skies {
        let each = self.players.values();
        Skies {
            each: each
                .map(|player| (player.place.to_ecef(), player.below))
                .collect(),
            otherwise: self.weather,
        }
    }

    /// The weather at a place at a moment.
    pub(super) fn weather_at(&self, time: WorldTime, place: Geodetic) -> Weather {
        let (latitude_rad, longitude_rad) = (place.latitude_rad, place.longitude_rad);
        let site = self
            .weather_model
            .site(latitude_rad, longitude_rad, place.height_m);
        self.weather_model.at(time, site)
    }

    /// Has the lightning of this tick put the power out in the quarter where it strikes a line
    /// near a player.
    fn watch_for_strikes(&mut self, context: &mut ServerContext<'_>) {
        let share = self.weather_model.rules().strike_cuts_power;
        if share <= 0.0 || self.scenario_brings_its_own() {
            return;
        }
        let now_s = context.clock.simulated_seconds();
        let step = (now_s - context.clock.scaled_step_seconds(), now_s);
        let storms = self.players.values();
        let storms = storms.filter(|player| player.below.lightning_per_min > 0.0);
        // Two players who are near each other see the same.
        let mut struck: BTreeMap<u64, Geodetic> = BTreeMap::new();
        for player in storms {
            let here = (player.place.latitude_rad, player.place.longitude_rad);
            let per_min = player.below.lightning_per_min;
            for strike in strikes(here, STRIKES_LINES_WITHIN_M, per_min, step) {
                let (latitude_rad, longitude_rad) = (strike.latitude_rad, strike.longitude_rad);
                let at = Geodetic::new(latitude_rad, longitude_rad, player.place.height_m);
                struck.insert(strike.seed, at);
            }
        }
        for (seed, at) in struck {
            if SeededRng::new(seed ^ LINES_SALT).chance(share.min(1.0))
                && self.strikes_supply(at, context)
            {
                let line = "lightning struck a power line";
                context.ports.telemetry.log(Severity::Info, "play", line);
            }
        }
    }

    /// Reads the weather of this tick and writes each change of its kind
    /// to the log.
    pub(super) fn step_weather(&mut self, context: &mut ServerContext<'_>) {
        let seconds = context.clock.simulated_seconds();
        let time = self.world_time(seconds);
        if self.year.advance(&self.weather_model, time) {
            self.tell_season(context);
        }
        let tick = context.clock.tick().0;
        for (index, player) in self.players.values_mut().enumerate() {
            let place = player.place;
            let site =
                self.weather_model
                    .site(place.latitude_rad, place.longitude_rad, place.height_m);
            player.weather = self.weather_model.at(time, site);
            let over_m = place.height_m - self.config.ocean.level_m();
            let here = (place.latitude_rad, place.longitude_rad);
            let spouts = &self.waterspouts;
            player.weather.swirl =
                ow_weather::spouts_air_m_s(&spouts.now, here, over_m, seconds, &spouts.rules);
            player.below = if player.above_m > ALOFT_M {
                let height_m = place.height_m - f64::from(player.above_m);
                let (latitude_rad, longitude_rad) = (place.latitude_rad, place.longitude_rad);
                let site = self
                    .weather_model
                    .site(latitude_rad, longitude_rad, height_m);
                self.weather_model.at(time, site)
            } else {
                player.weather
            };
            let is_due = (tick + index as u64).is_multiple_of(HORIZON_EVERY_TICKS);
            player.weather.horizon = match player.horizon.filter(|_| !is_due) {
                Some(horizon) => horizon,
                None => *player
                    .horizon
                    .insert(self.weather_model.horizon(time, site)),
            };
        }
        // What goes by no place goes by that of the first player.
        self.weather = match self.players.values().next() {
            Some(player) => player.below,
            None => self.weather_at(time, self.config.start),
        };
        self.step_land_wind(context);
        self.watch_for_strikes(context);
        if self.weather_told == Some(self.weather.kind) {
            return;
        }
        let hour = self.weather_model.local_hour(time);
        let offset = self.config.climate.longitude_deg / 15.0 * SECONDS_PER_HOUR;
        let date = civil_date(((time.unix_seconds + offset) / SECONDS_PER_DAY).floor() as i64);
        let month = month_name(date.month);
        let line = match self.weather_told {
            None => format!(
                "it is {} on {} {} {}: {}",
                clock_text(hour),
                date.day,
                month,
                date.year,
                self.weather.words()
            ),
            Some(_) => format!(
                "the weather turns at {}: {}",
                clock_text(hour),
                self.weather.words()
            ),
        };
        self.weather_told = Some(self.weather.kind);
        context.ports.telemetry.log(Severity::Info, "play", &line);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::play::PlayConfig;
    use ow_rules::RuleSet;

    fn server(rules: &str) -> PlayServer {
        let mut config = PlayConfig::free_play(Geodetic::from_degrees(34.01, -118.5, 0.0), 0.0);
        config.rules = RuleSet::parse(rules).expect("rules parse");
        PlayServer::new(config)
    }

    #[test]
    fn the_default_start_is_local_noon() {
        let server = server("");
        assert!(
            (server.hour(0.0) - 12.0).abs() < 0.01,
            "{}",
            server.hour(0.0)
        );
        assert!((server.hour(3_600.0) - 13.0).abs() < 0.01);
    }

    #[test]
    fn a_place_has_the_weather_of_whoever_is_nearest() {
        let weather = |rain_mm_h| Weather {
            rain_mm_h,
            ..Weather::fair()
        };
        let at = |east_m| DVec3::new(east_m, 0.0, 0.0);
        let skies = Skies {
            each: vec![(at(0.0), weather(8.0)), (at(1_000.0), weather(0.0))],
            otherwise: weather(3.0),
        };
        let rain = [-50.0, 400.0, 600.0].map(|east_m| skies.at(at(east_m)).rain_mm_h);
        assert_eq!(rain, [8.0, 8.0, 0.0]);
        assert!(skies.any(|sky| sky.rain_mm_h > 5.0) && !skies.any(|sky| sky.rain_mm_h > 9.0));
        let empty = Skies {
            each: Vec::new(),
            ..skies
        };
        assert_eq!(empty.at(at(0.0)).rain_mm_h, 3.0);
    }

    #[test]
    fn the_rules_speed_and_hold_the_clock() {
        let fast = server("time.speed 60\n");
        assert!((fast.hour(60.0) - 13.0).abs() < 0.01);
        let held = server("time.fixed_hour 3\n");
        assert!((held.hour(0.0) - 3.0).abs() < 0.01);
        assert!((held.hour(50_000.0) - 3.0).abs() < 0.01);
    }

    #[test]
    fn setting_the_local_hour_keeps_the_date() {
        let mut config = PlayConfig::free_play(Geodetic::from_degrees(34.01, -118.5, 0.0), 0.0);
        let before = config.start_time;
        config.set_local_hour(3.0);
        assert!((before.unix_seconds - config.start_time.unix_seconds - 9.0 * 3_600.0).abs() < 1.0);
        let server = PlayServer::new(config);
        assert!((server.hour(0.0) - 3.0).abs() < 0.01);
    }

    #[test]
    fn the_shore_lies_under_low_cloud_while_the_hills_and_the_valley_do_not() {
        let server = server("weather.fixed 3\n");
        let time = server.world_time(0.0);
        let at = |latitude: f64, longitude: f64, height_m: f64| {
            server.weather_at(time, Geodetic::from_degrees(latitude, longitude, height_m))
        };
        let pier = at(34.009, -118.498, 5.0);
        let ridge = at(34.075, -118.565, 560.0);
        assert!(pier.cloud_cover > 0.9 && ridge.cloud_cover < 0.2);
        assert!(ridge.temperature_c > pier.temperature_c);
        assert!(at(34.26, -118.45, 300.0).cloud_cover < 0.3);
    }

    #[test]
    fn clocks_read_hours_and_minutes() {
        assert_eq!(clock_text(14.09), "14:05");
        assert_eq!(clock_text(23.999), "23:59");
        assert_eq!(clock_text(24.0), "00:00");
    }
}
