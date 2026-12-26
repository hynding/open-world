//! What is in a car's tank, and what has been fitted to it.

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
}

impl Default for CarFit {
    /// A full tank, and the parts it was made with.
    fn default() -> Self {
        Self {
            fuel: 1.0,
            stages: [0; 3],
        }
    }
}

impl CarFit {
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
        };
        for stage in &mut fit.stages {
            *stage = from.u8()?;
        }
        Ok((0.0..=1.0).contains(&fit.fuel).then_some(fit))
    }
}
