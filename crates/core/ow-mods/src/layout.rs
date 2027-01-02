//! A place as somebody lays it out: what they put down, moved and took away again.
//!
//! What comes out is an ordinary mod of `place`, `person` and `says` lines and those that change
//! the map, and such a mod
//! goes back into a layout, whoever wrote it.

use crate::kit::kit_model;
use crate::map::{self, MOST_ADDED, MOST_MAP_BYTES, MOST_TAKEN};
use crate::parse::{INTERFACE_VERSION, LONGEST_TITLE, Mod, ModError, Version, fit_to_show};
use crate::things::{
    Does, LONGEST_LINE, MOST_LINES, MOST_PEOPLE, MOST_PLACES, MOST_STANDING, Model, RAISED_M, SIZED,
};
use crate::words::shown;
use ow_built::{Added, Changes, GeoPoint, MapThing, Taken, TakenKind};
use std::collections::BTreeMap;
use std::fmt::Write;

/// How many steps can be taken back.
const MOST_STEPS: usize = 100;
/// To how many decimals a place is written, in degrees: about a millimetre.
const PLACE_DIGITS: i32 = 8;
/// To how many decimals an angle, a height, a size and a colour are.
const ANGLE_DIGITS: i32 = 1;
const HEIGHT_DIGITS: i32 = 2;
const SHARE_DIGITS: i32 = 3;

fn rounded(value: f64, digits: i32) -> f64 {
    let by = 10_f64.powi(digits);
    // Without the sign that zero has from below.
    (value * by).round() / by + 0.0
}

/// A place in degrees as it is written down.
pub fn rounded_deg((north, east): (f64, f64)) -> (f64, f64) {
    (rounded(north, PLACE_DIGITS), rounded(east, PLACE_DIGITS))
}

/// What is put down.
#[derive(Debug, Clone, PartialEq)]
pub enum Content {
    /// A model: one of the kit or of the layout's own, by its name.
    Thing(String),
    /// Somebody.
    Person {
        /// What they are called: lower-case letters, digits and hyphens.
        name: String,
        /// What they do.
        does: Does,
        /// The number their looks follow from.
        looks: u32,
        /// What they say.
        says: Vec<String>,
    },
    /// Nothing: here something of the map is taken away.
    Without(TakenKind),
    /// Something like what the map has: a building, a tree, a light or a thing of the street.
    Map {
        /// What it is.
        thing: MapThing,
        /// How high its foot is, in metres above the ellipsoid. It is not raised besides.
        base_m: f64,
    },
}

impl Content {
    /// Whether it is about the map and not made of models or people.
    pub fn is_of_map(&self) -> bool {
        matches!(self, Self::Without(_) | Self::Map { .. })
    }
}

/// Something that is put down somewhere.
#[derive(Debug, Clone, PartialEq)]
pub struct Put {
    /// What it is.
    pub content: Content,
    /// Where: degrees north and degrees east.
    pub at_deg: (f64, f64),
    /// The compass direction its front looks, in degrees.
    pub facing_deg: f64,
    /// How far over the ground its foot is, in metres.
    pub raised_m: f64,
    /// How many times its size it is. People have the size they have.
    pub sized: f64,
    /// The colour, as linear red, green and blue, it has in place of its main one.
    pub color: Option<[f32; 3]>,
}

