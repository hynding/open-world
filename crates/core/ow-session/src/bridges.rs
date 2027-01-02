//! Which parts of bridges are down, as a server tells its players, and as a saved game keeps
//! them.
//!
//! Whoever draws the town takes the same parts out of the same tiles as the server does. What
//! has become of them is an object like any other.

use ow_built::BridgePart;
use ow_wire::{ByteReader, ByteWriter, WireError};

/// The first bytes of a [`BridgesDown`].
pub const BRIDGES_MAGIC: [u8; 4] = *b"OWBD";
/// The version of the message this build writes and reads.
pub const BRIDGES_FORMAT_VERSION: u32 = 1;
/// The most parts that are down at once.
pub const MAX_PARTS_DOWN: usize = 512;
/// The least bytes a part takes that is kept: its kind, two widths, how many points, two of
/// those and when it fell.
const LEAST_PART_BYTES: usize = 1 + 2 * 4 + 1 + 2 * 20 + 8;

/// The parts of bridges that are down from now on.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct BridgesDown {
    /// All of them.
    pub down: Vec<BridgePart>,
}

impl BridgesDown {
    /// Encodes the message to bytes.
    pub fn encode(&self) -> Vec<u8> {
        let mut w = ByteWriter::new();
        for byte in BRIDGES_MAGIC {
            w.u8(byte);
        }
        w.varint(u64::from(BRIDGES_FORMAT_VERSION));
        let down = self.down.get(..MAX_PARTS_DOWN).unwrap_or(&self.down);
        w.varint(down.len() as u64);
        for part in down {
            part.write(&mut w);
        }
        w.into_bytes()
    }

    /// Decodes the message, rejecting anything malformed.
    pub fn decode(bytes: &[u8]) -> Result<Self, WireError> {
        let mut r = ByteReader::new(bytes);
        for expected in BRIDGES_MAGIC {
            if r.u8()? != expected {
                return Err(WireError::WrongMagic);
            }
        }
        let version = r.varint()?;
        if version != u64::from(BRIDGES_FORMAT_VERSION) {
            return Err(WireError::UnsupportedVersion(
                version.min(u64::from(u32::MAX)) as u32,
            ));
        }
        let count = r.count(LEAST_PART_BYTES - 8)?;
        if count > MAX_PARTS_DOWN {
            return Err(WireError::BlockTooLarge(count as u64));
        }
        let down = (0..count)
            .map(|_| BridgePart::read(&mut r))
            .collect::<Result<_, _>>()?;
        if !r.is_finished() {
            return Err(WireError::BlockTooLarge(r.remaining() as u64));
        }
        Ok(Self { down })
    }
}

/// A part of a bridge that is down, as a saved game keeps it.
#[derive(Debug, Clone, PartialEq)]
pub struct KeptPart {
    /// Which one.
    pub part: BridgePart,
    /// The moment of the world's clock when it fell, in seconds.
    pub since_s: f64,
}

pub(crate) fn write_spans(to: &mut ByteWriter, parts: &[KeptPart]) {
    let parts = parts.get(..MAX_PARTS_DOWN).unwrap_or(parts);
    to.varint(parts.len() as u64);
    for KeptPart { part, since_s } in parts {
        part.write(to);
        to.f64(*since_s);
    }
}

/// Reads them back. `None` is for one that cannot be.
pub(crate) fn read_spans(from: &mut ByteReader<'_>) -> Result<Option<Vec<KeptPart>>, WireError> {
    let count = from.count(LEAST_PART_BYTES)?;
    if count > MAX_PARTS_DOWN {
        return Ok(None);
    }
    let mut parts = Vec::with_capacity(count);
    for _ in 0..count {
        let part = BridgePart::read(from)?;
        let since_s = from.f64()?;
        if !since_s.is_finite() {
            return Ok(None);
        }
        parts.push(KeptPart { part, since_s });
    }
    Ok(Some(parts))
}

#[cfg(test)]
pub(crate) fn example() -> Vec<KeptPart> {
    use ow_built::{GeoPoint, RoadKind};
    let line = [(-118.49, 34.01, 12.0), (-118.4898, 34.0101, 12.5)];
    let part = BridgePart {
        line: line
            .map(|(longitude, latitude, height_m)| (GeoPoint::new(longitude, latitude), height_m))
            .to_vec(),
        half_wide_m: 6.5,
        road_m: 9.0,
        kind: RoadKind::Major,
    };
    vec![KeptPart {
        part,
        since_s: 1.7e9,
    }]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{MessageKind, message_kind};

    #[test]
    fn it_comes_back_and_half_of_it_does_not() {
        let down = example().into_iter().map(|kept| kept.part).collect();
        for told in [BridgesDown::default(), BridgesDown { down }] {
            let bytes = told.encode();
            assert_eq!(message_kind(&bytes), Some(MessageKind::Bridges));
            assert_eq!(BridgesDown::decode(&bytes), Ok(told));
            for end in 0..bytes.len() {
                assert!(BridgesDown::decode(&bytes[..end]).is_err());
            }
        }
    }
}
