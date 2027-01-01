//! The challenges a player has: those they made, and those they took from others.

use crate::settings::read_now;
use ow_port_storage::StoragePort;
use ow_scenario::{MissionDraft, Scenario};

/// The folder they are kept in.
const FOLDER: &str = "challenges";
/// The most a player keeps.
pub(super) const MOST: usize = 60;

/// Every challenge a player has, in the order they came.
#[derive(Debug, Clone, Default, PartialEq)]
pub(super) struct Shelf {
    pub(super) scenarios: Vec<Scenario>,
}

type Store<'a> = Option<&'a mut (dyn StoragePort + 'static)>;

fn index_path() -> String {
    format!("{FOLDER}/index")
}

fn path_of(id: &str) -> String {
    format!("{FOLDER}/{id}.scenario")
}

fn text_at(store: &mut dyn StoragePort, path: &str) -> Option<String> {
    String::from_utf8(read_now(store, path)?).ok()
}

/// A challenge or a mission as it was kept: a mission also while it is not finished.
fn kept(text: &str) -> Option<Scenario> {
    (Scenario::from_player(text).ok())
        .or_else(|| MissionDraft::read(text).map(|draft| draft.scenario()))
}

impl Shelf {
    /// What is in a store. What no longer reads is left out.
    pub(super) fn open(store: Store<'_>) -> Self {
        let Some(store) = store else {
            return Self::default();
        };
        let index = text_at(store, &index_path()).unwrap_or_default();
        let scenarios = index
            .lines()
            .take(MOST)
            .filter_map(|id| kept(&text_at(store, &path_of(id))?))
            .collect();
        Self { scenarios }
    }

    /// The challenge of a short name.
    pub(super) fn get(&self, id: &str) -> Option<&Scenario> {
        self.scenarios.iter().find(|scenario| scenario.id == id)
    }

    fn write_index(&self, store: &mut dyn StoragePort) {
        let ids = self.scenarios.iter().map(|scenario| scenario.id.as_str());
        let index = ids.collect::<Vec<_>>().join("\n");
        store.write(&index_path(), index.into_bytes());
    }

    /// Puts a challenge on the shelf, in place of the one of the same short name. Returns
    /// false if there is no room for one more.
    pub(super) fn put(&mut self, scenario: Scenario, store: Store<'_>) -> bool {
        let (path, text) = (path_of(&scenario.id), scenario.to_text());
        let place = self
            .scenarios
            .iter()
            .position(|other| other.id == scenario.id);
        if place.is_none() && self.scenarios.len() >= MOST {
            return false;
        }
        match place.and_then(|place| self.scenarios.get_mut(place)) {
            Some(earlier) => *earlier = scenario,
            None => self.scenarios.push(scenario),
        }
        if let Some(store) = store {
            store.write(&path, text.into_bytes());
            if place.is_none() {
                self.write_index(store);
            }
        }
        true
    }

    /// Takes a challenge off the shelf.
    pub(super) fn throw_away(&mut self, id: &str, store: Store<'_>) {
        self.scenarios.retain(|scenario| scenario.id != id);
        if let Some(store) = store {
            // A store forgets nothing, but it can hold less.
            store.write(&path_of(id), Vec::new());
            self.write_index(store);
        }
    }
}
