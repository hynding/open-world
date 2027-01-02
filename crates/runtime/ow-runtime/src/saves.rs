//! Keeping a session while it is played: a save on request, another every
//! few minutes, and a last one as the session ends.
//!
//! Saves are blobs in a [`StoragePort`], so they are files on a desktop and
//! whatever the page can keep in a browser. The one asked for has a name to
//! itself; the ones made by themselves go round [`AUTOSAVES`] names. A small
//! note beside them says which is the newest. It is written only once the
//! save it names is safely stored, so losing power half way leaves the note
//! on the save before.
//!
//! A save that does not read, because it is damaged or a newer version of the
//! game made it, is never written over: it is put aside first, under a name of
//! its own, and looked at again by whichever version comes next.

use ow_port_storage::{StorageError, StoragePort, StorageRequestId};
use ow_session::{SaveError, SaveGame};
use ow_wire::WireError;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Arc, Mutex, PoisonError};

/// The name of the save the player asks for.
pub const REQUESTED_SAVE: &str = "saved.owsv";
/// How often it is looked how much room is left for saves, in seconds.
const LOOKS_FOR_ROOM_EVERY_S: f64 = 30.0;
/// Less room than this is too little to go on without a word, in bytes, or this share of all
/// there is where that is less, as in a browser.
const LITTLE_ROOM_BYTES: u64 = 200 << 20;
const LITTLE_ROOM_SHARE: u64 = 10;
/// How many saves made by themselves are kept.
pub const AUTOSAVES: u32 = 3;
/// How many saves the player can have kept apart.
pub const SAVES_APART: u32 = 4;
/// How often a session saves itself unless told otherwise, in seconds of
/// real time.
pub const AUTOSAVE_EVERY_S: f64 = 120.0;
/// How often the save kept at hand is made anew, in seconds of real time.
const AT_HAND_EVERY_S: f64 = 5.0;
/// The name of the note that says which save is the newest.
const NEWEST_NOTE: &str = "newest.txt";
/// The highest version a save is believed to be of. Above it the number itself is damaged.
const LAST_BELIEVED_VERSION: u32 = 1_000;
/// What comes after the name of a save that was put aside.
const ASIDE: &str = ".aside";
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

/// The place of a saved game among those that are kept.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum SaveSlot {
    /// The one that the player asks for with a key, written over each time.
    Asked,
    /// One of those the game makes by itself in turn, numbered from 1.
    ByItself(u32),
    /// One that the player had kept apart, numbered from 1. Nothing is written over it
    /// unless they ask for that.
    Apart(u32),
}

impl SaveSlot {
    /// The name it is stored under.
    pub fn name(self) -> String {
        match self {
            Self::Asked => REQUESTED_SAVE.to_owned(),
            Self::ByItself(slot) => autosave_name(slot),
            Self::Apart(slot) => format!("apart-{slot}.owsv"),
        }
    }

    /// Every place there is.
    pub fn all() -> impl Iterator<Item = Self> {
        std::iter::once(Self::Asked)
            .chain((1..=AUTOSAVES).map(Self::ByItself))
            .chain((1..=SAVES_APART).map(Self::Apart))
    }
}

/// What a list of saved games says of one.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StoredGame {
    /// Its place among them.
    pub slot: SaveSlot,
    /// The moment of the world's clock it was saved at, in seconds since 1 January 1970 at
    /// 00:00 UTC.
    pub world_seconds: f64,
    /// Where the player was: latitude and longitude, in radians.
    pub at_rad: (f64, f64),
    /// The player's money, in cents.
    pub money_cents: i64,
}

impl StoredGame {
    fn of(slot: SaveSlot, game: &SaveGame) -> Self {
        Self {
            slot,
            world_seconds: game.world_seconds,
            at_rad: (game.latitude_rad, game.longitude_rad),
            money_cents: game.money_cents,
        }
    }
}

/// What a player wants done with their saved games.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SaveWish {
    /// The game is to be saved now.
    Now,
    /// It is to be kept apart, where nothing is written over it.
    Apart,
    /// It is to be saved in the place of one that was kept.
    Over(SaveSlot),
    /// The player wants to go on from one that was kept.
    Back(SaveSlot),
}

/// Why a save is being made.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Why {
    /// The player asked, for this place.
    Asked(SaveSlot),
    /// It was time.
    Due,
}

