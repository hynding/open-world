//! Reading a mod from text.

use crate::change::{Borrow, Change, MOST_CHANGES};
use crate::event::{Event, MOST_EVENTS, MOST_PANELS, Panel};
use crate::files::{Files, check};
use crate::mission;
use crate::permission::Permission;
use crate::things::{MOST_MODELS, MOST_THINGS_BYTES, Things, ThingsReader};
use crate::words::{ends, id, shown};
use ow_inventory::Catalogue;
use ow_rules::{RuleError, RuleSet};
use ow_scenario::Scenario;
use std::collections::BTreeSet;
use std::fmt;

/// The version of what mods are written against: the file format, and the
/// functions a script may call. It goes up when an old mod would no longer
/// work as it did.
pub const INTERFACE_VERSION: u32 = 1;
/// The most text in one mod, in bytes.
pub const MOST_BYTES: usize = 256 * 1024;
/// The longest script, in bytes.
pub const LONGEST_SCRIPT: usize = 64 * 1024;

/// The most rules one mod sets.
const MOST_RULES: usize = 256;
/// The most mods one mod needs, comes after or does not go with, each.
const MOST_NEEDS: usize = 16;
/// The longest title or name of an author, in characters.
pub const LONGEST_TITLE: usize = 48;
/// The longest line about a mod, in characters.
const LONGEST_ABOUT: usize = 200;

/// Why a mod was refused.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModError {
    /// The line the problem is on, counted from 1; 0 for the whole text.
    pub line: usize,
    /// What is wrong.
    pub reason: String,
}

impl ModError {
    pub(crate) fn whole(reason: String) -> Self {
        Self { line: 0, reason }
    }
}

impl fmt::Display for ModError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.line {
            0 => f.write_str(&self.reason),
            line => write!(f, "line {line}: {}", self.reason),
        }
    }
}

impl std::error::Error for ModError {}

/// The version of a mod: later ones compare greater.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Default)]
pub struct Version(pub u16, pub u16, pub u16);

impl Version {
    /// Reads `1`, `1.2` or `1.2.3`.
    pub fn parse(text: &str) -> Option<Self> {
        let mut numbers = [0; 3];
        let mut words = text.split('.');
        for (index, number) in numbers.iter_mut().enumerate() {
            match words.next() {
                Some(word) if word.bytes().all(|byte| byte.is_ascii_digit()) => {
                    *number = word.parse().ok()?;
                }
                None if index > 0 => {}
                _ => return None,
            }
        }
        let [major, minor, patch] = numbers;
        words.next().is_none().then_some(Self(major, minor, patch))
    }
}

impl fmt::Display for Version {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}.{}.{}", self.0, self.1, self.2)
    }
}

/// Another mod that one is built on.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Need {
    /// Its identifier.
    pub id: String,
    /// The oldest version of it that will do.
    pub least: Version,
}

/// A mod.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Mod {
    /// The identifier: lower-case letters, digits and hyphens.
    pub id: String,
    /// The name shown to players.
    pub title: String,
    /// Which version it is.
    pub version: Version,
    /// Who made it, as they say.
    pub by: String,
    /// What it is, in a line.
    pub about: String,
    /// The mods that have to be there too.
    pub needs: Vec<Need>,
    /// The mods it is laid down after where they are there.
    pub after: Vec<String>,
    /// The mods it cannot be together with.
    pub not_with: Vec<String>,
    /// The models it takes from mods it needs.
    pub borrows: Vec<Borrow>,
    /// What it changes of mods it needs or comes after.
    pub changes: Vec<Change>,
    /// The happenings it defines.
    pub events: Vec<Event>,
    /// The panels its script shows.
    pub panels: Vec<Panel>,
    /// The missions its people offer. One with the name of one the world has stands in its
    /// place.
    pub missions: Vec<Scenario>,
    /// What its script and its missions may change.
    pub may: BTreeSet<Permission>,
    /// The rules it asks for. [`crate::allowed_rules`] says which of them it
    /// may have.
    pub rules: RuleSet,
    /// The items it adds, or has in place of others.
    pub items: Catalogue,
    /// Its models and where they stand.
    pub things: Things,
    /// The lines `things` was read from.
    pub things_text: String,
    /// Its script, or nothing.
    pub script: String,
    /// The whole text it was read from.
    pub text: String,
    /// The contents of the files it brings. A mod read from text has none
    /// until [`Mod::bring`] gives it them.
    pub files: Files,
    /// Whether other mods have had a part in `things`, `items`, `rules` or `files` since it
    /// was read.
    pub(crate) is_laid: bool,
}

