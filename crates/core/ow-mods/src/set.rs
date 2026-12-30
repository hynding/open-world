//! Several mods together.

use crate::{MOST_STANDING, MOST_WORLD_FILE_BYTES, Mod};
use std::collections::BTreeMap;

/// The most mods in one world. What they have to draw then fits in one
/// message to a player who joins.
pub const MOST_MODS: usize = 12;

/// Puts mods in the order they are laid over the world: each after those it
/// needs, and otherwise as they were given. One that cannot be used is left
/// out, and the second list says why.
pub fn arrange(mods: Vec<Mod>) -> (Vec<Mod>, Vec<String>) {
    let mut problems = Vec::new();
    let mut waiting: Vec<Mod> = Vec::new();
    for it in mods {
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
    let mut standing = 0;
    let mut file_bytes = 0;
    while let Some(next) = waiting.iter().position(|it| unmet(it, &placed).is_none()) {
        let it = waiting.remove(next);
        if standing + it.things.standing() > MOST_STANDING {
            problems.push(format!(
                "{} is left out: with it more than {MOST_STANDING} pieces would stand in the world",
                it.id
            ));
            continue;
        }
        let its_bytes: usize = it.files.values().map(|bytes| bytes.len()).sum();
        if file_bytes + its_bytes > MOST_WORLD_FILE_BYTES {
            problems.push(format!(
                "{} is left out: with it the files of the mods take more than \
                 {MOST_WORLD_FILE_BYTES} bytes",
                it.id
            ));
            continue;
        }
        file_bytes += its_bytes;
        standing += it.things.standing();
        placed.push(it);
    }
    for it in waiting {
        let why = unmet(&it, &placed).unwrap_or_default();
        problems.push(format!("{} is left out: it needs {why}", it.id));
    }
    (placed, problems)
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

/// What more than one of these mods sets, in words. The later of them has
/// its way, so whoever chose the mods can put them in another order.
pub fn conflicts(mods: &[Mod]) -> Vec<String> {
    let mut by: BTreeMap<String, Vec<&str>> = BTreeMap::new();
    for it in mods {
        let rules = it.rules.iter().map(|(name, _)| format!("the rule {name}"));
        let items = it.items.items().map(|item| format!("the item {}", item.id));
        for what in rules.chain(items) {
            by.entry(what).or_default().push(&it.id);
        }
    }
    by.into_iter()
        .filter_map(|(what, who)| {
            let last = who.last()?;
            (who.len() > 1)
                .then(|| format!("{} all set {what}; {last} has its way", who.join(", ")))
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
