//! Mods that build on other mods: models they borrow, and what they change of them.
//!
//! What is changed is done in the text of the other mod, before anybody is told of it. So
//! players are sent ordinary lines, every limit holds for what comes out, and nobody needs to
//! know that there was a change.

use crate::files::FileKind;
use crate::parse::{Mod, ModError};
use crate::things::{MOST_THINGS_BYTES, ThingsReader};
use crate::words::id;
use ow_rules::RuleSet;
use std::collections::BTreeSet;
use std::fmt;

/// The most mods one mod changes.
pub(crate) const MOST_CHANGES: usize = 8;

/// A model that a mod takes from another one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Borrow {
    /// The mod it is from.
    pub of: String,
    /// What the model is called, there and here.
    pub model: String,
}

/// What can be told apart by a name in the lines of a mod.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Named {
    /// A model.
    Model,
    /// A place.
    Place,
    /// Somebody who stands about.
    Person,
    /// A character to play as.
    Character,
    /// An item.
    Item,
    /// A rule.
    Rule,
}

impl Named {
    const ALL: [Self; 6] = [
        Self::Model,
        Self::Place,
        Self::Person,
        Self::Character,
        Self::Item,
        Self::Rule,
    ];

    /// The word for it in a mod.
    pub fn word(self) -> &'static str {
        match self {
            Self::Model => "model",
            Self::Place => "place",
            Self::Person => "person",
            Self::Character => "character",
            Self::Item => "item",
            Self::Rule => "rule",
        }
    }

    fn from_word(word: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|it| it.word() == word)
    }
}

impl fmt::Display for Named {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.word())
    }
}

/// What a mod changes of another one.
#[derive(Debug, Clone, PartialEq)]
pub struct Change {
    /// The mod it changes.
    pub of: String,
    /// The line its block begins on, counted from 1.
    line: usize,
    /// What it puts in place of what is there, or beside it.
    puts: Vec<Entry>,
    /// What it takes away, with the line that says so.
    takes: Vec<(usize, Named, String)>,
}

/// The kinds of things in the lines of a mod, in the order they have to come.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Kind {
    File,
    Model,
    Character,
    Place,
    Use,
    Sound,
    Person,
    Says,
    Map,
}

/// A line, and its number in the mod that changes another, if it comes from there.
type Line = (String, Option<usize>);

/// One thing that the lines of a mod say, in one line or several.
#[derive(Debug, Clone, PartialEq)]
struct Entry {
    kind: Kind,
    name: String,
    lines: Vec<Line>,
}

impl Entry {
    /// The files its lines name.
    fn files(&self) -> impl Iterator<Item = &str> {
        self.lines.iter().filter_map(|(line, _)| {
            let mut words = line.split_whitespace();
            let word = words.next()?;
            let skips = match (self.kind, word) {
                (Kind::Model, "mesh" | "picture") => 0,
                (Kind::Sound | Kind::Character, _) => 1,
                _ => return None,
            };
            words.nth(skips)
        })
    }
}

/// Takes the lines of models and places apart. An error has the place of its line, from 0.
fn entries<'a>(lines: impl Iterator<Item = (&'a str, Option<usize>)>) -> Vec<Entry> {
    let mut entries: Vec<Entry> = Vec::new();
    // The word that ends the block it is in.
    let mut inside: Option<&str> = None;
    for (line, from) in lines {
        let mut words = line.split_whitespace();
        let (word, name) = (words.next().unwrap_or_default(), words.next());
        let line = (line.to_owned(), from);
        if let (Some(ends), Some(entry)) = (inside, entries.last_mut()) {
            entry.lines.push(line);
            if word == "end" && name == Some(ends) {
                inside = None;
            }
            continue;
        }
        let kind = match word {
            "file" => Kind::File,
            "model" => Kind::Model,
            "character" => Kind::Character,
            "place" => Kind::Place,
            "use" => Kind::Use,
            "sound" => Kind::Sound,
            "person" => Kind::Person,
            "says" => Kind::Says,
            _ => Kind::Map,
        };
        inside = match word {
            "model" => Some("model"),
            "building" => Some("building"),
            _ => None,
        };
        entries.push(Entry {
            kind,
            name: name.unwrap_or_default().to_owned(),
            lines: vec![line],
        });
    }
    entries
}