impl Put {
    /// The same as it is written down, within what a mod may say.
    fn tidied(mut self) -> Self {
        self.at_deg = rounded_deg(self.at_deg);
        self.facing_deg = rounded(self.facing_deg.rem_euclid(360.0), ANGLE_DIGITS) % 360.0;
        self.raised_m = rounded(self.raised_m.clamp(RAISED_M.0, RAISED_M.1), HEIGHT_DIGITS);
        self.sized = rounded(self.sized.clamp(SIZED.0, SIZED.1), SHARE_DIGITS);
        let share = |value: f32| rounded(value.clamp(0.0, 1.0).into(), SHARE_DIGITS) as f32;
        self.color = self.color.map(|color| color.map(share));
        if let Content::Person { .. } = self.content {
            (self.sized, self.color) = (1.0, None);
        }
        if self.content.is_of_map() {
            (self.raised_m, self.sized, self.color) = (0.0, 1.0, None);
        }
        self.content = match self.content {
            Content::Without(kind) => {
                self.facing_deg = 0.0;
                Content::Without(kind)
            }
            Content::Map { thing, base_m } => Content::Map {
                thing: map::tidied(thing),
                base_m: map::tidy_base_m(base_m),
            },
            other => other,
        };
        self
    }

    /// Writes its lines if it is about the map.
    fn write_of_map(&self, text: &mut String) {
        match &self.content {
            Content::Without(kind) => map::write_taken(text, *kind, self.at_deg),
            Content::Map { thing, base_m } => {
                let (north, east) = self.at_deg;
                let at = format!("{north} {east} {}", self.facing_deg);
                map::write_added(text, thing, &at, *base_m);
            }
            Content::Thing(_) | Content::Person { .. } => {}
        }
    }
}

/// Why something was not put down, or a mod is no place to lay out.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LayoutError {
    /// There are as many things as there may be.
    ManyThings,
    /// There are as many people as there may be.
    ManyPeople,
    /// All of it together has more pieces than may stand.
    ManyPieces,
    /// It changes as much of the map as it may.
    ManyChanges,
    /// It names a model there is none of.
    NoModel,
    /// The mod holds something that is not laid out: rules, items, a script, files, things to
    /// use or other mods it needs.
    HoldsMore,
}

impl LayoutError {
    /// It in words for the player.
    pub fn words(self) -> &'static str {
        match self {
            Self::ManyThings => "The place has as many things as it can have",
            Self::ManyPeople => "The place has as many people as it can have",
            Self::ManyPieces => "The place would be too much to draw: take something away first",
            Self::ManyChanges => "The place changes as much of the map as it can",
            Self::NoModel => "There is no such thing to put down",
            Self::HoldsMore => "That mod holds more than a place: start the game with it instead",
        }
    }
}

/// A place that somebody lays out.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Layout {
    /// What players see it called.
    pub title: String,
    /// Who made it.
    pub by: String,
    version: Version,
    puts: Vec<Put>,
    /// Its own models, as it came with them, and their lines.
    models: BTreeMap<String, Model>,
    models_text: String,
    undone: Vec<Vec<Put>>,
    done: Vec<Vec<Put>>,
}

/// The name a mod of this title is known by: its letters and digits, and for a title with
/// others a number that tells it from its like.
fn id_of(title: &str) -> String {
    let mut id = String::new();
    for letter in title.trim().chars() {
        if id.len() >= 24 {
            break;
        }
        if letter.is_ascii_alphanumeric() {
            id.push(letter.to_ascii_lowercase());
        } else if !id.is_empty() && !id.ends_with('-') {
            id.push('-');
        }
    }
    let id = id.trim_end_matches('-');
    if title.is_ascii() && title.trim().len() <= 24 && !id.is_empty() {
        return id.to_owned();
    }
    let number = title.bytes().fold(0x811c_9dc5_u32, |digest, byte| {
        (digest ^ u32::from(byte)).wrapping_mul(0x0100_0193)
    });
    let id = if id.is_empty() { "place" } else { id };
    format!("{id}-{number:08x}")
}

/// Words that can be shown on a line of a mod, with what cannot left out.
fn cleaned(words: &str, most: usize) -> Option<String> {
    let whole = words.trim().chars().filter(|letter| {
        // One letter at a time is seen or is not.
        *letter == ' ' || shown(&letter.to_string(), "", 1).is_ok()
    });
    let words: String = whole.take(most).collect();
    shown(&words, "", most).ok()
}