/// The lines between a word and its `end` line.
struct Block<'a> {
    name: &'static str,
    /// What follows the word.
    of: &'a str,
    /// The line it begins on, counted from 1.
    line: usize,
    lines: Vec<&'a str>,
}

/// Puts a value where there is none yet.
fn once<T>(slot: &mut Option<T>, value: T, word: &str) -> Result<(), String> {
    match slot.replace(value) {
        Some(_) => Err(format!("{word:?} is there twice")),
        None => Ok(()),
    }
}

/// Whether an identifier and a title are such as a mod may have. For names that come from somewhere else than a mod's own
/// text, such as from a server.
pub fn fit_to_show(id: &str, title: &str) -> bool {
    crate::words::is_id(id) && shown(title, "the title", LONGEST_TITLE).is_ok_and(|it| it == title)
}

impl Mod {
    /// Reads a mod from text. See the crate's own description for how one
    /// looks.
    pub fn parse(text: &str) -> Result<Self, ModError> {
        if text.len() > MOST_BYTES {
            return Err(ModError::whole(format!(
                "a mod is at most {MOST_BYTES} bytes, and this is {}",
                text.len()
            )));
        }
        let mut read = Mod {
            text: text.to_owned(),
            ..Mod::default()
        };
        let mut things = ThingsReader::default();
        let (mut name, mut title, mut version, mut made_for) = (None, None, None, None);
        let (mut by, mut about, mut script) = (None, None, None);
        let (mut rules, mut items) = (None, None);
        // The line of each event, and the mods that have to be told of, with the line that says
        // so and whether they have to be there.
        let mut event_lines = Vec::new();
        let mut mission_lines = Vec::new();
        let mut relies_on: Vec<(usize, String, bool)> = Vec::new();
        let mut open: Option<Block<'_>> = None;
        for (index, raw) in text.lines().enumerate() {
            let number = index + 1;
            let at = |reason| ModError {
                line: number,
                reason,
            };
            let line = raw.trim();
            if let Some(block) = &mut open {
                let ended = line
                    .strip_prefix("end ")
                    .is_some_and(|name| name.trim() == block.name);
                if !ended {
                    block.lines.push(raw);
                    continue;
                }
                let block_line = block.line;
                // An error in a block counts its lines from the block's own.
                let within = |line, reason| ModError {
                    line: if line == 0 {
                        block_line
                    } else {
                        block_line + line
                    },
                    reason,
                };
                let inside = block.lines.join("\n");
                match block.name {
                    "rules" => {
                        let read = RuleSet::parse(&inside).map_err(|error| match error {
                            RuleError::BadLine { line, .. } => {
                                within(line, "a rule is a name and a number".to_owned())
                            }
                            other => within(0, other.to_string()),
                        })?;
                        if read.len() > MOST_RULES {
                            return Err(within(
                                0,
                                format!("a mod sets at most {MOST_RULES} rules"),
                            ));
                        }
                        once(&mut rules, read, "rules").map_err(at)?;
                    }
                    "items" => {
                        let read = Catalogue::parse(&inside)
                            .map_err(|error| within(error.line, error.reason))?;
                        crate::items::check(&read).map_err(|why| within(0, why))?;
                        once(&mut items, read, "items").map_err(at)?;
                    }
                    "change" => {
                        if read.changes.len() >= MOST_CHANGES {
                            let why = format!("a mod changes at most {MOST_CHANGES} others");
                            return Err(within(0, why));
                        }
                        let change = Change::parse(block.of, block_line, &block.lines)
                            .map_err(|(line, why)| within(line, why))?;
                        if read.changes.iter().any(|had| had.of == change.of) {
                            let why = format!("there are two changes of {}", change.of);
                            return Err(within(0, why));
                        }
                        relies_on.push((block_line, change.of.clone(), false));
                        read.changes.push(change);
                    }
                    "event" => {
                        let event = Event::parse(block.of, &block.lines)
                            .map_err(|(line, why)| within(line, why))?;
                        if read.events.iter().any(|had| had.name == event.name) {
                            let why = format!("there are two events called {:?}", event.name);
                            return Err(within(0, why));
                        }
                        if read.events.len() >= MOST_EVENTS {
                            let why = format!("a mod has at most {MOST_EVENTS} events");
                            return Err(within(0, why));
                        }
                        event_lines.push(block_line);
                        read.events.push(event);
                    }
                    "panel" => {
                        let panel = Panel::parse(block.of, &block.lines)
                            .map_err(|(line, why)| within(line, why))?;
                        if read.panels.iter().any(|had| had.name == panel.name) {
                            let why = format!("there are two panels called {:?}", panel.name);
                            return Err(within(0, why));
                        }
                        if read.panels.len() >= MOST_PANELS {
                            let why = format!("a mod has at most {MOST_PANELS} panels");
                            return Err(within(0, why));
                        }
                        read.panels.push(panel);
                    }
                    "mission" => {
                        let mission = mission::parse(block.of, &inside)
                            .map_err(|(line, why)| within(line, why))?;
                        mission::add(&mut read.missions, mission).map_err(|why| within(0, why))?;
                        mission_lines.push(block_line);
                    }
                    _ => {
                        if inside.len() > LONGEST_SCRIPT {
                            return Err(within(
                                0,
                                format!("a script is at most {LONGEST_SCRIPT} bytes"),
                            ));
                        }
                        once(&mut script, inside, "script").map_err(at)?;
                    }
                }
                open = None;
                continue;
            }
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            if things.takes(line).map_err(at)? {
                read.things_text.push_str(line);
                read.things_text.push('\n');
                if read.things_text.len() > MOST_THINGS_BYTES {
                    return Err(at(format!(
                        "models and places take more than {MOST_THINGS_BYTES} bytes"
                    )));
                }
                continue;
            }
            let (word, rest) = line.split_once(char::is_whitespace).unwrap_or((line, ""));
            let rest = rest.trim();
            let block = |name| Block {
                name,
                of: rest,
                line: number,
                lines: Vec::new(),
            };
            match word {
                "mod" => {
                    let id = id(Some(rest), "a mod's name").map_err(at)?;
                    once(&mut name, id, word).map_err(at)?;
                }
                "title" => {
                    let words = shown(rest, "the title", LONGEST_TITLE).map_err(at)?;
                    once(&mut title, words, word).map_err(at)?;
                }
                "by" => {
                    let words = shown(rest, "who made it", LONGEST_TITLE).map_err(at)?;
                    once(&mut by, words, word).map_err(at)?;
                }
                "about" => {
                    let words = shown(rest, "what it is", LONGEST_ABOUT).map_err(at)?;
                    once(&mut about, words, word).map_err(at)?;
                }
                "version" => {
                    let read = Version::parse(rest)
                        .ok_or_else(|| at(format!("a version looks like 1.2, not {rest:?}")))?;
                    once(&mut version, read, word).map_err(at)?;
                }
                "for" => {
                    let wanted: u32 = rest
                        .parse()
                        .map_err(|_| at(format!("\"for\" takes a whole number, not {rest:?}")))?;
                    if wanted != INTERFACE_VERSION {
                        return Err(at(format!(
                            "this mod is made for version {wanted} of what mods can use, and \
                             this world has version {INTERFACE_VERSION}"
                        )));
                    }
                    once(&mut made_for, wanted, word).map_err(at)?;
                }
                "needs" => {
                    let mut words = rest.split_whitespace();
                    let id = id(words.next(), "the name of the mod it needs").map_err(at)?;
                    let least = match words.next() {
                        None => Version::default(),
                        Some(word) => Version::parse(word)
                            .ok_or_else(|| at(format!("a version looks like 1.2, not {word:?}")))?,
                    };
                    ends(words).map_err(at)?;
                    if read.needs.len() >= MOST_NEEDS {
                        return Err(at(format!("a mod needs at most {MOST_NEEDS} others")));
                    }
                    read.needs.push(Need { id, least });
                }
                "after" | "not-with" => {
                    let id = id(Some(rest), "the name of the other mod").map_err(at)?;
                    let others = if word == "after" {
                        &mut read.after
                    } else {
                        &mut read.not_with
                    };
                    if others.len() >= MOST_NEEDS {
                        return Err(at(format!("a mod has at most {MOST_NEEDS} {word} lines")));
                    }
                    others.push(id);
                }
                "borrow" => {
                    let mut words = rest.split_whitespace();
                    let of = id(words.next(), "the mod it is from").map_err(at)?;
                    let model = id(words.next(), "the model's name").map_err(at)?;
                    ends(words).map_err(at)?;
                    if read.borrows.iter().any(|had| had.model == model) {
                        return Err(at(format!("two models called {model:?} are borrowed")));
                    }
                    if read.borrows.len() >= MOST_MODELS {
                        return Err(at(format!("a mod borrows at most {MOST_MODELS} models")));
                    }
                    relies_on.push((number, of.clone(), true));
                    things.borrows(&model);
                    read.borrows.push(Borrow { of, model });
                }
                "may" => {
                    for word in rest.split_whitespace() {
                        let permission = Permission::from_word(word).ok_or_else(|| {
                            let words = Permission::ALL.map(Permission::word).join(", ");
                            at(format!("a mod may ask for {words}, not {word:?}"))
                        })?;
                        read.may.insert(permission);
                    }
                }
                "rules" if rest.is_empty() => open = Some(block("rules")),
                "items" if rest.is_empty() => open = Some(block("items")),
                "script" if rest.is_empty() => open = Some(block("script")),
                "change" => open = Some(block("change")),
                "event" => open = Some(block("event")),
                "panel" => open = Some(block("panel")),
                "mission" => open = Some(block("mission")),
                _ => return Err(at(format!("unknown line {line:?}"))),
            }
        }
        if let Some(block) = open {
            return Err(ModError {
                line: block.line,
                reason: format!("{} does not end with \"end {}\"", block.name, block.name),
            });
        }
        let missing = |what: &str| ModError::whole(format!("the mod has no {what} line"));
        read.id = name.ok_or_else(|| missing("mod"))?;
        read.title = title.ok_or_else(|| missing("title"))?;
        read.version = version.ok_or_else(|| missing("version"))?;
        made_for.ok_or_else(|| missing("for"))?;
        read.by = by.unwrap_or_default();
        read.about = about.unwrap_or_default();
        read.rules = rules.unwrap_or_default();
        read.items = items.unwrap_or_default();
        read.script = script.unwrap_or_default();
        read.things = things.finish()?;
        for (line, of, has_to_be) in relies_on {
            let is_needed = read.needs.iter().any(|need| need.id == of);
            if is_needed || (!has_to_be && read.after.contains(&of)) {
                continue;
            }
            let or_after = if has_to_be {
                String::new()
            } else {
                format!(", or \"after {of}\" to go without where it is not there")
            };
            return Err(ModError {
                line,
                reason: format!("for this it has to say \"needs {of}\"{or_after}"),
            });
        }
        for (mission, line) in read.missions.iter().zip(mission_lines) {
            mission::check(mission, &read.may).map_err(|reason| ModError { line, reason })?;
        }
        for (event, line) in read.events.iter().zip(event_lines) {
            let place = event.near.as_ref().map(|(place, _)| place);
            let places = &read.things.places;
            if let Some(place) = place.filter(|name| places.iter().all(|it| it.name != **name)) {
                return Err(ModError {
                    line,
                    reason: format!(
                        "the event {:?} is near {place:?}, and no place is called that",
                        event.name
                    ),
                });
            }
        }
        Ok(read)
    }

