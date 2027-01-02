//! Several mods together.

use crate::change::lend;
use crate::{MOST_MOD_FILE_BYTES, MOST_STANDING, MOST_WORLD_FILE_BYTES, Mod, ModError};
use std::collections::BTreeMap;

/// The most mods in one world. What they have to draw then fits in one
/// message to a player who joins.
pub const MOST_MODS: usize = 12;

/// Puts mods in the order they are laid over the world: each after those it
/// needs or says it comes after, and otherwise as they were given. Each has then what it
/// borrows, and has made its changes to the others. One that cannot be used is left
/// out, and the second list says why.
pub fn arrange(mods: Vec<Mod>) -> (Vec<Mod>, Vec<String>) {
    let mut problems = Vec::new();
    let mut waiting: Vec<Mod> = Vec::new();
    for it in mods.into_iter().map(as_written) {
        if !it.has_files() {
            problems.push(format!("{} is left out: its files are not here", it.id));
        } else if waiting.iter().any(|other| other.id == it.id) {
            problems.push(format!(
                "{} is left out: there is another mod with that name",
                it.id
            ));
        } else if waiting.len() >= MOST_MODS {
            problems.push(format!(
                "{} is left out: a world has at most {MOST_MODS} mods",
                it.id
            ));
        } else {
            waiting.push(it);
        }
    }
    let mut placed: Vec<Mod> = Vec::new();
    while let Some(next) = next_of(&waiting, &placed) {
        let it = waiting.remove(next);
        let id = it.id.clone();
        match with(&placed, it) {
            Ok(mods) => placed = mods,
            Err(why) => problems.push(format!("{id} is left out: {why}")),
        }
    }
    for it in waiting {
        let why = unmet(&it, &placed).unwrap_or_default();
        problems.push(format!("{} is left out: it needs {why}", it.id));
    }
    (placed, problems)
}

/// A mod as it was before others had a part in it.
fn as_written(it: Mod) -> Mod {
    if !it.is_laid {
        return it;
    }
    // It was read from this text before.
    let Ok(mut again) = Mod::parse(&it.text) else {
        return it;
    };
    again.files = it.files;
    let notes = &again.things.files;
    again
        .files
        .retain(|name, _| notes.iter().any(|note| note.name == *name));
    again
}

/// Which of those that wait comes next: the first that has all it needs. One that comes after
/// another waits for that, unless they wait for each other.
fn next_of(waiting: &[Mod], placed: &[Mod]) -> Option<usize> {
    let can = |it: &Mod| unmet(it, placed).is_none();
    let waits = |it: &Mod| {
        let mut others = waiting.iter().filter(|other| other.id != it.id);
        others.any(|other| it.after.contains(&other.id) && can_come(other, waiting, placed))
    };
    let first = waiting.iter().position(|it| can(it) && !waits(it));
    first.or_else(|| waiting.iter().position(can))
}

/// Whether all that a mod needs is there or waits.
fn can_come(it: &Mod, waiting: &[Mod], placed: &[Mod]) -> bool {
    it.needs.iter().all(|need| {
        let mut all = waiting.iter().chain(placed);
        all.any(|other| other.id == need.id && other.version >= need.least)
    })
}

/// The mods that are there with one more, and with what it changes of them.
fn with(placed: &[Mod], mut it: Mod) -> Result<Vec<Mod>, String> {
    let is_against = |one: &Mod, other: &Mod| one.not_with.contains(&other.id);
    let other = (placed.iter()).find(|other| is_against(&it, other) || is_against(other, &it));
    if let Some(other) = other {
        return Err(format!("it does not go with {}", other.id));
    }
    let why = |error: ModError| error.to_string();
    lend(&mut it, placed).map_err(why)?;
    let mut mods = placed.to_vec();
    for change in &it.changes {
        // One that it only comes after need not be there.
        if let Some(other) = mods.iter_mut().find(|other| other.id == change.of) {
            change.make(other, &it).map_err(why)?;
        }
    }
    mods.push(it);
    if mods.iter().map(|it| it.things.standing()).sum::<usize>() > MOST_STANDING {
        return Err(format!(
            "with it more than {MOST_STANDING} pieces would stand in the world"
        ));
    }
    if mods.iter().map(Mod::file_bytes).sum::<usize>() > MOST_WORLD_FILE_BYTES {
        return Err(format!(
            "with it the files of the mods take more than {MOST_WORLD_FILE_BYTES} bytes"
        ));
    }
    if mods.iter().any(|it| it.file_bytes() > MOST_MOD_FILE_BYTES) {
        return Err(format!(
            "the files of one mod would take more than {MOST_MOD_FILE_BYTES} bytes"
        ));
    }
    Ok(mods)
}

/// The first thing a mod needs that is not there yet.
fn unmet(it: &Mod, placed: &[Mod]) -> Option<String> {
    it.needs.iter().find_map(|need| {
        let found = placed.iter().find(|other| other.id == need.id);
        match found {
            Some(other) if other.version >= need.least => None,
            Some(other) => Some(format!(
                "{} {} or later, and {} is here",
                need.id, need.least, other.version
            )),
            None => Some(format!("{}, which cannot be used or is not here", need.id)),
        }
    })
}

