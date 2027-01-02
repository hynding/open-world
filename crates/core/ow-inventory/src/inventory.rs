//! What a person carries.

use crate::{Catalogue, Effect, GearKind, Item, Swing, WornAt};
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
/// which of them is in their hand and which they wear, and money.
#[derive(Debug, Clone, PartialEq)]
pub struct Inventory {
    /// Money held, in cents.
    pub money_cents: i64,
    /// The most that can be carried, in kilograms.
    pub capacity_kg: f64,
    stacks: Vec<Stack>,
    /// The item in the hand.
    in_hand: Option<String>,
    /// The items worn, in the order they were put on.
    worn: Vec<String>,
    /// Things no catalogue here knows, kept for where one does.
    unlisted: Vec<Stack>,
    /// How many of what is carried belong to somebody else.
    stolen: Vec<Stack>,
}

/// The most kinds of things that no catalogue here knows an inventory keeps.
const MOST_UNLISTED: usize = 256;

impl Inventory {
    /// An empty inventory with this much money, in cents, and room for
    /// this much mass, in kilograms.
    pub fn new(money_cents: i64, capacity_kg: f64) -> Self {
        Self {
            money_cents,
            capacity_kg,
            stacks: Vec::new(),
            in_hand: None,
            worn: Vec::new(),
            unlisted: Vec::new(),
            stolen: Vec::new(),
        }
    }

    /// Adds what was carried elsewhere, with counts. What the catalogue does
    /// not know, such as an item of a mod that is not in use here, can be
    /// neither seen nor used, and is kept so that it is there again where it
    /// is known. What there is no room for is left behind. Returns how many
    /// kinds are kept without being known.
    pub fn bring<'a>(
        &mut self,
        things: impl IntoIterator<Item = (&'a str, u32)>,
        catalogue: &Catalogue,
    ) -> usize {
        for (item, count) in things {
            if matches!(
                self.add(item, count, catalogue),
                Err(InventoryError::UnknownItem(_))
            ) && self.unlisted.len() < MOST_UNLISTED
            {
                self.unlisted.push(Stack {
                    item: item.to_owned(),
                    count,
                });
            }
        }
        self.unlisted.len()
    }

    /// Everything carried and how many of it, with what no catalogue here
    /// knows at the end: what to keep for [`Inventory::bring`].
    pub fn everything(&self) -> Vec<(String, u32)> {
        self.stacks
            .iter()
            .chain(&self.unlisted)
            .map(|stack| (stack.item.clone(), stack.count))
            .collect()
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
            // A sum of nothing would be a zero below zero, and be shown so.
            .fold(0.0, |all, mass_kg| all + mass_kg)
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

    /// Whether one more of an item can be carried.
    pub fn has_room(&self, item: &str, catalogue: &Catalogue) -> bool {
        self.clone().add(item, 1, catalogue).is_ok()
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
            // What is gone is neither held nor worn.
            self.in_hand.take_if(|held| held == item);
            self.worn.retain(|worn| worn != item);
        }
        // Their own go first, so that no more are somebody else's than are left.
        let left = self.count(item);
        self.set_stolen(item, self.stolen(item).min(left));
        Ok(())
    }

    /// How many of an item that is carried belong to somebody else.
    pub fn stolen(&self, item: &str) -> u32 {
        self.stolen
            .iter()
            .find(|stack| stack.item == item)
            .map_or(0, |stack| stack.count)
    }

    /// Everything carried that belongs to somebody else, and how many of it: what to keep for
    /// [`Inventory::mark_stolen`].
    pub fn all_stolen(&self) -> Vec<(String, u32)> {
        self.stolen
            .iter()
            .map(|stack| (stack.item.clone(), stack.count))
            .collect()
    }

    /// Notes that `count` more of an item belong to somebody else, or as many as are carried.
    pub fn mark_stolen(&mut self, item: &str, count: u32) {
        let all = self.stolen(item).saturating_add(count);
        self.set_stolen(item, all.min(self.count(item)));
    }

    fn set_stolen(&mut self, item: &str, count: u32) {
        self.stolen.retain(|stack| stack.item != item || count > 0);
        match self.stolen.iter_mut().find(|stack| stack.item == item) {
            Some(stack) => stack.count = count,
            None if count > 0 => self.stolen.push(Stack {
                item: item.to_owned(),
                count,
            }),
            None => {}
        }
    }

    /// Puts `count` of an item into another inventory. What belongs to somebody else goes
    /// first, and is known there as such.
    pub fn hand_over(
        &mut self,
        item: &str,
        count: u32,
        to: &mut Self,
        catalogue: &Catalogue,
    ) -> Result<(), InventoryError> {
        if self.count(item) < count {
            return Err(InventoryError::NotCarried(item.to_owned()));
        }
        to.add(item, count, catalogue)?;
        let stolen = self.stolen(item).min(count);
        to.mark_stolen(item, stolen);
        self.set_stolen(item, self.stolen(item) - stolen);
        self.remove(item, count)
    }