    /// Gives it the files it names, all of them and no other, or says what is
    /// wrong with them. What is in each is not looked at further than its
    /// first bytes.
    pub fn bring(&mut self, files: Files) -> Result<(), ModError> {
        check(&self.things, &files).map_err(ModError::whole)?;
        self.files = files;
        Ok(())
    }

    /// How much its files take together, in bytes.
    pub fn file_bytes(&self) -> usize {
        self.files.values().map(|bytes| bytes.len()).sum()
    }

    /// Whether the files it names have been given to it.
    pub fn has_files(&self) -> bool {
        (self.things.files.iter()).all(|note| self.files.contains_key(&note.name))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const HEAD: &str = "mod a\ntitle A thing\nversion 1.2\nfor 1\n";

    #[test]
    fn a_mod_with_everything_in_it_reads() {
        let text = "\
# A stand on the beach.
mod kite-stand
title Kite stand
by Somebody
about Kites for nothing.
version 1.4.2
for 1
needs beach-pack 2
may players weather

rules
traffic.density 0.5 # quiet
end rules

items
item kite
name Kite
mass 0.4
price 25
end items

model stand
piece box 0 0.5 0 2 1 1 0.8 0.3 0.2
end model
place stand stand 34.0101 -118.4965 230
use stand 3 take a kite

script
fn used(place) {
    // end model
    give(\"kite\");
}
end script
";
        let read = Mod::parse(text).unwrap();
        assert_eq!(read.version, Version(1, 4, 2));
        assert_eq!(read.needs[0].least, Version(2, 0, 0));
        assert_eq!(read.may.len(), 2);
        assert_eq!(read.rules.get("traffic.density"), Some(0.5));
        assert!(read.items.get("kite").is_some());
        assert!(read.script.contains("    give(\"kite\");"));
        assert_eq!(Things::parse(&read.things_text).unwrap(), read.things);
        assert_eq!(Mod::parse(&read.text).unwrap(), read);
    }

    #[test]
    fn mistakes_name_their_line_in_the_file() {
        for (more, line, word) in [
            ("smell loud", 5, "unknown line"),
            ("title B", 5, "twice"),
            ("rules\na 1\nb\nend rules", 7, "name and a number"),
            ("items\nitem a\nname A\nmass x\nend items", 8, "mass"),
            (
                "items\nitem a\nname A\nmass 1e6\nprice 1\nend items",
                5,
                "mass",
            ),
            ("script\nfn a() {}", 5, "does not end"),
            ("may everything", 5, "everything"),
            ("model m\npiece box 1", 6, "metres"),
            ("needs a 1.x", 5, "version"),
        ] {
            let error = Mod::parse(&format!("{HEAD}{more}")).unwrap_err();
            assert_eq!(error.line, line, "{more:?}: {error}");
            assert!(error.reason.contains(word), "{more:?}: {error}");
        }
    }

    #[test]
    fn a_mod_says_what_it_is_and_what_it_is_for() {
        for missing in ["mod", "title", "version", "for"] {
            let text: String = HEAD
                .lines()
                .filter(|line| !line.starts_with(missing))
                .map(|line| format!("{line}\n"))
                .collect();
            let error = Mod::parse(&text).unwrap_err();
            assert!(error.reason.contains(missing), "{error}");
        }
        let newer = HEAD.replace("for 1", "for 2");
        assert!(Mod::parse(&newer).unwrap_err().reason.contains("version 2"));
    }

    #[test]
    fn versions_read_and_compare() {
        assert_eq!(Version::parse("3"), Some(Version(3, 0, 0)));
        assert!(Version::parse("1.10") > Version::parse("1.9.9"));
        for bad in ["", "1.", ".1", "1.2.3.4", "+1", "1.a", "70000"] {
            assert_eq!(Version::parse(bad), None, "{bad:?}");
        }
    }

    #[test]
    fn rubbish_and_floods_are_refused_and_never_stop_the_reader() {
        assert!(Mod::parse(&"a".repeat(MOST_BYTES + 1)).is_err());
        let long = format!(
            "{HEAD}script\n{}\nend script",
            "a".repeat(LONGEST_SCRIPT + 1)
        );
        assert!(Mod::parse(&long).unwrap_err().reason.contains("script"));
        // A whole mod cut off anywhere, and with any one byte changed.
        let whole =
            format!("{HEAD}model m\npiece box 0 0 0 1 1 1 1 1 1\nend model\nplace p m 1 2 3");
        for cut in 0..whole.len() {
            let _ = Mod::parse(&whole[..cut]);
            let mut other = whole.clone().into_bytes();
            other[cut] = b'9';
            let _ = Mod::parse(&String::from_utf8(other).unwrap());
        }
    }
}
