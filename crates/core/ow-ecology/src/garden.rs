//! Beds that people plant and tend: how what grows in them ripens, and what it takes.

use ow_inventory::Crop;
use ow_math::season;
use ow_rules::rule_struct;

rule_struct! {
    /// How trees grow and how players garden. Days are those of the world's own clock.
    pub struct GrowthRules under "growth" {
        /// 1 has trees that were felled grow again from small ones; 0 has the town put grown
        /// ones there.
        trees: 1.0,
        /// How many times as fast trees grow as in life. At 12 a month does for a year.
        trees_pace: 12.0,
        /// 1 has the seeds of some trees come up by themselves.
        seeds: 1.0,
        /// 1 has gales tear limbs off trees.
        storms: 1.0,
        /// From which speed on gusts do that, in metres per second.
        storms_from_m_s: 14.0,
        /// After how many days a tree has closed up where it lost limbs. Negative for never.
        limbs_days: 90.0,
        /// 1 lets players plant trees and beds of their own.
        gardens: 1.0,
        /// How many times as fast what is sown in beds grows as in life.
        beds_pace: 12.0,
        /// How many days the soil of a bed stays moist without rain.
        moist_days: 2.5,
        /// After how many days without water what grows in a bed is dead.
        withers_days: 12.0,
        /// How many beds and trees of their own a player may have at once.
        most_each: 24.0,
    }
}

/// How much rain soaks a bed that is dry, in millimetres.
const SOAKS_MM: f64 = 6.0;
/// How much of the pace of its own season what likes warmth has at the coldest time of the year.
const COLD_PACE: f64 = 0.4;
/// The days between which it is warm enough for it, counted from the turn of the year.
const WARM: (f64, f64) = (75.0, 320.0);
/// In steps of at most how many days a bed is followed, and how many of them at most.
const STEP_DAYS: f64 = 0.125;
const MOST_STEPS: f64 = 4_000.0;

/// What there is to know of a crop.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CropFacts {
    /// How many days it takes to be ripe in life, in its season.
    pub ripe_days: f64,
    /// Whether it grows slowly in winter.
    pub likes_warmth: bool,
    /// The item that is picked, and how many.
    pub gives: (&'static str, u32),
    /// How many times there is something to pick before it is done.
    pub times: u8,
    /// What it is called in a sentence: `tomatoes`.
    pub words: &'static str,
}

/// What there is to know of a crop.
pub fn crop_facts(crop: Crop) -> CropFacts {
    let (ripe_days, likes_warmth, gives, times, words) = match crop {
        Crop::Tomatoes => (75.0, true, ("tomatoes", 4), 4, "tomatoes"),
        Crop::Lettuce => (45.0, false, ("lettuce", 5), 1, "lettuce"),
        Crop::Beans => (55.0, true, ("green-beans", 3), 4, "beans"),
        Crop::Corn => (80.0, true, ("ear-of-corn", 9), 1, "corn"),
        Crop::Pumpkins => (100.0, true, ("pumpkin", 3), 1, "pumpkins"),
        Crop::Sunflowers => (80.0, true, ("sunflower", 5), 1, "sunflowers"),
    };
    CropFacts {
        ripe_days,
        likes_warmth,
        gives,
        times,
        words,
    }
}

/// How grown what is picked several times is right after that, of ripe.
const AFTER_PICKING: f32 = 0.7;

/// What grows in a bed.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Bed {
    /// What was sown.
    pub crop: Crop,
    /// How far it is, 0 when it is sown and 1 when it is ripe.
    pub grown: f32,
    /// How moist the soil is, 0 to 1.
    pub moist: f32,
    /// For how many days it has had no water.
    pub dry_days: f32,
    /// How many times it has been picked.
    pub picked: u8,
}

impl Bed {
    /// A bed that has just been sown, into soil that was watered.
    pub fn sown(crop: Crop) -> Self {
        Self {
            crop,
            grown: 0.0,
            moist: 0.5,
            dry_days: 0.0,
            picked: 0,
        }
    }

    /// Whether there is something to pick.
    pub fn is_ripe(&self) -> bool {
        self.grown >= 1.0
    }

    /// Whether it died of thirst.
    pub fn is_dead(&self, rules: &GrowthRules) -> bool {
        f64::from(self.dry_days) >= rules.withers_days.max(0.1)
    }

