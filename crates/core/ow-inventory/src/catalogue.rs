//! Item definitions, read from text.

use std::collections::BTreeMap;
use std::fmt;

/// Gear that unlocks a way of moving.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum GearKind {
    /// A parachute.
    Parachute,
    /// A wingsuit.
    Wingsuit,
    /// A jetpack.
    Jetpack,
    /// A grappling line.
    Grapple,
    /// A fishing rod.
    Rod,
    /// A surfboard.
    Board,
}

impl GearKind {
    /// Every kind of gear.
    pub const ALL: [Self; 6] = [
        Self::Parachute,
        Self::Wingsuit,
        Self::Jetpack,
        Self::Grapple,
        Self::Rod,
        Self::Board,
    ];

    /// The word for this gear in an item definition.
    pub fn word(self) -> &'static str {
        match self {
            Self::Parachute => "parachute",
            Self::Wingsuit => "wingsuit",
            Self::Jetpack => "jetpack",
            Self::Grapple => "grapple",
            Self::Rod => "rod",
            Self::Board => "board",
        }
    }

    fn from_word(word: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|kind| kind.word() == word)
    }
}

/// What using an item does.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Effect {
    /// Nothing: it is only carried, worn or sold.
    None,
    /// Eaten or drunk, and used up.
    Eat {
        /// Health restored, as a share of full health, 0 to 1.
        health: f64,
        /// Stamina restored, in seconds of sprinting.
        stamina_s: f64,
    },
    /// Breathing gear: while carried, breath under water lasts longer.
    Air {
        /// The extra time under water, in seconds.
        seconds: f64,
    },
    /// Fuel for the jetpack, used up when poured in.
    Fuel {
        /// The share of a full tank it adds, 0 to 1.
        share: f64,
    },
    /// Gear that unlocks a way of moving while it is carried.
    Gear(GearKind),
}

impl Effect {
    /// True when using the item uses it up.
    pub fn is_used_up(&self) -> bool {
        matches!(self, Self::Eat { .. } | Self::Fuel { .. })
    }
}

/// One kind of item.
#[derive(Debug, Clone, PartialEq)]
pub struct Item {
    /// The identifier: lower-case letters, digits and hyphens.
    pub id: String,
    /// The name shown to the player.
    pub name: String,
    /// The mass of one, in kilograms.
    pub mass_kg: f64,
    /// The usual price of one, in cents.
    pub price_cents: i64,
    /// What using it does.
    pub effect: Effect,
    /// The kinds of shop that sell it, by their words.
    pub sold_by: Vec<String>,
}

/// Why a catalogue could not be read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CatalogueError {
    /// The line the problem is on, counted from 1; 0 for the whole text.
    pub line: usize,
    /// What is wrong.
    pub reason: String,
}

impl fmt::Display for CatalogueError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "items line {}: {}", self.line, self.reason)
    }
}

impl std::error::Error for CatalogueError {}

/// The items that come with the framework.
pub const BUILT_IN_ITEMS: &str = "\
item water
name Bottle of water
mass 0.5
price 2.00
effect eat 0 20
sold-by food cafe grocery fuel general

item coffee
name Cup of coffee
mass 0.3
price 4.50
effect eat 0 45
sold-by cafe food

item sandwich
name Sandwich
mass 0.25
price 9.00
effect eat 0.25 15
sold-by cafe food grocery

item fruit
name Bag of fruit
mass 0.6
price 5.00
effect eat 0.15 10
sold-by grocery food

item first-aid-kit
name First aid kit
mass 0.8
price 24.00
effect eat 1 0
sold-by grocery hardware general sport

item sun-hat
name Sun hat
mass 0.1
price 18.00
effect none
sold-by clothing general

item beach-towel
name Beach towel
mass 0.5
price 22.00
effect none
sold-by clothing general sport

item rope
name Coil of rope
mass 2.5
price 35.00
effect none
sold-by hardware sport

item torch
name Torch
mass 0.3
price 15.00
effect none
sold-by hardware general

item snorkel-set
name Mask and snorkel
mass 0.7
price 45.00
effect air 30
sold-by sport

item scuba-set
name Scuba set
mass 16
price 780.00
effect air 2400
sold-by sport

item fuel-can
name Can of jet fuel
mass 5
price 30.00
effect fuel 0.5
sold-by fuel hardware

item parachute
name Parachute
mass 9
price 1900.00
effect gear parachute
sold-by sport

item wingsuit
name Wingsuit
mass 2
price 1400.00
effect gear wingsuit
sold-by sport

