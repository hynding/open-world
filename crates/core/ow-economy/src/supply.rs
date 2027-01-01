//! Shortages: what runs short in all the shops for a while, why, and what that does to prices.
//!
//! Some follow from what the world has been through, such as a storm or days of heat. The rest
//! come from far away, where nobody sees them: ships that wait, a refinery under repair, frost
//! in the orchards. Those follow from the day alone, so that they are the same for everybody
//! and need not be kept.

use ow_math::SeededRng;
use ow_rules::rule_struct;

rule_struct! {
    /// When goods run short, and what that does.
    pub struct SupplyRules under "supply" {
        /// 1 has things run short now and then; 0 never.
        enabled: 1.0,
        /// How much dearer goods are that are as short as they get, as a share of the price.
        dearer_most: 0.6,
        /// How many fewer of them a shop has then, as a share of a full shelf.
        fewer_most: 0.75,
        /// How many times as long the next takes to come then.
        slower_most: 4.0,
        /// The share of the shops that have none at all then.
        sold_out_share: 0.35,
        /// How many times a year each thing that comes from far away is held up.
        held_up_a_year: 1.2,
        /// How long that lasts, in days, in the middle.
        lasts_days: 12.0,
        /// How much rain within three days holds things up a little, in millimetres.
        rain_least_mm: 35.0,
        /// How much of it does as much as rain can.
        rain_most_mm: 90.0,
        /// The heat of the day at which water begins to run short, in degrees Celsius.
        heat_least_c: 34.0,
        /// The heat at which it is as short as heat makes it.
        heat_most_c: 41.0,
        /// How long an earthquake is felt in the shops, in days.
        quake_days: 6.0,
        /// How much of what a player buys is missed in the shops round about, as a share.
        spreads: 0.25,
        /// How far round about, in metres.
        spreads_m: 600.0,
        /// How much less clothes, sports gear and odds and ends cost in the sales, as a share
        /// of the price.
        sales_share: 0.25,
        /// How many days the sales last, from 15 January and from 15 July. 0 has none.
        sales_days: 14.0,
        /// 0 has each shortage at its time. For trying it out, 1 and up has one be on all the
        /// time, in the order of [`Shortage::EVERY`].
        always: 0.0,
    }
}

/// A sort of goods that runs short together.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Good {
    /// Water in bottles.
    Water,
    /// Fruit and sandwiches.
    Fresh,
    /// Coffee.
    Coffee,
    /// Boards, rope and what else a house is mended with.
    Timber,
    /// Fuel, at the pump and in cans.
    Fuel,
    /// Parts for cars.
    Parts,
}

impl Good {
    /// The identifiers of its items in the catalogue.
    pub fn items(self) -> &'static [&'static str] {
        match self {
            Self::Water => &["water"],
            Self::Fresh => &["fruit", "sandwich"],
            Self::Coffee => &["coffee"],
            Self::Timber => &["lumber", "rope", "broom"],
            Self::Fuel => &["petrol-can", "fuel-can"],
            Self::Parts => &[
                "spare-wheel",
                "sport-tyres",
                "brake-kit",
                "engine-kit",
                "repair-kit",
            ],
        }
    }
}

/// Why something runs short.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Cause {
    /// Days of heavy rain.
    Storm,
    /// Days of heat.
    Heat,
    /// An earthquake.
    Quake,
    /// Ships wait before the harbour.
    Harbour,
    /// A refinery is under repair.
    Refinery,
    /// Frost in the orchards.
    Frost,
}

/// Something that runs short.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Shortage {
    /// What.
    pub good: Good,
    /// Why.
    pub cause: Cause,
    /// How short it is, from 0 for not at all to 1 for as short as it gets.
    pub short: f64,
}

/// What the world has been through of late.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Lately {
    /// The day, counted from 1 January 1970.
    pub day: i64,
    /// The month of it, from 1 to 12, and the day of the month.
    pub date: (u32, u32),
    /// How much rain fell in the last three days, in millimetres.
    pub rain_mm: f64,
    /// The hottest it was in the last three days, in degrees Celsius.
    pub hottest_c: f64,
    /// How many days ago the last earthquake was, if there was one.
    pub quake_days_ago: Option<f64>,
}

/// How much of a shelf is short after an earthquake is felt in full.
const QUAKE_SHORT: f64 = 0.9;
const DAYS_A_YEAR: f64 = 365.2425;
/// How much shorter or longer than in the middle something is held up, as a share of that.
const GIVE_OR_TAKE: (f64, f64) = (0.5, 1.5);
/// How short something is at the worst of being held up, at least and at most.
const HELD_UP: (f64, f64) = (0.45, 1.0);
/// For which share of the time it is held up the worst is reached, and from which it eases.
const WORST: (f64, f64) = (0.25, 0.6);
/// Less short than this is not noticed.
const LEAST: f64 = 0.05;
/// The months in which frost may come to the orchards.
const FROST_MONTHS: [u32; 4] = [12, 1, 2, 3];
/// The days on which the sales begin, as the month and the day of it.
const SALES_FROM: [(u32, u32); 2] = [(1, 15), (7, 15)];
const SUPPLY_SALT: u64 = 0x7375_7070_6c79;