fn entries_of(text: &str) -> Vec<Entry> {
    entries(text.lines().map(|line| (line, None)))
}

impl Change {
    /// Reads the lines of a `change` block that begins on `line`. An error has the number of
    /// its line within the block, from 1, or 0 for the whole.
    pub(crate) fn parse(of: &str, line: usize, lines: &[&str]) -> Result<Self, (usize, String)> {
        let of = id(Some(of), "the name of the mod it changes").map_err(|why| (0, why))?;
        let mut kept = Vec::new();
        let mut takes = Vec::new();
        for (index, raw) in lines.iter().enumerate() {
            let number = index + 1;
            let trimmed = raw.trim();
            if trimmed.is_empty() || trimmed.starts_with('#') {
                continue;
            }
            let Some(rest) = trimmed.strip_prefix("without ") else {
                kept.push((trimmed, Some(line + number)));
                continue;
            };
            let words: Vec<&str> = rest.split_whitespace().collect();
            let [word, name] = words[..] else {
                return Err((number, "a without line is: without KIND NAME".to_owned()));
            };
            let named = Named::from_word(word).ok_or_else(|| {
                let all = Named::ALL.map(Named::word).join(", ");
                (
                    number,
                    format!("what is taken away is one of {all}, not {word:?}"),
                )
            })?;
            takes.push((line + number, named, name.to_owned()));
        }
        let puts = entries(kept.into_iter());
        for entry in &puts {
            let first = entry.lines.first();
            let (text, from) = first.cloned().unwrap_or_default();
            let number = from.map_or(0, |from| from - line);
            if matches!(entry.kind, Kind::File | Kind::Map) {
                return Err((
                    number,
                    format!(
                        "a change has model, place, use, sound, person, says, character and \
                         without lines, not {text:?}"
                    ),
                ));
            }
            if entry.kind == Kind::Model && entry.lines.last().is_none_or(|it| !is_end(&it.0)) {
                let why = format!("the model {:?} does not end with \"end model\"", entry.name);
                return Err((number, why));
            }
            id(Some(&entry.name), "a name").map_err(|why| (number, why))?;
        }
        if puts.is_empty() && takes.is_empty() {
            return Err((0, format!("it says nothing about what to change of {of}")));
        }
        Ok(Self {
            of,
            line,
            puts,
            takes,
        })
    }

    /// What it puts or takes away by name, for telling whether two mods do so with the same.
    pub fn touches(&self) -> BTreeSet<(Named, &str)> {
        let put = self.puts.iter().filter_map(|entry| {
            let named = match entry.kind {
                Kind::Model => Named::Model,
                Kind::Character => Named::Character,
                Kind::Place | Kind::Use | Kind::Sound => Named::Place,
                Kind::Person | Kind::Says => Named::Person,
                Kind::File | Kind::Map => return None,
            };
            Some((named, entry.name.as_str()))
        });
        let taken = self
            .takes
            .iter()
            .map(|(_, named, name)| (*named, name.as_str()));
        put.chain(taken).collect()
    }
}

fn is_end(line: &str) -> bool {
    line.split_whitespace().eq(["end", "model"])
}

/// Brings into `it` those files of `from` that `wanted` names and `it` has not.
fn bring_files(
    it: &mut Mod,
    entries: &mut Vec<Entry>,
    from: &Mod,
    wanted: &BTreeSet<String>,
) -> Result<(), String> {
    for name in wanted {
        let Some(note) = from.things.files.iter().find(|note| note.name == *name) else {
            continue;
        };
        let bytes = from.files.get(name);
        if it.things.files.iter().any(|had| had.name == *name) {
            if it.files.get(name) == bytes {
                continue;
            }
            return Err(format!(
                "{} and {} each bring a file called {name}, and they are not the same",
                it.id, from.id
            ));
        }
        let Some(bytes) = bytes else {
            return Err(format!("the file {name} of {} is not here", from.id));
        };
        let line = match note.kind {
            FileKind::Sound if !note.words.is_empty() => format!("file {name} {}", note.words),
            _ => format!("file {name}"),
        };
        entries.push(Entry {
            kind: Kind::File,
            name: name.clone(),
            lines: vec![(line, None)],
        });
        it.files.insert(name.clone(), bytes.clone());
    }
    Ok(())
}

