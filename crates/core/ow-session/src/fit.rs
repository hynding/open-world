//! What is in a car's tank, what has been fitted to it and what has come off it.

use ow_vehicles::Parts;
use ow_wire::{ByteReader, ByteWriter, WireError};

/// What a car carries of its own that is not its strength or its colour.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CarFit {
    /// How full its tank is, 0 to 1.
    pub fuel: f32,
    /// How far its engine, its brakes and its tyres have been made better,
    /// in stages from 0 for as it was made. While its tyres are flat the
    /// highest bit of theirs is set.
    pub stages: [u8; 3],
    /// Which of its parts hang loose or are gone.
    pub parts: Parts,
    /// How dirty it is, 0 to 1.
    pub dirt: f32,
}

impl Default for CarFit {
    /// A full tank, and all the parts it was made with.
    fn default() -> Self {
        Self {
            fuel: 1.0,
            stages: [0; 3],
            parts: Parts::WHOLE,
            dirt: 0.0,
        }
    }
}

impl CarFit {
    /// Writes the tank and the stages. The parts and the dirt are written apart, by
    /// [`write_parts`] and [`write_dirt`], where a save has room for them.
    pub(crate) fn write(&self, to: &mut ByteWriter) {
        to.f32(self.fuel);
        for stage in self.stages {
            to.u8(stage);
        }
    }

    /// Reads it back. `None` inside when the tank is not a share.
    pub(crate) fn read(from: &mut ByteReader<'_>) -> Result<Option<Self>, WireError> {
        let mut fit = Self {
            fuel: from.f32()?,
            stages: [0; 3],
            parts: Parts::WHOLE,
            dirt: 0.0,
        };
        for stage in &mut fit.stages {
            *stage = from.u8()?;
        }
        Ok((0.0..=1.0).contains(&fit.fuel).then_some(fit))
    }
}

/// Writes how dirty a vehicle is.
pub(crate) fn write_dirt(to: &mut ByteWriter, dirt: f32) {
    to.f32(dirt);
}

/// Reads it back. `None` inside when it is not a share.
pub(crate) fn read_dirt(from: &mut ByteReader<'_>) -> Result<Option<f32>, WireError> {
    let dirt = from.f32()?;
    Ok((0.0..=1.0).contains(&dirt).then_some(dirt))
}

/// Writes which parts of a vehicle hang loose or are gone.
pub(crate) fn write_parts(to: &mut ByteWriter, parts: Parts) {
    to.varint(u64::from(parts.bits()));
}

/// Reads them back. `None` inside when no part can be like that.
pub(crate) fn read_parts(from: &mut ByteReader<'_>) -> Result<Option<Parts>, WireError> {
    let bits = u32::try_from(from.varint()?).ok();
    Ok(bits.and_then(Parts::from_bits))
}
