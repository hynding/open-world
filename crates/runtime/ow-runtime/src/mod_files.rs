//! The files of mods on their way from a server to its players.
//!
//! A server says of each file how large it is and its digest. A client asks
//! for those it has not had yet, a few parts ahead, and the server hands parts
//! out at a pace that leaves room for play. What has come is held to the
//! digest, and kept by it: a server joined again, or the next one with the same
//! mod, is asked for nothing twice.

use ow_mods::{FileDigest, MOST_WORLD_FILE_BYTES};
use ow_port_net::{NetEvent, PeerId};
use ow_session::{FILE_PART_BYTES, FileShown, MessageKind, ModAsk, ModShown, Modded, message_kind};
use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::sync::Arc;

/// How many parts a client asks for ahead of those it has. With a tenth of a
/// second there and back that is all the server hands out in that time.
const ASKED_AHEAD: usize = 8;
/// How long a client waits for a part before it asks for it again, in seconds.
const PATIENCE_S: f64 = 8.0;
/// How many parts one player may have asked for and not been given yet. What
/// they ask beyond that is not heard.
const MOST_ASKED: usize = 16;
/// The most parts all players together are given in one tick. One player gets
/// one at most.
const PARTS_A_TICK: usize = 8;
/// How many times over a player is given all there is. Nobody needs a part
/// again more than now and then, and one who goes on asking would have the
/// server send for ever.
const TIMES_OVER: usize = 4;
/// The most that is kept of files of worlds left behind, in bytes.
const MOST_KEPT_BYTES: usize = 2 * MOST_WORLD_FILE_BYTES;

/// What players have asked for since the last tick, as a resource of the
/// server's world. The server fills it from the network before the modules
/// run.
#[derive(Debug, Clone, Default, PartialEq)]
pub(crate) struct ModAsks(pub(crate) Vec<(PeerId, ModAsk)>);

impl ModAsks {
    /// Takes what the members of the session asked among some events.
    pub(crate) fn of(events: &[NetEvent], members: Option<&crate::Members>) -> Self {
        let asks = events.iter().filter_map(|event| match event {
            NetEvent::Message { from, bytes, .. }
                if message_kind(bytes) == Some(MessageKind::ModAsk)
                    && members.is_none_or(|members| members.of(*from).is_some()) =>
            {
                Some((*from, ModAsk::decode(bytes).ok()?))
            }
            _ => None,
        });
        Self(asks.collect())
    }
}

/// The files a server hands out, and who waits for what.
#[derive(Debug, Default)]
pub(crate) struct FileDesk {
    files: Vec<Arc<[u8]>>,
    waiting: BTreeMap<PeerId, VecDeque<ModAsk>>,
    /// How many parts each has been given.
    given: BTreeMap<PeerId, usize>,
    /// The player who was given a part last.
    last: Option<PeerId>,
}

impl FileDesk {
    /// Hands out these, in the order of their numbers.
    pub(crate) fn new(files: Vec<Arc<[u8]>>) -> Self {
        Self {
            files,
            ..Self::default()
        }
    }

    /// Hears what was asked for.
    pub(crate) fn hear(&mut self, asks: Vec<(PeerId, ModAsk)>) {
        for (peer, ask) in asks {
            let waiting = self.waiting.entry(peer).or_default();
            if waiting.len() < MOST_ASKED && self.files.len() > ask.file as usize {
                waiting.push_back(ask);
            }
        }
    }