/// Has `it` say what `entries` do, or says what is wrong with that: on which line of the mod
/// they come from, if it is one of its lines.
fn put_back(it: &mut Mod, mut entries: Vec<Entry>) -> Result<(), ModError> {
    entries.sort_by_key(|entry| entry.kind);
    let mut reader = ThingsReader::default();
    let mut text = String::new();
    for (line, from) in entries.iter().flat_map(|entry| &entry.lines) {
        let at = |reason| ModError {
            line: from.unwrap_or_default(),
            reason,
        };
        if !reader.takes(line).map_err(at)? {
            return Err(at(format!("not a line of a model or a place: {line:?}")));
        }
        text.push_str(line);
        text.push('\n');
    }
    if text.len() > MOST_THINGS_BYTES {
        return Err(ModError::whole(format!(
            "models and places of {} then take more than {MOST_THINGS_BYTES} bytes",
            it.id
        )));
    }
    it.things = reader.finish()?;
    it.things_text = text;
    Ok(())
}

/// Gives `it` the models it borrows from those of `placed`.
pub(crate) fn lend(it: &mut Mod, placed: &[Mod]) -> Result<(), ModError> {
    if it.borrows.is_empty() {
        return Ok(());
    }
    let mut here = entries_of(&it.things_text);
    for borrow in it.borrows.clone() {
        let none = || {
            ModError::whole(format!(
                "it borrows the model {} of {}, which has none of that name",
                borrow.model, borrow.of
            ))
        };
        let from = placed.iter().find(|other| other.id == borrow.of);
        let from = from.ok_or_else(none)?;
        let model = entries_of(&from.things_text)
            .into_iter()
            .find(|entry| entry.kind == Kind::Model && entry.name == borrow.model)
            .ok_or_else(none)?;
        let wanted = model.files().map(str::to_owned).collect();
        bring_files(it, &mut here, from, &wanted).map_err(ModError::whole)?;
        here.push(model);
        // So that the next one finds the files of this one.
        put_back(it, here.clone())?;
    }
    it.is_laid = true;
    Ok(())
}

/// Takes what has a name out of a mod. Gives false if it was not there.
fn take(it: &mut Mod, entries: &mut Vec<Entry>, named: Named, name: &str) -> bool {
    let (kind, more): (Kind, &[Kind]) = match named {
        Named::Item => return it.items.remove(name),
        Named::Rule => {
            let mut rules = RuleSet::new();
            let is_there = it.rules.get(name).is_some();
            for (had, value) in it.rules.iter().filter(|(had, _)| *had != name) {
                // It was a rule before.
                let _ = rules.set(had, value);
            }
            it.rules = rules;
            return is_there;
        }
        Named::Model => (Kind::Model, &[]),
        Named::Character => (Kind::Character, &[]),
        Named::Place => (Kind::Place, &[Kind::Use, Kind::Sound]),
        Named::Person => (Kind::Person, &[Kind::Says]),
    };
    let is_there = entries
        .iter()
        .any(|entry| entry.kind == kind && entry.name == name);
    entries
        .retain(|entry| entry.name != name || !(entry.kind == kind || more.contains(&entry.kind)));
    is_there
}