/// A save on its way to the store.
struct Writing {
    id: StorageRequestId,
    name: String,
    why: Why,
    size_bytes: usize,
    game: StoredGame,
    /// The number of the life it is of.
    life: u32,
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
}

/// Why a saved game that is there cannot be carried on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Unreadable {
    /// A newer version of the game made it.
    Newer,
    /// It is damaged, or could not be read from where it is kept.
    Damaged,
}

/// The saved games in a store.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct SavedGames {
    /// The newest that reads.
    pub newest: Option<FoundSave>,
    /// Those that are there and do not read: their names, and why not.
    pub unreadable: Vec<(String, Unreadable)>,
    /// The one that was saved last is among those that do not read.
    pub lost_the_last: bool,
}

impl SavedGames {
    /// What the player is to be told of saves that do not read, if there is
    /// anything.
    pub fn words(&self) -> Option<String> {
        if self.newest.is_some() {
            return self.lost_the_last.then(|| {
                "The newest saved game cannot be read, so this is the one before it.".to_owned()
            });
        }
        let is_newer = |(_, why): &(String, Unreadable)| *why == Unreadable::Newer;
        let begins = match self.unreadable.as_slice() {
            [] => return None,
            all if all.iter().any(is_newer) => {
                "Your saved games are from a newer version of the game, so this is a new one."
            }
            _ => "Your saved games cannot be read, so this is a new one.",
        };
        Some(format!("{begins} They are kept beside the new ones."))
    }
}

/// The game as it was a moment ago, ready to be stored by whoever ends the program
/// without the keeper getting another turn.
///
/// A browser gives a page that is closed no time to end its session: it may only store
/// what is there already.
#[derive(Debug, Clone, Default)]
pub struct SaveAtHand(Arc<Mutex<AtHand>>);

#[derive(Debug, Default)]
struct AtHand {
    blobs: Vec<(String, Vec<u8>)>,
    was_filled: bool,
}

impl SaveAtHand {
    fn with<T>(&self, act: impl FnOnce(&mut AtHand) -> T) -> T {
        act(&mut self.0.lock().unwrap_or_else(PoisonError::into_inner))
    }

    /// What is to be stored, each under its name and in this order, or nothing when
    /// the last save is as new. It is given once.
    pub fn take(&self) -> Vec<(String, Vec<u8>)> {
        self.with(|hand| std::mem::take(&mut hand.blobs))
    }

    /// Whether there has been a game to save at all.
    pub fn was_filled(&self) -> bool {
        self.with(|hand| hand.was_filled)
    }