item jetpack
name Jetpack
mass 38
price 48000.00
effect gear jetpack
sold-by sport

item grappling-line
name Grappling line
mass 3.5
price 260.00
effect gear grapple
sold-by sport hardware

item fishing-rod
name Fishing rod
mass 0.9
price 45.00
effect gear rod
sold-by sport general hardware

item surfboard
name Surfboard
mass 3.2
price 320.00
effect gear board
sold-by sport
";

/// A set of item definitions, by identifier.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Catalogue {
    items: BTreeMap<String, Item>,
}

fn number(word: Option<&str>, what: &str) -> Result<f64, String> {
    let word = word.ok_or_else(|| format!("{what} is missing"))?;
    match word.parse::<f64>() {
        Ok(value) if value.is_finite() && value >= 0.0 => Ok(value),
        _ => Err(format!("{what} is not a number from zero up: {word:?}")),
    }
}

fn effect(words: &str) -> Result<Effect, String> {
    let mut words = words.split_whitespace();
    let kind = words.next().ok_or("the effect is missing")?;
    let effect = match kind {
        "none" => Effect::None,
        "eat" => {
            let health = number(words.next(), "the share of health")?;
            if health > 1.0 {
                return Err("the share of health is 0 to 1".to_owned());
            }
            Effect::Eat {
                health,
                stamina_s: number(words.next(), "the stamina in seconds")?,
            }
        }
        "air" => Effect::Air {
            seconds: number(words.next(), "the time in seconds")?,
        },
        "fuel" => {
            let share = number(words.next(), "the share of a tank")?;
            if share > 1.0 {
                return Err("the share of a tank is 0 to 1".to_owned());
            }
            Effect::Fuel { share }
        }
        "gear" => {
            let word = words.next().ok_or("the gear is missing")?;
            Effect::Gear(GearKind::from_word(word).ok_or_else(|| format!("unknown gear {word:?}"))?)
        }
        other => return Err(format!("unknown effect {other:?}")),
    };
    if words.next().is_some() {
        return Err(format!("too many words for effect {kind:?}"));
    }
    Ok(effect)
}

fn is_id(text: &str) -> bool {
    !text.is_empty()
        && text
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
}

impl Catalogue {
    /// Reads item definitions from text.
    ///
    /// Each item starts with `item ID` and is followed by `name TEXT`,
    /// `mass KILOGRAMS`, `price DOLLARS`, `effect ...` and `sold-by KIND
    /// ...`. Effects are `none`, `eat HEALTH STAMINA_SECONDS`, `air
    /// SECONDS`, `fuel SHARE` and `gear parachute|wingsuit|jetpack|grapple|rod`.
    /// Blank lines and lines starting with `#` are ignored. An item
    /// without a name, a mass or a price is an error, as is an identifier
    /// used twice.
    pub fn parse(text: &str) -> Result<Self, CatalogueError> {
        let mut items = BTreeMap::new();
        let mut open: Option<(usize, Item, [bool; 3])> = None;
        let close = |open: Option<(usize, Item, [bool; 3])>,
                     items: &mut BTreeMap<String, Item>|
         -> Result<(), CatalogueError> {
            let Some((line, item, seen)) = open else {
                return Ok(());
            };
            for (given, what) in seen.into_iter().zip(["name", "mass", "price"]) {
                if !given {
                    return Err(CatalogueError {
                        line,
                        reason: format!("item {:?} has no {what}", item.id),
                    });
                }
            }
            if items.contains_key(&item.id) {
                return Err(CatalogueError {
                    line,
                    reason: format!("item {:?} is defined twice", item.id),
                });
            }
            items.insert(item.id.clone(), item);
            Ok(())
        };
        for (index, raw) in text.lines().enumerate() {
            let line = index + 1;
            let raw = raw.trim();
            if raw.is_empty() || raw.starts_with('#') {
                continue;
            }
            let (word, rest) = raw.split_once(char::is_whitespace).unwrap_or((raw, ""));
            let rest = rest.trim();
            let problem = |reason: String| CatalogueError { line, reason };
            if word == "item" {
                close(open.take(), &mut items)?;
                if !is_id(rest) {
                    return Err(problem(format!(
                        "an item's identifier is lower-case letters, digits and hyphens, not {rest:?}"
                    )));
                }
                open = Some((
                    line,
                    Item {
                        id: rest.to_owned(),
                        name: String::new(),
                        mass_kg: 0.0,
                        price_cents: 0,
                        effect: Effect::None,
                        sold_by: Vec::new(),
                    },
                    [false; 3],
                ));
                continue;
            }
            let Some((_, item, seen)) = open.as_mut() else {
                return Err(problem(format!("{word:?} comes before any item")));
            };
            match word {
                "name" => {
                    if rest.is_empty() {
                        return Err(problem("the name is empty".to_owned()));
                    }
                    item.name = rest.to_owned();
                    seen[0] = true;
                }
                "mass" => {
                    item.mass_kg = number(Some(rest), "the mass in kilograms").map_err(problem)?;
                    seen[1] = true;
                }
                "price" => {
                    let dollars = number(Some(rest), "the price in dollars").map_err(problem)?;
                    item.price_cents = (dollars * 100.0).round() as i64;
                    seen[2] = true;
                }
                "effect" => item.effect = effect(rest).map_err(problem)?,
                "sold-by" => {
                    item.sold_by = rest.split_whitespace().map(str::to_owned).collect();
                }
                other => return Err(problem(format!("unknown word {other:?}"))),
            }
        }
        close(open.take(), &mut items)?;
        Ok(Self { items })
    }

