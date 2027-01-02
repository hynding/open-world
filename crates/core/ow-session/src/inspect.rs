//! Looking at a thing of the world while it runs, and the lines of the console, between a
//! client and its server.
//!
//! A client says where its player looks, or passes on a line they typed. The server finds
//! what is there, and decides by itself who may see and change what.

use crate::{NetId, Offered, OfferedPlace};
use ow_inspect::{MOST_LINE_BYTES, Readout};
use ow_math::{DVec3, Vec3};
use ow_wire::{ByteReader, ByteWriter, WireError};

/// The first bytes of an [`Inspection`].
pub const INSPECT_MAGIC: [u8; 4] = *b"OWIQ";
/// The version of the message this build writes and reads.
pub const INSPECT_FORMAT_VERSION: u32 = 1;
/// The most lines of an answer.
pub const MOST_SAID_LINES: usize = 64;

/// What a server tells of the thing somebody looks at.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Shown {
    /// What it is and does. `None` where nothing is.
    pub readout: Option<Readout>,
    /// Where it is, for a frame round it. What a client is not shown has none.
    pub mark: Option<Offered>,
    /// Whether it stays what is told of, wherever the player looks.
    pub is_kept: bool,
}

/// Word between a client and its server about looking at things.
#[derive(Debug, Clone, PartialEq)]
pub enum Inspection {
    /// A client asks what its player looks at.
    Look {
        /// Where they look from, in Earth-centred metres.
        eye: DVec3,
        /// Which way, one metre long.
        along: Vec3,
    },
    /// A client passes on a line for the console.
    Line(String),
    /// The player looks at nothing any more.
    Close,
    /// The server tells of a thing.
    Shown(Shown),
    /// The server answers a line.
    Said(Vec<String>),
}

fn write_mark(mark: Option<Offered>, w: &mut ByteWriter) {
    match mark {
        None => w.u8(0),
        Some(Offered::Thing(id)) => {
            w.u8(1);
            w.varint(id.0);
        }
        Some(Offered::Place(place)) => {
            w.u8(2);
            for part in place.foot.to_array() {
                w.f64(part);
            }
            w.f32(place.heading_rad);
            for side_m in place.size_m {
                w.f32(side_m);
            }
        }
    }
}

fn read_mark(r: &mut ByteReader<'_>) -> Result<Option<Offered>, WireError> {
    Ok(match r.u8()? {
        0 => None,
        1 => Some(Offered::Thing(NetId(r.varint()?))),
        2 => Some(Offered::Place(OfferedPlace {
            foot: DVec3::new(r.f64()?, r.f64()?, r.f64()?),
            heading_rad: r.f32()?,
            size_m: [r.f32()?, r.f32()?, r.f32()?],
        })),
        other => return Err(WireError::UnknownTag(other)),
    })
}

impl Inspection {
    /// Encodes the message to bytes.
    pub fn encode(&self) -> Vec<u8> {
        let mut w = ByteWriter::new();
        for byte in INSPECT_MAGIC {
            w.u8(byte);
        }
        w.varint(u64::from(INSPECT_FORMAT_VERSION));
        match self {
            Self::Look { eye, along } => {
                w.u8(0);
                for part in eye.to_array() {
                    w.f64(part);
                }
                for part in along.to_array() {
                    w.f32(part);
                }
            }
            Self::Line(line) => {
                w.u8(1);
                w.string(line);
            }
            Self::Close => w.u8(2),
            Self::Shown(shown) => {
                w.u8(3);
                w.bool(shown.is_kept);
                write_mark(shown.mark, &mut w);
                w.bool(shown.readout.is_some());
                if let Some(readout) = &shown.readout {
                    readout.write(&mut w);
                }
            }
            Self::Said(lines) => {
                w.u8(4);
                w.varint(lines.len().min(MOST_SAID_LINES) as u64);
                for line in lines.iter().take(MOST_SAID_LINES) {
                    w.string(line);
                }
            }
        }
        w.into_bytes()
    }

    /// Decodes the message, rejecting anything malformed.
    pub fn decode(bytes: &[u8]) -> Result<Self, WireError> {
        let mut r = ByteReader::new(bytes);
        for expected in INSPECT_MAGIC {
            if r.u8()? != expected {
                return Err(WireError::WrongMagic);
            }
        }
        let version = r.varint()?;
        if version != u64::from(INSPECT_FORMAT_VERSION) {
            return Err(WireError::UnsupportedVersion(
                version.min(u64::from(u32::MAX)) as u32,
            ));
        }
        let message = match r.u8()? {
            0 => Self::Look {
                eye: DVec3::new(r.f64()?, r.f64()?, r.f64()?),
                along: Vec3::new(r.f32()?, r.f32()?, r.f32()?),
            },
            1 => {
                let line = r.string()?;
                if line.len() > MOST_LINE_BYTES {
                    return Err(WireError::BlockTooLarge(line.len() as u64));
                }
                Self::Line(line.to_owned())
            }
            2 => Self::Close,
            3 => Self::Shown(Shown {
                is_kept: r.bool()?,
                mark: read_mark(&mut r)?,
                readout: if r.bool()? {
                    Some(Readout::read(&mut r)?)
                } else {
                    None
                },
            }),
            4 => {
                let count = r.count(1)?;
                if count > MOST_SAID_LINES {
                    return Err(WireError::BlockTooLarge(count as u64));
                }
                let mut lines = Vec::with_capacity(count);
                for _ in 0..count {
                    lines.push(r.string()?.to_owned());
                }
                Self::Said(lines)
            }
            other => return Err(WireError::UnknownTag(other)),
        };
        if !r.is_finished() {
            return Err(WireError::BlockTooLarge(r.remaining() as u64));
        }
        Ok(message)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_message_comes_back_and_half_of_one_does_not() {
        let mut readout = Readout::of("a bus", "stands");
        readout.because("people get on");
        let place = Offered::Place(OfferedPlace {
            foot: DVec3::new(-2.5e6, -4.6e6, 3.5e6),
            heading_rad: 1.25,
            size_m: [20.0, 9.5, 14.0],
        });
        let shown = |mark, readout| {
            Inspection::Shown(Shown {
                readout,
                mark,
                is_kept: true,
            })
        };
        for message in [
            Inspection::Look {
                eye: DVec3::new(1.0, 2.0, 3.0),
                along: Vec3::new(0.0, 1.0, 0.0),
            },
            Inspection::Line("set fuel 1".to_owned()),
            Inspection::Close,
            shown(None, None),
            shown(Some(Offered::Thing(NetId(7))), Some(readout.clone())),
            shown(Some(place), Some(readout)),
            Inspection::Said(vec!["Done".to_owned(), String::new()]),
        ] {
            let bytes = message.encode();
            assert_eq!(Inspection::decode(&bytes), Ok(message));
            for end in 0..bytes.len() {
                assert!(Inspection::decode(&bytes[..end]).is_err());
            }
        }
    }

    #[test]
    fn nobody_sends_a_book() {
        let line = Inspection::Line("a".repeat(MOST_LINE_BYTES + 1));
        assert!(Inspection::decode(&line.encode()).is_err());
        let said = Inspection::Said(vec![String::new(); MOST_SAID_LINES * 2]);
        let Ok(Inspection::Said(lines)) = Inspection::decode(&said.encode()) else {
            panic!("what a server says is read");
        };
        assert_eq!(lines.len(), MOST_SAID_LINES);
    }
}
