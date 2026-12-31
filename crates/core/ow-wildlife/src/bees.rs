//! A swarm of honey bees that has left its hive and rests on a tree while it looks for another.
//!
//! It harms nobody who leaves it be. Whoever stays close, or strikes it, has it come after
//! them until they are far enough, in the water or behind a door.

use ow_rules::rule_struct;

rule_struct! {
    /// Where bees swarm and what they put up with.
    pub struct BeeRules under "bees" {
        /// 1 has swarms in spring and early summer; 0 has none.
        enabled: 1.0,
        /// The share of the squares of the map, each about 280 metres wide, that have one on
        /// a day of the season.
        square_share: 0.06,
        /// 1 has them in every month; 0 in spring and early summer alone.
        all_year: 0.0,
        /// How near somebody comes before they grow restless, in metres.
        restless_within_m: 3.2,
        /// How long somebody has to stay so near before they come after them, in seconds.
        roused_after_s: 5.0,
        /// How fast they fly after somebody, in metres per second: a little slower than one
        /// runs.
        chases_m_s: 5.2,
        /// How far from their tree they follow, in metres.
        chases_within_m: 32.0,
        /// How near they have to be to sting, in metres.
        stings_within_m: 1.6,
        /// How often one stings, in seconds.
        stings_every_s: 1.1,
        /// How much of their health a sting takes, 0 to 1. It never takes the last.
        sting_harm: 0.03,
        /// How long after they lost whoever they were after they are back and calm, in
        /// seconds.
        calms_after_s: 7.0,
        /// How long a beekeeper needs until they are there, in seconds.
        keeper_comes_s: 20.0,
        /// How long a beekeeper needs to have them in a box, in seconds.
        keeper_works_s: 18.0,
    }
}

/// The months they swarm in, the hours they are out, and the air they need, in degrees
/// Celsius.
const MONTHS: std::ops::RangeInclusive<u32> = 3..=7;
const HOURS: std::ops::Range<f64> = 8.5..19.0;
const FROM_C: f64 = 15.0;

/// What a swarm is doing.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum BeeMood {
    /// Hanging together on a tree.
    #[default]
    Resting,
    /// Still there, but louder: somebody is close.
    Restless,
    /// In the air after somebody.
    Roused,
}

/// What came of a moment of a swarm.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BeeDeed {
    /// Nothing.
    Nothing,
    /// They have begun to go after somebody.
    Rises,
    /// One stung.
    Stings,
    /// They are back on their tree.
    Settles,
}

/// One swarm.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Swarm {
    mood: BeeMood,
    /// How long somebody has been close, how long nobody could be reached, and how long ago
    /// one stung, in seconds.
    close_s: f64,
    lost_s: f64,
    stung_s: f64,
}

impl BeeRules {
    /// Whether a square whose lot, from 0 to 1, is `lot` has a swarm in a month from 1 to 12,
    /// at an hour of the day, in air of `air_c` degrees Celsius without much rain.
    pub fn is_out(&self, lot: f64, (month, hour): (u32, f64), (air_c, rain): (f64, f64)) -> bool {
        self.enabled >= 0.5
            && lot < self.square_share
            && (self.all_year >= 0.5 || MONTHS.contains(&month))
            && HOURS.contains(&hour)
            && air_c >= FROM_C
            && rain < 0.5
    }
}

impl Swarm {
    /// What it is doing.
    pub fn mood(&self) -> BeeMood {
        self.mood
    }

    /// Somebody struck it.
    pub fn is_struck(&mut self) {
        self.close_s = f64::INFINITY;
    }

    /// Lets `dt` seconds go by. `near_m` is how far the nearest person whom bees can get at is
    /// from the tree, and `reached_m` how far whoever they are after is from where they fly:
    /// `None` once those are out of their reach.
    pub fn step(
        &mut self,
        dt: f64,
        near_m: f64,
        reached_m: Option<f64>,
        rules: &BeeRules,
    ) -> BeeDeed {
        if self.mood == BeeMood::Roused {
            self.stung_s += dt;
            let Some(reached_m) = reached_m else {
                self.lost_s += dt;
                if self.lost_s < rules.calms_after_s {
                    return BeeDeed::Nothing;
                }
                *self = Self::default();
                return BeeDeed::Settles;
            };
            self.lost_s = 0.0;
            if reached_m < rules.stings_within_m && self.stung_s >= rules.stings_every_s {
                self.stung_s = 0.0;
                return BeeDeed::Stings;
            }
            return BeeDeed::Nothing;
        }
        let is_close = near_m < rules.restless_within_m;
        // They forget somebody who has gone twice as fast as they notice them.
        self.close_s = if is_close {
            self.close_s + dt
        } else {
            (self.close_s - 2.0 * dt).max(0.0)
        };
        if self.close_s > rules.roused_after_s {
            *self = Self {
                mood: BeeMood::Roused,
                ..Self::default()
            };
            return BeeDeed::Rises;
        }
        self.mood = if self.close_s > 0.0 {
            BeeMood::Restless
        } else {
            BeeMood::Resting
        };
        BeeDeed::Nothing
    }
}

