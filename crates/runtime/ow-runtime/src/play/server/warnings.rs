//! Warnings of the weather, which come on the phone.

use super::PlayServer;
use crate::dates::clock_text;
use ow_sky::WorldTime;
use ow_sound::NoiseKind;
use ow_weather::{Danger, Warning};

/// How often what is to come is looked at anew, in seconds of play, and how far the world's
/// clock may have gone on until then, in seconds.
const LOOKS_EVERY_S: f64 = 60.0;
const LOOKS_AFTER_WORLD_S: f64 = 900.0;
/// How long a message about it is shown, in seconds.
const SHOWN_FOR_S: f64 = 8.0;
/// How long after a danger was last there or to come it is news again, in seconds of the
/// world's clock.
const NEWS_AGAIN_AFTER_S: f64 = 3.0 * 3_600.0;
/// The most warnings a phone lists.
const MOST_LISTED: usize = 2;

/// What a phone knows of the weather to come.
#[derive(Debug, Clone, Default)]
pub(super) struct Alerts {
    /// What there is to warn of, the worst first.
    now: Vec<Warning>,
    /// What the player has been told of, and when it was last there or to come.
    told: Vec<(Danger, WorldTime)>,
    /// When it was last looked at: in seconds of play, and by the world's clock.
    looked: Option<(f64, WorldTime)>,
}

impl Alerts {
    /// Whether it is time to look at the weather again.
    fn is_due(&self, seconds: f64, now: WorldTime) -> bool {
        self.looked.is_none_or(|(then_s, then)| {
            seconds - then_s >= LOOKS_EVERY_S
                || (now.unix_seconds - then.unix_seconds).abs() >= LOOKS_AFTER_WORLD_S
        })
    }

    /// Takes in what there is to warn of, and gives the worst the player has not been told of.
    fn take_in(&mut self, warnings: Vec<Warning>, now: WorldTime) -> Option<Warning> {
        let ago_s = |then: WorldTime| (now.unix_seconds - then.unix_seconds).abs();
        self.told
            .retain(|(_, last)| ago_s(*last) < NEWS_AGAIN_AFTER_S);
        for (danger, last) in &mut self.told {
            if warnings.iter().any(|warning| warning.danger == *danger) {
                *last = now;
            }
        }
        self.now = warnings;
        let is_told = |danger| self.told.iter().any(|(told, _)| *told == danger);
        let news = self.now.iter().find(|warning| !is_told(warning.danger));
        news.copied()
    }
}

impl PlayServer {
    /// A warning in one line: what, from when and until when.
    fn warning_words(&self, warning: &Warning) -> String {
        let clock = |at: WorldTime| clock_text(self.weather_model.local_hour(at));
        let what = warning.danger.words();
        let when = match (warning.from, warning.until) {
            (Some(from), Some(until)) => format!("from {} to {}", clock(from), clock(until)),
            (Some(from), None) => format!("from {}", clock(from)),
            (None, Some(until)) => format!("until {}", clock(until)),
            (None, None) => "now".to_owned(),
        };
        format!("Weather warning: {what}, {when}")
    }

    /// The warnings a phone lists.
    pub(super) fn warning_lines(&self, player: &super::Player, now: WorldTime) -> Vec<String> {
        let is_over = |warning: &&Warning| {
            (warning.until).is_some_and(|until| until.unix_seconds < now.unix_seconds)
        };
        let there = player.phone.alerts.now.iter();
        let listed = there.filter(|warning| !is_over(warning)).take(MOST_LISTED);
        listed.map(|warning| self.warning_words(warning)).collect()
    }

    /// Looks at the weather to come for each player who has a signal, and tells them of what
    /// is dangerous once.
    pub(super) fn warn_of_weather(&mut self, seconds: f64) {
        let now = self.world_time(seconds);
        if !self.masts.has_signal(&self.signal_rules) {
            return;
        }
        let due: Vec<_> = self
            .players
            .iter()
            .filter(|(_, player)| player.world_known && player.phone.alerts.is_due(seconds, now))
            .map(|(peer, player)| (*peer, player.place))
            .collect();
        for (peer, place) in due {
            let site =
                (self.weather_model).site(place.latitude_rad, place.longitude_rad, place.height_m);
            let waves_m = |wind_m_s: f64| self.swell.rules.height_m(wind_m_s);
            let warnings = (self.warning_rules).warnings(&self.weather_model, now, site, &waves_m);
            let Some(player) = self.players.get_mut(&peer) else {
                continue;
            };
            let news = player.phone.alerts.take_in(warnings, now);
            if news.is_some() && player.said.is_some() {
                // Something else is being told: this comes right after it.
                continue;
            }
            player.phone.alerts.looked = Some((seconds, now));
            let Some(warning) = news else {
                continue;
            };
            let words = format!(
                "{}. {}",
                self.warning_words(&warning),
                warning.danger.advice()
            );
            if let Some(player) = self.players.get_mut(&peer) {
                player.phone.alerts.told.push((warning.danger, now));
                // The next, if there is one, once this has been read.
                player.phone.alerts.looked =
                    Some((seconds - LOOKS_EVERY_S + SHOWN_FOR_S + 1.0, now));
                player.said = Some((words, seconds + SHOWN_FOR_S));
                let at = player.place.to_ecef();
                self.noise.make(NoiseKind::Buzz, at, 0.0);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn warning(danger: Danger) -> Warning {
        Warning {
            danger,
            from: None,
            until: None,
        }
    }

    #[test]
    fn each_danger_is_news_once_until_it_has_been_gone_for_a_while() {
        let start = WorldTime::from_unix_seconds(1.0e9);
        let at = |hours: f64| start.plus_seconds(hours * 3_600.0);
        let mut alerts = Alerts::default();
        assert!(alerts.is_due(0.0, start));
        let both = vec![warning(Danger::Lightning), warning(Danger::StrongWind)];
        let told = |alerts: &mut Alerts, warnings, now| {
            let news = alerts.take_in(warnings, now)?;
            alerts.told.push((news.danger, now));
            Some(news.danger)
        };
        assert_eq!(
            told(&mut alerts, both.clone(), at(0.0)),
            Some(Danger::Lightning)
        );
        assert_eq!(
            told(&mut alerts, both.clone(), at(0.1)),
            Some(Danger::StrongWind)
        );
        for hours in [1.0, 3.5, 6.0] {
            assert_eq!(told(&mut alerts, both.clone(), at(hours)), None);
        }
        assert_eq!(told(&mut alerts, Vec::new(), at(7.0)), None);
        assert_eq!(told(&mut alerts, both.clone(), at(8.0)), None);
        assert_eq!(told(&mut alerts, Vec::new(), at(12.0)), None);
        assert_eq!(told(&mut alerts, both, at(13.0)), Some(Danger::Lightning));
    }

    #[test]
    fn the_weather_is_looked_at_again_after_a_while_or_a_nights_sleep() {
        let now = WorldTime::from_unix_seconds(1.0e9);
        let alerts = Alerts {
            looked: Some((100.0, now)),
            ..Alerts::default()
        };
        assert!(!alerts.is_due(130.0, now.plus_seconds(30.0)));
        assert!(alerts.is_due(160.0, now.plus_seconds(60.0)));
        assert!(alerts.is_due(101.0, now.plus_seconds(8.0 * 3_600.0)));
    }
}