impl Change {
    /// Makes the change that the mod `by` asks for to `it`. An error is about a line of `by`.
    pub(crate) fn make(&self, it: &mut Mod, by: &Mod) -> Result<(), ModError> {
        let mut here = entries_of(&it.things_text);
        for (line, named, name) in &self.takes {
            if !take(it, &mut here, *named, name) {
                return Err(ModError {
                    line: *line,
                    reason: format!("{} has no {named} called {name:?}", self.of),
                });
            }
        }
        let wanted = self.puts.iter().flat_map(Entry::files);
        let wanted: BTreeSet<String> = wanted.map(str::to_owned).collect();
        bring_files(it, &mut here, by, &wanted).map_err(|reason| ModError {
            line: self.line,
            reason,
        })?;
        // Of sounds and of what somebody says there are several. The first takes the place of
        // all there were.
        let mut begun: BTreeSet<(Kind, &str)> = BTreeSet::new();
        for entry in &self.puts {
            let is_it = |had: &Entry| had.kind == entry.kind && had.name == entry.name;
            let has_several = matches!(entry.kind, Kind::Sound | Kind::Says);
            if has_several {
                if begun.insert((entry.kind, &entry.name)) {
                    here.retain(|had| !is_it(had));
                }
                here.push(entry.clone());
            } else if let Some(had) = here.iter_mut().find(|had| is_it(had)) {
                *had = entry.clone();
            } else {
                here.push(entry.clone());
            }
        }
        put_back(it, here).map_err(|error| ModError {
            line: if error.line == 0 {
                self.line
            } else {
                error.line
            },
            reason: error.reason,
        })?;
        it.is_laid = true;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use crate::{Mod, arrange, conflicts};

    const PLAZA: &str = "\
mod plaza
title Plaza
version 1.2
for 1
rules
traffic.density 0.5
end rules
items
item board
name Board
mass 2
price 30
end items
file ramp.glb
model ramp
mesh ramp.glb 0 0 0 1
solid box 0 0 0 1 1 1
end model
model stand
piece box 0 0 0 1 1 1 1 0 0
end model
place first ramp 34 -118 0
place stand stand 34.1 -118 0
use stand 3 borrow a board
person rosa 34 -118 0
says rosa Hello.
says rosa Hello again.
without tree 34 -118
";

    fn glb(byte: u8) -> std::sync::Arc<[u8]> {
        [b'g', b'l', b'T', b'F', byte].into()
    }

    fn plaza() -> Mod {
        let mut it = Mod::parse(PLAZA).unwrap();
        it.bring([("ramp.glb".to_owned(), glb(1))].into()).unwrap();
        it
    }

    fn more(text: &str) -> Mod {
        Mod::parse(&format!(
            "mod more\ntitle More\nversion 1\nfor 1\nneeds plaza 1\n{text}"
        ))
        .unwrap()
    }

    #[test]
    fn a_mod_changes_what_another_has() {
        let it = more(
            "change plaza\nmodel stand\npiece box 0 0 0 2 2 2 0 0 1\nend model\n\
             place first ramp 34.5 -118 90\nplace third bench 34 -118 0\n\
             use stand 4 buy a board\nsays rosa Good evening.\nwithout item board\n\
             without rule traffic.density\nend change\n",
        );
        let (mods, problems) = arrange(vec![it.clone(), plaza()]);
        assert!(problems.is_empty(), "{problems:?}");
        let changed = &mods[0];
        assert_eq!((changed.id.as_str(), mods.len()), ("plaza", 2));
        assert_eq!(changed.things.models["stand"].pieces[0].size.x, 2.0);
        let names: Vec<&str> = (changed.things.places.iter())
            .map(|place| place.name.as_str())
            .collect();
        assert_eq!(names, ["first", "stand", "third"]);
        assert_eq!(changed.things.places[0].at_deg.0, 34.5);
        let offer = changed.things.places[1].offer.as_ref().unwrap();
        assert_eq!(offer.words, "buy a board");
        assert_eq!(changed.things.people[0].says, ["Good evening."]);
        assert!(changed.items.is_empty() && changed.rules.is_empty());
        assert_eq!(changed.things.map.taken.len(), 1);
        // Players are sent the changed lines. The text stays what its maker wrote.
        let sent = crate::Things::parse(&changed.things_text).unwrap();
        assert_eq!(sent, changed.things);
        assert_eq!(changed.text, PLAZA);
        // Laid out a second time it comes to the same.
        assert_eq!(arrange(mods.clone()).0, mods);
    }

    #[test]
    fn a_place_goes_with_all_that_belongs_to_it() {
        let it = more("change plaza\nwithout place stand\nwithout person rosa\nend change\n");
        let (mods, problems) = arrange(vec![plaza(), it]);
        assert!(problems.is_empty(), "{problems:?}");
        assert_eq!(mods[0].things.places.len(), 1);
        assert!(mods[0].things.people.is_empty());
    }

    #[test]
    fn a_model_is_borrowed_with_its_files() {
        let it = more(
            "borrow plaza ramp\nplace mine ramp 35 -118 0\nplace big ramp 35 -117 0 sized 2\n",
        );
        assert_eq!(it.things.places.len(), 2);
        let (mods, problems) = arrange(vec![plaza(), it]);
        assert!(problems.is_empty(), "{problems:?}");
        let it = &mods[1];
        assert_eq!(it.things.models["ramp"].skins.len(), 1);
        assert_eq!(it.things.models["ramp*2"].pieces[0].size.x, 2.0);
        assert!(it.has_files() && it.files["ramp.glb"] == glb(1));
        assert_eq!(arrange(mods.clone()).0, mods);

        let (mods, problems) = arrange(vec![plaza(), more("borrow plaza rail\n")]);
        assert_eq!(mods.len(), 1);
        assert!(problems[0].contains("none of that name"), "{problems:?}");
    }

    #[test]
    fn a_change_that_does_not_fit_leaves_the_mod_out_and_the_other_as_it_was() {
        for (text, line, why) in [
            ("without place shed", 7, "no place called"),
            ("place first shed 34 -118 0", 6, "no model is called"),
            (
                "model stand\npiece box 0 0 0 1 1 1 1 0 9\nend model",
                8,
                "colour",
            ),
            ("without model stand", 6, "\"stand\""),
            ("says tom Hello.", 7, "nobody"),
        ] {
            let it = more(&format!("change plaza\n{text}\nend change\n"));
            let (mods, problems) = arrange(vec![plaza(), it]);
            assert_eq!(mods, [plaza()], "{text:?}");
            let told = format!("more is left out: line {line}:");
            assert!(
                problems[0].contains(&told) && problems[0].contains(why),
                "{text:?}: {problems:?}"
            );
        }
    }

    #[test]
    fn a_change_brings_its_own_files_unless_the_name_is_taken() {
        let text = "file lamp.glb\nchange plaza\nmodel stand\nmesh lamp.glb 0 0 0 1\n\
                    end model\nend change\n";
        let mut it = more(text);
        it.bring([("lamp.glb".to_owned(), glb(2))].into()).unwrap();
        let (mods, problems) = arrange(vec![plaza(), it]);
        assert!(problems.is_empty(), "{problems:?}");
        assert!(mods[0].has_files() && mods[0].files.len() == 2);

        let mut it = more(&text.replace("lamp", "ramp"));
        it.bring([("ramp.glb".to_owned(), glb(2))].into()).unwrap();
        let (mods, problems) = arrange(vec![plaza(), it]);
        assert_eq!(mods.len(), 1);
        assert!(problems[0].contains("not the same"), "{problems:?}");
    }

    #[test]
    fn two_mods_that_change_the_same_are_named() {
        let by = |id: &str, after: &str| {
            let text = format!(
                "mod {id}\ntitle T\nversion 1\nfor 1\nneeds plaza\n{after}\
                 change plaza\nplace first ramp 34 -118 0\nend change\n"
            );
            Mod::parse(&text).unwrap()
        };
        let (mods, _) = arrange(vec![plaza(), by("a", ""), by("b", "")]);
        let found = conflicts(&mods);
        assert_eq!(
            found,
            ["a, b all set the place first of plaza; b has its way"]
        );
        // One that says it comes after the other means to have its way.
        let (mods, _) = arrange(vec![by("b", "after a\n"), plaza(), by("a", "")]);
        assert_eq!(mods[2].id, "b");
        assert!(conflicts(&mods).is_empty());
    }

    #[test]
    fn mistakes_in_a_change_name_their_line() {
        let head = "mod a\ntitle A\nversion 1\nfor 1\nneeds plaza\n";
        for (text, line, why) in [
            ("change plaza\nend change", 6, "says nothing"),
            ("change plaza\nfile a.png\nend change", 7, "a change has"),
            ("change plaza\nwithout sky blue\nend change", 7, "one of"),
            ("change plaza\nwithout place\nend change", 7, "KIND NAME"),
            ("change plaza\nmodel a\nend change", 7, "does not end"),
            ("change plaza\nplace A b\nend change", 7, "lower-case"),
            (
                "change other\nplace a b 1 2 3\nend change",
                6,
                "needs other",
            ),
            ("borrow other ramp", 6, "needs other"),
        ] {
            let error = Mod::parse(&format!("{head}{text}\n")).unwrap_err();
            assert_eq!(error.line, line, "{text:?}: {error}");
            assert!(error.reason.contains(why), "{text:?}: {error}");
        }
    }
}