impl Layout {
    /// A place with nothing in it yet.
    pub fn new(title: &str, by: &str) -> Self {
        Self {
            title: title.to_owned(),
            by: by.to_owned(),
            version: Version(1, 0, 0),
            ..Self::default()
        }
    }

    /// The place that a mod holds.
    pub fn of(it: &Mod) -> Result<Self, LayoutError> {
        if !it.is_only_a_place() {
            return Err(LayoutError::HoldsMore);
        }
        let mut models_text = String::new();
        let mut inside = false;
        for line in it.things_text.lines() {
            inside |= line.starts_with("model ");
            if inside {
                models_text.push_str(line);
                models_text.push('\n');
            }
            inside &= !line.starts_with("end");
        }
        let own = it.things.places.iter().filter_map(|place| {
            let model = it.things.models.get(&place.word)?;
            Some((place.word.clone(), model.clone()))
        });
        let defined = it.things.models.iter();
        let defined = defined.map(|(name, model)| (name.clone(), model.clone()));
        let models = own
            .chain(defined)
            .filter(|(name, _)| {
                let begins = format!("model {name}");
                models_text.lines().any(|line| line == begins)
            })
            .collect();
        let things = it.things.places.iter().map(|place| Put {
            content: Content::Thing(place.word.clone()),
            at_deg: place.at_deg,
            facing_deg: place.facing_deg,
            raised_m: place.raised_m,
            sized: place.sized,
            color: place.color,
        });
        let people = it.things.people.iter().map(|person| Put {
            content: Content::Person {
                name: person.name.clone(),
                does: person.does,
                looks: person.looks,
                says: person.says.clone(),
            },
            at_deg: person.at_deg,
            facing_deg: person.facing_deg,
            raised_m: person.raised_m,
            sized: 1.0,
            color: None,
        });
        let of_map = |content: Content, at: GeoPoint, facing_deg: f64| Put {
            content,
            at_deg: (at.latitude_deg, at.longitude_deg),
            facing_deg,
            raised_m: 0.0,
            sized: 1.0,
            color: None,
        };
        let taken = it.things.map.taken.iter();
        let taken = taken.map(|taken| of_map(Content::Without(taken.kind), taken.at, 0.0));
        let added = it.things.map.added.iter().map(|added| {
            let content = Content::Map {
                thing: added.thing.clone(),
                base_m: added.base_m,
            };
            of_map(content, added.at, added.facing_rad.to_degrees())
        });
        Ok(Self {
            title: it.title.clone(),
            by: it.by.clone(),
            version: it.version,
            puts: (taken.chain(added).chain(things).chain(people))
                .map(Put::tidied)
                .collect(),
            models,
            models_text,
            ..Self::default()
        })
    }

    /// The name its mod is known by.
    pub fn id(&self) -> String {
        id_of(&self.title)
    }

    /// Everything that is put down, in the order it was.
    pub fn puts(&self) -> &[Put] {
        &self.puts
    }

    /// The names of the models it came with.
    pub fn own_models(&self) -> impl Iterator<Item = &str> {
        self.models.keys().map(String::as_str)
    }

    /// The model of a name, as it was made.
    pub fn model(&self, word: &str) -> Option<&Model> {
        self.models.get(word).or_else(|| kit_model(word))
    }

    /// Whether a name is that of a model of the kit here, and not one it came with.
    pub fn is_of_kit(&self, word: &str) -> bool {
        !self.models.contains_key(word) && kit_model(word).is_some()
    }

