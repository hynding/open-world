//! The places a player has: those they built, and those they took from others.

use crate::settings::read_now;
use ow_mods::Mod;
use ow_port_storage::StoragePort;
use ow_session::place_from;

/// The folder they are kept in.
const FOLDER: &str = "places";
/// The most a player keeps.
pub(super) const MOST: usize = 40;
/// What stands in the list behind one that is up in the player's own world.
const UP: &str = " up";

/// A place a player has.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Kept {
    pub(super) place: Mod,
    /// Whether it stands in the player's own world.
    pub(super) up: bool,
}

/// Every place a player has, in the order they came.
#[derive(Debug, Clone, Default, PartialEq)]
pub(super) struct Shelf {
    pub(super) places: Vec<Kept>,
}

pub(super) type Store<'a> = Option<&'a mut (dyn StoragePort + 'static)>;

fn index_path() -> String {
    format!("{FOLDER}/index")
}

fn path_of(id: &str) -> String {
    format!("{FOLDER}/{id}.mod")
}

fn text_at(store: &mut dyn StoragePort, path: &str) -> Option<String> {
    String::from_utf8(read_now(store, path)?).ok()
}

impl Shelf {
    /// What is in a store. A place that no longer reads is left out.
    pub(super) fn open(store: Store<'_>) -> Self {
        let Some(store) = store else {
            return Self::default();
        };
        let index = text_at(store, &index_path()).unwrap_or_default();
        let places = index
            .lines()
            .take(MOST)
            .filter_map(|line| {
                let (id, up) = match line.strip_suffix(UP) {
                    Some(id) => (id, true),
                    None => (line, false),
                };
                let place = place_from(&text_at(store, &path_of(id))?).ok()?;
                (place.id == id).then_some(Kept { place, up })
            })
            .collect();
        Self { places }
    }

    /// The place of an identifier.
    pub(super) fn get(&self, id: &str) -> Option<&Kept> {
        self.places.iter().find(|kept| kept.place.id == id)
    }

    fn write_index(&self, store: &mut dyn StoragePort) {
        let line = |kept: &Kept| format!("{}{}", kept.place.id, if kept.up { UP } else { "" });
        let index: Vec<String> = self.places.iter().map(line).collect();
        store.write(&index_path(), index.join("\n").into_bytes());
    }

    /// Puts a place on the shelf, in place of the one of the same identifier. Returns false if
    /// there is no room for one more.
    pub(super) fn put(&mut self, kept: Kept, store: Store<'_>) -> bool {
        let had = (self.places.iter()).position(|it| it.place.id == kept.place.id);
        if had.is_none() && self.places.len() >= MOST {
            return false;
        }
        let (path, text) = (path_of(&kept.place.id), kept.place.text.clone());
        let was_up = had.and_then(|at| self.places.get(at)).map(|it| it.up);
        let is_listed = was_up == Some(kept.up);
        match had.and_then(|at| self.places.get_mut(at)) {
            Some(earlier) => *earlier = kept,
            None => self.places.push(kept),
        }
        if let Some(store) = store {
            store.write(&path, text.into_bytes());
            if !is_listed {
                self.write_index(store);
            }
        }
        true
    }

    /// Has a place stand in the player's own world, or not any more.
    pub(super) fn have_up(&mut self, id: &str, up: bool, store: Store<'_>) {
        let kept = self.places.iter_mut().find(|kept| kept.place.id == id);
        if let Some(kept) = kept.filter(|kept| kept.up != up) {
            kept.up = up;
            if let Some(store) = store {
                self.write_index(store);
            }
        }
    }

    /// Takes a place off the shelf.
    pub(super) fn throw_away(&mut self, id: &str, store: Store<'_>) {
        self.places.retain(|kept| kept.place.id != id);
        if let Some(store) = store {
            // A store forgets nothing, but it can hold less.
            store.write(&path_of(id), Vec::new());
            self.write_index(store);
        }
    }
}