    /// Waters it.
    pub fn water(&mut self) {
        (self.moist, self.dry_days) = (1.0, 0.0);
    }

    /// Lets `days` go by, in which `rain_mm` falls each day, at a day of the year.
    pub fn step(&mut self, days: f64, rain_mm: f64, day_of_year: f64, rules: &GrowthRules) {
        let count = (days.max(0.0) / STEP_DAYS).ceil().min(MOST_STEPS);
        if count < 1.0 || self.is_dead(rules) {
            return;
        }
        let step = days / count;
        let facts = crop_facts(self.crop);
        let warmth = if facts.likes_warmth {
            let warm = season::during(day_of_year, WARM.0, WARM.1);
            COLD_PACE + (1.0 - COLD_PACE) * warm
        } else {
            1.0
        };
        let ripens = step * rules.beds_pace.max(0.0) * warmth / facts.ripe_days;
        for _ in 0..count as u32 {
            let change = rain_mm / SOAKS_MM - 1.0 / rules.moist_days.max(0.01);
            self.moist = (f64::from(self.moist) + change * step).clamp(0.0, 1.0) as f32;
            if self.moist > 0.0 {
                self.dry_days = 0.0;
                self.grown = (f64::from(self.grown) + ripens).min(1.0) as f32;
            } else {
                self.dry_days += step as f32;
                if self.is_dead(rules) {
                    return;
                }
            }
        }
    }

    /// Picks what is ripe. Returns whether the plants stay and bear again.
    pub fn pick(&mut self) -> bool {
        self.picked = self.picked.saturating_add(1);
        self.grown = AFTER_PICKING;
        self.picked < crop_facts(self.crop).times
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const JULY: f64 = 195.0;

    #[test]
    fn what_is_watered_ripens_and_what_is_not_dies() {
        let rules = GrowthRules::default();
        for crop in Crop::ALL {
            let mut bed = Bed::sown(*crop);
            let mut left = bed;
            let mut days = 0;
            while !bed.is_ripe() {
                bed.water();
                bed.step(1.0, 0.0, JULY, &rules);
                days += 1;
                assert!(days < 20, "{crop:?}");
            }
            assert!(days >= 3, "{crop:?}");
            left.step(5.0, 0.0, JULY, &rules);
            assert!(!left.is_dead(&rules) && !left.is_ripe());
            let so_far = left.grown;
            left.step(5.0, 0.0, JULY, &rules);
            assert_eq!(left.grown, so_far);
            left.step(10.0, 0.0, JULY, &rules);
            assert!(left.is_dead(&rules));
        }
    }

    #[test]
    fn rain_does_as_well_and_winter_holds_up_what_likes_warmth() {
        let rules = GrowthRules::default();
        let after = |crop, rain_mm, day| {
            let mut bed = Bed::sown(crop);
            bed.step(3.0, rain_mm, day, &rules);
            bed.grown
        };
        assert!(after(Crop::Corn, 5.0, JULY) > after(Crop::Corn, 0.0, JULY));
        assert!(after(Crop::Corn, 5.0, JULY) > 1.8 * after(Crop::Corn, 5.0, 10.0));
        assert_eq!(
            after(Crop::Lettuce, 5.0, JULY),
            after(Crop::Lettuce, 5.0, 10.0)
        );
    }

    #[test]
    fn a_long_time_in_one_piece_is_as_good_as_in_many() {
        let rules = GrowthRules::default();
        let (mut one, mut many) = (Bed::sown(Crop::Tomatoes), Bed::sown(Crop::Tomatoes));
        one.step(1.5, 0.0, JULY, &rules);
        for _ in 0..150 {
            many.step(0.01, 0.0, JULY, &rules);
        }
        assert!((one.grown - many.grown).abs() < 0.05);
        assert!((one.moist - many.moist).abs() < 0.01);
    }

    #[test]
    fn some_are_picked_again_and_others_are_done() {
        let mut tomatoes = Bed::sown(Crop::Tomatoes);
        tomatoes.grown = 1.0;
        assert!(tomatoes.pick() && !tomatoes.is_ripe());
        assert!(tomatoes.pick() && tomatoes.pick() && !tomatoes.pick());
        assert!(!Bed::sown(Crop::Corn).pick());
        let catalogue = ow_inventory::Catalogue::built_in();
        for crop in Crop::ALL {
            assert!(catalogue.get(crop_facts(*crop).gives.0).is_some());
        }
    }
}