    /// A name for somebody new that nobody here has: `wanted`, or that and a number.
    pub fn free_name(&self, wanted: &str) -> String {
        let wanted: String = (wanted.chars())
            .map(|letter| letter.to_ascii_lowercase())
            .filter(char::is_ascii_alphanumeric)
            .take(20)
            .collect();
        let wanted = if wanted.is_empty() {
            "somebody".to_owned()
        } else {
            wanted
        };
        let is_free = |name: &str| {
            !(self.puts.iter())
                .any(|put| matches!(&put.content, Content::Person { name: had, .. } if had == name))
        };
        let numbered = (2..=MOST_PEOPLE + 1).map(|number| format!("{wanted}-{number}"));
        std::iter::once(wanted.clone())
            .chain(numbered)
            .find(|name| is_free(name))
            .unwrap_or(wanted)
    }

    /// Whether all of this can be in one place.
    fn fits(&self, puts: &[Put]) -> Result<(), LayoutError> {
        let (mut things, mut people, mut pieces) = (0, 0, 0);
        let (mut taken, mut added, mut of_map) = (0, 0, String::new());
        for put in puts {
            match &put.content {
                Content::Thing(word) => {
                    things += 1;
                    pieces += self.model(word).ok_or(LayoutError::NoModel)?.weight();
                }
                Content::Person { .. } => people += 1,
                Content::Without(_) => taken += 1,
                Content::Map { .. } => added += 1,
            }
            put.write_of_map(&mut of_map);
        }
        if taken > MOST_TAKEN || added > MOST_ADDED || of_map.len() > MOST_MAP_BYTES {
            return Err(LayoutError::ManyChanges);
        }
        if things > MOST_PLACES {
            return Err(LayoutError::ManyThings);
        }
        if people > MOST_PEOPLE {
            return Err(LayoutError::ManyPeople);
        }
        if pieces > MOST_STANDING {
            return Err(LayoutError::ManyPieces);
        }
        Ok(())
    }

    /// Has it hold this in place of what it holds, in a way that can be taken back.
    fn turn_to(&mut self, puts: Vec<Put>) -> Result<(), LayoutError> {
        self.fits(&puts)?;
        if puts != self.puts {
            self.done.push(std::mem::replace(&mut self.puts, puts));
            if self.done.len() > MOST_STEPS {
                self.done.remove(0);
            }
            self.undone.clear();
        }
        Ok(())
    }

    /// Puts something down.
    pub fn add(&mut self, put: Put) -> Result<(), LayoutError> {
        self.add_all([put])
    }

    /// Puts several things down in one step.
    pub fn add_all(&mut self, more: impl IntoIterator<Item = Put>) -> Result<(), LayoutError> {
        let mut puts = self.puts.clone();
        puts.extend(more.into_iter().map(Put::tidied));
        self.turn_to(puts)
    }

    /// What it changes of the map.
    pub fn changes(&self) -> Changes {
        let mut changes = Changes::default();
        for put in &self.puts {
            let at = GeoPoint::new(put.at_deg.1, put.at_deg.0);
            match &put.content {
                Content::Without(kind) => changes.taken.push(Taken { kind: *kind, at }),
                Content::Map { thing, base_m } => changes.added.push(Added {
                    thing: thing.clone(),
                    at,
                    base_m: *base_m,
                    facing_rad: put.facing_deg.to_radians(),
                }),
                Content::Thing(_) | Content::Person { .. } => {}
            }
        }
        changes
    }

    /// Has the thing of a number be another, or the same elsewhere. A number that nothing has
    /// changes nothing.
    pub fn replace(&mut self, number: usize, put: Put) -> Result<(), LayoutError> {
        let mut puts = self.puts.clone();
        if let Some(had) = puts.get_mut(number) {
            *had = put.tidied();
        }
        self.turn_to(puts)
    }

    /// Takes the thing of a number away.
    pub fn take_away(&mut self, number: usize) {
        if number < self.puts.len() {
            let mut puts = self.puts.clone();
            puts.remove(number);
            // Less always fits.
            let _ = self.turn_to(puts);
        }
    }

    /// Takes everything away that `is_gone` says so of, in one step.
    pub fn take_away_all(&mut self, is_gone: impl Fn(&Put) -> bool) {
        let left = self.puts.iter().filter(|put| !is_gone(put)).cloned();
        // Less always fits.
        let _ = self.turn_to(left.collect());
    }

