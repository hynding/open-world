//! Writing values to a byte buffer.

/// Appends values to a growing byte buffer in little-endian order.
#[derive(Debug, Default, Clone)]
pub struct ByteWriter {
    bytes: Vec<u8>,
}

impl ByteWriter {
    /// Starts an empty buffer.
    pub fn new() -> Self {
        Self::default()
    }

    /// Starts an empty buffer with room for so many bytes.
    pub fn with_room(room: usize) -> Self {
        Self {
            bytes: Vec::with_capacity(room),
        }
    }

    /// Finishes writing and returns the bytes.
    pub fn into_bytes(self) -> Vec<u8> {
        self.bytes
    }

    /// The number of bytes written so far.
    pub fn len(&self) -> usize {
        self.bytes.len()
    }

    /// True when nothing has been written.
    pub fn is_empty(&self) -> bool {
        self.bytes.is_empty()
    }

    /// Writes one byte.
    pub fn u8(&mut self, v: u8) {
        self.bytes.push(v);
    }

    /// Writes a boolean as one byte.
    pub fn bool(&mut self, v: bool) {
        self.u8(u8::from(v));
    }

    /// Writes a fixed-width 16-bit unsigned integer.
    pub fn u16(&mut self, v: u16) {
        self.bytes.extend_from_slice(&v.to_le_bytes());
    }

    /// Writes a fixed-width 32-bit unsigned integer.
    pub fn u32(&mut self, v: u32) {
        self.bytes.extend_from_slice(&v.to_le_bytes());
    }

    /// Writes a fixed-width 64-bit unsigned integer.
    pub fn u64(&mut self, v: u64) {
        self.bytes.extend_from_slice(&v.to_le_bytes());
    }

    /// Writes an unsigned integer in one to ten bytes, shorter for small values.
    pub fn varint(&mut self, mut v: u64) {
        while v >= 0x80 {
            self.u8((v as u8 & 0x7F) | 0x80);
            v >>= 7;
        }
        self.u8(v as u8);
    }

    /// Writes a signed integer as a zigzag varint, so small magnitudes stay short.
    pub fn signed_varint(&mut self, v: i64) {
        self.varint(((v << 1) ^ (v >> 63)) as u64);
    }

    /// Writes a 32-bit float.
    pub fn f32(&mut self, v: f32) {
        self.bytes.extend_from_slice(&v.to_le_bytes());
    }

    /// Writes a 32-bit float in one to five bytes: one for 0, three for 1 and
    /// other round numbers, and five where every digit counts. It is for
    /// numbers that are mostly 0 or 1.
    pub fn short_f32(&mut self, v: f32) {
        self.varint(u64::from(v.to_bits().swap_bytes()));
    }

    /// Writes a 64-bit float.
    pub fn f64(&mut self, v: f64) {
        self.bytes.extend_from_slice(&v.to_le_bytes());
    }

    /// Writes a length-prefixed block of bytes.
    pub fn bytes(&mut self, v: &[u8]) {
        self.varint(v.len() as u64);
        self.bytes.extend_from_slice(v);
    }

    /// Writes a length-prefixed UTF-8 string.
    pub fn string(&mut self, v: &str) {
        self.bytes(v.as_bytes());
    }
}

#[cfg(test)]
mod tests {
    use crate::{ByteReader, ByteWriter};

    #[test]
    fn a_short_float_is_the_very_same_and_short_when_it_is_round() {
        for (value, bytes) in [
            (0.0_f32, 1),
            (1.0, 3),
            (-1.0, 3),
            (0.5, 2),
            (0.123_456_79, 5),
            (f32::MAX, 5),
            (f32::INFINITY, 3),
        ] {
            let mut w = ByteWriter::new();
            w.short_f32(value);
            let written = w.into_bytes();
            assert!(written.len() <= bytes, "{value} took {}", written.len());
            let read = ByteReader::new(&written).short_f32().unwrap();
            assert_eq!(read.to_bits(), value.to_bits());
        }
        let too_long = [0xFF; 9];
        assert!(ByteReader::new(&too_long).short_f32().is_err());
    }
}
