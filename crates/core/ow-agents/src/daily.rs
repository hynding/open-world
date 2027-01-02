//! What people do on the street besides walking along it: going into shops, leaving their
//! houses and coming home, stopping to talk to somebody they know, and walking in pairs.
//!
//! Who does what follows from the numbers people, shops and houses have, so that the same
//! street has the same people doing the same things on every machine.

use crate::Occupation;
use ow_math::SeededRng;
use ow_rules::rule_struct;

rule_struct! {
    /// What people do on the street besides walking along it.
    pub struct DailyRules under "daily" {
        /// 1 has people go into shops; 0 has nobody.
        shopping: 1.0,
        /// The share of those who walk by an open shop that go in, from 0 to 1, at the hours
        /// when it is best visited.
        shopper_share: 0.3,
        /// How far from their way a shop's door may be for them to go in, in metres.
        shopper_within_m: 12.0,
        /// The most people from the street in one shop at once: 0, 1 or 2.
        shoppers_most: 2.0,
        /// The shortest that someone is at the counter or the shelves, in seconds.
        shops_least_s: 12.0,
        /// The longest that someone is, in seconds.
        shops_most_s: 45.0,
        /// The share of them who buy something and carry it away, from 0 to 1.
        buyer_share: 0.75,
        /// How long they carry what they bought where others see it, in seconds.
        bought_lasts_s: 240.0,
        /// 1 has people leave their houses and come home to them; 0 has nobody.
        homes: 1.0,
        /// The share of those who walk by a house that live there, from 0 to 1, at the hours
        /// when most come home.
        comes_home_share: 0.12,
        /// How far from players houses are whose people are seen to come and go, in metres.
        homes_within_m: 90.0,
        /// How often somebody comes out of one of the houses near a player at the hours when
        /// most do, in seconds from one to the next.
        sets_out_every_s: 40.0,
        /// 1 has people who know each other stop to talk; 0 has nobody.
        chats: 1.0,
        /// The share of those who meet that know each other, from 0 to 1.
        knows_share: 0.2,
        /// How near each other they come before they stop, in metres.
        chats_within_m: 3.5,
        /// The shortest that they talk, in seconds.
        chats_least_s: 15.0,
        /// The longest that they talk, in seconds.
        chats_most_s: 50.0,
        /// The share of those out who have somebody with them, from 0 to 1.
        together_share: 0.18,
        /// How far beside each other they walk, in metres.
        together_apart_m: 0.75,
        /// How far off people see one of them come to harm, and remember who did it, in
        /// metres.
        sees_within_m: 25.0,
        /// How long somebody speaks of what they saw or were told, in seconds.
        speaks_of_it_s: 300.0,
        /// How near an open shop somebody timid who runs from trouble hides in it, in metres.
        hides_within_m: 16.0,
        /// Whoever is less bold than this, from 0 to 1, hides if they can.
        hides_below: 0.5,
        /// How near a player whom they are wary of people turn round, in metres.
        turns_back_within_m: 8.0,
        /// How near a friend people say hello, in metres.
        hails_within_m: 4.5,
    }
}

/// Mixed into the numbers of people for each of the things that follow from them.
const SHOP_SALT: u64 = 0x7368_6f70;
const HOME_SALT: u64 = 0x686f_6d65;
const KNOWS_SALT: u64 = 0x6b6e_6f77;
const PAIR_SALT: u64 = 0x7061_6972;

/// How high an hour of the day is on a hump round `middle` that is `wide` hours to either
/// side, from 0 to 1.
fn hump(hour: f64, middle: f64, wide: f64) -> f64 {
    let off = (hour.rem_euclid(24.0) - middle) / wide;
    (-off * off).exp()
}

/// What somebody does in a shop.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ShopVisit {
    /// How long they are at the counter or the shelves, in seconds.
    pub for_s: f64,
    /// Whether they carry something away.
    pub buys: bool,
}

