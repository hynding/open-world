//! When fireworks are let off.

use super::PlayServer;

impl PlayServer {
    /// Whether fireworks are let off after so many seconds of play.
    pub(super) fn has_fireworks(&self, simulated_seconds: f64) -> bool {
        self.fireworks_of(simulated_seconds).is_some()
    }

    /// Whose fireworks are let off after so many seconds of play, if any are: the number of a
    /// festival, or 0 for those of a holiday.
    pub(super) fn fireworks_of(&self, simulated_seconds: f64) -> Option<u8> {
        let time = self.world_time(simulated_seconds);
        let day_hours = self.weather_model.local_day(time) as f64 * 24.0;
        let weather = &self.weather;
        let local_hours = day_hours + self.weather_model.local_hour(time);
        let rain_mm_h = weather.rain_mm_h;
        let wind_m_s = weather.wind_east_m_s.hypot(weather.wind_north_m_s);
        if self.shows.is_on(local_hours, rain_mm_h, wind_m_s) {
            return Some(0);
        }
        let closing = self.town.festival.fireworks_at(local_hours);
        closing
            .filter(|_| self.shows.weather_allows(rain_mm_h, wind_m_s))
            .map(ow_agents::Festival::number)
    }
}