    /// The items that come with the framework.
    pub fn built_in() -> Self {
        // The text is a constant checked by a test, so it always reads.
        Self::parse(BUILT_IN_ITEMS).unwrap_or_default()
    }

    /// Lays another catalogue over this one: its items are added, and
    /// replace any here with the same identifier.
    pub fn extend(&mut self, other: Catalogue) {
        self.items.extend(other.items);
    }

    /// The item with this identifier.
    pub fn get(&self, id: &str) -> Option<&Item> {
        self.items.get(id)
    }

    /// Every item, in order of identifier.
    pub fn items(&self) -> impl Iterator<Item = &Item> {
        self.items.values()
    }

    /// How many items are defined.
    pub fn len(&self) -> usize {
        self.items.len()
    }

    /// True when no item is defined.
    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    /// The items a kind of shop sells, in order of identifier.
    pub fn sold_by<'a>(&'a self, shop_kind: &'a str) -> impl Iterator<Item = &'a Item> {
        self.items
            .values()
            .filter(move |item| item.sold_by.iter().any(|kind| kind == shop_kind))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_built_in_items_read_and_cover_every_gear() {
        let catalogue = Catalogue::parse(BUILT_IN_ITEMS).unwrap();
        assert_eq!(catalogue.len(), 18);
        for gear in GearKind::ALL {
            assert!(
                catalogue
                    .items()
                    .any(|item| item.effect == Effect::Gear(gear)),
                "nothing gives {gear:?}"
            );
        }
        let water = catalogue.get("water").unwrap();
        assert_eq!(water.price_cents, 200);
        assert_eq!(
            water.effect,
            Effect::Eat {
                health: 0.0,
                stamina_s: 20.0
            }
        );
        assert!(catalogue.sold_by("cafe").any(|item| item.id == "coffee"));
        assert!(!catalogue.sold_by("cafe").any(|item| item.id == "jetpack"));
        assert_eq!(Catalogue::built_in(), catalogue);
    }

    #[test]
    fn mistakes_are_reported_with_their_line() {
        for (text, line, word) in [
            ("name Thing", 1, "before any item"),
            ("item Bad Id", 1, "identifier"),
            ("item a\nname A\nmass 1", 1, "no price"),
            ("item a\nname A\nmass heavy\nprice 1", 3, "mass"),
            (
                "item a\nname A\nmass 1\nprice 1\neffect gear wings",
                5,
                "gear",
            ),
            (
                "item a\nname A\nmass 1\nprice 1\neffect eat 2 0",
                5,
                "0 to 1",
            ),
            (
                "item a\nname A\nmass 1\nprice 1\ncolour red",
                5,
                "unknown word",
            ),
            (
                "item a\nname A\nmass 1\nprice 1\nitem a\nname B\nmass 1\nprice 1",
                5,
                "twice",
            ),
        ] {
            let error = Catalogue::parse(text).unwrap_err();
            assert_eq!(error.line, line, "{text:?}: {error}");
            assert!(error.reason.contains(word), "{text:?}: {error}");
        }
    }

    #[test]
    fn a_later_catalogue_adds_and_replaces() {
        let mut catalogue = Catalogue::built_in();
        let more =
            Catalogue::parse("item water\nname Spring water\nmass 0.5\nprice 3\n\nitem kite\nname Kite\nmass 0.4\nprice 25\nsold-by sport")
                .unwrap();
        catalogue.extend(more);
        assert_eq!(catalogue.len(), 19);
        assert_eq!(catalogue.get("water").unwrap().name, "Spring water");
        assert!(catalogue.get("kite").is_some());
    }
}