    /// Has somebody say this in place of what they said. A line that is empty or cannot be
    /// shown is left out.
    pub fn have_say(&mut self, number: usize, lines: &[String]) {
        let mut puts = self.puts.clone();
        if let Some(Put {
            content: Content::Person { says, .. },
            ..
        }) = puts.get_mut(number)
        {
            *says = lines
                .iter()
                .filter_map(|line| cleaned(line, LONGEST_LINE))
                .take(MOST_LINES)
                .collect();
            // As much as before fits.
            let _ = self.turn_to(puts);
        }
    }

    /// Takes the last step back. Returns whether there was one.
    pub fn undo(&mut self) -> bool {
        let Some(before) = self.done.pop() else {
            return false;
        };
        self.undone.push(std::mem::replace(&mut self.puts, before));
        true
    }

    /// Takes the step again that was taken back last. Returns whether there was one.
    pub fn redo(&mut self) -> bool {
        let Some(after) = self.undone.pop() else {
            return false;
        };
        self.done.push(std::mem::replace(&mut self.puts, after));
        true
    }

    /// The same place without the thing of a number, as others see it while that is in
    /// somebody's hands.
    pub fn without(&self, number: Option<usize>) -> Self {
        let mut other = Self {
            done: Vec::new(),
            undone: Vec::new(),
            ..self.clone()
        };
        if let Some(number) = number.filter(|number| *number < other.puts.len()) {
            other.puts.remove(number);
        }
        other
    }

    /// The place as the text of a mod.
    pub fn to_text(&self) -> String {
        let title = cleaned(&self.title, LONGEST_TITLE).unwrap_or_else(|| "A place".to_owned());
        let mut text = format!("mod {}\ntitle {title}\n", id_of(&title));
        // Writing to a string cannot fail.
        if let Some(by) = cleaned(&self.by, LONGEST_TITLE) {
            let _ = writeln!(text, "by {by}");
        }
        let _ = writeln!(text, "version {}\nfor {INTERFACE_VERSION}", self.version);
        text.push_str(&self.models_text);
        let mut numbers: BTreeMap<&str, usize> = BTreeMap::new();
        for put in &self.puts {
            let (north, east) = put.at_deg;
            let mut tail = format!("{north} {east} {}", put.facing_deg);
            if put.raised_m != 0.0 {
                let _ = write!(tail, " raised {}", put.raised_m);
            }
            put.write_of_map(&mut text);
            match &put.content {
                Content::Without(_) | Content::Map { .. } => {}
                Content::Thing(word) => {
                    if put.sized != 1.0 {
                        let _ = write!(tail, " sized {}", put.sized);
                    }
                    if let Some([red, green, blue]) = put.color {
                        let _ = write!(tail, " coloured {red} {green} {blue}");
                    }
                    let number = numbers.entry(word).or_default();
                    *number += 1;
                    // A model's name may be as long as the name of a place.
                    let short: String = word.chars().take(32).collect();
                    let _ = writeln!(text, "place {short}-{number} {word} {tail}");
                }
                Content::Person {
                    name,
                    does,
                    looks,
                    says,
                } => {
                    let _ = writeln!(text, "person {name} {tail} looks {looks} {}", does.word());
                    for line in says {
                        let _ = writeln!(text, "says {name} {line}");
                    }
                }
            }
        }
        text
    }

    /// The place as a mod, or why it is none.
    pub fn to_mod(&self) -> Result<Mod, ModError> {
        Mod::parse(&self.to_text())
    }

    /// Whether a title can be given to a place.
    pub fn takes_title(title: &str) -> bool {
        cleaned(title, LONGEST_TITLE).is_some_and(|it| fit_to_show("a", &it))
    }
}

