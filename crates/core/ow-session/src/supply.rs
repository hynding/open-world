//! Which quarters are without power or water, as a server tells its players whenever that
//! changes.
//!
//! A quarter is known by its number ([`Quarter::number`]), and whoever draws the town finds
//! the quarter of whatever shines or runs there themselves.

use ow_assembly::{Cause, Fault};
use ow_built::Supply;
use ow_geo::{Geodetic, Quarter};
use ow_wire::{ByteReader, ByteWriter, WireError};
use std::collections::BTreeSet;

/// The first bytes of a [`SupplyNews`].
pub const SUPPLY_MAGIC: [u8; 4] = *b"OWSY";
/// The version of the message this build writes and reads.
pub const SUPPLY_FORMAT_VERSION: u32 = 1;
/// The most quarters a message names of each: more than a player ever sees of.
pub const MAX_QUARTERS_OUT: usize = 1_024;

/// Where there is no power and no water from now on.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct SupplyNews {
    /// Whether the power is off on the whole map.
    pub is_all_dark: bool,
    /// The quarters without power.
    pub dark: BTreeSet<Quarter>,
    /// The quarters without water.
    pub dry: BTreeSet<Quarter>,
}

impl SupplyNews {
    /// Whether a quarter has power.
    pub fn has_power(&self, quarter: Quarter) -> bool {
        !self.is_all_dark && !self.dark.contains(&quarter)
    }

    /// Whether there is power at a place.
    pub fn has_power_at(&self, place: Geodetic) -> bool {
        !self.is_all_dark && (self.dark.is_empty() || !self.dark.contains(&Quarter::at(place)))
    }

    /// Whether there is water at a place.
    pub fn has_water_at(&self, place: Geodetic) -> bool {
        self.dry.is_empty() || !self.dry.contains(&Quarter::at(place))
    }

    /// Encodes the message to bytes.
    pub fn encode(&self) -> Vec<u8> {
        let mut w = ByteWriter::new();
        for byte in SUPPLY_MAGIC {
            w.u8(byte);
        }
        w.varint(u64::from(SUPPLY_FORMAT_VERSION));
        w.bool(self.is_all_dark);
        for quarters in [&self.dark, &self.dry] {
            w.varint(quarters.len().min(MAX_QUARTERS_OUT) as u64);
            for quarter in quarters.iter().take(MAX_QUARTERS_OUT) {
                w.u64(quarter.number());
            }
        }
        w.into_bytes()
    }

    /// Decodes the message, rejecting anything malformed.
    pub fn decode(bytes: &[u8]) -> Result<Self, WireError> {
        let mut r = ByteReader::new(bytes);
        for expected in SUPPLY_MAGIC {
            if r.u8()? != expected {
                return Err(WireError::WrongMagic);
            }
        }
        let version = r.varint()?;
        if version != u64::from(SUPPLY_FORMAT_VERSION) {
            return Err(WireError::UnsupportedVersion(
                version.min(u64::from(u32::MAX)) as u32,
            ));
        }
        let is_all_dark = r.bool()?;
        let mut quarters = || {
            let count = r.varint()?;
            if count > MAX_QUARTERS_OUT as u64 {
                return Err(WireError::BlockTooLarge(count));
            }
            (0..count)
                .map(|_| {
                    let number = r.u64()?;
                    Quarter::from_number(number).ok_or(WireError::BlockTooLarge(number))
                })
                .collect::<Result<BTreeSet<Quarter>, WireError>>()
        };
        let (dark, dry) = (quarters()?, quarters()?);
        if !r.is_finished() {
            return Err(WireError::BlockTooLarge(r.remaining() as u64));
        }
        Ok(Self {
            is_all_dark,
            dark,
            dry,
        })
    }
}

/// Something that has failed, as a save keeps it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct KeptFault {
    /// What it is.
    pub fault: Fault,
    /// How long its quarter had been without power, in seconds.
    pub dark_s: f64,
}

