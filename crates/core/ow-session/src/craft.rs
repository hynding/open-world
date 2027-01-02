//! A motorcycle, a boat or an aircraft as a save has it.

use crate::handover::RideKind;
use ow_vehicles::Parts;
use ow_wire::{ByteReader, ByteWriter, WireError};

/// The most of them a save may hold.
pub const MAX_KEPT_CRAFTS: usize = 32;
/// The bytes one of them takes when its height is not known.
const LEAST_CRAFT_BYTES: usize = 30;

/// Something to ride, sail or fly that a player left near them or by a
/// house of theirs.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct KeptCraft {
    /// What it is.
    pub kind: RideKind,
    /// Its latitude, in radians.
    pub latitude_rad: f64,
    /// Its longitude, in radians.
    pub longitude_rad: f64,
    /// How high what it stands on is, in metres above the ellipsoid. `None`
    /// for what floats or was in the air.
    pub height_m: Option<f64>,
    /// The compass direction it points, in radians.
    pub heading_rad: f64,
    /// How full its tank is, from 0 to 1. Full for what has none.
    pub fuel: f32,
    /// The share of its strength it has left, 0 to 1.
    pub health: f32,
    /// Which of its parts hang loose or are gone.
    pub parts: Parts,
}

impl KeptCraft {
    fn is_sound(&self) -> bool {
        self.latitude_rad.abs() <= std::f64::consts::FRAC_PI_2
            && self.longitude_rad.abs() <= std::f64::consts::PI
            && self.height_m.is_none_or(f64::is_finite)
            && self.heading_rad.is_finite()
            && (0.0..=1.0).contains(&self.fuel)
            && (0.0..=1.0).contains(&self.health)
    }
}

/// Writes what someone rides, sails and flies, but not what has become of it: a save has
/// that further on.
pub(crate) fn write_crafts(to: &mut ByteWriter, crafts: &[KeptCraft]) {
    let crafts = &crafts[..crafts.len().min(MAX_KEPT_CRAFTS)];
    to.varint(crafts.len() as u64);
    for craft in crafts {
        to.u8(craft.kind.tag());
        to.f64(craft.latitude_rad);
        to.f64(craft.longitude_rad);
        to.f64(craft.heading_rad);
        to.f32(craft.fuel);
        to.u8(u8::from(craft.height_m.is_some()));
        if let Some(height_m) = craft.height_m {
            to.f64(height_m);
        }
    }
}

/// Reads what someone rides, sails and flies: `None` inside when the bytes
/// read but say something that cannot be.
pub(crate) fn read_crafts(from: &mut ByteReader<'_>) -> Result<Option<Vec<KeptCraft>>, WireError> {
    let count = from.count(LEAST_CRAFT_BYTES)?;
    if count > MAX_KEPT_CRAFTS {
        return Ok(None);
    }
    let mut crafts = Vec::with_capacity(count);
    for _ in 0..count {
        let Some(kind) = RideKind::of_tag(from.u8()?) else {
            return Ok(None);
        };
        let craft = KeptCraft {
            kind,
            latitude_rad: from.f64()?,
            longitude_rad: from.f64()?,
            heading_rad: from.f64()?,
            fuel: from.f32()?,
            health: 1.0,
            parts: Parts::WHOLE,
            height_m: match from.u8()? {
                0 => None,
                1 => Some(from.f64()?),
                _ => return Ok(None),
            },
        };
        if !craft.is_sound() {
            return Ok(None);
        }
        crafts.push(craft);
    }
    Ok(Some(crafts))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_kind_reads_back_and_one_that_cannot_be_does_not() {
        let sound = KeptCraft {
            kind: RideKind::Motorcycle,
            latitude_rad: 0.59,
            longitude_rad: -2.07,
            height_m: Some(12.0),
            heading_rad: 1.0,
            fuel: 0.25,
            health: 1.0,
            parts: Parts::WHOLE,
        };
        let back = |crafts: &[KeptCraft]| {
            let mut w = ByteWriter::new();
            write_crafts(&mut w, crafts);
            read_crafts(&mut ByteReader::new(&w.into_bytes())).unwrap()
        };
        let all: Vec<KeptCraft> = RideKind::ALL
            .iter()
            .copied()
            .map(|kind| KeptCraft {
                kind,
                height_m: (!kind.floats()).then_some(3.0),
                ..sound
            })
            .collect();
        assert_eq!(back(&all), Some(all.clone()));
        for spoil in [
            |craft: &mut KeptCraft| craft.latitude_rad = 4.0,
            |craft: &mut KeptCraft| craft.height_m = Some(f64::NAN),
            |craft: &mut KeptCraft| craft.heading_rad = f64::INFINITY,
            |craft: &mut KeptCraft| craft.fuel = 1.5,
        ] {
            let mut odd = sound;
            spoil(&mut odd);
            assert_eq!(back(&[odd]), None);
        }
    }
}
