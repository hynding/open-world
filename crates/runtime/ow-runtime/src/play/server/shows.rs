//! When fireworks are let off.

use super::PlayServer;

impl PlayServer {
    /// Whether fireworks are let off after so many seconds of play.
    pub(super) fn has_fireworks(&self, simulated_seconds: f64) -> bool {
        let time = self.world_time(simulated_seconds);
        let day_hours = self.weather_model.local_day(time) as f64 * 24.0;
        let weather = &self.weather;
        self.shows.is_on(
            day_hours + self.weather_model.local_hour(time),
            weather.rain_mm_h,
            weather.wind_east_m_s.hypot(weather.wind_north_m_s),
        )
    }
}