    /// What is given out in this tick: at most one part to each player, and
    /// each in turn where they are more than there is for.
    pub(crate) fn hand_out(&mut self, is_here: impl Fn(PeerId) -> bool) -> Vec<(PeerId, Modded)> {
        self.waiting
            .retain(|peer, asks| !asks.is_empty() && is_here(*peer));
        self.given.retain(|peer, _| is_here(*peer));
        let parts = self
            .files
            .iter()
            .map(|it| it.len().div_ceil(FILE_PART_BYTES));
        let most = parts.sum::<usize>() * TIMES_OVER;
        let after = self.last;
        let mut turn: Vec<PeerId> = self.waiting.keys().copied().collect();
        turn.sort_by_key(|peer| (after.is_some_and(|last| *peer <= last), *peer));
        let mut given = Vec::new();
        for peer in turn {
            if given.len() >= PARTS_A_TICK {
                break;
            }
            let ask = self.waiting.get_mut(&peer).and_then(VecDeque::pop_front);
            let Some(ask) = ask else { continue };
            let bytes = self.files.get(ask.file as usize);
            let part = bytes.and_then(|it| it.chunks(FILE_PART_BYTES).nth(ask.part as usize));
            let has_had = self.given.entry(peer).or_default();
            if let Some(part) = part.filter(|_| *has_had < most) {
                *has_had += 1;
                self.last = Some(peer);
                given.push((
                    peer,
                    Modded::Part {
                        file: ask.file,
                        part: ask.part,
                        bytes: part.to_vec(),
                    },
                ));
            }
        }
        given
    }
}

/// A file that is coming in.
#[derive(Debug, Clone, PartialEq)]
struct Coming {
    file: u32,
    bytes: Vec<u8>,
    /// The parts that were asked for and have not come, and when that was.
    asked: BTreeMap<u32, f64>,
    /// The parts that have come.
    come: BTreeSet<u32>,
}

/// The files of the mods of a server's world, as a client has them.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct FilesHere {
    /// What the server said of each, by number.
    told: Vec<FileShown>,
    /// The number of the first file of each mod.
    first: Vec<u32>,
    /// All that has come whole, with how lately it was of use: the higher
    /// the later.
    kept: BTreeMap<FileDigest, (u64, Arc<[u8]>)>,
    uses: u64,
    coming: Option<Coming>,
    /// Those that came and were not what the server had said.
    spoiled: BTreeSet<u32>,
    count: u64,
}

impl FilesHere {
    /// Turns to the files of another world.
    pub(crate) fn turn_to(&mut self, mods: &[ModShown]) {
        self.told.clear();
        self.first.clear();
        for it in mods {
            self.first.push(self.told.len() as u32);
            self.told.extend(&it.files);
        }
        self.coming = None;
        self.spoiled.clear();
        self.uses += 1;
        self.count += 1;
        for told in &self.told {
            if let Some((used, _)) = self.kept.get_mut(&told.digest) {
                *used = self.uses;
            }
        }
        self.let_go();
    }

    /// Lets go of what was of use the longest ago, where too much is kept.
    fn let_go(&mut self) {
        let mut all: usize = self.kept.values().map(|(_, bytes)| bytes.len()).sum();
        while all > MOST_KEPT_BYTES {
            let oldest = self.kept.iter().min_by_key(|(_, (used, _))| *used);
            let Some(digest) = oldest.map(|(digest, _)| *digest) else {
                return;
            };
            all -= self.kept.remove(&digest).map_or(0, |(_, it)| it.len());
        }
    }

    /// How many times what is here has changed: it goes up with each file.
    pub fn count(&self) -> u64 {
        self.count
    }

    /// How many files the mods of the world have.
    pub fn many(&self) -> usize {
        self.told.len()
    }

    /// How many of them are here.
    pub fn here(&self) -> usize {
        (self.told.iter())
            .filter(|told| self.kept.contains_key(&told.digest))
            .count()
    }

    /// The number of a file, by the place of its mod among the mods and its
    /// own among the files of that.
    pub fn number(&self, of_mod: usize, file: usize) -> Option<u32> {
        let number = self.first.get(of_mod)? + file as u32;
        ((number as usize) < self.told.len()).then_some(number)
    }

    /// What is in a file, once it is here.
    pub fn get(&self, number: u32) -> Option<&Arc<[u8]>> {
        let told = self.told.get(number as usize)?;
        self.kept.get(&told.digest).map(|(_, bytes)| bytes)
    }

