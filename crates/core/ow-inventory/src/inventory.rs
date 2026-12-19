//! What a person carries.

use crate::{Catalogue, Effect, GearKind};
use std::fmt;

/// A number of one kind of item.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Stack {
    /// The item's identifier.
    pub item: String,
    /// How many.
    pub count: u32,
}

/// Why an inventory could not be changed.
#[derive(Debug, Clone, PartialEq)]
pub enum InventoryError {
    /// The catalogue has no such item.
    UnknownItem(String),
    /// Adding it would be more than can be carried.
    TooHeavy {
        /// The mass that would be carried, in kilograms.
        would_carry_kg: f64,
        /// The most that can be carried, in kilograms.
        capacity_kg: f64,
    },
    /// Fewer are carried than were asked for.
    NotCarried(String),
    /// Not enough money.
    CannotAfford {
        /// The price, in cents.
        price_cents: i64,
        /// The money held, in cents.
        money_cents: i64,
    },
}

impl fmt::Display for InventoryError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnknownItem(id) => write!(f, "there is no item {id:?}"),
            Self::TooHeavy {
                would_carry_kg,
                capacity_kg,
            } => write!(
                f,
                "that would be {would_carry_kg:.1} kg and {capacity_kg:.1} kg is the most that can be carried"
            ),
            Self::NotCarried(id) => write!(f, "not carrying enough of {id:?}"),
            Self::CannotAfford {
                price_cents,
                money_cents,
            } => write!(
                f,
                "it costs {} and there is {}",
                crate::money_text(*price_cents),
                crate::money_text(*money_cents)
            ),
        }
    }
}

impl std::error::Error for InventoryError {}

/// What a person carries: items in the order they were first picked up,
/// and money.
#[derive(Debug, Clone, PartialEq)]
pub struct Inventory {
    /// Money held, in cents.
    pub money_cents: i64,
    /// The most that can be carried, in kilograms.
    pub capacity_kg: f64,
    stacks: Vec<Stack>,
}

impl Inventory {
    /// An empty inventory with this much money, in cents, and room for
    /// this much mass, in kilograms.
    pub fn new(money_cents: i64, capacity_kg: f64) -> Self {
        Self {
            money_cents,
            capacity_kg,
            stacks: Vec::new(),
        }
    }

    /// What is carried, in the order each kind was first picked up.
    pub fn stacks(&self) -> &[Stack] {
        &self.stacks
    }

    /// How many of an item are carried.
    pub fn count(&self, item: &str) -> u32 {
        self.stacks
            .iter()
            .find(|stack| stack.item == item)
            .map_or(0, |stack| stack.count)
    }

    /// The mass carried, in kilograms. Items the catalogue does not know
    /// weigh nothing.
    pub fn mass_kg(&self, catalogue: &Catalogue) -> f64 {
        self.stacks
            .iter()
            .filter_map(|stack| {
                catalogue
                    .get(&stack.item)
                    .map(|item| item.mass_kg * f64::from(stack.count))
            })
            .sum()
    }

    /// Adds `count` of an item, if the catalogue knows it and it can be
    /// carried.
    pub fn add(
        &mut self,
        item: &str,
        count: u32,
        catalogue: &Catalogue,
    ) -> Result<(), InventoryError> {
        let definition = catalogue
            .get(item)
            .ok_or_else(|| InventoryError::UnknownItem(item.to_owned()))?;
        let would_carry_kg = self.mass_kg(catalogue) + definition.mass_kg * f64::from(count);
        if would_carry_kg > self.capacity_kg + 1e-9 {
            return Err(InventoryError::TooHeavy {
                would_carry_kg,
                capacity_kg: self.capacity_kg,
            });
        }
        match self.stacks.iter_mut().find(|stack| stack.item == item) {
            Some(stack) => stack.count = stack.count.saturating_add(count),
            None => self.stacks.push(Stack {
                item: item.to_owned(),
                count,
            }),
        }
        Ok(())
    }

    /// Takes `count` of an item away.
    pub fn remove(&mut self, item: &str, count: u32) -> Result<(), InventoryError> {
        let index = self
            .stacks
            .iter()
            .position(|stack| stack.item == item && stack.count >= count)
            .ok_or_else(|| InventoryError::NotCarried(item.to_owned()))?;
        self.stacks[index].count -= count;
        if self.stacks[index].count == 0 {
            self.stacks.remove(index);
        }
        Ok(())
    }

