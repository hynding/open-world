//! People who play music on the street, and those who stop to listen.

use ow_math::SeededRng;
use ow_rules::rule_struct;

rule_struct! {
    /// How music is played on the streets.
    pub struct StreetRules under "street" {
        /// 1 has people play outside shops; 0 has nobody.
        buskers: 1.0,
        /// The share of shops that have somebody play outside at a time,
        /// from 0 to 1.
        busker_share: 0.12,
        /// The hour of the day from which they play.
        busker_from_hour: 11.0,
        /// The hour of the day at which they stop.
        busker_until_hour: 22.0,
        /// How long somebody plays in one place, in hours of the day.
        busker_hours: 2.0,
        /// They play while at least this share of those who would be out are
        /// not kept in by the weather, from 0 to 1.
        busker_weather: 0.7,
        /// How far off those who walk by hear it and turn aside, in metres.
        gathers_within_m: 14.0,
        /// The share of those who walk by that stop, from 0 to 1.
        listener_share: 0.5,
        /// The most who stand there at once.
        listeners_most: 6.0,
        /// The shortest that someone listens, in seconds.
        listens_least_s: 25.0,
        /// The longest that someone listens, in seconds.
        listens_most_s: 90.0,
        /// The share of those who listen that leave a coin, from 0 to 1.
        tip_share: 0.4,
        /// What they leave, in dollars, and what a player does.
        tip_dollars: 1.0,
    }
}

impl StreetRules {
    /// Which turn at playing it is, counted from long ago, and whether anyone
    /// plays then. `local_hours` counts the hours of local time from the same
    /// moment always, and `outdoor_share` is how many the weather lets out, 0
    /// to 1.
    pub fn turn(&self, local_hours: f64, outdoor_share: f64) -> (u64, bool) {
        let turn = (local_hours / self.busker_hours.max(0.1)).floor().max(0.0) as u64;
        let hour = local_hours.rem_euclid(24.0);
        let plays = self.buskers >= 0.5
            && (self.busker_from_hour..self.busker_until_hour).contains(&hour)
            && outdoor_share >= self.busker_weather;
        (turn, plays)
    }

    /// The number of whoever plays outside a shop in a turn, if anybody does.
    pub fn plays_outside(&self, shop: u64, turn: u64) -> Option<u64> {
        let mut rng = SeededRng::new(0x6775_6974_6172 ^ shop).fork(turn);
        (rng.next_f64() < self.busker_share).then(|| rng.next_u64())
    }

    /// Whether someone with a number stops for whoever has another, and if so
    /// for how long, in seconds, and what they leave, in cents.
    pub fn listens(&self, who: u64, to: u64) -> Option<(f64, i64)> {
        let mut rng = SeededRng::new(who).fork(to);
        if rng.next_f64() >= self.listener_share {
            return None;
        }
        let least_s = self.listens_least_s.max(0.0);
        let for_s = rng.range(least_s, self.listens_most_s.max(least_s + 1.0));
        let leaves = rng.next_f64() < self.tip_share;
        let cents = if leaves { self.tip_cents() } else { 0 };
        Some((for_s, cents))
    }

    /// What one coin is worth, in cents.
    pub fn tip_cents(&self) -> i64 {
        (self.tip_dollars.max(0.0) * 100.0).round() as i64
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn they_play_in_turns_by_day_in_fair_weather() {
        let rules = StreetRules::default();
        let noon = 24.0 * 9_000.0 + 12.5;
        let (turn, plays) = rules.turn(noon, 1.0);
        assert!(plays);
        assert_eq!(rules.turn(noon + 1.0, 1.0), (turn, true));
        assert_eq!(rules.turn(noon + 2.0, 1.0), (turn + 1, true));
        assert!(!rules.turn(noon, 0.3).1, "in the rain");
        assert!(!rules.turn(noon + 12.0, 1.0).1, "at night");
        let quiet = StreetRules {
            buskers: 0.0,
            ..rules
        };
        assert!(!quiet.turn(noon, 1.0).1);
    }

    #[test]
    fn a_share_of_shops_has_music_and_a_share_of_people_stops() {
        let rules = StreetRules::default();
        let with = (0..4_000)
            .filter(|shop| rules.plays_outside(*shop, 7).is_some())
            .count() as f64;
        assert!((with / 4_000.0 - rules.busker_share).abs() < 0.02, "{with}");
        assert_eq!(rules.plays_outside(5, 9), rules.plays_outside(5, 9));
        let stops: Vec<(f64, i64)> = (0..4_000).filter_map(|who| rules.listens(who, 3)).collect();
        let share = stops.len() as f64 / 4_000.0;
        assert!((share - rules.listener_share).abs() < 0.04, "{share}");
        let tips = stops.iter().filter(|(_, cents)| *cents == 100).count() as f64;
        assert!((tips / stops.len() as f64 - rules.tip_share).abs() < 0.05);
        for (for_s, _) in stops {
            assert!((rules.listens_least_s..rules.listens_most_s).contains(&for_s));
        }
    }
}
