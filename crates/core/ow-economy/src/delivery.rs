//! Goods brought to shops: a truck stands before one in the morning, and what it brings goes
//! in box by box.

use crate::{EconomyRules, Shop, ShopKind, Stock};
use ow_math::SeededRng;
use ow_rules::rule_struct;

rule_struct! {
    /// How goods are brought to shops.
    pub struct DeliveryRules under "delivery" {
        /// 1 has goods brought to shops; 0 has none.
        enabled: 1.0,
        /// The hour of the day from which trucks come.
        from_hour: 6.5,
        /// The hour of the day at which the last has gone.
        until_hour: 12.5,
        /// The share of shops that have goods brought on a day, from 0 to 1.
        share: 0.6,
        /// How many boxes there are for a shop.
        boxes: 14.0,
        /// How many packs of what it is shortest of a box holds.
        packs_in_box: 3.0,
        /// How far apart two shops are that have goods brought at once, in metres.
        apart_m: 90.0,
        /// They come while at least this share of those who would be out are not kept in by the
        /// weather, from 0 to 1.
        weather: 0.15,
        /// What a player gets for each box they bring in, in dollars.
        pays_dollars: 7.0,
    }
}

/// Mixed into the numbers of shops for the days they have goods brought, and when.
const DELIVERY_SALT: u64 = 0x6465_6c69;

impl DeliveryRules {
    /// The hour of the day at which a truck comes to the shop of a number on a day, if one does.
    /// What a person sells on the grass is brought by nobody, fuel comes another way, and bars
    /// are shut at that hour.
    pub fn comes_at(&self, shop: u64, kind: ShopKind, day: u64) -> Option<f64> {
        if self.enabled < 0.5 || matches!(kind, ShopKind::YardSale | ShopKind::Fuel | ShopKind::Bar)
        {
            return None;
        }
        let mut rng = SeededRng::new(shop ^ DELIVERY_SALT).fork(day);
        let comes = rng.next_f64() < self.share;
        // Somebody has to be there to let them in.
        let from = self.from_hour.max(kind.opening_hours().0);
        let last = (self.until_hour - self.stands_h()).max(from);
        comes.then(|| rng.range(from, last + 1e-6))
    }

    /// How long a truck stands before a shop at most, in hours.
    pub fn stands_h(&self) -> f64 {
        1.5
    }

    /// Whether a truck stands before the shop of a number at an hour of a day.
    pub fn is_there(&self, shop: u64, kind: ShopKind, (day, hour): (u64, f64)) -> bool {
        self.comes_at(shop, kind, day)
            .is_some_and(|from| (from..from + self.stands_h()).contains(&hour))
    }

    /// What a player gets for a box, in cents.
    pub fn pays_cents(&self) -> i64 {
        (self.pays_dollars.max(0.0) * 100.0).round() as i64
    }
}

impl Shop {
    /// Puts what is in one box on the shelves: of what the shop has fewest of. Returns the item,
    /// if there was room for any.
    pub fn takes_box(&mut self, packs: u32, rules: &EconomyRules) -> Option<&str> {
        let shelf = rules.stock_count.max(0.0) as u32;
        // Of what runs short everywhere the boxes hold little too.
        let room = |stock: &Stock| stock.at_most.unwrap_or(shelf).min(shelf);
        let shortest = self
            .stock
            .iter_mut()
            .filter(|stock| stock.count < room(stock))
            .min_by_key(|stock| stock.count)?;
        let full = room(shortest);
        shortest.count = shortest.count.saturating_add(packs).min(full);
        Some(&shortest.item)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_inventory::Catalogue;

    #[test]
    fn a_share_of_the_shops_have_a_truck_in_the_morning() {
        let rules = DeliveryRules::default();
        let hours: Vec<f64> = (0..2_000)
            .filter_map(|shop| rules.comes_at(shop, ShopKind::Grocery, 12))
            .collect();
        assert!((1_100..1_300).contains(&hours.len()), "{}", hours.len());
        assert!(hours.iter().all(|hour| (7.0..=11.1).contains(hour)));
        let shop = (0..50).find(|shop| rules.comes_at(*shop, ShopKind::Food, 3).is_some());
        let shop = shop.unwrap();
        let from = rules.comes_at(shop, ShopKind::Food, 3).unwrap();
        assert!(rules.is_there(shop, ShopKind::Food, (3, from + 0.1)));
        assert!(!rules.is_there(shop, ShopKind::Food, (3, from + 2.0)));
        assert!((11.0..11.1).contains(&from), "{from}");
        assert_eq!(rules.comes_at(shop, ShopKind::Fuel, 3), None);
        let none = DeliveryRules {
            enabled: 0.0,
            ..rules
        };
        assert_eq!(none.comes_at(shop, ShopKind::Food, 3), None);
    }

    #[test]
    fn a_box_fills_the_emptiest_shelf_and_no_more_than_full() {
        let (catalogue, rules) = (Catalogue::built_in(), EconomyRules::default());
        let mut shop = Shop::stocked(ShopKind::Grocery, 4, &catalogue, &rules);
        assert_eq!(shop.takes_box(3, &rules), None);
        shop.stock[1].count = 2;
        shop.stock[0].count = 7;
        let item = shop.stock[1].item.clone();
        assert_eq!(shop.takes_box(3, &rules), Some(item.as_str()));
        assert_eq!(shop.stock[1].count, 5);
        for _ in 0..10 {
            shop.takes_box(3, &rules);
        }
        assert!(shop.stock.iter().all(|stock| stock.count == 12));
    }
}