    /// Takes everything away that belongs to somebody else. Returns what it was and how many.
    pub fn give_up_stolen(&mut self) -> Vec<(String, u32)> {
        let all = self.all_stolen();
        for (item, count) in &all {
            // No more are marked than are carried.
            let _ = self.remove(item, *count);
            self.set_stolen(item, 0);
        }
        all
    }

    /// The item in the hand, if there is one.
    pub fn in_hand(&self) -> Option<&str> {
        self.in_hand.as_deref()
    }

    /// The items worn, in the order they were put on.
    pub fn worn(&self) -> &[String] {
        &self.worn
    }

    /// Takes an item that is carried in the hand, in place of what is
    /// there, or puts it away if it is there already. Returns whether it is
    /// now in the hand; false too when it is not something to hold.
    pub fn hold(&mut self, item: &str, catalogue: &Catalogue) -> bool {
        let can = self.count(item) > 0 && catalogue.get(item).is_some_and(|item| item.held);
        if can && self.in_hand.as_deref() != Some(item) {
            self.in_hand = Some(item.to_owned());
            return true;
        }
        if can {
            self.in_hand = None;
        }
        false
    }

    /// Puts an item that is carried on, in place of what is worn there, or
    /// takes it off if it is on already. Returns whether it is now worn;
    /// false too when it is not something to wear.
    pub fn wear(&mut self, item: &str, catalogue: &Catalogue) -> bool {
        let place = |id: &str| -> Option<WornAt> { Some(catalogue.get(id)?.worn?.at) };
        let Some(at) = place(item).filter(|_| self.count(item) > 0) else {
            return false;
        };
        let was_on = self.worn.iter().any(|worn| worn == item);
        self.worn.retain(|worn| place(worn) != Some(at));
        if !was_on {
            self.worn.push(item.to_owned());
        }
        !was_on
    }

    /// Everything in use: what is worn, in the order it was put on, then
    /// what is in the hand.
    pub fn in_use(&self) -> impl Iterator<Item = &str> {
        self.worn
            .iter()
            .map(String::as_str)
            .chain(self.in_hand.as_deref())
    }

