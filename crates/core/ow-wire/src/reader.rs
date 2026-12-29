//! Reading values back from bytes, with every length checked.

use crate::MAX_BLOCK_BYTES;
use std::fmt;

/// Why a read failed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WireError {
    /// The input ended before the value did.
    UnexpectedEnd,
    /// A varint ran past ten bytes.
    VarintTooLong,
    /// A length prefix was larger than the limit or the remaining input.
    BlockTooLarge(u64),
    /// A string was not valid UTF-8.
    InvalidUtf8,
    /// A tag byte did not name any known variant.
    UnknownTag(u8),
    /// The data was written by a format version this reader does not accept.
    UnsupportedVersion(u32),
    /// The leading magic bytes did not match the expected format.
    WrongMagic,
}

impl fmt::Display for WireError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnexpectedEnd => write!(f, "input ended before the value was complete"),
            Self::VarintTooLong => write!(f, "variable-length integer is longer than ten bytes"),
            Self::BlockTooLarge(n) => write!(f, "block of {n} bytes is larger than allowed"),
            Self::InvalidUtf8 => write!(f, "string is not valid UTF-8"),
            Self::UnknownTag(t) => write!(f, "unknown tag {t}"),
            Self::UnsupportedVersion(v) => write!(f, "format version {v} is not supported"),
            Self::WrongMagic => write!(f, "data does not start with the expected format marker"),
        }
    }
}

impl std::error::Error for WireError {}

/// Reads values from a byte slice in the order a [`crate::ByteWriter`] wrote them.
#[derive(Debug, Clone)]
pub struct ByteReader<'a> {
    bytes: &'a [u8],
    position: usize,
}

impl<'a> ByteReader<'a> {
    /// Starts reading at the beginning of `bytes`.
    pub fn new(bytes: &'a [u8]) -> Self {
        Self { bytes, position: 0 }
    }

    /// The number of bytes not yet read.
    pub fn remaining(&self) -> usize {
        self.bytes.len() - self.position
    }

    /// True when every byte has been read.
    pub fn is_finished(&self) -> bool {
        self.remaining() == 0
    }

