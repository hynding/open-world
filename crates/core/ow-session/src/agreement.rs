//! Whether a client holds what the server believes it holds.
//!
//! What a client is told of the world comes unreliably, and only what changed is told. So the
//! server cannot know whether the client has it all. It could tell everything anew all the time,
//! which used to take most of the line. Instead each update carries a checksum or two of what
//! the client should hold by then, each over a sixteenth of it, a [`Part`]. The client compares
//! them with what it does hold and says in its next reports whether they are the same. What is
//! the same need not be told again, and what is not is.

use crate::{Appearance, Guise, NetId};
use ow_math::{DVec3, Quat, Vec3};
use ow_wire::{ByteReader, ByteWriter, WireError};
use std::collections::VecDeque;

/// Into how many parts what a client holds is divided, by the numbers of the entities.
pub(crate) const PARTS: u8 = 16;
/// The most parts one update has a checksum of.
pub(crate) const PARTS_AT_ONCE: u8 = 8;
/// How many of its last checks a client tells of in each report, in case a report is lost.
pub const CHECKS_TOLD: usize = 8;
/// The bytes a [`PartSum`] takes on the wire.
pub(crate) const PART_SUM_BYTES: usize = 5;

/// One of the parts of what a client holds.
pub(crate) fn part_of(id: NetId) -> usize {
    (id.0 % u64::from(PARTS)) as usize
}

/// Stirs a number into another (the finish of the SplitMix64 generator).
fn stir(sum: u64, with: u64) -> u64 {
    let mut mixed = (sum ^ with).wrapping_add(0x9E37_79B9_7F4A_7C15);
    mixed = (mixed ^ (mixed >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    mixed = (mixed ^ (mixed >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    mixed ^ (mixed >> 31)
}

/// The checksum of how something looks.
pub(crate) fn look_sum(scale: Vec3, appearance: &Appearance, guise: Option<Guise>) -> u64 {
    let mut w = ByteWriter::with_room(64);
    for v in scale.to_array() {
        w.f32(v);
    }
    appearance.write(&mut w);
    Guise::write(guise, &mut w);
    let bytes = w.into_bytes();
    bytes.chunks(8).fold(bytes.len() as u64, |sum, chunk| {
        let word = chunk.iter().rev();
        let word = word.fold(0_u64, |word, byte| (word << 8) | u64::from(*byte));
        stir(sum, word)
    })
}

/// The checksum of one entity: where it is, how it is turned and how it looks.
pub(crate) fn entity_sum(id: NetId, place_m: DVec3, rotation: Quat, look: u64) -> u64 {
    let place = place_m.to_array().into_iter().map(f64::to_bits);
    let turned = rotation.to_array();
    let turned = turned.chunks(2).map(|pair| {
        pair.iter()
            .fold(0_u64, |word, v| (word << 32) | u64::from(v.to_bits()))
    });
    place.chain(turned).fold(stir(look, id.0), stir)
}

/// The checksums of all parts. That of a part is the sum of those of its entities, so that one
/// that changes takes no longer however many there are.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct Sums([u64; PARTS as usize]);

impl Sums {
    /// Puts the checksum of an entity in the place of the one it had.
    pub(crate) fn replace(&mut self, id: NetId, before: Option<u64>, now: Option<u64>) {
        if let Some(sum) = self.0.get_mut(part_of(id)) {
            *sum = sum
                .wrapping_sub(before.unwrap_or(0))
                .wrapping_add(now.unwrap_or(0));
        }
    }

    /// The checksum of one part as it is sent.
    pub(crate) fn of(&self, part: u8) -> PartSum {
        let sum = self.0.get(usize::from(part)).copied().unwrap_or(0);
        PartSum {
            part,
            sum: (stir(sum, u64::from(part)) >> 32) as u32,
        }
    }
}

/// The checksum of one part of what a client should hold.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PartSum {
    /// Which part.
    pub part: u8,
    /// Its checksum.
    pub sum: u32,
}

impl PartSum {
    pub(crate) fn write(&self, w: &mut ByteWriter) {
        w.u8(self.part);
        w.u32(self.sum);
    }

    pub(crate) fn read(r: &mut ByteReader<'_>) -> Result<Self, WireError> {
        let part = r.u8()?;
        if part >= PARTS {
            return Err(WireError::UnknownTag(part));
        }
        Ok(Self {
            part,
            sum: r.u32()?,
        })
    }
}

/// What came of comparing the checksums of one update.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Check {
    /// The tick of the update, 0 for none.
    pub tick: u64,
    /// For each of its checksums, in order from the lowest bit up, whether it was the same.
    pub same: u8,
}

/// The last checks of a client, newest first.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Checks(pub [Check; CHECKS_TOLD]);

impl Checks {
    /// Adds the newest and forgets the oldest.
    pub(crate) fn push(&mut self, check: Check) {
        self.0.rotate_right(1);
        if let Some(first) = self.0.first_mut() {
            *first = check;
        }
    }

    /// Those there are.
    pub fn iter(&self) -> impl Iterator<Item = Check> + '_ {
        self.0.iter().copied().filter(|check| check.tick > 0)
    }

    /// Writes them, by how long before `newest_tick` each was.
    pub(crate) fn write(&self, newest_tick: u64, w: &mut ByteWriter) {
        w.u8(self.iter().count() as u8);
        for check in self.iter() {
            w.varint(newest_tick.saturating_sub(check.tick));
            w.u8(check.same);
        }
    }

    pub(crate) fn read(newest_tick: u64, r: &mut ByteReader<'_>) -> Result<Self, WireError> {
        let count = r.u8()?;
        let mut checks = Self::default();
        if usize::from(count) > CHECKS_TOLD {
            return Err(WireError::UnknownTag(count));
        }
        for check in checks.0.iter_mut().take(usize::from(count)) {
            *check = Check {
                tick: newest_tick.saturating_sub(r.varint()?),
                same: r.u8()?,
            };
        }
        Ok(checks)
    }
}

/// How often a client and the server held the same, and how often not.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Agreement {
    /// How many parts were the same.
    pub same: u64,
    /// How many were not. Whatever is lost on the way makes some differ for a moment.
    pub different: u64,
    /// The most times in a row that any one part has differed up to now.
    pub row: u32,
}

