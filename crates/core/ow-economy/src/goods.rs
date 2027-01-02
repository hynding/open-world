//! Goods that stand about in shops for anybody to take, and what becomes of them.

use ow_rules::rule_struct;

rule_struct! {
    /// How things on the shelves of shops, and the furniture of halls, can be taken and broken.
    pub struct GoodsRules under "goods" {
        /// 1 lets players take and break them; 0 leaves them where they are.
        enabled: 1.0,
        /// 1 lets players use what stands about in halls and along the streets: water coolers,
        /// pianos, the machines of a gym; 0 does not.
        uses: 1.0,
        /// How heavy a thing of the street is at most that a blow by hand can knock over, in
        /// kilograms.
        by_hand_kg: 90.0,
        /// How near somebody comes to a shop or a hall before what stands there is looked at,
        /// in metres from its door.
        near_m: 16.0,
        /// How far from their chest somebody reaches, in metres.
        reach_m: 1.6,
        /// How long somebody may be outside with what they have not paid for before it is taken
        /// for stolen, in seconds.
        grace_s: 6.0,
        /// How long what somebody has put down in a shop lies there before it is put back where
        /// it belongs, in seconds.
        tidied_after_s: 45.0,
        /// The most things that fall off one stand at once.
        most_fall: 20.0,
        /// The energy it takes to knock a piece of furniture over, in joules for each kilogram.
        topples_j_kg: 5.0,
        /// The weight up to which somebody who runs into a piece of furniture knocks it over, in
        /// kilograms.
        run_over_kg: 14.0,
        /// The speed of the ground in an earthquake at which half the goods fall off their
        /// shelves, in metres per second. 0 has none fall.
        shaken_half_m_s: 0.5,
        /// The pressure of a blast at which everything falls, in kilopascals.
        blown_kpa: 4.0,
    }
}

/// How heavy furniture is for the room it takes, in kilograms for each cubic metre of the box
/// round it.
const FURNITURE_KG_M3: f64 = 60.0;

impl GoodsRules {
    /// About how heavy a piece of furniture is that is so many metres wide, high and deep, in
    /// kilograms.
    pub fn furniture_kg(size_m: [f32; 3]) -> f64 {
        size_m
            .iter()
            .map(|side_m| f64::from(*side_m))
            .product::<f64>()
            * FURNITURE_KG_M3
    }

    /// The share of what holds a piece of furniture of this weight up that a blow takes, 0 to 1.
    pub fn topple_share(&self, energy_j: f64, mass_kg: f64) -> f64 {
        (energy_j / (self.topples_j_kg.max(0.0) * mass_kg.max(0.1)).max(1e-6)).clamp(0.0, 1.0)
    }

    /// The share of goods that fall when the ground moves this fast, in metres per second.
    pub fn shaken_share(&self, peak_m_s: f64) -> f64 {
        if self.shaken_half_m_s <= 0.0 || peak_m_s <= 0.0 {
            return 0.0;
        }
        let times = (peak_m_s / self.shaken_half_m_s).powi(2);
        times / (1.0 + times)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_chair_goes_over_at_a_blow_and_a_cupboard_does_not() {
        let rules = GoodsRules::default();
        let chair = GoodsRules::furniture_kg([0.5, 0.9, 0.5]);
        let cupboard = GoodsRules::furniture_kg([1.0, 2.0, 0.4]);
        assert!(chair < rules.run_over_kg && cupboard > rules.run_over_kg);
        let bare_hand_j = 70.0;
        assert!(rules.topple_share(bare_hand_j, chair) >= 1.0);
        let share = rules.topple_share(bare_hand_j, cupboard);
        assert!((0.1..0.9).contains(&share), "{share}");
    }

    #[test]
    fn more_falls_the_harder_it_shakes() {
        let rules = GoodsRules::default();
        assert!((rules.shaken_share(rules.shaken_half_m_s) - 0.5).abs() < 1e-9);
        assert!(rules.shaken_share(0.1) < 0.1 && rules.shaken_share(1.5) > 0.8);
        assert_eq!(rules.shaken_share(0.0), 0.0);
    }
}