impl DailyRules {
    /// Whether whoever has the number `who` goes into the shop of a number when they come
    /// by, and what they do there. `appeal` is how much the hour speaks for it, from 0 to 1:
    /// see [`meal_appeal`].
    pub fn visits_shop(&self, who: u64, shop: u64, appeal: f64) -> Option<ShopVisit> {
        let mut rng = SeededRng::new(who ^ SHOP_SALT).fork(shop);
        let goes = self.shopping >= 0.5 && rng.next_f64() < self.shopper_share * appeal;
        let least_s = self.shops_least_s.max(0.0);
        goes.then(|| ShopVisit {
            for_s: rng.range(least_s, self.shops_most_s.max(least_s + 1.0)),
            buys: rng.next_f64() < self.buyer_share,
        })
    }

    /// What whoever has the number `who` does in the shop of a number that they are on their way
    /// to. Whoever goes there for something buys it.
    pub fn goes_to_shop(&self, who: u64, shop: u64) -> ShopVisit {
        let mut rng = SeededRng::new(who ^ SHOP_SALT).fork(!shop);
        let least_s = self.shops_least_s.max(0.0);
        ShopVisit {
            for_s: rng.range(least_s, self.shops_most_s.max(least_s + 1.0)),
            buys: true,
        }
    }

    /// Whether whoever has the number `who` lives in the house of a number and goes in when
    /// they come by at an hour of the day.
    pub fn comes_home(&self, who: u64, house: u64, hour: f64) -> bool {
        // Some come home at any hour, and most when work is over.
        let share = 0.25 + 0.75 * hump(hour, 18.0, 2.5);
        let roll = SeededRng::new(who ^ HOME_SALT).fork(house).next_f64();
        self.homes >= 0.5 && roll < self.comes_home_share * share
    }

    /// How likely it is that somebody comes out of one of the houses near a player within
    /// `dt` seconds at an hour of the day, from 0 to 1. `outdoor_share` is how many the
    /// weather lets out, 0 to 1.
    pub fn sets_out(&self, dt: f64, hour: f64, outdoor_share: f64) -> f64 {
        if self.homes < 0.5 {
            return 0.0;
        }
        let busy = hump(hour, 8.0, 1.6)
            .max(0.5 * hump(hour, 12.5, 4.0))
            .max(0.5 * hump(hour, 18.5, 2.0));
        let every_s = self.sets_out_every_s.max(1.0);
        (dt / every_s * busy * outdoor_share.clamp(0.0, 1.0)).clamp(0.0, 1.0)
    }

    /// Whether two people know each other, and if so for how long they talk when they meet,
    /// in seconds. It is the same whichever of them asks.
    pub fn talks_with(&self, one: u64, other: u64) -> Option<f64> {
        let (first, second) = (one.min(other), one.max(other));
        let mut rng = SeededRng::new(first ^ KNOWS_SALT).fork(second);
        let knows = self.chats >= 0.5 && first != second && rng.next_f64() < self.knows_share;
        let least_s = self.chats_least_s.max(0.0);
        knows.then(|| rng.range(least_s, self.chats_most_s.max(least_s + 1.0)))
    }

    /// The number of whoever walks with the person of a number, if somebody does.
    pub fn walks_with(&self, who: u64) -> Option<u64> {
        let mut rng = SeededRng::new(who).fork(PAIR_SALT);
        (rng.next_f64() < self.together_share).then(|| rng.next_u64())
    }
}

/// How much an hour of the day speaks for going where there is something to eat, from 0.15
/// to 1: most around breakfast, lunch and dinner.
pub fn meal_appeal(hour: f64) -> f64 {
    let meals = hump(hour, 8.5, 1.5)
        .max(hump(hour, 12.75, 1.25))
        .max(hump(hour, 19.0, 1.5));
    0.15 + 0.85 * meals
}

