//! How shops come and go: how long a business holds out, what it does before it closes for
//! good, and what may follow it.

use crate::ShopKind;
use ow_rules::rule_struct;

rule_struct! {
    /// How shops change hands over the years.
    pub struct TenancyRules under "tenancy" {
        /// 1 has shops close down and others open; 0 keeps them all as the map has them.
        enabled: 1.0,
        /// How long a business has a shop in the middle, in years.
        trades_years: 5.5,
        /// How long a shop then stands empty in the middle, in weeks.
        empty_weeks: 14.0,
        /// For how many days before it closes a shop sells everything off.
        closing_days: 21.0,
        /// For how many days before it opens a new one is being fitted out.
        fitting_days: 14.0,
        /// For how many days a new one celebrates.
        opening_days: 10.0,
        /// How much less a shop asks that closes down, as a share of its price.
        closing_share: 0.5,
        /// How much less a shop asks that has just opened, as a share of its price.
        opening_share: 0.2,
        /// The hour of the night at which one day's shops give way to the next's, when hardly
        /// anybody sees it.
        turns_at_hour: 4.0,
        /// 0 has each shop be at its own stage. For trying it out, 1 has every shop close down,
        /// 2 stand empty, 3 be fitted out and 4 have just opened.
        everywhere: 0.0,
    }
}

const DAYS_A_YEAR: f64 = 365.2425;

impl TenancyRules {
    /// How long a business has a shop in the middle, and how long the shop then stands empty,
    /// in days.
    pub fn days(&self) -> (f64, f64) {
        let trades = self.trades_years.max(0.0) * DAYS_A_YEAR;
        (trades, self.empty_weeks.max(0.0) * 7.0)
    }

    /// The kinds of shop that may follow one of each kind, by the numbers of the kinds: one
    /// that is there twice follows twice as often. Those that need what only they have, such
    /// as pumps, never change.
    pub fn follow() -> Vec<Vec<u8>> {
        use ShopKind::{Bar, Cafe, Clothing, Food, General, Grocery, Hardware, Sport};
        let after = |kind| match kind {
            Food => &[Food, Food, Food, Cafe][..],
            Cafe => &[Cafe, Cafe, Food],
            Grocery => &[Grocery, Grocery, Grocery, General],
            Clothing => &[Clothing, Clothing, Clothing, General, Sport],
            Sport => &[Sport, Sport, Sport, Clothing],
            Hardware => &[Hardware, Hardware, Hardware, General],
            Bar => &[Bar, Bar, Bar, Food],
            General => &[General, General, General, Clothing, Cafe, Sport],
            ShopKind::Fuel | ShopKind::YardSale => &[],
        };
        let kinds = ShopKind::ALL.into_iter();
        kinds
            .map(|kind| after(kind).iter().map(|next| next.index()).collect())
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_shop_is_mostly_followed_by_one_of_its_kind_and_pumps_stay() {
        let follow = TenancyRules::follow();
        assert_eq!(follow.len(), ShopKind::ALL.len());
        for kind in ShopKind::ALL {
            let next = &follow[usize::from(kind.index())];
            if matches!(kind, ShopKind::Fuel | ShopKind::YardSale) {
                assert!(next.is_empty());
                continue;
            }
            let same = next.iter().filter(|next| **next == kind.index()).count();
            assert!(same * 2 >= next.len(), "{kind:?}");
            // Nothing turns into what never gives a shop up again.
            assert!(
                next.iter()
                    .all(|next| !follow[usize::from(*next)].is_empty())
            );
        }
    }
}
