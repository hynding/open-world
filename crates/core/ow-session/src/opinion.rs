//! What people think of a player, as a save and a neighbouring server are
//! told of it.

use ow_wire::{ByteReader, ByteWriter, WireError};

/// The most people it may be said of.
const MAX_PEOPLE: usize = 4_096;
/// The bytes one person takes.
const PERSON_BYTES: usize = 12;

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
