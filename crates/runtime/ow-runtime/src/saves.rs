//! Keeping a session while it is played: a save on request, another every
//! few minutes, and a last one as the session ends.
//!
//! Saves are blobs in a [`StoragePort`], so they are files on a desktop and
//! whatever the page can keep in a browser. The one asked for has a name to
//! itself; the ones made by themselves go round [`AUTOSAVES`] names. A small
//! note beside them says which is the newest. It is written only once the
//! save it names is safely stored, so losing power half way leaves the note
//! on the save before.

use ow_port_storage::{StorageError, StoragePort, StorageRequestId};
use ow_session::SaveGame;

/// The name of the save the player asks for.
pub const REQUESTED_SAVE: &str = "saved.owsv";
/// How many saves made by themselves are kept.
pub const AUTOSAVES: u32 = 3;
/// How often a session saves itself unless told otherwise, in seconds of
/// real time.
pub const AUTOSAVE_EVERY_S: f64 = 120.0;
/// The name of the note that says which save is the newest.
const NEWEST_NOTE: &str = "newest.txt";
/// How often a store is asked for an answer before it is given up on. A
/// store that answers at once, or can be waited for, needs one.
const ASKS: u32 = 4;

/// The name of the self-made save numbered `slot`, from 1.
fn autosave_name(slot: u32) -> String {
    format!("auto-{slot}.owsv")
}

/// The slot after `slot`, going round.
fn slot_after(slot: u32) -> u32 {
    slot % AUTOSAVES + 1
}

/// Why a save is being made.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Why {
    /// The player asked.
    Asked,
    /// It was time.
    Due,
}

/// A save on its way to the store.
struct Writing {
    id: StorageRequestId,
    name: String,
    why: Why,
    size_bytes: usize,
}

/// What became of a save, for whoever tells the player.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SaveNews {
    /// What happened, in words for the player.
    pub words: String,
    /// The save did not work.
    pub failed: bool,
}

/// A saved game found in a store.
#[derive(Debug, Clone, PartialEq)]
pub struct FoundSave {
    /// The name it was stored under.
    pub name: String,
    /// The game.
    pub save: SaveGame,
    /// How many saves were there but did not read.
    pub unreadable: u32,
}

/// Saves a session into a store as it is played.
pub struct SaveKeeper {
    store: Box<dyn StoragePort>,
    every_s: f64,
    since_s: f64,
    next_slot: u32,
    /// The first look at the note has been taken, so `next_slot` is right.
    looked: bool,
    writing: Option<Writing>,
    asked: bool,
}

impl SaveKeeper {
    /// A keeper that saves into `store` when asked, and by itself every
    /// `every_s` seconds of real time. Zero, or anything that is not a
    /// length of time, leaves only the saves asked for.
    pub fn new(store: Box<dyn StoragePort>, every_s: f64) -> Self {
        Self {
            store,
            every_s: if every_s.is_finite() {
                every_s.max(0.0)
            } else {
                0.0
            },
            since_s: 0.0,
            next_slot: 1,
            looked: false,
            writing: None,
            asked: false,
        }
    }

    /// Asks for a save at the next step.
    pub fn ask(&mut self) {
        self.asked = true;
    }

    /// One frame of `elapsed_s` seconds. `game` gives the session as it
    /// would be saved now, or nothing when nobody is playing yet; it is
    /// called only when a save is due. Returns what there is to tell.
    pub fn step(
        &mut self,
        elapsed_s: f64,
        game: impl FnOnce() -> Option<SaveGame>,
    ) -> Option<SaveNews> {
        if elapsed_s.is_finite() {
            self.since_s += elapsed_s.max(0.0);
        }
        let news = self.collect();
        if self.writing.is_some() {
            // One save at a time; what was asked for meanwhile waits.
            return news;
        }
        let due = self.every_s > 0.0 && self.since_s >= self.every_s;
        let why = match (self.asked, due) {
            (true, _) => Why::Asked,
            (false, true) => Why::Due,
            (false, false) => return news,
        };
        self.asked = false;
        match game() {
            // Nobody is stood up again at the moment they went down by a
            // save they did not ask for.
            Some(game) if why == Why::Asked || game.health > 0.0 => {
                self.since_s = 0.0;
                self.write(&game, why);
                news
            }
            None if why == Why::Asked => Some(SaveNews {
                words: "There is no game to save yet".to_owned(),
                failed: true,
            }),
            _ => news,
        }
    }

    /// Saves `game` now and waits for it as far as the store can be waited
    /// for: the last save of a session that is ending.
    pub fn finish(&mut self, game: Option<SaveGame>) -> Option<SaveNews> {
        self.store.settle();
        let mut news = self.collect();
        let last = game.filter(|game| self.asked || game.health > 0.0);
        if let Some(game) = last
            && self.writing.is_none()
        {
            let why = if self.asked { Why::Asked } else { Why::Due };
            self.asked = false;
            self.write(&game, why);
            self.store.settle();
            news = self.collect().or(news);
            // The note goes out once the save is in, and is waited for too.
            self.store.settle();
        }
        news
    }

