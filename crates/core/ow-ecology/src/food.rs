//! Who eats what, and how many of each the land feeds.

use crate::Growth;
use std::f64::consts::TAU;

/// The days in a year.
const YEAR_DAYS: f64 = 365.25;

/// A kind of animal whose number follows what it eats.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Creature {
    /// Brush rabbits.
    Rabbit,
    /// Mule deer.
    Deer,
    /// Coyotes.
    Coyote,
    /// Red-tailed hawks.
    Hawk,
}

/// Something eaten.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Food {
    /// Green grass and herbs.
    Grass,
    /// The leaves of shrubs.
    Browse,
    /// Another animal of the table.
    Prey(Creature),
    /// Whatever else there is, the same all year: carrion, seeds, bark,
    /// mice, and what people throw away.
    Scraps,
}

/// A row of the food web.
struct Living {
    creature: Creature,
    /// What it eats, with the share of its diet.
    eats: &'static [(Food, f64)],
    /// The share of its number born in a year when well fed, and the share
    /// that dies in a year at its usual number.
    turnover_per_year: f64,
    /// The day of the year most are born on.
    born_on: f64,
    /// The fewest and the most there may be, against what is usual, so
    /// that none dies out or swarms.
    limits: (f64, f64),
}

/// The food web.
const WEB: [Living; 4] = [
    Living {
        creature: Creature::Rabbit,
        eats: &[(Food::Grass, 0.4), (Food::Browse, 0.3), (Food::Scraps, 0.3)],
        turnover_per_year: 3.0,
        born_on: 100.0,
        limits: (0.25, 2.5),
    },
    Living {
        creature: Creature::Deer,
        eats: &[(Food::Browse, 0.7), (Food::Grass, 0.3)],
        turnover_per_year: 0.9,
        born_on: 170.0,
        limits: (0.4, 1.8),
    },
    Living {
        creature: Creature::Coyote,
        eats: &[
            (Food::Prey(Creature::Rabbit), 0.5),
            (Food::Prey(Creature::Deer), 0.1),
            (Food::Scraps, 0.4),
        ],
        turnover_per_year: 1.2,
        born_on: 110.0,
        limits: (0.5, 1.6),
    },
    Living {
        creature: Creature::Hawk,
        eats: &[(Food::Prey(Creature::Rabbit), 0.5), (Food::Scraps, 0.5)],
        turnover_per_year: 0.8,
        born_on: 120.0,
        limits: (0.6, 1.5),
    },
];

/// How much grass and browse there is over a usual year, 0 to 1: that much
/// feeds the usual number.
const USUAL_GRASS: f64 = 0.4;
const USUAL_BROWSE: f64 = 0.55;
/// The share of a prey's deaths that are down to what hunts it, at the
/// usual numbers.
const HUNTED_SHARE: f64 = 0.4;
/// How many more are born than die where all is as usual, which makes up for
/// the lean months of every year.
const SPARE_BIRTHS: f64 = 1.12;

/// How many animals there are, each against what is usual: 1 is as many as
/// in an average year.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Numbers([f64; WEB.len()]);

impl Numbers {
    /// As many of everything as in an average year.
    pub fn usual() -> Self {
        Self([1.0; WEB.len()])
    }

    /// How many of a creature there are, against what is usual.
    pub fn of(&self, creature: Creature) -> f64 {
        WEB.iter()
            .zip(self.0)
            .find(|(living, _)| living.creature == creature)
            .map_or(1.0, |(_, number)| number)
    }

    /// How hard a creature is hunted, against what is usual, or `None` for
    /// one that nothing in the web eats.
    fn hunted(&self, creature: Creature) -> Option<f64> {
        let (mut sum, mut weights) = (0.0, 0.0);
        for living in &WEB {
            for (food, share) in living.eats {
                if *food == Food::Prey(creature) {
                    sum += share * self.of(living.creature);
                    weights += share;
                }
            }
        }
        (weights > 0.0).then(|| sum / weights)
    }

    /// The numbers a day later.
    pub(crate) fn after(&self, day_of_year: f64, growth: &Growth) -> Self {
        let mut next = *self;
        for (living, number) in WEB.iter().zip(next.0.iter_mut()) {
            let fed: f64 = living
                .eats
                .iter()
                .map(|(food, share)| {
                    share
                        * match food {
                            Food::Grass => growth.grass / USUAL_GRASS,
                            Food::Browse => growth.scrub / USUAL_BROWSE,
                            Food::Prey(prey) => self.of(*prey),
                            Food::Scraps => 1.0,
                        }
                })
                .sum();
            let a_day = living.turnover_per_year / YEAR_DAYS;
            // Young come mostly at one time of year, and fewer to the hungry.
            let time_of_year = 1.0 + (TAU * (day_of_year - living.born_on) / YEAR_DAYS).cos();
            let born = a_day * SPARE_BIRTHS * time_of_year * fed.clamp(0.0, 2.0).sqrt();
            // The more there are for the food, the more go hungry.
            let crowding = *number / fed.clamp(0.2, 2.0);
            let dies = match self.hunted(living.creature) {
                Some(hunted) => crowding * (1.0 - HUNTED_SHARE) + hunted * HUNTED_SHARE,
                None => crowding,
            };
            *number =
                (*number * (1.0 + born - a_day * dies)).clamp(living.limits.0, living.limits.1);
        }
        next
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Growth over a year that swings around what is usual, times `plenty`.
    fn growth(day: f64, plenty: f64) -> Growth {
        let swing = (TAU * (day - 60.0) / YEAR_DAYS).cos();
        Growth {
            grass: (USUAL_GRASS * (1.0 + swing) * plenty).min(1.0),
            scrub: (USUAL_BROWSE * (1.0 + 0.4 * swing) * plenty).min(1.0),
            ..Growth::SPRING
        }
    }

    /// The average number of each creature in the last of `years`.
    fn run(years: u32, plenty: f64) -> [f64; 4] {
        let mut numbers = Numbers::usual();
        let mut sum = [0.0; 4];
        for day in 0..years * 365 {
            let day_of_year = f64::from(day % 365);
            numbers = numbers.after(day_of_year, &growth(day_of_year, plenty));
            if day >= (years - 1) * 365 {
                for (sum, number) in sum.iter_mut().zip(numbers.0) {
                    *sum += number / 365.0;
                }
            }
        }
        sum
    }

    #[test]
    fn usual_years_keep_about_the_usual_numbers() {
        for (living, number) in WEB.iter().zip(run(20, 1.0)) {
            assert!(
                (0.75..1.3).contains(&number),
                "{:?} settles at {number}",
                living.creature
            );
        }
    }

    #[test]
    fn hunger_climbs_the_web_and_no_one_dies_out() {
        let (lean, usual) = (run(6, 0.3), run(6, 1.0));
        for ((living, lean), usual) in WEB.iter().zip(lean).zip(usual) {
            assert!(lean < 0.95 * usual, "{:?}", living.creature);
            assert!(lean >= living.limits.0);
        }
        // Rabbits, which live on what grows, feel it more than hawks.
        assert!(lean[0] / usual[0] < lean[3] / usual[3]);
    }

    #[test]
    fn diets_are_whole() {
        for living in &WEB {
            let sum: f64 = living.eats.iter().map(|(_, share)| share).sum();
            assert!((sum - 1.0).abs() < 1e-9, "{:?}", living.creature);
        }
    }
}
