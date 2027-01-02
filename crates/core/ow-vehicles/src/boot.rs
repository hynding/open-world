//! How much goes into the boot of a car.

use crate::CarKind;
use ow_rules::rule_struct;

rule_struct! {
    /// What the boots of cars carry.
    pub struct BootRules under "boot" {
        /// The most that goes into the boot of a car, in kilograms; 0 has nobody put anything
        /// into one.
        carries_kg: 80.0,
        /// The most that goes into a van, a lorry or a trailer, in kilograms.
        large_carries_kg: 500.0,
    }
}

impl BootRules {
    /// The most that goes into the boot of a kind of car, in kilograms.
    pub fn holds_kg(&self, kind: CarKind) -> f64 {
        let holds_kg = if self.carries_kg > 0.0 && (kind.is_large() || kind == CarKind::Trailer) {
            self.large_carries_kg
        } else {
            self.carries_kg
        };
        holds_kg.max(0.0)
    }
}