    fn take(&mut self, count: usize) -> Result<&'a [u8], WireError> {
        let end = self
            .position
            .checked_add(count)
            .ok_or(WireError::UnexpectedEnd)?;
        let slice = self
            .bytes
            .get(self.position..end)
            .ok_or(WireError::UnexpectedEnd)?;
        self.position = end;
        Ok(slice)
    }

    fn array<const N: usize>(&mut self) -> Result<[u8; N], WireError> {
        let mut out = [0u8; N];
        out.copy_from_slice(self.take(N)?);
        Ok(out)
    }

    /// Reads one byte.
    pub fn u8(&mut self) -> Result<u8, WireError> {
        Ok(self.array::<1>()?[0])
    }

    /// Reads a boolean. Any non-zero byte is true.
    pub fn bool(&mut self) -> Result<bool, WireError> {
        Ok(self.u8()? != 0)
    }

    /// Reads a fixed-width 16-bit unsigned integer.
    pub fn u16(&mut self) -> Result<u16, WireError> {
        Ok(u16::from_le_bytes(self.array()?))
    }

    /// Reads a fixed-width 32-bit unsigned integer.
    pub fn u32(&mut self) -> Result<u32, WireError> {
        Ok(u32::from_le_bytes(self.array()?))
    }

    /// Reads a fixed-width 64-bit unsigned integer.
    pub fn u64(&mut self) -> Result<u64, WireError> {
        Ok(u64::from_le_bytes(self.array()?))
    }

    /// Reads a variable-length unsigned integer.
    pub fn varint(&mut self) -> Result<u64, WireError> {
        let mut value = 0u64;
        for shift in (0..70).step_by(7) {
            let byte = self.u8()?;
            if shift == 63 && byte > 1 {
                return Err(WireError::VarintTooLong);
            }
            value |= u64::from(byte & 0x7F) << shift;
            if byte & 0x80 == 0 {
                return Ok(value);
            }
        }
        Err(WireError::VarintTooLong)
    }

    /// Reads a zigzag-encoded signed integer.
    pub fn signed_varint(&mut self) -> Result<i64, WireError> {
        let raw = self.varint()?;
        Ok(((raw >> 1) as i64) ^ -((raw & 1) as i64))
    }

    /// Reads a 32-bit float.
    pub fn f32(&mut self) -> Result<f32, WireError> {
        Ok(f32::from_le_bytes(self.array()?))
    }

    /// Reads a 32-bit float that was written short.
    pub fn short_f32(&mut self) -> Result<f32, WireError> {
        let bits = u32::try_from(self.varint()?).map_err(|_| WireError::VarintTooLong)?;
        Ok(f32::from_bits(bits.swap_bytes()))
    }

    /// Reads a 64-bit float.
    pub fn f64(&mut self) -> Result<f64, WireError> {
        Ok(f64::from_le_bytes(self.array()?))
    }

    /// Reads a count of items that each take at least `min_item_bytes`, refusing
    /// counts that could not fit in the remaining input.
    pub fn count(&mut self, min_item_bytes: usize) -> Result<usize, WireError> {
        let raw = self.varint()?;
        let limit = self.remaining() / min_item_bytes.max(1);
        if raw > limit as u64 {
            Err(WireError::BlockTooLarge(raw))
        } else {
            Ok(raw as usize)
        }
    }

    /// Reads a length-prefixed block of bytes, however long, that this same
    /// program wrote. What comes from anybody else is read by
    /// [`ByteReader::bytes`].
    pub fn own_bytes(&mut self) -> Result<&'a [u8], WireError> {
        let len = self.count(1)?;
        self.take(len)
    }

    /// Reads a length-prefixed block of bytes.
    pub fn bytes(&mut self) -> Result<&'a [u8], WireError> {
        let len = self.varint()?;
        if len > MAX_BLOCK_BYTES as u64 || len > self.remaining() as u64 {
            return Err(WireError::BlockTooLarge(len));
        }
        self.take(len as usize)
    }

    /// Reads a length-prefixed UTF-8 string.
    pub fn string(&mut self) -> Result<&'a str, WireError> {
        std::str::from_utf8(self.bytes()?).map_err(|_| WireError::InvalidUtf8)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ByteWriter;

    #[test]
    fn only_ones_own_blocks_may_be_very_long() {
        let block = vec![7; MAX_BLOCK_BYTES + 1];
        let mut w = ByteWriter::with_room(block.len() + 10);
        w.bytes(&block);
        let bytes = w.into_bytes();
        assert!(ByteReader::new(&bytes).bytes().is_err());
        assert_eq!(ByteReader::new(&bytes).own_bytes().unwrap(), block);
        assert!(ByteReader::new(&bytes[..9]).own_bytes().is_err());
    }

    #[test]
    fn every_kind_of_value_round_trips() {
        let mut w = ByteWriter::new();
        w.u8(7);
        w.bool(true);
        w.u16(65_000);
        w.u32(4_000_000_000);
        w.u64(u64::MAX);
        w.varint(300);
        w.signed_varint(-12345);
        w.f32(1.5);
        w.f64(-2.25);
        w.bytes(&[1, 2, 3]);
        w.string("Santa Monica");
        let bytes = w.into_bytes();
        let mut r = ByteReader::new(&bytes);
        assert_eq!(r.u8().unwrap(), 7);
        assert!(r.bool().unwrap());
        assert_eq!(r.u16().unwrap(), 65_000);
        assert_eq!(r.u32().unwrap(), 4_000_000_000);
        assert_eq!(r.u64().unwrap(), u64::MAX);
        assert_eq!(r.varint().unwrap(), 300);
        assert_eq!(r.signed_varint().unwrap(), -12345);
        assert_eq!(r.f32().unwrap(), 1.5);
        assert_eq!(r.f64().unwrap(), -2.25);
        assert_eq!(r.bytes().unwrap(), &[1, 2, 3]);
        assert_eq!(r.string().unwrap(), "Santa Monica");
        assert!(r.is_finished());
    }

    #[test]
    fn varints_round_trip_at_the_edges() {
        for v in [
            0u64,
            1,
            127,
            128,
            16_383,
            16_384,
            u64::from(u32::MAX),
            u64::MAX,
        ] {
            let mut w = ByteWriter::new();
            w.varint(v);
            assert_eq!(ByteReader::new(&w.into_bytes()).varint().unwrap(), v);
        }
        for v in [0i64, -1, 1, i64::MIN, i64::MAX] {
            let mut w = ByteWriter::new();
            w.signed_varint(v);
            assert_eq!(ByteReader::new(&w.into_bytes()).signed_varint().unwrap(), v);
        }
    }

    #[test]
    fn truncated_and_hostile_input_is_rejected() {
        assert_eq!(ByteReader::new(&[]).u8(), Err(WireError::UnexpectedEnd));
        assert_eq!(
            ByteReader::new(&[1, 2]).u32(),
            Err(WireError::UnexpectedEnd)
        );
        assert_eq!(
            ByteReader::new(&[0xFF; 11]).varint(),
            Err(WireError::VarintTooLong)
        );
        // A length prefix that claims far more than is present.
        assert!(matches!(
            ByteReader::new(&[0xFF, 0xFF, 0x03, 1]).bytes(),
            Err(WireError::BlockTooLarge(_))
        ));
        assert!(matches!(
            ByteReader::new(&[200, 1]).count(4),
            Err(WireError::BlockTooLarge(_))
        ));
        assert_eq!(
            ByteReader::new(&[2, 0xC3, 0x28]).string(),
            Err(WireError::InvalidUtf8)
        );
    }

    #[test]
    fn random_bytes_never_panic() {
        let mut state = 0x1234_5678_9ABC_DEF0u64;
        for _ in 0..2_000 {
            let mut data = Vec::new();
            for _ in 0..(state % 24) {
                state = state
                    .wrapping_mul(6_364_136_223_846_793_005)
                    .wrapping_add(1_442_695_040_888_963_407);
                data.push((state >> 56) as u8);
            }
            let mut r = ByteReader::new(&data);
            let _ = r.varint();
            let _ = r.string();
            let _ = r.count(8);
            let _ = r.f64();
        }
    }
}