    fn fill(&self, blobs: Vec<(String, Vec<u8>)>) {
        self.with(|hand| {
            hand.blobs = blobs;
            hand.was_filled = true;
        });
    }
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
    asked: Option<SaveSlot>,
    /// The saved games there are, once they have been looked for, and whether anything has
    /// changed since they were given out.
    stored: Option<(Vec<StoredGame>, bool)>,
    /// The names this keeper has written to, or found free to write to.
    own: BTreeSet<String>,
    /// Where a save is kept ready between those that are stored, and how old it is,
    /// in seconds.
    at_hand: Option<(SaveAtHand, f64)>,
    /// The life each of the saved games is of.
    lives: BTreeMap<SaveSlot, u32>,
    /// The number given to the life that is being played and was not saved before.
    fresh: Option<u32>,
    /// The lives that have ended for good, and whether the last end is still to be saved.
    ended: BTreeSet<u32>,
    end_is_due: bool,
    /// How long ago it was looked how much room there is, in seconds, and whether the player
    /// knows that it is little.
    room_looked_s: f64,
    told_of_room: bool,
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
            asked: None,
            stored: None,
            own: BTreeSet::new(),
            at_hand: None,
            lives: BTreeMap::new(),
            fresh: None,
            ended: BTreeSet::new(),
            end_is_due: false,
            room_looked_s: LOOKS_FOR_ROOM_EVERY_S,
            told_of_room: false,
        }
    }

    /// Keeps a save ready from now on, a few seconds old at most, for whoever holds
    /// what this gives.
    pub fn keep_at_hand(&mut self) -> SaveAtHand {
        let hand = SaveAtHand::default();
        self.at_hand = Some((hand.clone(), AT_HAND_EVERY_S));
        hand
    }

    /// Asks for a save at the next step.
    pub fn ask(&mut self) {
        self.asked = Some(SaveSlot::Asked);
    }

    /// Asks for a save at the next step that is kept apart, or gives the words for why it
    /// cannot be.
    pub fn ask_apart(&mut self) -> Result<(), String> {
        let games = self.stored();
        let free = SaveSlot::all()
            .filter(|slot| matches!(slot, SaveSlot::Apart(_)))
            .find(|slot| games.iter().all(|game| game.slot != *slot));
        let Some(free) = free else {
            return Err(format!(
                "There are {SAVES_APART} games kept apart, which is all there is room for. \
                 Choose one of them to save over it"
            ));
        };
        self.asked = Some(free);
        Ok(())
    }

    /// Asks for a save at the next step in the place of another.
    pub fn ask_over(&mut self, slot: SaveSlot) {
        self.asked = Some(slot);
    }

    /// Looks which saved games there are, the first time.
    fn look(&mut self) {
        if self.stored.is_some() {
            return;
        }
        self.gather();
        let store = self.store.as_mut();
        let mut games: Vec<StoredGame> = Vec::new();
        for slot in SaveSlot::all() {
            let bytes = read_now(store, &slot.name()).ok();
            let Some(game) = bytes.and_then(|bytes| SaveGame::decode(&bytes).ok()) else {
                continue;
            };
            games.push(StoredGame::of(slot, &game));
            self.lives.insert(slot, game.life);
            self.ended.extend(&game.ended_lives);
        }
        // The newest goes before the others: it is the one to go on with.
        if let Some((newest, _)) = read_note(store) {
            games.sort_by_key(|game| game.slot.name() != newest);
        }
        self.stored = Some((games, true));
    }

    /// The saved games there are, if any has come or changed since the last time this was
    /// called.
    pub fn changed_games(&mut self) -> Option<Vec<StoredGame>> {
        self.look();
        let (games, is_changed) = self.stored.as_mut()?;
        // Nobody goes back to a life that has ended for good.
        let (lives, ended) = (&self.lives, &self.ended);
        let goes_on = |game: &&StoredGame| {
            let life = lives.get(&game.slot);
            life.is_none_or(|life| !ended.contains(life))
        };
        std::mem::take(is_changed).then(|| games.iter().filter(goes_on).copied().collect())
    }

    /// The saved games there are, the one that was the newest when this began first.
    pub fn stored(&mut self) -> &[StoredGame] {
        self.look();
        self.stored.as_ref().map_or(&[], |(games, _)| games)
    }

    /// Reads one of the saved games, or gives the words for why it cannot be read.
    pub fn read(&mut self, slot: SaveSlot) -> Result<SaveGame, String> {
        self.gather();
        self.look();
        let bytes = read_now(self.store.as_mut(), &slot.name());
        let game = bytes.map(|bytes| SaveGame::decode(&bytes));
        match game {
            Ok(Ok(game)) if self.ended.contains(&game.life) => {
                Err("That life has ended for good".to_owned())
            }
            Ok(Ok(game)) => {
                if game.life == 0 {
                    // It is not the one that is being played.
                    self.fresh = None;
                }
                Ok(game)
            }
            _ => Err("That saved game cannot be read".to_owned()),
        }
    }

    /// The number of the life of a game: its own, or the next there has not been yet for one
    /// that was not saved before.
    fn number_of(&mut self, life: u32) -> u32 {
        if life != 0 {
            return life;
        }
        self.look();
        let known = self.lives.values().chain(&self.ended);
        let next = known.max().map_or(1, |last| last.saturating_add(1));
        *self.fresh.get_or_insert(next)
    }

    /// Notes that the life that is being played has ended for good, by its number in the game as
    /// it would be saved now. It is saved as soon as may be, and no save of that life is gone
    /// back to from here on.
    pub fn life_has_ended(&mut self, life: u32) {
        if life != 0 && self.ended.contains(&life) {
            return;
        }
        let life = self.number_of(life);
        if self.ended.insert(life) {
            self.end_is_due = true;
            if let Some((_, is_changed)) = &mut self.stored {
                *is_changed = true;
            }
        }
    }

    /// Notes that the life that is being played goes on, so that one that is not numbered yet
    /// and comes after one that has ended gets a number of its own.
    pub fn life_goes_on(&mut self) {
        if self.fresh.is_some_and(|life| self.ended.contains(&life)) {
            self.fresh = None;
        }
    }

    /// The game with the number of its life and those that have ended, as it is written.
    fn stamped(&mut self, game: SaveGame) -> SaveGame {
        let life = self.number_of(game.life);
        SaveGame {
            life,
            ended_lives: self.ended.iter().copied().collect(),
            ..game
        }
    }

    /// Waits for a save on its way, as far as the store can be waited for: reading drops
    /// the answer to it.
    fn gather(&mut self) {
        if self.writing.is_some() {
            self.store.settle();
            self.collect();
        }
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
            if let Some((_, age_s)) = &mut self.at_hand {
                *age_s += elapsed_s.max(0.0);
            }
        }
        let news = self.collect().or_else(|| self.look_for_room(elapsed_s));
        if self.writing.is_some() {
            // One save at a time; what was asked for meanwhile waits.
            return news;
        }
        let due = self.end_is_due || self.every_s > 0.0 && self.since_s >= self.every_s;
        let why = match (self.asked, due) {
            (Some(slot), _) => Why::Asked(slot),
            (None, true) => Why::Due,
            (None, false) => {
                self.lay_ready(game);
                return news;
            }
        };
        self.asked = None;
        match game() {
            // Nobody is stood up again at the moment they went down by a
            // save they did not ask for.
            Some(game) if why != Why::Due || may_be_kept(&game) => {
                self.since_s = 0.0;
                self.end_is_due = false;
                self.write(game, why);
                news
            }
            None if why != Why::Due => Some(SaveNews {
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
        let last = game.filter(|game| self.asked.is_some() || may_be_kept(game));
        if let Some(game) = last
            && self.writing.is_none()
        {
            let why = self.asked.take().map_or(Why::Due, Why::Asked);
            self.write(game, why);
            self.store.settle();
            news = self.collect().or(news);
            // The note goes out once the save is in, and is waited for too.
            self.store.settle();
        }
        news
    }

    /// Looks now and then how much room there is, and says so once when it is little: again only
    /// after there was enough.
    fn look_for_room(&mut self, elapsed_s: f64) -> Option<SaveNews> {
        if elapsed_s.is_finite() {
            self.room_looked_s += elapsed_s.max(0.0);
        }
        if self.room_looked_s < LOOKS_FOR_ROOM_EVERY_S {
            return None;
        }
        self.room_looked_s = 0.0;
        let space = self.store.space()?;
        let little = LITTLE_ROOM_BYTES.min(space.total_bytes / LITTLE_ROOM_SHARE);
        if space.left_bytes >= little {
            // A little more than enough, so that it is not told over and over at the edge.
            self.told_of_room &= space.left_bytes < little.saturating_add(little / 2);
            return None;
        }
        (!std::mem::replace(&mut self.told_of_room, true)).then(|| SaveNews {
            words: format!(
                "Only {} are left to save to. Make room soon, or the game cannot be saved",
                room_words(space.left_bytes)
            ),
            failed: true,
        })
    }

    fn slot_for(&self, why: Why) -> SaveSlot {
        match why {
            Why::Asked(slot) => slot,
            Why::Due => SaveSlot::ByItself(self.next_slot),
        }
    }

    /// The name the next save goes under, free to be written to.
    fn next_name(&mut self, why: Why) -> String {
        if !self.looked {
            self.looked = true;
            if let Some((_, next)) = read_note(self.store.as_mut()) {
                self.next_slot = next;
            }
        }
        let name = self.slot_for(why).name();
        if self.own.insert(name.clone()) {
            put_aside(self.store.as_mut(), &name);
        }
        name
    }

    /// Makes the save at hand anew, when it is wanted and has grown old.
    fn lay_ready(&mut self, game: impl FnOnce() -> Option<SaveGame>) {
        let hand = match &mut self.at_hand {
            Some((hand, age_s)) if *age_s >= AT_HAND_EVERY_S => hand.clone(),
            _ => return,
        };
        let Some(game) = game() else {
            // Nobody plays yet: the first moment that somebody does is the one to have.
            return;
        };
        if let Some((_, age_s)) = &mut self.at_hand {
            *age_s = 0.0;
        }
        if !may_be_kept(&game) {
            return;
        }
        let game = self.stamped(game);
        let name = self.next_name(Why::Due);
        let note = format!("{name} {}", slot_after(self.next_slot));
        hand.fill(vec![
            (name, game.encode()),
            (NEWEST_NOTE.to_owned(), note.into_bytes()),
        ]);
    }

    fn write(&mut self, game: SaveGame, why: Why) {
        let game = self.stamped(game);
        let name = self.next_name(why);
        if let Some((hand, age_s)) = &mut self.at_hand {
            // This one is newer.
            hand.take();
            *age_s = 0.0;
        }
        let bytes = game.encode();
        let size_bytes = bytes.len();
        let id = self.store.write(&name, bytes);
        self.writing = Some(Writing {
            id,
            name,
            why,
            size_bytes,
            game: StoredGame::of(self.slot_for(why), &game),
            life: game.life,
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
                    let is_apart = matches!(writing.why, Why::Asked(SaveSlot::Apart(_)));
                    if !is_apart {
                        // The next session goes on with the one that is being played.
                        let note = format!("{} {}", writing.name, self.next_slot);
                        self.store.write(NEWEST_NOTE, note.into_bytes());
                    }
                    if let Some((games, is_changed)) = &mut self.stored {
                        games.retain(|game| game.slot != writing.game.slot);
                        self.lives.insert(writing.game.slot, writing.life);
                        games.push(writing.game);
                        games.sort_by_key(|game| game.slot);
                        *is_changed = true;
                    }
                    SaveNews {
                        words: match writing.why {
                            Why::Asked(SaveSlot::Apart(_)) => {
                                "Kept apart. The menu has it under saved games".to_owned()
                            }
                            Why::Asked(_) => format!("Game saved ({} bytes)", writing.size_bytes),
                            Why::Due => "Game saved by itself".to_owned(),
                        },
                        failed: false,
                    }
                }
                Err(StorageError::Full) => SaveNews {
                    words: "There is no room left, so the game was not saved. Make room and save \
                            it again"
                        .to_owned(),
                    failed: true,
                },
                Err(error) => SaveNews {
                    words: format!("The game could not be saved: {error}"),
                    failed: true,
                },
            });
        }
        news
    }
}

