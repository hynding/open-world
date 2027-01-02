//! What is put away in the boots of cars, and what of all that somebody has is not theirs.

use crate::lasting::{KeptPlayer, MAX_KEPT_PLAYERS};
use crate::save::SavedCar;
use ow_wire::{ByteReader, ByteWriter, WireError};

/// The most kinds of thing kept of one player or one boot.
const MAX_KINDS: usize = 256;
/// The least bytes one kind takes: its name, how many, and how many of those are stolen.
const LEAST_BYTES: usize = 3;

/// A kind of thing in the boot of a car.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct KeptThing {
    /// Its identifier.
    pub item: String,
    /// How many there are.
    pub count: u32,
    /// How many of those belong to somebody else.
    pub stolen: u32,
}

/// Writes what lies in a boot.
pub(crate) fn write_boot(to: &mut ByteWriter, boot: &[KeptThing]) {
    let boot = &boot[..boot.len().min(MAX_KINDS)];
    to.varint(boot.len() as u64);
    for thing in boot {
        to.string(&thing.item);
        to.varint(u64::from(thing.count));
        to.varint(u64::from(thing.stolen));
    }
}

/// Reads what lies in a boot: `None` inside when it cannot.
pub(crate) fn read_boot(from: &mut ByteReader<'_>) -> Result<Option<Vec<KeptThing>>, WireError> {
    let count = from.count(LEAST_BYTES)?;
    if count > MAX_KINDS {
        return Ok(None);
    }
    let mut boot = Vec::with_capacity(count);
    for _ in 0..count {
        let item = from.string()?.to_owned();
        let (Ok(count), Ok(stolen)) =
            (u32::try_from(from.varint()?), u32::try_from(from.varint()?))
        else {
            return Ok(None);
        };
        if stolen > count {
            return Ok(None);
        }
        boot.push(KeptThing {
            item,
            count,
            stolen,
        });
    }
    Ok(Some(boot))
}

/// Writes how many of what somebody carries belong to somebody else.
pub(crate) fn write_stolen(to: &mut ByteWriter, stolen: &[(String, u32)]) {
    let stolen = &stolen[..stolen.len().min(MAX_KINDS)];
    to.varint(stolen.len() as u64);
    for (item, count) in stolen {
        to.string(item);
        to.varint(u64::from(*count));
    }
}

/// Reads how many of what somebody carries belong to somebody else: `None` inside when it
/// cannot be.
pub(crate) fn read_stolen(
    from: &mut ByteReader<'_>,
) -> Result<Option<Vec<(String, u32)>>, WireError> {
    let count = from.count(LEAST_BYTES - 1)?;
    if count > MAX_KINDS {
        return Ok(None);
    }
    let mut stolen = Vec::with_capacity(count);
    for _ in 0..count {
        let item = from.string()?.to_owned();
        let Ok(count) = u32::try_from(from.varint()?) else {
            return Ok(None);
        };
        stolen.push((item, count));
    }
    Ok(Some(stolen))
}

/// Writes what the other players of a save have stolen and what lies in its cars: each that has
/// something, by its place among them.
pub(crate) fn write_stowed<'a>(
    to: &mut ByteWriter,
    players: &[KeptPlayer],
    cars: impl Iterator<Item = &'a SavedCar>,
) {
    let players: Vec<_> = (players.iter().take(MAX_KEPT_PLAYERS).enumerate())
        .filter(|(_, player)| !player.stolen.is_empty())
        .collect();
    to.varint(players.len() as u64);
    for (index, player) in players {
        to.varint(index as u64);
        write_stolen(to, &player.stolen);
    }
    let cars: Vec<_> = (cars.enumerate())
        .filter(|(_, car)| !car.boot.is_empty())
        .collect();
    to.varint(cars.len() as u64);
    for (index, car) in cars {
        to.varint(index as u64);
        write_boot(to, &car.boot);
    }
}

/// Reads what [`write_stowed`] wrote back to whom and where it belongs: `None` inside when it
/// cannot be.
pub(crate) fn read_stowed<'a>(
    from: &mut ByteReader<'_>,
    players: &mut [KeptPlayer],
    cars: impl Iterator<Item = &'a mut SavedCar>,
) -> Result<Option<()>, WireError> {
    for _ in 0..from.count(2)? {
        let index = usize::try_from(from.varint()?).unwrap_or(usize::MAX);
        let (Some(stolen), Some(player)) = (read_stolen(from)?, players.get_mut(index)) else {
            return Ok(None);
        };
        player.stolen = stolen;
    }
    let mut cars: Vec<&mut SavedCar> = cars.collect();
    for _ in 0..from.count(2)? {
        let index = usize::try_from(from.varint()?).unwrap_or(usize::MAX);
        let (Some(boot), Some(car)) = (read_boot(from)?, cars.get_mut(index)) else {
            return Ok(None);
        };
        car.boot = boot;
    }
    Ok(Some(()))
}
