//! The world's clock and weather on the server.
//!
//! The clock starts at the session's start time and runs at the speed the
//! rules give. The weather is whatever the model says for that moment,
//! so every player sees the same sky and a replay sees it again.

use super::PlayServer;
use crate::ServerContext;
use ow_ecology::Creature;
use ow_math::DVec3;
use ow_port_telemetry::Severity;
use ow_rules::rule_struct;
use ow_sky::WorldTime;
use ow_weather::{Site, Weather, civil_date};

/// The moment a session starts at unless told otherwise: local solar noon
/// on 21 September 2024 at the Santa Monica coast.
pub(super) const DEFAULT_START: WorldTime = WorldTime::from_unix_seconds(1_726_948_440.0);
/// The number of seconds in an hour.
const SECONDS_PER_HOUR: f64 = 3_600.0;
/// The number of seconds in a day.
const SECONDS_PER_DAY: f64 = 86_400.0;

rule_struct! {
    /// How the world's clock runs.
    pub struct TimeRules under "time" {
        /// World seconds that pass in one second of play: 1 is real time,
        /// 30 gives a 48-minute day, 0 stops the clock.
        speed: 1.0,
        /// An hour of the local day, 0 to 24, to hold the clock at, or -1
        /// to let it run.
        fixed_hour: -1.0,
    }
}

/// The names of the months, January first.
const MONTHS: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];

/// An hour of the day as a clock reads it, such as "14:05".
pub(super) fn clock_text(hour: f64) -> String {
    let minutes = (hour.rem_euclid(24.0) * 60.0).floor() as u32;
    format!("{:02}:{:02}", minutes / 60 % 24, minutes % 60)
}

/// The velocity of the air at a height above the ground, in the local
/// frame (east, up, south), in metres per second.
pub(crate) fn wind_of(weather: &Weather, above_ground_m: f64) -> DVec3 {
    let (east, north) = weather.wind_at_height_m_s(above_ground_m);
    DVec3::new(east, 0.0, -north)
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

    /// The weather of this tick where the first player is.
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

    /// Reads the weather of this tick and writes each change of its kind
    /// to the log.
    pub(super) fn step_weather(&mut self, context: &mut ServerContext<'_>) {
        let time = self.world_time(context.clock.simulated_seconds());
        if self.year.advance(&self.weather_model, time) {
            self.tell_season(context);
        }
        let height_m = self
            .players
            .values()
            .next()
            .map_or(0.0, |player| player.place.height_m);
        self.weather = self.weather_model.at(
            time,
            Site {
                // The coast is not yet known to the server, so every
                // place has the shore's weather for its height.
                coast_m: 0.0,
                height_m,
            },
        );
        for unit in &mut self.cars {
            unit.car.surface_grip = self.weather.grip() as f32;
        }
        if self.weather_told == Some(self.weather.kind) {
            return;
        }
        let hour = self.weather_model.local_hour(time);
        let offset = self.config.climate.longitude_deg / 15.0 * SECONDS_PER_HOUR;
        let date = civil_date(((time.unix_seconds + offset) / SECONDS_PER_DAY).floor() as i64);
        let month = MONTHS
            .get(date.month.saturating_sub(1) as usize)
            .copied()
            .unwrap_or("");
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
    use ow_geo::Geodetic;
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
    fn clocks_read_hours_and_minutes() {
        assert_eq!(clock_text(14.09), "14:05");
        assert_eq!(clock_text(23.999), "23:59");
        assert_eq!(clock_text(24.0), "00:00");
    }
}