    fn write(&mut self, game: &SaveGame, why: Why) {
        if !self.looked {
            self.looked = true;
            if let Some((_, next)) = read_note(self.store.as_mut()) {
                self.next_slot = next;
            }
        }
        let name = match why {
            Why::Asked => REQUESTED_SAVE.to_owned(),
            Why::Due => autosave_name(self.next_slot),
        };
        let bytes = game.encode();
        let size_bytes = bytes.len();
        let id = self.store.write(&name, bytes);
        self.writing = Some(Writing {
            id,
            name,
            why,
            size_bytes,
        });
    }

    /// Takes in the store's answers and notes a save that is safely in.
    fn collect(&mut self) -> Option<SaveNews> {
        let mut news = None;
        for answer in self.store.poll() {
            let Some(writing) = self.writing.take_if(|writing| writing.id == answer.id) else {
                continue;
            };
            news = Some(match answer.result {
                Ok(_) => {
                    if writing.why == Why::Due {
                        self.next_slot = slot_after(self.next_slot);
                    }
                    let note = format!("{} {}", writing.name, self.next_slot);
                    self.store.write(NEWEST_NOTE, note.into_bytes());
                    SaveNews {
                        words: match writing.why {
                            Why::Asked => format!("Game saved ({} bytes)", writing.size_bytes),
                            Why::Due => "Game saved by itself".to_owned(),
                        },
                        failed: false,
                    }
                }
                Err(error) => SaveNews {
                    words: format!("The game could not be saved: {error}"),
                    failed: true,
                },
            });
        }
        news
    }
}

/// Reads one blob and waits for it as far as the store can be waited for.
/// Other answers that come meanwhile are dropped, so it is for a store
/// nothing else is waiting on.
fn read_now(store: &mut dyn StoragePort, path: &str) -> Result<Vec<u8>, StorageError> {
    let id = store.read(path);
    for _ in 0..ASKS {
        store.settle();
        if let Some(answer) = store.poll().into_iter().find(|answer| answer.id == id) {
            return answer.result;
        }
    }
    store.cancel(id);
    Err(StorageError::Io("the store did not answer".to_owned()))
}

/// The name of the newest save and the slot of the next self-made one.
fn read_note(store: &mut dyn StoragePort) -> Option<(String, u32)> {
    let bytes = read_now(store, NEWEST_NOTE).ok()?;
    let text = String::from_utf8(bytes).ok()?;
    let (name, slot) = text.trim().split_once(' ')?;
    let slot = slot.parse().ok()?;
    (1..=AUTOSAVES)
        .contains(&slot)
        .then(|| (name.to_owned(), slot))
}

