//! Serving customers behind the counter of a shop: what each asks for, how long they wait,
//! and what serving them pays.

use ow_math::SeededRng;
use ow_rules::rule_struct;

rule_struct! {
    /// How serving customers in a shop goes.
    pub struct TillRules under "till" {
        /// 1 has shops take players on to serve; 0 has none do so.
        enabled: 1.0,
        /// How many customers one stint has.
        customers: 6.0,
        /// The most different things one asks for.
        most_things: 3.0,
        /// The most of one thing one asks for.
        most_of_each: 2.0,
        /// How many things there are to reach for.
        within_reach: 6.0,
        /// How long somebody waits, in seconds.
        waits_s: 40.0,
        /// How much sooner they go for each wrong thing put before them, in seconds.
        wrong_costs_s: 8.0,
        /// The time between one customer and the next, in seconds.
        between_s: 1.5,
        /// What serving somebody pays, in dollars.
        base_dollars: 1.5,
        /// The share of what they buy that it pays on top.
        sales_share: 0.05,
        /// The most of that for one customer, in dollars.
        sales_most_dollars: 3.0,
        /// What somebody who hardly waited leaves on the counter, in dollars.
        tip_dollars: 1.0,
        /// The share of the wait within which they do.
        quick_share: 0.4,
    }
}

/// How somebody at the counter takes the wait.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mood {
    /// They have only just come.
    Fresh,
    /// They look at the time.
    Restless,
    /// They are about to go.
    Leaving,
    /// They have gone.
    Gone,
}

/// What came of putting something on the counter.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Put {
    /// They asked for it, and for more.
    Right,
    /// They asked for it, and have all they want.
    All,
    /// They did not ask for it, or have enough of it.
    Wrong,
}

/// What a customer asks for.
#[derive(Debug, Clone, PartialEq)]
pub struct Order {
    /// Each thing they want, how many, and how many lie on the counter.
    pub wants: Vec<(String, u32, u32)>,
    /// What there is to reach for: what they want, among other things.
    pub reach: Vec<String>,
    /// How long they have waited, in seconds, with what wrong things cost.
    pub waited_s: f64,
}

impl Order {
    /// What the customer of a number asks for of the things a shop sells. `None` when it
    /// sells nothing.
    pub fn of(things: &[String], seed: u64, rules: &TillRules) -> Option<Self> {
        let mut rng = SeededRng::new(seed).fork(3);
        let mut drawn: Vec<(u64, &String)> =
            things.iter().map(|thing| (rng.next_u64(), thing)).collect();
        drawn.sort_unstable();
        drawn.truncate(rules.within_reach.clamp(1.0, 7.0) as usize);
        if drawn.is_empty() {
            return None;
        }
        let most = (rules.most_things.max(1.0) as usize).min(drawn.len());
        let most_of_each = rules.most_of_each.clamp(1.0, 9.0) as usize;
        let count = 1 + rng.index(most);
        let wants = drawn
            .iter()
            .take(count)
            .map(|(_, thing)| ((*thing).clone(), 1 + rng.index(most_of_each) as u32, 0))
            .collect();
        // They stand on the shelf as they always do, not with what is asked for first.
        let mut reach: Vec<String> = drawn.into_iter().map(|(_, thing)| thing.clone()).collect();
        reach.sort();
        Some(Self {
            wants,
            reach,
            waited_s: 0.0,
        })
    }

    /// Puts one of a thing on the counter.
    pub fn put(&mut self, thing: &str, rules: &TillRules) -> Put {
        let wanted = self
            .wants
            .iter_mut()
            .find(|(want, count, lie)| want == thing && lie < count);
        let Some((_, _, lie)) = wanted else {
            self.waited_s += rules.wrong_costs_s.max(0.0);
            return Put::Wrong;
        };
        *lie += 1;
        if self.wants.iter().all(|(_, count, lie)| lie == count) {
            Put::All
        } else {
            Put::Right
        }
    }

    /// How they take the wait.
    pub fn mood(&self, rules: &TillRules) -> Mood {
        let share = self.waited_s / rules.waits_s.max(1.0);
        if share >= 1.0 {
            Mood::Gone
        } else if share >= 0.75 {
            Mood::Leaving
        } else if share >= rules.quick_share {
            Mood::Restless
        } else {
            Mood::Fresh
        }
    }
}

impl TillRules {
    /// What serving somebody pays who spent `sold_cents`, and what of that is a tip, in cents.
    pub fn pays_cents(&self, sold_cents: i64, mood: Mood) -> (i64, i64) {
        let share = sold_cents.max(0) as f64 * self.sales_share.max(0.0) / 100.0;
        let dollars = self.base_dollars.max(0.0) + share.min(self.sales_most_dollars.max(0.0));
        let tip = if mood == Mood::Fresh {
            self.tip_dollars.max(0.0)
        } else {
            0.0
        };
        // In nickels, as change goes.
        let cents = |dollars: f64| ((dollars * 20.0).round() * 5.0) as i64;
        (cents(dollars) + cents(tip), cents(tip))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn things() -> Vec<String> {
        ["bagel", "coffee", "juice", "muffin", "tea", "water", "soup"]
            .map(str::to_owned)
            .to_vec()
    }

    #[test]
    fn what_is_asked_for_is_in_reach_and_putting_it_there_is_all() {
        let rules = TillRules::default();
        for seed in 0..60 {
            let mut order = Order::of(&things(), seed, &rules).unwrap();
            assert_eq!(Some(&order), Order::of(&things(), seed, &rules).as_ref());
            assert!(order.reach.len() == 6 && (1..=3).contains(&order.wants.len()));
            let asked = order.wants.clone();
            let mut last = Put::Wrong;
            for (thing, count, _) in &asked {
                assert!(order.reach.contains(thing));
                for _ in 0..*count {
                    last = order.put(thing, &rules);
                    assert_ne!(last, Put::Wrong);
                }
            }
            assert_eq!(last, Put::All);
            assert_eq!(order.put(&asked[0].0, &rules), Put::Wrong, "one too many");
        }
        assert_eq!(Order::of(&[], 1, &rules), None);
    }

    #[test]
    fn people_lose_patience_and_wrong_things_cost_some() {
        let rules = TillRules::default();
        let mut order = Order::of(&things(), 4, &rules).unwrap();
        assert_eq!(order.mood(&rules), Mood::Fresh);
        for _ in 0..5 {
            order.put("a bucket", &rules);
        }
        assert_eq!(order.mood(&rules), Mood::Gone);
        let (all, tip) = rules.pays_cents(1_000, Mood::Fresh);
        assert_eq!((all, tip), (300, 100));
        assert_eq!(rules.pays_cents(1_000_000, Mood::Leaving), (450, 0));
    }
}
