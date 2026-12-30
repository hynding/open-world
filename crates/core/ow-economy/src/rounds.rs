//! Taking what people ordered from a shop to their front doors: how many orders go on one
//! round, how far, how fast, and what each pays.

use ow_rules::rule_struct;

rule_struct! {
    /// How deliveries from shops to people's houses go.
    pub struct RoundRules under "rounds" {
        /// 1 has shops send players out with orders; 0 has none do so.
        enabled: 1.0,
        /// How many orders somebody new is trusted with at once.
        orders: 2.0,
        /// How many somebody the keeper knows well is.
        orders_for_friends: 4.0,
        /// The nearest house an order goes to, in metres from the shop.
        least_m: 40.0,
        /// The farthest one.
        most_m: 900.0,
        /// How far the next house of a round is from the last at most, in metres.
        apart_m: 400.0,
        /// What bringing any order pays, in dollars.
        base_dollars: 5.0,
        /// What each kilometre to it adds, in dollars.
        dollars_per_km: 14.0,
        /// The speed a quick round is timed at, as the crow flies, in metres per second.
        timed_at_m_s: 2.5,
        /// The time to spare on top of that for each order, in seconds.
        spare_s: 45.0,
        /// How many times as long people put up with before they pay less.
        late_after_times: 2.0,
        /// The share of its pay that is given on top for an order that comes quickly.
        tip_share: 0.4,
        /// The share of its pay that is given for one that comes too late.
        late_share: 0.5,
        /// How near their door somebody comes out for whoever brings it, in metres.
        comes_out_within_m: 35.0,
    }
}

/// How an order came.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Came {
    /// Quickly: there is a tip.
    Quickly,
    /// In time.
    InTime,
    /// Too late.
    Late,
}

impl RoundRules {
    /// How many orders go on a round.
    pub fn orders_at_once(&self, is_friend: bool) -> usize {
        let orders = if is_friend {
            self.orders_for_friends
        } else {
            self.orders
        };
        orders.clamp(0.0, 9.0) as usize
    }

    /// What an order pays that went `distance_m` metres and came in time, in cents.
    pub fn pays_cents(&self, distance_m: f64) -> i64 {
        let dollars = self.base_dollars + self.dollars_per_km * distance_m.max(0.0) / 1_000.0;
        ((dollars.max(0.0) * 4.0).round() * 25.0) as i64
    }

    /// How long an order may take over `distance_m` metres to come quickly, in seconds.
    pub fn quick_s(&self, distance_m: f64) -> f64 {
        distance_m.max(0.0) / self.timed_at_m_s.max(0.1) + self.spare_s.max(0.0)
    }

    /// How an order came that took `took_s` seconds and would have been quick in `quick_s`.
    pub fn came(&self, took_s: f64, quick_s: f64) -> Came {
        if took_s <= quick_s {
            Came::Quickly
        } else if took_s <= quick_s * self.late_after_times.max(1.0) {
            Came::InTime
        } else {
            Came::Late
        }
    }

    /// What is given for an order worth `pays_cents`, in cents.
    pub fn gives_cents(&self, pays_cents: i64, came: Came) -> i64 {
        let times = match came {
            Came::Quickly => 1.0 + self.tip_share.max(0.0),
            Came::InTime => 1.0,
            Came::Late => self.late_share.clamp(0.0, 1.0),
        };
        (pays_cents.max(0) as f64 * times).round() as i64
    }

    /// Which of the houses at these places, in metres east and north of a shop, a round goes
    /// to, in the order it goes: the first is one that `draw` picks, and each of the others is
    /// the nearest to the last that is not yet on it.
    pub fn way_round(&self, houses: &[(f64, f64)], orders: usize, draw: u64) -> Vec<usize> {
        let away = |at: (f64, f64), from: (f64, f64)| ow_math::hypot(at.0 - from.0, at.1 - from.1);
        let mut left: Vec<usize> = (0..houses.len())
            .filter(|index| {
                let far_m = away(houses[*index], (0.0, 0.0));
                (self.least_m..=self.most_m).contains(&far_m)
            })
            .collect();
        let mut round = Vec::new();
        if left.is_empty() || orders == 0 {
            return round;
        }
        let first = ow_math::SeededRng::new(draw).index(left.len());
        round.push(left.swap_remove(first));
        while round.len() < orders {
            let Some(last) = round.last().map(|index| houses[*index]) else {
                break;
            };
            // Next door is no way to go.
            let apart_m = self.least_m.max(1.0);
            let next = (0..left.len())
                .map(|place| (place, away(houses[left[place]], last)))
                .filter(|(place, far_m)| {
                    let at = houses[left[*place]];
                    (apart_m * 0.5..=self.apart_m).contains(far_m)
                        && round
                            .iter()
                            .all(|index| away(houses[*index], at) >= apart_m * 0.5)
                })
                .min_by(|a, b| a.1.total_cmp(&b.1));
            let Some((place, _)) = next else {
                break;
            };
            round.push(left.swap_remove(place));
        }
        round
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quick_orders_pay_more_and_late_ones_less() {
        let rules = RoundRules::default();
        let quick_s = rules.quick_s(500.0);
        assert_eq!(rules.came(quick_s - 1.0, quick_s), Came::Quickly);
        assert_eq!(rules.came(quick_s + 1.0, quick_s), Came::InTime);
        assert_eq!(rules.came(quick_s * 3.0, quick_s), Came::Late);
        assert_eq!(rules.pays_cents(500.0), 1_200);
        assert_eq!(rules.gives_cents(1_200, Came::Quickly), 1_680);
        assert_eq!(rules.gives_cents(1_200, Came::Late), 600);
        assert!(rules.orders_at_once(true) > rules.orders_at_once(false));
    }

    #[test]
    fn a_round_goes_from_house_to_house_and_never_twice_to_one() {
        let rules = RoundRules::default();
        let houses: Vec<(f64, f64)> = (0..30).map(|n| (f64::from(n) * 15.0, 60.0)).collect();
        for draw in 0..40 {
            let round = rules.way_round(&houses, 4, draw);
            assert_eq!(round.len(), 4);
            let mut once = round.clone();
            once.sort_unstable();
            once.dedup();
            assert_eq!(once.len(), 4);
            for pair in round.windows(2) {
                let apart_m = (houses[pair[0]].0 - houses[pair[1]].0).abs();
                assert!((20.0..=400.0).contains(&apart_m), "{apart_m}");
            }
        }
        assert!(
            rules
                .way_round(&[(5.0, 0.0), (5_000.0, 0.0)], 4, 1)
                .is_empty()
        );
        assert!(rules.way_round(&houses, 0, 1).is_empty());
    }
}