    /// Pays `price_cents` out of the money held.
    pub fn pay(&mut self, price_cents: i64) -> Result<(), InventoryError> {
        if price_cents > self.money_cents {
            return Err(InventoryError::CannotAfford {
                price_cents,
                money_cents: self.money_cents,
            });
        }
        self.money_cents -= price_cents;
        Ok(())
    }

    /// True when gear of this kind is carried.
    pub fn has_gear(&self, gear: GearKind, catalogue: &Catalogue) -> bool {
        self.stacks.iter().any(|stack| {
            catalogue
                .get(&stack.item)
                .is_some_and(|item| item.effect == Effect::Gear(gear))
        })
    }

    /// The extra time under water that the breathing gear carried gives,
    /// in seconds: the best single piece, not their sum.
    pub fn extra_air_s(&self, catalogue: &Catalogue) -> f64 {
        self.stacks
            .iter()
            .filter_map(|stack| match catalogue.get(&stack.item)?.effect {
                Effect::Air { seconds } => Some(seconds),
                _ => None,
            })
            .fold(0.0, f64::max)
    }

    /// Uses one of an item and says what it does. An item that is used up
    /// is taken away; anything else stays. Fails if it is not carried or
    /// not known.
    pub fn use_item(
        &mut self,
        item: &str,
        catalogue: &Catalogue,
    ) -> Result<Effect, InventoryError> {
        let effect = catalogue
            .get(item)
            .ok_or_else(|| InventoryError::UnknownItem(item.to_owned()))?
            .effect;
        if self.count(item) == 0 {
            return Err(InventoryError::NotCarried(item.to_owned()));
        }
        if effect.is_used_up() {
            self.remove(item, 1)?;
        }
        Ok(effect)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn items_are_added_counted_weighed_and_removed() {
        let catalogue = Catalogue::built_in();
        let mut bag = Inventory::new(0, 20.0);
        bag.add("water", 2, &catalogue).unwrap();
        bag.add("rope", 1, &catalogue).unwrap();
        bag.add("water", 1, &catalogue).unwrap();
        assert_eq!(bag.count("water"), 3);
        assert_eq!(bag.stacks().len(), 2);
        assert!((bag.mass_kg(&catalogue) - 4.0).abs() < 1e-9);
        bag.remove("water", 3).unwrap();
        assert_eq!(bag.count("water"), 0);
        assert_eq!(bag.stacks().len(), 1);
        assert_eq!(
            bag.remove("water", 1),
            Err(InventoryError::NotCarried("water".to_owned()))
        );
        assert_eq!(
            bag.add("anvil", 1, &catalogue),
            Err(InventoryError::UnknownItem("anvil".to_owned()))
        );
    }

    #[test]
    fn more_than_can_be_carried_is_refused_and_changes_nothing() {
        let catalogue = Catalogue::built_in();
        let mut bag = Inventory::new(0, 20.0);
        bag.add("scuba-set", 1, &catalogue).unwrap();
        let before = bag.clone();
        assert!(matches!(
            bag.add("fuel-can", 1, &catalogue),
            Err(InventoryError::TooHeavy { .. })
        ));
        assert_eq!(bag, before);
    }

    #[test]
    fn money_cannot_go_below_nothing() {
        let mut bag = Inventory::new(500, 20.0);
        bag.pay(450).unwrap();
        assert_eq!(bag.money_cents, 50);
        assert_eq!(
            bag.pay(51),
            Err(InventoryError::CannotAfford {
                price_cents: 51,
                money_cents: 50
            })
        );
        assert_eq!(bag.money_cents, 50);
    }

    #[test]
    fn using_food_uses_it_up_and_gear_stays() {
        let catalogue = Catalogue::built_in();
        let mut bag = Inventory::new(0, 60.0);
        bag.add("sandwich", 1, &catalogue).unwrap();
        bag.add("wingsuit", 1, &catalogue).unwrap();
        bag.add("snorkel-set", 1, &catalogue).unwrap();
        assert!(bag.has_gear(GearKind::Wingsuit, &catalogue));
        assert!(!bag.has_gear(GearKind::Jetpack, &catalogue));
        assert!((bag.extra_air_s(&catalogue) - 30.0).abs() < 1e-9);
        assert!(matches!(
            bag.use_item("sandwich", &catalogue),
            Ok(Effect::Eat { .. })
        ));
        assert_eq!(bag.count("sandwich"), 0);
        assert_eq!(
            bag.use_item("wingsuit", &catalogue),
            Ok(Effect::Gear(GearKind::Wingsuit))
        );
        assert_eq!(bag.count("wingsuit"), 1);
        assert!(bag.use_item("sandwich", &catalogue).is_err());
    }
}