/// What more than one of these mods sets or changes, in words. The later of them has
/// its way, so whoever chose the mods can put them in another order. Nothing is said where
/// the last is made to come after the others: it means to have its way.
pub fn conflicts(mods: &[Mod]) -> Vec<String> {
    let mut by: BTreeMap<String, Vec<&Mod>> = BTreeMap::new();
    for it in mods {
        let rules = it.rules.iter().map(|(name, _)| format!("the rule {name}"));
        let items = it.items.items().map(|item| format!("the item {}", item.id));
        let changed = it.changes.iter().flat_map(|change| {
            let touched = change.touches().into_iter();
            touched.map(|(named, name)| format!("the {named} {name} of {}", change.of))
        });
        for what in rules.chain(items).chain(changed) {
            by.entry(what).or_default().push(it);
        }
    }
    by.into_iter()
        .filter_map(|(what, who)| {
            let (last, others) = who.split_last()?;
            let knows = |other: &&Mod| {
                last.after.contains(&other.id) || last.needs.iter().any(|need| need.id == other.id)
            };
            if others.iter().all(knows) {
                return None;
            }
            let all: Vec<&str> = who.iter().map(|it| it.id.as_str()).collect();
            Some(format!(
                "{} all set {what}; {} has its way",
                all.join(", "),
                last.id
            ))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn a_mod(id: &str, more: &str) -> Mod {
        Mod::parse(&format!("mod {id}\ntitle T\nversion 1.2\nfor 1\n{more}")).unwrap()
    }

    fn ids(mods: &[Mod]) -> Vec<&str> {
        mods.iter().map(|it| it.id.as_str()).collect()
    }

    #[test]
    fn a_mod_comes_after_those_it_needs() {
        let (placed, problems) = arrange(vec![
            a_mod("c", "needs b"),
            a_mod("b", "needs a 1.1.9"),
            a_mod("z", ""),
            a_mod("a", ""),
        ]);
        assert_eq!(ids(&placed), ["z", "a", "b", "c"]);
        assert!(problems.is_empty());
    }

    #[test]
    fn what_cannot_be_used_is_left_out_with_a_reason() {
        let (placed, problems) = arrange(vec![
            a_mod("a", ""),
            a_mod("a", ""),
            a_mod("b", "needs a 2"),
            a_mod("c", "needs b"),
            a_mod("d", "needs e"),
            a_mod("e", "needs d"),
        ]);
        assert_eq!(ids(&placed), ["a"]);
        assert_eq!(problems.len(), 5, "{problems:?}");
        assert!(problems[1].contains("a 2.0.0 or later"), "{problems:?}");
        let many = (0..MOST_MODS + 3).map(|number| a_mod(&format!("m{number}"), ""));
        let (placed, problems) = arrange(many.collect());
        assert_eq!((placed.len(), problems.len()), (MOST_MODS, 3));
    }

    #[test]
    fn a_mod_comes_after_others_where_they_are_there() {
        let (placed, problems) = arrange(vec![
            a_mod("a", "after c\nafter nobody"),
            a_mod("b", "after a"),
            a_mod("c", ""),
        ]);
        assert_eq!(ids(&placed), ["c", "a", "b"]);
        assert!(problems.is_empty());
        // Two that wait for each other stay as they were given, and one that cannot come is
        // not waited for.
        let (placed, problems) = arrange(vec![
            a_mod("a", "after b\nafter d"),
            a_mod("b", "after a"),
            a_mod("d", "needs e"),
        ]);
        assert_eq!(ids(&placed), ["a", "b"]);
        assert_eq!(problems.len(), 1, "{problems:?}");
    }

    #[test]
    fn mods_that_do_not_go_together_are_not_put_together() {
        for (a, b) in [("not-with b", ""), ("", "not-with a")] {
            let (placed, problems) = arrange(vec![a_mod("a", a), a_mod("b", b)]);
            assert_eq!(ids(&placed), ["a"]);
            assert_eq!(problems, ["b is left out: it does not go with a"]);
        }
    }

    #[test]
    fn mods_together_put_up_no_more_than_one_may() {
        let mut full = "model a\n".to_owned();
        full.push_str(&"piece box 0 0 0 1 1 1 0 0 0\n".repeat(500));
        full.push_str("end model\n");
        for place in 0..10 {
            full.push_str(&format!("place p{place} a 34 -118 0\n"));
        }
        let (placed, problems) = arrange(vec![a_mod("a", &full), a_mod("b", &full)]);
        assert_eq!(ids(&placed), ["a"]);
        assert!(problems[0].contains("pieces"), "{problems:?}");
    }

    #[test]
    fn a_mod_without_its_files_or_with_too_much_of_them_is_left_out() {
        let with = |id: &str, bytes: usize| {
            let mut it = a_mod(id, "file a.wav\nfile b.wav");
            let mut wav = b"RIFF....WAVE".to_vec();
            wav.resize(bytes, 0);
            let wav: std::sync::Arc<[u8]> = wav.into();
            let files = ["a.wav", "b.wav"].map(|name| (name.to_owned(), wav.clone()));
            it.bring(files.into()).unwrap();
            it
        };
        let large = crate::MOST_FILE_BYTES;
        let (placed, problems) = arrange(vec![
            a_mod("none", "file a.wav"),
            with("a", large),
            with("b", large),
            with("c", 12),
        ]);
        assert_eq!(ids(&placed), ["a", "b"]);
        assert_eq!(problems.len(), 2, "{problems:?}");
        assert!(problems[0].contains("not here"), "{problems:?}");
        assert!(problems[1].contains("bytes"), "{problems:?}");
    }

    #[test]
    fn mods_that_set_the_same_thing_are_named() {
        let mods = [
            a_mod("a", "rules\ntraffic.density 2\nend rules"),
            a_mod(
                "b",
                "rules\ntraffic.density 3\nend rules\nitems\nitem kite\nname Kite\nmass 1\nprice 2\nend items",
            ),
        ];
        let found = conflicts(&mods);
        assert_eq!(
            found,
            ["a, b all set the rule traffic.density; b has its way"]
        );
    }
}