/// The newest saved game in `store`. When the note is lost, or the save it
/// names does not read, the latest by the world's clock of those that do is
/// taken. Nothing stored gives `None`. The store must answer at once or be
/// one that can be waited for.
pub fn newest_save(store: &mut dyn StoragePort) -> Option<FoundSave> {
    let noted = read_note(store).map(|(name, _)| name);
    let mut unreadable = 0;
    let mut best: Option<(String, SaveGame)> = None;
    let names =
        std::iter::once(REQUESTED_SAVE.to_owned()).chain((1..=AUTOSAVES).map(autosave_name));
    for name in names {
        let bytes = match read_now(store, &name) {
            Ok(bytes) => bytes,
            Err(StorageError::NotFound(_)) => continue,
            Err(_) => {
                unreadable += 1;
                continue;
            }
        };
        let Ok(save) = SaveGame::decode(&bytes) else {
            unreadable += 1;
            continue;
        };
        let newer = match &best {
            None => true,
            Some((best_name, _)) if noted.as_ref() == Some(best_name) => false,
            Some((_, best)) => {
                noted.as_ref() == Some(&name) || save.world_seconds > best.world_seconds
            }
        };
        if newer {
            best = Some((name, save));
        }
    }
    best.map(|(name, save)| FoundSave {
        name,
        save,
        unreadable,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_null::MemoryStorage;
    use ow_port_storage::{StorageCapabilities, StorageResponse};
    use std::sync::{Arc, Mutex};

    /// A store that outlives its keeper, as a folder does.
    #[derive(Clone, Default)]
    struct Shared(Arc<Mutex<MemoryStorage>>);

    impl Shared {
        fn with<T>(&self, act: impl FnOnce(&mut MemoryStorage) -> T) -> T {
            act(&mut self.0.lock().unwrap())
        }
    }

    impl StoragePort for Shared {
        fn capabilities(&self) -> StorageCapabilities {
            self.with(|store| store.capabilities())
        }
        fn read(&mut self, path: &str) -> StorageRequestId {
            self.with(|store| store.read(path))
        }
        fn read_range(&mut self, path: &str, offset: u64, length: u64) -> StorageRequestId {
            self.with(|store| store.read_range(path, offset, length))
        }
        fn write(&mut self, path: &str, bytes: Vec<u8>) -> StorageRequestId {
            self.with(|store| store.write(path, bytes))
        }
        fn cancel(&mut self, id: StorageRequestId) {
            self.with(|store| store.cancel(id));
        }
        fn poll(&mut self) -> Vec<StorageResponse> {
            self.with(StoragePort::poll)
        }
    }

    fn game(world_seconds: f64, health: f32) -> Option<SaveGame> {
        Some(SaveGame {
            world_seconds,
            weather_seed: 1,
            state: "as-built".to_owned(),
            latitude_rad: 0.6,
            longitude_rad: -2.0,
            height_m: None,
            facing_rad: 0.0,
            health,
            money_cents: 0,
            belongings: Vec::new(),
            in_use: Vec::new(),
            errand: None,
            regard: Vec::new(),
            homes: Vec::new(),
            company: Vec::new(),
            damage: ow_destruction::DamageBook::new(),
            car: None,
            other_cars: Vec::new(),
            crafts: Vec::new(),
        })
    }

    #[test]
    fn a_save_asked_for_is_told_of_and_found_again() {
        let mut store = Shared::default();
        let mut keeper = SaveKeeper::new(Box::new(store.clone()), 0.0);
        assert_eq!(keeper.step(1000.0, || game(1.0, 1.0)), None);
        assert_eq!(newest_save(&mut store), None);
        keeper.ask();
        assert_eq!(keeper.step(0.1, || game(5.0, 0.4)), None);
        let news = keeper.step(0.1, || None).unwrap();
        assert!(!news.failed && news.words.starts_with("Game saved"));
        let found = newest_save(&mut store).unwrap();
        assert_eq!((found.name.as_str(), found.unreadable), (REQUESTED_SAVE, 0));
        assert_eq!(Some(found.save), game(5.0, 0.4));
    }

    #[test]
    fn it_saves_itself_in_turn_and_carries_on_the_turn_next_time() {
        let mut store = Shared::default();
        for (session, expected) in [("auto-2.owsv", 2.0), ("auto-1.owsv", 4.0)]
            .into_iter()
            .enumerate()
        {
            let mut keeper = SaveKeeper::new(Box::new(store.clone()), 10.0);
            for save in 0..2 {
                let at = (session * 2 + save + 1) as f64;
                keeper.step(5.0, || panic!("not due yet"));
                keeper.step(5.0, || game(at, 1.0));
                assert!(keeper.step(0.0, || panic!("just saved")).is_some());
            }
            let found = newest_save(&mut store).unwrap();
            assert_eq!((found.name.as_str(), found.save.world_seconds), expected);
        }
    }

    #[test]
    fn nobody_down_is_saved_unasked() {
        let mut store = Shared::default();
        let mut keeper = SaveKeeper::new(Box::new(store.clone()), 10.0);
        keeper.step(20.0, || game(1.0, 0.0));
        keeper.step(0.1, || game(1.0, 0.0));
        assert_eq!(keeper.finish(game(2.0, 0.0)), None);
        assert_eq!(newest_save(&mut store), None);
        // It is still due, and comes once they are up.
        keeper.step(0.1, || game(3.0, 0.5));
        assert!(keeper.step(0.1, || None).is_some());
    }

    #[test]
    fn the_end_of_a_session_is_saved() {
        let mut store = Shared::default();
        let mut keeper = SaveKeeper::new(Box::new(store.clone()), 0.0);
        assert!(!keeper.finish(game(7.0, 1.0)).unwrap().failed);
        let found = newest_save(&mut store).unwrap();
        assert_eq!(found.save.world_seconds, 7.0);
    }

    #[test]
    fn a_damaged_save_is_passed_over_for_the_next_newest() {
        let mut store = Shared::default();
        let mut keeper = SaveKeeper::new(Box::new(store.clone()), 10.0);
        for at in [1.0, 2.0, 3.0] {
            keeper.step(10.0, || game(at, 1.0));
            keeper.step(0.0, || None);
        }
        store.write("auto-3.owsv", b"not a save".to_vec());
        let found = newest_save(&mut store).unwrap();
        assert_eq!((found.name.as_str(), found.unreadable), ("auto-2.owsv", 1));
        store.write(NEWEST_NOTE, b"\xff nonsense".to_vec());
        assert_eq!(newest_save(&mut store).unwrap().name, "auto-2.owsv");
    }

    #[test]
    fn a_store_that_refuses_is_told_of() {
        let store = MemoryStorage::new().read_only();
        let mut keeper = SaveKeeper::new(Box::new(store), 0.0);
        keeper.ask();
        keeper.step(0.1, || game(1.0, 1.0));
        assert!(keeper.step(0.1, || None).unwrap().failed);
        keeper.ask();
        assert!(keeper.step(0.1, || None).unwrap().failed, "nobody to save");
    }
}
