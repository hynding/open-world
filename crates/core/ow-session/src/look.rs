//! What colour a car is, and was made in.

use ow_wire::{ByteReader, ByteWriter, WireError};

/// The colours of a car: red, green and blue, each 0 to 1.
///
/// Both are kept because the kind of car that is drawn follows from the
/// colour it was made in, and a car painted over stays the kind it is.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CarLook {
    /// The colour it was made in.
    pub made_rgb: [f32; 3],
    /// The colour it is now.
    pub now_rgb: [f32; 3],
}

impl CarLook {
    /// A car that is still the colour it was made in.
    pub fn as_made(rgb: [f32; 3]) -> Self {
        Self {
            made_rgb: rgb,
            now_rgb: rgb,
        }
    }

    pub(crate) fn write(&self, to: &mut ByteWriter) {
        for share in self.made_rgb.iter().chain(&self.now_rgb) {
            to.f32(*share);
        }
    }

    /// Reads a look back. `None` inside when a colour is not one.
    pub(crate) fn read(from: &mut ByteReader<'_>) -> Result<Option<Self>, WireError> {
        let mut look = Self::as_made([0.0; 3]);
        for share in look.made_rgb.iter_mut().chain(&mut look.now_rgb) {
            *share = from.f32()?;
        }
        let sound = look
            .made_rgb
            .iter()
            .chain(&look.now_rgb)
            .all(|share| (0.0..=1.0).contains(share));
        Ok(sound.then_some(look))
    }
}
