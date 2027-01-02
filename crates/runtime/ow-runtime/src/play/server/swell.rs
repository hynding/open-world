//! The sea on the server: its waves are as high as the wind makes them, and it
//! stands where the tide has it.

use super::PlayServer;
use ow_geo::Geodetic;
use ow_ocean::{GlowRules, SeaRules, SwellTrain, TideRules, sea_glow};
use ow_sky::sun_elevation_rad;

/// The height above the sea the wind that raises waves is measured at, in
/// metres.
const WIND_AT_M: f64 = 10.0;

/// The sea's waves and its tide.
pub(super) struct Swell {
    pub(super) rules: SeaRules,
    glow: GlowRules,
    pub(super) tide: TideRules,
    trains: Vec<SwellTrain>,
    /// Their height now, trough to crest, in metres. `None` before the
    /// first tick: the sea has been answering the wind for hours by then.
    height_m: Option<f64>,
}

impl Swell {
    pub(super) fn new(rules: SeaRules, glow: GlowRules, tide: TideRules) -> Self {
        Self {
            rules,
            glow,
            tide,
            trains: crate::sea::swell_trains(),
            height_m: None,
        }
    }

    /// Their height now, trough to crest, in metres.
    pub(super) fn height_m(&self) -> f64 {
        self.height_m.unwrap_or(0.0)
    }
}

impl PlayServer {
    /// How high the sea's waves are, trough to crest, in metres.
    pub fn wave_height_m(&self) -> f64 {
        self.swell.height_m()
    }

    /// How brightly the sea at a place glows where it is stirred, 0 to 1, after
    /// `simulated_seconds` of play.
    pub(super) fn sea_glow(&self, place: Geodetic, simulated_seconds: f64) -> f64 {
        let time = self.world_time(simulated_seconds);
        let sun_rad = sun_elevation_rad(time, place);
        sea_glow(time.unix_seconds, sun_rad, &self.swell.glow)
    }

    /// How high the sea stands without waves or a storm surge, in metres over
    /// the zero of the ground's heights.
    pub fn tide_level_m(&self) -> f64 {
        // What a tsunami takes away is gone from the sea.
        self.config.ocean.level_m() - self.surges.rise_m().max(0.0)
    }

    /// Has the sea where the tide has it after `simulated_seconds` of play.
    pub(super) fn step_tide(&mut self, simulated_seconds: f64) {
        let day = self.world_time(simulated_seconds).julian_day();
        self.config.ocean.tide_m = self.swell.tide.level_at_julian_day_m(day);
        self.surges.inflow.tide = self.swell.tide.at_julian_day(day);
    }

    /// One tick of the waves: they follow the wind.
    pub(super) fn step_swell(&mut self, dt: f64, simulated_seconds: f64) {
        let wind = self.wind_at(WIND_AT_M).length();
        let rules = self.swell.rules;
        let height_m = match self.swell.height_m {
            Some(now_m) => rules.follow_m(now_m, wind, dt),
            None => rules.height_m(wind),
        };
        self.swell.height_m = Some(height_m);
        self.surges.inflow.waves_m = height_m;
        self.surges.inflow.seconds = simulated_seconds;
        self.config.ocean.waves = if height_m > 0.0 {
            crate::sea::waves(&self.swell.trains, height_m)
        } else {
            Vec::new()
        };
    }
}