/// How far something is between two marks, from 0 to 1.
fn share_of(value: f64, (least, most): (f64, f64)) -> f64 {
    ((value - least) / (most - least).max(1e-9)).clamp(0.0, 1.0)
}

impl Shortage {
    /// Every shortage there may be: what runs short, and why. New ones go at the end.
    pub const EVERY: [(Good, Cause); 11] = [
        (Good::Coffee, Cause::Harbour),
        (Good::Fuel, Cause::Refinery),
        (Good::Fresh, Cause::Frost),
        (Good::Parts, Cause::Harbour),
        (Good::Timber, Cause::Storm),
        (Good::Fresh, Cause::Storm),
        (Good::Water, Cause::Heat),
        (Good::Water, Cause::Quake),
        (Good::Timber, Cause::Quake),
        (Good::Fresh, Cause::Quake),
        (Good::Fuel, Cause::Quake),
    ];

    /// What people say of it.
    pub fn words(&self) -> &'static str {
        match (self.good, self.cause) {
            (Good::Coffee, _) => "Coffee is short. The ships are waiting outside the harbour.",
            (Good::Parts, _) => "Car parts are short. The ships are waiting outside the harbour.",
            (Good::Fuel, Cause::Quake) => "Fuel is short since the earthquake.",
            (Good::Fuel, _) => "Fuel is short. They are repairing a refinery.",
            (Good::Fresh, Cause::Frost) => "Fruit is short. There was frost in the orchards.",
            (Good::Fresh, Cause::Quake) => "Fresh food is short since the earthquake.",
            (Good::Fresh, _) => "Fresh food is short. The trucks are stuck in the storm.",
            (Good::Timber, Cause::Quake) => "Lumber is short since the earthquake.",
            (Good::Timber, _) => "Lumber is short. Everybody mends their roof after the storm.",
            (Good::Water, Cause::Quake) => "Everybody buys water since the earthquake.",
            (Good::Water, _) => "Water is short. Everybody buys it in this heat.",
        }
    }
}

impl SupplyRules {
    /// How short something from far away is on a day because it is held up there.
    fn held_up(&self, number: u64, day: i64) -> f64 {
        if self.held_up_a_year <= 0.0 {
            return 0.0;
        }
        let every = (DAYS_A_YEAR / self.held_up_a_year).max(1.0);
        let lasts = self.lasts_days.max(1.0);
        // Each stretch of time has one of them at some day of its own. One may reach into the
        // stretch after.
        let stretch = (day as f64 / every).floor() as i64;
        [stretch - 1, stretch]
            .into_iter()
            .map(|stretch| {
                let mut rng = SeededRng::new(SUPPLY_SALT ^ number).fork(stretch as u64);
                let begins = (stretch as f64 + rng.next_f64()) * every;
                let long = (lasts * rng.range(GIVE_OR_TAKE.0, GIVE_OR_TAKE.1)).min(every);
                let worst = rng.range(HELD_UP.0, HELD_UP.1);
                let along = (day as f64 - begins) / long;
                if !(0.0..1.0).contains(&along) {
                    return 0.0;
                }
                let eases = 1.0 - share_of(along, (WORST.1, 1.0));
                worst * share_of(along, (0.0, WORST.0)).min(eases)
            })
            .fold(0.0, f64::max)
    }

    /// What is short on a day, each sort of goods once and for the reason that weighs most.
    pub fn shortages(&self, lately: &Lately) -> Vec<Shortage> {
        let mut found: Vec<Shortage> = Vec::new();
        if self.enabled < 0.5 {
            return found;
        }
        let always = self.always.round() as usize;
        for (number, (good, cause)) in (1_usize..).zip(Shortage::EVERY) {
            let short = if always == number {
                1.0
            } else {
                match cause {
                    Cause::Storm => {
                        share_of(lately.rain_mm, (self.rain_least_mm, self.rain_most_mm))
                    }
                    Cause::Heat => {
                        share_of(lately.hottest_c, (self.heat_least_c, self.heat_most_c))
                    }
                    Cause::Quake => lately.quake_days_ago.map_or(0.0, |ago| {
                        QUAKE_SHORT * (1.0 - share_of(ago, (0.0, self.quake_days)))
                    }),
                    Cause::Frost if !FROST_MONTHS.contains(&lately.date.0) => 0.0,
                    Cause::Frost | Cause::Harbour | Cause::Refinery => {
                        self.held_up(number as u64, lately.day)
                    }
                }
            };
            if short < LEAST {
                continue;
            }
            let shortage = Shortage { good, cause, short };
            match found.iter_mut().find(|other| other.good == good) {
                Some(other) if other.short >= short => {}
                Some(other) => *other = shortage,
                None => found.push(shortage),
            }
        }
        found
    }