/// The least bytes one takes: its quarter, what and why, whether its place is known, and its
/// times.
const LEAST_FAULT_BYTES: usize = 27;

pub(crate) fn write_faults(to: &mut ByteWriter, faults: &[KeptFault]) {
    let faults = &faults[..faults.len().min(MAX_QUARTERS_OUT)];
    to.varint(faults.len() as u64);
    for KeptFault { fault, dark_s } in faults {
        to.u64(fault.quarter.number());
        to.u8(fault.supply.number());
        to.u8(fault.cause.number());
        to.bool(fault.at.is_some());
        if let Some(at) = fault.at {
            to.f64(at.latitude_rad);
            to.f64(at.longitude_rad);
            to.f64(at.height_m);
        }
        to.f64(fault.left_s);
        to.f64(*dark_s);
    }
}

/// Reads them back. `None` is for one that cannot be.
pub(crate) fn read_faults(from: &mut ByteReader<'_>) -> Result<Option<Vec<KeptFault>>, WireError> {
    let count = from.count(LEAST_FAULT_BYTES)?;
    if count > MAX_QUARTERS_OUT {
        return Ok(None);
    }
    let mut faults = Vec::with_capacity(count);
    for _ in 0..count {
        let quarter = Quarter::from_number(from.u64()?);
        let supply = Supply::from_number(from.u8()?);
        let cause = Cause::from_number(from.u8()?);
        let at = if from.bool()? {
            Some(Geodetic::new(from.f64()?, from.f64()?, from.f64()?))
        } else {
            None
        };
        let (left_s, dark_s) = (from.f64()?, from.f64()?);
        let is_place = at.is_none_or(|at| {
            at.latitude_rad.abs() <= std::f64::consts::FRAC_PI_2
                && at.longitude_rad.abs() <= std::f64::consts::PI
                && at.height_m.is_finite()
        });
        let is_time = |seconds: f64| seconds.is_finite() && seconds >= 0.0;
        let (Some(quarter), Some(supply), Some(cause), true, true) = (
            quarter,
            supply,
            cause,
            is_place,
            is_time(left_s) && is_time(dark_s),
        ) else {
            return Ok(None);
        };
        faults.push(KeptFault {
            fault: Fault {
                quarter,
                supply,
                cause,
                at,
                left_s,
            },
            dark_s,
        });
    }
    Ok(Some(faults))
}

#[cfg(test)]
pub(crate) fn example() -> Vec<KeptFault> {
    let at = Geodetic::new(0.5937, -2.0682, 12.0);
    let fault = Fault {
        quarter: Quarter::at(at),
        supply: Supply::Power,
        cause: Cause::Lightning,
        at: Some(at),
        left_s: 42.5,
    };
    let other = Fault {
        supply: Supply::Water,
        cause: Cause::Burst,
        at: None,
        ..fault
    };
    [fault, other]
        .map(|fault| KeptFault { fault, dark_s: 7.0 })
        .to_vec()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{MessageKind, message_kind};

    #[test]
    fn it_comes_back_and_half_of_it_does_not() {
        let place = |latitude: f64| Geodetic::from_degrees(latitude, -118.49, 0.0);
        let told = SupplyNews {
            is_all_dark: false,
            dark: [34.0, 34.04].map(|at| Quarter::at(place(at))).into(),
            dry: [Quarter::at(place(34.02))].into(),
        };
        assert!(!told.has_power_at(place(34.0)) && told.has_power_at(place(34.02)));
        assert!(told.has_water_at(place(34.0)) && !told.has_water_at(place(34.02)));
        for told in [SupplyNews::default(), told] {
            let bytes = told.encode();
            assert_eq!(message_kind(&bytes), Some(MessageKind::Supply));
            assert_eq!(SupplyNews::decode(&bytes), Ok(told));
            for end in 0..bytes.len() {
                assert!(SupplyNews::decode(&bytes[..end]).is_err());
            }
        }
    }
}