/// What the server has asked one client to compare, and what has come of it.
#[derive(Debug, Default)]
pub(crate) struct Asked {
    /// The ticks of the updates with checksums that have not been answered, oldest first,
    /// with the parts in each.
    waiting: VecDeque<(u64, Vec<u8>)>,
    next: u8,
    rows: [u32; PARTS as usize],
    same: u64,
    different: u64,
}

/// How many updates with checksums wait for an answer at most.
const WAITING_MOST: usize = 128;

impl Asked {
    /// The parts to ask about at a tick.
    pub(crate) fn ask(&mut self, tick: u64, count: u8) -> Vec<u8> {
        let count = count.min(PARTS_AT_ONCE);
        let parts: Vec<u8> = (0..count).map(|more| (self.next + more) % PARTS).collect();
        if count > 0 {
            self.next = (self.next + count) % PARTS;
            self.waiting.push_back((tick, parts.clone()));
            if self.waiting.len() > WAITING_MOST {
                self.waiting.pop_front();
            }
        }
        parts
    }

    /// What a client's checks say of each part that was asked about and not answered before:
    /// the tick, the part and whether it was the same.
    pub(crate) fn answers(&mut self, checks: &Checks) -> Vec<(u64, u8, bool)> {
        let mut found = Vec::new();
        for check in checks.iter() {
            let Some(at) = self
                .waiting
                .iter()
                .position(|(tick, _)| *tick == check.tick)
            else {
                continue;
            };
            let Some((tick, parts)) = self.waiting.remove(at) else {
                continue;
            };
            for (bit, part) in parts.into_iter().enumerate() {
                let same = check.same >> bit & 1 == 1;
                found.push((tick, part, same));
            }
        }
        found.sort_unstable();
        for (_, part, same) in &found {
            let Some(row) = self.rows.get_mut(usize::from(*part)) else {
                continue;
            };
            if *same {
                self.same += 1;
                *row = 0;
            } else {
                self.different += 1;
                *row += 1;
            }
        }
        found
    }

    pub(crate) fn agreement(&self) -> Agreement {
        Agreement {
            same: self.same,
            different: self.different,
            row: self.rows.iter().copied().max().unwrap_or(0),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_checksum_tells_of_any_change_and_forgets_what_goes() {
        let look = look_sum(Vec3::ONE, &Appearance::Hidden, None);
        let other = look_sum(Vec3::ONE, &Appearance::Model { asset: "a".into() }, None);
        assert_ne!(look, other);
        let at = DVec3::new(6.4e6, 1.0, 2.0);
        let base = entity_sum(NetId(3), at, Quat::IDENTITY, look);
        let moved = at + DVec3::new(0.0, 1e-9, 0.0);
        let turned = Quat::from_rotation_y(0.001);
        for changed in [
            entity_sum(NetId(4), at, Quat::IDENTITY, look),
            entity_sum(NetId(3), moved, Quat::IDENTITY, look),
            entity_sum(NetId(3), at, turned, look),
            entity_sum(NetId(3), at, Quat::IDENTITY, other),
        ] {
            assert_ne!(changed, base);
        }
        let mut sums = Sums::default();
        sums.replace(NetId(3), None, Some(base));
        assert_ne!(sums.of(3), Sums::default().of(3));
        assert_eq!(sums.of(2), Sums::default().of(2));
        sums.replace(NetId(3), Some(base), None);
        assert_eq!(sums, Sums::default());
    }

    #[test]
    fn each_part_is_asked_about_in_turn_and_answered_once() {
        let mut asked = Asked::default();
        let parts: Vec<u8> = (1..=8).flat_map(|tick| asked.ask(tick, 2)).collect();
        assert_eq!(parts, (0..PARTS).collect::<Vec<u8>>());
        let mut checks = Checks::default();
        checks.push(Check { tick: 1, same: 3 });
        checks.push(Check { tick: 2, same: 1 });
        let mut w = ByteWriter::new();
        checks.write(5, &mut w);
        let bytes = w.into_bytes();
        let read = Checks::read(5, &mut ByteReader::new(&bytes));
        assert_eq!(read, Ok(checks));
        let all = vec![(1, 0, true), (1, 1, true), (2, 2, true), (2, 3, false)];
        assert_eq!(asked.answers(&checks), all);
        assert_eq!(asked.answers(&checks), Vec::new());
        let agreement = asked.agreement();
        assert_eq!(
            (agreement.same, agreement.different, agreement.row),
            (3, 1, 1)
        );
    }
}