    /// How many times its price something costs that is this short, from 0 to 1.
    pub fn dearer(&self, short: f64) -> f64 {
        1.0 + self.dearer_most.max(0.0) * short.clamp(0.0, 1.0)
    }

    /// Whether the sales are on, on a day of the year as its month and the day of it.
    pub fn has_sales(&self, (month, day): (u32, u32)) -> bool {
        SALES_FROM.into_iter().any(|(sales_month, from)| {
            // They end within the month or in the one after, which has at most a day less.
            let since = if month == sales_month {
                i64::from(day) - i64::from(from)
            } else if month == sales_month + 1 {
                31 - i64::from(from) + i64::from(day)
            } else {
                return false;
            };
            since >= 0 && (since as f64) < self.sales_days
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_inventory::Catalogue;

    fn calm(day: i64) -> Lately {
        Lately {
            day,
            date: (5, 5),
            hottest_c: 22.0,
            ..Lately::default()
        }
    }

    #[test]
    fn every_good_is_in_the_catalogue() {
        let catalogue = Catalogue::built_in();
        for (good, cause) in Shortage::EVERY {
            assert!(
                good.items()
                    .iter()
                    .all(|item| catalogue.get(item).is_some())
            );
            let shortage = Shortage {
                good,
                cause,
                short: 1.0,
            };
            assert!(!shortage.words().is_empty());
        }
    }

    #[test]
    fn what_comes_from_far_away_is_held_up_now_and_then_and_comes_and_goes_slowly() {
        let rules = SupplyRules::default();
        let coffee = |day| {
            let found = rules.shortages(&calm(day));
            let coffee = found.iter().find(|it| it.good == Good::Coffee);
            coffee.map_or(0.0, |it| it.short)
        };
        let days = 19_723..19_723 + 20 * 365;
        let short = days.clone().filter(|day| coffee(*day) > 0.0).count();
        // Some twelve days each time, a little more than once a year.
        assert!((150..450).contains(&short), "{short} days in 20 years");
        let most = days.clone().map(coffee).fold(0.0, f64::max);
        assert!((0.8..=1.0).contains(&most), "{most}");
        for day in days {
            assert!((coffee(day) - coffee(day + 1)).abs() < 0.75);
        }
    }

    #[test]
    fn storms_heat_and_earthquakes_make_things_short_and_a_fine_day_does_not() {
        let mut rules = SupplyRules {
            held_up_a_year: 0.0,
            ..SupplyRules::default()
        };
        let of = |rules: &SupplyRules, lately: Lately| -> Vec<(Good, Cause)> {
            let found = rules.shortages(&lately);
            found.iter().map(|it| (it.good, it.cause)).collect()
        };
        assert_eq!(of(&rules, calm(19_900)), []);
        let storm = Lately {
            rain_mm: 80.0,
            ..calm(19_900)
        };
        assert_eq!(
            of(&rules, storm),
            [(Good::Timber, Cause::Storm), (Good::Fresh, Cause::Storm)]
        );
        let heat = Lately {
            hottest_c: 40.0,
            ..calm(19_900)
        };
        assert_eq!(of(&rules, heat), [(Good::Water, Cause::Heat)]);
        // The worse of two reasons counts, and it passes.
        let quake = |ago| Lately {
            quake_days_ago: Some(ago),
            ..heat
        };
        assert!(of(&rules, quake(0.0)).contains(&(Good::Water, Cause::Quake)));
        assert!(of(&rules, quake(4.0)).contains(&(Good::Water, Cause::Heat)));
        assert_eq!(of(&rules, quake(7.0)), [(Good::Water, Cause::Heat)]);
        rules.always = 2.0;
        let found = rules.shortages(&calm(19_900));
        assert_eq!((found[0].good, found[0].short), (Good::Fuel, 1.0));
        rules.enabled = 0.0;
        assert_eq!(of(&rules, storm), []);
    }

    #[test]
    fn the_sales_are_on_for_two_weeks_twice_a_year() {
        let rules = SupplyRules::default();
        for (date, on) in [
            ((1, 14), false),
            ((1, 15), true),
            ((1, 28), true),
            ((1, 29), false),
            ((7, 20), true),
            ((8, 1), false),
            ((12, 31), false),
        ] {
            assert_eq!(rules.has_sales(date), on, "{date:?}");
        }
        let long = SupplyRules {
            sales_days: 20.0,
            ..rules
        };
        assert!(long.has_sales((8, 1)) && !long.has_sales((8, 10)));
    }
}