/// So many bytes in words, as disks are told of.
fn room_words(bytes: u64) -> String {
    if bytes >= 1_000_000 {
        format!("{} MB", bytes / 1_000_000)
    } else {
        format!("{} kB", bytes / 1_000)
    }
}

/// Whether a game is saved without being asked for: not while the player lies there badly hurt,
/// unless their life has ended.
fn may_be_kept(game: &SaveGame) -> bool {
    game.health > 0.0 || game.bearing.is_over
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

/// Why the bytes of a save do not read, if they do not.
fn why_unreadable(error: &SaveError) -> Unreadable {
    match error {
        SaveError::Wire(WireError::UnsupportedVersion(version))
            if (1..=LAST_BELIEVED_VERSION).contains(version) =>
        {
            Unreadable::Newer
        }
        _ => Unreadable::Damaged,
    }
}

/// Keeps what is stored under `name` under another name too, if it is a save
/// that does not read here, since `name` is about to be written over. A damaged
/// one does not take the place of one that was put aside before.
fn put_aside(store: &mut dyn StoragePort, name: &str) {
    let Ok(bytes) = read_now(store, name) else {
        return;
    };
    let Err(error) = SaveGame::decode(&bytes) else {
        return;
    };
    let aside = format!("{name}{ASIDE}");
    if why_unreadable(&error) == Unreadable::Newer || read_now(store, &aside).is_err() {
        // There is nobody to tell if it does not go in, and the game that is
        // being played matters more.
        store.write(&aside, bytes);
        store.settle();
    }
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

/// The saved games in `store`, of which the newest is wanted. When the note is
/// lost, or the save it names does not read, the latest by the world's clock of
/// those that do is taken. The store must answer at once or be one that can be
/// waited for.
pub fn saved_games(store: &mut dyn StoragePort) -> SavedGames {
    let noted = read_note(store).map(|(name, _)| name);
    let mut games = SavedGames::default();
    let names: Vec<String> = std::iter::once(REQUESTED_SAVE.to_owned())
        .chain((1..=AUTOSAVES).map(autosave_name))
        .collect();
    let aside: Vec<String> = names.iter().map(|name| format!("{name}{ASIDE}")).collect();
    for name in names.into_iter().chain(aside) {
        let read = match read_now(store, &name) {
            Err(StorageError::NotFound(_)) => continue,
            Err(_) => Err(Unreadable::Damaged),
            Ok(bytes) => SaveGame::decode(&bytes).map_err(|error| why_unreadable(&error)),
        };
        let is_noted = noted.as_ref() == Some(&name);
        let save = match read {
            Ok(save) => save,
            Err(why) => {
                games.lost_the_last |= is_noted;
                games.unreadable.push((name, why));
                continue;
            }
        };
        let newer = games.newest.as_ref().is_none_or(|best| {
            is_noted
                || noted.as_ref() != Some(&best.name)
                    && save.world_seconds > best.save.world_seconds
        });
        if newer {
            games.newest = Some(FoundSave { name, save });
        }
    }
    games
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_null::MemoryStorage;
    use ow_port_storage::{StorageCapabilities, StorageResponse};
    use ow_session::SAVE_FORMAT_VERSION;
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
        fn space(&mut self) -> Option<ow_port_storage::StorageSpace> {
            self.with(StoragePort::space)
        }
    }

    #[test]
    fn the_game_to_go_on_with_is_told_first() {
        let store = Shared::default();
        let mut keeper = SaveKeeper::new(Box::new(store.clone()), 30.0);
        let game = |world_seconds| SaveGame {
            world_seconds,
            health: 1.0,
            ..SaveGame::default()
        };
        keeper.ask();
        keeper.step(0.1, || Some(game(1.0)));
        keeper.finish(Some(game(61.0)));
        let mut later = SaveKeeper::new(Box::new(store), 0.0);
        let slots: Vec<SaveSlot> = later.stored().iter().map(|game| game.slot).collect();
        assert_eq!(slots, [SaveSlot::ByItself(1), SaveSlot::Asked]);
    }

    #[test]
    fn a_save_is_at_hand_for_a_page_that_closes() {
        let store = Shared::default();
        let mut keeper = SaveKeeper::new(Box::new(store.clone()), 120.0);
        let hand = keeper.keep_at_hand();
        for second in 0..123 {
            keeper.step(1.0, || game(f64::from(second), 1.0));
        }
        // The third second after the save that was stored: that one is enough.
        assert!(hand.take().is_empty() && hand.was_filled());
        for second in 123..133 {
            keeper.step(1.0, || game(f64::from(second), 1.0));
        }
        // The page closes: what is at hand goes in as it is, and is carried on from.
        let mut page = store.clone();
        for (name, bytes) in hand.take() {
            page.write(&name, bytes);
        }
        page.poll();
        let newest = saved_games(&mut page).newest.unwrap();
        assert!(newest.save.world_seconds > 126.0, "{newest:?}");
        assert_eq!(newest.name, "auto-2.owsv");
        assert!(hand.take().is_empty());
        // It was only hidden, and goes on: the next save is the newest again.
        for second in 133..260 {
            keeper.step(1.0, || game(f64::from(second), 1.0));
        }
        let newest = saved_games(&mut page).newest.unwrap();
        assert!(newest.save.world_seconds > 230.0, "{newest:?}");
        // Nobody who is down is kept so.
        hand.take();
        for _ in 0..20 {
            keeper.step(1.0, || game(300.0, 0.0));
        }
        assert!(hand.take().is_empty());
    }

    fn game(world_seconds: f64, health: f32) -> Option<SaveGame> {
        Some(SaveGame {
            world_seconds,
            weather_seed: 1,
            state: "as-built".to_owned(),
            latitude_rad: 0.6,
            longitude_rad: -2.0,
            health,
            ..SaveGame::default()
        })
    }

    #[test]
    fn a_life_that_has_ended_for_good_is_not_gone_back_to() {
        let store = Shared::default();
        let mut keeper = SaveKeeper::new(Box::new(store.clone()), 30.0);
        keeper.ask();
        keeper.step(0.1, || game(1.0, 1.0));
        keeper.step(0.1, || None);
        keeper.ask_apart().unwrap();
        keeper.step(0.1, || game(2.0, 1.0));
        keeper.step(0.1, || None);
        assert_eq!(keeper.changed_games().unwrap().len(), 2);
        // The end is saved at once, though it is not time and they have no health left.
        let over = |life| {
            let mut over = game(3.0, 0.0)?;
            over.bearing.is_over = true;
            over.life = life;
            Some(over)
        };
        keeper.life_has_ended(0);
        keeper.step(0.1, || over(0));
        keeper.step(0.1, || None);
        keeper.life_has_ended(1);
        assert!(keeper.changed_games().unwrap().is_empty());
        assert!(keeper.read(SaveSlot::Apart(1)).is_err());
        // Whoever comes back finds that it is over.
        let newest = saved_games(&mut store.clone()).newest.unwrap().save;
        assert!(newest.bearing.is_over && newest.life == 1, "{newest:?}");

        // Another life has saves of its own, and the old ones stay shut for every later keeper.
        let mut later = SaveKeeper::new(Box::new(store.clone()), 30.0);
        later.life_goes_on();
        for second in 0..200 {
            later.step(1.0, || game(f64::from(second) + 10.0, 1.0));
        }
        let games = later.changed_games().unwrap();
        assert!(
            games.iter().all(|game| game.world_seconds >= 10.0),
            "{games:?}"
        );
        assert_eq!(games.len(), 3, "{games:?}");
        let mut last = SaveKeeper::new(Box::new(store), 30.0);
        assert!(last.read(SaveSlot::Asked).is_err());
        assert_eq!(last.read(SaveSlot::ByItself(1)).unwrap().life, 2);
    }

    #[test]
    fn a_store_that_is_nearly_full_is_told_of_once_and_a_full_one_each_time() {
        let bytes = game(1.0, 1.0).unwrap().encode().len() as u64;
        let store = Shared::default();
        store.with(|store| *store = std::mem::take(store).with_room(bytes * 3 / 2));
        let mut keeper = SaveKeeper::new(Box::new(store.clone()), 0.0);
        let mut told = Vec::new();
        let mut step = |keeper: &mut SaveKeeper| {
            told.extend(keeper.step(1.0, || game(1.0, 1.0)).map(|news| news.words));
        };
        step(&mut keeper);
        keeper.ask();
        for _ in 0..100 {
            step(&mut keeper);
        }
        keeper.ask_apart().unwrap();
        for _ in 0..100 {
            step(&mut keeper);
        }
        assert_eq!(told.len(), 2, "{told:?}");
        assert!(told[0].starts_with("Game saved"), "{told:?}");
        assert!(told[1].starts_with("There is no room left"), "{told:?}");
        store.with(|store| *store = std::mem::take(store).with_room(bytes * 21 / 20));
        let mut told = Vec::new();
        for _ in 0..100 {
            told.extend(keeper.step(1.0, || None));
        }
        assert_eq!(told.len(), 1, "{told:?}");
        assert!(told[0].words.starts_with("Only 0 kB are left"), "{told:?}");
    }

    #[test]
    fn a_game_kept_apart_is_written_over_only_when_asked() {
        let mut store = Shared::default();
        let mut keeper = SaveKeeper::new(Box::new(store.clone()), 0.0);
        for number in 1..=SAVES_APART {
            keeper.ask_apart().unwrap();
            keeper.step(0.1, || game(f64::from(number), 1.0));
            keeper.step(0.1, || None);
        }
        assert!(keeper.ask_apart().unwrap_err().contains("over it"));
        keeper.ask();
        keeper.step(0.1, || game(50.0, 1.0));
        keeper.step(0.1, || None);
        assert_eq!(keeper.stored().len() as u32, SAVES_APART + 1);
        assert_eq!(keeper.stored()[0].slot, SaveSlot::Asked);
        let apart = SaveSlot::Apart(2);
        assert_eq!(keeper.read(apart).unwrap().world_seconds, 2.0);
        // The next session goes on with the one that was played last.
        assert_eq!(saved_games(&mut store).newest.unwrap().name, REQUESTED_SAVE);
        keeper.ask_over(apart);
        keeper.step(0.1, || game(60.0, 1.0));
        keeper.step(0.1, || None);
        assert_eq!(keeper.read(apart).unwrap().world_seconds, 60.0);
        assert_eq!(saved_games(&mut store).newest.unwrap().name, REQUESTED_SAVE);
        // Another keeper finds them.
        let mut later = SaveKeeper::new(Box::new(store), 0.0);
        assert_eq!(later.changed_games().unwrap(), keeper.stored());
        assert_eq!(later.changed_games(), None);
    }

    #[test]
    fn a_save_asked_for_is_told_of_and_found_again() {
        let mut store = Shared::default();
        let mut keeper = SaveKeeper::new(Box::new(store.clone()), 0.0);
        assert_eq!(keeper.step(1000.0, || game(1.0, 1.0)), None);
        assert_eq!(saved_games(&mut store), SavedGames::default());
        keeper.ask();
        assert_eq!(keeper.step(0.1, || game(5.0, 0.4)), None);
        let news = keeper.step(0.1, || None).unwrap();
        assert!(!news.failed && news.words.starts_with("Game saved"));
        let found = saved_games(&mut store).newest.unwrap();
        assert_eq!(found.name, REQUESTED_SAVE);
        assert_eq!(saved_games(&mut store).words(), None);
        // It is the first life that is saved here.
        let first = game(5.0, 0.4).map(|game| SaveGame { life: 1, ..game });
        assert_eq!(Some(found.save), first);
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
            let found = saved_games(&mut store).newest.unwrap();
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
        assert_eq!(saved_games(&mut store), SavedGames::default());
        // It is still due, and comes once they are up.
        keeper.step(0.1, || game(3.0, 0.5));
        assert!(keeper.step(0.1, || None).is_some());
    }

    #[test]
    fn the_end_of_a_session_is_saved() {
        let mut store = Shared::default();
        let mut keeper = SaveKeeper::new(Box::new(store.clone()), 0.0);
        assert!(!keeper.finish(game(7.0, 1.0)).unwrap().failed);
        let found = saved_games(&mut store).newest.unwrap();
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
        let games = saved_games(&mut store);
        assert!(games.words().unwrap().contains("the one before it"));
        assert_eq!(games.newest.unwrap().name, "auto-2.owsv");
        let damaged = ("auto-3.owsv".to_owned(), Unreadable::Damaged);
        assert_eq!(games.unreadable, [damaged]);
        store.write(NEWEST_NOTE, b"\xff nonsense".to_vec());
        assert_eq!(saved_games(&mut store).newest.unwrap().name, "auto-2.owsv");
    }

    /// A save as a version of the game made it that is to come.
    fn from_the_future() -> Vec<u8> {
        let mut bytes = game(9.0, 1.0).unwrap().encode();
        let at = bytes
            .windows(4)
            .position(|four| four == SAVE_FORMAT_VERSION.to_le_bytes())
            .unwrap();
        bytes[at..at + 4].copy_from_slice(&(SAVE_FORMAT_VERSION + 1).to_le_bytes());
        bytes
    }

    #[test]
    fn saves_that_do_not_read_are_told_of_and_never_written_over() {
        let mut store = Shared::default();
        let newer = from_the_future();
        store.write("auto-1.owsv", newer.clone());
        store.write("auto-2.owsv", b"half a sa".to_vec());
        let games = saved_games(&mut store);
        assert_eq!(games.newest, None);
        assert_eq!(games.unreadable.len(), 2);
        assert!(games.words().unwrap().contains("a newer version"));

        // A new game goes round all the names twice.
        let mut keeper = SaveKeeper::new(Box::new(store.clone()), 10.0);
        for at in 1..=6 {
            keeper.step(10.0, || game(f64::from(at), 1.0));
            assert!(!keeper.step(0.0, || None).unwrap().failed);
        }
        let mut read = |name: &str| read_now(&mut store, name);
        assert_eq!(read("auto-1.owsv.aside"), Ok(newer));
        assert_eq!(read("auto-2.owsv.aside"), Ok(b"half a sa".to_vec()));
        assert!(read("auto-3.owsv.aside").is_err(), "nothing was there");
        // The new game is carried on, and nobody is worried any more.
        let games = saved_games(&mut store);
        assert_eq!(games.words(), None);
        assert_eq!(games.newest.unwrap().save.world_seconds, 6.0);
    }

    #[test]
    fn a_game_put_aside_is_carried_on_by_a_version_that_reads_it() {
        let mut store = Shared::default();
        store.write("auto-1.owsv.aside", game(3.0, 1.0).unwrap().encode());
        assert_eq!(
            saved_games(&mut store).newest.unwrap().save.world_seconds,
            3.0
        );
        store.write("auto-1.owsv", b"nothing".to_vec());
        assert_eq!(
            saved_games(&mut store).newest.unwrap().name,
            "auto-1.owsv.aside"
        );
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
