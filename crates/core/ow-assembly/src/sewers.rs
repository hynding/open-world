//! The sewers under the larger streets: where the air is foul, where rats live, and when one is
//! blocked so that what it carries comes up through a cover in the street.

use ow_math::SeededRng;
use ow_rules::rule_struct;

rule_struct! {
    /// How the sewers under the larger streets behave.
    pub struct SewerRules under "sewers" {
        /// 1 lets people climb down into them and has them get blocked; 0 does neither.
        enabled: 1.0,
        /// Rain above this runs into them too, so much that nobody climbs down, in millimetres
        /// an hour. They are not made for the rain, but it finds its way in.
        flood_mm_h: 30.0,
        /// The share of the chambers that something worth a few dollars has washed up in each
        /// day, 0 to 1.
        finds_share: 0.08,
        /// The share of the chambers that foul air stands in each day, 0 to 1.
        foul_share: 0.12,
        /// How far from the middle of such a chamber it reaches, in metres.
        foul_within_m: 14.0,
        /// How long somebody can be in it before it harms them, in seconds.
        breath_s: 8.0,
        /// How much of the health of somebody who stays in it goes each second, as a share.
        harm_per_second: 0.05,
        /// The share of the chambers that rats live about, 0 to 1.
        rats_share: 0.4,
        /// The most rats that live about one chamber.
        most_rats: 5.0,
        /// How near somebody comes before a rat runs, in metres, and how fast it runs, in
        /// metres per second.
        rats_wary_m: 5.0,
        /// See `rats_wary_m`.
        rats_run_m_s: 3.2,
        /// How many of them are blocked near the players a day by themselves.
        blocks_a_day: 0.4,
        /// How long it takes until the city has cleared one itself, in seconds.
        cleared_after_s: 1500.0,
        /// How many times somebody has to go at what blocks one until it gives.
        blows: 4.0,
        /// What the city pays whoever clears one, in dollars.
        pays_dollars: 120.0,
        /// How high the water stands over the cover that it comes up through, in metres.
        spills_up_m: 0.35,
    }
}

/// Keep what is so in a chamber from following other choices made with the same number.
const FOUL_SALT: u64 = 0x0005_ee6e_f001;
const RATS_SALT: u64 = 0x0005_ee6e_7a75;

impl SewerRules {
    /// Whether the air is foul in the chamber with this number on a day.
    pub fn is_foul(&self, number: u64, day: u64) -> bool {
        let mut rng = SeededRng::new(number ^ FOUL_SALT).fork(day);
        rng.next_f64() < self.foul_share
    }

    /// How many rats live about the chamber with this number.
    pub fn rats(&self, number: u64) -> usize {
        let mut rng = SeededRng::new(number ^ RATS_SALT);
        let most = self.most_rats.clamp(0.0, 12.0);
        if rng.next_f64() >= self.rats_share || most < 1.0 {
            return 0;
        }
        1 + (rng.next_f64() * most) as usize
    }

    /// How much health somebody loses in `dt` seconds who has been in foul air for `been_s`
    /// seconds, as a share of all there is.
    pub fn harm(&self, been_s: f64, dt: f64) -> f64 {
        if been_s > self.breath_s {
            self.harm_per_second.max(0.0) * dt
        } else {
            0.0
        }
    }

    /// How much of a blockage one go at it takes away, as a share.
    pub fn blow(&self) -> f64 {
        1.0 / self.blows.max(1.0)
    }

    /// Whether they are too full of water to climb down into in so much rain.
    pub fn are_flooded(&self, rain_mm_h: f64) -> bool {
        rain_mm_h > self.flood_mm_h
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn some_chambers_are_foul_and_others_the_next_day_and_the_rats_stay() {
        let rules = SewerRules::default();
        let foul =
            |day: u64| -> Vec<u64> { (0..500).filter(|it| rules.is_foul(*it, day)).collect() };
        assert!((30..95).contains(&foul(1).len()), "{}", foul(1).len());
        assert_ne!(foul(1), foul(2));
        let rats: Vec<usize> = (0..500).map(|it| rules.rats(it)).collect();
        let homes = rats.iter().filter(|many| **many > 0).count();
        assert!((150..250).contains(&homes), "{homes}");
        assert!(rats.iter().all(|many| *many <= 6));
        let none = SewerRules {
            rats_share: 0.0,
            ..rules
        };
        assert!((0..500).all(|it| none.rats(it) == 0));
    }

    #[test]
    fn foul_air_harms_only_whoever_stays_and_a_blockage_gives_in_the_end() {
        let rules = SewerRules::default();
        assert_eq!(rules.harm(3.0, 1.0), 0.0);
        assert!(rules.harm(20.0, 1.0) > 0.0);
        assert!((rules.blow() * rules.blows - 1.0).abs() < 1e-9);
        assert!(rules.are_flooded(50.0) && !rules.are_flooded(12.0));
    }
}
