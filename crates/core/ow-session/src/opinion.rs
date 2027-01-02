//! What people think of a player, as a save and a neighbouring server are
//! told of it.

use ow_wire::{ByteReader, ByteWriter, WireError};

/// The most people it may be said of.
const MAX_PEOPLE: usize = 4_096;
/// The bytes one person takes.
const PERSON_BYTES: usize = 12;

/// The bytes somebody who has met a player takes.
const MET_BYTES: usize = 8 + 1 + 1 + 1;

/// Somebody who has met a player.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct KeptMeeting {
    /// The number they are known by.
    pub id: u64,
    /// The day they last met, in days since 1970 on the clock of the place.
    pub last_day: i64,
    /// How many times they have met.
    pub times: u32,
    /// The number of what the player did to them last that was more than words, or 0.
    pub deed: u8,
}

/// Writes who has met a player.
pub(crate) fn write_met(to: &mut ByteWriter, met: &[KeptMeeting]) {
    let met = &met[..met.len().min(MAX_PEOPLE)];
    to.varint(met.len() as u64);
    for one in met {
        to.u64(one.id);
        to.signed_varint(one.last_day);
        to.varint(u64::from(one.times));
        to.u8(one.deed);
    }
}

/// Reads who has met a player: `None` inside when it cannot be.
pub(crate) fn read_met(from: &mut ByteReader<'_>) -> Result<Option<Vec<KeptMeeting>>, WireError> {
    let count = from.count(MET_BYTES)?;
    if count > MAX_PEOPLE {
        return Ok(None);
    }
    (0..count)
        .map(|_| {
            let (id, last_day) = (from.u64()?, from.signed_varint()?);
            let (times, deed) = (from.varint()?, from.u8()?);
            Ok(u32::try_from(times).ok().map(|times| KeptMeeting {
                id,
                last_day,
                times,
                deed,
            }))
        })
        .collect()
}

/// Writes what each person thinks: their number, and from -1 to 1.
pub(crate) fn write_regard(to: &mut ByteWriter, regard: &[(u64, f32)]) {
    to.varint(regard.len() as u64);
    for (id, thinks) in regard {
        to.u64(*id);
        to.f32(*thinks);
    }
}

/// Reads what each person thinks: `None` inside when it cannot be.
pub(crate) fn read_regard(from: &mut ByteReader<'_>) -> Result<Option<Vec<(u64, f32)>>, WireError> {
    let count = from.count(PERSON_BYTES)?;
    if count > MAX_PEOPLE {
        return Ok(None);
    }
    let mut regard = Vec::with_capacity(count);
    for _ in 0..count {
        regard.push((from.u64()?, from.f32()?));
    }
    let sound = regard
        .iter()
        .all(|(_, thinks)| (-1.0..=1.0).contains(thinks));
    Ok(sound.then_some(regard))
}