    /// Takes in a part that has come. Says so when a file came whole and is
    /// not what the server had said it is.
    pub(crate) fn take(&mut self, file: u32, part: u32, bytes: &[u8]) -> Result<(), String> {
        // Of one that is no longer waited for.
        let Some(coming) = self.coming.as_mut().filter(|it| it.file == file) else {
            return Ok(());
        };
        if coming.asked.remove(&part).is_none() {
            return Ok(());
        }
        let from = part as usize * FILE_PART_BYTES;
        let room = coming.bytes.get_mut(from..);
        let room = room.and_then(|room| {
            let long = room.len().min(FILE_PART_BYTES);
            room.get_mut(..long)
        });
        match room {
            Some(room) if room.len() == bytes.len() => room.copy_from_slice(bytes),
            _ => {
                self.coming = None;
                self.spoiled.insert(file);
                return Err(format!("file {file} of the mods comes in other parts"));
            }
        }
        coming.come.insert(part);
        if coming.come.len() < coming.bytes.len().div_ceil(FILE_PART_BYTES) {
            return Ok(());
        }
        let whole = self.coming.take().map(|it| it.bytes).unwrap_or_default();
        let told = self.told.get(file as usize).copied().unwrap_or_default();
        if FileDigest::of(&whole) != told.digest {
            self.spoiled.insert(file);
            return Err(format!("file {file} of the mods is not what it was to be"));
        }
        self.uses += 1;
        self.count += 1;
        self.kept.insert(told.digest, (self.uses, whole.into()));
        self.let_go();
        Ok(())
    }