/// How many bees there are to be seen about a swarm.
pub const BEES_SHOWN: u32 = 90;

/// Where a bee of a swarm is `seconds` into the time everybody shares, in metres right, up and
/// back of the middle of it, when they fly `out_m` round it. No two go the same way.
pub fn bee(number: u32, seconds: f64, out_m: f64) -> [f64; 3] {
    // Three slow circles for each, turned by steps that never meet again.
    let share = |step: f64| (f64::from(number) * step).fract();
    let turn = |per_s: f64, from: f64| (seconds * per_s + from) * std::f64::consts::TAU;
    let (own, other) = (share(0.618_034), share(0.754_878));
    let far = 0.35 + 0.65 * share(0.569_840);
    let quick = 0.32 + 0.4 * own;
    let wobble = 0.16 * turn(1.7 + other, own).sin();
    let round = turn(
        if number.is_multiple_of(2) {
            quick
        } else {
            -quick
        },
        other,
    );
    let tilt = turn(0.13 + 0.1 * other, own);
    let out = out_m * (far + wobble);
    [
        round.cos() * out,
        (round.sin() * tilt.sin() * 0.8 + 0.2 * turn(0.9, other).sin()) * out,
        round.sin() * tilt.cos() * out,
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    const DT: f64 = 1.0 / 60.0;

    #[test]
    fn it_lets_people_pass_and_comes_after_whoever_stays() {
        let rules = BeeRules::default();
        let mut swarm = Swarm::default();
        // Past it in two seconds.
        for _ in 0..120 {
            assert_eq!(swarm.step(DT, 1.5, None, &rules), BeeDeed::Nothing);
        }
        assert_eq!(swarm.mood(), BeeMood::Restless);
        for _ in 0..120 {
            swarm.step(DT, 9.0, None, &rules);
        }
        assert_eq!(swarm.mood(), BeeMood::Resting);
        let rises = (0..600).position(|_| swarm.step(DT, 1.5, None, &rules) == BeeDeed::Rises);
        let after_s = rises.map(|ticks| ticks as f64 * DT);
        assert!(
            after_s.is_some_and(|s| (4.5..5.5).contains(&s)),
            "{after_s:?}"
        );
        let stings = (0..600)
            .filter(|_| swarm.step(DT, 9.0, Some(0.8), &rules) == BeeDeed::Stings)
            .count();
        assert!((8..=10).contains(&stings), "{stings} in ten seconds");
        let settles = (0..900).position(|_| swarm.step(DT, 40.0, None, &rules) == BeeDeed::Settles);
        assert!(settles.is_some());
        assert_eq!(swarm.mood(), BeeMood::Resting);
    }

    #[test]
    fn it_minds_being_struck_at_once() {
        let mut swarm = Swarm::default();
        swarm.is_struck();
        let rules = BeeRules::default();
        assert_eq!(swarm.step(DT, 9.0, None, &rules), BeeDeed::Rises);
    }

    #[test]
    fn they_swarm_on_warm_days_in_spring() {
        let rules = BeeRules::default();
        let noon = |month: u32| rules.is_out(0.0, (month, 12.0), (20.0, 0.0));
        assert!(noon(4) && !noon(11));
        assert!(!rules.is_out(0.9, (4, 12.0), (20.0, 0.0)));
        assert!(!rules.is_out(0.0, (4, 12.0), (8.0, 0.0)), "in the cold");
        assert!(!rules.is_out(0.0, (4, 12.0), (20.0, 3.0)), "in the rain");
        assert!(!rules.is_out(0.0, (4, 23.0), (20.0, 0.0)), "at night");
    }

    #[test]
    fn bees_fly_round_their_middle_and_none_leaps() {
        for number in 0..BEES_SHOWN {
            let mut was = bee(number, 0.0, 1.0);
            for step in 1..200 {
                let now = bee(number, f64::from(step) * 0.02, 1.0);
                let apart = |a: [f64; 3], b: [f64; 3]| {
                    let part = |at: usize| (a[at] - b[at]).powi(2);
                    (part(0) + part(1) + part(2)).sqrt()
                };
                assert!(apart(now, was) < 0.2, "bee {number}");
                assert!(apart(now, [0.0; 3]) < 1.7, "bee {number}");
                was = now;
            }
        }
    }
}