/// Something out of the ordinary that people speak of.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Seen {
    /// Somebody came to harm at the hands of somebody else.
    Harm,
    /// Something burns.
    Fire,
    /// Water shoots up out of the ground.
    Water,
    /// Somebody lies hurt or ill, and is helped.
    Hurt,
    /// The police, the fire brigade or an ambulance have come.
    Helpers,
    /// A band or somebody with a guitar.
    Music,
    /// A film crew at work.
    Film,
    /// Two people who shout at each other.
    Quarrel,
    /// A car ran into something.
    Crash,
    /// Something blew up.
    Blast,
    /// A building or a bridge came down.
    Collapse,
    /// A tree fell.
    TreeDown,
    /// Hail fell on them.
    Hail,
    /// Somebody scored, or won something.
    Goal,
    /// Somebody was helped up, or brought to safety.
    Rescue,
    /// Somebody took what was not theirs.
    Theft,
    /// Somebody gave them something, or helped them.
    Gift,
}

impl Seen {
    /// Every kind there is.
    pub const ALL: [Self; 17] = [
        Self::Harm,
        Self::Fire,
        Self::Water,
        Self::Hurt,
        Self::Helpers,
        Self::Music,
        Self::Film,
        Self::Quarrel,
        Self::Crash,
        Self::Blast,
        Self::Collapse,
        Self::TreeDown,
        Self::Hail,
        Self::Goal,
        Self::Rescue,
        Self::Theft,
        Self::Gift,
    ];
}

/// Where an occupation has somebody go to work, as words that follow "on my way to".
pub(crate) fn workplace_words(occupation: Occupation) -> &'static str {
    match occupation {
        Occupation::ShopStaff => "the shop",
        Occupation::Student => "class",
        Occupation::Outdoor => "a job",
        Occupation::Office | Occupation::Retired | Occupation::Visitor => "work",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn as_many_go_in_as_the_rules_say_and_always_the_same() {
        let rules = DailyRules::default();
        let going = |appeal: f64| {
            (0..4_000)
                .filter(|who| rules.visits_shop(*who, 41, appeal).is_some())
                .count() as f64
                / 4_000.0
        };
        assert!((going(1.0) - rules.shopper_share).abs() < 0.03);
        assert!((going(0.5) - rules.shopper_share * 0.5).abs() < 0.03);
        for who in 0..500 {
            assert_eq!(
                rules.visits_shop(who, 7, 1.0),
                rules.visits_shop(who, 7, 1.0)
            );
            if let Some(visit) = rules.visits_shop(who, 7, 1.0) {
                assert!((rules.shops_least_s..rules.shops_most_s).contains(&visit.for_s));
            }
        }
        let none = DailyRules {
            shopping: 0.0,
            ..rules
        };
        assert!((0..500).all(|who| none.visits_shop(who, 7, 1.0).is_none()));
    }

    #[test]
    fn two_people_agree_on_whether_they_know_each_other() {
        let rules = DailyRules::default();
        let mut know = 0;
        for one in 0..60_u64 {
            assert_eq!(rules.talks_with(one, one), None);
            for other in 0..one {
                let for_s = rules.talks_with(one, other);
                assert_eq!(for_s, rules.talks_with(other, one));
                know += u32::from(for_s.is_some());
            }
        }
        let share = f64::from(know) / (60.0 * 59.0 / 2.0);
        assert!((share - rules.knows_share).abs() < 0.04, "{share}");
    }

    #[test]
    fn people_leave_in_the_morning_and_come_home_in_the_evening() {
        let rules = DailyRules::default();
        assert!(rules.sets_out(1.0, 8.0, 1.0) > 1.5 * rules.sets_out(1.0, 15.0, 1.0));
        assert!(rules.sets_out(1.0, 3.0, 1.0) < 0.001);
        assert_eq!(rules.sets_out(1.0, 8.0, 0.0), 0.0);
        let home = |hour: f64| {
            (0..9_000)
                .filter(|who| rules.comes_home(*who, 3, hour))
                .count()
        };
        assert!(home(18.0) > 2 * home(10.0), "{} {}", home(18.0), home(10.0));
    }

    #[test]
    fn people_are_hungry_at_noon() {
        assert!(meal_appeal(12.75) > 0.99 && meal_appeal(16.0) < 0.3);
    }
}
