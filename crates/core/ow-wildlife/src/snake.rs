//! A rattlesnake: it lies in the warmth, rattles when someone is near, strikes only
//! at whoever stays close all the same, and would sooner be left alone.

use ow_rules::rule_struct;

rule_struct! {
    /// Where rattlesnakes are and what they put up with.
    pub struct SnakeRules under "snakes" {
        /// 1 has rattlesnakes in the hills; 0 has none.
        enabled: 1.0,
        /// The share of the squares of wild land, each about 280 metres wide, that
        /// have one.
        hill_share: 0.4,
        /// How near someone comes before it rattles, in metres.
        warns_within_m: 5.0,
        /// How near someone has to be for it to strike, in metres.
        strikes_within_m: 1.0,
        /// How long they have to be so near with it rattling, in seconds.
        strikes_after_s: 1.2,
        /// How much of their health a bite takes, 0 to 1. It never takes the last.
        bite_harm: 0.25,
        /// How long someone may stand near before it goes, in seconds.
        goes_after_s: 14.0,
        /// How fast it crawls, in metres per second.
        crawls_m_s: 0.7,
    }
}

/// The coldest and the hottest air they are out in, in degrees Celsius.
const OUT_FROM_C: f64 = 17.0;
const OUT_TO_C: f64 = 36.0;
/// How long after someone has gone it is still again, in seconds.
const CALMS_AFTER_S: f64 = 4.0;

/// What a snake is doing.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SnakeMood {
    /// Lying still.
    #[default]
    Lying,
    /// Coiled up with its tail going.
    Rattling,
    /// Crawling away to somewhere else.
    Going,
}

/// One rattlesnake.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Snake {
    mood: SnakeMood,
    /// How long it has rattled, how long someone has been close enough to be struck
    /// and how long nobody has been near, in seconds.
    rattled_s: f64,
    close_s: f64,
    alone_s: f64,
}

impl SnakeRules {
    /// Whether the square whose lot, from 0 to 1, is `lot` has one lying out in air
    /// of `air_c` degrees Celsius.
    pub fn is_out(&self, lot: f64, air_c: f64) -> bool {
        self.enabled >= 0.5 && lot < self.hill_share && (OUT_FROM_C..OUT_TO_C).contains(&air_c)
    }
}

impl Snake {
    /// What it is doing.
    pub fn mood(&self) -> SnakeMood {
        self.mood
    }

    /// Lets `dt` seconds go by with the nearest person `away_m` metres off. Returns
    /// whether it strikes at them.
    pub fn step(&mut self, dt: f64, away_m: f64, rules: &SnakeRules) -> bool {
        match self.mood {
            SnakeMood::Going => false,
            SnakeMood::Lying => {
                if away_m < rules.warns_within_m {
                    *self = Self {
                        mood: SnakeMood::Rattling,
                        ..Self::default()
                    };
                }
                false
            }
            SnakeMood::Rattling => {
                self.rattled_s += dt;
                if away_m < rules.warns_within_m {
                    self.alone_s = 0.0;
                } else {
                    self.alone_s += dt;
                }
                if away_m < rules.strikes_within_m {
                    self.close_s += dt;
                } else {
                    self.close_s = 0.0;
                }
                if self.close_s > rules.strikes_after_s {
                    self.mood = SnakeMood::Going;
                    return true;
                }
                if self.alone_s > CALMS_AFTER_S {
                    self.mood = SnakeMood::Lying;
                } else if self.rattled_s > rules.goes_after_s {
                    self.mood = SnakeMood::Going;
                }
                false
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// How it stands after someone has been so far off for some seconds, and how
    /// often it struck.
    fn after(snake: &mut Snake, away_m: f64, seconds: f64) -> u32 {
        let rules = SnakeRules::default();
        let ticks = (seconds * 60.0) as u32;
        (0..ticks)
            .map(|_| u32::from(snake.step(1.0 / 60.0, away_m, &rules)))
            .sum()
    }

    #[test]
    fn it_warns_first_and_strikes_once_at_whoever_stays() {
        let mut snake = Snake::default();
        assert_eq!(after(&mut snake, 20.0, 5.0), 0);
        assert_eq!(snake.mood(), SnakeMood::Lying);
        assert_eq!(after(&mut snake, 0.5, 1.0), 0);
        assert_eq!(snake.mood(), SnakeMood::Rattling);
        assert_eq!(after(&mut snake, 0.5, 3.0), 1);
        assert_eq!(snake.mood(), SnakeMood::Going);
    }

    #[test]
    fn it_calms_down_when_left_and_goes_when_it_is_not() {
        let mut snake = Snake::default();
        assert_eq!(after(&mut snake, 3.0, 2.0), 0);
        assert_eq!(after(&mut snake, 9.0, 5.0), 0);
        assert_eq!(snake.mood(), SnakeMood::Lying);
        assert_eq!(after(&mut snake, 3.0, 20.0), 0);
        assert_eq!(snake.mood(), SnakeMood::Going);
    }

    #[test]
    fn none_are_out_in_the_cold_or_where_none_live() {
        let rules = SnakeRules::default();
        assert!(rules.is_out(0.1, 25.0));
        assert!(!rules.is_out(0.1, 9.0) && !rules.is_out(0.1, 41.0));
        assert!(!rules.is_out(0.9, 25.0));
    }
}
