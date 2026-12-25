//! An errand someone is on, as a save and a neighbouring server are told of
//! it.

use ow_wire::{ByteReader, ByteWriter, WireError};

/// The longest an errand may be said to have left, or to be overdue, in
/// seconds: a year.
const MAX_LEFT_S: f64 = 366.0 * 86_400.0;

/// A parcel someone is taking to a shop.
#[derive(Debug, Clone, PartialEq)]
pub struct KeptErrand {
    /// The number whoever asked for it is known by.
    pub asked_by: u64,
    /// The name of the shop it is for.
    pub shop: String,
    /// The latitude of the shop's door, in radians.
    pub latitude_rad: f64,
    /// The longitude of the shop's door, in radians.
    pub longitude_rad: f64,
    /// How high the shop's door is, in metres above the ellipsoid.
    pub height_m: f64,
    /// What it pays when it comes in time, in cents.
    pub pays_cents: i64,
    /// How long is left to bring it in time, in seconds. Below 0 when it is
    /// late already.
    pub left_s: f64,
}

impl KeptErrand {
    fn is_sound(&self) -> bool {
        self.latitude_rad.abs() <= std::f64::consts::FRAC_PI_2
            && self.longitude_rad.abs() <= std::f64::consts::PI
            && self.height_m.is_finite()
            && self.pays_cents >= 0
            && self.left_s.abs() <= MAX_LEFT_S
    }
}

/// Writes an errand someone may be on.
pub(crate) fn write_errand(to: &mut ByteWriter, errand: Option<&KeptErrand>) {
    to.u8(u8::from(errand.is_some()));
    if let Some(errand) = errand {
        to.u64(errand.asked_by);
        to.string(&errand.shop);
        to.f64(errand.latitude_rad);
        to.f64(errand.longitude_rad);
        to.f64(errand.height_m);
        to.signed_varint(errand.pays_cents);
        to.f64(errand.left_s);
    }
}

/// Reads an errand someone may be on: `None` inside when the bytes read but
/// say something that cannot be.
pub(crate) fn read_errand(
    from: &mut ByteReader<'_>,
) -> Result<Option<Option<KeptErrand>>, WireError> {
    match from.u8()? {
        0 => Ok(Some(None)),
        1 => {
            let errand = KeptErrand {
                asked_by: from.u64()?,
                shop: from.string()?.to_owned(),
                latitude_rad: from.f64()?,
                longitude_rad: from.f64()?,
                height_m: from.f64()?,
                pays_cents: from.signed_varint()?,
                left_s: from.f64()?,
            };
            Ok(errand.is_sound().then_some(Some(errand)))
        }
        _ => Ok(None),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_errand_that_cannot_be_is_told_from_one_that_can() {
        let sound = KeptErrand {
            asked_by: 77,
            shop: "Palm Kite Cafe".to_owned(),
            latitude_rad: 0.59,
            longitude_rad: -2.07,
            height_m: 12.0,
            pays_cents: 850,
            left_s: -30.0,
        };
        let through = |errand: &KeptErrand| {
            let mut to = ByteWriter::new();
            write_errand(&mut to, Some(errand));
            read_errand(&mut ByteReader::new(&to.into_bytes()))
        };
        assert_eq!(through(&sound), Ok(Some(Some(sound.clone()))));
        for spoil in [
            |errand: &mut KeptErrand| errand.latitude_rad = 2.0,
            |errand: &mut KeptErrand| errand.height_m = f64::NAN,
            |errand: &mut KeptErrand| errand.left_s = f64::NAN,
            |errand: &mut KeptErrand| errand.pays_cents = -1,
        ] {
            let mut bad = sound.clone();
            spoil(&mut bad);
            assert_eq!(through(&bad), Ok(None), "{bad:?}");
        }
    }
}
