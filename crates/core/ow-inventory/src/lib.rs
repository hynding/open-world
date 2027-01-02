//! Items and what a person carries.
//!
//! An item is a definition in text: its name, mass, price, what using it
//! does, how it is held, worn, thrown or fired, and which kinds of shop
//! sell it. A [`Catalogue`] holds the
//! definitions; an [`Inventory`] holds counts of them, and money. New items
//! are added as text, without new code.

mod catalogue;
mod inventory;

pub use catalogue::{
    BUILT_IN_ITEMS, Brittle, CarPart, Catalogue, CatalogueError, Companion, Crop, Effect, Flight,
    GearKind, Item, Launcher, Look, LookShape, SHELF_ITEMS, Strike, Swing, Worn, WornAt, YoungTree,
};
pub use inventory::{Inventory, InventoryError, Stack};

/// Money as text: whole cents written as dollars and cents, such as
/// `$12.50`. A debt is written with a minus sign in front.
pub fn money_text(cents: i64) -> String {
    let sign = if cents < 0 { "-" } else { "" };
    let cents = cents.unsigned_abs();
    format!("{sign}${}.{:02}", cents / 100, cents % 100)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn money_is_written_as_dollars_and_cents() {
        assert_eq!(money_text(0), "$0.00");
        assert_eq!(money_text(1250), "$12.50");
        assert_eq!(money_text(-5), "-$0.05");
    }
}
