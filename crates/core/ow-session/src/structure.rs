//! What players have built by hand, as a save is told of it.

use ow_wire::{ByteReader, ByteWriter, WireError};

/// The most structures a save may be said to have, and the most panels in one.
const MAX_STRUCTURES: usize = 1_024;
const MAX_PANELS: usize = 65_536;
/// The least bytes a structure takes, and what a panel takes.
const LEAST_BYTES: usize = 33;
const PANEL_BYTES: usize = 4;

/// Panels that lie on one grid.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct KeptStructure {
    /// The latitude of the grid's first corner, in radians.
    pub latitude_rad: f64,
    /// Its longitude, in radians.
    pub longitude_rad: f64,
    /// How high it is, in metres above the ellipsoid.
    pub height_m: f64,
    /// The way ahead on the grid, in radians clockwise from north.
    pub heading_rad: f64,
    /// Its panels, each in the four bytes of `ow_carpentry::Piece`.
    pub panels: Vec<[u8; PANEL_BYTES]>,
}

impl KeptStructure {
    fn is_sound(&self) -> bool {
        self.latitude_rad.abs() <= std::f64::consts::FRAC_PI_2
            && self.longitude_rad.abs() <= std::f64::consts::PI
            && self.height_m.is_finite()
            && self.heading_rad.is_finite()
    }
}

/// Writes what has been built.
pub(crate) fn write_structures(to: &mut ByteWriter, all: &[KeptStructure]) {
    let all = &all[..all.len().min(MAX_STRUCTURES)];
    to.varint(all.len() as u64);
    for one in all {
        to.f64(one.latitude_rad);
        to.f64(one.longitude_rad);
        to.f64(one.height_m);
        to.f64(one.heading_rad);
        let panels = &one.panels[..one.panels.len().min(MAX_PANELS)];
        to.varint(panels.len() as u64);
        for byte in panels.as_flattened() {
            to.u8(*byte);
        }
    }
}

/// Reads what has been built: `None` inside when the bytes read but say something that
/// cannot be.
pub(crate) fn read_structures(
    from: &mut ByteReader<'_>,
) -> Result<Option<Vec<KeptStructure>>, WireError> {
    let count = from.count(LEAST_BYTES)?;
    if count > MAX_STRUCTURES {
        return Ok(None);
    }
    let mut all = Vec::with_capacity(count);
    for _ in 0..count {
        let mut one = KeptStructure {
            latitude_rad: from.f64()?,
            longitude_rad: from.f64()?,
            height_m: from.f64()?,
            heading_rad: from.f64()?,
            panels: Vec::new(),
        };
        let panels = from.count(PANEL_BYTES)?;
        if panels > MAX_PANELS || !one.is_sound() {
            return Ok(None);
        }
        for _ in 0..panels {
            one.panels
                .push([from.u8()?, from.u8()?, from.u8()?, from.u8()?]);
        }
        all.push(one);
    }
    Ok(Some(all))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_structure_that_cannot_be_is_told_from_one_that_can() {
        let sound = KeptStructure {
            latitude_rad: 0.59,
            longitude_rad: -2.07,
            height_m: -31.5,
            heading_rad: 0.25,
            panels: vec![[0, 0, 0, 0], [5, 1, 255, 2]],
        };
        let back = |one: &KeptStructure| {
            let mut w = ByteWriter::new();
            write_structures(&mut w, std::slice::from_ref(one));
            read_structures(&mut ByteReader::new(&w.into_bytes())).unwrap()
        };
        assert_eq!(back(&sound), Some(vec![sound.clone()]));
        for spoil in [
            |one: &mut KeptStructure| one.latitude_rad = 4.0,
            |one: &mut KeptStructure| one.height_m = f64::NAN,
            |one: &mut KeptStructure| one.heading_rad = f64::INFINITY,
        ] {
            let mut odd = sound.clone();
            spoil(&mut odd);
            assert_eq!(back(&odd), None);
        }
    }
}
