//! The waves of the sea on the server: as high as the wind makes them.

use super::PlayServer;
use ow_ocean::{SeaRules, SwellTrain};

/// The height above the sea the wind that raises waves is measured at, in
/// metres.
const WIND_AT_M: f64 = 10.0;

/// The sea's waves.
pub(super) struct Swell {
    pub(super) rules: SeaRules,
    trains: Vec<SwellTrain>,
    /// Their height now, trough to crest, in metres. `None` before the
    /// first tick: the sea has been answering the wind for hours by then.
    height_m: Option<f64>,
}

impl Swell {
    pub(super) fn new(rules: SeaRules) -> Self {
        Self {
            rules,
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

    /// One tick of the waves: they follow the wind.
    pub(super) fn step_swell(&mut self, dt: f64) {
        let wind = self.wind_at(WIND_AT_M).length();
        let rules = self.swell.rules;
        let height_m = match self.swell.height_m {
            Some(now_m) => rules.follow_m(now_m, wind, dt),
            None => rules.height_m(wind),
        };
        self.swell.height_m = Some(height_m);
        self.config.ocean.waves = if height_m > 0.0 {
            crate::sea::waves(&self.swell.trains, height_m)
        } else {
            Vec::new()
        };
    }
}
