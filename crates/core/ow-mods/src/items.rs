//! Which items a mod may bring.
//!
//! The item format was made for the framework's own items and takes any
//! number from zero up. What a stranger wrote is held to sizes, weights and
//! forces that the rest of the world was built for.

use crate::words::shown;
use ow_inventory::{Catalogue, Effect, Item, Strike};

/// The most items in one mod.
pub const MOST_ITEMS: usize = 64;

/// The longest name of an item, in characters.
const LONGEST_NAME: usize = 40;

/// Why an item is not taken, if it is not.
fn problem(item: &Item) -> Option<String> {
    if let Err(why) = shown(&item.name, "the name", LONGEST_NAME) {
        return Some(why);
    }
    let look = item.look.map(|look| look.size_m).unwrap_or_default();
    let color = item.look.map(|look| look.color).unwrap_or_default();
    let largest = |of: [f32; 3]| f64::from(of.into_iter().fold(0.0, f32::max));
    let (radius_m, drag) = item
        .flight
        .map_or((0.0, 0.0), |flight| (flight.radius_m, flight.drag));
    let strike = match item.flight.map(|flight| flight.strike) {
        Some(Strike::Smart { harm_times }) => ("the harm where it strikes", harm_times, 5.0),
        Some(Strike::Hold { seconds }) => ("the time it holds, in seconds,", seconds, 30.0),
        Some(Strike::Sting { seconds }) => ("the time it stings, in seconds,", seconds, 30.0),
        Some(Strike::Paint) | None => ("", 0.0, 0.0),
    };
    let effect = match item.effect {
        Effect::Eat { stamina_s, .. } => ("the stamina in seconds", stamina_s, 600.0),
        Effect::Air { seconds } => ("the air in seconds", seconds, 7_200.0),
        Effect::Light { reach_m } => ("the reach of its light in metres", reach_m, 100.0),
        Effect::Petrol { litres } => ("the petrol in litres", litres, 100.0),
        _ => ("", 0.0, 0.0),
    };
    let (speed_m_s, fired_too_often) = item
        .launcher
        .as_ref()
        .map_or((0.0, false), |it| (it.speed_m_s, it.every_s < 0.1));
    if fired_too_often {
        return Some("it fires at most every 0.1 seconds".to_owned());
    }
    [
        ("the mass in kilograms", item.mass_kg, 500.0),
        (
            "the price in dollars",
            item.price_cents as f64 / 100.0,
            1.0e6,
        ),
        ("the pack", f64::from(item.pack), 1_000.0),
        ("the largest of its sizes in metres", largest(look), 4.0),
        ("a share of its colour", largest(color), 1.0),
        ("the harm of its swing", item.swing.harm_times, 5.0),
        ("the added reach in metres", item.swing.reach_m, 3.0),
        ("the wait after a swing", item.swing.wait_times, 20.0),
        ("the radius in metres", radius_m, 1.0),
        ("the drag coefficient", drag, 5.0),
        ("the speed in metres per second", speed_m_s, 150.0),
        strike,
        effect,
    ]
    .into_iter()
    .find(|(_, value, most)| value > most)
    .map(|(what, value, most)| format!("{what} is at most {most}, not {value}"))
}

/// Why a mod's items are not taken, if they are not.
pub(crate) fn check(items: &Catalogue) -> Result<(), String> {
    if items.len() > MOST_ITEMS {
        return Err(format!("a mod has at most {MOST_ITEMS} items"));
    }
    for item in items.items() {
        if let Some(why) = problem(item) {
            return Err(format!("item {:?}: {why}", item.id));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_items_of_the_framework_would_pass() {
        for item in Catalogue::built_in().items() {
            assert_eq!(problem(item), None, "{}", item.id);
        }
    }

    #[test]
    fn what_is_out_of_all_proportion_is_refused() {
        let base = "item a\nname A\nmass 1\nprice 1\n";
        for (line, word) in [
            ("mass 1e9", "mass"),
            ("price 1e300", "price"),
            ("pack 4000000000", "pack"),
            ("look box 900 1 1 0 0 0", "sizes"),
            ("look box 1 1 1 9 0 0", "colour"),
            ("swing 1e6 0 1", "harm"),
            ("effect light 1e6", "light"),
            ("effect eat 0 1e9", "stamina"),
            ("fires a 1e6 1", "speed"),
            ("fires a 10 0", "0.1"),
            ("flies 0.1 1 1\nstrikes hold 1e6", "holds"),
            ("name a\u{202e}b", "seen"),
        ] {
            let items = Catalogue::parse(&format!("{base}{line}\n")).unwrap();
            let why = check(&items).unwrap_err();
            assert!(why.contains(word), "{line}: {why}");
        }
    }
}
