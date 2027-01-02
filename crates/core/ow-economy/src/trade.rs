//! Owning a shop: what it costs, what its till takes while it is open, and the goods it
//! needs for that.

use crate::ShopKind;
use ow_rules::rule_struct;

rule_struct! {
    /// How shops are bought and what they earn whoever owns one.
    pub struct TradeRules under "trade" {
        /// 1 has shops for sale; 0 has none.
        enabled: 1.0,
        /// What the least of shops costs, in dollars.
        least_dollars: 1200.0,
        /// How many hours' takings a shop costs on top of that.
        hours_paid_for: 8.0,
        /// The share of what was paid that selling gives back.
        sells_share: 0.8,
        /// How many hours of being open one lot of goods lasts.
        stock_lasts_h: 6.0,
        /// What a lot of goods costs, as a share of what is taken for it.
        stock_share: 0.4,
        /// What the owner pays for what is on the shelves, as a share of its price.
        own_price_share: 0.6,
        /// The most shops one player may own.
        most: 3.0,
    }
}

const DAY_H: f64 = 24.0;
/// Prices end in this many cents.
const ROUND_TO_CENTS: f64 = 1_000.0;

/// For how many hours a shop is open that opens and shuts at these hours of the day, of the
/// `hours` that follow the hour `from`.
pub fn hours_open((opens, shuts): (f64, f64), from: f64, hours: f64) -> f64 {
    let a_day = (shuts - opens).clamp(0.0, DAY_H);
    // Hours open since it opened on the first day. A day begins when it opens, as it may shut
    // after midnight.
    let since = |hour: f64| {
        let days = ((hour - opens) / DAY_H).floor();
        let of_day = hour - opens - days * DAY_H;
        days * a_day + of_day.min(a_day)
    };
    let from = from.rem_euclid(DAY_H);
    (since(from + hours.max(0.0)) - since(from)).max(0.0)
}

/// What a shop of a kind takes in an hour, in dollars. The clock of the world runs as fast as
/// life does by itself, so an hour is a long time to play.
fn takes_dollars_an_hour(kind: ShopKind) -> f64 {
    match kind {
        ShopKind::Food => 240.0,
        ShopKind::Cafe => 190.0,
        ShopKind::Grocery => 215.0,
        ShopKind::Clothing | ShopKind::Sport => 230.0,
        ShopKind::Hardware => 200.0,
        ShopKind::Fuel => 270.0,
        ShopKind::General => 180.0,
        ShopKind::YardSale => 0.0,
        ShopKind::Bar => 260.0,
    }
}

impl TradeRules {
    /// What a shop of a kind costs, in cents.
    pub fn price_cents(&self, kind: ShopKind) -> i64 {
        let dollars = self.least_dollars.max(0.0)
            + self.hours_paid_for.max(0.0) * takes_dollars_an_hour(kind);
        ((dollars * 100.0 / ROUND_TO_CENTS).round() * ROUND_TO_CENTS) as i64
    }

    /// What selling a shop that cost `paid_cents` gives back, in cents.
    pub fn sells_for_cents(&self, paid_cents: i64) -> i64 {
        (paid_cents.max(0) as f64 * self.sells_share.clamp(0.0, 1.0)).round() as i64
    }

    /// What lies in the till of a shop that was open for so many hours, in cents.
    pub fn takes_cents(&self, kind: ShopKind, hours: f64) -> i64 {
        (hours.max(0.0) * takes_dollars_an_hour(kind) * 100.0).floor() as i64
    }

    /// What goods for as long as they last cost, for a shop that has some left for so many
    /// hours, in cents.
    pub fn stock_cents(&self, kind: ShopKind, left_h: f64) -> i64 {
        let hours = (self.stock_lasts_h - left_h.max(0.0)).max(0.0);
        (self.takes_cents(kind, hours) as f64 * self.stock_share.max(0.0)).round() as i64
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_shop_is_open_only_in_its_hours() {
        let cafe = (6.0, 18.0);
        assert_eq!(hours_open(cafe, 5.0, 3.0), 2.0);
        assert_eq!(hours_open(cafe, 17.0, 10.0), 1.0);
        assert_eq!(hours_open(cafe, 20.0, 5.0), 0.0);
        assert_eq!(hours_open(cafe, 12.0, 24.0), 12.0);
        assert_eq!(hours_open(cafe, 12.0, 240.0), 120.0);
        assert_eq!(hours_open((0.0, 24.0), 23.0, 5.0), 5.0);
        let bar = ShopKind::Bar.opening_hours();
        assert_eq!(hours_open(bar, 23.0, 5.0), 3.0);
        assert_eq!(hours_open(bar, 1.0, 17.0), 2.0);
        assert_eq!(hours_open(bar, 12.0, 24.0), 9.0);
        assert_eq!(hours_open(cafe, 12.0, -5.0), 0.0);
    }

    #[test]
    fn a_shop_earns_back_what_it_cost_and_goods_cost_less_than_they_bring() {
        let rules = TradeRules::default();
        for kind in ShopKind::ALL {
            if kind == ShopKind::YardSale {
                continue;
            }
            let lot = rules.stock_cents(kind, 0.0);
            let brings = rules.takes_cents(kind, rules.stock_lasts_h);
            assert!(lot > 0 && lot < brings, "{kind:?}");
            assert!(rules.price_cents(kind) > brings);
            assert!(rules.sells_for_cents(rules.price_cents(kind)) < rules.price_cents(kind));
        }
        assert_eq!(rules.stock_cents(ShopKind::Cafe, 30.0), 0);
    }
}