impl Mod {
    /// Whether it holds nothing but models, places and people, all of which can be put up
    /// while a world runs and are nothing to be wary of.
    pub fn is_only_a_place(&self) -> bool {
        self.script.is_empty()
            && self.rules.is_empty()
            && self.items.is_empty()
            && self.needs.is_empty()
            && self.after.is_empty()
            && self.events.is_empty()
            && self.missions.is_empty()
            && self.panels.is_empty()
            && self.may.is_empty()
            && self.things.files.is_empty()
            && self.things.characters.is_empty()
            && self.things.sounds.is_empty()
            && self.things.places.iter().all(|it| it.offer.is_none())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_built::TreeSpecies;

    fn thing(word: &str, east: f64) -> Put {
        Put {
            content: Content::Thing(word.to_owned()),
            at_deg: (34.010_123_456_789, east),
            facing_deg: -90.04,
            raised_m: 0.004,
            sized: 1.0,
            color: None,
        }
    }

    fn rosa(layout: &Layout) -> Put {
        Put {
            content: Content::Person {
                name: layout.free_name("Rosa"),
                does: Does::Sits,
                looks: 12,
                says: vec!["Hello, you.".to_owned()],
            },
            ..thing("", -118.0)
        }
    }

    fn park() -> Layout {
        let mut layout = Layout::new("My park", "Ann");
        layout.add(thing("bench", -118.1)).unwrap();
        let big = Put {
            sized: 2.0,
            color: Some([0.1, 0.2, 0.333_33]),
            raised_m: 1.25,
            ..thing("bench", -118.2)
        };
        layout.add(big).unwrap();
        layout.add(rosa(&layout)).unwrap();
        layout.add(rosa(&layout)).unwrap();
        layout
    }

    #[test]
    fn a_place_goes_into_a_mod_and_comes_back() {
        let layout = park();
        let it = layout.to_mod().unwrap();
        assert_eq!((it.id.as_str(), it.by.as_str()), ("my-park", "Ann"));
        assert_eq!(it.things.places.len(), 2);
        assert_eq!(it.things.places[0].facing_deg, 270.0);
        assert_eq!(it.things.people[1].name, "rosa-2");
        let back = Layout::of(&it).unwrap();
        assert_eq!(back.puts(), layout.puts());
        assert_eq!(back.to_text(), layout.to_text());
    }

    #[test]
    fn what_is_changed_of_the_map_goes_into_the_mod_too() {
        let mut layout = park();
        let oak = TreeSpecies::ALL[3];
        let tree = |east: f64| Put {
            content: Content::Map {
                thing: MapThing::Tree {
                    species: oak,
                    height_m: 9.123,
                    crown_m: 3.0,
                },
                base_m: -3.004,
            },
            raised_m: 4.0,
            ..thing("", east)
        };
        let away = |kind: TakenKind| Put {
            content: Content::Without(kind),
            ..thing("", -118.3)
        };
        // Moving is taking away and putting down, in one step.
        let moved = [away(TakenKind::Tree), tree(-118.4)];
        layout.add_all(moved).unwrap();
        assert_eq!(layout.puts().len(), 6);
        let changes = layout.changes();
        assert_eq!((changes.taken.len(), changes.added.len()), (1, 1));
        assert_eq!(changes.added[0].base_m, -3.0);
        let it = layout.to_mod().unwrap();
        assert!(it.is_only_a_place());
        assert_eq!(it.things.map, changes);
        let back = Layout::of(&it).unwrap();
        assert_eq!(back.changes(), changes);
        assert_eq!(back.puts().len(), 6);
        layout.undo();
        assert!(layout.changes().is_empty());

        for _ in 0..MOST_TAKEN {
            layout.add(away(TakenKind::Building)).unwrap();
        }
        let full = Err(LayoutError::ManyChanges);
        assert_eq!(layout.add(away(TakenKind::Building)), full);
        for _ in 0..MOST_ADDED {
            layout.add(tree(-118.0)).unwrap();
        }
        assert_eq!(layout.add(tree(-118.0)), full);
        assert!(layout.to_mod().is_ok());
    }

    #[test]
    fn a_mod_somebody_wrote_keeps_its_own_models() {
        let text = "mod a\ntitle A\nversion 2.1\nfor 1\nmodel hut\nmade-of wood\n\
                    piece box 0 1 0 1 2 1 0 0 0\nend model\nmodel spare\n\
                    piece box 0 1 0 1 2 1 0 0 0\nend model\nplace one hut 34 -118 0 sized 2\n";
        let mut layout = Layout::of(&Mod::parse(text).unwrap()).unwrap();
        assert_eq!(layout.own_models().collect::<Vec<_>>(), ["hut", "spare"]);
        layout.add(thing("spare", -118.0)).unwrap();
        let it = layout.to_mod().unwrap();
        assert_eq!((it.things.places.len(), it.version), (2, Version(2, 1, 0)));
        for more in [
            "script\nfn start() {}\nend script",
            "use one 3 look",
            "rules\na 1\nend rules",
            "file a.png",
            "needs b",
            "may players",
        ] {
            let it = Mod::parse(&format!("{text}{more}\n")).unwrap();
            assert_eq!(Layout::of(&it), Err(LayoutError::HoldsMore), "{more}");
        }
    }

    #[test]
    fn steps_are_taken_back_and_taken_again() {
        let mut layout = park();
        let whole = layout.puts().to_vec();
        layout.take_away(0);
        layout.replace(0, thing("table", -118.0)).unwrap();
        assert!(layout.undo() && layout.undo());
        assert_eq!(layout.puts(), whole);
        assert!(layout.redo());
        assert_eq!(layout.puts().len(), 3);
        layout.take_away(0);
        assert!(!layout.redo(), "what was taken back is past");
        layout.take_away(9);
        while layout.undo() {}
        assert!(layout.puts().is_empty());
    }

    #[test]
    fn nothing_grows_past_what_a_mod_may_hold() {
        let mut layout = Layout::new("Full", "");
        for number in 0..MOST_PLACES {
            layout.add(thing("block", number as f64 * 1e-4)).unwrap();
        }
        assert_eq!(
            layout.add(thing("block", 1.0)),
            Err(LayoutError::ManyThings)
        );
        layout.take_away(0);
        assert_eq!(layout.add(thing("ufo", 1.0)), Err(LayoutError::NoModel));
        for _ in 0..MOST_PEOPLE {
            layout.add(rosa(&layout)).unwrap();
        }
        assert_eq!(layout.add(rosa(&layout)), Err(LayoutError::ManyPeople));
        assert!(layout.to_mod().is_ok());
        let far = Put {
            sized: 900.0,
            raised_m: f64::MAX,
            ..thing("block", -118.0)
        };
        let far = far.tidied();
        assert_eq!((far.sized, far.raised_m), (SIZED.1, RAISED_M.1));
    }

    #[test]
    fn words_that_would_break_a_line_are_cleaned() {
        let mut layout = park();
        layout.title = "  Café\n\u{202e}script ".to_owned();
        layout.have_say(
            2,
            &["One\nmod b".to_owned(), "\u{7}".to_owned(), "x".repeat(300)],
        );
        let it = layout.to_mod().unwrap();
        assert_eq!(it.title, "Caféscript");
        assert!(it.id.starts_with("caf"));
        let says = &it.things.people[0].says;
        assert_eq!((says.len(), says[0].as_str()), (2, "Onemod b"));
        assert_eq!(says[1].len(), LONGEST_LINE);
        assert!(Layout::takes_title("مكاني") && !Layout::takes_title(" \n"));
        layout.title = "مكاني".to_owned();
        assert!(layout.to_mod().unwrap().id.starts_with("place-"));
    }
}
