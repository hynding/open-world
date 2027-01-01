//! What a player's use control would do something with, for a client to draw a frame round.

use crate::NetId;
use ow_math::DVec3;
use ow_wire::{ByteReader, ByteWriter, WireError};
use std::f32::consts::TAU;

/// The steps a place, a size and a heading are sent in: metres, metres and radians.
const PLACE_STEP_M: f64 = 0.02;
const SIZE_STEP_M: f32 = 0.05;
const HEADING_STEP_RAD: f32 = TAU / 256.0;

/// The one thing that the prompt of a player is about.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Offered {
    /// Something the client is shown anyway, as large as that is.
    Thing(NetId),
    /// A part of what always stands there.
    Place(OfferedPlace),
}

/// The space that a part of the surroundings takes up.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct OfferedPlace {
    /// The middle of its foot, in Earth-centred metres.
    pub foot: DVec3,
    /// The compass direction it faces, in radians clockwise from north.
    pub heading_rad: f32,
    /// How wide, how high and how deep it is, in metres, 12.75 at most.
    pub size_m: [f32; 3],
}

impl Offered {
    /// Writes what is offered, or that nothing is.
    pub(crate) fn write(offered: Option<Self>, w: &mut ByteWriter) {
        match offered {
            None => w.u8(0),
            Some(Self::Thing(id)) => {
                w.u8(1);
                w.varint(id.0);
            }
            Some(Self::Place(place)) => {
                w.u8(2);
                for part in place.foot.to_array() {
                    w.signed_varint((part / PLACE_STEP_M).round() as i64);
                }
                let turned = place.heading_rad.rem_euclid(TAU) / HEADING_STEP_RAD;
                // A whole turn is none at all.
                w.u8((turned.round() as u32 % 256) as u8);
                for side_m in place.size_m {
                    w.u8((side_m / SIZE_STEP_M).round() as u8);
                }
            }
        }
    }

    /// Reads what [`Offered::write`] wrote.
    pub(crate) fn read(r: &mut ByteReader<'_>) -> Result<Option<Self>, WireError> {
        Ok(match r.u8()? {
            0 => None,
            1 => Some(Self::Thing(NetId(r.varint()?))),
            _ => {
                let mut part = || Ok(r.signed_varint()? as f64 * PLACE_STEP_M);
                let foot = DVec3::new(part()?, part()?, part()?);
                let heading_rad = f32::from(r.u8()?) * HEADING_STEP_RAD;
                let mut side = || Ok(f32::from(r.u8()?) * SIZE_STEP_M);
                Some(Self::Place(OfferedPlace {
                    foot,
                    heading_rad,
                    size_m: [side()?, side()?, side()?],
                }))
            }
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn there_and_back(offered: Option<Offered>) -> (usize, Option<Offered>) {
        let mut w = ByteWriter::new();
        Offered::write(offered, &mut w);
        let bytes = w.into_bytes();
        let read = Offered::read(&mut ByteReader::new(&bytes)).expect("it reads");
        (bytes.len(), read)
    }

    #[test]
    fn what_is_offered_arrives_to_within_a_hand_in_a_few_bytes() {
        assert_eq!(there_and_back(None), (1, None));
        let car = Some(Offered::Thing(NetId(1_300)));
        assert_eq!(there_and_back(car), (3, car));
        let place = OfferedPlace {
            foot: DVec3::new(-2_518_000.37, -4_660_000.91, 3_547_000.13),
            heading_rad: TAU - 0.003,
            size_m: [1.7, 0.85, 0.55],
        };
        let (bytes, read) = there_and_back(Some(Offered::Place(place)));
        let Some(Offered::Place(read)) = read else {
            panic!("a place arrives as one");
        };
        assert!(bytes <= 20, "{bytes} bytes");
        assert!(read.foot.distance(place.foot) < 0.02);
        let off_rad = (read.heading_rad - place.heading_rad).rem_euclid(TAU);
        assert!(off_rad.min(TAU - off_rad) < 0.02);
        for (read_m, side_m) in read.size_m.iter().zip(place.size_m) {
            assert!((read_m - side_m).abs() < 0.026);
        }
    }

    #[test]
    fn what_is_cut_short_is_refused() {
        assert!(Offered::read(&mut ByteReader::new(&[1])).is_err());
        assert!(Offered::read(&mut ByteReader::new(&[2, 8, 8])).is_err());
    }
}