    /// Has the items carried in `items` in use, as [`Inventory::in_use`]
    /// listed them. Those that cannot be held or worn are left as they are.
    pub fn take_up<'a>(&mut self, items: impl IntoIterator<Item = &'a str>, catalogue: &Catalogue) {
        for item in items {
            if !self.in_use().any(|used| used == item) && !self.wear(item, catalogue) {
                self.hold(item, catalogue);
            }
        }
    }

    /// What a blow with what is in the hand is like.
    pub fn swing(&self, catalogue: &Catalogue) -> Swing {
        self.held(catalogue).map_or(Swing::BARE, |item| item.swing)
    }

    /// The definition of what is in the hand, if anything is.
    pub fn held<'a>(&self, catalogue: &'a Catalogue) -> Option<&'a Item> {
        catalogue.get(self.in_hand.as_deref()?)
    }

    /// What is worn at a place on the body, if anything is.
    pub fn worn_at<'a>(&self, at: WornAt, catalogue: &'a Catalogue) -> Option<&'a Item> {
        self.worn
            .iter()
            .filter_map(|id| catalogue.get(id))
            .find(|item| item.worn.is_some_and(|worn| worn.at == at))
    }

    /// The share of a blow at a place on the body that what is worn there
    /// takes, 0 to 1.
    pub fn guards(&self, at: WornAt, catalogue: &Catalogue) -> f64 {
        self.worn_at(at, catalogue)
            .and_then(|item| item.worn)
            .map_or(0.0, |worn| worn.guards.clamp(0.0, 1.0))
    }

    /// Pays `price_cents` out of the money held. What costs nothing is for those in debt too.
    pub fn pay(&mut self, price_cents: i64) -> Result<(), InventoryError> {
        if price_cents > self.money_cents.max(0) {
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
    fn what_is_stolen_stays_so_wherever_it_goes() {
        let catalogue = Catalogue::built_in();
        let mut bag = Inventory::new(0, 20.0);
        let mut boot = Inventory::new(0, 200.0);
        bag.add("water", 1, &catalogue).unwrap();
        bag.add("coffee", 1, &catalogue).unwrap();
        bag.mark_stolen("coffee", 1);
        bag.add("water", 2, &catalogue).unwrap();
        bag.mark_stolen("water", 2);
        // No more than are there.
        bag.mark_stolen("coffee", 5);
        bag.mark_stolen("rod", 1);
        assert_eq!((bag.stolen("coffee"), bag.stolen("rod")), (1, 0));
        // Their own are used first.
        bag.remove("water", 1).unwrap();
        assert_eq!((bag.count("water"), bag.stolen("water")), (2, 2));
        // What is stolen is put away first.
        bag.add("water", 1, &catalogue).unwrap();
        bag.hand_over("water", 2, &mut boot, &catalogue).unwrap();
        assert_eq!((bag.count("water"), bag.stolen("water")), (1, 0));
        assert_eq!((boot.count("water"), boot.stolen("water")), (2, 2));
        assert!(bag.hand_over("water", 2, &mut boot, &catalogue).is_err());
        assert_eq!(bag.give_up_stolen(), vec![("coffee".to_owned(), 1)]);
        assert_eq!((bag.count("coffee"), bag.count("water")), (0, 1));
        assert!(bag.give_up_stolen().is_empty());
    }

    #[test]
    fn what_is_not_known_here_is_kept_out_of_sight() {
        let catalogue = Catalogue::built_in();
        let mut bag = Inventory::new(0, 20.0);
        assert_eq!(bag.bring([("moon-rock", 3), ("water", 2)], &catalogue), 1);
        assert!(bag.stacks().len() == 1 && bag.count("moon-rock") == 0);
        assert!(bag.remove("moon-rock", 1).is_err());
        let kept = [("water".to_owned(), 2), ("moon-rock".to_owned(), 3)];
        assert_eq!(bag.everything(), kept);
    }

    #[test]
    fn items_are_added_counted_weighed_and_removed() {
        let catalogue = Catalogue::built_in();
        let mut bag = Inventory::new(0, 20.0);
        assert_eq!(format!("{:.1}", bag.mass_kg(&catalogue)), "0.0");
        bag.add("water", 2, &catalogue).unwrap();
        bag.add("rope", 1, &catalogue).unwrap();
        bag.add("water", 1, &catalogue).unwrap();
        assert_eq!(bag.count("water"), 3);
        assert!(bag.has_room("water", &catalogue) && !bag.has_room("anvil", &catalogue));
        assert!(!Inventory::new(0, 0.1).has_room("water", &catalogue));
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
        // Who owes money can still have what is free.
        bag.money_cents = -100;
        assert!(bag.pay(0).is_ok() && bag.pay(1).is_err());
    }

    #[test]
    fn one_thing_is_held_and_one_worn_in_each_place_until_it_is_gone() {
        let catalogue = Catalogue::built_in();
        let mut bag = Inventory::new(0, 60.0);
        assert!(!bag.hold("bat", &catalogue), "it is not carried");
        for item in ["bat", "torch", "sun-hat", "cycle-helmet", "knee-pads"] {
            bag.add(item, 1, &catalogue).unwrap();
        }
        assert_eq!(bag.swing(&catalogue), Swing::BARE);
        assert!(bag.hold("torch", &catalogue) && bag.hold("bat", &catalogue));
        assert_eq!(bag.in_hand(), Some("bat"));
        assert!(bag.swing(&catalogue).harm_times > 1.0);
        assert!(
            !bag.hold("bat", &catalogue),
            "holding it again puts it away"
        );
        assert_eq!(bag.in_hand(), None);
        assert!(!bag.hold("knee-pads", &catalogue), "they are not held");
        assert!(bag.hold("bat", &catalogue));

        assert!(bag.wear("sun-hat", &catalogue) && bag.wear("knee-pads", &catalogue));
        assert_eq!(bag.guards(WornAt::Head, &catalogue), 0.0);
        assert!(bag.wear("cycle-helmet", &catalogue));
        assert_eq!(bag.worn(), ["knee-pads", "cycle-helmet"]);
        assert!(bag.guards(WornAt::Head, &catalogue) > 0.5);
        assert_eq!(bag.guards(WornAt::Body, &catalogue), 0.0);
        assert!(
            !bag.wear("knee-pads", &catalogue),
            "wearing it again takes it off"
        );
        assert!(!bag.wear("bat", &catalogue));

        let mut again = Inventory::new(0, 60.0);
        for stack in bag.stacks() {
            again.add(&stack.item, stack.count, &catalogue).unwrap();
        }
        let used: Vec<String> = bag.in_use().map(str::to_owned).collect();
        again.take_up(used.iter().map(String::as_str), &catalogue);
        again.take_up(["bat", "anvil"], &catalogue);
        assert_eq!(again, bag);

        bag.remove("bat", 1).unwrap();
        bag.remove("cycle-helmet", 1).unwrap();
        assert!(bag.in_hand().is_none() && bag.worn().is_empty());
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
