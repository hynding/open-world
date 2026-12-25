//! A house someone owns, as a save and a neighbouring server are told of it.

use ow_wire::{ByteReader, ByteWriter, WireError};

/// The most houses one player may be said to own.
const MAX_HOMES: usize = 64;
/// The most kinds of thing one house may be said to hold.
const MAX_STORED: usize = 4_096;
/// The least bytes a house takes: its place, what was paid, and a count.
const LEAST_HOME_BYTES: usize = 26;
/// The least bytes one kind of thing takes.
const LEAST_STACK_BYTES: usize = 2;

/// A house a player owns and what they keep there.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct KeptHome {
    /// The latitude of its front door, in radians.
    pub latitude_rad: f64,
    /// The longitude of its front door, in radians.
    pub longitude_rad: f64,
    /// How high the step before it is, in metres above the ellipsoid.
    pub height_m: f64,
    /// What was paid for it, in cents.
    pub paid_cents: i64,
    /// What is kept there: each kind of thing and how many.
    pub stored: Vec<(String, u32)>,
}

impl KeptHome {
    fn is_sound(&self) -> bool {
        self.latitude_rad.abs() <= std::f64::consts::FRAC_PI_2
            && self.longitude_rad.abs() <= std::f64::consts::PI
            && self.height_m.is_finite()
            && self.paid_cents >= 0
    }
}

/// Writes the houses someone owns.
pub(crate) fn write_homes(to: &mut ByteWriter, homes: &[KeptHome]) {
    let homes = &homes[..homes.len().min(MAX_HOMES)];
    to.varint(homes.len() as u64);
    for home in homes {
        to.f64(home.latitude_rad);
        to.f64(home.longitude_rad);
        to.f64(home.height_m);
        to.signed_varint(home.paid_cents);
        let stored = &home.stored[..home.stored.len().min(MAX_STORED)];
        to.varint(stored.len() as u64);
        for (item, count) in stored {
            to.string(item);
            to.varint(u64::from(*count));
        }
    }
}

/// Reads the houses someone owns: `None` inside when the bytes read but say
/// something that cannot be.
pub(crate) fn read_homes(from: &mut ByteReader<'_>) -> Result<Option<Vec<KeptHome>>, WireError> {
    let count = from.count(LEAST_HOME_BYTES)?;
    if count > MAX_HOMES {
        return Ok(None);
    }
    let mut homes = Vec::with_capacity(count);
    for _ in 0..count {
        let mut home = KeptHome {
            latitude_rad: from.f64()?,
            longitude_rad: from.f64()?,
            height_m: from.f64()?,
            paid_cents: from.signed_varint()?,
            stored: Vec::new(),
        };
        let kinds = from.count(LEAST_STACK_BYTES)?;
        if kinds > MAX_STORED || !home.is_sound() {
            return Ok(None);
        }
        for _ in 0..kinds {
            let item = from.string()?.to_owned();
            let Ok(count) = u32::try_from(from.varint()?) else {
                return Ok(None);
            };
            home.stored.push((item, count));
        }
        homes.push(home);
    }
    Ok(Some(homes))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_house_that_cannot_be_is_told_from_one_that_can() {
        let sound = KeptHome {
            latitude_rad: 0.59,
            longitude_rad: -2.07,
            height_m: 12.0,
            paid_cents: 84_000,
            stored: vec![("bat".to_owned(), 1), ("rubber-balls".to_owned(), 60)],
        };
        let back = |home: &KeptHome| {
            let mut w = ByteWriter::new();
            write_homes(&mut w, std::slice::from_ref(home));
            read_homes(&mut ByteReader::new(&w.into_bytes())).unwrap()
        };
        assert_eq!(back(&sound), Some(vec![sound.clone()]));
        for spoil in [
            |home: &mut KeptHome| home.latitude_rad = 4.0,
            |home: &mut KeptHome| home.height_m = f64::NAN,
            |home: &mut KeptHome| home.paid_cents = -1,
        ] {
            let mut odd = sound.clone();
            spoil(&mut odd);
            assert_eq!(back(&odd), None);
        }
    }
}