    /// What to ask for at a moment, in seconds by a clock that only goes on.
    pub(crate) fn asks(&mut self, now_s: f64) -> Vec<ModAsk> {
        if self.coming.is_none() {
            let next = (0..).zip(&self.told).find(|(number, told)| {
                !self.kept.contains_key(&told.digest) && !self.spoiled.contains(number)
            });
            self.coming = next.map(|(file, told)| Coming {
                file,
                bytes: vec![0; told.bytes as usize],
                asked: BTreeMap::new(),
                come: BTreeSet::new(),
            });
        }
        let Some(coming) = &mut self.coming else {
            return Vec::new();
        };
        let parts = coming.bytes.len().div_ceil(FILE_PART_BYTES) as u32;
        let mut asks = Vec::new();
        for (part, asked_s) in &mut coming.asked {
            if now_s - *asked_s > PATIENCE_S {
                *asked_s = now_s;
                asks.push(*part);
            }
        }
        let next = coming.asked.keys().chain(&coming.come).max();
        let next = next.map_or(0, |last| last + 1);
        let room = ASKED_AHEAD.saturating_sub(coming.asked.len());
        for part in (next..parts).take(room) {
            coming.asked.insert(part, now_s);
            asks.push(part);
        }
        let file = coming.file;
        asks.into_iter().map(|part| ModAsk { file, part }).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn file(seed: u8, long: usize) -> Arc<[u8]> {
        (0..long)
            .map(|at| (at as u8).wrapping_mul(31) ^ seed)
            .collect()
    }

    fn told(files: &[Arc<[u8]>]) -> Vec<ModShown> {
        let shown = |file: &Arc<[u8]>| FileShown {
            bytes: file.len() as u32,
            digest: FileDigest::of(file),
        };
        vec![ModShown {
            files: files.iter().map(shown).collect(),
            ..ModShown::default()
        }]
    }

    /// Plays ticks until nothing more comes, and says how many there were.
    fn fetch(here: &mut FilesHere, desk: &mut FileDesk, peer: PeerId) -> u32 {
        for tick in 0..10_000 {
            let asks = here.asks(f64::from(tick) / 60.0);
            desk.hear(asks.into_iter().map(|ask| (peer, ask)).collect());
            let given = desk.hand_out(|_| true);
            if given.is_empty() {
                return tick;
            }
            for (_, message) in given {
                let Modded::Part { file, part, bytes } = message else {
                    panic!("{message:?}");
                };
                here.take(file, part, &bytes).unwrap();
            }
        }
        panic!("it never ends");
    }

    #[test]
    fn files_come_whole_and_only_once() {
        let files = vec![file(1, 100_000), file(2, 1), file(3, FILE_PART_BYTES * 2)];
        let mut here = FilesHere::default();
        here.turn_to(&told(&files));
        assert_eq!((here.many(), here.here()), (3, 0));
        let mut desk = FileDesk::new(files.clone());
        let ticks = fetch(&mut here, &mut desk, PeerId(1));
        // One part a tick: 13, 1 and 2 of them.
        assert_eq!(ticks, 16);
        for (number, file) in (0..).zip(&files) {
            assert_eq!(here.get(number), Some(file));
        }
        assert_eq!(here.number(0, 2), Some(2));
        assert_eq!(here.number(0, 3), None);
        // Another server with one of them, and one that is new.
        let files = vec![file(4, 9_000), files[0].clone()];
        here.turn_to(&told(&files));
        assert_eq!(here.here(), 1);
        assert_eq!(fetch(&mut here, &mut FileDesk::new(files), PeerId(1)), 2);
    }

    #[test]
    fn what_a_server_makes_up_is_not_kept() {
        let files = vec![file(1, 20_000), file(2, 10)];
        let mut here = FilesHere::default();
        here.turn_to(&told(&files));
        let other = file(9, 20_000);
        let asked = here.asks(0.0);
        assert_eq!(asked.len(), 3);
        // A part nobody asked for, and one of a file that is not awaited.
        here.take(0, 77, &[0; 5]).unwrap();
        here.take(1, 0, &[0; 5]).unwrap();
        let mut said = Ok(());
        for (part, bytes) in (0..).zip(other.chunks(FILE_PART_BYTES)) {
            said = said.and(here.take(0, part, bytes));
        }
        assert!(said.is_err());
        assert_eq!(here.get(0), None);
        // It is not asked for again, and the next one is.
        assert_eq!(here.asks(1.0), [ModAsk { file: 1, part: 0 }]);
        assert!(here.take(1, 0, &[0; 11]).is_err());
        assert_eq!(here.asks(2.0), []);
    }

    #[test]
    fn a_part_that_does_not_come_is_asked_for_again() {
        let mut here = FilesHere::default();
        here.turn_to(&told(&[file(1, 10)]));
        assert_eq!(here.asks(0.0).len(), 1);
        assert_eq!(here.asks(1.0).len(), 0);
        assert_eq!(here.asks(PATIENCE_S + 0.1).len(), 1);
    }

    #[test]
    fn everybody_has_a_turn_and_nobody_fills_the_desk() {
        let mut desk = FileDesk::new(vec![file(1, 100_000)]);
        for peer in 0..12 {
            let ask = |part| (PeerId(peer), ModAsk { file: 0, part });
            desk.hear((0..100).map(ask).collect());
        }
        desk.hear(vec![(PeerId(50), ModAsk { file: 1, part: 0 })]);
        let mut given: BTreeMap<PeerId, usize> = BTreeMap::new();
        for _ in 0..3 {
            let out = desk.hand_out(|peer| peer != PeerId(3));
            assert_eq!(out.len(), PARTS_A_TICK);
            for (peer, _) in out {
                *given.entry(peer).or_default() += 1;
            }
        }
        assert_eq!(given.len(), 11);
        assert!(given.values().all(|many| (2..=3).contains(many)));
        assert_eq!(
            desk.waiting[&PeerId(0)].len(),
            MOST_ASKED - given[&PeerId(0)]
        );
    }

    #[test]
    fn who_asks_without_end_is_not_given_without_end() {
        let mut desk = FileDesk::new(vec![file(1, 20_000)]);
        let mut given = 0;
        for tick in 0..100 {
            let part = tick % 3;
            desk.hear(vec![(PeerId(1), ModAsk { file: 0, part })]);
            given += desk.hand_out(|_| true).len();
        }
        assert_eq!(given, 3 * TIMES_OVER);
    }
}
